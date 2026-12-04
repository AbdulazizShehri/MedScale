import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { Shot } from "@/components/Shot";
import { ModelExplorer } from "@/components/ModelExplorer";
import summaryJson from "@/generated/models-summary.json";
import type { CatalogSummary } from "@/lib/catalog";
import { PROOF } from "@/lib/proof";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/models/",
  "فهرس نماذج MedScale",
  "استعرض 2,266 نموذجاً طبياً بأسماء ومعرّفات MedScale الموحدة عبر 35 لغة مع توثيق كامل للمصدر والترخيص وحالة النماذج العربية.",
  "ar",
);

const summary = summaryJson as unknown as CatalogSummary;
const expCount = (k: string) => summary.byExpectation.find(([key]) => key === k)?.[1] ?? 0;
const rtCount = (k: string) => summary.byRuntime.find(([key]) => key === k)?.[1] ?? 0;
const estimatedOverBound = expCount("estimated_over_bound");

export default function ArabicModelsPage() {
  return (
    <main id="main">
      <section className="page-hero" style={{ paddingBlockEnd: "20px" }}>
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
            يميّز كل سجل بين الإتاحة الوصفية ({PROOF.catalogDiscoverable.toLocaleString()} نموذجاً برخص{" "}
            <bdi dir="ltr">Apache-2.0/MIT</bdi> مقابل {PROOF.catalogRightsPending} قيد مراجعة الحقوق)، وإيصالات تنفيذ
            الأوزان ({PROOF.catalogExecuted.toLocaleString()} نموذج فهرس + 4 نقاط فحص خارجية عبر{" "}
            {PROOF.runtimeFamilies} عائلات تشغيل)، وسقف حجم الحزمة البالغ <bdi dir="ltr">1 GiB</bdi>. النماذج
            المعتمدة سريرياً: <bdi dir="ltr">{PROOF.clinicallyValidated}</bdi>.
          </p>
          <div className="actions">
            <Link href="/ar/download/" className="btn btn-primary">
              تنزيل التطبيق وCLI <ArrowRight />
            </Link>
            <a href={docs.catalogSource} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              مواصفة مصادر النماذج (<bdi dir="ltr">EN</bdi>)
            </a>
          </div>
        </div>
      </section>

      <section className="sec sec-tight">
        <div className="shell">
          <div className="proof-row" style={{ marginBlockEnd: "20px" }}>
            <div className="proof-item">
              <strong><bdi dir="ltr">{summary.totalModels.toLocaleString()}</bdi></strong>
              <span>نموذجاً مثبتاً في الفهرس</span>
              <small>{summary.familiesCount} عائلات · {summary.languagesCount} لغة</small>
            </div>
            <div className="proof-item">
              <strong><bdi dir="ltr">{summary.executedCatalogCount.toLocaleString()}</bdi></strong>
              <span>نموذج فهرس منفذ محلياً</span>
              <small dir="ltr">
                tract ONNX ({rtCount("tract_onnx")}) · Safetensors ({rtCount("candle_safetensors")}) · MLX ({rtCount("candle_mlx")}) · GLiNER ({rtCount("candle_gliner")})
              </small>
            </div>
            <div className="proof-item">
              <strong><bdi dir="ltr">{PROOF.executionReceipts.toLocaleString()}</bdi></strong>
              <span>إيصال تشغيل متعدد العائلات</span>
              <small>+ Whisper ASR وT5 Seq2Seq ومصنّف التسلسل وGGUF</small>
            </div>
            <div className="proof-item">
              <strong><bdi dir="ltr">{summary.measuredOverBoundCount} + {estimatedOverBound}</bdi></strong>
              <span>تتجاوز حد الحزمة <bdi dir="ltr">1 GiB</bdi></span>
              <small>{summary.measuredOverBoundCount} مقاسة + {estimatedOverBound} تقديرية؛ {summary.defectiveExportCount} معرّفاً معطوباً</small>
            </div>
          </div>

          <div className="notice">
            <strong>ملاحظة صريحة حول النماذج العصبية العربية الـ 13 في الفهرس</strong>
            <span>
              لا يعمل أيٌّ من النماذج العصبية العربية الـ 13 محلياً في الإصدار الحالي: اثنان منها (<bdi dir="ltr">-onnx-android</bdi>) يتجاوزان حدّ الحزم الموقّعة (<code className="mono-inline" data-ltr="true">1 GiB</code>) بحالة <code className="mono-inline" data-ltr="true">estimated_over_bound</code>، و10 بحالة <code className="mono-inline" data-ltr="true">known_unsupported</code>، ونموذج توليد بحالة <code className="mono-inline" data-ltr="true">unsupported_task</code>. بالمقابل يعمل محرك <strong style={{ color: "var(--ink)" }}>Saudi PDPL</strong> القواعدي وعزل <bdi dir="ltr">RTL FSI/PDI</bdi> والتفريغ الصوتي العربي <code className="mono-inline" data-ltr="true">Whisper ar_eg</code> محلياً اليوم.
            </span>
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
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
          <div style={{ marginBlockStart: "28px" }}>
            <Shot shotKey="modelsDark" lightKey="modelsLight" locale="ar" label="Models · فهرس 2,266 نموذجاً وإثبات التنفيذ المحلي" />
          </div>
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
