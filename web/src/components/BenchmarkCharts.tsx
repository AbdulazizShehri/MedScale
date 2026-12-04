import { BENCHMARK_METRICS } from "@/lib/capabilities-data";
import styles from "./Interactive.module.css";

export function BenchmarkCharts({ locale = "en" }: { locale?: "en" | "ar" }) {
  const isAr = locale === "ar";
  return (
    <div className="stack" style={{ gap: "24px" }}>
      <div className="grid-2">
        <div className="surface-card">
          <span className="eyebrow" style={{ marginBlockEnd: 0 }}>
            {isAr ? "أداة Rust وحلقة HTTP مقارنة بحزمة Python" : "MedScale CLI / Service (Rust) vs Python Package"}
          </span>
          <h3 className="h3">
            {isAr ? "زمن الإقلاع، استهلاك الذاكرة ومعالجة النصوص" : "Measured startup, loopback RAM & batch throughput"}
          </h3>
          <div className="stack" style={{ gap: "16px", marginBlockStart: "6px" }}>
            {BENCHMARK_METRICS.cliVsPython.map((row) => {
              const higherIsBetter = row.metric.includes("Throughput");
              return (
                <div key={row.metric} className="stack" style={{ gap: "6px" }}>
                  <div style={{ display: "flex", justifyContent: "space-between", alignItems: "baseline", gap: "8px", fontSize: "0.86rem" }}>
                    <strong style={{ color: "var(--ink)" }} dir={isAr ? "ltr" : undefined} lang={isAr ? "en" : undefined}>{row.metric}</strong>
                    <span className="mono accent-blue" style={{ fontWeight: 600 }} data-ltr="true">
                      {row.factor} ({higherIsBetter ? (isAr ? "الأعلى أفضل" : "higher better") : (isAr ? "الأقل أفضل" : "lower better")})
                    </span>
                  </div>
                  <div style={{ display: "grid", gap: "5px" }}>
                    <div style={{ display: "flex", justifyContent: "space-between", fontSize: "0.78rem" }}>
                      <span className="mute">MedScale Rust</span>
                      <span className="mono" data-ltr="true">{row.rust}</span>
                    </div>
                    <div className={styles.barTrack} aria-hidden="true">
                      <div className={styles.barFillBlue} style={{ width: `${Math.max(4, row.rustRatio * 100)}%` }} />
                    </div>
                    <div style={{ display: "flex", justifyContent: "space-between", fontSize: "0.78rem" }}>
                      <span className="mute">{isAr ? "مرجع Python" : "Python Baseline"}</span>
                      <span className="mono" data-ltr="true">{row.python}</span>
                    </div>
                    <div className={styles.barTrack} aria-hidden="true">
                      <div className={styles.barFillMuted} style={{ width: `${Math.max(4, row.pyRatio * 100)}%` }} />
                    </div>
                  </div>
                </div>
              );
            })}
          </div>
        </div>

        <div className="stack" style={{ gap: "20px" }}>
          <div className="surface-card">
            <span className="eyebrow" style={{ marginBlockEnd: 0 }}>
              {isAr ? <><bdi dir="ltr">ElectraMed-33M · bucket_48</bdi> (الأقل أفضل)</> : "ElectraMed-33M · bucket_48 (Lower is better)"}
            </span>
            <h3 className="h3">
              {isAr ? "مقارنة ONNX Runtime وRust الخالص وPython" : "ONNX Runtime, Pure Rust tract-onnx & Python latency"}
            </h3>
            <div className="stack" style={{ gap: "12px", marginBlockStart: "4px" }}>
              {BENCHMARK_METRICS.electraMedBucket48.map((row) => {
                const pct = Math.max(5, (row.latencyMs / 295.8) * 100);
                return (
                  <div key={row.engine} className="stack" style={{ gap: "4px" }}>
                    <div style={{ display: "flex", justifyContent: "space-between", fontSize: "0.84rem" }}>
                      <strong style={{ color: "var(--ink)" }} dir={isAr ? "ltr" : undefined} lang={isAr ? "en" : undefined}>{row.engine}</strong>
                      <span className="mono accent-blue" data-ltr="true">{row.latencyMs} ms</span>
                    </div>
                    <div className={styles.barTrack} aria-hidden="true">
                      <div
                        className={row.latencyMs < 100 ? styles.barFillBlue : styles.barFillMuted}
                        style={{ width: `${pct}%` }}
                      />
                    </div>
                    <span className="mute" style={{ fontSize: "0.76rem" }} dir={isAr ? "ltr" : undefined} lang={isAr ? "en" : undefined}>{row.notes}</span>
                  </div>
                );
              })}
            </div>
          </div>

          <div className="surface-card">
            <span className="eyebrow" style={{ marginBlockEnd: 0 }}>
              {isAr ? "تحقق Whisper الصوتي المحلي" : "Local Whisper ASR Verification (EXTERNAL_GATES.md)"}
            </span>
            <h3 className="h3">
              {isAr ? "قياسات WER على تسجيلات القراءة المرخصة" : "Measured non-patient read-speech ASR benchmarks"}
            </h3>
            <div className="stack" style={{ gap: "10px" }}>
              {BENCHMARK_METRICS.whisperAsr.map((w) => (
                <div
                  key={w.dataset}
                  style={{
                    display: "flex",
                    flexWrap: "wrap",
                    justifyContent: "space-between",
                    gap: "6px",
                    paddingBlock: "6px",
                    borderBlockEnd: "1px solid var(--line)",
                  }}
                >
                  <div>
                    <strong style={{ color: "var(--ink)", fontSize: "0.9rem" }} dir={isAr ? "ltr" : undefined} lang={isAr ? "en" : undefined}>{w.dataset}</strong>
                    <div className="mute mono" style={{ fontSize: "0.78rem" }} data-ltr="true">{w.model}</div>
                  </div>
                  <div style={{ textAlign: "end" }}>
                    <div className="accent-blue mono" style={{ fontWeight: 700, fontSize: "0.9rem" }} data-ltr="true">{w.metric}</div>
                    <div className="mute mono" style={{ fontSize: "0.76rem" }} data-ltr="true">{w.latency}</div>
                  </div>
                </div>
              ))}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
