package medscale

import (
	"fmt"
	"strings"
)

// CatalogIdentity pairs a deterministic MedScale catalog alias and display name
// with its immutable upstream source repository provenance.
type CatalogIdentity struct {
	MedScaleCatalogID string `json:"medscale_catalog_id"`
	DisplayName       string `json:"display_name"`
	SourceRepoID      string `json:"source_repo_id"`
	SourcePublisher   string `json:"source_publisher"`
}

type variantSuffix struct {
	rawSuffix  string
	slugSuffix string
	dispSuffix string
}

var catalogVariantSuffixes = []variantSuffix{
	{"-onnx-android", "-onnx-mobile", " (ONNX Mobile)"},
	{"-onnx-webgpu", "-onnx-webgpu", " (ONNX WebGPU)"},
	{"-mlx-8bit", "-mlx-8bit", " (8-bit MLX)"},
	{"-mlx-q8", "-mlx-q8", " (Q8 MLX)"},
	{"-mlx-4bit", "-mlx-4bit", " (4-bit MLX)"},
	{"-mlx-q4", "-mlx-q4", " (Q4 MLX)"},
	{"-mlx", "-mlx", " (MLX)"},
}

var generalAndVisionOverrides = map[string][2]string{
	"laneformer-2b-it-q4-mlx":        {"medscale/clinical-laneformer-2b-it-q4-mlx", "MedScale Laneformer Instruct — 2B (Q4 MLX)"},
	"maple-preview-4bit-mlx":         {"medscale/clinical-maple-preview-4bit-mlx", "MedScale Maple Preview (4-bit MLX)"},
	"maple-preview-4bit-onnx-android": {"medscale/clinical-maple-preview-4bit-onnx-mobile", "MedScale Maple Preview (4-bit ONNX Mobile)"},
	"maple-preview-4bit-onnx-webgpu": {"medscale/clinical-maple-preview-4bit-onnx-webgpu", "MedScale Maple Preview (4-bit ONNX WebGPU)"},
	"maple-preview-8bit-mlx":         {"medscale/clinical-maple-preview-8bit-mlx", "MedScale Maple Preview (8-bit MLX)"},
	"Ministral-3B-Medical-v1":        {"medscale/clinical-ministral-3b-medical-v1", "MedScale Medical Ministral — 3B"},
	"Ministral-3B-PII-Preview":       {"medscale/pii-ministral-3b-preview", "MedScale PII Ministral Preview — 3B"},
	"Qwen2.5-VL-3B-Medical-v1":       {"medscale/clinical-qwen2.5-vl-3b-medical-v1", "MedScale Medical Qwen2.5-VL — 3B"},
	"Qwen3.5-2B-Medical-v1":          {"medscale/clinical-qwen3.5-2b-medical-v1", "MedScale Medical Qwen3.5 — 2B"},
	"Ministral-3B-MedVL":             {"medscale/vision-ministral-3b-medvl", "MedScale Vision Ministral MedVL — 3B"},
	"Qwen2.5-3B-MedVL":               {"medscale/vision-qwen2.5-3b-medvl", "MedScale Vision Qwen2.5 MedVL — 3B"},
	"Qwen3.5-2B-MedVL":               {"medscale/vision-qwen3.5-2b-medvl", "MedScale Vision Qwen3.5 MedVL — 2B"},
}

var domainLabels = map[string][2]string{
	"Anatomy":     {"Anatomy", "anatomy"},
	"BloodCancer": {"Blood Cancer", "blood-cancer"},
	"Chemical":    {"Chemical", "chemical"},
	"DNA":         {"DNA", "dna"},
	"Disease":     {"Disease", "disease"},
	"Genome":      {"Genome", "genome"},
	"Genomic":     {"Genomic", "genomic"},
	"Oncology":    {"Oncology", "oncology"},
	"Organism":    {"Organism", "organism"},
	"Pathology":   {"Pathology", "pathology"},
	"Pharma":      {"Pharma", "pharma"},
	"Protein":     {"Protein", "protein"},
	"Species":     {"Species", "species"},
}

var tokenLabels = map[string]string{
	"BiomedBERTFull":  "BiomedBERT Full",
	"ClinicDischarge": "Clinic Discharge",
	"LiteClinicalU":   "LiteClinical-U",
	"mClinicalE5":     "Multilingual ClinicalE5",
	"mLiteClinical":   "Multilingual LiteClinical",
	"mSuperClinical":  "Multilingual SuperClinical",
}

