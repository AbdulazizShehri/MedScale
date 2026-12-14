//! Bounded local encoder-decoder seq2seq generation on candle T5 (Wave C).
//!
//! Runs T5 conditional generation checkpoints (`config.json` `model_type == "t5"`)
//! from data-only safetensors inside an admitted signed Pack. Decoding is greedy,
//! bounded by token budget and context limit, cooperatively cancellable via
//! `AtomicBool`, and outputs proposal/evaluation evidence only.

use std::fmt;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use candle_core::{D, DType, Device, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::t5;
use medscale_contracts::objects::{DigestSha256, OpaqueId};
use medscale_contracts::packs::{ModelSourceProvenance, PackArtifactKind, PackManifestV0};
use serde_json::{Value, json};
use thiserror::Error;
use tokenizers::Tokenizer;

use crate::RuntimeOutput;
use crate::generation_runtime::StopReason;
use crate::onnx_runtime::{OnnxRuntimeError, select_artifact};

/// Runtime id declared by T5 seq2seq Packs.
pub const CANDLE_SEQ2SEQ_T5_RUNTIME_ID: &str = "candle_seq2seq_t5_v1";
const MAX_PROMPT_BYTES: usize = 16_384;
/// Largest number of tokens one seq2seq call may generate.
pub const MAX_SEQ2SEQ_NEW_TOKENS: usize = 256;
const MAX_SEQ2SEQ_INPUT_TOKENS: usize = 1_024;

#[derive(Debug, Error)]
pub enum Seq2SeqRuntimeError {
    #[error("pack runtime requirement does not admit the candle T5 seq2seq runtime")]
    RuntimeNotAdmitted,
    #[error("artifact: {0}")]
    Artifact(#[from] OnnxRuntimeError),
    #[error("config.json is invalid: {0}")]
    InvalidConfig(String),
    #[error("model_type {0:?} is not supported by the T5 seq2seq runtime")]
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
    #[error("max_new_tokens must be between 1 and {MAX_SEQ2SEQ_NEW_TOKENS}")]
    InvalidBudget,
    #[error("prompt exceeds the seq2seq input token limit")]
    TooLong,
    #[error("seq2seq generation cancelled by the caller")]
    Cancelled,
}

fn prep(e: impl fmt::Display) -> Seq2SeqRuntimeError {
    Seq2SeqRuntimeError::Prepare(format!("{e}").chars().take(600).collect())
}

/// Prepared local candle T5 conditional generator.
pub struct PreparedT5ConditionalGenerator {
    content_digest: DigestSha256,
    runtime_contract_digest: DigestSha256,
    provenance: ModelSourceProvenance,
    tokenizer: Tokenizer,
    model: Mutex<t5::T5ForConditionalGeneration>,
    decoder_start_token_id: u32,
    eos_token_id: u32,
    device: Device,
}

impl fmt::Debug for PreparedT5ConditionalGenerator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PreparedT5ConditionalGenerator")
            .field("content_digest", &self.content_digest)
            .field("decoder_start_token_id", &self.decoder_start_token_id)
            .field("eos_token_id", &self.eos_token_id)
            .finish_non_exhaustive()
    }
}

