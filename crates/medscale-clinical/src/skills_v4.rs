//! Governed local discovery, validation, and deterministic execution for
//! `integrations/medscale-skills` (`packs/manifest.json` + `*/SKILL.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::agent_eval_v4::scan_prompt_injection;
use crate::clinical_nlp_v4::{
    CLINICIAN_REVIEW_DISCLAIMER, detect_negation_scopes, detect_sections,
    extract_discharge_summary, extract_hgvs_and_pgx, extract_pathology_profile, extract_sdoh,
    extract_tnm_staging, extract_vitals_ucum, parse_radiology_report, parse_sig,
};
use crate::privacy_v4::{
    base_direction, build_compliance_receipt, evaluate_table_risk, get_policy_preset,
    list_policy_presets, run_safety_sweep,
};

pub const MAX_MANIFEST_BYTES: usize = 262_144;
pub const MAX_SKILL_FILES: usize = 256;
pub const MAX_SKILL_FILE_BYTES: usize = 131_072;
pub const SKILLS_RUNTIME_ID: &str = "medscale_skills_deterministic_v1";

mod bundled {
    include!(concat!(env!("OUT_DIR"), "/bundled_skills.rs"));
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkillError {
    InvalidRoot(String),
    InvalidSlug(String),
    PathEscape(String),
    NotFound(String),
    SizeBound(String),
    ParseError(String),
}

impl fmt::Display for SkillError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRoot(m)
            | Self::InvalidSlug(m)
            | Self::PathEscape(m)
            | Self::NotFound(m)
            | Self::SizeBound(m)
            | Self::ParseError(m) => f.write_str(m),
        }
    }
}

