// Static-export verification for the MedScale website. Run after `next build`.
// Checks all 46 EN/AR routes + 404.html, brand/font/catalog assets, RTL attributes,
// disclosures, the release gate, size budgets, and strict internal/external link safety.
import fs from "node:fs";
import path from "node:path";
import { hasPublisherToken } from "../src/lib/model-identity.ts";
import { QUALIFIED_RELEASE_TAGS, formatSize, releaseAssetUrl, validateRelease } from "../src/lib/release.ts";

const root = process.cwd();
const out = path.join(root, "out");
const base = process.env.NEXT_PUBLIC_SITE_BASE_PATH || "";
const failures = [];
const check = (ok, msg) => {
  if (!ok) failures.push(msg);
};
const read = (p) => fs.readFileSync(p, "utf8");

check(fs.existsSync(out), "next export output missing (run next build first)");

const pages = [
  "index.html",
  "product/index.html",
  "product/desktop/index.html",
  "product/intelligence/index.html",
  "product/medagent/index.html",
  "product/documents/index.html",
  "product/interoperability/index.html",
  "solutions/index.html",
  "models/index.html",
  "research/index.html",
  "developers/index.html",
  "developers/cli/index.html",
  "developers/api-mcp/index.html",
  "developers/sdks/index.html",
  "privacy/index.html",
  "benchmarks/index.html",
  "changelog/index.html",
  "security/index.html",
  "faq/index.html",
  "about/index.html",
  "docs/index.html",
  "community/index.html",
  "download/index.html",
  "ar/index.html",
  "ar/product/index.html",
  "ar/product/desktop/index.html",
  "ar/product/intelligence/index.html",
  "ar/product/medagent/index.html",
  "ar/product/documents/index.html",
  "ar/product/interoperability/index.html",
  "ar/solutions/index.html",
  "ar/models/index.html",
  "ar/research/index.html",
  "ar/developers/index.html",
  "ar/developers/cli/index.html",
  "ar/developers/api-mcp/index.html",
  "ar/developers/sdks/index.html",
  "ar/privacy/index.html",
  "ar/benchmarks/index.html",
  "ar/changelog/index.html",
  "ar/security/index.html",
  "ar/faq/index.html",
  "ar/about/index.html",
  "ar/docs/index.html",
  "ar/community/index.html",
  "ar/download/index.html",
  "404.html",
  "sitemap.xml",
  "robots.txt",
];
for (const p of pages) check(fs.existsSync(path.join(out, p)), `missing output ${p}`);

for (const a of [
  "brand/medscale-horizontal-white.svg",
  "brand/mark-white.svg",
  "brand/medscale-favicon.svg",
  "brand/apple-touch-icon.png",
  "og.png",
  "fonts/Inter-OFL.txt",
  "fonts/JetBrainsMono-OFL.txt",
  "data/models-index.json",
]) {
  check(fs.existsSync(path.join(out, a)), `missing asset ${a}`);
}

const cssBytes = fs.statSync(path.join(root, "src/app/globals.css")).size;
check(cssBytes > 4096 && cssBytes <= 28 * 1024, `globals.css out of expected size bounds (4KB..28KB): ${cssBytes} bytes`);
const idxBytes = fs.statSync(path.join(root, "public/data/models-index.json")).size;
check(idxBytes <= 500 * 1024, `models-index.json exceeded 500 KB budget (${idxBytes} bytes)`);

// The website logo must match the brand master byte for byte.
const master = path.join(root, "..", "assets", "brand", "medscale-horizontal-white.svg");
if (fs.existsSync(master)) {
  check(read(master) === read(path.join(root, "public/brand/medscale-horizontal-white.svg")), "web logo differs from assets/brand master");
}

// Release gate and download honesty.
const fixture = process.argv.includes("--fixture");
const raw = JSON.parse(read(path.join(root, "src/lib/release-manifest.json")));
const verdict = validateRelease(raw, fixture ? ["v0.0.0-beta.0"] : QUALIFIED_RELEASE_TAGS);
check(verdict.errors.length === 0, `release manifest refused: ${verdict.errors.join("; ")}`);
const offered = Object.values(verdict.release?.platforms ?? {});
if (!fixture) {
  check(raw.release === null || !String(raw.release.tag).startsWith("v0.0.0"), "the fixture release must never ship");
  check((raw.release === null) === (QUALIFIED_RELEASE_TAGS.length === 0), "release gate and manifest must change together");
}
const allowedAssets = new Set(offered.flatMap((p) => [p.url, ...Object.values(p.companions).map((f) => releaseAssetUrl(verdict.release.tag, f))]));

