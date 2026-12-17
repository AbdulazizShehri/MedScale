# MedScale Accessibility Qualification & Manual Assistive-Technology Protocol (`FINAL_V0_UI_ACCESSIBILITY_QUALIFICATION`)

**Gate status:** `FINAL_V0_UI_ACCESSIBILITY_QUALIFICATION = EXTERNAL_MEASUREMENT_REQUIRED` (`wcag_conformance_claimed: false`).  
**Design target:** WCAG 2.2 Level AA across English (`LTR`) and Arabic (`RTL`) Desktop (`apps/desktop-tauri`) and Website (`https://medscale.si/`) interfaces.

> [!IMPORTANT]
> Automated structural tests, headless browser audits, UIA tree checks, and scripted screen-reader playback establish an **engineering accessibility baseline**. They do **not** constitute formal WCAG 2.2 AA conformance certification or replace evaluation by human assistive-technology users.

---

## 1. Verified Automated & Scripted Screen-Reader Baseline

| Surface | Tool / Run Evidence | Verified Scope | Result Summary |
|---|---|---|---|
| **Desktop Unit & Structural Contracts** | [`apps/desktop-tauri/src/a11y-contract.test.ts`](../../apps/desktop-tauri/src/a11y-contract.test.ts) & frontend suite | Desktop tables (`>=20` `aria-label`/`aria-labelledby` + `<thead>`), modal dialog semantics (`role="dialog" aria-modal="true"`), `aria-live="polite"`, `dir={dirForLocale(locale)}`, `>=10` `dir="auto"` bidi regions, `@media (prefers-reduced-motion: reduce)`, `@media (forced-colors: active)`, `:focus-visible`, EN/AR `i18n` parity, WCAG AA contrast tokens | **`100/100` unit checks PASS** |
| **Windows Installed UIA Tree** | RC [`49572114467`](https://github.com/AbdulazizShehri/MedScale/actions/runs/49572114467) (`b40bb743`, `26/26` steps via [`installed-journey.mjs`](../../scripts/e2e/installed-journey.mjs)) | Real installed Windows x64 `MedScale.exe` inspected via Windows UI Automation across primary screens and theme/resize states | `unnamed_focusable_by_page: {}`, `clipped_by_size_and_page: {}` |
| **Windows Hosted Real NVDA (`2026.3.0`)** | [`release-nvda.yml` (`50061412043`)](https://github.com/AbdulazizShehri/MedScale/actions/runs/50061412043) against RC [`49572114467`](https://github.com/AbdulazizShehri/MedScale/actions/runs/49572114467) `MedScale_0.1.0_x64-setup.exe` ([`nvda-journey.mjs`](../../scripts/e2e/nvda-journey.mjs)) | Foreground `Tab` traversal + NVDA speech-log capture across Welcome, `Home`, `Patients`, `Documents`, `Audio`, and `Settings` | `nvda_started: true`, `blank_rows_announced: 0`, **`6/6` checks `true`** (*NVDA spoke at all*, *welcome action announced*, *Home/Patients/Documents rows announced by name*, *no row announced without a name*) |
| **macOS WKWebView Keyboard Focus** | [`40865640186`](https://github.com/AbdulazizShehri/MedScale/actions/runs/40865640186) & native picker cancel [`40804095510`](https://github.com/AbdulazizShehri/MedScale/actions/runs/40804095510) | PID-targeted `Tab`/`Shift+Tab` focus traversal on macOS Audio screen & AppKit picker `Escape` restoration | **PASS** (narrow Audio picker scope) |
| **Public Website (`https://medscale.si/`)** | [`web/scripts/a11y-audit.mjs`](../../web/scripts/a11y-audit.mjs) & [`web/scripts/layout-audit.mjs`](../../web/scripts/layout-audit.mjs) | `47x5` EN+AR theme / zoom / `forced-colors` / reduced-motion checks (`3,300` keyboard focus stops) & `46x8` EN/AR desktop/mobile layout matrix | `0` a11y issues, `0` horizontal overflow or clipped interactive targets |

---

## 2. Manual Human Qualification Protocol — Windows 11 + NVDA (English & Arabic RTL)

**Prerequisites:** Clean Windows 11 machine, latest stable **NVDA**, qualified unsigned `MedScale_0.1.0_x64-setup.exe` (`SHA-256: fa0bced89f314dc039fba7beb53b5c03ebfd2b6c37ac090b58a708e50fa9e48e`), Windows Contrast Themes available, synthetic workspace fixtures only (`REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`).

| ID | Journey / Check | Operator Action (Keyboard-Only / No Mouse) | Pass Criterion |
|---|---|---|---|
| `NVDA-01` | **First-run onboarding & keyboard trap freedom** | Install, launch, navigate onboarding using only `Tab`, `Shift+Tab`, `Enter`, `Space`. Toggle EN/AR (`العربية`). | Every control receives visible focus indicator; focus order follows visual reading order (`LTR` then `RTL`); no keyboard trap; welcome CTA announced with role and label. |
| `NVDA-02` | **Landmarks, headings & navigation links** | Open NVDA Elements List (`NVDA+F7`) and step with `D` (landmarks) and `H` (headings) across `Home`, `Patients`, `Documents`, `Models`, `Research`, `Audio`, `Governance`, `Settings`. | Single logical `h1` per view; no skipped landmark purpose; active navigation button state announced (`aria-current` / pressed). |
| `NVDA-03` | **Data tables & interactive rows (`Home`, `Patients`, `Documents`, `Models`)** | Navigate into tables (`T`), move cells (`Ctrl+Alt+Arrow`), and press `Enter`/`Space` on synthetic patient/document/model rows. | Column headers announced accurately with each cell; zero blank/unnamed row announcements; row activation moves focus logically to detail/inspector panel. |
| `NVDA-04` | **Modal dialogs & focus restoration** | Trigger vault unlock, recovery confirmation, and model download consent modals; press `Tab` repeatedly past last focusable item, then press `Escape` or Cancel. | `role="dialog"` + `aria-modal="true"` announced; `Tab`/`Shift+Tab` stays strictly inside modal; closing restores focus to exact triggering button. |
| `NVDA-05` | **Form labels, errors & live progress** | Submit empty/invalid vault passphrase, reject model consent, and start synthetic Local OCR / model action. | Native validation & `aria-live="polite"` error/progress announcements spoken without stealing keyboard focus; error text explains recovery step. |
| `NVDA-06` | **Arabic RTL & bidirectional clinical/FHIR text** | Switch UI to `العربية`; read mixed Arabic prose containing English identifiers (`LOINC`, `FHIR`, `b40bb743`, SHA-256 snippets, model names). | Whole document switches to `dir="rtl"`; mixed Latin tokens in `dir="auto"` elements do not reverse digits/IDs or garble punctuation. |
| `NVDA-07` | **Zoom (`200%`), Windows Contrast Themes & Reduced Motion** | Set OS/WebView zoom to `200%` (1280×720 base), enable a Windows Contrast Theme (`Aquatic`/`Desert`), and enable Windows *Show animations = Off*. | Zero text overlap, zero clipped buttons/inputs at `200%`, focus rings & table borders visible in `forced-colors`, animations suppressed under `prefers-reduced-motion`. |

---

## 3. Manual Human Qualification Protocol — macOS + VoiceOver (English & Arabic RTL)

**Prerequisites:** Clean Apple Silicon and/or Intel macOS (Sonoma/Sequoia), qualified ad-hoc `MedScale_0.1.0_aarch64.dmg` (`5fff158d...`) or `x64.dmg` (`6cfbcbb9...`), VoiceOver (`Cmd+F5`), VoiceOver Arabic & English voices installed, synthetic workspace fixtures only.

| ID | Journey / Check | Operator Action (Keyboard-Only / VoiceOver) | Pass Criterion |
|---|---|---|---|
| `VO-01` | **First-run & Web Rotor (`VO+U`)** | Launch via Finder *Open* disclosure; open Web Rotor (`VO+U`) on Landing, `Patients`, `Documents`, `Models`, `Audio`. | Landmarks, Headings, Form Controls, and Tables appear cleanly in Rotor with non-empty descriptive names. |
| `VO-02` | **Linear reading order & RTL mirroring** | Step through full screen with `VO+Right` / `VO+Left` in English (`LTR`) and Arabic (`RTL`). | `VO` cursor order matches visual reading flow in both directions without jumping back to hidden chrome. |
| `VO-03` | **Modal containment & AppKit pickers** | Open Vault/Consent modals (`VO+Space`) and native WAV/Folder pickers; dismiss with `Escape` and `Cmd+W` guard. | Modal traps `VO` cursor until closed; cancelling AppKit file/folder pickers returns focus and keeps controls enabled. |
| `VO-04` | **Live regions, bidi tokens & error recovery** | Trigger invalid input, missing consent, and synthetic inference/OCR status updates; read mixed Arabic/FHIR identifiers. | `aria-live="polite"` messages spoken concisely; Latin technical tokens stay readable inside Arabic UI. |
| `VO-05` | **macOS Display Accessibility (`Zoom`, `Increase Contrast`, `Reduce Motion`)** | Enable macOS *Increase Contrast*, *Reduce Motion*, and `200%` text scaling / narrow viewport (`<=1024px`). | All actions reachable without horizontal scroll truncation; high-contrast focus borders clearly visible. |

---

## 4. Human Evaluation Recording Template (To Complete Externally Before Closing Gate)

| Journey ID | Tester / Assistive Tech & Version | Locale (`EN`/`AR`) | Platform / OS Build | Result (`PASS`/`FAIL`/`BLOCKED`) | Defect Issue Link (if `FAIL`) |
|---|---|---|---|---|---|
| `NVDA-01` .. `NVDA-07` | *Pending independent human AT evaluator* | `EN` + `AR` | Windows 11 + NVDA | `NOT_RUN` | — |
| `VO-01` .. `VO-05` | *Pending independent human AT evaluator* | `EN` + `AR` | macOS + VoiceOver | `NOT_RUN` | — |

**Gate Closing Criteria:** Every row (`NVDA-01`..`07`, `VO-01`..`05`) passed by an independent human assistive-technology evaluator without unresolved P0/P1 blockers, plus founder sign-off updating [`EXTERNAL_GATES.md`](EXTERNAL_GATES.md).
