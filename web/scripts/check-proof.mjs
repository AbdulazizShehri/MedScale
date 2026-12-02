// Recounts the site's catalog, receipt, skill, spec, release, and Rust test counts from repo sources.
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";

const root = path.resolve(process.cwd(), "..");
const declared = fs.readFileSync("src/lib/proof.ts", "utf8");
const value = (field) => {
  const match = declared.match(new RegExp(`\\b${field}: (\\d+)`));
  assert.ok(match, `proof.ts declares ${field}`);
  return Number(match[1]);
};

const rows = fs
  .readFileSync(path.join(root, "third_party/medscale-model-catalog-v3/models.jsonl"), "utf8")
  .split(/\r?\n/)
  .filter(Boolean)
  .map((line) => JSON.parse(line));
const ids = new Set(rows.map((row) => row.repo_id));
assert.equal(ids.size, rows.length, "catalog entries are unique");
assert.equal(value("catalogModels"), ids.size, "catalog model count");
assert.equal(value("catalogFamilies"), new Set(rows.map((row) => row.family)).size, "catalog family count");
assert.equal(value("catalogLanguages"), new Set(rows.flatMap((row) => row.languages || [])).size, "catalog language count");

const permissive = rows.filter((row) => ["apache-2.0", "mit"].includes(String(row.license || "").toLowerCase())).length;
assert.equal(value("catalogDiscoverable"), permissive, "discoverable catalog count");
assert.equal(value("catalogRightsPending"), rows.length - permissive, "rights-pending catalog count");

const compatibility = fs.readFileSync(path.join(root, "crates/medscale-pack/src/compatibility.rs"), "utf8");
const listing = (name) => {
  const start = compatibility.indexOf(`pub const ${name}:`);
  assert.ok(start >= 0, `compatibility.rs declares ${name}`);
  return compatibility.slice(start, compatibility.indexOf("\n];", start));
};
assert.equal(value("catalogExecuted"), (listing("EXECUTED_MODELS").match(/ExecutedModel \{/g) ?? []).length, "executed model count");
assert.equal(value("catalogOverBound"), (listing("MEASURED_OVER_BOUND").match(/^\s*\(\s*"/gm) ?? []).length, "over-bound model count");
assert.equal(value("catalogDefective"), (listing("KNOWN_DEFECTIVE_EXPORTS").match(/^\s*"/gm) ?? []).length, "defective export count");

const waveG = JSON.parse(
  fs.readFileSync(path.join(root, "evidence/103-local-model-catalog/wave_g_multifamily_execution_receipts.json"), "utf8"),
);
assert.equal(value("executionReceipts"), waveG.summary.total_execution_receipts, "Wave G total execution receipts");
assert.equal(value("uniqueExecutedCheckpoints"), waveG.summary.total_unique_executed_models, "Wave G unique executed checkpoints");
assert.equal(value("runtimeFamilies"), waveG.summary.distinct_runtime_families.length, "Wave G runtime family count");
assert.equal(value("clinicallyValidated"), waveG.summary.clinically_validated_models, "clinically validated model count");

const skillsDir = path.join(root, "integrations/medscale-skills");
const skillCount = fs
  .readdirSync(skillsDir, { withFileTypes: true })
  .filter((entry) => entry.isDirectory() && fs.existsSync(path.join(skillsDir, entry.name, "SKILL.md"))).length;
assert.equal(value("clinicalSkills"), skillCount, "clinical skills SKILL.md count");

const releaseTs = fs.readFileSync("src/lib/release.ts", "utf8");
const downloadsBlock = releaseTs.slice(
  releaseTs.indexOf("export const DOWNLOADS"),
  releaseTs.indexOf("} as const;", releaseTs.indexOf("export const DOWNLOADS")),
);
const deliverableCount = (downloadsBlock.match(/kind:\s*"/g) ?? []).length;
assert.equal(value("releaseDeliverables"), deliverableCount, "release deliverables count");

assert.equal(
  value("specs"),
  fs.readdirSync(path.join(root, "specs"), { withFileTypes: true }).filter((entry) => entry.isDirectory()).length,
  "spec count",
);

let tests = 0;
const walk = (dir) => {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      if (entry.name !== "target") walk(full);
    } else if (entry.name.endsWith(".rs")) {
      const source = fs.readFileSync(full, "utf8");
      tests += (source.match(/#\[(tokio::)?test\]/g) ?? []).length - (source.match(/#\[(tokio::)?test\]\s*#\[ignore/g) ?? []).length;
    }
  }
};
walk(path.join(root, "crates"));
walk(path.join(root, "apps/desktop-tauri/src-tauri/src"));
assert.ok(tests >= value("rustTestsFloor"), `found ${tests} Rust tests`);

const summaryPath = path.resolve("src/generated/models-summary.json");
const indexPath = path.resolve("public/data/models-index.json");
if (fs.existsSync(summaryPath) && fs.existsSync(indexPath)) {
  const summary = JSON.parse(fs.readFileSync(summaryPath, "utf8"));
  const index = JSON.parse(fs.readFileSync(indexPath, "utf8"));
  assert.equal(summary.totalModels, ids.size, "generated summary totalModels matches models.jsonl");
  assert.equal(index.rows.length, ids.size, "generated index rows matches models.jsonl");
}

console.log(
  `PASS: site numbers match their sources: ${ids.size} models (${permissive} discoverable), ${value("catalogExecuted")} executed catalog + ${value("uniqueExecutedCheckpoints")} total across ${value("runtimeFamilies")} runtime families (${value("executionReceipts")} receipts), ${skillCount} clinical skills, ${value("specs")} specs, ${tests} Rust tests`,
);
