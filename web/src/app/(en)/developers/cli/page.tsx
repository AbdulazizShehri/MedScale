import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { CLI_COMMAND_GROUPS } from "@/lib/capabilities-data";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/developers/cli/",
  "CLI Reference",
  "Complete guide to all 52 MedScale CLI subcommands, encrypted vault env vars, deterministic exit codes (0–3), and standalone binary installation.",
  "en",
);

export default function DevelopersCliPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/">Home</Link>
            <span aria-hidden="true">/</span>
            <Link href="/developers/">Developers</Link>
            <span aria-hidden="true">/</span>
            <span>CLI Reference</span>
          </div>
          <span className="eyebrow">medscale CLI · Zero Dependencies</span>
          <h1 className="display display-sub">52 commands over the exact Rust authority host.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            One self-contained binary for Windows, macOS (ARM64/x64), and Linux (x64/ARM64). No Python interpreter, no
            Docker daemon, ~36 ms cold startup, and strict <code className="mono-inline" data-ltr="true">--json</code> automation envelopes.
          </p>
          <div className="actions">
            <Link href="/download/" className="btn btn-primary">
              Download CLI Archives <ArrowRight />
            </Link>
            <a href={docs.cli} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              Read CLI_PRODUCT_GUIDE.md
            </a>
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Command Inventory</span>
              <h2 className="h2">Core CLI workflows grouped by capability plane.</h2>
            </div>
            <p className="lede">Passphrases stay isolated in MEDSCALE_PASSPHRASE or recovery env vars — never CLI argv.</p>
          </div>
          <div className="grid-2">
            {CLI_COMMAND_GROUPS.map((g) => (
              <div key={g.category} className="surface-card">
                <h3 className="h3">{g.category}</h3>
                <div className="stack" style={{ gap: "10px" }}>
                  {g.commands.map((c) => (
                    <div key={c.cmd} style={{ paddingBlockEnd: "8px", borderBlockEnd: "1px solid var(--line)" }}>
                      <code className="mono" style={{ color: "var(--ink)", fontSize: "0.84rem", fontWeight: 600 }} data-ltr="true">
                        {c.cmd}
                      </code>
                      <p className="body" style={{ fontSize: "0.84rem" }}>{c.summary}</p>
                    </div>
                  ))}
                </div>
              </div>
            ))}
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Automation Contract</span>
              <h2 className="h2">Stable exit codes and clean stdout/stderr separation.</h2>
            </div>
            <p className="lede">Safe for CI pipelines and subprocess bridges.</p>
          </div>
          <div className="table-wrap">
            <table className="spec-table">
              <thead>
                <tr>
                  <th>Exit Code</th>
                  <th>Condition</th>
                  <th>Stream Behavior (<code className="mono-inline" data-ltr="true">--json</code>)</th>
                </tr>
              </thead>
              <tbody>
                <tr><td className="mono accent-blue" data-ltr="true">0</td><td>Success</td><td>Prints exactly one JSON object on stdout; zero secret values emitted</td></tr>
                <tr><td className="mono" data-ltr="true">1</td><td>Runtime / Authority Failure</td><td>Human error reason prefixed with <code className="mono-inline" data-ltr="true">error:</code> on stderr</td></tr>
                <tr><td className="mono" data-ltr="true">2</td><td>Usage Error</td><td>Unknown command or malformed argument flag</td></tr>
                <tr><td className="mono accent-orange" data-ltr="true">3</td><td>Structured <code className="mono-inline" data-ltr="true">--json</code> Failure</td><td>JSON envelope (<code className="mono-inline" data-ltr="true">error</code>, <code className="mono-inline" data-ltr="true">code</code>, <code className="mono-inline" data-ltr="true">message</code>) on stderr; stdout remains empty</td></tr>
              </tbody>
            </table>
          </div>
        </div>
      </section>
    </main>
  );
}
