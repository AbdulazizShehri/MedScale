// Deterministic, collision-safe MedScale catalog identity & provenance helpers.
// Uses erasable TypeScript syntax so Node.js strips types natively without a build step.

export interface MedScaleCatalogIdentity {
  medscale_catalog_id: string;
  display_name: string;
  source_repo_id: string;
  source_publisher: string;
}

export interface CatalogDescriptionInput {
  model_family: string;
  task: string;
  architecture: string;
  languages: readonly string[];
  format: readonly string[];
}

export const CATALOG_ALIAS_RE = /^medscale\/[a-z0-9][a-z0-9.-]*$/;

const VARIANT_SUFFIXES: ReadonlyArray<readonly [string, string, string]> = [
  ["-onnx-android", "-onnx-mobile", " (ONNX Mobile)"],
  ["-onnx-webgpu", "-onnx-webgpu", " (ONNX WebGPU)"],
  ["-mlx-8bit", "-mlx-8bit", " (8-bit MLX)"],
  ["-mlx-q8", "-mlx-q8", " (Q8 MLX)"],
  ["-mlx-4bit", "-mlx-4bit", " (4-bit MLX)"],
  ["-mlx-q4", "-mlx-q4", " (Q4 MLX)"],
  ["-mlx", "-mlx", " (MLX)"],
];

const GENERAL_AND_VISION_OVERRIDES: Record<string, readonly [string, string]> = {
  "laneformer-2b-it-q4-mlx": [
    "medscale/clinical-laneformer-2b-it-q4-mlx",
    "MedScale Laneformer Instruct — 2B (Q4 MLX)",
  ],
  "maple-preview-4bit-mlx": [
    "medscale/clinical-maple-preview-4bit-mlx",
    "MedScale Maple Preview (4-bit MLX)",
  ],
  "maple-preview-4bit-onnx-android": [
    "medscale/clinical-maple-preview-4bit-onnx-mobile",
    "MedScale Maple Preview (4-bit ONNX Mobile)",
  ],
  "maple-preview-4bit-onnx-webgpu": [
    "medscale/clinical-maple-preview-4bit-onnx-webgpu",
    "MedScale Maple Preview (4-bit ONNX WebGPU)",
  ],
  "maple-preview-8bit-mlx": [
    "medscale/clinical-maple-preview-8bit-mlx",
    "MedScale Maple Preview (8-bit MLX)",
  ],
  "Ministral-3B-Medical-v1": [
    "medscale/clinical-ministral-3b-medical-v1",
    "MedScale Medical Ministral — 3B",
  ],
  "Ministral-3B-PII-Preview": [
    "medscale/pii-ministral-3b-preview",
    "MedScale PII Ministral Preview — 3B",
  ],
  "Qwen2.5-VL-3B-Medical-v1": [
    "medscale/clinical-qwen2.5-vl-3b-medical-v1",
    "MedScale Medical Qwen2.5-VL — 3B",
  ],
  "Qwen3.5-2B-Medical-v1": [
    "medscale/clinical-qwen3.5-2b-medical-v1",
    "MedScale Medical Qwen3.5 — 2B",
  ],
  "Ministral-3B-MedVL": [
    "medscale/vision-ministral-3b-medvl",
    "MedScale Vision Ministral MedVL — 3B",
  ],
  "Qwen2.5-3B-MedVL": [
    "medscale/vision-qwen2.5-3b-medvl",
    "MedScale Vision Qwen2.5 MedVL — 3B",
  ],
  "Qwen3.5-2B-MedVL": [
    "medscale/vision-qwen3.5-2b-medvl",
    "MedScale Vision Qwen3.5 MedVL — 2B",
  ],
};

const DOMAIN_LABELS: Record<string, readonly [string, string]> = {
  Anatomy: ["Anatomy", "anatomy"],
  BloodCancer: ["Blood Cancer", "blood-cancer"],
  Chemical: ["Chemical", "chemical"],
  DNA: ["DNA", "dna"],
  Disease: ["Disease", "disease"],
  Genome: ["Genome", "genome"],
  Genomic: ["Genomic", "genomic"],
  Oncology: ["Oncology", "oncology"],
  Organism: ["Organism", "organism"],
  Pathology: ["Pathology", "pathology"],
  Pharma: ["Pharma", "pharma"],
  Protein: ["Protein", "protein"],
  Species: ["Species", "species"],
};

