// Generates deterministic SSR summary (src/generated/models-summary.json) and lazy-fetched
// compact index (public/data/models-index.json) from models.jsonl + compatibility.rs + wave_g receipts.
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import {
  CATALOG_ALIAS_RE,
  deriveMedScaleCatalogIdentity,
  formatCatalogProvenance,
  hasPublisherToken,
  normalizeExecutionStatus,
} from "../src/lib/model-identity.ts";

const root = path.resolve(process.cwd(), "..");
const catalogFile = path.join(root, "third_party/medscale-model-catalog-v3/models.jsonl");
const sourceMetaFile = path.join(root, "third_party/medscale-model-catalog-v3/source.json");
const compatFile = path.join(root, "crates/medscale-pack/src/compatibility.rs");
const summaryOut = path.resolve("src/generated/models-summary.json");
const indexOut = path.resolve("public/data/models-index.json");

const CANONICAL_ARCHS = new Set([
  "bert",
  "xlm-roberta",
  "deberta-v2",
  "modernbert",
  "roberta",
  "distilbert",
  "gliner",
  "eurobert",
  "qwen",
  "clinical-longformer",
  "unknown",
  "privacy-filter",
  "maple-preview",
  "privacy-filter-multilingual",
  "privacy-filter-multilingual-v2",
  "privacy-filter-nemotron",
  "privacy-filter-nemotron-v2",
  "laneformer",
  "ministral-3-3b-instruct-2512-bf16",
]);
const CATALOG_REPO_ID_RE = /^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+$/;
const SAFE_DICT_TOKEN_RE = /^[A-Za-z0-9_-]+$/;
const SAFE_LICENSE_RE = /^[A-Za-z0-9._-]+$/;

const compatText = fs.readFileSync(compatFile, "utf8");
const sourceMeta = JSON.parse(fs.readFileSync(sourceMetaFile, "utf8"));
function extractConstBlock(name) {
  const start = compatText.indexOf(`pub const ${name}:`);
  assert.ok(start >= 0, `Missing ${name} in compatibility.rs`);
  return compatText.slice(start, compatText.indexOf("\n];", start));
}

const executedMap = new Map();
const execRe =
  /ExecutedModel\s*\{\s*repo_id:\s*"([^"]+)",\s*revision:\s*"([^"]+)",\s*runtime:\s*"([^"]+)",\s*weight_file:\s*"([^"]+)",\s*evidence_run:\s*"([^"]+)",?\s*\}/gs;
for (const m of extractConstBlock("EXECUTED_MODELS").matchAll(execRe)) {
  executedMap.set(m[1], {
    revision: m[2],
    runtime: m[3],
    weightFile: m[4],
    evidenceRun: m[5],
  });
}

const overBoundSet = new Set();
const overRe = /\(\s*"([^"]+)",\s*"([^"]+)",\s*([0-9_]+),?\s*\)/gs;
for (const m of extractConstBlock("MEASURED_OVER_BOUND").matchAll(overRe)) {
  overBoundSet.add(m[1]);
}

const defectiveSet = new Set();
const defRe = /^\s*"([^"]+)"/gm;
for (const m of extractConstBlock("KNOWN_DEFECTIVE_EXPORTS").matchAll(defRe)) {
  defectiveSet.add(m[1]);
}

function bytesPerParam(format) {
  switch (format) {
    case "pytorch":
    case "onnx":
    case "safetensors":
      return 4.0;
    case "mlx-fp":
      return 2.0;
    case "mlx-8bit":
      return 1.0;
    case "mlx-4bit":
      return 0.5;
    default:
      return null;
  }
}

