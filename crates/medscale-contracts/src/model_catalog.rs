//! Local model catalog contracts (Spec 103).
//!
//! A read-only query over a locally supplied catalog snapshot, dispatched
//! through Core under `Capability::ModelCatalogRead`. Catalog rows are
//! metadata only: no count or status in a page implies that a model was
//! downloaded, verified or executed. Rows are carried as JSON objects because
//! the row schema is owned by `medscale-pack`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// One catalog query. Every filter is optional.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ModelCatalogQueryRequest {
    /// Local path of the catalog snapshot (JSONL). Never fetched over the network.
    pub snapshot_path: String,
    /// Upstream repository the snapshot was taken from.
    pub repository: String,
    /// Exact 40-hex commit of the snapshot.
    pub commit: String,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub task: Option<String>,
    #[serde(default)]
    pub family: Option<String>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub architecture: Option<String>,
    #[serde(default)]
    pub license_claim: Option<String>,
    /// Model catalog size tier, for example `Tiny` or `Base`.
    #[serde(default)]
    pub tier: Option<String>,
    /// `cpu_portable`, `apple_silicon_only` or `unknown`.
    #[serde(default)]
    pub device_fit: Option<String>,
    /// A catalog status such as `DISCOVERABLE` or `RIGHTS_PENDING`.
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub max_params: Option<u64>,
    #[serde(default)]
    pub max_disk_mb: Option<f64>,
    #[serde(default)]
    pub offset: u32,
    /// Page size; must be at least 1 and at most the catalog page bound.
    pub limit: u32,
}

/// Five-tier + baseline catalog qualification posture for a model entry.
///
/// Each tier distinguishes strictly what has been verified for an entry so
/// cataloged or weights-downloadable models are never conflated with executed,
/// benchmarked, or clinically evaluated models.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelQualificationTier {
    #[default]
    Cataloged,
    DownloadableOptIn,
    RuntimeCompatible,
    InferenceTested,
    EntityF1Benchmarked,
    ClinicallyEvaluated,
}

/// Per-row qualification boolean flags + optional local Pack state.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ModelQualificationFlags {
    pub highest_tier: ModelQualificationTier,
    pub cataloged: bool,
    pub rights_permissive: bool,
    pub downloadable_opt_in: bool,
    pub runtime_compatible: bool,
    pub inference_tested: bool,
    pub entity_f1_benchmarked: bool,
    pub clinically_evaluated: bool,
    pub local_pack_admitted: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_promotion_state: Option<String>,
}

/// Whole-catalog qualification summary across all cataloged models.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CatalogQualificationCounts {
    pub cataloged: u64,
    pub rights_permissive: u64,
    pub rights_pending: u64,
    pub downloadable_opt_in: u64,
    pub runtime_compatible: u64,
    pub inference_tested: u64,
    pub entity_f1_benchmarked: u64,
    pub clinically_evaluated: u64,
}

/// One page of catalog rows plus whole-catalog listing counts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelCatalogPage {
    pub repository: String,
    pub commit: String,
    pub manifest_sha256: String,
    pub total_rows: u64,
    /// Listing counts per catalog status; none implies download or execution.
    pub status_counts: BTreeMap<String, u64>,
    #[serde(default)]
    pub qualification_counts: CatalogQualificationCounts,
    pub total_matching: u64,
    pub next_offset: Option<u64>,
    /// Catalog rows, each with its pre-download `runtime_expectation`.
    pub rows: Vec<serde_json::Value>,
}

/// MedScale v4: hardware-tier model recommendation query.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ModelCatalogRecommendRequest {
    pub snapshot_path: Option<String>,
    pub repository: Option<String>,
    pub commit: Option<String>,
    pub device_tier: String,
    pub task: Option<String>,
    pub language: Option<String>,
    pub limit: usize,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelCatalogRecommendResponse {
    pub device_tier: String,
    pub total_matches: usize,
    pub items: Vec<serde_json::Value>,
}

/// MedScale v4: MedScale model card request by source `repo_id`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ModelCatalogCardRequest {
    pub snapshot_path: Option<String>,
    pub repository: Option<String>,
    pub commit: Option<String>,
    pub repo_id: String,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelCatalogCardResponse {
    pub medscale_id: String,
    #[serde(default)]
    pub medscale_catalog_id: String,
    #[serde(default)]
    pub display_name: String,
    pub repo_id: String,
    pub markdown: String,
    pub row: serde_json::Value,
}

/// MedScale v4: local RAM/disk preflight assessment request.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelCatalogPreflightRequest {
    pub snapshot_path: Option<String>,
    pub repository: Option<String>,
    pub commit: Option<String>,
    pub repo_id: String,
    pub device_tier: String,
    pub available_ram_mb: f64,
    pub free_disk_mb: f64,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelCatalogPreflightResponse {
    pub repo_id: String,
    pub medscale_id: String,
    #[serde(default)]
    pub medscale_catalog_id: String,
    #[serde(default)]
    pub display_name: String,
    pub device_tier: String,
    pub fits_ram: bool,
    pub fits_disk: bool,
    pub required_ram_mb: Option<f64>,
    pub required_disk_mb: Option<f64>,
    pub available_ram_mb: f64,
    pub free_disk_mb: f64,
    pub bucketed_ram_bytes: Option<u64>,
    pub recommended_tier: Option<String>,
    #[serde(default)]
    pub estimated_ram: bool,
    #[serde(default)]
    pub failure_reason: Option<String>,
}

/// MedScale v4: structural manifest diff between two JSONL snapshots.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ModelCatalogManifestDiffRequest {
    pub old_snapshot_path: String,
    pub new_snapshot_path: String,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelCatalogManifestDiffResponse {
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub changed: Vec<serde_json::Value>,
}
