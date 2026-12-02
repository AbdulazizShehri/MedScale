import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { Shot } from "@/components/Shot";
import { ModelExplorer } from "@/components/ModelExplorer";
import summaryJson from "@/generated/models-summary.json";
import type { CatalogSummary } from "@/lib/catalog";
import { PROOF } from "@/lib/proof";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/models/",
  "Model Catalog",
  "Explore 2,266 clinical and biomedical catalog models across 35 languages and 5 families, with exact executed test evidence across 7 local runtime families.",
  "en",
);

const summary = summaryJson as unknown as CatalogSummary;

export default function ModelsPage() {
  return (
    <main id="main">
      <section className="page-hero" style={{ paddingBlockEnd: "20px" }}>
        <div className="shell">
          <div className="crumbs">
            <Link href="/">Home</Link>
            <span aria-hidden="true">/</span>
            <span>Models</span>
          </div>
          <span className="eyebrow">Pinned Offline Catalog · Evidence Ladder</span>
          <h1 className="display display-sub">
            {PROOF.catalogModels.toLocaleString()} indexed models.
            <br />
            <span className="mute">Zero unverified compatibility guesses.</span>
          </h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            Every model row distinguishes between metadata discoverability ({PROOF.catalogDiscoverable.toLocaleString()}{" "}
            Apache-2.0/MIT claims vs {PROOF.catalogRightsPending} rights-pending), executed weight receipts (
            {PROOF.catalogExecuted.toLocaleString()} catalog rows + 4 external checkpoints across {PROOF.runtimeFamilies}{" "}
            runtime families), and 1 GiB signed Pack size caps. Clinically validated models: {PROOF.clinicallyValidated}.
          </p>
          <div className="actions">
            <Link href="/download/" className="btn btn-primary">
              Download Desktop & CLI <ArrowRight />
            </Link>
            <a href={docs.catalogSource} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              Catalog Provenance Spec
            </a>
          </div>
        </div>
      </section>

      <section className="sec sec-tight">
        <div className="shell">
          <div className="proof-row">
            <div className="proof-item">
              <strong>{summary.totalModels.toLocaleString()}</strong>
              <span>Pinned catalog models</span>
              <small>{summary.familiesCount} families · {summary.languagesCount} languages</small>
            </div>
            <div className="proof-item">
              <strong>{summary.executedCatalogCount.toLocaleString()}</strong>
              <span>Executed catalog models</span>
              <small>tract ONNX (630) · Safetensors (495) · MLX (322) · GLiNER (26)</small>
            </div>
            <div className="proof-item">
              <strong>{PROOF.executionReceipts.toLocaleString()}</strong>
              <span>Multi-family receipts</span>
              <small>+ Whisper ASR, T5 Seq2Seq, Sequence Classifier & GGUF</small>
            </div>
            <div className="proof-item">
              <strong>{summary.measuredOverBoundCount} + {summary.totalModels - summary.executedCatalogCount - 435 - summary.measuredOverBoundCount - 12 - 1}</strong>
              <span>Over 1 GiB signed Pack cap</span>
              <small>262 measured + 83 estimated; {summary.defectiveExportCount} defective tokenizers</small>
            </div>
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Searchable Model Index</span>
              <h2 className="h2">Filter by task family, 35 languages, export format, or runtime gate.</h2>
            </div>
            <p className="lede">
              Click any row to inspect hardware size estimates and copy the exact CLI card inspection command.
            </p>
          </div>
          <ModelExplorer summary={summary} locale="en" />
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Desktop Model Browser</span>
              <h2 className="h2">Built-in Pack verification inside MedScale Desktop.</h2>
            </div>
            <p className="lede">
              Switch between dark and light views below to inspect how Catalog status, SHA-256 verification, and 1 GiB
              Pack admission appear inside the native app.
            </p>
          </div>
          <Shot shotKey="modelsDark" lightKey="modelsLight" defaultSurface="light" label="Models view · Verified local Packs & catalog status" />
        </div>
      </section>
    </main>
  );
}
