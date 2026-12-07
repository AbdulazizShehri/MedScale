# MedScale Tauri WebView Privacy Qualification Evidence (`TAURI_WEBVIEW_PRIVACY_QUALIFICATION`)

**Gate status:** `OPEN` (preserved intentionally; closing this gate requires cross-platform interactive residue verification plus independent human security review and formal founder sign-off).

This document summarizes the **reproducible technical evidence currently established** across desktop platforms and explicitly states what remains **unqualified**.

---

## 1. Runtime & Automated Evidence Matrix

| Platform / WebView Engine | Ephemeral / Private Configuration | Reproducible CI / Code Evidence | Remaining Gaps Keeping Gate `OPEN` |
| --- | --- | --- | --- |
| **Windows (`WebView2` / Chromium)** | `.incognito(!cfg!(feature = "e2e-webdriver"))` in [`apps/desktop-tauri/src-tauri/src/main.rs`](../../apps/desktop-tauri/src-tauri/src/main.rs) + Chromium background-networking disable flags (`--disable-background-networking`, `--disable-component-update`, `--disable-sync`, `--no-pings`, etc.) + live COM probe (`ICoreWebView2_13::Profile()?.IsInPrivateModeEnabled`) in [`apps/desktop-tauri/src-tauri/src/webview_privacy.rs`](../../apps/desktop-tauri/src-tauri/src/webview_privacy.rs) | **RC Run `47714486421` (`03526a25`) — `installed / Installed journey (Windows x64)` (`26/26` steps `PASS`):** `INPRIVATE` live COM probe reported `true` across all **7/7** launches (`first`, `second`, `third`, `after-kill`, `after-clean-close`, `encrypted-unlock`, `reinstall-unlock`); `PREF_ON_DISK first=0 second=0`; positive scan control (`webview-scan-finds-a-planted-marker`) `PASS`; `WEBVIEW_RESIDUE` reported **`0` hits** under `EBWebView` after full workspace interaction. Unit tests in [`apps/desktop-tauri/src-tauri/src/webview_privacy.rs`](../../apps/desktop-tauri/src-tauri/src/webview_privacy.rs) & [`scripts/e2e/webview-disk-audit.test.mjs`](../../scripts/e2e/webview-disk-audit.test.mjs). | OS-level swap/pagefile, crash dumps outside process hardening, volume shadow/backups, GPU/system font caches outside `EBWebView`, and **independent human security review** remain open before any real patient data authorization. |
| **macOS (`WKWebView` / WebKit)** | `.incognito(!cfg!(feature = "e2e-webdriver"))` sets non-persistent `WKWebsiteDataStore`; external navigation and new-window requests denied in `main.rs` | Real-DMG installed qualification ([`scripts/e2e/installed-dmg-macos.sh`](../../scripts/e2e/installed-dmg-macos.sh)) passes launch/quit/reopen/remove on Apple Silicon (`macos-latest`) and Intel (`macos-15-intel`) in RC Run `47714486421`; read-only `WKWEBVIEW_STORAGE_FILES` / `WKWEBVIEW_PERSISTENT_COOKIES` telemetry added for subsequent DMG runs. | Does **not** yet have a full interactive multi-step workspace + UI automation disk-residue scan comparable to Windows UIA `installed-journey.mjs`, nor a native runtime Objective-C/Swift `WKWebsiteDataStore.isPersistent == false` live COM-equivalent probe. |
| **Linux (`WebKitGTK`)** | `.incognito(!cfg!(feature = "e2e-webdriver"))` configures ephemeral `WebKitWebContext` / `WebsiteDataManager`; external navigation & new windows blocked in `main.rs` | `.deb` and AppImage package launch checks pass on hosted Ubuntu runners (`release-candidate.yml` & `desktop-e2e`). | Full multi-step Linux interactive user-journey disk-residue scan (equivalent to `installed-journey.mjs`) and runtime `webkit_website_data_manager_is_ephemeral` assertion remain open. |

---

## 2. Boundary Statement

- `TAURI_WEBVIEW_PRIVACY_QUALIFICATION` MUST **NOT** be closed by CI checks alone.
- Real patient records (`REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`) and clinical use (`CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`) remain strictly prohibited until independent human security review, legal/regulatory review, and explicit founder authorization are completed.
