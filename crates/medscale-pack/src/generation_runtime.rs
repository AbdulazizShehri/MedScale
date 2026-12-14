//! Bounded local text generation on candle (Spec 105, phase A).
//!
//! Runs causal language models from data-only safetensors through the same
//! governed lifecycle as the token classifiers: admitted signed Pack, digest
//! verification at prepare, a fixed `model_type` allowlist, no remote code,
//! no network. Decoding is greedy (deterministic), bounded by a token budget,
//! and stops at the model's end-of-sequence ids. Output is a proposal for
//! evaluation only, never a `ClinicalAssertion`.
//!
//! Every OpenMed v3.0.0 generative or vision row is 1.31–20.6 GB, over the
//! unchanged 1 GiB Pack artifact bound, so this phase is qualified with
//! synthetic models only; the catalog rows stay blocked until the founder
//! decides on the bound.

use std::fmt;
use std::io::Cursor;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use candle_core::quantized::gguf_file;
use candle_core::{D, DType, Device, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::{
    llama, mistral, quantized_llama, quantized_phi3, quantized_qwen2, qwen2,
};
use medscale_contracts::objects::{DigestSha256, OpaqueId};
use medscale_contracts::packs::{ModelSourceProvenance, PackArtifactKind, PackManifestV0};
use serde_json::{Value, json};
use thiserror::Error;
use tokenizers::Tokenizer;

use crate::RuntimeOutput;
use crate::onnx_runtime::{OnnxRuntimeError, select_artifact};

/// Runtime id declared by generation Packs.
pub const CANDLE_TEXT_GENERATION_RUNTIME_ID: &str = "candle_text_generation_v1";
/// Runtime id declared by quantized GGUF causal-generation Packs (Wave C).
pub const CANDLE_GGUF_GENERATION_RUNTIME_ID: &str = "candle_gguf_generation_v1";
/// Architectures this runtime builds (`config.json` `model_type`).
pub const GENERATION_ARCHITECTURES: &[&str] = &["qwen2", "mistral", "llama"];
const MAX_PROMPT_BYTES: usize = 16_384;
/// Largest number of tokens one call may generate.
pub const MAX_NEW_TOKENS: usize = 256;
/// Upper bound on prompt plus generated tokens, whatever the model allows.
const MAX_CONTEXT: usize = 4_096;

#[derive(Debug, Error)]
pub enum GenerationRuntimeError {
    #[error("pack runtime requirement does not admit the candle text-generation runtime")]
    RuntimeNotAdmitted,
    #[error("artifact: {0}")]
    Artifact(#[from] OnnxRuntimeError),
    #[error("config.json is invalid: {0}")]
    InvalidConfig(String),
    #[error("model_type {0:?} is not supported by this runtime")]
    UnsupportedArchitecture(String),
    #[error("model provenance metadata is invalid")]
    InvalidProvenance,
    #[error("tokenizer failed")]
    Tokenizer,
    #[error("model preparation failed: {0}")]
    Prepare(String),
    #[error("model execution failed")]
    ModelExecution,
    #[error("prompt is empty or outside the admitted bound")]
    InputBound,
    #[error("max_new_tokens must be between 1 and {MAX_NEW_TOKENS}")]
    InvalidBudget,
    #[error("prompt and budget exceed the context limit")]
    TooLong,
    #[error("generation cancelled by the caller")]
    Cancelled,
}

fn prep(e: impl fmt::Display) -> GenerationRuntimeError {
    GenerationRuntimeError::Prepare(format!("{e}").chars().take(600).collect())
}

enum Decoder {
    Qwen2(Box<qwen2::ModelForCausalLM>),
    Mistral(Box<mistral::Model>),
    /// candle's Llama keeps its KV cache outside the model; `fresh` is the
    /// empty cache each call starts from.
    Llama {
        model: Box<llama::Llama>,
        cache: Box<llama::Cache>,
        fresh: Box<llama::Cache>,
    },
    /// Quantized GGUF Llama causal model (`candle_gguf_generation_v1`); `fresh`
    /// keeps unpopulated layer KV caches so `clone_from(fresh)` resets per call.
    QuantizedLlama {
        model: Box<quantized_llama::ModelWeights>,
        fresh: Box<quantized_llama::ModelWeights>,
    },
    /// Quantized GGUF Qwen2 causal model (`candle_gguf_generation_v1`).
    QuantizedQwen2 {
        model: Box<quantized_qwen2::ModelWeights>,
        device: Device,
    },
    /// Quantized GGUF Phi-3 causal model (`candle_gguf_generation_v1`).
    QuantizedPhi3 {
        model: Box<quantized_phi3::ModelWeights>,
        fresh: Box<quantized_phi3::ModelWeights>,
    },
}

impl Decoder {
    /// Logits of the last position, as a vector over the vocabulary.
    fn forward(&mut self, ids: &Tensor, offset: usize) -> candle_core::Result<Tensor> {
        let logits = match self {
            Self::Qwen2(m) => m.forward(ids, offset),
            Self::Mistral(m) => m.forward(ids, offset),
            Self::Llama { model, cache, .. } => model.forward(ids, offset, cache),
            Self::QuantizedLlama { model, .. } => model.forward(ids, offset),
            Self::QuantizedQwen2 { model, .. } => model.forward(ids, offset),
            Self::QuantizedPhi3 { model, .. } => model.forward(ids, offset),
        }?;
        logits.flatten_all()
    }

    fn clear(&mut self) -> Result<(), GenerationRuntimeError> {
        match self {
            Self::Qwen2(m) => m.clear_kv_cache(),
            Self::Mistral(m) => m.clear_kv_cache(),
            Self::Llama { cache, fresh, .. } => cache.clone_from(fresh),
            Self::QuantizedLlama { model, fresh } => model.clone_from(fresh),
            Self::QuantizedQwen2 { model, device } => {
                // Overwrite retained prompt KV state at position 0 with a single 0 token.
                let t = Tensor::new(&[0u32], device)
                    .and_then(|t| t.unsqueeze(0))
                    .map_err(|_| GenerationRuntimeError::ModelExecution)?;
                model
                    .forward(&t, 0)
                    .map_err(|_| GenerationRuntimeError::ModelExecution)?;
            }
            Self::QuantizedPhi3 { model, fresh } => model.clone_from(fresh),
        }
        Ok(())
    }
}

fn default_candle_device() -> Device {
    #[cfg(target_os = "macos")]
    {
        Device::new_metal(0).unwrap_or(Device::Cpu)
    }
    #[cfg(not(target_os = "macos"))]
    {
        Device::Cpu
    }
}

/// candle's `Llama::load` panics (an `unwrap`) when a decoder layer tensor
/// is missing or misshapen, so every layer tensor is checked here first and a
/// bad checkpoint is refused as an error instead.
fn check_llama_layers(vb: &VarBuilder, cfg: &llama::Config) -> Result<(), GenerationRuntimeError> {
    let hidden = cfg.hidden_size;
    if cfg.num_attention_heads == 0 || !hidden.is_multiple_of(cfg.num_attention_heads) {
        return Err(GenerationRuntimeError::InvalidConfig(
            "hidden_size must be a multiple of num_attention_heads".into(),
        ));
    }
    let head_dim = hidden / cfg.num_attention_heads;
    let kv = head_dim * cfg.num_key_value_heads;
    let inter = cfg.intermediate_size;
    for i in 0..cfg.num_hidden_layers {
        let layer = vb.pp(format!("model.layers.{i}"));
        let shapes: [(&str, &[usize]); 9] = [
            ("self_attn.q_proj.weight", &[hidden, hidden]),
            ("self_attn.k_proj.weight", &[kv, hidden]),
            ("self_attn.v_proj.weight", &[kv, hidden]),
            ("self_attn.o_proj.weight", &[hidden, hidden]),
            ("mlp.gate_proj.weight", &[inter, hidden]),
            ("mlp.up_proj.weight", &[inter, hidden]),
            ("mlp.down_proj.weight", &[hidden, inter]),
            ("input_layernorm.weight", &[hidden]),
            ("post_attention_layernorm.weight", &[hidden]),
        ];
        for (name, shape) in shapes {
            layer.get(shape, name).map_err(prep)?;
        }
    }
    Ok(())
}

/// A prepared generator. One call runs at a time (the KV cache is reset at
/// the start of each call); no prompt is retained between calls.
pub struct PreparedTextGenerator {
    content_digest: DigestSha256,
    runtime_contract_digest: DigestSha256,
    provenance: ModelSourceProvenance,
    runtime_id: &'static str,
    model_type: String,
    tokenizer: Tokenizer,
    decoder: Mutex<Decoder>,
    eos: Vec<u32>,
    context: usize,
    device: Device,
}

impl fmt::Debug for PreparedTextGenerator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PreparedTextGenerator")
            .field("content_digest", &self.content_digest)
            .field("model_type", &self.model_type)
            .field("context", &self.context)
            .finish_non_exhaustive()
    }
}

