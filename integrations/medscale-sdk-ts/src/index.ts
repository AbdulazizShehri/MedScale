// SPDX-License-Identifier: Apache-2.0
// Adapted from maziyarpanahi/openmed@5b79cae5 (clients/typescript/src/index.ts); renamed to @medscale/sdk / MedScale*.

import { GovernedWorkflowClient, type WorkflowSnapshot, type WorkflowReadOptions, type WorkflowMutationOptions, type WorkflowPollOptions } from "./workflow-client.js";
export { GovernedWorkflowClient, MedScaleWorkflowClient, WorkflowClientError, parseWorkflowResponse, type WorkflowSnapshot, type WorkflowEffect, type WorkflowOutcome, type WorkflowPhase, type WorkflowReadOptions, type WorkflowMutationOptions, type WorkflowPollOptions, type WorkflowMutationOutcome } from "./workflow-client.js";
export {
  describeCatalogModel,
  deriveMedScaleCatalogIdentity,
  formatCatalogProvenance,
  qualifyCatalogEntry,
  type CatalogModelSummary,
  type CatalogQualificationPosture,
  type CatalogQualificationTier,
  type MedScaleCatalogIdentity,
} from "./catalog-identity.js";

export const SDK_VERSION = "0.1.0" as const;

export const CLINICAL_SAFETY_DISCLAIMER =
  "Assistive decision support and NLP utilities for clinician or research review only. Not cleared or approved for autonomous diagnosis, treatment decisions, or production clinical deployment; use synthetic or authorized non-identifiable inputs." as const;

import {
  JOURNEY_WORKFLOW_RESOURCE_TYPES,
  type JourneyResourcePage,
  type JourneyResourceQuery,
  type JourneyResourceState,
  type JourneyResourceType,
  type JourneyWorkflowName,
  type JourneyWorkflowQuery,
} from "./journey-workflows.generated.js";

export {
  JOURNEY_WORKFLOW_RESOURCE_TYPES,
  type JourneyResourcePage,
  type JourneyResourceQuery,
  type JourneyResourceState,
  type JourneyResourceType,
  type JourneyWorkflowName,
  type JourneyWorkflowQuery,
} from "./journey-workflows.generated.js";

export type JsonObject = Record<string, unknown>;

export type FetchLike = (
  input: string,
  init?: RequestInit,
) => Promise<Response>;

export type KeepAliveValue = number | string;

export type AggregationStrategy = "simple" | "first" | "average" | "max";

export type PIILanguage =
  | "am"
  | "as"
  | "bn"
  | "en"
  | "fr"
  | "de"
  | "it"
  | "es"
  | "nl"
  | "hi"
  | "gu"
  | "kn"
  | "ml"
  | "mr"
  | "ne"
  | "or"
  | "pl"
  | "pa"
  | "si"
  | "ta"
  | "te"
  | "ur"
  | "pt"
  | "ar"
  | "fa"
  | "he"
  | "ja"
  | "tr"
  | "id"
  | "th"
  | "ko"
  | "ro"
  | "ru"
  | "sv"
  | "da"
  | "no"
  | "sw"
  | "zu"
  | "xh"
  | "zh"
  | "uk"
  | "cs"
  | "el"
  | "vi";

export type DeidentificationMethod =
  | "mask"
  | "remove"
  | "replace"
  | "hash"
  | "shift_dates";

export interface MedScaleClientOptions {
  baseUrl: string;
  fetch?: FetchLike;
  /** Optional Bearer token sent via Authorization header on every request. */
  authToken?: string;
  /** Additional default headers merged into every request. */
  headers?: Record<string, string>;
}

export interface RequestOptions {
  signal?: AbortSignal;
  headers?: Record<string, string>;
}

export interface SkillsExecuteRequest {
  operation?: string;
  pack?: string;
  slug?: string;
  text?: string;
  policy_name?: string;
  policy?: string;
  [key: string]: unknown;
}

export type SkillsListResponse = JsonObject;
export type SkillsExecuteResponse = JsonObject;

export interface AgentGovernRequest {
  operation: string;
  [key: string]: unknown;
}

export type AgentGovernResponse = JsonObject;

export interface AnalyzeRequest {
  text: string;
  model_name?: string;
  confidence_threshold?: number | null;
  group_entities?: boolean;
  aggregation_strategy?: AggregationStrategy | null;
  sentence_detection?: boolean;
  sentence_language?: string;
  sentence_clean?: boolean;
  use_fast_tokenizer?: boolean;
  keep_alive?: KeepAliveValue | null;
}

export interface GroundRequest {
  entities?: JsonObject[] | null;
  offline?: boolean;
  source_language?: string;
  systems?: string[];
  text?: string | null;
  top_k?: number;
}

/** Opaque HTTP reference. Custody and approval authority remain server-owned. */
export type JSONObject = Record<string, unknown>;

