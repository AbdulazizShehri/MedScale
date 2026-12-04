import Foundation

/// Package release version aligned across MedScale v0.1.0 surfaces.
public let medScaleKitVersion = "0.1.0"

/// Mandatory non-diagnostic, synthetic/authorized clinical safety boundary notice.
public let clinicalSafetyDisclaimer =
    "Assistive on-device NLP and decision support for clinician or research review only. Not cleared or approved for autonomous diagnosis, treatment decisions, or production clinical deployment; use synthetic or authorized non-identifiable inputs."

/// User-facing MedScale catalog identity paired with immutable upstream provenance.
public struct MedScaleCatalogIdentity: Equatable, Sendable {
    public let medscaleCatalogID: String
    public let displayName: String
    public let sourceRepoID: String
    public let sourcePublisher: String
}

/// 5-tier qualification posture matching MedScale Core (ecosystem_v4).
public struct MedScaleCatalogQualification: Equatable, Sendable {
    public let highestTier: String
    public let cataloged: Bool
    public let rightsPermissive: Bool
    public let downloadableOptIn: Bool
    public let runtimeCompatible: Bool
    public let inferenceTested: Bool
    public let entityF1Benchmarked: Bool
    public let clinicallyEvaluated: Bool
    public let executionStatus: String
    public let runtimeCompatibility: String
}

public enum MedScaleCatalogHelper {
    private static let variantSuffixes: [(String, String, String)] = [
        ("-onnx-android", "-onnx-mobile", " (ONNX Mobile)"),
        ("-onnx-webgpu", "-onnx-webgpu", " (ONNX WebGPU)"),
        ("-mlx-8bit", "-mlx-8bit", " (8-bit MLX)"),
        ("-mlx-q8", "-mlx-q8", " (Q8 MLX)"),
        ("-mlx-4bit", "-mlx-4bit", " (4-bit MLX)"),
        ("-mlx-q4", "-mlx-q4", " (Q4 MLX)"),
        ("-mlx", "-mlx", " (MLX)"),
    ]

    private static let generalAndVisionOverrides: [String: (String, String)] = [
        "laneformer-2b-it-q4-mlx": ("medscale/clinical-laneformer-2b-it-q4-mlx", "MedScale Laneformer Instruct — 2B (Q4 MLX)"),
        "maple-preview-4bit-mlx": ("medscale/clinical-maple-preview-4bit-mlx", "MedScale Maple Preview (4-bit MLX)"),
        "maple-preview-4bit-onnx-android": ("medscale/clinical-maple-preview-4bit-onnx-mobile", "MedScale Maple Preview (4-bit ONNX Mobile)"),
        "maple-preview-4bit-onnx-webgpu": ("medscale/clinical-maple-preview-4bit-onnx-webgpu", "MedScale Maple Preview (4-bit ONNX WebGPU)"),
        "maple-preview-8bit-mlx": ("medscale/clinical-maple-preview-8bit-mlx", "MedScale Maple Preview (8-bit MLX)"),
        "Ministral-3B-Medical-v1": ("medscale/clinical-ministral-3b-medical-v1", "MedScale Medical Ministral — 3B"),
        "Ministral-3B-PII-Preview": ("medscale/pii-ministral-3b-preview", "MedScale PII Ministral Preview — 3B"),
        "Qwen2.5-VL-3B-Medical-v1": ("medscale/clinical-qwen2.5-vl-3b-medical-v1", "MedScale Medical Qwen2.5-VL — 3B"),
        "Qwen3.5-2B-Medical-v1": ("medscale/clinical-qwen3.5-2b-medical-v1", "MedScale Medical Qwen3.5 — 2B"),
        "Ministral-3B-MedVL": ("medscale/vision-ministral-3b-medvl", "MedScale Vision Ministral MedVL — 3B"),
        "Qwen2.5-3B-MedVL": ("medscale/vision-qwen2.5-3b-medvl", "MedScale Vision Qwen2.5 MedVL — 3B"),
        "Qwen3.5-2B-MedVL": ("medscale/vision-qwen3.5-2b-medvl", "MedScale Vision Qwen3.5 MedVL — 2B"),
    ]

