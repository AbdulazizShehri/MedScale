package si.medscale.medscalekit.decode

/**
 * Score aggregation strategy for multi-token entity spans.
 */
enum class AggregationStrategy {
    FIRST,
    AVERAGE,
    MAX,
}
