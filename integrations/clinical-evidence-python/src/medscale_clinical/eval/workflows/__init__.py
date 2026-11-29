# SPDX-License-Identifier: Apache-2.0
# Modified from maziyarpanahi/openmed@5b79cae5 (openmed/eval/workflows/__init__.py): renamed package/symbols to medscale_clinical / MedScale.
"""Governed evaluation contracts for clinical workflows."""

from medscale_clinical.eval.workflows.sealed_manifest import (
    REASON_COMPONENT_DIGEST_MISMATCH,
    REASON_ELIGIBLE,
    REASON_INCOMPLETE_EVALUATION_SNAPSHOT,
    REASON_INCOMPLETE_MANIFEST,
    REASON_INVALID_EVALUATION_SNAPSHOT,
    REASON_INVALID_MANIFEST,
    REASON_MUTABLE_MANIFEST,
    SEALED_MANIFEST_COMPONENTS,
    SEALED_MANIFEST_SCHEMA_VERSION,
    SEALED_MANIFEST_VERIFICATION_SCHEMA_VERSION,
    SealedManifestError,
    SealedManifestVerification,
    SealedWorkflowManifest,
    seal_workflow_manifest,
    verify_at_evaluation_start,
)

__all__ = [
    "REASON_COMPONENT_DIGEST_MISMATCH",
    "REASON_ELIGIBLE",
    "REASON_INCOMPLETE_EVALUATION_SNAPSHOT",
    "REASON_INCOMPLETE_MANIFEST",
    "REASON_INVALID_EVALUATION_SNAPSHOT",
    "REASON_INVALID_MANIFEST",
    "REASON_MUTABLE_MANIFEST",
    "SEALED_MANIFEST_COMPONENTS",
    "SEALED_MANIFEST_SCHEMA_VERSION",
    "SEALED_MANIFEST_VERIFICATION_SCHEMA_VERSION",
    "SealedManifestError",
    "SealedManifestVerification",
    "SealedWorkflowManifest",
    "seal_workflow_manifest",
    "verify_at_evaluation_start",
]
