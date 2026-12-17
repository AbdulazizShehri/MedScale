# MedScale Beta & `v0.1.0` Release Candidate: known issues

This list reflects both the **published immutable engineering beta** [`v0.1.0-beta.1`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0-beta.1) (`id: 464747000`, tag commit `3341ddb9f9d0ce15d6cee1326dd3ad2dabd8105d`, CI run [`46553394643`](https://github.com/AbdulazizShehri/MedScale/actions/runs/46553394643), live on [`https://medscale.si/download/`](https://medscale.si/download/)) and the **qualified unpublished `v0.1.0` draft candidate** (Draft ID `471725312`, RC run [`49572114467`](https://github.com/AbdulazizShehri/MedScale/actions/runs/49572114467) from `main@b40bb743b6aa1016a1df1bdc4b2556ddfe389285`, awaiting explicit founder authorization on [#566](https://github.com/AbdulazizShehri/MedScale/issues/566)).

`RELEASE_READY=false`, `REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`, `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`, `TAURI_WEBVIEW_PRIVACY_QUALIFICATION=OPEN`. `v0.1.0-beta.1` is unsigned (Windows/Linux/CLI) and ad-hoc signed / not notarized (macOS), and passing Beta or `v0.1.0` CI checks is not clinical validation or a full privacy assurance. Real patient data is not authorized.

Found something not on this list? [Open an issue](https://github.com/AbdulazizShehri/MedScale/issues/new/choose). For security problems, use [private reporting](https://github.com/AbdulazizShehri/MedScale/security/advisories/new).

## Platforms

- **Windows x64:** the installer and portable zip are unsigned. SmartScreen warns (More info → Run anyway) and Windows 11 Smart App Control blocks unsigned executables until founder Store MSIX ([#507](https://github.com/AbdulazizShehri/MedScale/issues/507)) or SignPath Foundation onboarding is completed.
- **macOS (Apple Silicon and Intel):** DMGs are ad-hoc signed only, with no Developer ID and no notarization, so Gatekeeper requires System Settings → Privacy & Security → Open Anyway once. VoiceOver has not been run, and the full interactive journey has only run on test builds (DMGs pass real mount, install, launch, quit, reopen, and removal checks).
- **Linux desktop (x64 and arm64):** unsigned `.deb` and AppImage built on Ubuntu 22.04 in CI, verified for install, launch, reinstall-keeping-data, and removal on disposable runners; arm64 requires ARMv8.2-A with FP16.
- **Not tested:** sudden power loss on real hardware, broad end-user desktop hardware diversity, and upgrades between two different released versions.

## Build and release

- The builds are not byte-reproducible across independent rebuilds without locked CI artifacts.
- No automatic updates: users install a newer version over the old one (back up the vault first via `Settings -> Back up vault`).
- The published [`v0.1.0-beta.1`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0-beta.1) release (`464747000`) is immutable (`35` assets, SLSA `attestations/74436760`).
- The staged `v0.1.0` release candidate artifact (`medscale-release-candidate-0.1.0`, run `49572114467`, artifact ID `16907833176`, SLSA [`attestations/81747707`](https://github.com/AbdulazizShehri/MedScale/attestations/81747707)) expires on **2027-03-15** (`2027-03-15T16:47:16Z`) and remains unpublished Draft `471725312` pending [#566](https://github.com/AbdulazizShehri/MedScale/issues/566).

## App behaviour

- **Updating between versions is only partly tested.** Reinstall-keeping-data passes; `v0.1.0` introduces live upgrade continuity once published after `v0.1.0-beta.1`.
- **Model digests** for all 5 allowlisted Whisper models are unchanged since passing 15/15 digest/signature verification. They are verified against pinned digests on every download and activation, and damaged caches can be cleared from the UI (**Remove saved model…**).
- **Recovery codes (`#457`):** shown-once recovery codes trigger a window-close warning while visible and can be replaced at any time from Settings or the CLI (`medscale vault replace-recovery-codes`) using the current passphrase.
- **WebView2 InPrivate privacy gate (`#460`):** `v0.1.0` RC run [`49572114467`](https://github.com/AbdulazizShehri/MedScale/actions/runs/49572114467) (`b40bb743`, Windows installed NSIS journey `26/26` PASS and Ubuntu 22.04 `.deb` journey PASS) verified live `ICoreWebView2_13::Profile()?.IsInPrivateModeEnabled == true` across all `7/7` launches (`PREF_ON_DISK first=0 second=0`, `webview_residue.hits=0` after a passing positive control) on Windows and `files_examined=68, canary_hits=0, webkit_init_salt=1` on Linux. `TAURI_WEBVIEW_PRIVACY_QUALIFICATION` stays `OPEN` pending cross-platform interactive macOS/Linux residue parity and independent human security review; see [`docs/qualification/WEBVIEW_PRIVACY_QUALIFICATION_EVIDENCE.md`](../qualification/WEBVIEW_PRIVACY_QUALIFICATION_EVIDENCE.md).

## Security

No independent human security review or legal review has been done yet. The reviews so far were AI-assisted reviews. Engineering items resolved on `main` include B1–B5, 64 MiB Argon2id with legacy rewrap (`#526`), secret zeroization (`#526`), cross-platform crash-dump hardening (`#526`), keyed sealed-blob filenames and fixed path-free errors (`#527`), Browse URL path PII scanning (`#527`), Rust-side idle auto-lock (`#528`), safe model destination/config/SQLite hardening (`#529`), and sealed desktop pack/ASR helpers (`#531`). Residual architectural limits that remain open:

- Pack signing has no external publisher trust root yet, so packaged builds enforce pinned SHA-256 digests on allowlisted Whisper models and refuse arbitrary external Packs.
- Local rollback detection (B4) uses a device-local generation record beside the vault; an attacker with full filesystem access who also deletes that record defeats it.
- The bundled sample workspace is intentionally unencrypted and refuses all user FHIR imports (B1, `#524`).
- Sealing a large vault requires temporary disk headroom (approximately 3.6× the active database size during atomic re-seal).
- Real patient data (`REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`) and clinical use remain unauthorized pending independent security review, legal/regulatory review (B6 drafts in `docs/legal/drafts`), and written founder authorization.
