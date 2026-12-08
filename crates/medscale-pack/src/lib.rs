//! Offline Pack v0 admission (Spec 008) + MESC synthetic verifier (Spec 036).

mod asr_runtime;
#[cfg(feature = "synthetic-fixtures")]
#[doc(hidden)]
pub use asr_runtime::fixtures as asr_fixtures;
mod candle_runtime;
mod catalog;
mod compatibility;
mod distilbert;
pub mod entity_eval;
mod format;
mod fp16_widen;
mod generation_runtime;
mod gliner_runtime;
#[cfg(feature = "synthetic-fixtures")]
#[doc(hidden)]
pub use gliner_runtime::fixtures as gliner_fixtures;
mod external_artifact_verify;
mod hf_snapshot;
mod hir_const_matmul;
mod host_metrics;
pub mod identifier_validators;
mod mlx_layout;
mod model_identity;
mod onnx_optional_inputs;
mod onnx_runtime;
mod pack_runtime;
mod pii_merge;
mod residency;
mod runtime;
mod seq2seq_runtime;
mod store;
mod token_windows;
mod variant_selection;

pub use asr_runtime::{
    ASR_SOURCES, AsrRuntimeError, CANDLE_WHISPER_ASR_RUNTIME_ID, MAX_ASR_SAMPLES,
    PreparedWhisperAsr, mel_filters, pcm16_to_mono_f32, prepare_whisper_asr,
    prepare_whisper_from_bytes,
};
pub use candle_runtime::{
    CANDLE_ARCHITECTURES, CANDLE_TOKEN_CLASSIFIER_RUNTIME_ID, CandleDevicePreference,
    CandleRunOptions, CandleRuntimeError, PreparedCandleTokenClassifier, candle_model_type,
    prepare_candle_token_classifier, prepare_candle_token_classifier_with,
};
pub use catalog::{
    CatalogError, CatalogFilter, CatalogPage, CatalogRow, CatalogSource, CatalogStatus, DeviceFit,
    ModelCatalog, SizeMb,
};
pub use compatibility::{
    DEGENERATE_TOKENIZER_REASON, EVIDENCED_ARCHITECTURES, EXECUTED_MODELS, ExecutedModel,
    KNOWN_DEFECTIVE_EXPORTS, KNOWN_UNSUPPORTED, KNOWN_UNSUPPORTED_FAMILIES, RuntimeExpectation,
    SAFETENSORS_EVIDENCED_ARCHITECTURES, SAFETENSORS_KNOWN_UNSUPPORTED, executed_model,
    runtime_expectation,
};
pub use external_artifact_verify::{
    ExternalArtifactEpochStore, ExternalArtifactVerifyError, verify_external_artifact_release_dir,
};
/// Compatibility aliases for existing downstream Rust consumers.
#[doc(hidden)]
pub use external_artifact_verify::{
    ExternalArtifactEpochStore as MescEpochStore, ExternalArtifactVerifyError as MescVerifyError,
    verify_external_artifact_release_dir as verify_mesc_release_dir,
};
pub use format::{admit_pack_dir, forbidden_reason};
#[cfg(feature = "synthetic-fixtures")]
#[doc(hidden)]
pub use generation_runtime::fixtures as generation_fixtures;
pub use generation_runtime::{
    CANDLE_GGUF_GENERATION_RUNTIME_ID, CANDLE_TEXT_GENERATION_RUNTIME_ID, GENERATION_ARCHITECTURES,
    GenerationOptions, GenerationRuntimeError, MAX_NEW_TOKENS, PreparedTextGenerator, StopReason,
    prepare_gguf_text_generator, prepare_text_generator,
};
pub use gliner_runtime::{
    GLINER_DEFAULT_THRESHOLD, GLINER_SPAN_FAMILY, GLINER_ZERO_SHOT_RUNTIME_ID, GlinerRuntimeError,
    PreparedGlinerSpanModel, ZeroShotEntity, is_gliner_span_export, pack_is_gliner_span,
    prepare_gliner_span_model,
};
pub use hf_snapshot::sha256_file_hex;
pub use hf_snapshot::{
    GgufGenerationSnapshot, HfRepoMetadata, HfSibling, SnapshotError, TextGenerationSnapshot,
    TokenClassifierSnapshot, TokenizerSource, build_asr_pack, build_gguf_pack,
    build_text_generation_pack, build_token_classifier_pack, ensure_permissive_spdx,
    labels_from_config, reproducibility_hash, snapshot_tokenizer_source, tokenizer_source_repo,
    verify_against_catalog, verify_file, verify_file_path,
};
pub use mlx_layout::{is_mlx_export, mlx_key};
pub use model_identity::{
    MedScaleCatalogIdentity, derive_medscale_catalog_identity, format_catalog_provenance,
};
pub use onnx_runtime::{
    DocumentRunOptions, ONNX_TOKEN_CLASSIFIER_RUNTIME_ID, OnnxRuntimeError,
    OnnxTokenClassifierRuntime, PlanCacheOutcome, PrepareStageTimings, PreparedOnnxTokenClassifier,
};
pub use pack_runtime::{
    PackEvaluation, PackRuntimeKind, evaluate_admitted_pack, pack_runtime_kind,
};
pub use pii_merge::{
    ClinicalNormalization, INDIAN_CLINICAL_ABBREVIATIONS, INDIAN_CLINICAL_NORMALIZATION_VERSION,
    IndiaClinicalMerge, PiiEntity, PiiMergeOptions, SemanticUnit, find_semantic_units,
    is_more_specific, merge_entities_with_semantic_units, merge_india_code_mixed_spans,
    normalize_for_detection, normalize_indian_clinical_entities, normalize_indian_clinical_surface,
    normalize_label,
};
pub use residency::{EvictionPlan, ResidencyError, ResidencyPool};
pub mod dicom_v4;
pub mod ecosystem_v4;
pub mod multimodal_v4;

