import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import test from "node:test";
import { fileURLToPath } from "node:url";

const script = fileURLToPath(new URL("../../../examples/ts-sdk-synthetic-fhir.mjs", import.meta.url));
const run = (...args) => spawnSync(process.execPath, [script, ...args], { encoding: "utf8" });

test("offline recipe inventories a synthetic FHIR collection and resolves a known alias", () => {
  const result = run();
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(JSON.parse(result.stdout), {
    fixture: "synthetic FHIR R4 collection",
    resources: { Basic: 2, Organization: 1 },
    catalog: {
      alias: "medscale/anatomy-medium-209m",
      upstream: "OpenMed/OpenMed-ZeroShot-NER-Anatomy-Medium-209M",
    },
    modelDownloaded: false,
    modelExecuted: false,
  });
});

test("offline recipe fails clearly for an unknown catalog alias", () => {
  const result = run("medscale/no-such-synthetic-model");
  assert.equal(result.status, 1);
  assert.equal(result.stdout, "");
  assert.match(result.stderr, /No entry .* checked-in catalog/);
});
