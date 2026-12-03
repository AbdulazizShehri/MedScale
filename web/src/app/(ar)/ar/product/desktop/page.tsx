import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { Shot } from "@/components/Shot";
import { DESKTOP_ROUTES } from "@/lib/capabilities-data";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/product/desktop/",
  "MedScale Desktop — التطبيق الأصلي",
  "داخل MedScale Desktop: 26 شاشة أصلية بواجهة Tauri وRust، السمات الداكنة والفاتحة، لوحة الأوامر Ctrl+K، وخزائن SQLCipher المحلية.",
  "ar",
);

export default function ArabicProductDesktopPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/ar/">الرئيسية</Link>
            <span aria-hidden="true">/</span>
            <Link href="/ar/product/">المنتج</Link>
            <span aria-hidden="true">/</span>
            <span><bdi dir="ltr">MedScale Desktop</bdi></span>
          </div>
          <span className="eyebrow">تطبيق أصلي · <bdi dir="ltr">Tauri + Rust Core</bdi></span>
          <h1 className="display display-sub">26 شاشة مترابطة دون عبء المتصفحات التقليدية.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            يجمع <bdi dir="ltr">MedScale Desktop</bdi> واجهة <bdi dir="ltr">React</bdi> دقيقة مع نواة سلطة{" "}
            <bdi dir="ltr">Rust Core</bdi> محلية. تفرض نافذة العرض سياسة <bdi dir="ltr">CSP</bdi> محلية ولا تحتفظ بأي
            بيانات حساسة في تخزين المتصفح، مع قفل فوري داخل خزنة <bdi dir="ltr">SQLCipher</bdi>.
          </p>
          <div className="actions">
            <Link href="/ar/download/" className="btn btn-primary">
              تنزيل نسخة سطح المكتب التجريبية <ArrowRight />
            </Link>
            <a href={docs.desktopGuide} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              دليل مستخدم سطح المكتب (<bdi dir="ltr">EN</bdi>)
            </a>
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">العمل بلوحة المفاتيح أولاً</span>
              <h2 className="h2">لوحة الأوامر والتباين الداكن والفاتح وألواح الفحص القابلة لتغيير الحجم.</h2>
            </div>
            <p className="lede">
              اضغط <code className="mono-inline" data-ltr="true">Ctrl/Cmd+K</code> للقفز بين الشاشات أو قفل الخزنة، و
              <code className="mono-inline" data-ltr="true">Ctrl/Cmd+B</code> لطي القائمة الجانبية أثناء العمل.
            </p>
          </div>
          <div className="grid-2">
            <Shot
              shotKey="homeDark"
              lightKey="homeLight"
              locale="ar"
              label="الشاشة الرئيسية · التبديل بين الداكن والفاتح"
              eager
            />
            <Shot
              shotKey="paletteDark"
              locale="ar"
              label="لوحة الأوامر Ctrl+K وإجراءات التنقل السريع"
            />
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">خريطة المسارات الكاملة</span>
              <h2 className="h2">جميع شاشات سطح المكتب الـ 26 موزعة على سبع مجموعات عمل.</h2>
            </div>
            <p className="lede">
              تقرأ كل أداة الحالة وتعدلها حصرياً عبر قنوات <bdi dir="ltr">IPC</bdi> الخاضعة لتدقيق نواة{" "}
              <bdi dir="ltr">Rust</bdi>.
            </p>
          </div>
          <div className="table-wrap">
            <table className="spec-table">
              <thead>
                <tr>
                  <th>المجموعة</th>
                  <th>الشاشة</th>
                  <th>المسار</th>
                  <th>سير العمل المتحقق منه</th>
                </tr>
              </thead>
              <tbody>
                {DESKTOP_ROUTES.map((r) => (
                  <tr key={r.name}>
                    <td><span className="pill" data-ltr="true">{r.group}</span></td>
                    <td><strong style={{ color: "var(--ink)" }} data-ltr="true">{r.name}</strong></td>
                    <td className="mono accent-blue" data-ltr="true">{r.route}</td>
                    <td data-ltr="true">{r.summary}</td>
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
