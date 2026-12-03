import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { Shot } from "@/components/Shot";
import { ModelLifecycleDemo } from "@/components/ModelLifecycleDemo";
import { CLINICAL_SKILL_GROUPS } from "@/lib/capabilities-data";
import { PROOF } from "@/lib/proof";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/product/intelligence/",
  "الذكاء المحلي والمهارات السريرية",
  "تشغيل 7 عائلات نماذج محلية، استكشاف 2,266 نموذجاً مفهرساً، إدارة 74 مهارة Clinical Skills والإشراف على مهام العامل المحلي دون اتصال.",
  "ar",
);

export default function ArabicProductIntelligencePage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/ar/">الرئيسية</Link>
            <span aria-hidden="true">/</span>
            <Link href="/ar/product/">المنتج</Link>
            <span aria-hidden="true">/</span>
            <span>الذكاء المحلي</span>
          </div>
          <span className="eyebrow">النماذج وبيئات التشغيل واستوديو المهارات والعامل المحلي</span>
          <h1 className="display display-sub">ذكاء اصطناعي محلي مبني على الشفافية الكاملة.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            يجمع بين <bdi dir="ltr">{PROOF.catalogExecuted.toLocaleString()}</bdi> نموذجاً منفذاً في الفهرس و
            <bdi dir="ltr">{PROOF.uniqueExecutedCheckpoints.toLocaleString()}</bdi> نقطة فحص موثقة عبر{" "}
            <bdi dir="ltr">{PROOF.runtimeFamilies}</bdi> عائلات تشغيل محلية، مقترنة بـ{" "}
            <bdi dir="ltr">{PROOF.clinicalSkills}</bdi> مهارة سريرية قابلة للنقل وجسر <bdi dir="ltr">Python Worker</bdi>{" "}
            خاضع للإشراف.
          </p>
          <div className="actions">
            <Link href="/ar/models/" className="btn btn-primary">
              استكشف {PROOF.catalogModels.toLocaleString()} نموذجاً <ArrowRight />
            </Link>
            <a href={docs.skills} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              وثائق المهارات السريرية (<bdi dir="ltr">SKILL.md</bdi>)
            </a>
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">دورة الحياة المحلية من ست مراحل</span>
              <h2 className="h2">توصيات العتاد دون أوزان غامضة أو تنزيلات صامتة.</h2>
            </div>
            <p className="lede">بدّل ملفات الأجهزة أدناه لمعاينة اختيار بيئة التشغيل وحدود حجم الحزمة.</p>
          </div>
          <ModelLifecycleDemo locale="ar" />
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">استوديو المهارات والعامل الخاضع للإشراف</span>
              <h2 className="h2">{PROOF.clinicalSkills} مسار عمل نمطي بصيغة SKILL.md وتنفيذ محلي معزول.</h2>
            </div>
            <p className="lede">
              يعمل بالاتساق ذاته داخل <bdi dir="ltr">MedScale Desktop</bdi> و<bdi dir="ltr">CLI</bdi> و
              <bdi dir="ltr">Claude Code</bdi> و<bdi dir="ltr">Codex</bdi> و<bdi dir="ltr">OpenCode</bdi> دون الحاجة إلى
              استدلال سحابي بعد التخزين المحلي.
            </p>
          </div>

          <div className="grid-2" style={{ marginBlockEnd: "28px" }}>
            <Shot shotKey="skillsDark" lightKey="skillsLight" locale="ar" label="استوديو المهارات السريرية" />
            <Shot shotKey="workerDark" lightKey="workerLight" locale="ar" label="Clinical Worker · جسر stdio محلي خاضع للإشراف" />
          </div>

          <div className="table-wrap">
            <table className="spec-table">
              <thead>
                <tr>
                  <th>مجال حزمة المهارات</th>
                  <th>عدد المهارات</th>
                  <th>أمثلة المسارات المشمولة</th>
                </tr>
              </thead>
              <tbody>
                {CLINICAL_SKILL_GROUPS.map((g) => (
                  <tr key={g.pack}>
                    <td><strong style={{ color: "var(--ink)" }} data-ltr="true">{g.pack}</strong></td>
                    <td className="mono accent-blue" data-ltr="true">{g.count}</td>
                    <td className="mono" style={{ fontSize: "0.82rem" }} data-ltr="true">{g.highlights}</td>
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
