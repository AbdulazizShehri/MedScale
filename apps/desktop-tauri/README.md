# MedScale desktop (Tauri)

**Starting Beta 0.1.0?** Read the [first-run guide](../../docs/BETA_FIRST_RUN.md) before opening an unsigned installer or changing an existing vault. The Audio tab also supports real, nonpatient WAV recordings using an explicitly downloaded, locally verified Whisper model. Engineering installer availability does not mean a public release has been published.

The Tauri 2 desktop shell over the real MedScale Core. Rust owns the Core session (`CliSession`, in-process `CoreFacade`), the same way the Slint desktop does. The React/TypeScript frontend only renders projections and sends bounded requests. No vault key, passphrase or Core handle crosses into the WebView after a command returns.

Feature surfaces reuse the Slint desktop view models through `crates/medscale-desktop-vm`, so both desktops present the same Core truth:

| Area | Routes |
| --- | --- |
| Clinical | Patients (brief, timeline, labs, coverage, sources), Documents, Insights, Evidence |
| Research | Projects, Data, Browse, Analytics, Knowledge, Research OS |
| Intelligence | Models, MedAgent, Model Fleet |
| Operations | Workflows, Tasks, Messages, Collaboration, Audio |
| Governance | Privacy, Audit Trail, Exports, Integrations, Settings, About |

Workspaces:

- **Synthetic workspace.** Opens a synthetic vault in app-local data. On first open, two synthetic subjects are seeded through governed FHIR ingest and proposal promotion, using the repository fixtures. Patient/clinical content remains synthetic; real **nonpatient** speech is an optional separately consented Audio workflow, not an automatically provided fixture.
- **Encrypted vault.** Created and unlocked with a passphrase, which is not an identity, and gets recovery codes. An encrypted vault starts without subjects and accepts sealed local FHIR ingest (`REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`).

From this directory:

```text
npm ci --ignore-scripts
npm test
npm run build
npm run tauri -- dev
```

Native builds on Windows need Strawberry Perl first on `PATH`, with `PERL` pointing at it, for the vendored OpenSSL used by SQLCipher. The Git-for-Windows msys perl does not work.

## Local Audio quick start

1. Open **Audio** in a local workspace and select a pinned Whisper model. English-only and multilingual checkpoints are distinct; choose a multilingual checkpoint for Arabic.
2. Select **Check disk budget** to see available and required storage. Approve the exact model source in the checkbox, then select **Download, verify and install**. The download is optional; no speech-model weights ship inside the installer.
3. For an already downloaded Pack, use **Activate saved model**. MedScale checks signed Pack identity before Core admission and does not overwrite an existing incomplete cache.
4. Choose **Browse WAV…** to import a supported PCM WAV recording (16 kHz, 16-bit). Imports are bounded to **32 MiB**. Choose English or Arabic before transcription, then review and correct the local transcript.
5. Existing recordings and transcript revisions persist in their workspace. Do not assume closing the window or uninstalling the desktop deletes recorded data; manage retention deliberately.

