# MedScale 0.1.0 Release Candidate

**Status: Qualified at `b40bb743b6aa1016a1df1bdc4b2556ddfe389285` (RC run [`49572114467`](https://github.com/AbdulazizShehri/MedScale/actions/runs/49572114467), attempt 3, `16/16` green, `34/34` `SHA256SUMS` + SLSA [`attestations/81747707`](https://github.com/AbdulazizShehri/MedScale/attestations/81747707) verified, ClamAV `1.5.5` `0/34` infected). Artifact `medscale-release-candidate-0.1.0` (ID `16907833176`, `504,878,527` bytes, expires `2027-03-15T16:47:16Z`) is staged in unpublished Draft Release `471725312` (`35/35` assets). Final release publication requires explicit founder approval in [#566](https://github.com/AbdulazizShehri/MedScale/issues/566) bound to `b40bb743b6aa1016a1df1bdc4b2556ddfe389285` and run `49572114467`.**

- **Target release tag:** `v0.1.0`
- **Qualified build source commit:** `b40bb743b6aa1016a1df1bdc4b2556ddfe389285` (subsequent documentation-only commits modify zero binary, Rust crate, desktop, CLI, packaging, or website bundle files, preserving `49572114467` qualification).
- **Release candidate run:** [`49572114467`](https://github.com/AbdulazizShehri/MedScale/actions/runs/49572114467) (**16/16** jobs passed across Stage-1 builds, all 4 Stage-2 installed-package journeys — Windows x64, Ubuntu 22.04 `.deb`, macOS ARM64 DMG, macOS Intel DMG — and Stage-3 assemble, ClamAV `1.5.5` `0/34` infected, `SHA256SUMS` `878bffd43b5087e46e4f68f0f84d5c89d6cfbbc09facfed224b6962b0c29a9f8`, SLSA v1 [`attestations/81747707`](https://github.com/AbdulazizShehri/MedScale/attestations/81747707) `34/34` verified). Prior baseline RC `49306528918` (`e8cae30a`) and superseded earlier draft `47714486421` (`03526a25`) are replaced for `v0.1.0` publication.
- **Preserved Immutable Beta Release:** [`v0.1.0-beta.1`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0-beta.1) (ID `464747000`, `35` assets, `immutable: true`) remains untouched and live on [`https://medscale.si/download/`](https://medscale.si/download/) until explicit founder authorization activates `v0.1.0`.
- **Safety & Clinical Boundaries (Preserved):**
  - `REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`
  - `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`
  - `RELEASE_READY=false`
  - `TAURI_WEBVIEW_PRIVACY_QUALIFICATION=OPEN` (see [WEBVIEW_PRIVACY_QUALIFICATION_EVIDENCE.md](../qualification/WEBVIEW_PRIVACY_QUALIFICATION_EVIDENCE.md))
  - Synthetic workspaces and opted-in, licensed non-patient speech only. Patient records and live clinical deployment are not authorized.
- **Signing & Store Policy (Preserved):** Windows, Linux, and CLI artifacts remain **unsigned** and macOS DMGs remain **ad-hoc signed / not notarized**. Zero-cost Microsoft Store MSIX ([#507](https://github.com/AbdulazizShehri/MedScale/issues/507)) and SignPath Foundation packets remain prepared and founder-gated ([SIGNPATH_APPLICATION_PACKET.md](SIGNPATH_APPLICATION_PACKET.md), [MICROSOFT_STORE_SUBMISSION.md](MICROSOFT_STORE_SUBMISSION.md), [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md)).

## Release Candidate Publication Sequence

1. Verify Draft Release `471725312` (`target_commitish: b40bb743b6aa1016a1df1bdc4b2556ddfe389285`, `35/35` assets matching `49572114467`) and Approval Issue [#566](https://github.com/AbdulazizShehri/MedScale/issues/566) (`27`-line founder template validated against `web/src/lib/release-verify.ts`).
2. After `@AbdulazizShehri` posts the unedited `27`-line approval comment on [#566](https://github.com/AbdulazizShehri/MedScale/issues/566), publish `v0.1.0` (`target_commitish: b40bb743b6aa1016a1df1bdc4b2556ddfe389285`) as an **immutable** GitHub Release without altering `v0.1.0-beta.1`.
3. Activate `v0.1.0` on `web/` via `node --experimental-strip-types web/scripts/activate-release.mjs <path-to-49572114467-inventory.json> v0.1.0 <comment-url> <comment-url> --apply`, verify `web/scripts/verify-release.mjs`, merge the website cutover PR, and deploy `medscale.si`.
