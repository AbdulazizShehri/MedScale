// Product-identity guard (issue #182). Scans product-facing surfaces for stale
// or third-party-centred wording and checks that required license/provenance
// records exist. Historical specs, evidence and planning records are exempt:
// they document source history and must not be rewritten.
import { test } from "node:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";

const repo = new URL("../../../", import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, "$1");
const read = (p: string) => readFileSync(join(repo, p), "utf8");

function walk(dir: string): string[] {
  return readdirSync(join(repo, dir)).flatMap((name) => {
    const rel = join(dir, name);
    return statSync(join(repo, rel)).isDirectory() ? walk(rel) : [rel];
  });
}

// Product-facing surfaces: the README intro (before the engineering section),
// the desktop UI source, the HTML shell and the bundle metadata.
function productSurfaces(): Array<[string, string]> {
  const readme = read("README.md");
  const intro = readme.slice(0, readme.indexOf("## Working on MedScale"));
  const ui = walk("apps/desktop-tauri/src")
    .filter((p) => /\.(tsx?|css|html)$/.test(p) && !p.endsWith(".test.ts"))
    .map((p): [string, string] => [p, read(p)]);
  return [
    ["README.md (product intro)", intro],
    ["apps/desktop-tauri/index.html", read("apps/desktop-tauri/index.html")],
    ["apps/desktop-tauri/src-tauri/tauri.conf.json", read("apps/desktop-tauri/src-tauri/tauri.conf.json")],
    ["crates/medscale-desktop/ui/app.slint", read("crates/medscale-desktop/ui/app.slint")],
    ...ui,
  ];
}

const STALE: Array<[RegExp, string]> = [
  [/UI_VISUAL_SOURCE\s*=\s*v0/i, "stale v0 visual-source marker"],
  [/\b(?:openmed|mesc|medorigin|everhealth)\b/i, "retired project name in MedScale product surface"],
  [/strategic donor|capability floor/i, "third-party-centred positioning"],
  [/\bTauri App\b|vite\.svg|Vite \+ React|create-vite/i, "generator boilerplate"],
  [/ScaleFold/i, "superseded identity (#125)"],
  [/paired[- ]M\b|M0 76 50 0 100 76Z|M0 86\.60254/, "superseded paired-M logo (Logo 12, 2026-10-19)"],
  [/medscale-frames|M13\.5 390\.5|M209\.5 725/, "superseded Logo 12 frames (founder mark, 2026-11-05)"],
  [/lorem ipsum/i, "placeholder text"],
  [/\b\d[\d,]* (?:local |)models (?:run|available) locally\b/i, "bare model-count claim (Spec 103 R11)"],
];

test("product-facing surfaces carry no stale or third-party-centred identity", () => {
  const hits: string[] = [];
  for (const [file, text] of productSurfaces()) {
    for (const [pattern, why] of STALE) if (pattern.test(text)) hits.push(`${file}: ${why}`);
  }
  assert.deepEqual(hits, []);
});

test("active brand files never name a retired symbol", () => {
  const hits = walk("assets/brand").filter((f) => f.endsWith(".svg") && /Logo 12/.test(read(f)));
  assert.deepEqual(hits, []);
});

