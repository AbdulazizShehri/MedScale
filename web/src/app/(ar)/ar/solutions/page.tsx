import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { PROOF } from "@/lib/proof";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/solutions/",
  "الحلول وسيناريوهات العمل",
  "كيف يدعم MedScale أبحاث الذكاء الصحي وعلوم البيانات الطبية الحيوية والمعالجة اللغوية السريرية وهندسة الخصوصية والاستكشاف المعملي وتطوير التطبيقات المحلية.",
  "ar",
);

const SOLUTIONS_AR = [
  {
    eyebrow: "01 · أبحاث الذكاء الاصطناعي الصحي",
    title: "تجارب محلية قابلة للتكرار مع تتبع مصدر النماذج",
    summary:
      "قيّم نقاط فحص NER وPII على التزامات مثبتة عبر 35 لغة، وافحص تكافؤ النطاقات المعجمية والعصبية، وقارن عدة مسارات نماذج جنباً إلى جنب في Model Fleet.",
    links: [{ href: "/ar/models/", label: "استكشف 2,266 نموذجاً في الفهرس" }, { href: "/ar/research/", label: "مساحة عمل الأبحاث" }],
  },
  {
    eyebrow: "02 · علوم البيانات الطبية الحيوية",
    title: "تحليلات SQL للقراءة فقط وتجهيز مساحات R",
    summary:
      "استعلم محلياً عبر محرك SQLite للقراءة فقط عن لقطات CSV وTSV وJSONL وJSON وFHIR غير القابلة للتغيير مع إيصالات حتمية، وقياس عدالة الفئات الفرعية، وتصدير منضبط لجلسات R الخارجية.",
    links: [{ href: "/ar/research/", label: "استعراض الأبحاث والتحليلات" }, { href: "/ar/benchmarks/", label: "اختبارات الأداء" }],
  },
  {
    eyebrow: "03 · المعالجة اللغوية السريرية (Medical NLP)",
    title: "واجهة قواعد منخفضة الكمون ومحرك NER بلغة Rust الخالصة",
    summary:
      "اجمع بين واجهة HTTP المحلية (زمن 1.367 مللي ثانية عبر Keep-Alive)، واستدلال tract-onnx بلغة Rust (53.614 مللي ثانية على ElectraMed-33M)، وتحليل السياق ووحدات UCUM.",
    links: [{ href: "/ar/product/intelligence/", label: "الذكاء المحلي والمهارات" }, { href: "/ar/developers/cli/", label: "أوامر CLI النصية" }],
  },
  {
    eyebrow: "04 · هندسة الخصوصية والامتثال",
    title: "خطوط عمل HIPAA Safe Harbor وGDPR ونظام PDPL السعودي",
    summary:
      "نقّح النصوص الاصطناعية وترويسات DICOM PS3.15 محلياً، واحمِ النصوص ثنائية الاتجاه بالعزل FSI/PDI، وأزح التواريخ بدقة مع قياس مخاطر k-anonymity.",
    links: [{ href: "/ar/privacy/", label: "معمارية الخصوصية" }, { href: "/privacy/", label: "المرجع الإنجليزي للخصوصية" }],
  },
  {
    eyebrow: "05 · استكشاف مسارات العمل الاصطناعية بأمان",
    title: "اختبار حزم FHIR وتعارضات الأدلة وسلاسل الموافقة دون مخاطر",
    summary:
      "تمكّن العينات الاصطناعية المرفقة فرق المعلوماتية الصحية والباحثين والمدققين من اختبار الأدلة المتعارضة والمراجع المسحوبة والتوقف الآمن عند UNKNOWN قبل النشر الفعلي.",
    links: [{ href: "/ar/product/", label: "جولة المنتج" }, { href: "/ar/download/", label: "تجربة مساحة العمل الاصطناعية" }],
  },
  {
    eyebrow: "06 · الأبحاث الأكاديمية والتعليم",
    title: "بيئة تدريس فورية دون خوادم أو حسابات أو رسوم",
    summary:
      "ثبّت تطبيقاً واحداً مستقلاً على Windows أو macOS أو Linux بدون حسابات سحابية أو اشتراكات أو مفاتيح API داخل المعامل الدراسية.",
    links: [{ href: "/ar/download/", label: "تثبيت للمختبرات التعليمية" }, { href: "/ar/faq/", label: "الأسئلة الشائعة" }],
  },
  {
    eyebrow: "07 · تطوير التطبيقات المحلية والطرفية",
    title: "عقود ONNX وREST موحدة عبر سبع منصات تطوير",
    summary:
      "استخدم @medscale/kit-web في المتصفحات، وحزم Python وTS وGo فوق medscale serve، و16 أداة MCP في الوكلاء البرمجيين، أو حزم Swift وAndroid وFlutter وReact Native.",
    links: [{ href: "/ar/developers/", label: "مركز المطورين" }, { href: "/ar/developers/sdks/", label: "كل الحزم وSDKs" }],
  },
] as const;

