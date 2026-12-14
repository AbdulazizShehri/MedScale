//! Native safetensors token-classification runtime (Spec 104).
//!
//! Runs Hugging Face token-classification checkpoints stored as
//! `model.safetensors` in pure Rust with `candle` 0.9.1 (CPU only): no Python,
//! no pickle, no executable model code. The architecture comes from
//! `config.json` `model_type` and must be on a fixed allowlist; the encoder is a
//! `candle-transformers` implementation and the token-classification head is
//! built here (a linear layer with bias at `classifier`, as in Transformers'
//! `*ForTokenClassification`; `candle`'s own DeBERTa NER head omits the bias).
//!
//! Whole documents run through the Spec 103 windowing, best-context vote and
//! entity decoding (`token_windows`). Output is proposal/evaluation evidence
//! only. Every artifact is read through the admitted manifest with digest
//! verification, and weights are loaded from those verified bytes.

use std::fmt;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::distilbert;
use candle_core::{DType, Device, Module, Tensor};
use candle_nn::{LayerNorm, Linear, VarBuilder};
use candle_transformers::models::{bert, debertav2, modernbert, xlm_roberta};
use medscale_contracts::objects::{DigestSha256, OpaqueId};
use medscale_contracts::packs::{ModelSourceProvenance, PackArtifactKind, PackManifestV0};
use serde_json::{Value, json};
use thiserror::Error;
use tokenizers::Tokenizer;

use crate::RuntimeOutput;
use crate::onnx_runtime::{OnnxRuntimeError, select_artifact};
use crate::token_windows::{
    BestContextVotes, EntityAggregation, WindowError, decode_entities_by_word, default_stride,
    plan_windows,
};

pub const CANDLE_TOKEN_CLASSIFIER_RUNTIME_ID: &str = "candle_safetensors_token_classification_v1";
const MAX_LABELS: usize = 512;
const MAX_INPUT_BYTES: usize = 65_536;
const MAX_WINDOW: usize = 512;

/// Architectures this runtime builds (`config.json` `model_type`).
pub const CANDLE_ARCHITECTURES: &[&str] = &[
    "bert",
    "distilbert",
    "roberta",
    "xlm-roberta",
    "deberta-v2",
    "modernbert",
    "longformer",
];

/// Fail-closed errors. Input text is never embedded in an error.
#[derive(Debug, Error)]
pub enum CandleRuntimeError {
    #[error("pack runtime requirement does not admit the candle safetensors runtime")]
    RuntimeNotAdmitted,
    #[error("artifact: {0}")]
    Artifact(#[from] OnnxRuntimeError),
    #[error("config.json is invalid: {0}")]
    InvalidConfig(String),
    #[error("model_type {0:?} is not supported by this runtime")]
    UnsupportedArchitecture(String),
    #[error("tokenizer failed")]
    Tokenizer,
    #[error("label metadata is invalid")]
    InvalidLabels,
    #[error("model provenance metadata is invalid")]
    InvalidProvenance,
    #[error("model preparation failed: {0}")]
    Prepare(String),
    #[error("model execution failed")]
    ModelExecution,
    #[error("run cancelled by the caller")]
    Cancelled,
    #[error("model output shape is outside the token-classification contract")]
    OutputShape,
    #[error("model output contained a non-finite logit")]
    NonFiniteLogit,
    #[error("input is outside the admitted bound")]
    InputBound,
    #[error("input produced no tokens")]
    EmptyInput,
    #[error("score threshold must be between 0 and 1")]
    InvalidThreshold,
    #[error("document windowing failed: {0}")]
    Windowing(#[from] WindowError),
}

fn parse(what: &'static str) -> impl Fn(serde_json::Error) -> CandleRuntimeError {
    move |e| CandleRuntimeError::InvalidConfig(format!("{what}: {e}"))
}

fn prepare_err(e: impl fmt::Display) -> CandleRuntimeError {
    CandleRuntimeError::Prepare(format!("{e}").chars().take(600).collect())
}

/// The encoder families, each with its token-classification head.
enum Encoder {
    Bert(Box<bert::BertModel>),
    DistilBert(Box<distilbert::DistilBertModel>),
    Roberta(Box<xlm_roberta::XLMRobertaModel>),
    DebertaV2(Box<debertav2::DebertaV2Model>),
    ModernBert(Box<ModernBertTokenClassifier>),
}

/// ModernBERT encoder plus the Transformers prediction head
/// (`dense` → GELU → `norm`); `candle`'s own head loader is private.
struct ModernBertTokenClassifier {
    model: modernbert::ModernBert,
    head_dense: Linear,
    head_norm: LayerNorm,
}

/// A prepared local safetensors model. Weights are reusable; no user input is
/// retained between runs.
pub struct PreparedCandleTokenClassifier {
    content_digest: DigestSha256,
    runtime_contract_digest: DigestSha256,
    provenance: ModelSourceProvenance,
    model_type: String,
    tokenizer: Tokenizer,
    labels: Vec<String>,
    window: usize,
    encoder: Encoder,
    classifier: Linear,
    device: Device,
    device_name: &'static str,
    device_fallback: Option<String>,
}

impl fmt::Debug for PreparedCandleTokenClassifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PreparedCandleTokenClassifier")
            .field("content_digest", &self.content_digest)
            .field("model_type", &self.model_type)
            .field("window", &self.window)
            .finish_non_exhaustive()
    }
}

/// Where a candle model runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CandleDevicePreference {
    /// Apple GPU (Metal) when this build and machine provide one, else CPU.
    #[default]
    Auto,
    /// Always the CPU.
    Cpu,
}

/// Resolves the device; returns it, its name and why Metal was not used.
fn select_device(preference: CandleDevicePreference) -> (Device, &'static str, Option<String>) {
    if preference == CandleDevicePreference::Cpu {
        return (Device::Cpu, "cpu", Some("cpu requested".into()));
    }
    select_metal()
}

/// The Apple GPU when present and working; a tiny operation proves it executes.
#[cfg(target_os = "macos")]
fn select_metal() -> (Device, &'static str, Option<String>) {
    match Device::new_metal(0) {
        Ok(device) => match Tensor::ones(4, DType::F32, &device)
            .and_then(|t| t.sum_all())
            .and_then(|t| t.to_scalar::<f32>())
        {
            Ok(v) if (v - 4.0).abs() < f32::EPSILON => (device, "metal", None),
            Ok(_) => (Device::Cpu, "cpu", Some("metal self-test mismatch".into())),
            Err(e) => (
                Device::Cpu,
                "cpu",
                Some(format!("metal self-test failed: {e}")),
            ),
        },
        Err(e) => (Device::Cpu, "cpu", Some(format!("no metal device: {e}"))),
    }
}

#[cfg(not(target_os = "macos"))]
fn select_metal() -> (Device, &'static str, Option<String>) {
    (
        Device::Cpu,
        "cpu",
        Some("metal is available on macOS only".into()),
    )
}

/// Options for [`PreparedCandleTokenClassifier::run_document`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CandleRunOptions {
    pub threshold: f32,
    pub stride: Option<usize>,
    /// Also report semantic-unit PII merge (`pii_merged_entities`).
    pub pii_semantic_merge: bool,
    /// Sub-token to entity aggregation; the default uses the token-level
    /// baseline decoder (see [`EntityAggregation`]).
    pub aggregation: EntityAggregation,
    /// With `pii_semantic_merge`: match the PII patterns on detection-
    /// normalized text (NFKC, native digits folded; see
    /// [`crate::normalize_for_detection`]).
    pub pii_normalize_for_detection: bool,
}

impl Default for CandleRunOptions {
    fn default() -> Self {
        Self {
            threshold: 0.0,
            stride: None,
            pii_semantic_merge: false,
            aggregation: EntityAggregation::TokenBaseline,
            pii_normalize_for_detection: false,
        }
    }
}

