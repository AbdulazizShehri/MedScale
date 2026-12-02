"use client";

import { useState } from "react";
import { handleTabKeyDown } from "@/lib/use-tabs";
import styles from "./Interactive.module.css";

interface EvidenceCase {
  id: string;
  claim: string;
  claimAr: string;
  status: "present" | "conflict" | "retracted";
  statusLabel: string;
  statusLabelAr: string;
  excerpt: string;
  sourceDoc: string;
  digest: string;
  explanation: string;
  explanationAr: string;
}

const CASES: readonly EvidenceCase[] = [
  {
    id: "case-1",
    claim: "Synthetic patient started metformin 500mg BID (active Condition E11.9)",
    claimAr: "المريض الافتراضي بدأ عقار metformin 500mg BID (حالة نشطة E11.9)",
    status: "present",
    statusLabel: "Present · Source Cited",
    statusLabelAr: "مؤكّد · موثّق بالمصدر",
    excerpt: "...discharge summary 2024-03-02 [offset 142..204]: initiated metformin 500mg BID with follow-up labs...",
    sourceDoc: "synthetic-discharge-01.json · FHIR MedicationRequest",
    digest: "sha256:9f41e8c3...7b10d2",
    explanation: "Verbatim offset match backed by hash-pinned local FHIR bundle. Eligible for deterministic summary.",
    explanationAr: "تطابق نصي دقيق بإزاحة الحروف مربوط بحزمة FHIR محلية موقّعة بالبصمة الرقمية.",
  },
  {
    id: "case-2",
    claim: "Concurrent atorvastatin dose discrepancy across two intake notes",
    claimAr: "تعارض في جرعة عقار atorvastatin بين تقريرَي إدخال محليين",
    status: "conflict",
    statusLabel: "Conflict · Human Review",
    statusLabelAr: "تعارض · يتطلب مراجعة بشرية",
    excerpt: "...Note A [offset 88..112]: atorvastatin 40mg QD vs Note B [offset 310..338]: atorvastatin 20mg QD...",
    sourceDoc: "doc-conflict · corpus synthetic-lexical@1.0.0",
    digest: "sha256:3c8a109e...41b5a0",
    explanation: "MedScale refuses auto-merging conflicting facts — surfaced explicitly in Workspace Insights until reconciled by a human.",
    explanationAr: "يرفض MedScale دمج الحقائق المتعارضة تلقائياً، بل يبرزها في لوحة Insights حتى يحسمها المراجع البشري.",
  },
  {
    id: "case-3",
    claim: "Retracted external study reference in synthetic statin myopathy note",
    claimAr: "مرجع دراسة علمية مسحوبة ضمن ملاحظة اصطناعية حول الاعتلال العضلي",
    status: "retracted",
    statusLabel: "Retracted · Demoted",
    statusLabelAr: "مصدر مسحوب · خُفِّض ترتيبه",
    excerpt: "...[RETRACTED CORPUS NOTICE]: retracted upstream synthetic-lexical@1.0.0 record...",
    sourceDoc: "synthetic-retracted-note.md",
    digest: "sha256:01e0840f...3c9e",
    explanation: "Retracted sources remain inspectable with explicit retraction warning metadata and are blocked from automatic claim promotion.",
    explanationAr: "تبقى المصادر المسحوبة متاحة للفحص مع تحذير واضح ويُمنع ترقية أي ادعاء يعتمد عليها تلقائياً.",
  },
];

const CASE_IDS = CASES.map((c) => c.id);

export function EvidenceExample({ locale = "en" }: { locale?: "en" | "ar" }) {
  const isAr = locale === "ar";
  const [selectedId, setSelectedId] = useState<string>(CASES[0].id);
  const current = CASES.find((c) => c.id === selectedId) ?? CASES[0];

  return (
    <div className="surface-card" style={{ gap: "18px" }}>
      <div style={{ display: "flex", flexWrap: "wrap", justifyContent: "space-between", alignItems: "center", gap: "10px" }}>
        <div>
          <span className="eyebrow" style={{ marginBlockEnd: "4px" }}>
            {isAr ? "تتبّع الأدلة والنزاعات" : "Evidence provenance & conflict discipline"}
          </span>
          <h3 className="h3">{isAr ? "الأدلة أولاً. التنفيذ ثانياً." : "Interactive claim-to-source inspector"}</h3>
        </div>
        <span className="pill pill-orange">{isAr ? "مثال تفاعلي" : "Interactive example"}</span>
      </div>

      <div className={styles.pillTabs} style={{ marginBlockEnd: 0 }} role="tablist" aria-label={isAr ? "حالات التحقق من الأدلة" : "Evidence verification cases"}>
        {CASES.map((c) => {
          const active = current.id === c.id;
          return (
            <button
              key={c.id}
              id={`tab-ev-${c.id}`}
              type="button"
              role="tab"
              tabIndex={active ? 0 : -1}
              aria-selected={active}
              aria-controls="panel-ev"
              onClick={() => setSelectedId(c.id)}
              onKeyDown={(e) => handleTabKeyDown(e, CASE_IDS, current.id, setSelectedId, "ev")}
              className={`${styles.pillTab} ${active ? styles.pillTabActive : ""}`}
            >
              {isAr ? c.statusLabelAr : c.statusLabel}
            </button>
          );
        })}
      </div>

      <div id="panel-ev" className="grid-2" style={{ gap: "18px" }} role="tabpanel" aria-labelledby={`tab-ev-${current.id}`}>
        <div className="surface-card" style={{ backgroundColor: "var(--bg-surface)", padding: "18px" }}>
          <span className="eyebrow" style={{ marginBlockEnd: "4px" }}>{isAr ? "الادعاء قيد الفحص" : "Claim under inspection"}</span>
          <strong style={{ color: "var(--ink)", fontSize: "0.98rem" }}>{isAr ? current.claimAr : current.claim}</strong>
          <p className="body" style={{ fontSize: "0.88rem" }}>{isAr ? current.explanationAr : current.explanation}</p>
        </div>

        <div className={styles.codeBox}>
          <div className={styles.codeHead}>
            <span className="mono" data-ltr="true">{current.sourceDoc}</span>
            <span className="mono accent-blue" data-ltr="true">{current.digest}</span>
          </div>
          <pre className={styles.codeBody} style={{ whiteSpace: "pre-wrap" }} data-ltr="true">
            {current.excerpt}
          </pre>
        </div>
      </div>
    </div>
  );
}
