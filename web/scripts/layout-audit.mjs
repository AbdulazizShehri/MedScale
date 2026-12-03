// RTL & LTR Layout audit for static export across desktop, tablet, and mobile viewports.
import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import { chromium } from "playwright-core";

const out = path.resolve("out");
const pages = [
  "/",
  "/product/",
  "/product/desktop/",
  "/product/intelligence/",
  "/product/medagent/",
  "/product/documents/",
  "/product/interoperability/",
  "/solutions/",
  "/models/",
  "/research/",
  "/developers/",
  "/developers/cli/",
  "/developers/api-mcp/",
  "/developers/sdks/",
  "/privacy/",
  "/benchmarks/",
  "/changelog/",
  "/security/",
  "/faq/",
  "/about/",
  "/docs/",
  "/community/",
  "/download/",
  "/ar/",
  "/ar/product/",
  "/ar/product/desktop/",
  "/ar/product/intelligence/",
  "/ar/product/medagent/",
  "/ar/product/documents/",
  "/ar/product/interoperability/",
  "/ar/solutions/",
  "/ar/models/",
  "/ar/research/",
  "/ar/developers/",
  "/ar/developers/cli/",
  "/ar/developers/api-mcp/",
  "/ar/developers/sdks/",
  "/ar/privacy/",
  "/ar/benchmarks/",
  "/ar/changelog/",
  "/ar/security/",
  "/ar/faq/",
  "/ar/about/",
  "/ar/docs/",
  "/ar/community/",
  "/ar/download/",
];
const widths = [1920, 1440, 1280, 1024, 768, 390, 375, 320];
const types = {
  ".html": "text/html",
  ".js": "text/javascript",
  ".css": "text/css",
  ".svg": "image/svg+xml",
  ".webp": "image/webp",
  ".png": "image/png",
  ".woff2": "font/woff2",
  ".json": "application/json",
};

function audit() {
  const TOL = 1.5;
  const misses = [];
  const counts = { containers: 0, rows: 0 };
  const visible = (el) => {
    const r = el.getBoundingClientRect();
    const s = getComputedStyle(el);
    return r.width > 0 && r.height > 0 && s.visibility !== "hidden" && s.display !== "none" && !el.closest("[hidden], .sr-only");
  };
  const label = (el) => `${el.tagName.toLowerCase()}.${el.getAttribute("class") || ""} "${(el.innerText || "").trim().slice(0, 24).replace(/\s+/g, " ")}"`;

  const probe = document.createElement("div");
  probe.className = "shell";
  probe.style.cssText = "position:absolute;top:0;left:0;right:0;height:0";
  document.body.appendChild(probe);
  const box = probe.getBoundingClientRect();
  const css = getComputedStyle(probe);
  const padStart = parseFloat(css.paddingInlineStart || css.paddingLeft);
  const padEnd = parseFloat(css.paddingInlineEnd || css.paddingRight);
  const L = box.left + padStart;
  const R = box.right - padEnd;
  probe.remove();

  // Check shell-bounded containers don't escape left/right container lines
  for (const el of document.querySelectorAll("main .frame, main .proof-row, main .table-wrap, main .surface-card, main .notice")) {
    if (!visible(el)) continue;
    counts.containers++;
    const r = el.getBoundingClientRect();
    if (r.left < L - TOL || r.right > R + TOL) {
      misses.push(`container bounds (${r.left.toFixed(0)}..${r.right.toFixed(0)} outside ${L.toFixed(0)}..${R.toFixed(0)}) ${label(el)}`);
    }
  }

  // Row height consistency in multi-column grids
  for (const q of [".grid-2 > .surface-card", ".grid-3 > .surface-card", ".grid-4 > .surface-card"]) {
    const rows = new Map();
    for (const el of document.querySelectorAll(q)) {
      if (!visible(el)) continue;
      const r = el.getBoundingClientRect();
      const key = Math.round(r.top / 4);
      if (!rows.has(key)) rows.set(key, []);
      rows.get(key).push(r.height);
    }
    for (const hs of rows.values()) {
      if (hs.length > 1) {
        counts.rows++;
        const diff = Math.max(...hs) - Math.min(...hs);
        if (diff > 2.5) misses.push(`row height spread ${diff.toFixed(1)}px ${q}`);
      }
    }
  }

  // Mobile/touch target height check
  if (innerWidth < 860) {
    for (const el of document.querySelectorAll("a, button, select, summary")) {
      if (!visible(el) || el.matches(".skip-link, .text-link")) continue;
      const s = getComputedStyle(el);
      if (s.display === "inline") continue;
      const r = el.getBoundingClientRect();
      if (r.height < 43.5) misses.push(`touch target ${r.height.toFixed(0)}px ${label(el)}`);
    }
  }

  if (document.documentElement.scrollWidth > innerWidth + 1) {
    misses.push(`horizontal overflow ${document.documentElement.scrollWidth}px > ${innerWidth}px`);
  }
  if (document.querySelectorAll("h1").length !== 1) misses.push("h1 count != 1");

  return { misses, counts };
}

const server = http.createServer((req, res) => {
  let file = path.join(out, decodeURIComponent(req.url.split("?")[0]));
  if (fs.existsSync(file) && fs.statSync(file).isDirectory()) file = path.join(file, "index.html");
  if (!fs.existsSync(file)) {
    res.writeHead(404);
    res.end();
    return;
  }
  res.writeHead(200, { "content-type": types[path.extname(file)] || "application/octet-stream" });
  fs.createReadStream(file).pipe(res);
});

await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
const base = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({
  channel: process.env.AUDIT_BROWSER === "chrome" ? "chrome" : "msedge",
  headless: true,
});

let misses = 0;
let containers = 0;
let rows = 0;
for (const width of widths) {
  const context = await browser.newContext({ viewport: { width, height: 900 }, reducedMotion: "reduce" });
  const page = await context.newPage();
  for (const url of pages) {
    await page.goto(base + url, { waitUntil: "domcontentloaded" });
    await page.evaluate(() => document.fonts.ready);
    const result = await page.evaluate(audit);
    containers += result.counts.containers;
    rows += result.counts.rows;
    misses += result.misses.length;
    for (const miss of result.misses.slice(0, 8)) console.error(`${url} @${width}: ${miss}`);
  }
  await context.close();
}

await browser.close();
server.close();
console.log(`${misses ? "FAIL" : "PASS"}: ${containers} containers, ${rows} grid rows, ${pages.length} pages x ${widths.length} widths, ${misses} misses`);
process.exit(misses ? 1 : 0);
