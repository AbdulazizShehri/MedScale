# SPDX-License-Identifier: Apache-2.0
"""Parity and alias-resolution tests for unified MedScale catalog identities."""

from __future__ import annotations

import hashlib
import json
from pathlib import Path
import re

from medscale_clinical.core.catalog_identity import (
    derive_medscale_catalog_identity,
    format_catalog_provenance,
)
from medscale_clinical.core.config import MedScaleConfig
from medscale_clinical.core.hf_hub import resolve_repo_id
from medscale_clinical.core.model_card import render_model_card
from medscale_clinical.core.model_registry import (
    MEDSCALE_MODELS,
    SIZE_RECOMMENDATIONS,
    get_model_info,
    load_manifest_rows,
    resolve_model_identifier,
)
from medscale_clinical.core.model_search import search_models
from medscale_clinical.core.models import ModelLoader
from medscale_clinical.core.pii import (
    _looks_like_privacy_filter_identifier,
    _resolve_effective_pii_model,
)
from medscale_clinical.core.backends import resolve_privacy_filter_model
from medscale_clinical.onnx.inference import OnnxModel
from medscale_clinical.torch.privacy_filter import is_trusted_for_remote_code

_EXPECTED_CANONICAL_SHA256 = (
    "4ff5eb3ad3d74f3132fa11f707e8f8b09110d80b675ff8185cca0b23b02bd648"
)
_ROOT = Path(__file__).resolve().parents[3]


def test_python_catalog_identity_matches_canonical_sha256_without_donor_tokens() -> None:
    manifest = _ROOT / "third_party" / "medscale-model-catalog-v3" / "models.jsonl"
    rows = load_manifest_rows(manifest)
    assert len(rows) == 2266

    seen_aliases: set[str] = set()
    seen_names: set[str] = set()
    lines: list[str] = []
    for row in rows:
        repo_id = row["repo_id"]
        ident = derive_medscale_catalog_identity(repo_id)
        pub_lower = ident.source_publisher.lower()

        assert ident.medscale_catalog_id.startswith("medscale/")
        assert ident.display_name.startswith("MedScale ")
        assert pub_lower not in re.split(r"[^a-z0-9]+", ident.medscale_catalog_id)
        assert pub_lower not in re.split(r"[^a-z0-9]+", ident.display_name.lower())
        assert ident.medscale_catalog_id not in seen_aliases
        assert ident.display_name not in seen_names

        seen_aliases.add(ident.medscale_catalog_id)
        seen_names.add(ident.display_name)
        lines.append(
            f"{ident.source_repo_id}\t{ident.medscale_catalog_id}\t{ident.display_name}\n"
        )

    digest = hashlib.sha256("".join(lines).encode("utf-8")).hexdigest()
    assert digest == _EXPECTED_CANONICAL_SHA256


def test_registry_search_and_model_card_resolve_medscale_aliases() -> None:
    for info in MEDSCALE_MODELS.values():
        if info.medscale_catalog_id and info.source_publisher:
            pub_tokens = re.split(r"[^a-z0-9]+", info.display_name.lower())
            assert info.source_publisher.lower() not in pub_tokens

    alias = "medscale/anatomy-medium-209m"
    expected_repo = "OpenMed/OpenMed-ZeroShot-NER-Anatomy-Medium-209M"

    info = get_model_info(alias)
    assert info is not None
    assert info.model_id == expected_repo
    assert info.source_repo_id == expected_repo
    assert info.medscale_catalog_id == alias
    assert info.display_name == "MedScale Anatomy Medium \u2014 209M"
    assert resolve_model_identifier(alias) == expected_repo

    hits = search_models(query=alias)
    assert len(hits) >= 1
    assert any(h.repo_id == expected_repo and h.medscale_catalog_id == alias for h in hits)
    assert any(h.display_name == "MedScale Anatomy Medium \u2014 209M" for h in hits)
    mlx_hits = search_models(query=f"{alias}-mlx")
    assert len(mlx_hits) == 1
    assert mlx_hits[0].medscale_catalog_id == f"{alias}-mlx"

    raw_rows = json.loads(
        next(
            line
            for line in (
                _ROOT / "third_party" / "medscale-model-catalog-v3" / "models.jsonl"
            )
            .read_text(encoding="utf-8")
            .splitlines()
            if expected_repo in line
        )
    )
    card = render_model_card(raw_rows)
    assert card.find("# MedScale Anatomy Medium \u2014 209M") != -1
    assert f"`{alias}`" in card
    assert f"`{expected_repo}`" in card
    assert "## Source, License & Provenance" in card
    assert "does not claim original authorship" in format_catalog_provenance(
        expected_repo, "OpenMed", "apache-2.0"
    )


