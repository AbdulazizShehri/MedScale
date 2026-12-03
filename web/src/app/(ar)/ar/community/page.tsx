import Link from "next/link";
import { ArrowRight, GitHub } from "@/components/Icons";
import { PROOF } from "@/lib/proof";
import { docs, github, pageMeta, sponsors } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/community/",
  "المجتمع والمساهمة",
  "ساهم في الشيفرة البرمجية، صمّم حزم المهارات السريرية، أبلغ عن الأخطاء بعينات اصطناعية قابلة للتكرار، أو ادعم العمل مفتوح المصدر على MedScale.",
  "ar",
);

export default function ArabicCommunityPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/ar/">الرئيسية</Link>
            <span aria-hidden="true">/</span>
            <span>المجتمع</span>
          </div>
          <span className="eyebrow">منظومة مصدر مفتوح برخصة <bdi dir="ltr">Apache-2.0</bdi></span>
          <h1 className="display display-sub">يُبنى في العلن ويُراجع بمشاركة المجتمع.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            يرحب <bdi dir="ltr">MedScale</bdi> بمبرمجي نظم <bdi dir="ltr">Rust</bdi> ومهندسي{" "}
            <bdi dir="ltr">TypeScript/React</bdi> وخبراء المعلوماتية الصحية واللغويين في العربية وباحثي المعالجة
            اللغوية الطبية لفحص المنصة وتطويرها.
          </p>
          <div className="actions">
            <a href={github} target="_blank" rel="noopener noreferrer" className="btn btn-primary">
              <GitHub size={16} /> استعراض المستودع على GitHub
            </a>
            <a href={sponsors} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              رعاية التطوير (<bdi dir="ltr">Sponsors</bdi>)
            </a>
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <h2 className="h2" style={{ marginBlockEnd: "22px" }}>مسارات المساهمة</h2>
          <div className="grid-3">
            <div className="surface-card">
              <h3 className="h3">تطوير المهارات السريرية</h3>
              <p className="body">
                أضف وحدات مجال تصريحية جديدة بصيغة <code className="mono-inline" data-ltr="true">SKILL.md</code> إلى
                جانب {PROOF.clinicalSkills} مهارة حالية تحت رخصة <bdi dir="ltr">Apache-2.0</bdi>.
              </p>
              <a href={docs.skills} target="_blank" rel="noopener noreferrer" className="text-link">
                تصفّح سجل المهارات
              </a>
            </div>
            <div className="surface-card">
              <h3 className="h3">النقاشات وتتبع المشكلات</h3>
              <p className="body">
                اقترح محولات توافقية جديدة أو اختبارات مطابقة نماذج أو أبلغ عن أخطاء قابلة للتكرار باستخدام عينات
                اصطناعية فقط.
              </p>
              <a href={docs.discussions} target="_blank" rel="noopener noreferrer" className="text-link">
                فتح GitHub Discussions
              </a>
            </div>
            <div className="surface-card">
              <h3 className="h3">مراجعة المواصفات والمعمارية</h3>
              <p className="body">
                ترتبط كل قدرة هندسية بـ <code className="mono-inline" data-ltr="true">{PROOF.specs}</code> مواصفة
                عامة وأكثر من <code className="mono-inline" data-ltr="true">{PROOF.rustTestsFloor}+</code> اختبار آلي
                في <bdi dir="ltr">Rust</bdi> والواجهة.
              </p>
              <a href={docs.contributing} target="_blank" rel="noopener noreferrer" className="text-link">
                قراءة CONTRIBUTING.md
              </a>
            </div>
          </div>
          <div className="actions">
            <Link href="/ar/download/" className="btn btn-primary">
              تنزيل <bdi dir="ltr">v0.1.0-beta.1</bdi> <ArrowRight />
            </Link>
          </div>
        </div>
      </section>
    </main>
  );
}
