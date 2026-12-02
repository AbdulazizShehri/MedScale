// Crops Win32 window frames/shadows from verified v0.1.0-beta.1 Desktop captures,
// writes optimized crisp WebP screenshots to public/shots/, and generates public/og.png.
import fs from "node:fs";
import path from "node:path";
import sharp from "sharp";
import { chromium } from "playwright-core";

const skipExisting = process.argv.includes("--og-only");
const GALLERY_DIR = process.env.MEDSCALE_GALLERY_DIR || "";
const AFTER_DIR = process.env.MEDSCALE_AFTER_DIR || "";
const SHOTS_OUT = path.resolve("public/shots");
const OG_OUT = path.resolve("public/og.png");

if (!skipExisting && (!GALLERY_DIR || !AFTER_DIR)) {
  console.error("Set MEDSCALE_GALLERY_DIR and MEDSCALE_AFTER_DIR before regenerating WebP shots, or pass --og-only to regenerate public/og.png from existing shots.");
  process.exit(1);
}

const SHOTS_DIR_INIT = true;
if (SHOTS_DIR_INIT) fs.mkdirSync(SHOTS_OUT, { recursive: true });

/** Mapping: output shot filename -> { src: absolute path, cropMode?: "hero" } */
const SHOT_MAP = {
  // Core 12 capability showcase captures (Dark + Light where paired captures exist)
  "home-dark.webp": { src: path.join(GALLERY_DIR, "rc-final-01-home-dark.png") },
  "home-light.webp": { src: path.join(GALLERY_DIR, "rc-final-01-home-light.png") },
  "patients-dark.webp": { src: path.join(GALLERY_DIR, "rc-final-02-patients-dark.png") },
  "patients-light.webp": { src: path.join(GALLERY_DIR, "rc-final-02-patients-light.png") },
  "patient-detail-dark.webp": { src: path.join(AFTER_DIR, "04b-patient-detail-dark-1440x900.png") },
  "documents-dark.webp": { src: path.join(GALLERY_DIR, "rc-final-03-documents-dark.png") },
  "documents-light.webp": { src: path.join(GALLERY_DIR, "rc-final-03-documents-light.png") },
  "privacy-dark.webp": { src: path.join(GALLERY_DIR, "rc-final-04-privacy-dark.png") },
  "privacy-light.webp": { src: path.join(GALLERY_DIR, "rc-final-04-privacy-light.png") },
  "models-dark.webp": { src: path.join(GALLERY_DIR, "rc-final-05-models-dark.png") },
  "models-light.webp": { src: path.join(GALLERY_DIR, "rc-final-05-models-light.png") },
  "medagent-dark.webp": { src: path.join(GALLERY_DIR, "rc-final-06-medagent-dark.png") },
  "medagent-light.webp": { src: path.join(GALLERY_DIR, "rc-final-06-medagent-light.png") },
  "skills-dark.webp": { src: path.join(GALLERY_DIR, "rc-final-07-skills-studio-dark.png") },
  "skills-light.webp": { src: path.join(GALLERY_DIR, "rc-final-07-skills-studio-light.png") },
  "worker-dark.webp": { src: path.join(GALLERY_DIR, "rc-final-08-clinical-worker-dark.png") },
  "worker-light.webp": { src: path.join(GALLERY_DIR, "rc-final-08-clinical-worker-light.png") },
  "research-dark.webp": { src: path.join(AFTER_DIR, "17-research-os-dark-1440x900.png") },
  "evidence-dark.webp": { src: path.join(AFTER_DIR, "07-evidence-dark-1440x900.png") },
  "evidence-light.webp": { src: path.join(AFTER_DIR, "33-evidence-light-1440x900.png") },
  "analytics-dark.webp": { src: path.join(AFTER_DIR, "16-analytics-dark-1440x900.png") },
  "analytics-light.webp": { src: path.join(AFTER_DIR, "36-analytics-light-1440x900.png") },
  "audit-dark.webp": { src: path.join(AFTER_DIR, "23-audit-trail-dark-1440x900.png") },

  // Additional verified surfaces for Product, Documents, Workflows, Developers, Interop
  "insights-dark.webp": { src: path.join(AFTER_DIR, "06-insights-dark-1440x900.png") },
  "insights-hero-dark.webp": { src: path.join(AFTER_DIR, "06-insights-dark-1440x900.png") },
  "audio-dark.webp": { src: path.join(AFTER_DIR, "08-audio-dark-1440x900.png") },
  "knowledge-dark.webp": { src: path.join(AFTER_DIR, "12-knowledge-dark-1440x900.png") },
  "projects-dark.webp": { src: path.join(AFTER_DIR, "13-projects-dark-1440x900.png") },
  "workflows-dark.webp": { src: path.join(AFTER_DIR, "18-workflows-dark-1440x900.png") },
  "exports-dark.webp": { src: path.join(GALLERY_DIR, "wave4-exports-dark.png") },
  "exports-light.webp": { src: path.join(GALLERY_DIR, "wave4-exports-light.png") },
  "palette-dark.webp": { src: path.join(AFTER_DIR, "29-palette-dark-1440x900.png") },
};

const manifest = {};

