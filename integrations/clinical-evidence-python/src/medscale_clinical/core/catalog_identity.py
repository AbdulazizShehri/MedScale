# SPDX-License-Identifier: Apache-2.0
"""Deterministic, collision-safe MedScale catalog display names and aliases."""

from __future__ import annotations

from dataclasses import dataclass
import re

_VARIANT_SUFFIXES: tuple[tuple[str, str, str], ...] = (
    ("-onnx-android", "-onnx-mobile", " (ONNX Mobile)"),
    ("-onnx-webgpu", "-onnx-webgpu", " (ONNX WebGPU)"),
    ("-mlx-8bit", "-mlx-8bit", " (8-bit MLX)"),
    ("-mlx-q8", "-mlx-q8", " (Q8 MLX)"),
    ("-mlx-4bit", "-mlx-4bit", " (4-bit MLX)"),
    ("-mlx-q4", "-mlx-q4", " (Q4 MLX)"),
    ("-mlx", "-mlx", " (MLX)"),
)

_GENERAL_AND_VISION_OVERRIDES: dict[str, tuple[str, str]] = {
    "laneformer-2b-it-q4-mlx": (
        "medscale/clinical-laneformer-2b-it-q4-mlx",
        "MedScale Laneformer Instruct \u2014 2B (Q4 MLX)",
    ),
    "maple-preview-4bit-mlx": (
        "medscale/clinical-maple-preview-4bit-mlx",
        "MedScale Maple Preview (4-bit MLX)",
    ),
    "maple-preview-4bit-onnx-android": (
        "medscale/clinical-maple-preview-4bit-onnx-mobile",
        "MedScale Maple Preview (4-bit ONNX Mobile)",
    ),
    "maple-preview-4bit-onnx-webgpu": (
        "medscale/clinical-maple-preview-4bit-onnx-webgpu",
        "MedScale Maple Preview (4-bit ONNX WebGPU)",
    ),
    "maple-preview-8bit-mlx": (
        "medscale/clinical-maple-preview-8bit-mlx",
        "MedScale Maple Preview (8-bit MLX)",
    ),
    "Ministral-3B-Medical-v1": (
        "medscale/clinical-ministral-3b-medical-v1",
        "MedScale Medical Ministral \u2014 3B",
    ),
    "Ministral-3B-PII-Preview": (
        "medscale/pii-ministral-3b-preview",
        "MedScale PII Ministral Preview \u2014 3B",
    ),
    "Qwen2.5-VL-3B-Medical-v1": (
        "medscale/clinical-qwen2.5-vl-3b-medical-v1",
        "MedScale Medical Qwen2.5-VL \u2014 3B",
    ),
    "Qwen3.5-2B-Medical-v1": (
        "medscale/clinical-qwen3.5-2b-medical-v1",
        "MedScale Medical Qwen3.5 \u2014 2B",
    ),
    "Ministral-3B-MedVL": (
        "medscale/vision-ministral-3b-medvl",
        "MedScale Vision Ministral MedVL \u2014 3B",
    ),
    "Qwen2.5-3B-MedVL": (
        "medscale/vision-qwen2.5-3b-medvl",
        "MedScale Vision Qwen2.5 MedVL \u2014 3B",
    ),
    "Qwen3.5-2B-MedVL": (
        "medscale/vision-qwen3.5-2b-medvl",
        "MedScale Vision Qwen3.5 MedVL \u2014 2B",
    ),
}

_DOMAIN_LABELS: dict[str, tuple[str, str]] = {
    "Anatomy": ("Anatomy", "anatomy"),
    "BloodCancer": ("Blood Cancer", "blood-cancer"),
    "Chemical": ("Chemical", "chemical"),
    "DNA": ("DNA", "dna"),
    "Disease": ("Disease", "disease"),
    "Genome": ("Genome", "genome"),
    "Genomic": ("Genomic", "genomic"),
    "Oncology": ("Oncology", "oncology"),
    "Organism": ("Organism", "organism"),
    "Pathology": ("Pathology", "pathology"),
    "Pharma": ("Pharma", "pharma"),
    "Protein": ("Protein", "protein"),
    "Species": ("Species", "species"),
}

