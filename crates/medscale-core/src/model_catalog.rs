//! Core surface for the local model catalog and verified snapshot admission
//! (Spec 103). Surfaces (CLI, Desktop) reach `medscale-pack` only through
//! Core. Catalog queries are read-only metadata and need no vault; building a
//! Pack from a snapshot only writes the Pack directory, and admission then goes
//! through the normal `PacksInstallLocal` capability.

use std::collections::BTreeMap;
use std::ops::Deref;
use std::path::Path;
use std::sync::OnceLock;

use medscale_contracts::model_catalog::{CatalogQualificationCounts, ModelQualificationFlags};
use medscale_pack::{
    CatalogFilter, CatalogRow, CatalogSource, CatalogStatus, DeviceFit, DeviceTier,
    EcosystemV4Error, GgufGenerationSnapshot, HfRepoMetadata, RuntimeExpectation,
    TextGenerationSnapshot, TokenClassifierSnapshot, build_gguf_pack, build_text_generation_pack,
    build_token_classifier_pack, diff_catalog_manifests, preflight_model_resources,
    qualify_catalog_row, recommend_catalog_models, render_medscale_model_card, runtime_expectation,
    summarize_catalog_qualifications,
};
use serde::Serialize;

pub use medscale_pack::{CatalogError, ModelCatalog, SnapshotError};

/// Sentinel snapshot path denoting Core's compiled-in `OnceLock`-cached catalog.
pub const BUNDLED_CATALOG_SENTINEL: &str = "bundled://medscale-model-catalog-v3";

/// Query over a catalog snapshot (all fields optional).
#[derive(Debug, Default, Clone)]
pub struct CatalogQuery {
    pub text: Option<String>,
    pub task: Option<String>,
    pub family: Option<String>,
    pub language: Option<String>,
    pub format: Option<String>,
    pub architecture: Option<String>,
    pub license_claim: Option<String>,
    /// Model catalog size tier, for example `Tiny` or `Base`.
    pub tier: Option<String>,
    /// `cpu_portable`, `apple_silicon_only` or `unknown`.
    pub device_fit: Option<String>,
    /// For example `DISCOVERABLE` or `RIGHTS_PENDING`.
    pub status: Option<String>,
    pub max_params: Option<u64>,
    pub max_disk_mb: Option<f64>,
    pub offset: usize,
    pub limit: usize,
}

#[derive(Debug, Serialize)]
pub struct CatalogQueryView {
    pub source: CatalogSource,
    pub total_rows: usize,
    /// Every count is a listing count; none implies download or execution.
    pub status_counts: BTreeMap<CatalogStatus, usize>,
    pub qualification_counts: CatalogQualificationCounts,
    pub total_matching: usize,
    pub next_offset: Option<usize>,
    pub rows: Vec<CatalogRowView>,
}

