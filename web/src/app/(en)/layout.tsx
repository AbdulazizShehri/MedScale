import type { Metadata, Viewport } from "next";
import { Header } from "@/components/Header";
import { Footer } from "@/components/Footer";
import { display, inter, mono } from "@/lib/fonts";
import { asset, siteOrigin } from "@/lib/site";
import "../globals.css";

export const viewport: Viewport = {
  width: "device-width",
  initialScale: 1,
  themeColor: "#080808",
  colorScheme: "dark",
};

export const metadata: Metadata = {
  metadataBase: new URL(siteOrigin.endsWith("/") ? siteOrigin : `${siteOrigin}/`),
  title: { default: "MedScale — Clinical Intelligence OS", template: "%s · MedScale" },
  description:
    "A new scale of health intelligence. Local models, cited evidence, privacy engineering, and governed clinical tools in one free, open-source desktop app and CLI.",
  icons: {
    icon: [
      { url: asset("/brand/medscale-favicon.svg"), type: "image/svg+xml" },
      { url: asset("/brand/favicon-32.png"), type: "image/png", sizes: "32x32" },
    ],
    apple: asset("/brand/apple-touch-icon.png"),
  },
  openGraph: {
    siteName: "MedScale",
    type: "website",
    images: [{ url: "og.png", width: 1200, height: 630, alt: "MedScale — A new scale of health intelligence." }],
  },
  twitter: { card: "summary_large_image", images: ["og.png"] },
};

export default function EnglishLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="en" className={`${inter.variable} ${display.variable} ${mono.variable}`}>
      <body>
        <a href="#main" className="skip-link">
          Skip to main content
        </a>
        <Header locale="en" />
        {children}
        <Footer locale="en" />
      </body>
    </html>
  );
}
