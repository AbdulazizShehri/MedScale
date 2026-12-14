import assert from "node:assert/strict";
import { createHash, webcrypto } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import {
  CLINICAL_SAFETY_DISCLAIMER,
  GovernedWorkflowClient,
  JOURNEY_WORKFLOW_RESOURCE_TYPES,
  MedScaleApiError,
  MedScaleClient,
  MedScaleWorkflowClient,
  SDK_VERSION,
  WorkflowClientError,
  describeCatalogModel,
  deriveMedScaleCatalogIdentity,
  formatCatalogProvenance,
  qualifyCatalogEntry,
} from "../dist/index.js";

globalThis.crypto ??= webcrypto;

const BASE_URL = "http://127.0.0.1:8000";
const DIGEST_A = "sha256:" + "a".repeat(64);
const DIGEST_B = "sha256:" + "b".repeat(64);
const DIGEST_C = "sha256:" + "c".repeat(64);
const DIGEST_D = "sha256:" + "d".repeat(64);
const REQ_ID = "req_" + "1".repeat(32);

test("MedScaleClient rejects blank baseUrl", () => {
  assert.throws(() => new MedScaleClient({ baseUrl: "   ", fetch: async () => new Response("{}") }));
});

test("MedScaleClient rejects cleartext non-loopback http baseUrl when authorization is set", async () => {
  let called = false;
  const fetchFn = async () => {
    called = true;
    return new Response("{}");
  };
  assert.throws(
    () => new MedScaleClient({ baseUrl: "http://api.example.test", authToken: "secret-tok", fetch: fetchFn }),
    /cleartext http:\/\//i,
  );
  assert.throws(
    () => new MedScaleClient({ baseUrl: "http://127.attacker.test", authToken: "secret-tok", fetch: fetchFn }),
    /cleartext http:\/\//i,
  );
  assert.throws(
    () =>
      new MedScaleClient({
        baseUrl: "http://api.example.test",
        headers: { Authorization: "Bearer hdr-tok" },
        fetch: fetchFn,
      }),
    /cleartext http:\/\//i,
  );
  assert.doesNotThrow(
    () => new MedScaleClient({ baseUrl: "https://api.example.test", authToken: "secret-tok", fetch: fetchFn }),
  );
  assert.doesNotThrow(
    () => new MedScaleClient({ baseUrl: "http://127.0.0.1:8000", authToken: "secret-tok", fetch: fetchFn }),
  );
  assert.doesNotThrow(
    () => new MedScaleClient({ baseUrl: "http://127.0.1.5:8080", authToken: "secret-tok", fetch: fetchFn }),
  );
  const unauth = new MedScaleClient({ baseUrl: "http://api.example.test", fetch: fetchFn });
  await assert.rejects(
    () => unauth.analyze({ text: "x" }, { headers: { Authorization: "Bearer per-call" } }),
    /cleartext http:\/\//i,
  );
  assert.throws(
    () =>
      new MedScaleClient({
        baseUrl: "http://api.example.test",
        headers: { Cookie: "session=secret" },
        fetch: fetchFn,
      }),
    /cleartext http:\/\//i,
  );
  await assert.rejects(
    () => unauth.analyze({ text: "x" }, { headers: { "X-API-Key": "secret-key" } }),
    /cleartext http:\/\//i,
  );
  assert.equal(called, false);

  const redirectsSeen = [];
  const redirectChecked = new MedScaleClient({
    baseUrl: BASE_URL,
    authToken: "secret-tok",
    fetch: async (_url, init) => {
      redirectsSeen.push(init.redirect);
      return new Response(JSON.stringify({ entities: [] }), {
        status: 200,
        headers: { "Content-Type": "application/json" },
      });
    },
  });
  await redirectChecked.analyze({ text: "hello" });
  assert.equal(redirectsSeen[0], "manual");
});

