import Link from "next/link";
import type { Metadata } from "next";
import { Header } from "@/components/Header";
import { Footer } from "@/components/Footer";
import { ArrowRight } from "@/components/Icons";
import { display, inter, mono } from "@/lib/fonts";
import { asset, siteOrigin } from "@/lib/site";
import "./globals.css";

export const metadata: Metadata = {
  metadataBase: new URL(siteOrigin.endsWith("/") ? siteOrigin : `${siteOrigin}/`),
  title: "404 — Page Not Found · MedScale",
  description: "Requested MedScale page was not found.",
  icons: {
    icon: [
      { url: asset("/brand/medscale-favicon.svg"), type: "image/svg+xml" },
      { url: asset("/brand/favicon-32.png"), type: "image/png", sizes: "32x32" },
    ],
    apple: asset("/brand/apple-touch-icon.png"),
  },
};

export default function GlobalNotFound() {
  return (
    <html lang="en" className={`${inter.variable} ${display.variable} ${mono.variable}`}>
      <body>
        <a href="#main" className="skip-link">
          Skip to main content
        </a>
        <Header locale="en" />
        <main id="main" className="shell page-hero" style={{ minHeight: "60vh", alignContent: "center" }}>
          <span className="eyebrow">404</span>
          <h1 className="display display-sub">
            Nothing at this path.
            <br />
            <span className="mute">Start from the front door.</span>
          </h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            Explore the verified desktop release, browse all 2,266 catalog models, or jump straight to documentation.
          </p>
          <div className="actions">
            <Link className="btn btn-primary" href="/">
              Back to MedScale <ArrowRight />
            </Link>
            <Link className="btn btn-secondary" href="/download/">
              Download Beta
            </Link>
            <Link className="btn btn-secondary" href="/docs/">
              Documentation
            </Link>
          </div>
        </main>
        <Footer locale="en" />
      </body>
    </html>
  );
}