/// Decoding options for [`PreparedTextGenerator::generate_with_options`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GenerationOptions {
    pub max_new_tokens: usize,
    /// `0.0` selects deterministic greedy argmax; `> 0.0` applies temperature + top-p sampling.
    pub temperature: f64,
    /// Cumulative nucleus probability cutoff when `temperature > 0.0`.
    pub top_p: f64,
    pub seed: u64,
}

impl Default for GenerationOptions {
    fn default() -> Self {
        Self {
            max_new_tokens: 64,
            temperature: 0.0,
            top_p: 1.0,
            seed: 0,
        }
    }
}

/// Why generation stopped.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StopReason {
    EndOfSequence,
    TokenBudget,
}

fn eos_ids(config: &Value) -> Vec<u32> {
    let ids = match &config["eos_token_id"] {
        Value::Number(n) => vec![n.as_u64()],
        Value::Array(a) => a.iter().map(Value::as_u64).collect(),
        _ => Vec::new(),
    };
    ids.into_iter()
        .flatten()
        .filter_map(|v| u32::try_from(v).ok())
        .collect()
}

/// Prepares from verified bytes on `device`.
pub(crate) fn prepare_generator_from_bytes(
    content_digest: DigestSha256,
    provenance: ModelSourceProvenance,
    config_bytes: &[u8],
    weights: Vec<u8>,
    tokenizer_bytes: &[u8],
    device: Device,
) -> Result<PreparedTextGenerator, GenerationRuntimeError> {
    let config: Value = serde_json::from_slice(config_bytes)
        .map_err(|e| GenerationRuntimeError::InvalidConfig(e.to_string()))?;
    let model_type = config["model_type"]
        .as_str()
        .ok_or_else(|| GenerationRuntimeError::InvalidConfig("model_type is missing".into()))?
        .to_ascii_lowercase();
    if !GENERATION_ARCHITECTURES.contains(&model_type.as_str()) {
        return Err(GenerationRuntimeError::UnsupportedArchitecture(model_type));
    }
    let max_positions = config["max_position_embeddings"]
        .as_u64()
        .and_then(|v| usize::try_from(v).ok())
        .ok_or_else(|| {
            GenerationRuntimeError::InvalidConfig("max_position_embeddings is missing".into())
        })?;
    if !(1..=1_048_576).contains(&max_positions) {
        return Err(GenerationRuntimeError::InvalidConfig(
            "max_position_embeddings is out of bounds".into(),
        ));
    }
    let check_dim = |key: &str, max: u64| -> Result<u64, GenerationRuntimeError> {
        let value = config[key].as_u64().ok_or_else(|| {
            GenerationRuntimeError::InvalidConfig(format!("{key} is missing or invalid"))
        })?;
        if value == 0 || value > max {
            return Err(GenerationRuntimeError::InvalidConfig(format!(
                "{key} is out of bounds"
            )));
        }
        Ok(value)
    };
    let hidden_size = check_dim("hidden_size", 65_536)?;
    let num_heads = check_dim("num_attention_heads", 512)?;
    let _layers = check_dim("num_hidden_layers", 256)?;
    let _vocab = check_dim("vocab_size", 524_288)?;
    if let Some(kv_heads) = config.get("num_key_value_heads").and_then(|v| v.as_u64())
        && (kv_heads == 0 || kv_heads > num_heads || num_heads % kv_heads != 0)
    {
        return Err(GenerationRuntimeError::InvalidConfig(
            "num_key_value_heads is out of bounds".into(),
        ));
    }
    if hidden_size % num_heads != 0 {
        return Err(GenerationRuntimeError::InvalidConfig(
            "hidden_size must be divisible by num_attention_heads".into(),
        ));
    }
    let eos = eos_ids(&config);
    let mut tokenizer =
        Tokenizer::from_bytes(tokenizer_bytes).map_err(|_| GenerationRuntimeError::Tokenizer)?;
    tokenizer.with_padding(None);
    tokenizer
        .with_truncation(None)
        .map_err(|_| GenerationRuntimeError::Tokenizer)?;
    // Architecture and config are checked before any weight is parsed.
    let parse = |e: serde_json::Error| GenerationRuntimeError::InvalidConfig(e.to_string());
    let decoder = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
        || -> Result<Decoder, GenerationRuntimeError> {
            let vb = VarBuilder::from_buffered_safetensors(weights, DType::F32, &device)
                .map_err(prep)?;
            match model_type.as_str() {
                "qwen2" => {
                    let cfg: qwen2::Config =
                        serde_json::from_value(config.clone()).map_err(parse)?;
                    Ok(Decoder::Qwen2(Box::new(
                        qwen2::ModelForCausalLM::new(&cfg, vb).map_err(prep)?,
                    )))
                }
                "llama" => {
                    let raw: llama::LlamaConfig =
                        serde_json::from_value(config.clone()).map_err(parse)?;
                    let cfg = raw.into_config(false);
                    check_llama_layers(&vb, &cfg)?;
                    let model = llama::Llama::load(vb, &cfg).map_err(prep)?;
                    // The cache precomputes rotary tables for every position; only
                    // the runtime's context bound is ever used.
                    let mut cache_cfg = cfg.clone();
                    cache_cfg.max_position_embeddings =
                        cfg.max_position_embeddings.min(MAX_CONTEXT);
                    let fresh =
                        llama::Cache::new(true, DType::F32, &cache_cfg, &device).map_err(prep)?;
                    Ok(Decoder::Llama {
                        model: Box::new(model),
                        cache: Box::new(fresh.clone()),
                        fresh: Box::new(fresh),
                    })
                }
                _ => {
                    let cfg: mistral::Config =
                        serde_json::from_value(config.clone()).map_err(parse)?;
                    Ok(Decoder::Mistral(Box::new(
                        mistral::Model::new(&cfg, vb).map_err(prep)?,
                    )))
                }
            }
        },
    ))
    .map_err(|_| GenerationRuntimeError::Prepare("model preparation panicked".into()))??;
    Ok(PreparedTextGenerator {
        runtime_contract_digest: content_digest.clone(),
        content_digest,
        provenance,
        runtime_id: CANDLE_TEXT_GENERATION_RUNTIME_ID,
        model_type,
        tokenizer,
        decoder: Mutex::new(decoder),
        eos,
        context: max_positions.min(MAX_CONTEXT),
        device,
    })
}