export interface GovernedWorkflowReference {
  schema_version: "medscale.service.workflow_request.v1";
  run_id: string;
  workflow_id: string;
  action_digest: string;
  expected_state_digest: string | null;
  request_id: string | null;
}

export interface GovernedWorkflowMutation extends GovernedWorkflowReference {
  expected_state_digest: string;
  request_id: string;
}

/** Existing consumed receipt metadata; declaring this type grants no authority. */
export interface GovernedWorkflowReceipt {
  schema_version: "medscale.agent.approval_receipt.v2";
  action_digest: string;
  token_digest: string;
  code: "approved";
}

export interface GovernedWorkflowReview extends GovernedWorkflowMutation {
  receipt: GovernedWorkflowReceipt;
}

export interface PIIExtractRequest {
  text: string;
  model_name?: string;
  confidence_threshold?: number;
  use_smart_merging?: boolean;
  lang?: PIILanguage;
  normalize_accents?: boolean | null;
  keep_alive?: KeepAliveValue | null;
}

export interface PIIExtractStreamRequest extends PIIExtractRequest {
  chunk_size?: number;
  window_chars?: number;
  tokenizer_context_chars?: number;
  max_entity_chars?: number;
  include_text?: boolean;
}

export interface PIIDeidentifyRequest {
  text: string;
  method?: DeidentificationMethod;
  model_name?: string;
  confidence_threshold?: number;
  keep_year?: boolean;
  shift_dates?: boolean | null;
  date_shift_days?: number | null;
  keep_mapping?: boolean;
  policy?: string | null;
  use_smart_merging?: boolean;
  use_safety_sweep?: boolean;
  lang?: PIILanguage;
  normalize_accents?: boolean | null;
  keep_alive?: KeepAliveValue | null;
}

export interface PIIDeidentifyStreamRequest extends PIIDeidentifyRequest {
  chunk_size?: number;
}

export interface PrivacyGatewayRequest {
  text: string;
  model_name?: string;
  confidence_threshold?: number;
  detector_confidence_floor?: number;
  policy?: string;
  disallowed_entity_categories?: string[];
  use_smart_merging?: boolean;
  lang?: PIILanguage;
  normalize_accents?: boolean | null;
  keep_alive?: KeepAliveValue | null;
}

export type DecisionMode =
  | "fixed_choice"
  | "boolean_choice"
  | "ordered_preference"
  | "scalar_score"
  | "multi_label"
  | "question_set";

export type DecisionState =
  | "success"
  | "abstained"
  | "partial"
  | "unknown"
  | "conflict"
  | "unsupported"
  | "denied"
  | "failure";

export type DecisionQuestionMode = Exclude<DecisionMode, "question_set">;

/** Decision contract versions this client reads and writes. */
export type DecisionSchemaVersion = "1.0.0" | "1.1.0" | "1.2.0";

export interface DecisionQuestion {
  question_id: string;
  mode: DecisionQuestionMode;
  options?: string[];
  option_descriptions?: (string | null)[];
  instructions?: string | null;
  levels?: string[];
}

/** Protected inline media. Never log the encoded payload. */
export interface DecisionMedia {
  media_type: "image/png" | "image/jpeg" | "video/mp4" | "audio/wav";
  byte_size: number;
  sha256: string;
  data: string;
}

export interface SystemOneRequest {
  state: string | Record<string, unknown> | unknown[];
  questions: Record<string, Record<string, unknown>>;
}

export interface FixedOptionDecisionRequest {
  mode: DecisionMode;
  input_text: string;
  options?: string[];
  namespace?: string;
  purpose?: string;
  calibration_id?: string;
  timeout_ms?: number;
  schema_version?: DecisionSchemaVersion;
  compatibility_policy?: "same_major";
  question_id?: string;
  instructions?: string | null;
  option_descriptions?: (string | null)[];
  levels?: string[];
  questions?: DecisionQuestion[];
  media?: DecisionMedia[];
  input_format?: "text" | "json";
  max_input_chars?: number;
}

export interface DecisionOptionScore {
  index: number;
  option: string;
  score: number;
}

export interface DecisionLevelScore {
  index: number;
  level: string;
  score: number;
}

export interface DecisionQuestionResult {
  question_id: string;
  mode: DecisionQuestionMode;
  state: DecisionState;
  code: string | null;
  option_scores: DecisionOptionScore[];
  choice: string | null;
  choices: string[];
  ranking: string[];
  scalar_score: number | null;
  confidence: number | null;
  margin: number | null;
  level_scores: DecisionLevelScore[];
  expected_level: number | null;
  warnings: string[];
  review: { required: true; reasons: string[] };
}

