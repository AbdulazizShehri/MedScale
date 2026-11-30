//! Runtime selection for admitted token-classification Packs (Spec 104).
//!
//! A Pack declares its runtime in `runtime_requirements`. Callers that run a
//! Pack once (for example MedAgent / Model Fleet lanes) use
//! [`evaluate_admitted_pack`], which dispatches to the tract ONNX runtime
//! (Spec 069/103) or the candle safetensors runtime (Spec 104). Nothing is
//! selected by guessing from file names: an unknown declaration is refused.

use std::path::Path;

use medscale_contracts::packs::{ModelSourceProvenance, PackManifestV0};

use crate::RuntimeOutput;
use crate::asr_runtime::{CANDLE_WHISPER_ASR_RUNTIME_ID, prepare_whisper_asr};
use crate::candle_runtime::{
    CANDLE_SEQUENCE_CLASSIFIER_RUNTIME_ID, CANDLE_TOKEN_CLASSIFIER_RUNTIME_ID, CandleRunOptions,
    prepare_candle_sequence_classifier, prepare_candle_token_classifier,
};
use crate::generation_runtime::{
    CANDLE_GGUF_GENERATION_RUNTIME_ID, CANDLE_TEXT_GENERATION_RUNTIME_ID, MAX_NEW_TOKENS,
    prepare_gguf_text_generator, prepare_text_generator,
};
use crate::gliner_runtime::{
    GLINER_DEFAULT_THRESHOLD, GLINER_ZERO_SHOT_RUNTIME_ID, pack_is_gliner_span,
    prepare_gliner_span_model,
};
use crate::onnx_runtime::{
    ONNX_SEQUENCE_CLASSIFIER_RUNTIME_ID, ONNX_TOKEN_CLASSIFIER_RUNTIME_ID,
    OnnxSequenceClassifierRuntime, OnnxTokenClassifierRuntime,
};
use crate::seq2seq_runtime::{
    CANDLE_SEQ2SEQ_T5_RUNTIME_ID, MAX_SEQ2SEQ_NEW_TOKENS, prepare_t5_conditional_generator,
};

/// The runtime a Pack declares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackRuntimeKind {
    TractOnnx,
    TractOnnxSequence,
    CandleSafetensors,
    CandleSequence,
    CandleT5Seq2Seq,
    CandleTextGeneration,
    CandleGgufGeneration,
    GlinerZeroShot,
    CandleWhisperAsr,
}

impl PackRuntimeKind {
    #[must_use]
    pub const fn runtime_id(self) -> &'static str {
        match self {
            Self::TractOnnx => ONNX_TOKEN_CLASSIFIER_RUNTIME_ID,
            Self::TractOnnxSequence => ONNX_SEQUENCE_CLASSIFIER_RUNTIME_ID,
            Self::CandleSafetensors => CANDLE_TOKEN_CLASSIFIER_RUNTIME_ID,
            Self::CandleSequence => CANDLE_SEQUENCE_CLASSIFIER_RUNTIME_ID,
            Self::CandleT5Seq2Seq => CANDLE_SEQ2SEQ_T5_RUNTIME_ID,
            Self::CandleTextGeneration => CANDLE_TEXT_GENERATION_RUNTIME_ID,
            Self::CandleGgufGeneration => CANDLE_GGUF_GENERATION_RUNTIME_ID,
            Self::GlinerZeroShot => GLINER_ZERO_SHOT_RUNTIME_ID,
            Self::CandleWhisperAsr => CANDLE_WHISPER_ASR_RUNTIME_ID,
        }
    }
}

/// Reads the runtime declaration; exactly one known runtime must be declared.
pub fn pack_runtime_kind(manifest: &PackManifestV0) -> Option<PackRuntimeKind> {
    let declared = |id: &str| manifest.runtime_requirements.split(';').any(|r| r == id);
    let matches = [
        declared(ONNX_TOKEN_CLASSIFIER_RUNTIME_ID).then_some(PackRuntimeKind::TractOnnx),
        declared(ONNX_SEQUENCE_CLASSIFIER_RUNTIME_ID).then_some(PackRuntimeKind::TractOnnxSequence),
        declared(CANDLE_TOKEN_CLASSIFIER_RUNTIME_ID).then_some(PackRuntimeKind::CandleSafetensors),
        declared(CANDLE_SEQUENCE_CLASSIFIER_RUNTIME_ID).then_some(PackRuntimeKind::CandleSequence),
        declared(CANDLE_SEQ2SEQ_T5_RUNTIME_ID).then_some(PackRuntimeKind::CandleT5Seq2Seq),
        declared(CANDLE_TEXT_GENERATION_RUNTIME_ID)
            .then_some(PackRuntimeKind::CandleTextGeneration),
        declared(CANDLE_GGUF_GENERATION_RUNTIME_ID)
            .then_some(PackRuntimeKind::CandleGgufGeneration),
        declared(GLINER_ZERO_SHOT_RUNTIME_ID).then_some(PackRuntimeKind::GlinerZeroShot),
        declared(CANDLE_WHISPER_ASR_RUNTIME_ID).then_some(PackRuntimeKind::CandleWhisperAsr),
    ];
    let mut found = matches.into_iter().flatten();
    let first = found.next()?;
    if found.next().is_some() {
        return None;
    }
    Some(first)
}

