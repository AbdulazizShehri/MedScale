"use client";

import { useState } from "react";
import { handleTabKeyDown } from "@/lib/use-tabs";
import styles from "./Interactive.module.css";

interface AgentStep {
  id: string;
  num: string;
  label: string;
  labelAr: string;
  state: string;
  caution?: boolean;
  summary: string;
  summaryAr: string;
  payload: string;
}

const STEPS: readonly AgentStep[] = [
  {
    id: "plan",
    num: "01",
    label: "Task Plan & Injection Scan",
    labelAr: "خطة المهام وفحص الحقن",
    state: "PENDING",
    summary: "MedAgent compiles a declarative DAG proposal over selected local vault records and screens inputs via medscale.agent.scan_injection.",
    summaryAr: "يُنشئ MedAgent خطة عمل موجّهة على سجلات الخزنة المحلية ويفحص المدخلات ضد محاولات حقن التعليمات.",
    payload: `{
  "action": "agent.validate_graph",
  "injection_hits": 0,
  "acyclic_dag": true,
  "bound_sources": ["synthetic-subject-ada", "doc-04"]
}`,
  },
  {
    id: "evidence",
    num: "02",
    label: "Evidence Binding",
    labelAr: "ربط الأدلة بالمصادر",
    state: "EVIDENCE_BOUND",
    summary: "Every step attaches source document SHA-256 digests and exact spans. Claims lacking local evidence fail closed.",
    summaryAr: "يرفق كل إجراء بصمة SHA-256 للمصدر الأصلي وإزاحات النص؛ أي ادعاء بلا سند محلي يُرفض فوراً.",
    payload: `{
  "evidence_links": 4,
  "unverified_claims": 0,
  "retracted_sources_blocked": 1
}`,
  },
  {
    id: "consent",
    num: "03",
    label: "HMAC ConsentReceipt",
    labelAr: "موافقة رقمية ConsentReceipt",
    state: "AWAITING_CONSENT",
    caution: true,
    summary: "Any state-changing tool or external MCP write pauses until the user approves in UI or issues a one-time HMAC ConsentReceipt.",
    summaryAr: "يتوقف أي تعديل على الحالة أو تصدير حتى يوقّع المشغّل البشري إيصال موافقة HMAC أحادي الاستخدام.",
    payload: `{
  "tool": "medscale.interop.transform",
  "requires_consent_receipt": true,
  "receipt_hmac": "sha256:8cecfa353ad263b8...bf6e4c8"
}`,
  },
  {
    id: "unknown",
    num: "04",
    label: "Execution & UNKNOWN Stop",
    labelAr: "التنفيذ والتوقف عند UNKNOWN",
    state: "UNKNOWN -> STOPPED",
    caution: true,
    summary: "If a side effect or IPC timeout leaves outcome uncertain, MedAgent halts cleanly in UNKNOWN instead of retrying blindly.",
    summaryAr: "إذا أصبحت نتيجة أي أثر خارجي غير يقينية، يتوقف MedAgent فوراً بحالة UNKNOWN دون إعادة محاولة عمياء.",
    payload: `{
  "effect_state": "UNKNOWN",
  "auto_retry_permitted": false,
  "operator_action": "Review durable audit trail before resuming"
}`,
  },
];

const STEP_IDS = STEPS.map((s) => s.id);

export function MedAgentGovernanceFlow({ locale = "en" }: { locale?: "en" | "ar" }) {
  const isAr = locale === "ar";
  const [stepId, setStepId] = useState<string>(STEPS[0].id);
  const current = STEPS.find((s) => s.id === stepId) ?? STEPS[0];

  return (
    <div className="stack" style={{ gap: "18px" }}>
      {/* Distinct 4-column connected horizontal step rail (breaks tab pill uniformity across Sections D-I) */}
      <div className="grid-4" style={{ gap: "12px" }} role="tablist" aria-label={isAr ? "خطوات حوكمة MedAgent" : "MedAgent governance steps"}>
        {STEPS.map((s) => {
          const active = current.id === s.id;
          return (
            <button
              key={s.id}
              id={`tab-ma-${s.id}`}
              type="button"
              role="tab"
              tabIndex={active ? 0 : -1}
              aria-selected={active}
              aria-controls="panel-ma"
              onClick={() => setStepId(s.id)}
              onKeyDown={(e) => handleTabKeyDown(e, STEP_IDS, current.id, setStepId, "ma")}
              className="surface-card"
              style={{
                padding: "16px",
                gap: "8px",
                textAlign: "start",
                cursor: "pointer",
                backgroundColor: active ? "var(--bg-surface)" : "var(--bg-elevated)",
                borderColor: active ? "var(--blue)" : "var(--line)",
                borderTop: active ? "2px solid var(--blue)" : "1px solid var(--line)",
                minHeight: "92px",
              }}
            >
              <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: "6px", width: "100%" }}>
                <span className="mono mute" style={{ fontSize: "0.74rem", fontWeight: 700 }} data-ltr="true">
                  STEP {s.num}
                </span>
                <span className={s.caution ? "pill pill-orange mono" : "pill mono"} style={{ fontSize: "0.7rem", padding: "2px 7px" }} data-ltr="true">
                  {s.state}
                </span>
              </div>
              <span style={{ fontSize: "0.94rem", fontWeight: 600, color: "var(--ink)" }}>
                {isAr ? s.labelAr : s.label}
              </span>
            </button>
          );
        })}
      </div>

      <div id="panel-ma" className="grid-2" role="tabpanel" aria-labelledby={`tab-ma-${current.id}`}>
        <div className="surface-card">
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: "8px", flexWrap: "wrap" }}>
            <span className={current.caution ? "pill pill-orange mono" : "pill pill-blue mono"} data-ltr="true">{current.state}</span>
            <span className="mute" style={{ fontSize: "0.78rem" }}>{isAr ? "مثال مسار تفاعلي" : "Interactive trace example"}</span>
          </div>
          <h3 className="h3">{current.num}. {isAr ? current.labelAr : current.label}</h3>
          <p className="body">{isAr ? current.summaryAr : current.summary}</p>
        </div>

        <div className={styles.codeBox}>
          <div className={styles.codeHead}>
            <span>{isAr ? "عقد التنفيذ في نواة Rust" : "Governed Core execution contract"}</span>
          </div>
          <pre className={styles.codeBody} data-ltr="true">
            <code>{current.payload}</code>
          </pre>
        </div>
      </div>
    </div>
  );
}