/// Checks the `config.json` architecture against the allowlist.
pub fn candle_model_type(config: &Value) -> Result<String, CandleRuntimeError> {
    let model_type = config["model_type"]
        .as_str()
        .ok_or_else(|| CandleRuntimeError::InvalidConfig("model_type is missing".into()))?
        .to_ascii_lowercase();
    if CANDLE_ARCHITECTURES.contains(&model_type.as_str()) {
        Ok(model_type)
    } else {
        Err(CandleRuntimeError::UnsupportedArchitecture(model_type))
    }
}

fn usize_field(config: &Value, names: &[&str]) -> Result<usize, CandleRuntimeError> {
    names
        .iter()
        .find_map(|n| config[*n].as_u64())
        .and_then(|v| usize::try_from(v).ok())
        .ok_or_else(|| CandleRuntimeError::InvalidConfig(format!("{} is missing", names[0])))
}

/// Builds encoder and head from verified `config.json` and weight bytes.
fn build(
    config: &Value,
    weights: Vec<u8>,
    num_labels: usize,
    device: &Device,
) -> Result<(String, usize, Encoder, Linear), CandleRuntimeError> {
    let (model_type, window, encoder, _pooler, classifier) =
        build_internal(config, weights, num_labels, device, false)?;
    Ok((model_type, window, encoder, classifier))
}

/// Optional CLS pooling projection used by standard Hugging Face sequence-classification checkpoints.
enum SequencePoolingHead {
    Direct,
    BertPooler(Linear),
    RobertaOutProj(Linear),
    DistilBertPreClassifier(Linear),
    DebertaPooler(Linear),
}

impl fmt::Debug for SequencePoolingHead {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = match self {
            Self::Direct => "Direct",
            Self::BertPooler(_) => "BertPooler",
            Self::RobertaOutProj(_) => "RobertaOutProj",
            Self::DistilBertPreClassifier(_) => "DistilBertPreClassifier",
            Self::DebertaPooler(_) => "DebertaPooler",
        };
        f.write_str(kind)
    }
}

fn build_internal(
    config: &Value,
    weights: Vec<u8>,
    num_labels: usize,
    device: &Device,
    detect_sequence_pooler: bool,
) -> Result<(String, usize, Encoder, SequencePoolingHead, Linear), CandleRuntimeError> {
    let config = &normalize_transformers_config(config)?;
    let model_type = candle_model_type(config)?;
    if crate::gliner_runtime::is_gliner_span_export(config) {
        return Err(CandleRuntimeError::InvalidConfig(
            "GLiNER zero-shot export: use the GLiNER runtime".into(),
        ));
    }
    let mlx = crate::mlx_layout::is_mlx_export(config);
    if mlx && crate::mlx_layout::is_quantized(config) {
        return Err(CandleRuntimeError::InvalidConfig(
            "quantized MLX exports are not supported".into(),
        ));
    }
    let legacy_layer_norm = uses_legacy_layer_norm_names(&weights);
    let vb =
        VarBuilder::from_buffered_safetensors(weights, DType::F32, device).map_err(prepare_err)?;
    // OpenMed MLX exports store the same weights under renamed keys; the
    // encoders ask for Hugging Face names (see `mlx_layout`).
    let vb = if mlx {
        let layout_type = model_type.clone();
        vb.rename_f(move |name| crate::mlx_layout::mlx_key(name, &layout_type))
    } else if legacy_layer_norm {
        // Older (TensorFlow-era) BERT checkpoints name LayerNorm parameters
        // `gamma`/`beta`; Transformers renames them to `weight`/`bias` on load
        // and so does MedScale (batch run 38301622121,
        // OpenMed-PII-Dutch-BioClinicalBERT-Base-110M-v1).
        vb.rename_f(legacy_layer_norm_key)
    } else {
        vb
    };
    let hidden = usize_field(config, &["hidden_size", "dim"])?;
    let max_positions = usize_field(config, &["max_position_embeddings"]).unwrap_or(MAX_WINDOW);
    let (encoder, window) = match model_type.as_str() {
        "bert" => {
            let cfg: bert::Config =
                serde_json::from_value(config.clone()).map_err(parse("bert"))?;
            (
                Encoder::Bert(Box::new(
                    bert::BertModel::load(vb.pp("bert"), &cfg).map_err(prepare_err)?,
                )),
                max_positions,
            )
        }
        "distilbert" => {
            let cfg: distilbert::Config =
                serde_json::from_value(config.clone()).map_err(parse("distilbert"))?;
            (
                Encoder::DistilBert(Box::new(
                    distilbert::DistilBertModel::load(vb.pp("distilbert"), &cfg)
                        .map_err(prepare_err)?,
                )),
                max_positions,
            )
        }
        "roberta" | "xlm-roberta" => {
            let cfg: xlm_roberta::Config =
                serde_json::from_value(config.clone()).map_err(parse("roberta"))?;
            // RoBERTa positions start after the padding index (offset 2).
            (
                Encoder::Roberta(Box::new(
                    xlm_roberta::XLMRobertaModel::new(&cfg, vb.pp("roberta"))
                        .map_err(prepare_err)?,
                )),
                max_positions.saturating_sub(2),
            )
        }
        "longformer" => (
            Encoder::Roberta(Box::new(
                xlm_roberta::XLMRobertaModel::new(
                    &serde_json::from_value(config.clone()).map_err(parse("longformer"))?,
                    vb.pp("longformer"),
                )
                .map_err(prepare_err)?,
            )),
            longformer_exact_window(config)?.min(max_positions.saturating_sub(2)),
        ),
        "deberta-v2" => {
            let cfg: debertav2::Config =
                serde_json::from_value(config.clone()).map_err(parse("deberta-v2"))?;
            (
                Encoder::DebertaV2(Box::new(
                    debertav2::DebertaV2Model::load(vb.pp("deberta"), &cfg).map_err(prepare_err)?,
                )),
                max_positions,
            )
        }
        "modernbert" => {
            let cfg: modernbert::Config =
                serde_json::from_value(config.clone()).map_err(parse("modernbert"))?;
            let eps = config["norm_eps"].as_f64().unwrap_or(1e-5);
            let dense_bias = config["classifier_bias"].as_bool().unwrap_or(false);
            let head_dense = if dense_bias {
                candle_nn::linear(hidden, hidden, vb.pp("head.dense"))
            } else {
                candle_nn::linear_no_bias(hidden, hidden, vb.pp("head.dense"))
            }
            .map_err(prepare_err)?;
            let head_norm = candle_nn::layer_norm_no_bias(hidden, eps, vb.pp("head.norm"))
                .map_err(prepare_err)?;
            (
                Encoder::ModernBert(Box::new(ModernBertTokenClassifier {
                    model: modernbert::ModernBert::load(vb.clone(), &cfg).map_err(prepare_err)?,
                    head_dense,
                    head_norm,
                })),
                max_positions,
            )
        }
        other => {
            return Err(CandleRuntimeError::UnsupportedArchitecture(
                other.to_owned(),
            ));
        }
    };
    let (pooler, classifier) = if detect_sequence_pooler
        && vb.contains_tensor("classifier.out_proj.weight")
        && vb.contains_tensor("classifier.dense.weight")
    {
        let dense =
            candle_nn::linear(hidden, hidden, vb.pp("classifier.dense")).map_err(prepare_err)?;
        let out_proj = candle_nn::linear(hidden, num_labels, vb.pp("classifier.out_proj"))
            .map_err(prepare_err)?;
        (SequencePoolingHead::RobertaOutProj(dense), out_proj)
    } else {
        let classifier =
            candle_nn::linear(hidden, num_labels, vb.pp("classifier")).map_err(prepare_err)?;
        let pooler = if !detect_sequence_pooler {
            SequencePoolingHead::Direct
        } else if vb.contains_tensor("bert.pooler.dense.weight") {
            SequencePoolingHead::BertPooler(
                candle_nn::linear(hidden, hidden, vb.pp("bert.pooler.dense"))
                    .map_err(prepare_err)?,
            )
        } else if vb.contains_tensor("pre_classifier.weight") {
            SequencePoolingHead::DistilBertPreClassifier(
                candle_nn::linear(hidden, hidden, vb.pp("pre_classifier")).map_err(prepare_err)?,
            )
        } else if vb.contains_tensor("pooler.dense.weight") {
            SequencePoolingHead::DebertaPooler(
                candle_nn::linear(hidden, hidden, vb.pp("pooler.dense")).map_err(prepare_err)?,
            )
        } else {
            SequencePoolingHead::Direct
        };
        (pooler, classifier)
    };
    Ok((
        model_type,
        window.clamp(8, MAX_WINDOW),
        encoder,
        pooler,
        classifier,
    ))
}

