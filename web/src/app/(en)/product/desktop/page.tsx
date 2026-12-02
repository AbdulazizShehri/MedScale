import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { Shot } from "@/components/Shot";
import { DESKTOP_ROUTES } from "@/lib/capabilities-data";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/product/desktop/",
  "MedScale Desktop",
  "Inside MedScale Desktop: 26 native Tauri + Rust views, Obsidian dark and Warm Paper light themes, keyboard palette Ctrl+K, resizable inspectors, and offline vaults.",
  "en",
);

export default function ProductDesktopPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/">Home</Link>
            <span aria-hidden="true">/</span>
            <Link href="/product/">Product</Link>
            <span aria-hidden="true">/</span>
            <span>MedScale Desktop</span>
          </div>
          <span className="eyebrow">Native Application · Tauri + Rust Core</span>
          <h1 className="display display-sub">26 coordinated views. Zero browser bloat.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            MedScale Desktop pairs a crisp React presentation layer with an in-process Rust Core authority host. The
            WebView enforces offline CSP, persists no PHI in browser storage, and locks cleanly into an SQLCipher vault.
          </p>
          <div className="actions">
            <Link href="/download/" className="btn btn-primary">
              Download Desktop Beta <ArrowRight />
            </Link>
            <a href={docs.desktopGuide} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              Desktop User Guide
            </a>
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Keyboard-First Ergonomics</span>
              <h2 className="h2">Command Palette, Light & Dark contrast, and Resizable Inspectors.</h2>
            </div>
            <p className="lede">
              Press Ctrl/Cmd+K anywhere to jump across routes or lock the workspace; press Ctrl/Cmd+B to collapse the
              rail for laptop focus.
            </p>
          </div>
          <div className="grid-2">
            <Shot shotKey="homeDark" lightKey="homeLight" label="Home Command Overview · Dark & Light switch" eager />
            <Shot shotKey="paletteDark" label="Ctrl+K Command Palette & navigation actions" />
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Complete Route Map</span>
              <h2 className="h2">All 26 Desktop screens organized across seven workgroups.</h2>
            </div>
            <p className="lede">
              Every control reads and mutates state strictly through audited Rust Core IPC channels.
            </p>
          </div>
          <div className="table-wrap">
            <table className="spec-table">
              <thead>
                <tr>
                  <th>Area</th>
                  <th>Screen</th>
                  <th>Route</th>
                  <th>Verified Workflow</th>
                </tr>
              </thead>
              <tbody>
                {DESKTOP_ROUTES.map((r) => (
                  <tr key={r.name}>
                    <td><span className="pill">{r.group}</span></td>
                    <td><strong style={{ color: "var(--ink)" }}>{r.name}</strong></td>
                    <td className="mono accent-blue" data-ltr="true">{r.route}</td>
                    <td>{r.summary}</td>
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
