import Link from "next/link";
import { DownloadCenter } from "@/components/DownloadCenter";
import { pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/download/",
  "تنزيل MedScale",
  "تنزيل حزم MedScale الموثقة لأنظمة Windows وmacOS وLinux مع بصمات SHA-256 وملفات SBOM وإرشادات التشغيل الآمن.",
  "ar",
);

export default function ArabicDownloadPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/ar/">الرئيسية</Link>
            <span aria-hidden="true">/</span>
            <span>التنزيل</span>
          </div>
          <span className="eyebrow">تنزيل مباشر · مفتوح المصدر ومجاني</span>
          <h1 className="display display-sub">احصل على إصدار MedScale التجريبي.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            حزم تثبيت رسمية من البناء غير القابل للتعديل <code className="mono-inline" data-ltr="true">v0.1.0-beta.1</code> لأنظمة{" "}
            <bdi dir="ltr">Windows</bdi> و <bdi dir="ltr">macOS</bdi> و <bdi dir="ltr">Linux</bdi> وأدوات <bdi dir="ltr">CLI</bdi>، مرفقة كاملةً ببصمات التحقق.
          </p>
        </div>
      </section>

      <section className="sec sec-tight">
        <div className="shell">
          <DownloadCenter locale="ar" />
        </div>
      </section>
    </main>
  );
}