/// Restores fields that Transformers 5 no longer writes to `config.json`,
/// with the values Transformers itself uses (batch run 38314653881):
/// - `position_embedding_type` is omitted when it is the default
///   `"absolute"`;
/// - ModernBERT keeps its rotary bases in `rope_parameters` per layer type
///   instead of `global_rope_theta` / `local_rope_theta`. Only the `default`
///   rotary type maps onto those fields; any other type is refused.
fn normalize_transformers_config(config: &Value) -> Result<Value, CandleRuntimeError> {
    let mut config = config.clone();
    let Some(fields) = config.as_object_mut() else {
        return Ok(config);
    };
    fields
        .entry("position_embedding_type")
        .or_insert_with(|| json!("absolute"));
    let modernbert = fields
        .get("model_type")
        .and_then(Value::as_str)
        .is_some_and(|t| t.eq_ignore_ascii_case("modernbert"));
    if modernbert
        && !fields.contains_key("global_rope_theta")
        && let Some(rope) = fields.get("rope_parameters").cloned()
    {
        for (layer_type, field) in [
            ("full_attention", "global_rope_theta"),
            ("sliding_attention", "local_rope_theta"),
        ] {
            let params = &rope[layer_type];
            if params["rope_type"].as_str().is_some_and(|t| t != "default") {
                return Err(CandleRuntimeError::InvalidConfig(format!(
                    "modernbert: rope_type {} is not supported",
                    params["rope_type"]
                )));
            }
            let theta = params["rope_theta"].as_f64().ok_or_else(|| {
                CandleRuntimeError::InvalidConfig(format!(
                    "modernbert: rope_parameters.{layer_type}.rope_theta is missing"
                ))
            })?;
            fields.insert(field.to_owned(), json!(theta));
        }
    }
    Ok(config)
}

/// True when the safetensors header names LayerNorm parameters with the
/// legacy `gamma`/`beta` suffixes. Reads only the bounded JSON header.
fn uses_legacy_layer_norm_names(weights: &[u8]) -> bool {
    let Some(len) = weights
        .get(..8)
        .and_then(|b| <[u8; 8]>::try_from(b).ok())
        .map(u64::from_le_bytes)
        .and_then(|n| usize::try_from(n).ok())
    else {
        return false;
    };
    weights
        .get(8..8usize.saturating_add(len))
        .and_then(|header| serde_json::from_slice::<serde_json::Map<String, Value>>(header).ok())
        .is_some_and(|header| header.keys().any(|k| k.ends_with("LayerNorm.gamma")))
}

/// Maps a requested `*.LayerNorm.weight`/`bias` name to the legacy
/// `gamma`/`beta` name; every other name is unchanged.
fn legacy_layer_norm_key(name: &str) -> String {
    if let Some(prefix) = name.strip_suffix("LayerNorm.weight") {
        format!("{prefix}LayerNorm.gamma")
    } else if let Some(prefix) = name.strip_suffix("LayerNorm.bias") {
        format!("{prefix}LayerNorm.beta")
    } else {
        name.to_owned()
    }
}

/// Longest sequence for which Longformer equals full self-attention.
///
/// Hugging Face `LongformerForTokenClassification` gives no token global
/// attention by default, and each token attends to keys within the one-sided
/// window (`attention_window / 2`). When every pair of positions is within
/// that distance, i.e. at most `attention_window / 2 + 1` tokens including
/// the special tokens, sliding-window attention is exactly full attention
/// with the same `query`/`key`/`value` projections, so the RoBERTa-shaped
/// encoder reproduces it; the `*_global` projections are never used.
/// Documents longer than this run through the usual overlapping windows.
fn longformer_exact_window(config: &Value) -> Result<usize, CandleRuntimeError> {
    if config["attention_mode"]
        .as_str()
        .is_some_and(|m| m != "longformer")
    {
        return Err(CandleRuntimeError::InvalidConfig(
            "only attention_mode \"longformer\" is supported".into(),
        ));
    }
    let window = &config["attention_window"];
    let smallest = match window {
        Value::Number(n) => n.as_u64(),
        Value::Array(layers) => layers
            .iter()
            .map(Value::as_u64)
            .collect::<Option<Vec<u64>>>()
            .and_then(|w| w.into_iter().min()),
        _ => None,
    }
    // The runtime's smallest window is 8 tokens; a smaller exact bound would
    // be widened and lose exactness, so it is refused instead.
    .filter(|w| *w >= 14 && w % 2 == 0)
    .ok_or_else(|| {
        CandleRuntimeError::InvalidConfig(
            "attention_window must be an even size of at least 14".into(),
        )
    })?;
    usize::try_from(smallest / 2 + 1)
        .map_err(|_| CandleRuntimeError::InvalidConfig("attention_window too large".into()))
}

/// Prepares an admitted Pack that declares the candle runtime, on the Apple
/// GPU when available (macOS, Metal) and otherwise on the CPU.
pub fn prepare_candle_token_classifier(
    pack_dir: &Path,
    pack: &PackManifestV0,
) -> Result<PreparedCandleTokenClassifier, CandleRuntimeError> {
    prepare_candle_token_classifier_with(pack_dir, pack, CandleDevicePreference::Auto)
}

/// As [`prepare_candle_token_classifier`] with an explicit device preference.
pub fn prepare_candle_token_classifier_with(
    pack_dir: &Path,
    pack: &PackManifestV0,
    preference: CandleDevicePreference,
) -> Result<PreparedCandleTokenClassifier, CandleRuntimeError> {
    let declared = pack
        .runtime_requirements
        .split(';')
        .any(|r| r == CANDLE_TOKEN_CLASSIFIER_RUNTIME_ID);
    if !declared {
        return Err(CandleRuntimeError::RuntimeNotAdmitted);
    }
    let weights = select_artifact(pack_dir, pack, PackArtifactKind::SafetensorsModel, None)?;
    let config_bytes = select_artifact(
        pack_dir,
        pack,
        PackArtifactKind::ModelMetadata,
        Some("config.json"),
    )?;
    let tokenizer_bytes = select_artifact(
        pack_dir,
        pack,
        PackArtifactKind::TokenizerMeta,
        Some("tokenizer.json"),
    )?;
    let labels_bytes = select_artifact(
        pack_dir,
        pack,
        PackArtifactKind::TokenizerMeta,
        Some("labels.json"),
    )?;
    let provenance_bytes = select_artifact(
        pack_dir,
        pack,
        PackArtifactKind::ModelMetadata,
        Some("model.meta.json"),
    )?;
    let provenance: ModelSourceProvenance = serde_json::from_slice(&provenance_bytes)
        .map_err(|_| CandleRuntimeError::InvalidProvenance)?;
    if provenance.runtime_family != CANDLE_TOKEN_CLASSIFIER_RUNTIME_ID {
        return Err(CandleRuntimeError::RuntimeNotAdmitted);
    }
    let mut prepared = prepare_from_bytes(
        pack.content_digest.clone(),
        provenance,
        &config_bytes,
        weights,
        &tokenizer_bytes,
        &labels_bytes,
        preference,
    )?;
    prepared.runtime_contract_digest = crate::onnx_runtime::runtime_contract_digest(pack)
        .map_err(|_| CandleRuntimeError::RuntimeNotAdmitted)?;
    Ok(prepared)
}