export interface FixedOptionDecisionResult {
  mode: DecisionMode;
  state: DecisionState;
  code: string | null;
  option_scores: DecisionOptionScore[];
  choice: string | null;
  choices: string[];
  ranking: string[];
  scalar_score: number | null;
  confidence: number | null;
  margin: number | null;
  level_scores?: DecisionLevelScore[];
  expected_level?: number | null;
  questions?: DecisionQuestionResult[];
  calibration: JsonObject;
  backend: JsonObject;
  access: JsonObject;
  warnings: string[];
  review: { required: true; reasons: string[] };
  advisory: string;
  autonomous_action: false;
  schema_version: DecisionSchemaVersion;
  compatibility_policy: "same_major";
  extensions: JsonObject;
}

/** One question of an OpenAI-compatible Decisions body. */
export type OpenAIDecisionsQuestion =
  | { type: "predicate"; name: string; instructions?: string | null }
  | {
      type: "choice";
      name: string;
      instructions?: string | null;
      choices: { value: string; description?: string | null }[];
    }
  | {
      type: "score";
      name: string;
      instructions?: string | null;
      levels: { label: string }[];
    };

/**
 * Text-only OpenAI-compatible Decisions body for POST /v1/decisions.
 * `model` must name the model the service decides with.
 */
export interface OpenAIDecisionsRequest {
  model: string;
  input: string;
  questions: OpenAIDecisionsQuestion[];
}

/** Non-success questions carry their MedScale state and code. */
export interface OpenAIDecisionsOutcome {
  state?: Exclude<DecisionState, "success">;
  code?: string | null;
}

export type OpenAIDecisionsAnswer =
  | ({ type: "predicate"; name: string; probability: number | null } &
      OpenAIDecisionsOutcome)
  | ({
      type: "choice";
      name: string;
      choice: string | null;
      confidence: number | null;
      probabilities?: { value: string; probability: number }[];
    } & OpenAIDecisionsOutcome)
  | ({
      type: "score";
      name: string;
      score: number | null;
      confidence: number | null;
      probabilities?: { label: string; value: number; probability: number }[];
    } & OpenAIDecisionsOutcome);

/** Review requirement, advisory and provenance of the underlying result. */
export interface OpenAIDecisionsReview {
  state: DecisionState;
  code: string | null;
  warnings: string[];
  review: { required: true; reasons: string[] };
  advisory: string;
  autonomous_action: false;
  calibration: JsonObject;
  backend: JsonObject;
  access: JsonObject;
  schema_version: DecisionSchemaVersion;
  compatibility_policy: "same_major";
}

export interface OpenAIDecisionsResponse {
  model: string;
  answers: OpenAIDecisionsAnswer[];
  medscale?: OpenAIDecisionsReview;
}

export interface DeidentifyJobDocument {
  text: string;
  id?: string | null;
}

export interface JobWebhookRequest {
  url: string;
  secret: string;
  max_attempts?: number;
  backoff_seconds?: number;
}

export interface DeidentifyJobRequest {
  documents: DeidentifyJobDocument[];
  webhook?: JobWebhookRequest | null;
  method?: DeidentificationMethod;
  model_name?: string;
  confidence_threshold?: number;
  keep_year?: boolean;
  shift_dates?: boolean | null;
  date_shift_days?: number | null;
  keep_mapping?: boolean;
  policy?: string | null;
  use_smart_merging?: boolean;
  use_safety_sweep?: boolean;
  lang?: PIILanguage;
  normalize_accents?: boolean | null;
  keep_alive?: KeepAliveValue | null;
  /** Requested payload retention; may not exceed the service maximum. */
  payload_retention_seconds?: number | null;
}

export interface ModelUnloadRequest {
  model_name?: string | null;
  all?: boolean;
}

export interface SMARTBackendIngestionRequest {
  fhir_base_url: string;
  token_url: string;
  client_id: string;
  private_key_pem: string;
  output_dir: string;
  checkpoint_path?: string | null;
  key_id?: string | null;
  scope?: string;
  export_path?: string;
  max_inflight_downloads?: number;
  poll_interval_seconds?: number;
  request_timeout_seconds?: number;
  policy?: string | null;
  method?: DeidentificationMethod;
  model_name?: string;
  confidence_threshold?: number;
  use_smart_merging?: boolean;
  use_safety_sweep?: boolean;
  lang?: PIILanguage;
  normalize_accents?: boolean | null;
  keep_alive?: KeepAliveValue | null;
}

/** Options for job starts that deduplicate client retries. */
export interface StartJobOptions {
  /**
   * Sent as `Idempotency-Key`. Retrying with the same key and request returns
   * the original job instead of starting another export; reusing the key for
   * a different request fails with `409 idempotency_key_conflict`.
   */
  idempotencyKey?: string;
}

export interface OMOPLoadRequest {
  records_jsonl: string;
  vocabulary_version?: string | null;
  validate_constraints?: boolean;
  completeness_floor?: number | null;
  required_fields?: string[];
}

export interface OMOPRejectedSpan {
  reason: string;
  source_note_hash: string;
  start: number | null;
  end: number | null;
  domain: string | null;
}

export interface OMOPConstraintViolations {
  count: number;
  by_reason: Record<string, number>;
}

