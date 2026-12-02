import Link from "next/link";
import { asset, docs, github, sponsors } from "@/lib/site";

export function Footer({ locale = "en" }: { locale?: "en" | "ar" }) {
  const isAr = locale === "ar";
  const enTag = isAr ? <span className="pill" style={{ padding: "1px 6px", fontSize: "0.7rem" }} data-ltr="true">EN</span> : null;

  return (
    <footer
      style={{
        borderBlockStart: "1px solid var(--line)",
        backgroundColor: "var(--bg)",
        color: "var(--ink)",
        paddingBlock: "clamp(48px, 6vw, 72px) 32px",
      }}
    >
      <div className="shell">
        <div
          style={{
            display: "grid",
            gridTemplateColumns: "repeat(auto-fit, minmax(180px, 1fr))",
            gap: "32px 24px",
            marginBlockEnd: "40px",
          }}
        >
          <div style={{ gridColumn: "span 1", display: "grid", gap: "12px", alignContent: "start" }}>
            <Link href={isAr ? "/ar/" : "/"} style={{ display: "inline-flex", alignItems: "center", minHeight: 44 }}>
              <img
                src={asset("/brand/medscale-horizontal-white.svg")}
                alt="MedScale"
                width={132}
                height={22}
              />
            </Link>
            <p className="body" style={{ fontSize: "0.86rem", color: "var(--ink-3)" }}>
              {isAr
                ? "نظام ذكاء سريري محلي أولاً ومفتوح المصدر برخصة Apache-2.0. إصدار تجريبي هندسي v0.1.0-beta.1."
                : "Local-first Clinical Intelligence OS under Apache-2.0. Release v0.1.0-beta.1 — evidence first, action second."}
            </p>
          </div>

          <div className="stack" style={{ gap: "8px", alignContent: "start" }}>
            <h2 className="eyebrow" style={{ marginBlockEnd: "4px" }}>
              {isAr ? "المنتج" : "Product"}
            </h2>
            <Link className="footer-link" href={isAr ? "/ar/product/" : "/product/"}>
              {isAr ? "نظرة عامة على النظام" : "Platform Overview"}
            </Link>
            <Link className="footer-link" href="/product/desktop/">
              <span>{isAr ? "تطبيق سطح المكتب" : "MedScale Desktop"}</span> {enTag}
            </Link>
            <Link className="footer-link" href="/product/intelligence/">
              <span>{isAr ? "الذكاء المحلي والمهارات" : "Local Intelligence & Skills"}</span> {enTag}
            </Link>
            <Link className="footer-link" href="/product/medagent/">
              <span>MedAgent</span> {enTag}
            </Link>
            <Link className="footer-link" href="/product/documents/">
              <span>{isAr ? "ذكاء المستندات والصوت" : "Document Intelligence"}</span> {enTag}
            </Link>
            <Link className="footer-link" href="/product/interoperability/">
              <span>{isAr ? "التوافقية الطبية FHIR" : "Healthcare Interoperability"}</span> {enTag}
            </Link>
          </div>

          <div className="stack" style={{ gap: "8px", alignContent: "start" }}>
            <h2 className="eyebrow" style={{ marginBlockEnd: "4px" }}>
              {isAr ? "الأبحاث والمطورون" : "Research & Developers"}
            </h2>
            <Link className="footer-link" href={isAr ? "/ar/models/" : "/models/"}>
              {isAr ? "فهرس النماذج (2,266)" : "Model Catalog (2,266)"}
            </Link>
            <Link className="footer-link" href="/research/">
              <span>{isAr ? "بيئة الأبحاث والتحليلات" : "Research Workspace"}</span> {enTag}
            </Link>
            <Link className="footer-link" href="/solutions/">
              <span>{isAr ? "الحلول والاستخدامات" : "Solutions"}</span> {enTag}
            </Link>
            <Link className="footer-link" href="/developers/">
              <span>{isAr ? "مركز المطورين" : "Developer Hub"}</span> {enTag}
            </Link>
            <Link className="footer-link" href="/developers/cli/">
              <span>{isAr ? "مرجع الأوامر CLI" : "CLI Reference"}</span> {enTag}
            </Link>
            <Link className="footer-link" href="/developers/api-mcp/">
              <span>{isAr ? "واجهة HTTP وخادم MCP" : "Local API & MCP"}</span> {enTag}
            </Link>
            <Link className="footer-link" href="/developers/sdks/">
              <span>{isAr ? "حزم التطوير SDKs" : "SDKs & Cross-Platform"}</span> {enTag}
            </Link>
          </div>

          <div className="stack" style={{ gap: "8px", alignContent: "start" }}>
            <h2 className="eyebrow" style={{ marginBlockEnd: "4px" }}>
              {isAr ? "الثقة والموارد" : "Governance & Resources"}
            </h2>
            <Link className="footer-link" href={isAr ? "/ar/privacy/" : "/privacy/"}>
              {isAr ? "الخصوصية والامتثال المعماري" : "Privacy Architecture"}
            </Link>
            <Link className="footer-link" href="/security/">
              <span>{isAr ? "الأمان وسلسلة التوريد" : "Security & Supply Chain"}</span> {enTag}
            </Link>
            <Link className="footer-link" href="/benchmarks/">
              <span>{isAr ? "اختبارات الأداء" : "Benchmarks"}</span> {enTag}
            </Link>
            <Link className="footer-link" href="/changelog/">
              <span>{isAr ? "سجل الإصدارات" : "Changelog & Gates"}</span> {enTag}
            </Link>
            <Link className="footer-link" href="/faq/">
              <span>{isAr ? "الأسئلة الشائعة" : "FAQ"}</span> {enTag}
            </Link>
            <Link className="footer-link" href="/docs/">
              <span>{isAr ? "التوثيق الهندسي" : "Documentation"}</span> {enTag}
            </Link>
          </div>

          <div className="stack" style={{ gap: "8px", alignContent: "start" }}>
            <h2 className="eyebrow" style={{ marginBlockEnd: "4px" }}>
              {isAr ? "المشروع والمجتمع" : "Project"}
            </h2>
            <Link className="footer-link" href={isAr ? "/ar/download/" : "/download/"}>
              {isAr ? "تنزيل MedScale" : "Download MedScale"}
            </Link>
            <Link className="footer-link" href="/about/">
              <span>{isAr ? "عن MedScale" : "About MedScale"}</span> {enTag}
            </Link>
            <Link className="footer-link" href="/community/">
              <span>{isAr ? "المجتمع والمساهمة" : "Community"}</span> {enTag}
            </Link>
            <a className="footer-link" href={github} target="_blank" rel="noopener noreferrer">
              GitHub Repository
            </a>
            <a className="footer-link" href={docs.gates} target="_blank" rel="noopener noreferrer">
              Qualification Gates
            </a>
            <a className="footer-link" href={sponsors} target="_blank" rel="noopener noreferrer">
              Sponsors
            </a>
          </div>
        </div>

        <div
          style={{
            borderBlockStart: "1px solid var(--line)",
            paddingBlockStart: "20px",
            display: "flex",
            flexWrap: "wrap",
            justifyContent: "space-between",
            alignItems: "center",
            gap: "12px 24px",
            fontSize: "0.8rem",
            color: "var(--ink-3)",
          }}
        >
          <span>
            {isAr
              ? "إصدار هندسي تجريبي v0.1.0-beta.1 · مساحات عمل اصطناعية وصوت غير مرضي مرخص · غير مصرح لبيانات المرضى الحقيقية أو القرارات السريرية."
              : "Engineering Beta v0.1.0-beta.1 · Built for synthetic workspaces + licensed nonpatient audio & evaluation · Not authorized for real PHI or clinical care."}
          </span>
          <span style={{ display: "inline-flex", gap: "16px", alignItems: "center" }}>
            <Link href="/" prefetch={false} className="footer-link">
              English
            </Link>
            <Link href="/ar/" prefetch={false} className="footer-link" lang="ar">
              العربية
            </Link>
            <span>Apache-2.0 · medscale.si</span>
          </span>
        </div>
      </div>
    </footer>
  );
}
