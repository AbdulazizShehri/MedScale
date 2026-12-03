"use client";

import { useState } from "react";
import { handleTabKeyDown } from "@/lib/use-tabs";
import styles from "./Interactive.module.css";

interface ModalitySpec {
  id: string;
  label: string;
  labelAr: string;
  formats: string;
  capabilities: string;
  capabilitiesAr: string;
  boundary: string;
  boundaryAr: string;
  command: string;
}

const MODALITIES: readonly ModalitySpec[] = [
  {
    id: "docs",
    label: "PDF & Office Documents",
    labelAr: "مستندات PDF وملفات Office",
    formats: "PDF, DOCX, XLSX, HTML, Markdown, RTF, EML, CSV",
    capabilities: "Bounded streaming extraction, structural table parsing, privacy redaction & residual metadata scrub.",
    capabilitiesAr: "استخلاص متدفق مقيّد الحجم، تحليل الجداول البنيوية، تنقيح الخصوصية وفحص البيانات الوصفية المتبقية.",
    boundary: "Scanned image-only PDFs require OCR / optical path rather than text extraction alone.",
    boundaryAr: "ملفات PDF الممسوحة ضوئياً كصور تتطلب مسار OCR بدلاً من استخلاص النص وحده.",
    command: "medscale multimodal process --format pdf --file ./synthetic-discharge.pdf --json",
  },
  {
    id: "imaging",
    label: "Medical Imaging & DICOM",
    labelAr: "التصوير الطبي وصيغة DICOM",
    formats: "DICOM Part 10 / PS3.15, PNG, JPEG, Structured Reports (SR)",
    capabilities: "Header tag extraction, UID HMAC pseudonymization, PS3.15 attribute removal & burned-in region blackouts.",
    capabilitiesAr: "استخلاص وسوم الترويسة، تعمية معرّفات UID بخوارزمية HMAC، تطبيق قواعد PS3.15 وتعتيم المناطق النصية المحروقة.",
    boundary: "Scrubs headers and defined pixels locally; not cleared as a diagnostic PACS viewer.",
    boundaryAr: "ينقّح الترويسات والمناطق المحددة محلياً ولا يُعتمد كعارض PACS للتشخيص السريري.",
    command: "medscale dicom deidentify --file ./synthetic-study.dcm --date-shift-days 14 --json",
  },
  {
    id: "audio",
    label: "Audio & Speech Recognition",
    labelAr: "الصوتيات والتعرّف المحلي على الكلام",
    formats: "WAV, MP3 (Local Whisper ASR: tiny.en / small)",
    capabilities: "Local speech segmentation, timestamped AudioSegmentTimeline, ConsentReceipt per capture & disk preflight.",
    capabilitiesAr: "تقطيع الصوت محلياً، جدول زمني موثق، إيصال موافقة ConsentReceipt وفحص مساحة القرص المسبق.",
    boundary: "Evaluated on LibriSpeech clean speech & FLEURS ar_eg; real clinical audio not authorized for Beta.",
    boundaryAr: "تم التقييم على تسجيلات قراءة غير مرتبطة بمرضى (LibriSpeech وFLEURS ar_eg) ولا يشمل الصوتيات السريرية الفعلية.",
    command: "medscale audio import --vault-id study-01 --vault-root ./vault --project-id demo --label sample --file ./nonpatient.wav --json",
  },
  {
    id: "ecg",
    label: "Physiological Signals & ECG",
    labelAr: "الإشارات الحيوية وتخطيط القلب ECG",
    formats: "EDF+, HL7-aECG XML, WFDB headers",
    capabilities: "Bounded header/annotation extraction and metadata privacy scrubbing for device/signal metadata.",
    capabilitiesAr: "استخلاص مقيّد لترويسات الإشارات والشروح الزمنية وتنقيح معرفات الأجهزة المرتبطة.",
    boundary: "Parses waveform metadata and annotations; does not perform diagnostic rhythm classification.",
    boundaryAr: "يحلل الترويسات والشروح ولا يؤدي تصنيفاً تشخيصياً لاضطرابات النظم القلبي.",
    command: "medscale multimodal process --format edf --file ./synthetic-ecg.edf --json",
  },
  {
    id: "interop",
    label: "Healthcare Interchange",
    labelAr: "صيغ التبادل الصحي FHIR وHL7v2",
    formats: "FHIR R4/R5 JSON, HL7 v2.x, C-CDA XML, OMOP CDM, X12",
    capabilities: "Synthetic resource validation, $de-identify transforms, and loss-aware FHIR export with omitted-field notices.",
    capabilitiesAr: "التحقق من موارد FHIR الاصطناعية وتحويلات إخفاء الهوية والتصدير مع كشف الحقول المحذوفة بوضوح.",
    boundary: "Narrow scoped matrix per resource family — never falsely advertised as full EHR conformance.",
    boundaryAr: "مصفوفة دعم محددة وموثقة لكل نوع مورد دون الادعاء بتوافق شامل مع كل أنظمة السجلات.",
    command: "medscale interop run --operation fhir_deidentify --file ./synthetic-bundle.json --json",
  },
];