test("the founder symbol is one filled path, identical across every asset and runtime copy", () => {
  const brand = "assets/brand/";
  const mark = read(`${brand}mark-black.svg`);
  const symbolOf = (svg: string, file: string) => {
    const groups = svg.match(/<g id="medscale-symbol"[^>]*>(.*?)<\/g>/g) ?? [];
    assert.equal(groups.length, 1, `exactly one symbol group: ${file}`);
    const group = groups[0] ?? "";
    assert.match(group, /^<g id="medscale-symbol" transform="translate\([\d. ]+\) scale\([\d.]+\)" fill="#(?:000000|FFFFFF)" fill-rule="evenodd"><path d="[^"]+"\/><\/g>$/, file);
    return group.match(/ d="([^"]+)"/)?.[1] ?? "";
  };
  const path = symbolOf(mark, "mark-black.svg");
  assert.equal(path.match(/M/g)?.length, 4, "the trapezoid and three counters");
  assert.equal(path.match(/Z/g)?.length, 4, "every subpath is closed");
  assert.equal(path.match(/C/g)?.length, 4, "four rounded corners, sharp counters");
  assert.doesNotMatch(path, /[^MLCZ\d. -]/);
  const masters = readdirSync(join(repo, brand)).filter((f) => f.endsWith(".svg"));
  assert.ok(masters.length >= 16);
  for (const file of masters) {
    const svg = read(brand + file);
    assert.doesNotMatch(svg, /stroke|medscale-frames|<circle|Gradient|<filter|<image|<text|opacity/, file);
    if (!file.includes("wordmark")) assert.equal(symbolOf(svg, file), path, file);
    const allowed = /icon|favicon/.test(file) ? /^#(?:000000|FFFFFF|080808)$/ : /^#(?:000000|FFFFFF)$/;
    for (const color of svg.match(/#[0-9A-Fa-f]{6}/g) ?? []) assert.match(color, allowed, file);
  }
  assert.ok(read("assets/brand/source/geometry.json").includes(path));
  const component = read("apps/desktop-tauri/src/components/brand.tsx");
  assert.ok(component.includes(path), "desktop brand component geometry drift");
  assert.doesNotMatch(component, /stroke|weight/i);
  for (const [master, copy] of [
    ["mark-black.svg", "crates/medscale-desktop/ui/assets/medscale-mark.svg"],
    ["mark-white.svg", "crates/medscale-desktop/ui/assets/medscale-mark-white.svg"],
    ["medscale-app-icon-dark.svg", "crates/medscale-desktop/ui/assets/medscale-app-icon.svg"],
    ["medscale-app-icon-light.svg", "crates/medscale-desktop/ui/assets/medscale-app-icon-light.svg"],
    ["medscale-favicon.svg", "apps/desktop-tauri/public/favicon.svg"],
    ["mark-black.svg", "web/public/brand/mark-black.svg"],
    ["mark-white.svg", "web/public/brand/mark-white.svg"],
    ["medscale-app-icon-macos.svg", "web/public/brand/medscale-app-icon-macos.svg"],
    ["medscale-favicon.svg", "web/public/brand/medscale-favicon.svg"],
    ["medscale-horizontal-black.svg", "web/public/brand/medscale-horizontal-black.svg"],
    ["medscale-horizontal-white.svg", "web/public/brand/medscale-horizontal-white.svg"],
    ["medscale-wordmark-white.svg", "web/public/brand/medscale-wordmark-white.svg"],
    ["icons/icon.ico", "apps/desktop-tauri/src-tauri/icons/icon.ico"],
    ["icons/icon.icns", "apps/desktop-tauri/src-tauri/icons/icon.icns"],
    ["icons/icon.ico", "web/public/favicon.ico"],
    ["icons/favicon-32.png", "web/public/brand/favicon-32.png"],
    ["icons/apple-touch-icon.png", "web/public/brand/apple-touch-icon.png"],
  ] as const) {
    assert.ok(readFileSync(join(repo, brand, master)).equals(readFileSync(join(repo, copy))), `runtime copy drift: ${copy}`);
  }
});

test("product name and window title are MedScale", () => {
  const conf = JSON.parse(read("apps/desktop-tauri/src-tauri/tauri.conf.json"));
  assert.equal(conf.productName, "MedScale");
  assert.ok(conf.app.windows.every((w: { title: string }) => w.title === "MedScale"));
  assert.match(read("apps/desktop-tauri/index.html"), /<title>MedScale[^<]*<\/title>/);
});

test("MedScale catalog and model evaluation do not brand product features as competitors", () => {
  const models = read("apps/desktop-tauri/src/pages/Intelligence.tsx");
  assert.match(models, />MedScale Catalog<\/button>/);
  assert.doesNotMatch(models, />Catalog\s*<span[^>]*>OpenMed/i);
  assert.doesNotMatch(models, /MedScale vs OpenMed · static ledger/);
  assert.doesNotMatch(models, /OpenMed-compatible \(ONNX decoder\)/);
  // Preserve exact repository IDs in the Core data contract; display only a friendly alias.
  assert.match(models, /catalogDisplayName\(r\.repo_id\)/);
  assert.match(models, /r\.medscale_id/);
  assert.match(models, /p\.commit\.slice\(0, 12\)/);
  assert.doesNotMatch(models, />\{p\.repository\} @/);
});

test("legacy reference presentation uses MedScale labels for the evidence workspace", () => {
  const slint = read("crates/medscale-desktop/ui/app.slint");
  assert.match(slint, /MedScale Evidence Center/);
  assert.match(slint, /MedScale evidence ledger/);
  assert.doesNotMatch(slint, /MedScale × OpenMed/);
  assert.doesNotMatch(slint, /Pinned OpenMed evidence/);
});
test("MedScale cache and CLI display labels avoid superseded product-source names", () => {
  const commands = read("apps/desktop-tauri/src-tauri/src/cmd_ops.rs");
  assert.match(commands, /bundled_catalog_metadata|BUNDLED_CATALOG_SENTINEL/);
  assert.doesNotMatch(commands, /\.join\("openmed-v3\.0\.0-models\.jsonl"\)/);
  const cli = read("crates/medscale-cli/src/main.rs");
  assert.match(cli, /"medscale_research_artifact: present=/);
  assert.doesNotMatch(cli, /"mesc_artifact: present=/);
});
test("renamed MedScale model-catalog path preserves original pinned bytes and legal notices", () => {
  const target = "third_party/medscale-model-catalog-v3/";
  const expected = [
    ["models.jsonl", "805e79f7db5514cf308c6deffa67d72c4ce9a59bf4e54487d2783eecbb1e34ab"],
    ["LICENSE", "c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4"],
    ["NOTICE", "94bcb50459cf2603cb9ce8cbdeb00b0e09ebd82616844c87931ce7270e4ba1c2"],
  ] as const;
  for (const [file, hash] of expected) {
    assert.equal(createHash("sha256").update(readFileSync(join(repo, target, file))).digest("hex"), hash);
  }
  const commands = read("apps/desktop-tauri/src-tauri/src/cmd_ops.rs");
  assert.match(commands, /bundled_catalog_metadata/);
  assert.doesNotMatch(commands, /third_party\/openmed-v3\.0\.0/);
  const coreCatalog = read("crates/medscale-core/src/model_catalog.rs");
  assert.match(coreCatalog, /third_party\/medscale-model-catalog-v3\/models\.jsonl/);
  assert.doesNotMatch(coreCatalog, /third_party\/openmed-v3\.0\.0/);
  const packager = read("scripts/package-tauri-preview.ps1");
  assert.match(packager, /licenses\/medscale-model-catalog-v3/);
  assert.doesNotMatch(packager, /licenses\/openmed-v3\.0\.0/);
});

test("license, provenance and release notice sources are present", () => {
  assert.ok(existsSync(join(repo, "LICENSE")));
  assert.match(read("LICENSE"), /Apache License/);
  assert.ok(walk("third_party/provenance").length > 0);
  assert.ok(existsSync(join(repo, "assets/brand/fonts/Inter-OFL.txt")));
  assert.ok(existsSync(join(repo, "assets/brand/fonts/JetBrainsMono-OFL.txt")));
  assert.ok(existsSync(join(repo, "assets/brand/fonts/NotoSansArabic-OFL.txt")));
  assert.ok(existsSync(join(repo, "assets/brand/fonts/NotoSansArabic-Variable.ttf")));
  // NOTICE.md and the SBOM are generated into every release set and checked by
  // scripts/verify-tauri-release.ps1; their generators must exist.
  assert.ok(existsSync(join(repo, "scripts/package-tauri-preview.ps1")));
  assert.ok(existsSync(join(repo, "scripts/package-tauri-release.ps1")));
});

test("desktop catalog identity derivation covers all 2266 models without collisions or donor tokens", async () => {
  const { deriveMedScaleCatalogIdentity, formatCatalogProvenance } = await import("./model-identity.ts");
  const raw = read("third_party/medscale-model-catalog-v3/models.jsonl")
    .split(/\r?\n/)
    .filter((line) => line.trim().length > 0);
  assert.equal(raw.length, 2266);
  const cids = new Set<string>();
  const names = new Set<string>();
  let canonical = "";
  for (const line of raw) {
    const row = JSON.parse(line) as { repo_id: string };
    const id = deriveMedScaleCatalogIdentity(row.repo_id);
    const pubLower = id.source_publisher.toLowerCase();
    assert.ok(id.medscale_catalog_id.startsWith("medscale/"), id.medscale_catalog_id);
    assert.ok(id.display_name.startsWith("MedScale "), id.display_name);
    assert.ok(
      !id.medscale_catalog_id.split(/[^a-z0-9]+/).includes(pubLower),
      `publisher leaked in ${id.medscale_catalog_id}`,
    );
    assert.ok(
      !id.display_name.toLowerCase().split(/[^a-z0-9]+/).includes(pubLower),
      `publisher leaked in ${id.display_name}`,
    );
    assert.ok(!cids.has(id.medscale_catalog_id), `duplicate cid: ${id.medscale_catalog_id}`);
    assert.ok(!names.has(id.display_name), `duplicate display_name: ${id.display_name}`);
    cids.add(id.medscale_catalog_id);
    names.add(id.display_name);
    canonical += `${id.source_repo_id}\t${id.medscale_catalog_id}\t${id.display_name}\n`;
  }
  assert.equal(
    createHash("sha256").update(canonical).digest("hex"),
    "4ff5eb3ad3d74f3132fa11f707e8f8b09110d80b675ff8185cca0b23b02bd648",
  );
  const sample = deriveMedScaleCatalogIdentity("OpenMed/OpenMed-ZeroShot-NER-Anatomy-Medium-209M");
  assert.equal(sample.medscale_catalog_id, "medscale/anatomy-medium-209m");
  assert.equal(sample.display_name, "MedScale Anatomy Medium — 209M");
  const prov = formatCatalogProvenance(sample.source_repo_id, sample.source_publisher, "apache-2.0");
  assert.match(prov, /does not claim original authorship/);
  assert.match(prov, /OpenMed\/OpenMed-ZeroShot-NER-Anatomy-Medium-209M/);
});