export interface OMOPLoadResponse {
  row_counts: Record<string, number>;
  rejection_counts: Record<string, number>;
  rejected_spans: OMOPRejectedSpan[];
  source_note_hashes: string[];
  constraint_violations?: OMOPConstraintViolations;
}

export interface ConceptAncestorRequest {
  ancestor_concept_id: number;
  descendant_concept_id: number;
}

export interface CohortResolveRequest {
  phenotype: JsonObject;
  records_jsonl: string;
  concept_ancestors?: ConceptAncestorRequest[];
  completeness_floor?: number | null;
  required_fields?: string[];
}

export interface ProfileRequest {
  records_jsonl: string;
  completeness_floor?: number;
  required_fields?: string[];
  athena_index?: JsonObject | null;
}

export type ProfileResponse = JsonObject;

export interface CohortEvidencePointer {
  criterion_id: string;
  concept_set_id: string;
  concept_id: number;
  vocabulary: string;
  domain_table: string;
  event_id: number;
  note_id: number;
  note_nlp_id: number;
  source_note_hash: string;
  start: number;
  end: number;
}

export interface CohortResolveResponse {
  schema_version: string;
  advisory: string;
  patient_ids: number[];
  evidence: Array<{
    patient_id: number;
    matches: CohortEvidencePointer[];
  }>;
  provenance: JsonObject;
}

export interface EntityPrediction {
  text: string;
  label: string;
  confidence: number;
  start: number | null;
  end: number | null;
  metadata: JsonObject;
}

export interface PredictionResult {
  text: string;
  entities: EntityPrediction[];
  model_name: string;
  timestamp: string;
  processing_time: number | null;
  metadata?: JsonObject | null;
  /** Returned by `medscale serve` clinical analysis pipeline. */
  sections?: JsonObject[];
}

export interface PIIDeidentifiedEntity extends EntityPrediction {
  entity_type: string;
  redacted_text: string | null;
  canonical_label: string | null;
  sources: string[];
  evidence: JsonObject;
  threshold: number | null;
  action: string | null;
  surrogate: string | null;
  reversible_id?: string;
}

export interface PIIDeidentifyResponse {
  original_text: string;
  deidentified_text: string;
  pii_entities: PIIDeidentifiedEntity[];
  method: string;
  timestamp: string;
  num_entities_redacted: number;
  metadata: JsonObject;
  audit_report: JsonObject | null;
  mapping?: Record<string, string>;
  /** Returned by `medscale serve` privacy de-identification pipeline. */
  redacted_text?: string;
  receipt_verified?: boolean;
}

export interface PrivacyGatewayResponse {
  request_id: string;
  redacted_prompt: string;
  external_response: string;
  reidentified_text: string;
  entity_counts: Record<string, number>;
  placeholder_hashes: string[];
  audit: {
    record_hash: string;
    verified: boolean;
  };
}

export type AnalyzeResponse = PredictionResult;

export type GroundResponse = JsonObject;

export type PIIExtractResponse = PredictionResult;

export type PIIExtractStreamResponse = string;

export type PIIDeidentifyStreamResponse = string;

export interface HealthResponse {
  status: string;
  service: string;
  /** Reported only by the `dev` profile. */
  version?: string;
  /** Reported only by the `dev` profile. */
  profile?: string;
  [key: string]: unknown;
}

export interface ProbeResponse {
  status: string;
  service: string;
  [key: string]: unknown;
}

export type ReadyzResponse = ProbeResponse;

export interface LoadedModelStats {
  models?: number;
  tokenizers?: number;
  pipelines?: number;
  active_requests?: number;
  keep_alive_seconds_remaining?: number | null;
  resident?: boolean;
  [key: string]: unknown;
}

export interface LoadedModelEntry {
  pack_id: string;
  version: string;
  runtime: string;
  content_digest: string;
  [key: string]: unknown;
}

export interface LoadedModelsResponse {
  default_keep_alive_seconds?: number;
  max_resident_models?: number | null;
  max_models?: number;
  count?: number;
  warm_models?: string[];
  models?: Record<string, LoadedModelStats> | LoadedModelEntry[];
  [key: string]: unknown;
}

export interface ModelUnloadResponse {
  unloaded?: boolean;
  model_name?: string;
  released?: Record<string, number>;
  active_requests?: number;
  [key: string]: unknown;
}

export interface SMARTBackendFileResult {
  index: number;
  resource_type: string;
  output_file: string;
  expected_count?: number | null;
  lines_processed: number;
  resources_deidentified: number;
  blank_lines: number;
  error_count: number;
  output_sha256: string;
  resumed: boolean;
}

export interface SMARTBackendIngestionSummary {
  job_id: string;
  status: string;
  files_total: number;
  files_completed: number;
  resources_deidentified: number;
  lines_processed: number;
  error_count: number;
  output_sha256: string;
  max_inflight_downloads_observed: number;
  started_at: number;
  finished_at: number;
  files: SMARTBackendFileResult[];
}

