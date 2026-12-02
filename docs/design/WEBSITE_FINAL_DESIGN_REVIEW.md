# MedScale Website — Final Design Review & Multi-Pass Critique Record

**Project:** `https://medscale.si` (`D:\MedScale\web\`)  
**Release Target:** `v0.1.0-beta.1` (`Release ID 464747000`, immutable artifacts on GitHub Releases)  
**Review Rounds Completed:** Pass 1 Capture (`14` viewports) -> Dual Independent Audits (`egm-design` Website Design/UX Critic + `research` Scientific Credibility/Governance Auditor) -> Pass 2 Remediation -> Automated & Visual Qualification.

---

## 1. Key Problems Caught During Independent Critique & How They Were Fixed

### Visual, UX & RTL Polish (`egm-design` Critique)
1. **Duplicate `"Beta"` & Duplicate `"لقطة حقيقية"` Labels:** `DownloadCenter.tsx` appended `"Beta"` after `0.1.0-beta.1`, and `/ar/` passed `"لقطة حقيقية · ..."` into a prefix-adding `<Shot>`. Both duplicates were removed (`MedScale 0.1.0-beta.1` and single `لقطة حقيقية · شاشة البداية لنظام MedScale Desktop`).
2. **Arabic RTL Bidi Alignment & Untranslated Strings:** Decoupled `[data-ltr="true"]` from `font-family: var(--font-mono)` in `globals.css` and wrapped metric numbers in `<bdi dir="ltr">` inside right-aligned headings on `/ar/`. Added full Arabic dictionaries across `PrivacyArchitectureDemo`, `DocumentPipelineDemo`, `EvidenceExample`, `MedAgentGovernanceFlow`, `ModelLifecycleDemo`, `BenchmarkCharts`, `ModelExplorer`, and `DownloadCenter`, and expanded `/ar/` homepage parity.
3. **Header Active State & `hreflang` Fixes:** Fixed `/ar/` prefix matching so Arabic Home no longer highlights across subpages, added child route matching and `onBlur` close in `Header.tsx`, and fixed `/ar/` `hreflang="en"` / `"x-default"` resolution in `site.ts` and `sitemap.ts`.
4. **WAI-ARIA Tab Keyboard Navigation & Visual Variety:** Implemented shared `use-tabs.ts` (`ArrowLeft`/`ArrowRight` with RTL inversion, `Home`/`End`, roving `tabIndex`) across all 8 interactive `tablist` components, and converted `MedAgentGovernanceFlow` to a distinct 4-column horizontal step rail to avoid uniform pill-tab repetition across sections.
5. **Contrast, Touch Targets & Performance:** Hardened `.theme-paper` accent contrast (`--blue: #1d5968`, `--orange: #8c3b0f`), removed static `.accent-blue` from non-link headings, fixed `.stack`/`.surface-card`/`.codeBox` `min-width: 0` and `.crumbs a` `44px` mobile targets (`202 -> 0` layout misses), restored lazy image loading + paper-surface defaults on `<Shot>`, and grouped `/download/` secondary OS panels inside accessible `<details class="disclosure">` elements.

### Scientific Credibility & Engineering Accuracy (`research` Audit)
1. **Strict Identity Hygiene:** Replaced `"Search OpenMed/*..."` in `ModelExplorer.tsx:98` with `"Search AnatomyDetect, bert, multilingual..."`, eliminating all `audit_medscale_identity.py --web-out-dir --strict` violations while preserving exact quoted `"OpenMed/<repo>"` model identifiers.
2. **Benchmark & Gate Fidelity:** Aligned `capabilities-data.ts` and `/benchmarks/` with exact `docs/identity/BENCHMARKS.md` and `docs/qualification/EXTERNAL_GATES.md` measurements (`11.69 MB` & `1.367 ms` explicitly attributed to `medscale serve` loopback HTTP; `tract-onnx` `53.614 ms` vs `1T` Python `295.8 ms`; LibriSpeech `100` clips `5.58%` WER; FLEURS `ar_eg` `100` clips `28.90%` WER Small). Corrected `DESKTOP_RELEASE_SIGNING_PROVENANCE` to `NOT_GRANTED` on `/changelog/`.
3. **CLI, MCP, Privacy & SDK Contract Parity:** Fixed privacy policy preset count (`25`), fixed the 4 MCP tool `ConsentReceipt` badges against `agent_eval_v4.rs:760-875` (`11` no-receipt / `5` HMAC ConsentReceipt), added `Integrations` to the 26-view Desktop route inventory, and corrected all CLI subcommand examples (`deidentify-text`, `analyze-note`, `interop run`, `--repo-id`, `--bind`) and TypeScript/Flutter SDK snippets to match actual repository code.

---

## 2. Final Sign-Off Summary

- **Visual Rhythm & Brand Restraint:** Alternating Obsidian (`#080808`) and Warm Paper (`#f6f6f3`) grounds capped by a single clinical Teal `.band` (`#0b2127`) per route, zero decorative glow blobs, zero fabricated testimonials or institution logos, and authentic `v0.1.0-beta.1` synthetic Desktop captures throughout.
- **Verification Gate Status:** All automated layout, accessibility, interactive, SEO, release manifest, catalog proof, and identity gates verified cleanly after final edits.
