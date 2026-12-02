import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { JsonLd } from "@/components/JsonLd";
import { pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/faq/",
  "Frequently Asked Questions",
  "Plain-language answers on MedScale licensing, offline privacy guarantees, Engineering Beta boundaries, platform warnings, and model compatibility.",
  "en",
);

const FAQS = [
  {
    q: "What is MedScale, and is it free to use?",
    a: "MedScale is a free, Apache-2.0 open-source Clinical Intelligence OS combining a Desktop application, a native Rust CLI, a local API/MCP server, and developer SDKs. There are no paywalls, user accounts, or usage limits.",
  },
  {
    q: "Does MedScale send notes, documents, or queries to external cloud servers?",
    a: "No. Outbound network connections are denied by default inside Rust Core. Model evaluation, SQLCipher vault storage, PDF/DICOM redaction, Whisper transcription, and SQL analytics run on your machine. External actions happen only when you explicitly approve a host or opt into downloading a pinned model.",
  },
  {
    q: "Can I use MedScale v0.1.0-beta.1 on live hospital or real patient data (PHI)?",
    a: "No. As disclosed across our release notes and EXTERNAL_GATES.md, v0.1.0-beta.1 is an Engineering Beta built for synthetic workspaces, licensed non-patient audio, privacy research, and evaluation. Real PHI and clinical decision-making are not authorized.",
  },
  {
    q: "Why does Windows SmartScreen or macOS Gatekeeper show a warning when installing Beta builds?",
    a: "Commercial EV / Apple Developer ID notarized signing is still tracked as an open external qualification gate for Engineering Beta builds. Meanwhile, macOS DMGs carry ad-hoc signing and every binary publishes verifiable SHA-256 checksums and CycloneDX SBOMs on GitHub Releases.",
  },
  {
    q: "Are all 2,266 models in the catalog runnable locally out of the box?",
    a: "Of the 2,266 catalog entries, 1,473 catalog rows plus 4 external checkpoints (1,477 unique models across 7 runtime families) have verified execution receipts. 262 models exceed the current 1 GiB signed Pack limit and 28 carry known upstream degenerate tokenizers — MedScale marks those states openly rather than hiding errors.",
  },
  {
    q: "What languages and medical document formats are supported?",
    a: "The catalog spans 35 languages including English, Arabic, French, German, Spanish, Italian, Dutch, Hindi, Portuguese, Telugu, and Turkish. Local extractors and scrubbers support PDF, Office files, CSV/HTML/Markdown, FHIR R4, HL7v2, C-CDA, DICOM Part 10/PS3.15, local WAV/MP3 Whisper audio, and EDF+/WFDB signal headers.",
  },
] as const;

export default function FaqPage() {
  const faqSchema = {
    "@context": "https://schema.org",
    "@type": "FAQPage",
    mainEntity: FAQS.map((item) => ({
      "@type": "Question",
      name: item.q,
      acceptedAnswer: { "@type": "Answer", text: item.a },
    })),
  };

  return (
    <main id="main">
      <JsonLd data={faqSchema} />
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/">Home</Link>
            <span aria-hidden="true">/</span>
            <span>FAQ</span>
          </div>
          <span className="eyebrow">Answers · Plain Language</span>
          <h1 className="display display-sub">Clear answers on scope, privacy, models, and installers.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            Everything evaluators, researchers, students, and security reviewers ask before running MedScale locally.
          </p>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <h2 className="h2" style={{ marginBlockEnd: "22px" }}>Common Questions</h2>
          <div>
            {FAQS.map((item) => (
              <details key={item.q} className="disclosure" open>
                <summary>{item.q}</summary>
                <div className="disclosure-body">{item.a}</div>
              </details>
            ))}
          </div>
          <div className="actions">
            <Link href="/download/" className="btn btn-primary">
              Download v0.1.0-beta.1 <ArrowRight />
            </Link>
            <Link href="/docs/" className="btn btn-secondary">
              Documentation Portal
            </Link>
          </div>
        </div>
      </section>
    </main>
  );
}
