import type { ShotKey } from "./site";

export interface WorkspaceViewSpec {
  id: string;
  label: string;
  group: string;
  route: string;
  headline: string;
  summary: string;
  cli: string;
  facts: readonly string[];
  shotDark: ShotKey;
  shotLight?: ShotKey;
}

export const WORKSPACE_VIEWS: readonly WorkspaceViewSpec[] = [
  {
    id: "home",
    label: "Home",
    group: "Core",
    route: "/",
    headline: "Command center & review queue in one screen.",
    summary:
      "Surface local storage status, review-first action items, record coverage metrics, and quick workspace jumps without ambient background syncing.",
    cli: "medscale status --json",
    facts: [
      "Visible engineering beta scope & local-only posture badge",
      "Direct transition into Patients, Documents, Privacy & Models",
      "Zero cloud login required on first launch",
    ],
    shotDark: "homeDark",
    shotLight: "homeLight",
  },
  {
    id: "records",
    label: "Records",
    group: "Clinical",
    route: "/patients",
    headline: "Chronological patient timeline with provenance inspector.",
    summary:
      "Inspect structured FHIR R4 resources, vitals/conditions over time, and slot-by-slot evidence provenance while keeping clinical conflicts separate.",
    cli: "medscale patient brief --vault-id demo --vault-root ./vault --subject synthetic-subject-ada --json",
    facts: [
      "Deterministic longitudinal event axis built from local SQLCipher store",
      "Separates verified observations, missing fields, and conflicts",
      "Loss-aware FHIR R4 interchange view with omitted-field notices",
    ],
    shotDark: "patientsDark",
    shotLight: "patientsLight",
  },
  {
    id: "documents",
    label: "Documents",
    group: "Clinical",
    route: "/documents",
    headline: "Bounded extraction across PDF, Office, DICOM & FHIR.",
    summary:
      "Inspect resource distributions, extract structured text safely offline, and scrub residual metadata before staging research exports.",
    cli: "medscale multimodal process --format pdf --file ./synthetic-discharge.pdf --json",
    facts: [
      "Resource-type segmented bar across Condition, MedicationRequest, Observation",
      "Residual metadata verification after de-identification scrub",
      "Bounded streaming parser resistant to malformed archives",
    ],
    shotDark: "documentsDark",
    shotLight: "documentsLight",
  },
  {
    id: "privacy",
    label: "Privacy Studio",
    group: "Governance",
    route: "/privacy",
    headline: "Policy-driven redaction, RTL safety & quantitative risk.",
    summary:
      "Test 25 built-in policies (HIPAA Safe Harbor, GDPR, Saudi PDPL) with Gregorian/Hijri date shifting, bidirectional RTL FSI/PDI isolation, and k-anonymity risk scores.",
    cli: "medscale privacy deidentify-text --policy saudi_pdpl --rtl-isolate --text \"...\" --json",
    facts: [
      "Mixed Arabic and English text protected against bidi reordering",
      "SHA-256 policy and receipt digests recorded locally",
      "Prosecutor and Marketer re-identification risk scoring",
    ],
    shotDark: "privacyDark",
    shotLight: "privacyLight",
  },
  {
    id: "models",
    label: "Model Catalog",
    group: "Intelligence",
    route: "/models",
    headline: "2,266 catalog models across 35 languages and 7 runtimes.",
    summary:
      "Browse open biomedical NER, PII, zero-shot, vision, and local generation checkpoints with exact compatibility expectations before downloading.",
    cli: "medscale packs recommend --tier laptop --language en",
    facts: [
      "Strict evidence ladder from Discoverable to Executed Tested",
      "1,473 catalog rows + 4 external checkpoints executed on real CPU weights",
      "Clear Over-Bound gates for models above the 1 GiB signed Pack limit",
    ],
    shotDark: "modelsDark",
    shotLight: "modelsLight",
  },
  {
    id: "medagent",
    label: "MedAgent",
    group: "Intelligence",
    route: "/medagent",
    headline: "Governed agent proposals that pause for human consent.",
    summary:
      "Agents draft proposals anchored to local files and retrieved evidence. External or irreversible actions generate an HMAC ConsentReceipt or stop cleanly on UNKNOWN.",
    cli: "medscale med-agent scan-injection --text \"...\" --json",
    facts: [
      "Stepwise Pending -> Running -> Executed -> Completed/Cancelled lifecycle",
      "Prompt-injection and DAG cycle checks enforced before execution",
      "Uncertain outcomes enter UNKNOWN with zero blind retry loops",
    ],
    shotDark: "medagentDark",
    shotLight: "medagentLight",
  },
  {
    id: "skills",
    label: "Clinical Skills Studio",
    group: "Intelligence",
    route: "/skills",
    headline: "75 portable SKILL.md workflows ready for clinical engineering.",
    summary:
      "Inspect, validate, and invoke modular domain skills covering privacy audits, FHIR bundles, ICD-10/RxNorm/LOINC/SNOMED workflows, and fairness checks.",
    cli: "medscale skills list --json",
    facts: [
      "Compatible with Claude Code, OpenAI Codex, OpenCode & native Studio",
      "5 curated packs (49 skills) plus 26 standalone workflows (75 total)",
      "Zero implicit cloud code execution inside declarative packs",
    ],
    shotDark: "skillsDark",
    shotLight: "skillsLight",
  },
  {
    id: "worker",
    label: "Clinical Worker",
    group: "Operations",
    route: "/worker",
    headline: "Supervised local Python worker bridge when extended pipelines are needed.",
    summary:
      "Delegate closed biomedical NLP or de-identification tasks to a supervised offline stdio process monitored directly by Rust Core.",
    cli: "medscale worker capabilities --json",
    facts: [
      "Closed operation allowlist over typed stdio JSON envelopes",
      "Cancel handles and timeout watchdogs prevent runaway jobs",
      "Pure-Rust runtime executes standalone without Python installed",
    ],
    shotDark: "workerDark",
    shotLight: "workerLight",
  },
  {
    id: "research",
    label: "Research Canvas & OS",
    group: "Research",
    route: "/research-os",
    headline: "Eight isolated planes for reproducible biomedical studies.",
    summary:
      "Coordinate projects, read-only SQLite cohort queries, R Workspace staging, knowledge citation graphs, and offline federation packs inside one local research OS.",
    cli: "medscale knowledge status --vault-id demo --vault-root ./vault --project-id study-01 --json",
    facts: [
      "Citation graph maps support, contradiction & open question edges",
      "Stages immutable snapshots cleanly for external R IDE sessions",
      "Every compute job records deterministic parameter & receipt digests",
    ],
    shotDark: "researchDark",
  },
  {
    id: "evidence",
    label: "Evidence",
    group: "Clinical",
    route: "/evidence",
    headline: "Cited snippets with retraction and authority warnings intact.",
    summary:
      "Search indexed biomedical literature with exact character offsets, SHA-256 rights metadata, and visible distinction between lexical match and clinical truth.",
    cli: "medscale clinical analyze-note --text \"started metformin 500mg BID\" --json",
    facts: [
      "Lexical score bars explicitly labeled relevance only, not authority",
      "Retracted documents stay flagged and never silently promote claims",
      "Zero invented citation counts or fabricated medical databases",
    ],
    shotDark: "evidenceDark",
    shotLight: "evidenceLight",
  },
  {
    id: "analytics",
    label: "Analytics",
    group: "Research",
    route: "/analytics",
    headline: "Read-only SQL cohort queries over immutable snapshots.",
    summary:
      "Inspect structured clinical tables with deterministic query receipts and zero ability for SQL expressions to mutate underlying records.",
    cli: "medscale analytics query --vault-id demo --vault-root ./vault --project-id study-01 --bind snap=snap-01 --sql \"SELECT ...\" --json",
    facts: [
      "Supports CSV, TSV, JSONL, JSON & FHIR local snapshots (read-only SQLite engine)",
      "Every query emits an auditable execution & row-count receipt",
      "Keyboard execution with Ctrl/Cmd+Enter and SQL deny-gate diagnostics",
    ],
    shotDark: "analyticsDark",
    shotLight: "analyticsLight",
  },
  {
    id: "governance",
    label: "Governance & Audit",
    group: "Governance",
    route: "/audit-trail",
    headline: "Cryptographically linked receipts for every disclosure.",
    summary:
      "Review full disclosure ledgers, lossless vs field-loss export assessments, allowlisted Browse logs, and verifiable SHA-256 event trails.",
    cli: "medscale audit disclosures --vault-id demo --vault-root ./vault --json",
    facts: [
      "Tracks exact subject IDs, purpose strings, and omitted fields on FHIR export",
      "Blocks default egress; logs every operator-allowlisted host fetch",
      "Instant Ctrl+K command palette jump to any screen or lock action",
    ],
    shotDark: "auditDark",
  },
];

