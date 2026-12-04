"use client";

import { useState } from "react";
import { handleTabKeyDown } from "@/lib/use-tabs";
import styles from "./Interactive.module.css";

interface PolicyScenario {
  id: string;
  label: string;
  labelAr: string;
  policyKey: string;
  dateShift: string;
  dateShiftAr: string;
  inputSample: string;
  outputSample: string;
  kMin: number;
  prosecutorRisk: string;
  marketerRisk: string;
  notes: string;
  notesAr: string;
}

const SCENARIOS: readonly PolicyScenario[] = [
  {
    id: "hipaa",
    label: "HIPAA Safe Harbor (18 identifiers)",
    labelAr: "HIPAA Safe Harbor (18 معرّفاً)",
    policyKey: "hipaa_safe_harbor",
    dateShift: "+14 days (cohort preserved)",
    dateShiftAr: "+14 يوماً (حفظ التسلسل الزمني)",
    inputSample: "Synthetic patient Jane Example (MRN 12345), seen 2024-03-02, started on metformin 500mg BID.",
    outputSample: "Synthetic patient [PERSON] (MRN [ID]), seen [DATE+14d], started on metformin 500mg BID.",
    kMin: 3,
    prosecutorRisk: "0.333",
    marketerRisk: "0.222",
    notes: "Clinical drug/condition tokens (metformin 500mg BID) preserved via clinical-protect guard; zero network transmission.",
    notesAr: "تُحفظ الجرعات والأدوية الطبية (metformin 500mg BID) عبر درع الحماية السريرية دون أي اتصال خارجي.",
  },
  {
    id: "saudi_pdpl",
    label: "Saudi PDPL + RTL Bidi Isolation",
    labelAr: "نظام PDPL السعودي + عزل RTL",
    policyKey: "saudi_pdpl",
    dateShift: "+14 days",
    dateShiftAr: "+14 يوماً (هجري / ميلادي)",
    inputSample: "المريض أحمد حضر بتاريخ 28-11-2026. Diabetes mellitus. SSN 123-45-6789.",
    outputSample: "المريض [PERSON] حضر بتاريخ 12-12-2026. Diabetes mellitus. SSN [ID].",
    kMin: 2,
    prosecutorRisk: "0.500",
    marketerRisk: "0.333",
    notes: "Applies Unicode FSI/PDI direction isolation around mixed Arabic/English spans so timestamps & masks never scramble.",
    notesAr: "يُطبّق عزل الاتجاه Unicode FSI/PDI حول النصوص العربية والإنجليزية المختلطة لمنع انقلاب التواريخ أو الوسوم.",
  },
  {
    id: "gdpr",
    label: "GDPR Pseudonymization",
    labelAr: "التكنية وفق GDPR الأوروبي",
    policyKey: "gdpr_pseudonymized",
    dateShift: "+21 days",
    dateShiftAr: "+21 يوماً",
    inputSample: "Synthetic donor Lukas Weber (ID DE-88912) evaluated 2026-02-10; HbA1c 6.4%.",
    outputSample: "Synthetic donor [SURROGATE_A4F] (ID [PSEUDONYM_91C]) evaluated [DATE+21d]; HbA1c 6.4%.",
    kMin: 4,
    prosecutorRisk: "0.250",
    marketerRisk: "0.185",
    notes: "Emits SHA-256 policy & audit receipt digests while keeping surrogate keys separated inside the encrypted SQLCipher vault.",
    notesAr: "يُولّد بصمات SHA-256 للسياسة وإيصال التدقيق مع فصل مفاتيح البدائل داخل خزنة SQLCipher المشفرة.",
  },
];

const SCENARIO_IDS = SCENARIOS.map((s) => s.id);