    private static let domainLabels: [String: (String, String)] = [
        "Anatomy": ("Anatomy", "anatomy"),
        "BloodCancer": ("Blood Cancer", "blood-cancer"),
        "Chemical": ("Chemical", "chemical"),
        "DNA": ("DNA", "dna"),
        "Disease": ("Disease", "disease"),
        "Genome": ("Genome", "genome"),
        "Genomic": ("Genomic", "genomic"),
        "Oncology": ("Oncology", "oncology"),
        "Organism": ("Organism", "organism"),
        "Pathology": ("Pathology", "pathology"),
        "Pharma": ("Pharma", "pharma"),
        "Protein": ("Protein", "protein"),
        "Species": ("Species", "species"),
    ]

    private static let tokenLabels: [String: String] = [
        "BiomedBERTFull": "BiomedBERT Full",
        "ClinicDischarge": "Clinic Discharge",
        "LiteClinicalU": "LiteClinical-U",
        "mClinicalE5": "Multilingual ClinicalE5",
        "mLiteClinical": "Multilingual LiteClinical",
        "mSuperClinical": "Multilingual SuperClinical",
    ]

    private static let permissiveLicenses: Set<String> = [
        "apache-2.0", "mit", "bsd-2-clause", "bsd-3-clause", "isc",
        "cc0-1.0", "cc-by-3.0", "cc-by-4.0", "unlicense", "mpl-2.0",
    ]

    private static let benchmarkedEntityF1Repos: Set<String> = [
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
    ]

    private static func sanitizeSlugSegment(_ raw: String) -> String {
        var out = ""
        var prevDash = true
        for scalar in raw.lowercased().unicodeScalars {
            let kept = (scalar.value >= 97 && scalar.value <= 122)
                || (scalar.value >= 48 && scalar.value <= 57)
                || scalar.value == 46
            if kept {
                out.unicodeScalars.append(scalar)
                prevDash = false
            } else if !prevDash {
                out.append("-")
                prevDash = true
            }
        }
        return out.trimmingCharacters(in: CharacterSet(charactersIn: "-"))
    }

    private static func humanizeToken(_ token: String) -> String {
        tokenLabels[token] ?? token
    }

    private static func capitalizeASCII(_ word: String) -> String {
        guard let first = word.first else { return word }
        return String(first).uppercased() + word.dropFirst()
    }

    private static func splitVariantSuffix(_ slug: String) -> (String, String, String) {
        for (raw, slugSuffix, dispSuffix) in variantSuffixes where slug.hasSuffix(raw) {
            return (String(slug.dropLast(raw.count)), slugSuffix, dispSuffix)
        }
        return (slug, "", "")
    }

