import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { BenchmarkCharts } from "@/components/BenchmarkCharts";
import { BENCHMARK_METRICS } from "@/lib/capabilities-data";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/benchmarks/",
  "اختبارات الأداء والقياسات",
  "قياسات قابلة للتكرار من BENCHMARKS.md: زمن إقلاع CLI (35.999 مقابل 8,724.916 مللي ثانية)، الذاكرة (11.69 مقابل 158.02 ميجابايت)، NLP الدافئ، وWhisper ASR.",
  "ar",
);

export default function ArabicBenchmarksPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/ar/">الرئيسية</Link>
            <span aria-hidden="true">/</span>
            <span>اختبارات الأداء</span>
          </div>
          <span className="eyebrow">معايير مصدرية قابلة للتكرار · <bdi dir="ltr">BENCHMARKS.md</bdi></span>
          <h1 className="display display-sub">أرقام مقاسة محلياً — دون مبالغة تسويقية.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            كل رقم أدناه مقاس على عينات اصطناعية عامة وقابل لإعادة التشغيل عبر حزم الاختبار في المستودع — بمقارنة
            شفافة بين تنفيذ Rust الخالص، و<bdi dir="ltr">ONNX Runtime (ort-1.32.0)</bdi>، ومراجع{" "}
            <bdi dir="ltr">Python Transformers</bdi>.
          </p>
          <div className="actions">
            <Link href="/ar/download/" className="btn btn-primary">
              تنزيل CLI والاختبار محلياً <ArrowRight />
            </Link>
            <a href={docs.benchmarks} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              قراءة BENCHMARKS.md (<bdi dir="ltr">EN</bdi>)
            </a>
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">رسوم المقارنة التفاعلية</span>
              <h2 className="h2">زمن الإقلاع، استهلاك الذاكرة، وإنتاجية المحولات.</h2>
            </div>
            <p className="lede">يلغي التصريف الأصلي وقت تهيئة بيئة التشغيل الطويل وضغط كومة ذاكرة Python.</p>
          </div>
          <BenchmarkCharts locale="ar" />
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">جدول القياسات الكامل</span>
              <h2 className="h2">القيم الحرفية من منظومة القياس في المستودع.</h2>
            </div>
            <p className="lede">ملاحظة: يوازن تنفيذ Rust الخالص بين الاستغناء عن مكتبات C++ الخارجية وسهولة التوزيع الآمن.</p>
          </div>
          <div className="table-wrap">
            <table className="spec-table">
              <thead>
                <tr>
                  <th>البُعد المقاس</th>
                  <th>MedScale Rust</th>
                  <th>مرجع Python</th>
                  <th>الفارق المقاس</th>
                </tr>
              </thead>
              <tbody>
                {BENCHMARK_METRICS.cliVsPython.map((r) => (
                  <tr key={r.metric}>
                    <td><strong style={{ color: "var(--ink)" }} data-ltr="true">{r.metric}</strong></td>
                    <td className="mono accent-blue" data-ltr="true">{r.rust}</td>
                    <td className="mono" data-ltr="true">{r.python}</td>
                    <td className="mono" style={{ fontWeight: 600 }} data-ltr="true">{r.factor}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="surface-card">
            <span className="eyebrow" style={{ marginBlockEnd: 0 }}>إعادة الإنتاج محلياً</span>
            <h2 className="h3">تشغيل التقييم الدفعي دون اتصال مع مقاييس حتمية</h2>
            <p className="body">
              افحص إنتاجية المعالجة وحدود الذاكرة وتطابق نطاقات الكيانات مباشرة عبر أداة <bdi dir="ltr">CLI</bdi> المستقلة.
            </p>
            <pre
              className="mono"
              style={{
                backgroundColor: "var(--bg-surface)",
                padding: "16px",
                borderRadius: "8px",
                border: "1px solid var(--line)",
                overflowX: "auto",
                margin: 0,
              }}
              data-ltr="true"
            >
              <code>{`medscale packs evaluate-batch --vault-id study-01 --pack-id <pack-id> --synthetic-only --input "Synthetic patient noted with fever." ./models/medscale-ner-pack`}</code>
            </pre>
          </div>
        </div>
      </section>
    </main>
  );
}
