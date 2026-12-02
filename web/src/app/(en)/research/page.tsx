import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { Shot } from "@/components/Shot";
import { EvidenceExample } from "@/components/EvidenceExample";
import { pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/research/",
  "Research Workspace",
  "Conduct reproducible biomedical studies across Research OS: citation graphs, read-only SQL cohort analytics, external R Workspace staging, and provenance tracking.",
  "en",
);

const PLANES = [
  { name: "Projects & Experiments", detail: "Group snapshots, parameter definitions, notes, and references inside versioned local workspaces." },
  { name: "Knowledge Canvas", detail: "Bipartite argument mapping linking claims to exact citations (supports / contradicts / questions) and highlighting gaps." },
  { name: "Read-Only Analytics", detail: "Execute audited SQL queries over CSV, Parquet, JSONL, Arrow, and FHIR tables without mutating underlying records." },
  { name: "R Workspace Stage", detail: "Export deterministic immutable snapshots to external R IDE sessions with explicit publication receipts." },
  { name: "Compute & Extensions", detail: "Declarative compute budgets and signed packs with zero arbitrary extension code execution." },
  { name: "Offline Federation", detail: "Move signed research bundles between institutions out of band; raw PHI never federates." },
] as const;

export default function ResearchPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/">Home</Link>
            <span aria-hidden="true">/</span>
            <span>Research</span>
          </div>
          <span className="eyebrow">Evidence First · Reproducible Science</span>
          <h1 className="display display-sub">A research operating system where evidence never detaches from its source.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            Coordinate biomedical literature retrieval, retracted-corpus checks, SQL cohort queries, citation graphs,
            and R Workspace staging inside one offline environment.
          </p>
          <div className="actions">
            <Link href="/download/" className="btn btn-primary">
              Download Research Desktop <ArrowRight />
            </Link>
            <Link href="/models/" className="btn btn-secondary">
              Browse Benchmark Models
            </Link>
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Evidence & Retraction Discipline</span>
              <h2 className="h2">Conflicts and retractions stay surfaced — never merged away.</h2>
            </div>
            <p className="lede">Step through how MedScale handles supported claims, conflicting extractions, and retracted references.</p>
          </div>
          <EvidenceExample locale="en" />
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Six Research Subsystems</span>
              <h2 className="h2">Built for transparent, inspectable cohorts.</h2>
            </div>
            <p className="lede">Zero unverified study claims — every artifact ties to deterministic file hashes and run receipts.</p>
          </div>
          <div className="grid-3">
            {PLANES.map((p) => (
              <div key={p.name} className="surface-card">
                <h3 className="h3">{p.name}</h3>
                <p className="body">{p.detail}</p>
              </div>
            ))}
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Live Workspace Captures</span>
              <h2 className="h2">Research OS, Projects, Canvas, and SQL Analytics.</h2>
            </div>
            <p className="lede">Real Desktop captures from v0.1.0-beta.1 synthetic workspace runs.</p>
          </div>
          <div className="grid-2">
            <Shot shotKey="researchDark" label="Research OS · Eight local control planes" />
            <Shot shotKey="analyticsDark" lightKey="analyticsLight" label="Analytics · Read-only SQL cohort queries" />
            <Shot shotKey="knowledgeDark" label="Knowledge Canvas · Citation argument mapping" />
            <Shot shotKey="projectsDark" label="Projects · Datasets, experiments & references" />
          </div>
        </div>
      </section>
    </main>
  );
}
