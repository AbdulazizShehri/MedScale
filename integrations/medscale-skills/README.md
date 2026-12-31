# MedScale Skills

Portable [Agent Skills](https://agentskills.io) for building with **MedScale** — the on-device, Apache-2.0 clinical & biomedical NLP library. Each skill is a folder with a `SKILL.md` that works unchanged in **Claude Code**, **OpenAI Codex**, **OpenCode**, and compatible agents. Drop them in and your coding agent learns to wire up MedScale pipelines — de-identification, NER, FHIR export, evaluation — plus the upstream/downstream healthcare tasks around them.

**75 skills** across 14 categories.

## Get running in one command

The same `SKILL.md` folders work unchanged in **Claude Code**, **OpenAI Codex**, **OpenCode**, and compatible clients of the [open standard](https://agentskills.io). The installer uses each client's documented skills directory plus the cross-client `~/.agents/skills` convention:

```bash
git clone https://github.com/AbdulazizShehri/MedScale && cd MedScale
./install-skills.sh          # -> Claude Code, Codex, OpenCode, and ~/.agents/skills
```

Or target one agent:

| Agent | Command | Skills directory |
| --- | --- | --- |
| **Claude Code** | `./install-skills.sh claude` | `~/.claude/skills/` |
| **OpenAI Codex** | `./install-skills.sh codex` | `~/.codex/skills/` |
| **OpenCode** | `./install-skills.sh opencode` | `~/.config/opencode/skills/` |
| **Cross-client convention** | `./install-skills.sh agents` | `~/.agents/skills/` |

No clone? Copy the folders directly from `integrations/medscale-skills/*/`: `cp -r integrations/medscale-skills/*/ ~/.claude/skills/` (swap the path per agent). Claude Code users can also install as a plugin, no clone needed:

```text
/plugin marketplace add AbdulazizShehri/MedScale
/plugin install medscale-skills@medscale-skills
```

## Try it in 30 seconds

After installing, just ask your agent in plain language — it finds the right skill and writes correct, on-device MedScale code for you:

> **You:** Build a local MedScale pipeline that de-identifies a synthetic discharge note and extracts medication entities. Keep the example synthetic.

> **Your agent** loads `deidentifying-clinical-text` + `extracting-clinical-entities` and produces:

```python
import medscale
note = "Synthetic patient Jane Example (MRN 12345), seen 2024-03-02, started on metformin 500mg BID."
deid = medscale.deidentify(
    note, method="mask", policy="hipaa_safe_harbor"
)
meds = medscale.analyze_text(
    deid.deidentified_text,
    model_name="pharma_detection_superclinical",
)
```

→ The sample is synthetic. After the one-time model download, inference runs locally. Keep real PHI out of cloud-agent prompts, logs, and copied examples.

New here? Start with **[building-with-medscale](building-with-medscale/SKILL.md)** — it maps every task to the right skill and the real MedScale API.

## Catalog

Legend: `→ before` runs upstream of MedScale, `after →` consumes its output, `↔ adjacent` is a neighbouring task.

### MedScale core — build with MedScale directly

| Skill | What it does | Pairs |
| --- | --- | --- |
| [`ask-medscale`](ask-medscale/SKILL.md) | Choose the first MedScale workflow skill for an intake, privacy, extraction, exchange, or verification request using deterministic local …. | ↔ adjacent |
| [`building-with-medscale`](building-with-medscale/SKILL.md) | Orient and bootstrap any project that uses MedScale, the on-device clinical and biomedical NLP library, for named-entity recognition, PHI…. | ↔ adjacent |
| [`choosing-medscale-models`](choosing-medscale-models/SKILL.md) | Discover and pick the right MedScale model for a clinical or biomedical task, domain, or language. | ↔ adjacent |
| [`deidentifying-clinical-text`](deidentifying-clinical-text/SKILL.md) | Remove, mask, or replace PHI/PII in clinical free text on-device with MedScale's deidentify(). | ↔ adjacent |
| [`extracting-clinical-entities`](extracting-clinical-entities/SKILL.md) | Run clinical and biomedical named-entity recognition on medical text with MedScale's analyze_text. | ↔ adjacent |
| [`extracting-pii-entities`](extracting-pii-entities/SKILL.md) | Detect PHI/PII spans in clinical text with MedScale's extract_pii without altering the text. | ↔ adjacent |
| [`loading-medscale-models`](loading-medscale-models/SKILL.md) | Load MedScale clinical/biomedical NER models from the Hugging Face Hub or a local path and reuse them efficiently across calls. | ↔ adjacent |
| [`reidentifying-text`](reidentifying-text/SKILL.md) | Reversibly de-identify clinical text with MedScale and later restore the original PHI from a saved mapping. | ↔ adjacent |
| [`running-zeroshot-ner`](running-zeroshot-ner/SKILL.md) | Extract arbitrary, custom entity types from clinical or biomedical text with no fine-tuning using MedScale's GLiNER / GLiNER2 zero-shot s…. | ↔ adjacent |

### Data ingestion — feed clinical text into MedScale

| Skill | What it does | Pairs |
| --- | --- | --- |
| [`extracting-dicom-metadata`](extracting-dicom-metadata/SKILL.md) | Reads DICOM file headers and DICOM-SR (Structured Report) content to pull study/series metadata and embedded report text, and flags PHI c…. | → before |
| [`fetching-fhir-resources`](fetching-fhir-resources/SKILL.md) | Fetches and pages FHIR R4 resources (Patient, DocumentReference, DiagnosticReport, Observation, Condition) from a FHIR REST server, decod…. | → before |
| [`generating-synthea-data`](generating-synthea-data/SKILL.md) | Generates synthetic but realistic patient records (FHIR R4 bundles, C-CDA documents, CSV) with MITRE Synthea for development, CI fixtures…. | ↔ adjacent |
| [`parsing-ccda-documents`](parsing-ccda-documents/SKILL.md) | Parses C-CDA / CCD XML clinical documents to extract human-readable section narrative plus coded entries, keyed by section LOINC codes an…. | → before |
| [`parsing-hl7v2-messages`](parsing-hl7v2-messages/SKILL.md) | Decodes pipe-delimited HL7 v2.x messages (ADT, ORU, MDM, ORM) into structured segments/fields/components and surfaces OBX-5 and NTE-3 fre…. | → before |

### De-identification & privacy

| Skill | What it does | Pairs |
| --- | --- | --- |
| [`auditing-deid-leakage`](auditing-deid-leakage/SKILL.md) | Adversarially scan already-de-identified clinical text for residual identifiers and emit a leakage report that blocks release on any hit. | after → |
| [`auditing-deidentification-runs`](auditing-deidentification-runs/SKILL.md) | Produce a signed, reproducible, no-PHI audit trail for a MedScale de-identification run via deidentify(audit=True). | after → |
| [`auditing-safe-harbor-checklist`](auditing-safe-harbor-checklist/SKILL.md) | Verify MedScale de-identified output against all 18 HIPAA Safe Harbor identifier categories and report residual re-identification risk. | after → |
| [`configuring-privacy-policies`](configuring-privacy-policies/SKILL.md) | Select and customize MedScale's 25 bundled privacy policy presets (including HIPAA Safe Harbor, Expert Determination, GDPR, PIPEDA, Saudi…. | ↔ adjacent |
| [`deidentifying-multilingual-text`](deidentifying-multilingual-text/SKILL.md) | De-identify non-English clinical text on-device with MedScale by passing lang= and locale= to deidentify(). | ↔ adjacent |
| [`generating-synthetic-surrogates`](generating-synthetic-surrogates/SKILL.md) | Replace detected PHI with realistic, type-matched fake values in MedScale so clinical notes stay readable and parseable instead of full o…. | after → |
| [`pseudonymizing-for-gdpr`](pseudonymizing-for-gdpr/SKILL.md) | Apply GDPR-grade pseudonymization to clinical or personal text with MedScale, keeping a separately-held re-linkage key so the data can be…. | after → |
| [`reviewing-reidentification-risk`](reviewing-reidentification-risk/SKILL.md) | Run expert-determination-style quasi-identifier risk scoring (k-anonymity, l-diversity) plus MedScale's empirical re-identification attac…. | after → |
| [`setup-medscale`](setup-medscale/SKILL.md) | Collect a bounded set of de-identification policy decisions and write a deterministic, reviewable DEID-POLICY.md from the versioned local…. | ↔ adjacent |
| [`shifting-clinical-dates`](shifting-clinical-dates/SKILL.md) | Apply consistent per-patient date shifting in MedScale that preserves intervals between events while satisfying HIPAA Safe Harbor's date …. | after → |

### Clinical NLP — refine MedScale output

| Skill | What it does | Pairs |
| --- | --- | --- |
| [`extracting-sdoh`](extracting-sdoh/SKILL.md) | Extracts social determinants of health (SDOH) — housing instability, food insecurity, unemployment, transportation barriers, social isola…. | after → |
| [`parsing-lab-values`](parsing-lab-values/SKILL.md) | Parse laboratory values and reference ranges from clinical text and flag results as low, normal, high, or critical with MedScale. | after → |
| [`reconciling-problem-lists`](reconciling-problem-lists/SKILL.md) | Deduplicate and reconcile MedScale-extracted conditions into one clean active problem list with clinical status (active / resolved / hist…. | after → |
| [`resolving-clinical-context`](resolving-clinical-context/SKILL.md) | Assign negation, temporality, and uncertainty (the ConText axes) to clinical entities extracted by MedScale, so \"denies chest pain\" is …. | after → |
| [`segmenting-clinical-sections`](segmenting-clinical-sections/SKILL.md) | Split a clinical note into canonical sections (Chief Complaint, HPI, PMH, Medications, Allergies, Assessment & Plan, etc.) before running…. | → before |
| [`summarizing-clinical-notes`](summarizing-clinical-notes/SKILL.md) | Produces structured, citation-anchored summaries of clinical notes — one-liner, hospital course, and problem-oriented views — where every…. | after → |

### Terminology & coding

| Skill | What it does | Pairs |
| --- | --- | --- |
| [`coding-hcc-risk-adjustment`](coding-hcc-risk-adjustment/SKILL.md) | Maps chronic conditions extracted by MedScale to CMS-HCC V28 risk-adjustment categories and estimates a RAF (Risk Adjustment Factor) scor…. | after → |
| [`coding-icd10`](coding-icd10/SKILL.md) | Suggests candidate ICD-10-CM diagnosis codes (and ICD-10-PCS procedure codes) for diagnoses and procedures extracted by MedScale, with ra…. | after → |
| [`linking-umls-concepts`](linking-umls-concepts/SKILL.md) | Links entities extracted by MedScale to UMLS Metathesaurus CUIs using the USER'S OWN UTS API key, with nothing from the Metathesaurus bun…. | after → |
| [`mapping-loinc`](mapping-loinc/SKILL.md) | Maps laboratory and clinical observation names extracted by MedScale to LOINC codes using the public Regenstrief LOINC and FHIR terminolo…. | after → |
| [`mapping-to-snomed`](mapping-to-snomed/SKILL.md) | Maps clinical concept spans extracted by MedScale to SNOMED CT concepts through a USER-SUPPLIED terminology server (the user's own Ontose…. | after → |
| [`normalizing-rxnorm`](normalizing-rxnorm/SKILL.md) | Normalizes drug mentions extracted by MedScale to RxNorm RxCUIs using the free public RxNav/RxNorm REST API. | after → |

### FHIR & interoperability

| Skill | What it does | Pairs |
| --- | --- | --- |
| [`assembling-fhir-bundles`](assembling-fhir-bundles/SKILL.md) | Package multiple FHIR R4 resources produced from MedScale output into a single valid transaction Bundle ready to POST to an EHR, using Me…. | after → |
| [`bridging-presidio-and-spacy`](bridging-presidio-and-spacy/SKILL.md) | Combine MedScale clinical NLP with Microsoft Presidio, spaCy, or LangChain through MedScale's built-in interop adapter registry (medscale…. | ↔ adjacent |
| [`exporting-bulk-fhir`](exporting-bulk-fhir/SKILL.md) | Kick off and harvest a FHIR Bulk Data $export (system-, group-, or patient-level) and stream the resulting NDJSON into a batch MedScale d…. | → before |
| [`exporting-to-fhir`](exporting-to-fhir/SKILL.md) | Convert MedScale NER output (entities from medscale.analyze_text) into FHIR R4 resources — Condition, MedicationStatement, Observation — …. | after → |
| [`querying-terminology-service`](querying-terminology-service/SKILL.md) | Call a user-supplied FHIR terminology server ($validate-code, $expand, $lookup, $translate) to validate and expand clinical codes without…. | ↔ adjacent |
| [`scaffolding-smart-on-fhir`](scaffolding-smart-on-fhir/SKILL.md) | Scaffold a SMART-on-FHIR app (SMART App Launch v2 — EHR launch and standalone launch, OAuth2 PKCE, scopes, token handling, fhirContext) s…. | ↔ adjacent |
| [`validating-us-core`](validating-us-core/SKILL.md) | Validate FHIR R4 resources and Bundles against US Core / USCDI profiles with the official HL7 FHIR validator before submitting to an EHR. | after → |

### Evaluation & quality

| Skill | What it does | Pairs |
| --- | --- | --- |
| [`auditing-subgroup-fairness`](auditing-subgroup-fairness/SKILL.md) | Audit a MedScale NER or de-identification model for performance disparities across demographic subgroups (sex, age band, race/ethnicity w…. | ↔ adjacent |
| [`authoring-model-cards`](authoring-model-cards/SKILL.md) | Generate a model card for a MedScale clinical NER or de-identification model documenting intended use, quantitative metrics, subgroup per…. | after → |
| [`benchmarking-clinical-ner`](benchmarking-clinical-ner/SKILL.md) | Score a MedScale clinical or biomedical NER model against a user-supplied gold corpus with entity-level precision, recall, and F1, then b…. | ↔ adjacent |
| [`building-gold-corpus`](building-gold-corpus/SKILL.md) | Scaffold a synthetic gold-standard annotation project for evaluating MedScale NER and de-identification models — label schema, annotation…. | ↔ adjacent |
| [`evaluating-with-leakage-gates`](evaluating-with-leakage-gates/SKILL.md) | Evaluate a MedScale de-identification or clinical NER model against the leakage-first release gates G1a through G8, which gate releases o…. | ↔ adjacent |
| [`gating-deid-leakage`](gating-deid-leakage/SKILL.md) | Add a CI gate that fails the build when a MedScale de-identification model's recall on a held-out PHI set drops below threshold or any cr…. | ↔ adjacent |

### Research & genomics

| Skill | What it does | Pairs |
| --- | --- | --- |
| [`annotating-variants`](annotating-variants/SKILL.md) | Annotates VCF variants and normalizes HGVS nomenclature with public, license-free annotators (Ensembl VEP REST, VEP/SnpEff/ANNOVAR offlin…. | ↔ adjacent |
| [`defining-cohort-phenotypes`](defining-cohort-phenotypes/SKILL.md) | Authors computable phenotype and cohort definitions in the OHDSI ATLAS / CIRCE style over the OMOP CDM, combining standard concept sets w…. | ↔ adjacent |
| [`mining-pubmed-literature`](mining-pubmed-literature/SKILL.md) | Searches and fetches PubMed and PMC via NCBI E-utilities (ESearch then EFetch/ESummary) to gather biomedical evidence and build text corpora. | ↔ adjacent |
| [`parsing-trial-eligibility`](parsing-trial-eligibility/SKILL.md) | Parses free-text clinical-trial eligibility criteria into structured inclusion and exclusion logic, then matches them against patient fac…. | after → |
| [`searching-clinicaltrials`](searching-clinicaltrials/SKILL.md) | Searches ClinicalTrials.gov for studies by condition, intervention, and recruitment status using the modern v2 REST API with cursor (page…. | ↔ adjacent |
| [`synthetic-clinical-research`](synthetic-clinical-research/SKILL.md) | Executes reproducible, privacy-first synthetic clinical research workflows using non-patient test fixtures and MedScale extracted facts. | after → |

### Imaging & OCR intake

| Skill | What it does | Pairs |
| --- | --- | --- |
| [`extracting-lab-tables`](extracting-lab-tables/SKILL.md) | Detects and extracts tabular laboratory panels from PDFs, scans, and images into structured rows ready for MedScale and FHIR. | → before |
| [`ingesting-clinical-documents`](ingesting-clinical-documents/SKILL.md) | Turn scanned faxes, images, and CSV/CDA exports into clean text ready for MedScale de-identification and NER, fully on-device. | → before |
| [`structuring-radiology-reports`](structuring-radiology-reports/SKILL.md) | Converts free-text radiology narratives into structured findings and impression — with measurements, laterality, anatomy, and follow-up r…. | after → |

### Compliance & regulatory

| Skill | What it does | Pairs |
| --- | --- | --- |
| [`auditing-part11-trails`](auditing-part11-trails/SKILL.md) | Generates and verifies 21 CFR Part 11-style audit trails — who/what/when, electronic signatures, and tamper-evidence — for MedScale pipel…. | ↔ adjacent |
| [`checking-hipaa-compliance`](checking-hipaa-compliance/SKILL.md) | Runs a HIPAA Privacy and Security Rule checklist over a data pipeline and produces a gap report before deploying MedScale on PHI. | ↔ adjacent |

### Safety & pharmacovigilance

| Skill | What it does | Pairs |
| --- | --- | --- |
| [`detecting-pv-signals`](detecting-pv-signals/SKILL.md) | Computes disproportionality signals — PRR, ROR, EBGM, and IC (BCPNN) — over FAERS / OpenFDA drug-event data to flag potential safety signals. | ↔ adjacent |
| [`querying-openfda-labels`](querying-openfda-labels/SKILL.md) | Looks up FDA drug labels, NDC directory entries, indications, boxed warnings, and recalls/enforcement actions via the free public OpenFDA…. | ↔ adjacent |
| [`reporting-adverse-events`](reporting-adverse-events/SKILL.md) | Structures adverse-event mentions that MedScale extracts into FAERS / ICH E2B(R3) reportable fields — suspect drug, reaction (MedDRA PT),…. | after → |

### Analytics & reporting

| Skill | What it does | Pairs |
| --- | --- | --- |
| [`building-patient-timelines`](building-patient-timelines/SKILL.md) | Assemble a chronological patient timeline from MedScale-extracted clinical events, normalizing dates and resolving relative time expressi…. | after → |
| [`computing-ecqms`](computing-ecqms/SKILL.md) | Compute electronic clinical quality measures (eCQMs) over structured data using CQL/QDM logic, lifting note-derived numerator and exclusi…. | after → |
| [`etl-to-omop-cdm`](etl-to-omop-cdm/SKILL.md) | Map MedScale-extracted, terminology-coded conditions, drugs, and measurements into OMOP CDM v5.4 clinical tables (condition_occurrence, d…. | after → |

### Deployment & ops

| Skill | What it does | Pairs |
| --- | --- | --- |
| [`batch-processing-clinical-text`](batch-processing-clinical-text/SKILL.md) | Run large-scale batch NER, PII extraction, or de-identification over many clinical notes on-device with MedScale, with sharding, checkpoi…. | ↔ adjacent |
| [`deploying-medscale-mcp`](deploying-medscale-mcp/SKILL.md) | Run MedScale's Model Context Protocol (MCP) server so coding agents (Claude Code, Codex) and chat clients can call clinical NER, PII extr…. | ↔ adjacent |
| [`enforcing-nophi-logging`](enforcing-nophi-logging/SKILL.md) | Add a logging and telemetry guard that scrubs or blocks PHI from logs, traces, and error reports around a MedScale deployment. | ↔ adjacent |
| [`running-medscale-ondevice`](running-medscale-ondevice/SKILL.md) | Run MedScale models fully on-device with the MLX (Apple Silicon), CoreML (iOS/macOS), or ONNX/WebGPU (cross-platform/browser) backends, i…. | ↔ adjacent |
| [`serving-medscale-rest-api`](serving-medscale-rest-api/SKILL.md) | Stand up MedScale's FastAPI REST service for clinical NER, PII extraction, and de-identification, with health checks, model keep-alive/un…. | ↔ adjacent |

### uncategorized

| Skill | What it does | Pairs |
| --- | --- | --- |
| [`benchmark-pii-recall`](benchmark-pii-recall/SKILL.md) | Benchmark a MedScale PII model with synthetic gold spans and report label-aware exact-span and grapheme recall without emitting identifie…. |  |
| [`deidentify-a-dataset`](deidentify-a-dataset/SKILL.md) | De-identify selected free-text columns in a local CSV, JSONL, or Parquet dataset with MedScale and produce a separate redacted dataset pl…. |  |
| [`extract-clinical-entities-to-fhir`](extract-clinical-entities-to-fhir/SKILL.md) | Extract clinical entities from synthetic or already de-identified text with MedScale and map them into deterministic FHIR R4 resources an…. |  |
| [`pick-a-pii-model`](pick-a-pii-model/SKILL.md) | Select an on-device MedScale PII model from the committed registry by language, runtime format, and size budget, then require recall vali…. |  |

## Authoring & validation

Every skill follows the open spec: kebab-case folder name matching `name`, a `description` that states *what it does and when to use it*, a body under 500 lines, and detail pushed into `references/`. Validate and regenerate this catalog with:

```bash
python integrations/medscale-skills/build_catalog.py --check   # CI gate
python integrations/medscale-skills/build_catalog.py           # rewrite README + marketplace
```
