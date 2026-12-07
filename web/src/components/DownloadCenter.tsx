"use client";

import { useEffect, useState } from "react";
import manifestJson from "@/lib/release-manifest.json";
import {
  archLabel,
  assetArch,
  detectPlatform,
  DOWNLOADS,
  downloadsFor,
  formatSize,
  kindLabel,
  releaseAssetUrl,
  signingNote,
  testedNote,
  validateRelease,
  type Download as ReleaseDownload,
  type DownloadGroup,
  type DownloadKind,
  type InstallerPlatform,
  type Platform,
  type SigningState,
} from "@/lib/release";
import { docs } from "@/lib/site";
import { Check, ChevronDown, CopyIcon, Download, GitHub, Lock, PlatformIcon } from "./Icons-compat";
import styles from "./Interactive.module.css";

function kindLabelAr(kind: DownloadKind): string {
  switch (kind) {
    case "installer": return "مثبّت ويندوز (.exe)";
    case "portable": return "نسخة محمولة (.zip)";
    case "dmg": return "حزمة ماك (.dmg)";
    case "deb": return "حزمة Debian/Ubuntu (.deb)";
    case "appimage": return "حزمة AppImage";
    case "cli": return "أرشيف أداة الأوامر CLI";
  }
}

function testedNoteAr(kind: DownloadKind): string {
  switch (kind) {
    case "installer":
    case "dmg":
    case "deb":
      return "تم تثبيتها وفتحها وإزالتها بنجاح على بيئة CI نظيفة.";
    case "portable":
    case "appimage":
      return "تم تشغيلها مباشرة دون تثبيت على بيئة CI نظيفة.";
    case "cli":
      return "تم تشغيلها من الأرشيف المستخرج مع اختباراتها على بيئة CI نظيفة.";
  }
}

function signingNoteAr(signing: SigningState, group: DownloadGroup, key?: InstallerPlatform): string {
  switch (signing) {
    case "authenticode":
      return "موقّع رقمياً لنظام Windows.";
    case "unsigned":
      if (group === "windows" || key === "cli-windows-x64") {
        return "غير موقّع تجارياً بعد: يعرض Windows SmartScreen تحذيراً قبل التشغيل، وقد يحجبه Smart App Control.";
      }
      if (key === "cli-macos-arm64" || key === "cli-macos-x64") {
        return "غير موقّع أو موثّق لدى Apple بعد: يطلب macOS السماح اليدوي قبل التشغيل الأول.";
      }
      return "غير موقّع بعد: تحقق من بصمة SHA-256 قبل التشغيل.";
    case "developer-id-notarized":
      return "موقّع بهوية مطوّر Apple وموثّق.";
    case "ad-hoc":
      return "موقّع توقيعاً محلياً (Ad-hoc) دون توثيق Gatekeeper: اختر Open Anyway عند الفتح الأول على macOS.";
  }
}

function ShaCopy({ sha, label, itemLabel, isAr }: { sha: string; label?: string; itemLabel?: string; isAr: boolean }) {
  const [status, setStatus] = useState<"idle" | "copied" | "failed">("idle");
  async function copy() {
    try {
      if (!navigator.clipboard?.writeText) throw new Error("clipboard unavailable");
      await navigator.clipboard.writeText(sha);
      setStatus("copied");
      setTimeout(() => setStatus("idle"), 1600);
    } catch {
      setStatus("failed");
      setTimeout(() => setStatus("idle"), 2600);
    }
  }
  const copyText = {
    idle: isAr ? "نسخ SHA-256" : "Copy SHA-256",
    copied: isAr ? "تم النسخ" : "Copied",
    failed: isAr ? "تعذر النسخ — حدّد البصمة" : "Copy unavailable — select hash",
  }[status];
  return (
    <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: "8px", flexWrap: "wrap" }}>
      <code className="mono" style={{ fontSize: "0.74rem", wordBreak: "break-all", color: "var(--ink-2)" }} data-ltr="true">
        {label ? `${label}: ` : ""}{sha}
      </code>
      <button
        type="button"
        onClick={copy}
        aria-label={itemLabel ? `${copyText} (${itemLabel})` : copyText}
        style={{
          display: "inline-flex",
          alignItems: "center",
          gap: "5px",
          padding: "5px 10px",
          minHeight: "44px",
          borderRadius: "6px",
          border: "1px solid var(--line)",
          backgroundColor: "var(--bg-surface)",
          color: "var(--ink)",
          fontSize: "0.74rem",
          fontWeight: 600,
          cursor: "pointer",
          flexShrink: 0,
        }}
      >
        {status === "copied" ? <Check size={13} /> : <CopyIcon size={13} />}
        <span>{copyText}</span>
      </button>
    </div>
  );
}

