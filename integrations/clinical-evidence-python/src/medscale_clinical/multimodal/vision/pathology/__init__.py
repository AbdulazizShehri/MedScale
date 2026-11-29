# SPDX-License-Identifier: Apache-2.0
# Modified from maziyarpanahi/openmed@5b79cae5 (openmed/multimodal/vision/pathology/__init__.py): renamed package/symbols to medscale_clinical / MedScale.
"""Bounded whole-slide planning without source-slide decoding or persistence."""

from .slide_tiler import (
    PyramidLevel,
    SlideTile,
    SlideTileError,
    SlideTilePlan,
    TileDecision,
    TilePolicy,
    TissueMask,
    mask_from_rgb,
    plan_slide_tiles,
)

__all__ = [
    "PyramidLevel",
    "SlideTile",
    "SlideTileError",
    "SlideTilePlan",
    "TileDecision",
    "TilePolicy",
    "TissueMask",
    "mask_from_rgb",
    "plan_slide_tiles",
]
