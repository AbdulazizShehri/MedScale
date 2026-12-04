import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { CLI_COMMAND_GROUPS } from "@/lib/capabilities-data";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/developers/cli/",
  "مرجع أداة CLI",
  "الدليل الكامل لأوامر MedScale CLI الفرعية الـ 52، متغيرات بيئة الخزنة المشفرة، رموز الخروج الحتمية (0–3)، والتثبيت المستقل.",
  "ar",
);

export default function ArabicDevelopersCliPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/ar/">الرئيسية</Link>
            <span aria-hidden="true">/</span>
            <Link href="/ar/developers/">المطورون</Link>
            <span aria-hidden="true">/</span>
            <span>مرجع <bdi dir="ltr">CLI</bdi></span>
          </div>
          <span className="eyebrow"><bdi dir="ltr">medscale CLI</bdi> · دون اعتماديات خارجية</span>
          <h1 className="display display-sub">52 أمراً فوق نواة سلطة Rust ذاتها.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            ملف تنفيذي مستقل واحد لأنظمة <bdi dir="ltr">Windows</bdi> و<bdi dir="ltr">macOS</bdi> و
            <bdi dir="ltr">Linux</bdi>. دون مفسّر <bdi dir="ltr">Python</bdi> ودون حاوية <bdi dir="ltr">Docker</bdi>،
            بإقلاع بارد ~36 مللي ثانية ومخرجات <code className="mono-inline" data-ltr="true">--json</code> صارمة للأتمتة.
          </p>
          <div className="actions">
            <Link href="/ar/download/" className="btn btn-primary">
              تنزيل حزم CLI <ArrowRight />
            </Link>
            <a href={docs.cli} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              قراءة CLI_PRODUCT_GUIDE.md (<bdi dir="ltr">EN</bdi>)
            </a>
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">جرد الأوامر</span>
              <h2 className="h2">أوامر CLI الأساسية مصنفة حسب مستوى القدرة.</h2>
            </div>
            <p className="lede">
              تبقى عبارات المرور معزولة في <code className="mono-inline" data-ltr="true">MEDSCALE_PASSPHRASE</code> أو
              متغيرات الاسترداد البيئية — ولا تُمرر عبر وسائط سطر الأوامر أبداً.
            </p>
          </div>
          <div className="grid-2">
            {CLI_COMMAND_GROUPS.map((g) => (
              <div key={g.category} className="surface-card">
                <h3 className="h3" data-ltr="true">{g.category}</h3>
                <div className="stack" style={{ gap: "10px" }}>
                  {g.commands.map((c) => (
                    <div key={c.cmd} style={{ paddingBlockEnd: "8px", borderBlockEnd: "1px solid var(--line)" }}>
                      <code className="mono" style={{ color: "var(--ink)", fontSize: "0.84rem", fontWeight: 600 }} data-ltr="true">
                        {c.cmd}
                      </code>
                      <p className="body" style={{ fontSize: "0.84rem" }} data-ltr="true">{c.summary}</p>
                    </div>
                  ))}
                </div>
              </div>
            ))}
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">عقد الأتمتة البرمجية</span>
              <h2 className="h2">رموز خروج مستقرة وفصل واضح بين stdout وstderr.</h2>
            </div>
            <p className="lede">آمن لخطوط التكامل المستمر (CI) والجسور الفرعية للعمليات.</p>
          </div>
          <div className="table-wrap">
            <table className="spec-table">
              <thead>
                <tr>
                  <th>رمز الخروج</th>
                  <th>الحالة</th>
                  <th>سلوك التدفق (<code className="mono-inline" data-ltr="true">--json</code>)</th>
                </tr>
              </thead>
              <tbody>
                <tr>
                  <td className="mono accent-blue" data-ltr="true">0</td>
                  <td>نجاح</td>
                  <td>يطبع كائن JSON واحداً دقيقاً على stdout دون تسريب أي قيم سرية</td>
                </tr>
                <tr>
                  <td className="mono" data-ltr="true">1</td>
                  <td>فشل وقت التشغيل أو السلطة</td>
                  <td>سبب الخطأ المقروء مسبوقاً بـ <code className="mono-inline" data-ltr="true">error:</code> على stderr</td>
                </tr>
                <tr>
                  <td className="mono" data-ltr="true">2</td>
                  <td>خطأ استخدام</td>
                  <td>أمر غير معروف أو علم وسيط غير صالح</td>
                </tr>
                <tr>
                  <td className="mono accent-orange" data-ltr="true">3</td>
                  <td>فشل <code className="mono-inline" data-ltr="true">--json</code> مهيكل</td>
                  <td>غلاف JSON (<code className="mono-inline" data-ltr="true">error</code> و<code className="mono-inline" data-ltr="true">code</code> و<code className="mono-inline" data-ltr="true">message</code>) على stderr مع بقاء stdout فارغاً</td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>
      </section>
    </main>
  );
}
