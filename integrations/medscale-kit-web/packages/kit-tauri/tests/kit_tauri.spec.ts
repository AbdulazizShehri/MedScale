import assert from "node:assert/strict";
import test from "node:test";

import {
  MEDSCALE_SPAN_SCHEMA_VERSION,
  MEDSCALE_TAURI_MAX_TEXT_BYTES,
  MedScaleSidecarError,
  MedScaleTauriClient,
  type MedScaleSpan,
} from "../src/client";

function sampleSpan(overrides: Partial<MedScaleSpan> = {}): MedScaleSpan {
  return {
    schema_version: MEDSCALE_SPAN_SCHEMA_VERSION,
    doc_id: "doc-1",
    start: 0,
    end: 5,
    text_hash: `hmac-sha256:${"a".repeat(64)}`,
    entity_type: "PERSON",
    canonical_label: "PERSON",
    policy_label: "DIRECT_IDENTIFIER",
    regulatory_tags: ["HIPAA"],
    score: 0.99,
    detector: "synthetic",
    evidence: {},
    action: "mask",
    replacement: "[PERSON]",
    reversible_id: null,
    section: null,
    metadata: {},
    ...overrides,
  };
}

test("MedScaleTauriClient round-trips ping, deidentify, and shutdown", async () => {
  const calls: string[] = [];
  const client = new MedScaleTauriClient(async <T>(cmd: string): Promise<T> => {
    calls.push(cmd);
    if (cmd === "medscale_sidecar_ping") {
      return { offline: true, protocolVersion: MEDSCALE_SPAN_SCHEMA_VERSION } as T;
    }
    if (cmd === "medscale_sidecar_deidentify") {
      return {
        deidentifiedText: "[PERSON] called back.",
        spans: [sampleSpan()],
      } as T;
    }
    if (cmd === "medscale_sidecar_shutdown") {
      return { shutdown: true } as T;
    }
    throw new Error("unexpected");
  });

  assert.deepEqual(await client.ping(), {
    offline: true,
    protocolVersion: MEDSCALE_SPAN_SCHEMA_VERSION,
  });
  const res = await client.deidentify("Alice called back.", { policy: "hipaa_safe_harbor" });
  assert.equal(res.deidentifiedText, "[PERSON] called back.");
  assert.equal(res.spans.length, 1);
  await client.shutdown();
  assert.deepEqual(calls, [
    "medscale_sidecar_ping",
    "medscale_sidecar_deidentify",
    "medscale_sidecar_shutdown",
  ]);
});

test("MedScaleTauriClient enforces input bounds, span invariants, and value-free errors", async () => {
  const secret = "SyntheticSecret42";
  const client = new MedScaleTauriClient(async <T>(cmd: string): Promise<T> => {
    if (cmd === "medscale_sidecar_deidentify") {
      return {
        deidentifiedText: "ok",
        spans: [sampleSpan({ end: 999 })],
      } as T;
    }
    throw { code: "SIDECAR_TIMEOUT", reason: "deadline_exceeded", detail: secret };
  });

  await assert.rejects(client.deidentify(""), (err: unknown) => err instanceof MedScaleSidecarError && err.code === "INVALID_REQUEST");
  await assert.rejects(
    client.deidentify("a".repeat(MEDSCALE_TAURI_MAX_TEXT_BYTES + 1)),
    (err: unknown) => err instanceof MedScaleSidecarError && err.code === "INVALID_REQUEST",
  );
  await assert.rejects(
    client.deidentify("short note"),
    (err: unknown) => err instanceof MedScaleSidecarError && err.code === "SIDECAR_PROTOCOL",
  );
  await assert.rejects(client.ping(), (err: unknown) => {
    assert.ok(err instanceof MedScaleSidecarError);
    assert.equal(err.code, "SIDECAR_TIMEOUT");
    assert.equal(err.reason, "deadline_exceeded");
    assert.ok(!err.message.includes(secret));
    return true;
  });
});
