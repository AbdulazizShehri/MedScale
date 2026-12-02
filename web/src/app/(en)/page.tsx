import Link from "next/link";
import { ArrowRight, GitHub } from "@/components/Icons";
import { Shot } from "@/components/Shot";
import { JsonLd } from "@/components/JsonLd";
import { AuthorityLattice } from "@/components/AuthorityLattice";
import { WorkspaceShowcase } from "@/components/WorkspaceShowcase";
import { ModelLifecycleDemo } from "@/components/ModelLifecycleDemo";
import { PrivacyArchitectureDemo } from "@/components/PrivacyArchitectureDemo";
import { DocumentPipelineDemo } from "@/components/DocumentPipelineDemo";
import { EvidenceExample } from "@/components/EvidenceExample";
import { MedAgentGovernanceFlow } from "@/components/MedAgentGovernanceFlow";
import { DeveloperWorkbench } from "@/components/DeveloperWorkbench";
import { BenchmarkCharts } from "@/components/BenchmarkCharts";
import { PROOF } from "@/lib/proof";
import { docs, github, pageMeta, siteOrigin, sponsors } from "@/lib/site";

export const metadata = pageMeta(
  "/",
  "MedScale — Clinical Intelligence OS",
  "A new scale of health intelligence. Free, open-source clinical workspace, local models, document intelligence, cited evidence and governed workflows running on your device.",
  "en",
);

