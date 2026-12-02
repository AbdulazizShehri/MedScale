import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { ModelExplorer } from "@/components/ModelExplorer";
import summaryJson from "@/generated/models-summary.json";
import type { CatalogSummary } from "@/lib/catalog";
import { PROOF } from "@/lib/proof";
import { pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/models/",
  "فهرس نماذج MedScale",
  "استعرض 2,266 نموذجاً طبياً بأسماء ومعرّفات MedScale الموحدة عبر 35 لغة مع توثيق كامل للمصدر والترخيص وحالة النماذج العربية.",
  "ar",
);

const summary = summaryJson as unknown as CatalogSummary;

export default function ArabicModelsPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/ar/">الرئيسية</Link>
            <span aria-hidden="true">/</span>
            <span>النماذج</span>
          </div>
          <span className="eyebrow">فهرس النماذج المحلي · شفافية التحقق</span>
          <h1 className="display display-sub">
            {PROOF.catalogModels.toLocaleString()} نموذجاً مفهرساً عبر {PROOF.catalogLanguages} لغة.
          </h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            يوفر الفهرس تفاصيل دقيقة لكل نموذج بين الإتاحة الوصفية وتنفيذ الأوزان الفعلي ({PROOF.catalogExecuted.toLocaleString()} نموذج
            فهرس منفذ + 4 نماذج متعددة الأنماط).
          </p>
        </div>
      </section>

      <section className="sec sec-tight">
        <div className="shell">
          <div className="notice">
            <strong>ملاحظة صريحة حول النماذج العصبية العربية الـ 13 في الفهرس</strong>
            <span>
              لا يعمل أيٌّ من النماذج العصبية العربية الـ 13 محلياً في الإصدار الحالي: اثنان منها (<bdi dir="ltr">-onnx-android</bdi>) يتجاوزان حدّ الحزم الموقّعة (<code className="mono-inline" data-ltr="true">1 GiB</code>) بحالة <code className="mono-inline" data-ltr="true">estimated_over_bound</code>، و10 بحالة <code className="mono-inline" data-ltr="true">known_unsupported</code>، ونموذج توليد بحالة <code className="mono-inline" data-ltr="true">unsupported_task</code>. بالمقابل يعمل محرك <strong style={{ color: "var(--ink)" }}>Saudi PDPL</strong> القواعدي وعزل <bdi dir="ltr">RTL FSI/PDI</bdi> والتفريغ الصوتي العربي <code className="mono-inline" data-ltr="true">Whisper ar_eg</code> محلياً اليوم.
            </span>
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">مستكشف فهرس MedScale</span>
              <h2 className="h2">ابحث باسم النموذج أو معرّف MedScale أو المهمة أو اللغة أو المصدر.</h2>
            </div>
            <p className="lede">
              اختر أي نموذج لعرض وصف القدرات، وحجم المعاملات، والمصدر والترخيص وسلسلة النسب، وأمر الفحص في CLI.
            </p>
          </div>
          <ModelExplorer summary={summary} locale="ar" />
          <div className="actions">
            <Link href="/ar/download/" className="btn btn-primary">
              تنزيل التطبيق لتشغيل النماذج <ArrowRight />
            </Link>
          </div>
        </div>
      </section>
    </main>
  );
}