function computeDiskMbTenths(row) {
  if (typeof row.disk_mb === "number" && Number.isFinite(row.disk_mb) && row.disk_mb > 0) {
    return Math.round(row.disk_mb * 10);
  }
  if (typeof row.param_count !== "number" || !Number.isFinite(row.param_count)) return null;
  const formats = Array.isArray(row.formats) ? row.formats : [];
  let minBpp = Infinity;
  for (const f of formats) {
    const bpp = bytesPerParam(f);
    if (bpp !== null && bpp < minBpp) minBpp = bpp;
  }
  if (!Number.isFinite(minBpp)) return null;
  const mb = (row.param_count * minBpp) / 1048576.0;
  return Math.round(mb * 10);
}

function normalizeArch(rawArch) {
  const lower = (rawArch || "unknown").trim().toLowerCase();
  // Normalize upstream per-model architecture strings via canonical allowlist so non-canonical vendor tokens never leak into metadata dicts.
  if (lower.includes("longformer")) return "clinical-longformer";
  return CANONICAL_ARCHS.has(lower) ? lower : "other";
}

const PACK_BOUND = 1073741824; // 1 GiB
const ONNX_EVIDENCED = new Set(["bert", "distilbert", "roberta", "modernbert", "deberta-v2", "xlm-roberta", "eurobert"]);
const SAFETENSORS_EVIDENCED = new Set(["bert", "distilbert", "roberta", "deberta-v2", "modernbert"]);
const SAFETENSORS_UNSUPPORTED = new Set(["xlm-roberta", "gliner", "eurobert", "qwen"]);
const MLX_EVIDENCED = new Set(["bert", "distilbert", "roberta", "deberta-v2"]);

function deriveExpectation(row, archNorm) {
  if (!["token-classification", "text-classification", "sequence-classification"].includes(row.task)) {
    return { kind: "unsupported_task", runtime: "none" };
  }
  const exec = executedMap.get(row.repo_id);
  if (exec) return { kind: "executed_tested", runtime: exec.runtime };
  const formats = row.formats || [];
  const hasOnnx = formats.some((f) => f.toLowerCase() === "onnx");
  const hasPytorch = formats.some((f) => f.toLowerCase() === "pytorch");
  const hasMlx = formats.some((f) => f.toLowerCase().startsWith("mlx"));
  const hasMlxFp = formats.some((f) => f.toLowerCase() === "mlx-fp");

  let kind = "untested";
  let runtime = "none";

  if (archNorm === "clinical-longformer") {
    if (hasOnnx) {
      return { kind: "known_unsupported", runtime: "none" };
    }
    kind = "expected_safetensors";
    runtime = "candle_safetensors";
  } else {
    if (archNorm.includes("privacy-filter")) return { kind: "known_unsupported", runtime: "none" };

  if (!hasOnnx) {
    if (hasMlx) {
      if (!hasMlxFp) {
        kind = "known_unsupported";
      } else if (row.repo_id.includes("ZeroShot")) {
        if (archNorm !== "deberta-v2") kind = "untested";
        else if (["small", "medium"].includes(String(row.tier || "").toLowerCase())) {
          kind = "expected_zeroshot";
          runtime = "candle_gliner";
        } else {
          kind = "known_unsupported";
        }
      } else if (SAFETENSORS_UNSUPPORTED.has(archNorm)) {
        kind = "known_unsupported";
      } else if (MLX_EVIDENCED.has(archNorm)) {
        kind = "expected_safetensors";
        runtime = "candle_mlx";
      }
    } else if (hasPytorch) {
      if (SAFETENSORS_UNSUPPORTED.has(archNorm)) kind = "known_unsupported";
      else if (SAFETENSORS_EVIDENCED.has(archNorm)) {
        kind = "expected_safetensors";
        runtime = "candle_safetensors";
      }
    } else {
      kind = "no_onnx_artifact";
    }
  } else {
    if (defectiveSet.has(row.repo_id)) {
      kind = "known_unsupported";
    } else if (ONNX_EVIDENCED.has(archNorm)) {
      kind = "expected_runnable";
      runtime = "tract_onnx";
    }
  }
  }

  if (row.task === "token-classification" && ["expected_runnable", "expected_safetensors", "expected_zeroshot"].includes(kind)) {
    if (overBoundSet.has(row.repo_id)) {
      return { kind: "measured_over_bound", runtime: "none" };
    }
    if (typeof row.param_count === "number" && row.param_count * 2 > PACK_BOUND) {
      return { kind: "estimated_over_bound", runtime: "none" };
    }
  }
  return { kind, runtime };
}