const TOKEN_LABELS: Record<string, string> = {
  BigMed: "BigMed",
  BioClinical: "BioClinical",
  BioClinicalBERT: "BioClinicalBERT",
  BioClinicalModern: "BioClinicalModern",
  BioMed: "BioMed",
  BioPatient: "BioPatient",
  BiomedBERT: "BiomedBERT",
  BiomedBERTFull: "BiomedBERT Full",
  BiomedELECTRA: "BiomedELECTRA",
  ClinicDischarge: "Clinic Discharge",
  ClinicalBGE: "ClinicalBGE",
  ClinicalE5: "ClinicalE5",
  ClinicalLongformer: "ClinicalLongformer",
  ElectraMed: "ElectraMed",
  EuroMed: "EuroMed",
  FastClinical: "FastClinical",
  GTEMed: "GTEMed",
  LiteClinical: "LiteClinical",
  LiteClinicalU: "LiteClinical-U",
  ModernClinical: "ModernClinical",
  ModernMed: "ModernMed",
  MultiMed: "MultiMed",
  NomicMed: "NomicMed",
  PubMed: "PubMed",
  QwenMed: "QwenMed",
  SnowMed: "SnowMed",
  SnowflakeMed: "SnowflakeMed",
  SuperClinical: "SuperClinical",
  SuperMedical: "SuperMedical",
  TinyMed: "TinyMed",
  mClinicalE5: "Multilingual ClinicalE5",
  mLiteClinical: "Multilingual LiteClinical",
  mSuperClinical: "Multilingual SuperClinical",
};

function sanitizeSlugSegment(raw: string): string {
  return raw
    .toLowerCase()
    .replace(/[^a-z0-9.-]+/g, "-")
    .replace(/^-+|-+$/g, "")
    .replace(/--+/g, "-");
}

function humanizeToken(tok: string): string {
  if (Object.prototype.hasOwnProperty.call(TOKEN_LABELS, tok)) {
    return TOKEN_LABELS[tok];
  }
  return tok;
}

function splitVariantSuffix(slug: string): {
  base: string;
  fmtSlug: string;
  fmtDisp: string;
} {
  for (const [rawSuffix, slugSuffix, dispSuffix] of VARIANT_SUFFIXES) {
    if (slug.endsWith(rawSuffix)) {
      return {
        base: slug.slice(0, slug.length - rawSuffix.length),
        fmtSlug: slugSuffix,
        fmtDisp: dispSuffix,
      };
    }
  }
  return { base: slug, fmtSlug: "", fmtDisp: "" };
}

