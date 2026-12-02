import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import {
  hydrateCatalogRows,
  filterCatalogRows,
  isRunnableExpectation,
  paginateRows,
  formatParams,
  formatDiskTenths,
  type CompactCatalogIndex,
  type CatalogSummary,
} from "./catalog.ts";
import {
  CATALOG_ALIAS_RE,
  deriveMedScaleCatalogIdentity,
  describeCatalogModel,
  formatCatalogProvenance,
  hasPublisherToken,
  normalizeExecutionStatus,
} from "./model-identity.ts";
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

test("every 2,266 catalog entry matches raw models.jsonl, has unique MedScale identity, and retains provenance", () => {
  const rows = hydrateCatalogRows(indexJson);
  const rawLines = fs
    .readFileSync(path.resolve("../third_party/medscale-model-catalog-v3/models.jsonl"), "utf8")
    .split(/\r?\n/)
    .filter(Boolean)
    .map((line) => JSON.parse(line) as { repo_id: string; family: string; task: string; param_count: number | null });

  assert.equal(rows.length, 2266);
  assert.equal(rawLines.length, rows.length);

  const seenAliases = new Set<string>();
  const seenNames = new Set<string>();
  const seenSources = new Set<string>();

  for (let i = 0; i < rows.length; i++) {
    const row = rows[i];
    const raw = rawLines[i];
    assert.equal(row.source_repo_id, raw.repo_id);
    assert.equal(row.model_family, raw.family);
    assert.equal(row.task, raw.task);
    assert.equal(row.parameter_count, raw.param_count);

    assert.match(row.medscale_catalog_id, CATALOG_ALIAS_RE, `Invalid alias: ${row.medscale_catalog_id}`);
    assert.ok(row.display_name.startsWith("MedScale "), `Display name must start with MedScale: ${row.display_name}`);
    assert.ok(!hasPublisherToken(row.medscale_catalog_id, row.source_publisher), `Publisher token leaked in alias: ${row.medscale_catalog_id}`);
    assert.ok(!hasPublisherToken(row.display_name, row.source_publisher), `Publisher token leaked in display name: ${row.display_name}`);

    assert.ok(row.source_repo_id.includes("/"), `source_repo_id intact: ${row.source_repo_id}`);
    assert.equal(row.source_publisher, row.source_repo_id.split("/")[0]);
    assert.ok(row.license.length > 0, "license must be populated");
    assert.ok(row.architecture.length > 0, "architecture must be populated");
    assert.ok(Array.isArray(row.format) && row.format.length > 0, "format array must be non-empty");
    assert.ok(row.runtime_compatibility.length > 0, "runtime_compatibility must be populated");
    assert.ok(row.execution_status.length > 0, "execution_status must be populated");
    assert.ok(row.provenance.includes(row.source_repo_id), "provenance must cite immutable source_repo_id");
    assert.ok(row.provenance.includes(row.source_publisher), "provenance must cite upstream publisher");

    seenAliases.add(row.medscale_catalog_id);
    seenNames.add(row.display_name);
    seenSources.add(row.source_repo_id);
  }

  assert.equal(seenAliases.size, 2266, "All 2,266 medscale_catalog_id values must be unique");
  assert.equal(seenNames.size, 2266, "All 2,266 display_name values must be unique");
  assert.equal(seenSources.size, 2266, "All 2,266 source_repo_id values must be unique");

  // Representative coverage across ZeroShot, NER (including PubMed-v2-109M), ClinicalNER, PII, privacy-filter, General, and Vision.
  const expectedExamples: Array<[string, string, string]> = [
    ["OpenMed/OpenMed-ZeroShot-NER-Anatomy-Medium-209M", "medscale/anatomy-medium-209m", "MedScale Anatomy Medium — 209M"],
    ["OpenMed/OpenMed-ZeroShot-NER-Anatomy-Small-166M", "medscale/anatomy-small-166m", "MedScale Anatomy Small — 166M"],
    ["OpenMed/OpenMed-ZeroShot-NER-BloodCancer-Medium-209M", "medscale/blood-cancer-medium-209m", "MedScale Blood Cancer Medium — 209M"],
    ["OpenMed/OpenMed-ZeroShot-NER-Chemical-Small-166M", "medscale/chemical-small-166m", "MedScale Chemical Small — 166M"],
    ["OpenMed/OpenMed-NER-AnatomyDetect-PubMed-v2-109M", "medscale/ner-anatomy-pubmed-v2-109m", "MedScale Anatomy PubMed v2 — 109M"],
    ["OpenMed/OpenMed-NER-AnatomyDetect-ElectraMed-33M-v1-onnx-android", "medscale/ner-anatomy-electramed-33m-onnx-mobile", "MedScale Anatomy ElectraMed — 33M (ONNX Mobile)"],
    ["OpenMed/OpenMed-ClinicalNER-SuperClinical-Large-434M-v1-onnx-android", "medscale/clinical-ner-superclinical-large-434m-onnx-mobile", "MedScale Clinical NER SuperClinical Large — 434M (ONNX Mobile)"],
    ["OpenMed/OpenMed-PII-ClinicalE5-Small-33M-v1-mlx-q8", "medscale/pii-clinicale5-small-33m-mlx-q8", "MedScale PII ClinicalE5 Small — 33M (Q8 MLX)"],
    ["OpenMed/privacy-filter-multilingual-v2-mlx-8bit", "medscale/privacy-filter-multilingual-v2-mlx-8bit", "MedScale Privacy Filter Multilingual v2 (8-bit MLX)"],
    ["OpenMed/laneformer-2b-it-q4-mlx", "medscale/clinical-laneformer-2b-it-q4-mlx", "MedScale Laneformer Instruct — 2B (Q4 MLX)"],
    ["OpenMed/Qwen3.5-2B-MedVL", "medscale/vision-qwen3.5-2b-medvl", "MedScale Vision Qwen3.5 MedVL — 2B"],
  ];
  for (const [sourceId, alias, displayName] of expectedExamples) {
    const derived = deriveMedScaleCatalogIdentity(sourceId);
    assert.equal(derived.medscale_catalog_id, alias);
    assert.equal(derived.display_name, displayName);
    const hydrated = rows.find((r) => r.source_repo_id === sourceId);
    assert.ok(hydrated, `Catalog must include ${sourceId}`);
    assert.equal(hydrated.medscale_catalog_id, alias);
    assert.equal(hydrated.display_name, displayName);
  }
});

