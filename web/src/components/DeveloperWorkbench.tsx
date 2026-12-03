"use client";

import { useState } from "react";
import { DEV_SNIPPETS } from "@/lib/capabilities-data";
import { handleTabKeyDown } from "@/lib/use-tabs";
import { Check, CopyIcon } from "./Icons";
import styles from "./Interactive.module.css";

const DEV_IDS = DEV_SNIPPETS.map((s) => s.id);

export function DeveloperWorkbench({ locale = "en" }: { locale?: "en" | "ar" }) {
  const isAr = locale === "ar";
  const [tabId, setTabId] = useState(DEV_SNIPPETS[0].id);
  const [copied, setCopied] = useState(false);
  const active = DEV_SNIPPETS.find((s) => s.id === tabId) ?? DEV_SNIPPETS[0];

  const copyLabelIdle = isAr ? "نسخ المثال" : "Copy snippet";
  const copyLabelDone = isAr ? "تم النسخ" : "Copied";

  async function copyCode() {
    try {
      await navigator.clipboard.writeText(active.code);
      setCopied(true);
      setTimeout(() => setCopied(false), 1800);
    } catch {
      setCopied(false);
    }
  }

  return (
    <div className="stack" style={{ gap: "14px" }}>
      <div className={styles.pillTabs} style={{ marginBlockEnd: 0 }} role="tablist" aria-label={isAr ? "واجهات التطوير المدعومة" : "MedScale developer surfaces"}>
        {DEV_SNIPPETS.map((s) => {
          const isSel = active.id === s.id;
          return (
            <button
              key={s.id}
              id={`tab-dev-${s.id}`}
              type="button"
              role="tab"
              tabIndex={isSel ? 0 : -1}
              aria-selected={isSel}
              aria-controls="panel-dev"
              onClick={() => {
                setTabId(s.id);
                setCopied(false);
              }}
              onKeyDown={(e) => handleTabKeyDown(e, DEV_IDS, active.id, (id) => {
                setTabId(id);
                setCopied(false);
              }, "dev")}
              className={`${styles.pillTab} ${isSel ? styles.pillTabActive : ""}`}
              dir={isAr ? "ltr" : undefined}
              lang={isAr ? "en" : undefined}
            >
              {s.label}
            </button>
          );
        })}
      </div>

      <div id="panel-dev" className={styles.codeBox} role="tabpanel" aria-labelledby={`tab-dev-${active.id}`}>
        <div className={styles.codeHead}>
          <span className="mono accent-blue" data-ltr="true">{active.install}</span>
          <button
            type="button"
            onClick={copyCode}
            style={{
              display: "inline-flex",
              alignItems: "center",
              gap: "6px",
              padding: "6px 12px",
              minHeight: "44px",
              borderRadius: "6px",
              border: "1px solid var(--line-strong)",
              backgroundColor: "var(--bg-elevated)",
              color: "var(--ink)",
              fontSize: "0.78rem",
              fontWeight: 600,
              cursor: "pointer",
            }}
          >
            {copied ? <Check size={14} /> : <CopyIcon size={14} />}
            <span>{copied ? copyLabelDone : copyLabelIdle}</span>
          </button>
        </div>
        <pre className={styles.codeBody} data-ltr="true">
          <code>{active.code}</code>
        </pre>
        <div className={styles.codeHead} style={{ borderBlockEnd: 0, borderBlockStart: "1px solid var(--line)" }}>
          <span dir={isAr ? "ltr" : undefined} lang={isAr ? "en" : undefined}>{active.note}</span>
        </div>
      </div>
    </div>
  );
}
