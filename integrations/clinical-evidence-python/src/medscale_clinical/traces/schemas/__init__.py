# SPDX-License-Identifier: Apache-2.0
# Modified from maziyarpanahi/openmed@5b79cae5 (openmed/traces/schemas/__init__.py): renamed package/symbols to medscale_clinical / MedScale.
"""Versioned schemas used by MedScale trace and training adapters."""

from .preference import (
    CONTENT_FIELDS,
    PREFERENCE_SCHEMA_VERSION,
    PreferencePair,
    PreferencePairAdapter,
    PreferenceRedactionError,
    PreferenceRedactionReport,
    PreferenceRedactionResult,
    PreferenceRedactionState,
    PreferenceSchemaAdapter,
    PreferenceSchemaError,
    PreferenceSpan,
    SensitiveSpan,
    adapt_preference_pair,
    redact_preference_dataset,
    redact_preference_pair,
)

__all__ = [
    "CONTENT_FIELDS",
    "PREFERENCE_SCHEMA_VERSION",
    "PreferencePair",
    "PreferencePairAdapter",
    "PreferenceRedactionError",
    "PreferenceRedactionReport",
    "PreferenceRedactionResult",
    "PreferenceRedactionState",
    "PreferenceSchemaAdapter",
    "PreferenceSchemaError",
    "PreferenceSpan",
    "SensitiveSpan",
    "adapt_preference_pair",
    "redact_preference_dataset",
    "redact_preference_pair",
]
