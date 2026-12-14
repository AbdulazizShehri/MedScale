//! Runtime WebView privacy verification (Issue #460).
//!
//! Normal desktop builds configure `.incognito(true)` (`.incognito(false)` only
//! under the `e2e-webdriver` test feature). On Windows, this module also probes
//! the live Edge WebView2 COM object (`ICoreWebView2_13::Profile()?.IsInPrivateModeEnabled`)
//! so UI badges, about diagnostics, and E2E gates observe live runtime truth
//! rather than trusting a compile-time flag alone.

use std::sync::{
    Arc,
    atomic::{AtomicU8, Ordering},
};

use tauri::{Emitter, Manager};

/// Compile-time InPrivate policy: active on every normal/release build and
/// disabled only under the test-only `e2e-webdriver` automation feature.
pub const WEBVIEW_INPRIVATE_CONFIGURED: bool = !cfg!(feature = "e2e-webdriver");

const STATE_PENDING: u8 = 0;
const STATE_ACTIVE: u8 = 1;
const STATE_INACTIVE: u8 = 2;
const STATE_PROBE_FAILED: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InPrivateVerification {
    Pending,
    Active,
    Inactive,
    ProbeFailed,
}

impl InPrivateVerification {
    pub fn as_status_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Active => "active",
            Self::Inactive => "inactive",
            Self::ProbeFailed => "probe_failed",
        }
    }

    pub fn is_active(self) -> bool {
        matches!(self, Self::Active)
    }

    fn from_code(code: u8) -> Self {
        match code {
            STATE_ACTIVE => Self::Active,
            STATE_INACTIVE => Self::Inactive,
            STATE_PROBE_FAILED => Self::ProbeFailed,
            _ => Self::Pending,
        }
    }

    fn to_code(self) -> u8 {
        match self {
            Self::Pending => STATE_PENDING,
            Self::Active => STATE_ACTIVE,
            Self::Inactive => STATE_INACTIVE,
            Self::ProbeFailed => STATE_PROBE_FAILED,
        }
    }
}

/// Shared runtime verification state owned by [`crate::host::Host`].
#[derive(Debug, Default)]
pub struct WebViewPrivacyTracker {
    state: AtomicU8,
}

impl WebViewPrivacyTracker {
    pub fn get(&self) -> InPrivateVerification {
        InPrivateVerification::from_code(self.state.load(Ordering::SeqCst))
    }

    pub fn record(&self, status: InPrivateVerification) {
        self.state.store(status.to_code(), Ordering::SeqCst);
    }

    /// JSON summary returned to desktop status/about surfaces (no local paths).
    pub fn snapshot(&self) -> serde_json::Value {
        let status = self.get();
        let active = status.is_active();
        let verified_by_probe = (cfg!(windows) || cfg!(target_os = "linux"))
            && matches!(
                status,
                InPrivateVerification::Active | InPrivateVerification::Inactive
            );
        serde_json::json!({
            "configured": WEBVIEW_INPRIVATE_CONFIGURED,
            "active": active,
            "status": status.as_status_str(),
            "backend": if cfg!(windows) {
                "webview2_inprivate"
            } else if cfg!(target_os = "linux") {
                "webkitgtk_ephemeral"
            } else {
                "ephemeral_webview"
            },
            "verified_by_runtime_probe": verified_by_probe,
            "qualified": WEBVIEW_INPRIVATE_CONFIGURED && active && verified_by_probe,
        })
    }
}

#[cfg(windows)]
mod native {
    #![allow(unsafe_code)]

    use tauri::webview::PlatformWebview;
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_13;
    use windows_core::{BOOL, Interface};

    pub(super) fn probe(webview: PlatformWebview) -> Result<bool, &'static str> {
        // SAFETY: Tauri invokes `with_webview` on the owning UI thread with a live
        // `ICoreWebView2Controller` handle. Querying `ICoreWebView2_13::Profile`
        // and reading `IsInPrivateModeEnabled` only reads the profile boolean.
        unsafe {
            let controller = webview.controller();
            let core = controller
                .CoreWebView2()
                .map_err(|_| "core_webview2_unavailable")?;
            let v13: ICoreWebView2_13 = core.cast().map_err(|_| "icorewebview2_13_unavailable")?;
            let profile = v13.Profile().map_err(|_| "profile_unavailable")?;
            let mut in_private = BOOL::default();
            profile
                .IsInPrivateModeEnabled(&mut in_private)
                .map_err(|_| "inprivate_query_failed")?;
            Ok(in_private.as_bool())
        }
    }
}

#[cfg(target_os = "linux")]
mod native {
    use tauri::webview::PlatformWebview;
    use webkit2gtk::WebViewExt;

    pub(super) fn probe(webview: PlatformWebview) -> Result<bool, &'static str> {
        Ok(webview.inner().is_ephemeral())
    }
}

/// Probes the live platform WebView privacy state and records the result on `tracker`,
/// emitting `"medscale://webview-privacy"` so mounted UI updates immediately without
/// stale startup labels.
pub fn verify_window<R: tauri::Runtime>(
    window: &tauri::WebviewWindow<R>,
    tracker: &Arc<WebViewPrivacyTracker>,
) {
    #[cfg(any(windows, target_os = "linux"))]
    {
        let inner = Arc::clone(tracker);
        let app = window.app_handle().clone();
        if window
            .with_webview(move |webview| {
                let outcome = match native::probe(webview) {
                    Ok(true) => InPrivateVerification::Active,
                    Ok(false) => InPrivateVerification::Inactive,
                    Err(_) => InPrivateVerification::ProbeFailed,
                };
                inner.record(outcome);
                let _ = app.emit("medscale://webview-privacy", inner.snapshot());
            })
            .is_err()
        {
            tracker.record(InPrivateVerification::ProbeFailed);
            let _ = window
                .app_handle()
                .emit("medscale://webview-privacy", tracker.snapshot());
        }
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let outcome = if WEBVIEW_INPRIVATE_CONFIGURED {
            InPrivateVerification::Active
        } else {
            InPrivateVerification::Inactive
        };
        tracker.record(outcome);
        let _ = window
            .app_handle()
            .emit("medscale://webview-privacy", tracker.snapshot());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracker_starts_pending_and_transitions_cleanly() {
        let tracker = WebViewPrivacyTracker::default();
        assert_eq!(tracker.get(), InPrivateVerification::Pending);
        assert_eq!(tracker.snapshot()["active"], serde_json::json!(false));
        assert_eq!(tracker.snapshot()["status"], serde_json::json!("pending"));

        tracker.record(InPrivateVerification::Active);
        assert_eq!(tracker.get(), InPrivateVerification::Active);
        assert_eq!(tracker.snapshot()["active"], serde_json::json!(true));
        let probe_supported = cfg!(windows) || cfg!(target_os = "linux");
        assert_eq!(
            tracker.snapshot()["verified_by_runtime_probe"],
            serde_json::json!(probe_supported)
        );
        assert_eq!(
            tracker.snapshot()["qualified"],
            serde_json::json!(WEBVIEW_INPRIVATE_CONFIGURED && probe_supported)
        );

        tracker.record(InPrivateVerification::ProbeFailed);
        assert_eq!(tracker.get(), InPrivateVerification::ProbeFailed);
        assert_eq!(tracker.snapshot()["active"], serde_json::json!(false));
        assert_eq!(tracker.snapshot()["qualified"], serde_json::json!(false));
    }
}
