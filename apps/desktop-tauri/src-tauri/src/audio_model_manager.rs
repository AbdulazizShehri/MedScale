//! MedScale Audio Model Manager: source allowlist and local disk preflight.
//! Preflight is read-only. No model is fetched, installed, or activated here.
//! The pinned revisions must remain identical to medscale_pack::ASR_SOURCES.
use std::path::Path;

use serde_json::{Value, json};

use crate::host::{CmdError, CmdResult};

const MIB: u64 = 1024 * 1024;
const FREE_SPACE_RESERVE: u64 = 512 * MIB;
/// In the order of `Model::sha256`.
const PINNED_FILES: [&str; 3] = ["config.json", "tokenizer.json", "model.safetensors"];

#[derive(Clone, Copy)]
struct Model {
    id: &'static str,
    name: &'static str,
    repository: &'static str,
    revision: &'static str,
    languages: &'static str,
    max_snapshot_bytes: u64,
    /// SHA-256 of `config.json`, `tokenizer.json` and `model.safetensors` at
    /// `revision`, pinned in source. The Hub's own metadata cannot vouch for
    /// the Hub's files if the Hub or a CA is compromised.
    sha256: [&'static str; 3],
}

const MODELS: [Model; 5] = [
    Model {
        id: "whisper-tiny-en",
        name: "Whisper Tiny · English",
        repository: "openai/whisper-tiny.en",
        revision: "87c7102498dcde7456f24cfd30239ca606ed9063",
        languages: "English",
        max_snapshot_bytes: 200 * MIB,
        sha256: [
            "b5366317df280f79e6cc366f259f379674f81a8721d458acf2e00680ccb10b1d",
            "5eb60cec1e77aeeb6869a2bb5a8e01a84c3fe5d072d75369343021fe6f5310d0",
            "db59695928ded6043adaef491a53ef4e12da9611184d77c53baa691a60b958ad",
        ],
    },
    Model {
        id: "whisper-tiny-multilingual",
        name: "Whisper Tiny · Multilingual",
        repository: "openai/whisper-tiny",
        revision: "169d4a4341b33bc18d8881c4b69c2e104e1cc0af",
        languages: "Multilingual · English and Arabic",
        max_snapshot_bytes: 200 * MIB,
        sha256: [
            "ffdccec4f3211f4c63310f2b7098f309fe70f3952cedc5e4d11e43f5b2379b98",
            "27fc476bfe7f17299480be2273fc0608e4d5a99aba2ab5dec5374b4482d1a566",
            "7ebd0e69e78190ffe1438491fa05cc1f5c1aa3a4c4db3bc1723adbb551ea2395",
        ],
    },
    Model {
        id: "whisper-base-en",
        name: "Whisper Base · English",
        repository: "openai/whisper-base.en",
        revision: "911407f4214e0e1d82085af863093ec0b66f9cd6",
        languages: "English",
        max_snapshot_bytes: 384 * MIB,
        sha256: [
            "160c1df40a60d4ef5a6014d536fd845c33aabfd1f318458ac7f87cfe91ebbe76",
            "5eb60cec1e77aeeb6869a2bb5a8e01a84c3fe5d072d75369343021fe6f5310d0",
            "d4dd5542fd6a1d35639e21384238f3bfe6c557c849d392b5905d33ee29e71db5",
        ],
    },
    Model {
        id: "whisper-base-multilingual",
        name: "Whisper Base · Multilingual",
        repository: "openai/whisper-base",
        revision: "e37978b90ca9030d5170a5c07aadb050351a65bb",
        languages: "Multilingual · English and Arabic",
        max_snapshot_bytes: 384 * MIB,
        sha256: [
            "a153c53883a6799b6f056b4a8d1a515c9926d03994682ba88a7616618d7da0c1",
            "27fc476bfe7f17299480be2273fc0608e4d5a99aba2ab5dec5374b4482d1a566",
            "07cadb9f25677c8d50df603e66a98fbd842cce45047139baeb16e6219a1e807b",
        ],
    },
    Model {
        id: "whisper-small-multilingual",
        name: "Whisper Small · Multilingual",
        repository: "openai/whisper-small",
        revision: "973afd24965f72e36ca33b3055d56a652f456b4d",
        languages: "Multilingual · English and Arabic · higher storage",
        max_snapshot_bytes: 1200 * MIB,
        sha256: [
            "e6a2b489da1b5aed65a8eb8d1e7466fa867ad5643a8bc138ba708bd56b2875c4",
            "27fc476bfe7f17299480be2273fc0608e4d5a99aba2ab5dec5374b4482d1a566",
            "1d7734884874f1a1513ed9aa760a4f8e97aaa02fd6d93a3a85d27b2ae9ca596b",
        ],
    },
];

fn model(id: &str) -> CmdResult<Model> {
    MODELS
        .iter()
        .find(|entry| entry.id == id)
        .copied()
        .ok_or_else(|| CmdError::invalid("Invalid: unknown audio model ID"))
}

impl Model {
    fn required_bytes(self) -> u64 {
        // Snapshot and verified, signed Pack temporarily coexist during assembly.
        // Leave 512 MiB unused; these are conservative upper-bound budgets.
        self.max_snapshot_bytes * 2 + FREE_SPACE_RESERVE
    }
    fn directory(self, data_dir: &Path) -> std::path::PathBuf {
        data_dir.join("audio-models").join(self.id)
    }
    fn describe(self, data_dir: &Path) -> Value {
        json!({
            "id": self.id,
            "name": self.name,
            "repository": self.repository,
            "revision": self.revision,
            "languages": self.languages,
            "download_budget_bytes": self.max_snapshot_bytes,
            "required_space_bytes": self.required_bytes(),
            "pack_files_present": self.directory(data_dir).join("pack.manifest.json").is_file(),
            // Never overwrite a pre-existing app-owned model directory, even
            // when its manifest is incomplete after a crash or disk failure.
            "cache_entry_exists": self.directory(data_dir).exists(),
            "disk_bytes": dir_size_bytes(&self.directory(data_dir)),
            "installed": false,
        })
    }
}

/// Return only the app-owned, allowlisted Pack location. The caller MUST
/// invoke Core Pack admission before using it (a manifest is not proof of
/// validity or a runnable installed model).
pub fn existing_pack_path(id: &str, data_dir: &Path) -> CmdResult<String> {
    let entry = model(id)?;
    let path = entry.directory(data_dir);
    if !path.join("pack.manifest.json").is_file() {
        return Err(CmdError::new(
            "missing",
            "Missing: no downloaded Audio Pack for this model",
        ));
    }
    // The app-managed folder's name alone cannot identify a model. Before
    // forwarding it to Core for cryptographic signature/digest admission,
    // require that its on-disk provenance matches the exact pinned UI choice.
    // Each metadata read is independently bounded, never arbitrary files.
    let manifest = crate::host::read_bounded(&path.join("pack.manifest.json"), MIB)?;
    let meta = crate::host::read_bounded(&path.join("model.meta.json"), MIB)?;
    let manifest: Value = serde_json::from_slice(&manifest)
        .map_err(|_| CmdError::invalid("Invalid: malformed saved Audio Pack manifest"))?;
    let meta: Value = serde_json::from_slice(&meta)
        .map_err(|_| CmdError::invalid("Invalid: malformed saved model provenance"))?;
    if manifest["pack_id"] != expected_pack_id(entry)
        || meta["repository"] != entry.repository
        || meta["revision"] != entry.revision
        || meta["runtime_family"] != medscale_pack::CANDLE_WHISPER_ASR_RUNTIME_ID
    {
        return Err(CmdError::new(
            "denied",
            "Denied: saved Pack identity does not match the selected pinned Whisper model",
        ));
    }
    // These JSON claims are untrusted hints ONLY. The caller must still check
    // the pinned digests and re-admit the entire Pack through Core.
    Ok(path.to_string_lossy().into_owned())
}

/// Whether a packaged build may admit this Pack folder: it must be one model's
/// own folder, and its manifest must list only that model's files, with the weights
/// and metadata pinned in source. Core runs whatever the manifest lists, and a Pack
/// signature can't vouch for it because its seed is public. Hashes the whole Pack.
pub fn pinned_pack_verified(dir: &Path, data_dir: &Path, allow_external: bool) -> bool {
    if allow_external {
        return true;
    }
    let Ok(dir) = dir.canonicalize() else {
        return false;
    };
    MODELS.iter().any(|entry| {
        entry
            .directory(data_dir)
            .canonicalize()
            .is_ok_and(|own| own == dir)
            && pack_matches(&dir, *entry, entry.sha256)
    })
}

fn pack_matches(dir: &Path, entry: Model, pins: [&str; 3]) -> bool {
    manifest_lists_only_this_model(dir, entry, pins[2]) && files_match_pins(dir, entry, pins)
}

fn manifest_lists_only_this_model(dir: &Path, entry: Model, weights_pin: &str) -> bool {
    let read = |name: &str| -> Option<Value> {
        let bytes = crate::host::read_bounded(&dir.join(name), MIB).ok()?;
        serde_json::from_slice(&bytes).ok()
    };
    let (Some(manifest), Some(meta)) = (read("pack.manifest.json"), read("model.meta.json")) else {
        return false;
    };
    let runtime = medscale_pack::CANDLE_WHISPER_ASR_RUNTIME_ID;
    let runtime_matches = manifest["runtime_requirements"]
        .as_str()
        .is_some_and(|text| text.split(';').next() == Some(runtime));
    let Some(artifacts) = manifest["artifacts"].as_array() else {
        return false;
    };
    let listed = |name: &str, kind: &str| {
        artifacts
            .iter()
            .any(|row| row["relative_path"] == name && row["kind"] == kind)
    };
    let weights_pinned = artifacts
        .iter()
        .any(|row| row["relative_path"] == PINNED_FILES[2] && row["digest"] == weights_pin);
    runtime_matches
        && weights_pinned
        && manifest["pack_id"] == expected_pack_id(entry)
        && artifacts.len() == 4
        && listed("config.json", "model_metadata")
        && listed("model.meta.json", "model_metadata")
        && listed("model.safetensors", "safetensors_model")
        && listed("tokenizer.json", "tokenizer_meta")
        && meta["repository"] == entry.repository
        && meta["revision"] == entry.revision
        && meta["runtime_family"] == runtime
}

fn files_match_pins(dir: &Path, entry: Model, pins: [&str; 3]) -> bool {
    PINNED_FILES.iter().zip(pins).all(|(name, pin)| {
        let file = dir.join(name);
        // Refuse an oversized file before spending time hashing it.
        std::fs::metadata(&file).is_ok_and(|m| m.len() <= entry.max_snapshot_bytes)
            && medscale_pack::sha256_file_hex(&file).is_ok_and(|digest| digest == pin)
    })
}

fn expected_pack_id(entry: Model) -> String {
    format!(
        "hf-{}-asr",
        entry.repository.rsplit('/').next().unwrap_or_default()
    )
}

pub fn catalog(data_dir: &Path) -> Vec<Value> {
    MODELS.iter().map(|m| m.describe(data_dir)).collect()
}

/// Pure projection shared by the real filesystem preflight and deterministic
/// low-storage regression tests. Never creates a cache or starts a download.
fn preflight_with_available_bytes(entry: Model, data_dir: &Path, free_bytes: u64) -> Value {
    json!({
        "model": entry.describe(data_dir),
        "free_bytes": free_bytes,
        "required_space_bytes": entry.required_bytes(),
        "enough_space": free_bytes >= entry.required_bytes(),
        "download_started": false,
        "download_requires_explicit_consent": true,
        "cache_entry_exists": entry.directory(data_dir).exists(),
    })
}

pub fn preflight(id: &str, data_dir: &Path) -> CmdResult<Value> {
    let entry = model(id)?;
    // Data dir is Tauri-owned and resolved by startup. No arbitrary user path.
    let free_bytes = fs2::available_space(data_dir)
        .map_err(|_| CmdError::unavailable("Unavailable: cannot measure local free storage"))?;
    Ok(preflight_with_available_bytes(entry, data_dir, free_bytes))
}

/// This is the same fail-closed decision used by the native download command,
/// not merely the browser's disabled-button logic.
fn require_download_space(status: &Value) -> CmdResult<()> {
    if status["enough_space"] != true {
        return Err(CmdError::invalid(
            "Invalid: insufficient local storage for model staging",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_model_pins_three_full_sha256_digests() {
        for entry in MODELS {
            for digest in entry.sha256 {
                assert_eq!(digest.len(), 64, "{}", entry.id);
                assert!(
                    digest
                        .chars()
                        .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
                    "{}",
                    entry.id
                );
            }
        }
    }

    use super::*;

    #[test]
    fn catalog_sources_are_the_admitted_whisper_pins() {
        for entry in MODELS {
            assert!(medscale_pack::ASR_SOURCES.contains(&(entry.repository, entry.revision)));
            assert_eq!(entry.revision.len(), 40);
            assert!(entry.required_bytes() > entry.max_snapshot_bytes);
        }
        assert_eq!(MODELS.len(), medscale_pack::ASR_SOURCES.len());
    }

    #[test]
    fn low_storage_preflight_blocks_native_download_at_budget_boundary_without_side_effects() {
        let root = std::env::temp_dir().join(format!(
            "medscale-low-space-preflight-{}",
            std::process::id()
        ));
        let data_dir = root.join("nonexistent-model-cache");
        assert!(
            !data_dir.exists(),
            "test requires an absent cache directory"
        );
        let entry = model("whisper-tiny-en").unwrap();
        let required = entry.required_bytes();
        assert!(required > 0);

        for available in [0, required - 1] {
            let status = preflight_with_available_bytes(entry, &data_dir, available);
            assert_eq!(status["free_bytes"], available);
            assert_eq!(status["required_space_bytes"], required);
            assert_eq!(status["enough_space"], false);
            assert_eq!(status["download_started"], false);
            assert_eq!(status["download_requires_explicit_consent"], true);
            assert_eq!(status["cache_entry_exists"], false);
            let denied = require_download_space(&status).unwrap_err();
            assert_eq!(denied.kind, "invalid");
            assert!(denied.message.contains("insufficient local storage"));
            assert!(
                !data_dir.exists(),
                "preflight must never create a model cache"
            );
        }

        let exact = preflight_with_available_bytes(entry, &data_dir, required);
        assert_eq!(exact["enough_space"], true);
        require_download_space(&exact).unwrap();
        assert!(
            !data_dir.exists(),
            "budget boundary test must remain read-only"
        );
    }

    fn write_pack(dir: &Path, entry: Model) -> [String; 3] {
        std::fs::create_dir_all(dir).unwrap();
        for name in PINNED_FILES {
            std::fs::write(dir.join(name), name.as_bytes()).unwrap();
        }
        let digest = |name: &str| medscale_pack::sha256_file_hex(&dir.join(name)).unwrap();
        let pins = PINNED_FILES.map(digest);
        std::fs::write(
            dir.join("model.meta.json"),
            json!({
                "repository": entry.repository,
                "revision": entry.revision,
                "runtime_family": medscale_pack::CANDLE_WHISPER_ASR_RUNTIME_ID,
            })
            .to_string(),
        )
        .unwrap();
        std::fs::write(
            dir.join("pack.manifest.json"),
            json!({
                "pack_id": expected_pack_id(entry),
                "runtime_requirements": format!(
                    "{};synthetic_only=true",
                    medscale_pack::CANDLE_WHISPER_ASR_RUNTIME_ID
                ),
                "artifacts": [
                    {"relative_path": "config.json", "kind": "model_metadata", "digest": pins[0]},
                    {"relative_path": "model.meta.json", "kind": "model_metadata", "digest": "aa"},
                    {"relative_path": "model.safetensors", "kind": "safetensors_model", "digest": pins[2]},
                    {"relative_path": "tokenizer.json", "kind": "tokenizer_meta", "digest": pins[1]},
                ],
            })
            .to_string(),
        )
        .unwrap();
        pins
    }

    #[test]
    fn a_packaged_build_admits_only_a_models_own_folder_with_its_pinned_pack() {
        let root =
            std::env::temp_dir().join(format!("medscale-pinned-pack-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let entry = model("whisper-tiny-en").unwrap();
        let own = entry.directory(&root);
        let outside = root.join("elsewhere");
        let pins = write_pack(&own, entry);
        write_pack(&outside, entry);
        let pins = [pins[0].as_str(), pins[1].as_str(), pins[2].as_str()];

        // The test pack holds no real weights, so the source pins refuse it, and a
        // folder that isn't a model's own is refused however complete it looks.
        assert!(!pinned_pack_verified(&own, &root, false));
        assert!(!pinned_pack_verified(&outside, &root, false));
        assert!(!pinned_pack_verified(&root.join("missing"), &root, false));
        assert!(pinned_pack_verified(&outside, &root, true));
        assert!(pack_matches(&own, entry, pins));

        // Pinned files left in place, but the manifest points Core at other weights.
        let manifest_path = own.join("pack.manifest.json");
        let good = std::fs::read_to_string(&manifest_path).unwrap();
        let mut swapped: Value = serde_json::from_str(&good).unwrap();
        swapped["artifacts"][2]["relative_path"] = json!("evil.safetensors");
        std::fs::write(&manifest_path, swapped.to_string()).unwrap();
        assert!(!pack_matches(&own, entry, pins), "other weights listed");

        let mut extra: Value = serde_json::from_str(&good).unwrap();
        extra["artifacts"].as_array_mut().unwrap().push(
            json!({"relative_path": "evil.onnx", "kind": "safetensors_model", "digest": "aa"}),
        );
        std::fs::write(&manifest_path, extra.to_string()).unwrap();
        assert!(!pack_matches(&own, entry, pins), "extra artifact listed");

        let mut other_digest: Value = serde_json::from_str(&good).unwrap();
        other_digest["artifacts"][2]["digest"] = json!("aa");
        std::fs::write(&manifest_path, other_digest.to_string()).unwrap();
        assert!(!pack_matches(&own, entry, pins), "weights digest changed");

        let mut runtime: Value = serde_json::from_str(&good).unwrap();
        runtime["runtime_requirements"] = json!("onnx;synthetic_only=true");
        std::fs::write(&manifest_path, runtime.to_string()).unwrap();
        assert!(!pack_matches(&own, entry, pins), "other runtime");

        let mut id: Value = serde_json::from_str(&good).unwrap();
        id["pack_id"] = json!("hf-other-asr");
        std::fs::write(&manifest_path, id.to_string()).unwrap();
        assert!(!pack_matches(&own, entry, pins), "other Pack id");
        std::fs::write(&manifest_path, &good).unwrap();

        let meta_path = own.join("model.meta.json");
        let good_meta = std::fs::read_to_string(&meta_path).unwrap();
        let mut meta: Value = serde_json::from_str(&good_meta).unwrap();
        meta["revision"] = json!("other");
        std::fs::write(&meta_path, meta.to_string()).unwrap();
        assert!(!pack_matches(&own, entry, pins), "other revision");
        std::fs::write(&meta_path, &good_meta).unwrap();

        // An oversized, swapped or missing file.
        let small = Model {
            max_snapshot_bytes: 1,
            ..entry
        };
        assert!(!files_match_pins(&own, small, pins), "oversized file");
        std::fs::write(own.join("model.safetensors"), b"swapped").unwrap();
        assert!(!pack_matches(&own, entry, pins), "swapped weights");
        std::fs::remove_file(own.join("model.safetensors")).unwrap();
        assert!(!pack_matches(&own, entry, pins), "missing weights");
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// The check must accept what the real builder writes, or it would refuse every
    /// genuine download. Pins come from this snapshot, since it holds no real weights.
    #[test]
    fn the_pack_builders_real_output_passes_the_check() {
        let root = std::env::temp_dir().join(format!("medscale-built-pack-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let entry = model("whisper-tiny-en").unwrap();
        let snapshot = root.join("snapshot");
        std::fs::create_dir_all(&snapshot).unwrap();
        std::fs::write(
            snapshot.join("config.json"),
            br#"{"max_target_positions":448}"#,
        )
        .unwrap();
        std::fs::write(snapshot.join("tokenizer.json"), b"{}").unwrap();
        std::fs::write(snapshot.join("model.safetensors"), b"synthetic weights").unwrap();
        let digests =
            PINNED_FILES.map(|name| medscale_pack::sha256_file_hex(&snapshot.join(name)).unwrap());
        let siblings: Vec<Value> = PINNED_FILES
            .iter()
            .zip(&digests)
            .map(|(name, digest)| json!({"rfilename": name, "lfs": {"sha256": digest}}))
            .collect();
        let meta: medscale_pack::HfRepoMetadata = serde_json::from_value(json!({
            "id": entry.repository,
            "sha": entry.revision,
            "siblings": siblings,
        }))
        .unwrap();
        let built = entry.directory(&root);
        medscale_pack::build_asr_pack(&meta, &snapshot, &built).unwrap();
        let pins = [
            digests[0].as_str(),
            digests[1].as_str(),
            digests[2].as_str(),
        ];
        assert!(pack_matches(&built, entry, pins));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn preflight_denies_unknown_models_before_filesystem_access() {
        assert!(model("../whisper").is_err());
        assert!(model("whisper-tiny-en/../fake").is_err());
        assert!(model("https://example.com/model").is_err());
    }

    #[test]
    fn saved_model_path_is_allowlisted_and_never_requires_new_download() {
        let root =
            std::env::temp_dir().join(format!("medscale-recover-pack-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        assert!(existing_pack_path("whisper-tiny-en", &root).is_err());
        assert!(existing_pack_path("../../secret", &root).is_err());
        let folder = root.join("audio-models").join("whisper-tiny-en");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("pack.manifest.json"), b"{}").unwrap();
        assert!(existing_pack_path("whisper-tiny-en", &root).is_err());
        std::fs::write(
            folder.join("pack.manifest.json"),
            br#"{"pack_id":"hf-whisper-tiny.en-asr"}"#,
        )
        .unwrap();
        std::fs::write(
            folder.join("model.meta.json"),
            br#"{"repository":"openai/whisper-tiny","revision":"169d4a4341b33bc18d8881c4b69c2e104e1cc0af","runtime_family":"candle_whisper_asr_v1"}"#,
        )
        .unwrap();
        assert_eq!(
            existing_pack_path("whisper-tiny-en", &root)
                .unwrap_err()
                .kind,
            "denied",
            "a different signed model source cannot masquerade as Whisper Tiny English"
        );
        std::fs::write(
            folder.join("model.meta.json"),
            br#"{"repository":"openai/whisper-tiny.en","revision":"87c7102498dcde7456f24cfd30239ca606ed9063","runtime_family":"candle_whisper_asr_v1"}"#,
        )
        .unwrap();
        assert_eq!(
            existing_pack_path("whisper-tiny-en", &root).unwrap(),
            folder.to_string_lossy()
        );
        // These hints only identify the candidate. Core still verifies
        // manifest signatures and artifact digests during admission.
        assert!(!root.join("audio-models").join("whisper-base-en").exists());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn preflight_reports_existing_complete_and_incomplete_cache_without_writing() {
        let root = std::env::temp_dir().join(format!(
            "medscale-existing-model-guard-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let target = root.join("audio-models").join("whisper-tiny-en");
        std::fs::create_dir_all(&target).unwrap();
        let entries = catalog(&root);
        let english = entries
            .iter()
            .find(|v| v["id"] == "whisper-tiny-en")
            .unwrap();
        assert_eq!(english["cache_entry_exists"], true);
        assert_eq!(english["pack_files_present"], false);
        let check = preflight("whisper-tiny-en", &root).unwrap();
        assert_eq!(check["cache_entry_exists"], true);
        // A partial cache must not be misrepresented as a verified Pack.
        std::fs::write(target.join("pack.manifest.json"), b"{}").unwrap();
        let cached = catalog(&root);
        let english = cached
            .iter()
            .find(|v| v["id"] == "whisper-tiny-en")
            .unwrap();
        assert_eq!(english["cache_entry_exists"], true);
        assert_eq!(english["pack_files_present"], true);
        let other = cached
            .iter()
            .find(|v| v["id"] == "whisper-base-en")
            .unwrap();
        assert_eq!(other["cache_entry_exists"], false);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn catalog_is_read_only_and_does_not_create_model_folders() {
        let path = std::env::temp_dir()
            .join(format!("medscale-model-preflight-{}", std::process::id()))
            .join("unused");
        let entries = catalog(&path);
        assert_eq!(entries.len(), 5);
        assert!(entries.iter().all(|entry| entry["installed"] == false));
        assert!(
            entries
                .iter()
                .all(|entry| entry["cache_entry_exists"] == false)
        );
        assert!(!path.exists());
    }
}

// Acquisition is deliberately separate from Core session setup: a worker
// downloads verified *data-only* files into an app-owned temporary folder,
// builds the existing signed Pack, then the UI asks the existing Core
// audio_admit_asr_pack command to activate it.
use std::fs::{self, File};
use std::io::{Read, Write};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;

use medscale_pack::HfRepoMetadata;
use serde::Serialize;
use url::Url;

use crate::host::Host;

#[derive(Clone, Default, Serialize)]
pub struct DownloadStatus {
    pub state: String,
    pub model_id: Option<String>,
    pub bytes_downloaded: u64,
    pub bytes_total: u64,
    #[serde(skip_serializing)]
    pub pack_dir: Option<String>,
    pub message: Option<String>,
}

#[derive(Default)]
pub struct DownloadCoordinator {
    pub active: bool,
    pub cancel: Option<Arc<AtomicBool>>,
    pub status: DownloadStatus,
}

fn safe_url(value: &Url) -> Result<(), String> {
    let host = value.host_str().ok_or("missing download host")?;
    if value.scheme() != "https"
        || value.username() != ""
        || value.password().is_some()
        || value.port().is_some_and(|port| port != 443)
        || !(host == "huggingface.co"
            || host.ends_with(".huggingface.co")
            || host.ends_with(".hf.co"))
    {
        return Err("Download redirected to an unapproved server".into());
    }
    Ok(())
}

fn http_agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .https_only(true)
        .proxy(None)
        .max_redirects(0)
        .timeout_per_call(Some(Duration::from_secs(90)))
        .timeout_recv_body(Some(Duration::from_secs(180)))
        .user_agent("MedScale/0.1 local-audio-model-installer")
        .build()
        .new_agent()
}

/// Apply the same byte bound and cancellation contract to HTTP streams and
/// pure, deterministic in-memory tests. Never trust the Content-Length header.
fn copy_bounded(
    reader: &mut impl Read,
    limit: u64,
    cancel: &AtomicBool,
    mut on_bytes: impl FnMut(&[u8]) -> Result<(), String>,
) -> Result<u64, String> {
    let mut buf = [0u8; 64 * 1024];
    let mut received = 0u64;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("Download cancelled".into());
        }
        let n = reader
            .read(&mut buf)
            .map_err(|_| "Download stream interrupted".to_owned())?;
        if n == 0 {
            break;
        }
        received = received
            .checked_add(n as u64)
            .ok_or("Download exceeded the selected model's byte limit")?;
        if received > limit {
            return Err("Download exceeded the selected model's byte limit".into());
        }
        on_bytes(&buf[..n])?;
    }
    if received == 0 {
        return Err("Download returned an empty file".into());
    }
    Ok(received)
}

/// Every byte is checked against a hard limit, regardless of Content-Length.
/// Redirect targets are constrained by the Hub's published HTTPS domains.
/// Accepts only caller-supplied, pinned paths; never an arbitrary UI URL.
fn fetch_bounded(
    agent: &ureq::Agent,
    url: &Url,
    limit: u64,
    cancel: &AtomicBool,
    mut on_bytes: impl FnMut(&[u8]) -> Result<(), String>,
) -> Result<u64, String> {
    let mut next = url.clone();
    for _ in 0..6 {
        safe_url(&next)?;
        if cancel.load(Ordering::Relaxed) {
            return Err("Download cancelled".into());
        }
        let mut response = agent
            .get(next.as_str())
            .call()
            .map_err(|_| "Network request failed; check connection and retry".to_owned())?;
        let code = response.status().as_u16();
        if matches!(code, 301 | 302 | 303 | 307 | 308) {
            let location = response
                .headers()
                .get("location")
                .and_then(|value| value.to_str().ok())
                .ok_or("Download redirect has no Location")?;
            next = next
                .join(location)
                .map_err(|_| "Download redirect is invalid".to_owned())?;
            continue;
        }
        if code != 200 {
            return Err(format!("Download HTTP status {code}"));
        }
        let mut reader = response.body_mut().as_reader();
        return copy_bounded(&mut reader, limit, cancel, &mut on_bytes);
    }
    Err("Too many download redirects".into())
}

fn set_progress(
    shared: &Arc<Mutex<DownloadCoordinator>>,
    state: &str,
    bytes_downloaded: u64,
    bytes_total: u64,
) {
    if let Ok(mut current) = shared.lock() {
        current.status.state = state.to_owned();
        current.status.bytes_downloaded = bytes_downloaded;
        current.status.bytes_total = bytes_total;
    }
}

/// Removes what a killed or crashed download left behind, which can be a whole
/// extra copy of a model. The instance lock and the coordinator mean nothing else
/// can be downloading now, so any `.download-*` folder here is abandoned. Only
/// real folders with that app-owned prefix go; a failure just leaves them.
fn dir_size_bytes(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return 0;
    };
    if meta.file_type().is_symlink() {
        return 0;
    }
    if meta.is_file() {
        return meta.len();
    }
    if !meta.is_dir() {
        return 0;
    }
    let mut total = 0_u64;
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        if ft.is_file() {
            total = total.saturating_add(entry.metadata().map(|m| m.len()).unwrap_or(0));
        } else if ft.is_dir() {
            total = total.saturating_add(dir_size_bytes(&entry.path()));
        }
    }
    total
}

fn list_partial_download_dirs(audio_root: &Path) -> Vec<std::path::PathBuf> {
    let Ok(entries) = fs::read_dir(audio_root) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| {
            let is_stage = entry
                .file_name()
                .to_str()
                .is_some_and(|name| name.starts_with(".download-"));
            let is_folder = entry
                .file_type()
                .is_ok_and(|kind| kind.is_dir() && !kind.is_symlink());
            is_stage && is_folder
        })
        .map(|entry| entry.path())
        .collect()
}

fn sweep_interrupted_downloads(root: &Path) {
    for path in list_partial_download_dirs(root) {
        let _ = fs::remove_dir_all(path);
    }
}

/// Startup housekeeping: removes abandoned `.download-*` staging folders inside `<data_dir>/audio-models`.
pub fn sweep_idle_partials(data_dir: &Path) {
    sweep_interrupted_downloads(&data_dir.join("audio-models"));
}

/// Reports local disk usage of installed Whisper models and orphaned `.download-*` staging folders.
pub fn storage_summary(host: &Host) -> CmdResult<Value> {
    let download_active = host
        .model_download
        .lock()
        .map_err(|_| CmdError::unavailable("Unavailable: model download state"))?
        .active;
    let data_dir = {
        let state = host
            .state
            .lock()
            .map_err(|_| CmdError::new("internal", "Internal: host state lock poisoned"))?;
        state.data_dir()?.to_path_buf()
    };
    let audio_root = data_dir.join("audio-models");
    let mut models = Vec::with_capacity(MODELS.len());
    let mut total_model_bytes = 0_u64;
    for entry in MODELS {
        let dir = entry.directory(&data_dir);
        let bytes = dir_size_bytes(&dir);
        total_model_bytes = total_model_bytes.saturating_add(bytes);
        models.push(json!({
            "id": entry.id,
            "name": entry.name,
            "disk_bytes": bytes,
            "cache_entry_exists": dir.exists(),
        }));
    }
    let partial_dirs = list_partial_download_dirs(&audio_root);
    let partial_folders = partial_dirs.len() as u64;
    let partial_bytes = partial_dirs
        .iter()
        .fold(0_u64, |acc, p| acc.saturating_add(dir_size_bytes(p)));
    let free_bytes = fs2::available_space(&data_dir).ok();
    Ok(json!({
        "models": models,
        "total_model_bytes": total_model_bytes,
        "partial_folders": partial_folders,
        "partial_bytes": partial_bytes,
        "free_bytes": free_bytes,
        "download_active": download_active,
    }))
}

/// Removes orphaned `.download-*` staging directories when no Whisper download is running.
pub fn sweep_partials(host: &Host) -> CmdResult<Value> {
    let manager = host
        .model_download
        .lock()
        .map_err(|_| CmdError::unavailable("Unavailable: model download state"))?;
    if manager.active {
        return Err(CmdError::new(
            "conflict",
            "Conflict: wait for or cancel the active model download first",
        ));
    }
    let data_dir = {
        let state = host
            .state
            .lock()
            .map_err(|_| CmdError::new("internal", "Internal: host state lock poisoned"))?;
        state.data_dir()?.to_path_buf()
    };
    let audio_root = data_dir.join("audio-models");
    let mut removed_folders = 0_u64;
    let mut failed_folders = 0_u64;
    let mut freed_bytes = 0_u64;
    for path in list_partial_download_dirs(&audio_root) {
        let bytes = dir_size_bytes(&path);
        if fs::remove_dir_all(&path).is_ok() {
            removed_folders += 1;
            freed_bytes = freed_bytes.saturating_add(bytes);
        } else {
            failed_folders += 1;
        }
    }
    Ok(json!({
        "removed_folders": removed_folders,
        "failed_folders": failed_folders,
        "freed_bytes": freed_bytes,
    }))
}

fn acquire(
    entry: Model,
    data_dir: &Path,
    cancel: &AtomicBool,
    shared: &Arc<Mutex<DownloadCoordinator>>,
) -> Result<String, String> {
    let root = data_dir.join("audio-models");
    fs::create_dir_all(&root).map_err(|_| "Cannot create application model cache")?;
    let final_pack = entry.directory(data_dir);
    if final_pack.exists() {
        return Err(
            "This model directory already exists; use the existing Pack or inspect it first".into(),
        );
    }
    sweep_interrupted_downloads(&root);
    // Fixed, app-owned name with exclusive create; never overwrite a prior attempt.
    let work = root.join(format!(".download-{}-{}", entry.id, std::process::id()));
    fs::create_dir(&work)
        .map_err(|_| "Existing temporary download; refusing to overwrite".to_owned())?;
    let run = || -> Result<String, String> {
        let snapshot = work.join("snapshot");
        let signed = work.join("pack");
        fs::create_dir(&snapshot).map_err(|_| "Cannot create temporary snapshot")?;
        fs::create_dir(&signed).map_err(|_| "Cannot create temporary Pack")?;

        let agent = http_agent();
        // Use a fixed Hub API endpoint rather than deriving paths from redirects.
        let metadata_url = Url::parse(&format!(
            "https://huggingface.co/api/models/{}/revision/{}?blobs=true",
            entry.repository, entry.revision,
        ))
        .map_err(|_| "Invalid pinned metadata endpoint")?;
        let mut metadata_bytes = Vec::new();
        fetch_bounded(&agent, &metadata_url, 3 * MIB, cancel, |chunk| {
            metadata_bytes.extend_from_slice(chunk);
            Ok(())
        })?;
        let meta: HfRepoMetadata = serde_json::from_slice(&metadata_bytes)
            .map_err(|_| "Model metadata is not valid JSON")?;
        if meta.id != entry.repository
            || meta.sha != entry.revision
            || meta.private
            || !matches!(
                meta.gated,
                serde_json::Value::Null | serde_json::Value::Bool(false)
            )
        {
            return Err(
                "Hugging Face model metadata did not match the approved pinned revision".into(),
            );
        }
        let names = PINNED_FILES;
        let mut total = 0u64;
        for name in names {
            let sibling = meta
                .siblings
                .iter()
                .find(|row| row.rfilename == name)
                .ok_or("Pinned Hub snapshot is missing a required model file")?;
            let size = sibling
                .size
                .or_else(|| sibling.lfs.as_ref().and_then(|l| l.size));
            let limit = if name == "model.safetensors" {
                entry.max_snapshot_bytes
            } else {
                16 * MIB
            };
            if size.is_some_and(|s| s == 0 || s > limit) {
                return Err("Pinned model file exceeds the allowed download size".into());
            }
            total = total.saturating_add(size.unwrap_or(limit));
        }
        if total > entry.max_snapshot_bytes {
            return Err("Pinned snapshot exceeds the declared download budget".into());
        }
        let remaining = fs2::available_space(data_dir)
            .map_err(|_| "Cannot check storage before downloading")?;
        if remaining < entry.required_bytes() {
            return Err(
                "Not enough free disk space for the verified model and temporary Pack".into(),
            );
        }

        let mut downloaded = 0u64;
        set_progress(shared, "downloading", downloaded, total);
        for name in names {
            let limit = if name == "model.safetensors" {
                entry.max_snapshot_bytes
            } else {
                16 * MIB
            };
            let source = Url::parse(&format!(
                "https://huggingface.co/{}/resolve/{}/{}",
                entry.repository, entry.revision, name
            ))
            .map_err(|_| "Invalid approved download URL")?;
            let mut output =
                File::create(snapshot.join(name)).map_err(|_| "Cannot write the model snapshot")?;
            fetch_bounded(&agent, &source, limit, cancel, |chunk| {
                output
                    .write_all(chunk)
                    .map_err(|_| "Cannot write model download")?;
                downloaded += chunk.len() as u64;
                set_progress(shared, "downloading", downloaded, total);
                Ok(())
            })?;
            output
                .sync_all()
                .map_err(|_| "Cannot flush verified snapshot to disk")?;
        }
        if cancel.load(Ordering::Relaxed) {
            return Err("Download cancelled".into());
        }
        set_progress(shared, "verifying", downloaded, total);
        for (name, pinned) in names.iter().zip(entry.sha256) {
            let digest = medscale_pack::sha256_file_hex(&snapshot.join(name))
                .map_err(|_| "Cannot read the downloaded model files")?;
            if digest != pinned {
                return Err("Downloaded files do not match the pinned model digests".into());
            }
        }
        // This verifies the three files against the immutable Hub metadata
        // (LFS SHA-256 or Git blob hash) before signing the Pack. No weights
        // are loaded as executable code.
        medscale_pack::build_asr_pack(&meta, &snapshot, &signed)
            .map_err(|_| "Downloaded files failed pinned hash or Pack verification")?;
        if cancel.load(Ordering::Relaxed) {
            return Err("Download cancelled".into());
        }
        if final_pack.exists() {
            return Err("Destination appeared during download; refusing to overwrite".into());
        }
        fs::rename(&signed, &final_pack)
            .map_err(|_| "Could not publish verified Pack atomically")?;
        Ok(final_pack.to_string_lossy().to_string())
    };
    let result = run();
    // Only remove our own directory, created exclusively above. Do not
    // remove final Pack on a cancellation occurring after atomic publication.
    let _ = fs::remove_dir_all(&work);
    result
}

pub fn start(host: &Host, model_id: String, consent: bool) -> CmdResult<Value> {
    if !consent {
        return Err(CmdError::new(
            "denied",
            "Denied: model download needs explicit consent",
        ));
    }
    let entry = model(&model_id)?;
    let data_dir = host
        .state
        .lock()
        .map_err(|_| CmdError::unavailable("Unavailable: desktop state"))?
        .data_dir()?
        .to_path_buf();
    // An existing (even incomplete) model cache must be examined or
    // activated, not overwritten by a second download. Check this before
    // disk budget so existing cached models work with little free space.
    if entry.directory(&data_dir).exists() {
        return Err(CmdError::new(
            "conflict",
            "Conflict: saved model directory exists; activate the saved Pack or inspect the cache",
        ));
    }
    let status = preflight(&model_id, &data_dir)?;
    require_download_space(&status)?;
    let mut manager = host
        .model_download
        .lock()
        .map_err(|_| CmdError::unavailable("Unavailable: model download state"))?;
    if manager.active {
        return Err(CmdError::new(
            "conflict",
            "Conflict: another model download is active",
        ));
    }
    let cancel = Arc::new(AtomicBool::new(false));
    manager.active = true;
    manager.cancel = Some(Arc::clone(&cancel));
    manager.status = DownloadStatus {
        state: "downloading".into(),
        model_id: Some(model_id),
        bytes_total: entry.max_snapshot_bytes,
        ..Default::default()
    };
    let downloads = Arc::clone(&host.model_download);
    std::thread::spawn(move || {
        let result = acquire(entry, &data_dir, &cancel, &downloads);
        if let Ok(mut state) = downloads.lock() {
            state.active = false;
            state.cancel = None;
            match result {
                Ok(path) => {
                    state.status.state = "ready".into();
                    state.status.pack_dir = Some(path);
                    state.status.message = None;
                }
                Err(error) => {
                    state.status.state = if cancel.load(Ordering::Relaxed) {
                        "cancelled".into()
                    } else {
                        "error".into()
                    };
                    state.status.message = Some(error);
                }
            }
        }
    });
    Ok(json!({"started": true, "model_id": entry.id}))
}

pub fn status(host: &Host) -> CmdResult<Value> {
    let manager = host
        .model_download
        .lock()
        .map_err(|_| CmdError::unavailable("Unavailable: model download state"))?;
    Ok(json!(manager.status))
}

pub fn cancel(host: &Host) -> CmdResult<Value> {
    let manager = host
        .model_download
        .lock()
        .map_err(|_| CmdError::unavailable("Unavailable: model download state"))?;
    if !manager.active {
        return Err(CmdError::new(
            "conflict",
            "Conflict: no model download is active",
        ));
    }
    if let Some(cancel) = &manager.cancel {
        cancel.store(true, Ordering::Relaxed);
    }
    Ok(json!({"cancel_requested": true}))
}

/// Removes only the app-owned cache directory for one allowlisted Whisper model
/// (Issue #459: recover from a damaged or incomplete saved model without manual
/// file deletion). Refuses unknown IDs, symlinks, and active downloads.
pub fn remove_saved_model(host: &Host, model_id: &str) -> CmdResult<Value> {
    let entry = model(model_id)?;
    let mut manager = host
        .model_download
        .lock()
        .map_err(|_| CmdError::unavailable("Unavailable: model download state"))?;
    if manager.active {
        return Err(CmdError::new(
            "conflict",
            "Conflict: wait for or cancel the active model download first",
        ));
    }
    let data_dir = {
        let state = host
            .state
            .lock()
            .map_err(|_| CmdError::new("internal", "Internal: host state lock poisoned"))?;
        state.data_dir()?.to_path_buf()
    };
    let target = remove_saved_model_dir(entry, &data_dir)?;
    let pack_id = expected_pack_id(entry);
    let pack_oid = medscale_contracts::objects::OpaqueId::new(&pack_id);
    if let Ok(mut state) = host.state.lock() {
        if let Ok(packs) = state.packs()
            && packs
                .packs_list()
                .is_ok_and(|list| list.iter().any(|p| p.pack_id == pack_oid))
        {
            let _ = packs.packs_remove_local(&pack_oid, true);
        }
        if let Some(ws) = state.workspace.as_mut() {
            let matches_saved = crate::host::load_asr_pack_for(ws)
                .is_some_and(|saved| Path::new(&saved) == target.as_path());
            if matches_saved {
                let _ = crate::host::save_asr_pack_for(ws, None);
            }
            let admitted_in_ws = ws
                .session
                .packs_list()
                .is_ok_and(|list| list.iter().any(|p| p.pack_id == pack_oid));
            if admitted_in_ws {
                let _ = ws.session.packs_remove_local(&pack_oid, true);
            }
            if matches_saved || admitted_in_ws {
                ws.session.clear_local_asr_engine();
            }
        }
    }
    if manager.status.model_id.as_deref() == Some(entry.id)
        || manager
            .status
            .pack_dir
            .as_deref()
            .is_some_and(|p| Path::new(p) == target.as_path())
    {
        manager.status = DownloadStatus::default();
    }
    Ok(json!({ "model_id": entry.id, "removed": true }))
}

fn remove_saved_model_dir(entry: Model, data_dir: &Path) -> CmdResult<std::path::PathBuf> {
    let target = entry.directory(data_dir);
    let meta = match fs::symlink_metadata(&target) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(CmdError::new(
                "missing",
                "Missing: no saved model folder exists for this model",
            ));
        }
        Err(_) => {
            return Err(CmdError::unavailable(
                "Unavailable: could not inspect the saved model folder",
            ));
        }
    };
    if meta.file_type().is_symlink() {
        return Err(CmdError::new(
            "denied",
            "Denied: refusing to remove a symbolic link inside audio-models",
        ));
    }
    if !meta.is_dir() {
        return Err(CmdError::invalid(
            "Invalid: saved model entry is not a directory",
        ));
    }
    fs::remove_dir_all(&target).map_err(|_| {
        CmdError::unavailable("Unavailable: could not remove the saved model folder")
    })?;
    Ok(target)
}

#[cfg(test)]
mod acquisition_tests {
    use super::*;

    #[test]
    fn downloader_refuses_non_hub_or_non_https_redirects() {
        for raw in [
            "http://huggingface.co/model",
            "https://huggingface.co.evil.test/weights",
            "https://localhost/secret",
            "https://127.0.0.1/model",
            "https://user@huggingface.co/file",
            "https://example.org/data",
            "https://huggingface.co:8080/file",
        ] {
            assert!(safe_url(&Url::parse(raw).unwrap()).is_err(), "{raw}");
        }
        for raw in [
            "https://huggingface.co/openai/whisper-tiny.en",
            "https://cdn-lfs-us-1.hf.co/weight",
            "https://cas-bridge.xethub.hf.co/data",
        ] {
            assert!(safe_url(&Url::parse(raw).unwrap()).is_ok(), "{raw}");
        }
    }

    #[test]
    fn bounded_stream_enforces_exact_limits_without_network() {
        let data = vec![7u8; 128 * 1024];
        let cancel = AtomicBool::new(false);
        let mut received = Vec::new();
        let mut cursor = std::io::Cursor::new(&data);
        let bytes = copy_bounded(&mut cursor, data.len() as u64, &cancel, |chunk| {
            received.extend_from_slice(chunk);
            Ok(())
        })
        .unwrap();
        assert_eq!(bytes, data.len() as u64);
        assert_eq!(received, data);

        let mut cursor = std::io::Cursor::new(&data);
        let oversized = copy_bounded(&mut cursor, 64 * 1024 - 1, &cancel, |_| {
            panic!("oversized chunk must not be written")
        });
        assert_eq!(
            oversized.unwrap_err(),
            "Download exceeded the selected model's byte limit"
        );

        let mut cursor = std::io::Cursor::new(Vec::<u8>::new());
        assert_eq!(
            copy_bounded(&mut cursor, 100, &cancel, |_| Ok(())).unwrap_err(),
            "Download returned an empty file"
        );
    }

    #[test]
    fn cancellation_during_stream_stops_before_second_chunk() {
        let flag = AtomicBool::new(false);
        let mut input = std::io::Cursor::new(vec![3u8; 3 * 64 * 1024]);
        let mut chunks = 0;
        let result = copy_bounded(&mut input, 512 * 1024, &flag, |_| {
            chunks += 1;
            flag.store(true, Ordering::Relaxed);
            Ok(())
        });
        assert_eq!(result.unwrap_err(), "Download cancelled");
        assert_eq!(chunks, 1);
    }

    #[test]
    fn a_new_download_sweeps_only_abandoned_download_folders() {
        let root = std::env::temp_dir().join(format!(
            "medscale-interrupted-download-sweep-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let models = root.join("audio-models");
        let abandoned = models
            .join(".download-whisper-tiny-en-99999")
            .join("snapshot");
        let another = models.join(".download-whisper-base-1").join("pack");
        let installed = models.join("whisper-base");
        std::fs::create_dir_all(&abandoned).unwrap();
        std::fs::create_dir_all(&another).unwrap();
        std::fs::create_dir_all(&installed).unwrap();
        std::fs::write(abandoned.join("model.safetensors"), b"partial").unwrap();
        std::fs::write(installed.join("model.safetensors"), b"installed").unwrap();
        // A file with the prefix isn't a stage this code created.
        std::fs::write(models.join(".download-note.txt"), b"keep").unwrap();

        let coordinator = Arc::new(Mutex::new(DownloadCoordinator::default()));
        let cancelled = AtomicBool::new(true);
        let error = acquire(
            model("whisper-tiny-en").unwrap(),
            &root,
            &cancelled,
            &coordinator,
        )
        .unwrap_err();
        assert_eq!(error, "Download cancelled");

        assert!(!models.join(".download-whisper-tiny-en-99999").exists());
        assert!(!models.join(".download-whisper-base-1").exists());
        assert_eq!(
            std::fs::read(installed.join("model.safetensors")).unwrap(),
            b"installed",
            "an installed model is never swept"
        );
        assert_eq!(
            std::fs::read(models.join(".download-note.txt")).unwrap(),
            b"keep"
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cancelled_acquisition_cleans_only_its_own_temp_folder() {
        let root = std::env::temp_dir().join(format!(
            "medscale-aborted-download-cleanup-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir(&root).unwrap();
        let other = root.join("unrelated-user-file.txt");
        std::fs::write(&other, b"must survive").unwrap();
        let coordinator = Arc::new(Mutex::new(DownloadCoordinator::default()));
        let flag = AtomicBool::new(true);
        let error = acquire(
            model("whisper-tiny-en").unwrap(),
            &root,
            &flag,
            &coordinator,
        )
        .unwrap_err();
        assert_eq!(error, "Download cancelled");
        let stage = root
            .join("audio-models")
            .join(format!(".download-whisper-tiny-en-{}", std::process::id()));
        assert!(!stage.exists(), "cancelled stage must be cleaned");
        assert!(!root.join("audio-models").join("whisper-tiny-en").exists());
        assert_eq!(std::fs::read(&other).unwrap(), b"must survive");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cancellation_never_makes_network_request() {
        let flag = AtomicBool::new(true);
        let agent = http_agent();
        let result = fetch_bounded(
            &agent,
            &Url::parse("https://huggingface.co/openai/whisper-tiny.en").unwrap(),
            1024,
            &flag,
            |_| panic!("unexpected downloaded bytes"),
        );
        assert_eq!(result.unwrap_err(), "Download cancelled");
    }

    #[test]
    fn storage_summary_and_sweep_partials_report_and_reclaim_orphans_without_touching_models() {
        let data_dir = std::env::temp_dir().join(format!(
            "medscale-audio-storage-sweep-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&data_dir);
        let audio_root = data_dir.join("audio-models");
        let saved = audio_root.join("whisper-tiny-en");
        let partial = audio_root.join(".download-whisper-base-99999");
        std::fs::create_dir_all(&saved).unwrap();
        std::fs::create_dir_all(&partial).unwrap();
        std::fs::write(saved.join("model.safetensors"), b"saved-bytes").unwrap();
        std::fs::write(partial.join("model.safetensors"), b"partial-bytes-1234").unwrap();

        let host = Host::default();
        host.state.lock().unwrap().data_dir = Some(data_dir.clone());

        let summary = storage_summary(&host).expect("storage summary");
        assert_eq!(summary["total_model_bytes"], 11);
        assert_eq!(summary["partial_folders"], 1);
        assert_eq!(summary["partial_bytes"], 18);

        let swept = sweep_partials(&host).expect("sweep partials");
        assert_eq!(swept["removed_folders"], 1);
        assert_eq!(swept["freed_bytes"], 18);
        assert!(!partial.exists());
        assert!(saved.join("model.safetensors").is_file());

        let after = storage_summary(&host).expect("storage summary after sweep");
        assert_eq!(after["partial_folders"], 0);
        assert_eq!(after["partial_bytes"], 0);
        assert_eq!(after["total_model_bytes"], 11);
        let _ = std::fs::remove_dir_all(&data_dir);
    }
}

// Explicitly ignored real-network qualification. Only a disposable hosted CI
// runner may set MEDSCALE_QUAL_REAL_MODEL=1; regular tests make no network call.
// Files are public Apache-2.0 model weights, never user recordings.
#[cfg(test)]
mod real_hub_qualification {
    use super::*;

    #[test]
    #[ignore = "requires a disposable CI runner and explicit model-download test opt-in"]
    fn verified_real_tiny_en_download_creates_admissible_pack() {
        if std::env::var("MEDSCALE_QUAL_REAL_MODEL").as_deref() != Ok("1") {
            return;
        }
        let root = std::env::temp_dir().join(format!(
            "medscale-real-whisper-model-ci-{}",
            std::process::id()
        ));
        assert!(
            !root.exists(),
            "test must not overwrite a pre-existing directory"
        );
        std::fs::create_dir(&root).expect("isolated model staging directory");
        struct RemoveOnDrop(std::path::PathBuf);
        impl Drop for RemoveOnDrop {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let _cleanup = RemoveOnDrop(root.clone());
        // CI may select only an allowlisted pinned model; by default keep
        // the existing English qualification workflow unchanged.
        let selected = std::env::var("MEDSCALE_QUAL_MODEL_ID")
            .unwrap_or_else(|_| "whisper-tiny-en".to_owned());
        let entry =
            model(&selected).expect("CI model ID must be an approved immutable Whisper pin");
        let coordinator = Arc::new(Mutex::new(DownloadCoordinator::default()));
        let cancel = AtomicBool::new(false);
        let pack_dir = acquire(entry, &root, &cancel, &coordinator)
            .expect("pinned Hub download, complete digest verification and Pack signing");
        let manifest =
            std::fs::read_to_string(std::path::Path::new(&pack_dir).join("pack.manifest.json"))
                .expect("signed manifest was atomically installed");
        let decoded: serde_json::Value =
            serde_json::from_str(&manifest).expect("Pack manifest JSON");
        let expected_pack_id = format!(
            "hf-{}-asr",
            entry.repository.rsplit('/').next().unwrap_or_default()
        );
        assert_eq!(decoded["pack_id"], expected_pack_id);
        let saved_meta: Value = serde_json::from_slice(
            &std::fs::read(std::path::Path::new(&pack_dir).join("model.meta.json"))
                .expect("verified model provenance was installed"),
        )
        .expect("provenance JSON");
        assert_eq!(saved_meta["repository"], entry.repository);
        assert_eq!(saved_meta["revision"], entry.revision);
        assert_eq!(
            saved_meta["runtime_family"],
            medscale_pack::CANDLE_WHISPER_ASR_RUNTIME_ID
        );
        assert!(
            decoded["trust_root_id"]
                .as_str()
                .is_some_and(|id| !id.is_empty())
        );
        assert!(
            std::path::Path::new(&pack_dir)
                .join("model.safetensors")
                .is_file()
        );
        assert!(
            !root
                .join("audio-models")
                .join(format!(".download-{}-{}", entry.id, std::process::id()))
                .exists(),
            "temporary unverified weights must be removed"
        );
        let status = coordinator.lock().unwrap();
        assert_eq!(status.status.state, "verifying");
        assert!(status.status.bytes_downloaded > 0);
    }

    #[test]
    fn remove_saved_model_clears_damaged_cache_and_leaves_siblings_intact() {
        let root = std::env::temp_dir().join(format!(
            "medscale-remove-saved-model-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let damaged = root.join("audio-models").join("whisper-tiny-en");
        let sibling = root.join("audio-models").join("whisper-base-en");
        fs::create_dir_all(&damaged).unwrap();
        fs::create_dir_all(&sibling).unwrap();
        fs::write(damaged.join("model.safetensors"), b"corrupt-bytes").unwrap();
        fs::write(sibling.join("pack.manifest.json"), b"{}").unwrap();

        let host = Host::default();
        host.state.lock().unwrap().data_dir = Some(root.clone());

        assert_eq!(
            remove_saved_model(&host, "../../escape").unwrap_err().kind,
            "invalid"
        );
        assert_eq!(
            remove_saved_model(&host, "whisper-small-multilingual")
                .unwrap_err()
                .kind,
            "missing"
        );

        let removed = remove_saved_model(&host, "whisper-tiny-en").unwrap();
        assert_eq!(removed["removed"], true);
        assert_eq!(removed["model_id"], "whisper-tiny-en");
        assert!(!damaged.exists());
        assert!(sibling.join("pack.manifest.json").is_file());

        // Catalog now reports cache_entry_exists = false so a fresh download is allowed.
        let entries = catalog(&root);
        let tiny = entries
            .iter()
            .find(|e| e["id"] == "whisper-tiny-en")
            .unwrap();
        assert_eq!(tiny["cache_entry_exists"], false);

        fs::remove_dir_all(&root).unwrap();
    }
}