export interface SMARTBackendJobStatus {
  job_id: string;
  status: string;
  created_at: number;
  updated_at: number;
  summary: SMARTBackendIngestionSummary | null;
  error: string | null;
}

export type JobStatus = "queued" | "running" | "done" | "failed" | "cancelled";

/** Keyed, domain-separated digest; values compare only within one key_id. */
export interface KeyedDigest {
  alg: "hmac-sha256";
  key_id: string;
  value: string;
}

/** How the digests in a job record were made; omitted digests are null. */
export type JobDigests =
  | { mode: "keyed"; alg: "hmac-sha256"; key_id: string; reason: null }
  | {
      mode: "omitted";
      alg: null;
      key_id: null;
      reason: "digest_key_unconfigured" | "legacy_digests_removed";
    };

export interface JobDocumentMetadata {
  id: string;
  length: number;
  text_digest: KeyedDigest | null;
}

export interface JobSpan {
  document_id: string;
  start: number;
  end: number;
  label: string;
  text_digest: KeyedDigest | null;
  confidence: number | null;
}

export interface JobWebhookMetadata {
  configured: boolean;
  url_digest: KeyedDigest | null;
  max_attempts: number;
  backoff_seconds: number;
}

export interface JobWebhookAttemptReceipt {
  attempt: number;
  /** Public signing key id; never key material. */
  key_id: string | null;
  signed_at: number | null;
  status_code: number | null;
  error: string | null;
}

export interface JobWebhookDelivery {
  success: boolean;
  attempts: number;
  status_code: number | null;
  /** Value-free code such as "HTTP 500", "timeout" or "transport_error". */
  error: string | null;
  /** Opaque id sent as X-MedScale-Delivery-Id on every retry. */
  delivery_id?: string;
  /** Webhook signature scheme version, such as "v2". */
  signature_version?: string | null;
  attempt_receipts?: JobWebhookAttemptReceipt[];
  /** Opaque reference to the immutable terminal-event payload. */
  payload_ref?: string | null;
}

export interface JobErrorSummary {
  code?: string;
  type: string;
  message: string;
}

export interface JobPayloadRef {
  ref: string;
  schema_version: number;
  state: "retained" | "deleted" | "expired";
  created_at: string;
  expires_at: string;
  digest: string | null;
  reason: string | null;
}

export interface JobPayloads {
  schema_version: number;
  mode: "memory" | "encrypted";
  retention_seconds: number;
  input: JobPayloadRef | null;
  terminal_event: JobPayloadRef | null;
}

export interface JobResponse {
  /** 3 for records that carry keyed digests. */
  schema_version: number;
  id: string;
  status: JobStatus;
  progress_percent: number;
  document_count: number;
  processed_count: number;
  failed_count: number;
  label_histogram: Record<string, number>;
  digests: JobDigests;
  spans: JobSpan[];
  documents: JobDocumentMetadata[];
  error: JobErrorSummary | null;
  webhook: JobWebhookMetadata | null;
  webhook_delivery: JobWebhookDelivery | null;
  payloads?: JobPayloads;
  created_at: string;
  updated_at: string;
  started_at: string | null;
  completed_at: string | null;
  expires_at: string;
  status_url?: string;
}

export interface MedScaleValidationDetail {
  field: string;
  message: string;
  type: string;
}

export interface MedScaleErrorEnvelope {
  error: {
    code: string;
    message: string;
    details: unknown;
  };
}

export class MedScaleApiError extends Error {
  readonly status: number;
  readonly code: string;
  readonly details: unknown;
  readonly envelope: MedScaleErrorEnvelope;
  readonly error: MedScaleErrorEnvelope["error"];

  constructor(status: number, envelope: MedScaleErrorEnvelope) {
    super(envelope.error.message);
    Object.setPrototypeOf(this, new.target.prototype);
    this.name = "MedScaleApiError";
    this.status = status;
    this.code = envelope.error.code;
    this.details = envelope.error.details;
    this.envelope = envelope;
    this.error = envelope.error;
  }
}

function isStrictLoopbackHost(hostname: string): boolean {
  const host = hostname.toLowerCase().replace(/\.$/, "");
  if (host === "localhost" || host === "::1" || host === "[::1]") {
    return true;
  }
  const ipv4Match = /^127\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/.exec(host);
  return ipv4Match !== null && ipv4Match.slice(1).every((oct) => Number(oct) <= 255);
}

function assertTransportAllowsCredentials(urlString: string, headers: Headers): void {
  const hasSensitiveCredential =
    headers.has("authorization") ||
    headers.has("cookie") ||
    headers.has("x-api-key") ||
    headers.has("proxy-authorization");
  if (!hasSensitiveCredential) {
    return;
  }
  let parsedUrl: URL;
  try {
    parsedUrl = new URL(urlString);
  } catch {
    throw new Error("MedScaleClient requires a valid URL when credentials are configured.");
  }
  if (parsedUrl.protocol === "http:" && !isStrictLoopbackHost(parsedUrl.hostname)) {
    throw new Error(
      "MedScaleClient refuses to send bearer credentials, API keys, or cookies over cleartext http:// for non-loopback hosts; use https://.",
    );
  }
}