/// Prepares an admitted generation Pack (CPU).
pub fn prepare_text_generator(
    pack_dir: &Path,
    pack: &PackManifestV0,
) -> Result<PreparedTextGenerator, GenerationRuntimeError> {
    if !pack
        .runtime_requirements
        .split(';')
        .any(|r| r == CANDLE_TEXT_GENERATION_RUNTIME_ID)
    {
        return Err(GenerationRuntimeError::RuntimeNotAdmitted);
    }
    let weights = select_artifact(pack_dir, pack, PackArtifactKind::SafetensorsModel, None)?;
    let config = select_artifact(
        pack_dir,
        pack,
        PackArtifactKind::ModelMetadata,
        Some("config.json"),
    )?;
    let tokenizer = select_artifact(
        pack_dir,
        pack,
        PackArtifactKind::TokenizerMeta,
        Some("tokenizer.json"),
    )?;
    let provenance_bytes = select_artifact(
        pack_dir,
        pack,
        PackArtifactKind::ModelMetadata,
        Some("model.meta.json"),
    )?;
    let provenance: ModelSourceProvenance = serde_json::from_slice(&provenance_bytes)
        .map_err(|_| GenerationRuntimeError::InvalidProvenance)?;
    if provenance.runtime_family != CANDLE_TEXT_GENERATION_RUNTIME_ID {
        return Err(GenerationRuntimeError::RuntimeNotAdmitted);
    }
    let mut prepared = prepare_generator_from_bytes(
        pack.content_digest.clone(),
        provenance,
        &config,
        weights,
        &tokenizer,
        default_candle_device(),
    )?;
    prepared.runtime_contract_digest = crate::onnx_runtime::runtime_contract_digest(pack)
        .map_err(|_| GenerationRuntimeError::RuntimeNotAdmitted)?;
    Ok(prepared)
}

/// Prepares an admitted quantized GGUF text-generation Pack (Metal on macOS when available, else CPU).
pub fn prepare_gguf_text_generator(
    pack_dir: &Path,
    pack: &PackManifestV0,
) -> Result<PreparedTextGenerator, GenerationRuntimeError> {
    if !pack
        .runtime_requirements
        .split(';')
        .any(|r| r == CANDLE_GGUF_GENERATION_RUNTIME_ID)
    {
        return Err(GenerationRuntimeError::RuntimeNotAdmitted);
    }
    let gguf_bytes = select_artifact(pack_dir, pack, PackArtifactKind::GgufModel, None)?;
    let config = select_artifact(
        pack_dir,
        pack,
        PackArtifactKind::ModelMetadata,
        Some("config.json"),
    )?;
    let tokenizer = select_artifact(
        pack_dir,
        pack,
        PackArtifactKind::TokenizerMeta,
        Some("tokenizer.json"),
    )?;
    let provenance_bytes = select_artifact(
        pack_dir,
        pack,
        PackArtifactKind::ModelMetadata,
        Some("model.meta.json"),
    )?;
    let provenance: ModelSourceProvenance = serde_json::from_slice(&provenance_bytes)
        .map_err(|_| GenerationRuntimeError::InvalidProvenance)?;
    if provenance.runtime_family != CANDLE_GGUF_GENERATION_RUNTIME_ID {
        return Err(GenerationRuntimeError::RuntimeNotAdmitted);
    }
    let mut prepared = prepare_gguf_from_bytes(
        pack.content_digest.clone(),
        provenance,
        &config,
        gguf_bytes,
        &tokenizer,
        default_candle_device(),
    )?;
    prepared.runtime_contract_digest = crate::onnx_runtime::runtime_contract_digest(pack)
        .map_err(|_| GenerationRuntimeError::RuntimeNotAdmitted)?;
    Ok(prepared)
}

