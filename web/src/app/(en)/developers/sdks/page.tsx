import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { DeveloperWorkbench } from "@/components/DeveloperWorkbench";
import { PROOF } from "@/lib/proof";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/developers/sdks/",
  "SDKs & Cross-Platform Kits",
  "Integrate MedScale from Python, TypeScript, stdlib Go, WebAssembly/Node (@medscale/kit-web), Swift, Kotlin Android, Flutter, React Native, and Clinical Skills.",
  "en",
);

const PACKAGES = [
  { name: "Python Clinical Evidence Package", dir: "integrations/clinical-evidence-python", href: docs.python, summary: "De-identification, NER extraction, re-identification, Clinical Worker bridge & 74 Skills support." },
  { name: "TypeScript SDK (@medscale/sdk)", dir: "integrations/medscale-sdk-ts", href: docs.tsSdk, summary: "Typed GovernedWorkflowClient, preflight/preview/status polling & parseWorkflowResponse guards." },
  { name: "Web & Node ONNX Kit (@medscale/kit-web)", dir: "integrations/medscale-kit-web", href: docs.webKit, summary: "Run pinned INT8 (~70 MB) & FP16/FP32 ONNX clinical PII models inside browsers or Node.js offline after load." },
  { name: "Go REST Client (stdlib only)", dir: "integrations/medscale-sdk-go", href: docs.goSdk, summary: "Zero third-party dependency Go client built on net/http with HTTPS enforcement for non-loopback hosts." },
  { name: "Cross-Platform Mobile Kits", dir: "integrations/medscale-cross-platform", href: docs.mobileKits, summary: "Shared fixtures & parity tests across Swift iOS, Android Kotlin NNAPI, Flutter & React Native." },
  { name: `Clinical Skills (${PROOF.clinicalSkills} SKILL.md modules)`, dir: "integrations/medscale-skills", href: docs.skills, summary: "Drop-in agent instruction packs compatible with Desktop Studio, Claude Code, Codex & OpenCode." },
] as const;

export default function DevelopersSdksPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/">Home</Link>
            <span aria-hidden="true">/</span>
            <Link href="/developers/">Developers</Link>
            <span aria-hidden="true">/</span>
            <span>SDKs & Cross-Platform</span>
          </div>
          <span className="eyebrow">SDKs, Web ONNX & Mobile Kits</span>
          <h1 className="display display-sub">Every major stack wired to one verification standard.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            Shared model contracts, identical synthetic test fixtures, and uniform consent/privacy semantics across
            server, browser, CLI, and mobile clients.
          </p>
          <div className="actions">
            <Link href="/download/" className="btn btn-primary">
              Download CLI & Desktop <ArrowRight />
            </Link>
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Package Directory</span>
              <h2 className="h2">Direct links to every maintained SDK in the monorepo.</h2>
            </div>
            <p className="lede">Apache-2.0 workspace packages integrated directly from source trees in integrations/.</p>
          </div>
          <div className="grid-2">
            {PACKAGES.map((p) => (
              <a key={p.dir} href={p.href} target="_blank" rel="noopener noreferrer" className="surface-card" style={{ textDecoration: "none" }}>
                <span className="mono accent-blue" style={{ fontSize: "0.78rem" }} data-ltr="true">{p.dir}</span>
                <h3 className="h3">{p.name}</h3>
                <p className="body">{p.summary}</p>
                <span className="text-link">View source & README</span>
              </a>
            ))}
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Code Examples</span>
              <h2 className="h2">Try any language tab interactively.</h2>
            </div>
            <p className="lede">Switch tabs to compare API ergonomics across Python, TS, Web ONNX, Go, MCP, and Flutter.</p>
          </div>
          <DeveloperWorkbench />
        </div>
      </section>
    </main>
  );
}
