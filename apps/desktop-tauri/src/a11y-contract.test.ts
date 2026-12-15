// Automated WCAG 2.2 AA structural & CSS contract tests for MedScale Desktop.
// Engineering accessibility gate (does not substitute for full human AT conformance).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";

const pagesDir = new URL("./pages/", import.meta.url);
const componentsDir = new URL("./components/", import.meta.url);
const css = readFileSync(new URL("./styles/medscale.css", import.meta.url), "utf8");
const appTsx = readFileSync(new URL("./App.tsx", import.meta.url), "utf8");

test("every desktop table declares an accessible name and thead headers", () => {
  let tableCount = 0;
  const unlabeled: string[] = [];
  const noHead: string[] = [];

  for (const dir of [pagesDir, componentsDir]) {
    for (const file of readdirSync(dir).filter((f) => f.endsWith(".tsx"))) {
      const content = readFileSync(new URL(file, dir), "utf8");
      const lines = content.split("\n");
      lines.forEach((line, idx) => {
        if (!/<table\b/.test(line)) return;
        tableCount += 1;
        let openEnd = idx;
        while (openEnd < lines.length - 1 && !(lines[openEnd] ?? "").includes(">")) openEnd += 1;
        const openTag = lines.slice(idx, openEnd + 1).join("\n");
        const tableBlock = lines.slice(idx, Math.min(lines.length, idx + 15)).join("\n");
        if (!/(?:aria-label=|aria-labelledby=|<caption>)/.test(openTag)) {
          unlabeled.push(`${file}:${idx + 1}`);
        }
        if (!/<thead\b/.test(tableBlock)) {
          noHead.push(`${file}:${idx + 1}`);
        }
      });
    }
  }

  assert.ok(tableCount >= 20, `expected >= 20 desktop tables, found ${tableCount}`);
  assert.deepEqual(unlabeled, [], `tables missing aria-label/aria-labelledby: ${unlabeled.join(", ")}`);
  assert.deepEqual(noHead, [], `tables missing <thead>: ${noHead.join(", ")}`);
});

test("desktop exposes modal dialog semantics, polite live regions, and bidirectional RTL support", () => {
  const shellTsx = readFileSync(new URL("shell.tsx", componentsDir), "utf8");
  const uiTsx = readFileSync(new URL("ui.tsx", componentsDir), "utf8");

  assert.match(shellTsx, /role="dialog"\s+aria-modal="true"/);
  assert.match(uiTsx, /role="status"\s+aria-live="polite"/);
  assert.match(appTsx, /dir=\{dirForLocale\(locale\)\}/);

  let autoDirCount = 0;
  for (const file of readdirSync(pagesDir).filter((f) => f.endsWith(".tsx"))) {
    const content = readFileSync(new URL(file, pagesDir), "utf8");
    const matches = content.match(/dir="auto"/g);
    if (matches) autoDirCount += matches.length;
  }
  assert.ok(autoDirCount >= 10, `expected >= 10 bidi dir="auto" regions, found ${autoDirCount}`);
});

test("desktop stylesheet enforces reduced-motion, forced-colors, and visible focus outlines", () => {
  assert.match(css, /@media\s*\(prefers-reduced-motion:\s*reduce\)/);
  assert.match(css, /@media\s*\(forced-colors:\s*active\)/);
  assert.match(css, /:focus-visible\s*\{[^}]*outline:/);
});