_TOKEN_LABELS: dict[str, str] = {
    "BiomedBERTFull": "BiomedBERT Full",
    "ClinicDischarge": "Clinic Discharge",
    "LiteClinicalU": "LiteClinical-U",
    "mClinicalE5": "Multilingual ClinicalE5",
    "mLiteClinical": "Multilingual LiteClinical",
    "mSuperClinical": "Multilingual SuperClinical",
}


@dataclass(frozen=True)
class MedScaleCatalogIdentity:
    """User-facing MedScale alias/title paired with upstream source metadata."""

    medscale_catalog_id: str
    display_name: str
    source_repo_id: str
    source_publisher: str


def _sanitize_slug_segment(raw: str) -> str:
    cleaned = re.sub(r"[^a-z0-9.-]+", "-", raw.lower())
    cleaned = cleaned.strip("-")
    return re.sub(r"--+", "-", cleaned)


def _humanize_token(token: str) -> str:
    return _TOKEN_LABELS.get(token, token)


def _split_variant_suffix(slug: str) -> tuple[str, str, str]:
    for raw_suffix, slug_suffix, disp_suffix in _VARIANT_SUFFIXES:
        if slug.endswith(raw_suffix):
            return slug[: -len(raw_suffix)], slug_suffix, disp_suffix
    return slug, "", ""


