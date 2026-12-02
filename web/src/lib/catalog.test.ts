import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import {
  hydrateCatalogRows,
  filterCatalogRows,
  paginateRows,
  formatParams,
  formatDiskTenths,
  type CompactCatalogIndex,
  type CatalogSummary,
} from "./catalog.ts";
import { PROOF } from "./proof.ts";

const indexJson = JSON.parse(fs.readFileSync(path.resolve("public/data/models-index.json"), "utf8")) as CompactCatalogIndex;
const summaryJson = JSON.parse(fs.readFileSync(path.resolve("src/generated/models-summary.json"), "utf8")) as CatalogSummary;

test("catalog index hydrates every row without 32-bit language truncation", () => {
  const rows = hydrateCatalogRows(indexJson);
  assert.equal(rows.length, PROOF.catalogModels);
  assert.equal(indexJson.langs.length, PROOF.catalogLanguages);
  // Specifically test languages past index 31 (xh, zh, zu) remain distinct and queryable
  assert.ok(indexJson.langs.length > 32, "must have > 32 languages");
  const lastThree = indexJson.langs.slice(32);
  for (const code of lastThree) {
    const matches = filterCatalogRows(rows, { language: code });
    assert.ok(matches.length > 0, `language ${code} at index >= 32 must have matches`);
    assert.ok(matches.every((m) => m.languages.includes(code)), `no bitmask alias collision on ${code}`);
  }
});

test("catalog summary counts agree with PROOF and hydrated rows", () => {
  const rows = hydrateCatalogRows(indexJson);
  assert.equal(summaryJson.totalModels, PROOF.catalogModels);
  assert.equal(summaryJson.discoverableCount, PROOF.catalogDiscoverable);
  assert.equal(summaryJson.rightsPendingCount, PROOF.catalogRightsPending);
  assert.equal(summaryJson.executedCatalogCount, PROOF.catalogExecuted);
  assert.equal(rows.filter((r) => r.exp === "executed_tested").length, PROOF.catalogExecuted);
  assert.equal(rows.filter((r) => r.exp === "measured_over_bound").length, PROOF.catalogOverBound);
});

test("filtering and pagination work accurately for executed PII and over-bound Arabic rows", () => {
  const rows = hydrateCatalogRows(indexJson);
  const frExecuted = filterCatalogRows(rows, { language: "fr", family: "PII", onlyRunnable: true });
  assert.ok(frExecuted.length > 0, "French runnable PII models exist");
  const arRows = filterCatalogRows(rows, { language: "ar" });
  assert.equal(arRows.length, 13, "all 13 Arabic catalog rows are preserved");
  assert.ok(arRows.some((r) => r.exp === "estimated_over_bound"), "Arabic 560M/568M ONNX exports accurately reflect 1 GiB bound");
  const page1 = paginateRows(rows, 1, 50);
  assert.equal(page1.items.length, 50);
  assert.equal(page1.totalPages, Math.ceil(PROOF.catalogModels / 50));
  assert.equal(formatParams(2320.1), "2.3B");
  assert.equal(formatDiskTenths(14500), "1.42 GB");
});
