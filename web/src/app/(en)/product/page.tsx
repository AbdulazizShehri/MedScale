import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { Shot } from "@/components/Shot";
import { CapabilityExplorer } from "@/components/CapabilityExplorer";
import { PROOF } from "@/lib/proof";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/product/",
  "Product Overview",
  "How MedScale combines 26 Desktop screens, 52 CLI commands, 74 Clinical Skills, 16 MCP tools, and 2,266 catalog models over one local Rust Core.",
  "en",
);

const SUBPAGES = [
  { href: "/product/desktop/", title: "MedScale Desktop", desc: "26 native workspace screens, Dark & Light themes, command palette Ctrl+K, SQLCipher lock & accessibility." },
  { href: "/product/intelligence/", title: "Local Intelligence & Skills", desc: "7 runtime families, 1,477 executed checkpoints, Clinical Skills Studio (74 skills) & supervised Python Worker." },
  { href: "/product/medagent/", title: "MedAgent Governance", desc: "Injection screening, evidence-bound task graphs, HMAC ConsentReceipts & UNKNOWN stop safety." },
  { href: "/product/documents/", title: "Document Intelligence", desc: "PDF, OOXML, DICOM PS3.15, local Whisper ASR audio, EDF+/WFDB signals & OCR workflows." },
  { href: "/product/interoperability/", title: "Healthcare Interoperability", desc: "FHIR R4, HL7v2, C-CDA, OMOP & loss-aware exports with explicit omitted-field disclosures." },
  { href: "/privacy/", title: "Privacy Architecture", desc: "Encrypted SQLCipher vault, OS keychain, default-deny egress, HIPAA/GDPR/PDPL presets & k-anonymity risk." },
] as const;

export default function ProductPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/">Home</Link>
            <span aria-hidden="true">/</span>
            <span>Product</span>
          </div>
          <span className="eyebrow">Clinical Intelligence OS · Unified Architecture</span>
          <h1 className="display display-sub">
            One local workspace.
            <br />
            <span className="mute">Six coordinated engineering planes.</span>
          </h1>
          <p className="lede" style={{ marginBlockStart: "16px" }}>
            MedScale unites native Desktop software, a single-binary Rust CLI, loopback APIs, and local ML runtimes over
            one authority core. Supported during Engineering Beta: Synthetic workspaces and user-approved licensed
            nonpatient audio. Real patient data and clinical decisions are not authorized.
          </p>
          <div className="actions">
            <Link href="/download/" className="btn btn-primary">
              Download v0.1.0-beta.1 <ArrowRight />
            </Link>
            <a href={docs.product} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              Read PRODUCT.md
            </a>
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Architecture Pillars</span>
              <h2 className="h2">Explore dedicated subsystems.</h2>
            </div>
            <p className="lede">Select any dedicated area to inspect exact workflows, formats, and real Desktop screens.</p>
          </div>
          <div className="grid-3">
            {SUBPAGES.map((s) => (
              <Link key={s.href} href={s.href} className="surface-card" style={{ textDecoration: "none" }}>
                <h3 className="h3">{s.title}</h3>
                <p className="body">{s.desc}</p>
                <span className="text-link" style={{ marginBlockStart: "auto", paddingBlockStart: "6px" }}>
                  Explore {s.title} <ArrowRight size={14} />
                </span>
              </Link>
            ))}
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Interactive System Inventory</span>
              <h2 className="h2">Verify every screen, CLI verb, MCP tool, and skill.</h2>
            </div>
            <p className="lede">
              Search and filter live tables across all 26 Desktop views, 52 CLI commands, 16 MCP tools, 11 loopback
              endpoints, and {PROOF.clinicalSkills} Clinical Skills.
            </p>
          </div>
          <CapabilityExplorer />
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Real Software Captures</span>
              <h2 className="h2">Records, Insights, and Interop side by side.</h2>
            </div>
            <p className="lede">Captured from verified v0.1.0-beta.1 Desktop builds running bundled synthetic fixtures.</p>
          </div>
          <div className="grid-2">
            <Shot shotKey="patientsDark" lightKey="patientsLight" label="Patients & longitudinal slot coverage" />
            <Shot shotKey="insightsDark" label="Insights separating conflicts from present facts" />
          </div>
        </div>
      </section>

      <section className="sec band">
        <div className="shell">
          <div className="section-head split" style={{ marginBlockEnd: 0 }}>
            <div>
              <span className="eyebrow">Ready to test locally</span>
              <h2 className="h2">Install Desktop or CLI with zero cloud dependencies.</h2>
            </div>
            <div className="actions" style={{ marginBlockStart: 0 }}>
              <Link href="/download/" className="btn btn-primary">
                Download MedScale <ArrowRight />
              </Link>
              <Link href="/models/" className="btn btn-secondary">
                Inspect {PROOF.catalogModels.toLocaleString()} models
              </Link>
            </div>
          </div>
        </div>
      </section>
    </main>
  );
}
