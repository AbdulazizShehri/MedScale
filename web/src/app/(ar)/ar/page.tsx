import Link from "next/link";
import { ArrowRight, GitHub } from "@/components/Icons";
import { Shot } from "@/components/Shot";
import { JsonLd } from "@/components/JsonLd";
import { AuthorityLattice } from "@/components/AuthorityLattice";
import { WorkspaceShowcase } from "@/components/WorkspaceShowcase";
import { ModelLifecycleDemo } from "@/components/ModelLifecycleDemo";
import { PrivacyArchitectureDemo } from "@/components/PrivacyArchitectureDemo";
import { DocumentPipelineDemo } from "@/components/DocumentPipelineDemo";
import { EvidenceExample } from "@/components/EvidenceExample";
import { MedAgentGovernanceFlow } from "@/components/MedAgentGovernanceFlow";
import { DeveloperWorkbench } from "@/components/DeveloperWorkbench";
import { BenchmarkCharts } from "@/components/BenchmarkCharts";
import { PROOF } from "@/lib/proof";
import { docs, github, pageMeta, siteOrigin, sponsors } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/",
  "MedScale — نظام الذكاء السريري المحلي",
  "مقياس جديد للذكاء الصحي: تطبيق سطح مكتب وأداة أوامر حرة ومفتوحة المصدر تعمل على جهازك بالخصوصية التامة وتتبّع الأدلة الموثقة.",
  "ar",
);

