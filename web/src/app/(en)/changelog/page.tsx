import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { PROOF } from "@/lib/proof";
import { docs, github, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/changelog/",
  "Changelog & Release Gates",
  "Verified release history for MedScale v0.1.0-beta.1 alongside transparent external qualification gates governing clinical use and commercial signing.",
  "en",
);

const EXTERNAL_GATES = [
  { gate: "REAL_PHI_AUTHORIZATION", state: "NOT_AUTHORIZED", detail: "Live patient data and PHI deployments remain prohibited until formal institutional/legal authorization." },
  { gate: "CLINICAL_USE_AUTHORIZATION", state: "NOT_AUTHORIZED", detail: "Not a regulated medical device; zero diagnostic, treatment, or triage claims." },
  { gate: "DESKTOP_RELEASE_SIGNING_PROVENANCE", state: "NOT_GRANTED", detail: "Engineering Beta binaries use ad-hoc macOS / unsigned Windows & Linux packaging with SHA-256 + SBOMs while commercial EV/Developer ID signing remains open." },
  { gate: "PRIVATE_DATA_READY", state: "NOT_QUALIFIED", detail: "Local vault features do not establish production privacy across OS swap, snapshots, or customer endpoints." },
  { gate: "TAURI_WEBVIEW_PRIVACY_QUALIFICATION", state: "OPEN", detail: "Full platform-by-platform WebView runtime isolation audit scheduled prior to v1.0." },
] as const;

export default function ChangelogPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/">Home</Link>
            <span aria-hidden="true">/</span>
            <span>Changelog & Releases</span>
          </div>
          <span className="eyebrow eyebrow-caution">Immutable Release History · Open Gates</span>
          <h1 className="display display-sub">v0.1.0-beta.1 Engineering Beta & open qualification gates.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            MedScale tracks every public milestone against hard qualification criteria. Below is the verified immutable
            release alongside every external gate that remains explicitly open before production authorization.
          </p>
          <div className="actions">
            <Link href="/download/" className="btn btn-primary">
              Download v0.1.0-beta.1 <ArrowRight />
            </Link>
            <a href={docs.gates} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              Read EXTERNAL_GATES.md
            </a>
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell stack" style={{ gap: "18px" }}>
          <div className="surface-card" style={{ gap: "14px", borderColor: "var(--line-strong)" }}>
            <div style={{ display: "flex", flexWrap: "wrap", justifyContent: "space-between", alignItems: "center", gap: "10px" }}>
              <span className="pill pill-orange mono" data-ltr="true">v0.1.0 · Staged Draft 471725312 (Awaiting Founder Approval #566)</span>
              <a href={`${github}/issues/566`} target="_blank" rel="noopener noreferrer" className="text-link">
                Release Authorization Issue #566
              </a>
            </div>
            <h2 className="h2">MedScale v0.1.0 Release Candidate (Qualified, Unpublished Draft)</h2>
            <ul className="factList">
              <li>Qualified from <code className="mono-inline" data-ltr="true">main@03526a25d93506eb38c52823ee1cf19bb59cbb9e</code> in RC workflow run <a href={`${github}/actions/runs/47714486421`} target="_blank" rel="noopener noreferrer" className="text-link">47714486421</a> (<code className="mono-inline" data-ltr="true">15/15</code> jobs green; Windows installed journey <code className="mono-inline" data-ltr="true">26/26</code> PASS, <code className="mono-inline" data-ltr="true">7/7</code> InPrivate launches, <code className="mono-inline" data-ltr="true">0</code> WebView residue).</li>
              <li>ClamAV <code className="mono-inline" data-ltr="true">1.5.4</code> reported <code className="mono-inline" data-ltr="true">0</code> infected across <code className="mono-inline" data-ltr="true">34</code> candidate files, GitHub SLSA v1 provenance attested <code className="mono-inline" data-ltr="true">34/34</code> subjects (<a href={`${github}/attestations/77264890`} target="_blank" rel="noopener noreferrer" className="text-link">attestations/77264890</a>), and all <code className="mono-inline" data-ltr="true">35</code> draft assets remain unpublished pending explicit founder sign-off on Issue #566.</li>
            </ul>
          </div>

          <div className="surface-card" style={{ gap: "14px" }}>
            <div style={{ display: "flex", flexWrap: "wrap", justifyContent: "space-between", alignItems: "center", gap: "10px" }}>
              <span className="pill pill-blue mono" data-ltr="true">v0.1.0-beta.1 · Release ID 464747000</span>
              <a href={`${github}/releases/tag/v0.1.0-beta.1`} target="_blank" rel="noopener noreferrer" className="text-link">
                Immutable GitHub Release
              </a>
            </div>
            <h2 className="h2">First Public Cross-Platform Engineering Beta</h2>
            <ul className="factList">
              <li>Unified Rust Core (<code className="mono-inline" data-ltr="true">11</code> crates, <code className="mono-inline" data-ltr="true">{PROOF.specs}</code> specs, <code className="mono-inline" data-ltr="true">{PROOF.rustTestsFloor}+</code> passing tests) driving Desktop and CLI over one contract.</li>
              <li><code className="mono-inline" data-ltr="true">{PROOF.releaseDeliverables}</code> verified deliverables (Windows NSIS/Portable, macOS ARM64/Intel, Linux DEB/AppImage x64/ARM64, 5 standalone CLI targets) with CycloneDX SBOMs &amp; notices.</li>
              <li><code className="mono-inline" data-ltr="true">{PROOF.catalogModels.toLocaleString()}</code> catalog models indexed offline across <code className="mono-inline" data-ltr="true">{PROOF.catalogLanguages}</code> languages; <code className="mono-inline" data-ltr="true">{PROOF.catalogExecuted.toLocaleString()}</code> catalog + <code className="mono-inline" data-ltr="true">{PROOF.uniqueExecutedCheckpoints.toLocaleString()}</code> total checkpoints executed across <code className="mono-inline" data-ltr="true">{PROOF.runtimeFamilies}</code> local runtimes (<code className="mono-inline" data-ltr="true">{PROOF.executionReceipts.toLocaleString()}</code> receipts).</li>
              <li>Desktop expanded across 25 core routes / 26 views in Dark &amp; Warm-Paper Light themes, full Research OS planes, Local Whisper Audio, <code className="mono-inline" data-ltr="true">{PROOF.clinicalSkills}</code> Clinical Skills, and UIA-verified keyboard accessibility.</li>
            </ul>
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow eyebrow-caution">Qualification Posture</span>
              <h2 className="h2">Open External Gates (Never Hidden Behind Marketing).</h2>
            </div>
            <p className="lede">Verified directly against docs/qualification/EXTERNAL_GATES.md.</p>
          </div>
          <div className="table-wrap">
            <table className="spec-table">
              <thead>
                <tr>
                  <th>Gate Identifier</th>
                  <th>Current Status</th>
                  <th>Meaning for Evaluators</th>
                </tr>
              </thead>
              <tbody>
                {EXTERNAL_GATES.map((g) => (
                  <tr key={g.gate}>
                    <td className="mono" style={{ fontWeight: 600 }} data-ltr="true">{g.gate}</td>
                    <td><span className="pill pill-orange mono" data-ltr="true">{g.state}</span></td>
                    <td>{g.detail}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      </section>
    </main>
  );
}