if (!skipExisting) {
  for (const [outName, spec] of Object.entries(SHOT_MAP)) {
    if (!fs.existsSync(spec.src)) {
      throw new Error(`Missing source screenshot: ${spec.src}`);
    }
    const meta = await sharp(spec.src).metadata();
    let pipeline = sharp(spec.src);
    if (meta.width === 1493 && meta.height === 947) {
      // Strip the 9px Win32 DWM shadow frame (left/right/bottom) and 38px dark title bar
      pipeline = pipeline.extract({ left: 9, top: 38, width: 1475, height: 900 });
    } else if (meta.width !== 1440 || meta.height !== 900) {
      throw new Error(`Unexpected source dimensions for ${spec.src}: ${meta.width}x${meta.height}`);
    }

    // Normalize to clean 1440px wide so every shot sits crisp without browser upscaling
    const targetWidth = 1440;
    const targetHeight = meta.width === 1493 ? Math.round((900 * targetWidth) / 1475) : 900;
    const outPath = path.join(SHOTS_OUT, outName);

    await pipeline
      .resize(targetWidth, targetHeight, { kernel: sharp.kernel.lanczos3 })
      .webp({ quality: 90, effort: 6, smartSubsample: false })
      .toFile(outPath);

    const bytes = fs.statSync(outPath).size;
    manifest[outName] = { width: targetWidth, height: targetHeight, bytes };
  }

  console.log(`Generated ${Object.keys(manifest).length} WebP shots in ${SHOTS_OUT}`);
  for (const [k, v] of Object.entries(manifest)) {
    console.log(`  ${k}: ${v.width}x${v.height} (${(v.bytes / 1024).toFixed(1)} KB)`);
  }
}

// Generate crisp 1200x630 OpenGraph image combining approved fonts, SVG brand lockup, and framed real Desktop Home capture
const pjsFont = fs.readFileSync(path.resolve("src/fonts/PlusJakartaSans-latin.woff2")).toString("base64");
const interFont = fs.readFileSync(path.resolve("src/fonts/InterVariable-latin.woff2")).toString("base64");
const logoSvg = fs.readFileSync(path.resolve("public/brand/medscale-horizontal-white.svg"), "utf8");
const homeWebp = fs.readFileSync(path.join(SHOTS_OUT, "home-dark.webp")).toString("base64");

const ogHtml = `<!doctype html>
<html>
<head>
<meta charset="utf-8" />
<style>
  @font-face {
    font-family: "PJS";
    src: url("data:font/woff2;base64,${pjsFont}") format("woff2");
    font-weight: 400 800;
  }
  @font-face {
    font-family: "InterVar";
    src: url("data:font/woff2;base64,${interFont}") format("woff2");
    font-weight: 300 700;
  }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  body {
    width: 1200px;
    height: 630px;
    overflow: hidden;
    background: radial-gradient(circle at 82% 18%, #0b2127 0%, #080808 58%);
    color: #f6f6f4;
    font-family: "InterVar", sans-serif;
    position: relative;
  }
  .grid {
    position: relative;
    width: 100%;
    height: 100%;
    padding: 56px 64px;
    display: grid;
    grid-template-columns: 540px 1fr;
    gap: 44px;
    align-items: center;
  }
  .copy {
    display: flex;
    flex-direction: column;
    height: 100%;
    justify-content: space-between;
  }
  .brand svg { height: 32px; width: auto; display: block; }
  .eyebrow {
    font-size: 13px;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: #70b8c7;
    font-weight: 600;
    margin-bottom: 18px;
  }
  h1 {
    font-family: "PJS", sans-serif;
    font-size: 56px;
    font-weight: 700;
    line-height: 1.03;
    letter-spacing: -0.03em;
    color: #f6f6f4;
    margin-bottom: 20px;
  }
  .sub {
    font-size: 20px;
    line-height: 1.45;
    color: #b4b9c2;
    max-width: 470px;
  }
  .foot {
    display: flex;
    align-items: center;
    gap: 16px;
    font-size: 14px;
    color: #8c929c;
  }
  .badge {
    border: 1px solid rgba(251, 144, 90, 0.45);
    color: #fb905a;
    padding: 6px 12px;
    border-radius: 6px;
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.08em;
  }
  .stage {
    position: relative;
    height: 518px;
    margin-right: -120px;
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: 10px;
    overflow: hidden;
    background: #111111;
    box-shadow: 0 32px 64px rgba(0, 0, 0, 0.65);
  }
  .stage img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: left top;
    display: block;
  }
</style>
</head>
<body>
  <div class="grid">
    <div class="copy">
      <div class="brand">${logoSvg}</div>
      <div>
        <div class="eyebrow">Clinical Intelligence OS</div>
        <h1>A new scale of health intelligence.</h1>
        <p class="sub">Local models, document intelligence, cited evidence and governed workflows in one free open-source desktop app and CLI.</p>
      </div>
      <div class="foot">
        <span class="badge">ENGINEERING BETA · v0.1.0-beta.1</span>
        <span>medscale.si</span>
      </div>
    </div>
    <div class="stage">
      <img src="data:image/webp;base64,${homeWebp}" alt="" />
    </div>
  </div>
</body>
</html>`;

const browser = await chromium.launch({
  channel: process.env.AUDIT_BROWSER === "chrome" ? "chrome" : "msedge",
  headless: true,
});
const page = await browser.newPage({ viewport: { width: 1200, height: 630 }, deviceScaleFactor: 1 });
await page.setContent(ogHtml, { waitUntil: "domcontentloaded" });
await page.evaluate(() => document.fonts.ready);
await page.screenshot({ path: OG_OUT, type: "png" });
await browser.close();
console.log(`Generated ${OG_OUT} (${(fs.statSync(OG_OUT).size / 1024).toFixed(1)} KB)`);
