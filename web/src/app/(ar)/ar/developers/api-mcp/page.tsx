import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { MCP_TOOLS, SERVE_ENDPOINTS } from "@/lib/capabilities-data";
import { pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/developers/api-mcp/",
  "واجهة API المحلية وخادم MCP",
  "ربط التطبيقات المحلية والوكلاء البرمجيين بـ MedScale عبر نقاط HTTP في medscale serve أو خادم MCP المحكوم من 16 أداة.",
  "ar",
);

export default function ArabicDevelopersApiMcpPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/ar/">الرئيسية</Link>
            <span aria-hidden="true">/</span>
            <Link href="/ar/developers/">المطورون</Link>
            <span aria-hidden="true">/</span>
            <span><bdi dir="ltr">API</bdi> المحلي و<bdi dir="ltr">MCP</bdi></span>
          </div>
          <span className="eyebrow"><bdi dir="ltr">medscale mcp --stdio · medscale serve (127.0.0.1)</bdi></span>
          <h1 className="display display-sub">ست عشرة أداة MCP وواجهة HTTP محلية — محكومة بالتصميم.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            شغّل <code className="mono-inline" data-ltr="true">medscale mcp --stdio</code> (بروتوكول{" "}
            <bdi dir="ltr">2025-03-26</bdi>) مع <bdi dir="ltr">Claude Code</bdi> و<bdi dir="ltr">Codex</bdi> و
            <bdi dir="ltr">OpenCode</bdi>، أو <code className="mono-inline" data-ltr="true">medscale serve</code>{" "}
            لعملاء <bdi dir="ltr">HTTP</bdi> على العنوان المحلي الصرف. إحدى عشرة أداة تعمل دون إيصال موافقة، وخمس أدوات
            للتقييم المحكوم والتوافقية وتدفقات العمل تشترط <bdi dir="ltr">HMAC ConsentReceipt</bdi>.
          </p>
          <div className="actions">
            <Link href="/ar/developers/sdks/" className="btn btn-primary">
              الربط مع حزم TypeScript وGo <ArrowRight />
            </Link>
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">فهرس خادم MCP</span>
              <h2 className="h2">جميع الأدوات الـ 16 مع حدود ConsentReceipt الصريحة.</h2>
            </div>
            <p className="lede">تحظر طبقة التحقق SSRF نطاقات الشبكة الخاصة ونقاط بيانات السحابة تلقائياً.</p>
          </div>
          <div className="table-wrap">
            <table className="spec-table">
              <thead>
                <tr>
                  <th>معرّف الأداة</th>
                  <th>المجال</th>
                  <th>بوابة التفويض</th>
                  <th>القدرة</th>
                </tr>
              </thead>
              <tbody>
                {MCP_TOOLS.map((t) => (
                  <tr key={t.name}>
                    <td className="mono" style={{ fontSize: "0.82rem", fontWeight: 600 }} data-ltr="true">{t.name}</td>
                    <td data-ltr="true">{t.domain}</td>
                    <td>
                      <span className={t.mode === "consent_receipt" ? "pill pill-orange" : "pill pill-blue"}>
                        {t.mode === "consent_receipt" ? "HMAC ConsentReceipt" : "قراءة فقط"}
                      </span>
                    </td>
                    <td data-ltr="true">{t.summary}</td>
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
              <span className="eyebrow">واجهة HTTP المحلية</span>
              <h2 className="h2">نقاط REST مقيدة بالحلقة المحلية (127.0.0.1 فقط).</h2>
            </div>
            <p className="lede">تخدم فحوصات الجاهزية وتشغيل المهارات والمعالجة اللغوية وإخفاء الهوية وموافقات المسارات.</p>
          </div>
          <div className="table-wrap">
            <table className="spec-table">
              <thead>
                <tr>
                  <th>الطريقة</th>
                  <th>نمط المسار</th>
                  <th>النطاق</th>
                  <th>الغرض</th>
                </tr>
              </thead>
              <tbody>
                {SERVE_ENDPOINTS.map((e) => (
                  <tr key={e.path}>
                    <td className="mono accent-blue" data-ltr="true">{e.method}</td>
                    <td className="mono" style={{ fontSize: "0.82rem" }} data-ltr="true">{e.path}</td>
                    <td><span className="pill" data-ltr="true">{e.scope}</span></td>
                    <td data-ltr="true">{e.description}</td>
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
