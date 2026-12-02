"use client";

import { useState } from "react";
import { handleTabKeyDown } from "@/lib/use-tabs";
import styles from "./Interactive.module.css";

interface HardwareTier {
  id: string;
  label: string;
  labelAr: string;
  runtime: string;
  recommendation: string;
  bound: string;
  boundAr: string;
  status: string;
  statusAr: string;
}

const HARDWARE_TIERS: readonly HardwareTier[] = [
  {
    id: "laptop-8gb",
    label: "8 GB RAM Laptop (CPU)",
    labelAr: "حاسوب محمول بذاكرة 8 GB (معالج مركزي)",
    runtime: "tract_onnx (INT8 / FP16)",
    recommendation: "ElectraMed-33M / ClinicalE5-Small (~33M params, ~70 MB ONNX)",
    bound: "Fits comfortably within the 1 GiB signed Pack cap.",
    boundAr: "يعمل بسلاسة ضمن الحد الهندسي الحالي للحزم الموقّعة (1 GiB).",
    status: "1,473 catalog rows + 4 external checkpoints executed",
    statusAr: "تم تنفيذ 1,473 نموذج فهرس + 4 نماذج متعددة الأنماط فعلياً على المعالج",
  },
  {
    id: "apple-silicon",
    label: "Apple Silicon (M-series unified RAM)",
    labelAr: "معالجات Apple Silicon (ذاكرة موحدة)",
    runtime: "candle_mlx (native MLX / safetensors)",
    recommendation: "BERT / DistilBERT / RoBERTa / DeBERTa-v2 / GLiNER Small & Medium",
    bound: "322 MLX + 26 GLiNER checkpoints verified against Pack limits.",
    boundAr: "322 نقطة تحقق MLX و26 نقطة GLiNER متحقق منها ضمن حدود الحزمة.",
    status: "Quantized MLX exports outside GLiNER refused for weight integrity",
    statusAr: "تُرفض أوزان MLX المكمّاة خارج GLiNER للحفاظ على دقة الوزن",
  },
  {
    id: "workstation-64gb",
    label: "Linux / Windows Workstation",
    labelAr: "محطة عمل Linux أو Windows",
    runtime: "candle_safetensors + tract_onnx + Whisper + GGUF",
    recommendation: "Full multi-family stack: Longformer local-window, T5 Seq2Seq, Whisper & GGUF",
    bound: "262 measured + 83 estimated oversize weights > 1 GiB transparently blocked.",
    boundAr: "حجب شفاف لـ 262 نموذجاً مقاساً و83 مقدراً تتجاوز سقف 1 GiB.",
    status: "Zero cloud upload; cancellation & recovery cleanup guaranteed",
    statusAr: "دون أي رفع سحابي، مع إلغاء آمن وتنظيف الحالات غير المكتملة",
  },
];

const TIER_IDS = HARDWARE_TIERS.map((t) => t.id);

const STAGES = [
  { step: "01", title: "Discovery", titleAr: "الاستكشاف", detail: "Search 2,266 catalog models across 35 languages offline from pinned models.jsonl.", detailAr: "البحث في 2,266 نموذجاً عبر 35 لغة محلياً من فهرس models.jsonl المثبت." },
  { step: "02", title: "Recommendation", titleAr: "توافق العتاد", detail: "Match task, format, and parameter count to your local CPU or Apple Silicon RAM.", detailAr: "مواءمة المهمة والصيغة وحجم المعاملات مع ذاكرة الجهاز ومعالجه." },
  { step: "03", title: "Pinned Acquisition", titleAr: "الجلب المقيّد بالبصمة", detail: "Opt-in fetch targets exact GitHub/HF 40-hex commit revisions, never mutable main.", detailAr: "الجلب الاختياري يطلب معرّف التزام 40-hex دقيقاً بدلاً من الفروع المتحركة." },
  { step: "04", title: "SHA-256 Verification", titleAr: "التحقق من SHA-256", detail: "Stream weights, verify SHA-256 digest & degenerate-tokenizer rules before extraction.", detailAr: "فحص البصمات الرقمية وقواعد سلامة الترميز (tokenizer) قبل الفك." },
  { step: "05", title: "Pack Admission", titleAr: "القبول في الحزمة", detail: "Wrap weights inside a signed offline Pack (< 1 GiB cap) with zero pickle binaries.", detailAr: "اعتماد أوزان ONNX وSafetensors فقط دون ملفات pickle غير الآمنة." },
  { step: "06", title: "Offline Execution & Recovery", titleAr: "التشغيل المحلي والتعافي", detail: "Run offline inside Core or Worker with cooperative cancellation handles & clean rollback.", detailAr: "تشغيل تام دون اتصال مع إمكانية الإلغاء الآمن والتعافي النظيف." },
] as const;

