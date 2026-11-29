# SPDX-License-Identifier: Apache-2.0
# Modified from maziyarpanahi/openmed@5b79cae5 (openmed/multimodal/streaming/__init__.py): renamed package/symbols to medscale_clinical / MedScale.
"""Streaming modality surfaces for local pipelines.

The package groups bounded streaming contracts by modality. Every subpackage is
import-safe: importing it declares types and helper functions without loading a
model, opening a socket, or reading audio.
"""

from __future__ import annotations

from . import speech, transcript

__all__ = ["speech", "transcript"]
