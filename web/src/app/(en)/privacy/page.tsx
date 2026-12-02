import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { Shot } from "@/components/Shot";
import { PrivacyArchitectureDemo } from "@/components/PrivacyArchitectureDemo";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/privacy/",
  "Privacy Architecture",
  "How MedScale enforces SQLCipher encryption, default-denied network egress, consent-gated external actions, HIPAA/GDPR/Saudi PDPL de-identification, and k-anonymity risk analysis.",
  "en",
);

const CONTROLS = [
  { control: "Encrypted Local Storage", detail: "Vault data encrypted via SQLCipher, AES-GCM & Argon2id key derivation with OS keychain integration; one-time offline recovery codes." },
  { control: "Default-Denied Network Access", detail: "Core blocks outbound traffic by default; operator must explicitly allow hosts in Browse or approve a pinned Whisper model fetch." },
  { control: "Consent-Gated External Actions", detail: "State-changing MCP tools, exports & network actions require explicit human ConsentReceipts with HMAC verification." },
  { control: "Policy-Driven De-Identification", detail: "25 bundled presets including HIPAA Safe Harbor, GDPR pseudonymization & Saudi PDPL with clinical-protect & residual safety sweeps." },
  { control: "Bidirectional RTL Safety", detail: "Applies Unicode FSI/PDI isolation around mixed Arabic and English identifiers so timestamps and redaction masks never reorder." },
  { control: "Re-Identification Risk Analysis", detail: "Computes K-min, singleton counts, Prosecutor risk, and Marketer risk over quasi-identifier cohorts." },
  { control: "Backup, Recovery & Audit Trail", detail: "Tamper-evident hash-linked disclosure ledger and deterministic backup/restore archives verifiable offline." },
  { control: "Explicit Scope Honesty", detail: "Never claims regulatory certification, guaranteed total anonymity, or authorization for live patient PHI during Engineering Beta." },
] as const;

export default function PrivacyPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/">Home</Link>
            <span aria-hidden="true">/</span>
            <span>Privacy</span>
          </div>
          <span className="eyebrow">Privacy by Architecture · Default Deny</span>
          <h1 className="display display-sub">Local custody enforced at the kernel of the workspace.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            Privacy in MedScale is not a toggle — it is an architectural boundary enforced by the Rust authority layer:
            encrypted storage, zero ambient cloud calls, consent-stamped egress, and inspectable de-identification
            policies.
          </p>
          <div className="actions">
            <Link href="/security/" className="btn btn-primary">
              Security & Supply Chain <ArrowRight />
            </Link>
            <a href={docs.privacyModel} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              Read Trust & Privacy Model
            </a>
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Interactive De-Identification Studio</span>
              <h2 className="h2">HIPAA Safe Harbor, Saudi PDPL with Arabic RTL, and GDPR presets.</h2>
            </div>
            <p className="lede">
              Preview how MedScale applies policy presets, protects medical dosage tokens, and reports cohort k-anonymity
              risk locally.
            </p>
          </div>
          <PrivacyArchitectureDemo locale="en" />
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Implemented Controls vs Non-Claims</span>
              <h2 className="h2">Every safeguard documented with honest engineering boundaries.</h2>
            </div>
            <p className="lede">
              Engineering Beta v0.1.0-beta.1 runs on synthetic and non-patient workflows; real PHI remains strictly
              unauthorized until external legal & WebView privacy gates close.
            </p>
          </div>
          <div className="grid-2">
            {CONTROLS.map((c) => (
              <div key={c.control} className="surface-card">
                <h3 className="h3">{c.control}</h3>
                <p className="body">{c.detail}</p>
              </div>
            ))}
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Desktop Privacy & Audit Views</span>
              <h2 className="h2">Inspect every redaction receipt and egress check.</h2>
            </div>
            <p className="lede">Captured from verified v0.1.0-beta.1 Desktop software.</p>
          </div>
          <div className="grid-2">
            <Shot shotKey="privacyDark" lightKey="privacyLight" label="Privacy Studio · Policy SHA-256 & k-anonymity calculator" />
            <Shot shotKey="auditDark" label="Audit Trail · Verifiable vault & disclosure ledger" />
          </div>
        </div>
      </section>
    </main>
  );
}
