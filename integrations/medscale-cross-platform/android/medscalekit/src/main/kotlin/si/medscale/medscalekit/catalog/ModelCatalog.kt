package si.medscale.medscalekit.catalog

import android.content.Context
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import java.io.BufferedReader
import java.io.InputStream
import java.io.InputStreamReader
import java.util.concurrent.ConcurrentHashMap

private data class CatalogIdentityParts(
    val medscaleCatalogId: String,
    val displayName: String,
    val sourcePublisher: String,
)

private val VARIANT_SUFFIXES = listOf(
    Triple("-onnx-android", "-onnx-mobile", " (ONNX Mobile)"),
    Triple("-onnx-webgpu", "-onnx-webgpu", " (ONNX WebGPU)"),
    Triple("-mlx-8bit", "-mlx-8bit", " (8-bit MLX)"),
    Triple("-mlx-q8", "-mlx-q8", " (Q8 MLX)"),
    Triple("-mlx-4bit", "-mlx-4bit", " (4-bit MLX)"),
    Triple("-mlx-q4", "-mlx-q4", " (Q4 MLX)"),
    Triple("-mlx", "-mlx", " (MLX)"),
)

private val GENERAL_AND_VISION_OVERRIDES = mapOf(
    "laneformer-2b-it-q4-mlx" to ("medscale/clinical-laneformer-2b-it-q4-mlx" to "MedScale Laneformer Instruct \u2014 2B (Q4 MLX)"),
    "maple-preview-4bit-mlx" to ("medscale/clinical-maple-preview-4bit-mlx" to "MedScale Maple Preview (4-bit MLX)"),
    "maple-preview-4bit-onnx-android" to ("medscale/clinical-maple-preview-4bit-onnx-mobile" to "MedScale Maple Preview (4-bit ONNX Mobile)"),
    "maple-preview-4bit-onnx-webgpu" to ("medscale/clinical-maple-preview-4bit-onnx-webgpu" to "MedScale Maple Preview (4-bit ONNX WebGPU)"),
    "maple-preview-8bit-mlx" to ("medscale/clinical-maple-preview-8bit-mlx" to "MedScale Maple Preview (8-bit MLX)"),
    "Ministral-3B-Medical-v1" to ("medscale/clinical-ministral-3b-medical-v1" to "MedScale Medical Ministral \u2014 3B"),
    "Ministral-3B-PII-Preview" to ("medscale/pii-ministral-3b-preview" to "MedScale PII Ministral Preview \u2014 3B"),
    "Qwen2.5-VL-3B-Medical-v1" to ("medscale/clinical-qwen2.5-vl-3b-medical-v1" to "MedScale Medical Qwen2.5-VL \u2014 3B"),
    "Qwen3.5-2B-Medical-v1" to ("medscale/clinical-qwen3.5-2b-medical-v1" to "MedScale Medical Qwen3.5 \u2014 2B"),
    "Ministral-3B-MedVL" to ("medscale/vision-ministral-3b-medvl" to "MedScale Vision Ministral MedVL \u2014 3B"),
    "Qwen2.5-3B-MedVL" to ("medscale/vision-qwen2.5-3b-medvl" to "MedScale Vision Qwen2.5 MedVL \u2014 3B"),
    "Qwen3.5-2B-MedVL" to ("medscale/vision-qwen3.5-2b-medvl" to "MedScale Vision Qwen3.5 MedVL \u2014 2B"),
)

private val DOMAIN_LABELS = mapOf(
    "Anatomy" to ("Anatomy" to "anatomy"),
    "BloodCancer" to ("Blood Cancer" to "blood-cancer"),
    "Chemical" to ("Chemical" to "chemical"),
    "DNA" to ("DNA" to "dna"),
    "Disease" to ("Disease" to "disease"),
    "Genome" to ("Genome" to "genome"),
    "Genomic" to ("Genomic" to "genomic"),
    "Oncology" to ("Oncology" to "oncology"),
    "Organism" to ("Organism" to "organism"),
    "Pathology" to ("Pathology" to "pathology"),
    "Pharma" to ("Pharma" to "pharma"),
    "Protein" to ("Protein" to "protein"),
    "Species" to ("Species" to "species"),
)