func sanitizeSlugSegment(raw string) string {
	var b strings.Builder
	prevDash := true
	for _, r := range strings.ToLower(raw) {
		isKept := (r >= 'a' && r <= 'z') || (r >= '0' && r <= '9') || r == '.'
		if isKept {
			b.WriteRune(r)
			prevDash = false
		} else if !prevDash {
			b.WriteByte('-')
			prevDash = true
		}
	}
	return strings.TrimRight(b.String(), "-")
}

func humanizeCatalogToken(tok string) string {
	if mapped, ok := tokenLabels[tok]; ok {
		return mapped
	}
	return tok
}

func capitalizeASCII(w string) string {
	if w == "" {
		return ""
	}
	return strings.ToUpper(w[:1]) + w[1:]
}

func nonEmptySplitDash(s string) []string {
	raw := strings.Split(s, "-")
	out := make([]string, 0, len(raw))
	for _, p := range raw {
		if p != "" {
			out = append(out, p)
		}
	}
	return out
}

func lowerParts(parts []string) []string {
	out := make([]string, len(parts))
	for i, p := range parts {
		out[i] = strings.ToLower(p)
	}
	return out
}

func splitVariantSuffix(slug string) (base, fmtSlug, fmtDisp string) {
	for _, v := range catalogVariantSuffixes {
		if strings.HasSuffix(slug, v.rawSuffix) {
			return strings.TrimSuffix(slug, v.rawSuffix), v.slugSuffix, v.dispSuffix
		}
	}
	return slug, "", ""
}