export const DESKTOP_ROUTES: readonly { group: string; name: string; route: string; summary: string }[] = [
  { group: "Core", name: "Home", route: "Home", summary: "Review queue, record coverage summary, and verified local authority posture" },
  { group: "Clinical", name: "Patients", route: "Patients", summary: "Longitudinal subject table with coverage ratio and review queue filters" },
  { group: "Clinical", name: "Documents", route: "Documents", summary: "FHIR resource breakdown and multi-format imported source manager" },
  { group: "Clinical", name: "Insights", route: "Insights", summary: "Side-by-side separation of present facts, gaps, incomparable units & conflicts" },
  { group: "Clinical", name: "Evidence", route: "Evidence", summary: "Local corpus search with retraction notices, rights URIs & lexical match scores" },
  { group: "Clinical", name: "Audio", route: "Audio", summary: "Local Whisper transcription timeline, Consent receipts & disk preflight progress" },
  { group: "Research", name: "Projects", route: "Projects", summary: "Organize experiments, datasets, references & pinned graph artifacts" },
  { group: "Research", name: "Data", route: "Data", summary: "Immutable snapshot browser with raw/table views & row-count bars" },
  { group: "Research", name: "Browse", route: "Browse", summary: "Operator-allowlisted web fetch broker with blocked-host diagnostics" },
  { group: "Research", name: "Analytics", route: "Analytics", summary: "Read-only SQL workbench with query deny diagnostics & receipts" },
  { group: "Research", name: "Research OS", route: "Research OS", summary: "Control plane across Hub, Compute, R Workspace, Extensions & Packs" },
  { group: "Intelligence", name: "Knowledge", route: "Knowledge", summary: "Bipartite Research Canvas mapping claims, citations & contradictions" },
  { group: "Intelligence", name: "Models", route: "Models", summary: "Admitted packs, 2,266-model catalog browser & inline NER span evaluator" },
  { group: "Intelligence", name: "MedAgent", route: "MedAgent", summary: "Proposed task execution, lifecycle stepper & ConsentReceipt gate" },
  { group: "Intelligence", name: "Model Fleet", route: "Model Fleet", summary: "Side-by-side comparison across multiple local model execution lanes" },
  { group: "Operations", name: "Workflows", route: "Workflows", summary: "Effect safety graph (Review -> Confirmed / Failed / UNKNOWN stop)" },
  { group: "Operations", name: "Tasks", route: "Tasks", summary: "Pending review tasks bound strictly to deterministic payload digests" },
  { group: "Operations", name: "Messages", route: "Messages", summary: "Action-linked message previews requiring explicit confirmation" },
  { group: "Operations", name: "Collaboration", route: "Collaboration", summary: "Structured offline review rooms, threads & handoff artifacts" },
  { group: "Governance", name: "Privacy", route: "Privacy", summary: "25 presets (HIPAA / GDPR / Saudi PDPL), RTL isolation & k-anonymity risk" },
  { group: "Governance", name: "Audit Trail", route: "Audit Trail", summary: "Filterable ledger of every vault, export, compute, and consent receipt" },
  { group: "Governance", name: "Exports", route: "Exports", summary: "Loss-aware FHIR R4 export builder with explicit omitted-field disclosures" },
  { group: "Governance", name: "Integrations", route: "Integrations", summary: "Brokered external integration posture with synthetic-only boundaries" },
  { group: "Utility", name: "Help & Feedback", route: "Help", summary: "Issue reporting, diagnostics bundle check & public gate documentation" },
  { group: "Utility", name: "Settings & Palette", route: "Settings", summary: "Obsidian/Light theme, density, shortcuts (Ctrl+K/B/L) & recovery codes" },
  { group: "Utility", name: "About", route: "About", summary: "Exact software build metadata, runtime versions & open-source notices" },
];