def test_android_onnx_model_card_uses_medscale_identity_and_clean_attribution() -> None:
    manifest = _ROOT / "third_party" / "medscale-model-catalog-v3" / "models.jsonl"
    row = json.loads(
        next(
            line
            for line in manifest.read_text(encoding="utf-8").splitlines()
            if '"OpenMed/OpenMed-PII-ClinicalE5-Small-33M-v1-onnx-android"' in line
        )
    )
    card = render_model_card(row)
    assert "# MedScale PII ClinicalE5 Small \u2014 33M (ONNX Mobile)" in card
    assert "`medscale/pii-clinicale5-small-33m-onnx-mobile`" in card
    assert "`OpenMed/OpenMed-PII-ClinicalE5-Small-33M-v1-onnx-android`" in card
    assert "does not claim original authorship" in card
    assert "https://github.com/AbdulazizShehri/MedScale" in card
    assert "title={OpenMed NER: Open-Source" in card
    assert "openmed-mascot-lockup.png" not in card
    assert "maziyarpanahi/openmed" not in card
    assert "com.github.maziyarpanahi" not in card


def test_registry_keys_and_runtime_paths_resolve_medscale_aliases(
    monkeypatch: object,
) -> None:
    assert "pii_superclinical_small" in MEDSCALE_MODELS
    assert any(k.startswith("disease_detection_") for k in MEDSCALE_MODELS)
    assert not any(k.startswith("openmed_") for k in MEDSCALE_MODELS)
    assert "pii_superclinical_small" in SIZE_RECOMMENDATIONS["fast"]

    onnx_alias = "medscale/pii-clinicale5-small-33m-onnx-mobile"
    onnx_repo = "OpenMed/OpenMed-PII-ClinicalE5-Small-33M-v1-onnx-android"
    assert resolve_repo_id(onnx_alias) == onnx_repo

    loader = ModelLoader(MedScaleConfig(backend="onnx"))
    assert loader._resolve_model_name(onnx_alias) == onnx_repo

    seen_backend_models: list[str] = []

    class DummyBackend:
        def create_pipeline(self, model_name: str, **_kwargs: object) -> str:
            seen_backend_models.append(model_name)
            return f"ok:{model_name}"

    monkeypatch.setattr(
        "medscale_clinical.core.backends.get_backend",
        lambda *_a, **_kw: DummyBackend(),
    )
    pipe = loader.create_pipeline(onnx_alias)
    assert pipe == f"ok:{onnx_repo}"
    assert seen_backend_models == [onnx_repo]

    downloaded: list[str] = []

    def fake_snapshot_download(**kwargs: object) -> str:
        downloaded.append(str(kwargs["repo_id"]))
        raise RuntimeError("stop-before-io")

    monkeypatch.setattr(
        "medscale_clinical.onnx.inference._load_snapshot_download",
        lambda: fake_snapshot_download,
    )
    try:
        OnnxModel.from_pretrained(onnx_alias)
    except RuntimeError as exc:
        assert "stop-before-io" in str(exc)
    assert downloaded == [onnx_repo]

    assert (
        _resolve_effective_pii_model("medscale/pii-superclinical-small-44m", "fr")
        != "OpenMed/OpenMed-PII-SuperClinical-Small-44M-v1"
    )
    assert _looks_like_privacy_filter_identifier("medscale/privacy-filter-multilingual")
    assert is_trusted_for_remote_code("medscale/privacy-filter-multilingual")
    assert not is_trusted_for_remote_code("attacker/privacy-filter-multilingual")
    assert resolve_privacy_filter_model("medscale/privacy-filter-mlx", "torch") == (
        "openai/privacy-filter"
    )
