import type { Metadata } from "next";

export const github = "https://github.com/AbdulazizShehri/MedScale";
export const sponsors = "https://github.com/sponsors/AbdulazizShehri";
export const siteOrigin = process.env.NEXT_PUBLIC_SITE_URL || "https://abdulazizshehri.github.io/MedScale";
export const basePath = process.env.NEXT_PUBLIC_SITE_BASE_PATH || "";

export const asset = (p: string) => `${basePath}${p}`;

export const docs = {
  readme: `${github}#readme`,
  product: `${github}/blob/main/PRODUCT.md`,
  security: `${github}/blob/main/SECURITY.md`,
  contributing: `${github}/blob/main/CONTRIBUTING.md`,
  governance: `${github}/blob/main/GOVERNANCE.md`,
  changelog: `${github}/blob/main/CHANGELOG.md`,
  issues: `${github}/issues`,
  discussions: `${github}/discussions`,
  cli: `${github}/blob/main/docs/product/CLI_PRODUCT_GUIDE.md`,
  desktopGuide: `${github}/blob/main/docs/product/DESKTOP_USER_GUIDE.md`,
  privacyModel: `${github}/blob/main/docs/security/TRUST_AND_PRIVACY_MODEL.md`,
  benchmarks: `${github}/blob/main/docs/identity/BENCHMARKS.md`,
  superiorityMatrix: `${github}/blob/main/docs/identity/CAPABILITY_SUPERIORITY_MATRIX.md`,
  catalogSource: `${github}/blob/main/docs/engineering/MEDSCALE_MODEL_CATALOG_SOURCE.md`,
  gates: `${github}/blob/main/docs/qualification/EXTERNAL_GATES.md`,
  realData: `${github}/blob/main/docs/beta/REAL_DATA_READINESS.md`,
  signing: `${github}/blob/main/docs/release/CODE_SIGNING_POLICY.md`,
  skills: `${github}/blob/main/integrations/medscale-skills/README.md`,
  python: `${github}/blob/main/integrations/clinical-evidence-python/README.md`,
  tsSdk: `${github}/tree/main/integrations/medscale-sdk-ts`,
  goSdk: `${github}/blob/main/integrations/medscale-sdk-go/README.md`,
  webKit: `${github}/blob/main/integrations/medscale-kit-web/README.md`,
  mobileKits: `${github}/tree/main/integrations/medscale-cross-platform`,
  cliSrc: `${github}/tree/main/crates/medscale-cli`,
  desktopSrc: `${github}/tree/main/apps/desktop-tauri`,
} as const;