/// Prepares a quantized GGUF generator (`llama`, `qwen2`, or `phi3`) from verified bytes.
pub(crate) fn prepare_gguf_from_bytes(
    content_digest: DigestSha256,
    provenance: ModelSourceProvenance,
    config_bytes: &[u8],
    gguf_bytes: Vec<u8>,
    tokenizer_bytes: &[u8],
    device: Device,
) -> Result<PreparedTextGenerator, GenerationRuntimeError> {
    let config: Value = serde_json::from_slice(config_bytes)
        .map_err(|e| GenerationRuntimeError::InvalidConfig(e.to_string()))?;
    let model_type = config["model_type"]
        .as_str()
        .unwrap_or("llama")
        .to_ascii_lowercase();
    if !matches!(model_type.as_str(), "llama" | "qwen2" | "phi3") {
        return Err(GenerationRuntimeError::UnsupportedArchitecture(model_type));
    }
    let max_positions = config["max_position_embeddings"]
        .as_u64()
        .and_then(|v| usize::try_from(v).ok())
        .unwrap_or(512)
        .clamp(8, MAX_CONTEXT);
    let mut tokenizer =
        Tokenizer::from_bytes(tokenizer_bytes).map_err(|_| GenerationRuntimeError::Tokenizer)?;
    tokenizer.with_padding(None);
    tokenizer
        .with_truncation(None)
        .map_err(|_| GenerationRuntimeError::Tokenizer)?;
    let eos = eos_ids(&config);
    let arch = model_type.clone();
    let decoder = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
        || -> Result<Decoder, GenerationRuntimeError> {
            let mut cursor = Cursor::new(&gguf_bytes);
            let ct = gguf_file::Content::read(&mut cursor).map_err(prep)?;
            let heads = ct
                .metadata
                .get(&format!("{arch}.attention.head_count"))
                .and_then(|v| v.to_u32().ok())
                .ok_or_else(|| {
                    GenerationRuntimeError::InvalidConfig("GGUF head_count missing".into())
                })?;
            let blocks = ct
                .metadata
                .get(&format!("{arch}.block_count"))
                .and_then(|v| v.to_u32().ok())
                .ok_or_else(|| {
                    GenerationRuntimeError::InvalidConfig("GGUF block_count missing".into())
                })?;
            if heads == 0 || heads > 256 || blocks == 0 || blocks > 256 {
                return Err(GenerationRuntimeError::InvalidConfig(
                    "GGUF layer/head count out of bounds".into(),
                ));
            }
            match arch.as_str() {
                "llama" => {
                    let fresh = quantized_llama::ModelWeights::from_gguf(ct, &mut cursor, &device)
                        .map_err(prep)?;
                    Ok(Decoder::QuantizedLlama {
                        model: Box::new(fresh.clone()),
                        fresh: Box::new(fresh),
                    })
                }
                "qwen2" => {
                    let model = quantized_qwen2::ModelWeights::from_gguf(ct, &mut cursor, &device)
                        .map_err(prep)?;
                    Ok(Decoder::QuantizedQwen2 {
                        model: Box::new(model),
                        device: device.clone(),
                    })
                }
                "phi3" => {
                    let fresh =
                        quantized_phi3::ModelWeights::from_gguf(false, ct, &mut cursor, &device)
                            .map_err(prep)?;
                    Ok(Decoder::QuantizedPhi3 {
                        model: Box::new(fresh.clone()),
                        fresh: Box::new(fresh),
                    })
                }
                other => Err(GenerationRuntimeError::UnsupportedArchitecture(
                    other.to_owned(),
                )),
            }
        },
    ))
    .map_err(|_| GenerationRuntimeError::Prepare("GGUF preparation panicked".into()))??;
    Ok(PreparedTextGenerator {
        runtime_contract_digest: content_digest.clone(),
        content_digest,
        provenance,
        runtime_id: CANDLE_GGUF_GENERATION_RUNTIME_ID,
        model_type: format!("{model_type}_gguf"),
        tokenizer,
        decoder: Mutex::new(decoder),
        eos,
        context: max_positions.min(MAX_CONTEXT),
        device,
    })
}

impl PreparedTextGenerator {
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

    #[must_use]
    pub fn context_limit(&self) -> usize {
        self.context
    }

    /// Greedy generation of at most `max_new_tokens` tokens after `prompt`.
    pub fn generate(
        &self,
        pack_id: &OpaqueId,
        prompt: &str,
        max_new_tokens: usize,
    ) -> Result<RuntimeOutput, GenerationRuntimeError> {
        self.generate_cancellable(pack_id, prompt, max_new_tokens, &AtomicBool::new(false))
    }

    /// [`Self::generate`] that stops before the next token once `cancel` is
    /// set, returning [`GenerationRuntimeError::Cancelled`] (no partial
    /// output; the KV cache is reset either way).
    pub fn generate_cancellable(
        &self,
        pack_id: &OpaqueId,
        prompt: &str,
        max_new_tokens: usize,
        cancel: &AtomicBool,
    ) -> Result<RuntimeOutput, GenerationRuntimeError> {
        self.generate_with_options_cancellable(
            pack_id,
            prompt,
            GenerationOptions {
                max_new_tokens,
                ..GenerationOptions::default()
            },
            cancel,
        )
    }

    /// Bounded generation with optional deterministic seeded temperature/top-p sampling.
    pub fn generate_with_options(
        &self,
        pack_id: &OpaqueId,
        prompt: &str,
        options: GenerationOptions,
    ) -> Result<RuntimeOutput, GenerationRuntimeError> {
        self.generate_with_options_cancellable(pack_id, prompt, options, &AtomicBool::new(false))
    }

