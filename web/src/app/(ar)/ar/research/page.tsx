import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { Shot } from "@/components/Shot";
import { EvidenceExample } from "@/components/EvidenceExample";
import { pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/research/",
  "بيئة عمل الأبحاث",
  "إجراء دراسات طبية حيوية قابلة للتكرار عبر Research OS: خرائط الاقتباسات، تحليلات SQL للقراءة فقط، تجهيز R Workspace، وتتبع المصدر.",
  "ar",
);

const PLANES_AR = [
  { name: "المشاريع والتجارب (Projects)", detail: "تجميع اللقطات وتعريفات المعاملات والملاحظات والمراجع داخل مساحات محلية بإصدارات منضبطة." },
  { name: "لوحة المعرفة (Knowledge Canvas)", detail: "رسم بياني ثنائي للربط بين الادعاءات والاقتباسات الدقيقة (يدعم / يناقض / يشكك) مع إبراز الفجوات." },
  { name: "تحليلات SQL للقراءة فقط", detail: "تنفيذ استعلامات SQL مدققة على ملفات CSV وParquet وJSONL وArrow وFHIR دون تعديل السجلات الأصلية." },
  { name: "منصة R Workspace", detail: "تصدير لقطات ثابتة حتمية إلى جلسات R IDE الخارجية مع إيصالات نشر صريحة." },
  { name: "الحوسبة والإضافات (Compute)", detail: "ميزانيات حوسبة تصريحية وحزم موقعة دون أي تنفيذ عشوائي لملحقات غير موثوقة." },
  { name: "الاتحاد البحثي دون اتصال", detail: "نقل الحزم البحثية الموقعة خارج الشبكة بين المؤسسات؛ لا تُشارك البيانات الخام الحساسة إطلاقاً." },
] as const;

export default function ArabicResearchPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/ar/">الرئيسية</Link>
            <span aria-hidden="true">/</span>
            <span>الأبحاث</span>
          </div>
          <span className="eyebrow">الأدلة أولاً · أبحاث قابلة للتكرار</span>
          <h1 className="display display-sub">نظام تشغيل بحثي لا ينفصل فيه الدليل عن مصدره الأصلي.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            نسّق استرجاع الأدبيات الطبية الحيوية، وفحص الأبحاث المسحوبة، واستعلامات{" "}
            <bdi dir="ltr">SQL</bdi> التحليلية، وخرائط الاستشهادات، وتجهيز <bdi dir="ltr">R Workspace</bdi> في بيئة واحدة
            تعمل دون اتصال.
          </p>
          <div className="actions">
            <Link href="/ar/download/" className="btn btn-primary">
              تنزيل نسخة سطح المكتب للأبحاث <ArrowRight />
            </Link>
            <Link href="/ar/models/" className="btn btn-secondary">
              تصفّح نماذج القياس
            </Link>
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">انضباط الأدلة وفحص السحب العلمي</span>
              <h2 className="h2">التعارضات والأبحاث المسحوبة تبقى ظاهرة ولا تُدمج أو تُخفى.</h2>
            </div>
            <p className="lede">استعرض كيف يتعامل <bdi dir="ltr">MedScale</bdi> مع الادعاءات المدعومة والاستخلاصات المتعارضة والمراجع المسحوبة.</p>
          </div>
          <EvidenceExample locale="ar" />
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">ستة أنظمة بحثية فرعية</span>
              <h2 className="h2">مصممة لدراسة المجموعات البحثية بشفافية وقابلية تدقيق.</h2>
            </div>
            <p className="lede">صفر ادعاءات بحثية غير محققة — كل أصل مرتبط ببصمات ملفات حتمية وإيصالات تشغيل.</p>
          </div>
          <div className="grid-3">
            {PLANES_AR.map((p) => (
              <div key={p.name} className="surface-card">
                <h3 className="h3">{p.name}</h3>
                <p className="body">{p.detail}</p>
              </div>
            ))}
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">لقطات حيّة من بيئة العمل</span>
              <h2 className="h2">Research OS والمشاريع ولوحة المعرفة وتحليلات SQL.</h2>
            </div>
            <p className="lede">لقطات حقيقية من تشغيلات مساحة العمل الاصطناعية في <bdi dir="ltr">v0.1.0-beta.1</bdi>.</p>
          </div>
          <div className="grid-2">
            <Shot shotKey="researchDark" locale="ar" label="Research OS · ثمانية مستويات تحكم محلية" />
            <Shot shotKey="analyticsDark" lightKey="analyticsLight" locale="ar" label="Analytics · استعلامات SQL للقراءة فقط" />
            <Shot shotKey="knowledgeDark" locale="ar" label="Knowledge Canvas · خرائط الحجج والاستشهادات" />
            <Shot shotKey="projectsDark" locale="ar" label="Projects · مجموعات البيانات والتجارب والمراجع" />
          </div>
        </div>
      </section>
    </main>
  );
}
