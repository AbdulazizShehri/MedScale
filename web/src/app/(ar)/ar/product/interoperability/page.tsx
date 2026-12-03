import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { Shot } from "@/components/Shot";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/product/interoperability/",
  "التوافقية الصحية والمعايير الطبية",
  "حزم FHIR R4 وHL7v2 وC-CDA وOMOP CDM وDICOM PS3.15 وتطبيع وحدات UCUM وإفصاحات التصدير الدقيقة دون إسقاط صامت للحقول.",
  "ar",
);

const INTEROP_MATRIX_AR = [
  { standard: "FHIR R4 JSON", scope: "استقبال Patient وCondition وMedicationRequest وObservation + تصدير واعٍ للفقدان وأداة $de-identify", honesty: "مصفوفة دعم محددة موثقة لكل حقل مع تنبيه صريح عند حذف أي حقل غير مدعوم" },
  { standard: "HL7 v2.x", scope: "تحليل رسائل ADT وORU وMDM وORM المفصولة عمودياً إلى مقاطع مهيكلة ونصوص OBX-5 / NTE-3", honesty: "محلل محلي حتمي دون خادم مقبس MLLP يعمل في الخلفية" },
  { standard: "C-CDA / CCD XML", scope: "استخلاص السرد النصي للأقسام المرمزة بمعايير LOINC والبنود السريرية المهيكلة", honesty: "قراءة واستخلاص وتحويلات إخفاء الهوية على ملفات محلية فقط" },
  { standard: "DICOM Part 10 / SR", scope: "تنقيح ترويسات PS3.15، استبدال المعرفات بـ HMAC، وطمس تراكبات البكسل", honesty: "منقي خصوصية للبيانات، وليس محطة تصوير تشخيصية سريرية" },
  { standard: "UCUM Clinical Units", scope: "محلل وحدات تركيبي ومقارنة قيم مخبرية تراعي نوع المادة المقاسة", honesty: "ينبّه عند عدم قابلية مقارنة الوحدات بدلاً من التخمين" },
  { standard: "OMOP CDM & X12", scope: "تحويلات توافقية وتنقيح خصوصية على مسارات التبادل", honesty: "تحويلات دفعية محلية عبر أمر medscale interop" },
] as const;

export default function ArabicProductInteropPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/ar/">الرئيسية</Link>
            <span aria-hidden="true">/</span>
            <Link href="/ar/product/">المنتج</Link>
            <span aria-hidden="true">/</span>
            <span>التوافقية الطبية</span>
          </div>
          <span className="eyebrow"><bdi dir="ltr">FHIR R4 · HL7v2 · C-CDA · DICOM · UCUM</bdi></span>
          <h1 className="display display-sub">توافقية صحية تفصح عن كل حقل مفقود صراحة.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            غالباً ما تُسقط أدوات التبادل الصحي التقليدية الحقول غير المطابقة بصمت. يدقق <bdi dir="ltr">MedScale</bdi>{" "}
            كل عملية تصدير مع إفصاح فقدان صريح وسجل غرض ببصمة <bdi dir="ltr">SHA-256</bdi>.
          </p>
          <div className="actions">
            <Link href="/ar/download/" className="btn btn-primary">
              تنزيل CLI وسطح المكتب <ArrowRight />
            </Link>
            <a href={docs.cli} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              مرجع FHIR وCLI (<bdi dir="ltr">EN</bdi>)
            </a>
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">مصفوفة الصيغ المتحققة</span>
              <h2 className="h2">المعايير الصحية المدعومة وحدود النطاق الصريحة.</h2>
            </div>
            <p className="lede">راجع حدود الدعم الدقيقة قبل بناء مسارات الأبحاث والاختبارات المحلية.</p>
          </div>
          <div className="table-wrap">
            <table className="spec-table">
              <thead>
                <tr>
                  <th>المعيار</th>
                  <th>القدرات المحلية المتحققة</th>
                  <th>عدم الادعاء الصريح / الحد</th>
                </tr>
              </thead>
              <tbody>
                {INTEROP_MATRIX_AR.map((row) => (
                  <tr key={row.standard}>
                    <td><strong className="mono" data-ltr="true" style={{ color: "var(--ink)" }}>{row.standard}</strong></td>
                    <td>{row.scope}</td>
                    <td>{row.honesty}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">تصديرات سطح المكتب وسجل التدقيق</span>
              <h2 className="h2">دقة الحقول وسجلات الإفصاح التشفيرية.</h2>
            </div>
            <p className="lede">يكتب كل تصدير <bdi dir="ltr">FHIR</bdi> قيداً غير قابل للتغيير في سجل التدقيق قبل خروجه من الخزنة.</p>
          </div>
          <div className="grid-2">
            <Shot shotKey="exportsDark" lightKey="exportsLight" locale="ar" label="Exports · مصفوفة تطابق حقول FHIR R4" />
            <Shot shotKey="auditDark" locale="ar" label="Audit Trail · دفتر إفصاحات التصدير الموثق بالبصمة" />
          </div>
        </div>
      </section>
    </main>
  );
}