/// Prepares from already verified bytes.
pub(crate) fn prepare_from_bytes(
    content_digest: DigestSha256,
    provenance: ModelSourceProvenance,
    config_bytes: &[u8],
    weights: Vec<u8>,
    tokenizer_bytes: &[u8],
    labels_bytes: &[u8],
    preference: CandleDevicePreference,
) -> Result<PreparedCandleTokenClassifier, CandleRuntimeError> {
    let config: Value = serde_json::from_slice(config_bytes)
        .map_err(|e| CandleRuntimeError::InvalidConfig(e.to_string()))?;
    // Architecture is checked before any weight is parsed.
    candle_model_type(&config)?;
    let labels: Vec<String> =
        serde_json::from_slice(labels_bytes).map_err(|_| CandleRuntimeError::InvalidLabels)?;
    if labels.is_empty() || labels.len() > MAX_LABELS {
        return Err(CandleRuntimeError::InvalidLabels);
    }
    let mut tokenizer =
        Tokenizer::from_bytes(tokenizer_bytes).map_err(|_| CandleRuntimeError::Tokenizer)?;
    tokenizer.with_padding(None);
    tokenizer
        .with_truncation(None)
        .map_err(|_| CandleRuntimeError::Tokenizer)?;
    let (device, device_name, device_fallback) = select_device(preference);
    let (model_type, window, encoder, classifier) = build(&config, weights, labels.len(), &device)?;
    Ok(PreparedCandleTokenClassifier {
        runtime_contract_digest: content_digest.clone(),
        content_digest,
        provenance,
        model_type,
        tokenizer,
        labels,
        window,
        encoder,
        classifier,
        device,
        device_name,
        device_fallback,
    })
}

impl PreparedCandleTokenClassifier {
    #[must_use]
    pub fn model_type(&self) -> &str {
        &self.model_type
    }

    #[must_use]
    pub const fn window(&self) -> usize {
        self.window
    }

    /// `metal` or `cpu`.
    #[must_use]
    pub const fn device_name(&self) -> &'static str {
        self.device_name
    }

    /// Why the Apple GPU was not used, when it was not.
    #[must_use]
    pub fn device_fallback(&self) -> Option<&str> {
        self.device_fallback.as_deref()
    }

    #[must_use]
    pub fn matches_runtime_contract(&self, pack: &PackManifestV0) -> bool {
        crate::onnx_runtime::runtime_contract_digest(pack)
            .map(|digest| digest == self.runtime_contract_digest)
            .unwrap_or(false)
    }

    #[must_use]
    pub fn provenance(&self) -> &ModelSourceProvenance {
        &self.provenance
    }

    /// Encodes one window into hidden states `[1, len, hidden_size]`.
    fn encode_hidden(&self, ids: &[u32], type_ids: &[u32]) -> Result<Tensor, CandleRuntimeError> {
        let exec = |_| CandleRuntimeError::ModelExecution;
        let len = ids.len();
        let device = &self.device;
        let input = Tensor::from_slice(ids, (1, len), device).map_err(exec)?;
        let types = Tensor::from_slice(type_ids, (1, len), device).map_err(exec)?;
        let ones = Tensor::ones((1, len), DType::U32, device).map_err(exec)?;
        match &self.encoder {
            Encoder::Bert(m) => m.forward(&input, &types, Some(&ones)),
            Encoder::DistilBert(m) => {
                // DistilBERT masks where the mask is nonzero: nothing is masked here.
                let none = Tensor::zeros((1, 1, 1, len), DType::U8, device).map_err(exec)?;
                m.forward(&input, &none)
            }
            Encoder::Roberta(m) => m.forward(&input, &ones, &types, None, None, None),
            Encoder::DebertaV2(m) => m.forward(&input, Some(types), Some(ones)),
            Encoder::ModernBert(m) => m
                .model
                .forward(&input, &ones)
                .and_then(|h| h.apply(&m.head_dense)?.gelu_erf()?.apply(&m.head_norm)),
        }
        .map_err(exec)
    }

    /// Logits `[len * labels]` for one window (no padding: dynamic length).
    fn infer(&self, ids: &[u32], type_ids: &[u32]) -> Result<Vec<f32>, CandleRuntimeError> {
        let exec = |_| CandleRuntimeError::ModelExecution;
        let len = ids.len();
        let hidden = self.encode_hidden(ids, type_ids)?;
        let logits = self.classifier.forward(&hidden).map_err(exec)?;
        if logits.dims() != [1, len, self.labels.len()] {
            return Err(CandleRuntimeError::OutputShape);
        }
        let flat: Vec<f32> = logits
            .flatten_all()
            .and_then(|t| t.to_vec1())
            .map_err(exec)?;
        if flat.iter().any(|v| !v.is_finite()) {
            return Err(CandleRuntimeError::NonFiniteLogit);
        }
        Ok(flat)
    }

    /// Runs a whole document (windows, best-context vote, entity decoding).
    pub fn run_document(
        &self,
        pack_id: &OpaqueId,
        input: &str,
        options: CandleRunOptions,
    ) -> Result<RuntimeOutput, CandleRuntimeError> {
        self.run_document_cancellable(pack_id, input, options, &AtomicBool::new(false))
    }

    /// [`Self::run_document`] that stops between windows once `cancel` is
    /// set, returning [`CandleRuntimeError::Cancelled`] (no partial output).
    pub fn run_document_cancellable(
        &self,
        pack_id: &OpaqueId,
        input: &str,
        options: CandleRunOptions,
        cancel: &AtomicBool,
    ) -> Result<RuntimeOutput, CandleRuntimeError> {
        if input.len() > MAX_INPUT_BYTES {
            return Err(CandleRuntimeError::InputBound);
        }
        if !(0.0..=1.0).contains(&options.threshold) {
            return Err(CandleRuntimeError::InvalidThreshold);
        }
        let encoding = self
            .tokenizer
            .encode_char_offsets(input, true)
            .map_err(|_| CandleRuntimeError::Tokenizer)?;
        let ids = encoding.get_ids();
        let mask = encoding.get_attention_mask();
        let special = encoding.get_special_tokens_mask();
        let type_ids = encoding.get_type_ids();
        let offsets = encoding.get_offsets();
        let content: Vec<usize> = (0..ids.len())
            .filter(|&i| mask[i] != 0 && special[i] == 0)
            .collect();
        if content.is_empty() {
            return Err(CandleRuntimeError::EmptyInput);
        }
        let stride = options
            .stride
            .unwrap_or_else(|| default_stride(self.window));
        let windows = plan_windows(ids.len(), &content, self.window, stride)?;
        let width = self.labels.len();
        let mut votes = BestContextVotes::new(content.len());
        for w in &windows {
            if cancel.load(Ordering::Relaxed) {
                return Err(CandleRuntimeError::Cancelled);
            }
            let window_ids: Vec<u32> = w.positions.iter().map(|&p| ids[p]).collect();
            let window_types: Vec<u32> = w.positions.iter().map(|&p| type_ids[p]).collect();
            let logits = self.infer(&window_ids, &window_types)?;
            votes.offer(
                w,
                |slot| &logits[slot * width..(slot + 1) * width],
                |slot| offsets[w.positions[slot]],
            )?;
        }
        let tokens = votes.finish()?;
        let word_ids: Vec<Option<u32>> = content
            .iter()
            .map(|&i| encoding.get_word_ids()[i])
            .collect();
        let entities = decode_entities_by_word(
            &tokens,
            &word_ids,
            &self.labels,
            input,
            options.threshold,
            options.aggregation,
        );
        let pii_merged = options.pii_semantic_merge.then(|| {
            crate::pii_merge::merge_decoded(&entities, input, options.pii_normalize_for_detection)
        });
        let aggregation = (options.aggregation != EntityAggregation::TokenBaseline)
            .then_some(options.aggregation);
        Ok(RuntimeOutput {
            proposal_payload: crate::pii_merge::with_merged(
                json!({
                    "kind": "candle_token_classification_document_v1",
                    "runtime": CANDLE_TOKEN_CLASSIFIER_RUNTIME_ID,
                    "model_type": self.model_type,
                    "device": self.device_name,
                    "device_fallback": self.device_fallback,
                    "content_digest": self.content_digest.to_hex(),
                    "source_kind": self.provenance.source_kind,
                    "source_repository": self.provenance.repository,
                    "source_revision": self.provenance.revision,
                    "token_count": content.len(),
                    "covered_tokens": tokens.len(),
                    "window_count": windows.len(),
                    "window_tokens": self.window,
                    "stride": stride,
                    "threshold": options.threshold,
                    "offsets": "unicode_scalar",
                    "entities": entities,
                    "note": "Proposal/evaluation evidence only; never ClinicalAssertion",
                }),
                pii_merged,
                aggregation,
            ),
            evidence_only: true,
            pack_id: pack_id.clone(),
        })
    }

    /// Runs [`Self::run_document_cancellable`] over an ordered batch of inputs,
    /// stopping between items if `cancel` is set.
    pub fn run_batch_cancellable(
        &self,
        pack_id: &OpaqueId,
        inputs: &[String],
        options: CandleRunOptions,
        cancel: &AtomicBool,
    ) -> Result<Vec<crate::BatchEvaluationItem>, CandleRuntimeError> {
        match crate::evaluate_texts_ordered_cancellable(
            inputs,
            cancel,
            CandleRuntimeError::Cancelled,
            |text| {
                self.run_document_cancellable(pack_id, text, options, cancel)
                    .map(|out| out.proposal_payload)
            },
        ) {
            Ok(items) => Ok(items),
            Err(Ok(err)) => Err(err),
            Err(Err(_)) => Err(CandleRuntimeError::InputBound),
        }
    }
}

