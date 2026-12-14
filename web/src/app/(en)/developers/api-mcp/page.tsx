import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { MCP_TOOLS, SERVE_ENDPOINTS } from "@/lib/capabilities-data";
import { pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/developers/api-mcp/",
  "Local API & MCP Server",
  "Connect local apps and coding agents to MedScale via medscale serve loopback HTTP endpoints or the 16-tool governed MCP server.",
  "en",
);

export default function DevelopersApiMcpPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/">Home</Link>
            <span aria-hidden="true">/</span>
            <Link href="/developers/">Developers</Link>
            <span aria-hidden="true">/</span>
            <span>Local API & MCP</span>
          </div>
          <span className="eyebrow">medscale mcp --stdio · medscale serve (127.0.0.1)</span>
          <h1 className="display display-sub">Sixteen MCP tools and loopback HTTP — governed by design.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            Run <code className="mono-inline" data-ltr="true">medscale mcp --stdio</code> (protocol 2025-03-26) for
            Claude Code, Codex, and OpenCode, or <code className="mono-inline" data-ltr="true">medscale serve</code> for
            strict localhost HTTP clients. Eleven tools run without a ConsentReceipt; five governed evaluation, interop,
            and workflow tools require an HMAC ConsentReceipt.
          </p>
          <div className="actions">
            <Link href="/developers/sdks/" className="btn btn-primary">
              Pair with TypeScript / Go SDKs <ArrowRight />
            </Link>
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">MCP Server Catalog</span>
              <h2 className="h2">All 16 tools with explicit ConsentReceipt boundaries.</h2>
            </div>
            <p className="lede">Built-in SSRF validation blocks private/metadata IPs automatically.</p>
          </div>
          <div className="table-wrap">
            <table className="spec-table">
              <thead>
                <tr>
                  <th>Tool Identifier</th>
                  <th>Domain</th>
                  <th>Authorization Gate</th>
                  <th>Capability</th>
                </tr>
              </thead>
              <tbody>
                {MCP_TOOLS.map((t) => (
                  <tr key={t.name}>
                    <td className="mono" style={{ fontSize: "0.82rem", fontWeight: 600 }} data-ltr="true">{t.name}</td>
                    <td>{t.domain}</td>
                    <td>
                      <span className={t.mode === "consent_receipt" ? "pill pill-orange" : "pill pill-blue"}>
                        {t.mode === "consent_receipt" ? "HMAC ConsentReceipt" : "Read-only"}
                      </span>
                    </td>
                    <td>{t.summary}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Loopback HTTP API</span>
              <h2 className="h2">Local-only REST endpoints (127.0.0.1 binding).</h2>
            </div>
            <p className="lede">Serves health checks, skills execution, clinical NLP, privacy redaction, and workflow approvals.</p>
          </div>
          <div className="table-wrap">
            <table className="spec-table">
              <thead>
                <tr>
                  <th>Method</th>
                  <th>Endpoint Pattern</th>
                  <th>Scope</th>
                  <th>Purpose</th>
                </tr>
              </thead>
              <tbody>
                {SERVE_ENDPOINTS.map((e) => (
                  <tr key={e.path}>
                    <td className="mono accent-blue" data-ltr="true">{e.method}</td>
                    <td className="mono" style={{ fontSize: "0.82rem" }} data-ltr="true">{e.path}</td>
                    <td><span className="pill">{e.scope}</span></td>
                    <td>{e.description}</td>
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
