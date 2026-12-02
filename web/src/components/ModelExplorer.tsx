"use client";

import { useCallback, useEffect, useMemo, useState } from "react";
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
  const [copiedCmd, setCopiedCmd] = useState(false);

  const loadFullIndex = useCallback(async () => {
    if (fullRows || loadingFull) return;
    setLoadingFull(true);
    setLoadError(false);
    try {
      const res = await fetch(asset("/data/models-index.json"));
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      const json = (await res.json()) as CompactCatalogIndex;
      setFullRows(hydrateCatalogRows(json));
    } catch {
      setLoadError(true);
    } finally {
      setLoadingFull(false);
    }
  }, [fullRows, loadingFull]);

  // Hydrate full 2,266-model index from local static asset in background after initial paint
  useEffect(() => {
    void loadFullIndex();
  }, [loadFullIndex]);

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

  const cardCmd = selected ? `medscale packs card --repo-id ${selected.id} --json` : "";
  const copyCmdIdle = isAr ? "نسخ الأمر" : "Copy command";
  const copyCmdDone = isAr ? "تم النسخ" : "Copied";

  async function copyCardCmd() {
    if (!cardCmd) return;
    try {
      await navigator.clipboard.writeText(cardCmd);
      setCopiedCmd(true);
      setTimeout(() => setCopiedCmd(false), 1600);
    } catch {
      setCopiedCmd(false);
    }
  }

  return (
    <div className="stack" style={{ gap: "20px" }}>
      {/* Live Filters */}
      <div className={styles.toolbar} role="search" aria-label={isAr ? "تصفية فهرس النماذج" : "Filter model catalog"}>
        <label className={styles.field}>
          <span>{isAr ? "بحث بالاسم أو البنية" : "Search repository or arch"}</span>
          <div style={{ position: "relative" }}>
            <input
              type="search"
              className={styles.input}
              placeholder={isAr ? "مثال: AnatomyDetect أو bert أو ar..." : "Search AnatomyDetect, bert, multilingual..."}
              value={query}
              onChange={(e) => setQuery(e.target.value)}
            />
          </div>
        </label>

        <label className={styles.field}>
          <span>{isAr ? "الفئة" : "Family"}</span>
          <select className={styles.select} value={family} onChange={(e) => setFamily(e.target.value)}>
            <option value="all">{isAr ? "الكل" : `All (${summary.familiesCount})`}</option>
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
            <option value="all">{isAr ? "كل اللغات (35)" : `All (${summary.languagesCount})`}</option>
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
                  ? "جارٍ تحميل الفهرس الكامل (2,266 نموذجاً) محلياً..."
                  : `Showing 24 featured verified models · loading full ${summary.totalModels.toLocaleString()}-model index...`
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
              className={styles.select}
              style={{ minHeight: "38px", padding: "4px 10px", width: "auto" }}
              value={sortBy}
              onChange={(e) => setSortBy(e.target.value as typeof sortBy)}
            >
              <option value="relevance">{isAr ? "المنفذة أولاً + F1" : "Executed first + F1"}</option>
              <option value="f1_desc">{isAr ? "الأعلى في درجة F1" : "Highest reported F1"}</option>
              <option value="params_asc">{isAr ? "الأصغر حجماً (المعاملات)" : "Smallest parameters"}</option>
              <option value="params_desc">{isAr ? "الأكبر حجماً (المعاملات)" : "Largest parameters"}</option>
              <option value="name_asc">{isAr ? "الترتيب الأبجدي A–Z" : "Name A–Z"}</option>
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

      {/* Selected Model CLI Inspector */}
      {selected ? (
        <div className="surface-card" style={{ padding: "18px 20px", gap: "10px" }} aria-live="polite">
          <div style={{ display: "flex", flexWrap: "wrap", justifyContent: "space-between", alignItems: "center", gap: "8px" }}>
            <strong className="mono" style={{ fontSize: "0.94rem", color: "var(--ink)" }} data-ltr="true">
              {selected.id}
            </strong>
            <span className={EXP_LABELS[selected.exp].pill}>
              {isAr ? EXP_LABELS[selected.exp].arText : EXP_LABELS[selected.exp].text}
            </span>
          </div>
          <div style={{ display: "flex", flexWrap: "wrap", gap: "14px", fontSize: "0.82rem", color: "var(--ink-2)" }}>
            <span>{isAr ? "الفئة:" : "Family:"} <strong>{selected.family}</strong></span>
            <span>{isAr ? "البنية:" : "Arch:"} <code className="mono-inline" data-ltr="true">{selected.arch}</code></span>
            <span>{isAr ? "المعاملات:" : "Params:"} <strong><bdi dir="ltr">{formatParams(selected.paramsM)}</bdi></strong></span>
            <span>{isAr ? "الحجم التقديري:" : "Est. Size:"} <strong><bdi dir="ltr">{formatDiskTenths(selected.diskMbTenths)}</bdi></strong></span>
            <span>{isAr ? "اللغات:" : "Languages:"} <code className="mono-inline" data-ltr="true">{selected.languages.join(", ") || "—"}</code></span>
            <span>{isAr ? "المحرك:" : "Runtime:"} <code className="mono-inline" data-ltr="true">{selected.runtime}</code></span>
          </div>
          <div style={{ display: "flex", flexWrap: "wrap", justifyContent: "space-between", alignItems: "center", gap: "10px" }}>
            <code className="body mono" style={{ fontSize: "0.79rem", color: "var(--blue)" }} data-ltr="true">
              {cardCmd}
            </code>
            <button
              type="button"
              className={styles.rowBtn}
              onClick={copyCardCmd}
              style={{ display: "inline-flex", alignItems: "center", gap: "6px" }}
            >
              {copiedCmd ? <Check size={13} /> : <CopyIcon size={13} />}
              <span>{copiedCmd ? copyCmdDone : copyCmdIdle}</span>
            </button>
          </div>
        </div>
      ) : null}

      {/* Paginated Catalog Table */}
      <div className="table-wrap">
        <table className="spec-table">
          <thead>
            <tr>
              <th>{isAr ? "معرّف النموذج المصدري" : "Source Repository"}</th>
              <th>{isAr ? "الفئة" : "Family"}</th>
              <th>{isAr ? "اللغات" : "Langs"}</th>
              <th>{isAr ? "المعاملات / الحجم" : "Size"}</th>
              <th>{isAr ? "المحرك" : "Runtime"}</th>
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
                const isSel = selected?.id === row.id;
                return (
                  <tr
                    key={row.id}
                    style={{
                      backgroundColor: isSel ? "var(--bg-surface)" : undefined,
                    }}
                  >
                    <td>
                      <button
                        type="button"
                        onClick={() => {
                          setSelected(row);
                          setCopiedCmd(false);
                        }}
                        aria-pressed={isSel}
                        className={`mono ${styles.modelPickBtn}`}
                        style={{
                          textDecoration: isSel ? "underline" : "none",
                          color: isSel ? "var(--blue)" : "var(--ink)",
                        }}
                        data-ltr="true"
                      >
                        {row.id}
                      </button>
                      <div className="mute" style={{ fontSize: "0.75rem" }}>
                        <bdi dir="ltr">{row.arch} · {row.formats.join(", ")}</bdi> ·{" "}
                        {row.status === 1
                          ? isAr
                            ? "متاح للفحص (ترخيص مصدري حر)"
                            : "Discoverable (Permissive claim)"
                          : isAr
                            ? "حقوق التوزيع قيد المراجعة"
                            : "RightsPending"}
                      </div>
                    </td>
                    <td>{row.family}</td>
                    <td className="mono" style={{ fontSize: "0.78rem" }} data-ltr="true">
                      {row.languages.slice(0, 4).join(", ")}
                      {row.languages.length > 4 ? ` +${row.languages.length - 4}` : ""}
                    </td>
                    <td className="mono" style={{ fontSize: "0.8rem" }} data-ltr="true">
                      {formatParams(row.paramsM)} · {formatDiskTenths(row.diskMbTenths)}
                    </td>
                    <td className="mono" style={{ fontSize: "0.78rem" }} data-ltr="true">
                      {row.runtime}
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