private val TOKEN_LABELS = mapOf(
    "BiomedBERTFull" to "BiomedBERT Full",
    "ClinicDischarge" to "Clinic Discharge",
    "LiteClinicalU" to "LiteClinical-U",
    "mClinicalE5" to "Multilingual ClinicalE5",
    "mLiteClinical" to "Multilingual LiteClinical",
    "mSuperClinical" to "Multilingual SuperClinical",
)

private fun sanitizeSlugSegment(raw: String): String =
    raw.lowercase()
        .replace(Regex("[^a-z0-9.-]+"), "-")
        .trim('-')
        .replace(Regex("--+"), "-")

private fun humanizeToken(token: String): String = TOKEN_LABELS[token] ?: token

private fun capitalizeAscii(word: String): String =
    if (word.isEmpty()) "" else word[0].uppercaseChar() + word.substring(1)

private fun splitVariantSuffix(slug: String): Triple<String, String, String> {
    for ((rawSuffix, slugSuffix, dispSuffix) in VARIANT_SUFFIXES) {
        if (slug.endsWith(rawSuffix)) {
            return Triple(slug.removeSuffix(rawSuffix), slugSuffix, dispSuffix)
        }
    }
    return Triple(slug, "", "")
}

private fun deriveCatalogIdentity(sourceRepoId: String): CatalogIdentityParts {
    val slashIdx = sourceRepoId.indexOf('/')
    val sourcePublisher = if (slashIdx >= 0) sourceRepoId.substring(0, slashIdx) else "unknown"
    val slug = if (slashIdx >= 0) sourceRepoId.substring(slashIdx + 1) else sourceRepoId

    GENERAL_AND_VISION_OVERRIDES[slug]?.let { (cid, dname) ->
        return CatalogIdentityParts(cid, dname, sourcePublisher)
    }

    val (withoutFormat, fmtSlug, fmtDisp) = splitVariantSuffix(slug)
    var work = withoutFormat.removeSuffix("-v1")

    if (sourcePublisher.isNotEmpty() && work.startsWith("$sourcePublisher-", ignoreCase = true)) {
        work = work.substring(sourcePublisher.length + 1)
    }

    if (work.startsWith("privacy-filter")) {
        val rest = work.removePrefix("privacy-filter").trimStart('-')
        val parts = if (rest.isEmpty()) emptyList() else rest.split('-').filter { it.isNotEmpty() }
        val labels = parts.map { p ->
            when (p) {
                "multilingual" -> "Multilingual"
                "nemotron" -> "Nemotron"
                "v2" -> "v2"
                else -> capitalizeAscii(p)
            }
        }
        val suffixPart = if (parts.isEmpty()) "" else "-" + parts.joinToString("-")
        val labelPart = if (labels.isEmpty()) "" else " " + labels.joinToString(" ")
        return CatalogIdentityParts(
            medscaleCatalogId = "medscale/privacy-filter$suffixPart$fmtSlug",
            displayName = "MedScale Privacy Filter$labelPart$fmtDisp",
            sourcePublisher = sourcePublisher,
        )
    }

    if (work.startsWith("ZeroShot-NER-")) {
        val parts = work.removePrefix("ZeroShot-NER-").split('-')
        if (parts.size >= 3) {
            val domRaw = parts.first()
            val paramsRaw = parts.last()
            val mid = parts.subList(1, parts.size - 1)
            val scaleRaw = mid.joinToString(" ")
            val scaleSlug = mid.joinToString("-") { it.lowercase() }
            val (domDisp, domSlug) = DOMAIN_LABELS[domRaw] ?: (domRaw to sanitizeSlugSegment(domRaw))
            val scaleDisp = if (scaleRaw == "Multi") "Multilingual" else scaleRaw
            return CatalogIdentityParts(
                medscaleCatalogId = "medscale/$domSlug-$scaleSlug-${paramsRaw.lowercase()}$fmtSlug",
                displayName = "MedScale $domDisp $scaleDisp \u2014 $paramsRaw$fmtDisp",
                sourcePublisher = sourcePublisher,
            )
        }
    }

    if (work.startsWith("ClinicalNER-")) {
        val parts = work.removePrefix("ClinicalNER-").split('-').filter { it.isNotEmpty() }
        if (parts.size >= 2) {
            val paramsRaw = parts.last()
            val mid = parts.subList(0, parts.size - 1).joinToString(" ") { humanizeToken(it) }
            val lowerJoined = parts.joinToString("-") { it.lowercase() }
            return CatalogIdentityParts(
                medscaleCatalogId = "medscale/clinical-ner-$lowerJoined$fmtSlug",
                displayName = "MedScale Clinical NER $mid \u2014 $paramsRaw$fmtDisp",
                sourcePublisher = sourcePublisher,
            )
        }
    }

    if (work.startsWith("NER-")) {
        val parts = work.removePrefix("NER-").split('-').filter { it.isNotEmpty() }
        if (parts.size >= 3) {
            val domRaw = parts.first()
            val paramsRaw = parts.last()
            val backboneTokens = parts.subList(1, parts.size - 1)
            val domKey = domRaw.removeSuffix("Detect")
            val (domDisp, domSlug) = DOMAIN_LABELS[domKey] ?: (domKey to sanitizeSlugSegment(domKey))
            val backboneSlug = backboneTokens.joinToString("-") { it.lowercase() }
            val backboneDisp = backboneTokens.joinToString(" ") { humanizeToken(it) }
            return CatalogIdentityParts(
                medscaleCatalogId = "medscale/ner-$domSlug-$backboneSlug-${paramsRaw.lowercase()}$fmtSlug",
                displayName = "MedScale $domDisp $backboneDisp \u2014 $paramsRaw$fmtDisp",
                sourcePublisher = sourcePublisher,
            )
        }
    }

    if (work.startsWith("PII-")) {
        val parts = work.removePrefix("PII-").split('-').filter { it.isNotEmpty() }
        if (parts.size >= 2) {
            val paramsRaw = parts.last()
            val mid = parts.subList(0, parts.size - 1).joinToString(" ") { humanizeToken(it) }
            val lowerJoined = parts.joinToString("-") { it.lowercase() }
            return CatalogIdentityParts(
                medscaleCatalogId = "medscale/pii-$lowerJoined$fmtSlug",
                displayName = "MedScale PII $mid \u2014 $paramsRaw$fmtDisp",
                sourcePublisher = sourcePublisher,
            )
        }
    }

    val cleanedSlug = sanitizeSlugSegment(work)
    val cleanedOwner = sanitizeSlugSegment(sourcePublisher)
    val fullSlug =
        if (cleanedOwner.isNotEmpty() && cleanedOwner != "unknown") {
            if (cleanedSlug.isEmpty()) cleanedOwner else "$cleanedOwner-$cleanedSlug"
        } else {
            cleanedSlug
        }
    val words = fullSlug.split('-').filter { it.isNotEmpty() }.map(::capitalizeAscii)
    val aliasTail = fullSlug.ifEmpty { "model" }
    val titleTail = if (words.isEmpty()) "Catalog Model" else words.joinToString(" ")
    return CatalogIdentityParts(
        medscaleCatalogId = "medscale/$aliasTail$fmtSlug",
        displayName = "MedScale $titleTail$fmtDisp",
        sourcePublisher = sourcePublisher,
    )
}

