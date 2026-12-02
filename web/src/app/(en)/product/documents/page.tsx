import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { Shot } from "@/components/Shot";
import { DocumentPipelineDemo } from "@/components/DocumentPipelineDemo";
import { pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/product/documents/",
  "Document Intelligence & Multimodal Intake",
  "Extract, de-identify, and verify PDFs, Office files, DICOM imaging, local Whisper audio, EDF+/WFDB ECG metadata, and healthcare interchange formats locally.",
  "en",
);

export default function ProductDocumentsPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/">Home</Link>
            <span aria-hidden="true">/</span>
            <Link href="/product/">Product</Link>
            <span aria-hidden="true">/</span>
            <span>Document Intelligence</span>
          </div>
          <span className="eyebrow">Wave 3 Multimodal & Speech Engine</span>
          <h1 className="display display-sub">Every clinical modality under strict bounds.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            MedScale processes text documents, spreadsheets, DICOM headers and pixel redactions, local speech audio,
            and physiological waveform metadata — while being transparent about what each format actually supports.
          </p>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Modality Matrix</span>
              <h2 className="h2">Exact operations and explicit boundaries per format.</h2>
            </div>
            <p className="lede">Choose a format group below to verify supported extractors, scrubbers, and CLI commands.</p>
          </div>
          <DocumentPipelineDemo locale="en" />
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Desktop Workbenches</span>
              <h2 className="h2">Documents Intake and Audio Whisper Timeline.</h2>
            </div>
            <p className="lede">Local non-patient audio transcription runs offline via Candle Whisper with ConsentReceipt logging.</p>
          </div>
          <div className="grid-2">
            <Shot shotKey="documentsDark" lightKey="documentsLight" label="Documents · FHIR resource distribution & intake" />
            <Shot shotKey="audioDark" label="Audio · Local Whisper ASR timeline & disk preflight" />
          </div>
          <div className="actions">
            <Link href="/product/interoperability/" className="btn btn-primary">
              Explore Healthcare Interoperability <ArrowRight />
            </Link>
          </div>
        </div>
      </section>
    </main>
  );
}
