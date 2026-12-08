import Link from "next/link";
import { asset, docs, github, sponsors } from "@/lib/site";

export function Footer({ locale = "en" }: { locale?: "en" | "ar" }) {
  const isAr = locale === "ar";
  const prefix = isAr ? "/ar" : "";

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
                ? <>نظام ذكاء سريري محلي أولاً ومفتوح المصدر برخصة <bdi dir="ltr">Apache-2.0</bdi>. إصدار تجريبي هندسي <bdi dir="ltr">v0.1.0-beta.1</bdi>.</>
                : "Local-first Clinical Intelligence OS under Apache-2.0. Release v0.1.0-beta.1 — evidence first, action second."}
            </p>
          </div>

          <div className="stack" style={{ gap: "8px", alignContent: "start" }}>
            <h2 className="eyebrow" style={{ marginBlockEnd: "4px" }}>
              {isAr ? "المنتج" : "Product"}
            </h2>
            <Link className="footer-link" href={`${prefix}/product/`}>
              {isAr ? "نظرة عامة على النظام" : "Platform Overview"}
            </Link>
            <Link className="footer-link" href={`${prefix}/product/desktop/`}>
              <span>{isAr ? "تطبيق سطح المكتب" : "MedScale Desktop"}</span>
            </Link>
            <Link className="footer-link" href={`${prefix}/product/intelligence/`}>
              <span>{isAr ? "الذكاء المحلي والمهارات" : "Local Intelligence & Skills"}</span>
            </Link>
            <Link className="footer-link" href={`${prefix}/product/medagent/`}>
              <span>{isAr ? "وكيل MedAgent" : "MedAgent"}</span>
            </Link>
            <Link className="footer-link" href={`${prefix}/product/documents/`}>
              <span>{isAr ? "ذكاء المستندات والصوت" : "Document Intelligence"}</span>
            </Link>
            <Link className="footer-link" href={`${prefix}/product/interoperability/`}>
              <span>{isAr ? "التوافقية الطبية FHIR" : "Healthcare Interoperability"}</span>
            </Link>
          </div>

          <div className="stack" style={{ gap: "8px", alignContent: "start" }}>
            <h2 className="eyebrow" style={{ marginBlockEnd: "4px" }}>
              {isAr ? "الأبحاث والمطورون" : "Research & Developers"}
            </h2>
            <Link className="footer-link" href={`${prefix}/models/`}>
              {isAr ? "فهرس النماذج (2,266)" : "Model Catalog (2,266)"}
            </Link>
            <Link className="footer-link" href={`${prefix}/research/`}>
              <span>{isAr ? "بيئة الأبحاث والتحليلات" : "Research Workspace"}</span>
            </Link>
            <Link className="footer-link" href={`${prefix}/solutions/`}>
              <span>{isAr ? "الحلول والاستخدامات" : "Solutions"}</span>
            </Link>
            <Link className="footer-link" href={`${prefix}/developers/`}>
              <span>{isAr ? "مركز المطورين" : "Developer Hub"}</span>
            </Link>
            <Link className="footer-link" href={`${prefix}/developers/cli/`}>
              <span>{isAr ? "مرجع الأوامر CLI" : "CLI Reference"}</span>
            </Link>
            <Link className="footer-link" href={`${prefix}/developers/api-mcp/`}>
              <span>{isAr ? "واجهة HTTP وخادم MCP" : "Local API & MCP"}</span>
            </Link>
            <Link className="footer-link" href={`${prefix}/developers/sdks/`}>
              <span>{isAr ? "حزم التطوير SDKs" : "SDKs & Cross-Platform"}</span>
            </Link>
          </div>

          <div className="stack" style={{ gap: "8px", alignContent: "start" }}>
            <h2 className="eyebrow" style={{ marginBlockEnd: "4px" }}>
              {isAr ? "الثقة والموارد" : "Governance & Resources"}
            </h2>
            <Link className="footer-link" href={`${prefix}/privacy/`}>
              {isAr ? "الخصوصية والامتثال المعماري" : "Privacy Architecture"}
            </Link>
            <Link className="footer-link" href={`${prefix}/security/`}>
              <span>{isAr ? "الأمان وسلسلة التوريد" : "Security & Supply Chain"}</span>
            </Link>
            <Link className="footer-link" href={`${prefix}/benchmarks/`}>
              <span>{isAr ? "اختبارات الأداء" : "Benchmarks"}</span>
            </Link>
            <Link className="footer-link" href={`${prefix}/changelog/`}>
              <span>{isAr ? "سجل الإصدارات والبوابات" : "Changelog & Gates"}</span>
            </Link>
            <Link className="footer-link" href={`${prefix}/faq/`}>
              <span>{isAr ? "الأسئلة الشائعة" : "FAQ"}</span>
            </Link>
            <Link className="footer-link" href={`${prefix}/docs/`}>
              <span>{isAr ? "التوثيق الهندسي" : "Documentation"}</span>
            </Link>
          </div>

          <div className="stack" style={{ gap: "8px", alignContent: "start" }}>
            <h2 className="eyebrow" style={{ marginBlockEnd: "4px" }}>
              {isAr ? "المشروع والمجتمع" : "Project"}
            </h2>
            <Link className="footer-link" href={`${prefix}/download/`}>
              {isAr ? "تنزيل MedScale" : "Download MedScale"}
            </Link>
            <Link className="footer-link" href={`${prefix}/about/`}>
              <span>{isAr ? "عن MedScale" : "About MedScale"}</span>
            </Link>
            <Link className="footer-link" href={`${prefix}/community/`}>
              <span>{isAr ? "المجتمع والمساهمة" : "Community"}</span>
            </Link>
            <a className="footer-link" href={github} target="_blank" rel="noopener noreferrer">
              {isAr ? <>مستودع <bdi dir="ltr">GitHub</bdi></> : "GitHub Repository"}
            </a>
            <a className="footer-link" href={docs.gates} target="_blank" rel="noopener noreferrer">
              {isAr ? "بوابات التأهيل" : "Qualification Gates"}
            </a>
            <a className="footer-link" href={sponsors} target="_blank" rel="noopener noreferrer">
              {isAr ? "الرعاية والدعم" : "Sponsors"}
            </a>
            <a className="footer-link" href="https://bf16.ai" target="_blank" rel="noopener noreferrer">
              {isAr ? "دعم الاستدلال من bf16.ai (للتطوير فقط؛ التفعيل قيد الانتظار)" : "Inference supported by bf16.ai (development only; activation pending)"}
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
              ? <>إصدار هندسي تجريبي <bdi dir="ltr">v0.1.0-beta.1</bdi> · مساحات عمل اصطناعية وصوت غير مرتبط بمرضى مرخص · غير مصرح لبيانات المرضى الحقيقية أو القرارات السريرية.</>
              : "Engineering Beta v0.1.0-beta.1 · Built for synthetic workspaces + licensed nonpatient audio & evaluation · Not authorized for real PHI or clinical care."}
          </span>
          <span style={{ display: "inline-flex", gap: "16px", alignItems: "center" }}>
            <Link href="/" prefetch={false} className="footer-link" lang="en">
              English
            </Link>
            <Link href="/ar/" prefetch={false} className="footer-link" lang="ar">
              العربية
            </Link>
            <span dir="ltr">Apache-2.0 · medscale.si</span>
          </span>
        </div>
      </div>
    </footer>
  );
}