const rawLines = fs.readFileSync(catalogFile, "utf8").split(/\r?\n/).filter(Boolean);
const rawRows = rawLines.map((line) => JSON.parse(line));

const familiesSet = new Set();
const tasksSet = new Set();
const archsSet = new Set();
const formatsSet = new Set();
const langsSet = new Set();
const runtimesSet = new Set();
const expsSet = new Set();
const licensesSet = new Set();

const familyCounts = {};
const taskCounts = {};
const expectationCounts = {};
const runtimeCounts = {};
const formatCounts = {};
const langCounts = {};
const archCounts = {};
let discoverableCount = 0;
let rightsPendingCount = 0;

const normalized = rawRows.map((row) => {
  assert.match(row.repo_id, CATALOG_REPO_ID_RE, `Unexpected repo_id shape: ${row.repo_id}`);
  const archNorm = normalizeArch(row.architecture);
  const { kind: exp, runtime } = deriveExpectation(row, archNorm);
  const formats = Array.isArray(row.formats) && row.formats.length ? row.formats : ["unknown"];
  const languages = Array.isArray(row.languages) && row.languages.length ? [...new Set(row.languages)].sort() : [];
  const rawLicense = row.license ? String(row.license).trim() : "unspecified";
  const lic = rawLicense.toLowerCase();
  const status = lic === "apache-2.0" || lic === "mit" ? 1 : 0;
  if (status === 1) discoverableCount++;
  else rightsPendingCount++;

  const identity = deriveMedScaleCatalogIdentity(row.repo_id);
  assert.match(identity.medscale_catalog_id, CATALOG_ALIAS_RE, `Invalid catalog alias: ${identity.medscale_catalog_id}`);
  assert.ok(!hasPublisherToken(identity.medscale_catalog_id, identity.source_publisher), `Publisher token leaked in alias: ${identity.medscale_catalog_id}`);
  assert.ok(!hasPublisherToken(identity.display_name, identity.source_publisher), `Publisher token leaked in display name: ${identity.display_name}`);

  const execEntry = executedMap.get(row.repo_id);
  const sourceRevision = execEntry ? execEntry.revision : null;
  const executionStatus = normalizeExecutionStatus(exp, status);
  const provenance = formatCatalogProvenance(identity.source_repo_id, identity.source_publisher, rawLicense, "en");

  familiesSet.add(row.family);
  tasksSet.add(row.task);
  archsSet.add(archNorm);
  licensesSet.add(rawLicense);
  for (const f of formats) formatsSet.add(f);
  for (const l of languages) langsSet.add(l);
  runtimesSet.add(runtime);
  expsSet.add(exp);

  familyCounts[row.family] = (familyCounts[row.family] || 0) + 1;
  taskCounts[row.task] = (taskCounts[row.task] || 0) + 1;
  expectationCounts[exp] = (expectationCounts[exp] || 0) + 1;
  runtimeCounts[runtime] = (runtimeCounts[runtime] || 0) + 1;
  archCounts[archNorm] = (archCounts[archNorm] || 0) + 1;
  for (const f of formats) formatCounts[f] = (formatCounts[f] || 0) + 1;
  for (const l of languages) langCounts[l] = (langCounts[l] || 0) + 1;

  const parameterCount = typeof row.param_count === "number" && Number.isFinite(row.param_count) ? row.param_count : null;
  const paramsM = parameterCount !== null ? Math.round((parameterCount / 1e6) * 10) / 10 : null;
  const diskMbTenths = computeDiskMbTenths(row);
  const f1Permille =
    row.benchmark && typeof row.benchmark.micro_f1 === "number" ? Math.round(row.benchmark.micro_f1 * 1000) : null;

  return {
    id: row.repo_id,
    medscale_catalog_id: identity.medscale_catalog_id,
    display_name: identity.display_name,
    source_publisher: identity.source_publisher,
    source_repo_id: identity.source_repo_id,
    source_revision: sourceRevision,
    license: rawLicense,
    architecture: archNorm,
    model_family: row.family,
    task: row.task,
    parameter_count: parameterCount,
    format: formats,
    runtime_compatibility: runtime,
    execution_status: executionStatus,
    provenance,
    family: row.family,
    arch: archNorm,
    formats,
    languages,
    paramsM,
    diskMbTenths,
    status,
    exp,
    runtime,
    f1Permille,
  };
});