    pub fn generate_with_options_cancellable(
        &self,
        pack_id: &OpaqueId,
        prompt: &str,
        options: GenerationOptions,
        cancel: &AtomicBool,
    ) -> Result<RuntimeOutput, GenerationRuntimeError> {
        let max_new_tokens = options.max_new_tokens;
        if prompt.trim().is_empty() || prompt.len() > MAX_PROMPT_BYTES {
            return Err(GenerationRuntimeError::InputBound);
        }
        if !(1..=MAX_NEW_TOKENS).contains(&max_new_tokens) {
            return Err(GenerationRuntimeError::InvalidBudget);
        }
        if !options.temperature.is_finite()
            || options.temperature < 0.0
            || !options.top_p.is_finite()
            || options.top_p <= 0.0
            || options.top_p > 1.0
        {
            return Err(GenerationRuntimeError::InputBound);
        }
        let encoding = self
            .tokenizer
            .encode(prompt, true)
            .map_err(|_| GenerationRuntimeError::Tokenizer)?;
        let prompt_ids = encoding.get_ids().to_vec();
        if prompt_ids.is_empty() || prompt_ids.len() + max_new_tokens > self.context {
            return Err(GenerationRuntimeError::TooLong);
        }
        let mut decoder = self
            .decoder
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        decoder.clear()?;
        let decoded = self.decode_with_options(&mut decoder, &prompt_ids, options, cancel);
        let clear_res = decoder.clear();
        drop(decoder);
        clear_res?;
        let (generated, stop) = decoded?;
        let text = self
            .tokenizer
            .decode(&generated, true)
            .map_err(|_| GenerationRuntimeError::Tokenizer)?;
        let decoding_mode = if options.temperature > 0.0 {
            "sampled"
        } else {
            "greedy"
        };
        Ok(RuntimeOutput {
            proposal_payload: json!({
                "kind": "candle_text_generation_v1",
                "runtime": self.runtime_id,
                "model_type": self.model_type,
                "content_digest": self.content_digest.to_hex(),
                "source_kind": self.provenance.source_kind,
                "source_repository": self.provenance.repository,
                "source_revision": self.provenance.revision,
                "decoding": decoding_mode,
                "prompt_tokens": prompt_ids.len(),
                "generated_tokens": generated.len(),
                "max_new_tokens": max_new_tokens,
                "stop_reason": stop,
                "generated_text": text,
                "note": "Proposal/evaluation evidence only; never ClinicalAssertion",
            }),
            evidence_only: true,
            pack_id: pack_id.clone(),
        })
    }
}

fn sample_top_p(logits: &[f32], temperature: f64, top_p: f64, state: &mut u64) -> Option<u32> {
    if logits.is_empty() || !logits.iter().all(|v| v.is_finite()) {
        return None;
    }
    let inv_t = 1.0 / temperature.max(1e-6);
    let max_logit = logits
        .iter()
        .copied()
        .fold(f64::NEG_INFINITY, |acc, v| acc.max(f64::from(v) * inv_t));
    let mut probs: Vec<(usize, f64)> = logits
        .iter()
        .enumerate()
        .map(|(idx, &v)| (idx, ((f64::from(v) * inv_t) - max_logit).exp()))
        .collect();
    let sum: f64 = probs.iter().map(|(_, p)| *p).sum();
    if !(sum.is_finite() && sum > 0.0) {
        return None;
    }
    for (_, p) in &mut probs {
        *p /= sum;
    }
    probs.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let cutoff = if top_p > 0.0 && top_p < 1.0 {
        top_p
    } else {
        1.0
    };
    let mut cum = 0.0;
    let mut kept = Vec::new();
    for (idx, p) in probs {
        kept.push((idx, p));
        cum += p;
        if cum >= cutoff {
            break;
        }
    }
    let norm: f64 = kept.iter().map(|(_, p)| *p).sum();
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    let u = ((z >> 11) as f64) / ((1u64 << 53) as f64);
    let target = u * norm;
    let mut acc = 0.0;
    for (idx, p) in &kept {
        acc += *p;
        if acc >= target {
            return u32::try_from(*idx).ok();
        }
    }
    kept.last().and_then(|(idx, _)| u32::try_from(*idx).ok())
}

impl PreparedTextGenerator {
    fn decode_with_options(
        &self,
        decoder: &mut Decoder,
        prompt_ids: &[u32],
        options: GenerationOptions,
        cancel: &AtomicBool,
    ) -> Result<(Vec<u32>, StopReason), GenerationRuntimeError> {
        let exec = |_| GenerationRuntimeError::ModelExecution;
        let max_new_tokens = options.max_new_tokens;
        let mut generated: Vec<u32> = Vec::with_capacity(max_new_tokens);
        let mut input = prompt_ids.to_vec();
        let mut offset = 0;
        let mut rng_state = options.seed ^ 0xA076_1D64_78BD_642F;
        for _ in 0..max_new_tokens {
            if cancel.load(Ordering::Relaxed) {
                return Err(GenerationRuntimeError::Cancelled);
            }
            let ids = Tensor::new(input.as_slice(), &self.device)
                .and_then(|t| t.unsqueeze(0))
                .map_err(exec)?;
            let logits = decoder.forward(&ids, offset).map_err(exec)?;
            let next = if options.temperature > 0.0 {
                let raw = logits.to_vec1::<f32>().map_err(exec)?;
                sample_top_p(&raw, options.temperature, options.top_p, &mut rng_state)
                    .ok_or(GenerationRuntimeError::ModelExecution)?
            } else {
                logits
                    .argmax(D::Minus1)
                    .and_then(|t| t.to_scalar::<u32>())
                    .map_err(exec)?
            };
            offset += input.len();
            if self.eos.contains(&next) {
                return Ok((generated, StopReason::EndOfSequence));
            }
            generated.push(next);
            input = vec![next];
        }
        Ok((generated, StopReason::TokenBudget))
    }
}

/// Deterministic synthetic generation fixtures (random weights, synthetic
/// only) for this crate's and downstream tests. Never a real model.
#[cfg(any(test, feature = "synthetic-fixtures"))]
#[doc(hidden)]
pub mod fixtures {
    use candle_core::{DType, Device};
    use candle_nn::{VarBuilder, VarMap};
    use candle_transformers::models::{llama, mistral, qwen2};
    use serde_json::{Value, json};

