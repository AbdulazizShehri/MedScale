import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { DeveloperWorkbench } from "@/components/DeveloperWorkbench";
import { PROOF } from "@/lib/proof";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/developers/sdks/",
  "حزم التطوير SDKs والمنصات المتعددة",
  "ادمج MedScale من Python وTypeScript وGo (stdlib) و@medscale/kit-web وSwift وKotlin Android وFlutter وReact Native وClinical Skills.",
  "ar",
);

const PACKAGES_AR = [
  { name: "حزمة Python للأدلة السريرية", dir: "integrations/clinical-evidence-python", href: docs.python, summary: "إخفاء الهوية، استخراج الكيانات NER، إعادة الهوية، جسر العامل المحلي ودعم 74 مهارة." },
  { name: "حزمة TypeScript SDK (@medscale/sdk)", dir: "integrations/medscale-sdk-ts", href: docs.tsSdk, summary: "عميل GovernedWorkflowClient بأنواع صارمة وفحوصات القبول المسبق واستطلاع الحالة." },
  { name: "حزمة الويب وNode ONNX (@medscale/kit-web)", dir: "integrations/medscale-kit-web", href: docs.webKit, summary: "تشغيل نماذج ONNX المثبتة (INT8 ~70 ميجابايت وFP16/FP32) داخل المتصفح أو Node.js دون اتصال بعد التحميل." },
  { name: "عميل Go (مكتبة قياسية فقط)", dir: "integrations/medscale-sdk-go", href: docs.goSdk, summary: "عميل Go خالٍ من التبعيات الخارجية مبني على net/http مع فرض HTTPS خارج الحلقة المحلية." },
  { name: "حزم الأجهزة المحمولة المتعددة", dir: "integrations/medscale-cross-platform", href: docs.mobileKits, summary: "عينات مشتركة واختبارات تطابق موحدة عبر Swift iOS وAndroid Kotlin NNAPI وFlutter وReact Native." },
  { name: `المهارات السريرية (${PROOF.clinicalSkills} وحدة SKILL.md)`, dir: "integrations/medscale-skills", href: docs.skills, summary: "وحدات إرشاد جاهزة لوكلاء الذكاء متوافقة مع Desktop Studio وClaude Code وCodex وOpenCode." },
] as const;

export default function ArabicDevelopersSdksPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/ar/">الرئيسية</Link>
            <span aria-hidden="true">/</span>
            <Link href="/ar/developers/">المطورون</Link>
            <span aria-hidden="true">/</span>
            <span>حزم <bdi dir="ltr">SDKs</bdi> والمنصات</span>
          </div>
          <span className="eyebrow"><bdi dir="ltr">SDKs · Web ONNX · Mobile Kits</bdi></span>
          <h1 className="display display-sub">كل بيئة برمجية رئيسية مربوطة بمعيار تحقق واحد.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            عقود نماذج موحدة، وعينات اختبار اصطناعية متطابقة، ودلالات موحدة للموافقة والخصوصية عبر الخادم والمتصفح وCLI
            وتطبيقات الأجهزة المحمولة.
          </p>
          <div className="actions">
            <Link href="/ar/download/" className="btn btn-primary">
              تنزيل CLI وسطح المكتب <ArrowRight />
            </Link>
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">دليل الحزم البرمجية</span>
              <h2 className="h2">روابط مباشرة لكل حزمة SDK نشطة داخل المستودع الموحد.</h2>
            </div>
            <p className="lede">حزم مساحة عمل مفتوحة المصدر برخصة Apache-2.0 مدمجة مباشرة تحت <code className="mono-inline" data-ltr="true">integrations/</code>.</p>
          </div>
          <div className="grid-2">
            {PACKAGES_AR.map((p) => (
              <a key={p.dir} href={p.href} target="_blank" rel="noopener noreferrer" className="surface-card" style={{ textDecoration: "none" }}>
                <span className="mono accent-blue" style={{ fontSize: "0.78rem" }} data-ltr="true">{p.dir}</span>
                <h3 className="h3">{p.name}</h3>
                <p className="body">{p.summary}</p>
                <span className="text-link">عرض الشيفرة وملف README (<bdi dir="ltr">GitHub</bdi>)</span>
              </a>
            ))}
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">أمثلة برمجية</span>
              <h2 className="h2">جرّب أي لسان برمجي تفاعلياً.</h2>
            </div>
            <p className="lede">بدّل الألسنة لمقارنة واجهات البرمجة عبر Python وTypeScript وWeb ONNX وGo وMCP وFlutter.</p>
          </div>
          <DeveloperWorkbench locale="ar" />
        </div>
      </section>
    </main>
  );
}