export class MedScaleClient {
  private readonly baseUrl: string;
  private readonly fetchImpl: FetchLike;
  private readonly defaultHeaders: Headers;
  private readonly workflows: GovernedWorkflowClient;

  constructor(options: MedScaleClientOptions) {
    const baseUrl = options.baseUrl.trim().replace(/\/+$/, "");
    if (!baseUrl) {
      throw new Error("MedScaleClient requires a non-empty baseUrl.");
    }

    const fetchImpl = options.fetch ?? globalThis.fetch;
    if (typeof fetchImpl !== "function") {
      throw new Error("MedScaleClient requires a fetch implementation.");
    }

    const defaultHeaders = new Headers(options.headers);
    const token = options.authToken?.trim();
    if (token && !defaultHeaders.has("authorization")) {
      defaultHeaders.set("authorization", `Bearer ${token}`);
    }
    assertTransportAllowsCredentials(baseUrl, defaultHeaders);

    this.baseUrl = baseUrl;
    const rawFetch = options.fetch ?? (fetchImpl.bind(globalThis) as FetchLike);
    this.defaultHeaders = defaultHeaders;
    this.fetchImpl = (input: string, init?: RequestInit) => {
      const merged = new Headers(this.defaultHeaders);
      const override = new Headers(init?.headers);
      override.forEach((value, key) => merged.set(key, value));
      assertTransportAllowsCredentials(input, merged);
      return rawFetch(input, {
        ...init,
        redirect: init?.redirect ?? "manual",
        headers: headersToRecord(merged),
      });
    };
    this.workflows = new GovernedWorkflowClient(this.baseUrl, this.fetchImpl);
  }

  async analyze(request: AnalyzeRequest, options?: RequestOptions): Promise<AnalyzeResponse> {
    return this.post("/analyze", request, options?.headers, options?.signal);
  }

  async ground(request: GroundRequest): Promise<GroundResponse> {
    return this.post("/ground", request);
  }

  async workflowPreflight(request: GovernedWorkflowReference, options?: WorkflowReadOptions): Promise<WorkflowSnapshot> {
    return this.workflows.read("/v1/workflows/preflight", request, options);
  }

  async workflowPreview(request: GovernedWorkflowReference, options?: WorkflowReadOptions): Promise<WorkflowSnapshot> {
    return this.workflows.read("/v1/workflows/preview", request, options);
  }

  async workflowStatus(request: GovernedWorkflowReference, options?: WorkflowReadOptions): Promise<WorkflowSnapshot> {
    return this.workflows.read("/v1/workflows/status", request, options);
  }

  async workflowSubmitReceipt(request: GovernedWorkflowReview, options?: WorkflowMutationOptions): Promise<WorkflowSnapshot> {
    return this.workflows.mutate("/v1/workflows/review-receipts", request, options);
  }

  async workflowCancel(request: GovernedWorkflowMutation, options?: WorkflowMutationOptions): Promise<WorkflowSnapshot> {
    return this.workflows.mutate("/v1/workflows/cancel", request, options);
  }

  async pollWorkflow(request: GovernedWorkflowReference, options?: WorkflowPollOptions): Promise<WorkflowSnapshot> {
    return this.workflows.poll(request, options);
  }

  async brief(request: BriefRequest): Promise<BriefResponse> {
    return this.post("/brief", request);
  }

  async extractPii(request: PIIExtractRequest): Promise<PIIExtractResponse> {
    return this.post("/pii/extract", request);
  }

  async extractPiiStream(
    request: PIIExtractStreamRequest,
  ): Promise<PIIExtractStreamResponse> {
    return this.postNDJSON("/pii/extract/stream", request);
  }

  async deidentify(
    request: PIIDeidentifyRequest,
    options?: RequestOptions,
  ): Promise<PIIDeidentifyResponse> {
    return this.post("/pii/deidentify", request, options?.headers, options?.signal);
  }

  async skills(options?: RequestOptions): Promise<SkillsListResponse> {
    return this.get("/v1/skills", options);
  }

  async executeSkill(
    request: SkillsExecuteRequest,
    options?: RequestOptions,
  ): Promise<SkillsExecuteResponse> {
    return this.post("/v1/skills/execute", request, options?.headers, options?.signal);
  }

  async governAgent(
    request: AgentGovernRequest,
    options?: RequestOptions,
  ): Promise<AgentGovernResponse> {
    return this.post("/v1/agent/govern", request, options?.headers, options?.signal);
  }

  async deidentifyStream(
    request: PIIDeidentifyStreamRequest,
  ): Promise<PIIDeidentifyStreamResponse> {
    return this.postNDJSON("/pii/deidentify/stream", request);
  }