    pub fn tiny_config(model_type: &str) -> Value {
        json!({
            "model_type": model_type,
            "vocab_size": 12, "hidden_size": 16, "intermediate_size": 32,
            "num_hidden_layers": 1, "num_attention_heads": 2, "num_key_value_heads": 1,
            "max_position_embeddings": 64, "sliding_window": 64, "max_window_layers": 1,
            "tie_word_embeddings": false, "rope_theta": 10000.0, "rms_norm_eps": 1e-6,
            "use_sliding_window": false, "hidden_act": "silu", "eos_token_id": 2
        })
    }

    pub fn tiny_tokenizer() -> String {
        let vocab = [
            "<pad>", "<s>", "</s>", "<unk>", "patient", "has", "fever", "and", "cough", "today",
            ".", "no",
        ];
        let vocab: serde_json::Map<String, Value> = vocab
            .iter()
            .enumerate()
            .map(|(i, t)| ((*t).to_owned(), json!(i)))
            .collect();
        json!({
            "version": "1.0", "truncation": null, "padding": null,
            "added_tokens": [
                {"id": 0, "content": "<pad>", "single_word": false, "lstrip": false, "rstrip": false, "normalized": false, "special": true},
                {"id": 1, "content": "<s>", "single_word": false, "lstrip": false, "rstrip": false, "normalized": false, "special": true},
                {"id": 2, "content": "</s>", "single_word": false, "lstrip": false, "rstrip": false, "normalized": false, "special": true}
            ],
            "normalizer": null,
            "pre_tokenizer": {"type": "WhitespaceSplit"},
            "post_processor": null,
            "decoder": {"type": "WordPiece", "prefix": "##", "cleanup": false},
            "model": {"type": "WordLevel", "vocab": vocab, "unk_token": "<unk>"}
        })
        .to_string()
    }

