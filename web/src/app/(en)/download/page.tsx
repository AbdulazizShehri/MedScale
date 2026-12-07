import Link from "next/link";
import { DownloadCenter } from "@/components/DownloadCenter";
import { publicRelease } from "@/lib/release";
import { pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/download/",
  "Download MedScale",
  "Download verified installers and standalone CLI archives for Windows, macOS (Apple Silicon & Intel), and Linux with SHA-256 checksums and SBOMs.",
  "en",
);

export default function DownloadPage() {
  let stageHeading = "Get MedScale.";
  if (publicRelease) {
    stageHeading = publicRelease.version.includes("-beta.")
      ? `Get MedScale Beta (${publicRelease.tag}).`
      : `Get MedScale ${publicRelease.tag}.`;
  }
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/">Home</Link>
            <span aria-hidden="true">/</span>
            <span>Download</span>
          </div>
          <span className="eyebrow">Verified Release Distribution · Free &amp; Local-First</span>
          <h1 className="display display-sub">{stageHeading}</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            Download directly from immutable release builds. Zero accounts, zero app stores, zero third-party installers,
            and every archive includes matching SHA-256 verification and CycloneDX SBOM files.
          </p>
        </div>
      </section>

      <section className="sec sec-tight">
        <div className="shell">
          <DownloadCenter locale="en" />
        </div>
      </section>
    </main>
  );
}