    public static func deriveIdentity(_ sourceRepoID: String) -> MedScaleCatalogIdentity {
        let parts = sourceRepoID.split(separator: "/", maxSplits: 1).map(String.init)
        let publisher = parts.count == 2 ? parts[0] : "unknown"
        let slug = parts.count == 2 ? parts[1] : sourceRepoID

        if let ov = generalAndVisionOverrides[slug] {
            return MedScaleCatalogIdentity(
                medscaleCatalogID: ov.0,
                displayName: ov.1,
                sourceRepoID: sourceRepoID,
                sourcePublisher: publisher
            )
        }

        let (withoutFormat, fmtSlug, fmtDisp) = splitVariantSuffix(slug)
        var work = withoutFormat.hasSuffix("-v1") ? String(withoutFormat.dropLast(3)) : withoutFormat
        if !publisher.isEmpty && work.lowercased().hasPrefix(publisher.lowercased() + "-") {
            work = String(work.dropFirst(publisher.count + 1))
        }

        if work.hasPrefix("privacy-filter") {
            let restRaw = work.dropFirst("privacy-filter".count)
            let rest = restRaw.drop(while: { $0 == "-" })
            let parts = rest.split(separator: "-").map(String.init).filter { !$0.isEmpty }
            let labels = parts.map { token -> String in
                switch token {
                case "multilingual": return "Multilingual"
                case "nemotron": return "Nemotron"
                case "v2": return "v2"
                default: return capitalizeASCII(token)
                }
            }
            let suffixPart = parts.isEmpty ? "" : "-" + parts.joined(separator: "-")
            let labelPart = labels.isEmpty ? "" : " " + labels.joined(separator: " ")
            return MedScaleCatalogIdentity(
                medscaleCatalogID: "medscale/privacy-filter\(suffixPart)\(fmtSlug)",
                displayName: "MedScale Privacy Filter\(labelPart)\(fmtDisp)",
                sourceRepoID: sourceRepoID,
                sourcePublisher: publisher
            )
        }

        if work.hasPrefix("ZeroShot-NER-") {
            let zsParts = work.dropFirst("ZeroShot-NER-".count).split(separator: "-").map(String.init)
            if zsParts.count >= 3, let domRaw = zsParts.first, let paramsRaw = zsParts.last {
                let mid = Array(zsParts.dropFirst().dropLast())
                let scaleRaw = mid.joined(separator: " ")
                let scaleSlug = mid.map { $0.lowercased() }.joined(separator: "-")
                let (domDisp, domSlug) = domainLabels[domRaw] ?? (domRaw, sanitizeSlugSegment(domRaw))
                let scaleDisp = scaleRaw == "Multi" ? "Multilingual" : scaleRaw
                return MedScaleCatalogIdentity(
                    medscaleCatalogID: "medscale/\(domSlug)-\(scaleSlug)-\(paramsRaw.lowercased())\(fmtSlug)",
                    displayName: "MedScale \(domDisp) \(scaleDisp) — \(paramsRaw)\(fmtDisp)",
                    sourceRepoID: sourceRepoID,
                    sourcePublisher: publisher
                )
            }
        }

        if work.hasPrefix("ClinicalNER-") {
            let clinParts = work.dropFirst("ClinicalNER-".count).split(separator: "-").map(String.init).filter { !$0.isEmpty }
            if clinParts.count >= 2, let paramsRaw = clinParts.last {
                let mid = clinParts.dropLast().map(humanizeToken).joined(separator: " ")
                let lowerJoined = clinParts.map { $0.lowercased() }.joined(separator: "-")
                return MedScaleCatalogIdentity(
                    medscaleCatalogID: "medscale/clinical-ner-\(lowerJoined)\(fmtSlug)",
                    displayName: "MedScale Clinical NER \(mid) — \(paramsRaw)\(fmtDisp)",
                    sourceRepoID: sourceRepoID,
                    sourcePublisher: publisher
                )
            }
        }

        if work.hasPrefix("NER-") {
            let nerParts = work.dropFirst(4).split(separator: "-").map(String.init)
            if nerParts.count >= 3, let domRaw = nerParts.first, let paramsRaw = nerParts.last {
                let backboneTokens = Array(nerParts.dropFirst().dropLast())
                let domKey = domRaw.hasSuffix("Detect") ? String(domRaw.dropLast(6)) : domRaw
                let (domDisp, domSlug) = domainLabels[domKey] ?? (domKey, sanitizeSlugSegment(domKey))
                let backboneSlug = backboneTokens.map { $0.lowercased() }.joined(separator: "-")
                let backboneDisp = backboneTokens.map(humanizeToken).joined(separator: " ")
                return MedScaleCatalogIdentity(
                    medscaleCatalogID: "medscale/ner-\(domSlug)-\(backboneSlug)-\(paramsRaw.lowercased())\(fmtSlug)",
                    displayName: "MedScale \(domDisp) \(backboneDisp) — \(paramsRaw)\(fmtDisp)",
                    sourceRepoID: sourceRepoID,
                    sourcePublisher: publisher
                )
            }
        }

        if work.hasPrefix("PII-") {
            let piiParts = work.dropFirst(4).split(separator: "-").map(String.init)
            if piiParts.count >= 2, let paramsRaw = piiParts.last {
                let mid = piiParts.dropLast().map(humanizeToken).joined(separator: " ")
                let lowerJoined = piiParts.map { $0.lowercased() }.joined(separator: "-")
                return MedScaleCatalogIdentity(
                    medscaleCatalogID: "medscale/pii-\(lowerJoined)\(fmtSlug)",
                    displayName: "MedScale PII \(mid) — \(paramsRaw)\(fmtDisp)",
                    sourceRepoID: sourceRepoID,
                    sourcePublisher: publisher
                )
            }
        }

        let cleanedSlug = sanitizeSlugSegment(work)
        let cleanedOwner = sanitizeSlugSegment(publisher)
        let fullSlug: String = (!cleanedOwner.isEmpty && cleanedOwner != "unknown")
            ? (cleanedSlug.isEmpty ? cleanedOwner : "\(cleanedOwner)-\(cleanedSlug)")
            : cleanedSlug
        let words = fullSlug.split(separator: "-").map(String.init).map(capitalizeASCII)
        let aliasTail = fullSlug.isEmpty ? "model" : fullSlug
        let titleTail = words.isEmpty ? "Catalog Model" : words.joined(separator: " ")
        return MedScaleCatalogIdentity(
            medscaleCatalogID: "medscale/\(aliasTail)\(fmtSlug)",
            displayName: "MedScale \(titleTail)\(fmtDisp)",
            sourceRepoID: sourceRepoID,
            sourcePublisher: publisher
        )
    }