    pub fn tiny_weights(model_type: &str) -> Vec<u8> {
        let varmap = VarMap::new();
        let vb = VarBuilder::from_varmap(&varmap, DType::F32, &Device::Cpu);
        let config = tiny_config(model_type);
        if model_type == "qwen2" {
            let cfg: qwen2::Config = serde_json::from_value(config).unwrap();
            qwen2::ModelForCausalLM::new(&cfg, vb).unwrap();
        } else if model_type == "llama" {
            let cfg: llama::LlamaConfig = serde_json::from_value(config).unwrap();
            llama::Llama::load(vb, &cfg.into_config(false)).unwrap();
        } else {
            let cfg: mistral::Config = serde_json::from_value(config).unwrap();
            mistral::Model::new(&cfg, vb).unwrap();
        }
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "medscale-105-gen-{model_type}-{}-{}.safetensors",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        varmap.save(&path).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(path);
        bytes
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::{tiny_config, tiny_tokenizer, tiny_weights};
    use super::*;

    fn provenance() -> ModelSourceProvenance {
        serde_json::from_value(json!({
            "source_kind": "synthetic_fixture", "repository": "synthetic/tiny-generator",
            "revision": "0000000000000000000000000000000000000000",
            "original_file": "model.safetensors", "source_sha256": "0".repeat(64),
            "transform": "none", "fixed_sequence_length": 64, "task": "text-generation",
            "export_format": "safetensors", "runtime_family": CANDLE_TEXT_GENERATION_RUNTIME_ID,
            "license_id": "Apache-2.0", "upstream_rights_uri": "https://example.invalid/synthetic"
        }))
        .unwrap()
    }

    fn generator(model_type: &str) -> PreparedTextGenerator {
        prepare_generator_from_bytes(
            DigestSha256::of(model_type.as_bytes()),
            provenance(),
            tiny_config(model_type).to_string().as_bytes(),
            tiny_weights(model_type),
            tiny_tokenizer().as_bytes(),
            Device::Cpu,
        )
        .unwrap()
    }

    #[test]
    fn generation_is_greedy_bounded_and_deterministic() {
        for model_type in GENERATION_ARCHITECTURES {
            let g = generator(model_type);
            let pid = OpaqueId::new("p");
            let out = g.generate(&pid, "patient has fever", 8).unwrap();
            let p = &out.proposal_payload;
            assert!(out.evidence_only);
            assert_eq!(p["kind"], "candle_text_generation_v1");
            assert_eq!(p["model_type"], *model_type);
            assert_eq!(p["prompt_tokens"], 3);
            let n = p["generated_tokens"].as_u64().unwrap();
            assert!(n <= 8, "{model_type}");
            match p["stop_reason"].as_str().unwrap() {
                "token_budget" => assert_eq!(n, 8),
                "end_of_sequence" => assert!(n < 8),
                other => panic!("{other}"),
            }
            // Greedy decoding with a reset cache: identical on repeat.
            assert_eq!(g.generate(&pid, "patient has fever", 8).unwrap(), out);
        }
    }

    #[test]
    fn cancellation_stops_generation_and_leaves_the_generator_usable() {
        for model_type in GENERATION_ARCHITECTURES {
            let g = generator(model_type);
            let pid = OpaqueId::new("p");
            let before = g.generate(&pid, "patient has fever", 8).unwrap();
            let cancelled = AtomicBool::new(true);
            assert!(matches!(
                g.generate_cancellable(&pid, "patient has fever", 8, &cancelled),
                Err(GenerationRuntimeError::Cancelled)
            ));
            // The cache was reset: the next call equals the one before.
            assert_eq!(g.generate(&pid, "patient has fever", 8).unwrap(), before);
        }
    }

    #[test]
    fn llama_checkpoints_missing_layer_tensors_are_refused_without_a_panic() {
        let mut tensors =
            candle_core::safetensors::load_buffer(&tiny_weights("llama"), &Device::Cpu).unwrap();
        tensors.remove("model.layers.0.mlp.down_proj.weight");
        let path = std::env::temp_dir().join(format!(
            "medscale-105-llama-missing-{}.safetensors",
            std::process::id()
        ));
        candle_core::safetensors::save(&tensors, &path).unwrap();
        let weights = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(path);
        let err = prepare_generator_from_bytes(
            DigestSha256::of(b"llama"),
            provenance(),
            tiny_config("llama").to_string().as_bytes(),
            weights,
            tiny_tokenizer().as_bytes(),
            Device::Cpu,
        )
        .unwrap_err();
        assert!(matches!(err, GenerationRuntimeError::Prepare(_)), "{err}");
    }

    #[test]
    fn bounds_and_unknown_architectures_are_refused() {
        let g = generator("qwen2");
        let pid = OpaqueId::new("p");
        assert!(matches!(
            g.generate(&pid, "  ", 4),
            Err(GenerationRuntimeError::InputBound)
        ));
        assert!(matches!(
            g.generate(&pid, &"a".repeat(MAX_PROMPT_BYTES + 1), 4),
            Err(GenerationRuntimeError::InputBound)
        ));
        assert!(matches!(
            g.generate(&pid, "fever", 0),
            Err(GenerationRuntimeError::InvalidBudget)
        ));
        assert!(matches!(
            g.generate(&pid, "fever", MAX_NEW_TOKENS + 1),
            Err(GenerationRuntimeError::InvalidBudget)
        ));
        // 60 prompt tokens + 8 > the 64-position context.
        assert!(matches!(
            g.generate(&pid, &"fever ".repeat(60), 8),
            Err(GenerationRuntimeError::TooLong)
        ));
        let mut gpt2 = tiny_config("qwen2");
        gpt2["model_type"] = json!("gpt2");
        let err = prepare_generator_from_bytes(
            DigestSha256::of(b"x"),
            provenance(),
            gpt2.to_string().as_bytes(),
            Vec::new(),
            tiny_tokenizer().as_bytes(),
            Device::Cpu,
        )
        .unwrap_err();
        assert!(matches!(
            err,
            GenerationRuntimeError::UnsupportedArchitecture(_)
        ));
        assert_eq!(eos_ids(&json!({"eos_token_id": [2, 7]})), [2, 7]);
        assert!(eos_ids(&json!({})).is_empty());
    }

    #[test]
    fn gguf_quantized_generation_runs_deterministically_and_cancels() {
        use candle_core::quantized::{GgmlDType, QTensor, gguf_file};
        let vocab = 12usize;
        let emb = 32usize;
        let inter = 32usize;
        let heads = 2u32;
        let head_dim = emb / heads as usize;
        let dev = Device::Cpu;
        let zeros = |r: usize, c: usize, dt: GgmlDType| -> QTensor {
            let t = Tensor::zeros((r, c), DType::F32, &dev).unwrap();
            QTensor::quantize(&t, dt).unwrap()
        };
        let ones1d = Tensor::ones(emb, DType::F32, &dev).unwrap();
        let q_norm = QTensor::quantize(&ones1d, GgmlDType::F32).unwrap();
        let q_embd = zeros(vocab, emb, GgmlDType::Q8_0);
        let q_proj = zeros(emb, emb, GgmlDType::Q8_0);
        let q_mlp = zeros(inter, emb, GgmlDType::Q8_0);
        let q_down = zeros(emb, inter, GgmlDType::Q8_0);

        let v_heads = gguf_file::Value::U32(heads);
        let v_kv = gguf_file::Value::U32(heads);
        let v_blocks = gguf_file::Value::U32(1);
        let v_emb = gguf_file::Value::U32(emb as u32);
        let v_rope = gguf_file::Value::U32(head_dim as u32);
        let v_eps = gguf_file::Value::F32(1e-5);
        let metadata: [(&str, &gguf_file::Value); 6] = [
            ("llama.attention.head_count", &v_heads),
            ("llama.attention.head_count_kv", &v_kv),
            ("llama.block_count", &v_blocks),
            ("llama.embedding_length", &v_emb),
            ("llama.rope.dimension_count", &v_rope),
            ("llama.attention.layer_norm_rms_epsilon", &v_eps),
        ];
        let tensors: [(&str, &QTensor); 11] = [
            ("token_embd.weight", &q_embd),
            ("output_norm.weight", &q_norm),
            ("blk.0.attn_q.weight", &q_proj),
            ("blk.0.attn_k.weight", &q_proj),
            ("blk.0.attn_v.weight", &q_proj),
            ("blk.0.attn_output.weight", &q_proj),
            ("blk.0.ffn_gate.weight", &q_mlp),
            ("blk.0.ffn_down.weight", &q_down),
            ("blk.0.ffn_up.weight", &q_mlp),
            ("blk.0.attn_norm.weight", &q_norm),
            ("blk.0.ffn_norm.weight", &q_norm),
        ];
        let mut cursor = Cursor::new(Vec::<u8>::new());
        gguf_file::write(&mut cursor, &metadata, &tensors).unwrap();
        let gguf_bytes = cursor.into_inner();

        let g = prepare_gguf_from_bytes(
            DigestSha256::of(b"tiny-gguf"),
            provenance(),
            tiny_config("llama").to_string().as_bytes(),
            gguf_bytes,
            tiny_tokenizer().as_bytes(),
            Device::Cpu,
        )
        .unwrap();
        let pid = OpaqueId::new("gguf-pack");
        let first = g.generate(&pid, "patient has fever", 4).unwrap();
        assert!(first.evidence_only);
        assert_eq!(
            first.proposal_payload["runtime"],
            CANDLE_GGUF_GENERATION_RUNTIME_ID
        );
        assert_eq!(first, g.generate(&pid, "patient has fever", 4).unwrap());
        let bad_temp = g
            .generate_with_options(
                &pid,
                "patient has fever",
                GenerationOptions {
                    max_new_tokens: 4,
                    temperature: f64::NAN,
                    top_p: 0.9,
                    seed: 42,
                },
            )
            .unwrap_err();
        assert!(matches!(bad_temp, GenerationRuntimeError::InputBound));
        let sampled = g
            .generate_with_options(
                &pid,
                "patient has fever",
                GenerationOptions {
                    max_new_tokens: 4,
                    temperature: 0.8,
                    top_p: 0.9,
                    seed: 42,
                },
            )
            .unwrap();
        assert_eq!(sampled.proposal_payload["decoding"], "sampled");
        let err = g
            .generate_cancellable(&pid, "patient has fever", 4, &AtomicBool::new(true))
            .unwrap_err();
        assert!(matches!(err, GenerationRuntimeError::Cancelled));
    }

    #[test]
    fn gguf_quantized_qwen2_and_phi3_run_deterministically() {
        use candle_core::quantized::{GgmlDType, QTensor, gguf_file};
        let vocab = 12usize;
        let emb = 32usize;
        let inter = 32usize;
        let heads = 2u32;
        let head_dim = emb / heads as usize;
        let dev = Device::Cpu;
        let zeros = |r: usize, c: usize, dt: GgmlDType| -> QTensor {
            let t = Tensor::zeros((r, c), DType::F32, &dev).unwrap();
            QTensor::quantize(&t, dt).unwrap()
        };
        let ones1d = Tensor::ones(emb, DType::F32, &dev).unwrap();
        let q_norm = QTensor::quantize(&ones1d, GgmlDType::F32).unwrap();
        let q_bias = QTensor::quantize(
            &Tensor::zeros(emb, DType::F32, &dev).unwrap(),
            GgmlDType::F32,
        )
        .unwrap();
        let q_embd = zeros(vocab, emb, GgmlDType::Q8_0);
        let q_proj = zeros(emb, emb, GgmlDType::Q8_0);
        let q_mlp = zeros(inter, emb, GgmlDType::Q8_0);
        let q_down = zeros(emb, inter, GgmlDType::Q8_0);
        let q_qkv = zeros(emb * 3, emb, GgmlDType::Q8_0);
        let q_phi_up = zeros(inter * 2, emb, GgmlDType::Q8_0);

        let v_heads = gguf_file::Value::U32(heads);
        let v_kv = gguf_file::Value::U32(heads);
        let v_blocks = gguf_file::Value::U32(1);
        let v_emb = gguf_file::Value::U32(emb as u32);
        let v_ctx = gguf_file::Value::U32(64);
        let v_ffn = gguf_file::Value::U32(inter as u32);
        let v_rope = gguf_file::Value::U32(head_dim as u32);
        let v_eps = gguf_file::Value::F32(1e-5);

        let qwen_meta: [(&str, &gguf_file::Value); 6] = [
            ("qwen2.attention.head_count", &v_heads),
            ("qwen2.attention.head_count_kv", &v_kv),
            ("qwen2.block_count", &v_blocks),
            ("qwen2.embedding_length", &v_emb),
            ("qwen2.context_length", &v_ctx),
            ("qwen2.attention.layer_norm_rms_epsilon", &v_eps),
        ];
        let qwen_tensors: [(&str, &QTensor); 14] = [
            ("token_embd.weight", &q_embd),
            ("output_norm.weight", &q_norm),
            ("blk.0.attn_q.weight", &q_proj),
            ("blk.0.attn_k.weight", &q_proj),
            ("blk.0.attn_v.weight", &q_proj),
            ("blk.0.attn_q.bias", &q_bias),
            ("blk.0.attn_k.bias", &q_bias),
            ("blk.0.attn_v.bias", &q_bias),
            ("blk.0.attn_output.weight", &q_proj),
            ("blk.0.ffn_gate.weight", &q_mlp),
            ("blk.0.ffn_down.weight", &q_down),
            ("blk.0.ffn_up.weight", &q_mlp),
            ("blk.0.attn_norm.weight", &q_norm),
            ("blk.0.ffn_norm.weight", &q_norm),
        ];
        let mut qwen_cur = Cursor::new(Vec::<u8>::new());
        gguf_file::write(&mut qwen_cur, &qwen_meta, &qwen_tensors).unwrap();
        let qwen_gen = prepare_gguf_from_bytes(
            DigestSha256::of(b"tiny-qwen2-gguf"),
            provenance(),
            tiny_config("qwen2").to_string().as_bytes(),
            qwen_cur.into_inner(),
            tiny_tokenizer().as_bytes(),
            Device::Cpu,
        )
        .unwrap();
        let pid = OpaqueId::new("qwen2-gguf-pack");
        let out_q1 = qwen_gen.generate(&pid, "patient has fever", 3).unwrap();
        assert_eq!(out_q1.proposal_payload["model_type"], "qwen2_gguf");
        assert_eq!(
            out_q1,
            qwen_gen.generate(&pid, "patient has fever", 3).unwrap()
        );

        let phi_meta: [(&str, &gguf_file::Value); 8] = [
            ("phi3.attention.head_count", &v_heads),
            ("phi3.attention.head_count_kv", &v_kv),
            ("phi3.block_count", &v_blocks),
            ("phi3.embedding_length", &v_emb),
            ("phi3.context_length", &v_ctx),
            ("phi3.feed_forward_length", &v_ffn),
            ("phi3.rope.dimension_count", &v_rope),
            ("phi3.attention.layer_norm_rms_epsilon", &v_eps),
        ];
        let phi_tensors: [(&str, &QTensor); 9] = [
            ("token_embd.weight", &q_embd),
            ("output_norm.weight", &q_norm),
            ("output.weight", &q_embd),
            ("blk.0.attn_qkv.weight", &q_qkv),
            ("blk.0.attn_output.weight", &q_proj),
            ("blk.0.ffn_up.weight", &q_phi_up),
            ("blk.0.ffn_down.weight", &q_down),
            ("blk.0.attn_norm.weight", &q_norm),
            ("blk.0.ffn_norm.weight", &q_norm),
        ];
        let mut phi_cur = Cursor::new(Vec::<u8>::new());
        gguf_file::write(&mut phi_cur, &phi_meta, &phi_tensors).unwrap();
        let phi_gen = prepare_gguf_from_bytes(
            DigestSha256::of(b"tiny-phi3-gguf"),
            provenance(),
            tiny_config("phi3").to_string().as_bytes(),
            phi_cur.into_inner(),
            tiny_tokenizer().as_bytes(),
            Device::Cpu,
        )
        .unwrap();
        let pid_phi = OpaqueId::new("phi3-gguf-pack");
        let out_p1 = phi_gen.generate(&pid_phi, "patient has fever", 3).unwrap();
        assert_eq!(out_p1.proposal_payload["model_type"], "phi3_gguf");
        assert_eq!(
            out_p1,
            phi_gen.generate(&pid_phi, "patient has fever", 3).unwrap()
        );
    }
}