The application does not silently upload imported recordings. Fetching an approved model is a separate, user-confirmed network operation. On standard, disposable GitHub-hosted runners, [Windows native E2E #40575188135](https://github.com/AbdulazizShehri/MedScale/actions/runs/40575188135) passed **26/26** user journeys, including the GUI model download, real LibriSpeech transcription and persistence after restart. [macOS native WKWebView E2E #40687382970](https://github.com/AbdulazizShehri/MedScale/actions/runs/40687382970) independently passed disk preflight, **download disabled before user consent**, user-approved Whisper acquisition and activation, and visible transcription from genuine licensed human speech. The macOS native dialog picker, VoiceOver, offline/insufficient-space errors, signed installer and real end-user hardware remain separate qualifications; read-speech measurements do not establish clinical ASR accuracy.

## Tests

- `cargo test` in `src-tauri` runs the command layer against a real Core through Tauri's `MockRuntime`.
  - `feature_tests.rs` drives every surface end to end: seed, read, create, execute, compare, lock.
  - It also covers encrypted create, lock, unlock and the wrong-passphrase path.
  - `permission_tests.rs` checks that the capability grants exactly the generated command list.
- `npm test` runs the route and IPC contract tests.

## Visual QA

`feature_tests.rs` can record every command response:

```text
MEDSCALE_UI_FIXTURES=/path/ui-fixtures.json cargo test every_surface_runs_against_real_core
npm run build
node qa/serve.mjs /path/ui-fixtures.json 47124
```

`qa/` replays those real responses into the built frontend, so pages can be captured in a browser without a native shell. The hash selects the start state:

- `#route=Patients&subject=synthetic-subject-ada`
- `&theme=light`
- `&density=compact`
- `&locked=1&gate=access` for the unlock screen

The QA files are never bundled into the app.

## Engineering installers (Spec 101)

CI builds **unsigned** engineering packages from the exact PR head (`specs/101-tauri-release-packaging`). They are engineering artifacts, not releases: `RELEASE_READY=false`, `SIGNING=NOT_GRANTED`.

| Platform | Package | Notes |
|---|---|---|
| Windows | NSIS `MedScale_<version>_x64-setup.exe`, per-user install | The installer never downloads WebView2 (`webviewInstallMode=skip`). The **Microsoft Edge WebView2 Evergreen Runtime is a prerequisite**: it ships with Windows 11 and is serviced on supported Windows 10. Without it, MedScale fails to start rather than downloading anything. Unsigned, so Windows SmartScreen may warn on first run. |
| macOS | `MedScale.app` and `MedScale_<version>_<arch>.dmg` (`aarch64` & `x64`) | Ad-hoc signed / not Apple Developer ID signed or notarized, so Gatekeeper blocks it by default. Opening the DMG shows the Apache-2.0 license as a click-through agreement (from `bundle.licenseFile`). |
| Linux | `MedScale_<version>_<arch>.deb`, `.rpm`, and AppImage (`x86_64` & `aarch64`) | Unsigned engineering packages built with vendored `vendor/glib-0.18.5` (including the RUSTSEC-2024-0429 fix; see `EXTERNAL_GATES.md`). Full Linux user-journey E2E and runtime WebKitGTK ephemeral-session probing remain open (`TAURI_WEBVIEW_PRIVACY_QUALIFICATION`). |

Release tags: `v0.1.0-beta.1` is an immutable public pre-release. Any subsequent `v0.1.0` candidate remains a separate draft release unless explicitly approved and activated by the founder.

Each package ships in a verified release set:
- `package-manifest.json`, which binds the source and tree SHAs, both `Cargo.lock` files, `package-lock.json`, the toolchain, and the installer, SBOM and NOTICE digests;
- `SHA256SUMS`, `SBOM.cdx.json`, `NOTICE.md`, the licenses and the MPL source archives.

Check a release set with:

```text
pwsh ./scripts/verify-tauri-release.ps1 -Root <release-set-dir> -ExpectedSourceSha <commit>
```

App data lives under `org.medscale.desktop.preview`:
- Windows: `%LOCALAPPDATA%`
- macOS: `~/Library/Application Support`
- Linux: `~/.local/share`

Whether an uninstall removes app data is measured per platform in the Spec 101 evidence, not assumed. Remove encrypted vaults deliberately: an uninstaller is not a vault deletion tool.

## Capability and navigation policy

- Only the main local window has a capability, and it grants exactly the commands listed in `build.rs`.
- Only the `"dialog:allow-open"` file/folder picker permission is granted; no arbitrary filesystem, HTTP, shell, process, clipboard or window-control permission is granted.
- Navigation accepts only the packaged application origins. Debug builds also accept the loopback Vite origin.
- New windows are denied.
- The production CSP has no remote connection origin.
- WebView incognito mode is a mitigation. It does not by itself establish cache, crash, log or storage containment.
- Fonts (Inter, Noto Sans Arabic, JetBrains Mono), icons and the MedScale mark are bundled locally.
- Selected project IDs remain only in React memory and clear when a vault closes or reloads. Non-identifying viewer preferences (`theme`, `density`, and `locale`) persist locally through Core's `ui-prefs.json`; WebView storage stays ephemeral under InPrivate/ephemeral webview settings (F096-T05).

## Qualification status

- Real PHI is not authorized.
- Dependency policy checks the repository `deny.toml` (`cargo-deny`) across workspace targets; Linux desktop builds pin `vendor/glib-0.18.5` (RUSTSEC-2024-0429 fixed). See `docs/qualification/EXTERNAL_GATES.md`.
- Unsigned/ad-hoc Beta installers (`v0.1.0-beta.1` immutable public pre-release across Windows x64, macOS ARM64/x64, and Linux x64/ARM64; native WebView2/WKWebView audio runs linked above) have source-bound CI evidence. **Third-party code signing/notarization, end-user device and VoiceOver/comprehensive accessibility matrix, macOS native picker/VoiceOver, Linux WebKitGTK full E2E + runtime probe, offline/low-space negative cases and independent privacy audit** remain separate qualification work.
- Do not infer product or private-data readiness from this desktop.