export const CLI_COMMAND_GROUPS: readonly {
  category: string;
  commands: readonly { cmd: string; summary: string }[];
}[] = [
  {
    category: "Workspace & Vault",
    commands: [
      { cmd: "medscale status --json", summary: "Compact runtime, vault, and network posture summary" },
      { cmd: "medscale capabilities --json", summary: "CLI/Desktop parity and explicit feature scope" },
      { cmd: "medscale doctor --json", summary: "Health, SQLCipher privacy proof, and environment check" },
      { cmd: "medscale vault create", summary: "Initialize encrypted SQLCipher vault & one-time recovery codes" },
      { cmd: "medscale vault open", summary: "Open vault using MEDSCALE_PASSPHRASE or recovery code" },
      { cmd: "medscale vault backup", summary: "Create verifiable encrypted backup archive" },
      { cmd: "medscale vault restore", summary: "Restore vault snapshot with digest verification" },
      { cmd: "medscale vault verify-audit", summary: "Verify tamper-evident vault ledger chain" },
      { cmd: "medscale privacy-proof --json", summary: "Emit baseline PRIVACY_PROOF schema" },
      { cmd: "medscale host-ipc", summary: "Connect over local Unix/named-pipe IPC to persistent Core" },
    ],
  },
  {
    category: "Clinical Records & FHIR",
    commands: [
      { cmd: "medscale ingest", summary: "Ingest synthetic FHIR R4 JSON bundle into vault" },
      { cmd: "medscale patient show / brief / timeline / coverage", summary: "Read deterministic subject summary, timeline & coverage" },
      { cmd: "medscale fhir support --json", summary: "Print exact FHIR R4 supported resource & field matrix" },
      { cmd: "medscale fhir export --purpose \"...\"", summary: "Generate loss-aware FHIR export + record disclosure" },
      { cmd: "medscale clinical analyze-note / parse-sig / check-dose", summary: "Extract LOINC/ConText/Sigs, reconcile meds & dose checks" },
      { cmd: "medscale units parse / convert", summary: "Compositional UCUM parsing & analyte unit conversion" },
      { cmd: "medscale audit disclosures --json", summary: "Inspect disclosure ledger entries inside the local vault" },
      { cmd: "medscale actions outbox", summary: "Inspect controlled outbox proposals (approvals happen in Desktop review)" },
    ],
  },
  {
    category: "Privacy, Documents & Interop",
    commands: [
      { cmd: "medscale privacy presets / deidentify-text", summary: "Run 25 HIPAA/GDPR/PDPL presets with RTL FSI/PDI protection" },
      { cmd: "medscale batch --input notes.jsonl", summary: "Stream bounded JSONL de-identification locally" },
      { cmd: "medscale multimodal process / check-archive", summary: "Extract & scrub HTML/CSV/OOXML/PDF/PNG/WAV/EDF/WFDB" },
      { cmd: "medscale dicom deidentify --file ...", summary: "DICOM PS3.15 tag, UID HMAC & pixel blackout redaction" },
      { cmd: "medscale interop run --operation ...", summary: "Transform HL7v2, C-CDA, X12, OMOP, DHIS2 & FHIR $de-identify" },
      { cmd: "medscale audio import / transcribe", summary: "Manage audio sources & local Whisper ASR with ConsentReceipts" },
      { cmd: "medscale eval dua-check / terminology-check / leakage-check", summary: "Check DUA isolation, restricted terminologies & data leakage" },
    ],
  },
  {
    category: "Models, Research, MCP & API",
    commands: [
      { cmd: "medscale packs catalog / recommend / card", summary: "Query 2,266 models by language, family & hardware fit" },
      { cmd: "medscale packs acquire / admit-snapshot / manifest-diff", summary: "Pin commit, verify SHA-256, and admit signed Pack" },
      { cmd: "medscale packs evaluate-batch", summary: "Evaluate local synthetic inputs against an admitted Pack" },
      { cmd: "medscale med-agent ... / model-fleet ...", summary: "Run governed agent runs & multi-model comparisons" },
      { cmd: "medscale analytics / knowledge / project", summary: "Read-only SQL snapshots, citation canvas & R workspace" },
      { cmd: "medscale skills / worker", summary: "Inspect 75 Clinical Skills or supervised Python worker bridge" },
      { cmd: "medscale serve --bind 127.0.0.1:8080", summary: "Launch loopback-only HTTP/JSON service" },
      { cmd: "medscale mcp --stdio", summary: "Expose 16 governed MCP tools over stdio (protocol 2025-03-26)" },
    ],
  },
];