/// One evaluation of an admitted Pack.
#[derive(Debug, Clone)]
pub struct PackEvaluation {
    pub output: RuntimeOutput,
    pub provenance: ModelSourceProvenance,
    pub runtime: PackRuntimeKind,
}

/// Prepares and runs an admitted Pack once with its declared runtime.
/// `max_tokens` bounds the tract static window or seq2seq generation budget;
/// the candle token-classification runtime runs whole documents through its own windowing.
pub fn evaluate_admitted_pack(
    pack_dir: &Path,
    manifest: &PackManifestV0,
    input: &str,
    max_tokens: usize,
) -> Result<PackEvaluation, String> {
    match pack_runtime_kind(manifest) {
        Some(PackRuntimeKind::TractOnnx) => {
            let runtime = OnnxTokenClassifierRuntime::new(max_tokens)
                .map_err(|e| format!("pack runtime configuration denied: {e}"))?;
            let evaluation = runtime
                .run(pack_dir, manifest, input)
                .map_err(|e| format!("pack runtime evaluation failed: {e}"))?;
            Ok(PackEvaluation {
                output: evaluation.output,
                provenance: evaluation.provenance,
                runtime: PackRuntimeKind::TractOnnx,
            })
        }
        Some(PackRuntimeKind::TractOnnxSequence) => {
            let runtime = OnnxSequenceClassifierRuntime::new(max_tokens)
                .map_err(|e| format!("pack runtime configuration denied: {e}"))?;
            let prepared = runtime
                .prepare(pack_dir, manifest)
                .map_err(|e| format!("pack runtime preparation failed: {e}"))?;
            let evaluation = prepared
                .run(&manifest.pack_id, input)
                .map_err(|e| format!("pack runtime evaluation failed: {e}"))?;
            Ok(PackEvaluation {
                output: evaluation.output,
                provenance: evaluation.provenance,
                runtime: PackRuntimeKind::TractOnnxSequence,
            })
        }
        Some(PackRuntimeKind::CandleSafetensors) => {
            if matches!(pack_is_gliner_span(pack_dir, manifest), Ok(true)) {
                let prepared = prepare_gliner_span_model(pack_dir, manifest)
                    .map_err(|e| format!("pack runtime preparation failed: {e}"))?;
                let output = prepared
                    .run(
                        &manifest.pack_id,
                        input,
                        &["person", "condition", "medication", "anatomy"],
                        GLINER_DEFAULT_THRESHOLD,
                    )
                    .map_err(|e| format!("pack runtime evaluation failed: {e}"))?;
                return Ok(PackEvaluation {
                    output,
                    provenance: prepared.provenance().clone(),
                    runtime: PackRuntimeKind::GlinerZeroShot,
                });
            }
            let prepared = prepare_candle_token_classifier(pack_dir, manifest)
                .map_err(|e| format!("pack runtime preparation failed: {e}"))?;
            let output = prepared
                .run_document(&manifest.pack_id, input, CandleRunOptions::default())
                .map_err(|e| format!("pack runtime evaluation failed: {e}"))?;
            Ok(PackEvaluation {
                output,
                provenance: prepared.provenance().clone(),
                runtime: PackRuntimeKind::CandleSafetensors,
            })
        }
        Some(PackRuntimeKind::CandleSequence) => {
            let prepared = prepare_candle_sequence_classifier(pack_dir, manifest)
                .map_err(|e| format!("pack runtime preparation failed: {e}"))?;
            let output = prepared
                .run(&manifest.pack_id, input)
                .map_err(|e| format!("pack runtime evaluation failed: {e}"))?;
            Ok(PackEvaluation {
                output,
                provenance: prepared.provenance().clone(),
                runtime: PackRuntimeKind::CandleSequence,
            })
        }
        Some(PackRuntimeKind::CandleT5Seq2Seq) => {
            let prepared = prepare_t5_conditional_generator(pack_dir, manifest)
                .map_err(|e| format!("pack runtime preparation failed: {e}"))?;
            let budget = max_tokens.clamp(1, MAX_SEQ2SEQ_NEW_TOKENS);
            let output = prepared
                .generate(&manifest.pack_id, input, budget)
                .map_err(|e| format!("pack runtime evaluation failed: {e}"))?;
            Ok(PackEvaluation {
                output,
                provenance: prepared.provenance().clone(),
                runtime: PackRuntimeKind::CandleT5Seq2Seq,
            })
        }
        Some(PackRuntimeKind::CandleTextGeneration) => {
            let prepared = prepare_text_generator(pack_dir, manifest)
                .map_err(|e| format!("pack runtime preparation failed: {e}"))?;
            let budget = max_tokens.clamp(1, MAX_NEW_TOKENS);
            let output = prepared
                .generate(&manifest.pack_id, input, budget)
                .map_err(|e| format!("pack runtime evaluation failed: {e}"))?;
            Ok(PackEvaluation {
                output,
                provenance: prepared.provenance().clone(),
                runtime: PackRuntimeKind::CandleTextGeneration,
            })
        }
        Some(PackRuntimeKind::CandleGgufGeneration) => {
            let prepared = prepare_gguf_text_generator(pack_dir, manifest)
                .map_err(|e| format!("pack runtime preparation failed: {e}"))?;
            let budget = max_tokens.clamp(1, MAX_NEW_TOKENS);
            let output = prepared
                .generate(&manifest.pack_id, input, budget)
                .map_err(|e| format!("pack runtime evaluation failed: {e}"))?;
            Ok(PackEvaluation {
                output,
                provenance: prepared.provenance().clone(),
                runtime: PackRuntimeKind::CandleGgufGeneration,
            })
        }
        Some(PackRuntimeKind::GlinerZeroShot) => {
            let prepared = prepare_gliner_span_model(pack_dir, manifest)
                .map_err(|e| format!("pack runtime preparation failed: {e}"))?;
            let output = prepared
                .run(
                    &manifest.pack_id,
                    input,
                    &["person", "condition", "medication", "anatomy"],
                    GLINER_DEFAULT_THRESHOLD,
                )
                .map_err(|e| format!("pack runtime evaluation failed: {e}"))?;
            Ok(PackEvaluation {
                output,
                provenance: prepared.provenance().clone(),
                runtime: PackRuntimeKind::GlinerZeroShot,
            })
        }
        Some(PackRuntimeKind::CandleWhisperAsr) => {
            let _prepared = prepare_whisper_asr(pack_dir, manifest)
                .map_err(|e| format!("pack runtime preparation failed: {e}"))?;
            Err(
                "candle Whisper ASR pack verified; supply 16 kHz PCM samples via transcribe_audio"
                    .to_owned(),
            )
        }
        None => Err("pack declares no single admitted runtime".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use medscale_contracts::objects::{DigestSha256, OpaqueId};
    use medscale_contracts::packs::PackPromotionState;

    use super::*;

    fn manifest_with_runtime(runtime_requirements: &str) -> PackManifestV0 {
        PackManifestV0 {
            pack_id: OpaqueId::new("test-pack"),
            version: "0.1.0".to_owned(),
            pack_epoch: 1,
            content_digest: DigestSha256::of(b"test-pack"),
            artifacts: Vec::new(),
            rights_uri: "https://example.invalid/license".to_owned(),
            sbom_ref: "sbom://test".to_owned(),
            runtime_requirements: runtime_requirements.to_owned(),
            benchmark_links: Vec::new(),
            promotion_state: PackPromotionState::Candidate,
            trust_root_id: "synthetic-pack-trust-v1".to_owned(),
            signature_hex: "00".repeat(64),
        }
    }

    #[test]
    fn pack_runtime_kind_routes_all_declared_runtimes_and_refuses_ambiguity() {
        let cases = [
            (ONNX_TOKEN_CLASSIFIER_RUNTIME_ID, PackRuntimeKind::TractOnnx),
            (
                ONNX_SEQUENCE_CLASSIFIER_RUNTIME_ID,
                PackRuntimeKind::TractOnnxSequence,
            ),
            (
                CANDLE_TOKEN_CLASSIFIER_RUNTIME_ID,
                PackRuntimeKind::CandleSafetensors,
            ),
            (
                CANDLE_SEQUENCE_CLASSIFIER_RUNTIME_ID,
                PackRuntimeKind::CandleSequence,
            ),
            (
                CANDLE_SEQ2SEQ_T5_RUNTIME_ID,
                PackRuntimeKind::CandleT5Seq2Seq,
            ),
            (
                CANDLE_TEXT_GENERATION_RUNTIME_ID,
                PackRuntimeKind::CandleTextGeneration,
            ),
            (
                CANDLE_GGUF_GENERATION_RUNTIME_ID,
                PackRuntimeKind::CandleGgufGeneration,
            ),
            (GLINER_ZERO_SHOT_RUNTIME_ID, PackRuntimeKind::GlinerZeroShot),
            (
                CANDLE_WHISPER_ASR_RUNTIME_ID,
                PackRuntimeKind::CandleWhisperAsr,
            ),
        ];
        for (runtime_id, expected) in cases {
            let manifest = manifest_with_runtime(runtime_id);
            assert_eq!(pack_runtime_kind(&manifest), Some(expected));
            assert_eq!(expected.runtime_id(), runtime_id);
        }

        let ambiguous = manifest_with_runtime(&format!(
            "{CANDLE_TEXT_GENERATION_RUNTIME_ID};{CANDLE_GGUF_GENERATION_RUNTIME_ID}"
        ));
        assert_eq!(pack_runtime_kind(&ambiguous), None);
        assert_eq!(pack_runtime_kind(&manifest_with_runtime("unknown")), None);
    }
}