// DeriveCatalogIdentity computes the deterministic MedScale catalog alias ID
// and human-readable display name from an upstream source repository ID.
func DeriveCatalogIdentity(sourceRepoID string) CatalogIdentity {
	sourcePublisher := "unknown"
	slug := sourceRepoID
	if idx := strings.IndexByte(sourceRepoID, '/'); idx >= 0 {
		sourcePublisher = sourceRepoID[:idx]
		slug = sourceRepoID[idx+1:]
	}

	if ov, ok := generalAndVisionOverrides[slug]; ok {
		return CatalogIdentity{
			MedScaleCatalogID: ov[0],
			DisplayName:       ov[1],
			SourceRepoID:      sourceRepoID,
			SourcePublisher:   sourcePublisher,
		}
	}

	withoutFormat, fmtSlug, fmtDisp := splitVariantSuffix(slug)
	work := strings.TrimSuffix(withoutFormat, "-v1")

	if sourcePublisher != "" && len(work) > len(sourcePublisher) &&
		strings.EqualFold(work[:len(sourcePublisher)+1], sourcePublisher+"-") {
		work = work[len(sourcePublisher)+1:]
	}

	if strings.HasPrefix(work, "privacy-filter") {
		rest := strings.TrimLeft(strings.TrimPrefix(work, "privacy-filter"), "-")
		var parts []string
		if rest != "" {
			parts = nonEmptySplitDash(rest)
		}
		labels := make([]string, 0, len(parts))
		for _, p := range parts {
			switch p {
			case "multilingual":
				labels = append(labels, "Multilingual")
			case "nemotron":
				labels = append(labels, "Nemotron")
			case "v2":
				labels = append(labels, "v2")
			default:
				labels = append(labels, capitalizeASCII(p))
			}
		}
		suffixPart := ""
		if len(parts) > 0 {
			suffixPart = "-" + strings.Join(parts, "-")
		}
		labelPart := ""
		if len(labels) > 0 {
			labelPart = " " + strings.Join(labels, " ")
		}
		return CatalogIdentity{
			MedScaleCatalogID: fmt.Sprintf("medscale/privacy-filter%s%s", suffixPart, fmtSlug),
			DisplayName:       fmt.Sprintf("MedScale Privacy Filter%s%s", labelPart, fmtDisp),
			SourceRepoID:      sourceRepoID,
			SourcePublisher:   sourcePublisher,
		}
	}

	if rest, ok := strings.CutPrefix(work, "ZeroShot-NER-"); ok {
		parts := strings.Split(rest, "-")
		if len(parts) >= 3 {
			domRaw := parts[0]
			paramsRaw := parts[len(parts)-1]
			mid := parts[1 : len(parts)-1]
			scaleRaw := strings.Join(mid, " ")
			scaleSlug := strings.Join(lowerParts(mid), "-")
			domDisp, domSlug := domRaw, sanitizeSlugSegment(domRaw)
			if entry, found := domainLabels[domRaw]; found {
				domDisp, domSlug = entry[0], entry[1]
			}
			scaleDisp := scaleRaw
			if scaleRaw == "Multi" {
				scaleDisp = "Multilingual"
			}
			return CatalogIdentity{
				MedScaleCatalogID: fmt.Sprintf("medscale/%s-%s-%s%s", domSlug, scaleSlug, strings.ToLower(paramsRaw), fmtSlug),
				DisplayName:       fmt.Sprintf("MedScale %s %s — %s%s", domDisp, scaleDisp, paramsRaw, fmtDisp),
				SourceRepoID:      sourceRepoID,
				SourcePublisher:   sourcePublisher,
			}
		}
	}

	if rest, ok := strings.CutPrefix(work, "ClinicalNER-"); ok {
		parts := nonEmptySplitDash(rest)
		if len(parts) >= 2 {
			paramsRaw := parts[len(parts)-1]
			midParts := make([]string, 0, len(parts)-1)
			for _, p := range parts[:len(parts)-1] {
				midParts = append(midParts, humanizeCatalogToken(p))
			}
			mid := strings.Join(midParts, " ")
			lowerJoined := strings.Join(lowerParts(parts), "-")
			return CatalogIdentity{
				MedScaleCatalogID: fmt.Sprintf("medscale/clinical-ner-%s%s", lowerJoined, fmtSlug),
				DisplayName:       fmt.Sprintf("MedScale Clinical NER %s — %s%s", mid, paramsRaw, fmtDisp),
				SourceRepoID:      sourceRepoID,
				SourcePublisher:   sourcePublisher,
			}
		}
	}

	if rest, ok := strings.CutPrefix(work, "NER-"); ok {
		parts := nonEmptySplitDash(rest)
		if len(parts) >= 3 {
			domRaw := parts[0]
			paramsRaw := parts[len(parts)-1]
			backboneTokens := parts[1 : len(parts)-1]
			domKey := strings.TrimSuffix(domRaw, "Detect")
			domDisp, domSlug := domKey, sanitizeSlugSegment(domKey)
			if entry, found := domainLabels[domKey]; found {
				domDisp, domSlug = entry[0], entry[1]
			}
			backboneSlug := strings.Join(lowerParts(backboneTokens), "-")
			dispParts := make([]string, 0, len(backboneTokens))
			for _, p := range backboneTokens {
				dispParts = append(dispParts, humanizeCatalogToken(p))
			}
			backboneDisp := strings.Join(dispParts, " ")
			return CatalogIdentity{
				MedScaleCatalogID: fmt.Sprintf("medscale/ner-%s-%s-%s%s", domSlug, backboneSlug, strings.ToLower(paramsRaw), fmtSlug),
				DisplayName:       fmt.Sprintf("MedScale %s %s — %s%s", domDisp, backboneDisp, paramsRaw, fmtDisp),
				SourceRepoID:      sourceRepoID,
				SourcePublisher:   sourcePublisher,
			}
		}
	}

	if rest, ok := strings.CutPrefix(work, "PII-"); ok {
		parts := nonEmptySplitDash(rest)
		if len(parts) >= 2 {
			paramsRaw := parts[len(parts)-1]
			midParts := make([]string, 0, len(parts)-1)
			for _, p := range parts[:len(parts)-1] {
				midParts = append(midParts, humanizeCatalogToken(p))
			}
			mid := strings.Join(midParts, " ")
			lowerJoined := strings.Join(lowerParts(parts), "-")
			return CatalogIdentity{
				MedScaleCatalogID: fmt.Sprintf("medscale/pii-%s%s", lowerJoined, fmtSlug),
				DisplayName:       fmt.Sprintf("MedScale PII %s — %s%s", mid, paramsRaw, fmtDisp),
				SourceRepoID:      sourceRepoID,
				SourcePublisher:   sourcePublisher,
			}
		}
	}

	cleanedSlug := sanitizeSlugSegment(work)
	cleanedOwner := sanitizeSlugSegment(sourcePublisher)
	fullSlug := cleanedSlug
	if cleanedOwner != "" && cleanedOwner != "unknown" {
		if cleanedSlug == "" {
			fullSlug = cleanedOwner
		} else {
			fullSlug = cleanedOwner + "-" + cleanedSlug
		}
	}
	wordsRaw := nonEmptySplitDash(fullSlug)
	words := make([]string, 0, len(wordsRaw))
	for _, w := range wordsRaw {
		words = append(words, capitalizeASCII(w))
	}
	aliasTail := fullSlug
	if aliasTail == "" {
		aliasTail = "model"
	}
	titleTail := strings.Join(words, " ")
	if titleTail == "" {
		titleTail = "Catalog Model"
	}

	return CatalogIdentity{
		MedScaleCatalogID: fmt.Sprintf("medscale/%s%s", aliasTail, fmtSlug),
		DisplayName:       fmt.Sprintf("MedScale %s%s", titleTail, fmtDisp),
		SourceRepoID:      sourceRepoID,
		SourcePublisher:   sourcePublisher,
	}
}