export default function ArabicSolutionsPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/ar/">الرئيسية</Link>
            <span aria-hidden="true">/</span>
            <span>الحلول</span>
          </div>
          <span className="eyebrow">مسارات تطبيقية · دون ادعاءات غير موثقة</span>
          <h1 className="display display-sub">مصمم للفرق التي تبني برمجيات الصحة بعناية ومسؤولية.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            من مسؤولي الخصوصية الذين يتحققون من قواعد نظام حماية البيانات الشخصية السعودي (<bdi dir="ltr">PDPL</bdi>) و
            <bdi dir="ltr">HIPAA</bdi> إلى المهندسين الذين يطورون تطبيقات معالجة لغوية طبية دون اتصال، يعمل كل مسار محلياً
            بمساءلة مصدرية كاملة.
          </p>
          <div className="actions">
            <Link href="/ar/download/" className="btn btn-primary">
              تنزيل إصدار MedScale التجريبي <ArrowRight />
            </Link>
            <a href={docs.realData} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              وثيقة جاهزية البيانات الواقعية (<bdi dir="ltr">EN</bdi>)
            </a>
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">سبعة مسارات رئيسية</span>
              <h2 className="h2">اختر مسار العمل الملائم لفريقك.</h2>
            </div>
            <p className="lede">
              تعمل جميع المسارات على عينات اصطناعية ومدخلات محلية معتمدة من المستخدم؛ ولا يترتب على{" "}
              <bdi dir="ltr">v0.1.0-beta.1</bdi> أي تصريح للرعاية السريرية.
            </p>
          </div>
          <div className="grid-2">
            {SOLUTIONS_AR.map((sol) => (
              <div key={sol.eyebrow} className="surface-card">
                <span className="eyebrow" style={{ marginBlockEnd: 0 }}>{sol.eyebrow}</span>
                <h3 className="h3">{sol.title}</h3>
                <p className="body">{sol.summary}</p>
                <div style={{ display: "flex", flexWrap: "wrap", gap: "12px", marginBlockStart: "6px" }}>
                  {sol.links.map((lnk) => (
                    <Link key={lnk.href} href={lnk.href} className="text-link">
                      {lnk.label}
                    </Link>
                  ))}
                </div>
              </div>
            ))}
          </div>
        </div>
      </section>

      <section className="sec band">
        <div className="shell">
          <div className="section-head split" style={{ marginBlockEnd: 0 }}>
            <div>
              <span className="eyebrow">إثبات المنصة المتحقق</span>
              <h2 className="h2">
                {PROOF.catalogModels.toLocaleString()} نموذجاً مفهرساً، {PROOF.clinicalSkills} مهارة،{" "}
                {PROOF.runtimeFamilies} عائلات تشغيل.
              </h2>
            </div>
            <div className="actions" style={{ marginBlockStart: 0 }}>
              <Link href="/ar/download/" className="btn btn-primary">
                ابدأ الآن <ArrowRight />
              </Link>
              <Link href="/ar/developers/" className="btn btn-secondary">
                توثيق المطورين
              </Link>
            </div>
          </div>
        </div>
      </section>
    </main>
  );
}
