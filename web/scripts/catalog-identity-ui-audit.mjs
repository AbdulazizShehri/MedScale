// Semantic UI-level verification for English (/models/) and Arabic RTL (/ar/models/) Model Explorer pages.
import assert from "node:assert/strict";
import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import { chromium } from "playwright-core";
import { hasPublisherToken } from "../src/lib/model-identity.ts";

const out = path.resolve("out");
const types = {
  ".html": "text/html",
  ".js": "text/javascript",
  ".css": "text/css",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".webp": "image/webp",
  ".woff2": "font/woff2",
  ".json": "application/json",
};

const DISALLOWED_DISPLAY_PREFIXES = JSON.parse(fs.readFileSync(path.resolve("public/data/models-index.json"), "utf8"))
  .rows.map((r) => String(r[0]).split("/")[0].toLowerCase())
  .filter((v, i, a) => v && a.indexOf(v) === i);

const server = http.createServer((req, res) => {
  let p = path.join(out, decodeURIComponent(req.url.split("?")[0]));
  if (fs.existsSync(p) && fs.statSync(p).isDirectory()) p = path.join(p, "index.html");
  if (!fs.existsSync(p)) {
    res.writeHead(404);
    res.end();
    return;
  }
  res.writeHead(200, { "content-type": types[path.extname(p)] || "application/octet-stream" });
  fs.createReadStream(p).pipe(res);
});

await new Promise((r) => server.listen(0, "127.0.0.1", r));
const origin = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({
  channel: process.env.AUDIT_BROWSER === "chrome" ? "chrome" : "msedge",
  headless: true,
});

const ctx = await browser.newContext({
  viewport: { width: 1440, height: 900 },
  permissions: ["clipboard-read", "clipboard-write"],
});
const page = await ctx.newPage();

