import Link from "next/link";
import { ArrowRight, Doc, Lock, Monitor, Terminal } from "@/components/Icons";
import { PROOF } from "@/lib/proof";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/docs/",
  "Documentation",
  "Complete guide directory for MedScale Desktop, 52 CLI commands, 16 MCP tools, Privacy & Trust model, Model Catalog provenance, and SDKs.",
  "en",
);

const SITE_GUIDES = [
  { href: "/product/", title: "Platform Overview", desc: "Explore the 9 core capabilities and 26 Desktop screens." },
  { href: "/product/desktop/", title: "MedScale Desktop Guide", desc: "Workspaces, keyboard shortcuts, light/dark modes, SQLCipher vaults." },
  { href: "/developers/cli/", title: "CLI Reference (52 verbs)", desc: "Deterministic --json outputs, exit codes & vault env vars." },
  { href: "/developers/api-mcp/", title: "Loopback API & MCP Server", desc: "16 MCP tools (read vs HMAC ConsentReceipt) and 14 HTTP handlers." },
  { href: "/developers/sdks/", title: "SDKs & Cross-Platform", desc: "Python, TypeScript, Go, @medscale/kit-web, Swift, Kotlin, Flutter & RN." },
  { href: "/models/", title: `Model Catalog (${PROOF.catalogModels.toLocaleString()})`, desc: "Searchable catalog across 35 languages & 7 runtime families." },
  { href: "/privacy/", title: "Privacy Engineering", desc: "HIPAA / GDPR / Saudi PDPL policies, RTL FSI/PDI & k-anonymity risk." },
  { href: "/benchmarks/", title: "Benchmarks & Performance", desc: "Reproducible Rust vs Python latency, RAM & Whisper WER metrics." },
] as const;

export default function DocsPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/">Home</Link>
            <span aria-hidden="true">/</span>
            <span>Documentation</span>
          </div>
          <span className="eyebrow">Engineering & User Documentation</span>
          <h1 className="display display-sub">Every guide, contract, and spec in one index.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            Navigate interactive web documentation below or jump directly into canonical Markdown specifications inside the
            GitHub repository.
          </p>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <h2 className="h2" style={{ marginBlockEnd: "22px" }}>Website Product & Developer Guides</h2>
          <div className="grid-4">
            {SITE_GUIDES.map((g) => (
              <Link key={g.href} href={g.href} className="surface-card" style={{ textDecoration: "none" }}>
                <h3 className="h3 accent-blue">{g.title}</h3>
                <p className="body" style={{ fontSize: "0.86rem" }}>{g.desc}</p>
                <span className="text-link" style={{ marginBlockStart: "auto" }}>Read guide <ArrowRight size={14} /></span>
              </Link>
            ))}
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <h2 className="h2" style={{ marginBlockEnd: "22px" }}>Canonical Repository Documents</h2>
          <div className="grid-2">
            <a href={docs.desktopGuide} target="_blank" rel="noopener noreferrer" className="surface-card" style={{ textDecoration: "none" }}>
              <Monitor size={18} />
              <h3 className="h3">DESKTOP_USER_GUIDE.md</h3>
              <p className="body">First-run synthetic setup, passphrase vaults & recovery codes.</p>
            </a>
            <a href={docs.cli} target="_blank" rel="noopener noreferrer" className="surface-card" style={{ textDecoration: "none" }}>
              <Terminal size={18} />
              <h3 className="h3">CLI_PRODUCT_GUIDE.md</h3>
              <p className="body">CLI installation, patient queries, FHIR exports & JSON exit codes.</p>
            </a>
            <a href={docs.privacyModel} target="_blank" rel="noopener noreferrer" className="surface-card" style={{ textDecoration: "none" }}>
              <Lock size={18} />
              <h3 className="h3">TRUST_AND_PRIVACY_MODEL.md</h3>
              <p className="body">SQLCipher threat model, key derivation, and network egress isolation.</p>
            </a>
            <a href={docs.gates} target="_blank" rel="noopener noreferrer" className="surface-card" style={{ textDecoration: "none" }}>
              <Doc size={18} />
              <h3 className="h3">EXTERNAL_GATES.md &amp; {PROOF.specs} Specs</h3>
              <p className="body">Open qualification gates governing PHI, clinical authorization & signing.</p>
            </a>
          </div>
        </div>
      </section>
    </main>
  );
}
