import { test } from "node:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { stripTypeScriptTypes } from "node:module";
import { tmpdir } from "node:os";
import { dirname, join, relative } from "node:path";
import { pathToFileURL } from "node:url";

const root = new URL("..", import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, "$1");

async function loadKitWebModules() {
  const workDir = mkdtempSync(join(tmpdir(), "medscale-kit-web-test-"));
  const srcRoot = join(root, "src");
  const files = [];
  function walk(dir) {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const full = join(dir, entry.name);
      if (entry.isDirectory()) {
        walk(full);
      } else if (entry.name.endsWith(".ts")) {
        files.push(relative(root, full).replace(/\\/g, "/"));
      }
    }
  }
  walk(srcRoot);
  for (const rel of files) {
    const abs = join(root, rel);
    const src = readFileSync(abs, "utf8");
    const stripped = stripTypeScriptTypes(src, { mode: "transform" }).replace(
      /(from\s+["'])(\.\.?\/[^"']+)(["'])/g,
      (_match, pre, spec, post) => `${pre}${spec.endsWith(".mjs") || spec.endsWith(".js") ? spec : `${spec}.mjs`}${post}`,
    );
    const outPath = join(workDir, rel.replace(/\.ts$/, ".mjs"));
    mkdirSync(dirname(outPath), { recursive: true });
    writeFileSync(outPath, stripped, "utf8");
  }
  return {
    cleanup: () => rmSync(workDir, { recursive: true, force: true }),
    catalogIdentity: await import(pathToFileURL(join(workDir, "src/catalog-identity.mjs")).href),
    modelLoader: await import(pathToFileURL(join(workDir, "src/model-loader.mjs")).href),
    offline: await import(pathToFileURL(join(workDir, "src/offline.mjs")).href),
    kitIndex: await import(pathToFileURL(join(workDir, "src/index.mjs")).href),
  };
}

test("medscale-kit-web bundle carries rebranded sources and dual APACHE-2.0 notices", () => {
  const pkg = JSON.parse(readFileSync(join(root, "package.json"), "utf8"));
  assert.equal(pkg.name, "@medscale/kit-web");
  assert.equal(pkg.license, "Apache-2.0");
  for (const rel of [
    "LICENSE",
    "NOTICE",
    "UPSTREAM.md",
    "src/index.ts",
    "src/decoder.ts",
    "src/kit-parity.ts",
    "src/model-loader.ts",
    "src/portable-policy.ts",
    "packages/kit-tauri/src/client.ts",
    "packages/kit-electron/harness/src/main.ts",
  ]) {
    assert.ok(existsSync(join(root, rel)), `missing ${rel}`);
  }
});

test("model loader keeps immutable HuggingFace OpenMed lookup IDs where referenced", () => {
  const indexTs = readFileSync(join(root, "src/index.ts"), "utf8");
  assert.ok(indexTs.includes("MEDSCALE_SPAN_SCHEMA_VERSION") || indexTs.includes("MedScale"));
  assert.ok(indexTs.includes("resolveCatalogModelId"));
});

