---
name: building-with-medscale
description: "Orient and bootstrap any project that uses MedScale, the on-device clinical and biomedical NLP library, for named-entity recognition, PHI de-identification, FHIR export, and evaluation. Use when the user mentions MedScale, wants to install it, asks which MedScale capability or model fits a task, or is starting to build a clinical/medical text pipeline and needs the right entry point."
license: Apache-2.0
metadata:
  project: MedScale
  category: medscale-core
  pairs: adjacent
  version: "1.0"
---

# Building with MedScale

MedScale is an Apache-2.0, **local-first** Python library for clinical and
biomedical NLP. Models download once from the Hugging Face Hub and then run
**fully on-device** — no network calls, no telemetry, no raw PHI in logs,
caches, or temp files. This skill is the map: it tells you what MedScale can do
and which focused skill (or API) to reach for next.

## When to use this skill

Use it to scope a task and pick an entry point. For the actual work, hand off to
the focused MedScale skills (each is grounded in the real API):

| Task | Skill / API |
| --- | --- |
| Find and load a model | `loading-medscale-models`, `choosing-medscale-models` |
| Run clinical/biomedical NER | `extracting-clinical-entities` (`medscale.analyze_text`) |
| Zero-shot NER (no fine-tune) | `running-zeroshot-ner` (`medscale zero`) |
| Remove / mask PHI | `deidentifying-clinical-text` (`medscale.deidentify`) |
| Detect PHI spans only | `extracting-pii-entities` (`medscale.extract_pii`) |
| Restore masked PHI | `reidentifying-text` (`medscale.reidentify`) |
| Pick a privacy policy | `configuring-privacy-policies` (7 bundled profiles) |
| Non-English PHI | `deidentifying-multilingual-text` |
| Signed, no-PHI audit | `auditing-deidentification-runs` (`audit=True`) |
| Negation / temporality | `resolving-clinical-context` (`medscale.clinical`) |
| Evaluate with leakage gates | `evaluating-with-leakage-gates` (`medscale.eval`) |
| FHIR R4 export | `exporting-to-fhir` (`medscale.interop`) |
| Serve REST / MCP | `serving-medscale-rest-api`, `deploying-medscale-mcp` |
| Run on Apple Silicon / edge | `running-medscale-ondevice` (MLX / CoreML / ONNX) |

## Install

From the MedScale repository root, use Python 3.11+ in a virtual environment. Install the core package and select extras only as needed.

```bash
python -m pip install ./integrations/clinical-evidence-python                 # core stdlib de-identification & FHIR (no transformers backend)
python -m pip install "./integrations/clinical-evidence-python[torch]"        # required for analyze_text, extract_pii & local PyTorch/Transformers NER models
python -m pip install "./integrations/clinical-evidence-python[onnx]"         # ONNX Runtime + tokenizers on CPU/GPU
python -m pip install "./integrations/clinical-evidence-python[service]"      # FastAPI REST service (add ,torch for local Transformers NER)
python -m pip install "./integrations/clinical-evidence-python[mlx]"          # Apple Silicon acceleration
python -m pip install "./integrations/clinical-evidence-python[multimodal]"   # DICOM, OOXML, Pillow & segmentation
```

Optional extras in `pyproject.toml`: `onnx`, `torch`, `mlx`, `coreml`, `service`,
`multimodal`, `interop` (DuckDB), `eval` (pandas/polars), `training`, `faker`, `test`.

## The three core calls

```python
import medscale_clinical as medscale

# 1) Named-entity recognition (token classification)
result = medscale.analyze_text(
    "Patient prescribed 500 mg metformin for type 2 diabetes.",
    model_name="disease_detection_superclinical",  # registry key, HF id, or local path
    output_format="dict",                           # dict | json | html | csv
)

# 2) De-identify PHI (mask | remove | replace | hash | shift_dates)
deid = medscale.deidentify(
    "John Doe (MRN 12345) seen on 2024-03-02.",
    method="replace",
    policy="hipaa_safe_harbor",   # bundled policy profile
)
print(deid.deidentified_text)     # PHI removed; deid.pii_entities lists the spans

# 3) Detect PHI spans without changing the text
pii = medscale.extract_pii("Call Dr. Smith at 617-555-0123.")  # PredictionResult
spans = pii.entities                                          # the PHI spans
```

`analyze_text` and `deidentify` are the workhorses. Everything else
(multilingual, audit, policies, FHIR, eval) layers on top of these.

## Discover what is available at runtime

Never hardcode model lists or language counts — query them:

```python
import medscale_clinical as medscale
medscale.list_model_categories()          # e.g. Privacy, Disease, Oncology, Genomics ...
medscale.get_models_by_category("Disease")
medscale.get_pii_models_by_language("es")
from medscale_clinical.core.pii_i18n import SUPPORTED_LANGUAGES   # de-id language set
```

CLI equivalents: `medscale models list`, `medscale models info <key>`,
`medscale analyze --text "<text>" --model <key> --format json`. MCP/REST expose
the same surface as tools (`medscale_analyze_text`, `medscale_deidentify`,
`medscale_list_models`, …).

## Non-negotiable rules when building with MedScale

- **Local-first.** Do not add cloud calls to PHI workflows. Models run on-device
  after a one-time download.
- **No raw PHI in artifacts.** Logs, caches, audit reports, and error messages
  must use offsets, hashes, and labels — never plaintext identifiers. Use
  `audit=True` for tamper-evident, no-PHI audit output.
- **Permissive licensing only.** Do not bundle UMLS, SNOMED CT, CPT, MIMIC,
  i2b2, or n2c2 assets. Call restricted terminologies out-of-process with the
  user's own credentials.
- **De-identification is verified, not assumed.** Gate on leakage with
  `medscale.eval`, not on F1 alone (see `evaluating-with-leakage-gates`).
- **Clinical safety.** MedScale assists; it does not make autonomous clinical
  decisions. Surface disclaimers for any borderline medical-device behavior.

## A typical pipeline

```
ingest (HL7v2 / FHIR / C-CDA / OCR)
   → de-identify (medscale.deidentify, policy=…)
   → extract entities (medscale.analyze_text)
   → ground to terminology (out-of-process: RxNorm / LOINC / SNOMED)
   → assemble FHIR (medscale.interop)
   → evaluate (medscale.eval leakage gates)
```

Each stage has a companion skill in this directory. Start here, then jump to the
stage you need.
