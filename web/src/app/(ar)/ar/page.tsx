import Link from "next/link";
import { ArrowRight, GitHub } from "@/components/Icons";
import { Shot } from "@/components/Shot";
import { JsonLd } from "@/components/JsonLd";
import { AuthorityLattice } from "@/components/AuthorityLattice";
import { ModelLifecycleDemo } from "@/components/ModelLifecycleDemo";
import { PrivacyArchitectureDemo } from "@/components/PrivacyArchitectureDemo";
import { DocumentPipelineDemo } from "@/components/DocumentPipelineDemo";
import { EvidenceExample } from "@/components/EvidenceExample";
import { MedAgentGovernanceFlow } from "@/components/MedAgentGovernanceFlow";
import { BenchmarkCharts } from "@/components/BenchmarkCharts";
import { PROOF } from "@/lib/proof";
import { github, pageMeta, siteOrigin } from "@/lib/site";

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
                label="شاشة البداية لنظام MedScale Desktop"
                toggleLabels={{ prefix: "لقطة حقيقية", dark: "داكن", light: "فاتح" }}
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
              label="Privacy Studio · تجربة PDPL العربية وحساب المخاطر"
              toggleLabels={{ prefix: "لقطة حقيقية", dark: "داكن", light: "فاتح" }}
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
            <MedAgentGovernanceFlow locale="ar" />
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
        </div>
      </section>

      {/* Closing Band */}
      <section className="sec band">
        <div className="shell">
          <div className="section-head split" style={{ marginBlockEnd: 0 }}>
            <div>
              <span className="eyebrow"><bdi dir="ltr">Engineering Beta · v0.1.0-beta.1</bdi></span>
              <h2 className="h2">ابدأ التجربة المحلية على جهازك مجاناً وبشفافية كاملة.</h2>
            </div>
            <div className="actions" style={{ marginBlockStart: 0 }}>
              <Link href="/ar/download/" className="btn btn-primary">
                تنزيل النسخة الموثقة <ArrowRight />
              </Link>
              <Link href="/ar/models/" className="btn btn-secondary">
                استعراض فهرس النماذج ({PROOF.catalogModels.toLocaleString()})
              </Link>
            </div>
          </div>
        </div>
      </section>
    </main>
  );
}
