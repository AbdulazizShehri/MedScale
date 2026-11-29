# SPDX-License-Identifier: Apache-2.0
# Modified from maziyarpanahi/openmed@5b79cae5 (openmed/coreml/__init__.py): renamed package/symbols to medscale_clinical / MedScale.
"""CoreML export tools for MedScale.

Convert HuggingFace token-classification models to CoreML format
for deployment on iOS and macOS.

Install with: ``pip install medscale[coreml]``
"""

from __future__ import annotations

from medscale_clinical.core.capabilities import is_backend_available as _is_backend_available
from medscale_clinical.core.capabilities import require_backend as _require_backend

__all__ = ["ensure_coreml_available", "is_coreml_available"]


def is_coreml_available() -> bool:
    """Return True when the ``coreml`` extra is importable, without importing it."""

    return _is_backend_available("coreml")


def ensure_coreml_available() -> None:
    """Raise an actionable error when the ``coreml`` extra is not installed."""

    _require_backend("coreml", feature="CoreML export")
