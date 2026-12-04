import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { JsonLd } from "@/components/JsonLd";
import { pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/faq/",
  "الأسئلة الشائعة",
  "إجابات واضحة حول ترخيص MedScale، ضمانات الخصوصية دون اتصال، حدود الإصدار التجريبي الهندسي، تنبيهات أنظمة التشغيل وتوافق النماذج.",
  "ar",
);

const FAQS_AR = [
  {
    q: "ما هو MedScale، وهل استخدامه مجاني؟",
    a: "MedScale نظام تشغيل مفتوح المصدر للذكاء السريري برخصة Apache-2.0، يجمع تطبيق سطح مكتب وأداة CLI أصلية بلغة Rust وخادم API/MCP محلياً وحزم تطوير SDKs. لا توجد رسوم اشتراك أو حسابات إجبارية أو حدود استخدام.",
  },
  {
    q: "هل يرسل MedScale الملاحظات أو المستندات أو الاستعلامات إلى خوادم سحابية؟",
    a: "لا. الاتصالات الشبكية الصادرة محجوبة افتراضياً داخل نواة Rust. تشغيل النماذج والتخزين المشفر SQLCipher وتنقيح PDF/DICOM وتفريغ Whisper وتحليلات SQL تتم محلياً على جهازك. لا يحدث اتصال خارجي إلا عند موافقتك الصريحة أو اختيارك تنزيل نموذج مثبت البصمة.",
  },
  {
    q: "هل يمكنني استخدام MedScale v0.1.0-beta.1 على بيانات مستشفى حية أو سجلات مرضى حقيقية (PHI)؟",
    a: "لا. كما هو موضح في ملاحظات الإصدار وملف EXTERNAL_GATES.md، فإن v0.1.0-beta.1 إصدار هندسي تجريبي مخصص لمساحات العمل الاصطناعية والصوت المرخص غير المرتبط بمرضى وأبحاث الخصوصية والتقييم. استخدام بيانات المرضى الفعلية واتخاذ القرارات السريرية غير مصرح بهما.",
  },
  {
    q: "لماذا يعرض Windows SmartScreen أو macOS Gatekeeper تنبيهاً عند التثبيت؟",
    a: "لا يزال التوقيع التجاري بشهادات EV وApple Developer ID قيد المتابعة كبوابة تأهيل خارجية مفتوحة لإصدارات البيتا. في الأثناء، تحمل صور macOS توقيعاً محلياً ad-hoc، وتُرفق كل حزمة ببصمات SHA-256 وقوائم CycloneDX SBOM للتحقق على GitHub Releases.",
  },
  {
    q: "هل جميع النماذج الـ 2,266 في الفهرس قابلة للتشغيل الفوري محلياً؟",
    a: "من بين 2,266 مدخلاً في الفهرس، يحمل 1,473 نموذجاً مفهرساً إضافةً إلى 4 نقاط فحص خارجية (1,477 نموذجاً فريداً عبر 7 عائلات تشغيل) إيصالات تنفيذ موثقة. كما يتجاوز 262 نموذجاً حد الحزمة الحالي البالغ 1 جيجابايت ويحمل 28 نموذجاً معرّفات تجزئة معطوبة من المصدر — ويعرض MedScale هذه الحالات بصراحة كاملة.",
  },
  {
    q: "ما اللغات وصيغ الملفات الطبية المدعومة؟",
    a: "يمتد الفهرس عبر 35 لغة من بينها العربية والإنجليزية والفرنسية والألمانية والإسبانية والإيطالية والهولندية والهندية والبرتغالية والتيلجو والتركية. وتدعم المستخلصات وأدوات التنقيح المحلية PDF وOffice وCSV/HTML/Markdown وFHIR R4 وHL7v2 وC-CDA وDICOM Part 10/PS3.15 وصوتيات WAV/MP3 وترويسات EDF+/WFDB.",
  },
] as const;

export default function ArabicFaqPage() {
  const faqSchema = {
    "@context": "https://schema.org",
    "@type": "FAQPage",
    inLanguage: "ar",
    mainEntity: FAQS_AR.map((item) => ({
      "@type": "Question",
      name: item.q,
      acceptedAnswer: { "@type": "Answer", text: item.a },
    })),
  };

  return (
    <main id="main">
      <JsonLd data={faqSchema} />
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/ar/">الرئيسية</Link>
            <span aria-hidden="true">/</span>
            <span>الأسئلة الشائعة</span>
          </div>
          <span className="eyebrow">إجابات مباشرة · بلغة واضحة</span>
          <h1 className="display display-sub">إجابات دقيقة حول النطاق والخصوصية والنماذج والتثبيت.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            كل ما يسأل عنه الباحثون والطلبة ومراجعو الأمان قبل تشغيل <bdi dir="ltr">MedScale</bdi> محلياً.
          </p>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <h2 className="h2" style={{ marginBlockEnd: "22px" }}>الأسئلة المتكررة</h2>
          <div>
            {FAQS_AR.map((item) => (
              <details key={item.q} className="disclosure" open>
                <summary>{item.q}</summary>
                <div className="disclosure-body">{item.a}</div>
              </details>
            ))}
          </div>
          <div className="actions">
            <Link href="/ar/download/" className="btn btn-primary">
              تنزيل <bdi dir="ltr">v0.1.0-beta.1</bdi> <ArrowRight />
            </Link>
            <Link href="/ar/docs/" className="btn btn-secondary">
              بوابة التوثيق
            </Link>
          </div>
        </div>
      </section>
    </main>
  );
}
