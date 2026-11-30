//! Wave G external CPU qualification across three additional runtime families:
//! 1. `candle_seq2seq_t5_v1` (`google-t5/t5-small`)
//! 2. `candle_sequence_classifier_v1` (`distilbert/distilbert-base-uncased-finetuned-sst-2-english`)
//! 3. `candle_gguf_generation_v1` (`bartowski/SmolLM2-135M-Instruct-GGUF` + HuggingFaceTB tokenizer/config)
//!
//! Run manually with downloaded snapshots under `MEDSCALE_RUNTIME_FAMILIES_DIR`:
//! `cargo test --release -p medscale-pack --test runtime_families_external_104 --locked -- --ignored --nocapture`

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use medscale_contracts::objects::DigestSha256;
use medscale_contracts::packs::{ModelSourceProvenance, PackArtifactKind};
use medscale_keys::{SYNTHETIC_PACK_TRUST_ROOT_ID, pack_signing_payload, sign_pack_payload};
use medscale_pack::{
    CANDLE_GGUF_GENERATION_RUNTIME_ID, CANDLE_SEQ2SEQ_T5_RUNTIME_ID,
    CANDLE_SEQUENCE_CLASSIFIER_RUNTIME_ID, CandleDevicePreference, admit_pack_dir,
    prepare_candle_sequence_classifier_with, prepare_gguf_text_generator,
    prepare_t5_conditional_generator, sha256_file_hex,
};
use serde_json::{Value, json};

fn normalize_lf(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\r' {
            if i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
                out.push(b'\n');
                i += 2;
                continue;
            }
            out.push(b'\n');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    out
}

fn kind_wire_str(kind: PackArtifactKind) -> &'static str {
    match kind {
        PackArtifactKind::FixtureBytes => "fixture_bytes",
        PackArtifactKind::TokenizerMeta => "tokenizer_meta",
        PackArtifactKind::ModelMetadata => "model_metadata",
        PackArtifactKind::OnnxModel => "onnx_model",
        PackArtifactKind::SafetensorsModel => "safetensors_model",
        PackArtifactKind::GgufModel => "gguf_model",
        PackArtifactKind::Pickle => "pickle",
        PackArtifactKind::CodeBin => "code_bin",
        PackArtifactKind::OnnxCustomOp => "onnx_custom_op",
    }
}

struct StagedArtifact {
    relative_path: String,
    kind: PackArtifactKind,
    digest_hex: String,
}

fn build_signed_pack(
    pack_id: &str,
    runtime_family: &str,
    artifacts: Vec<(String, PackArtifactKind, Vec<u8>)>,
    binary_copies: Vec<(String, PackArtifactKind, PathBuf)>,
    out_dir: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    if out_dir.exists() {
        fs::remove_dir_all(out_dir)?;
    }
    fs::create_dir_all(out_dir)?;

    let mut entries: Vec<StagedArtifact> = Vec::new();
    for (rel, kind, raw_bytes) in artifacts {
        let canonical = if matches!(
            kind,
            PackArtifactKind::FixtureBytes
                | PackArtifactKind::TokenizerMeta
                | PackArtifactKind::ModelMetadata
        ) {
            normalize_lf(&raw_bytes)
        } else {
            raw_bytes
        };
        let dest = out_dir.join(&rel);
        fs::write(&dest, &canonical)?;
        let digest_hex = DigestSha256::of(&canonical).to_hex();
        entries.push(StagedArtifact {
            relative_path: rel,
            kind,
            digest_hex,
        });
    }
    for (rel, kind, src_path) in binary_copies {
        let dest = out_dir.join(&rel);
        fs::copy(&src_path, &dest)?;
        let digest_hex = sha256_file_hex(&dest)?;
        entries.push(StagedArtifact {
            relative_path: rel,
            kind,
            digest_hex,
        });
    }

    entries.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
    let mut concat = String::new();
    for entry in &entries {
        concat.push_str(&entry.digest_hex);
        concat.push('\n');
    }
    let content_digest = DigestSha256::of(concat.as_bytes()).to_hex();
    let version = "1.0.0";
    let pack_epoch = 1u64;
    let rights_uri = "https://www.apache.org/licenses/LICENSE-2.0";
    let sbom_ref = "sbom:external-qualification";
    let payload = pack_signing_payload(
        pack_id,
        version,
        pack_epoch,
        &content_digest,
        rights_uri,
        sbom_ref,
    );
    let signature_hex = sign_pack_payload(&payload);
    let wire_artifacts: Vec<Value> = entries
        .iter()
        .map(|e| {
            json!({
                "relative_path": e.relative_path,
                "kind": kind_wire_str(e.kind),
                "digest": e.digest_hex,
            })
        })
        .collect();
    let manifest_json = json!({
        "pack_id": pack_id,
        "version": version,
        "pack_epoch": pack_epoch,
        "content_digest": content_digest,
        "artifacts": wire_artifacts,
        "rights_uri": rights_uri,
        "sbom_ref": sbom_ref,
        "runtime_requirements": runtime_family,
        "benchmark_links": ["wave_g_runtime_families"],
        "promotion_state": "candidate",
        "trust_root_id": SYNTHETIC_PACK_TRUST_ROOT_ID,
        "signature_hex": signature_hex,
    });
    fs::write(
        out_dir.join("pack.manifest.json"),
        serde_json::to_vec_pretty(&manifest_json)?,
    )?;
    Ok(())
}

