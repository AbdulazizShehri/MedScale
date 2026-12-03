import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { Shot } from "@/components/Shot";
import { DocumentPipelineDemo } from "@/components/DocumentPipelineDemo";
import { pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/product/documents/",
  "ذكاء المستندات والإدخال متعدد الوسائط",
  "استخلاص وتنقيح والتحقق محلياً من ملفات PDF وOffice وصور DICOM وصوتيات Whisper وإشارات EDF+/WFDB وصيغ التبادل الصحي.",
  "ar",
);

export default function ArabicProductDocumentsPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/ar/">الرئيسية</Link>
            <span aria-hidden="true">/</span>
            <Link href="/ar/product/">المنتج</Link>
            <span aria-hidden="true">/</span>
            <span>ذكاء المستندات</span>
          </div>
          <span className="eyebrow">محرك الوسائط والكلام المتعدد المحلي</span>
          <h1 className="display display-sub">كل وسيط بيانات ضمن حدود مصرح بها بوضوح.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            يعالج <bdi dir="ltr">MedScale</bdi> المستندات النصية والجداول وترويسات <bdi dir="ltr">DICOM</bdi> وطمس
            مناطق البكسل والصوتيات المحلية والبيانات الترويسية للموجات الحيوية، مع بيان حدود ما تدعمه كل صيغة بدقة.
          </p>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">مصفوفة الوسائط</span>
              <h2 className="h2">العمليات الدقيقة والقيود الصريحة لكل صيغة ملف.</h2>
            </div>
            <p className="lede">اختر مجموعة صيغ أدناه للتحقق من المستخلصات وأدوات التنقيح وأوامر <bdi dir="ltr">CLI</bdi> المتاحة.</p>
          </div>
          <DocumentPipelineDemo locale="ar" />
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">واجهات العمل في سطح المكتب</span>
              <h2 className="h2">شاشة استقبال المستندات والخط الزمني لتفريغ Whisper الصوتي.</h2>
            </div>
            <p className="lede">
              يعمل تفريغ الصوت غير المرضي محلياً بالكامل عبر <bdi dir="ltr">Candle Whisper</bdi> مع توثيق{" "}
              <bdi dir="ltr">ConsentReceipt</bdi>.
            </p>
          </div>
          <div className="grid-2">
            <Shot shotKey="documentsDark" lightKey="documentsLight" locale="ar" label="Documents · استقبال المستندات وتوزيع FHIR" />
            <Shot shotKey="audioDark" locale="ar" label="Audio · خط تفريغ Whisper الزمني وفحص القرص" />
          </div>
          <div className="actions">
            <Link href="/ar/product/interoperability/" className="btn btn-primary">
              استكشاف التوافقية الطبية <ArrowRight />
            </Link>
          </div>
        </div>
      </section>
    </main>
  );
}