export const shots = {
  homeDark: { src: "/shots/home-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Home screen showing synthetic workspace summary, human review queue, coverage bar, and local-only authority posture in dark mode" },
  homeLight: { src: "/shots/home-light.webp", width: 1440, height: 879, alt: "MedScale Desktop Home screen in light mode with warm-paper contrast and workspace review status" },
  patientsDark: { src: "/shots/patients-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Patients records view listing synthetic subjects, slot coverage bars, and active review flags" },
  patientsLight: { src: "/shots/patients-light.webp", width: 1440, height: 879, alt: "MedScale Desktop Patients records view in light mode" },
  patientDetailDark: { src: "/shots/patient-detail-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop patient timeline and FHIR provenance inspector for a synthetic subject" },
  documentsDark: { src: "/shots/documents-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Documents intake view showing FHIR R4 resource counts and indexed clinical files" },
  documentsLight: { src: "/shots/documents-light.webp", width: 1440, height: 879, alt: "MedScale Desktop Documents intake view in light mode" },
  privacyDark: { src: "/shots/privacy-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Privacy Studio demonstrating Saudi PDPL policy, Arabic and English mixed-direction de-identification, and k-anonymity prosecutor risk metrics" },
  privacyLight: { src: "/shots/privacy-light.webp", width: 1440, height: 879, alt: "MedScale Desktop Privacy Studio in light mode" },
  modelsDark: { src: "/shots/models-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Models catalog showing 2,266 catalog entries, verification posture, and local execution packs" },
  modelsLight: { src: "/shots/models-light.webp", width: 1440, height: 879, alt: "MedScale Desktop Models catalog in light mode" },
  medagentDark: { src: "/shots/medagent-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop MedAgent workbench showing governed evidence-bound tasks, lifecycle state, and consent gates" },
  medagentLight: { src: "/shots/medagent-light.webp", width: 1440, height: 879, alt: "MedScale Desktop MedAgent workbench in light mode" },
  skillsDark: { src: "/shots/skills-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Clinical Skills Studio managing local workflow packs across privacy, interoperability, coding, and evaluation" },
  skillsLight: { src: "/shots/skills-light.webp", width: 1440, height: 879, alt: "MedScale Desktop Clinical Skills Studio in light mode" },
  workerDark: { src: "/shots/worker-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Clinical Worker supervising offline worker execution over local stdio IPC" },
  workerLight: { src: "/shots/worker-light.webp", width: 1440, height: 879, alt: "MedScale Desktop Clinical Worker in light mode" },
  researchDark: { src: "/shots/research-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Research OS view orchestrating Hub, Compute, R Workspace, Extensions, and Research Packs planes" },
  evidenceDark: { src: "/shots/evidence-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Evidence center displaying source-linked corpus retrieval, retracted notice warnings, and SHA-256 digests" },
  evidenceLight: { src: "/shots/evidence-light.webp", width: 1440, height: 879, alt: "MedScale Desktop Evidence center in light mode" },
  analyticsDark: { src: "/shots/analytics-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Analytics SQL workspace running read-only cohort queries over immutable local snapshots" },
  analyticsLight: { src: "/shots/analytics-light.webp", width: 1440, height: 879, alt: "MedScale Desktop Analytics SQL workspace in light mode" },
  auditDark: { src: "/shots/audit-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Audit Trail displaying searchable disclosure ledgers and verifiable execution receipts" },
  insightsDark: { src: "/shots/insights-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Insights matrix separating present facts, evidence gaps, conflicts, and review items" },
  insightsHeroDark: { src: "/shots/insights-hero-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Insights workspace overview" },
  audioDark: { src: "/shots/audio-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Audio workbench with local Whisper transcription timeline and disk preflight status" },
  knowledgeDark: { src: "/shots/knowledge-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Knowledge Canvas mapping citations and unsupported claim highlights" },
  projectsDark: { src: "/shots/projects-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Projects organizer grouping local datasets, experiments, and pinned references" },
  workflowsDark: { src: "/shots/workflows-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Workflows panel tracking explicit review gates and fail-closed UNKNOWN effect handling" },
  exportsDark: { src: "/shots/exports-dark.webp", width: 1440, height: 900, alt: "MedScale Desktop Exports panel displaying FHIR R4 loss-aware export matrix and audit links" },
  exportsLight: { src: "/shots/exports-light.webp", width: 1440, height: 900, alt: "MedScale Desktop Exports panel in light mode" },
  paletteDark: { src: "/shots/palette-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Command Palette invoked via Ctrl+K showing routes and keyboard actions" },
} as const;

export type ShotKey = keyof typeof shots;

export interface NavDropdownItem {
  href: string;
  label: string;
  desc: string;
}

export interface NavGroup {
  id: string;
  label: string;
  href: string;
  items?: readonly NavDropdownItem[];
}