export default function ArabicHomePage() {
  const softwareSchema = {
    "@context": "https://schema.org",
    "@type": "SoftwareApplication",
    name: "MedScale",
    applicationCategory: "HealthApplication",
    operatingSystem: "Windows, macOS, Linux",
    softwareVersion: "0.1.0-beta.1",
    inLanguage: "ar",
    license: "https://github.com/AbdulazizShehri/MedScale/blob/main/LICENSE",
    url: `${siteOrigin.endsWith("/") ? siteOrigin.slice(0, -1) : siteOrigin}/ar/`,
    offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
  };

  return (
    <main id="main">
      <JsonLd data={softwareSchema} />

      {/* Hero */}
      <section className="hero-sec">
        <div className="shell">
          <div className="hero-split">
            <div className="stack" style={{ gap: "14px" }}>
              <div style={{ display: "flex", flexWrap: "wrap", alignItems: "center", gap: "10px" }}>
                <span className="pill pill-blue">
                  <span>
                    حر ومفتوح المصدر · لأنظمة <bdi dir="ltr">Windows</bdi> و <bdi dir="ltr">macOS</bdi> و <bdi dir="ltr">Linux</bdi>
                  </span>
                </span>
                <span className="pill pill-orange"><bdi dir="ltr">Beta v0.1.0-beta.1</bdi></span>
              </div>

              <h1 className="display">مقياس جديد للذكاء الصحي.</h1>

              <p className="lede">
                بيئة عمل متكاملة ومفتوحة المصدر للذكاء السريري تعمل محلياً بالكامل على جهازك: تحليل السجلات
                والمستندات الطبية، تشغيل النماذج المحلية، والتحقق من الأدلة مع حماية افتراضية للخصوصية ودون أي حساب
                سحابي أو اتصال إجباري.
              </p>

              <div className="actions" style={{ marginBlockStart: "6px" }}>
                <Link href="/ar/download/" className="btn btn-primary">
                  تنزيل MedScale <ArrowRight />
                </Link>
                <Link href="/ar/product/" className="btn btn-secondary">
                  استكشاف المنتج
                </Link>
                <a href={github} target="_blank" rel="noopener noreferrer" className="btn btn-ghost">
                  <GitHub size={16} /> <bdi dir="ltr">GitHub</bdi>
                </a>
              </div>

              <p className="body" style={{ fontSize: "0.84rem", color: "var(--ink-3)" }}>
                مصمم لمساحات العمل الاصطناعية والتجارب السمعية المرخصة غير المرتبطة بمرضى. غير مصرح في هذه المرحلة
                لمعالجة بيانات المرضى الفعلية أو اتخاذ القرارات السريرية.
              </p>
            </div>

            <div>
              <Shot
                shotKey="homeDark"
                lightKey="homeLight"
                locale="ar"
                label="شاشة البداية لنظام MedScale Desktop"
                eager
              />
            </div>
          </div>

          <div className="proof-row" style={{ marginBlockStart: "clamp(28px, 4vw, 44px)" }}>
            <div className="proof-item">
              <strong><bdi dir="ltr">{PROOF.catalogModels.toLocaleString()}</bdi></strong>
              <span>نموذجاً مفهرساً محلياً</span>
              <small>عبر {PROOF.catalogLanguages} لغة بينها العربية</small>
            </div>
            <div className="proof-item">
              <strong><bdi dir="ltr">{PROOF.uniqueExecutedCheckpoints.toLocaleString()}</bdi></strong>
              <span>نقطة تحقق منفذة فعلياً</span>
              <small>عبر {PROOF.runtimeFamilies} محركات تشغيل محلية</small>
            </div>
            <div className="proof-item">
              <strong><bdi dir="ltr">36 ms</bdi></strong>
              <span>زمن إقلاع أداة CLI بلغة Rust</span>
              <small>استهلاك ذاكرة <bdi dir="ltr">11.7 MB</bdi> لخادم HTTP المحلي</small>
            </div>
            <div className="proof-item">
              <strong><bdi dir="ltr">{PROOF.clinicalSkills} Skills</bdi></strong>
              <span>مهارة سريرية محمولة (<bdi dir="ltr">SKILL.md</bdi>)</span>
              <small><bdi dir="ltr">26</bdi> شاشة سطح مكتب · <bdi dir="ltr">52</bdi> أمر <bdi dir="ltr">CLI</bdi></small>
            </div>
          </div>
        </div>
      </section>

      {/* Architecture */}
      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">البنية المعمارية · نواة موحدة</span>
              <h2 className="h2">منظومة مترابطة يحكمها مسار محلي واحد بلغة Rust.</h2>
            </div>
            <p className="lede">
              سواء استخدمت واجهة سطح المكتب أم أداة الأوامر أم خادم <bdi dir="ltr">MCP</bdi>، تمر جميع العمليات عبر نواة واحدة تفرض
              التشفير ومنع الشبكة افتراضياً وتوثيق البصمات الرقمية.
            </p>
          </div>
          <AuthorityLattice locale="ar" />
        </div>
      </section>

      {/* Interactive Product Exploration */}
      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">برنامج سطح المكتب الحقيقي · الوضع الداكن والفاتح</span>
              <h2 className="h2">اثنتا عشرة شاشة سريرية وخصوصية وبحثية في تطبيق أصلي واحد.</h2>
            </div>
            <p className="lede">
              استكشف لقطات حقيقية من بناء <bdi dir="ltr">v0.1.0-beta.1</bdi> الموثق على عينات اصطناعية — مع تبديل فوري بين
              الوضعين الداكن والفاتح.
            </p>
          </div>
          <WorkspaceShowcase locale="ar" />
        </div>
      </section>

      {/* Local Intelligence */}
      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">الذكاء المحلي · <bdi dir="ltr">7</bdi> محركات تشغيل</span>
              <h2 className="h2">توصية العتاد، التحقق الرقمي، وتشغيل النماذج دون إنترنت.</h2>
            </div>
            <p className="lede">
              يفحص النظام توافق الذاكرة وبصمة <bdi dir="ltr">SHA-256</bdi> قبل القبول، ويُظهر بوضوح النماذج التي تتجاوز سقف <bdi dir="ltr">1 GiB</bdi> دون ادعاء تشغيلها.
            </p>
          </div>
          <ModelLifecycleDemo locale="ar" />
          <div className="actions">
            <Link href="/ar/models/" className="btn btn-primary">
              تصفّح فهرس النماذج ({PROOF.catalogModels.toLocaleString()}) <ArrowRight />
            </Link>
            <Link href="/ar/product/intelligence/" className="btn btn-secondary">
              استكشف الذكاء المحلي والمهارات
            </Link>
          </div>
        </div>
      </section>

      {/* Privacy & Arabic PDPL Spotlight */}
      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">الخصوصية وحماية البيانات السعودية والشرق أوسطية</span>
              <h2 className="h2">إخفاء الهوية وفق نظام PDPL وحماية اتجاه النص العربي RTL.</h2>
            </div>
            <p className="lede">
              يعزل MedScale النصوص ثنائية الاتجاه (العربية والإنجليزية) باستخدام علامات <bdi dir="ltr">Unicode FSI/PDI</bdi> حتى لا تتشوه
              التواريخ والأرقام عند إخفاء المعرفات، مع حساب فوري لمخاطر إعادة التحديد <bdi dir="ltr">K-anonymity</bdi>.
            </p>
          </div>
          <div className="grid-2" style={{ alignItems: "start" }}>
            <PrivacyArchitectureDemo locale="ar" />
            <Shot
              shotKey="privacyDark"
              lightKey="privacyLight"
              locale="ar"
              label="Privacy Studio · تجربة سياسة PDPL وحساب المخاطر"
            />
          </div>
          <div className="actions">
            <Link href="/ar/privacy/" className="btn btn-secondary">
              تفاصيل معمارية الخصوصية <ArrowRight />
            </Link>
          </div>
        </div>
      </section>

      {/* Document Intelligence */}
      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">ذكاء المستندات والوسائط المتعددة</span>
              <h2 className="h2">المستندات، التصوير الطبي، الصوت المحلي، وإشارات القلب.</h2>
            </div>
            <p className="lede">
              يفصل النظام بوضوح بين قدرات كل صيغة طبية وحدودها الفعلية دون تعميم مبالغ فيه.
            </p>
          </div>
          <DocumentPipelineDemo locale="ar" />
          <div className="actions">
            <Link href="/ar/product/documents/" className="btn btn-secondary">
              مصفوفة المستندات والوسائط <ArrowRight />
            </Link>
            <Link href="/ar/product/interoperability/" className="btn btn-secondary">
              التوافقية مع FHIR R4 والمعايير الطبية
            </Link>
          </div>
        </div>
      </section>

      {/* Evidence & MedAgent */}
      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">الأدلة أولاً. التنفيذ ثانياً.</span>
              <h2 className="h2">الادعاءات المتعارضة والأبحاث المسحوبة تبقى ظاهرة دائماً.</h2>
            </div>
            <p className="lede">
              لا يدمج النظام الأدلة المتضاربة بصمت، ولا يرفع مكانة أي مصدر مسحوب دون مراجعة بشرية صريحة.
            </p>
          </div>
          <div className="stack" style={{ gap: "28px" }}>
            <EvidenceExample locale="ar" />
            <div className="grid-2">
              <Shot shotKey="evidenceDark" lightKey="evidenceLight" locale="ar" defaultSurface="light" label="Evidence Workspace · فحص السحب العلمي والبصمات" />
              <Shot shotKey="researchDark" locale="ar" label="Research OS · 8 مستويات حوسبة وتحليلات محلية" />
            </div>
            <MedAgentGovernanceFlow locale="ar" />
          </div>
          <div className="actions">
            <Link href="/ar/research/" className="btn btn-primary">
              استكشف بيئة الأبحاث <ArrowRight />
            </Link>
            <Link href="/ar/solutions/" className="btn btn-secondary">
              الحلول حسب التخصص
            </Link>
            <Link href="/ar/product/medagent/" className="btn btn-secondary">
              حوكمة وكيل MedAgent
            </Link>
          </div>
        </div>
      </section>

      {/* Developers */}
      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">المطورون وحزم المنصات المتعددة</span>
              <h2 className="h2">طوّر عبر CLI الأصلي وHTTP المحلي وأدوات MCP أو سبع لغات برمجة.</h2>
            </div>
            <p className="lede">
              سواء في نصوص Python أم عملاء Go/TypeScript أم أدوات MCP الـ 16 أم ONNX في المتصفح والهواتف — كل سطح يتبع عقداً واحداً.
            </p>
          </div>
          <DeveloperWorkbench locale="ar" />
          <div className="actions">
            <Link href="/ar/developers/" className="btn btn-primary">
              مركز المطورين <ArrowRight />
            </Link>
            <Link href="/ar/developers/cli/" className="btn btn-secondary">
              مرجع 52 أمراً في CLI
            </Link>
            <Link href="/ar/developers/api-mcp/" className="btn btn-secondary">
              API المحلي وMCP
            </Link>
            <Link href="/ar/developers/sdks/" className="btn btn-secondary">
              جميع حزم SDKs
            </Link>
          </div>
        </div>
      </section>

      {/* Benchmarks */}
      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">قياسات الأداء الهندسية</span>
              <h2 className="h2">أداء Rust المحلي وبصمة الذاكرة ونتائج Whisper المقاسة.</h2>
            </div>
            <p className="lede">
              قياسات مستخرجة مباشرة من وثائق الاختبار المعياري <bdi dir="ltr">BENCHMARKS.md</bdi> وبوابات التحقق المعلنة.
            </p>
          </div>
          <BenchmarkCharts locale="ar" />
          <div className="actions">
            <Link href="/ar/benchmarks/" className="btn btn-secondary">
              المنهجية وأوامر إعادة الإنتاج <ArrowRight />
            </Link>
          </div>
        </div>
      </section>

      {/* Closing Band */}
      <section className="sec band">
        <div className="shell">
          <div className="band-split">
            <div className="stack">
              <span className="eyebrow"><bdi dir="ltr">Engineering Beta · v0.1.0-beta.1</bdi></span>
              <h2 className="h2">ابدأ التجربة المحلية على جهازك مجاناً وبشفافية كاملة.</h2>
              <p className="lede">
                تُنشر جميع الملفات من مسارات إصدار غير قابلة للتعديل مع قوائم <bdi dir="ltr">CycloneDX SBOM</bdi>{" "}
                وإشعارات الطرف الثالث وبصمات <bdi dir="ltr">SHA-256</bdi> لأنظمة <bdi dir="ltr">Windows</bdi> و
                <bdi dir="ltr">macOS</bdi> و<bdi dir="ltr">Linux</bdi>.
              </p>
              <div className="actions" style={{ marginBlockStart: 0 }}>
                <Link href="/ar/download/" className="btn btn-primary">
                  تنزيل النسخة الموثقة <ArrowRight />
                </Link>
                <Link href="/ar/changelog/" className="btn btn-secondary">
                  ملاحظات الإصدار والبوابات
                </Link>
              </div>
            </div>
            <div className="surface-card">
              <strong style={{ color: "var(--ink)" }}>الملفات المتوفرة (13 حزمة تثبيت وتشغيل)</strong>
              <ul className="factList">
                <li>حزمة تثبيت Windows NSIS (.exe) ونسخة Portable ZIP</li>
                <li>صور macOS لمعالجات Apple Silicon وIntel (.dmg)</li>
                <li>حزم Linux x64 وARM64 بصيغ (.deb وAppImage)</li>
                <li>أرشيفات CLI المستقلة لخمس بيئات معمارية</li>
              </ul>
            </div>
          </div>
        </div>
      </section>

      {/* Open Governance & Community */}
      <section className="sec sec-tight">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">مصدر مفتوح · <bdi dir="ltr">Apache-2.0</bdi></span>
              <h2 className="h2">حوكمة شفافة وهندسة قابلة لإعادة التحقق وتعاون مفتوح.</h2>
            </div>
            <div className="stack">
              <p className="body">
                افحص جميع المواصفات التقنية الـ {PROOF.specs} وأكثر من {PROOF.rustTestsFloor}+ اختبار Rust ناجح وبوابات
                التأهيل المفتوحة في المستودع العام.
              </p>
              <div className="actions" style={{ marginBlockStart: "4px" }}>
                <Link href="/ar/community/" className="btn btn-secondary">
                  المجتمع والمساهمة
                </Link>
                <Link href="/ar/security/" className="btn btn-secondary">
                  الأمان وسلسلة التوريد
                </Link>
                <a href={docs.readme} target="_blank" rel="noopener noreferrer" className="btn btn-ghost">
                  <bdi dir="ltr">README</bdi>
                </a>
                <a href={sponsors} target="_blank" rel="noopener noreferrer" className="btn btn-ghost">
                  الرعاية والدعم
                </a>
              </div>
            </div>
          </div>
        </div>
      </section>
    </main>
  );
}
