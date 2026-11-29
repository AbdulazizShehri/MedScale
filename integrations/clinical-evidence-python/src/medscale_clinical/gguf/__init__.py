# SPDX-License-Identifier: Apache-2.0
# Modified from maziyarpanahi/openmed@5b79cae5 (openmed/gguf/__init__.py): renamed package/symbols to medscale_clinical / MedScale.
"""GGUF export helpers for embedding backbones."""

from importlib import import_module

__all__ = [
    "GGUF_FORMAT",
    "MANIFEST_FILENAME",
    "GgufArtifact",
    "GgufConversionResult",
    "GgufExportError",
    "UnsupportedGgufModelError",
    "export_gguf",
]


def __getattr__(name: str):
    """Lazily expose the converter API without preloading its CLI module."""

    if name in __all__:
        module = import_module("medscale_clinical.gguf.convert")
        return getattr(module, name)
    raise AttributeError(f"module {__name__!r} has no attribute {name!r}")