export interface McpToolSpec {
  name: string;
  domain: string;
  mode: "read_only" | "consent_receipt";
  summary: string;
}

export const MCP_TOOLS: readonly McpToolSpec[] = [
  { name: "medscale.privacy.deidentify", domain: "Privacy", mode: "read_only", summary: "De-identify synthetic text under 25 policy presets with compliance receipt" },
  { name: "medscale.privacy.cascade_route", domain: "Privacy", mode: "read_only", summary: "Route deterministic + regex + NER + verification spans via privacy cascade" },
  { name: "medscale.clinical.analyze", domain: "Clinical", mode: "read_only", summary: "Run on-device LOINC section, ConText, TNM, PGx, Sig & UCUM analysis" },
  { name: "medscale.clinical.ground_term", domain: "Clinical", mode: "read_only", summary: "Normalize terminology offline with fail-closed restricted-license guard" },
  { name: "medscale.clinical.verify_output", domain: "Clinical", mode: "read_only", summary: "Check candidate claim text for grounded local source support" },
  { name: "medscale.clinical.compile_cohort", domain: "Clinical", mode: "read_only", summary: "Compile ATLAS/CIRCE cohort definition JSON to deterministic query plan" },
  { name: "medscale.multimodal.inspect", domain: "Multimodal", mode: "read_only", summary: "Inspect PDF/OOXML/media/aECG/WFDB structure & metadata residuals" },
  { name: "medscale.dicom.inspect", domain: "DICOM", mode: "read_only", summary: "Inspect DICOM PS3.15 dataset structure & privacy surface without writes" },
  { name: "medscale.agent.scan_injection", domain: "Safety", mode: "read_only", summary: "Zero-width normalized Unicode prompt/indirect injection scanner" },
  { name: "medscale.agent.validate_graph", domain: "Safety", mode: "read_only", summary: "Topological Kahn DAG verification before governed workflow execution" },
  { name: "medscale.skills.discover", domain: "Skills", mode: "read_only", summary: "Discover, verify, and execute governed local Clinical Skills & Packs" },
  { name: "medscale.interop.transform", domain: "Interop", mode: "consent_receipt", summary: "FHIR R4/R5, HL7v2, C-CDA, X12, OMOP, DHIS2 & openEHR transform" },
  { name: "medscale.eval.score", domain: "Evaluation", mode: "consent_receipt", summary: "NER/relation F1, ECE, bootstrap CI & DUA-guarded evaluation harness" },
  { name: "medscale.eval.fairness", domain: "Evaluation", mode: "consent_receipt", summary: "Subgroup F1, demographic parity & equalized odds disparity audit" },
  { name: "medscale.agent.workflow_draft", domain: "Agent", mode: "consent_receipt", summary: "Create/update non-autonomous workflow snapshot requiring review" },
  { name: "medscale.dicom.deidentify", domain: "DICOM", mode: "consent_receipt", summary: "Scrub DICOM Part 10 tags/UIDs per PS3.15 with Safe Private retention" },
];