export function deriveMedScaleCatalogIdentity(sourceRepoId: string): MedScaleCatalogIdentity {
  const slashIdx = sourceRepoId.indexOf("/");
  const sourcePublisher = slashIdx >= 0 ? sourceRepoId.slice(0, slashIdx) : "unknown";
  const slug = slashIdx >= 0 ? sourceRepoId.slice(slashIdx + 1) : sourceRepoId;

  const override = Object.prototype.hasOwnProperty.call(GENERAL_AND_VISION_OVERRIDES, slug)
    ? GENERAL_AND_VISION_OVERRIDES[slug]
    : undefined;
  if (override) {
    return {
      medscale_catalog_id: override[0],
      display_name: override[1],
      source_repo_id: sourceRepoId,
      source_publisher: sourcePublisher,
    };
  }

  const { base: withoutFormat, fmtSlug, fmtDisp } = splitVariantSuffix(slug);
  let work = withoutFormat.endsWith("-v1") ? withoutFormat.slice(0, -3) : withoutFormat;

  // Strip duplicated upstream publisher namespace prefix dynamically from display/alias slug.
  if (sourcePublisher && work.toLowerCase().startsWith(sourcePublisher.toLowerCase() + "-")) {
    work = work.slice(sourcePublisher.length + 1);
  }

  if (work.startsWith("privacy-filter")) {
    const rest = work.slice("privacy-filter".length).replace(/^-+/, "");
    const parts = rest ? rest.split("-").filter(Boolean) : [];
    const labels = parts.map((p) => {
      if (p === "multilingual") return "Multilingual";
      if (p === "nemotron") return "Nemotron";
      if (p === "v2") return "v2";
      return p.slice(0, 1).toUpperCase() + p.slice(1);
    });
    const suffixPart = parts.length ? "-" + parts.join("-") : "";
    const labelPart = labels.length ? " " + labels.join(" ") : "";
    return {
      medscale_catalog_id: `medscale/privacy-filter${suffixPart}${fmtSlug}`,
      display_name: `MedScale Privacy Filter${labelPart}${fmtDisp}`,
      source_repo_id: sourceRepoId,
      source_publisher: sourcePublisher,
    };
  }

  if (work.startsWith("ZeroShot-NER-")) {
    const parts = work.slice("ZeroShot-NER-".length).split("-");
    if (parts.length >= 3) {
      const domRaw = parts[0];
      const paramsRaw = parts[parts.length - 1];
      const scaleRaw = parts.slice(1, -1).join(" ");
      const scaleSlug = parts.slice(1, -1).map((p) => p.toLowerCase()).join("-");
      const domEntry = DOMAIN_LABELS[domRaw];
      const domDisp = domEntry ? domEntry[0] : domRaw;
      const domSlug = domEntry ? domEntry[1] : sanitizeSlugSegment(domRaw);
      const scaleDisp = scaleRaw === "Multi" ? "Multilingual" : scaleRaw;
      return {
        medscale_catalog_id: `medscale/${domSlug}-${scaleSlug}-${paramsRaw.toLowerCase()}${fmtSlug}`,
        display_name: `MedScale ${domDisp} ${scaleDisp} — ${paramsRaw}${fmtDisp}`,
        source_repo_id: sourceRepoId,
        source_publisher: sourcePublisher,
      };
    }
  }

  if (work.startsWith("ClinicalNER-")) {
    const parts = work.slice("ClinicalNER-".length).split("-").filter(Boolean);
    if (parts.length >= 2) {
      const paramsRaw = parts[parts.length - 1];
      const mid = parts.slice(0, -1).map(humanizeToken).join(" ");
      return {
        medscale_catalog_id: `medscale/clinical-ner-${parts.map((p) => p.toLowerCase()).join("-")}${fmtSlug}`,
        display_name: `MedScale Clinical NER ${mid} — ${paramsRaw}${fmtDisp}`,
        source_repo_id: sourceRepoId,
        source_publisher: sourcePublisher,
      };
    }
  }

  if (work.startsWith("NER-")) {
    const parts = work.slice("NER-".length).split("-").filter(Boolean);
    if (parts.length >= 3) {
      const domRaw = parts[0];
      const paramsRaw = parts[parts.length - 1];
      const backboneTokens = parts.slice(1, -1);
      const domKey = domRaw.endsWith("Detect") ? domRaw.slice(0, -"Detect".length) : domRaw;
      const domEntry = DOMAIN_LABELS[domKey];
      const domDisp = domEntry ? domEntry[0] : domKey;
      const domSlug = domEntry ? domEntry[1] : sanitizeSlugSegment(domKey);
      const backboneSlug = backboneTokens.map((p) => p.toLowerCase()).join("-");
      const backboneDisp = backboneTokens.map(humanizeToken).join(" ");
      return {
        medscale_catalog_id: `medscale/ner-${domSlug}-${backboneSlug}-${paramsRaw.toLowerCase()}${fmtSlug}`,
        display_name: `MedScale ${domDisp} ${backboneDisp} — ${paramsRaw}${fmtDisp}`,
        source_repo_id: sourceRepoId,
        source_publisher: sourcePublisher,
      };
    }
  }

  if (work.startsWith("PII-")) {
    const parts = work.slice("PII-".length).split("-").filter(Boolean);
    if (parts.length >= 2) {
      const paramsRaw = parts[parts.length - 1];
      const mid = parts.slice(0, -1).map(humanizeToken).join(" ");
      return {
        medscale_catalog_id: `medscale/pii-${parts.map((p) => p.toLowerCase()).join("-")}${fmtSlug}`,
        display_name: `MedScale PII ${mid} — ${paramsRaw}${fmtDisp}`,
        source_repo_id: sourceRepoId,
        source_publisher: sourcePublisher,
      };
    }
  }

  const cleanedSlug = sanitizeSlugSegment(work);
  const cleanedOwner = sanitizeSlugSegment(sourcePublisher);
  const fullSlug = cleanedOwner && cleanedOwner !== "unknown" ? `${cleanedOwner}-${cleanedSlug}` : cleanedSlug;
  const words = fullSlug
    .split("-")
    .filter(Boolean)
    .map((w) => w.slice(0, 1).toUpperCase() + w.slice(1));

  return {
    medscale_catalog_id: `medscale/${fullSlug || "model"}`,
    display_name: `MedScale ${words.join(" ") || "Catalog Model"}`,
    source_repo_id: sourceRepoId,
    source_publisher: sourcePublisher,
  };
}