/// Stable runtime identifier for Candle sequence classification (NLI / triage
/// routing).
pub const CANDLE_SEQUENCE_CLASSIFIER_RUNTIME_ID: &str = "candle_sequence_classifier_v1";

/// Prepared local Candle sequence classifier (3-way NLI or label logits on CLS
/// token pooling).
pub struct PreparedCandleSequenceClassifier {
    inner: PreparedCandleTokenClassifier,
    pooler: SequencePoolingHead,
}

impl fmt::Debug for PreparedCandleSequenceClassifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PreparedCandleSequenceClassifier")
            .field("inner", &self.inner)
            .field("pooler", &self.pooler)
            .finish()
    }
}

/// Prepare a verified local Pack declaring [`CANDLE_SEQUENCE_CLASSIFIER_RUNTIME_ID`]
/// (or a token-classifier layout adapted to CLS pooling).
pub fn prepare_candle_sequence_classifier(
    pack_dir: &Path,
    pack: &PackManifestV0,
) -> Result<PreparedCandleSequenceClassifier, CandleRuntimeError> {
    prepare_candle_sequence_classifier_with(pack_dir, pack, CandleDevicePreference::Auto)
}

/// As [`prepare_candle_sequence_classifier`] with an explicit device preference.
pub fn prepare_candle_sequence_classifier_with(
    pack_dir: &Path,
    pack: &PackManifestV0,
    preference: CandleDevicePreference,
) -> Result<PreparedCandleSequenceClassifier, CandleRuntimeError> {
    let declared = pack.runtime_requirements.split(';').any(|r| {
        r == CANDLE_SEQUENCE_CLASSIFIER_RUNTIME_ID || r == CANDLE_TOKEN_CLASSIFIER_RUNTIME_ID
    });
    if !declared {
        return Err(CandleRuntimeError::RuntimeNotAdmitted);
    }
    let weights = select_artifact(pack_dir, pack, PackArtifactKind::SafetensorsModel, None)?;
    let config_bytes = select_artifact(
        pack_dir,
        pack,
        PackArtifactKind::ModelMetadata,
        Some("config.json"),
    )?;
    let tokenizer_bytes = select_artifact(
        pack_dir,
        pack,
        PackArtifactKind::TokenizerMeta,
        Some("tokenizer.json"),
    )?;
    let labels_bytes = select_artifact(
        pack_dir,
        pack,
        PackArtifactKind::TokenizerMeta,
        Some("labels.json"),
    )?;
    let provenance_bytes = select_artifact(
        pack_dir,
        pack,
        PackArtifactKind::ModelMetadata,
        Some("model.meta.json"),
    )?;
    let provenance: ModelSourceProvenance = serde_json::from_slice(&provenance_bytes)
        .map_err(|_| CandleRuntimeError::InvalidProvenance)?;
    if provenance.runtime_family != CANDLE_SEQUENCE_CLASSIFIER_RUNTIME_ID
        && provenance.runtime_family != CANDLE_TOKEN_CLASSIFIER_RUNTIME_ID
    {
        return Err(CandleRuntimeError::RuntimeNotAdmitted);
    }
    let mut prepared = prepare_sequence_from_bytes(
        pack.content_digest.clone(),
        provenance,
        &config_bytes,
        weights,
        &tokenizer_bytes,
        &labels_bytes,
        preference,
    )?;
    prepared.inner.runtime_contract_digest = crate::onnx_runtime::runtime_contract_digest(pack)
        .map_err(|_| CandleRuntimeError::RuntimeNotAdmitted)?;
    Ok(prepared)
}

pub(crate) fn prepare_sequence_from_bytes(
    content_digest: DigestSha256,
    provenance: ModelSourceProvenance,
    config_bytes: &[u8],
    weights: Vec<u8>,
    tokenizer_bytes: &[u8],
    labels_bytes: &[u8],
    preference: CandleDevicePreference,
) -> Result<PreparedCandleSequenceClassifier, CandleRuntimeError> {
    let config: Value = serde_json::from_slice(config_bytes)
        .map_err(|e| CandleRuntimeError::InvalidConfig(e.to_string()))?;
    candle_model_type(&config)?;
    let labels: Vec<String> =
        serde_json::from_slice(labels_bytes).map_err(|_| CandleRuntimeError::InvalidLabels)?;
    if labels.is_empty() || labels.len() > MAX_LABELS {
        return Err(CandleRuntimeError::InvalidLabels);
    }
    let mut tokenizer =
        Tokenizer::from_bytes(tokenizer_bytes).map_err(|_| CandleRuntimeError::Tokenizer)?;
    tokenizer.with_padding(None);
    tokenizer
        .with_truncation(None)
        .map_err(|_| CandleRuntimeError::Tokenizer)?;
    let (device, device_name, device_fallback) = select_device(preference);
    let (model_type, window, encoder, pooler, classifier) =
        build_internal(&config, weights, labels.len(), &device, true)?;
    Ok(PreparedCandleSequenceClassifier {
        inner: PreparedCandleTokenClassifier {
            runtime_contract_digest: content_digest.clone(),
            content_digest,
            provenance,
            model_type,
            tokenizer,
            labels,
            window,
            encoder,
            classifier,
            device,
            device_name,
            device_fallback,
        },
        pooler,
    })
}

impl PreparedCandleSequenceClassifier {
    #[must_use]
    pub fn matches_runtime_contract(&self, pack: &PackManifestV0) -> bool {
        self.inner.matches_runtime_contract(pack)
    }

    #[must_use]
    pub fn provenance(&self) -> &ModelSourceProvenance {
        self.inner.provenance()
    }

    pub fn run(
        &self,
        pack_id: &OpaqueId,
        input: &str,
    ) -> Result<RuntimeOutput, CandleRuntimeError> {
        self.run_cancellable(pack_id, input, &AtomicBool::new(false))
    }

