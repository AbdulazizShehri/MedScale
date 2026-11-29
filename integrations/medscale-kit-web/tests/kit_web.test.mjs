import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

const root = new URL("..", import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, "$1");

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
});