  async privacyGateway(
    request: PrivacyGatewayRequest,
  ): Promise<PrivacyGatewayResponse> {
    return this.post("/privacy-gateway/complete", request);
  }

  async systemOne(request: SystemOneRequest): Promise<{decision_id: string; model: string; answers: Record<string, unknown>}> {
    return this.post("/v1/systemone", request);
  }

  async decision(
    request: FixedOptionDecisionRequest,
  ): Promise<FixedOptionDecisionResult> {
    return this.post("/v1/decisions", request);
  }

  /** Send an OpenAI-compatible Decisions body; the answer has the same shape. */
  async openaiDecisions(
    request: OpenAIDecisionsRequest,
  ): Promise<OpenAIDecisionsResponse> {
    return this.post("/v1/decisions", request);
  }

  async health(): Promise<HealthResponse> {
    return this.get("/health");
  }

  async livez(): Promise<ProbeResponse> {
    return this.get("/livez");
  }

  async readyz(): Promise<ReadyzResponse> {
    return this.get("/readyz");
  }

  async loadedModels(): Promise<LoadedModelsResponse> {
    return this.get("/models/loaded");
  }

  async journeyResources(
    query: JourneyResourceQuery,
  ): Promise<JourneyResourcePage> {
    const path = "/v1/journey/resources";
    const parameters = new URLSearchParams({
      resource_type: query.resource_type,
      namespace: query.namespace ?? "default",
      purpose: query.purpose ?? "care_review",
      role: query.role ?? "clinician",
      consent_state: query.consent_state ?? "active",
      export_policy: query.export_policy ?? "metadata_only",
      first: String(query.first ?? 20),
    });
    if (query.attributes?.length) {
      parameters.set("attributes", query.attributes.join(","));
    }
    if (query.after) {
      parameters.set("after", query.after);
    }
    if (query.fields?.length) {
      parameters.set("fields", query.fields.join(","));
    }
    return this.get(`${path}?${parameters.toString()}`);
  }

  async journeyWorkflow(
    workflow: JourneyWorkflowName,
    query: JourneyWorkflowQuery = {},
  ): Promise<JourneyResourcePage> {
    return this.journeyResources({
      ...query,
      resource_type: JOURNEY_WORKFLOW_RESOURCE_TYPES[workflow],
    });
  }

  async journey(query: JourneyWorkflowQuery = {}): Promise<JourneyResourcePage> {
    return this.journeyWorkflow("journey", query);
  }

  async cohort(query: JourneyWorkflowQuery = {}): Promise<JourneyResourcePage> {
    return this.journeyWorkflow("cohort", query);
  }

  async dataset(query: JourneyWorkflowQuery = {}): Promise<JourneyResourcePage> {
    return this.journeyWorkflow("dataset", query);
  }

  async registry(query: JourneyWorkflowQuery = {}): Promise<JourneyResourcePage> {
    return this.journeyWorkflow("registry", query);
  }

  async measure(query: JourneyWorkflowQuery = {}): Promise<JourneyResourcePage> {
    return this.journeyWorkflow("measure", query);
  }

  async trialReview(
    query: JourneyWorkflowQuery = {},
  ): Promise<JourneyResourcePage> {
    return this.journeyWorkflow("trial_review", query);
  }

  async unloadModels(
    request: ModelUnloadRequest,
  ): Promise<ModelUnloadResponse> {
    return this.post("/models/unload", request);
  }

  async loadOmop(request: OMOPLoadRequest): Promise<OMOPLoadResponse> {
    return this.post("/omop/load", request);
  }

  async profile(request: ProfileRequest): Promise<ProfileResponse> {
    return this.post("/profile", request);
  }

  async resolveCohort(
    request: CohortResolveRequest,
  ): Promise<CohortResolveResponse> {
    return this.post("/cohort/resolve", request);
  }

  async startSmartBackendIngestion(
    request: SMARTBackendIngestionRequest,
    options: StartJobOptions = {},
  ): Promise<SMARTBackendJobStatus> {
    return this.post(
      "/fhir/smart-backend/ingestions",
      request,
      idempotencyHeaders(options.idempotencyKey),
    );
  }

  async smartBackendIngestionStatus(
    jobId: string,
  ): Promise<SMARTBackendJobStatus> {
    return this.get(
      smartBackendJobPath("/fhir/smart-backend/ingestions/{job_id}", jobId),
    );
  }

  async smartBackendIngestionSummary(
    jobId: string,
  ): Promise<SMARTBackendIngestionSummary> {
    return this.get(
      smartBackendJobPath(
        "/fhir/smart-backend/ingestions/{job_id}/summary",
        jobId,
      ),
    );
  }

  async createJob(request: DeidentifyJobRequest): Promise<JobResponse> {
    return this.post("/jobs", request);
  }