async function auditCatalogRoute(route, isAr) {
  await page.goto(`${origin}${route}`, { waitUntil: "networkidle" });
  await page.waitForSelector("[data-model-title='true']");

  // Wait for lazy full 2,266-model hydration.
  await page.getByText(isAr ? /إجمالي الفهرس 2266/ : /2,266 indexed locally/i).waitFor({ timeout: 10000 });

  // 1. Verify column header is Model / النموذج (not Source Repository).
  const firstTh = ((await page.locator("table.spec-table thead th").first().textContent()) || "").trim();
  assert.equal(firstTh, isAr ? "النموذج" : "Model", `${route}: unexpected primary column header "${firstTh}"`);

  // 2. Verify all visible primary model titles use MedScale display names and contain zero donor tokens.
  const titles = (await page.locator("[data-model-title='true']").allTextContents()).map((t) => t.trim());
  assert.equal(titles.length, 50, `${route}: page 1 should render 50 model rows`);
  for (const title of titles) {
    assert.ok(title.startsWith("MedScale "), `${route}: row title must start with MedScale, got "${title}"`);
    assert.ok(!DISALLOWED_DISPLAY_PREFIXES.some((pub) => hasPublisherToken(title, pub)), `${route}: publisher prefix leaked in row title "${title}"`);
  }

  // 3. Verify Inspector starts on an executed permissive model and displays Source, License & Provenance clearly.
  const provenanceText = ((await page.locator("[data-provenance-panel='true']").textContent()) || "").trim();
  assert.ok(
    provenanceText.includes("Source, License & Provenance") || provenanceText.includes("المصدر والترخيص وسلسلة النسب"),
    `${route}: missing provenance panel heading`,
  );
  assert.ok(/[A-Za-z0-9._-]+\/[A-Za-z0-9._-]+/.test(provenanceText), `${route}: provenance panel must retain immutable source_repo_id`);
  assert.ok(
    /MedScale/i.test(provenanceText) && (provenanceText.includes("authorship") || provenanceText.includes("تأليف أي من الأوزان الأصلية")),
    `${route}: provenance panel must state alias vs upstream weight authorship`,
  );

  // 4. Test Copy alias and Copy source ID buttons.
  const copyAliasBtn = page.getByRole("button", { name: isAr ? "نسخ المعرّف" : "Copy alias" });
  await copyAliasBtn.click();
  const aliasClip = await page.evaluate(() => navigator.clipboard.readText());
  assert.match(aliasClip, /^medscale\/[a-z0-9.-]+$/);

  const copySourceBtn = page.getByRole("button", { name: isAr ? "نسخ معرف المصدر" : "Copy source ID" });
  await copySourceBtn.click();
  const sourceClip = await page.evaluate(() => navigator.clipboard.readText());
  assert.match(sourceClip, /^[A-Za-z0-9._-]+\/[A-Za-z0-9._-]+$/);

  // 5. Search by MedScale display name (including PubMed v2 — 109M!) -> select -> confirm Inspector updates + copy command.
  const searchInput = page.locator("input[type='search']");
  await searchInput.fill("MedScale Anatomy PubMed v2 — 109M");
  await page.getByText("MedScale Anatomy PubMed v2 — 109M", { exact: true }).first().click();
  const selectedTitle = ((await page.locator("[data-inspector-title='true']").textContent()) || "").trim();
  assert.equal(selectedTitle, "MedScale Anatomy PubMed v2 — 109M");
  const selectedProvenance = ((await page.locator("[data-provenance-panel='true']").textContent()) || "").trim();
  assert.ok(selectedProvenance.includes("OpenMed/OpenMed-NER-AnatomyDetect-PubMed-v2-109M"));

  const copyBtn = page.getByRole("button", { name: isAr ? /نسخ أمر الفحص|تم النسخ/ : /Copy command|Copied/ });
  await copyBtn.click();
  await page.getByText(isAr ? "تم النسخ" : "Copied").waitFor({ timeout: 2000 });
  const clip = await page.evaluate(() => navigator.clipboard.readText());
  assert.equal(clip, "medscale packs card --repo-id OpenMed/OpenMed-NER-AnatomyDetect-PubMed-v2-109M --json");

  // 6. Search by medscale_catalog_id alias & runtime & immutable source_repo_id.
  await searchInput.fill("medscale/chemical-small-166m-mlx");
  await page.getByText(isAr ? /من أصل 1 نموذج مطابق/ : /of 1 matching rows/i).waitFor({ timeout: 5000 });
  assert.equal(((await page.locator("[data-model-title='true']").first().textContent()) || "").trim(), "MedScale Chemical Small — 166M (MLX)");

  await searchInput.fill("tract_onnx");
  await page.getByText(isAr ? /من أصل 630 نموذج مطابق/ : /of 630 matching rows/i).waitFor({ timeout: 5000 });

  await searchInput.fill("OpenMed/OpenMed-ZeroShot-NER-Anatomy-Small-166M-mlx");
  await page.getByText(isAr ? /من أصل 1 نموذج مطابق/ : /of 1 matching rows/i).waitFor({ timeout: 5000 });
  assert.equal(((await page.locator("[data-model-title='true']").first().textContent()) || "").trim(), "MedScale Anatomy Small — 166M (MLX)");

  // 7. Test Family/Format/Gate dropdown selects + Clear filters button.
  await searchInput.fill("");
  const selects = page.locator("select");
  await selects.nth(0).selectOption("ZeroShot");
  await page.getByText(isAr ? /من أصل 143 نموذج مطابق/ : /of 143 matching rows/i).waitFor({ timeout: 5000 });
  await page.getByRole("button", { name: isAr ? "مسح التصفية" : "Clear filters" }).click();
  await page.getByText(isAr ? /من أصل 2266 نموذج مطابق/ : /of 2,266 matching rows/i).waitFor({ timeout: 5000 });

  // 8. Sort Name (A-Z) and test pagination Next & Previous.
  await selects.last().selectOption("name_asc");
  const sortedTitles = (await page.locator("[data-model-title='true']").allTextContents()).map((t) => t.trim());
  for (let i = 1; i < sortedTitles.length; i++) {
    assert.ok(
      sortedTitles[i - 1].localeCompare(sortedTitles[i], undefined, { numeric: true, sensitivity: "base" }) <= 0,
      `${route}: name_asc sort order mismatch at row ${i}: "${sortedTitles[i - 1]}" > "${sortedTitles[i]}"`,
    );
  }
  await page.getByRole("button", { name: isAr ? "التالي" : "Next", exact: true }).click();
  await page.getByText(isAr ? /صفحة 2 من/ : /Page 2 of/).waitFor({ timeout: 5000 });
  await page.getByRole("button", { name: isAr ? "السابق" : "Previous", exact: true }).click();
  await page.getByText(isAr ? /صفحة 1 من/ : /Page 1 of/).waitFor({ timeout: 5000 });
}

await auditCatalogRoute("/models/", false);
await auditCatalogRoute("/ar/models/", true);

// 9. Verify mobile viewport (< 860px) touch target >= 44px for all buttons & selects on /models/ and /ar/models/.
const mobCtx = await browser.newContext({ viewport: { width: 390, height: 844 } });
const mobPage = await mobCtx.newPage();
for (const route of ["/models/", "/ar/models/"]) {
  await mobPage.goto(`${origin}${route}`, { waitUntil: "networkidle" });
  const badTargets = await mobPage.evaluate(() => {
    const outBad = [];
    for (const el of document.querySelectorAll("main button, main select")) {
      const r = el.getBoundingClientRect();
      const s = getComputedStyle(el);
      if (r.width === 0 || r.height === 0 || s.display === "none") continue;
      if (r.height < 43.5) outBad.push(`${el.tagName} "${(el.textContent || "").trim().slice(0, 24)}" height=${r.height.toFixed(1)}px`);
    }
    return outBad;
  });
  assert.deepEqual(badTargets, [], `${route} @390px touch targets below 44px: ${badTargets.join("; ")}`);
}

await mobCtx.close();
await ctx.close();
await browser.close();
server.close();
console.log("PASS: semantic UI catalog identity, PubMed-v2-109M, runtime search, dropdowns, mobile 44px targets, copy buttons, pagination, and provenance verified on /models/ and /ar/models/");
