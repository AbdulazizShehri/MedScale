"use client";

import { useState } from "react";
import { WORKSPACE_VIEWS } from "@/lib/capabilities-data";
import { handleTabKeyDown } from "@/lib/use-tabs";
import { Shot } from "./Shot";
import styles from "./Interactive.module.css";

const VIEW_IDS = WORKSPACE_VIEWS.map((v) => v.id);

export function WorkspaceShowcase({ locale = "en" }: { locale?: "en" | "ar" }) {
  const isAr = locale === "ar";
  const [activeId, setActiveId] = useState(WORKSPACE_VIEWS[0].id);
  const current = WORKSPACE_VIEWS.find((v) => v.id === activeId) ?? WORKSPACE_VIEWS[0];

  return (
    <div className={styles.splitStage}>
      <div
        className={styles.tabColumn}
        role="tablist"
        aria-orientation="vertical"
        aria-label={isAr ? "قدرات MedScale Desktop" : "MedScale Desktop capabilities"}
      >
        {WORKSPACE_VIEWS.map((view) => {
          const selected = view.id === current.id;
          return (
            <button
              key={view.id}
              id={`tab-ws-${view.id}`}
              type="button"
              role="tab"
              tabIndex={selected ? 0 : -1}
              aria-selected={selected}
              aria-controls="panel-ws"
              onClick={() => setActiveId(view.id)}
              onKeyDown={(e) => handleTabKeyDown(e, VIEW_IDS, activeId, setActiveId, "ws", "both")}
              className={`${styles.tabBtn} ${selected ? styles.tabBtnActive : ""}`}
            >
              <span className={styles.tabBtnMeta} dir={isAr ? "ltr" : undefined} lang={isAr ? "en" : undefined}>{view.group}</span>
              <span className={styles.tabBtnTitle} dir={isAr ? "ltr" : undefined} lang={isAr ? "en" : undefined}>{view.label}</span>
            </button>
          );
        })}
      </div>

      <div id="panel-ws" className={styles.stageCard} role="tabpanel" aria-labelledby={`tab-ws-${current.id}`}>
        <Shot
          key={current.id}
          shotKey={current.shotDark}
          lightKey={current.shotLight}
          locale={locale}
          label={`${current.label} (${current.route})`}
        />
        <div className={styles.stageMeta}>
          <div style={{ display: "flex", flexWrap: "wrap", justifyContent: "space-between", alignItems: "center", gap: "8px" }}>
            <h3 className="h3" dir={isAr ? "ltr" : undefined} lang={isAr ? "en" : undefined}>{current.headline}</h3>
            <span className="pill pill-blue mono" data-ltr="true">{current.route}</span>
          </div>
          <p className="body" dir={isAr ? "ltr" : undefined} lang={isAr ? "en" : undefined}>{current.summary}</p>
          <ul className={styles.factList} dir={isAr ? "ltr" : undefined} lang={isAr ? "en" : undefined}>
            {current.facts.map((fact) => (
              <li key={fact}>{fact}</li>
            ))}
          </ul>
          <div className={styles.codeBox}>
            <div className={styles.codeHead}>
              <span>{isAr ? "مرجع أوامر CLI المتحقق منه" : "Verified CLI reference"}</span>
            </div>
            <pre className={styles.codeBody} data-ltr="true">
              <code>{current.cli}</code>
            </pre>
          </div>
        </div>
      </div>
    </div>
  );
}