const MODALITY_IDS = MODALITIES.map((m) => m.id);

export function DocumentPipelineDemo({ locale = "en" }: { locale?: "en" | "ar" }) {
  const isAr = locale === "ar";
  const [activeId, setActiveId] = useState<string>(MODALITIES[0].id);
  const current = MODALITIES.find((m) => m.id === activeId) ?? MODALITIES[0];

  return (
    <div className="stack" style={{ gap: "18px" }}>
      <div className={styles.pillTabs} role="tablist" aria-label={isAr ? "أنواع المستندات المدعومة" : "Supported document modalities"}>
        {MODALITIES.map((m) => {
          const active = current.id === m.id;
          return (
            <button
              key={m.id}
              id={`tab-doc-${m.id}`}
              type="button"
              role="tab"
              tabIndex={active ? 0 : -1}
              aria-selected={active}
              aria-controls="panel-doc"
              onClick={() => setActiveId(m.id)}
              onKeyDown={(e) => handleTabKeyDown(e, MODALITY_IDS, current.id, setActiveId, "doc")}
              className={`${styles.pillTab} ${active ? styles.pillTabActive : ""}`}
            >
              {isAr ? m.labelAr : m.label}
            </button>
          );
        })}
      </div>

      <div id="panel-doc" className="surface-card" role="tabpanel" aria-labelledby={`tab-doc-${current.id}`}>
        <div style={{ display: "flex", flexWrap: "wrap", justifyContent: "space-between", gap: "8px", alignItems: "center" }}>
          <h3 className="h3">{isAr ? current.labelAr : current.label}</h3>
          <span className="pill pill-blue mono" data-ltr="true">{current.formats}</span>
        </div>
        <div className="grid-2" style={{ gap: "18px" }}>
          <div>
            <span className="eyebrow" style={{ marginBlockEnd: "6px" }}>{isAr ? "ما يفعله النظام" : "Verified operation"}</span>
            <p className="body">{isAr ? current.capabilitiesAr : current.capabilities}</p>
          </div>
          <div>
            <span className="eyebrow eyebrow-caution" style={{ marginBlockEnd: "6px" }}>{isAr ? "حدود النطاق الصريحة" : "Explicit format boundary"}</span>
            <p className="body">{isAr ? current.boundaryAr : current.boundary}</p>
          </div>
        </div>
        <div className={styles.codeBox}>
          <div className={styles.codeHead}>
            <span>{isAr ? "أمر المعالجة المحلي" : "Local pipeline invocation"}</span>
          </div>
          <pre className={styles.codeBody} data-ltr="true">
            <code>{current.command}</code>
          </pre>
        </div>
      </div>
    </div>
  );
}
