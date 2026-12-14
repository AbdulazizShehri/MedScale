import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { BenchmarkCharts } from "@/components/BenchmarkCharts";
import { BENCHMARK_METRICS } from "@/lib/capabilities-data";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/benchmarks/",
  "Benchmarks & Performance",
  "Reproducible measurements from BENCHMARKS.md: CLI cold start (35.999 ms vs 8,724.916 ms), RAM (11.69 MB vs 158.02 MB), warm NLP (1.367 ms), ElectraMed-33M, and Whisper ASR.",
  "en",
);

export default function BenchmarksPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/">Home</Link>
            <span aria-hidden="true">/</span>
            <span>Benchmarks</span>
          </div>
          <span className="eyebrow">Reproducible Source Benchmarks · BENCHMARKS.md</span>
          <h1 className="display display-sub">Measured locally. Never hand-waved.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            Every number below is measured on public synthetic fixtures and reproducible via repository harness suites —
            comparing pure-Rust execution, ONNX Runtime (ort-1.32.0), and Python Transformers baselines transparently.
          </p>
          <div className="actions">
            <Link href="/download/" className="btn btn-primary">
              Download CLI & Test Locally <ArrowRight />
            </Link>
            <a href={docs.benchmarks} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              Read BENCHMARKS.md
            </a>
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Comparative Visualization</span>
              <h2 className="h2">Startup latency, memory budget, and transformer throughput.</h2>
            </div>
            <p className="lede">Native compilation eliminates multi-second runtime initialization and Python heap pressure.</p>
          </div>
          <BenchmarkCharts />
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Complete Measured Table</span>
              <h2 className="h2">Verbatim comparison values from the repository harness.</h2>
            </div>
            <p className="lede">Note: Pure-Rust inference swaps external C++ ONNX Runtime for self-contained portable safety.</p>
          </div>
          <div className="table-wrap">
            <table className="spec-table">
              <thead>
                <tr>
                  <th>Benchmark Dimension</th>
                  <th>MedScale Rust</th>
                  <th>Python Baseline</th>
                  <th>Measured Difference</th>
                </tr>
              </thead>
              <tbody>
                {BENCHMARK_METRICS.cliVsPython.map((r) => (
                  <tr key={r.metric}>
                    <td><strong style={{ color: "var(--ink)" }}>{r.metric}</strong></td>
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
            <span className="eyebrow" style={{ marginBlockEnd: 0 }}>Reproduce Locally</span>
            <h2 className="h3">Run offline batch evaluation with deterministic metrics</h2>
            <p className="body">
              Inspect batch throughput, memory bounds, and NER span parity directly with the released standalone CLI.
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
