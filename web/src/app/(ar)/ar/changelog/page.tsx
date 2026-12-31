import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { PROOF } from "@/lib/proof";
import { docs, github, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/changelog/",
  "سجل الإصدارات وضوابط النطاق",
  "سجل الإصدار المنشور MedScale v0.1.0 وإصدار v0.1.0-beta.1 الاحتياطي إلى جانب ضوابط الاستخدام البحثي المصرح به.",
  "ar",
);

const EXTERNAL_GATES_AR = [
  { gate: "REAL_PHI_AUTHORIZATION", state: "NOT_AUTHORIZED", detail: "تظل بيانات المرضى الحقيقية وسجلات PHI محظورة إلى حين الحصول على تفويض مؤسسي وقانوني رسمي." },
  { gate: "CLINICAL_USE_AUTHORIZATION", state: "NOT_AUTHORIZED", detail: "ليس جهازاً طبياً منظماً؛ ولا يحمل أي ادعاءات للتشخيص أو العلاج أو الفرز السريري." },
  { gate: "DESKTOP_RELEASE_SIGNING_PROVENANCE", state: "NOT_GRANTED", detail: "تستخدم حزم البيتا الهندسية توقيع macOS ad-hoc أو حزم Windows وLinux غير الموقعة مع بصمات SHA-256 وSBOM، ريثما يكتمل التوقيع التجاري EV / Developer ID." },
  { gate: "PRIVATE_DATA_READY", state: "NOT_QUALIFIED", detail: "وجود الخزنة المشفرة محلياً لا يعني تأهيل بيئة نظام التشغيل الكاملة ضد ملفات المبادلة أو اللقطات الاحتياطية في نشر الإنتاج." },
  { gate: "TAURI_WEBVIEW_PRIVACY_QUALIFICATION", state: "OPEN", detail: "لا يزال التدقيق الشامل لعزل وقت التشغيل في WebView عبر جميع المنصات مفتوحاً ومجدولاً قبل الإصدار v1.0." },
] as const;