/// A catalog row plus the pre-download runtime expectation (an expectation
/// from recorded evidence, never a status promotion) and 5-tier qualification flags.
#[derive(Debug, Serialize)]
pub struct CatalogRowView {
    #[serde(flatten)]
    pub row: CatalogRow,
    pub runtime_expectation: RuntimeExpectation,
    pub runtime_explanation: String,
    pub qualification: ModelQualificationFlags,
    pub is_admitted_locally: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum ModelCatalogError {
    #[error(transparent)]
    Catalog(#[from] CatalogError),
    #[error(transparent)]
    Ecosystem(#[from] EcosystemV4Error),
    #[error(transparent)]
    Snapshot(#[from] SnapshotError),
    #[error("unknown {field}: {value}")]
    InvalidArgument { field: &'static str, value: String },
    #[error("repository {0} is not in the catalog")]
    NotInCatalog(String),
    #[error("io: {0}")]
    Io(String),
}

fn parse_device(value: &str) -> Result<DeviceFit, ModelCatalogError> {
    match value {
        "cpu_portable" => Ok(DeviceFit::CpuPortable),
        "apple_silicon_only" => Ok(DeviceFit::AppleSiliconOnly),
        "unknown" => Ok(DeviceFit::Unknown),
        other => Err(ModelCatalogError::InvalidArgument {
            field: "device_fit",
            value: other.into(),
        }),
    }
}

fn parse_status(value: &str) -> Result<CatalogStatus, ModelCatalogError> {
    serde_json::from_value(serde_json::Value::String(value.to_ascii_uppercase())).map_err(|_| {
        ModelCatalogError::InvalidArgument {
            field: "status",
            value: value.into(),
        }
    })
}

/// Imports a locally supplied catalog snapshot (no network access).
pub fn import_catalog(
    repository: &str,
    commit: &str,
    manifest: &[u8],
) -> Result<ModelCatalog, ModelCatalogError> {
    Ok(ModelCatalog::import(repository, commit, manifest)?)
}

fn load(
    manifest: &Path,
    repository: &str,
    commit: &str,
) -> Result<ModelCatalog, ModelCatalogError> {
    let bytes = std::fs::read(manifest).map_err(|e| ModelCatalogError::Io(e.to_string()))?;
    Ok(ModelCatalog::import(repository, commit, &bytes)?)
}

/// Read-only query of a locally supplied catalog snapshot. No network access.
/// Runnable format variants of `repo_id`'s model, best first for `host`
/// (`apple_silicon`, `other`, or `None` for this machine). Read-only; no
/// network. See `medscale_pack::rank_variants`.
pub fn catalog_variants(
    manifest: &Path,
    repository: &str,
    commit: &str,
    repo_id: &str,
    host: Option<&str>,
) -> Result<Vec<medscale_pack::VariantChoice>, ModelCatalogError> {
    let catalog = load(manifest, repository, commit)?;
    let row = catalog
        .resolve(repo_id)
        .ok_or_else(|| ModelCatalogError::NotInCatalog(repo_id.to_owned()))?;
    let host = match host {
        None => medscale_pack::HostPlatform::current(),
        Some("apple_silicon") => medscale_pack::HostPlatform::AppleSilicon,
        Some("other") => medscale_pack::HostPlatform::Other,
        Some(other) => {
            return Err(ModelCatalogError::InvalidArgument {
                field: "host",
                value: other.to_owned(),
            });
        }
    };
    Ok(medscale_pack::rank_variants(&catalog, &row.repo_id, host))
}

/// Extracts a lookup map (`repo_id` / `pack_id` lowercased -> promotion state)
/// from locally admitted Packs so catalog views can reflect admitted state
/// accurately without elevating unverified rows.
#[must_use]
pub fn local_pack_states_map(
    packs: &[medscale_contracts::packs::PackManifestV0],
) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for pack in packs {
        let state = match pack.promotion_state {
            medscale_contracts::packs::PackPromotionState::Current => "current",
            medscale_contracts::packs::PackPromotionState::Candidate => "candidate",
            medscale_contracts::packs::PackPromotionState::LastGreen => "last_green",
            medscale_contracts::packs::PackPromotionState::Canary => "canary",
        }
        .to_owned();
        map.insert(pack.pack_id.as_str().to_ascii_lowercase(), state.clone());
        if let Some(after_hf) = pack.sbom_ref.strip_prefix("hf:")
            && let Some(repo) = after_hf.split('@').next()
            && !repo.is_empty()
        {
            map.insert(repo.to_ascii_lowercase(), state.clone());
        }
        if let Some(after_url) = pack.rights_uri.strip_prefix("https://huggingface.co/") {
            let mut parts = after_url.split('/');
            if let (Some(owner), Some(name)) = (parts.next(), parts.next())
                && !owner.is_empty()
                && !name.is_empty()
            {
                map.insert(format!("{owner}/{name}").to_ascii_lowercase(), state);
            }
        }
    }
    map
}

fn build_row_view(row: &CatalogRow, local_states: &BTreeMap<String, String>) -> CatalogRowView {
    let expectation = runtime_expectation(row);
    let runtime_explanation = expectation.explanation();
    let local_promo = local_states
        .get(&row.repo_id.to_ascii_lowercase())
        .or_else(|| local_states.get(&row.medscale_catalog_id.to_ascii_lowercase()))
        .or_else(|| local_states.get(&row.medscale_id.to_ascii_lowercase()))
        .map(String::as_str);
    let qualification = qualify_catalog_row(row, local_promo);
    CatalogRowView {
        row: row.clone(),
        runtime_expectation: expectation,
        runtime_explanation,
        is_admitted_locally: qualification.local_pack_admitted,
        qualification,
    }
}

pub fn query_catalog_snapshot(
    manifest: &Path,
    repository: &str,
    commit: &str,
    query: &CatalogQuery,
) -> Result<CatalogQueryView, ModelCatalogError> {
    query_catalog_snapshot_with_local_packs(manifest, repository, commit, query, &BTreeMap::new())
}

pub fn query_catalog_snapshot_with_local_packs(
    manifest: &Path,
    repository: &str,
    commit: &str,
    query: &CatalogQuery,
    local_states: &BTreeMap<String, String>,
) -> Result<CatalogQueryView, ModelCatalogError> {
    let catalog = resolve_catalog(
        (!manifest.as_os_str().is_empty()).then_some(manifest),
        Some(repository),
        Some(commit),
    )?;
    let filter = CatalogFilter {
        text: query.text.clone(),
        task: query.task.clone(),
        family: query.family.clone(),
        language: query.language.clone(),
        format: query.format.clone(),
        architecture: query.architecture.clone(),
        license_claim: query.license_claim.clone(),
        tier: query.tier.clone(),
        device_fit: query.device_fit.as_deref().map(parse_device).transpose()?,
        status: query.status.as_deref().map(parse_status).transpose()?,
        max_params: query.max_params,
        max_disk_mb: query.max_disk_mb,
    };
    let page = catalog.query(&filter, query.offset, query.limit)?;
    Ok(CatalogQueryView {
        total_matching: page.total_matching,
        next_offset: page.next_offset,
        rows: page
            .rows
            .into_iter()
            .map(|row| build_row_view(row, local_states))
            .collect(),
        status_counts: catalog.status_counts(),
        qualification_counts: summarize_catalog_qualifications(catalog.rows()),
        total_rows: catalog.len(),
        source: catalog.source.clone(),
    })
}

/// The `ModelCatalogRead` capability body: one catalog page as a contract
/// type. Read-only; the snapshot is a local file.
pub fn catalog_page(
    request: &medscale_contracts::model_catalog::ModelCatalogQueryRequest,
) -> Result<medscale_contracts::model_catalog::ModelCatalogPage, ModelCatalogError> {
    catalog_page_with_local_packs(request, &BTreeMap::new())
}

/// Same as [`catalog_page`] joined against admitted local Pack state.
pub fn catalog_page_with_local_packs(
    request: &medscale_contracts::model_catalog::ModelCatalogQueryRequest,
    local_states: &BTreeMap<String, String>,
) -> Result<medscale_contracts::model_catalog::ModelCatalogPage, ModelCatalogError> {
    let query = CatalogQuery {
        text: request.text.clone(),
        task: request.task.clone(),
        family: request.family.clone(),
        language: request.language.clone(),
        format: request.format.clone(),
        architecture: request.architecture.clone(),
        license_claim: request.license_claim.clone(),
        tier: request.tier.clone(),
        device_fit: request.device_fit.clone(),
        status: request.status.clone(),
        max_params: request.max_params,
        max_disk_mb: request.max_disk_mb,
        offset: request.offset as usize,
        limit: request.limit as usize,
    };
    let view = query_catalog_snapshot_with_local_packs(
        Path::new(&request.snapshot_path),
        &request.repository,
        &request.commit,
        &query,
        local_states,
    )?;
    let to_json = |value: &CatalogRowView| {
        serde_json::to_value(value).map_err(|e| ModelCatalogError::Io(e.to_string()))
    };
    Ok(medscale_contracts::model_catalog::ModelCatalogPage {
        repository: view.source.repository.clone(),
        commit: view.source.commit.clone(),
        manifest_sha256: view.source.manifest_sha256.clone(),
        total_rows: view.total_rows as u64,
        status_counts: view
            .status_counts
            .iter()
            .map(|(status, count)| {
                let key = serde_json::to_value(status)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_owned))
                    .unwrap_or_else(|| format!("{status:?}"));
                (key, *count as u64)
            })
            .collect(),
        qualification_counts: view.qualification_counts,
        total_matching: view.total_matching as u64,
        next_offset: view.next_offset.map(|o| o as u64),
        rows: view.rows.iter().map(to_json).collect::<Result<_, _>>()?,
    })
}

/// Verifies a locally supplied Hub snapshot against its catalog row and writes
/// a signed token-classification Pack to `out_dir`. Returns the Pack id.
/// Admission is a separate `PacksInstallLocal` call.
pub fn build_pack_from_snapshot(
    manifest: &Path,
    repository: &str,
    commit: &str,
    snapshot_dir: &Path,
    onnx_file: &str,
    fixed_sequence_length: u32,
    out_dir: &Path,
) -> Result<String, ModelCatalogError> {
    let catalog = load(manifest, repository, commit)?;
    let meta_bytes = std::fs::read(snapshot_dir.join("metadata.json"))
        .map_err(|e| ModelCatalogError::Io(e.to_string()))?;
    let meta: HfRepoMetadata = serde_json::from_slice(&meta_bytes)
        .map_err(|e| ModelCatalogError::Io(format!("metadata.json: {e}")))?;
    let row = catalog
        .get(&meta.id)
        .ok_or_else(|| ModelCatalogError::NotInCatalog(meta.id.clone()))?;
    // An OpenMed MLX snapshot borrows its tokenizer from its catalog source.
    let source_meta = medscale_pack::snapshot_tokenizer_source(snapshot_dir)?;
    let source_row = match &source_meta {
        Some(m) => Some(
            catalog
                .get(&m.id)
                .ok_or_else(|| ModelCatalogError::NotInCatalog(m.id.clone()))?,
        ),
        None => None,
    };
    let tokenizer_source = source_meta
        .as_ref()
        .zip(source_row)
        .map(|(meta, row)| medscale_pack::TokenizerSource { meta, row });
    let lower_weight = onnx_file.to_ascii_lowercase();
    if lower_weight.ends_with(".gguf") {
        return Ok(build_gguf_pack(
            &GgufGenerationSnapshot {
                meta: &meta,
                row,
                snapshot_dir,
                weight_file: onnx_file,
            },
            out_dir,
        )?);
    }
    if lower_weight.ends_with(".safetensors") && row.task == "text-generation" {
        return Ok(build_text_generation_pack(
            &TextGenerationSnapshot {
                meta: &meta,
                row,
                snapshot_dir,
                weight_file: onnx_file,
            },
            out_dir,
        )?);
    }
    Ok(build_token_classifier_pack(
        &TokenClassifierSnapshot {
            meta: &meta,
            row,
            snapshot_dir,
            onnx_file,
            fixed_sequence_length,
            tokenizer_source,
        },
        out_dir,
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMMIT: &str = "ea920f36fadd7b45935247d639f0ffa1ef493b23";

    fn manifest(tag: &str) -> std::path::PathBuf {
        let rows = concat!(
            r#"{"repo_id":"Org/ner-en","family":"NER","task":"token-classification","languages":["en"],"formats":["onnx"],"param_count":33000000,"architecture":"bert","license":"apache-2.0"}"#,
            "\n",
            r#"{"repo_id":"Org/pii-ar","family":"PII","task":"token-classification","languages":["ar"],"formats":["mlx-fp"],"param_count":560000000,"architecture":"xlm-roberta","license":"apache-2.0"}"#,
            "\n",
            r#"{"repo_id":"Org/gen","family":"General","task":"text-generation","languages":["en"],"formats":["pytorch"],"architecture":"qwen","license":"other"}"#,
            "\n",
        );
        let path = std::env::temp_dir().join(format!(
            "medscale-core-catalog-{tag}-{}.jsonl",
            std::process::id()
        ));
        std::fs::write(&path, rows).unwrap();
        path
    }

    #[test]
    fn variants_are_read_only_and_validate_their_arguments() {
        let path = manifest("variants");
        let ranked =
            catalog_variants(&path, "org/fixture", COMMIT, "Org/ner-en", Some("other")).unwrap();
        assert_eq!(ranked.len(), 1);
        assert_eq!(ranked[0].runtime, medscale_pack::VariantRuntime::TractOnnx);
        // Catalog alias resolves identically to immutable source repo_id.
        let by_alias = catalog_variants(
            &path,
            "org/fixture",
            COMMIT,
            "medscale/org-ner-en",
            Some("other"),
        )
        .unwrap();
        assert_eq!(by_alias, ranked);
        // Bundled catalog card & preflight resolve medscale/anatomy-medium-209m cleanly.
        let card = catalog_model_card(
            &medscale_contracts::model_catalog::ModelCatalogCardRequest {
                snapshot_path: None,
                repository: None,
                commit: None,
                repo_id: "medscale/anatomy-medium-209m".into(),
            },
        )
        .unwrap();
        assert_eq!(
            card.repo_id,
            "OpenMed/OpenMed-ZeroShot-NER-Anatomy-Medium-209M"
        );
        assert_eq!(card.medscale_catalog_id, "medscale/anatomy-medium-209m");
        assert_eq!(card.display_name, "MedScale Anatomy Medium — 209M");
        assert!(card.markdown.contains("MedScale Anatomy Medium — 209M"));
        assert!(
            card.markdown
                .contains("OpenMed/OpenMed-ZeroShot-NER-Anatomy-Medium-209M")
        );
        let pre = catalog_preflight(
            &medscale_contracts::model_catalog::ModelCatalogPreflightRequest {
                snapshot_path: None,
                repository: None,
                commit: None,
                repo_id: "medscale/anatomy-medium-209m".into(),
                device_tier: "laptop".into(),
                available_ram_mb: 16_384.0,
                free_disk_mb: 20_480.0,
            },
        )
        .unwrap();
        assert_eq!(
            pre.repo_id,
            "OpenMed/OpenMed-ZeroShot-NER-Anatomy-Medium-209M"
        );
        assert_eq!(pre.medscale_catalog_id, "medscale/anatomy-medium-209m");
        // Text generation has no runnable token-classification variant.
        assert!(
            catalog_variants(&path, "org/fixture", COMMIT, "Org/gen", None)
                .unwrap()
                .is_empty()
        );
        assert!(matches!(
            catalog_variants(&path, "org/fixture", COMMIT, "Org/missing", None),
            Err(ModelCatalogError::NotInCatalog(_))
        ));
        assert!(matches!(
            catalog_variants(&path, "org/fixture", COMMIT, "Org/ner-en", Some("gpu")),
            Err(ModelCatalogError::InvalidArgument { field: "host", .. })
        ));
    }

    #[test]
    fn query_filters_and_reports_listing_counts_only() {
        let path = manifest("query");
        let all = query_catalog_snapshot(
            &path,
            "org/fixture",
            COMMIT,
            &CatalogQuery {
                limit: 10,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(all.total_rows, 3);
        assert_eq!(
            all.status_counts.get(&CatalogStatus::Discoverable),
            Some(&2)
        );
        assert_eq!(
            all.status_counts.get(&CatalogStatus::RightsPending),
            Some(&1)
        );
        let cpu = query_catalog_snapshot(
            &path,
            "org/fixture",
            COMMIT,
            &CatalogQuery {
                device_fit: Some("cpu_portable".into()),
                status: Some("discoverable".into()),
                limit: 10,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            cpu.rows
                .iter()
                .map(|r| r.row.repo_id.as_str())
                .collect::<Vec<_>>(),
            ["Org/ner-en"]
        );
        assert!(
            query_catalog_snapshot(
                &path,
                "org/fixture",
                COMMIT,
                &CatalogQuery {
                    device_fit: Some("gpu".into()),
                    limit: 10,
                    ..Default::default()
                }
            )
            .is_err()
        );
        assert!(
            query_catalog_snapshot(
                &path,
                "org/fixture",
                COMMIT,
                &CatalogQuery {
                    status: Some("installed".into()),
                    limit: 10,
                    ..Default::default()
                }
            )
            .is_err()
        );
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn snapshot_for_unknown_repository_is_refused_before_any_write() {
        let path = manifest("snapshot");
        let dir = std::env::temp_dir().join(format!("medscale-core-snap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("metadata.json"),
            format!(
                r#"{{"id":"Other/model","sha":"{}","siblings":[]}}"#,
                "a".repeat(40)
            ),
        )
        .unwrap();
        let out = dir.join("pack");
        let err =
            build_pack_from_snapshot(&path, "org/fixture", COMMIT, &dir, "model.onnx", 128, &out)
                .unwrap_err();
        assert!(matches!(err, ModelCatalogError::NotInCatalog(_)));
        assert!(!out.exists());
        let _ = std::fs::remove_dir_all(dir);
        let _ = std::fs::remove_file(path);
    }
}

#[derive(Debug, serde::Deserialize)]
struct BundledSourceJson {
    repository: String,
    commit: String,
    manifest_sha256: String,
}

struct BundledCatalogData {
    source: BundledSourceJson,
    catalog: ModelCatalog,
}

enum CatalogRef<'a> {
    Borrowed(&'a ModelCatalog),
    Owned(ModelCatalog),
}

impl Deref for CatalogRef<'_> {
    type Target = ModelCatalog;
    fn deref(&self) -> &Self::Target {
        match self {
            Self::Borrowed(c) => c,
            Self::Owned(c) => c,
        }
    }
}

const BUNDLED_SOURCE_JSON: &str =
    include_str!("../../../third_party/medscale-model-catalog-v3/source.json");
const BUNDLED_CATALOG_JSONL: &[u8] =
    include_bytes!("../../../third_party/medscale-model-catalog-v3/models.jsonl");

fn bundled_catalog() -> Result<&'static BundledCatalogData, ModelCatalogError> {
    static CACHE: OnceLock<Result<BundledCatalogData, String>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            let source: BundledSourceJson =
                serde_json::from_str(BUNDLED_SOURCE_JSON).map_err(|e| e.to_string())?;
            if source.repository.trim().is_empty()
                || source.commit.len() != 40
                || !source.commit.bytes().all(|b| b.is_ascii_hexdigit())
                || source.manifest_sha256.len() != 64
                || !source
                    .manifest_sha256
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit())
            {
                return Err("invalid bundled catalog metadata".to_owned());
            }
            let catalog =
                ModelCatalog::import(&source.repository, &source.commit, BUNDLED_CATALOG_JSONL)
                    .map_err(|e| e.to_string())?;
            if catalog.source.manifest_sha256 != source.manifest_sha256 {
                return Err("bundled catalog manifest_sha256 mismatch".to_owned());
            }
            Ok(BundledCatalogData { source, catalog })
        })
        .as_ref()
        .map_err(|e| ModelCatalogError::Io(e.clone()))
}

/// Returns `(repository, commit, manifest_sha256)` for the cached bundled catalog.
pub fn bundled_catalog_metadata() -> Result<(String, String, String), ModelCatalogError> {
    let data = bundled_catalog()?;
    Ok((
        data.source.repository.clone(),
        data.source.commit.clone(),
        data.source.manifest_sha256.clone(),
    ))
}

fn resolve_catalog<'a>(
    snapshot_path: Option<&Path>,
    repository: Option<&str>,
    commit: Option<&str>,
) -> Result<CatalogRef<'a>, ModelCatalogError> {
    let is_bundled = snapshot_path
        .map(|p| p.as_os_str().is_empty() || p == Path::new(BUNDLED_CATALOG_SENTINEL))
        .unwrap_or(true);
    let data = bundled_catalog()?;
    if is_bundled {
        let repo = repository.unwrap_or(&data.source.repository);
        let rev = commit.unwrap_or(&data.source.commit);
        if repo == data.source.repository && rev == data.source.commit {
            return Ok(CatalogRef::Borrowed(&data.catalog));
        }
        return Ok(CatalogRef::Owned(ModelCatalog::import(
            repo,
            rev,
            BUNDLED_CATALOG_JSONL,
        )?));
    }
    let path = snapshot_path.expect("checked non-bundled path");
    let repo = repository.unwrap_or(&data.source.repository);
    let rev = commit.unwrap_or(&data.source.commit);
    Ok(CatalogRef::Owned(load(path, repo, rev)?))
}

/// MedScale v4: hardware-tier recommendation query across local or bundled catalog.
pub fn catalog_recommend(
    request: &medscale_contracts::model_catalog::ModelCatalogRecommendRequest,
) -> Result<medscale_contracts::model_catalog::ModelCatalogRecommendResponse, ModelCatalogError> {
    let tier = DeviceTier::parse(&request.device_tier)?;
    let catalog = resolve_catalog(
        request.snapshot_path.as_deref().map(Path::new),
        request.repository.as_deref(),
        request.commit.as_deref(),
    )?;
    let matches = recommend_catalog_models(
        &catalog,
        tier,
        request.task.as_deref(),
        request.language.as_deref(),
    );
    let total_matches = matches.len();
    let limit = if request.limit == 0 {
        50
    } else {
        request.limit.min(200)
    };
    let mut items = Vec::with_capacity(limit.min(total_matches));
    for row in matches.into_iter().take(limit) {
        let view = build_row_view(row, &BTreeMap::new());
        items.push(serde_json::to_value(view).map_err(|e| ModelCatalogError::Io(e.to_string()))?);
    }
    Ok(
        medscale_contracts::model_catalog::ModelCatalogRecommendResponse {
            device_tier: tier.as_str().to_owned(),
            total_matches,
            items,
        },
    )
}

/// MedScale v4: renders a MedScale Model Card for a catalog repository.
pub fn catalog_model_card(
    request: &medscale_contracts::model_catalog::ModelCatalogCardRequest,
) -> Result<medscale_contracts::model_catalog::ModelCatalogCardResponse, ModelCatalogError> {
    let catalog = resolve_catalog(
        request.snapshot_path.as_deref().map(Path::new),
        request.repository.as_deref(),
        request.commit.as_deref(),
    )?;
    let row = catalog
        .resolve(&request.repo_id)
        .ok_or_else(|| ModelCatalogError::NotInCatalog(request.repo_id.clone()))?;
    let markdown = render_medscale_model_card(row);
    let view = build_row_view(row, &BTreeMap::new());
    let row_json = serde_json::to_value(view).map_err(|e| ModelCatalogError::Io(e.to_string()))?;
    Ok(
        medscale_contracts::model_catalog::ModelCatalogCardResponse {
            medscale_id: row.medscale_id.clone(),
            medscale_catalog_id: row.medscale_catalog_id.clone(),
            display_name: row.display_name.clone(),
            repo_id: row.repo_id.clone(),
            markdown,
            row: row_json,
        },
    )
}

/// MedScale v4: evaluates RAM & disk preflight fit against a catalog model.
/// When `available_ram_mb <= 0.0`, `free_disk_mb <= 0.0`, or `device_tier == "auto"`, populates
/// live host OS telemetry via `medscale_pack::detect_host_preflight_context` (zero `psapi.dll`).
pub fn catalog_preflight(
    request: &medscale_contracts::model_catalog::ModelCatalogPreflightRequest,
) -> Result<medscale_contracts::model_catalog::ModelCatalogPreflightResponse, ModelCatalogError> {
    let needs_ram = !request.available_ram_mb.is_finite() || request.available_ram_mb <= 0.0;
    let needs_disk = !request.free_disk_mb.is_finite() || request.free_disk_mb <= 0.0;
    let needs_tier = request.device_tier.trim().eq_ignore_ascii_case("auto");
    let (available_ram_mb, free_disk_mb, tier) = if needs_ram || needs_disk || needs_tier {
        let probe = request
            .snapshot_path
            .as_deref()
            .filter(|p| !p.is_empty() && *p != BUNDLED_CATALOG_SENTINEL)
            .map(Path::new)
            .unwrap_or_else(|| Path::new("."));
        let (host_ram, host_disk, host_tier) =
            medscale_pack::detect_host_preflight_context(probe).map_err(ModelCatalogError::Io)?;
        let tier = if needs_tier {
            host_tier
        } else {
            DeviceTier::parse(&request.device_tier)?
        };
        (
            if needs_ram {
                host_ram
            } else {
                request.available_ram_mb
            },
            if needs_disk {
                host_disk
            } else {
                request.free_disk_mb
            },
            tier,
        )
    } else {
        (
            request.available_ram_mb,
            request.free_disk_mb,
            DeviceTier::parse(&request.device_tier)?,
        )
    };
    let catalog = resolve_catalog(
        request.snapshot_path.as_deref().map(Path::new),
        request.repository.as_deref(),
        request.commit.as_deref(),
    )?;
    let row = catalog
        .resolve(&request.repo_id)
        .ok_or_else(|| ModelCatalogError::NotInCatalog(request.repo_id.clone()))?;
    let assessment = preflight_model_resources(row, tier, available_ram_mb, free_disk_mb);
    Ok(
        medscale_contracts::model_catalog::ModelCatalogPreflightResponse {
            repo_id: assessment.repo_id,
            medscale_id: assessment.medscale_id,
            medscale_catalog_id: assessment.medscale_catalog_id,
            display_name: assessment.display_name,
            device_tier: tier.as_str().to_owned(),
            fits_ram: assessment.fits_ram,
            fits_disk: assessment.fits_disk,
            required_ram_mb: assessment.required_ram_mb,
            required_disk_mb: assessment.required_disk_mb,
            available_ram_mb: assessment.available_ram_mb,
            free_disk_mb: assessment.free_disk_mb,
            bucketed_ram_bytes: assessment.bucketed_ram_bytes,
            recommended_tier: assessment.recommended_tier,
            estimated_ram: assessment.estimated_ram,
            failure_reason: assessment.failure_reason,
        },
    )
}

/// MedScale v4: computes structural manifest diff across two snapshots.
pub fn catalog_manifest_diff(
    request: &medscale_contracts::model_catalog::ModelCatalogManifestDiffRequest,
) -> Result<medscale_contracts::model_catalog::ModelCatalogManifestDiffResponse, ModelCatalogError>
{
    let old_bytes = std::fs::read(&request.old_snapshot_path)
        .map_err(|e| ModelCatalogError::Io(e.to_string()))?;
    let new_bytes = std::fs::read(&request.new_snapshot_path)
        .map_err(|e| ModelCatalogError::Io(e.to_string()))?;
    let diff = diff_catalog_manifests(&old_bytes, &new_bytes)?;
    let changed = diff
        .changed
        .into_iter()
        .map(|entry| serde_json::to_value(entry).map_err(|e| ModelCatalogError::Io(e.to_string())))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(
        medscale_contracts::model_catalog::ModelCatalogManifestDiffResponse {
            added: diff.added,
            removed: diff.removed,
            changed,
        },
    )
}
