import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { Shot } from "@/components/Shot";
import { MedAgentGovernanceFlow } from "@/components/MedAgentGovernanceFlow";
import { pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/product/medagent/",
  "حوكمة وكيل MedAgent",
  "كيف يربط MedAgent كل مقترح وكيل بأدلة محلية، ويفرض فحص الحقن ومخطط DAG، ويتطلب موافقات HMAC ConsentReceipt مع توقف آمن عند UNKNOWN.",
  "ar",
);

export default function ArabicProductMedAgentPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/ar/">الرئيسية</Link>
            <span aria-hidden="true">/</span>
            <Link href="/ar/product/">المنتج</Link>
            <span aria-hidden="true">/</span>
            <span><bdi dir="ltr">MedAgent</bdi></span>
          </div>
          <span className="eyebrow eyebrow-caution">وكالة مقيدة بالأدلة · صفر محاولات صامتة</span>
          <h1 className="display display-sub">وكلاء محكومون بصرامة البنية التحتية الحساسة.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            لا ينفذ <bdi dir="ltr">MedAgent</bdi> أي تغييرات حالة في الخلفية دون علمك. تمر كل مقترحات التنفيذ عبر
            فحص حقن الأوامر، والتحقق من خلو المخطط من الحلقات، ومطابقة الاستشهادات، ثم موافقة بشرية موقعة بمصادقة{" "}
            <bdi dir="ltr">HMAC</bdi> قبل أي تعديل.
          </p>
          <div className="actions">
            <Link href="/ar/developers/api-mcp/" className="btn btn-primary">
              استعرض أدوات MCP وإيصالات الموافقة <ArrowRight />
            </Link>
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">دورة حياة التنفيذ</span>
              <h2 className="h2">تتبع خطوات الموافقة والتوقف الآمن عند حالة UNKNOWN.</h2>
            </div>
            <p className="lede">يسجل كل تغيير حالة إيصال تدقيق محلياً ثابتاً ببصمة <bdi dir="ltr">SHA-256</bdi> داخل الخزنة.</p>
          </div>
          <MedAgentGovernanceFlow locale="ar" />
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">واجهات سطح المكتب</span>
              <h2 className="h2">منصة MedAgent وسلامة تأثيرات مسارات العمل Workflows.</h2>
            </div>
            <p className="lede">راجع الاستدعاءات المقترحة جنباً إلى جنب مع مخطط دورة حياة التأثير الآمن عند الإخفاق.</p>
          </div>
          <div className="grid-2">
            <Shot shotKey="medagentDark" lightKey="medagentLight" locale="ar" label="منصة MedAgent Workbench" />
            <Shot shotKey="workflowsDark" locale="ar" label="Workflows · أمان التأثيرات والتوقف عند UNKNOWN" />
          </div>
        </div>
      </section>
    </main>
  );
}