// FormatCatalogProvenance formats an honest attribution notice clarifying
// MedScale catalog alias resolution vs third-party upstream authorship.
func FormatCatalogProvenance(sourceRepoID, sourcePublisher, license string) string {
	return fmt.Sprintf(
		"MedScale ecosystem catalog alias for discovery and resolution; upstream model weights and repository are published by %s (%s) under license %s. MedScale does not claim original authorship of upstream third-party weights.",
		sourcePublisher, sourceRepoID, license,
	)
}

// SDKVersion is the aligned release version of the MedScale Go SDK.
const SDKVersion = "0.1.0"

// ClinicalSafetyDisclaimer communicates non-diagnostic, synthetic/authorized boundaries.
const ClinicalSafetyDisclaimer = "Assistive decision support and NLP utilities for clinician or research review only. Not cleared or approved for autonomous diagnosis, treatment decisions, or production clinical deployment; use synthetic or authorized non-identifiable inputs."

// CatalogQualificationPosture mirrors MedScale Core 5-tier model qualification.
type CatalogQualificationPosture struct {
	HighestTier          string `json:"highest_tier"`
	Cataloged            bool   `json:"cataloged"`
	RightsPermissive     bool   `json:"rights_permissive"`
	DownloadableOptIn    bool   `json:"downloadable_opt_in"`
	RuntimeCompatible    bool   `json:"runtime_compatible"`
	InferenceTested      bool   `json:"inference_tested"`
	EntityF1Benchmarked  bool   `json:"entity_f1_benchmarked"`
	ClinicallyEvaluated  bool   `json:"clinically_evaluated"`
	ExecutionStatus      string `json:"execution_status"`
	RuntimeCompatibility string `json:"runtime_compatibility"`
}

var permissiveCatalogLicenses = map[string]bool{
	"apache-2.0":   true,
	"mit":          true,
	"bsd-2-clause": true,
	"bsd-3-clause": true,
	"isc":          true,
	"cc0-1.0":      true,
	"cc-by-3.0":    true,
	"cc-by-4.0":    true,
	"unlicense":    true,
	"mpl-2.0":      true,
}

var benchmarkedEntityF1Repos = map[string]bool{
	"OpenMed/OpenMed-NER-AnatomyDetect-BioClinical-108M":   true,
	"OpenMed/OpenMed-NER-AnatomyDetect-BioMed-109M":        true,
	"OpenMed/OpenMed-NER-AnatomyDetect-BioMed-335M":        true,
	"OpenMed/OpenMed-NER-AnatomyDetect-TinyMed-135M":       true,
	"OpenMed/OpenMed-NER-DiseaseDetect-BioClinical-108M":   true,
	"OpenMed/OpenMed-NER-DiseaseDetect-BioMed-335M":        true,
	"OpenMed/OpenMed-NER-DiseaseDetect-BioPatient-108M":    true,
	"OpenMed/OpenMed-NER-PharmaDetect-BioClinical-108M":    true,
	"OpenMed/OpenMed-NER-PharmaDetect-BioMed-109M":         true,
	"OpenMed/OpenMed-NER-PharmaDetect-BioMed-335M":         true,
	"OpenMed/OpenMed-NER-PharmaDetect-TinyMed-135M":        true,
	"OpenMed/OpenMed-PII-BioClinicalBERT-Base-110M-v1":     true,
	"OpenMed/OpenMed-PII-BioClinicalModern-Base-149M-v1":   true,
	"OpenMed/OpenMed-PII-ClinicalE5-Small-33M-v1":          true,
	"OpenMed/OpenMed-PII-ClinicalLongformer-Base-149M-v1":  true,
	"OpenMed/OpenMed-PII-FastClinical-Small-82M-v1":        true,
	"OpenMed/OpenMed-PII-LiteClinical-Small-66M-v1":        true,
	"OpenMed/OpenMed-PII-SuperClinical-Base-184M-v1":       true,
	"OpenMed/OpenMed-PII-SuperClinical-Small-44M-v1":       true,
	"OpenMed/OpenMed-PII-SuperMedical-Base-125M-v1":        true,
	"OpenMed/OpenMed-PII-mLiteClinical-Base-135M-v1":       true,
}