export function ModelLifecycleDemo({ locale = "en" }: { locale?: "en" | "ar" }) {
  const isAr = locale === "ar";
  const [tierId, setTierId] = useState<string>(HARDWARE_TIERS[0].id);
  const tier = HARDWARE_TIERS.find((t) => t.id === tierId) ?? HARDWARE_TIERS[0];

  return (
    <div className="stack" style={{ gap: "20px" }}>
      <div className={styles.pillTabs} role="tablist" aria-label={isAr ? "توصية الأجهزة" : "Hardware profile recommendations"}>
        {HARDWARE_TIERS.map((t) => {
          const active = tier.id === t.id;
          return (
            <button
              key={t.id}
              id={`tab-tier-${t.id}`}
              type="button"
              role="tab"
              tabIndex={active ? 0 : -1}
              aria-selected={active}
              aria-controls="panel-tier"
              onClick={() => setTierId(t.id)}
              onKeyDown={(e) => handleTabKeyDown(e, TIER_IDS, tier.id, setTierId, "tier")}
              className={`${styles.pillTab} ${active ? styles.pillTabActive : ""}`}
            >
              {isAr ? t.labelAr : t.label}
            </button>
          );
        })}
      </div>

      <div className="grid-2" style={{ alignItems: "stretch" }}>
        <div id="panel-tier" className="surface-card" role="tabpanel" aria-labelledby={`tab-tier-${tier.id}`}>
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: "8px", flexWrap: "wrap" }}>
            <span className="pill pill-blue">{isAr ? "توصية العتاد المحلية" : "Interactive hardware fit"}</span>
            <span className="mono mute" style={{ fontSize: "0.78rem" }} data-ltr="true">
              medscale packs recommend --tier laptop
            </span>
          </div>
          <h3 className="h3"><bdi dir="ltr">{tier.recommendation}</bdi></h3>
          <dl className="stack" style={{ gap: "8px", margin: "4px 0 0" }}>
            <div>
              <dt className="eyebrow" style={{ margin: 0 }}>{isAr ? "المحرك المحدد" : "Selected Runtime"}</dt>
              <dd className="body mono" style={{ margin: 0 }} data-ltr="true">{tier.runtime}</dd>
            </div>
            <div>
              <dt className="eyebrow" style={{ margin: 0 }}>{isAr ? "حدود الحزمة الموقّعة" : "Pack Admission Gate"}</dt>
              <dd className="body" style={{ margin: 0 }}>{isAr ? tier.boundAr : tier.bound}</dd>
            </div>
            <div>
              <dt className="eyebrow" style={{ margin: 0 }}>{isAr ? "حالة التحقق" : "Verification Posture"}</dt>
              <dd className="body" style={{ margin: 0 }}>{isAr ? tier.statusAr : tier.status}</dd>
            </div>
          </dl>
        </div>

        <ol className="surface-card" style={{ margin: 0, listStyle: "none", gap: "10px" }}>
          {STAGES.map((s) => (
            <li
              key={s.step}
              style={{
                display: "grid",
                gridTemplateColumns: "34px minmax(0, 1fr)",
                gap: "10px",
                alignItems: "start",
                paddingBlockEnd: "8px",
                borderBlockEnd: s.step === "06" ? 0 : "1px solid var(--line)",
              }}
            >
              <span className="mono accent-blue" style={{ fontWeight: 700, fontSize: "0.84rem" }} data-ltr="true">
                {s.step}
              </span>
              <div>
                <strong style={{ fontSize: "0.92rem", color: "var(--ink)" }}>{isAr ? s.titleAr : s.title}</strong>
                <p className="body" style={{ fontSize: "0.84rem" }}>{isAr ? s.detailAr : s.detail}</p>
              </div>
            </li>
          ))}
        </ol>
      </div>
    </div>
  );
}
