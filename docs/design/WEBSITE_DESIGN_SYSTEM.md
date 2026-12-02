# MedScale Website — Marketing Design System

Derived from `DESIGN.md`, `docs/brand/WEBSITE_SYSTEM.md`, `docs/brand/BRAND_IDENTITY_SYSTEM.md`, `LOGO_SPEC.md`, and `TYPOGRAPHY_SYSTEM.md`.

---

## 1. Color Architecture (Four Calibrated Surfaces)

### Primary Ground — Obsidian Dark (Default Ground)
- `--bg: #080808` (Primary dark ground)
- `--bg-elevated: #0d0d0d` (Interactive workbench containers)
- `--bg-surface: #111111` (Code blocks, elevated inspector panes)
- `--bg-hover: #171717` (Subtle interactive hover/selection)
- `--ink: #f6f6f4` (Primary text, Contrast ≥ 18:1)
- `--ink-2: #c4c7ce` (Secondary prose, Contrast ≥ 10:1)
- `--ink-3: #8d939e` (Muted labels/captions/eyebrows, Contrast ≥ 5.8:1)
- `--blue: #70b8c7` (Primary signal accent — links, active indicators, data bars, focus)
- `--blue-soft: rgba(112, 184, 199, 0.14)`, `--blue-line: rgba(112, 184, 199, 0.36)`
- `--orange: #fb905a` (Meaningful caution — Beta disclosure, needs review, over-bound)
- `--orange-soft: rgba(251, 144, 90, 0.14)`
- `--line: rgba(255, 255, 255, 0.11)` (Structural 1px hairlines)

### Alternating Contrast Surface — Warm Paper (`.theme-paper`)
- `--bg: #f6f6f3`
- `--bg-elevated: #ffffff`
- `--bg-surface: #eeeeea`
- `--bg-hover: #e4e4df`
- `--ink: #0a0a0a` (Contrast ≥ 17:1)
- `--ink-2: #2b2e33` (Contrast ≥ 12:1)
- `--ink-3: #4e5259` (Contrast ≥ 6.8:1)
- `--blue: #1d5968` (WCAG AA hardened accent ≥ 6.1:1 on `#eeeeea` and `#f6f6f3`)
- `--blue-soft: rgba(29, 89, 104, 0.10)`, `--blue-line: rgba(29, 89, 104, 0.34)`
- `--orange: #8c3b0f` (WCAG AA hardened warning ink ≥ 6.2:1 on `#eeeeea`)
- `--focus: #1d5663` (High-contrast focus ring ≥ 3:1 non-text)

### Accent Band (Max 1 per Page) — Deep Clinical Teal (`.band`)
- `--bg: #0b2127` (Strictly constrained to a single featured section per route per `WEBSITE_SYSTEM.md`)
- `--ink: #f6f6f4`, `--blue: #70b8c7`, `--line: rgba(112, 184, 199, 0.22)`

---

## 2. Typography & Multilingual RTL Rules

- **Display Headings (`--font-pjs`):** Local `PlusJakartaSans-latin.woff2` (`clamp(2.25rem, 4.9vw, 4.1rem)` Hero H1, `clamp(2rem, 4vw, 3.25rem)` Subpage H1, `clamp(1.65rem, 3vw, 2.35rem)` Section H2, weight 700, `-0.03em` tracking, `1.04` line-height per `docs/brand/WEBSITE_SYSTEM.md`).
- **UI & Body (`--font-inter`):** Local `InterVariable-latin.woff2` (`clamp(1.03rem, 1.35vw, 1.1875rem)` lead prose, `0.95rem` body, `1.62` line-height).
- **Code & Technical Tokens (`--font-jbm`):** Local `JetBrainsMonoNL-latin.woff2` (`0.85rem`, `direction: ltr; unicode-bidi: isolate`).
- **Bidi Decoupling:** `.mono, code, pre` apply `var(--font-mono)`, whereas `[data-ltr="true"]` and `<bdi dir="ltr">` strictly enforce `direction: ltr; unicode-bidi: isolate` without overriding display/body fonts in Arabic metric cards.
- **Arabic RTL (`html[lang="ar"]`):**
  - Strictly avoids unapproved third-party web fonts: `--font-sans` adds OS Arabic stack (`"Segoe UI", "Noto Sans Arabic", "Geeza Pro", Tahoma, sans-serif`) alongside local `--font-inter`.
  - Forces `letter-spacing: 0 !important` across headings/labels/eyebrows to protect Arabic glyph connection integrity.
  - Sets Arabic heading line-height to `1.24` and body line-height to `1.75`.

---

## 3. Layout Grid, Logical Properties & Inline CSS Budget

- **Shell & Grid:** `max-width: 1320px` (`.shell`), `24px` gutter desktop / `16px` mobile (`clamp(16px, 4vw, 32px)` inline padding), dedicated `.hero-split`, `.band-split`, `.grid-2`, `.grid-3`, `.grid-4` helpers without inline `<style>` injections.
- **CSS Logical Properties:** All padding, margin, border accents, text alignment, and grid placements use `-inline-start` / `-inline-end` / `inset-inline-*` so LTR and RTL render symmetrically.
- **Performance Budget:** `src/app/globals.css` stays strictly between `4 KB` and `28 KB` raw (Next.js `experimental.inlineCss: true`), while component CSS sits in `Header.module.css`, `Interactive.module.css`, and `Explorer.module.css`.

---

## 4. Accessibility, Focus & Reduced Motion

- Visible Skip Link (`a[href="#main"]`) as Tab stop #1 on every page including `404.html` and `/ar/*`.
- Exact single `<h1>`, sequential headings (`h1 -> h2 -> h3`), footer groups rendered as `<h2>`, and active navigation links marked with `aria-current="page"`.
- Full WAI-ARIA `tablist` / `tabpanel` keyboard navigation (`ArrowLeft`/`ArrowRight` with RTL inversion, `Home`/`End`, roving `tabIndex`, `aria-controls` / `aria-labelledby`) across all interactive widgets.
- `.table-wrap *:focus-visible { outline-offset: -2px; }` prevents horizontal scroll clipping; explicit `:disabled` button contrast rules.
- Minimum `44×44px` touch targets on viewports `< 860px`.
- Under `@media (prefers-reduced-motion: reduce)`, global reset sets `animation-duration: 0.001ms !important; transition-duration: 0.001ms !important;`.