// QualifyCatalogEntry computes deterministic catalog qualification posture without claiming unverified execution.
func QualifyCatalogEntry(sourceRepoID string, formats []string, license, task string) CatalogQualificationPosture {
	normLic := strings.ToLower(strings.TrimSpace(license))
	rightsPermissive := permissiveCatalogLicenses[normLic]
	normTask := strings.ToLower(strings.TrimSpace(task))
	supportedTask := normTask == "token-classification" || normTask == "text-classification" || normTask == "sequence-classification"

	hasONNX := false
	hasSafetensors := false
	hasDownloadable := false
	for _, f := range formats {
		fl := strings.ToLower(strings.TrimSpace(f))
		if strings.Contains(fl, "onnx") {
			hasONNX = true
			hasDownloadable = true
		}
		if strings.Contains(fl, "safetensors") {
			hasSafetensors = true
			hasDownloadable = true
		}
		if fl == "pytorch" || fl == "gguf" {
			hasDownloadable = true
		}
	}

	runtimeCompat := "metadata_only"
	runtimeCompatible := false
	if !rightsPermissive {
		runtimeCompat = "rights_pending"
	} else if hasONNX && supportedTask {
		runtimeCompat = "expected_runnable"
		runtimeCompatible = true
	} else if hasSafetensors && supportedTask {
		runtimeCompat = "expected_runnable_safetensors"
		runtimeCompatible = true
	}

	downloadableOptIn := rightsPermissive && (runtimeCompatible || hasDownloadable)
	entityBench := benchmarkedEntityF1Repos[sourceRepoID]
	highest := "cataloged"
	if entityBench {
		highest = "entity_f1_benchmarked"
	} else if runtimeCompatible {
		highest = "runtime_compatible"
	} else if downloadableOptIn {
		highest = "downloadable_opt_in"
	}
	execStatus := "RIGHTS_PENDING"
	if rightsPermissive {
		execStatus = "DISCOVERABLE"
	}
	return CatalogQualificationPosture{
		HighestTier:          highest,
		Cataloged:            true,
		RightsPermissive:     rightsPermissive,
		DownloadableOptIn:    downloadableOptIn,
		RuntimeCompatible:    runtimeCompatible,
		InferenceTested:      false,
		EntityF1Benchmarked:  entityBench,
		ClinicallyEvaluated:  false,
		ExecutionStatus:      execStatus,
		RuntimeCompatibility: runtimeCompat,
	}
}

// CatalogModelSummary bundles derived catalog identity, qualification posture, and provenance.
type CatalogModelSummary struct {
	Identity      CatalogIdentity             `json:"identity"`
	Qualification CatalogQualificationPosture `json:"qualification"`
	Provenance    string                      `json:"provenance"`
}

// DescribeCatalogModel returns unified identity, 5-tier qualification posture, and provenance.
func DescribeCatalogModel(sourceRepoID string, formats []string, license string, task string) CatalogModelSummary {
	identity := DeriveCatalogIdentity(sourceRepoID)
	qualification := QualifyCatalogEntry(sourceRepoID, formats, license, task)
	lic := strings.TrimSpace(license)
	if lic == "" {
		lic = "unknown"
	}
	return CatalogModelSummary{
		Identity:      identity,
		Qualification: qualification,
		Provenance:    FormatCatalogProvenance(identity.SourceRepoID, identity.SourcePublisher, lic),
	}
}