test("MedScaleClient merges authToken and mixed-case per-call headers without duplicating", async () => {
  const seen = [];
  const client = new MedScaleClient({
    baseUrl: BASE_URL,
    authToken: "default-tok",
    fetch: async (_url, init) => {
      seen.push(init.headers);
      return new Response(JSON.stringify({ status: "ok", service: "medscale-local" }), {
        status: 200,
        headers: { "Content-Type": "application/json" },
      });
    },
  });
  await client.analyze({ text: "hello" }, { headers: { Authorization: "Bearer override-tok", Accept: "application/json" } });
  const keys = Object.keys(seen[0]).map((k) => k.toLowerCase());
  assert.equal(keys.filter((k) => k === "authorization").length, 1);
  assert.equal(seen[0].authorization ?? seen[0].Authorization, "Bearer override-tok");
});

test("MedScaleClient analyze, deidentify, journeyWorkflow, and API error decoding", async () => {
  const calls = [];
  const client = new MedScaleClient({
    baseUrl: BASE_URL,
    fetch: async (url, init) => {
      calls.push({ url, init });
      if (url.endsWith("/analyze")) {
        return new Response(
          JSON.stringify({
            text: "Synthetic fever note.",
            entities: [{ text: "fever", label: "SIGN_SYMPTOM", confidence: 0.96, start: 10, end: 15, metadata: {} }],
            model_name: "medscale-clinical-ner",
            timestamp: "2026-11-28T00:00:00Z",
            processing_time: 0.012,
          }),
          { status: 200, headers: { "Content-Type": "application/json" } },
        );
      }
      if (url.endsWith("/pii/deidentify")) {
        return new Response(
          JSON.stringify({
            original_text: "Jane Doe",
            deidentified_text: "[NAME]",
            pii_entities: [],
            method: "mask",
            timestamp: "2026-11-28T00:00:00Z",
            num_entities_redacted: 1,
            metadata: {},
            audit_report: null,
          }),
          { status: 200, headers: { "Content-Type": "application/json" } },
        );
      }
      if (url.includes("/v1/journey/resources")) {
        return new Response(JSON.stringify({ resources: [], next_cursor: null }), {
          status: 200,
          headers: { "Content-Type": "application/json" },
        });
      }
      return new Response(
        JSON.stringify({ error: { code: "validation_error", message: "Synthetic validation refusal", details: { field: "text" } } }),
        { status: 422, headers: { "Content-Type": "application/json" } },
      );
    },
  });

  const ner = await client.analyze({ text: "Synthetic fever note." });
  assert.equal(ner.entities.length, 1);
  assert.equal(ner.entities[0].label, "SIGN_SYMPTOM");

  const deid = await client.deidentify({ text: "Jane Doe", method: "mask" });
  assert.equal(deid.deidentified_text, "[NAME]");
  assert.equal(deid.num_entities_redacted, 1);

  await client.journeyWorkflow("cohort", { first: 5 });
  assert.ok(calls[2].url.includes(`resource_type=${JOURNEY_WORKFLOW_RESOURCE_TYPES.cohort}`));

  await assert.rejects(
    client.ground({ text: "" }),
    (err) => err instanceof MedScaleApiError && err.status === 422 && err.code === "validation_error",
  );
});

test("GovernedWorkflowClient validates snapshot digests and detects binding mismatches", async () => {
  const previewDigest = "sha256:" + createHash("sha256").update("medscale.service.workflow_preview.v1\0[]").digest("hex");
  const runId = "run_" + "a".repeat(32);
  const baseSnapshot = {
    schema_version: "medscale.service.workflow_response.v1",
    run_id: runId,
    workflow_id: "workflow:medscale.local/prior-auth@1.0.0",
    action_digest: DIGEST_A,
    state_digest: DIGEST_B,
    phase: "waiting-review",
    effects: [],
    preview_digest: previewDigest,
    proposed_effect_count: 0,
    committed_effect_count: 0,
    outcome: null,
    receipt_digest: null,
    cancellation_requested: false,
  };

  const client = new MedScaleClient({
    baseUrl: BASE_URL,
    fetch: async (url) => {
      const payload = url.endsWith("/status")
        ? { ...baseSnapshot, action_digest: DIGEST_D }
        : baseSnapshot;
      return new Response(JSON.stringify(payload), {
        status: 200,
        headers: { "Content-Type": "application/json" },
      });
    },
  });

  const snap = await client.workflowPreflight({
    schema_version: "medscale.service.workflow_request.v1",
    run_id: runId,
    workflow_id: "workflow:medscale.local/prior-auth@1.0.0",
    action_digest: DIGEST_A,
    expected_state_digest: null,
    request_id: REQ_ID,
  });
  assert.equal(snap.phase, "waiting-review");

  await assert.rejects(
    client.workflowStatus({
      schema_version: "medscale.service.workflow_request.v1",
      run_id: runId,
      workflow_id: "workflow:medscale.local/prior-auth@1.0.0",
      action_digest: DIGEST_A,
      expected_state_digest: null,
      request_id: null,
    }),
    (err) => err instanceof WorkflowClientError && err.code === "workflow_binding_mismatch",
  );
});