export default function ArabicChangelogPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/ar/">الرئيسية</Link>
            <span aria-hidden="true">/</span>
            <span>سجل الإصدارات</span>
          </div>
          <span className="eyebrow">إصدارات غير قابلة للتعديل · نطاق واضح</span>
          <h1 className="display display-sub">الإصدار <bdi dir="ltr">MedScale v0.1.0</bdi> وسجل البناء المفتوح.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            تنشر <bdi dir="ltr">MedScale</bdi> برمجيات مجانية محلية أولاً للمطورين والباحثين برخصة <bdi dir="ltr">Apache-2.0</bdi>{" "}
            مع إثبات مصدر قابل للتحقق وحدود واضحة تميّز أداة الأبحاث المفتوحة عن الأجهزة الطبية المعتمدة.
          </p>
          <div className="actions">
            <Link href="/ar/download/" className="btn btn-primary">
              تنزيل <bdi dir="ltr">v0.1.0</bdi> <ArrowRight />
            </Link>
            <a href={docs.gates} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              قراءة EXTERNAL_GATES.md (<bdi dir="ltr">EN</bdi>)
            </a>
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell stack" style={{ gap: "18px" }}>
          <div className="surface-card" style={{ gap: "14px", borderColor: "var(--line-strong)" }}>
            <div style={{ display: "flex", flexWrap: "wrap", justifyContent: "space-between", alignItems: "center", gap: "10px" }}>
              <span className="pill pill-blue mono"><bdi dir="ltr">v0.1.0 · Published Immutable Release (ID 471725312)</bdi></span>
              <a href={`${github}/releases/tag/v0.1.0`} target="_blank" rel="noopener noreferrer" className="text-link">
                إصدار GitHub غير القابل للتعديل
              </a>
            </div>
            <h2 className="h2">إصدار <bdi dir="ltr">MedScale v0.1.0</bdi> — منصة الذكاء الصحي المفتوحة للمطورين والباحثين</h2>
            <ul className="factList">
              <li>منشور من البصمة الموثقة <code className="mono-inline" data-ltr="true">main@b40bb743b6aa1016a1df1bdc4b2556ddfe389285</code> عبر مسار التحقق <a href={`${github}/actions/runs/49572114467`} target="_blank" rel="noopener noreferrer" className="text-link"><bdi dir="ltr">49572114467</bdi></a> (نجاح <code className="mono-inline" data-ltr="true">16/16</code> وظيفة: رحلة <bdi dir="ltr">Windows x64</bdi> <code className="mono-inline" data-ltr="true">26/26</code> + <bdi dir="ltr">NVDA 50061412043</bdi>، و<bdi dir="ltr">Linux .deb</bdi>، وصور <bdi dir="ltr">macOS ARM64/Intel</bdi>، و<code className="mono-inline" data-ltr="true">5</code> أرشيفات <bdi dir="ltr">CLI</bdi>).</li>
              <li>اجتاز فحص <bdi dir="ltr">ClamAV 1.5.5</bdi> (<code className="mono-inline" data-ltr="true">0</code> إصابات عبر <code className="mono-inline" data-ltr="true">34</code> ملفاً) وإثبات <bdi dir="ltr">SLSA v1</bdi> لـ <code className="mono-inline" data-ltr="true">34/34</code> ملفاً (<a href={`${github}/attestations/81747707`} target="_blank" rel="noopener noreferrer" className="text-link"><bdi dir="ltr">attestations/81747707</bdi></a>)، وتأهيل التعرف الضوئي المحلي <bdi dir="ltr">OCR</bdi> (<code className="mono-inline" data-ltr="true">49437152242</code>)، واعتماد المؤسس على <a href={`${github}/issues/566#issuecomment-7810126928`} target="_blank" rel="noopener noreferrer" className="text-link">القضية <bdi dir="ltr">#566</bdi></a>.</li>
              <li>يتضمن دعم <code className="mono-inline" data-ltr="true">--model medscale/&lt;slug&gt;</code> مباشرة في <bdi dir="ltr">CLI</bdi> عبر جميع النماذج الـ <code className="mono-inline" data-ltr="true">{PROOF.catalogModels.toLocaleString()}</code> مع الحفاظ على <code className="mono-inline" data-ltr="true">--repo-id</code> وبصمات <bdi dir="ltr">SHA-256</bdi>.</li>
            </ul>
          </div>

          <div className="surface-card" style={{ gap: "14px" }}>
            <div style={{ display: "flex", flexWrap: "wrap", justifyContent: "space-between", alignItems: "center", gap: "10px" }}>
              <span className="pill mono" data-ltr="true">v0.1.0-beta.1 · Preserved Fallback (Release ID 464747000)</span>
              <a href={`${github}/releases/tag/v0.1.0-beta.1`} target="_blank" rel="noopener noreferrer" className="text-link">
                أرشيف الإصدار v0.1.0-beta.1
              </a>
            </div>
            <h2 className="h2">أول إصدار بيتا هندسي عام متعدد المنصات</h2>
            <ul className="factList">
              <li>نواة <bdi dir="ltr">Rust</bdi> موحدة (<code className="mono-inline" data-ltr="true">11</code> حزمة، <code className="mono-inline" data-ltr="true">{PROOF.specs}</code> مواصفة، <code className="mono-inline" data-ltr="true">{PROOF.rustTestsFloor}+</code> اختباراً ناجحاً) تقود سطح المكتب و<bdi dir="ltr">CLI</bdi> عبر عقد واحد.</li>
              <li><code className="mono-inline" data-ltr="true">{PROOF.releaseDeliverables}</code> ملف توزيع متحققاً (<bdi dir="ltr">Windows NSIS/Portable</bdi> و<bdi dir="ltr">macOS ARM64/Intel</bdi> و<bdi dir="ltr">Linux DEB/AppImage x64/ARM64</bdi> و5 حزم <bdi dir="ltr">CLI</bdi> مستقلة) مرفقة بـ <bdi dir="ltr">CycloneDX SBOMs</bdi> والإشعارات.</li>
              <li>فهرسة <code className="mono-inline" data-ltr="true">{PROOF.catalogModels.toLocaleString()}</code> نموذجاً دون اتصال عبر <code className="mono-inline" data-ltr="true">{PROOF.catalogLanguages}</code> لغة، مع تنفيذ <code className="mono-inline" data-ltr="true">{PROOF.catalogExecuted.toLocaleString()}</code> نموذجاً في الفهرس و<code className="mono-inline" data-ltr="true">{PROOF.uniqueExecutedCheckpoints.toLocaleString()}</code> نقطة فحص عبر <code className="mono-inline" data-ltr="true">{PROOF.runtimeFamilies}</code> بيئات تشغيل (<code className="mono-inline" data-ltr="true">{PROOF.executionReceipts.toLocaleString()}</code> إيصالاً).</li>
              <li>توسعة تطبيق سطح المكتب عبر 25 مساراً أساسياً / 26 شاشة في الوضعين الداكن والفاتح، ومستويات <bdi dir="ltr">Research OS</bdi>، وتفريغ <bdi dir="ltr">Whisper</bdi> المحلي، و<code className="mono-inline" data-ltr="true">{PROOF.clinicalSkills}</code> مهارة سريرية، وإمكانية الوصول عبر لوحة المفاتيح.</li>
            </ul>
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow eyebrow-caution">حالة التأهيل الصريحة</span>
              <h2 className="h2">بوابات خارجية مفتوحة لا تُخفى خلف التسويق.</h2>
            </div>
            <p className="lede">متحققة مباشرة من <code className="mono-inline" data-ltr="true">docs/qualification/EXTERNAL_GATES.md</code>.</p>
          </div>
          <div className="table-wrap">
            <table className="spec-table">
              <thead>
                <tr>
                  <th>معرّف البوابة</th>
                  <th>الحالة الحالية</th>
                  <th>الدلالة للمقيّمين والباحثين</th>
                </tr>
              </thead>
              <tbody>
                {EXTERNAL_GATES_AR.map((g) => (
                  <tr key={g.gate}>
                    <td className="mono" style={{ fontWeight: 600 }} data-ltr="true">{g.gate}</td>
                    <td><span className="pill pill-orange mono" data-ltr="true">{g.state}</span></td>
                    <td>{g.detail}</td>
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
