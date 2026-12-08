import test from "node:test";
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { createInterface } from "node:readline";
import { join } from "node:path";

import { MedScaleClient } from "../dist/index.js";

function resolveMedscaleBin() {
  const fromEnv = process.env.MEDSCALE_BIN;
  if (fromEnv && existsSync(fromEnv)) {
    return fromEnv;
  }
  const repoRoot = join(new URL("../..", import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, "$1"), "..");
  for (const rel of [
    "target/release/medscale.exe",
    "target/release/medscale",
    "target/debug/medscale.exe",
    "target/debug/medscale",
  ]) {
    const candidate = join(repoRoot, rel);
    if (existsSync(candidate)) {
      return candidate;
    }
  }
  return null;
}

test("MedScaleClient round-trips live medscale serve with Bearer auth and Keep-Alive", async (t) => {
  const bin = resolveMedscaleBin();
  if (!bin) {
    t.skip("MEDSCALE_BIN not built; set MEDSCALE_BIN to run live serve test");
    return;
  }

  const token = "sdk-live-token-16chars";
  const proc = spawn(
    bin,
    [
      "serve",
      "--bind",
      "127.0.0.1:0",
      "--max-requests",
      "9",
      "--auth-token",
      token,
      "--json",
    ],
    { stdio: ["ignore", "pipe", "pipe"] },
  );

  let stderr = "";
  proc.stderr.on("data", (chunk) => {
    stderr += chunk.toString();
  });

  const rl = createInterface({ input: proc.stdout });
  const exitPromise = new Promise((resolve) => proc.once("exit", resolve));
  try {
    const listenLine = await new Promise((resolve, reject) => {
      const timer = setTimeout(
        () => reject(new Error(`timed out waiting for medscale serve (${stderr})`)),
        10_000,
      );
      rl.once("line", (line) => {
        clearTimeout(timer);
        resolve(line);
      });
      proc.once("exit", (code) => {
        clearTimeout(timer);
        reject(new Error(`medscale serve exited early (${code}): ${stderr}`));
      });
    });

    const listen = JSON.parse(listenLine);
    const baseUrl = `http://${listen.listening}`;
    const client = new MedScaleClient({
      baseUrl,
      authToken: token,
    });

    // Unauthenticated client must receive HTTP 401 unauthorized on protected endpoints.
    const unauthClient = new MedScaleClient({ baseUrl });
    await assert.rejects(
      unauthClient.readyz(),
      (err) => err?.status === 401,
    );

    const health = await client.health();
    assert.equal(health.status, "ok");

    const ready = await client.readyz();
    assert.equal(ready.status, "ready");

    const loaded = await client.loadedModels();
    assert.ok(Array.isArray(loaded.models));
    assert.equal(loaded.count, 0);

    const skills = await client.skills();
    assert.ok(skills);

    const deid = await client.deidentify({
      text: "Synthetic SSN 123-45-6789 email jane@example.invalid.",
      policy: "saudi_pdpl",
    });
    assert.equal(deid.receipt_verified, true);
    assert.ok(deid.redacted_text && !deid.redacted_text.includes("123-45-6789"));

    const analyzed = await client.analyze({
      text: "ASSESSMENT: No acute fever or cough.",
    });
    assert.ok(Array.isArray(analyzed.sections));

    const gov = await client.governAgent({
      operation: "validate_graph",
      nodes: [{ action_id: "step-1", tool_id: "tool:medscale.clinical/extract@1.0.0", depends_on: [] }],
    });
    assert.ok(gov);

    const ac = new AbortController();
    ac.abort();
    await assert.rejects(
      client.analyze({ text: "aborted" }, { signal: ac.signal }),
      (err) => err?.name === "AbortError",
    );

    const wf = await client.workflowPreflight({
      schema_version: "medscale.service.workflow_request.v1",
      run_id: "run_0123456789abcdef0123456789abcdef",
      workflow_id: "workflow:medscale.clinical/draft-review@1.0.0",
      action_digest: "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
      expected_state_digest: null,
      request_id: null,
    });
    assert.equal(wf.phase, "waiting-review");
    assert.equal(wf.committed_effect_count, 0);
    assert.equal(wf.proposed_effect_count, 1);

    const exitCode = proc.exitCode !== null ? proc.exitCode : await exitPromise;
    assert.equal(exitCode, 0);
  } finally {
    rl.close();
    if (proc.exitCode === null) {
      proc.kill();
    }
  }
});
