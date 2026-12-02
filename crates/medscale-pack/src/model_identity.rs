//! Deterministic, collision-safe MedScale catalog display names and alias
//! identifiers paired with immutable upstream source repository provenance.

use std::fmt::Write as _;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MedScaleCatalogIdentity {
    pub medscale_catalog_id: String,
    pub display_name: String,
    pub source_repo_id: String,
    pub source_publisher: String,
}

const VARIANT_SUFFIXES: &[(&str, &str, &str)] = &[
    ("-onnx-android", "-onnx-mobile", " (ONNX Mobile)"),
    ("-onnx-webgpu", "-onnx-webgpu", " (ONNX WebGPU)"),
    ("-mlx-8bit", "-mlx-8bit", " (8-bit MLX)"),
    ("-mlx-q8", "-mlx-q8", " (Q8 MLX)"),
    ("-mlx-4bit", "-mlx-4bit", " (4-bit MLX)"),
    ("-mlx-q4", "-mlx-q4", " (Q4 MLX)"),
    ("-mlx", "-mlx", " (MLX)"),
];

fn general_or_vision_override(slug: &str) -> Option<(&'static str, &'static str)> {
    match slug {
        "laneformer-2b-it-q4-mlx" => Some((
            "medscale/clinical-laneformer-2b-it-q4-mlx",
            "MedScale Laneformer Instruct — 2B (Q4 MLX)",
        )),
        "maple-preview-4bit-mlx" => Some((
            "medscale/clinical-maple-preview-4bit-mlx",
            "MedScale Maple Preview (4-bit MLX)",
        )),
        "maple-preview-4bit-onnx-android" => Some((
            "medscale/clinical-maple-preview-4bit-onnx-mobile",
            "MedScale Maple Preview (4-bit ONNX Mobile)",
        )),
        "maple-preview-4bit-onnx-webgpu" => Some((
            "medscale/clinical-maple-preview-4bit-onnx-webgpu",
            "MedScale Maple Preview (4-bit ONNX WebGPU)",
        )),
        "maple-preview-8bit-mlx" => Some((
            "medscale/clinical-maple-preview-8bit-mlx",
            "MedScale Maple Preview (8-bit MLX)",
        )),
        "Ministral-3B-Medical-v1" => Some((
            "medscale/clinical-ministral-3b-medical-v1",
            "MedScale Medical Ministral — 3B",
        )),
        "Ministral-3B-PII-Preview" => Some((
            "medscale/pii-ministral-3b-preview",
            "MedScale PII Ministral Preview — 3B",
        )),
        "Qwen2.5-VL-3B-Medical-v1" => Some((
            "medscale/clinical-qwen2.5-vl-3b-medical-v1",
            "MedScale Medical Qwen2.5-VL — 3B",
        )),
        "Qwen3.5-2B-Medical-v1" => Some((
            "medscale/clinical-qwen3.5-2b-medical-v1",
            "MedScale Medical Qwen3.5 — 2B",
        )),
        "Ministral-3B-MedVL" => Some((
            "medscale/vision-ministral-3b-medvl",
            "MedScale Vision Ministral MedVL — 3B",
        )),
        "Qwen2.5-3B-MedVL" => Some((
            "medscale/vision-qwen2.5-3b-medvl",
            "MedScale Vision Qwen2.5 MedVL — 3B",
        )),
        "Qwen3.5-2B-MedVL" => Some((
            "medscale/vision-qwen3.5-2b-medvl",
            "MedScale Vision Qwen3.5 MedVL — 2B",
        )),
        _ => None,
    }
}

fn domain_label(raw: &str) -> Option<(&'static str, &'static str)> {
    match raw {
        "Anatomy" => Some(("Anatomy", "anatomy")),
        "BloodCancer" => Some(("Blood Cancer", "blood-cancer")),
        "Chemical" => Some(("Chemical", "chemical")),
        "DNA" => Some(("DNA", "dna")),
        "Disease" => Some(("Disease", "disease")),
        "Genome" => Some(("Genome", "genome")),
        "Genomic" => Some(("Genomic", "genomic")),
        "Oncology" => Some(("Oncology", "oncology")),
        "Organism" => Some(("Organism", "organism")),
        "Pathology" => Some(("Pathology", "pathology")),
        "Pharma" => Some(("Pharma", "pharma")),
        "Protein" => Some(("Protein", "protein")),
        "Species" => Some(("Species", "species")),
        _ => None,
    }
}