struct ProvenanceSpec<'a> {
    repo: &'a str,
    revision: &'a str,
    original_file: &'a str,
    source_sha256: &'a str,
    task: &'a str,
    export_format: &'a str,
    runtime_family: &'a str,
    fixed_sequence_length: u32,
}

fn provenance_json(spec: ProvenanceSpec<'_>) -> Vec<u8> {
    let prov = ModelSourceProvenance {
        source_kind: "hf_hub_snapshot".to_owned(),
        repository: spec.repo.to_owned(),
        revision: spec.revision.to_owned(),
        original_file: spec.original_file.to_owned(),
        source_sha256: spec.source_sha256.to_owned(),
        transform: "none".to_owned(),
        fixed_sequence_length: spec.fixed_sequence_length,
        task: spec.task.to_owned(),
        export_format: spec.export_format.to_owned(),
        runtime_family: spec.runtime_family.to_owned(),
        license_id: "Apache-2.0".to_owned(),
        upstream_rights_uri: "https://www.apache.org/licenses/LICENSE-2.0".to_owned(),
    };
    serde_json::to_vec_pretty(&prov).expect("serialize provenance")
}

#[test]
#[ignore = "external Hugging Face model qualification"]
fn qualify_t5_distilbert_seq_and_smollm2_gguf_cpu() {
    let base_dir = PathBuf::from(
        std::env::var("MEDSCALE_RUNTIME_FAMILIES_DIR")
            .expect("set MEDSCALE_RUNTIME_FAMILIES_DIR to downloaded snapshots dir"),
    );
    let temp_root =
        std::env::temp_dir().join(format!("medscale-wave-g-packs-{}", std::process::id()));
    let _ = fs::create_dir_all(&temp_root);

    // 1. Seq2Seq T5: google-t5/t5-small
    let t5_dir = base_dir.join("t5-small");
    let t5_sha = sha256_file_hex(&t5_dir.join("model.safetensors")).expect("t5 sha");
    let t5_pack = temp_root.join("pack-t5-small");
    build_signed_pack(
        "qual-google-t5-small",
        CANDLE_SEQ2SEQ_T5_RUNTIME_ID,
        vec![
            (
                "config.json".to_owned(),
                PackArtifactKind::ModelMetadata,
                fs::read(t5_dir.join("config.json")).expect("t5 config"),
            ),
            (
                "tokenizer.json".to_owned(),
                PackArtifactKind::TokenizerMeta,
                fs::read(t5_dir.join("tokenizer.json")).expect("t5 tokenizer"),
            ),
            (
                "model.meta.json".to_owned(),
                PackArtifactKind::ModelMetadata,
                provenance_json(ProvenanceSpec {
                    repo: "google-t5/t5-small",
                    revision: "df1b051c49625cf57a3d0d8d3863ed4d13564fe4",
                    original_file: "model.safetensors",
                    source_sha256: &t5_sha,
                    task: "seq2seq-generation",
                    export_format: "safetensors",
                    runtime_family: CANDLE_SEQ2SEQ_T5_RUNTIME_ID,
                    fixed_sequence_length: 512,
                }),
            ),
        ],
        vec![(
            "model.safetensors".to_owned(),
            PackArtifactKind::SafetensorsModel,
            t5_dir.join("model.safetensors"),
        )],
        &t5_pack,
    )
    .expect("build t5 pack");
    let t5_manifest = admit_pack_dir(&t5_pack).expect("admit t5 pack");
    let t0 = Instant::now();
    let t5_gen = prepare_t5_conditional_generator(&t5_pack, &t5_manifest).expect("prepare t5");
    let t5_prepare_ms = t0.elapsed().as_millis();
    let t1 = Instant::now();
    let t5_out = t5_gen
        .generate(
            &t5_manifest.pack_id,
            "translate English to German: The patient has no fever.",
            24,
        )
        .expect("run t5");
    let t5_run_ms = t1.elapsed().as_millis();
    assert!(t5_out.evidence_only);
    let t5_text = t5_out.proposal_payload["generated_text"]
        .as_str()
        .unwrap_or("")
        .to_owned();
    assert!(!t5_text.trim().is_empty());

    // 2. Sequence classification: distilbert/distilbert-base-uncased-finetuned-sst-2-english
    let db_dir = base_dir.join("distilbert-sst2");
    let db_sha = sha256_file_hex(&db_dir.join("model.safetensors")).expect("distilbert sha");
    let db_pack = temp_root.join("pack-distilbert-sst2");
    build_signed_pack(
        "qual-distilbert-sst2",
        CANDLE_SEQUENCE_CLASSIFIER_RUNTIME_ID,
        vec![
            (
                "config.json".to_owned(),
                PackArtifactKind::ModelMetadata,
                fs::read(db_dir.join("config.json")).expect("db config"),
            ),
            (
                "tokenizer.json".to_owned(),
                PackArtifactKind::TokenizerMeta,
                fs::read(db_dir.join("tokenizer.json")).expect("db tokenizer"),
            ),
            (
                "labels.json".to_owned(),
                PackArtifactKind::TokenizerMeta,
                br#"["NEGATIVE","POSITIVE"]"#.to_vec(),
            ),
            (
                "model.meta.json".to_owned(),
                PackArtifactKind::ModelMetadata,
                provenance_json(ProvenanceSpec {
                    repo: "distilbert/distilbert-base-uncased-finetuned-sst-2-english",
                    revision: "714eb0fa89d2f80546fda750413ed43d93601a13",
                    original_file: "model.safetensors",
                    source_sha256: &db_sha,
                    task: "sequence-classification",
                    export_format: "safetensors",
                    runtime_family: CANDLE_SEQUENCE_CLASSIFIER_RUNTIME_ID,
                    fixed_sequence_length: 512,
                }),
            ),
        ],
        vec![(
            "model.safetensors".to_owned(),
            PackArtifactKind::SafetensorsModel,
            db_dir.join("model.safetensors"),
        )],
        &db_pack,
    )
    .expect("build distilbert pack");
    let db_manifest = admit_pack_dir(&db_pack).expect("admit distilbert pack");
    let t0 = Instant::now();
    let db_cls = prepare_candle_sequence_classifier_with(
        &db_pack,
        &db_manifest,
        CandleDevicePreference::Cpu,
    )
    .expect("prepare distilbert");
    let db_prepare_ms = t0.elapsed().as_millis();
    let t1 = Instant::now();
    let db_pos = db_cls
        .run(
            &db_manifest.pack_id,
            "Patient recovery was remarkably smooth with complete relief.",
        )
        .expect("run distilbert pos");
    let db_run_ms = t1.elapsed().as_millis();
    let db_neg = db_cls
        .run(
            &db_manifest.pack_id,
            "Severe adverse failure and terrible hospital outcome.",
        )
        .expect("run distilbert neg");
    assert_eq!(db_pos.proposal_payload["predicted_label"], "POSITIVE");
    assert_eq!(db_neg.proposal_payload["predicted_label"], "NEGATIVE");

    // 3. Quantized GGUF causal generation: bartowski/SmolLM2-135M-Instruct-GGUF
    let gguf_dir = base_dir.join("smollm2-135m-gguf");
    let gguf_file = gguf_dir.join("SmolLM2-135M-Instruct-Q4_0.gguf");
    let gguf_sha = sha256_file_hex(&gguf_file).expect("gguf sha");
    let gguf_pack = temp_root.join("pack-smollm2-135m-gguf");
    build_signed_pack(
        "qual-smollm2-135m-gguf",
        CANDLE_GGUF_GENERATION_RUNTIME_ID,
        vec![
            (
                "config.json".to_owned(),
                PackArtifactKind::ModelMetadata,
                fs::read(gguf_dir.join("config.json")).expect("gguf config"),
            ),
            (
                "tokenizer.json".to_owned(),
                PackArtifactKind::TokenizerMeta,
                fs::read(gguf_dir.join("tokenizer.json")).expect("gguf tokenizer"),
            ),
            (
                "model.meta.json".to_owned(),
                PackArtifactKind::ModelMetadata,
                provenance_json(ProvenanceSpec {
                    repo: "bartowski/SmolLM2-135M-Instruct-GGUF",
                    revision: "09816acd5d99df7be770d85ea30822623dab342c",
                    original_file: "SmolLM2-135M-Instruct-Q4_0.gguf",
                    source_sha256: &gguf_sha,
                    task: "text-generation",
                    export_format: "gguf",
                    runtime_family: CANDLE_GGUF_GENERATION_RUNTIME_ID,
                    fixed_sequence_length: 512,
                }),
            ),
        ],
        vec![(
            "SmolLM2-135M-Instruct-Q4_0.gguf".to_owned(),
            PackArtifactKind::GgufModel,
            gguf_file,
        )],
        &gguf_pack,
    )
    .expect("build gguf pack");
    let gguf_manifest = admit_pack_dir(&gguf_pack).expect("admit gguf pack");
    let t0 = Instant::now();
    let gguf_gen = prepare_gguf_text_generator(&gguf_pack, &gguf_manifest).expect("prepare gguf");
    let gguf_prepare_ms = t0.elapsed().as_millis();
    let t1 = Instant::now();
    let gguf_out = gguf_gen
        .generate(&gguf_manifest.pack_id, "Clinical handoff checklist:", 16)
        .expect("run gguf");
    let gguf_run_ms = t1.elapsed().as_millis();
    assert!(gguf_out.evidence_only);
    let gguf_text = gguf_out.proposal_payload["generated_text"]
        .as_str()
        .unwrap_or("")
        .to_owned();
    assert!(!gguf_text.trim().is_empty());

    let receipt = json!({
        "qualified_at_utc": "2026-11-29",
        "device": "cpu",
        "models": [
            {
                "repository": "google-t5/t5-small",
                "revision": "df1b051c49625cf57a3d0d8d3863ed4d13564fe4",
                "runtime_family": CANDLE_SEQ2SEQ_T5_RUNTIME_ID,
                "source_sha256": t5_sha,
                "prepare_ms": t5_prepare_ms,
                "warm_run_ms": t5_run_ms,
                "generated_text": t5_text,
                "status": "PASSED",
            },
            {
                "repository": "distilbert/distilbert-base-uncased-finetuned-sst-2-english",
                "revision": "714eb0fa89d2f80546fda750413ed43d93601a13",
                "runtime_family": CANDLE_SEQUENCE_CLASSIFIER_RUNTIME_ID,
                "source_sha256": db_sha,
                "prepare_ms": db_prepare_ms,
                "warm_run_ms": db_run_ms,
                "positive_label": db_pos.proposal_payload["predicted_label"],
                "positive_score": db_pos.proposal_payload["score"],
                "negative_label": db_neg.proposal_payload["predicted_label"],
                "negative_score": db_neg.proposal_payload["score"],
                "status": "PASSED",
            },
            {
                "repository": "bartowski/SmolLM2-135M-Instruct-GGUF",
                "revision": "09816acd5d99df7be770d85ea30822623dab342c",
                "tokenizer_source": "HuggingFaceTB/SmolLM2-135M-Instruct@12fd25f77366fa6b3b4b768ec3050bf629380bac",
                "runtime_family": CANDLE_GGUF_GENERATION_RUNTIME_ID,
                "source_sha256": gguf_sha,
                "prepare_ms": gguf_prepare_ms,
                "warm_run_ms": gguf_run_ms,
                "generated_text": gguf_text,
                "status": "PASSED",
            }
        ]
    });
    if let Ok(out_path) = std::env::var("MEDSCALE_RUNTIME_FAMILIES_RECEIPT") {
        fs::write(out_path, serde_json::to_string_pretty(&receipt).unwrap())
            .expect("write receipt json");
    }
    println!("{}", serde_json::to_string_pretty(&receipt).unwrap());
    let _ = fs::remove_dir_all(&temp_root);
}
