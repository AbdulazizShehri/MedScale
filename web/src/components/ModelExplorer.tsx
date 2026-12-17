"use client";

import { useEffect, useMemo, useRef, useState } from "react";
import {
  filterCatalogRows,
  formatDiskTenths,
  formatParams,
  hydrateCatalogRows,
  paginateRows,
  type CatalogModelRecord,
  type CatalogSummary,
  type CompactCatalogIndex,
  type ExpectationKind,
} from "@/lib/catalog";
import { describeCatalogModel, formatCatalogProvenance } from "@/lib/model-identity";
import { asset } from "@/lib/site";
import { Check, CopyIcon, SearchIcon } from "./Icons";
import styles from "./Explorer.module.css";

const EXP_LABELS: Record<ExpectationKind, { text: string; arText: string; pill: string }> = {
  executed_tested: { text: "Executed tested", arText: "تم تنفيذها واختبارها", pill: "pill pill-blue" },
  expected_runnable: { text: "Expected ONNX", arText: "متوقع تشغيله ONNX", pill: "pill pill-blue" },
  expected_safetensors: { text: "Expected Safetensors", arText: "متوقع تشغيله Safetensors", pill: "pill pill-blue" },
  expected_zeroshot: { text: "Expected GLiNER", arText: "متوقع تشغيله GLiNER", pill: "pill pill-blue" },
  measured_over_bound: { text: "Measured > 1 GiB bound", arText: "تتجاوز حد 1 GiB (مقاس)", pill: "pill pill-orange" },
  estimated_over_bound: { text: "Estimated > 1 GiB bound", arText: "تتجاوز حد 1 GiB (تقديري)", pill: "pill pill-orange" },
  known_unsupported: { text: "Known unsupported", arText: "غير مدعوم حالياً", pill: "pill" },
  no_onnx_artifact: { text: "No runnable artifact", arText: "لا توجد أوزان تشغيلية", pill: "pill" },
  unsupported_task: { text: "External / Gen task", arText: "مهمة خارجية / توليد", pill: "pill" },
  untested: { text: "Untested", arText: "غير مختبر", pill: "pill" },
};

