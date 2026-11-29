# SPDX-License-Identifier: Apache-2.0
# Modified from maziyarpanahi/openmed@5b79cae5 (openmed/clinical/grounding/linkers/rxnorm.py): renamed package/symbols to medscale_clinical / MedScale.
"""RxNorm approximate-match linker for medication spans.

Reference implementation for the free-vocabulary linkers; the shared
candidate-generation lives in :mod:`.base`.
"""

from __future__ import annotations

from medscale_clinical.core.labels import DRUG, MEDICATION

from ..registry import register_linker
from .base import VocabLinker


class RxNormLinker(VocabLinker):
    """Map medication text to ranked RxNorm ``Candidate`` codes."""

    system = "RXNORM"
    key = "rxnorm"
    required_label = MEDICATION
    compatible_labels = frozenset({DRUG})


register_linker("rxnorm", RxNormLinker)