pub use candle_runtime::{
    CANDLE_SEQUENCE_CLASSIFIER_RUNTIME_ID, PreparedCandleSequenceClassifier,
    prepare_candle_sequence_classifier, prepare_candle_sequence_classifier_with,
};
pub use ecosystem_v4::{
    BENCHMARKED_ENTITY_F1_REPOS, BatchEvaluationItem, BundleCalibrationProfile, CalibrationMethod,
    CatalogManifestDiff, DECISION_CALIBRATION_EXTENSION, DIFF_FIELDS, DSSE_CANONICAL_MANIFEST_TYPE,
    DecisionCalibrationReason, DeviceTier, DsseEnvelope, DsseSignature, EcosystemV4Error,
    MAX_BATCH_ITEMS, MAX_BUDGET_BYTES, MIB, MIN_BUDGET_BYTES, ManifestFieldChange,
    ManifestRepoChange, OMAE_ALG_AES256_GCM, OMAE_MAGIC, OMAE_VERSION, PPM_SCALE,
    PreflightAssessment, SequenceLabelScore, budget_bucket_bytes, build_jcs_object,
    diff_catalog_manifests, dsse_pae, evaluate_texts_ordered_cancellable, jcs_canonical_bytes,
    jcs_content_id, open_omae_aes256gcm, preflight_model_resources, preflight_model_resources_auto,
    qualify_catalog_row, recommend_catalog_models, render_medscale_model_card, seal_omae_aes256gcm,
    sign_dsse_ed25519, softmax_label_scores, summarize_catalog_qualifications,
    verify_calibration_profile_bounds, verify_dsse_ed25519,
};
pub use host_metrics::{
    HostResourceSnapshot, detect_host_preflight_context, detect_host_resources, infer_device_tier,
};
pub use onnx_runtime::{
    ONNX_SEQUENCE_CLASSIFIER_RUNTIME_ID, OnnxSequenceClassifierRuntime,
    PreparedOnnxSequenceClassifier,
};
pub use runtime::{FixtureRuntime, PackRuntimeAdapter, RuntimeOutput};
#[cfg(feature = "synthetic-fixtures")]
#[doc(hidden)]
pub use seq2seq_runtime::fixtures as seq2seq_fixtures;
pub use seq2seq_runtime::{
    CANDLE_SEQ2SEQ_T5_RUNTIME_ID, MAX_SEQ2SEQ_NEW_TOKENS, PreparedT5ConditionalGenerator,
    Seq2SeqRuntimeError, prepare_t5_conditional_generator,
};
pub use store::PackStore;
pub use token_windows::{
    BestContextVotes, CharSpan, DecodedEntity, EntityAggregation, MAX_WINDOWS, TokenLogits,
    TokenWindow, WindowError, decode_entities, decode_entities_by_word, default_stride,
    plan_windows,
};
pub use variant_selection::{
    HostPlatform, VariantChoice, VariantRuntime, rank_variants, variant_family,
};