export const SERVE_ENDPOINTS: readonly { method: string; path: string; scope: string; description: string }[] = [
  { method: "GET", path: "/healthz (/health, /livez)", scope: "Health", description: "Loopback service liveness, build version & vault status" },
  { method: "GET", path: "/readyz", scope: "Health", description: "Loopback service readiness & synthetic/evidence-only posture" },
  { method: "GET", path: "/models/loaded", scope: "Models", description: "Enumerate admitted local Packs in the active runtime store" },
  { method: "GET", path: "/v1/skills", scope: "Skills", description: "Enumerate installed Clinical Skills & metadata" },
  { method: "POST", path: "/v1/skills/execute", scope: "Skills", description: "Run declarative local skill workflow with explicit policy" },
  { method: "POST", path: "/v1/privacy/deidentify", scope: "Privacy", description: "Policy-driven redaction, aliases: /pii/deidentify, /pii/extract" },
  { method: "POST", path: "/pii/deidentify/stream", scope: "Privacy", description: "Bounded NDJSON de-identification stream, alias: /pii/extract/stream" },
  { method: "POST", path: "/v1/clinical/analyze", scope: "Clinical", description: "Clinical extraction & grounding (/analyze, /ground, /brief, /cohort/resolve)" },
  { method: "POST", path: "/v1/agent/govern", scope: "MedAgent", description: "Injection screening, DAG check & governed workflow transitions" },
  { method: "POST", path: "/v1/workflows/preflight", scope: "Workflows", description: "Validate action preconditions before issuing ConsentReceipt" },
  { method: "POST", path: "/v1/workflows/preview", scope: "Workflows", description: "Dry-run preview of proposed state diffs" },
  { method: "POST", path: "/v1/workflows/status", scope: "Workflows", description: "Read durable status (including fail-closed UNKNOWN)" },
  { method: "POST", path: "/v1/workflows/review-receipts", scope: "Workflows", description: "Submit HMAC-verified ConsentReceipt approval" },
  { method: "POST", path: "/v1/workflows/cancel", scope: "Workflows", description: "Record explicit operator cancellation intent" },
];

