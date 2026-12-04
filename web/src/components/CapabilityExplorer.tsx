"use client";

import { useState } from "react";
import {
  CAPABILITY_DOMAINS,
  CLI_COMMAND_GROUPS,
  CLINICAL_SKILL_GROUPS,
  DESKTOP_ROUTES,
  MCP_TOOLS,
  SERVE_ENDPOINTS,
} from "@/lib/capabilities-data";
import { handleTabKeyDown } from "@/lib/use-tabs";
import styles from "./Interactive.module.css";

const TABS = [
  { id: "domains", labelEn: "Platform Matrix (9 Domains)", labelAr: "مصفوفة المنصة (9 مجالات)" },
  { id: "desktop", labelEn: "Desktop Views (26)", labelAr: "شاشات سطح المكتب (26)" },
  { id: "cli", labelEn: "CLI Surface (52 Commands)", labelAr: "واجهة CLI (52 أمراً)" },
  { id: "mcp", labelEn: "MCP & Local API (16 + 11)", labelAr: "MCP وواجهة HTTP (16 + 11)" },
  { id: "skills", labelEn: "Clinical Skills (74)", labelAr: "المهارات السريرية (74)" },
] as const;

type CapTabId = (typeof TABS)[number]["id"];
const CAP_IDS: readonly CapTabId[] = TABS.map((t) => t.id);