/// Prepares a verified local Pack declaring [`CANDLE_SEQ2SEQ_T5_RUNTIME_ID`].
pub fn prepare_t5_conditional_generator(
    pack_dir: &Path,
    pack: &PackManifestV0,
) -> Result<PreparedT5ConditionalGenerator, Seq2SeqRuntimeError> {
    let declared = pack
        .runtime_requirements
        .split(';')
        .any(|r| r == CANDLE_SEQ2SEQ_T5_RUNTIME_ID);
    if !declared {
        return Err(Seq2SeqRuntimeError::RuntimeNotAdmitted);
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
    let provenance_bytes = select_artifact(
        pack_dir,
        pack,
        PackArtifactKind::ModelMetadata,
        Some("model.meta.json"),
    )?;
    let provenance: ModelSourceProvenance = serde_json::from_slice(&provenance_bytes)
        .map_err(|_| Seq2SeqRuntimeError::InvalidProvenance)?;
    if provenance.runtime_family != CANDLE_SEQ2SEQ_T5_RUNTIME_ID {
        return Err(Seq2SeqRuntimeError::RuntimeNotAdmitted);
    }
    let mut prepared = prepare_t5_from_bytes(
        pack.content_digest.clone(),
        provenance,
        &config_bytes,
        weights,
        &tokenizer_bytes,
    )?;
    prepared.runtime_contract_digest = crate::onnx_runtime::runtime_contract_digest(pack)
        .map_err(|_| Seq2SeqRuntimeError::RuntimeNotAdmitted)?;
    Ok(prepared)
}

pub(crate) fn prepare_t5_from_bytes(
    content_digest: DigestSha256,
    provenance: ModelSourceProvenance,
    config_bytes: &[u8],
    weights: Vec<u8>,
    tokenizer_bytes: &[u8],
) -> Result<PreparedT5ConditionalGenerator, Seq2SeqRuntimeError> {
    let raw: Value = serde_json::from_slice(config_bytes)
        .map_err(|e| Seq2SeqRuntimeError::InvalidConfig(e.to_string()))?;
    let model_type = raw["model_type"]
        .as_str()
        .unwrap_or("t5")
        .to_ascii_lowercase();
    if model_type != "t5" && model_type != "mt5" && model_type != "flan-t5" {
        return Err(Seq2SeqRuntimeError::UnsupportedArchitecture(model_type));
    }
    let mut cfg: t5::Config = serde_json::from_value(raw)
        .map_err(|e| Seq2SeqRuntimeError::InvalidConfig(e.to_string()))?;
    if cfg.vocab_size == 0
        || cfg.vocab_size > 512_000
        || cfg.d_model == 0
        || cfg.d_model > 8_192
        || cfg.num_layers == 0
        || cfg.num_layers > 64
        || cfg.num_heads == 0
    {
        return Err(Seq2SeqRuntimeError::InvalidConfig(
            "T5 dimensions out of bounds".into(),
        ));
    }
    cfg.is_encoder_decoder = true;
    cfg.use_cache = true;
    let decoder_start_token_id =
        u32::try_from(cfg.decoder_start_token_id.unwrap_or(cfg.pad_token_id)).map_err(|_| {
            Seq2SeqRuntimeError::InvalidConfig("decoder_start_token_id overflow".into())
        })?;
    let eos_token_id = u32::try_from(cfg.eos_token_id)
        .map_err(|_| Seq2SeqRuntimeError::InvalidConfig("eos_token_id overflow".into()))?;

    let mut tokenizer =
        Tokenizer::from_bytes(tokenizer_bytes).map_err(|_| Seq2SeqRuntimeError::Tokenizer)?;
    tokenizer.with_padding(None);
    tokenizer
        .with_truncation(None)
        .map_err(|_| Seq2SeqRuntimeError::Tokenizer)?;

    #[cfg(target_os = "macos")]
    let device = Device::new_metal(0).unwrap_or(Device::Cpu);
    #[cfg(not(target_os = "macos"))]
    let device = Device::Cpu;
    let vb = VarBuilder::from_buffered_safetensors(weights, DType::F32, &device).map_err(prep)?;
    let model = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        t5::T5ForConditionalGeneration::load(vb, &cfg)
    }))
    .map_err(|_| Seq2SeqRuntimeError::Prepare("candle T5 load panicked".into()))?
    .map_err(prep)?;

    Ok(PreparedT5ConditionalGenerator {
        runtime_contract_digest: content_digest.clone(),
        content_digest,
        provenance,
        tokenizer,
        model: Mutex::new(model),
        decoder_start_token_id,
        eos_token_id,
        device,
    })
}

impl PreparedT5ConditionalGenerator {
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

    pub fn generate(
        &self,
        pack_id: &OpaqueId,
        prompt: &str,
        max_new_tokens: usize,
    ) -> Result<RuntimeOutput, Seq2SeqRuntimeError> {
        self.generate_cancellable(pack_id, prompt, max_new_tokens, &AtomicBool::new(false))
    }

