import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { PROOF } from "@/lib/proof";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/solutions/",
  "Solutions",
  "How MedScale supports healthcare AI research, biomedical data science, medical NLP, privacy engineering, synthetic QA, teaching, and offline app development.",
  "en",
);

const SOLUTIONS = [
  {
    eyebrow: "01 · Healthcare AI Research",
    title: "Reproducible local experiments with source provenance",
    summary:
      "Evaluate NER and PII checkpoints on pinned commits across 35 languages, inspect lexical vs neural span parity, and compare multiple model lanes side by side in Model Fleet.",
    links: [{ href: "/models/", label: "Explore 2,266 catalog models" }, { href: "/research/", label: "Research OS Canvas" }],
  },
  {
    eyebrow: "02 · Biomedical Data Science",
    title: "Read-only SQL cohort analytics & R Workspace staging",
    summary:
      "Query immutable CSV, TSV, JSONL, JSON, and FHIR snapshots locally through a read-only SQLite engine with deterministic receipts, subgroup fairness scoring, and clean handoff into external R sessions.",
    links: [{ href: "/research/", label: "Inspect Research & Analytics" }, { href: "/benchmarks/", label: "Performance Benchmarks" }],
  },
  {
    eyebrow: "03 · Medical NLP",
    title: "Low-latency clinical rules API, context & pure-Rust NER",
    summary:
      "Combine loopback HTTP rules analysis (1.367 ms Keep-Alive p50), pure-Rust tract-onnx inference (53.614 ms @ 8T on ElectraMed-33M), ConText resolution, compositional UCUM units, and clinical Sig parsing.",
    links: [{ href: "/product/intelligence/", label: "Local Intelligence & Skills" }, { href: "/developers/cli/", label: "CLI NLP Commands" }],
  },
  {
    eyebrow: "04 · Privacy Engineering",
    title: "HIPAA Safe Harbor, GDPR & Saudi PDPL policy pipelines",
    summary:
      "Redact synthetic text and DICOM PS3.15 headers locally, protect Arabic/English bidirectional text with FSI/PDI isolation, shift dates cleanly, and measure k-anonymity risk.",
    links: [{ href: "/privacy/", label: "Privacy Architecture" }, { href: "/ar/privacy/", label: "النسخة العربية للخصوصية" }],
  },
  {
    eyebrow: "05 · Synthetic Clinical Workflow Exploration",
    title: "Explore FHIR, conflicts, and consent flows risk-free",
    summary:
      "Shipped synthetic fixtures let clinical informaticists, educators, and auditors step through conflicted evidence, retracted corpus items, and fail-closed UNKNOWN stops before real deployments.",
    links: [{ href: "/product/", label: "Product Walkthrough" }, { href: "/download/", label: "Try Synthetic Workspace" }],
  },
  {
    eyebrow: "06 · Academic Research & Education",
    title: "Zero-setup teaching workspace with verifiable citations",
    summary:
      "Download one standalone Desktop installer on Windows, macOS, or Linux with zero cloud accounts, subscription costs, or API keys required in lab classrooms.",
    links: [{ href: "/download/", label: "Install for Classrooms" }, { href: "/faq/", label: "Academic FAQ" }],
  },
  {
    eyebrow: "07 · Local & Edge App Development",
    title: "Embed consistent ONNX & REST contracts across seven platforms",
    summary:
      "Use @medscale/kit-web in browsers, Python/TS/Go clients over medscale serve, 16 MCP tools in coding agents, or native Swift, Android, Flutter, and React Native kits.",
    links: [{ href: "/developers/", label: "Developer Hub" }, { href: "/developers/sdks/", label: "All SDKs & Kits" }],
  },
] as const;

export default function SolutionsPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/">Home</Link>
            <span aria-hidden="true">/</span>
            <span>Solutions</span>
          </div>
          <span className="eyebrow">Applied Workflows · No Unverified Claims</span>
          <h1 className="display display-sub">Built for the teams advancing health software carefully.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            From privacy officers verifying Saudi PDPL and HIPAA de-identification rules to engineers shipping offline
            medical NLP apps — every track runs locally with full source accountability.
          </p>
          <div className="actions">
            <Link href="/download/" className="btn btn-primary">
              Download MedScale Beta <ArrowRight />
            </Link>
            <a href={docs.realData} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              Read Real-Data Readiness Scope
            </a>
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Seven Core Tracks</span>
              <h2 className="h2">Choose the workflow that matches your team.</h2>
            </div>
            <p className="lede">
              All tracks execute on synthetic fixtures and user-approved local inputs; zero patient care authorization
              is implied during v0.1.0-beta.1.
            </p>
          </div>
          <div className="grid-2">
            {SOLUTIONS.map((sol) => (
              <div key={sol.eyebrow} className="surface-card">
                <span className="eyebrow" style={{ marginBlockEnd: 0 }}>{sol.eyebrow}</span>
                <h3 className="h3">{sol.title}</h3>
                <p className="body">{sol.summary}</p>
                <div style={{ display: "flex", flexWrap: "wrap", gap: "12px", marginBlockStart: "6px" }}>
                  {sol.links.map((lnk) => (
                    <Link key={lnk.href} href={lnk.href} className="text-link">
                      {lnk.label}
                    </Link>
                  ))}
                </div>
              </div>
            ))}
          </div>
        </div>
      </section>

      <section className="sec band">
        <div className="shell">
          <div className="section-head split" style={{ marginBlockEnd: 0 }}>
            <div>
              <span className="eyebrow">Verified Platform Proof</span>
              <h2 className="h2">{PROOF.catalogModels.toLocaleString()} catalog models, {PROOF.clinicalSkills} Skills, {PROOF.runtimeFamilies} runtimes.</h2>
            </div>
            <div className="actions" style={{ marginBlockStart: 0 }}>
              <Link href="/download/" className="btn btn-primary">
                Get Started <ArrowRight />
              </Link>
              <Link href="/developers/" className="btn btn-secondary">
                Developer Docs
              </Link>
            </div>
          </div>
        </div>
      </section>
    </main>
  );
}
