//! Consolidated integration test suite for `medscale-pack`.
#[path = "candle_gelu_erf_accuracy.rs"]
mod candle_gelu_erf_accuracy;
#[path = "candle_skinny_matmul_accuracy.rs"]
mod candle_skinny_matmul_accuracy;
#[path = "document_runtime_103.rs"]
mod document_runtime_103;
#[path = "generation_pack_105.rs"]
mod generation_pack_105;
#[path = "medscale_catalog_source_integrity.rs"]
mod medscale_catalog_source_integrity;
#[path = "model_ecosystem_v4.rs"]
mod model_ecosystem_v4;
#[path = "no_network_103.rs"]
mod no_network_103;
#[path = "onnx_runtime_069.rs"]
mod onnx_runtime_069;
#[path = "residency_runtime_103.rs"]
mod residency_runtime_103;
#[path = "safetensors_pack_104.rs"]
mod safetensors_pack_104;
#[path = "wave3_multimodal_conformance.rs"]
mod wave3_multimodal_conformance;
#[path = "zip9_backport_103.rs"]
mod zip9_backport_103;