const GROUPS: { id: DownloadGroup; title: string; titleAr: string; icon?: "windows" | "macos" | "linux" }[] = [
  { id: "windows", title: "Windows Desktop (Installer & Portable)", titleAr: "ويندوز (مثبّت ونسخة محمولة)", icon: "windows" },
  { id: "macos", title: "macOS Desktop (Apple Silicon & Intel)", titleAr: "ماك (Apple Silicon و Intel)", icon: "macos" },
  { id: "linux", title: "Linux Desktop (.deb & AppImage)", titleAr: "لينكس (DEB و AppImage)", icon: "linux" },
  { id: "cli", title: "Standalone CLI Binaries (Windows / macOS / Linux)", titleAr: "أدوات سطر الأوامر المستقلة (CLI)" },
];

export function DownloadCenter({ locale = "en" }: { locale?: "en" | "ar" }) {
  const isAr = locale === "ar";
  const verdict = validateRelease(manifestJson);
  const rel = verdict.release;

  const [detectedPlatform, setDetectedPlatform] = useState<Platform>("unknown");
  const [preferArm, setPreferArm] = useState(false);

  useEffect(() => {
    const platStr = `${navigator.platform || ""} ${navigator.userAgent || ""}`;
    setDetectedPlatform(detectPlatform(platStr));
    setPreferArm(assetArch(platStr) === "arm64");
  }, []);

  if (!rel || Object.keys(rel.platforms).length === 0) {
    return (
      <div className="stack" style={{ gap: "20px" }}>
        <div className="surface-card">
          <span className="pill pill-orange">{isAr ? "لا توجد نسخة منشورة حالياً" : "Release gate closed"}</span>
          <h2 className="h2" style={{ marginBlockStart: "6px" }}>
            {isAr ? "لا توجد حزمة تثبيت معتمدة متاحة حالياً." : "There is no qualified public installer yet."}
          </h2>
          <p className="body">
            {isAr
              ? "يتم عرض روابط التحميل فقط عند تحقق البصمات وسجل الاعتماد لهذا الوسم."
              : "Downloads are offered only when immutable release artifacts, SBOMs, notices, and qualification checks are verified."}
          </p>
        </div>
        <div className="notice">
          <strong>{isAr ? "ليس إصداراً إنتاجياً" : "Not a production release"}</strong>
          <span>
            {isAr ? (
              <>
                لا يُصرّح بمعالجة سجلات المرضى الفعلية أو القرارات السريرية في الإصدارات التجريبية.{" "}
                <a href={docs.issues} target="_blank" rel="noopener noreferrer" className="text-link">
                  الإبلاغ عن مشكلة
                </a>
              </>
            ) : (
              <>
                Real patient records and clinical decisions aren&apos;t authorized in beta releases.{" "}
                <a href={docs.issues} target="_blank" rel="noopener noreferrer" className="text-link">
                  Report a problem
                </a>
              </>
            )}
          </span>
        </div>
      </div>
    );
  }

  const pickRecommended = (): ReleaseDownload | undefined => {
    if (detectedPlatform === "macos") {
      const macList = downloadsFor(rel, "macos");
      return (preferArm ? macList.find((d) => d.key === "macos") : macList.find((d) => d.key === "macos-intel")) ?? macList[0];
    }
    if (detectedPlatform === "linux") {
      const linList = downloadsFor(rel, "linux");
      return (preferArm ? linList.find((d) => d.key === "linux-arm64-deb") : linList.find((d) => d.key === "linux-deb")) ?? linList[0];
    }
    return downloadsFor(rel, "windows")[0] ?? downloadsFor(rel, "macos")[0] ?? downloadsFor(rel, "linux")[0];
  };

  const primary = pickRecommended();
  const primaryIcon: "windows" | "macos" | "linux" =
    primary && (primary.rule.group === "macos" || primary.rule.group === "linux" || primary.rule.group === "windows")
      ? primary.rule.group
      : "windows";

  const activeGroup: DownloadGroup = detectedPlatform === "macos" ? "macos" : detectedPlatform === "linux" ? "linux" : "windows";
  const versionTitle = `MedScale ${rel.version}`;

  return (
    <div className="stack" style={{ gap: "28px" }}>
      {/* Recommended card based on detected OS */}
      {primary ? (
        <div
          className="surface-card"
          style={{
            borderColor: "var(--line-strong)",
            borderTop: "2px solid var(--blue)",
            backgroundColor: "var(--bg-elevated)",
            gap: "16px",
          }}
        >
          <div style={{ display: "flex", flexWrap: "wrap", justifyContent: "space-between", alignItems: "center", gap: "10px" }}>
            <div style={{ display: "inline-flex", alignItems: "center", gap: "10px" }}>
              <PlatformIcon name={primaryIcon} size={24} />
              <span className="eyebrow" style={{ margin: 0 }}>
                {detectedPlatform !== "unknown"
                  ? isAr
                    ? "الخيار الأنسب لجهازك الحالي"
                    : "Recommended for your platform"
                  : isAr
                    ? "حزمة سطح المكتب القياسية"
                    : "Primary Desktop Installer"}
              </span>
            </div>
            <span className="pill pill-orange mono" data-ltr="true">{rel.tag}</span>
          </div>

          <div style={{ display: "grid", gap: "6px", minWidth: 0 }}>
            <h2 className="h2">
              <bdi dir="ltr">
                {versionTitle} · {primary.rule.group === "windows" ? "Windows" : primary.rule.group === "macos" ? "macOS" : "Linux"} ({archLabel(primary.rule.arch, primary.rule.group)})
              </bdi>
            </h2>
            <p className="body">
              <strong className="mono" style={{ color: "var(--ink)", wordBreak: "break-all" }} data-ltr="true">
                {primary.file.fileName}
              </strong>{" "}
              · <bdi dir="ltr">{formatSize(primary.file.size)}</bdi> ·{" "}
              {isAr ? kindLabelAr(primary.rule.kind) : kindLabel(primary.rule.kind)} ·{" "}
              {isAr ? testedNoteAr(primary.rule.kind) : testedNote(primary.rule.kind)}
            </p>
            <p className="body" style={{ fontSize: "0.86rem", color: "var(--ink-3)" }}>
              {isAr
                ? signingNoteAr(primary.file.signing, primary.rule.group, primary.key)
                : signingNote(primary.file.signing, primary.rule.group, primary.key)}
            </p>
          </div>

          <div className="actions" style={{ marginBlockStart: "4px" }}>
            <a href={primary.file.url} className="btn btn-primary" rel="noopener noreferrer" style={{ wordBreak: "break-word" }}>
              <Download size={16} />
              <span>{isAr ? <>تنزيل <bdi dir="ltr">{primary.file.fileName}</bdi></> : `Download (${formatSize(primary.file.size)})`}</span>
            </a>
            <a
              href={releaseAssetUrl(rel.tag, primary.file.companions.checksums)}
              className="btn btn-secondary"
              rel="noopener noreferrer"
            >
              {isAr ? "ملف بصمات SHA-256" : "SHA256SUMS"}
            </a>
            <a
              href={releaseAssetUrl(rel.tag, primary.file.companions.sbom)}
              className="btn btn-secondary"
              rel="noopener noreferrer"
            >
              {isAr ? "بيان المكونات SBOM" : "CycloneDX SBOM"}
            </a>
          </div>

          <div style={{ paddingBlockStart: "10px", borderBlockStart: "1px solid var(--line)" }}>
            <ShaCopy sha={primary.file.sha256} label="SHA-256" itemLabel={primary.file.fileName} isAr={isAr} />
          </div>
        </div>
      ) : null}

      {/* Beta & Clinical Scope Disclosure Banner */}
      <div className="notice">
        <strong>
          {isAr ? `ليس إصداراً إنتاجياً · ${versionTitle}` : `Not a production release · ${versionTitle}`}
        </strong>
        <span>
          {isAr ? (
            <>
              بصمة المصدر المصدّقة <code className="mono-inline" data-ltr="true">{rel.sourceSha}</code>. بيانات المرضى الحقيقية والقرارات السريرية غير مصرح بها في هذه المرحلة التجريبية الهندسية.{" "}
              <a href={docs.issues} target="_blank" rel="noopener noreferrer" className="text-link">
                الإبلاغ عن مشكلة
              </a>
            </>
          ) : (
            <>
              Source commit <code className="mono-inline" data-ltr="true">{rel.sourceSha}</code>.{" "}
              Real patient records and clinical decisions aren&apos;t authorized. Signed off by human engineering review with verifiable build provenance.{" "}
              <a href={docs.issues} target="_blank" rel="noopener noreferrer" className="text-link">
                Report a problem
              </a>
            </>
          )}
        </span>
      </div>

      {/* All 13 verified artifacts grouped in clean accessible disclosures by OS */}
      <div className="stack" style={{ gap: "12px" }}>
        {GROUPS.map((grp) => {
          const items = downloadsFor(rel, grp.id);
          if (items.length === 0) return null;
          return (
            <details key={grp.id} className="disclosure" open={grp.id === activeGroup}>
              <summary>
                <span style={{ display: "inline-flex", alignItems: "center", gap: "10px" }}>
                  {grp.icon ? <PlatformIcon name={grp.icon} size={20} /> : <GitHub size={18} />}
                  <span>{isAr ? grp.titleAr : grp.title}</span>
                </span>
                <span style={{ display: "inline-flex", alignItems: "center", gap: "10px" }}>
                  <span className="pill">{items.length} {isAr ? "حزم موثقة" : "verified artifacts"}</span>
                  <ChevronDown size={16} />
                </span>
              </summary>

              <div className="disclosure-body stack" style={{ gap: "12px", paddingTop: "4px" }}>
                {items.map((item) => {
                  const rule = DOWNLOADS[item.key];
                  return (
                    <div
                      key={item.key}
                      style={{
                        padding: "16px",
                        borderRadius: "8px",
                        border: "1px solid var(--line)",
                        backgroundColor: "var(--bg-surface)",
                        display: "grid",
                        gap: "10px",
                        minWidth: 0,
                      }}
                    >
                      <div style={{ display: "flex", flexWrap: "wrap", justifyContent: "space-between", alignItems: "center", gap: "10px", minWidth: 0 }}>
                        <div style={{ minWidth: 0 }}>
                          <strong className="mono" style={{ color: "var(--ink)", fontSize: "0.92rem", wordBreak: "break-all" }} data-ltr="true">
                            {item.file.fileName}
                          </strong>
                          <div className="body" style={{ fontSize: "0.82rem", color: "var(--ink-3)" }}>
                            {isAr ? kindLabelAr(rule.kind) : kindLabel(rule.kind)} ·{" "}
                            <bdi dir="ltr">{archLabel(rule.arch, rule.group)}</bdi> ·{" "}
                            <bdi dir="ltr">{formatSize(item.file.size)}</bdi> ·{" "}
                            {isAr ? testedNoteAr(rule.kind) : testedNote(rule.kind)}
                          </div>
                        </div>
                        <a
                          href={item.file.url}
                          className="btn btn-secondary"
                          rel="noopener noreferrer"
                          aria-label={isAr ? `تنزيل ${item.file.fileName}` : `Download ${item.file.fileName}`}
                          style={{ padding: "8px 16px" }}
                        >
                          <Download size={15} />
                          <span>{isAr ? "تنزيل" : "Download"}</span>
                        </a>
                      </div>

                      <p className="body" style={{ fontSize: "0.82rem" }}>
                        {isAr
                          ? signingNoteAr(item.file.signing, rule.group, item.key)
                          : signingNote(item.file.signing, rule.group, item.key)}
                      </p>
                      <ShaCopy sha={item.file.sha256} label="SHA-256" itemLabel={item.file.fileName} isAr={isAr} />

                      <div style={{ display: "flex", flexWrap: "wrap", gap: "12px", fontSize: "0.78rem", minWidth: 0 }}>
                        {Object.entries(item.file.companions).map(([compName, file]) =>
                          file ? (
                            <a
                              key={compName}
                              href={releaseAssetUrl(rel.tag, file)}
                              rel="noopener noreferrer"
                              aria-label={`${compName}: ${file}`}
                              className="text-link mono"
                              style={{ wordBreak: "break-all" }}
                              data-ltr="true"
                            >
                              {compName}: {file}
                            </a>
                          ) : null,
                        )}
                      </div>
                    </div>
                  );
                })}
              </div>
            </details>
          );
        })}
      </div>

      {/* Honest First-Run Signing & Verification Guide */}
      <div className="grid-2">
        <div className="surface-card">
          <div style={{ display: "inline-flex", alignItems: "center", gap: "8px" }}>
            <Lock size={16} />
            <h3 className="h3">{isAr ? "التحقق من البصمة وإثبات البناء SLSA" : "Verify SHA-256 & SLSA build provenance"}</h3>
          </div>
          <p className="body">
            {isAr
              ? "تحقق دائماً من بصمة SHA-256 أو شهادة SLSA v1 قبل التشغيل. تبقى بوابات التوقيع التجاري مفتوحة بصراحة دون شهادات مدفوعة."
              : "Always verify the SHA-256 digest or GitHub SLSA v1 provenance before running unsigned Windows/Linux or ad-hoc macOS packages."}
          </p>
          <div className={styles.codeBox}>
            <pre className={styles.codeBody} data-ltr="true">
              <code>{`# Windows (PowerShell)\nGet-FileHash .\\${primary?.file.fileName ?? "MedScale_0.1.0_x64-setup.exe"} -Algorithm SHA256\n\n# macOS / Linux + GitHub SLSA provenance\nsha256sum -c SHA256SUMS\ngh attestation verify ${primary?.file.fileName ?? "MedScale_0.1.0_x64-setup.exe"} -R AbdulazizShehri/MedScale`}</code>
            </pre>
          </div>
        </div>

        <div className="surface-card">
          <h3 className="h3">{isAr ? "دقائقك الخمس الأولى بعد التثبيت" : "Your first 5 minutes inside MedScale"}</h3>
          <ol className="factList">
            {isAr ? (
              <>
                <li>افتح التطبيق واختر <strong>مساحة العمل الاصطناعية</strong> لتجربة السجلات والاقتباسات وسياسات الخصوصية فوراً.</li>
                <li>اضغط <code className="mono-inline" data-ltr="true">Ctrl/Cmd + K</code> لفتح لوحة الأوامر والتنقل السريع بين الشاشات.</li>
                <li>أو نفّذ <code className="mono-inline" data-ltr="true">medscale status --json</code> من الطرفية بعد وضع الأداة في <code className="mono-inline" data-ltr="true">PATH</code>.</li>
              </>
            ) : (
              <>
                <li>Launch Desktop and choose <strong>Synthetic workspace</strong> to inspect realistic records, citations &amp; PDPL demo data immediately.</li>
                <li>Press <code className="mono-inline" data-ltr="true">Ctrl/Cmd + K</code> to open Command Palette and jump across Privacy, Models, Research OS, or Audio.</li>
                <li>Or run <code className="mono-inline" data-ltr="true">medscale status --json</code> from terminal after placing the CLI binary on <code className="mono-inline" data-ltr="true">PATH</code>.</li>
              </>
            )}
          </ol>
          <p className="body" style={{ fontSize: "0.84rem" }}>
            <a href={docs.signing} target="_blank" rel="noopener noreferrer" className="text-link">
              {isAr ? "اقرأ سياسة التوقيع الرقمي (EN)" : "Read the Code Signing Policy"}
            </a>{" "}
            ·{" "}
            <a href={docs.desktopGuide} target="_blank" rel="noopener noreferrer" className="text-link">
              {isAr ? "دليل مستخدم سطح المكتب (EN)" : "Desktop User Guide"}
            </a>
          </p>
        </div>
      </div>

      {/* Download Error Handling & Fallback */}
      <div className="notice">
        <strong>
          {isAr ? "استكشاف أخطاء التنزيل والتشغيل الأول" : "Download recovery & first-launch troubleshooting"}
        </strong>
        <span>
          {isAr ? (
            <>
              إذا انقطع التنزيل أو لم تطابق بصمة SHA-256 الملف الموثق، احذف الملف الجزئي وأعد التنزيل مباشرةً من{" "}
              <a href={`https://github.com/AbdulazizShehri/MedScale/releases/tag/${rel.tag}`} target="_blank" rel="noopener noreferrer" className="text-link">
                صفحة الإصدار <bdi dir="ltr">{rel.tag}</bdi> على GitHub
              </a>
              . في حال منع Smart App Control تشغيل المثبّت غير الموقّع أو استمرار فشل التحقق، راجع{" "}
              <a href={docs.issues} target="_blank" rel="noopener noreferrer" className="text-link">
                الإبلاغ عن مشكلة
              </a>
              .
            </>
          ) : (
            <>
              If a download stalls or its SHA-256 digest does not match this table, discard the partial file and re-fetch directly from{" "}
              <a href={`https://github.com/AbdulazizShehri/MedScale/releases/tag/${rel.tag}`} target="_blank" rel="noopener noreferrer" className="text-link">
                GitHub Release {rel.tag}
              </a>
              . Windows 11 Smart App Control blocks unsigned installers (do not disable OS protections); macOS requires{" "}
              <strong>System Settings &rarr; Privacy &amp; Security &rarr; Open Anyway</strong> once. For broken assets or hash mismatches,{" "}
              <a href={docs.issues} target="_blank" rel="noopener noreferrer" className="text-link">
                open an issue
              </a>
              .
            </>
          )}
        </span>
      </div>
    </div>
  );
}
