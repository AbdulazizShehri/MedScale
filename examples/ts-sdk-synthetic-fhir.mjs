import { readFile } from "node:fs/promises";
import { deriveMedScaleCatalogIdentity } from "../integrations/medscale-sdk-ts/dist/index.js";

const catalog = new URL("../third_party/medscale-model-catalog-v3/models.jsonl", import.meta.url);

// Invented resources only. This is a structural inventory, not a FHIR validator.
const syntheticBundle = {
  resourceType: "Bundle",
  type: "collection",
  entry: [
    { resource: { resourceType: "Basic", id: "synthetic-note-1", code: { text: "Example only" } } },
    { resource: { resourceType: "Organization", id: "synthetic-org-1", name: "Example Organization" } },
    { resource: { resourceType: "Basic", id: "synthetic-note-2", code: { text: "Example only" } } },
  ],
};

const alias = process.argv[2] ?? "medscale/anatomy-medium-209m";
if (!/^medscale\/[a-z0-9][a-z0-9-]*$/.test(alias)) {
  throw new Error("Expected a catalog alias in the form medscale/<slug>.");
}

const resources = new Map();
for (const { resource } of syntheticBundle.entry) {
  const type = resource.resourceType;
  resources.set(type, (resources.get(type) ?? 0) + 1);
}

const rows = (await readFile(catalog, "utf8")).split(/\r?\n/).filter(line => line.trim());
const identity = rows
  .map(line => deriveMedScaleCatalogIdentity(JSON.parse(line).repo_id))
  .find(entry => entry.medscale_catalog_id === alias);

if (!identity) {
  console.error("No entry for " + alias + " in the checked-in catalog.");
  process.exitCode = 1;
} else {
  console.log(JSON.stringify({
    fixture: "synthetic FHIR R4 collection",
    resources: Object.fromEntries(resources),
    catalog: {
      alias: identity.medscale_catalog_id,
      upstream: identity.source_repo_id,
    },
    modelDownloaded: false,
    modelExecuted: false,
  }, null, 2));
}