export const CLINICAL_SKILL_GROUPS: readonly { pack: string; count: number; highlights: string }[] = [
  { pack: "Privacy & De-identification", count: 11, highlights: "auditing-deid-leakage, auditing-safe-harbor-checklist, pseudonymizing-for-gdpr, reviewing-reidentification-risk, shifting-clinical-dates" },
  { pack: "Interoperability & Intake", count: 11, highlights: "assembling-fhir-bundles, exporting-to-fhir, exporting-bulk-fhir, parsing-hl7v2-messages, parsing-ccda-documents, extracting-dicom-metadata, validating-us-core" },
  { pack: "Clinical NLP & Coding", count: 12, highlights: "extracting-clinical-entities, resolving-clinical-context, coding-icd10, normalizing-rxnorm, mapping-loinc, mapping-to-snomed, extracting-sdoh" },
  { pack: "Evaluation & Safety", count: 11, highlights: "benchmarking-clinical-ner, auditing-subgroup-fairness, evaluating-with-leakage-gates, gating-deid-leakage, detecting-pv-signals, reporting-adverse-events" },
  { pack: "Research, Imaging & Compliance", count: 29, highlights: "defining-cohort-phenotypes, annotating-variants, parsing-trial-eligibility, structuring-radiology-reports, auditing-part11-trails, checking-hipaa-compliance" },
];

export const BENCHMARK_METRICS = {
  cliVsPython: [
    { metric: "Cold CLI Start (p50)", rust: "35.999 ms (CLI)", python: "8,724.916 ms", factor: "242.4x faster", rustRatio: 0.004, pyRatio: 1.0 },
    { metric: "Service RAM Footprint", rust: "11.69 MB (medscale serve)", python: "158.02 MB", factor: "13.5x lighter", rustRatio: 0.074, pyRatio: 1.0 },
    { metric: "Warm Clinical Rules API (p50)", rust: "1.367 ms (HTTP Keep-Alive)", python: "24.153 ms", factor: "17.7x faster", rustRatio: 0.057, pyRatio: 1.0 },
    { metric: "Batch Throughput (1,000 notes)", rust: "4,937.2 docs/s (CLI)", python: "1,336.8 docs/s", factor: "3.7x higher", rustRatio: 1.0, pyRatio: 0.271 },
  ],
  electraMedBucket48: [
    { engine: "ONNX Runtime (ort-1.32.0, 8T)", latencyMs: 15.053, notes: "100% span parity verified on bucket_48" },
    { engine: "MedScale Pure Rust (tract-onnx, 8T)", latencyMs: 53.614, notes: "#![deny(unsafe_code)], zero C++/Python FFI (~5.5x faster than 1T Python)" },
    { engine: "Python Transformers Pipeline (1T)", latencyMs: 295.8, notes: "Single-thread reference Python cold-boot & runtime overhead" },
  ],
  whisperAsr: [
    { dataset: "LibriSpeech test-clean (100 clips, 40 speakers)", model: "whisper-tiny.en", metric: "5.58% WER", latency: "707.7 s audio corpus (CI)" },
    { dataset: "FLEURS ar_eg Arabic (100 read-speech clips)", model: "whisper-small", metric: "28.90% WER · 8.97% CER", latency: "CPU RTF 0.828x (Base 47.11%, Tiny 65.22%)" },
  ],
} as const;

