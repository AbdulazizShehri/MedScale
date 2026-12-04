# MedScale 0.1.0 Release Candidate

**Status: Release Candidate Qualification Pending (`draft: true`, not published).**
Target release tag: `v0.1.0` (qualified source commit on `main` to be recorded upon completion of `.github/workflows/release-candidate.yml` with `version=0.1.0`).

- **Preserved Immutable Beta Release:** [`v0.1.0-beta.1`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0-beta.1) (ID `464747000`, `35` assets, `immutable: true`) remains untouched and live on [`https://medscale.si/download/`](https://medscale.si/download/) until explicit founder authorization activates `v0.1.0`.
- **Safety & Clinical Boundaries (Preserved):**
  - `REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`
  - `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`
  - `RELEASE_READY=false`
  - `TAURI_WEBVIEW_PRIVACY_QUALIFICATION=OPEN`
  - Synthetic workspaces and opted-in, licensed non-patient speech only. Patient records and live clinical deployment are not authorized.
- **Signing & Store Policy (Preserved):** Windows, Linux, and CLI artifacts remain **unsigned** and macOS DMGs remain **ad-hoc signed / not notarized**. Zero-cost Microsoft Store MSIX ([#507](https://github.com/AbdulazizShehri/MedScale/issues/507)) and SignPath Foundation packets remain prepared and founder-gated ([SIGNPATH_APPLICATION_PACKET.md](SIGNPATH_APPLICATION_PACKET.md), [MICROSOFT_STORE_SUBMISSION.md](MICROSOFT_STORE_SUBMISSION.md), [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md)).

## Release Candidate Qualification Checklist

1. Merge all `v0.1.0` engineering PRs ([#560](https://github.com/AbdulazizShehri/MedScale/pull/560)–[#564](https://github.com/AbdulazizShehri/MedScale/pull/564)) and the release-qualification/MSIX-hardening documentation PR onto `main`.
2. Deploy updated bilingual EN/AR website to [`https://medscale.si/`](https://medscale.si/) via manual `workflow_dispatch` on `.github/workflows/website.yml` (`ref: main`).
3. Verify `windows-msix-qualification.yml` passes cleanly on `main`.
4. Dispatch `.github/workflows/release-candidate.yml` on `main` with `version=0.1.0` (`15/15` jobs green).
5. Verify downloaded RC bundle (`SHA256SUMS`, ClamAV `0` infected, `artifact-inventory.json`, `audit_medscale_identity.py --strict` = `0`, and `gh attestation verify` SLSA v1 provenance).
6. Validate `npm --prefix web run activate-release -- ...` in **dry-run mode only** (leaving `web/src/lib/release-manifest.json` and `web/src/lib/release.ts` at `v0.1.0-beta.1` until founder signs off).
7. Create **DRAFT** GitHub release `v0.1.0` with all qualified RC assets and open the Founder Release Authorization Issue with exact `APPROVE`/`SIGNING` instructions.