fn humanize_token(tok: &str) -> String {
    let mapped = match tok {
        "BiomedBERTFull" => "BiomedBERT Full",
        "ClinicDischarge" => "Clinic Discharge",
        "LiteClinicalU" => "LiteClinical-U",
        "mClinicalE5" => "Multilingual ClinicalE5",
        "mLiteClinical" => "Multilingual LiteClinical",
        "mSuperClinical" => "Multilingual SuperClinical",
        other => return other.to_owned(),
    };
    mapped.to_owned()
}

fn sanitize_slug_segment(raw: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = true;
    for ch in raw.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() || lower == '.' {
            out.push(lower);
            prev_dash = false;
        } else if lower == '-' {
            if !prev_dash {
                out.push('-');
                prev_dash = true;
            }
        } else if !prev_dash {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

fn capitalize_word(w: &str) -> String {
    let mut chars = w.chars();
    match chars.next() {
        Some(first) => {
            let mut s = first.to_uppercase().to_string();
            s.push_str(chars.as_str());
            s
        }
        None => String::new(),
    }
}

fn split_variant_suffix(slug: &str) -> (&str, &str, &str) {
    for &(raw_suffix, slug_suffix, disp_suffix) in VARIANT_SUFFIXES {
        if let Some(base) = slug.strip_suffix(raw_suffix) {
            return (base, slug_suffix, disp_suffix);
        }
    }
    (slug, "", "")
}

/// Derives the deterministic MedScale catalog identifier (`medscale/<slug>`)
/// and human-readable display name (`MedScale ...`) from `source_repo_id`.
#[must_use]
pub fn derive_medscale_catalog_identity(source_repo_id: &str) -> MedScaleCatalogIdentity {
    let (source_publisher, slug) = match source_repo_id.split_once('/') {
        Some((owner, rest)) => (owner, rest),
        None => ("unknown", source_repo_id),
    };

    if let Some((cid, dname)) = general_or_vision_override(slug) {
        return MedScaleCatalogIdentity {
            medscale_catalog_id: cid.to_owned(),
            display_name: dname.to_owned(),
            source_repo_id: source_repo_id.to_owned(),
            source_publisher: source_publisher.to_owned(),
        };
    }

    let (without_format, fmt_slug, fmt_disp) = split_variant_suffix(slug);
    let mut work = without_format.strip_suffix("-v1").unwrap_or(without_format);

    if !source_publisher.is_empty()
        && let Some(stripped) = work
            .get(..source_publisher.len() + 1)
            .filter(|prefix| {
                prefix
                    .strip_suffix('-')
                    .is_some_and(|p| p.eq_ignore_ascii_case(source_publisher))
            })
            .and_then(|_| work.get(source_publisher.len() + 1..))
    {
        work = stripped;
    }

    if let Some(rest_raw) = work.strip_prefix("privacy-filter") {
        let rest = rest_raw.trim_start_matches('-');
        let parts: Vec<&str> = if rest.is_empty() {
            Vec::new()
        } else {
            rest.split('-').filter(|p| !p.is_empty()).collect()
        };
        let labels: Vec<String> = parts
            .iter()
            .map(|&p| match p {
                "multilingual" => "Multilingual".to_owned(),
                "nemotron" => "Nemotron".to_owned(),
                "v2" => "v2".to_owned(),
                other => capitalize_word(other),
            })
            .collect();
        let suffix_part = if parts.is_empty() {
            String::new()
        } else {
            format!("-{}", parts.join("-"))
        };
        let label_part = if labels.is_empty() {
            String::new()
        } else {
            format!(" {}", labels.join(" "))
        };
        return MedScaleCatalogIdentity {
            medscale_catalog_id: format!("medscale/privacy-filter{suffix_part}{fmt_slug}"),
            display_name: format!("MedScale Privacy Filter{label_part}{fmt_disp}"),
            source_repo_id: source_repo_id.to_owned(),
            source_publisher: source_publisher.to_owned(),
        };
    }

    if let Some(rest) = work.strip_prefix("ZeroShot-NER-") {
        let parts: Vec<&str> = rest.split('-').collect();
        if parts.len() >= 3 {
            let dom_raw = parts[0];
            let params_raw = parts[parts.len() - 1];
            let mid = &parts[1..parts.len() - 1];
            let scale_raw = mid.join(" ");
            let scale_slug = mid
                .iter()
                .map(|p| p.to_ascii_lowercase())
                .collect::<Vec<_>>()
                .join("-");
            let (dom_disp, dom_slug) = domain_label(dom_raw)
                .map(|(d, s)| (d.to_owned(), s.to_owned()))
                .unwrap_or_else(|| (dom_raw.to_owned(), sanitize_slug_segment(dom_raw)));
            let scale_disp = if scale_raw == "Multi" {
                "Multilingual".to_owned()
            } else {
                scale_raw
            };
            return MedScaleCatalogIdentity {
                medscale_catalog_id: format!(
                    "medscale/{dom_slug}-{scale_slug}-{}{fmt_slug}",
                    params_raw.to_ascii_lowercase()
                ),
                display_name: format!("MedScale {dom_disp} {scale_disp} — {params_raw}{fmt_disp}"),
                source_repo_id: source_repo_id.to_owned(),
                source_publisher: source_publisher.to_owned(),
            };
        }
    }

    if let Some(rest) = work.strip_prefix("ClinicalNER-") {
        let parts: Vec<&str> = rest.split('-').filter(|p| !p.is_empty()).collect();
        if parts.len() >= 2 {
            let params_raw = parts[parts.len() - 1];
            let mid = parts[..parts.len() - 1]
                .iter()
                .map(|p| humanize_token(p))
                .collect::<Vec<_>>()
                .join(" ");
            let lower_joined = parts
                .iter()
                .map(|p| p.to_ascii_lowercase())
                .collect::<Vec<_>>()
                .join("-");
            return MedScaleCatalogIdentity {
                medscale_catalog_id: format!("medscale/clinical-ner-{lower_joined}{fmt_slug}"),
                display_name: format!("MedScale Clinical NER {mid} — {params_raw}{fmt_disp}"),
                source_repo_id: source_repo_id.to_owned(),
                source_publisher: source_publisher.to_owned(),
            };
        }
    }

    if let Some(rest) = work.strip_prefix("NER-") {
        let parts: Vec<&str> = rest.split('-').filter(|p| !p.is_empty()).collect();
        if parts.len() >= 3 {
            let dom_raw = parts[0];
            let params_raw = parts[parts.len() - 1];
            let backbone_tokens = &parts[1..parts.len() - 1];
            let dom_key = dom_raw.strip_suffix("Detect").unwrap_or(dom_raw);
            let (dom_disp, dom_slug) = domain_label(dom_key)
                .map(|(d, s)| (d.to_owned(), s.to_owned()))
                .unwrap_or_else(|| (dom_key.to_owned(), sanitize_slug_segment(dom_key)));
            let backbone_slug = backbone_tokens
                .iter()
                .map(|p| p.to_ascii_lowercase())
                .collect::<Vec<_>>()
                .join("-");
            let backbone_disp = backbone_tokens
                .iter()
                .map(|p| humanize_token(p))
                .collect::<Vec<_>>()
                .join(" ");
            return MedScaleCatalogIdentity {
                medscale_catalog_id: format!(
                    "medscale/ner-{dom_slug}-{backbone_slug}-{}{fmt_slug}",
                    params_raw.to_ascii_lowercase()
                ),
                display_name: format!(
                    "MedScale {dom_disp} {backbone_disp} — {params_raw}{fmt_disp}"
                ),
                source_repo_id: source_repo_id.to_owned(),
                source_publisher: source_publisher.to_owned(),
            };
        }
    }

    if let Some(rest) = work.strip_prefix("PII-") {
        let parts: Vec<&str> = rest.split('-').filter(|p| !p.is_empty()).collect();
        if parts.len() >= 2 {
            let params_raw = parts[parts.len() - 1];
            let mid = parts[..parts.len() - 1]
                .iter()
                .map(|p| humanize_token(p))
                .collect::<Vec<_>>()
                .join(" ");
            let lower_joined = parts
                .iter()
                .map(|p| p.to_ascii_lowercase())
                .collect::<Vec<_>>()
                .join("-");
            return MedScaleCatalogIdentity {
                medscale_catalog_id: format!("medscale/pii-{lower_joined}{fmt_slug}"),
                display_name: format!("MedScale PII {mid} — {params_raw}{fmt_disp}"),
                source_repo_id: source_repo_id.to_owned(),
                source_publisher: source_publisher.to_owned(),
            };
        }
    }

    let cleaned_slug = sanitize_slug_segment(work);
    let cleaned_owner = sanitize_slug_segment(source_publisher);
    let full_slug = if !cleaned_owner.is_empty() && cleaned_owner != "unknown" {
        if cleaned_slug.is_empty() {
            cleaned_owner
        } else {
            format!("{cleaned_owner}-{cleaned_slug}")
        }
    } else {
        cleaned_slug
    };
    let words: Vec<String> = full_slug
        .split('-')
        .filter(|w| !w.is_empty())
        .map(capitalize_word)
        .collect();
    let alias_tail = if full_slug.is_empty() {
        "model"
    } else {
        full_slug.as_str()
    };
    let title_tail = if words.is_empty() {
        "Catalog Model".to_owned()
    } else {
        words.join(" ")
    };

    MedScaleCatalogIdentity {
        medscale_catalog_id: format!("medscale/{alias_tail}{fmt_slug}"),
        display_name: format!("MedScale {title_tail}{fmt_disp}"),
        source_repo_id: source_repo_id.to_owned(),
        source_publisher: source_publisher.to_owned(),
    }
}

/// Truthful attribution statement clarifying MedScale catalog aliases vs
/// original upstream weights and licensing.
#[must_use]
pub fn format_catalog_provenance(
    source_repo_id: &str,
    source_publisher: &str,
    license: &str,
) -> String {
    let mut out = String::new();
    let _ = write!(
        out,
        "MedScale ecosystem catalog alias for discovery and resolution; upstream model weights and repository are published by {source_publisher} ({source_repo_id}) under license {license}. MedScale does not claim original authorship of upstream third-party weights."
    );
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use sha2::{Digest, Sha256};

    use super::*;

    const EXPECTED_CANONICAL_SHA256: &str =
        "4ff5eb3ad3d74f3132fa11f707e8f8b09110d80b675ff8185cca0b23b02bd648";

    #[test]
    fn bundled_catalog_has_zero_collisions_and_matches_typescript_sha256_parity() {
        let jsonl = include_str!("../../../third_party/medscale-model-catalog-v3/models.jsonl");
        let mut cids = HashSet::new();
        let mut names = HashSet::new();
        let mut canonical = String::new();
        let mut count = 0usize;

        for line in jsonl.lines().filter(|l| !l.trim().is_empty()) {
            let v: serde_json::Value = serde_json::from_str(line).expect("valid jsonl row");
            let repo_id = v["repo_id"].as_str().expect("repo_id");
            let id = derive_medscale_catalog_identity(repo_id);
            let pub_lower = id.source_publisher.to_ascii_lowercase();

            assert!(
                id.medscale_catalog_id.starts_with("medscale/"),
                "{}",
                id.medscale_catalog_id
            );
            assert!(
                id.display_name.starts_with("MedScale "),
                "{}",
                id.display_name
            );
            assert!(
                !id.medscale_catalog_id
                    .split(|c: char| !c.is_ascii_alphanumeric())
                    .any(|tok| tok == pub_lower),
                "publisher leaked in {}",
                id.medscale_catalog_id
            );
            assert!(
                !id.display_name
                    .to_ascii_lowercase()
                    .split(|c: char| !c.is_ascii_alphanumeric())
                    .any(|tok| tok == pub_lower),
                "publisher leaked in {}",
                id.display_name
            );
            assert!(
                cids.insert(id.medscale_catalog_id.clone()),
                "duplicate alias {}",
                id.medscale_catalog_id
            );
            assert!(
                names.insert(id.display_name.clone()),
                "duplicate display name {}",
                id.display_name
            );
            writeln!(
                canonical,
                "{}\t{}\t{}",
                id.source_repo_id, id.medscale_catalog_id, id.display_name
            )
            .unwrap();
            count += 1;
        }

        assert_eq!(count, 2266);
        let digest_hex: String = Sha256::digest(canonical.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(
            digest_hex, EXPECTED_CANONICAL_SHA256,
            "Rust catalog identity derivation must match web TypeScript byte for byte"
        );
    }

    #[test]
    fn examples_and_edge_cases_match_unified_spec() {
        let a =
            derive_medscale_catalog_identity("OpenMed/OpenMed-ZeroShot-NER-Anatomy-Medium-209M");
        assert_eq!(a.medscale_catalog_id, "medscale/anatomy-medium-209m");
        assert_eq!(a.display_name, "MedScale Anatomy Medium — 209M");
        assert_eq!(
            a.source_publisher,
            a.source_repo_id.split('/').next().unwrap()
        );

        let p =
            derive_medscale_catalog_identity("OpenMed/OpenMed-NER-AnatomyDetect-PubMed-v2-109M");
        assert_eq!(p.medscale_catalog_id, "medscale/ner-anatomy-pubmed-v2-109m");
        assert_eq!(p.display_name, "MedScale Anatomy PubMed v2 — 109M");

        let f = derive_medscale_catalog_identity("Org/ner-en");
        assert_eq!(f.medscale_catalog_id, "medscale/org-ner-en");
        assert_eq!(f.display_name, "MedScale Org Ner En");
    }
}