    pub fn run_cancellable(
        &self,
        pack_id: &OpaqueId,
        input: &str,
        cancel: &AtomicBool,
    ) -> Result<RuntimeOutput, CandleRuntimeError> {
        if cancel.load(Ordering::Relaxed) {
            return Err(CandleRuntimeError::Cancelled);
        }
        if input.len() > MAX_INPUT_BYTES {
            return Err(CandleRuntimeError::InputBound);
        }
        let encoding = self
            .inner
            .tokenizer
            .encode(input, true)
            .map_err(|_| CandleRuntimeError::Tokenizer)?;
        let ids = encoding.get_ids();
        let type_ids = encoding.get_type_ids();
        if ids.is_empty() {
            return Err(CandleRuntimeError::EmptyInput);
        }
        let keep = ids.len().min(self.inner.window);
        let exec = |_| CandleRuntimeError::ModelExecution;
        let hidden = self.inner.encode_hidden(&ids[..keep], &type_ids[..keep])?;
        let cls = hidden
            .narrow(1, 0, 1)
            .and_then(|t| t.squeeze(1))
            .map_err(exec)?;
        let pooled = match &self.pooler {
            SequencePoolingHead::Direct => cls,
            SequencePoolingHead::BertPooler(dense) | SequencePoolingHead::RobertaOutProj(dense) => {
                cls.apply(dense).and_then(|t| t.tanh()).map_err(exec)?
            }
            SequencePoolingHead::DistilBertPreClassifier(dense) => {
                cls.apply(dense).and_then(|t| t.relu()).map_err(exec)?
            }
            SequencePoolingHead::DebertaPooler(dense) => {
                cls.apply(dense).and_then(|t| t.gelu()).map_err(exec)?
            }
        };
        let logits_t = self.inner.classifier.forward(&pooled).map_err(exec)?;
        let cls_logits: Vec<f32> = logits_t
            .flatten_all()
            .and_then(|t| t.to_vec1())
            .map_err(exec)?;
        let width = self.inner.labels.len();
        if cls_logits.len() != width {
            return Err(CandleRuntimeError::OutputShape);
        }
        let scores = crate::softmax_label_scores(&cls_logits, &self.inner.labels)
            .ok_or(CandleRuntimeError::NonFiniteLogit)?;
        let predicted = scores.first().map(|s| s.label.clone()).unwrap_or_default();
        let top_score = scores.first().map(|s| s.probability).unwrap_or(0.0);
        Ok(RuntimeOutput {
            proposal_payload: json!({
                "kind": "candle_sequence_classification_v1",
                "runtime": CANDLE_SEQUENCE_CLASSIFIER_RUNTIME_ID,
                "model_type": self.inner.model_type,
                "device": self.inner.device_name,
                "content_digest": self.inner.content_digest.to_hex(),
                "source_kind": self.inner.provenance.source_kind,
                "source_repository": self.inner.provenance.repository,
                "source_revision": self.inner.provenance.revision,
                "predicted_label": predicted,
                "score": top_score,
                "scores": scores,
                "note": "Proposal/evaluation evidence only; never ClinicalAssertion",
            }),
            evidence_only: true,
            pack_id: pack_id.clone(),
        })
    }

