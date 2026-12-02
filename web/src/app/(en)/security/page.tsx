import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/security/",
  "Security & Supply Chain",
  "MedScale security architecture: fail-closed release verification, CycloneDX SBOMs, SHA-256 verification, SQLCipher encryption, SSRF/injection controls, and reporting.",
  "en",
);

const GUARANTEES = [
  { title: "Fail-Closed Release Manifest Gate", detail: "The website and downloader refuse any release tag, binary URL, or platform missing exact immutable SHA-256 digests, SBOM archives, notices, and workflow approval records." },
  { title: "No Pickle Weight Execution", detail: "Model Pack admission strictly accepts ONNX and Safetensors exports verified at pinned 40-hex commit hashes — legacy Python pickle weight artifacts are refused." },
  { title: "Default-Denied Outbound Broker", detail: "Both Desktop Browse and MCP endpoint validators block private IP ranges, cloud metadata endpoints (SSRF guard), and unapproved external hosts." },
  { title: "SQLCipher + Argon2id + OS Keyring", detail: "Vault secrets stay out of process arguments and browser storage, locking cleanly on timeout or manual lock (Ctrl+Shift+L)." },
  { title: "Zero Third-Party Web Telemetry", detail: "https://medscale.si compiles as a zero-network-dependency static export with local fonts, local JSON catalog indexes, and zero analytics trackers or third-party scripts." },
  { title: "Prompt Injection & Cycle Checks", detail: "MedAgent screens untrusted document text and enforces acyclic task graphs plus human HMAC ConsentReceipts prior to mutating state." },
] as const;

export default function SecurityPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/">Home</Link>
            <span aria-hidden="true">/</span>
            <span>Security</span>
          </div>
          <span className="eyebrow">Supply Chain, Custody & Reporting</span>
          <h1 className="display display-sub">Auditable security across vaults, models, and releases.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            From dependency admission rules (<code className="mono-inline" data-ltr="true">cargo-deny</code>) and CycloneDX
            SBOM bundles to default-denied runtime sockets, every control in the repository is inspectable while
            TAURI_WEBVIEW_PRIVACY_QUALIFICATION remains transparently open.
          </p>
          <div className="actions">
            <Link href="/download/" className="btn btn-primary">
              Download Verified Binaries <ArrowRight />
            </Link>
            <a href={docs.security} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              Read SECURITY.md
            </a>
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Defense in Depth</span>
              <h2 className="h2">Six architectural safeguards active today.</h2>
            </div>
            <p className="lede">All releases enforce reproducible build manifests and public provenance audits.</p>
          </div>
          <div className="grid-2">
            {GUARANTEES.map((g) => (
              <div key={g.title} className="surface-card">
                <h3 className="h3">{g.title}</h3>
                <p className="body">{g.detail}</p>
              </div>
            ))}
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="notice">
            <strong>Vulnerability Disclosure & Bug Reports</strong>
            <span>
              Never post real patient data or sensitive secrets to issue trackers. Follow private vulnerability
              reporting guidance in{" "}
              <a href={docs.security} target="_blank" rel="noopener noreferrer" className="text-link">
                SECURITY.md
              </a>{" "}
              or file reproducible synthetic bug reports on{" "}
              <a href={docs.issues} target="_blank" rel="noopener noreferrer" className="text-link">
                GitHub Issues
              </a>
              .
            </span>
          </div>
        </div>
      </section>
    </main>
  );
}
