//! Governed, opt-in bounded stdio bridge to the Apache-2.0 Python package
//! (`medscale_clinical.worker_stdio`).
//!
//! Zero in-process FFI (`pyo3` is forbidden): invocation is opt-in, requires explicit
//! interpreter and validated package source paths, runs inside [`crate::compute_supervisor`]
//! with a cleared environment (`env_clear()`), `-I -B` Python isolation flags, an empty
//! temporary working directory, bounded stdout/stderr caps, and cancellation support.

use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::compute_supervisor::{
    CancelHandle, ComputeRuntime, LaunchError, ProcessEnd, SupervisionLimits, supervise,
};

pub const DEFAULT_PYTHON_WORKER_TIMEOUT_MS: u64 = 10_000;
pub const DEFAULT_PYTHON_STDOUT_CAP_BYTES: u64 = 1_048_576;
pub const DEFAULT_PYTHON_STDERR_CAP_BYTES: u64 = 65_536;
pub const MAX_PYTHON_REQUEST_BYTES: usize = 1_048_576;

const BOOTSTRAP_SCRIPT: &str = "import sys; sys.path.insert(0, sys.argv[1]); from medscale_clinical.worker_stdio import main; raise SystemExit(main())";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PythonBridgeError {
    NotConfigured(&'static str),
    InvalidPythonExe(PathBuf),
    InvalidPackageRoot(PathBuf),
    RequestTooLarge(usize),
    Serialization(String),
    Launch(LaunchError),
    TimedOut,
    Cancelled,
    StdoutOverflow,
    WorkerExitedNonZero {
        stdout_bytes: u64,
        stderr_bytes: u64,
    },
    InvalidResponse(String),
}

impl fmt::Display for PythonBridgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotConfigured(why) => write!(f, "python bridge is not configured: {why}"),
            Self::InvalidPythonExe(p) => {
                write!(f, "invalid python interpreter path: {}", p.display())
            }
            Self::InvalidPackageRoot(p) => write!(
                f,
                "package root `{}` missing medscale_clinical/worker_stdio.py",
                p.display()
            ),
            Self::RequestTooLarge(sz) => {
                write!(
                    f,
                    "python worker request ({sz} B) exceeds limit ({MAX_PYTHON_REQUEST_BYTES} B)"
                )
            }
            Self::Serialization(e) => write!(f, "python worker request encoding failed: {e}"),
            Self::Launch(e) => write!(f, "python worker launch failed: {e:?}"),
            Self::TimedOut => write!(f, "python worker timed out"),
            Self::Cancelled => write!(f, "python worker execution cancelled"),
            Self::StdoutOverflow => write!(f, "python worker stdout exceeded cap"),
            Self::WorkerExitedNonZero {
                stdout_bytes,
                stderr_bytes,
            } => write!(
                f,
                "python worker exited non-zero (stdout={stdout_bytes}B, stderr={stderr_bytes}B)"
            ),
            Self::InvalidResponse(e) => {
                write!(f, "python worker returned invalid JSON response: {e}")
            }
        }
    }
}

impl std::error::Error for PythonBridgeError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PythonWorkerConfig {
    pub python_exe: Option<PathBuf>,
    pub package_src_root: Option<PathBuf>,
    pub timeout_ms: u64,
    pub max_stdout_bytes: u64,
    pub max_stderr_bytes: u64,
}