    pub fn run_batch_cancellable(
        &self,
        pack_id: &OpaqueId,
        inputs: &[String],
        cancel: &AtomicBool,
    ) -> Result<Vec<crate::BatchEvaluationItem>, CandleRuntimeError> {
        match crate::evaluate_texts_ordered_cancellable(
            inputs,
            cancel,
            CandleRuntimeError::Cancelled,
            |text| {
                self.run_cancellable(pack_id, text, cancel)
                    .map(|out| out.proposal_payload)
            },
        ) {
            Ok(items) => Ok(items),
            Err(Ok(err)) => Err(err),
            Err(Err(_)) => Err(CandleRuntimeError::InputBound),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use candle_nn::VarMap;

    const TOKENIZER: &str = include_str!(
        "../../../evidence/069-real-local-model-runtime-hf-pack-path/fixtures/pack-tiny-token-classifier-v0/tokenizer.json"
    );

    fn tiny_bert_config() -> Value {
        json!({
            "model_type": "bert",
            "vocab_size": 8,
            "hidden_size": 8,
            "num_hidden_layers": 1,
            "num_attention_heads": 2,
            "intermediate_size": 16,
            "hidden_act": "gelu",
            "hidden_dropout_prob": 0.0,
            "max_position_embeddings": 16,
            "type_vocab_size": 2,
            "initializer_range": 0.02,
            "layer_norm_eps": 1e-12,
            "pad_token_id": 0,
            "position_embedding_type": "absolute",
            "use_cache": false,
            "classifier_dropout": null
        })
    }

    /// A randomly initialised tiny BERT classifier saved as safetensors.
    fn tiny_bert_weights(config: &Value) -> Vec<u8> {
        tiny_bert_weights_n(config, 2)
    }

    fn tiny_bert_weights_n(config: &Value, n_labels: usize) -> Vec<u8> {
        let varmap = VarMap::new();
        let vb = VarBuilder::from_varmap(&varmap, DType::F32, &Device::Cpu);
        let cfg: bert::Config = serde_json::from_value(config.clone()).unwrap();
        bert::BertModel::load(vb.pp("bert"), &cfg).unwrap();
        candle_nn::linear(8, n_labels, vb.pp("classifier")).unwrap();
        // Unique per call: tests run in parallel in one process.
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "medscale-104-tiny-{}-{}.safetensors",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        varmap.save(&path).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(path);
        bytes
    }

    fn provenance() -> ModelSourceProvenance {
        serde_json::from_value(json!({
            "source_kind": "synthetic_fixture",
            "repository": "synthetic/tiny-bert",
            "revision": "0000000000000000000000000000000000000000",
            "original_file": "model.safetensors",
            "source_sha256": "0".repeat(64),
            "transform": "none",
            "fixed_sequence_length": 16,
            "task": "token-classification",
            "export_format": "safetensors",
            "runtime_family": CANDLE_TOKEN_CLASSIFIER_RUNTIME_ID,
            "license_id": "Apache-2.0",
            "upstream_rights_uri": "https://example.invalid/synthetic"
        }))
        .unwrap()
    }

    #[test]
    fn tiny_bert_runs_a_whole_document_with_full_coverage() {
        let config = tiny_bert_config();
        let prepared = prepare_from_bytes(
            DigestSha256::of(b"tiny"),
            provenance(),
            config.to_string().as_bytes(),
            tiny_bert_weights(&config),
            TOKENIZER.as_bytes(),
            br#"["O","ENTITY"]"#,
            CandleDevicePreference::Cpu,
        )
        .unwrap();
        assert_eq!(prepared.model_type(), "bert");
        assert_eq!(prepared.window(), 16);
        let text = "alice visited clinic today bob called alice visited ".repeat(3);
        let out = prepared
            .run_document(&OpaqueId::new("p"), &text, CandleRunOptions::default())
            .unwrap();
        let p = &out.proposal_payload;
        assert!(out.evidence_only);
        assert_eq!(p["kind"], "candle_token_classification_document_v1");
        assert_eq!(p["token_count"], 24);
        assert_eq!(p["covered_tokens"], 24);
        assert_eq!(p["window_count"], 2);
    }

    fn tiny_roberta_config(model_type: &str) -> Value {
        json!({
            "model_type": model_type,
            "vocab_size": 8, "hidden_size": 8, "num_hidden_layers": 1,
            "num_attention_heads": 2, "intermediate_size": 16, "hidden_act": "gelu",
            "hidden_dropout_prob": 0.0, "attention_probs_dropout_prob": 0.0,
            "max_position_embeddings": 40, "type_vocab_size": 1,
            "initializer_range": 0.02, "layer_norm_eps": 1e-5, "pad_token_id": 1,
            "bos_token_id": 0, "eos_token_id": 2, "position_embedding_type": "absolute",
            "use_cache": false, "classifier_dropout": null,
            "attention_window": [16], "attention_mode": "longformer"
        })
    }

    /// Tiny RoBERTa-shaped weights saved under `prefix`, plus Longformer's
    /// unused global-attention projections when `prefix` is `longformer`.
    fn tiny_roberta_weights(prefix: &str) -> Vec<u8> {
        let varmap = VarMap::new();
        let vb = VarBuilder::from_varmap(&varmap, DType::F32, &Device::Cpu);
        let cfg: xlm_roberta::Config =
            serde_json::from_value(tiny_roberta_config("roberta")).unwrap();
        xlm_roberta::XLMRobertaModel::new(&cfg, vb.pp(prefix)).unwrap();
        candle_nn::linear(8, 2, vb.pp("classifier")).unwrap();
        if prefix == "longformer" {
            for name in ["query_global", "key_global", "value_global"] {
                candle_nn::linear(
                    8,
                    8,
                    vb.pp(format!("longformer.encoder.layer.0.attention.self.{name}")),
                )
                .unwrap();
            }
        }
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "medscale-103-tiny-{prefix}-{}-{}.safetensors",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        varmap.save(&path).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(path);
        bytes
    }

    /// The same tensors renamed from one prefix to another.
    fn renamed(bytes: &[u8], from: &str, to: &str) -> Vec<u8> {
        let tensors = candle_core::safetensors::load_buffer(bytes, &Device::Cpu).unwrap();
        let renamed: std::collections::HashMap<String, Tensor> = tensors
            .into_iter()
            .filter(|(k, _)| !k.contains("_global"))
            .map(|(k, v)| (k.replacen(from, to, 1), v))
            .collect();
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "medscale-103-renamed-{}-{}.safetensors",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        candle_core::safetensors::save(&renamed, &path).unwrap();
        let out = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(path);
        out
    }

    #[test]
    fn longformer_runs_exactly_as_roberta_within_its_one_sided_window() {
        let weights = tiny_roberta_weights("longformer");
        let prepare = |config: Value, weights: Vec<u8>| {
            prepare_from_bytes(
                DigestSha256::of(b"tiny-longformer"),
                provenance(),
                config.to_string().as_bytes(),
                weights,
                TOKENIZER.as_bytes(),
                br#"["O","ENTITY"]"#,
                CandleDevicePreference::Cpu,
            )
        };
        let longformer = prepare(tiny_roberta_config("longformer"), weights.clone()).unwrap();
        assert_eq!(longformer.model_type(), "longformer");
        // attention_window 16: one-sided 8, so at most 9 tokens per window.
        assert_eq!(longformer.window(), 9);
        let roberta = prepare(
            tiny_roberta_config("roberta"),
            renamed(&weights, "longformer.", "roberta."),
        )
        .unwrap();
        // A text that fits one Longformer window gives identical output.
        let text = "alice visited";
        let run = |p: &PreparedCandleTokenClassifier| {
            p.run_document(&OpaqueId::new("p"), text, CandleRunOptions::default())
                .unwrap()
                .proposal_payload["entities"]
                .clone()
        };
        assert_eq!(run(&longformer), run(&roberta));
        // Longer documents are covered by overlapping exact windows.
        let long = "alice visited clinic today bob called alice visited ".repeat(2);
        let out = longformer
            .run_document(&OpaqueId::new("p"), &long, CandleRunOptions::default())
            .unwrap();
        assert_eq!(out.proposal_payload["covered_tokens"], 16);
        assert!(out.proposal_payload["window_count"].as_u64().unwrap() > 1);
    }

    #[test]
    fn longformer_configs_outside_the_exact_contract_are_refused() {
        for bad in [
            json!({"attention_mode": "n2"}),
            json!({"attention_window": 7}),
            json!({"attention_window": 12}),
            json!({"attention_window": []}),
            json!({"attention_window": "512"}),
        ] {
            let mut config = tiny_roberta_config("longformer");
            for (k, v) in bad.as_object().unwrap() {
                config[k] = v.clone();
            }
            assert!(matches!(
                longformer_exact_window(&config),
                Err(CandleRuntimeError::InvalidConfig(_))
            ));
        }
        assert_eq!(
            longformer_exact_window(&json!({"attention_window": [512, 256]})).unwrap(),
            129,
            "the smallest layer window bounds the exact sequence"
        );
    }

    #[test]
    fn legacy_gamma_beta_layer_norm_checkpoints_load_like_current_ones() {
        let config = tiny_bert_config();
        let current = tiny_bert_weights(&config);
        // The same tensors with LayerNorm parameters renamed gamma/beta.
        let tensors = candle_core::safetensors::load_buffer(&current, &Device::Cpu).unwrap();
        let legacy: std::collections::HashMap<String, Tensor> = tensors
            .into_iter()
            .map(|(k, v)| {
                let k = k
                    .replace("LayerNorm.weight", "LayerNorm.gamma")
                    .replace("LayerNorm.bias", "LayerNorm.beta");
                (k, v)
            })
            .collect();
        let path = std::env::temp_dir().join(format!(
            "medscale-103-legacy-{}.safetensors",
            std::process::id()
        ));
        candle_core::safetensors::save(&legacy, &path).unwrap();
        let legacy_bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(path);
        assert!(uses_legacy_layer_norm_names(&legacy_bytes));
        assert!(!uses_legacy_layer_norm_names(&current));
        assert!(!uses_legacy_layer_norm_names(b"short"));
        let prepare = |weights: Vec<u8>| {
            prepare_from_bytes(
                DigestSha256::of(b"tiny"),
                provenance(),
                config.to_string().as_bytes(),
                weights,
                TOKENIZER.as_bytes(),
                br#"["O","ENTITY"]"#,
                CandleDevicePreference::Cpu,
            )
            .unwrap()
        };
        let text = "alice visited clinic today";
        let run = |p: PreparedCandleTokenClassifier| {
            p.run_document(&OpaqueId::new("p"), text, CandleRunOptions::default())
                .unwrap()
                .proposal_payload
        };
        assert_eq!(run(prepare(legacy_bytes)), run(prepare(current)));
        assert_eq!(
            legacy_layer_norm_key("bert.embeddings.LayerNorm.bias"),
            "bert.embeddings.LayerNorm.beta"
        );
        assert_eq!(
            legacy_layer_norm_key("classifier.weight"),
            "classifier.weight"
        );
    }

    #[test]
    fn a_cancelled_document_run_stops_without_output() {
        let config = tiny_bert_config();
        let prepared = prepare_from_bytes(
            DigestSha256::of(b"tiny"),
            provenance(),
            config.to_string().as_bytes(),
            tiny_bert_weights(&config),
            TOKENIZER.as_bytes(),
            br#"["O","ENTITY"]"#,
            CandleDevicePreference::Cpu,
        )
        .unwrap();
        let text = "alice visited clinic today bob called alice visited ".repeat(3);
        let pid = OpaqueId::new("p");
        let cancelled = AtomicBool::new(true);
        assert!(matches!(
            prepared.run_document_cancellable(&pid, &text, CandleRunOptions::default(), &cancelled),
            Err(CandleRuntimeError::Cancelled)
        ));
        let running = AtomicBool::new(false);
        assert_eq!(
            prepared
                .run_document_cancellable(&pid, &text, CandleRunOptions::default(), &running)
                .unwrap(),
            prepared
                .run_document(&pid, &text, CandleRunOptions::default())
                .unwrap()
        );
    }

    #[test]
    fn transformers_5_configs_are_normalized_like_transformers_does() {
        // RoBERTa without `position_embedding_type` runs like the default.
        let mut v5 = tiny_roberta_config("roberta");
        v5.as_object_mut()
            .unwrap()
            .remove("position_embedding_type");
        let normalized = normalize_transformers_config(&v5).unwrap();
        assert_eq!(normalized, tiny_roberta_config("roberta"));
        let _: xlm_roberta::Config = serde_json::from_value(normalized).unwrap();
        // An explicit value is kept.
        let mut relative = tiny_roberta_config("roberta");
        relative["position_embedding_type"] = json!("relative_key");
        assert_eq!(normalize_transformers_config(&relative).unwrap(), relative);

        // ModernBERT rotary bases from `rope_parameters`.
        let modern = json!({
            "model_type": "modernbert",
            "rope_parameters": {
                "full_attention": {"rope_theta": 160000.0, "rope_type": "default"},
                "sliding_attention": {"rope_theta": 10000.0, "rope_type": "default"}
            }
        });
        let normalized = normalize_transformers_config(&modern).unwrap();
        assert_eq!(normalized["global_rope_theta"], 160000.0);
        assert_eq!(normalized["local_rope_theta"], 10000.0);
        let mut scaled = modern.clone();
        scaled["rope_parameters"]["full_attention"]["rope_type"] = json!("yarn");
        assert!(matches!(
            normalize_transformers_config(&scaled),
            Err(CandleRuntimeError::InvalidConfig(_))
        ));
        let mut legacy = modern;
        legacy["global_rope_theta"] = json!(1.0);
        assert_eq!(
            normalize_transformers_config(&legacy).unwrap()["global_rope_theta"],
            1.0
        );
    }

    #[test]
    fn device_selection_records_the_choice_and_any_fallback() {
        let (_, name, why) = select_device(CandleDevicePreference::Cpu);
        assert_eq!(name, "cpu");
        assert_eq!(why.as_deref(), Some("cpu requested"));
        let (device, name, why) = select_device(CandleDevicePreference::Auto);
        match name {
            "metal" => assert!(device.is_metal() && why.is_none()),
            _ => assert!(!device.is_metal() && why.is_some()),
        }
    }

    #[test]
    fn architecture_allowlist_and_input_bounds_fail_closed() {
        assert!(matches!(
            candle_model_type(&json!({"model_type": "gpt2"})),
            Err(CandleRuntimeError::UnsupportedArchitecture(t)) if t == "gpt2"
        ));
        assert!(matches!(
            candle_model_type(&json!({})),
            Err(CandleRuntimeError::InvalidConfig(_))
        ));
        assert_eq!(
            candle_model_type(&json!({"model_type": "XLM-RoBERTa"})).unwrap(),
            "xlm-roberta"
        );
        // An unsupported architecture is refused before weights are parsed.
        let err = prepare_from_bytes(
            DigestSha256::of(b"x"),
            provenance(),
            br#"{"model_type":"llama"}"#,
            b"not safetensors".to_vec(),
            TOKENIZER.as_bytes(),
            br#"["O"]"#,
            CandleDevicePreference::Cpu,
        )
        .unwrap_err();
        assert!(matches!(
            err,
            CandleRuntimeError::UnsupportedArchitecture(_)
        ));
        let config = tiny_bert_config();
        let prepared = prepare_from_bytes(
            DigestSha256::of(b"tiny"),
            provenance(),
            config.to_string().as_bytes(),
            tiny_bert_weights(&config),
            TOKENIZER.as_bytes(),
            br#"["O","ENTITY"]"#,
            CandleDevicePreference::Cpu,
        )
        .unwrap();
        let pid = OpaqueId::new("p");
        assert!(matches!(
            prepared.run_document(&pid, "", CandleRunOptions::default()),
            Err(CandleRuntimeError::EmptyInput)
        ));
        assert!(matches!(
            prepared.run_document(&pid, &"a ".repeat(40_000), CandleRunOptions::default()),
            Err(CandleRuntimeError::InputBound)
        ));
        assert!(matches!(
            prepared.run_document(
                &pid,
                "alice",
                CandleRunOptions {
                    threshold: 2.0,
                    stride: None,
                    ..Default::default()
                }
            ),
            Err(CandleRuntimeError::InvalidThreshold)
        ));
    }

    #[test]
    fn sequence_classification_runs_nli_logits_and_batch_cancellation() {
        let config = tiny_bert_config();
        let prepared = prepare_sequence_from_bytes(
            DigestSha256::of(b"tiny-seq"),
            provenance(),
            config.to_string().as_bytes(),
            tiny_bert_weights_n(&config, 3),
            TOKENIZER.as_bytes(),
            br#"["entailment","neutral","contradiction"]"#,
            CandleDevicePreference::Cpu,
        )
        .unwrap();
        let pid = OpaqueId::new("seq-pack");
        let single = prepared.run(&pid, "alice visited clinic").unwrap();
        assert!(single.evidence_only);
        let scores = single.proposal_payload["scores"].as_array().unwrap();
        assert_eq!(scores.len(), 3);
        let prob_sum: f64 = scores
            .iter()
            .map(|s| s["probability"].as_f64().unwrap())
            .sum();
        assert!((prob_sum - 1.0).abs() < 1e-4, "softmax sum={prob_sum}");

        let batch_inputs = vec!["alice".to_owned(), "bob".to_owned()];
        let batch = prepared
            .run_batch_cancellable(&pid, &batch_inputs, &AtomicBool::new(false))
            .unwrap();
        assert_eq!(batch.len(), 2);
        assert_eq!(batch[0].index, 0);
        assert_eq!(batch[1].index, 1);

        let err = prepared
            .run_batch_cancellable(&pid, &batch_inputs, &AtomicBool::new(true))
            .unwrap_err();
        assert!(matches!(err, CandleRuntimeError::Cancelled));
    }

    #[test]
    fn sequence_classification_supports_bert_pooler_and_roberta_out_proj() {
        let bert_cfg = tiny_bert_config();
        let varmap = VarMap::new();
        let vb = VarBuilder::from_varmap(&varmap, DType::F32, &Device::Cpu);
        let cfg: bert::Config = serde_json::from_value(bert_cfg.clone()).unwrap();
        bert::BertModel::load(vb.pp("bert"), &cfg).unwrap();
        candle_nn::linear(8, 8, vb.pp("bert.pooler.dense")).unwrap();
        candle_nn::linear(8, 2, vb.pp("classifier")).unwrap();
        let tmp = std::env::temp_dir().join(format!(
            "medscale-seq-pool-{}.safetensors",
            std::process::id()
        ));
        varmap.save(&tmp).unwrap();
        let weights = std::fs::read(&tmp).unwrap();
        let _ = std::fs::remove_file(&tmp);
        let prepared = prepare_sequence_from_bytes(
            DigestSha256::of(b"tiny-bert-pooler"),
            provenance(),
            bert_cfg.to_string().as_bytes(),
            weights,
            TOKENIZER.as_bytes(),
            br#"["negative","positive"]"#,
            CandleDevicePreference::Cpu,
        )
        .unwrap();
        assert!(matches!(
            prepared.pooler,
            SequencePoolingHead::BertPooler(_)
        ));
        let out = prepared.run(&OpaqueId::new("seq-b"), "alice").unwrap();
        assert_eq!(out.proposal_payload["scores"].as_array().unwrap().len(), 2);

        let roberta_cfg = tiny_roberta_config("roberta");
        let rvarmap = VarMap::new();
        let rvb = VarBuilder::from_varmap(&rvarmap, DType::F32, &Device::Cpu);
        let rcfg: xlm_roberta::Config = serde_json::from_value(roberta_cfg.clone()).unwrap();
        xlm_roberta::XLMRobertaModel::new(&rcfg, rvb.pp("roberta")).unwrap();
        candle_nn::linear(8, 8, rvb.pp("classifier.dense")).unwrap();
        candle_nn::linear(8, 3, rvb.pp("classifier.out_proj")).unwrap();
        rvarmap.save(&tmp).unwrap();
        let rweights = std::fs::read(&tmp).unwrap();
        let _ = std::fs::remove_file(&tmp);
        let r_prepared = prepare_sequence_from_bytes(
            DigestSha256::of(b"tiny-roberta-seq"),
            provenance(),
            roberta_cfg.to_string().as_bytes(),
            rweights,
            TOKENIZER.as_bytes(),
            br#"["a","b","c"]"#,
            CandleDevicePreference::Cpu,
        )
        .unwrap();
        assert!(matches!(
            r_prepared.pooler,
            SequencePoolingHead::RobertaOutProj(_)
        ));
        let rout = r_prepared.run(&OpaqueId::new("seq-r"), "bob").unwrap();
        assert_eq!(rout.proposal_payload["scores"].as_array().unwrap().len(), 3);
    }
}
