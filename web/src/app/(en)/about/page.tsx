import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { PROOF } from "@/lib/proof";
import { docs, github, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/about/",
  "About MedScale",
  "Why MedScale is built around 'The work is the interface' and 'Evidence first. Action second.': Apache-2.0 governance, provenance, and scientific honesty.",
  "en",
);

export default function AboutPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/">Home</Link>
            <span aria-hidden="true">/</span>
            <span>About</span>
          </div>
          <span className="eyebrow">Principles · Provenance · Open Source</span>
          <h1 className="display display-sub">Health intelligence engineered for scrutiny, not hype.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            MedScale started from a simple conviction: medical informatics and privacy tooling should belong cleanly on
            the user&apos;s own machine, separate verified evidence from ambiguity, and never hide limitations behind
            marketing language.
          </p>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="grid-2">
            <div className="surface-card">
              <span className="eyebrow" style={{ marginBlockEnd: 0 }}>Principle I</span>
              <h2 className="h2">The work is the interface.</h2>
              <p className="body">
                No fake hospital branding, fabricated clinical metrics, or decorative chrome. Every surface on Desktop,
                CLI, and web points directly to real inspectable artifacts, source files, and deterministic hashes.
              </p>
            </div>
            <div className="surface-card">
              <span className="eyebrow" style={{ marginBlockEnd: 0 }}>Principle II</span>
              <h2 className="h2">Evidence first. Action second.</h2>
              <p className="body">
                Conflicted facts stay visible, retracted literature stays blocked from promotion, oversized models disclose
                bounds before download, and uncertain external effects stop safely in UNKNOWN rather than retrying blindly.
              </p>
            </div>
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Open Governance & Attribution</span>
              <h2 className="h2">Built openly under Apache-2.0 with clean upstream attribution.</h2>
            </div>
            <p className="lede">
              All {PROOF.specs} technical specs, dependency admission decisions, and model catalog provenance notices
              live in the public repository.
            </p>
          </div>
          <div className="actions">
            <a href={docs.governance} target="_blank" rel="noopener noreferrer" className="btn btn-primary">
              GOVERNANCE.md <ArrowRight />
            </a>
            <a href={`${github}/blob/main/THIRD_PARTY_NOTICES.md`} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              Third-Party Notices
            </a>
            <Link href="/community/" className="btn btn-secondary">
              Join Community
            </Link>
          </div>
        </div>
      </section>
    </main>
  );
}
