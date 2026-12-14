// SPDX-License-Identifier: Apache-2.0
import test from "node:test";
import assert from "node:assert/strict";

import {
  CLINICAL_SAFETY_DISCLAIMER,
  KIT_PARITY_PROFILE,
  KIT_PARITY_PROFILE_VERSION,
  MedScaleKitBridgeError,
  MedScaleKitParityError,
  analyzeText,
  deidentify,
  extractPii,
  getMedScaleKitNativeModuleSource,
  loadModel,
  serializeKitParityResult,
  setMedScaleKitNativeModuleForTests,
  toKitParityResult,
  type MedScaleKitNativeModule,
} from "../src/index.ts";

function installMockNativeModule(overrides: Partial<MedScaleKitNativeModule> = {}) {
  const calls: Array<{ method: string; args: unknown[] }> = [];
  const mod: MedScaleKitNativeModule = {
    async loadModel(source) {
      calls.push({ method: "loadModel", args: [source] });
      return {
        cacheKey: source.cacheKey,
        modelPath: source.modelPath,
        backend: source.backend,
        platform: source.backend === "onnx" ? "android" : "ios",
        loaded: true,
      };
    },
    async analyzeText(text, options) {
      calls.push({ method: "analyzeText", args: [text, options] });
      return [
        {
          doc_id: options?.docId ?? "document",
          start: 0,
          end: 10,
          entity_type: "CONDITION",
          canonical_label: "CONDITION",
          action: "keep",
          score: 0.94,
          text_hash: `sha256:${"a".repeat(64)}`,
        },
      ];
    },
    async extractPii(text, options) {
      calls.push({ method: "extractPii", args: [text, options] });
      return {
        spans: [
          {
            start: 11,
            end: 22,
            entity_type: "EMAIL",
            canonical_label: "EMAIL",
            action: "redact",
            replacement: "[EMAIL]",
            score: 0.98,
            text_hash: `hmac-sha256:${"b".repeat(64)}`,
          },
        ],
      };
    },
    async deidentify(text, options) {
      calls.push({ method: "deidentify", args: [text, options] });
      return {
        text,
        deidentifiedText: "Synthetic [EMAIL] record",
        spans: [
          {
            start: 10,
            end: 21,
            entity_type: "EMAIL",
            canonical_label: "EMAIL",
            action: "redact",
            replacement: "[EMAIL]",
            score: 0.99,
            text_hash: `hmac-sha256:${"c".repeat(64)}`,
          },
        ],
      };
    },
    ...overrides,
  };
  setMedScaleKitNativeModuleForTests(mod);
  return { mod, calls };
}

test("bridge initialization, source detection, and cleanup lifecycle", async () => {
  setMedScaleKitNativeModuleForTests(null);
  assert.equal(getMedScaleKitNativeModuleSource(), "unavailable");
  assert.match(CLINICAL_SAFETY_DISCLAIMER, /Not cleared or approved/i);

  installMockNativeModule();
  try {
    assert.equal(getMedScaleKitNativeModuleSource(), "test-double");
  } finally {
    setMedScaleKitNativeModuleForTests(null);
  }
  assert.equal(getMedScaleKitNativeModuleSource(), "unavailable");
});

test("production mode rejects JavaScript test doubles fail-closed", () => {
  const prevNodeEnv = process.env.NODE_ENV;
  const g = globalThis as { __DEV__?: unknown };
  const prevDev = g.__DEV__;
  try {
    g.__DEV__ = false;
    process.env.NODE_ENV = "production";
    assert.throws(
      () => installMockNativeModule(),
      (err: unknown) =>
        err instanceof MedScaleKitBridgeError && err.code === "medscalekit_test_double_forbidden",
    );
  } finally {
    setMedScaleKitNativeModuleForTests(null);
    if (prevNodeEnv === undefined) {
      delete process.env.NODE_ENV;
    } else {
      process.env.NODE_ENV = prevNodeEnv;
    }
    if (prevDev === undefined) {
      delete g.__DEV__;
    } else {
      g.__DEV__ = prevDev;
    }
  }
});