test("descriptions, provenance disclaimers, and execution status normalization stay accurate", () => {
  const zeroLangDescEn = describeCatalogModel({
    model_family: "ZeroShot",
    task: "token-classification",
    architecture: "deberta-v2",
    languages: [],
    format: ["mlx-fp"],
  }, "en");
  assert.ok(!zeroLangDescEn.includes("0 language"), "Must not output 0 language(s)");

  const zeroLangDescAr = describeCatalogModel({
    model_family: "ZeroShot",
    task: "token-classification",
    architecture: "deberta-v2",
    languages: [],
    format: ["mlx-fp"],
  }, "ar");
  assert.ok(!zeroLangDescAr.includes("0 لغة"), "Arabic description must not output 0 لغة");

  const arProv = formatCatalogProvenance("OpenMed/OpenMed-ZeroShot-NER-Anatomy-Medium-209M", "OpenMed", "apache-2.0", "ar");
  assert.ok(!arProv.includes("جميع الأوزان"), "Arabic provenance must never imply MedScale trained some weights");

  assert.equal(normalizeExecutionStatus("executed_tested", 1), "executed");
  assert.equal(normalizeExecutionStatus("executed_tested", 0), "rights_pending");
  assert.equal(normalizeExecutionStatus("measured_over_bound", 1), "oversize_1gib");
  assert.equal(isRunnableExpectation("executed_tested"), true);
  assert.equal(isRunnableExpectation("known_unsupported"), false);
  assert.equal(hasPublisherToken("MedScale Anatomy Medium — 209M", "med"), false);
  assert.equal(hasPublisherToken("UpstreamBio Anatomy Medium", "UpstreamBio"), true);
});

test("catalog summary counts agree with PROOF and featured[0] is executed and discoverable", () => {
  const rows = hydrateCatalogRows(indexJson);
  assert.equal(summaryJson.totalModels, PROOF.catalogModels);
  assert.equal(summaryJson.discoverableCount, PROOF.catalogDiscoverable);
  assert.equal(summaryJson.rightsPendingCount, PROOF.catalogRightsPending);
  assert.equal(summaryJson.executedCatalogCount, PROOF.catalogExecuted);
  assert.equal(rows.filter((r) => r.exp === "executed_tested").length, PROOF.catalogExecuted);
  assert.equal(rows.filter((r) => r.exp === "measured_over_bound").length, PROOF.catalogOverBound);
  assert.equal(summaryJson.featured.length, 24);
  assert.equal(summaryJson.featured[0].execution_status, "executed");
  assert.equal(summaryJson.featured[0].status, 1);
  for (const item of summaryJson.featured) {
    assert.match(item.medscale_catalog_id, CATALOG_ALIAS_RE);
    assert.ok(item.display_name.startsWith("MedScale "));
    assert.ok(!hasPublisherToken(item.display_name, item.source_publisher));
  }
});

test("search supports display_name, medscale_catalog_id, runtime, and source_repo_id; sorting works", () => {
  const rows = hydrateCatalogRows(indexJson);
  const byDisplay = filterCatalogRows(rows, { query: "MedScale Anatomy PubMed v2 — 109M" });
  assert.ok(byDisplay.some((r) => r.medscale_catalog_id === "medscale/ner-anatomy-pubmed-v2-109m"));

  const byAlias = filterCatalogRows(rows, { query: "medscale/chemical-small-166m" });
  assert.ok(byAlias.length >= 1 && byAlias.some((r) => r.medscale_catalog_id === "medscale/chemical-small-166m"));
  const exactVariantAlias = filterCatalogRows(rows, { query: "medscale/chemical-small-166m-mlx" });
  assert.equal(exactVariantAlias.length, 1);
  assert.equal(exactVariantAlias[0].display_name, "MedScale Chemical Small — 166M (MLX)");

  const bySource = filterCatalogRows(rows, { query: "OpenMed/OpenMed-ZeroShot-NER-BloodCancer-Medium-209M-mlx" });
  assert.equal(bySource.length, 1);
  assert.equal(bySource[0].display_name, "MedScale Blood Cancer Medium — 209M (MLX)");

  const byRuntime = filterCatalogRows(rows, { query: "tract_onnx" });
  assert.ok(byRuntime.length > 0 && byRuntime.every((r) => r.runtime_compatibility === "tract_onnx"));

  const sorted = filterCatalogRows(rows.slice(0, 100), { sortBy: "name_asc" });
  for (let i = 1; i < sorted.length; i++) {
    assert.ok(
      sorted[i - 1].display_name.localeCompare(sorted[i].display_name, undefined, { numeric: true, sensitivity: "base" }) <= 0,
      `Expected monotonic display_name sort at ${i}`,
    );
  }
  const byParamsAsc = filterCatalogRows(rows.filter((r) => r.paramsM !== null).slice(0, 40), { sortBy: "params_asc" });
  for (let i = 1; i < byParamsAsc.length; i++) {
    assert.ok((byParamsAsc[i - 1].paramsM ?? 0) <= (byParamsAsc[i].paramsM ?? 0));
  }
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
