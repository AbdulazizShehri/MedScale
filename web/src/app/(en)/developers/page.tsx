import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { DeveloperWorkbench } from "@/components/DeveloperWorkbench";
import { PROOF } from "@/lib/proof";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/developers/",
  "Developers",
  "Build with MedScale via the 52-command Rust CLI, loopback HTTP API (medscale serve), 16-tool MCP server, Python/TypeScript/Go SDKs, Web ONNX Kit, and mobile kits.",
  "en",
);

const SURFACES = [
  { href: "/developers/cli/", badge: "52 Commands", title: "Native Rust CLI", desc: "Zero Python runtime needed, ~36 ms cold start, SQLCipher vault access, JSON contracts & exit codes." },
  { href: "/developers/api-mcp/", badge: "16 MCP + 11 HTTP", title: "Loopback API & MCP Server", desc: "Run medscale serve on 127.0.0.1 or expose 16 read/ConsentReceipt MCP tools over stdio." },
  { href: "/developers/sdks/", badge: "7 Languages", title: "SDKs & Cross-Platform Kits", desc: "Python, TypeScript, stdlib Go, @medscale/kit-web ONNX, Swift, Kotlin, Flutter & React Native." },
  { href: "/benchmarks/", badge: "Measured", title: "Performance Benchmarks", desc: "Reproducible CLI, pure-Rust vs ORT/Python, throughput & Whisper speech measurements." },
] as const;

export default function DevelopersPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/">Home</Link>
            <span aria-hidden="true">/</span>
            <span>Developers</span>
          </div>
          <span className="eyebrow">CLI · Loopback API · MCP · SDKs · Mobile</span>
          <h1 className="display display-sub">Integrate local health intelligence cleanly.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            One set of contracts across Desktop, terminal, loopback REST, Model Context Protocol, browser WebAssembly,
            and mobile platforms — audited by {PROOF.rustTestsFloor}+ Rust tests and cross-platform parity suites.
          </p>
          <div className="actions">
            <Link href="/download/" className="btn btn-primary">
              Download CLI & Desktop <ArrowRight />
            </Link>
            <a href={docs.cliSrc} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              Inspect CLI Crate on GitHub
            </a>
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Quickstart Workbench</span>
              <h2 className="h2">Switch languages and copy verified starter snippets.</h2>
            </div>
            <p className="lede">Every snippet mirrors actual repository entrypoints in crates/ and integrations/.</p>
          </div>
          <DeveloperWorkbench />
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Developer References</span>
              <h2 className="h2">Explore every integration surface in depth.</h2>
            </div>
            <p className="lede">Detailed command catalogs, MCP consent boundaries, and mobile SDK guides.</p>
          </div>
          <div className="grid-2">
            {SURFACES.map((s) => (
              <Link key={s.href} href={s.href} className="surface-card" style={{ textDecoration: "none" }}>
                <span className="pill pill-blue" style={{ justifySelf: "start" }}>{s.badge}</span>
                <h3 className="h3">{s.title}</h3>
                <p className="body">{s.desc}</p>
                <span className="text-link">Open guide <ArrowRight size={14} /></span>
              </Link>
            ))}
          </div>
        </div>
      </section>
    </main>
  );
}