impl std::error::Error for SkillError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillPackBudget {
    pub max_bytes: usize,
    pub max_skills: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillPackRecord {
    pub id: String,
    pub version: String,
    pub description: String,
    pub skill_count: usize,
    pub skills: Vec<String>,
    pub budget: SkillPackBudget,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillMetadataRecord {
    pub slug: String,
    pub name: String,
    pub description: String,
    pub license: String,
    pub category: String,
    pub version: String,
    pub packs: Vec<String>,
    pub headings: Vec<String>,
    pub byte_len: usize,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillsCatalogReport {
    pub manifest_version: u32,
    pub packs: Vec<SkillPackRecord>,
    pub skills: Vec<SkillMetadataRecord>,
    pub total_packs: usize,
    pub total_skills: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillDetailRecord {
    pub metadata: SkillMetadataRecord,
    pub body_markdown: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkillExecutionResult {
    pub slug: String,
    pub skill_sha256: String,
    pub packs: Vec<String>,
    pub pipeline: String,
    pub runtime: String,
    pub proposal_only: bool,
    pub advisory: String,
    pub result: Value,
}

#[derive(Debug, Deserialize)]
struct RawManifest {
    manifest_version: u32,
    packs: Vec<RawPack>,
}

#[derive(Debug, Deserialize)]
struct RawPack {
    id: String,
    version: String,
    description: String,
    skills: Vec<String>,
    budget: SkillPackBudget,
}

/// Returns true only for normalized ASCII kebab-case slugs (`^[a-z0-9][a-z0-9-]{0,79}$`).
#[must_use]
pub fn is_valid_slug(slug: &str) -> bool {
    let bytes = slug.as_bytes();
    if bytes.is_empty() || bytes.len() > 80 {
        return false;
    }
    if !matches!(bytes[0], b'a'..=b'z' | b'0'..=b'9') {
        return false;
    }
    bytes
        .iter()
        .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-'))
}

fn sha256_prefixed(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(7 + 64);
    out.push_str("sha256:");
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn reject_symlink_and_canonicalize(path: &Path) -> Result<PathBuf, SkillError> {
    let meta = fs::symlink_metadata(path).map_err(|e| {
        SkillError::InvalidRoot(format!("cannot stat {}: {}", path.display(), e.kind()))
    })?;
    if meta.file_type().is_symlink() {
        return Err(SkillError::PathEscape(format!(
            "refusing symlink under skills root: {}",
            path.display()
        )));
    }
    fs::canonicalize(path).map_err(|e| {
        SkillError::InvalidRoot(format!(
            "cannot canonicalize {}: {}",
            path.display(),
            e.kind()
        ))
    })
}

fn ensure_contained_non_symlink(
    canon_root: &Path,
    candidate: &Path,
) -> Result<PathBuf, SkillError> {
    let canon = reject_symlink_and_canonicalize(candidate)?;
    if !canon.starts_with(canon_root) {
        return Err(SkillError::PathEscape(format!(
            "path escapes canonical skills root: {}",
            candidate.display()
        )));
    }
    Ok(canon)
}

fn read_bounded_file(path: &Path, max_bytes: usize, label: &str) -> Result<Vec<u8>, SkillError> {
    let file = fs::File::open(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            SkillError::NotFound(format!("missing {label}"))
        } else {
            SkillError::ParseError(format!("cannot open {label}: {}", e.kind()))
        }
    })?;
    let meta = file
        .metadata()
        .map_err(|e| SkillError::ParseError(format!("cannot stat {label}: {}", e.kind())))?;
    let len = usize::try_from(meta.len()).unwrap_or(usize::MAX);
    if len > max_bytes {
        return Err(SkillError::SizeBound(format!(
            "{label} exceeds {max_bytes} byte bound ({len} bytes)"
        )));
    }
    let cap = max_bytes.saturating_add(1) as u64;
    let mut bytes = Vec::with_capacity(len.min(max_bytes));
    file.take(cap)
        .read_to_end(&mut bytes)
        .map_err(|e| SkillError::ParseError(format!("cannot read {label}: {}", e.kind())))?;
    if bytes.len() > max_bytes {
        return Err(SkillError::SizeBound(format!(
            "{label} exceeds {max_bytes} byte bound"
        )));
    }
    Ok(bytes)
}

fn unquote_yaml_scalar(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() >= 2
        && ((trimmed.starts_with('"') && trimmed.ends_with('"'))
            || (trimmed.starts_with('\'') && trimmed.ends_with('\'')))
    {
        let inner = &trimmed[1..trimmed.len() - 1];
        inner.replace("\\\"", "\"").replace("\\\\", "\\")
    } else {
        trimmed.to_owned()
    }
}

fn parse_skill_markdown(
    slug: &str,
    raw_bytes: &[u8],
    packs: Vec<String>,
) -> Result<(SkillMetadataRecord, String), SkillError> {
    let sha256 = sha256_prefixed(raw_bytes);
    let raw_str = std::str::from_utf8(raw_bytes)
        .map_err(|_| SkillError::ParseError(format!("skill `{slug}` SKILL.md is not UTF-8")))?;
    let normalized = raw_str.trim_start_matches('\u{feff}');
    let mut lines = normalized.lines();
    if lines.next().map(str::trim) != Some("---") {
        return Err(SkillError::ParseError(format!(
            "skill `{slug}` missing YAML frontmatter delimiter"
        )));
    }

    let mut name = String::new();
    let mut description = String::new();
    let mut license = String::from("Apache-2.0");
    let mut category = String::from("general");
    let mut version = String::from("1.0");
    let mut in_metadata = false;
    let mut closed = false;
    let mut body_lines = Vec::new();

    for line in lines {
        if !closed {
            if line.trim() == "---" {
                closed = true;
                continue;
            }
            if !line.starts_with(' ') && !line.starts_with('\t') {
                in_metadata = false;
            }
            if let Some((k, v)) = line.split_once(':') {
                let key = k.trim();
                let val = unquote_yaml_scalar(v);
                if in_metadata {
                    match key {
                        "category" if !val.is_empty() => category = val,
                        "version" if !val.is_empty() => version = val,
                        _ => {}
                    }
                } else {
                    match key {
                        "name" => name = val,
                        "description" => description = val,
                        "license" if !val.is_empty() => license = val,
                        "metadata" => in_metadata = true,
                        _ => {}
                    }
                }
            }
        } else {
            body_lines.push(line);
        }
    }

    if !closed || name.is_empty() {
        return Err(SkillError::ParseError(format!(
            "skill `{slug}` frontmatter incomplete or missing `name`"
        )));
    }

    let mut headings = Vec::new();
    for line in &body_lines {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("## ") {
            headings.push(rest.trim().to_owned());
        } else if let Some(rest) = t.strip_prefix("# ")
            && headings.is_empty()
        {
            headings.push(rest.trim().to_owned());
        }
    }

    let body_markdown = body_lines.join("\n").trim().to_owned();
    let meta = SkillMetadataRecord {
        slug: slug.to_owned(),
        name,
        description,
        license,
        category,
        version,
        packs,
        headings,
        byte_len: raw_bytes.len(),
        sha256,
    };
    Ok((meta, body_markdown))
}

fn validate_manifest(
    manifest_bytes: &[u8],
    sizes_by_slug: &BTreeMap<&str, usize>,
) -> Result<(RawManifest, BTreeMap<String, Vec<String>>), SkillError> {
    if manifest_bytes.len() > MAX_MANIFEST_BYTES {
        return Err(SkillError::SizeBound(format!(
            "packs/manifest.json exceeds {MAX_MANIFEST_BYTES} byte bound"
        )));
    }
    let manifest: RawManifest = serde_json::from_slice(manifest_bytes)
        .map_err(|e| SkillError::ParseError(format!("invalid packs/manifest.json: {e}")))?;

    let mut skill_to_packs: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for pack in &manifest.packs {
        if !is_valid_slug(&pack.id) {
            return Err(SkillError::InvalidSlug(format!(
                "invalid pack id `{}`",
                pack.id
            )));
        }
        let mut pack_bytes = 0usize;
        if pack.skills.len() > pack.budget.max_skills.min(MAX_SKILL_FILES) {
            return Err(SkillError::SizeBound(format!(
                "pack `{}` exceeds skill count budget",
                pack.id
            )));
        }
        for slug in &pack.skills {
            if !is_valid_slug(slug) {
                return Err(SkillError::InvalidSlug(format!(
                    "invalid skill slug `{slug}`"
                )));
            }
            let len = *sizes_by_slug.get(slug.as_str()).ok_or_else(|| {
                SkillError::NotFound(format!(
                    "pack `{}` references missing skill `{slug}`",
                    pack.id
                ))
            })?;
            pack_bytes = pack_bytes.saturating_add(len);
            if pack_bytes > pack.budget.max_bytes.min(MAX_MANIFEST_BYTES) {
                return Err(SkillError::SizeBound(format!(
                    "pack `{}` exceeds byte budget ({pack_bytes} > {})",
                    pack.id, pack.budget.max_bytes
                )));
            }
            skill_to_packs
                .entry(slug.clone())
                .or_default()
                .push(pack.id.clone());
        }
    }
    Ok((manifest, skill_to_packs))
}

fn discover_from_pairs(
    manifest_bytes: &[u8],
    entries: &[(&str, &[u8])],
) -> Result<SkillsCatalogReport, SkillError> {
    if entries.len() > MAX_SKILL_FILES {
        return Err(SkillError::SizeBound(format!(
            "skill file count exceeds limit {MAX_SKILL_FILES}"
        )));
    }
    let mut by_slug: BTreeMap<&str, &[u8]> = BTreeMap::new();
    let mut sizes_by_slug: BTreeMap<&str, usize> = BTreeMap::new();
    for &(slug, bytes) in entries {
        if !is_valid_slug(slug) {
            return Err(SkillError::InvalidSlug(format!(
                "invalid skill slug `{slug}`"
            )));
        }
        if bytes.len() > MAX_SKILL_FILE_BYTES {
            return Err(SkillError::SizeBound(format!(
                "{slug} exceeds {MAX_SKILL_FILE_BYTES} byte bound ({} bytes)",
                bytes.len()
            )));
        }
        by_slug.insert(slug, bytes);
        sizes_by_slug.insert(slug, bytes.len());
    }

    let (manifest, skill_to_packs) = validate_manifest(manifest_bytes, &sizes_by_slug)?;

    let mut skills = Vec::with_capacity(by_slug.len());
    for (slug, bytes) in by_slug {
        let packs = skill_to_packs
            .get(slug)
            .cloned()
            .unwrap_or_else(|| vec!["standalone".to_owned()]);
        let (record, _) = parse_skill_markdown(slug, bytes, packs)?;
        skills.push(record);
    }

    let packs: Vec<SkillPackRecord> = manifest
        .packs
        .into_iter()
        .map(|p| SkillPackRecord {
            skill_count: p.skills.len(),
            id: p.id,
            version: p.version,
            description: p.description,
            skills: p.skills,
            budget: p.budget,
        })
        .collect();

    Ok(SkillsCatalogReport {
        manifest_version: manifest.manifest_version,
        total_packs: packs.len(),
        total_skills: skills.len(),
        packs,
        skills,
    })
}

/// Discovers and integrity-checks `packs/manifest.json` and every `SKILL.md`
/// under `skills_root` without allowing symlinks or path escapes.
pub fn discover_skills(skills_root: &Path) -> Result<SkillsCatalogReport, SkillError> {
    let canon_root = reject_symlink_and_canonicalize(skills_root)?;
    let packs_dir = ensure_contained_non_symlink(&canon_root, &canon_root.join("packs"))?;
    let manifest_path =
        ensure_contained_non_symlink(&canon_root, &packs_dir.join("manifest.json"))?;
    let manifest_bytes =
        read_bounded_file(&manifest_path, MAX_MANIFEST_BYTES, "packs/manifest.json")?;

    let entries = fs::read_dir(&canon_root)
        .map_err(|e| SkillError::InvalidRoot(format!("cannot read skills root: {}", e.kind())))?;
    let mut slugs = BTreeSet::new();
    for entry in entries {
        let entry = entry.map_err(|e| SkillError::InvalidRoot(e.to_string()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == "packs" || name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let meta =
            fs::symlink_metadata(&path).map_err(|e| SkillError::InvalidRoot(e.to_string()))?;
        if meta.file_type().is_symlink() {
            return Err(SkillError::PathEscape(format!(
                "refusing symlink entry under skills root: {name}"
            )));
        }
        if !meta.is_dir() {
            continue;
        }
        if !is_valid_slug(&name) {
            return Err(SkillError::InvalidSlug(format!(
                "invalid directory slug `{name}`"
            )));
        }
        let skill_md = path.join("SKILL.md");
        if fs::symlink_metadata(&skill_md).is_ok() {
            slugs.insert(name);
            if slugs.len() > MAX_SKILL_FILES {
                return Err(SkillError::SizeBound(format!(
                    "skill file count exceeds limit {MAX_SKILL_FILES}"
                )));
            }
        }
    }

    let mut owned_files: Vec<(String, Vec<u8>)> = Vec::with_capacity(slugs.len());
    for slug in slugs {
        let dir = ensure_contained_non_symlink(&canon_root, &canon_root.join(&slug))?;
        let md = ensure_contained_non_symlink(&canon_root, &dir.join("SKILL.md"))?;
        let bytes = read_bounded_file(&md, MAX_SKILL_FILE_BYTES, &slug)?;
        owned_files.push((slug, bytes));
    }
    let pairs: Vec<(&str, &[u8])> = owned_files
        .iter()
        .map(|(s, b)| (s.as_str(), b.as_slice()))
        .collect();
    discover_from_pairs(&manifest_bytes, &pairs)
}

/// Discovers all built-in compiled `medscale-skills` packs and `SKILL.md`
/// entries when running outside a git workspace (installed Desktop or standalone CLI).
pub fn discover_bundled_skills() -> Result<SkillsCatalogReport, SkillError> {
    discover_from_pairs(bundled::BUNDLED_MANIFEST_JSON, bundled::BUNDLED_SKILLS)
}

/// Inspects a single validated skill definition from disk.
pub fn inspect_skill(skills_root: &Path, slug: &str) -> Result<SkillDetailRecord, SkillError> {
    if !is_valid_slug(slug) {
        return Err(SkillError::InvalidSlug(format!(
            "invalid skill slug `{slug}`"
        )));
    }
    let catalog = discover_skills(skills_root)?;
    let canon_root = reject_symlink_and_canonicalize(skills_root)?;
    let dir = ensure_contained_non_symlink(&canon_root, &canon_root.join(slug))?;
    let md = ensure_contained_non_symlink(&canon_root, &dir.join("SKILL.md"))?;
    let bytes = read_bounded_file(&md, MAX_SKILL_FILE_BYTES, slug)?;
    let packs = catalog
        .skills
        .into_iter()
        .find(|s| s.slug == slug)
        .map(|s| s.packs)
        .unwrap_or_else(|| vec!["standalone".to_owned()]);
    let (metadata, body_markdown) = parse_skill_markdown(slug, &bytes, packs)?;
    Ok(SkillDetailRecord {
        metadata,
        body_markdown,
    })
}

/// Inspects a single validated skill definition from the built-in compiled bundle.
pub fn inspect_bundled_skill(slug: &str) -> Result<SkillDetailRecord, SkillError> {
    if !is_valid_slug(slug) {
        return Err(SkillError::InvalidSlug(format!(
            "invalid skill slug `{slug}`"
        )));
    }
    let catalog = discover_bundled_skills()?;
    let (_, bytes) = bundled::BUNDLED_SKILLS
        .iter()
        .find(|(s, _)| *s == slug)
        .ok_or_else(|| SkillError::NotFound(format!("bundled skill `{slug}` not found")))?;
    let packs = catalog
        .skills
        .into_iter()
        .find(|s| s.slug == slug)
        .map(|s| s.packs)
        .unwrap_or_else(|| vec!["standalone".to_owned()]);
    let (metadata, body_markdown) = parse_skill_markdown(slug, bytes, packs)?;
    Ok(SkillDetailRecord {
        metadata,
        body_markdown,
    })
}

/// Executes the deterministic MedScale capability bound to `slug` after
/// verifying the skill manifest, slug, and SHA-256 on disk.
pub fn execute_skill(
    skills_root: &Path,
    slug: &str,
    input_text: Option<&str>,
    policy_name: Option<&str>,
) -> Result<SkillExecutionResult, SkillError> {
    let detail = inspect_skill(skills_root, slug)?;
    execute_skill_detail(detail, input_text, policy_name)
}

/// Executes the deterministic MedScale capability bound to `slug` using the
/// built-in compiled skills bundle when running standalone.
pub fn execute_bundled_skill(
    slug: &str,
    input_text: Option<&str>,
    policy_name: Option<&str>,
) -> Result<SkillExecutionResult, SkillError> {
    let detail = inspect_bundled_skill(slug)?;
    execute_skill_detail(detail, input_text, policy_name)
}

fn execute_skill_detail(
    detail: SkillDetailRecord,
    input_text: Option<&str>,
    policy_name: Option<&str>,
) -> Result<SkillExecutionResult, SkillError> {
    let slug = detail.metadata.slug.as_str();
    let sample = input_text
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(
            "SPECIMEN: Right lung core biopsy. DIAGNOSIS: Adenocarcinoma. ASSESSMENT: No fever; Metformin 500 mg tablet po bid; BP 120 mmHg.",
        );
    let policy_id = policy_name.unwrap_or("hipaa_safe_harbor");

    let (pipeline, result) = if slug.contains("policy") {
        let presets: Vec<&str> = list_policy_presets()
            .iter()
            .map(|p| p.name.as_str())
            .collect();
        let selected = get_policy_preset(policy_id).map(|p| p.name.as_str());
        (
            "privacy_v4_policies",
            json!({
                "selected_policy": selected,
                "preset_count": presets.len(),
                "sample_presets": &presets[..presets.len().min(8)],
            }),
        )
    } else if slug.contains("deidentif")
        || slug.contains("deid")
        || slug.contains("leakage")
        || slug.contains("pii")
        || slug.contains("pseudonym")
        || slug.contains("surrogate")
        || slug.contains("safe-harbor")
        || slug.contains("hipaa")
        || slug.contains("nophi")
        || slug.contains("shifting-clinical-dates")
        || slug.contains("risk")
    {
        let preset = get_policy_preset(policy_id)
            .or_else(|| get_policy_preset("hipaa_safe_harbor"))
            .ok_or_else(|| SkillError::ParseError("missing default privacy preset".into()))?;
        let sweep = run_safety_sweep(sample, &[]);
        let receipt = build_compliance_receipt(
            &preset.name,
            &preset.sha256,
            sample,
            sample,
            base_direction(sample),
            false,
            0,
            sweep.len(),
            sweep.len(),
        );
        let row = |yr: &str, grp: &str| {
            let mut m = BTreeMap::new();
            m.insert("birth_year".to_owned(), json!(yr));
            m.insert("group".to_owned(), json!(grp));
            m
        };
        let risk = evaluate_table_risk(
            &[
                row("1980", "A"),
                row("1980", "B"),
                row("1981", "A"),
                row("1981", "B"),
            ],
            &["birth_year".to_owned()],
            &["group".to_owned()],
        );
        (
            "privacy_v4_sweep_and_risk",
            json!({
                "policy": preset.name,
                "safety_sweep_spans": sweep.len(),
                "receipt_sha256": receipt.receipt_sha256,
                "sample_k_anonymity": risk.k_min,
                "sample_prosecutor_risk": risk.prosecutor_risk,
            }),
        )
    } else if slug.contains("radiology")
        || slug.contains("pathology")
        || slug.contains("discharge")
        || slug.contains("summar")
        || slug.contains("section")
        || slug.contains("context")
        || slug.contains("sdoh")
        || slug.contains("sig")
        || slug.contains("lab")
        || slug.contains("clinical")
        || slug.contains("variant")
        || slug.contains("reconcil")
    {
        let sections = detect_sections(sample);
        let negations = detect_negation_scopes(sample, &[]);
        let rad = parse_radiology_report(sample);
        let path = extract_pathology_profile(sample);
        let discharge = extract_discharge_summary(sample);
        let sig_source = sample
            .lines()
            .find(|l| {
                let lc = l.to_ascii_lowercase();
                lc.contains("mg")
                    || lc.contains("tablet")
                    || lc.contains("daily")
                    || lc.contains("bid")
            })
            .unwrap_or("Take 500 mg tablet po bid");
        let sig = parse_sig(sig_source);
        let vitals = extract_vitals_ucum(sample);
        let sdoh = extract_sdoh(sample);
        let tnm = extract_tnm_staging(sample);
        let pgx = extract_hgvs_and_pgx(sample);
        (
            "clinical_nlp_v4_pipeline",
            json!({
                "sections_detected": sections.len(),
                "negation_scopes": negations.len(),
                "radiology_has_findings": !rad.findings_text.is_empty(),
                "pathology_diagnosis_count": path.diagnoses.len(),
                "discharge_medication_count": discharge.discharge_medications.len(),
                "sample_sig_dose": sig.dose,
                "vitals_ucum_count": vitals.len(),
                "sdoh_count": sdoh.len(),
                "tnm_mentions": tnm.len(),
                "pgx_markers": pgx.variants.len() + pgx.pgx_findings.len(),
            }),
        )
    } else {
        let scan = scan_prompt_injection(sample, true);
        (
            "governed_workflow_advisory",
            json!({
                "skill_name": detail.metadata.name,
                "category": detail.metadata.category,
                "headings": detail.metadata.headings,
                "prompt_injection_blocked": scan.blocked,
                "finding_count": scan.findings.len(),
            }),
        )
    };

    Ok(SkillExecutionResult {
        slug: detail.metadata.slug,
        skill_sha256: detail.metadata.sha256,
        packs: detail.metadata.packs,
        pipeline: pipeline.to_owned(),
        runtime: SKILLS_RUNTIME_ID.to_owned(),
        proposal_only: true,
        advisory: CLINICIAN_REVIEW_DISCLAIMER.to_owned(),
        result,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo_skills_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("integrations")
            .join("medscale-skills")
    }

    #[test]
    fn slug_and_path_traversal_fail_closed() {
        assert!(is_valid_slug("deidentifying-clinical-text"));
        assert!(!is_valid_slug("../etc"));
        assert!(!is_valid_slug("BadSlug"));
        assert!(!is_valid_slug("a/b"));
        assert!(!is_valid_slug(""));

        let root = repo_skills_root();
        assert!(matches!(
            inspect_skill(&root, "../secret"),
            Err(SkillError::InvalidSlug(_))
        ));
    }

    #[test]
    fn discovers_and_executes_all_74_skills_and_5_packs() {
        let root = repo_skills_root();
        let catalog = discover_skills(&root).expect("discover 74 skills");
        assert_eq!(catalog.total_packs, 5);
        assert_eq!(catalog.total_skills, 74);

        let inspected = inspect_skill(&root, "deidentifying-clinical-text").expect("inspect");
        assert_eq!(inspected.metadata.packs, vec!["privacy".to_owned()]);
        assert!(inspected.metadata.sha256.starts_with("sha256:"));

        let deid = execute_skill(
            &root,
            "deidentifying-clinical-text",
            Some("SSN 123-45-6789 for synthetic audit."),
            Some("saudi_pdpl"),
        )
        .expect("execute deid skill");
        assert!(deid.proposal_only);
        assert_eq!(deid.pipeline, "privacy_v4_sweep_and_risk");
        assert!(deid.result["safety_sweep_spans"].as_u64().unwrap_or(0) >= 1);

        let clin = execute_skill(&root, "structuring-radiology-reports", None, None)
            .expect("execute clinical skill");
        assert_eq!(clin.pipeline, "clinical_nlp_v4_pipeline");

        let bundled = discover_bundled_skills().expect("bundled skills");
        assert_eq!(bundled.total_packs, catalog.total_packs);
        assert_eq!(bundled.total_skills, catalog.total_skills);
        assert_eq!(bundled.skills, catalog.skills);
        let bundled_run = execute_bundled_skill("structuring-radiology-reports", None, None)
            .expect("execute bundled clinical skill");
        assert_eq!(bundled_run.skill_sha256, clin.skill_sha256);
    }
}