    pub fn generate_cancellable(
        &self,
        pack_id: &OpaqueId,
        prompt: &str,
        max_new_tokens: usize,
        cancel: &AtomicBool,
    ) -> Result<RuntimeOutput, Seq2SeqRuntimeError> {
        if prompt.trim().is_empty() || prompt.len() > MAX_PROMPT_BYTES {
            return Err(Seq2SeqRuntimeError::InputBound);
        }
        if !(1..=MAX_SEQ2SEQ_NEW_TOKENS).contains(&max_new_tokens) {
            return Err(Seq2SeqRuntimeError::InvalidBudget);
        }
        let encoding = self
            .tokenizer
            .encode(prompt, true)
            .map_err(|_| Seq2SeqRuntimeError::Tokenizer)?;
        let prompt_ids = encoding.get_ids();
        if prompt_ids.is_empty() || prompt_ids.len() > MAX_SEQ2SEQ_INPUT_TOKENS {
            return Err(Seq2SeqRuntimeError::TooLong);
        }
        if cancel.load(Ordering::Relaxed) {
            return Err(Seq2SeqRuntimeError::Cancelled);
        }

        let mut model = self
            .model
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        model.clear_kv_cache();
        let exec = |_| Seq2SeqRuntimeError::ModelExecution;
        let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            (|| -> Result<(Vec<u32>, StopReason), Seq2SeqRuntimeError> {
                let input_ids = Tensor::new(prompt_ids, &self.device)
                    .and_then(|t| t.unsqueeze(0))
                    .map_err(exec)?;
                let encoder_output = model.encode(&input_ids).map_err(exec)?;
                let mut decoder_tokens = vec![self.decoder_start_token_id];
                let mut generated = Vec::with_capacity(max_new_tokens);
                for step in 0..max_new_tokens {
                    if cancel.load(Ordering::Relaxed) {
                        return Err(Seq2SeqRuntimeError::Cancelled);
                    }
                    let step_slice = if step == 0 {
                        &decoder_tokens[..]
                    } else {
                        &decoder_tokens[decoder_tokens.len() - 1..]
                    };
                    let dec_in = Tensor::new(step_slice, &self.device)
                        .and_then(|t| t.unsqueeze(0))
                        .map_err(exec)?;
                    let logits = model.decode(&dec_in, &encoder_output).map_err(exec)?;
                    let next = logits
                        .squeeze(0)
                        .and_then(|t| t.argmax(D::Minus1))
                        .and_then(|t| t.to_scalar::<u32>())
                        .map_err(exec)?;
                    if next == self.eos_token_id {
                        return Ok((generated, StopReason::EndOfSequence));
                    }
                    decoder_tokens.push(next);
                    generated.push(next);
                }
                Ok((generated, StopReason::TokenBudget))
            })()
        }))
        .unwrap_or(Err(Seq2SeqRuntimeError::ModelExecution));
        model.clear_kv_cache();
        drop(model);

        let (generated, stop) = run?;
        let text = self
            .tokenizer
            .decode(&generated, true)
            .map_err(|_| Seq2SeqRuntimeError::Tokenizer)?;
        Ok(RuntimeOutput {
            proposal_payload: json!({
                "kind": "candle_seq2seq_t5_v1",
                "runtime": CANDLE_SEQ2SEQ_T5_RUNTIME_ID,
                "model_type": "t5",
                "content_digest": self.content_digest.to_hex(),
                "source_kind": self.provenance.source_kind,
                "source_repository": self.provenance.repository,
                "source_revision": self.provenance.revision,
                "decoding": "greedy",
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

#[cfg(feature = "synthetic-fixtures")]
#[doc(hidden)]
pub mod fixtures {
    use candle_core::{DType, Device};
    use candle_nn::{VarBuilder, VarMap};
    use candle_transformers::models::t5;
    use serde_json::{Value, json};
    use std::sync::atomic::{AtomicU64, Ordering};

    pub use crate::generation_runtime::fixtures::tiny_tokenizer;

    #[must_use]
    pub fn tiny_t5_config() -> Value {
        json!({
            "model_type": "t5",
            "vocab_size": 12,
            "d_model": 8,
            "d_kv": 4,
            "d_ff": 16,
            "num_layers": 1,
            "num_decoder_layers": 1,
            "num_heads": 2,
            "relative_attention_num_buckets": 4,
            "relative_attention_max_distance": 16,
            "dropout_rate": 0.0,
            "layer_norm_epsilon": 1e-6,
            "initializer_factor": 1.0,
            "feed_forward_proj": "relu",
            "tie_word_embeddings": true,
            "is_encoder_decoder": true,
            "use_cache": true,
            "pad_token_id": 0,
            "eos_token_id": 2,
            "decoder_start_token_id": 0
        })
    }

    #[must_use]
    pub fn tiny_t5_weights(config: &Value) -> Vec<u8> {
        let varmap = VarMap::new();
        let vb = VarBuilder::from_varmap(&varmap, DType::F32, &Device::Cpu);
        let cfg: t5::Config = serde_json::from_value(config.clone()).unwrap();
        t5::T5ForConditionalGeneration::load(vb, &cfg).unwrap();
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "medscale-wavee-t5-{}-{}.safetensors",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        varmap.save(&path).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(path);
        bytes
    }
}

#[cfg(test)]
mod tests {
    use candle_nn::VarMap;

    use super::*;
    use crate::generation_runtime::fixtures::tiny_tokenizer;

    fn tiny_t5_config() -> Value {
        json!({
            "model_type": "t5",
            "vocab_size": 12,
            "d_model": 8,
            "d_kv": 4,
            "d_ff": 16,
            "num_layers": 1,
            "num_decoder_layers": 1,
            "num_heads": 2,
            "relative_attention_num_buckets": 4,
            "relative_attention_max_distance": 16,
            "dropout_rate": 0.0,
            "layer_norm_epsilon": 1e-6,
            "initializer_factor": 1.0,
            "feed_forward_proj": "relu",
            "tie_word_embeddings": true,
            "is_encoder_decoder": true,
            "use_cache": true,
            "pad_token_id": 0,
            "eos_token_id": 2,
            "decoder_start_token_id": 0
        })
    }

    fn tiny_t5_weights(config: &Value) -> Vec<u8> {
        let varmap = VarMap::new();
        let vb = VarBuilder::from_varmap(&varmap, DType::F32, &Device::Cpu);
        let cfg: t5::Config = serde_json::from_value(config.clone()).unwrap();
        t5::T5ForConditionalGeneration::load(vb, &cfg).unwrap();
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "medscale-wavec-t5-{}-{}.safetensors",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        varmap.save(&path).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(path);
        bytes
    }

    #[test]
    fn t5_seq2seq_generates_bounded_output_and_cancels() {
        let config = tiny_t5_config();
        let weights = tiny_t5_weights(&config);
        let provenance: ModelSourceProvenance = serde_json::from_value(json!({
            "source_kind": "synthetic_fixture",
            "repository": "synthetic/tiny-t5",
            "revision": "0".repeat(40),
            "original_file": "model.safetensors",
            "source_sha256": "0".repeat(64),
            "transform": "none",
            "fixed_sequence_length": 64,
            "task": "text2text-generation",
            "export_format": "safetensors",
            "runtime_family": CANDLE_SEQ2SEQ_T5_RUNTIME_ID,
            "license_id": "Apache-2.0",
            "upstream_rights_uri": "https://example.invalid/synthetic"
        }))
        .unwrap();
        let prepared = prepare_t5_from_bytes(
            DigestSha256::of(b"tiny-t5"),
            provenance,
            config.to_string().as_bytes(),
            weights,
            tiny_tokenizer().as_bytes(),
        )
        .unwrap();
        let pid = OpaqueId::new("t5-pack");
        let out = prepared.generate(&pid, "patient has fever", 4).unwrap();
        assert!(out.evidence_only);
        assert_eq!(out.proposal_payload["kind"], "candle_seq2seq_t5_v1");

        let cancelled = AtomicBool::new(true);
        let err = prepared
            .generate_cancellable(&pid, "patient has fever", 4, &cancelled)
            .unwrap_err();
        assert!(matches!(err, Seq2SeqRuntimeError::Cancelled));
    }
}
