use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use medscale_pack::{
    DocumentRunOptions, HfRepoMetadata, ModelCatalog, OnnxRuntimeError, OnnxTokenClassifierRuntime,
    PlanCacheOutcome, TokenClassifierSnapshot, admit_pack_dir, build_token_classifier_pack,
    reproducibility_hash,
};

fn fixture_pack() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
        "../../evidence/069-real-local-model-runtime-hf-pack-path/fixtures/pack-tiny-token-classifier-v0",
    )
}

fn temp_copy() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let root = std::env::temp_dir().join(format!(
        "medscale-069-runtime-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&root).expect("create temp pack");
    for name in [
        "model.onnx",
        "tokenizer.json",
        "labels.json",
        "model.meta.json",
        "pack.manifest.json",
    ] {
        fs::copy(fixture_pack().join(name), root.join(name)).expect("copy fixture");
    }
    root
}

#[test]
fn real_onnx_fixture_runs_evidence_only() {
    let root = fixture_pack();
    let manifest = admit_pack_dir(&root).expect("signed pack admits");
    let runtime = OnnxTokenClassifierRuntime::new(4).expect("runtime");
    let output = runtime
        .run(&root, &manifest, "alice visited clinic today")
        .expect("real ONNX inference");

    assert!(output.output.evidence_only);
    assert_eq!(output.output.pack_id, manifest.pack_id);
    assert_eq!(output.provenance.source_kind, "synthetic_fixture");
    assert_eq!(
        output.output.proposal_payload["kind"],
        "onnx_token_classification_v1"
    );
    assert_eq!(output.output.proposal_payload["token_count"], 4);
    let predictions = output.output.proposal_payload["predictions"]
        .as_array()
        .unwrap();
    assert!(predictions.iter().all(|item| item["label"] == "ENTITY"));
}

#[test]
fn plan_cache_round_trip_matches_the_uncached_plan() {
    let root = fixture_pack();
    let manifest = admit_pack_dir(&root).expect("signed pack admits");
    let runtime = OnnxTokenClassifierRuntime::new(4).expect("runtime");
    let text = "alice visited clinic today";
    let payload = |prepared: &medscale_pack::PreparedOnnxTokenClassifier| {
        prepared
            .run(&manifest.pack_id, text)
            .expect("inference")
            .output
            .proposal_payload
    };
    let expected = payload(&runtime.prepare(&root, &manifest).expect("prepare"));

    let cache = temp_copy().join("plan-cache");
    let (cold, outcome) = runtime
        .prepare_with_plan_cache(&root, &manifest, &cache)
        .expect("cold prepare");
    assert_eq!(outcome, PlanCacheOutcome::Written);
    assert_eq!(payload(&cold), expected);
    let (warm, outcome) = runtime
        .prepare_with_plan_cache(&root, &manifest, &cache)
        .expect("warm prepare");
    assert_eq!(outcome, PlanCacheOutcome::Hit);
    assert_eq!(payload(&warm), expected);
    // A hit skips loading, typing and decluttering.
    let stages = warm.stage_timings();
    assert_eq!((stages.load_ms, stages.typed_and_decluttered_ms), (0, 0));

    // A corrupted plan fails its digest: the cache is rebuilt, never trusted.
    let plan = fs::read_dir(&cache)
        .expect("cache dir")
        .map(|entry| entry.expect("entry").path())
        .find(|path| path.to_string_lossy().ends_with(".nnef.tar"))
        .expect("cached plan");
    let mut bytes = fs::read(&plan).expect("read plan");
    let middle = bytes.len() / 2;
    bytes[middle] ^= 0x55;
    fs::write(&plan, bytes).expect("corrupt plan");
    let (rebuilt, outcome) = runtime
        .prepare_with_plan_cache(&root, &manifest, &cache)
        .expect("prepare after corruption");
    assert_eq!(outcome, PlanCacheOutcome::Written);
    assert_eq!(payload(&rebuilt), expected);
    let (_, outcome) = runtime
        .prepare_with_plan_cache(&root, &manifest, &cache)
        .expect("prepare after rebuild");
    assert_eq!(outcome, PlanCacheOutcome::Hit);
}

#[test]
fn plan_cache_still_verifies_pack_artifacts() {
    let root = temp_copy();
    let manifest = admit_pack_dir(&root).expect("initial admission");
    let runtime = OnnxTokenClassifierRuntime::new(4).expect("runtime");
    let cache = root.join("plan-cache");
    let (_, outcome) = runtime
        .prepare_with_plan_cache(&root, &manifest, &cache)
        .expect("cold prepare");
    assert_eq!(outcome, PlanCacheOutcome::Written);
    fs::write(root.join("labels.json"), b"[\"O\"]\n").expect("tamper");
    assert!(matches!(
        runtime.prepare_with_plan_cache(&root, &manifest, &cache),
        Err(OnnxRuntimeError::ArtifactDigestMismatch)
    ));
}

#[test]
fn post_admission_artifact_swap_fails_closed() {
    let root = temp_copy();
    let manifest = admit_pack_dir(&root).expect("initial admission");
    fs::write(root.join("labels.json"), b"[\"O\"]\n").expect("tamper");
    let runtime = OnnxTokenClassifierRuntime::new(4).expect("runtime");
    assert!(matches!(
        runtime.run(&root, &manifest, "alice visited clinic today"),
        Err(OnnxRuntimeError::ArtifactDigestMismatch)
    ));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn runtime_never_accepts_unsafe_artifact_paths() {
    let root = fixture_pack();
    let mut manifest = admit_pack_dir(&root).expect("admission");
    manifest.artifacts[0].relative_path = "../outside".to_owned();
    let runtime = OnnxTokenClassifierRuntime::new(4).expect("runtime");
    assert!(matches!(
        runtime.run(Path::new(&root), &manifest, "alice visited clinic today"),
        Err(OnnxRuntimeError::UnsafeArtifactPath)
    ));
}

#[cfg(unix)]
#[test]
fn runtime_rejects_post_admission_symlink_escape_even_when_bytes_match() {
    use std::os::unix::fs::symlink;

    let root = temp_copy();
    let manifest = admit_pack_dir(&root).expect("initial admission");
    let outside = std::env::temp_dir().join(format!(
        "medscale-069-runtime-outside-{}-{}",
        std::process::id(),
        uid_for_test()
    ));
    fs::copy(root.join("model.onnx"), &outside).expect("copy outside model");
    fs::remove_file(root.join("model.onnx")).expect("remove in-pack model");
    symlink(&outside, root.join("model.onnx")).expect("create escaping symlink");
    let runtime = OnnxTokenClassifierRuntime::new(4).expect("runtime");
    assert!(matches!(
        runtime.run(&root, &manifest, "alice visited clinic today"),
        Err(OnnxRuntimeError::UnsafeArtifactPath)
    ));
    let _ = fs::remove_dir_all(root);
    let _ = fs::remove_file(outside);
}

#[test]
fn admission_and_runtime_reject_oversized_model_before_loading() {
    let root = temp_copy();
    let manifest = admit_pack_dir(&root).expect("initial admission");
    let model_path = root.join("model.onnx");
    fs::OpenOptions::new()
        .write(true)
        .open(&model_path)
        .expect("open model")
        .set_len(1_073_741_825)
        .expect("create sparse oversized model");

    let admission_error = admit_pack_dir(&root).expect_err("oversized model must be refused");
    assert!(admission_error.to_string().contains("byte bound"));

    let runtime = OnnxTokenClassifierRuntime::new(4).expect("runtime");
    assert!(matches!(
        runtime.run(&root, &manifest, "alice visited clinic today"),
        Err(OnnxRuntimeError::ArtifactBound)
    ));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn pack_admission_rejects_oversized_manifest_before_json_parse() {
    let root = temp_copy();
    fs::OpenOptions::new()
        .write(true)
        .open(root.join("pack.manifest.json"))
        .expect("open manifest")
        .set_len(1_048_577)
        .expect("create sparse oversized manifest");
    let err = admit_pack_dir(&root).expect_err("oversized manifest must be refused");
    assert!(
        err.to_string()
            .contains("manifest exceeds admitted byte bound")
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn prepare_rejects_static_output_shape_before_execution() {
    let root = temp_copy();
    let mut manifest = admit_pack_dir(&root).expect("initial admission");
    let labels = b"[\n  \"O\"\n]\n";
    fs::write(root.join("labels.json"), labels).expect("write one-label metadata");
    let labels_artifact = manifest
        .artifacts
        .iter_mut()
        .find(|artifact| artifact.relative_path == "labels.json")
        .expect("labels artifact");
    labels_artifact.digest = medscale_contracts::objects::DigestSha256::of(labels);

    let runtime = OnnxTokenClassifierRuntime::new(4).expect("runtime");
    assert!(matches!(
        runtime.prepare(&root, &manifest),
        Err(OnnxRuntimeError::OutputShape)
    ));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn pack_admission_rejects_parent_traversal_before_reading_artifact() {
    let root = temp_copy();
    let manifest_path = root.join("pack.manifest.json");
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(&manifest_path).expect("manifest bytes"))
            .expect("manifest json");
    manifest["artifacts"][0]["relative_path"] = serde_json::Value::String("../outside".to_owned());
    fs::write(
        &manifest_path,
        serde_json::to_string_pretty(&manifest).expect("serialize manifest") + "\n",
    )
    .expect("write traversal manifest");
    let err = admit_pack_dir(&root).expect_err("parent traversal must be refused");
    assert!(err.to_string().contains("escapes pack root"));
    let _ = fs::remove_dir_all(root);
}

#[cfg(unix)]
#[test]
fn pack_admission_rejects_symlink_escape_even_when_bytes_match() {
    use std::os::unix::fs::symlink;

    let root = temp_copy();
    let outside = std::env::temp_dir().join(format!(
        "medscale-069-outside-{}-{}",
        std::process::id(),
        uid_for_test()
    ));
    fs::copy(root.join("model.onnx"), &outside).expect("copy outside model");
    fs::remove_file(root.join("model.onnx")).expect("remove in-pack model");
    symlink(&outside, root.join("model.onnx")).expect("create escaping symlink");
    let err = admit_pack_dir(&root).expect_err("symlink escape must be refused");
    assert!(err.to_string().contains("escapes pack root"));
    let _ = fs::remove_dir_all(root);
    let _ = fs::remove_file(outside);
}

#[cfg(unix)]
fn uid_for_test() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(10_000);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

#[test]
fn dynamic_bucket_and_multithread_match_static_sequence_outputs() {
    use sha2::{Digest, Sha256};

    // Tiny dynamic-axis ONNX token-classifier graph (`input_ids: [1, s]` -> `logits: [1, s, 2]`).
    const DYNAMIC_TINY_ONNX: &[u8] = &[
        8, 7, 18, 24, 109, 101, 100, 115, 99, 97, 108, 101, 45, 115, 112, 101, 99, 48, 54, 57, 45,
        102, 105, 120, 116, 117, 114, 101, 58, 128, 2, 10, 31, 10, 9, 105, 110, 112, 117, 116, 95,
        105, 100, 115, 18, 1, 120, 34, 4, 67, 97, 115, 116, 42, 9, 10, 2, 116, 111, 24, 1, 160, 1,
        2, 10, 13, 10, 1, 120, 18, 3, 110, 101, 103, 34, 3, 78, 101, 103, 10, 35, 10, 3, 110, 101,
        103, 18, 4, 110, 101, 103, 51, 34, 9, 85, 110, 115, 113, 117, 101, 101, 122, 101, 42, 11,
        10, 4, 97, 120, 101, 115, 64, 2, 160, 1, 7, 10, 33, 10, 1, 120, 18, 4, 112, 111, 115, 51,
        34, 9, 85, 110, 115, 113, 117, 101, 101, 122, 101, 42, 11, 10, 4, 97, 120, 101, 115, 64, 2,
        160, 1, 7, 10, 41, 10, 4, 110, 101, 103, 51, 10, 4, 112, 111, 115, 51, 18, 6, 108, 111,
        103, 105, 116, 115, 34, 6, 67, 111, 110, 99, 97, 116, 42, 11, 10, 4, 97, 120, 105, 115, 24,
        2, 160, 1, 2, 18, 30, 109, 101, 100, 115, 99, 97, 108, 101, 95, 116, 105, 110, 121, 95,
        116, 111, 107, 101, 110, 95, 99, 108, 97, 115, 115, 105, 102, 105, 101, 114, 90, 28, 10, 9,
        105, 110, 112, 117, 116, 95, 105, 100, 115, 18, 15, 10, 13, 8, 7, 18, 9, 10, 2, 8, 1, 10,
        3, 18, 1, 115, 98, 29, 10, 6, 108, 111, 103, 105, 116, 115, 18, 19, 10, 17, 8, 1, 18, 13,
        10, 2, 8, 1, 10, 3, 18, 1, 115, 10, 2, 8, 2, 66, 4, 10, 0, 16, 11,
    ];

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
    fn git_blob(bytes: &[u8]) -> String {
        use sha1::Digest as _;
        let mut h = sha1::Sha1::new();
        h.update(format!("blob {}\0", bytes.len()).as_bytes());
        h.update(bytes);
        hex(&h.finalize())
    }

    let snap_dir =
        std::env::temp_dir().join(format!("medscale-069-dyn-snap-{}", std::process::id()));
    let pack_64 = std::env::temp_dir().join(format!("medscale-069-dyn-64-{}", std::process::id()));
    let pack_16 = std::env::temp_dir().join(format!("medscale-069-dyn-16-{}", std::process::id()));
    let _ = fs::remove_dir_all(&snap_dir);
    let _ = fs::remove_dir_all(&pack_64);
    let _ = fs::remove_dir_all(&pack_16);
    fs::create_dir_all(&snap_dir).unwrap();

    let cfg =
        serde_json::to_vec(&serde_json::json!({"id2label": {"0": "O", "1": "ENTITY"}})).unwrap();
    let tokenizer = fs::read(fixture_pack().join("tokenizer.json")).unwrap();
    fs::write(snap_dir.join("model.onnx"), DYNAMIC_TINY_ONNX).unwrap();
    fs::write(snap_dir.join("config.json"), &cfg).unwrap();
    fs::write(snap_dir.join("tokenizer.json"), &tokenizer).unwrap();

    let repo = "OpenMed/Synthetic-NER-DynamicOnnx";
    let commit = "ea920f36fadd7b45935247d639f0ffa1ef493b23";
    let sha = "3c914174cf099fda326b43084f679ad31425f88c";
    let meta: HfRepoMetadata = serde_json::from_value(serde_json::json!({
        "id": repo,
        "sha": sha,
        "lastModified": "2026-07-13T07:43:16.000Z",
        "gated": false,
        "private": false,
        "siblings": [
            {"rfilename": "config.json", "size": cfg.len(), "blobId": git_blob(&cfg)},
            {
                "rfilename": "model.onnx",
                "size": DYNAMIC_TINY_ONNX.len(),
                "lfs": {"sha256": hex(&Sha256::digest(DYNAMIC_TINY_ONNX)), "size": DYNAMIC_TINY_ONNX.len()}
            },
            {"rfilename": "tokenizer.json", "size": tokenizer.len(), "blobId": git_blob(&tokenizer)}
        ]
    }))
    .unwrap();
    let row = format!(
        r#"{{"repo_id":"{repo}","family":"NER","task":"token-classification","architecture":"bert","formats":["onnx"],"license":"apache-2.0","reproducibility_hash":"{}"}}"#,
        reproducibility_hash(&meta)
    );
    let catalog = ModelCatalog::import("maziyarpanahi/openmed", commit, row.as_bytes()).unwrap();
    let cat_row = catalog.get(repo).unwrap();

    build_token_classifier_pack(
        &TokenClassifierSnapshot {
            meta: &meta,
            row: cat_row,
            snapshot_dir: &snap_dir,
            onnx_file: "model.onnx",
            fixed_sequence_length: 64,
            tokenizer_source: None,
        },
        &pack_64,
    )
    .unwrap();
    build_token_classifier_pack(
        &TokenClassifierSnapshot {
            meta: &meta,
            row: cat_row,
            snapshot_dir: &snap_dir,
            onnx_file: "model.onnx",
            fixed_sequence_length: 16,
            tokenizer_source: None,
        },
        &pack_16,
    )
    .unwrap();

    let m64 = admit_pack_dir(&pack_64).unwrap();
    let m16 = admit_pack_dir(&pack_16).unwrap();

    let prep_64_mt = OnnxTokenClassifierRuntime::with_threads(64, 4)
        .unwrap()
        .prepare(&pack_64, &m64)
        .unwrap();
    let prep_64_st = OnnxTokenClassifierRuntime::with_threads(64, 1)
        .unwrap()
        .prepare(&pack_64, &m64)
        .unwrap();
    let prep_16_base = OnnxTokenClassifierRuntime::with_threads(16, 1)
        .unwrap()
        .prepare(&pack_16, &m16)
        .unwrap();

    assert!(prep_64_mt.uses_dynamic_buckets());
    assert!(!prep_16_base.uses_dynamic_buckets());
    assert_eq!(prep_64_mt.resolved_bucket_length(4), 16);
    assert_eq!(prep_16_base.resolved_bucket_length(4), 16);

    let text = "alice visited clinic today";
    let run_mt = prep_64_mt.run(&m64.pack_id, text).unwrap();
    let run_st = prep_64_st.run(&m64.pack_id, text).unwrap();
    let run_base = prep_16_base.run(&m16.pack_id, text).unwrap();
    assert_eq!(
        run_mt.output.proposal_payload["predictions"],
        run_st.output.proposal_payload["predictions"]
    );
    assert_eq!(
        run_mt.output.proposal_payload["predictions"],
        run_base.output.proposal_payload["predictions"]
    );

    let doc_mt = prep_64_mt
        .run_document(&m64.pack_id, text, DocumentRunOptions::default())
        .unwrap();
    let doc_base = prep_16_base
        .run_document(&m16.pack_id, text, DocumentRunOptions::default())
        .unwrap();
    assert_eq!(
        doc_mt.output.proposal_payload["entities"],
        doc_base.output.proposal_payload["entities"]
    );

    let _ = fs::remove_dir_all(&snap_dir);
    let _ = fs::remove_dir_all(&pack_64);
    let _ = fs::remove_dir_all(&pack_16);
}