private data class CatalogQualificationParts(
    val qualificationTier: String,
    val executionStatus: String,
    val runtimeCompatibility: String,
)

private val PERMISSIVE_LICENSES = setOf(
    "apache-2.0",
    "mit",
    "bsd-2-clause",
    "bsd-3-clause",
    "isc",
    "cc0-1.0",
    "cc-by-3.0",
    "cc-by-4.0",
    "unlicense",
    "mpl-2.0",
)

private val BENCHMARKED_ENTITY_F1_REPOS = setOf(
    "OpenMed/OpenMed-NER-AnatomyDetect-BioClinical-108M",
    "OpenMed/OpenMed-NER-AnatomyDetect-BioMed-109M",
    "OpenMed/OpenMed-NER-AnatomyDetect-BioMed-335M",
    "OpenMed/OpenMed-NER-AnatomyDetect-TinyMed-135M",
    "OpenMed/OpenMed-NER-DiseaseDetect-BioClinical-108M",
    "OpenMed/OpenMed-NER-DiseaseDetect-BioMed-335M",
    "OpenMed/OpenMed-NER-DiseaseDetect-BioPatient-108M",
    "OpenMed/OpenMed-NER-PharmaDetect-BioClinical-108M",
    "OpenMed/OpenMed-NER-PharmaDetect-BioMed-109M",
    "OpenMed/OpenMed-NER-PharmaDetect-BioMed-335M",
    "OpenMed/OpenMed-NER-PharmaDetect-TinyMed-135M",
    "OpenMed/OpenMed-PII-BioClinicalBERT-Base-110M-v1",
    "OpenMed/OpenMed-PII-BioClinicalModern-Base-149M-v1",
    "OpenMed/OpenMed-PII-ClinicalE5-Small-33M-v1",
    "OpenMed/OpenMed-PII-ClinicalLongformer-Base-149M-v1",
    "OpenMed/OpenMed-PII-FastClinical-Small-82M-v1",
    "OpenMed/OpenMed-PII-LiteClinical-Small-66M-v1",
    "OpenMed/OpenMed-PII-SuperClinical-Base-184M-v1",
    "OpenMed/OpenMed-PII-SuperClinical-Small-44M-v1",
    "OpenMed/OpenMed-PII-SuperMedical-Base-125M-v1",
    "OpenMed/OpenMed-PII-mLiteClinical-Base-135M-v1",
)

