package si.medscale.medscalekit.deid

/**
 * Supported text rewrite strategies for Android de-identification.
 */
enum class DeidentifyMethod {
    MASK,
    REMOVE,
    REPLACE,
    HASH,
}