    public static func formatProvenance(sourceRepoID: String, sourcePublisher: String, license: String) -> String {
        "MedScale ecosystem catalog alias for discovery and resolution; upstream model weights and repository are published by \(sourcePublisher) (\(sourceRepoID)) under license \(license). MedScale does not claim original authorship of upstream third-party weights."
    }

    public static func qualifyCatalogEntry(
        sourceRepoID: String,
        formats: [String] = [],
        license: String? = nil,
        task: String? = nil
    ) -> MedScaleCatalogQualification {
        let normLic = (license ?? "").trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        let rightsPermissive = permissiveLicenses.contains(normLic)
        let normFormats = formats.map { $0.trimmingCharacters(in: .whitespacesAndNewlines).lowercased() }
        let normTask = (task ?? "").trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        let hasONNX = normFormats.contains { $0.contains("onnx") }
        let hasSafetensors = normFormats.contains { $0.contains("safetensors") }
        let hasDownloadable = normFormats.contains {
            $0.contains("onnx") || $0.contains("safetensors") || $0 == "pytorch" || $0 == "gguf"
        }
        let supportedTask = normTask == "token-classification"
            || normTask == "text-classification"
            || normTask == "sequence-classification"

        let runtimeCompatibility: String
        let runtimeCompatible: Bool
        if !rightsPermissive {
            runtimeCompatibility = "rights_pending"
            runtimeCompatible = false
        } else if hasONNX && supportedTask {
            runtimeCompatibility = "expected_runnable"
            runtimeCompatible = true
        } else if hasSafetensors && supportedTask {
            runtimeCompatibility = "expected_runnable_safetensors"
            runtimeCompatible = true
        } else {
            runtimeCompatibility = "metadata_only"
            runtimeCompatible = false
        }

        let downloadableOptIn = rightsPermissive && (runtimeCompatible || hasDownloadable)
        let entityBench = benchmarkedEntityF1Repos.contains(sourceRepoID)
        let highestTier: String
        if entityBench {
            highestTier = "entity_f1_benchmarked"
        } else if runtimeCompatible {
            highestTier = "runtime_compatible"
        } else if downloadableOptIn {
            highestTier = "downloadable_opt_in"
        } else {
            highestTier = "cataloged"
        }

        return MedScaleCatalogQualification(
            highestTier: highestTier,
            cataloged: true,
            rightsPermissive: rightsPermissive,
            downloadableOptIn: downloadableOptIn,
            runtimeCompatible: runtimeCompatible,
            inferenceTested: false,
            entityF1Benchmarked: entityBench,
            clinicallyEvaluated: false,
            executionStatus: rightsPermissive ? "DISCOVERABLE" : "RIGHTS_PENDING",
            runtimeCompatibility: runtimeCompatibility
        )
    }

    public static func describeCatalogModel(
        sourceRepoID: String,
        formats: [String] = [],
        license: String? = nil,
        task: String? = nil
    ) -> (identity: MedScaleCatalogIdentity, qualification: MedScaleCatalogQualification, provenance: String) {
        let identity = deriveIdentity(sourceRepoID)
        let qualification = qualifyCatalogEntry(
            sourceRepoID: sourceRepoID,
            formats: formats,
            license: license,
            task: task
        )
        let prov = formatProvenance(
            sourceRepoID: identity.sourceRepoID,
            sourcePublisher: identity.sourcePublisher,
            license: (license?.isEmpty == false ? license! : "unknown")
        )
        return (identity, qualification, prov)
    }
}
