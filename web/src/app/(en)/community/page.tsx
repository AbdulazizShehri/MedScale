import Link from "next/link";
import { ArrowRight, GitHub } from "@/components/Icons";
import { PROOF } from "@/lib/proof";
import { docs, github, pageMeta, sponsors } from "@/lib/site";

export const metadata = pageMeta(
  "/community/",
  "Community & Contributing",
  "Contribute code, author Clinical Skills packs, report synthetic reproducible bugs, or sponsor independent open-source health informatics work on MedScale.",
  "en",
);

export default function CommunityPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/">Home</Link>
            <span aria-hidden="true">/</span>
            <span>Community</span>
          </div>
          <span className="eyebrow">Apache-2.0 Open Source Ecosystem</span>
          <h1 className="display display-sub">Built in the open. Reviewed in public.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            MedScale welcomes Rust systems programmers, TypeScript/React engineers, clinical informaticists, Arabic &
            multilingual linguists, and medical NLP researchers to inspect and extend the platform.
          </p>
          <div className="actions">
            <a href={github} target="_blank" rel="noopener noreferrer" className="btn btn-primary">
              <GitHub size={16} /> View GitHub Repository
            </a>
            <a href={sponsors} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              Sponsor Development
            </a>
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <h2 className="h2" style={{ marginBlockEnd: "22px" }}>Ways to Contribute</h2>
          <div className="grid-3">
            <div className="surface-card">
              <h3 className="h3">Author Clinical Skills</h3>
              <p className="body">
                Add new declarative <code className="mono-inline" data-ltr="true">SKILL.md</code> domain modules alongside
                the existing {PROOF.clinicalSkills} skills under Apache-2.0.
              </p>
              <a href={docs.skills} target="_blank" rel="noopener noreferrer" className="text-link">
                Browse Skills Registry
              </a>
            </div>
            <div className="surface-card">
              <h3 className="h3">Join Discussions &amp; Issues</h3>
              <p className="body">
                Propose interoperability adapters, model compatibility test suites, or report reproducible issues using
                synthetic fixtures only.
              </p>
              <a href={docs.discussions} target="_blank" rel="noopener noreferrer" className="text-link">
                Open GitHub Discussions
              </a>
            </div>
            <div className="surface-card">
              <h3 className="h3">Review Specs &amp; Architecture</h3>
              <p className="body">
                Every engineering capability maps to <code className="mono-inline" data-ltr="true">{PROOF.specs}</code> public
                specifications and <code className="mono-inline" data-ltr="true">{PROOF.rustTestsFloor}+</code> automated Rust
                &amp; frontend tests.
              </p>
              <a href={docs.contributing} target="_blank" rel="noopener noreferrer" className="text-link">
                Read CONTRIBUTING.md
              </a>
            </div>
          </div>
          <div className="actions">
            <Link href="/download/" className="btn btn-primary">
              Download v0.1.0-beta.1 <ArrowRight />
            </Link>
          </div>
        </div>
      </section>
    </main>
  );
}
