import type { Metadata, Viewport } from "next";
import { Header } from "@/components/Header";
import { Footer } from "@/components/Footer";
import { display, inter, mono } from "@/lib/fonts";
import { asset, siteOrigin } from "@/lib/site";
import "../../globals.css";

export const viewport: Viewport = {
  width: "device-width",
  initialScale: 1,
  themeColor: "#080808",
  colorScheme: "dark",
};

export const metadata: Metadata = {
  metadataBase: new URL(siteOrigin.endsWith("/") ? siteOrigin : `${siteOrigin}/`),
  title: { default: "MedScale — نظام الذكاء السريري المحلي", template: "%s · MedScale" },
  description:
    "مقياس جديد للذكاء الصحي: تطبيق سطح مكتب وأداة أوامر حرة ومفتوحة المصدر تعمل محلياً بالأدلة الموثقة وحماية الخصوصية.",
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
    locale: "ar_SA",
    images: [{ url: "og.png", width: 1200, height: 630, alt: "MedScale — نظام الذكاء السريري المحلي" }],
  },
  twitter: { card: "summary_large_image", images: ["og.png"] },
};

export default function ArabicLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="ar" dir="rtl" className={`${inter.variable} ${display.variable} ${mono.variable}`}>
      <body>
        <a href="#main" className="skip-link">
          تخطَّ إلى المحتوى الرئيسي
        </a>
        <Header locale="ar" />
        {children}
        <Footer locale="ar" />
      </body>
    </html>
  );
}
