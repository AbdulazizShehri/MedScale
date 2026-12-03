import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { PROOF } from "@/lib/proof";
import { docs, github, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/about/",
  "عن MedScale",
  "لماذا بُني MedScale حول مبدأي العمل هو الواجهة والدليل أولاً ثم الفعل: حوكمة Apache-2.0، تتبع النسب، والأمانة العلمية.",
  "ar",
);

export default function ArabicAboutPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/ar/">الرئيسية</Link>
            <span aria-hidden="true">/</span>
            <span>عن المشروع</span>
          </div>
          <span className="eyebrow">المبادئ · تتبع النسب · المصدر المفتوح</span>
          <h1 className="display display-sub">ذكاء صحي مصمم للفحص والتدقيق، لا للدعاية.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            انطلق <bdi dir="ltr">MedScale</bdi> من قناعة واضحة: يجب أن تبقى أدوات المعلوماتية الصحية والخصوصية على جهاز
            المستخدم نفسه، وأن تفصل بين الأدلة الموثقة والفجوات صراحة دون إخفاء الحدود الهندسية.
          </p>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="grid-2">
            <div className="surface-card">
              <span className="eyebrow" style={{ marginBlockEnd: 0 }}>المبدأ الأول</span>
              <h2 className="h2">العمل الفعلي هو الواجهة.</h2>
              <p className="body">
                لا شعارات مستشفيات مصطنعة، ولا مؤشرات سريرية مخترعة، ولا زينة شكلية. يشير كل سطح في التطبيق وسطر
                الأوامر والويب إلى مخرجات حقيقية قابلة للفحص وبصمات حتمية.
              </p>
            </div>
            <div className="surface-card">
              <span className="eyebrow" style={{ marginBlockEnd: 0 }}>المبدأ الثاني</span>
              <h2 className="h2">الدليل أولاً، والفعل ثانياً.</h2>
              <p className="body">
                تبقى الحقائق المتعارضة ظاهرة، وتُمنع الأبحاث المسحوبة من الترقية، وتُعلن قيود أحجام النماذج قبل التنزيل،
                وتتوقف التأثيرات الخارجية غير المؤكدة بأمان في حالة <bdi dir="ltr">UNKNOWN</bdi> دون إعادة محاولة عمياء.
              </p>
            </div>
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">الحوكمة المفتوحة ونسب المصادر</span>
              <h2 className="h2">مبني علناً برخصة Apache-2.0 مع حفظ دقيق لحقوق المنبع.</h2>
            </div>
            <p className="lede">
              جميع المواصفات التقنية الـ {PROOF.specs} وقرارات قبول الاعتماديات وإشعارات مصادر فهرس النماذج منشورة في
              المستودع العام.
            </p>
          </div>
          <div className="actions">
            <a href={docs.governance} target="_blank" rel="noopener noreferrer" className="btn btn-primary">
              GOVERNANCE.md <ArrowRight />
            </a>
            <a href={`${github}/blob/main/THIRD_PARTY_NOTICES.md`} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              إشعارات الطرف الثالث
            </a>
            <Link href="/ar/community/" className="btn btn-secondary">
              الانضمام إلى المجتمع
            </Link>
          </div>
        </div>
      </section>
    </main>
  );
}
