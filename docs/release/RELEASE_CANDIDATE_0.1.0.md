# MedScale 0.1.0 Release Candidate

**Status: Release Candidate Qualified & Staged as Unpublished Draft (`draft: true`, Release ID `471725312`, Founder Approval Pending in [#566](https://github.com/AbdulazizShehri/MedScale/issues/566)).**
- **Target release tag:** `v0.1.0`
- **Qualified source commit:** `03526a25d93506eb38c52823ee1cf19bb59cbb9e`
- **RC workflow run:** [`47714486421`](https://github.com/AbdulazizShehri/MedScale/actions/runs/47714486421) (**15/15** jobs passed; artifact `16021449707`, `504,473,372` bytes; SLSA v1 [`attestations/77264890`](https://github.com/AbdulazizShehri/MedScale/attestations/77264890) verified on `34/34` subjects; ClamAV `0` infected)
- **Offline Store MSIX Pack Receipt (`0.1.65535.0`):** `MedScale_0.1.65535.0_x64.msix` (`24,077,217` bytes, SHA-256 `c484a029d79245033853c86475b4bd2c61751c50b205fcb55da88b8853a0ec6a`, `signed: false`, `store_published: false`)

- **Preserved Immutable Beta Release:** [`v0.1.0-beta.1`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0-beta.1) (ID `464747000`, `35` assets, `immutable: true`) remains untouched and live on [`https://medscale.si/download/`](https://medscale.si/download/) until explicit founder authorization activates `v0.1.0`.
- **Safety & Clinical Boundaries (Preserved):**
  - `REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`
  - `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`
  - `RELEASE_READY=false`
  - `TAURI_WEBVIEW_PRIVACY_QUALIFICATION=OPEN` (see [WEBVIEW_PRIVACY_QUALIFICATION_EVIDENCE.md](../qualification/WEBVIEW_PRIVACY_QUALIFICATION_EVIDENCE.md))
  - Synthetic workspaces and opted-in, licensed non-patient speech only. Patient records and live clinical deployment are not authorized.
- **Signing & Store Policy (Preserved):** Windows, Linux, and CLI artifacts remain **unsigned** and macOS DMGs remain **ad-hoc signed / not notarized**. Zero-cost Microsoft Store MSIX ([#507](https://github.com/AbdulazizShehri/MedScale/issues/507)) and SignPath Foundation packets remain prepared and founder-gated ([SIGNPATH_APPLICATION_PACKET.md](SIGNPATH_APPLICATION_PACKET.md), [MICROSOFT_STORE_SUBMISSION.md](MICROSOFT_STORE_SUBMISSION.md), [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md)).

## Release Candidate Qualification Checklist

1. Merged all `v0.1.0` engineering PRs ([#560](https://github.com/AbdulazizShehri/MedScale/pull/560)–[#565](https://github.com/AbdulazizShehri/MedScale/pull/565)) onto `main` (`03526a25`).
2. Deployed bilingual EN/AR website to [`https://medscale.si/`](https://medscale.si/) and verified `windows-msix-qualification.yml` cleanly on `main`.
3. Completed `.github/workflows/release-candidate.yml` on `03526a25` with `version=0.1.0` (`15/15` jobs green) and verified downloaded RC bundle (`34/34` `SHA256SUMS`, ClamAV `0` infected, `artifact-inventory.json`, `audit_medscale_identity.py --strict` = `0`, and `gh attestation verify` SLSA v1 `34/34`).
4. Validated `npm --prefix web run activate-release -- ...` in **dry-run mode only** bound to tracking issue [#566](https://github.com/AbdulazizShehri/MedScale/issues/566) (leaving `web/src/lib/release-manifest.json` and `web/src/lib/release.ts` at `v0.1.0-beta.1` until founder signs off).
5. Staged **DRAFT** GitHub release `v0.1.0` (`471725312`, `35/35` assets uploaded) and opened Founder Release Authorization Issue [#566](https://github.com/AbdulazizShehri/MedScale/issues/566) with exact `RELEASE`/`APPROVE`/`SIGNING` instructions.
