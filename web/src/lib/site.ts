import type { Metadata } from "next";

export const github = "https://github.com/AbdulazizShehri/MedScale";
export const sponsors = "https://github.com/sponsors/AbdulazizShehri";
export const siteOrigin = process.env.NEXT_PUBLIC_SITE_URL || "https://abdulazizshehri.github.io/MedScale";
export const basePath = process.env.NEXT_PUBLIC_SITE_BASE_PATH || "";

export const asset = (p: string) => `${basePath}${p}`;

export const docs = {
  readme: `${github}/blob/main/README.md`,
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
  homeDark: { src: "/shots/home-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Home screen showing synthetic workspace summary, human review queue, coverage bar, and local-only authority posture in dark mode", altAr: "الشاشة الرئيسية في MedScale Desktop بالوضع الداكن تعرض ملخص مساحة العمل الاصطناعية وقائمة المراجعة البشرية" },
  homeLight: { src: "/shots/home-light.webp", width: 1440, height: 879, alt: "MedScale Desktop Home screen in light mode with warm-paper contrast and workspace review status", altAr: "الشاشة الرئيسية في MedScale Desktop بالوضع الفاتح عالي التباين" },
  patientsDark: { src: "/shots/patients-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Patients records view listing synthetic subjects, slot coverage bars, and active review flags", altAr: "شاشة السجلات في MedScale Desktop بالوضع الداكن تعرض العينات الاصطناعية وأشرطة التغطية" },
  patientsLight: { src: "/shots/patients-light.webp", width: 1440, height: 879, alt: "MedScale Desktop Patients records view in light mode", altAr: "شاشة السجلات في MedScale Desktop بالوضع الفاتح" },
  patientDetailDark: { src: "/shots/patient-detail-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop patient timeline and FHIR provenance inspector for a synthetic subject", altAr: "شاشة الخط الزمني ومفتش مصدر FHIR لعينة اصطناعية في MedScale Desktop" },
  documentsDark: { src: "/shots/documents-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Documents intake view showing FHIR R4 resource counts and indexed clinical files", altAr: "شاشة استقبال المستندات في MedScale Desktop تعرض توزيع موارد FHIR R4 والملفات المفهرسة" },
  documentsLight: { src: "/shots/documents-light.webp", width: 1440, height: 879, alt: "MedScale Desktop Documents intake view in light mode", altAr: "شاشة استقبال المستندات في MedScale Desktop بالوضع الفاتح" },
  privacyDark: { src: "/shots/privacy-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Privacy Studio demonstrating Saudi PDPL policy, Arabic and English mixed-direction de-identification, and k-anonymity prosecutor risk metrics", altAr: "استوديو الخصوصية في MedScale Desktop يطبق سياسة PDPL السعودية وعزل النصوص العربية والإنجليزية وحساب K-anonymity" },
  privacyLight: { src: "/shots/privacy-light.webp", width: 1440, height: 879, alt: "MedScale Desktop Privacy Studio in light mode", altAr: "استوديو الخصوصية في MedScale Desktop بالوضع الفاتح" },
  modelsDark: { src: "/shots/models-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Models catalog showing 2,266 catalog entries, verification posture, and local execution packs", altAr: "فهرس النماذج في MedScale Desktop يعرض 2,266 مدخلاً وحالة التحقق والحزم المحلية" },
  modelsLight: { src: "/shots/models-light.webp", width: 1440, height: 879, alt: "MedScale Desktop Models catalog in light mode", altAr: "فهرس النماذج في MedScale Desktop بالوضع الفاتح" },
  medagentDark: { src: "/shots/medagent-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop MedAgent workbench showing governed evidence-bound tasks, lifecycle state, and consent gates", altAr: "منصة وكيل MedAgent في MedScale Desktop تعرض المهام المقيدة بالأدلة وبوابات الموافقة" },
  medagentLight: { src: "/shots/medagent-light.webp", width: 1440, height: 879, alt: "MedScale Desktop MedAgent workbench in light mode", altAr: "منصة وكيل MedAgent في MedScale Desktop بالوضع الفاتح" },
  skillsDark: { src: "/shots/skills-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Clinical Skills Studio managing local workflow packs across privacy, interoperability, coding, and evaluation", altAr: "استوديو المهارات السريرية في MedScale Desktop لإدارة 74 مهارة محلية" },
  skillsLight: { src: "/shots/skills-light.webp", width: 1440, height: 879, alt: "MedScale Desktop Clinical Skills Studio in light mode", altAr: "استوديو المهارات السريرية في MedScale Desktop بالوضع الفاتح" },
  workerDark: { src: "/shots/worker-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Clinical Worker supervising offline worker execution over local stdio IPC", altAr: "شاشة Clinical Worker في MedScale Desktop للإشراف على التنفيذ المحلي عبر stdio" },
  workerLight: { src: "/shots/worker-light.webp", width: 1440, height: 879, alt: "MedScale Desktop Clinical Worker in light mode", altAr: "شاشة Clinical Worker في MedScale Desktop بالوضع الفاتح" },
  researchDark: { src: "/shots/research-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Research OS view orchestrating Hub, Compute, R Workspace, Extensions, and Research Packs planes", altAr: "واجهة Research OS في MedScale Desktop لتنسيق مستويات الأبحاث والحوسبة وR Workspace" },
  evidenceDark: { src: "/shots/evidence-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Evidence center displaying source-linked corpus retrieval, retracted notice warnings, and SHA-256 digests", altAr: "مركز الأدلة في MedScale Desktop يعرض الاسترجاع المرتبط بالمصادر وتحذيرات الأبحاث المسحوبة" },
  evidenceLight: { src: "/shots/evidence-light.webp", width: 1440, height: 879, alt: "MedScale Desktop Evidence center in light mode", altAr: "مركز الأدلة في MedScale Desktop بالوضع الفاتح" },
  analyticsDark: { src: "/shots/analytics-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Analytics SQL workspace running read-only cohort queries over immutable local snapshots", altAr: "مساحة تحليلات SQL للقراءة فقط في MedScale Desktop على اللقطات المحلية الثابتة" },
  analyticsLight: { src: "/shots/analytics-light.webp", width: 1440, height: 879, alt: "MedScale Desktop Analytics SQL workspace in light mode", altAr: "مساحة تحليلات SQL في MedScale Desktop بالوضع الفاتح" },
  auditDark: { src: "/shots/audit-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Audit Trail displaying searchable disclosure ledgers and verifiable execution receipts", altAr: "سجل التدقيق في MedScale Desktop يعرض دفاتر الإفصاح وإيصالات التنفيذ الموثقة" },
  insightsDark: { src: "/shots/insights-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Insights matrix separating present facts, evidence gaps, conflicts, and review items", altAr: "مصفوفة الرؤى في MedScale Desktop لفصل الحقائق والفجوات والتعارضات" },
  insightsHeroDark: { src: "/shots/insights-hero-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Insights workspace overview", altAr: "نظرة عامة على مساحة عمل Insights في MedScale Desktop" },
  audioDark: { src: "/shots/audio-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Audio workbench with local Whisper transcription timeline and disk preflight status", altAr: "منصة الصوتيات في MedScale Desktop مع الخط الزمني لتفريغ Whisper وفحص القرص" },
  knowledgeDark: { src: "/shots/knowledge-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Knowledge Canvas mapping citations and unsupported claim highlights", altAr: "لوحة المعرفة في MedScale Desktop لربط الاستشهادات وإبراز الادعاءات غير المدعومة" },
  projectsDark: { src: "/shots/projects-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Projects organizer grouping local datasets, experiments, and pinned references", altAr: "منظم المشاريع في MedScale Desktop لتجميع مجموعات البيانات والتجارب والمراجع" },
  workflowsDark: { src: "/shots/workflows-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Workflows panel tracking explicit review gates and fail-closed UNKNOWN effect handling", altAr: "لوحة مسارات العمل في MedScale Desktop لتتبع بوابات المراجعة والتوقف الآمن عند UNKNOWN" },
  exportsDark: { src: "/shots/exports-dark.webp", width: 1440, height: 900, alt: "MedScale Desktop Exports panel displaying FHIR R4 loss-aware export matrix and audit links", altAr: "لوحة التصديرات في MedScale Desktop تعرض مصفوفة تطابق FHIR R4 وروابط التدقيق" },
  exportsLight: { src: "/shots/exports-light.webp", width: 1440, height: 900, alt: "MedScale Desktop Exports panel in light mode", altAr: "لوحة التصديرات في MedScale Desktop بالوضع الفاتح" },
  paletteDark: { src: "/shots/palette-dark.webp", width: 1440, height: 879, alt: "MedScale Desktop Command Palette invoked via Ctrl+K showing routes and keyboard actions", altAr: "لوحة الأوامر السريعة Ctrl+K في MedScale Desktop لعرض المسارات وإجراءات لوحة المفاتيح" },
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
      { href: "/changelog/", label: "Changelog & Releases", desc: "v0.1.0 release notes and disclosed safety boundaries" },
      { href: "/security/", label: "Security & Trust", desc: "Threat model, SBOMs, SHA-256 verification & reporting" },
      { href: "/faq/", label: "FAQ", desc: "Answers on privacy, licensing, signing & scope" },
      { href: "/about/", label: "About MedScale", desc: "Architecture philosophy, open governance & citation" },
      { href: "/community/", label: "Community", desc: "Contributors, Clinical Skills packs & discussions" },
    ],
  },
];