export const DEV_SNIPPETS: readonly {
  id: string;
  label: string;
  install: string;
  code: string;
  note: string;
}[] = [
  {
    id: "cli",
    label: "CLI (Native Rust)",
    install: "medscale status --json",
    code: `# 1. Initialize encrypted vault (passphrase read from env, never argv)
export MEDSCALE_PASSPHRASE="your-passphrase"
medscale vault create --vault-id study-01 --vault-root ./vault

# 2. De-identify synthetic note under Saudi PDPL + RTL isolation
medscale privacy deidentify-text \\
  --policy saudi_pdpl --rtl-isolate \\
  --text "المريض أحمد حضر بتاريخ 2026-11-28. Diabetes mellitus." --json

# 3. Export lossless/loss-aware FHIR R4 with mandatory disclosure log
medscale fhir export --vault-id study-01 --vault-root ./vault \\
  --subject synthetic-subject-ada --purpose "research snapshot" --json`,
    note: "Single static binary (~36 ms CLI cold start, ~11.7 MB loopback RAM). Zero network calls.",
  },
  {
    id: "python",
    label: "Python SDK",
    install: "pip install -e ./integrations/clinical-evidence-python",
    code: `import medscale

note = (
    "Synthetic patient Jane Example (MRN 12345), "
    "seen 2024-03-02, started on metformin 500mg BID."
)
deid = medscale.deidentify(note, method="mask", policy="hipaa_safe_harbor")
meds = medscale.analyze_text(
    deid.deidentified_text,
    model_name="pharma_detection_superclinical",
)
print(deid.deidentified_text)
print(meds.entities)`,
    note: "Pairs with 75 portable Clinical Skills in integrations/medscale-skills.",
  },
  {
    id: "ts",
    label: "TypeScript SDK",
    install: "workspace package: integrations/medscale-sdk-ts (@medscale/sdk)",
    code: `import { GovernedWorkflowClient } from "@medscale/sdk";

const client = new GovernedWorkflowClient("http://127.0.0.1:8080", fetch);

// Initialize and inspect governed workflow state before issuing a ConsentReceipt
const workflowRef = {
  schema_version: "medscale.service.workflow_request.v1",
  run_id: "run_00000000000000000000000000000001",
  workflow_id: "workflow:medscale.local/synthetic-review@1.0.0",
  action_digest: "sha256:" + "0".repeat(64),
  expected_state_digest: null,
  request_id: "req_00000000000000000000000000000001",
} as const;
await client.read("/v1/workflows/preflight", workflowRef);
const snap = await client.read("/v1/workflows/status", {
  ...workflowRef,
  request_id: "req_00000000000000000000000000000002",
});
console.log(snap.phase, snap.state_digest);`,
    note: "Strict TypeScript client over medscale serve loopback API and workflow receipts (monorepo workspace package).",
  },
  {
    id: "webkit",
    label: "Web / Node ONNX Kit",
    install: "workspace package: integrations/medscale-kit-web (@medscale/kit-web)",
    code: `import { deidentify, loadOnnxModel } from "@medscale/kit-web";

// MedScale PII ClinicalE5 Small — 33M (ONNX Mobile), executed locally inside WebAssembly / WebGPU or Node.js
const model = await loadOnnxModel(
  "OpenMed/OpenMed-PII-ClinicalE5-Small-33M-v1-onnx-android",
);
const result = await deidentify(
  "Synthetic patient Alice Nguyen was seen in cardiology on 2026-03-02.",
  { pipeline: model },
);
console.log(result.deidentifiedText, result.spans);`,
    note: "Same pinned quantized ONNX model family shared across Web, Android, and iOS kits (monorepo workspace package).",
  },
  {
    id: "go",
    label: "Go Client",
    install: "go get github.com/AbdulazizShehri/MedScale/integrations/medscale-sdk-go",
    code: `package main

import (
    "context"
    "fmt"
    medscale "github.com/AbdulazizShehri/MedScale/integrations/medscale-sdk-go"
)

func main() {
    client, _ := medscale.New("http://127.0.0.1:8080")
    health, _ := client.Health(context.Background())
    fmt.Println(health.Service, health.Status)
}`,
    note: "Zero third-party dependencies — built strictly on Go net/http stdlib with HTTPS guards.",
  },
  {
    id: "mcp",
    label: "MCP Server",
    install: "medscale mcp --list-tools --json",
    code: `{
  "mcpServers": {
    "medscale": {
      "command": "medscale",
      "args": ["mcp", "--stdio"]
    }
  }
}
// 16 verified tools (11 without ConsentReceipt + 5 requiring HMAC ConsentReceipt)
// Protocol: MCP 2025-03-26 · Default deny on private IPs / SSRF`,
    note: "Works directly with Claude Code, OpenAI Codex, OpenCode, and MCP hosts.",
  },
  {
    id: "mobile",
    label: "Mobile & Flutter",
    install: "integrations/medscale-cross-platform/{swift,android,flutter,react-native}",
    code: `// Swift / Kotlin / Flutter / React Native share deterministic JSON contracts
// and quantized ONNX INT8 bundles (~70 MB) with CoreML / NNAPI support.

import 'package:medscalekit_flutter/medscalekit_flutter.dart';

final bundle = await MedScaleVerifiedBundle.open(
  directory: localBundleDirectory,
  trustPolicy: PortableBundleTrustPolicy.fromJson(myTrustPolicyDocument),
  context: PortableBundleContext(
    now: portableBundleTimestamp(DateTime.now()),
    target: PortableBundleTarget.flutter(platform: 'android', osVersion: '34'),
    sequenceFloors: {'my.bundle.id': lastAcceptedSequence},
  ),
);`,
    note: "Parity test suite verifies identical offsets & redactions across Desktop and Mobile kits.",
  },
];