private val parsedTasksByRepo = ConcurrentHashMap<String, String>()

private fun inferDefaultTaskForRepo(repoId: String): String {
    val lower = repoId.lowercase()
    return when {
        "zeroshot" in lower -> "zero-shot-ner"
        "privacy-filter" in lower -> "text-classification"
        else -> "token-classification"
    }
}

private fun qualifyAndroidCatalogEntry(
    repoId: String,
    formats: List<String>,
    license: String?,
    task: String,
): CatalogQualificationParts {
    val rightsPermissive = license?.trim()?.lowercase()?.let { it in PERMISSIVE_LICENSES } == true
    val normFormats = formats.map { it.trim().lowercase() }
    val normTask = task.trim().lowercase()
    val hasOnnx = normFormats.any { "onnx" in it }
    val hasSafetensors = normFormats.any { "safetensors" in it }
    val hasDownloadable = normFormats.any {
        "onnx" in it || "safetensors" in it || it == "pytorch" || it == "gguf"
    }
    val supportedTask = normTask == "token-classification" ||
        normTask == "text-classification" ||
        normTask == "sequence-classification" ||
        normTask == "zero-shot-ner"

    val (runtimeCompatibility, runtimeCompatible) = when {
        !rightsPermissive -> "rights_pending" to false
        hasOnnx && supportedTask -> "expected_runnable" to true
        hasSafetensors && supportedTask -> "expected_runnable_safetensors" to true
        else -> "metadata_only" to false
    }
    val downloadableOptIn = rightsPermissive && (runtimeCompatible || hasDownloadable)
    val entityBench = repoId in BENCHMARKED_ENTITY_F1_REPOS
    val highestTier = when {
        entityBench -> "entity_f1_benchmarked"
        runtimeCompatible -> "runtime_compatible"
        downloadableOptIn -> "downloadable_opt_in"
        else -> "cataloged"
    }
    val executionStatus = if (rightsPermissive) "DISCOVERABLE" else "RIGHTS_PENDING"
    return CatalogQualificationParts(
        qualificationTier = highestTier,
        executionStatus = executionStatus,
        runtimeCompatibility = runtimeCompatibility,
    )
}

/**
 * Manifest-backed catalog entry for Android-runnable MedScale models.
 */
data class ModelCatalogEntry(
    val repoId: String,
    val formats: List<String>,
    val tier: String?,
    val paramCount: Long?,
    val languages: List<String>,
    val license: String?,
    val reproducibilityHash: String,
) {
    private val identity: CatalogIdentityParts
        get() = deriveCatalogIdentity(repoId)

    val task: String
        get() = parsedTasksByRepo[repoId] ?: inferDefaultTaskForRepo(repoId)

    private val qualification: CatalogQualificationParts
        get() = qualifyAndroidCatalogEntry(repoId, formats, license, task)

    val medscaleCatalogId: String
        get() = identity.medscaleCatalogId

    val displayName: String
        get() = identity.displayName

    val sourcePublisher: String
        get() = identity.sourcePublisher

    val sourceRepoId: String
        get() = repoId

    val executionStatus: String
        get() = qualification.executionStatus

    val runtimeCompatibility: String
        get() = qualification.runtimeCompatibility

    val qualificationTier: String
        get() = qualification.qualificationTier

    val provenance: String
        get() = "MedScale ecosystem catalog alias for discovery and resolution; upstream model weights and repository are published by $sourcePublisher ($repoId) under license ${license ?: "unknown"}. MedScale does not claim original authorship of upstream third-party weights."
}