export const navAr: readonly NavGroup[] = [
  {
    id: "product-ar",
    label: "المنتج",
    href: "/ar/product/",
    items: [
      { href: "/ar/product/", label: "نظرة عامة على المنصة", desc: "كيف تغذي نواة Rust واحدة سطح المكتب وCLI وواجهات البرمجة" },
      { href: "/ar/product/desktop/", label: "MedScale Desktop", desc: "26 شاشة أصلية، الوضع الداكن والفاتح ولوحة أوامر Ctrl+K" },
      { href: "/ar/product/intelligence/", label: "الذكاء المحلي", desc: "7 عائلات تشغيل ومهارات Clinical Skills وعامل التنفيذ المحلي" },
      { href: "/ar/product/medagent/", label: "وكيل MedAgent", desc: "مخططات مهام محكومة وإيصالات موافقة دون إعادة محاولة صامتة" },
      { href: "/ar/product/documents/", label: "ذكاء المستندات", desc: "معالجة PDF وOffice وDICOM وتفريغ Whisper وECG وFHIR" },
      { href: "/ar/product/interoperability/", label: "التوافقية الطبية", desc: "FHIR R4 وHL7v2 وC-CDA وتصديرات تفصح عن الفقدان بوضوح" },
    ],
  },
  { id: "solutions-ar", label: "الحلول", href: "/ar/solutions/" },
  { id: "models-ar", label: "النماذج", href: "/ar/models/" },
  { id: "research-ar", label: "الأبحاث", href: "/ar/research/" },
  {
    id: "developers-ar",
    label: "المطورون",
    href: "/ar/developers/",
    items: [
      { href: "/ar/developers/", label: "مركز المطورين", desc: "اختر سطح التكامل المناسب وابدأ محلياً خلال دقائق" },
      { href: "/ar/developers/cli/", label: "مرجع CLI", desc: "52 أمراً أصلياً في Rust مع عقود JSON حتمية" },
      { href: "/ar/developers/api-mcp/", label: "API المحلي وMCP", desc: "خدمة HTTP على الحلقة المحلية و16 أداة MCP محكومة" },
      { href: "/ar/developers/sdks/", label: "حزم التطوير SDKs", desc: "Python وTypeScript وGo وWeb وSwift وKotlin وFlutter وRN" },
      { href: "/ar/benchmarks/", label: "اختبارات الأداء", desc: "قياسات زمن الاستجابة والذاكرة ودقة تفريغ Whisper" },
    ],
  },
  { id: "privacy-ar", label: "الخصوصية", href: "/ar/privacy/" },
  {
    id: "resources-ar",
    label: "الموارد",
    href: "/ar/docs/",
    items: [
      { href: "/ar/docs/", label: "التوثيق", desc: "الأدلة والمواصفات الهندسية وضوابط الإصدار والتكامل" },
      { href: "/ar/changelog/", label: "سجل الإصدارات والبوابات", desc: "ملاحظات v0.1.0 وضوابط النطاق المعلنة" },
      { href: "/ar/security/", label: "الأمان وسلسلة التوريد", desc: "نموذج التهديدات وقوائم SBOM وبصمات SHA-256 والإبلاغ" },
      { href: "/ar/faq/", label: "الأسئلة الشائعة", desc: "إجابات واضحة حول الخصوصية والترخيص والتوقيع والنطاق" },
      { href: "/ar/about/", label: "عن MedScale", desc: "فلسفة المعمارية والحوكمة المفتوحة وسلاسل النسب" },
      { href: "/ar/community/", label: "المجتمع", desc: "المساهمون وحزم المهارات السريرية والنقاشات المفتوحة" },
    ],
  },
];