impl Default for PythonWorkerConfig {
    fn default() -> Self {
        Self {
            python_exe: None,
            package_src_root: None,
            timeout_ms: DEFAULT_PYTHON_WORKER_TIMEOUT_MS,
            max_stdout_bytes: DEFAULT_PYTHON_STDOUT_CAP_BYTES,
            max_stderr_bytes: DEFAULT_PYTHON_STDERR_CAP_BYTES,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum PythonWorkerOp {
    Ping,
    Capabilities,
    ModuleInventory,
    Deidentify {
        text: String,
    },
    ClinicalAnalyze {
        text: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        sig: Option<String>,
    },
}

#[derive(Debug, Clone)]
pub struct PythonWorkerClient {
    config: PythonWorkerConfig,
}

impl PythonWorkerClient {
    #[must_use]
    pub fn new(config: PythonWorkerConfig) -> Self {
        Self { config }
    }

    #[must_use]
    pub fn with_explicit(python_exe: PathBuf, package_src_root: PathBuf) -> Self {
        Self {
            config: PythonWorkerConfig {
                python_exe: Some(python_exe),
                package_src_root: Some(package_src_root),
                ..PythonWorkerConfig::default()
            },
        }
    }

    pub fn execute(
        &self,
        op: &PythonWorkerOp,
        cancel: &CancelHandle,
    ) -> Result<Value, PythonBridgeError> {
        let exe = self
            .config
            .python_exe
            .as_ref()
            .ok_or(PythonBridgeError::NotConfigured(
                "python_exe missing (opt-in required)",
            ))?;
        let exe_lc = exe.to_string_lossy().to_ascii_lowercase();
        let non_empty = std::fs::metadata(exe).is_ok_and(|m| m.len() > 0);
        if !exe.is_file() || exe_lc.contains("windowsapps") || !non_empty {
            return Err(PythonBridgeError::InvalidPythonExe(exe.clone()));
        }
        let src_root =
            self.config
                .package_src_root
                .as_ref()
                .ok_or(PythonBridgeError::NotConfigured(
                    "package_src_root missing (opt-in required)",
                ))?;
        let worker_entry = src_root.join("medscale_clinical").join("worker_stdio.py");
        if !worker_entry.is_file() {
            return Err(PythonBridgeError::InvalidPackageRoot(src_root.clone()));
        }

        let payload =
            serde_json::to_vec(op).map_err(|e| PythonBridgeError::Serialization(e.to_string()))?;
        if payload.len() > MAX_PYTHON_REQUEST_BYTES {
            return Err(PythonBridgeError::RequestTooLarge(payload.len()));
        }

        let runtime = ComputeRuntime::with_worker(
            exe.clone(),
            vec![
                "-I".to_owned(),
                "-B".to_owned(),
                "-c".to_owned(),
                BOOTSTRAP_SCRIPT.to_owned(),
                src_root.to_string_lossy().into_owned(),
            ],
        );
        let limits = SupervisionLimits {
            stdout_bytes: self.config.max_stdout_bytes,
            stderr_bytes: self.config.max_stderr_bytes,
            timeout: Duration::from_millis(self.config.timeout_ms.max(100)),
        };

        let supervised =
            supervise(&runtime, payload, limits, cancel).map_err(PythonBridgeError::Launch)?;
        match supervised.end {
            ProcessEnd::TimedOut => Err(PythonBridgeError::TimedOut),
            ProcessEnd::Cancelled => Err(PythonBridgeError::Cancelled),
            ProcessEnd::StdoutOverflow => Err(PythonBridgeError::StdoutOverflow),
            ProcessEnd::Exited { success: false } => Err(PythonBridgeError::WorkerExitedNonZero {
                stdout_bytes: supervised.stdout_bytes,
                stderr_bytes: supervised.stderr_bytes,
            }),
            ProcessEnd::Exited { success: true } => {
                let parsed: Value = serde_json::from_slice(&supervised.stdout)
                    .map_err(|e| PythonBridgeError::InvalidResponse(e.to_string()))?;
                if parsed.get("ok").and_then(Value::as_bool) != Some(true) {
                    let msg = parsed
                        .get("error")
                        .and_then(Value::as_str)
                        .unwrap_or("worker reported ok=false");
                    return Err(PythonBridgeError::InvalidResponse(msg.to_owned()));
                }
                Ok(parsed)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find_python3_for_test() -> Option<PathBuf> {
        let candidates = if cfg!(windows) {
            &["python.exe", "python3.exe"][..]
        } else {
            &["python3", "python"][..]
        };
        if let Some(path_var) = std::env::var_os("PATH") {
            for dir in std::env::split_paths(&path_var) {
                for bin in candidates {
                    let p = dir.join(bin);
                    let lc = p.to_string_lossy().to_ascii_lowercase();
                    if p.is_file()
                        && !lc.contains("windowsapps")
                        && std::fs::metadata(&p).is_ok_and(|m| m.len() > 0)
                    {
                        return Some(p);
                    }
                }
            }
        }
        None
    }

    #[test]
    fn unconfigured_or_invalid_paths_fail_closed() {
        let client = PythonWorkerClient::new(PythonWorkerConfig::default());
        let cancel = CancelHandle::new();
        assert!(matches!(
            client.execute(&PythonWorkerOp::Ping, &cancel),
            Err(PythonBridgeError::NotConfigured(_))
        ));

        let bad_exe = PythonWorkerClient::with_explicit(
            PathBuf::from("nonexistent_python_binary_xyz"),
            PathBuf::from("."),
        );
        assert!(matches!(
            bad_exe.execute(&PythonWorkerOp::Ping, &cancel),
            Err(PythonBridgeError::InvalidPythonExe(_))
        ));
    }

    #[test]
    fn live_supervised_python_worker_round_trip() {
        let Some(python_exe) = find_python3_for_test() else {
            return;
        };
        let src_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join("integrations/clinical-evidence-python/src");
        assert!(
            src_root.join("medscale_clinical/worker_stdio.py").is_file(),
            "missing worker_stdio.py"
        );
        let client = PythonWorkerClient::with_explicit(python_exe, src_root);
        let cancel = CancelHandle::new();

        let ping = client
            .execute(&PythonWorkerOp::Ping, &cancel)
            .expect("ping");
        assert_eq!(ping["ok"], Value::Bool(true));
        assert_eq!(ping["offline"], Value::Bool(true));

        let caps = client
            .execute(&PythonWorkerOp::Capabilities, &cancel)
            .expect("capabilities");
        let py_mods = caps["inventory"]["python_modules"].as_u64().unwrap_or(0);
        assert!(py_mods >= 1500, "expected >= 1500 modules, got {py_mods}");

        let deid = client
            .execute(
                &PythonWorkerOp::Deidentify {
                    text: "MRN: 987654".to_owned(),
                },
                &cancel,
            )
            .expect("deidentify");
        assert!(deid["span_count"].as_u64().unwrap_or(0) >= 1);

        let clin = client
            .execute(
                &PythonWorkerOp::ClinicalAnalyze {
                    text: "No fever or chest pain today.".to_owned(),
                    sig: Some("Take 1 tablet by mouth twice daily".to_owned()),
                },
                &cancel,
            )
            .expect("clinical_analyze");
        assert!(clin["negation_scope_count"].as_u64().unwrap_or(0) >= 1);
        assert!(clin["sig"].is_object());

        let pre_cancelled = CancelHandle::new();
        pre_cancelled.cancel();
        assert!(matches!(
            client.execute(&PythonWorkerOp::Ping, &pre_cancelled),
            Err(PythonBridgeError::Cancelled)
        ));
    }
}