/**
 * Read-only on-device model catalog bundled with MedScaleKit.
 */
class ModelCatalog private constructor(
    entries: List<ModelCatalogEntry>,
) {
    val entries: List<ModelCatalogEntry> = entries.toList()

    fun filter(
        format: String? = null,
        tier: String? = null,
        maxParamCount: Long? = null,
        language: String? = null,
        license: String? = null,
    ): List<ModelCatalogEntry> = entries.filter { entry ->
        matchesFormat(entry, format) &&
            matchesToken(entry.tier, tier) &&
            matchesMaxParamCount(entry.paramCount, maxParamCount) &&
            matchesLanguage(entry, language) &&
            matchesToken(entry.license, license)
    }

    fun byRepoId(repoId: String): ModelCatalogEntry? =
        entries.firstOrNull { it.repoId == repoId }

    fun byIdentifier(idOrAlias: String): ModelCatalogEntry? {
        val trimmed = idOrAlias.trim()
        return entries.firstOrNull {
            it.repoId == trimmed || it.medscaleCatalogId.equals(trimmed, ignoreCase = true)
        }
    }

    companion object {
        const val ASSET_NAME = "medscale_model_catalog.jsonl"

        private val json = Json {
            ignoreUnknownKeys = true
        }

        fun load(context: Context, assetName: String = ASSET_NAME): ModelCatalog =
            context.assets.open(assetName).use { parse(it) }

        fun parse(inputStream: InputStream): ModelCatalog =
            BufferedReader(InputStreamReader(inputStream, Charsets.UTF_8)).use { reader ->
                fromLines(reader.lineSequence())
            }

        fun fromJsonLines(jsonLines: String): ModelCatalog =
            fromLines(jsonLines.lineSequence())

        private fun fromLines(lines: Sequence<String>): ModelCatalog {
            val entries = lines
                .mapIndexedNotNull { index, line ->
                    val trimmed = line.trim()
                    if (trimmed.isEmpty()) {
                        null
                    } else {
                        parseEntry(trimmed, index + 1)
                    }
                }
                .toList()
            return ModelCatalog(entries)
        }

        private fun parseEntry(line: String, lineNumber: Int): ModelCatalogEntry {
            val jsonObject = json.parseToJsonElement(line).jsonObject
            val repoId = jsonObject.stringValue("repo_id")
                ?: throw IllegalArgumentException("Catalog entry missing repo_id on line $lineNumber")
            jsonObject.stringValue("task")?.trim()?.takeIf { it.isNotEmpty() }?.let {
                parsedTasksByRepo[repoId] = it
            }
            return ModelCatalogEntry(
                repoId = repoId,
                formats = jsonObject.stringList("formats"),
                tier = jsonObject.stringValue("tier"),
                paramCount = jsonObject.longValue("param_count"),
                languages = jsonObject.stringList("languages"),
                license = jsonObject.stringValue("license"),
                reproducibilityHash = jsonObject.stringValue("reproducibility_hash")
                    ?: throw IllegalArgumentException(
                        "Catalog entry missing reproducibility_hash on line $lineNumber",
                    ),
            )
        }

        private fun JsonObject.stringValue(key: String): String? =
            this[key]?.jsonPrimitive?.contentOrNull

        private fun JsonObject.longValue(key: String): Long? =
            this[key]?.jsonPrimitive?.contentOrNull?.toLongOrNull()

        private fun JsonObject.stringList(key: String): List<String> =
            this[key]
                ?.jsonArray
                ?.mapNotNull { it.jsonPrimitive.contentOrNull }
                ?: emptyList()
    }
}

private fun matchesFormat(entry: ModelCatalogEntry, format: String?): Boolean =
    format == null || entry.formats.any { it.equals(format, ignoreCase = true) }

private fun matchesToken(actual: String?, expected: String?): Boolean =
    expected == null || actual?.equals(expected, ignoreCase = true) == true

private fun matchesMaxParamCount(actual: Long?, maxParamCount: Long?): Boolean =
    maxParamCount == null || (actual != null && actual <= maxParamCount)

private fun matchesLanguage(entry: ModelCatalogEntry, language: String?): Boolean =
    language == null || entry.languages.any { it.equals(language, ignoreCase = true) }