export function CapabilityExplorer({ locale = "en" }: { locale?: "en" | "ar" }) {
  const isAr = locale === "ar";
  const [tab, setTab] = useState<CapTabId>("domains");
  const [filter, setFilter] = useState("");
  const q = filter.trim().toLowerCase();

  return (
    <div className="stack" style={{ gap: "18px" }}>
      <div style={{ display: "flex", flexWrap: "wrap", justifyContent: "space-between", alignItems: "center", gap: "12px" }}>
        <div
          className={styles.pillTabs}
          style={{ marginBlockEnd: 0 }}
          role="tablist"
          aria-label={isAr ? "جرد قدرات MedScale المتحققة" : "MedScale verified capability inventory"}
        >
          {TABS.map((t) => {
            const active = tab === t.id;
            return (
              <button
                key={t.id}
                id={`tab-cap-${t.id}`}
                type="button"
                role="tab"
                tabIndex={active ? 0 : -1}
                aria-selected={active}
                aria-controls="panel-cap"
                onClick={() => {
                  setTab(t.id);
                  setFilter("");
                }}
                onKeyDown={(e) => handleTabKeyDown(e, CAP_IDS, tab, (nextId) => {
                  setTab(nextId);
                  setFilter("");
                }, "cap")}
                className={`${styles.pillTab} ${active ? styles.pillTabActive : ""}`}
              >
                {isAr ? t.labelAr : t.labelEn}
              </button>
            );
          })}
        </div>

        <label style={{ display: "inline-flex", alignItems: "center", gap: "8px" }}>
          <span className="sr-only">{isAr ? "تصفية القدرات" : "Filter capabilities"}</span>
          <input
            type="search"
            value={filter}
            onChange={(e) => setFilter(e.target.value)}
            placeholder={isAr ? "تصفية العرض الحالي..." : "Filter current view..."}
            style={{
              minHeight: "44px",
              padding: "8px 14px",
              borderRadius: "8px",
              border: "1px solid var(--line-strong)",
              backgroundColor: "var(--bg-surface)",
              color: "var(--ink)",
              minWidth: "220px",
            }}
          />
        </label>
      </div>

      <div id="panel-cap" role="tabpanel" aria-labelledby={`tab-cap-${tab}`}>
        {tab === "domains" ? (
          <div className="table-wrap">
            <table className="spec-table">
              <thead>
                <tr>
                  <th>{isAr ? "مجال القدرة" : "Capability Domain"}</th>
                  <th>{isAr ? "الأسطح المتاحة" : "Available Surfaces"}</th>
                  <th>{isAr ? "البنية والأدلة المتحققة" : "Verified Architecture & Proof"}</th>
                  <th>{isAr ? "الحالة" : "Posture"}</th>
                </tr>
              </thead>
              <tbody>
                {CAPABILITY_DOMAINS.filter((d) => !q || JSON.stringify(d).toLowerCase().includes(q)).map((d) => (
                  <tr key={d.domain}>
                    <td dir={isAr ? "ltr" : undefined} lang={isAr ? "en" : undefined}><strong style={{ color: "var(--ink)" }}>{d.domain}</strong></td>
                    <td className="mono" data-ltr="true">{d.surfaces}</td>
                    <td dir={isAr ? "ltr" : undefined} lang={isAr ? "en" : undefined}>{d.proof}</td>
                    <td dir={isAr ? "ltr" : undefined} lang={isAr ? "en" : undefined}><span className="pill pill-blue">{d.status}</span></td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        ) : null}

        {tab === "desktop" ? (
          <div className="table-wrap">
            <table className="spec-table">
              <thead>
                <tr>
                  <th>{isAr ? "المجموعة" : "Group"}</th>
                  <th>{isAr ? "الشاشة" : "View"}</th>
                  <th>{isAr ? "معرّف المسار" : "Route ID"}</th>
                  <th>{isAr ? "الغرض المتحقق" : "Verified Purpose"}</th>
                </tr>
              </thead>
              <tbody>
                {DESKTOP_ROUTES.filter((r) => !q || `${r.group} ${r.name} ${r.route} ${r.summary}`.toLowerCase().includes(q)).map((r) => (
                  <tr key={r.name}>
                    <td dir={isAr ? "ltr" : undefined} lang={isAr ? "en" : undefined}><span className="pill">{r.group}</span></td>
                    <td dir={isAr ? "ltr" : undefined} lang={isAr ? "en" : undefined}><strong style={{ color: "var(--ink)" }}>{r.name}</strong></td>
                    <td className="mono accent-blue" data-ltr="true">{r.route}</td>
                    <td dir={isAr ? "ltr" : undefined} lang={isAr ? "en" : undefined}>{r.summary}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        ) : null}

        {tab === "cli" ? (
          <div className="grid-2">
            {CLI_COMMAND_GROUPS.map((grp) => {
              const cmds = grp.commands.filter((c) => !q || `${c.cmd} ${c.summary}`.toLowerCase().includes(q));
              if (cmds.length === 0) return null;
              return (
                <div key={grp.category} className="surface-card">
                  <span className="eyebrow" style={{ marginBlockEnd: 0 }} dir={isAr ? "ltr" : undefined} lang={isAr ? "en" : undefined}>{grp.category}</span>
                  <div className="stack" style={{ gap: "10px" }}>
                    {cmds.map((c) => (
                      <div key={c.cmd} style={{ paddingBlockEnd: "8px", borderBlockEnd: "1px solid var(--line)" }}>
                        <code className="mono accent-blue" style={{ fontSize: "0.84rem", fontWeight: 600 }} data-ltr="true">
                          {c.cmd}
                        </code>
                        <p className="body" style={{ fontSize: "0.84rem" }} dir={isAr ? "ltr" : undefined} lang={isAr ? "en" : undefined}>{c.summary}</p>
                      </div>
                    ))}
                  </div>
                </div>
              );
            })}
          </div>
        ) : null}

        {tab === "mcp" ? (
          <div className="grid-2">
            <div className="table-wrap">
              <table className="spec-table">
                <thead>
                  <tr>
                    <th>{isAr ? "أداة MCP (16)" : "MCP Tool (16)"}</th>
                    <th>{isAr ? "بوابة الموافقة" : "Consent Gate"}</th>
                    <th>{isAr ? "السلوك" : "Behavior"}</th>
                  </tr>
                </thead>
                <tbody>
                  {MCP_TOOLS.filter((m) => !q || `${m.name} ${m.domain} ${m.summary}`.toLowerCase().includes(q)).map((m) => (
                    <tr key={m.name}>
                      <td className="mono" style={{ fontSize: "0.8rem" }} data-ltr="true">{m.name}</td>
                      <td>
                        <span className={m.mode === "consent_receipt" ? "pill pill-orange" : "pill pill-blue"}>
                          {m.mode === "consent_receipt" ? <bdi dir="ltr">ConsentReceipt</bdi> : (isAr ? "قراءة فقط" : "No ConsentReceipt")}
                        </span>
                      </td>
                      <td dir={isAr ? "ltr" : undefined} lang={isAr ? "en" : undefined}>{m.summary}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>

            <div className="table-wrap">
              <table className="spec-table">
                <thead>
                  <tr>
                    <th>{isAr ? "الطريقة والمسار (127.0.0.1)" : "Method & Route (127.0.0.1)"}</th>
                    <th>{isAr ? "الوصف" : "Description"}</th>
                  </tr>
                </thead>
                <tbody>
                  {SERVE_ENDPOINTS.filter((e) => !q || `${e.path} ${e.description}`.toLowerCase().includes(q)).map((e) => (
                    <tr key={e.path}>
                      <td className="mono" style={{ fontSize: "0.79rem" }} data-ltr="true">
                        <span className="accent-blue">{e.method}</span> {e.path}
                      </td>
                      <td dir={isAr ? "ltr" : undefined} lang={isAr ? "en" : undefined}>{e.description}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>
        ) : null}

        {tab === "skills" ? (
          <div className="table-wrap">
            <table className="spec-table">
              <thead>
                <tr>
                  <th>{isAr ? "التصنيف" : "Category"}</th>
                  <th>{isAr ? "عدد المهارات" : "Skill Count"}</th>
                  <th>{isAr ? "مسارات SKILL.md المتحققة" : "Verified SKILL.md Workflows"}</th>
                </tr>
              </thead>
              <tbody>
                {CLINICAL_SKILL_GROUPS.filter((g) => !q || `${g.pack} ${g.highlights}`.toLowerCase().includes(q)).map((g) => (
                  <tr key={g.pack}>
                    <td dir={isAr ? "ltr" : undefined} lang={isAr ? "en" : undefined}><strong style={{ color: "var(--ink)" }}>{g.pack}</strong></td>
                    <td className="mono accent-blue" data-ltr="true">{g.count}</td>
                    <td className="mono" style={{ fontSize: "0.8rem" }} data-ltr="true">{g.highlights}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        ) : null}
      </div>
    </div>
  );
}
