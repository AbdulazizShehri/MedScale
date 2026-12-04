import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/security/",
  "الأمان وسلسلة التوريد",
  "المعمارية الأمنية لـ MedScale: التحقق الإلزامي من الإصدارات، قوائم CycloneDX SBOM، بصمات SHA-256، تشفير SQLCipher، وضوابط SSRF والحقن.",
  "ar",
);

const GUARANTEES_AR = [
  { title: "بوابة تحقق صارمة للإصدارات (Fail-Closed)", detail: "يرفض الموقع وأداة التنزيل أي وسم إصدار أو رابط ثنائي أو منصة تفتقر إلى بصمة SHA-256 الدقيقة وملفات SBOM وإشعارات الاعتماديات وسجلات الموافقة." },
  { title: "منع تنفيذ أوزان Pickle", detail: "لا تقبل آلية اعتماد النماذج إلا تصديرات ONNX وSafetensors المثبتة عند معرّفات التزام 40-hex؛ وتُرفض أوزان Python pickle تلقائياً." },
  { title: "وسيط خروج شبكي محجوب افتراضياً", detail: "تمنع أدوات التصفح ونقاط MCP نطاقات IP الخاصة وعناوين بيانات السحابة (حماية SSRF) والمضيفين غير المصرح لهم." },
  { title: "SQLCipher + Argon2id + سلسلة مفاتيح النظام", detail: "تبقى أسرار الخزنة خارج معاملات العمليات وتخزين المتصفح، وتُقفل عند المهلة أو يدوياً (Ctrl+Shift+L)." },
  { title: "صفر تتبع ويب خارجي على medscale.si", detail: "يُبنى الموقع كتصدير ثابت مستقل بالخطوط المحلية وفهارس JSON المحلية دون أي متتبعات إعلانية أو نصوص برمجية خارجية." },
  { title: "فحص حقن الأوامر ومنع الحلقات", detail: "يفحص MedAgent النصوص غير الموثوقة ويفرض خلو مخطط المهام من الحلقات، مع موافقات HMAC ConsentReceipt قبل أي تعديل." },
] as const;

export default function ArabicSecurityPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/ar/">الرئيسية</Link>
            <span aria-hidden="true">/</span>
            <span>الأمان</span>
          </div>
          <span className="eyebrow">سلسلة التوريد وحفظ الأسرار والإبلاغ</span>
          <h1 className="display display-sub">أمان قابل للتدقيق عبر الخزائن والنماذج والإصدارات.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            من قواعد فحص الاعتماديات (<code className="mono-inline" data-ltr="true">cargo-deny</code>) وحزم{" "}
            <bdi dir="ltr">CycloneDX SBOM</bdi> إلى عزل مقابس التشغيل الافتراضي، كل ضابط أمني قابل للفحص في الشيفرة
            المصدرية بينما تبقى بوابة <code className="mono-inline" data-ltr="true">TAURI_WEBVIEW_PRIVACY_QUALIFICATION</code>{" "}
            مفتوحة بشفافية.
          </p>
          <div className="actions">
            <Link href="/ar/download/" className="btn btn-primary">
              تنزيل الحزم الموثقة بالبصمات <ArrowRight />
            </Link>
            <a href={docs.security} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              قراءة SECURITY.md (<bdi dir="ltr">EN</bdi>)
            </a>
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">الدفاع المتعمق</span>
              <h2 className="h2">ستة ضوابط معمارية فعّالة في الإصدار الحالي.</h2>
            </div>
            <p className="lede">تفرض جميع الإصدارات قوائم بناء قابلة للتحقق وتدقيقات عامة لسلسلة النسب.</p>
          </div>
          <div className="grid-2">
            {GUARANTEES_AR.map((g) => (
              <div key={g.title} className="surface-card">
                <h3 className="h3">{g.title}</h3>
                <p className="body">{g.detail}</p>
              </div>
            ))}
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="notice">
            <strong>الإبلاغ عن الثغرات الأمنية والأخطاء البرمجية</strong>
            <span>
              يُمنع نشر أي بيانات مرضى حقيقية أو أسرار حساسة في متتبعات المشكلات. اتبع إرشادات الإبلاغ الخاص في{" "}
              <a href={docs.security} target="_blank" rel="noopener noreferrer" className="text-link">
                SECURITY.md
              </a>{" "}
              أو أرسل تقارير أخطاء قابلة لإعادة الإنتاج بعينات اصطناعية فقط عبر{" "}
              <a href={docs.issues} target="_blank" rel="noopener noreferrer" className="text-link">
                GitHub Issues
              </a>
              .
            </span>
          </div>
        </div>
      </section>
    </main>
  );
}