export function hasPublisherToken(text: string, publisher: string): boolean {
  const pubLower = publisher.trim().toLowerCase();
  if (!pubLower) return false;
  return text
    .toLowerCase()
    .split(/[^a-z0-9]+/)
    .filter(Boolean)
    .includes(pubLower);
}

export function normalizeExecutionStatus(exp: string, status: 0 | 1): string {
  if (status === 0) return "rights_pending";
  switch (exp) {
    case "executed_tested":
      return "executed";
    case "expected_runnable":
    case "expected_safetensors":
    case "expected_zeroshot":
      return "expected_runnable";
    case "measured_over_bound":
      return "oversize_1gib";
    case "estimated_over_bound":
      return "estimated_oversize_1gib";
    default:
      return exp;
  }
}

export function formatCatalogProvenance(
  sourceRepoId: string,
  sourcePublisher: string,
  license: string,
  locale: "en" | "ar" = "en",
): string {
  if (locale === "ar") {
    return `معرّف MedScale مخصّص لاكتشاف النموذج وربطه ضمن النظام البيئي فقط؛ الأوزان الأصلية والمستودع المصدري منشوران لدى ${sourcePublisher} (${sourceRepoId}) بموجب ترخيص ${license}، ولا تدّعي MedScale تدريب أو تأليف أي من الأوزان الأصلية المنشورة من جهات خارجية.`;
  }
  return `MedScale ecosystem catalog alias for discovery and resolution; upstream model weights and repository are published by ${sourcePublisher} (${sourceRepoId}) under license ${license}. MedScale does not claim original authorship of upstream third-party weights.`;
}

export function describeCatalogModel(
  model: CatalogDescriptionInput,
  locale: "en" | "ar" = "en",
): string {
  const langs = model.languages.length;
  const arch = model.architecture;
  const formats = model.format.join(", ");

  if (locale === "ar") {
    const langClause = langs > 0 ? `عبر ${langs} لغة` : "دون لغة محددة في البيان";
    if (model.model_family === "ZeroShot") {
      return `استخراج كيانات طبية دون تدريب مسبق (Zero-Shot NER) ببنية ${arch} ${langClause} (${formats}).`;
    }
    if (model.model_family === "PII") {
      return `كشف وتنقيح بيانات الهوية الشخصية (PII) ببنية ${arch} ${langClause} (${formats}).`;
    }
    if (model.model_family === "NER") {
      return `تعرّف الكيانات السريرية والحيوية (${model.task}) ببنية ${arch} ${langClause} (${formats}).`;
    }
    if (model.model_family === "Vision") {
      return `نموذج بصري-لغوي طبي (${model.task}) ببنية ${arch} (${formats}).`;
    }
    return `نموذج فهرس لغوي طبي عام (${model.task}) ببنية ${arch} (${formats}).`;
  }

  const langClause = langs > 0 ? `covering ${langs} language(s)` : "with unspecified language metadata";
  if (model.model_family === "ZeroShot") {
    return `Zero-shot biomedical & clinical entity extraction (${arch}) ${langClause} in ${formats}.`;
  }
  if (model.model_family === "PII") {
    return `Personal & protected identifier detection (${arch}) ${langClause} in ${formats}.`;
  }
  if (model.model_family === "NER") {
    return `Domain-tuned biomedical token classification (${arch}) ${langClause} in ${formats}.`;
  }
  if (model.model_family === "Vision") {
    return `Multimodal medical vision-language catalog model (${model.task}, ${arch}) in ${formats}.`;
  }
  return `General medical language catalog model (${model.task}, ${arch}) in ${formats}.`;
}