test("catalog identity parity and model-loader alias resolution preserve offline gates", async () => {
  const mods = await loadKitWebModules();
  try {
    const { deriveMedScaleCatalogIdentity, describeCatalogModel, formatCatalogProvenance, resolveCatalogModelId } =
      mods.catalogIdentity;
    const { loadOnnxModel } = mods.modelLoader;
    const { MedScaleOfflineError } = mods.offline;

    const manifestPath = join(root, "../../third_party/medscale-model-catalog-v3/models.jsonl");
    const rows = readFileSync(manifestPath, "utf8")
      .split(/\r?\n/)
      .filter((l) => l.trim().length > 0);
    assert.equal(rows.length, 2266);

    const seenAliases = new Set();
    const seenNames = new Set();
    let canonical = "";
    for (const line of rows) {
      const row = JSON.parse(line);
      const ident = deriveMedScaleCatalogIdentity(row.repo_id);
      assert.ok(ident.medscale_catalog_id.startsWith("medscale/"));
      assert.ok(ident.display_name.startsWith("MedScale "));
      assert.ok(!seenAliases.has(ident.medscale_catalog_id));
      assert.ok(!seenNames.has(ident.display_name));
      seenAliases.add(ident.medscale_catalog_id);
      seenNames.add(ident.display_name);
      canonical += `${ident.source_repo_id}\t${ident.medscale_catalog_id}\t${ident.display_name}\n`;
    }
    assert.equal(
      createHash("sha256").update(canonical).digest("hex"),
      "4ff5eb3ad3d74f3132fa11f707e8f8b09110d80b675ff8185cca0b23b02bd648",
    );

    const resolved = resolveCatalogModelId("medscale/ner-anatomy-electramed-33m-onnx-mobile");
    assert.equal(resolved, "OpenMed/OpenMed-NER-AnatomyDetect-ElectraMed-33M-v1-onnx-android");
    assert.throws(() => resolveCatalogModelId("medscale/unknown-missing-model"));

    const calls = [];
    const runtime = {
      env: { allowLocalModels: true, allowRemoteModels: false },
      async pipeline(task, model, opts) {
        calls.push({ task, model, opts });
        return Object.assign(async () => [], { dispose() {} });
      },
    };
    await loadOnnxModel("medscale/ner-anatomy-electramed-33m-onnx-mobile", {
      offlineOnly: false,
      runtime,
    });
    assert.equal(calls.length, 1);
    assert.equal(
      calls[0].model,
      "OpenMed/OpenMed-NER-AnatomyDetect-ElectraMed-33M-v1-onnx-android",
    );

    await assert.rejects(
      loadOnnxModel("medscale/ner-anatomy-electramed-33m-onnx-mobile", {
        offlineOnly: true,
        runtime,
      }),
      (err) => err instanceof MedScaleOfflineError,
    );

    const prov = formatCatalogProvenance(resolved, resolved.split("/")[0], "apache-2.0");
    assert.match(prov, /does not claim original authorship/);
    const summary = describeCatalogModel({
      sourceRepoId: "OpenMed/OpenMed-ZeroShot-NER-Anatomy-Medium-209M",
      formats: ["onnx"],
      license: "apache-2.0",
      task: "zero-shot-ner",
    });
    assert.equal(summary.identity.medscale_catalog_id, "medscale/anatomy-medium-209m");

    const {
      DEFAULT_MODEL_ID,
      DEFAULT_MODEL_REVISION,
      disposeDefaultPipelines,
      extractPii,
    } = mods.kitIndex;
    const piiCalls = [];
    const sharedRuntime = {
      env: { allowLocalModels: true, allowRemoteModels: false },
      async pipeline(task, model, opts) {
        piiCalls.push({ task, model, opts });
        return Object.assign(async () => [], { dispose() {} });
      },
    };
    const secret = new Uint8Array(32).fill(7);
    await extractPii("Synthetic note for Jane Doe.", {
      model: "medscale/pii-clinicale5-small-33m-onnx-mobile",
      offlineOnly: false,
      hashSecret: secret,
      loaderOptions: { runtime: sharedRuntime },
    });
    assert.equal(piiCalls.length, 1);
    assert.equal(piiCalls[0].model, DEFAULT_MODEL_ID);
    assert.equal(piiCalls[0].opts.revision, DEFAULT_MODEL_REVISION);
    assert.equal(piiCalls[0].opts.subfolder, "");
    assert.equal(piiCalls[0].opts.quantized, false);
    assert.equal(piiCalls[0].opts.model_file_name, "model_int8");

    await extractPii("Synthetic note for Jane Doe.", {
      model: DEFAULT_MODEL_ID,
      offlineOnly: false,
      hashSecret: secret,
      loaderOptions: { runtime: sharedRuntime },
    });
    assert.equal(piiCalls.length, 1, "owned pipeline cache should deduplicate alias and source ID");

    await assert.rejects(
      extractPii("Synthetic note", {
        model: "medscale/unknown-missing-model",
        offlineOnly: true,
        hashSecret: secret,
        loaderOptions: { runtime: sharedRuntime },
      }),
      (err) => err instanceof MedScaleOfflineError,
    );
    const { CLINICAL_SAFETY_DISCLAIMER, KIT_VERSION } = mods.kitIndex;
    assert.equal(KIT_VERSION, "0.1.0");
    assert.match(CLINICAL_SAFETY_DISCLAIMER, /not a medical device/i);
    const { qualifyCatalogEntry } = mods.catalogIdentity;
    const post = qualifyCatalogEntry({
      sourceRepoId: "OpenMed/OpenMed-NER-AnatomyDetect-ElectraMed-33M-v1-onnx-android",
      formats: ["onnx"],
      license: "apache-2.0",
      task: "token-classification",
    });
    assert.equal(post.highest_tier, "runtime_compatible");
    assert.equal(post.execution_status, "DISCOVERABLE");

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

    await disposeDefaultPipelines();
  } finally {
    mods.cleanup();
  }
});
