import Link from "next/link";
import { ArrowRight, Doc, Lock, Monitor, Terminal } from "@/components/Icons";
import { PROOF } from "@/lib/proof";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/docs/",
  "التوثيق الهندسي",
  "الدليل الشامل لـ MedScale Desktop و52 أمر CLI و16 أداة MCP ونموذج الخصوصية وفهرس النماذج وحزم التطوير SDKs.",
  "ar",
);

const SITE_GUIDES_AR = [
  { href: "/ar/product/", title: "نظرة عامة على المنصة", desc: "استكشف القدرات التسع الأساسية وشاشات سطح المكتب الـ 26." },
  { href: "/ar/product/desktop/", title: "دليل MedScale Desktop", desc: "مساحات العمل، اختصارات لوحة المفاتيح، الوضعان الداكن والفاتح، وخزائن SQLCipher." },
  { href: "/ar/developers/cli/", title: "مرجع CLI (52 أمراً)", desc: "مخرجات --json الحتمية ورموز الخروج ومتغيرات الخزنة البيئية." },
  { href: "/ar/developers/api-mcp/", title: "API المحلي وخادم MCP", desc: "16 أداة MCP (قراءة مقابل ConsentReceipt) و11 نقطة HTTP محلية." },
  { href: "/ar/developers/sdks/", title: "حزم التطوير SDKs والمنصات", desc: "Python وTypeScript وGo و@medscale/kit-web وSwift وKotlin وFlutter وRN." },
  { href: "/ar/models/", title: `فهرس النماذج (${PROOF.catalogModels.toLocaleString()})`, desc: "فهرس قابل للبحث عبر 35 لغة و7 عائلات تشغيل محلية." },
  { href: "/ar/privacy/", title: "هندسة الخصوصية", desc: "سياسات HIPAA وGDPR وPDPL السعودي وعزل FSI/PDI ومخاطر k-anonymity." },
  { href: "/ar/benchmarks/", title: "اختبارات الأداء والقياسات", desc: "قياسات زمن Rust مقابل Python واستهلاك الذاكرة ودقة Whisper." },
] as const;

export default function ArabicDocsPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/ar/">الرئيسية</Link>
            <span aria-hidden="true">/</span>
            <span>التوثيق</span>
          </div>
          <span className="eyebrow">التوثيق الهندسي وأدلة المستخدم</span>
          <h1 className="display display-sub">كل دليل وعقد برمجي ومواصفة في فهرس واحد.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            تصفّح أدلة الويب التفاعلية أدناه أو انتقل مباشرة إلى مواصفات <bdi dir="ltr">Markdown</bdi> المعيارية داخل
            مستودع <bdi dir="ltr">GitHub</bdi>.
          </p>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <h2 className="h2" style={{ marginBlockEnd: "22px" }}>أدلة المنتج والمطورين على الموقع</h2>
          <div className="grid-4">
            {SITE_GUIDES_AR.map((g) => (
              <Link key={g.href} href={g.href} className="surface-card" style={{ textDecoration: "none" }}>
                <h3 className="h3 accent-blue">{g.title}</h3>
                <p className="body" style={{ fontSize: "0.86rem" }}>{g.desc}</p>
                <span className="text-link" style={{ marginBlockStart: "auto" }}>فتح الدليل <ArrowRight size={14} /></span>
              </Link>
            ))}
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <h2 className="h2" style={{ marginBlockEnd: "22px" }}>وثائق المستودع المرجعية (<bdi dir="ltr">EN</bdi>)</h2>
          <div className="grid-2">
            <a href={docs.desktopGuide} target="_blank" rel="noopener noreferrer" className="surface-card" style={{ textDecoration: "none" }}>
              <Monitor size={18} />
              <h3 className="h3" data-ltr="true">DESKTOP_USER_GUIDE.md</h3>
              <p className="body">الإعداد الأولي لمساحة العمل الاصطناعية، كلمات المرور، ورموز الاسترداد.</p>
            </a>
            <a href={docs.cli} target="_blank" rel="noopener noreferrer" className="surface-card" style={{ textDecoration: "none" }}>
              <Terminal size={18} />
              <h3 className="h3" data-ltr="true">CLI_PRODUCT_GUIDE.md</h3>
              <p className="body">تثبيت CLI، استعلامات السجلات، تصدير FHIR، ورموز خروج JSON.</p>
            </a>
            <a href={docs.privacyModel} target="_blank" rel="noopener noreferrer" className="surface-card" style={{ textDecoration: "none" }}>
              <Lock size={18} />
              <h3 className="h3" data-ltr="true">TRUST_AND_PRIVACY_MODEL.md</h3>
              <p className="body">نموذج التهديدات لـ SQLCipher واشتقاق المفاتيح وعزل الخروج الشبكي.</p>
            </a>
            <a href={docs.gates} target="_blank" rel="noopener noreferrer" className="surface-card" style={{ textDecoration: "none" }}>
              <Doc size={18} />
              <h3 className="h3" data-ltr="true">EXTERNAL_GATES.md &amp; {PROOF.specs} Specs</h3>
              <p className="body">بوابات التأهيل المفتوحة التي تحكم البيانات الحقيقية والاعتماد والتوقيع.</p>
            </a>
          </div>
        </div>
      </section>
    </main>
  );
}