export default function HomePage() {
  const softwareSchema = {
    "@context": "https://schema.org",
    "@type": "SoftwareApplication",
    name: "MedScale",
    applicationCategory: "HealthApplication",
    operatingSystem: "Windows, macOS, Linux",
    softwareVersion: "0.1.0-beta.1",
    license: "https://github.com/AbdulazizShehri/MedScale/blob/main/LICENSE",
    url: siteOrigin,
    offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
  };

  return (
    <main id="main">
      <JsonLd data={softwareSchema} />

      {/* Section A — Hero (Value Proposition + Immediate OS Download + Real Desktop Frame Above Fold) */}
      <section className="hero-sec">
        <div className="shell">
          <div className="hero-split">
            <div className="stack" style={{ gap: "14px" }}>
              <div style={{ display: "flex", flexWrap: "wrap", alignItems: "center", gap: "10px" }}>
                <span className="pill pill-blue">Free & Open Source · Windows, macOS, Linux</span>
                <span className="pill pill-orange">Engineering Beta v0.1.0-beta.1</span>
              </div>

              <h1 className="display">A new scale of health intelligence.</h1>

              <p className="lede">
                A free, local-first clinical workspace, model runtime, and biomedical NLP developer suite. Inspect
                records, analyze documents, verify cited evidence, and de-identify sensitive text entirely on your own
                hardware — with zero cloud accounts or hidden telemetry.
              </p>

              <div className="actions" style={{ marginBlockStart: "6px" }}>
                <Link href="/download/" className="btn btn-primary">
                  Download MedScale <ArrowRight />
                </Link>
                <Link href="/product/" className="btn btn-secondary">
                  Explore the product
                </Link>
                <a href={github} target="_blank" rel="noopener noreferrer" className="btn btn-ghost" aria-label="MedScale source repository on GitHub">
                  <GitHub size={16} /> GitHub
                </a>
              </div>

              <p className="body" style={{ fontSize: "0.82rem", color: "var(--ink-3)" }}>
                {"Built for synthetic workspaces + licensed nonpatient audio & evaluation; real patient records, clinical decisions and production deployments are not authorized."}
              </p>
            </div>

            <div>
              <Shot
                shotKey="homeDark"
                lightKey="homeLight"
                label="Desktop v0.1.0-beta.1 · Home review queue & authority rail"
                eager
              />
            </div>
          </div>

          <div className="proof-row" style={{ marginBlockStart: "clamp(28px, 4vw, 44px)" }}>
            <div className="proof-item">
              <strong>{PROOF.catalogModels.toLocaleString()}</strong>
              <span>Catalog models indexed offline</span>
              <small>{PROOF.catalogLanguages} languages · {PROOF.catalogFamilies} model families</small>
            </div>
            <div className="proof-item">
              <strong>{PROOF.uniqueExecutedCheckpoints.toLocaleString()}</strong>
              <span>Unique executed checkpoints</span>
              <small>{PROOF.executionReceipts.toLocaleString()} receipts · {PROOF.runtimeFamilies} local runtime families</small>
            </div>
            <div className="proof-item">
              <strong>36 ms</strong>
              <span>Native Rust CLI cold start</span>
              <small>11.7 MB loopback service RAM vs 158 MB Python baseline</small>
            </div>
            <div className="proof-item">
              <strong>{PROOF.clinicalSkills} Skills</strong>
              <span>Portable SKILL.md workflows</span>
              <small>26 Desktop views · 52 CLI cmds · 16 MCP tools</small>
            </div>
          </div>
        </div>
      </section>

      {/* Section B — The MedScale Ecosystem */}
      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Architecture · The work is the interface</span>
              <h2 className="h2">One unified ecosystem anchored by a local Rust authority.</h2>
            </div>
            <p className="lede">
              Desktop interfaces, CLI pipelines, Research workspaces, local models, Clinical Skills, MCP agents, and
              cross-platform SDKs all talk through one verifiable core — never bypassing storage locks or egress policy.
            </p>
          </div>
          <AuthorityLattice locale="en" />
        </div>
      </section>

      {/* Section C — Interactive Product Exploration (12 Real Desktop Capabilities) */}
      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Real Desktop Software · Light & Dark Surfaces</span>
              <h2 className="h2">Twelve clinical, privacy, and research views in one native app.</h2>
            </div>
            <p className="lede">
              Explore twelve real screens captured directly from verified v0.1.0-beta.1 builds running synthetic
              workspace fixtures — switch dark and light clinical surfaces inline.
            </p>
          </div>
          <WorkspaceShowcase />
        </div>
      </section>

      {/* Section D — Local Intelligence (Warm Paper Contrast Surface) */}
      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Local Intelligence · 7 Runtime Families</span>
              <h2 className="h2">Discover, verify, admit, and run open medical models offline.</h2>
            </div>
            <p className="lede">
              You never need deep ML experience to inspect hardware compatibility. MedScale checks weights before
              admission, enforces SHA-256 commit pinning, and keeps oversize exports strictly transparent.
            </p>
          </div>
          <ModelLifecycleDemo locale="en" />
          <div className="actions">
            <Link href="/models/" className="btn btn-primary">
              Browse all {PROOF.catalogModels.toLocaleString()} catalog models <ArrowRight />
            </Link>
            <Link href="/product/intelligence/" className="btn btn-secondary">
              Explore Local Intelligence & Skills
            </Link>
          </div>
        </div>
      </section>

      {/* Section E — Privacy by Architecture */}
      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Privacy Engineering · Default-Deny Network</span>
              <h2 className="h2">Encrypted vaults, reversible policy control, and honest risk checks.</h2>
            </div>
            <p className="lede">
              SQLCipher storage, OS keychain secrets, bidirectional Arabic/English RTL safety, HIPAA/GDPR/Saudi PDPL
              redaction presets, and quantitative k-anonymity scoring execute locally without third-party API calls.
            </p>
          </div>
          <div className="grid-2" style={{ alignItems: "start", gap: "24px" }}>
            <PrivacyArchitectureDemo locale="en" />
            <Shot
              shotKey="privacyDark"
              lightKey="privacyLight"
              label="Privacy Studio · Saudi PDPL RTL isolation & re-identification risk"
            />
          </div>
          <div className="actions">
            <Link href="/privacy/" className="btn btn-secondary">
              Examine full Privacy Architecture <ArrowRight />
            </Link>
          </div>
        </div>
      </section>

      {/* Section F — Document Intelligence */}
      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Multimodal Intake · Bounded & Auditable</span>
              <h2 className="h2">Documents, imaging, audio, ECG signals, and interchange formats.</h2>
            </div>
            <p className="lede">
              Different file formats support different local operations. MedScale separates extraction, optical paths,
              DICOM header scrubbing, Whisper ASR, and healthcare schema validation without overclaiming parity.
            </p>
          </div>
          <DocumentPipelineDemo locale="en" />
          <div className="actions">
            <Link href="/product/documents/" className="btn btn-secondary">
              Document & Modality Matrix <ArrowRight />
            </Link>
            <Link href="/product/interoperability/" className="btn btn-secondary">
              FHIR R4 & Healthcare Interoperability
            </Link>
          </div>
        </div>
      </section>

      {/* Section G — Evidence & Research (Warm Paper Surface) */}
      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Evidence First. Action Second.</span>
              <h2 className="h2">Research workspaces where citations, conflicts, and retractions stay visible.</h2>
            </div>
            <p className="lede">
              Separate verified record spans from missing slots, unit mismatches, or retracted studies — then explore
              snapshots cleanly across SQL analytics and Research Canvas workspaces.
            </p>
          </div>
          <div className="stack" style={{ gap: "24px" }}>
            <EvidenceExample locale="en" />
            <div className="grid-2">
              <Shot shotKey="evidenceDark" lightKey="evidenceLight" defaultSurface="light" label="Evidence Workspace · Retraction & digest checks" />
              <Shot shotKey="researchDark" label="Research OS · 8 local compute & analytics planes" />
            </div>
          </div>
          <div className="actions">
            <Link href="/research/" className="btn btn-primary">
              Explore Research Workspace <ArrowRight />
            </Link>
            <Link href="/solutions/" className="btn btn-secondary">
              See domain Solutions
            </Link>
          </div>
        </div>
      </section>

      {/* Section H — MedAgent Governance */}
      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Governed Agency · Stop on Uncertainty</span>
              <h2 className="h2">Agents that propose with receipts — and halt safely on UNKNOWN.</h2>
            </div>
            <p className="lede">
              MedAgent screens inputs for prompt injection, binds every step to local source hashes, pauses writes for an
              HMAC ConsentReceipt, and refuses blind retries when outcomes are uncertain.
            </p>
          </div>
          <MedAgentGovernanceFlow />
          <div className="actions">
            <Link href="/product/medagent/" className="btn btn-secondary">
              How MedAgent governance works <ArrowRight />
            </Link>
          </div>
        </div>
      </section>

      {/* Section I — Developers, CLI, API, MCP & SDKs */}
      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Developers & Cross-Platform Kits</span>
              <h2 className="h2">Build on native CLI, loopback HTTP, MCP tools, or seven language SDKs.</h2>
            </div>
            <p className="lede">
              Whether scripting workflows in Python, querying from Go/TypeScript, exposing 16 MCP tools to coding
              agents, or running ONNX inside browsers and mobile apps, every surface speaks one contract.
            </p>
          </div>
          <DeveloperWorkbench />
          <div className="actions">
            <Link href="/developers/" className="btn btn-primary">
              Developer Hub <ArrowRight />
            </Link>
            <Link href="/developers/cli/" className="btn btn-secondary">
              52 CLI Commands
            </Link>
            <Link href="/developers/api-mcp/" className="btn btn-secondary">
              Loopback API & MCP
            </Link>
            <Link href="/developers/sdks/" className="btn btn-secondary">
              All SDKs & Kits
            </Link>
          </div>
        </div>
      </section>

      {/* Section J — Engineering Benchmarks (Warm Paper alternating contrast before Closing Teal Band) */}
      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Measured Engineering Performance</span>
              <h2 className="h2">Sub-40ms cold boot and 11.7 MB footprint — benchmarked against source fixtures.</h2>
            </div>
            <p className="lede">
              Native Rust eliminates interpreter cold-boot latency while delivering identical NER entity span parity and
              verified non-patient Whisper transcription locally.
            </p>
          </div>
          <BenchmarkCharts />
          <div className="actions">
            <Link href="/benchmarks/" className="btn btn-secondary">
              View methodology & reproduction commands <ArrowRight />
            </Link>
          </div>
        </div>
      </section>

      {/* Section K — Single Approved Teal Band: Download & Immediate Value */}
      <section className="sec band">
        <div className="shell">
          <div className="band-split">
            <div className="stack">
              <span className="eyebrow">Engineering Beta · v0.1.0-beta.1</span>
              <h2 className="h2">Download standalone binaries. Zero accounts, zero telemetry.</h2>
              <p className="lede">
                Every binary is published from immutable release workflows with CycloneDX SBOMs, third-party notices,
                and SHA-256 verification manifests across Windows, macOS, and Linux.
              </p>
              <div className="actions">
                <Link href="/download/" className="btn btn-primary">
                  Download MedScale <ArrowRight />
                </Link>
                <Link href="/changelog/" className="btn btn-secondary">
                  Release Notes & Gates
                </Link>
              </div>
            </div>
            <div className="surface-card">
              <strong style={{ color: "var(--ink)" }}>Available deliverables (13 artifacts)</strong>
              <ul className="factList">
                <li>Windows NSIS Setup (.exe) & Portable ZIP</li>
                <li>macOS Apple Silicon & Intel (.dmg)</li>
                <li>Linux x64 & ARM64 (.deb & AppImage)</li>
                <li>Standalone CLI archives across 5 targets</li>
              </ul>
            </div>
          </div>
        </div>
      </section>

      {/* Section L — Open Governance & Community */}
      <section className="sec sec-tight">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Open Source · Apache-2.0</span>
              <h2 className="h2">Transparent governance, reproducible engineering, and open collaboration.</h2>
            </div>
            <div className="stack">
              <p className="body">
                Inspect all {PROOF.specs} technical specs, {PROOF.rustTestsFloor}+ passing Rust tests, and open
                qualification gates in the public repository.
              </p>
              <div className="actions" style={{ marginBlockStart: "4px" }}>
                <Link href="/community/" className="btn btn-secondary">
                  Community & Contributing
                </Link>
                <Link href="/security/" className="btn btn-secondary">
                  Security & Threat Model
                </Link>
                <a href={docs.readme} target="_blank" rel="noopener noreferrer" className="btn btn-ghost">
                  README
                </a>
                <a href={sponsors} target="_blank" rel="noopener noreferrer" className="btn btn-ghost">
                  Sponsors
                </a>
              </div>
            </div>
          </div>
        </div>
      </section>
    </main>
  );
}
