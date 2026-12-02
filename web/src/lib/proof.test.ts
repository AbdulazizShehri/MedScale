import test from "node:test";
import assert from "node:assert/strict";
import { PROOF } from "./proof.ts";
import { DOWNLOADS } from "./release.ts";

test("PROOF constants match internal invariants", () => {
  assert.equal(PROOF.catalogDiscoverable + PROOF.catalogRightsPending, PROOF.catalogModels);
  assert.equal(PROOF.releaseDeliverables, Object.keys(DOWNLOADS).length);
  assert.equal(PROOF.clinicallyValidated, 0);
  assert.ok(PROOF.uniqueExecutedCheckpoints >= PROOF.catalogExecuted);
  assert.ok(PROOF.executionReceipts >= PROOF.uniqueExecutedCheckpoints);
  assert.ok(PROOF.catalogModels === 2266);
});