  async getJob(jobId: string): Promise<JobResponse> {
    const pathTemplate = "/jobs/{job_id}";
    return this.get(pathTemplate.replace("{job_id}", encodeURIComponent(jobId)));
  }

  private async get<T>(path: string, options?: RequestOptions): Promise<T> {
    return this.request<T>(path, {
      method: "GET",
      headers: options?.headers,
      signal: options?.signal,
    });
  }

  private async post<T>(
    path: string,
    body: unknown,
    headers: Record<string, string> = {},
    signal?: AbortSignal,
  ): Promise<T> {
    const postHeaders = new Headers(headers);
    if (!postHeaders.has("content-type")) {
      postHeaders.set("content-type", "application/json");
    }
    return this.request<T>(path, {
      method: "POST",
      headers: headersToRecord(postHeaders),
      body: JSON.stringify(body),
      signal,
    });
  }

  private async postNDJSON(path: string, body: unknown): Promise<string> {
    const response = await this.fetchImpl(this.url(path), {
      method: "POST",
      headers: {
        accept: "application/x-ndjson",
        "content-type": "application/json",
      },
      body: JSON.stringify(body),
    });
    const text = await response.text();

    if (!response.ok) {
      throw new MedScaleApiError(
        response.status,
        toMedScaleErrorEnvelope(parsePayloadText(text), response.status),
      );
    }
    if (!isNDJSONContentType(response.headers.get("content-type"))) {
      throw new Error(`MedScale stream ${path} returned a non-NDJSON response.`);
    }
    return text;
  }

  private async request<T>(path: string, init: RequestInit): Promise<T> {
    const merged = new Headers(init.headers);
    if (!merged.has("accept")) {
      merged.set("accept", "application/json");
    }
    const response = await this.fetchImpl(this.url(path), {
      ...init,
      headers: headersToRecord(merged),
    });
    const payload = await readPayload(response);

    if (!response.ok) {
      throw new MedScaleApiError(
        response.status,
        toMedScaleErrorEnvelope(payload, response.status),
      );
    }

    return payload as T;
  }

  private url(path: string): string {
    return `${this.baseUrl}${path.startsWith("/") ? path : `/${path}`}`;
  }
}

function headersToRecord(headers?: HeadersInit): Record<string, string> {
  if (!headers) {
    return {};
  }

  if (typeof Headers !== "undefined" && headers instanceof Headers) {
    const result: Record<string, string> = {};
    headers.forEach((value, key) => {
      result[key] = value;
    });
    return result;
  }

  if (Array.isArray(headers)) {
    return Object.fromEntries(headers);
  }

  return { ...(headers as Record<string, string>) };
}

function idempotencyHeaders(key: string | undefined): Record<string, string> {
  return key === undefined ? {} : { "idempotency-key": key };
}

function smartBackendJobPath(template: string, jobId: string): string {
  return template.replace("{job_id}", encodeURIComponent(jobId));
}

async function readPayload(response: Response): Promise<unknown> {
  const text = await response.text();
  return parsePayloadText(text);
}

function parsePayloadText(text: string): unknown {
  if (!text) {
    return null;
  }

  try {
    return JSON.parse(text) as unknown;
  } catch {
    return text;
  }
}

function isNDJSONContentType(contentType: string | null): boolean {
  if (!contentType) {
    return false;
  }
  const mediaType = contentType.split(";", 1)[0]?.trim().toLowerCase();
  return (
    mediaType === "application/x-ndjson" ||
    mediaType === "application/ndjson"
  );
}

function toMedScaleErrorEnvelope(
  payload: unknown,
  status: number,
): MedScaleErrorEnvelope {
  if (isRecord(payload) && isRecord(payload.error)) {
    const code = payload.error.code;
    const message = payload.error.message;

    if (typeof code === "string" && typeof message === "string") {
      return {
        error: {
          code,
          message,
          details:
            "details" in payload.error ? payload.error.details : null,
        },
      };
    }
  }

  return {
    error: {
      code: "http_error",
      message: `Request failed with status ${status}`,
      details: payload ?? null,
    },
  };
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

export interface BriefRequest {
  text: string;
  model?: "mlx" | "extractive" | "maple" | "maple-preview";
  profile?: "bhc" | "brief_hospital_course" | "clinical_handoff" | "discharge_summary" | "problem_oriented";
  review_id?: string | null;
}

/** Protected application response; do not log summary text. */
export interface BriefResponse {
  schema_version: 1;
  status: "needs_review" | "refused";
  summary: string;
  refusal_reason: string | null;
  summary_digest: string;
  summary_characters: number;
  digest: string;
  stages: string[];
  citations: Record<string, unknown>[];
  verdicts: Record<string, unknown>[];
  metrics: Record<string, unknown>;
  envelope: Record<string, unknown>;
  review_packet: Record<string, unknown>;
  provenance: Record<string, unknown>;
  profile_digest: string | null;
  backend_id: string | null;
}