export function ModelExplorer({ summary, locale = "en" }: { summary: CatalogSummary; locale?: "en" | "ar" }) {
  const isAr = locale === "ar";
  const [fullRows, setFullRows] = useState<CatalogModelRecord[] | null>(null);
  const [loadingFull, setLoadingFull] = useState(false);
  const [loadError, setLoadError] = useState(false);

  const [query, setQuery] = useState("");
  const [family, setFamily] = useState("all");
  const [language, setLanguage] = useState("all");
  const [format, setFormat] = useState("all");
  const [expectation, setExpectation] = useState("all");
  const [sortBy, setSortBy] = useState<"relevance" | "params_asc" | "params_desc" | "f1_desc" | "name_asc">("relevance");
  const [page, setPage] = useState(1);
  const [selected, setSelected] = useState<CatalogModelRecord>(summary.featured[0]);
  const [copiedTarget, setCopiedTarget] = useState<"cmd" | "alias" | "source" | null>(null);
  const copyTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(() => {
    return () => {
      if (copyTimerRef.current !== null) clearTimeout(copyTimerRef.current);
    };
  }, []);

  // Hydrate full 2,266-model index once on mount from local static asset in background
  useEffect(() => {
    let cancelled = false;
    setLoadingFull(true);
    setLoadError(false);
    void (async () => {
      try {
        const res = await fetch(asset("/data/models-index.json"));
        if (!res.ok) throw new Error(`HTTP ${res.status}`);
        const json = (await res.json()) as CompactCatalogIndex;
        if (!cancelled) setFullRows(hydrateCatalogRows(json));
      } catch {
        if (!cancelled) setLoadError(true);
      } finally {
        if (!cancelled) setLoadingFull(false);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, []);

  const activeSource = fullRows ?? summary.featured;
  const filtered = useMemo(
    () =>
      filterCatalogRows(activeSource, {
        query,
        family,
        language,
        format,
        expectation,
        sortBy,
      }),
    [activeSource, query, family, language, format, expectation, sortBy],
  );

  const paged = useMemo(() => paginateRows(filtered, page, 50), [filtered, page]);

  useEffect(() => {
    setPage(1);
  }, [query, family, language, format, expectation, sortBy]);

  // Published v0.1.0 CLI binaries support both --model <medscale/...> alias and --repo-id <owner/name>.
  const cardCmd = selected ? `medscale packs card --model ${selected.medscale_catalog_id} --json` : "";
  const copyCmdIdle = isAr ? "نسخ أمر الفحص" : "Copy command";
  const copyCmdDone = isAr ? "تم النسخ" : "Copied";

  async function copyValue(value: string, target: "cmd" | "alias" | "source") {
    if (!value) return;
    try {
      await navigator.clipboard.writeText(value);
      setCopiedTarget(target);
      if (copyTimerRef.current !== null) clearTimeout(copyTimerRef.current);
      copyTimerRef.current = setTimeout(() => {
        setCopiedTarget(null);
        copyTimerRef.current = null;
      }, 1600);
    } catch {
      setCopiedTarget(null);
    }
  }

  return (
    <div className="stack" style={{ gap: "20px" }}>
      {/* Live Filters */}
      <div className={styles.toolbar} role="search" aria-label={isAr ? "تصفية فهرس النماذج" : "Filter model catalog"}>
        <label className={styles.field}>
          <span>{isAr ? "بحث باسم النموذج أو المعرّف" : "Search model or identifier"}</span>
          <div style={{ position: "relative" }}>
            <input
              type="search"
              className={styles.input}
              placeholder={
                isAr
                  ? "مثال: MedScale Anatomy أو medscale/anatomy أو معرف المصدر..."
                  : "Search MedScale Anatomy, medscale/..., bert, ar, or source ID..."
              }
              value={query}
              onChange={(e) => setQuery(e.target.value)}
            />
          </div>
        </label>

        <label className={styles.field}>
          <span>{isAr ? "الفئة" : "Family"}</span>
          <select className={styles.select} value={family} onChange={(e) => setFamily(e.target.value)}>
            <option value="all">{isAr ? `الكل (${summary.familiesCount})` : `All (${summary.familiesCount})`}</option>
            {summary.byFamily.map(([fam, count]) => (
              <option key={fam} value={fam}>
                {fam} ({count})
              </option>
            ))}
          </select>
        </label>

        <label className={styles.field}>
          <span>{isAr ? "اللغة" : "Language"}</span>
          <select className={styles.select} value={language} onChange={(e) => setLanguage(e.target.value)}>
            <option value="all">{isAr ? `كل اللغات (${summary.languagesCount})` : `All (${summary.languagesCount})`}</option>
            {summary.byLanguage.map(([lang, count]) => (
              <option key={lang} value={lang}>
                {lang} ({count})
              </option>
            ))}
          </select>
        </label>

        <label className={styles.field}>
          <span>{isAr ? "الصيغة" : "Format"}</span>
          <select className={styles.select} value={format} onChange={(e) => setFormat(e.target.value)}>
            <option value="all">{isAr ? "كل الصيغ" : "All formats"}</option>
            {summary.byFormat.map(([fmt, count]) => (
              <option key={fmt} value={fmt}>
                {fmt} ({count})
              </option>
            ))}
          </select>
        </label>

        <label className={styles.field}>
          <span>{isAr ? "حالة التشغيل" : "Runtime gate"}</span>
          <select className={styles.select} value={expectation} onChange={(e) => setExpectation(e.target.value)}>
            <option value="all">{isAr ? "كل الحالات" : "All states"}</option>
            {summary.byExpectation.map(([exp, count]) => {
              const info = EXP_LABELS[exp as ExpectationKind];
              const txt = info ? (isAr ? info.arText : info.text) : exp;
              return (
                <option key={exp} value={exp}>
                  {txt} ({count})
                </option>
              );
            })}
          </select>
        </label>
      </div>

      {/* Status & Sort Bar */}
      <div className={styles.statusBar} aria-live="polite">
        <div>
          {fullRows ? (
            <span>
              {isAr
                ? `عرض ${paged.items.length} من أصل ${filtered.length} نموذج مطابق (إجمالي الفهرس ${fullRows.length})`
                : `Showing ${paged.items.length} of ${filtered.length.toLocaleString()} matching rows (${fullRows.length.toLocaleString()} indexed locally)`}
            </span>
          ) : (
            <span>
              {loadingFull
                ? isAr
                  ? `جارٍ تحميل الفهرس الكامل (${summary.totalModels.toLocaleString()} نموذجاً) محلياً...`
                  : `Showing ${summary.featured.length} featured catalog models · loading full ${summary.totalModels.toLocaleString()}-model index...`
                : loadError
                  ? isAr
                    ? "تم عرض المعاينة الأولية (تعذر تحميل الفهرس الكامل دون خادم)."
                    : "Featured preview loaded (full JSON unavailable in offline preview)."
                  : isAr
                    ? `${summary.featured.length} نموذجاً مميزاً جاهزاً`
                    : `${summary.featured.length} featured models ready`}
            </span>
          )}
        </div>

        <div style={{ display: "flex", alignItems: "center", gap: "10px", flexWrap: "wrap" }}>
          <label style={{ display: "inline-flex", alignItems: "center", gap: "6px", fontSize: "0.84rem" }}>
            <span className="mute">{isAr ? "الترتيب:" : "Sort:"}</span>
            <select
              className={`${styles.select} ${styles.sortSelect}`}
              value={sortBy}
              onChange={(e) => setSortBy(e.target.value as typeof sortBy)}
            >
              <option value="relevance">{isAr ? "المنفذة أولاً + F1" : "Executed first + F1"}</option>
              <option value="f1_desc">{isAr ? "الأعلى في درجة F1" : "Highest reported F1"}</option>
              <option value="params_asc">{isAr ? "الأصغر حجماً (المعاملات)" : "Smallest parameters"}</option>
              <option value="params_desc">{isAr ? "الأكبر حجماً (المعاملات)" : "Largest parameters"}</option>
              <option value="name_asc">{isAr ? "الاسم (أ → ي)" : "Name (A–Z)"}</option>
            </select>
          </label>
          {(query || family !== "all" || language !== "all" || format !== "all" || expectation !== "all") ? (
            <button
              type="button"
              className={styles.rowBtn}
              onClick={() => {
                setQuery("");
                setFamily("all");
                setLanguage("all");
                setFormat("all");
                setExpectation("all");
              }}
            >
              {isAr ? "مسح التصفية" : "Clear filters"}
            </button>
          ) : null}
        </div>
      </div>

      {/* Selected Model Details, Source, License & Provenance Inspector */}
      {selected ? (
        <section
          className={`surface-card ${styles.inspector}`}
          aria-live="polite"
          aria-label={isAr ? "تفاصيل النموذج والمصدر والترخيص وسلسلة النسب" : "Model Details, Source, License and Provenance"}
          data-model-inspector="true"
        >
          <div style={{ display: "flex", flexWrap: "wrap", justifyContent: "space-between", alignItems: "flex-start", gap: "10px" }}>
            <div style={{ display: "grid", gap: "6px" }}>
              <div style={{ display: "flex", flexWrap: "wrap", alignItems: "center", gap: "8px" }}>
                <span className="pill">{selected.model_family}</span>
                <code className="mono" style={{ fontSize: "0.78rem", color: "var(--blue)" }} data-ltr="true">
                  {selected.medscale_catalog_id}
                </code>
                <button
                  type="button"
                  className={`${styles.rowBtn} ${styles.compactBtn}`}
                  onClick={() => void copyValue(selected.medscale_catalog_id, "alias")}
                  style={{ display: "inline-flex", alignItems: "center", gap: "4px" }}
                >
                  {copiedTarget === "alias" ? <Check size={12} /> : <CopyIcon size={12} />}
                  <span>{copiedTarget === "alias" ? copyCmdDone : isAr ? "نسخ المعرّف" : "Copy alias"}</span>
                </button>
              </div>
              <h3 className="h3" style={{ margin: 0 }} data-inspector-title="true">
                <bdi dir="ltr">{selected.display_name}</bdi>
              </h3>
            </div>
            <span className={EXP_LABELS[selected.exp].pill}>
              {isAr ? EXP_LABELS[selected.exp].arText : EXP_LABELS[selected.exp].text}
            </span>
          </div>

          <p className="body" style={{ margin: 0, fontSize: "0.9rem" }}>
            {describeCatalogModel(selected, locale)}
          </p>

          <div className={styles.inspectorMetaGrid}>
            <div>
              <div className="mute" style={{ fontSize: "0.72rem" }}>{isAr ? "المهمة" : "Task"}</div>
              <code className="mono-inline" data-ltr="true">{selected.task}</code>
            </div>
            <div>
              <div className="mute" style={{ fontSize: "0.72rem" }}>{isAr ? "البنية" : "Architecture"}</div>
              <code className="mono-inline" data-ltr="true">{selected.architecture}</code>
            </div>
            <div>
              <div className="mute" style={{ fontSize: "0.72rem" }}>{isAr ? "المعاملات والحجم" : "Parameters & Est. Size"}</div>
              <strong>
                <bdi dir="ltr">
                  {formatParams(selected.paramsM)}
                  {selected.parameter_count ? ` (${selected.parameter_count.toLocaleString()})` : ""} ·{" "}
                  {formatDiskTenths(selected.diskMbTenths)}
                </bdi>
              </strong>
            </div>
            <div>
              <div className="mute" style={{ fontSize: "0.72rem" }}>{isAr ? "الصيغ" : "Formats"}</div>
              <code className="mono-inline" data-ltr="true">{selected.format.join(", ")}</code>
            </div>
            <div>
              <div className="mute" style={{ fontSize: "0.72rem" }}>{isAr ? "المحرك وحالة التنفيذ" : "Runtime & Status"}</div>
              <code className="mono-inline" data-ltr="true">{selected.runtime_compatibility} ({selected.execution_status})</code>
            </div>
            <div>
              <div className="mute" style={{ fontSize: "0.72rem" }}>{isAr ? "اللغات" : "Languages"}</div>
              <code className="mono-inline" data-ltr="true">{selected.languages.join(", ") || "—"}</code>
            </div>
          </div>

          <div className={styles.provenanceBox} data-provenance-panel="true">
            <h4 className="eyebrow" style={{ margin: 0 }}>
              {isAr ? "المصدر والترخيص وسلسلة النسب" : "Source, License & Provenance"}
            </h4>
            <div style={{ display: "flex", flexWrap: "wrap", gap: "12px 18px", alignItems: "center" }}>
              <span>
                {isAr ? "الناشر والمستودع المصدري:" : "Source Publisher & Repository:"}{" "}
                <code className="mono-inline" data-ltr="true">
                  {selected.source_publisher} · {selected.source_repo_id}
                </code>
              </span>
              <button
                type="button"
                className={`${styles.rowBtn} ${styles.compactBtn}`}
                onClick={() => void copyValue(selected.source_repo_id, "source")}
                style={{ display: "inline-flex", alignItems: "center", gap: "4px" }}
              >
                {copiedTarget === "source" ? <Check size={12} /> : <CopyIcon size={12} />}
                <span>{copiedTarget === "source" ? copyCmdDone : isAr ? "نسخ معرف المصدر" : "Copy source ID"}</span>
              </button>
              <span>
                {isAr ? "المراجعة المثبتة:" : "Pinned Revision:"}{" "}
                <code className="mono-inline" data-ltr="true">
                  {selected.source_revision ??
                    (isAr
                      ? `فهرس ${summary.catalogSnapshotCommit.slice(0, 8)} (الأوزان غير مثبتة)`
                      : `unpinned (catalog ${summary.catalogSnapshotCommit.slice(0, 8)})`)}
                </code>
              </span>
              <span>
                {isAr ? "الترخيص:" : "License:"}{" "}
                <code className="mono-inline" data-ltr="true">{selected.license}</code>
              </span>
            </div>
            <p className="mute" style={{ margin: 0, fontSize: "0.79rem", lineHeight: 1.55 }}>
              {formatCatalogProvenance(selected.source_repo_id, selected.source_publisher, selected.license, locale)}
            </p>
          </div>

          <div className={styles.cliBox}>
            <div style={{ display: "grid", gap: "2px" }}>
              <span className="mute" style={{ fontSize: "0.74rem" }}>
                {isAr ? "فحص بطاقة النموذج في CLI:" : "CLI Card Inspection:"}
              </span>
              <code className="body mono" style={{ fontSize: "0.79rem", color: "var(--blue)" }} data-ltr="true">
                {cardCmd}
              </code>
            </div>
            <button
              type="button"
              className={styles.rowBtn}
              onClick={() => void copyValue(cardCmd, "cmd")}
              style={{ display: "inline-flex", alignItems: "center", gap: "6px" }}
            >
              {copiedTarget === "cmd" ? <Check size={13} /> : <CopyIcon size={13} />}
              <span>{copiedTarget === "cmd" ? copyCmdDone : copyCmdIdle}</span>
            </button>
          </div>
        </section>
      ) : null}

      {/* Paginated Catalog Table */}
      <div className="table-wrap">
        <table className="spec-table">
          <thead>
            <tr>
              <th>{isAr ? "النموذج" : "Model"}</th>
              <th>{isAr ? "الفئة والمهمة" : "Family & Task"}</th>
              <th>{isAr ? "اللغات" : "Langs"}</th>
              <th>{isAr ? "المعاملات / الحجم" : "Size"}</th>
              <th>{isAr ? "المحرك والصيغ" : "Runtime"}</th>
              <th>F1</th>
              <th>{isAr ? "حالة الأهلية" : "Compatibility"}</th>
            </tr>
          </thead>
          <tbody>
            {paged.items.length === 0 ? (
              <tr>
                <td colSpan={7} style={{ textAlign: "center", padding: "32px 16px" }}>
                  <div style={{ display: "inline-flex", alignItems: "center", gap: "8px", color: "var(--ink-3)" }}>
                    <SearchIcon size={16} />
                    <span>{isAr ? "لا توجد نماذج مطابقة لخيارات التصفية الحالية." : "No catalog entries match the active filters."}</span>
                  </div>
                </td>
              </tr>
            ) : (
              paged.items.map((row) => {
                const badge = EXP_LABELS[row.exp];
                const isSel = selected?.source_repo_id === row.source_repo_id;
                return (
                  <tr
                    key={row.source_repo_id}
                    style={{
                      backgroundColor: isSel ? "var(--bg-surface)" : undefined,
                    }}
                  >
                    <td>
                      <button
                        type="button"
                        onClick={() => {
                          setSelected(row);
                          setCopiedTarget(null);
                        }}
                        aria-pressed={isSel}
                        className={styles.modelPickBtn}
                        style={{
                          textDecoration: isSel ? "underline" : "none",
                          color: isSel ? "var(--blue)" : "var(--ink)",
                        }}
                        data-model-title="true"
                      >
                        <bdi dir="ltr">{row.display_name}</bdi>
                      </button>
                      <div className="mute" style={{ fontSize: "0.75rem", display: "grid", gap: "2px" }}>
                        <span>
                          <code className="mono-inline" style={{ color: "var(--ink-2)" }} data-ltr="true">
                            {row.medscale_catalog_id}
                          </code>{" "}
                          · <bdi dir="ltr">{row.architecture}</bdi> ·{" "}
                          <code className="mono-inline" data-ltr="true">{row.license}</code>
                        </span>
                        <span>{describeCatalogModel(row, locale)}</span>
                      </div>
                    </td>
                    <td>
                      <div>{row.model_family}</div>
                      <div className="mono mute" style={{ fontSize: "0.74rem" }} data-ltr="true">{row.task}</div>
                    </td>
                    <td className="mono" style={{ fontSize: "0.78rem" }} data-ltr="true">
                      {row.languages.length > 0
                        ? `${row.languages.slice(0, 4).join(", ")}${row.languages.length > 4 ? ` +${row.languages.length - 4}` : ""}`
                        : "—"}
                    </td>
                    <td className="mono" style={{ fontSize: "0.8rem" }} data-ltr="true">
                      {formatParams(row.paramsM)} · {formatDiskTenths(row.diskMbTenths)}
                    </td>
                    <td>
                      <div className="mono" style={{ fontSize: "0.78rem" }} data-ltr="true">{row.runtime_compatibility}</div>
                      <div className="mono mute" style={{ fontSize: "0.72rem" }} data-ltr="true">{row.format.join(", ")}</div>
                    </td>
                    <td className="mono" style={{ fontSize: "0.8rem" }} data-ltr="true">
                      {row.f1Permille !== null ? `${(row.f1Permille / 10).toFixed(1)}%` : "—"}
                    </td>
                    <td>
                      <span className={badge.pill}>{isAr ? badge.arText : badge.text}</span>
                    </td>
                  </tr>
                );
              })
            )}
          </tbody>
        </table>
      </div>

      {/* Pagination */}
      {paged.totalPages > 1 ? (
        <div className={styles.pager}>
          <span className="mute" style={{ fontSize: "0.84rem" }}>
            {isAr
              ? `صفحة ${paged.page} من ${paged.totalPages}`
              : `Page ${paged.page} of ${paged.totalPages}`}
          </span>
          <div style={{ display: "flex", gap: "8px" }}>
            <button
              type="button"
              className={styles.rowBtn}
              disabled={paged.page <= 1}
              onClick={() => setPage((p) => Math.max(1, p - 1))}
            >
              {isAr ? "السابق" : "Previous"}
            </button>
            <button
              type="button"
              className={styles.rowBtn}
              disabled={paged.page >= paged.totalPages}
              onClick={() => setPage((p) => Math.min(paged.totalPages, p + 1))}
            >
              {isAr ? "التالي" : "Next"}
            </button>
          </div>
        </div>
      ) : null}
    </div>
  );
}
