import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { DeveloperWorkbench } from "@/components/DeveloperWorkbench";
import { PROOF } from "@/lib/proof";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/developers/",
  "مركز المطورين",
  "التكامل مع MedScale عبر أداة CLI ذات 52 أمراً، وخادم HTTP المحلي (medscale serve)، وخادم MCP من 16 أداة، وحزم Python وTypeScript وGo و@medscale/kit-web والهواتف.",
  "ar",
);

const SURFACES_AR = [
  { href: "/ar/developers/cli/", badge: "52 أمراً", title: "أداة CLI أصلية بلغة Rust", desc: "دون الحاجة إلى مفسّر Python، زمن إقلاع ~36 مللي ثانية، وصول آمن لخزائن SQLCipher وعقود JSON حتمية." },
  { href: "/ar/developers/api-mcp/", badge: "16 MCP + 11 HTTP", title: "API المحلي وخادم MCP", desc: "شغّل medscale serve على 127.0.0.1 أو اعرض 16 أداة MCP للقراءة وإيصالات ConsentReceipt عبر stdio." },
  { href: "/ar/developers/sdks/", badge: "7 لغات ومنصات", title: "حزم SDKs والمنصات المتعددة", desc: "Python وTypeScript وGo (stdlib) و@medscale/kit-web ONNX وSwift وKotlin وFlutter وReact Native." },
  { href: "/ar/benchmarks/", badge: "نتائج مقاسة", title: "اختبارات الأداء والقياسات", desc: "مقارنات قابلة للتكرار لأداة CLI وRust الخالص مقابل ORT وPython وجودة تفريغ Whisper." },
] as const;

export default function ArabicDevelopersPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/ar/">الرئيسية</Link>
            <span aria-hidden="true">/</span>
            <span>المطورون</span>
          </div>
          <span className="eyebrow"><bdi dir="ltr">CLI · Loopback API · MCP · SDKs · Mobile</bdi></span>
          <h1 className="display display-sub">دمج الذكاء الصحي المحلي بعقود واضحة وموحدة.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            مجموعة عقود برمجية واحدة تمتد عبر سطح المكتب والطرفية وواجهة <bdi dir="ltr">REST</bdi> المحلية وبروتوكول{" "}
            <bdi dir="ltr">MCP</bdi> ومتصفحات <bdi dir="ltr">WebAssembly</bdi> والهواتف — مدققة بأكثر من{" "}
            <bdi dir="ltr">{PROOF.rustTestsFloor}+</bdi> اختبار Rust وحزم التطابق عبر المنصات.
          </p>
          <div className="actions">
            <Link href="/ar/download/" className="btn btn-primary">
              تنزيل CLI وسطح المكتب <ArrowRight />
            </Link>
            <a href={docs.cliSrc} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              استعراض حزمة CLI على GitHub
            </a>
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">منصة البدء السريع</span>
              <h2 className="h2">بدّل بين لغات البرمجة وانسخ أمثلة البدء المتحققة.</h2>
            </div>
            <p className="lede">يطابق كل مثال نقاط الدخول الفعلية داخل <code className="mono-inline" data-ltr="true">crates/</code> و<code className="mono-inline" data-ltr="true">integrations/</code>.</p>
          </div>
          <DeveloperWorkbench locale="ar" />
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">مراجع المطورين</span>
              <h2 className="h2">استكشف كل سطح تكامل بالتفصيل الهندسي الكامل.</h2>
            </div>
            <p className="lede">فهارس الأوامر التفصيلية وحدود موافقة MCP وأدلة تطوير الأجهزة المحمولة.</p>
          </div>
          <div className="grid-2">
            {SURFACES_AR.map((s) => (
              <Link key={s.href} href={s.href} className="surface-card" style={{ textDecoration: "none" }}>
                <span className="pill pill-blue" style={{ justifySelf: "start" }}>{s.badge}</span>
                <h3 className="h3">{s.title}</h3>
                <p className="body">{s.desc}</p>
                <span className="text-link">فتح الدليل <ArrowRight size={14} /></span>
              </Link>
            ))}
          </div>
        </div>
      </section>
    </main>
  );
}