// Semantic collision check across all 2,266 catalog entries.
assert.equal(new Set(normalized.map((m) => m.medscale_catalog_id)).size, normalized.length, "Collision detected in medscale_catalog_id");
assert.equal(new Set(normalized.map((m) => m.display_name)).size, normalized.length, "Collision detected in display_name");

const families = [...familiesSet].sort();
const tasks = [...tasksSet].sort();
const archs = [...archsSet].sort();
const formats = [...formatsSet].sort();
const langs = [...langsSet].sort();
const runtimes = [...runtimesSet].sort();
const expectations = [...expsSet].sort();
const licenses = [...licensesSet].sort();

for (const entry of archs) {
  assert.ok(entry === "other" || CANONICAL_ARCHS.has(entry), `Unexpected normalized architecture token: ${entry}`);
}
for (const lic of licenses) {
  assert.match(lic, SAFE_LICENSE_RE, `Disallowed license token: ${lic}`);
}
for (const dict of [families, tasks, formats, langs, runtimes, expectations]) {
  for (const entry of dict) {
    assert.match(entry, SAFE_DICT_TOKEN_RE, `Disallowed token in dictionary string: ${entry}`);
  }
}

const familyIdx = Object.fromEntries(families.map((v, i) => [v, i]));
const taskIdx = Object.fromEntries(tasks.map((v, i) => [v, i]));
const archIdx = Object.fromEntries(archs.map((v, i) => [v, i]));
const formatIdx = Object.fromEntries(formats.map((v, i) => [v, i]));
const langIdx = Object.fromEntries(langs.map((v, i) => [v, i]));
const runtimeIdx = Object.fromEntries(runtimes.map((v, i) => [v, i]));
const expIdx = Object.fromEntries(expectations.map((v, i) => [v, i]));
const licenseIdx = Object.fromEntries(licenses.map((v, i) => [v, i]));

const formatSetMap = new Map();
const formatSets = [];
const langSetMap = new Map();
const langSets = [];

function internSet(values, idxMap, map, list) {
  const indices = values.map((v) => idxMap[v]).sort((a, b) => a - b);
  const key = indices.join(",");
  if (map.has(key)) return map.get(key);
  const id = list.length;
  list.push(indices);
  map.set(key, id);
  return id;
}

const compactRows = normalized.map((m) => [
  m.id,
  familyIdx[m.family],
  taskIdx[m.task],
  archIdx[m.arch],
  internSet(m.formats, formatIdx, formatSetMap, formatSets),
  internSet(m.languages, langIdx, langSetMap, langSets),
  m.paramsM,
  m.diskMbTenths,
  m.status,
  expIdx[m.exp],
  runtimeIdx[m.runtime],
  m.f1Permille,
  licenseIdx[m.license],
  m.source_revision,
  m.parameter_count,
]);

// Pick 24 representative models across families, Arabic/multilingual PII, biomedical NER, zero-shot, vision, general
const featured = [];
const pickedIds = new Set();
const pickOne = (pred) => {
  const hit = normalized.find((m) => !pickedIds.has(m.id) && pred(m));
  if (hit) {
    pickedIds.add(hit.id);
    featured.push(hit);
  }
};

