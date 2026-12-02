import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { Shot } from "@/components/Shot";
import { PrivacyArchitectureDemo } from "@/components/PrivacyArchitectureDemo";
import { pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/privacy/",
  "الخصوصية والأمان المعماري",
  "كيف يطبق MedScale تشفير SQLCipher، ومنع الاتصال بالشبكة افتراضياً، وسياسات Saudi PDPL وHIPAA وحساب مخاطر إعادة التحديد محلياً.",
  "ar",
);

const AR_PRIVACY_PILLARS = [
  { title: "تخزين مشفر SQLCipher", desc: "تُحفظ السجلات في خزنة محلية مشفرة بمفاتيح مشتقة بـ Argon2id ومربوطة بسلسلة مفاتيح النظام." },
  { title: "حجب الشبكة افتراضياً (Default Deny)", desc: "لا يرسل التطبيق أو CLI أي استعلامات خارجية تلقائياً؛ أي جلب لنموذج أو موقع يتطلب إذناً صريحاً." },
  { title: "عزل النصوص العربية RTL FSI/PDI", desc: "يحمي خلط اللغتين العربية والإنجليزية داخل التقارير الطبية من انقلاب التواريخ والأرقام عند إخفاء الهوية." },
  { title: "تقييم مخاطر إعادة التحديد", desc: "حساب مباشر لقيم K-anonymity ومخاطر Prosecutor وMarketer قبل مشاركة البيانات البحثية." },
] as const;

export default function ArabicPrivacyPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/ar/">الرئيسية</Link>
            <span aria-hidden="true">/</span>
            <span>الخصوصية</span>
          </div>
          <span className="eyebrow">الخصوصية بالتصميم المعماري</span>
          <h1 className="display display-sub">بياناتك تبقى تحت سيطرتك، بدون خوادم وسيطة.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            تعتمد الخصوصية في MedScale على حدود برمجية صارمة في نواة Rust: خزنة مشفرة، سجل تدقيق، 25 سياسة إخفاء هوية
            تشمل نظام حماية البيانات الشخصية السعودي (<bdi dir="ltr">PDPL</bdi>)، وصراحة تامة حول حدود المرحلة التجريبية.
          </p>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <h2 className="h2" style={{ marginBlockEnd: "20px" }}>جرّب سياسات إخفاء الهوية العربية والإنجليزية</h2>
          <PrivacyArchitectureDemo locale="ar" />
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <h2 className="h2" style={{ marginBlockEnd: "22px" }}>الركائز الأربع لحماية البيانات محلياً</h2>
          <div className="grid-2">
            {AR_PRIVACY_PILLARS.map((p) => (
              <div key={p.title} className="surface-card">
                <h3 className="h3">{p.title}</h3>
                <p className="body">{p.desc}</p>
              </div>
            ))}
          </div>
          <div style={{ marginBlockStart: "24px" }}>
            <Shot
              shotKey="privacyDark"
              lightKey="privacyLight"
              defaultSurface="light"
              label="Privacy Studio · سياسة PDPL وعزل النصوص العربية"
              toggleLabels={{ prefix: "لقطة حقيقية", dark: "داكن", light: "فاتح" }}
            />
          </div>
          <div className="actions">
            <Link href="/ar/download/" className="btn btn-primary">
              تنزيل التطبيق <ArrowRight />
            </Link>
            <Link href="/privacy/" className="btn btn-secondary" prefetch={false}>
              Full English Security Spec
            </Link>
          </div>
        </div>
      </section>
    </main>
  );
}
