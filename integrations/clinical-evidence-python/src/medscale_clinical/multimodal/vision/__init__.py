# SPDX-License-Identifier: Apache-2.0
# Modified from maziyarpanahi/openmed@5b79cae5 (openmed/multimodal/vision/__init__.py): renamed package/symbols to medscale_clinical / MedScale.
"""On-device vision contracts for multimodal workflows.

This package groups the vision-specific contracts that build on the shared
:mod:`medscale_clinical.multimodal` ingestion surface. The sub-packages stay stdlib-only,
so importing :mod:`medscale_clinical.multimodal.vision` never pulls an optional extra.
"""

from __future__ import annotations

from . import pathology, runtime, safety

__all__ = ["runtime", "pathology", "safety"]