// Exact host and repository: prefix checks could accept lookalike domains.
const INSTALLER = /\.(exe|msi|dmg|pkg|appimage|deb|rpm)$/i;
function checkExternal(rel, href) {
  let url;
  try {
    url = new URL(href);
  } catch {
    check(false, `${rel}: unparsable link ${href}`);
    return;
  }
  const repo = /^\/AbdulazizShehri\/MedScale(\/|$)/.test(url.pathname);
  const allowed =
    url.protocol === "https:" &&
    ((url.hostname === "github.com" && (repo || /^\/sponsors\/AbdulazizShehri(\/|$)/.test(url.pathname))) ||
      (url.hostname === "abdulazizshehri.github.io" && /^\/MedScale(\/|$)/.test(url.pathname)) ||
      href === "https://huggingface.co/spaces/MedScale/MedScale" ||
      url.hostname === "medscale.si");
  check(allowed, `${rel}: unexpected external link ${href}`);
  const isAsset = url.pathname.includes("/releases/download/") || url.pathname.includes("/releases/latest") || INSTALLER.test(url.pathname);
  if (isAsset && !allowedAssets.has(href)) check(false, `${rel}: links an unapproved release asset ${href}`);
}

const files = [];
(function walk(d) {
  for (const e of fs.readdirSync(d, { withFileTypes: true })) {
    const f = path.join(d, e.name);
    e.isDirectory() ? walk(f) : f.endsWith(".html") && files.push(f);
  }
})(out);

const resolve = (href) => {
  let p = href.split("#")[0].split("?")[0];
  if (base && !p.startsWith(base + "/") && p !== base) return null;
  p = p.slice(base.length) || "/";
  const target = path.join(out, decodeURIComponent(p));
  return [target, path.join(target, "index.html"), target + ".html"].some((t) => fs.existsSync(t) && fs.statSync(t).isFile());
};

