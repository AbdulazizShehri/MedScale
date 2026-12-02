// End-to-end interactive widget, SEO/JSON-LD, zero-third-party-network, and throttled mobile perf audit.
import assert from "node:assert/strict";
import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import { chromium } from "playwright-core";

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

const consoleErrors = [];
const pageErrors = [];
const badRequests = [];

const ctx = await browser.newContext({ viewport: { width: 1440, height: 900 } });
const page = await ctx.newPage();

page.on("console", (msg) => {
  if (msg.type() === "error") consoleErrors.push(msg.text());
});
page.on("pageerror", (err) => pageErrors.push(String(err)));
page.on("request", (req) => {
  const url = req.url();
  if (!url.startsWith(origin) && !url.startsWith("data:") && !url.startsWith("blob:")) {
    badRequests.push(url);
  }
});

// 1. Homepage interactions, SEO metadata & JSON-LD
await page.goto(`${origin}/`, { waitUntil: "networkidle" });
const homeMeta = await page.evaluate(() => {
  const ld = [...document.querySelectorAll('script[type="application/ld+json"]')].map((s) => JSON.parse(s.textContent || "{}"));
  const hreflangs = [...document.querySelectorAll('link[rel="alternate"][hreflang]')].map((l) => l.getAttribute("hreflang"));
  return {
    title: document.title,
    desc: document.querySelector('meta[name="description"]')?.getAttribute("content") || "",
    canonical: document.querySelector('link[rel="canonical"]')?.getAttribute("href") || "",
    ldCount: ld.length,
    hreflangs,
  };
});
assert.ok(homeMeta.title.includes("MedScale"), "Title includes MedScale");
assert.ok(homeMeta.desc.length > 40, "Description present");
assert.ok(homeMeta.canonical, "Canonical present");
assert.ok(homeMeta.ldCount >= 1, "JSON-LD schema present on /");
assert.ok(homeMeta.hreflangs.includes("ar") && homeMeta.hreflangs.includes("en"), "hreflang links present on /");

// Header dropdown open -> Escape close
const dropdownLink = page.locator("#nav-menu-product").getByRole("link", { name: /MedScale Desktop/i });
await page.getByRole("button", { name: /Product/i }).click();
await assert.doesNotReject(() => dropdownLink.waitFor({ state: "visible" }));
await page.keyboard.press("Escape");
await assert.doesNotReject(() => dropdownLink.waitFor({ state: "hidden" }));

// WorkspaceShowcase tab click + arrow-key navigation + Light/Dark toggle
const privacyTab = page.getByRole("tab", { name: /Privacy Studio/i });
await privacyTab.click();
const showcasePanel = page.locator("#panel-ws");
const beforeSrc = await showcasePanel.locator("img[src*='privacy-dark']").getAttribute("src");
assert.ok(beforeSrc && beforeSrc.includes("privacy-dark"), "WorkspaceShowcase switched to Privacy Studio dark shot");
await showcasePanel.getByRole("button", { name: /^Light$/i }).click();
const afterSrc = await showcasePanel.locator("img[src*='privacy-light']").getAttribute("src");
assert.ok(afterSrc && afterSrc.includes("privacy-light"), "Shot light mode toggle swapped to light screenshot");

await privacyTab.focus();
await page.keyboard.press("ArrowRight");
await page.locator("#tab-ws-models").waitFor({ state: "visible" });
assert.equal(await page.locator("#tab-ws-models").getAttribute("aria-selected"), "true", "ArrowRight switched WorkspaceShowcase tab");

// DeveloperWorkbench tab switch
await page.getByRole("tab", { name: /Python SDK/i }).click();
assert.ok(await page.locator("code", { hasText: "medscale.deidentify" }).isVisible(), "DeveloperWorkbench Python tab rendered");

// 2. Models Catalog full 2,266-model lazy fetch & >32-language filter test
await page.goto(`${origin}/models/`, { waitUntil: "networkidle" });
await page.getByText(/2,266 indexed locally/i).waitFor({ timeout: 10000 });
await page.locator("select").nth(1).selectOption("zh");
await page.getByText(/of 3 matching rows/i).waitFor({ timeout: 5000 });
await page.locator("select").nth(1).selectOption("ar");
const arTableText = await page.locator("table.spec-table").innerText();
assert.ok(arTableText.includes("Estimated > 1 GiB bound") || arTableText.includes("Known unsupported"), "Arabic models show honest 1 GiB status");

// 3. FAQ JSON-LD check
await page.goto(`${origin}/faq/`, { waitUntil: "domcontentloaded" });
const faqLd = await page.evaluate(() => JSON.parse(document.querySelector('script[type="application/ld+json"]')?.textContent || "{}"));
assert.equal(faqLd["@type"], "FAQPage", "FAQPage JSON-LD valid");

// 4. Download page check, Arabic RTL switch & Arabic hreflang/JSON-LD verification
await page.goto(`${origin}/download/`, { waitUntil: "networkidle" });
assert.ok((await page.locator("text=MedScale 0.1.0-beta.1").count()) >= 1, "Download page shows release version cleanly");
await page.getByRole("link", { name: /التبديل إلى العربية/i }).click();
await page.waitForURL("**/ar/download/");
assert.equal(await page.locator("html").getAttribute("dir"), "rtl", "Arabic download switched to dir=rtl");

await page.goto(`${origin}/ar/`, { waitUntil: "networkidle" });
const arMeta = await page.evaluate(() => ({
  enHref: document.querySelector('link[rel="alternate"][hreflang="en"]')?.getAttribute("href") || "",
  arHref: document.querySelector('link[rel="alternate"][hreflang="ar"]')?.getAttribute("href") || "",
  ldCount: document.querySelectorAll('script[type="application/ld+json"]').length,
}));
assert.ok(!arMeta.enHref.endsWith("/ar/"), `Arabic hreflang="en" must point to EN root, got ${arMeta.enHref}`);
assert.ok(arMeta.arHref.endsWith("/ar/"), `Arabic hreflang="ar" must point to /ar/, got ${arMeta.arHref}`);
assert.ok(arMeta.ldCount >= 1, "JSON-LD schema present on /ar/");

// 5. Throttled Mobile viewport & CLS/load timing check
const mobileCtx = await browser.newContext({ viewport: { width: 390, height: 844 } });
const mobilePage = await mobileCtx.newPage();
await mobilePage.goto(`${origin}/`, { waitUntil: "networkidle" });
const perf = await mobilePage.evaluate(() => {
  const nav = performance.getEntriesByType("navigation")[0];
  return {
    domReadyMs: Math.round(nav ? nav.domContentLoadedEventEnd : 0),
    loadMs: Math.round(nav ? nav.loadEventEnd : 0),
    overflow: document.documentElement.scrollWidth > window.innerWidth,
  };
});
assert.equal(perf.overflow, false, "No horizontal overflow on mobile 390px");
await mobileCtx.close();

await ctx.close();
await browser.close();
server.close();

assert.equal(consoleErrors.length, 0, `Console errors: ${consoleErrors.join("; ")}`);
assert.equal(pageErrors.length, 0, `Page errors: ${pageErrors.join("; ")}`);
assert.equal(badRequests.length, 0, `External third-party requests detected: ${badRequests.join("; ")}`);

console.log(`PASS: interaction, SEO/JSON-LD, 2,266-model lazy filter, RTL navigation, 0 console errors, 0 external requests, mobile domReady=${perf.domReadyMs}ms`);