export function PrivacyArchitectureDemo({ locale = "en" }: { locale?: "en" | "ar" }) {
  const isAr = locale === "ar";
  const defaultId = isAr ? "saudi_pdpl" : "hipaa";
  const [selectedId, setSelectedId] = useState<string>(defaultId);
  const current = SCENARIOS.find((s) => s.id === selectedId) ?? SCENARIOS[0];

  return (
    <div className="surface-card" style={{ gap: "18px" }}>
      <div style={{ display: "flex", flexWrap: "wrap", justifyContent: "space-between", alignItems: "center", gap: "10px" }}>
        <div className={styles.pillTabs} style={{ marginBlockEnd: 0 }} role="tablist" aria-label={isAr ? "سياسات إخفاء الهوية" : "Privacy policy presets"}>
          {SCENARIOS.map((s) => {
            const active = current.id === s.id;
            return (
              <button
                key={s.id}
                id={`tab-priv-${s.id}`}
                type="button"
                role="tab"
                tabIndex={active ? 0 : -1}
                aria-selected={active}
                aria-controls="panel-priv"
                onClick={() => setSelectedId(s.id)}
                onKeyDown={(e) => handleTabKeyDown(e, SCENARIO_IDS, current.id, setSelectedId, "priv")}
                className={`${styles.pillTab} ${active ? styles.pillTabActive : ""}`}
              >
                {isAr ? s.labelAr : s.label}
              </button>
            );
          })}
        </div>
        <span className="pill pill-orange">
          {isAr ? "مثال تفاعلي · بيانات اصطناعية" : "Interactive example · synthetic input"}
        </span>
      </div>

      <div id="panel-priv" className="grid-2" style={{ gap: "16px" }} role="tabpanel" aria-labelledby={`tab-priv-${current.id}`}>
        <div className={styles.codeBox}>
          <div className={styles.codeHead}>
            <span>{isAr ? "النص الاصطناعي المدخل" : "Synthetic input text"}</span>
            <span className="mono" data-ltr="true">{current.policyKey}</span>
          </div>
          <pre className={styles.codeBody} style={{ whiteSpace: "pre-wrap" }} dir={current.id === "saudi_pdpl" ? "rtl" : "ltr"}>
            {current.inputSample}
          </pre>
        </div>

        <div className={styles.codeBox}>
          <div className={styles.codeHead}>
            <span>{isAr ? "المخرجات بعد التنقيح + بصمة SHA-256" : "De-identified output + residual sweep"}</span>
            <span className={isAr ? "accent-blue" : "mono accent-blue"}>{isAr ? current.dateShiftAr : current.dateShift}</span>
          </div>
          <pre className={styles.codeBody} style={{ whiteSpace: "pre-wrap" }} dir={current.id === "saudi_pdpl" ? "rtl" : "ltr"}>
            {current.outputSample}
          </pre>
        </div>
      </div>

      <div className="proof-row" style={{ borderRadius: "8px", gridTemplateColumns: "repeat(3, minmax(0, 1fr))" }}>
        <div className="proof-item" style={{ padding: "14px 16px" }}>
          <strong><bdi dir="ltr">k = {current.kMin}</bdi></strong>
          <span>{isAr ? "الحد الأدنى للمجموعة (K-min)" : "Cohort K-anonymity"}</span>
          <small>{isAr ? "تحليل شبه المعرفات" : "Quasi-identifier minimum"}</small>
        </div>
        <div className="proof-item" style={{ padding: "14px 16px" }}>
          <strong><bdi dir="ltr">{current.prosecutorRisk}</bdi></strong>
          <span>{isAr ? "مخاطر الادعاء (Prosecutor)" : "Prosecutor risk"}</span>
          <small>{isAr ? "احتمال أسوأ حالة للربط" : "Worst-case re-linkage"}</small>
        </div>
        <div className="proof-item" style={{ padding: "14px 16px" }}>
          <strong><bdi dir="ltr">{current.marketerRisk}</bdi></strong>
          <span>{isAr ? "مخاطر المسوّق (Marketer)" : "Marketer risk"}</span>
          <small>{isAr ? "متوسط مخاطر إعادة التحديد" : "Average re-identification risk"}</small>
        </div>
      </div>
      <p className="body" style={{ fontSize: "0.84rem", color: "var(--ink-3)" }}>
        {isAr ? current.notesAr : current.notes}
      </p>
    </div>
  );
}