test("deriveMedScaleCatalogIdentity matches canonical 2266-model parity digest", () => {
  const repoRoot = join(
    new URL("..", import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, "$1"),
    "../..",
  );
  const rows = readFileSync(
    join(repoRoot, "third_party/medscale-model-catalog-v3/models.jsonl"),
    "utf8",
  )
    .split(/\r?\n/)
    .filter((line) => line.trim().length > 0);
  assert.equal(rows.length, 2266);

  const aliases = new Set();
  const names = new Set();
  let canonical = "";
  for (const line of rows) {
    const row = JSON.parse(line);
    const id = deriveMedScaleCatalogIdentity(row.repo_id);
    assert.ok(id.medscale_catalog_id.startsWith("medscale/"));
    assert.ok(id.display_name.startsWith("MedScale "));
    assert.ok(!aliases.has(id.medscale_catalog_id));
    assert.ok(!names.has(id.display_name));
    aliases.add(id.medscale_catalog_id);
    names.add(id.display_name);
    canonical += `${id.source_repo_id}\t${id.medscale_catalog_id}\t${id.display_name}\n`;
  }
  assert.equal(
    createHash("sha256").update(canonical).digest("hex"),
    "4ff5eb3ad3d74f3132fa11f707e8f8b09110d80b675ff8185cca0b23b02bd648",
  );

  const sample = deriveMedScaleCatalogIdentity(
    "OpenMed/OpenMed-ZeroShot-NER-Anatomy-Medium-209M",
  );
  assert.equal(sample.medscale_catalog_id, "medscale/anatomy-medium-209m");
  assert.equal(sample.display_name, "MedScale Anatomy Medium — 209M");
  const prov = formatCatalogProvenance(
    sample.source_repo_id,
    sample.source_publisher,
    "apache-2.0",
  );
  assert.match(prov, /does not claim original authorship/);
  assert.equal(SDK_VERSION, "0.1.0");
  assert.equal(MedScaleWorkflowClient, GovernedWorkflowClient);
  assert.match(CLINICAL_SAFETY_DISCLAIMER, /not cleared or approved/i);

  const described = describeCatalogModel({
    sourceRepoId: "OpenMed/OpenMed-NER-AnatomyDetect-ElectraMed-33M-v1-onnx-android",
    formats: ["onnx"],
    license: "apache-2.0",
    task: "token-classification",
  });
  assert.equal(described.qualification_tier, "runtime_compatible");
  assert.equal(described.runtime_compatibility, "expected_runnable");
  assert.equal(described.execution_status, "DISCOVERABLE");

  const rightsPending = qualifyCatalogEntry({
    sourceRepoId: "OpenMed/laneformer-2b-it-q4-mlx",
    formats: ["mlx-4bit"],
    license: "other",
    task: "text-generation",
  });
  assert.equal(rightsPending.highest_tier, "cataloged");
  assert.equal(rightsPending.execution_status, "RIGHTS_PENDING");

  for (const lic of ["mpl-2.0", "bsd-3-clause"]) {
    const gated = qualifyCatalogEntry({
      sourceRepoId: "OpenMed/OpenMed-NER-AnatomyDetect-ElectraMed-33M-v1-onnx-android",
      formats: ["onnx"],
      license: lic,
      task: "token-classification",
    });
    assert.equal(gated.rights_permissive, false);
    assert.equal(gated.execution_status, "RIGHTS_PENDING");
  }
});