for (const f of files) {
  const rel = path.relative(out, f).replaceAll("\\", "/");
  const html = read(f);
  if (rel.startsWith("ar/")) {
    check(html.includes('<html lang="ar"') && html.includes('dir="rtl"'), `${rel}: missing lang="ar" dir="rtl"`);
  } else {
    check(html.includes('<html lang="en"'), `${rel}: missing lang="en"`);
  }
  const starLabel = rel.startsWith("ar/") ? "أضف نجمة على GitHub" : "Star on GitHub";
  const header = html.match(/<header\b[^>]*>([\s\S]*?)<\/header>/)?.[1] ?? "";
  check(
    [...header.matchAll(/<a\b[^>]*>/g)].some(([tag]) =>
      tag.includes('href="https://github.com/AbdulazizShehri/MedScale"') && tag.includes(`aria-label="${starLabel}"`)
    ),
    `${rel}: missing localized GitHub star link in header`,
  );
  check(html.includes('id="main"'), `${rel}: missing skip-link target`);
  check(!/<script[^>]+src="https?:/i.test(html), `${rel}: loads a remote script`);
  check(
    ![...html.matchAll(/<link[^>]+>/gi)].some(([tag]) => /rel="(stylesheet|preload|modulepreload|preconnect)"/i.test(tag) && /href="https?:/i.test(tag)),
    `${rel}: loads a remote stylesheet or preload`,
  );
  check(!/fonts\.googleapis|fonts\.gstatic/i.test(html), `${rel}: uses a remote font service`);
  for (const [, href] of html.matchAll(/(?<![a-zA-Z0-9_-])(?:href|src)="([^"]+)"/g)) {
    if (/^(https?:|mailto:|#|data:)/.test(href)) {
      if (/^https?:/.test(href)) checkExternal(rel, href.replaceAll("&amp;", "&"));
      continue;
    }
    if (!href.startsWith("/")) continue;
    check(resolve(href) === true, `${rel}: broken internal link ${href}${base && !href.startsWith(base) ? " (missing base path)" : ""}`);
  }
  for (const [, dataHref] of html.matchAll(/\bdata-href="([^"]+)"/g)) {
    for (const part of dataHref.trim().split(/\s+/)) {
      if (part.startsWith("/")) check(resolve(part) === true, `${rel}: broken inline stylesheet ref ${part}`);
    }
  }
}

const scripts = [];
(function walk(d) {
  for (const e of fs.readdirSync(d, { withFileTypes: true })) {
    const f = path.join(d, e.name);
    e.isDirectory() ? walk(f) : /\.(js|txt)$/.test(f) && scripts.push(f);
  }
})(out);
for (const f of scripts) {
  const rel = path.relative(out, f);
  const body = read(f);
  check(!/api\.github\.com|releases\/latest/i.test(body), `${rel}: depends on a mutable release lookup`);
  for (const [href] of body.matchAll(/https:\/\/[A-Za-z0-9.-]+\/[^\s"'`\\<>]*\/releases\/download\/[^\s"'`\\<>]*/g)) {
    if (!href.includes("${")) check(allowedAssets.has(href), `${rel}: names an unapproved release asset ${href}`);
  }
}

const home = read(path.join(out, "index.html"));
const product = read(path.join(out, "product/index.html"));
const dl = read(path.join(out, "download/index.html")).replaceAll("<!-- -->", "");
check(home.includes("synthetic workspaces + licensed nonpatient audio"), "home: accurate preview data scope missing");
check(home.includes("real patient records, clinical decisions and production deployments are not authorized"), "home: patient/clinical restriction missing");
check(product.includes("Synthetic workspaces and user-approved licensed nonpatient audio"), "product: supported nonpatient audio disclosure missing");
check(product.includes("Real patient data and clinical decisions are not authorized"), "product: patient/clinical restriction missing");
check(!/synthetic data only/i.test(home + product + dl), "site: inaccurate synthetic-only product claim reintroduced");
check(home.includes("Real screenshot"), "home: screenshot provenance label missing");
check(home.includes("Interactive example"), "home: interactive example label missing");
if (offered.length === 0) {
  check(dl.includes("There is no qualified public installer yet"), "download: release status missing");
  check(!/Download for (Windows|Mac)/.test(dl), "download: offers an installer with no release");
} else {
  for (const p of offered) {
    check(dl.includes(p.url), `download: missing link to ${p.fileName}`);
    check(dl.includes(p.sha256), `download: missing SHA-256 for ${p.fileName}`);
    check(dl.includes(formatSize(p.size)), `download: missing size for ${p.fileName}`);
  }
  check(dl.includes(`MedScale ${verdict.release.version}`), "download: version label missing");
  check(dl.includes(verdict.release.sourceSha), "download: source commit missing");
  check(dl.includes("Report a problem"), "download: support link missing");
  check(dl.includes("Real patient records and clinical decisions aren"), "download: patient data restriction missing");
  check(!dl.includes("Signed with Apple Developer ID") || offered.some((p) => p.signing === "developer-id-notarized"), "download: claims notarization no installer has");
}
check(dl.includes("Not a production release"), "download: production disclaimer missing");

const arHome = read(path.join(out, "ar/index.html"));
const arProduct = read(path.join(out, "ar/product/index.html"));
const arDl = read(path.join(out, "ar/download/index.html")).replaceAll("<!-- -->", "");
check(arHome.includes("غير مصرح في هذه المرحلة") && arHome.includes("مساحات العمل الاصطناعية"), "ar/home: missing Arabic scope/authorization disclosure");
check(arProduct.includes("غير مصرح") && arProduct.includes("الصوت المرخص"), "ar/product: missing Arabic licensed nonpatient audio / clinical restriction disclosure");
check(!/غير مرضي/.test(arHome + arProduct + arDl), "ar: ambiguous 'غير مرضي' phrasing reintroduced");

const modelsHtml = read(path.join(out, "models/index.html")).replaceAll("<!-- -->", "");
const arModelsHtml = read(path.join(out, "ar/models/index.html")).replaceAll("<!-- -->", "");
check(!modelsHtml.includes("<th>Source Repository</th>"), "models: stale Source Repository column header present");
check(modelsHtml.includes("<th>Model</th>"), "models: missing primary Model column header");
check(modelsHtml.includes("Source, License &amp; Provenance"), "models: missing Source, License & Provenance section");
check(!arModelsHtml.includes("<th>معرّف النموذج المصدري</th>"), "ar/models: stale Arabic Source Repository column header present");
check(arModelsHtml.includes("<th>النموذج</th>"), "ar/models: missing primary Arabic Model column header");
check(arModelsHtml.includes("المصدر والترخيص وسلسلة النسب"), "ar/models: missing Arabic provenance section");

const modelsIdx = JSON.parse(read(path.join(root, "public/data/models-index.json")));
const publishers = [...new Set(modelsIdx.rows.map((r) => String(r[0]).split("/")[0].toLowerCase()))].filter(Boolean);
for (const [label, html] of [["models", modelsHtml], ["ar/models", arModelsHtml]]) {
  const titleMatches = [...html.matchAll(/data-model-title="true"[^>]*>([\s\S]*?)<\/button>/g)];
  check(titleMatches.length >= 24, `${label}: expected SSR featured model titles, found ${titleMatches.length}`);
  for (const [, rawTitle] of titleMatches) {
    const plain = rawTitle.replace(/<[^>]+>/g, "").trim();
    check(plain.startsWith("MedScale "), `${label}: rendered primary model title must use MedScale display name, got "${plain}"`);
    check(!publishers.some((pub) => hasPublisherToken(plain, pub)), `${label}: upstream publisher prefix leaked into primary title "${plain}"`);
  }
}

if (failures.length) {
  console.error("FAIL\n- " + failures.join("\n- "));
  process.exit(1);
}
console.log(
  `PASS: ${files.length} HTML pages, base path "${base || "/"}", internal links & assets resolve, globals.css ${(cssBytes / 1024).toFixed(1)}KB, index ${(idxBytes / 1024).toFixed(1)}KB, release gate ${offered.length ? "open for " + verdict.release.tag : "closed"}, disclosures present`,
);