export const navEn: readonly NavGroup[] = [
  {
    id: "product",
    label: "Product",
    href: "/product/",
    items: [
      { href: "/product/", label: "Platform Overview", desc: "How one Rust Core powers desktop, CLI, and APIs" },
      { href: "/product/desktop/", label: "MedScale Desktop", desc: "26 native views, dark & light themes, Ctrl+K palette" },
      { href: "/product/intelligence/", label: "Local Intelligence", desc: "7 runtime families, Clinical Skills & Worker" },
      { href: "/product/medagent/", label: "MedAgent", desc: "Governed task graphs, consent receipts, zero auto-retries" },
      { href: "/product/documents/", label: "Document Intelligence", desc: "PDF, Office, DICOM, Whisper audio, ECG & FHIR intake" },
      { href: "/product/interoperability/", label: "Interoperability", desc: "FHIR R4, HL7v2, C-CDA & lossless disclosure exports" },
    ],
  },
  { id: "solutions", label: "Solutions", href: "/solutions/" },
  { id: "models", label: "Models", href: "/models/" },
  { id: "research", label: "Research", href: "/research/" },
  {
    id: "developers",
    label: "Developers",
    href: "/developers/",
    items: [
      { href: "/developers/", label: "Developer Hub", desc: "Pick your integration surface and start in minutes" },
      { href: "/developers/cli/", label: "CLI Reference", desc: "52 native Rust commands with deterministic JSON schemas" },
      { href: "/developers/api-mcp/", label: "Local API & MCP", desc: "Loopback HTTP service and 16 governed MCP tools" },
      { href: "/developers/sdks/", label: "SDKs & Cross-Platform", desc: "Python, TypeScript, Go, Web, Swift, Kotlin, Flutter & RN" },
      { href: "/benchmarks/", label: "Benchmarks", desc: "Measured latency, RAM footprint & ASR word error rates" },
    ],
  },
  { id: "privacy", label: "Privacy", href: "/privacy/" },
  {
    id: "resources",
    label: "Resources",
    href: "/docs/",
    items: [
      { href: "/docs/", label: "Documentation", desc: "Guides, specs, release rules & integration docs" },
      { href: "/changelog/", label: "Changelog & Releases", desc: "v0.1.0-beta.1 notes and external qualification gates" },
      { href: "/security/", label: "Security & Trust", desc: "Threat model, SBOMs, SHA-256 verification & reporting" },
      { href: "/faq/", label: "FAQ", desc: "Answers on privacy, licensing, signing & scope" },
      { href: "/about/", label: "About MedScale", desc: "Architecture philosophy, open governance & citation" },
      { href: "/community/", label: "Community", desc: "Contributors, Clinical Skills packs & discussions" },
    ],
  },
];

export const navAr: readonly NavGroup[] = [
  { id: "home-ar", label: "الرئيسية", href: "/ar/" },
  { id: "product-ar", label: "المنتج", href: "/ar/product/" },
  { id: "models-ar", label: "النماذج", href: "/ar/models/" },
  { id: "privacy-ar", label: "الخصوصية", href: "/ar/privacy/" },
  { id: "download-ar", label: "التنزيل", href: "/ar/download/" },
];

export const BILINGUAL_PAIRS: Record<string, { en: string; ar: string }> = {
  "/": { en: "/", ar: "/ar/" },
  "/ar/": { en: "/", ar: "/ar/" },
  "/product/": { en: "/product/", ar: "/ar/product/" },
  "/ar/product/": { en: "/product/", ar: "/ar/product/" },
  "/privacy/": { en: "/privacy/", ar: "/ar/privacy/" },
  "/ar/privacy/": { en: "/privacy/", ar: "/ar/privacy/" },
  "/models/": { en: "/models/", ar: "/ar/models/" },
  "/ar/models/": { en: "/models/", ar: "/ar/models/" },
  "/download/": { en: "/download/", ar: "/ar/download/" },
  "/ar/download/": { en: "/download/", ar: "/ar/download/" },
};

export function languageSwitchHref(currentPath: string, targetLocale: "en" | "ar"): string {
  const pair = BILINGUAL_PAIRS[currentPath];
  if (pair) return pair[targetLocale];
  return targetLocale === "ar" ? "/ar/" : "/";
}

export function pageMeta(path: string, title: string, description: string, locale: "en" | "ar" = "en"): Metadata {
  const originRoot = siteOrigin.endsWith("/") ? siteOrigin.slice(0, -1) : siteOrigin;
  const absUrl = (routePath: string) => (routePath === "/" ? `${originRoot}/` : `${originRoot}${routePath}`);
  const url = absUrl(path);
  const pair = BILINGUAL_PAIRS[path];
  return {
    title,
    description,
    alternates: pair
      ? {
          canonical: url,
          languages: {
            en: absUrl(pair.en),
            ar: absUrl(pair.ar),
            "x-default": absUrl(pair.en),
          },
        }
      : { canonical: url },
    openGraph: {
      title,
      description,
      url,
      locale: locale === "ar" ? "ar_SA" : "en_US",
      siteName: "MedScale",
      type: "website",
      images: [{ url: `${originRoot}/og.png`, width: 1200, height: 630, alt: "MedScale Clinical Intelligence OS" }],
    },
    twitter: { card: "summary_large_image", title, description, images: [`${originRoot}/og.png`] },
  };
}