def derive_medscale_catalog_identity(source_repo_id: str) -> MedScaleCatalogIdentity:
    """Derive deterministic ``medscale/<slug>`` and ``MedScale ...`` identity."""

    if "/" in source_repo_id:
        source_publisher, slug = source_repo_id.split("/", 1)
    else:
        source_publisher, slug = "unknown", source_repo_id

    override = _GENERAL_AND_VISION_OVERRIDES.get(slug)
    if override is not None:
        return MedScaleCatalogIdentity(
            medscale_catalog_id=override[0],
            display_name=override[1],
            source_repo_id=source_repo_id,
            source_publisher=source_publisher,
        )

    without_format, fmt_slug, fmt_disp = _split_variant_suffix(slug)
    work = without_format[:-3] if without_format.endswith("-v1") else without_format

    # Strip duplicated upstream publisher namespace prefix dynamically.
    if source_publisher and work.lower().startswith(source_publisher.lower() + "-"):
        work = work[len(source_publisher) + 1 :]

    if work.startswith("privacy-filter"):
        rest = work[len("privacy-filter") :].lstrip("-")
        parts = [p for p in rest.split("-") if p] if rest else []
        labels = []
        for p in parts:
            if p == "multilingual":
                labels.append("Multilingual")
            elif p == "nemotron":
                labels.append("Nemotron")
            elif p == "v2":
                labels.append("v2")
            else:
                labels.append(p[:1].upper() + p[1:])
        suffix_part = "-" + "-".join(parts) if parts else ""
        label_part = " " + " ".join(labels) if labels else ""
        return MedScaleCatalogIdentity(
            medscale_catalog_id=f"medscale/privacy-filter{suffix_part}{fmt_slug}",
            display_name=f"MedScale Privacy Filter{label_part}{fmt_disp}",
            source_repo_id=source_repo_id,
            source_publisher=source_publisher,
        )

    if work.startswith("ZeroShot-NER-"):
        parts = work[len("ZeroShot-NER-") :].split("-")
        if len(parts) >= 3:
            dom_raw = parts[0]
            params_raw = parts[-1]
            mid = parts[1:-1]
            scale_raw = " ".join(mid)
            scale_slug = "-".join(p.lower() for p in mid)
            dom_disp, dom_slug = _DOMAIN_LABELS.get(
                dom_raw, (dom_raw, _sanitize_slug_segment(dom_raw))
            )
            scale_disp = "Multilingual" if scale_raw == "Multi" else scale_raw
            return MedScaleCatalogIdentity(
                medscale_catalog_id=(
                    f"medscale/{dom_slug}-{scale_slug}-{params_raw.lower()}{fmt_slug}"
                ),
                display_name=f"MedScale {dom_disp} {scale_disp} \u2014 {params_raw}{fmt_disp}",
                source_repo_id=source_repo_id,
                source_publisher=source_publisher,
            )

    if work.startswith("ClinicalNER-"):
        parts = [p for p in work[len("ClinicalNER-") :].split("-") if p]
        if len(parts) >= 2:
            params_raw = parts[-1]
            mid = " ".join(_humanize_token(p) for p in parts[:-1])
            lower_joined = "-".join(p.lower() for p in parts)
            return MedScaleCatalogIdentity(
                medscale_catalog_id=f"medscale/clinical-ner-{lower_joined}{fmt_slug}",
                display_name=f"MedScale Clinical NER {mid} \u2014 {params_raw}{fmt_disp}",
                source_repo_id=source_repo_id,
                source_publisher=source_publisher,
            )

    if work.startswith("NER-"):
        parts = [p for p in work[len("NER-") :].split("-") if p]
        if len(parts) >= 3:
            dom_raw = parts[0]
            params_raw = parts[-1]
            backbone_tokens = parts[1:-1]
            dom_key = dom_raw[:-6] if dom_raw.endswith("Detect") else dom_raw
            dom_disp, dom_slug = _DOMAIN_LABELS.get(
                dom_key, (dom_key, _sanitize_slug_segment(dom_key))
            )
            backbone_slug = "-".join(p.lower() for p in backbone_tokens)
            backbone_disp = " ".join(_humanize_token(p) for p in backbone_tokens)
            return MedScaleCatalogIdentity(
                medscale_catalog_id=(
                    f"medscale/ner-{dom_slug}-{backbone_slug}-{params_raw.lower()}{fmt_slug}"
                ),
                display_name=(
                    f"MedScale {dom_disp} {backbone_disp} \u2014 {params_raw}{fmt_disp}"
                ),
                source_repo_id=source_repo_id,
                source_publisher=source_publisher,
            )

    if work.startswith("PII-"):
        parts = [p for p in work[len("PII-") :].split("-") if p]
        if len(parts) >= 2:
            params_raw = parts[-1]
            mid = " ".join(_humanize_token(p) for p in parts[:-1])
            lower_joined = "-".join(p.lower() for p in parts)
            return MedScaleCatalogIdentity(
                medscale_catalog_id=f"medscale/pii-{lower_joined}{fmt_slug}",
                display_name=f"MedScale PII {mid} \u2014 {params_raw}{fmt_disp}",
                source_repo_id=source_repo_id,
                source_publisher=source_publisher,
            )

    cleaned_slug = _sanitize_slug_segment(work)
    cleaned_owner = _sanitize_slug_segment(source_publisher)
    if cleaned_owner and cleaned_owner != "unknown":
        full_slug = f"{cleaned_owner}-{cleaned_slug}" if cleaned_slug else cleaned_owner
    else:
        full_slug = cleaned_slug
    words = [w[:1].upper() + w[1:] for w in full_slug.split("-") if w]

    return MedScaleCatalogIdentity(
        medscale_catalog_id=f"medscale/{full_slug or 'model'}{fmt_slug}",
        display_name=f"MedScale {' '.join(words) or 'Catalog Model'}{fmt_disp}",
        source_repo_id=source_repo_id,
        source_publisher=source_publisher,
    )


def format_catalog_provenance(
    source_repo_id: str,
    source_publisher: str,
    license_name: str,
) -> str:
    """Return truthful upstream provenance string for model cards and inspectors."""

    return (
        "MedScale ecosystem catalog alias for discovery and resolution; "
        f"upstream model weights and repository are published by {source_publisher} "
        f"({source_repo_id}) under license {license_name}. "
        "MedScale does not claim original authorship of upstream third-party weights."
    )
