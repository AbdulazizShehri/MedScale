// Safe, fail-closed release activation helper for medscale.si.
//
// Default mode is dry-run: validates the candidate inventory and builds the
// manifest in memory while leaving src/lib/release-manifest.json ("release": null)
// and src/lib/release.ts (QUALIFIED_RELEASE_TAGS = []) untouched.
//
// Pass --apply ONLY after the founder has created an immutable GitHub Release
// and posted the unedited APPROVE + SIGNING comment. Under --apply, this script
// writes both files, verifies every record and downloadable byte via
// verifyReleaseRecords + verifyPlatformAssets, and automatically rolls back
// both files if any verification check fails.
//
// Usage:
//   node --experimental-strip-types scripts/activate-release.mjs \
//     <artifact-inventory.json> <tag> <approval-comment-url> [signing-comment-url] [--apply]
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { checkedManifest } from "../src/lib/release-manifest-gen.ts";
import { verifyPlatformAssets, verifyReleaseRecords } from "../src/lib/release-verify.ts";

const GATE_RE = /export const QUALIFIED_RELEASE_TAGS: readonly string\[\] = \[([^\]]*)\];/;
const TRACKING_ISSUE_RE = /^https:\/\/github\.com\/AbdulazizShehri\/MedScale\/(issues|pull)\/\d+$/;

export async function runActivateRelease(
  argv,
  options = {},
) {
  const apply = argv.includes("--apply");
  const positional = argv.filter((arg) => arg !== "--apply");
  const [inventoryPath, tag, founderApproval, signingDecision] = positional;
  if (!inventoryPath || !tag || !founderApproval) {
    throw new Error(
      "usage: activate-release.mjs <artifact-inventory.json> <tag> <approval-comment-url> [signing-comment-url] [--apply]",
    );
  }

  const isBareTrackingIssue = TRACKING_ISSUE_RE.test(founderApproval);
  const isSigningBareTrackingIssue = typeof signingDecision === "string" && TRACKING_ISSUE_RE.test(signingDecision);
  const isPlaceholderComment = founderApproval.endsWith("#issuecomment-0") || (typeof signingDecision === "string" && signingDecision.endsWith("#issuecomment-0"));
  if (apply && (isBareTrackingIssue || isSigningBareTrackingIssue || isPlaceholderComment)) {
    throw new Error("--apply requires a real unedited founder approval comment URL (#issuecomment-<ID>)");
  }
  const effectiveApproval = !apply && isBareTrackingIssue ? `${founderApproval}#issuecomment-0` : founderApproval;
  const effectiveSigningDecision = !apply && isSigningBareTrackingIssue
    ? `${signingDecision}#issuecomment-0`
    : signingDecision;

  const webRoot = path.resolve(options.webRoot ?? process.cwd());
  const log = options.log ?? console.log;
  const manifestPath = path.join(webRoot, "src/lib/release-manifest.json");
  const releaseTsPath = path.join(webRoot, "src/lib/release.ts");

  const inventory = JSON.parse(fs.readFileSync(path.resolve(inventoryPath), "utf8"));
  const manifest = checkedManifest(inventory, { tag, founderApproval: effectiveApproval, signingDecision: effectiveSigningDecision });
  const platformKeys = Object.keys(manifest.release.platforms);

  if (!apply) {
    const currentManifest = JSON.parse(fs.readFileSync(manifestPath, "utf8"));
    const currentReleaseTs = fs.readFileSync(releaseTsPath, "utf8");
    const gateMatch = GATE_RE.exec(currentReleaseTs);
    const activeTags = gateMatch ? gateMatch[1].split(",").map((t) => t.trim()).filter(Boolean) : [];
    if (isBareTrackingIssue || isPlaceholderComment) {
      log(`DRY_RUN_PLACEHOLDER_APPROVAL: validated manifest shape against tracking issue ${founderApproval}; online founder comment verification runs only with --apply and a real #issuecomment-<ID> URL.`);
    }
    log(`DRY_RUN_OK tag=${tag} source_sha=${manifest.release.sourceSha} platforms=${platformKeys.length} active_manifest_release=${String(currentManifest.release)} qualified_tags=${JSON.stringify(activeTags)}`);
    log("No files modified. After founder publishes immutable GitHub Release and posts APPROVE/SIGNING comment, run with --apply.");
    return { applied: false, rolledBack: false, platformCount: platformKeys.length, manifest };
  }

  const backupManifest = fs.readFileSync(manifestPath, "utf8");
  const backupReleaseTs = fs.readFileSync(releaseTsPath, "utf8");
  const gateMatch = GATE_RE.exec(backupReleaseTs);
  if (!gateMatch) {
    throw new Error("QUALIFIED_RELEASE_TAGS not found in src/lib/release.ts");
  }
  const tags = gateMatch[1].split(",").map((t) => t.trim()).filter(Boolean);
  if (!tags.includes(JSON.stringify(tag))) tags.push(JSON.stringify(tag));

  const nextManifestText = JSON.stringify(manifest, null, 2) + "\n";
  const nextReleaseTsText = backupReleaseTs.replace(
    GATE_RE,
    `export const QUALIFIED_RELEASE_TAGS: readonly string[] = [${tags.join(", ")}];`,
  );

  const rollback = () => {
    fs.writeFileSync(manifestPath, backupManifest, "utf8");
    fs.writeFileSync(releaseTsPath, backupReleaseTs, "utf8");
  };

  try {
    fs.writeFileSync(manifestPath, nextManifestText, "utf8");
    fs.writeFileSync(releaseTsPath, nextReleaseTsText, "utf8");

    const fetcher = options.fetcher ?? fetch;
    const failures = [...(await verifyReleaseRecords(manifest.release, fetcher))];
    for (const key of platformKeys) {
      failures.push(...(await verifyPlatformAssets(manifest.release, key, fetcher)));
    }
    if (failures.length > 0) {
      rollback();
      throw new Error("activation verification failed (rolled back):\n- " + failures.join("\n- "));
    }
  } catch (err) {
    rollback();
    throw err;
  }

  log(`ACTIVATED tag=${tag} source_sha=${manifest.release.sourceSha} platforms=${platformKeys.length}`);
  log("Next: npm run build && npm run check, then trigger workflow_dispatch on website.yml.");
  return { applied: true, rolledBack: false, platformCount: platformKeys.length, manifest };
}

const isEntrypoint = process.argv[1] && path.resolve(process.argv[1]) === path.resolve(fileURLToPath(import.meta.url));
if (isEntrypoint) {
  runActivateRelease(process.argv.slice(2)).catch((err) => {
    console.error(err instanceof Error ? err.message : String(err));
    process.exit(1);
  });
}
