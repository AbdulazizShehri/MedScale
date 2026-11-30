# SPDX-License-Identifier: Apache-2.0
# Modified from maziyarpanahi/openmed@5b79cae5 (openmed/eval/suites/openmed_synth.py): renamed package/symbols to medscale_clinical / MedScale.
"""Offline MedScale synthetic clinical-PHI evaluation suite."""

from __future__ import annotations

from typing import Any, Sequence

from medscale_clinical.eval.golden import GoldenFixture
from medscale_clinical.eval.harness import BenchmarkFixture, ModelRunner, run_benchmark
from medscale_clinical.eval.report import BenchmarkReport
from medscale_clinical.eval.synth_corpus import (
    CORPUS_ID,
    CORPUS_LICENSE,
    CORPUS_VERSION,
    DEFAULT_CORPUS_SIZE,
    DEFAULT_SEED,
    corpus_content_hash,
    corpus_provider_manifest,
    generate_corpus,
    label_distribution,
    load_published_provider_receipt,
)
from medscale_clinical.training.synthetic.provider_versions import compare_provider_manifests

MEDSCALE_SYNTH = CORPUS_ID
MEDSCALE_SYNTH_REFERENCE_MODEL = "medscale-synth-reference"
MEDSCALE_SYNTH_DATASET_CARD = "docs/datasets/medscale-synth-phi.md"
MEDSCALE_SYNTH_DEFAULT_SEED = DEFAULT_SEED
MEDSCALE_SYNTH_DEFAULT_CORPUS_SIZE = DEFAULT_CORPUS_SIZE


def load_medscale_synth_fixtures(
    *,
    seed: int = DEFAULT_SEED,
    corpus_size: int = DEFAULT_CORPUS_SIZE,
    size: int | None = None,
) -> list[BenchmarkFixture]:
    """Generate and validate the suite through the golden-fixture loader."""

    effective_size = corpus_size if size is None else size
    return [
        GoldenFixture.from_mapping(row).to_benchmark_fixture()
        for row in generate_corpus(seed=seed, size=effective_size)
    ]


def medscale_synth_suite_metadata(
    *,
    seed: int = DEFAULT_SEED,
    corpus_size: int = DEFAULT_CORPUS_SIZE,
    size: int | None = None,
) -> dict[str, Any]:
    """Return raw-text-free provenance and distribution metadata.

    ``surrogate_providers`` records the Faker version, per-locale provider
    probe digests, repository table digests, and per-locale output digests.
    ``provider_drift`` compares them with the published receipt and carries
    the ``provider_version_drift`` reason when the regenerated corpus or its
    providers differ. Neither field contains generated values.
    """

    effective_size = corpus_size if size is None else size
    rows = generate_corpus(seed=seed, size=effective_size)
    labels = label_distribution(rows)
    languages = sorted({str(row["language"]) for row in rows})
    providers = corpus_provider_manifest(seed=seed, size=effective_size, rows=rows)
    drift = compare_provider_manifests(load_published_provider_receipt(), providers)
    return {
        "suite": MEDSCALE_SYNTH,
        "dataset": CORPUS_ID,
        "version": CORPUS_VERSION,
        "seed": seed,
        "corpus_size": len(rows),
        "record_count": len(rows),
        "content_hash": corpus_content_hash(rows),
        "content_hash_algorithm": "sha256",
        "labels": list(labels),
        "label_distribution": labels,
        "languages": languages,
        "license": CORPUS_LICENSE,
        "redistribution": "public synthetic corpus; no credentialing required",
        "provenance": "Faker and MedScale clinical-ID providers",
        "surrogate_providers": providers,
        "provider_drift": drift.to_dict(),
        "synthetic": True,
        "contains_real_phi": False,
        "requires_credentials": False,
        "dataset_card": MEDSCALE_SYNTH_DATASET_CARD,
    }


def medscale_synth_reference_runner(
    fixture: BenchmarkFixture,
    _model_name: str,
    _device: str,
) -> Sequence[Any]:
    """Return the gold spans for the no-model local smoke benchmark."""

    return fixture.gold_spans


def medscale_synth_execution_metadata(
    model_name: str, runner: ModelRunner | None = None
) -> dict[str, Any]:
    """Describe the execution path without claiming real-model validation."""
    reference = runner is medscale_synth_reference_runner or (
        runner is None and model_name == MEDSCALE_SYNTH_REFERENCE_MODEL
    )
    return {
        "uses_gold_reference": reference,
        "evaluation_kind": (
            "fixture_smoke_only"
            if reference
            else "caller_supplied_runner"
            if runner is not None
            else "model_on_synthetic_corpus"
        ),
        "clinical_validation": False,
    }


def run_medscale_synth_benchmark(
    *,
    model_name: str = MEDSCALE_SYNTH_REFERENCE_MODEL,
    device: str = "cpu",
    seed: int = DEFAULT_SEED,
    corpus_size: int = DEFAULT_CORPUS_SIZE,
    runner: ModelRunner | None = None,
    generated_at: str | None = None,
) -> BenchmarkReport:
    """Run the suite with an explicit gold-smoke, injected, or model path.

    A named model uses the regular local model runner; only the reference alias
    selects gold spans. Model assets must already be available for offline use.
    """

    fixtures = load_medscale_synth_fixtures(seed=seed, corpus_size=corpus_size)
    return run_benchmark(
        fixtures,
        suite=MEDSCALE_SYNTH,
        model_name=model_name,
        device=device,
        runner=(
            medscale_synth_reference_runner
            if runner is None and model_name == MEDSCALE_SYNTH_REFERENCE_MODEL
            else runner
        ),
        generated_at=generated_at,
        metadata={
            **medscale_synth_suite_metadata(seed=seed, corpus_size=corpus_size),
            **medscale_synth_execution_metadata(model_name, runner),
        },
    )


__all__ = [
    "MEDSCALE_SYNTH",
    "MEDSCALE_SYNTH_DATASET_CARD",
    "MEDSCALE_SYNTH_DEFAULT_CORPUS_SIZE",
    "MEDSCALE_SYNTH_DEFAULT_SEED",
    "MEDSCALE_SYNTH_REFERENCE_MODEL",
    "load_medscale_synth_fixtures",
    "medscale_synth_reference_runner",
    "medscale_synth_execution_metadata",
    "medscale_synth_suite_metadata",
    "run_medscale_synth_benchmark",
]
