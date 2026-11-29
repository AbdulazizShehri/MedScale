# SPDX-License-Identifier: Apache-2.0
# Modified from maziyarpanahi/openmed@5b79cae5 (openmed/interop/notebook/__init__.py): renamed package/symbols to medscale_clinical / MedScale.
"""Notebook helpers for MedScale interoperability."""

from .widget import ClinicalExtractionWidget, render_span_html

__all__ = ["ClinicalExtractionWidget", "render_span_html"]
