# SPDX-License-Identifier: Apache-2.0
"""MedScale lazy compatibility subpackage."""

from __future__ import annotations

import importlib as _importlib
from typing import Any as _Any

__all__ = ['CjkOffsetMap', 'EdgeCardinality', 'EdgeDecisionTrace', 'GraphExplainReport', 'IncrementalViterbiState', 'IndicSpanRefinement', 'SpanEdge', 'SpanGraph', 'SpanGraphConstraints', 'SpanNode', 'TokenClassificationSpan', 'TokenClassificationStreamEvent', 'TokenLabelInfo', 'VITERBI_BIAS_KEYS', 'assert_cjk_span_boundaries', 'build_label_info', 'coerce_token_classification_spans', 'decode_span_graph', 'edge_f1', 'is_grapheme_boundary', 'is_han_dominant', 'is_indic_text', 'iter_grapheme_cluster_spans', 'iter_grapheme_clusters', 'labels_to_char_spans', 'labels_to_token_spans', 'project_word_spans_to_char_spans', 'reconcile_stream_spans', 'refine_indic_name_span', 'refine_privacy_filter_span', 'remap_normalized_span', 'resolve_viterbi_biases', 'snap_char_span_to_word_boundaries', 'snap_span_to_grapheme_boundaries', 'snap_span_to_graphemes', 'stable_span_id', 'stable_span_key', 'token_spans_to_char_spans', 'trim_span_whitespace', 'viterbi_decode', 'viterbi_decode_incremental', 'zero_viterbi_biases']

_LAZY_EXPORTS: dict[str, tuple[str, str]] = {
    'CjkOffsetMap': ('medscale_clinical.core.decoding.spans', 'CjkOffsetMap'),
    'EdgeCardinality': ('medscale_clinical.core.decoding.graph', 'EdgeCardinality'),
    'EdgeDecisionTrace': ('medscale_clinical.core.decoding.graph', 'EdgeDecisionTrace'),
    'GraphExplainReport': ('medscale_clinical.core.decoding.graph', 'GraphExplainReport'),
    'IncrementalViterbiState': ('medscale_clinical.core.decoding.viterbi', 'IncrementalViterbiState'),
    'IndicSpanRefinement': ('medscale_clinical.core.decoding.spans', 'IndicSpanRefinement'),
    'SpanEdge': ('medscale_clinical.core.decoding.graph', 'SpanEdge'),
    'SpanGraph': ('medscale_clinical.core.decoding.graph', 'SpanGraph'),
    'SpanGraphConstraints': ('medscale_clinical.core.decoding.graph', 'SpanGraphConstraints'),
    'SpanNode': ('medscale_clinical.core.decoding.graph', 'SpanNode'),
    'TokenClassificationSpan': ('medscale_clinical.core.decoding.spans', 'TokenClassificationSpan'),
    'TokenClassificationStreamEvent': ('medscale_clinical.core.decoding.spans', 'TokenClassificationStreamEvent'),
    'TokenLabelInfo': ('medscale_clinical.core.decoding.viterbi', 'TokenLabelInfo'),
    'VITERBI_BIAS_KEYS': ('medscale_clinical.core.decoding.viterbi', 'VITERBI_BIAS_KEYS'),
    'assert_cjk_span_boundaries': ('medscale_clinical.core.decoding.spans', 'assert_cjk_span_boundaries'),
    'build_label_info': ('medscale_clinical.core.decoding.viterbi', 'build_label_info'),
    'coerce_token_classification_spans': ('medscale_clinical.core.decoding.spans', 'coerce_token_classification_spans'),
    'decode_span_graph': ('medscale_clinical.core.decoding.graph', 'decode_span_graph'),
    'edge_f1': ('medscale_clinical.core.decoding.graph', 'edge_f1'),
    'is_grapheme_boundary': ('medscale_clinical.core.decoding.spans', 'is_grapheme_boundary'),
    'is_han_dominant': ('medscale_clinical.core.decoding.spans', 'is_han_dominant'),
    'is_indic_text': ('medscale_clinical.core.decoding.spans', 'is_indic_text'),
    'iter_grapheme_cluster_spans': ('medscale_clinical.core.decoding.spans', 'iter_grapheme_cluster_spans'),
    'iter_grapheme_clusters': ('medscale_clinical.core.decoding.spans', 'iter_grapheme_clusters'),
    'labels_to_char_spans': ('medscale_clinical.core.decoding.viterbi', 'labels_to_char_spans'),
    'labels_to_token_spans': ('medscale_clinical.core.decoding.viterbi', 'labels_to_token_spans'),
    'project_word_spans_to_char_spans': ('medscale_clinical.core.decoding.spans', 'project_word_spans_to_char_spans'),
    'reconcile_stream_spans': ('medscale_clinical.core.decoding.spans', 'reconcile_stream_spans'),
    'refine_indic_name_span': ('medscale_clinical.core.decoding.spans', 'refine_indic_name_span'),
    'refine_privacy_filter_span': ('medscale_clinical.core.decoding.spans', 'refine_privacy_filter_span'),
    'remap_normalized_span': ('medscale_clinical.core.decoding.spans', 'remap_normalized_span'),
    'resolve_viterbi_biases': ('medscale_clinical.core.decoding.viterbi', 'resolve_viterbi_biases'),
    'snap_char_span_to_word_boundaries': ('medscale_clinical.core.decoding.spans', 'snap_char_span_to_word_boundaries'),
    'snap_span_to_grapheme_boundaries': ('medscale_clinical.core.decoding.spans', 'snap_span_to_grapheme_boundaries'),
    'snap_span_to_graphemes': ('medscale_clinical.core.decoding.spans', 'snap_span_to_graphemes'),
    'stable_span_id': ('medscale_clinical.core.decoding.spans', 'stable_span_id'),
    'stable_span_key': ('medscale_clinical.core.decoding.spans', 'stable_span_key'),
    'token_spans_to_char_spans': ('medscale_clinical.core.decoding.viterbi', 'token_spans_to_char_spans'),
    'trim_span_whitespace': ('medscale_clinical.core.decoding.spans', 'trim_span_whitespace'),
    'viterbi_decode': ('medscale_clinical.core.decoding.viterbi', 'viterbi_decode'),
    'viterbi_decode_incremental': ('medscale_clinical.core.decoding.viterbi', 'viterbi_decode_incremental'),
    'zero_viterbi_biases': ('medscale_clinical.core.decoding.viterbi', 'zero_viterbi_biases'),
}

def __getattr__(name: str) -> _Any:
    if name in _LAZY_EXPORTS:
        mod_name, attr = _LAZY_EXPORTS[name]
        mod = _importlib.import_module(mod_name)
        return mod if not attr else getattr(mod, attr)
    try:
        return _importlib.import_module(f"{__name__}.{name}")
    except ImportError as exc:
        raise AttributeError(f"module {__name__!r} has no attribute {name!r}") from exc