test("iOS and Android model loading serializes offline paths without network calls", async () => {
  const { calls } = installMockNativeModule();
  const originalFetch = globalThis.fetch;
  let fetchCalls = 0;
  globalThis.fetch = (async () => {
    fetchCalls += 1;
    throw new Error("unexpected outbound network call");
  }) as typeof fetch;

  try {
    const androidRes = await loadModel({
      modelPath: "/data/local/tmp/medscale-onnx",
      backend: "onnx",
      id2LabelPath: "/data/local/tmp/id2label.json",
    });
    assert.equal(androidRes.platform, "android");
    assert.equal(androidRes.backend, "onnx");
    assert.equal(androidRes.loaded, true);

    const iosRes = await loadModel({
      modelPath: "/var/mobile/Containers/medscale-coreml.mlmodelc",
      backend: "coreml",
      tokenizerFolderPath: "/var/mobile/Containers/tokenizer",
    });
    assert.equal(iosRes.platform, "ios");
    assert.equal(iosRes.backend, "coreml");
    assert.equal(iosRes.cacheKey, "coreml:/var/mobile/Containers/medscale-coreml.mlmodelc");

    assert.equal(calls.length, 2);
    assert.equal(fetchCalls, 0);

    await assert.rejects(() => loadModel({ modelPath: "   " }), /modelPath must not be blank/);
  } finally {
    globalThis.fetch = originalFetch;
    setMedScaleKitNativeModuleForTests(null);
  }
});

test("analyzeText, extractPii, deidentify, and kit-parity projection serialize and validate strictly", async () => {
  const { calls } = installMockNativeModule();
  try {
    const analyzed = await analyzeText("Bronchitis 555-0100", {
      confidenceThreshold: 0.7,
      docId: "doc-synth-1",
    });
    assert.equal(analyzed[0].policy_label, "CLINICAL_CONCEPT");
    assert.equal(analyzed[0].doc_id, "doc-synth-1");

    const pii = await extractPii("Bronchitis 555-0100", { useSmartMerging: true });
    assert.equal(pii[0].policy_label, "DIRECT_IDENTIFIER");
    assert.equal(pii[0].action, "redact");

    const redacted = await deidentify("Synthetic 555-0100 record", {
      policy: "hipaa_safe_harbor",
      hashSecret: "ephemeral-secret",
    });
    assert.equal(redacted.deidentifiedText, "Synthetic [EMAIL] record");
    assert.equal((calls[2].args[1] as { policy: string }).policy, "hipaa_safe_harbor");

    const parity = toKitParityResult(redacted);
    assert.equal(parity.spans.length, 1);
    assert.equal(parity.spans[0].confidence_ppm, 990000);
    const encoded = JSON.parse(serializeKitParityResult(parity)) as Record<string, unknown>;
    assert.equal(encoded.profile, KIT_PARITY_PROFILE);
    assert.equal(encoded.profile_version, KIT_PARITY_PROFILE_VERSION);
    assert.equal(encoded.offset_unit, "unicode_scalar");
  } finally {
    setMedScaleKitNativeModuleForTests(null);
  }
});

test("fail-closed error handling refuses missing output, unredacted output, bad spans, and empty hashSecret", async () => {
  installMockNativeModule({
    async deidentify() {
      return { text: "Patient John Doe", spans: [] };
    },
  });
  try {
    await assert.rejects(
      () => deidentify("Patient John Doe"),
      (err: unknown) =>
        err instanceof MedScaleKitBridgeError && err.code === "medscalekit_deidentify_output_missing",
    );
  } finally {
    setMedScaleKitNativeModuleForTests(null);
  }

  installMockNativeModule({
    async deidentify(text) {
      return {
        text,
        deidentifiedText: text,
        spans: [
          {
            start: 8,
            end: 16,
            entity_type: "PERSON",
            canonical_label: "NAME",
            action: "redact",
            text_hash: `hmac-sha256:${"d".repeat(64)}`,
          },
        ],
      };
    },
  });
  try {
    await assert.rejects(
      () => deidentify("Patient John Doe"),
      (err: unknown) =>
        err instanceof MedScaleKitBridgeError && err.code === "medscalekit_deidentify_output_unredacted",
    );
  } finally {
    setMedScaleKitNativeModuleForTests(null);
  }

  installMockNativeModule({
    async analyzeText() {
      return [{ end: 5, entity_type: "NAME" }] as unknown as [];
    },
  });
  try {
    await assert.rejects(
      () => analyzeText("Patient"),
      (err: unknown) => err instanceof MedScaleKitParityError && err.code === "field_missing",
    );
    await assert.rejects(() => analyzeText("Patient", { hashSecret: "" }), /hashSecret must not be empty/);
  } finally {
    setMedScaleKitNativeModuleForTests(null);
  }
});
