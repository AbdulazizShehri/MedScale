# MedScale Website — Visual & Functional Acceptance Matrix

**Build Targets Verified:** Static Next.js export (`NEXT_PUBLIC_SITE_BASE_PATH=""` for `https://medscale.si` and `NEXT_PUBLIC_SITE_BASE_PATH="/MedScale"` for GitHub Pages subpath + CI fixture gate).  
**Viewport Matrix:** `1920×1080`, `1440×900`, `1280×800`, `1024×768`, `768×1024`, `390×844`, `375×812`, `320×568`.  
**Browser Targets:** Headless Microsoft Edge (`playwright-core`, Chromium engine) + `prefers-reduced-motion: reduce` + keyboard-only navigation.

---

## 1. Automated Gate Matrix

| Gate Script | Acceptance Criteria | Pass 2 Result |
|---|---|---|
| `scripts/check-proof.mjs` | Every catalog (`2,266`), receipt (`1,473` / `1,477` / `1,482`), skill (`74`), spec (`103`), release (`13`), and Rust test count (`1,462` non-ignored) matches repo sources | **PASS** |
| `scripts/check.mjs` | All `28` index routes (`23` EN + `5` AR) + `404.html`, `sitemap.xml`, `robots.txt` resolve; `<html lang="en">` vs `<html lang="ar" dir="rtl">`; strict external URL allowlist; `v0.1.0-beta.1` integrity; required Beta & non-clinical disclosures intact; `globals.css` (`12.9 KB`) & `models-index.json` (`209.8 KB`) budgets | **PASS** (`31` HTML files checked) |
| `scripts/layout-audit.mjs` | `0` horizontal overflow (`scrollWidth <= innerWidth`), single `<h1>`, `>= 44px` touch targets `< 860px`, LTR & RTL symmetry across `28` pages x `8` widths | **PASS** (`1,456` containers, `156` grid rows, `0` misses) |
| `scripts/a11y-audit.mjs` | Skip link first Tab stop, visible focus ring on every focusable control, WCAG 2.1 AA contrast across Obsidian/Paper/Teal surfaces, valid heading hierarchy, `0` motion under `prefers-reduced-motion` across `29` routes x `5` widths | **PASS** (`1,896` focus stops verified, `0` issues) |
| `scripts/interaction-seo-perf-audit.mjs` | Dropdowns + `Escape`, `WorkspaceShowcase` tabs + `ArrowRight` + Light/Dark toggle, `ModelExplorer` lazy `2,266`-model load & `zh`/`ar` filters, `DeveloperWorkbench` tabs, `DownloadCenter` cleanly formatted version, `hreflang` EN/AR reciprocity, JSON-LD, `0` console errors, `0` third-party network requests | **PASS** (`mobile domReady=39ms`, `0` errors) |
| `audit_medscale_identity.py --strict` | Zero leaked inherited branding across tracked files, `RC`, and `web/out/` | Verified in Final Gate Pass |

---

## 2. Route Visual Inspection Checklist (Pass 1 -> Critique -> Pass 2)

| Route Group | Desktop (`1440×900`) Focus Check | Tablet & Mobile (`768` / `390`) Check | Status |
|---|---|---|---|
| `/` (Hero + `A–L`) | Above-the-fold H1, Download/Explore/GitHub CTAs, live Desktop frame, 4-stat bar, Architecture Lattice, 12-tab Workspace, 4-column `MedAgentGovernanceFlow` rail, Warm Paper contrast bands, single Closing Teal `.band` | Clean mobile drawer, legible screenshots, `0` horizontal scroll | **Verified Pass 2** |
| `/product/*` (`6` routes) | Crisp feature pillars, keyboard-navigable `CapabilityExplorer` filterable tables, Light/Dark screenshot toggles | Mobile touch targets `>= 44px`, table overflow contained locally | **Verified Pass 2** |
| `/models/` | Compact hero bringing `ModelExplorer` filters toward fold, lazy `2,266`-row hydration, `50`-row pagination, `35`-language filter, sticky/top CLI inspector with copy button | Responsive stacked filter controls, `44px` `.modelPickBtn` rows | **Verified Pass 2** |
| `/developers/*` (`4` routes) | Tabbed `DeveloperWorkbench` (`7` exact snippets with copy button), `52` CLI subcommands, `16` MCP tools (`11` no-receipt / `5` ConsentReceipt), `11` loopback routes | Code blocks scroll locally without overflowing viewport | **Verified Pass 2** |
| `/privacy/`, `/research/`, `/solutions/`, `/benchmarks/`, `/changelog/`, `/security/`, `/faq/`, `/about/`, `/docs/`, `/community/` | Neutral baseline benchmark bars (`--ink-3`) paired with teal MedScale bars, exact `EXTERNAL_GATES.md` statuses, zero static blue fake-link headings | Clean stacking below `960px`, zero snake_case overflow at `320px` | **Verified Pass 2** |
| `/download/` | Prominent OS/Arch-detected card (`MedScale 0.1.0-beta.1 · Windows (x64)`), single accent rule, collapsible `<details class="disclosure">` per OS group keeping all `13` verified assets accessible | Clean disclosure headers, `44px` copy & download buttons | **Verified Pass 2** |
| `/ar/*` (`5` RTL routes) | Right-aligned bold Arabic proof numbers (`<bdi dir="ltr">`), isolated English tokens (`Windows و macOS و Linux`), `SoftwareApplication` JSON-LD, accurate `hreflang` root pointers, full Arabic localization across interactive demos and `DownloadCenter` | Clean RTL hamburger drawer, symmetric logical spacing on `390×844` | **Verified Pass 2** |
