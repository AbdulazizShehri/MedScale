# MedScale `v0.1.0` Final Release Publication, Website Cutover & Founder Action Handoff

- **Qualified Build Source Commit:** `b40bb743b6aa1016a1df1bdc4b2556ddfe389285` (documentation commits after `b40bb743` modify `docs/**` only; zero binary/crate/packaging/web bytes changed)
- **Qualified RC Workflow Run:** [`49572114467`](https://github.com/AbdulazizShehri/MedScale/actions/runs/49572114467) (`16/16` PASS, artifact `16907833176`, `504,878,527` B, `34/34` `SHA256SUMS` `878bffd43b5087e46e4f68f0f84d5c89d6cfbbc09facfed224b6962b0c29a9f8`, SLSA v1 [`attestations/81747707`](https://github.com/AbdulazizShehri/MedScale/attestations/81747707) `34/34`, ClamAV `1.5.5` `0/34` infected)
- **Published Immutable `v0.1.0` Release:** [`v0.1.0`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0) (`471725312`, `tag_name: v0.1.0`, `target_commitish: b40bb743b6aa1016a1df1bdc4b2556ddfe389285`, `draft: false`, `immutable: true`, `35/35` assets byte- & digest-verified, approved by unedited founder comment [`#566#issuecomment-7810126928`](https://github.com/AbdulazizShehri/MedScale/issues/566#issuecomment-7810126928))
- **Preserved Immutable Beta Fallback:** [`v0.1.0-beta.1`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0-beta.1) (`464747000`, `isImmutable: true`, `35` assets)
- **Safety Boundaries:** `REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`, `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`, `RELEASE_READY=false`, `TAURI_WEBVIEW_PRIVACY_QUALIFICATION=OPEN`, `FINAL_V0_UI_ACCESSIBILITY_QUALIFICATION=EXTERNAL_MEASUREMENT_REQUIRED`
- **Historical Sponsorship Record:** PR `#573` (development API credit acknowledgment) was **declined by the founder and closed without merging** (`mergedAt: null`, `#573#issuecomment-7807094671`); MedScale has zero external funding, credential, or inference dependency on that provider.

---

## 1. Post-Approval Release Publication Procedure (Execute Only After Issue `#566` Comment)

1. **Validate Founder Approval Comment (`#issuecomment-<ID>`):**
   - Confirm Issue `#566` comment author is `@AbdulazizShehri` (ID `222180173`), `created_at === updated_at` (unedited), and the body contains all **27** validated lines (`RELEASE v0.1.0 b40bb743b6aa1016a1df1bdc4b2556ddfe389285` + `13` `APPROVE <sha256>` + `13` `SIGNING <platform> <unsigned|ad-hoc>`).
2. **Pre-Publication Draft & Tag Guard:**
   - Verify `git ls-remote --tags origin` contains no unauthorized `refs/tags/v0.1.0`.
   - Verify Draft Release `471725312` still reports `draft: true`, `target_commitish: b40bb743b6aa1016a1df1bdc4b2556ddfe389285`, and `35/35` assets matching `D:\MedScale-RC-0.1.0-49572114467\SHA256SUMS` byte sizes & SHA-256 digests.
3. **Configure Immutable Release & Publish Exact Draft `471725312`:**
   - Do **not** alter `v0.1.0-beta.1` (`464747000`). Enable GitHub Immutable Releases and publish Draft `471725312` (`draft: false`, `prerelease: false`, `tag_name: v0.1.0`, `target_commitish: b40bb743b6aa1016a1df1bdc4b2556ddfe389285`).
4. **Post-Publication Verification:**
   - Confirm `releases/tags/v0.1.0` reports `draft: false`, `immutable: true`, `35` assets, `commits/v0.1.0` resolves to `b40bb743b6aa1016a1df1bdc4b2556ddfe389285`, `gh attestation verify` passes against the downloaded `v0.1.0` assets, and HTTP `HEAD`/byte-hash checks succeed on all 13 public installers/CLI archives.

---

## 2. Website Cutover & Rollback Procedure (`https://medscale.si/`)

*(Do NOT activate `web/` until `v0.1.0` is published and verified immutable on GitHub.)*

1. **Dry-Run Already Verified:** `node --experimental-strip-types web/scripts/activate-release.mjs D:\MedScale-RC-0.1.0-49572114467\artifact-inventory.json v0.1.0 https://github.com/AbdulazizShehri/MedScale/issues/566 https://github.com/AbdulazizShehri/MedScale/issues/566` -> `DRY_RUN_OK platforms=13`.
2. **Apply Activation After Publication:**
   ```powershell
   Push-Location D:\MedScale\web
   node --experimental-strip-types scripts/activate-release.mjs `
     D:\MedScale-RC-0.1.0-49572114467\artifact-inventory.json `
     v0.1.0 `
     "https://github.com/AbdulazizShehri/MedScale/issues/566#issuecomment-<ID>" `
     "https://github.com/AbdulazizShehri/MedScale/issues/566#issuecomment-<ID>" `
     --apply
   node --experimental-strip-types scripts/verify-release.mjs
   npm run check
   ```
   *(If any check fails, `activate-release.mjs` automatically rolls back `release-manifest.json` and `release.ts`.)*
3. **Commit, Merge, Deploy & Live Verify:**
   - Merge the `web/` cutover PR, run `.github/workflows/website.yml`, and verify HTTP 200 + live checksums across all 8 EN/AR routes (`/`, `/download/`, `/models/`, `/security/`, `/ar/`, `/ar/download/`, `/ar/models/`, `/ar/security/`), desktop & mobile viewports (`audit:layout`, `audit:a11y`), release notes, unsigned/ad-hoc disclosures, non-clinical/non-PHI disclaimers, platform selection, and all 13 downloaded binaries' SHA-256 digests.
4. **Rollback Procedure:** Revert the `web/src/lib/release-manifest.json` + `web/src/lib/release.ts` commit to point `medscale.si` back to immutable `v0.1.0-beta.1` and redeploy `website.yml`; desktop users back up via `Settings -> Back up vault` and reinstall `v0.1.0-beta.1`.

---

## 3. Prioritized Founder Action Matrix

| Priority | Action Area | Link / Target | Consequences of Approval / Completion | Independent Work Done vs. Founder-Only Mandate |
|---|---|---|---|---|
| **1** | **Research-Release Approval (`v0.1.0`)** | [`#566#issuecomment-7810126928`](https://github.com/AbdulazizShehri/MedScale/issues/566#issuecomment-7810126928) | Completed (`27`-line unedited comment by `@AbdulazizShehri` ID `222180173`, `64`-hex verified across all `13` platforms) | **Completed** (`Issue #566` closed). |
| **2** | **Immutable Release Publication (`v0.1.0`)** | [`releases/tag/v0.1.0`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0) | Published immutable `v0.1.0` (`471725312`, `35` assets) at `b40bb743` while preserving fallback `v0.1.0-beta.1` (`464747000`) | **Completed.** |
| **3** | **Website Cutover (`medscale.si`)** | [`medscale.si/download/`](https://medscale.si/download/) · [`activate-release.mjs`](../../web/scripts/activate-release.mjs) | Activated `v0.1.0` (`#566#issuecomment-7810126928`), verified `13/13` live downloads, updated EN/AR site & deployed | **Completed** via activation PR & `website.yml`. |
| **4** | **SignPath Foundation OSS Application** | [`https://signpath.org/apply`](https://signpath.org/apply) · [`SIGNPATH_APPLICATION_PACKET.md`](SIGNPATH_APPLICATION_PACKET.md) | Eliminates Windows SmartScreen *Unknown publisher* warning via free SignPath Foundation cert (after approval + secrets setup) | Policy, readiness script (`PREPARED_NOT_ACTIVE`), SLSA/SBOMs, `webpki-roots` disclosure complete. **Founder mandatory** (MFA account, application form, Approver role). |
| **5** | **Microsoft Store MSIX Submission** | [`Issue #507`](https://github.com/AbdulazizShehri/MedScale/issues/507) · [`https://storedeveloper.microsoft.com`](https://storedeveloper.microsoft.com) · [`MICROSOFT_STORE_SUBMISSION.md`](MICROSOFT_STORE_SUBMISSION.md) | Microsoft-countersigned MSIX distribution bypassing SmartScreen & Windows 11 Smart App Control (`$0` individual account) | Offline MSIX `0.1.65535.0` (`24,107,304` B) & Store copy/manifest prep complete. **Founder mandatory** (MSA + govt ID/selfie verification, Store ID reservation, Partner Center upload). |
| **6** | **Apple Developer ID & Notarization** | [`APPLE_MACOS_DISTRIBUTION_READINESS.md`](APPLE_MACOS_DISTRIBUTION_READINESS.md) · [`release-macos-signed.yml`](../../.github/workflows/release-macos-signed.yml) | Replaces macOS *Open Anyway* Gatekeeper prompt with `source=Notarized Developer ID` (ARM64 + Intel) | Fail-closed signing workflow & checklist complete. **Founder mandatory** (`$99/yr` Apple Developer decision + cert/app-specific password in protected `macos-signing` env). |
| **7** | **WebView Privacy Gate Closure** | [`WEBVIEW_PRIVACY_QUALIFICATION_EVIDENCE.md`](../qualification/WEBVIEW_PRIVACY_QUALIFICATION_EVIDENCE.md) | Evaluates closing `TAURI_WEBVIEW_PRIVACY_QUALIFICATION=OPEN` after interactive macOS/Linux residue + human security review | Windows `26/26` + Linux `.deb` + macOS DMG + normal-mode non-WebDriver audits (`50061423937` contract, `50061423978` welcome `141` files/`0` markers, `50064585777` post-sample `145` files/`0` markers) + `48/48` Node & `7/7` Python tests verified. **Human security reviewer + founder sign-off mandatory** to close gate. |
| **8** | **Accessibility (`NVDA` / `VoiceOver` / WCAG)** | [`ACCESSIBILITY_QUALIFICATION_PROTOCOL.md`](../qualification/ACCESSIBILITY_QUALIFICATION_PROTOCOL.md) | Moves `FINAL_V0_UI_ACCESSIBILITY_QUALIFICATION` from `EXTERNAL_MEASUREMENT_REQUIRED` after manual AT evaluation | Desktop `100/100`, website `47x5`, UIA `0` unnamed, hosted real NVDA `2026.3.0` (`50061412043`: `6/6` PASS, `blank_rows_announced: 0`) verified. **Human AT testers + founder review mandatory** for conformance claim. |
| **9** | **External Clinical, Legal & Human Security Review** | [`EXTERNAL_CLINICAL_LEGAL_SECURITY_HANDOFF.md`](../qualification/EXTERNAL_CLINICAL_LEGAL_SECURITY_HANDOFF.md) · [`docs/legal/drafts/`](../legal/drafts/README.md) | Required precondition before Option B/C real-PHI pilot or any future clinical/regulatory scope | B6 legal drafts, threat model, Local OCR `49437152242` evidence, and reviewer questionnaire complete. **Independent counsel, clinician & security assessor mandatory**. |
| **—** | ~~*Declined External Sponsorship*~~ | ~~PR `#573`~~ (**Closed unmerged**) | *None — declined by founder; zero dependency; removed from release requirements.* | **Completed:** `PR #573` closed unmerged (`#573#issuecomment-7807094671`), `0` repo/web/issue mentions remaining. |