export const BILINGUAL_PAIRS: Record<string, { en: string; ar: string }> = {
  "/": { en: "/", ar: "/ar/" },
  "/ar/": { en: "/", ar: "/ar/" },
  "/product/": { en: "/product/", ar: "/ar/product/" },
  "/ar/product/": { en: "/product/", ar: "/ar/product/" },
  "/product/desktop/": { en: "/product/desktop/", ar: "/ar/product/desktop/" },
  "/ar/product/desktop/": { en: "/product/desktop/", ar: "/ar/product/desktop/" },
  "/product/intelligence/": { en: "/product/intelligence/", ar: "/ar/product/intelligence/" },
  "/ar/product/intelligence/": { en: "/product/intelligence/", ar: "/ar/product/intelligence/" },
  "/product/medagent/": { en: "/product/medagent/", ar: "/ar/product/medagent/" },
  "/ar/product/medagent/": { en: "/product/medagent/", ar: "/ar/product/medagent/" },
  "/product/documents/": { en: "/product/documents/", ar: "/ar/product/documents/" },
  "/ar/product/documents/": { en: "/product/documents/", ar: "/ar/product/documents/" },
  "/product/interoperability/": { en: "/product/interoperability/", ar: "/ar/product/interoperability/" },
  "/ar/product/interoperability/": { en: "/product/interoperability/", ar: "/ar/product/interoperability/" },
  "/solutions/": { en: "/solutions/", ar: "/ar/solutions/" },
  "/ar/solutions/": { en: "/solutions/", ar: "/ar/solutions/" },
  "/models/": { en: "/models/", ar: "/ar/models/" },
  "/ar/models/": { en: "/models/", ar: "/ar/models/" },
  "/research/": { en: "/research/", ar: "/ar/research/" },
  "/ar/research/": { en: "/research/", ar: "/ar/research/" },
  "/developers/": { en: "/developers/", ar: "/ar/developers/" },
  "/ar/developers/": { en: "/developers/", ar: "/ar/developers/" },
  "/developers/cli/": { en: "/developers/cli/", ar: "/ar/developers/cli/" },
  "/ar/developers/cli/": { en: "/developers/cli/", ar: "/ar/developers/cli/" },
  "/developers/api-mcp/": { en: "/developers/api-mcp/", ar: "/ar/developers/api-mcp/" },
  "/ar/developers/api-mcp/": { en: "/developers/api-mcp/", ar: "/ar/developers/api-mcp/" },
  "/developers/sdks/": { en: "/developers/sdks/", ar: "/ar/developers/sdks/" },
  "/ar/developers/sdks/": { en: "/developers/sdks/", ar: "/ar/developers/sdks/" },
  "/privacy/": { en: "/privacy/", ar: "/ar/privacy/" },
  "/ar/privacy/": { en: "/privacy/", ar: "/ar/privacy/" },
  "/benchmarks/": { en: "/benchmarks/", ar: "/ar/benchmarks/" },
  "/ar/benchmarks/": { en: "/benchmarks/", ar: "/ar/benchmarks/" },
  "/changelog/": { en: "/changelog/", ar: "/ar/changelog/" },
  "/ar/changelog/": { en: "/changelog/", ar: "/ar/changelog/" },
  "/security/": { en: "/security/", ar: "/ar/security/" },
  "/ar/security/": { en: "/security/", ar: "/ar/security/" },
  "/faq/": { en: "/faq/", ar: "/ar/faq/" },
  "/ar/faq/": { en: "/faq/", ar: "/ar/faq/" },
  "/about/": { en: "/about/", ar: "/ar/about/" },
  "/ar/about/": { en: "/about/", ar: "/ar/about/" },
  "/docs/": { en: "/docs/", ar: "/ar/docs/" },
  "/ar/docs/": { en: "/docs/", ar: "/ar/docs/" },
  "/community/": { en: "/community/", ar: "/ar/community/" },
  "/ar/community/": { en: "/community/", ar: "/ar/community/" },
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