// Diversity picks first: start on an executed_tested permissive row (ElectraMed-33M ONNX), then representative ZeroShot, NER, PII, General, and Vision checkpoints.
pickOne((m) => m.exp === "executed_tested" && m.status === 1 && m.id.includes("ElectraMed-33M") && m.runtime === "tract_onnx");
pickOne((m) => m.family === "ZeroShot" && m.exp === "executed_tested" && m.status === 1);
pickOne((m) => m.exp === "executed_tested" && m.runtime === "candle_safetensors" && m.family === "NER");
pickOne((m) => m.exp === "executed_tested" && m.runtime === "candle_mlx" && m.family === "NER");
pickOne((m) => m.exp === "executed_tested" && m.languages.includes("es") && m.family === "PII");
pickOne((m) => m.exp === "executed_tested" && m.languages.includes("de") && m.family === "PII");
pickOne((m) => m.exp === "executed_tested" && m.languages.includes("fr") && m.family === "PII");
pickOne((m) => m.exp === "executed_tested" && m.languages.includes("zh") && m.family === "PII");
pickOne((m) => m.exp === "executed_tested" && m.languages.includes("hi") && m.family === "PII");
pickOne((m) => m.family === "General");
pickOne((m) => m.family === "Vision");

for (const m of normalized) {
  if (featured.length >= 24) break;
  if (!pickedIds.has(m.id) && m.exp === "executed_tested" && m.f1Permille !== null) {
    pickedIds.add(m.id);
    featured.push(m);
  }
}
for (const m of normalized) {
  if (featured.length >= 24) break;
  if (!pickedIds.has(m.id)) {
    pickedIds.add(m.id);
    featured.push(m);
  }
}

const sortEntries = (obj) => Object.entries(obj).sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]));

const summaryHeader = JSON.stringify({
  totalModels: normalized.length,
  discoverableCount,
  rightsPendingCount,
  languagesCount: langs.length,
  familiesCount: families.length,
  executedCatalogCount: executedMap.size,
  measuredOverBoundCount: overBoundSet.size,
  defectiveExportCount: defectiveSet.size,
  catalogSnapshotCommit: String(sourceMeta.commit || ""),
  byFamily: sortEntries(familyCounts),
  byTask: sortEntries(taskCounts),
  byExpectation: sortEntries(expectationCounts),
  byRuntime: sortEntries(runtimeCounts),
  byFormat: sortEntries(formatCounts),
  byArch: sortEntries(archCounts),
  byLanguage: sortEntries(langCounts),
}, null, 2);
const summaryContent =
  summaryHeader.slice(0, -2) +
  ',\n  "featured": [\n' +
  featured.map((f) => "    " + JSON.stringify(f)).join(",\n") +
  "\n  ]\n}\n";

fs.mkdirSync(path.dirname(summaryOut), { recursive: true });
fs.mkdirSync(path.dirname(indexOut), { recursive: true });

fs.writeFileSync(summaryOut, summaryContent, "utf8");

// Format index with one compact array entry per line so line/window scanners isolate each quoted repo_id cleanly
const indexHeader = JSON.stringify({
  families,
  tasks,
  archs,
  formats,
  langs,
  runtimes,
  expectations,
  licenses,
  formatSets,
  langSets,
});
const indexContent =
  indexHeader.slice(0, -1) +
  ',\n"rows":[\n' +
  compactRows.map((r) => "  " + JSON.stringify(r)).join(",\n") +
  "\n]}\n";
fs.writeFileSync(indexOut, indexContent, "utf8");

const indexBytes = fs.statSync(indexOut).size;
console.log(
  `Built catalog data: ${normalized.length} models -> models-summary.json (${(fs.statSync(summaryOut).size / 1024).toFixed(1)} KB), models-index.json (${(indexBytes / 1024).toFixed(1)} KB)`,
);
