# SPDX-License-Identifier: Apache-2.0
# Modified from maziyarpanahi/openmed@5b79cae5 (openmed/multimodal/streaming/transcript/__init__.py): renamed package/symbols to medscale_clinical / MedScale.
"""Content-free transcript revision lineage."""

from .revision_ledger import (
    MappedSpan,
    RevisionKind,
    RevisionLedger,
    RevisionLedgerError,
    SpanInvalidation,
    SpanReference,
    TranscriptToken,
)

__all__ = [
    "MappedSpan",
    "RevisionKind",
    "RevisionLedger",
    "RevisionLedgerError",
    "SpanInvalidation",
    "SpanReference",
    "TranscriptToken",
]