export const CAPABILITY_DOMAINS: readonly {
  domain: string;
  surfaces: string;
  proof: string;
  status: string;
}[] = [
  { domain: "Local Vault & Encryption", surfaces: "Desktop + CLI", proof: "SQLCipher + AES-GCM + Argon2id + OS keyring", status: "Verified local" },
  { domain: "Default-Denied Network", surfaces: "Desktop + CLI + MCP", proof: "Outbound blocked; explicit operator allowlist + SSRF guard", status: "Verified local" },
  { domain: "Clinical Records & Timeline", surfaces: "Desktop + CLI", proof: "FHIR R4 intake, chronological chart & conflict/gap clarity", status: "Verified synthetic" },
  { domain: "Privacy & De-identification", surfaces: "Desktop + CLI + API + MCP + SDKs", proof: "25 presets incl. HIPAA/GDPR/Saudi PDPL, RTL FSI/PDI & k-anonymity risk", status: "Verified local" },
  { domain: "Model Catalog & Runtimes", surfaces: "Desktop + CLI", proof: "2,266 indexed, 1,477 unique executed checkpoints (1,473 catalog) across 7 families", status: "Executed tested" },
  { domain: "Document & Signal Intake", surfaces: "Desktop + CLI + API", proof: "PDF, OOXML, DICOM PS3.15, Whisper ASR, EDF+/WFDB/HL7-aECG", status: "Verified bounded" },
  { domain: "Evidence & Research OS", surfaces: "Desktop + CLI", proof: "Source offsets, retracted warnings, SQLite SQL & R stage", status: "Verified local" },
  { domain: "MedAgent Governance", surfaces: "Desktop + CLI + MCP", proof: "Injection guard, DAG check, HMAC ConsentReceipt & UNKNOWN stop", status: "Verified local" },
  { domain: "Clinical Skills Studio", surfaces: "Desktop + CLI + Agents", proof: "75 SKILL.md modules across privacy, FHIR, coding & fairness", status: "Verified portable" },
];
