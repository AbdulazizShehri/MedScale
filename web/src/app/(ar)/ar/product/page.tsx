import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { Shot } from "@/components/Shot";
import { CapabilityExplorer } from "@/components/CapabilityExplorer";
import { DocumentPipelineDemo } from "@/components/DocumentPipelineDemo";
import { PROOF } from "@/lib/proof";
import { pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/product/",
  "نظرة عامة على المنتج",
  "استكشف تطبيق سطح المكتب MedScale، الذكاء المحلي، حوكمة MedAgent، ذكاء المستندات والتوافقية مع FHIR R4 وDICOM.",
  "ar",
);

const AREAS = [
  { href: "/ar/product/desktop/", title: "تطبيق سطح المكتب (26 شاشة)", desc: "بيئة عمل أصلية بالوضع الداكن والفاتح، بحث سريع Ctrl+K، وخزنة SQLCipher محلية." },
  { href: "/ar/product/intelligence/", title: "الذكاء المحلي والمهارات (74 مهارة)", desc: "تشغيل النماذج دون إنترنت عبر ONNX و Candle و MLX و Whisper مع مهارات Clinical Skills." },
  { href: "/ar/product/medagent/", title: "حوكمة الوكلاء MedAgent", desc: "مهام موثقة بموافقات HMAC ConsentReceipt وتوقف آمن عند حالة UNKNOWN." },
  { href: "/ar/product/documents/", title: "ذكاء المستندات والصوتيات", desc: "استخلاص النصوص، تنقيح ملفات DICOM PS3.15، تفريغ الصوت المحلي، وقراءة بيانات FHIR و HL7v2." },
  { href: "/ar/product/interoperability/", title: "التوافقية الطبية والمعايير FHIR", desc: "تبادل FHIR R4 وHL7v2 وC-CDA ووحدات UCUM مع إفصاح صريح عن الحقول المفقودة." },
  { href: "/ar/developers/", title: "أداة CLI و MCP والمطورون", desc: "52 أمراً في الطرفية، خادم HTTP محلي (127.0.0.1)، و16 أداة MCP جاهزة للوكلاء البرمجيين." },
] as const;

export default function ArabicProductPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/ar/">الرئيسية</Link>
            <span aria-hidden="true">/</span>
            <span>المنتج</span>
          </div>
          <span className="eyebrow">منظومة MedScale الكاملة</span>
          <h1 className="display display-sub">نظام عمل واحد يجمع السريرية والخصوصية والأبحاث محلياً.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            يعمل MedScale انطلاقاً من نواة واحدة مكتوبة بلغة Rust تضمن سلامة التنفيذ في المساحات الاصطناعية والصوت المرخص
            غير المرتبط بمرضى مع موافقة المستخدم، مع بقاء استخدام بيانات المرضى الفعلية والقرارات السريرية غير مصرح بهما
            خلال المرحلة التجريبية.
          </p>
          <div className="actions">
            <Link href="/ar/download/" className="btn btn-primary">
              تنزيل <bdi dir="ltr">v0.1.0-beta.1</bdi> <ArrowRight />
            </Link>
            <Link href="/ar/product/desktop/" className="btn btn-secondary">
              تطبيق سطح المكتب (26 شاشة)
            </Link>
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <h2 className="h2" style={{ marginBlockEnd: "22px" }}>المكوّنات الرئيسية في الإصدار الحالي</h2>
          <div className="grid-3">
            {AREAS.map((a) => (
              <Link key={a.href} href={a.href} className="surface-card" style={{ textDecoration: "none" }}>
                <h3 className="h3">{a.title}</h3>
                <p className="body">{a.desc}</p>
                <span className="text-link" style={{ marginBlockStart: "auto", paddingBlockStart: "6px" }}>
                  استكشاف القسم <ArrowRight size={14} />
                </span>
              </Link>
            ))}
          </div>
          <div style={{ marginBlockStart: "32px" }}>
            <CapabilityExplorer locale="ar" />
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">ذكاء المستندات والوسائط</span>
              <h2 className="h2">الصيغ المدعومة وحدود كل صيغة بشفافية.</h2>
            </div>
            <p className="lede">تدعم كل صيغة عمليات محلية محددة دون ادعاء تكافؤ غير متحقق.</p>
          </div>
          <DocumentPipelineDemo locale="ar" />
          <div className="grid-2" style={{ marginBlockStart: "24px" }}>
            <Shot
              shotKey="patientsDark"
              lightKey="patientsLight"
              locale="ar"
              label="شاشة السجلات والخط الزمني"
            />
            <Shot
              shotKey="medagentDark"
              lightKey="medagentLight"
              locale="ar"
              label="منصة حوكمة الوكلاء MedAgent"
            />
          </div>
        </div>
      </section>

      <section className="sec band">
        <div className="shell">
          <div className="section-head split" style={{ marginBlockEnd: 0 }}>
            <div>
              <span className="eyebrow">فهرس النماذج</span>
              <h2 className="h2">{PROOF.catalogModels.toLocaleString()} نموذجاً مفهرساً في بيئة آمنة دون اتصال.</h2>
            </div>
            <div className="actions" style={{ marginBlockStart: 0 }}>
              <Link href="/ar/models/" className="btn btn-primary">
                تصفّح النماذج <ArrowRight />
              </Link>
              <Link href="/ar/privacy/" className="btn btn-secondary">
                معمارية الخصوصية
              </Link>
            </div>
          </div>
        </div>
      </section>
    </main>
  );
}
