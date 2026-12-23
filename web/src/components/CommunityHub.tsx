import Link from "next/link";
import { ArrowRight } from "./Icons";
import { docs, github, sponsors } from "@/lib/site";
import styles from "./CommunityHub.module.css";

export const tour = github + "/tree/main/examples/synthetic-fhir-workspace";
const start = docs.discussions + "/582";

export function CommunityHub({ ar = false }: { ar?: boolean }) {
  const t = (en: string, arabic: string) => ar ? arabic : en;
  const paths = [
    [t("Ask a question", "اطرح سؤالًا"), t("Tell us your operating system, which step you tried and what you expected.", "اذكر نظام التشغيل والخطوة التي جرّبتها والنتيجة التي توقعتها."), docs.discussions + "/categories/q-a"],
    [t("Propose a change", "اقترح تحسينًا"), t("Describe a research task, the obstacle and how we could test an improvement.", "صف مهمة بحثية والعقبة التي واجهتك وكيف يمكن اختبار التحسين."), docs.discussions + "/categories/ideas"],
    [t("Share an example", "شارك مثالًا"), t("Show a workflow another researcher can reproduce with fabricated data.", "اعرض خطوات يستطيع باحث آخر تكرارها باستخدام بيانات مصطنعة."), docs.discussions + "/categories/show-and-tell"],
    [t("Pick a first issue", "اختر أول مساهمة"), t("Help with documentation, accessibility, translations or tests. Check for an existing pull request first.", "ساهم في التوثيق أو إتاحة الاستخدام أو الترجمة أو الاختبارات. تحقق أولًا من طلبات الدمج المفتوحة."), github + "/issues?q=is%3Aissue%20is%3Aopen%20label%3A%22good%20first%20issue%22"],
  ];
  return <main id="main" className={styles.hub}>
    <div className="shell">
      <div className={styles.intro}>
        <div>
          <span className="eyebrow">{t("MedScale community", "مجتمع MedScale")}</span>
          <h1 className="display">{t("What should we build next?", "ماذا نبني معًا؟")}</h1>
          <p className="lede">{t("Researchers, developers and translators shape MedScale together. Start with one question or one example.", "شارك الباحثين والمطورين والمترجمين في تطوير MedScale. يكفي أن تبدأ بسؤال أو مثال.")}</p>
          <div className="actions">
            <a className="btn btn-primary" href={start}>{t("Join the discussion", "انضم للنقاش")} <ArrowRight /></a>
            <a className="btn btn-secondary" href={docs.contributing}>{t("Contributor guide", "دليل المساهمة")}</a>
          </div>
        </div>
        <aside className={styles.lab}>
          <span className="eyebrow">{t("First experiment", "تجربتك الأولى")}</span>
          <h2 className="h2">{t("Explore a synthetic FHIR record", "استكشف سجل FHIR مصطنعًا")}</h2>
          <ol>
            <li><a href={tour}>{t("Open the example on GitHub.", "افتح المثال على GitHub.")}</a></li>
            <li>{t("Run the Python example locally or follow the CLI tour.", "شغّل مثال بايثون محليًا أو اتبع خطوات سطر الأوامر.")}</li>
            <li>{t("Check which identifiers were masked. Where did you need more guidance?", "تحقق من المعرّفات التي أُخفيت. في أي خطوة احتجت إلى شرح إضافي؟")}</li>
          </ol>
          <Link href={ar ? "/ar/download/" : "/download/"} className="text-link">{t("Get the CLI", "نزّل أداة سطر الأوامر")} <ArrowRight /></Link>
        </aside>
      </div>
      <div className={styles.safety}>
        <strong>{t("Synthetic data only.", "استخدم بيانات مصطنعة فقط.")}</strong>{" "}
        {t("Never post patient records, private logs or credentials. ", "لا تنشر سجلات مرضى أو سجلات تشغيل خاصة أو بيانات دخول. ")}
        <a href={github + "/security/advisories/new"}>{t("Report security issues privately.", "أبلغ عن المشكلات الأمنية بسرية.")}</a>
      </div>
      <section className={styles.paths}>
        <h2 className="h2">{t("Choose how to contribute", "اختر طريقة المشاركة")}</h2>
        <div className={styles.list}>
          {paths.map(([title, detail, href]) => <a href={href} key={href} className={styles.path}>
            <h3 className="h3">{title} <ArrowRight /></h3>
            <p>{detail}</p>
          </a>)}
        </div>
      </section>
      <section className={styles.end}>
        <h2 className="h2">{t("How decisions are made", "كيف نتخذ القرارات؟")}</h2>
        <p className="body">{t("Proposals start in GitHub Discussions. Accepted work moves to an issue with a testable outcome. Maintainers review changes and make release decisions.", "تبدأ المقترحات في نقاشات GitHub. نُحوّل المقترح المقبول إلى مهمة لها نتيجة قابلة للاختبار. يراجع المشرفون التعديلات ويتخذون قرارات الإصدار.")}</p>
        <div className="actions">
          <a className="text-link" href={docs.governance}>{t("Governance", "الحوكمة")}</a>
          <a className="text-link" href={github + "/pulls"}>{t("Open pull requests", "طلبات الدمج المفتوحة")}</a>
          <a className="text-link" href={sponsors}>{t("Sponsor development", "ادعم التطوير")}</a>
        </div>
      </section>
    </div>
  </main>;
}
