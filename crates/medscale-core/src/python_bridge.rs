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

pub const DEFAULT_PYTHON_WORKER_TIMEOUT_MS: u64 = 30_000;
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
    UcumNormalize {
        value: Value,
        from_unit: String,
        to_unit: String,
    },
    MedReconcile {
        mentions: Value,
    },
    SpecialtyExtract {
        specialty: String,
        text: String,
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
        if std::fs::symlink_metadata(exe).is_err() {
            return Err(PythonBridgeError::InvalidPythonExe(exe.clone()));
        }
        let canon_exe = std::fs::canonicalize(exe)
            .map_err(|_| PythonBridgeError::InvalidPythonExe(exe.clone()))?;
        let canon_exe_meta = std::fs::metadata(&canon_exe)
            .map_err(|_| PythonBridgeError::InvalidPythonExe(exe.clone()))?;
        let exe_lc = exe.to_string_lossy().to_ascii_lowercase();
        let canon_exe_lc = canon_exe.to_string_lossy().to_ascii_lowercase();
        let forbidden_stub = |s: &str| s.contains("windowsapps") || s.contains("window~1");
        if !canon_exe_meta.is_file()
            || canon_exe_meta.len() == 0
            || forbidden_stub(&exe_lc)
            || forbidden_stub(&canon_exe_lc)
        {
            return Err(PythonBridgeError::InvalidPythonExe(exe.clone()));
        }
        // Preserve symlinked venv interpreter path (`argv[0]`) when `exe` lives inside an
        // env bin/Scripts directory (`pyvenv.cfg` detection), otherwise use canonical path.
        let run_exe = if exe
            .parent()
            .and_then(|p| p.parent())
            .is_some_and(|root| root.join("pyvenv.cfg").is_file())
        {
            exe.clone()
        } else {
            canon_exe
        };

        let src_root =
            self.config
                .package_src_root
                .as_ref()
                .ok_or(PythonBridgeError::NotConfigured(
                    "package_src_root missing (opt-in required)",
                ))?;
        let reject_pkg_symlink = |p: &std::path::Path| -> Result<(), PythonBridgeError> {
            let meta = std::fs::symlink_metadata(p)
                .map_err(|_| PythonBridgeError::InvalidPackageRoot(src_root.clone()))?;
            if meta.file_type().is_symlink() {
                return Err(PythonBridgeError::InvalidPackageRoot(src_root.clone()));
            }
            Ok(())
        };
        let pkg_dir = src_root.join("medscale_clinical");
        let init_py = pkg_dir.join("__init__.py");
        let worker_entry = pkg_dir.join("worker_stdio.py");
        reject_pkg_symlink(src_root)?;
        reject_pkg_symlink(&pkg_dir)?;
        reject_pkg_symlink(&init_py)?;
        reject_pkg_symlink(&worker_entry)?;
        reject_symlinks_recursive(src_root, src_root)?;
        let canon_src_root = std::fs::canonicalize(src_root)
            .map_err(|_| PythonBridgeError::InvalidPackageRoot(src_root.clone()))?;
        let canon_worker_entry = std::fs::canonicalize(&worker_entry)
            .map_err(|_| PythonBridgeError::InvalidPackageRoot(src_root.clone()))?;
        if !canon_worker_entry.starts_with(&canon_src_root) || !canon_worker_entry.is_file() {
            return Err(PythonBridgeError::InvalidPackageRoot(src_root.clone()));
        }
        let clean_src_root = {
            let s = canon_src_root.to_string_lossy();
            s.strip_prefix(r"\\?\").unwrap_or(&s).to_owned()
        };

        let payload =
            serde_json::to_vec(op).map_err(|e| PythonBridgeError::Serialization(e.to_string()))?;
        if payload.len() > MAX_PYTHON_REQUEST_BYTES {
            return Err(PythonBridgeError::RequestTooLarge(payload.len()));
        }

        let runtime = ComputeRuntime::with_worker(
            run_exe,
            vec![
                "-I".to_owned(),
                "-B".to_owned(),
                "-c".to_owned(),
                BOOTSTRAP_SCRIPT.to_owned(),
                clean_src_root,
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
            ProcessEnd::Exited { success: false } => {
                if let Ok(parsed) = serde_json::from_slice::<Value>(&supervised.stdout)
                    && let Some(msg) = parsed.get("error").and_then(Value::as_str)
                {
                    return Err(PythonBridgeError::InvalidResponse(msg.to_owned()));
                }
                Err(PythonBridgeError::WorkerExitedNonZero {
                    stdout_bytes: supervised.stdout_bytes,
                    stderr_bytes: supervised.stderr_bytes,
                })
            }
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

/// Discovers a non-WindowsApps Python interpreter and local `integrations/clinical-evidence-python/src`
/// root when callers omit explicit paths.
#[must_use]
pub fn discover_python_worker_config(
    explicit_python: Option<PathBuf>,
    explicit_src_root: Option<PathBuf>,
) -> PythonWorkerConfig {
    let python_exe = explicit_python
        .or_else(|| {
            std::env::var_os("MEDSCALE_PYTHON_EXE")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        })
        .or_else(find_default_python_exe);

    let package_src_root = explicit_src_root
        .or_else(|| {
            std::env::var_os("MEDSCALE_PYTHON_SRC_ROOT")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        })
        .or_else(find_default_package_src_root);

    PythonWorkerConfig {
        python_exe,
        package_src_root,
        ..PythonWorkerConfig::default()
    }
}

fn is_usable_python_exe(p: &std::path::Path) -> bool {
    let lc = p.to_string_lossy().to_ascii_lowercase();
    !lc.contains("windowsapps") && p.is_file() && std::fs::metadata(p).is_ok_and(|m| m.len() > 0)
}

fn find_default_python_exe() -> Option<PathBuf> {
    let candidates = if cfg!(windows) {
        &["python.exe", "python3.exe"][..]
    } else {
        &["python3", "python"][..]
    };
    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            for bin in candidates {
                let p = dir.join(bin);
                if is_usable_python_exe(&p) {
                    return Some(p);
                }
            }
        }
    }
    if cfg!(windows)
        && let Some(local) = std::env::var_os("LOCALAPPDATA")
    {
        let py_base = PathBuf::from(local).join("Python");
        if let Ok(entries) = std::fs::read_dir(py_base) {
            for entry in entries.flatten() {
                let p = entry.path().join("python.exe");
                if is_usable_python_exe(&p) {
                    return Some(p);
                }
            }
        }
    }
    None
}

fn find_default_package_src_root() -> Option<PathBuf> {
    let exe_parent = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))?;
    for ancestor in exe_parent.ancestors() {
        let cand = ancestor
            .join("integrations")
            .join("clinical-evidence-python")
            .join("src");
        if cand
            .join("medscale_clinical")
            .join("worker_stdio.py")
            .is_file()
        {
            return Some(cand);
        }
    }
    None
}

fn reject_symlinks_recursive(
    root: &std::path::Path,
    src_root: &std::path::Path,
) -> Result<(), PythonBridgeError> {
    const MAX_WALK_DEPTH: usize = 16;
    const MAX_WALK_ENTRIES: usize = 4_096;
    let mut stack = vec![(root.to_path_buf(), 0usize)];
    let mut seen = 0usize;
    while let Some((dir, depth)) = stack.pop() {
        if depth > MAX_WALK_DEPTH {
            return Err(PythonBridgeError::InvalidPackageRoot(
                src_root.to_path_buf(),
            ));
        }
        let entries = std::fs::read_dir(&dir)
            .map_err(|_| PythonBridgeError::InvalidPackageRoot(src_root.to_path_buf()))?;
        for entry in entries {
            seen += 1;
            if seen > MAX_WALK_ENTRIES {
                return Err(PythonBridgeError::InvalidPackageRoot(
                    src_root.to_path_buf(),
                ));
            }
            let entry =
                entry.map_err(|_| PythonBridgeError::InvalidPackageRoot(src_root.to_path_buf()))?;
            let path = entry.path();
            let meta = std::fs::symlink_metadata(&path)
                .map_err(|_| PythonBridgeError::InvalidPackageRoot(src_root.to_path_buf()))?;
            if meta.file_type().is_symlink() {
                return Err(PythonBridgeError::InvalidPackageRoot(
                    src_root.to_path_buf(),
                ));
            }
            if meta.is_dir() {
                stack.push((path, depth + 1));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find_python3_for_test() -> Option<PathBuf> {
        find_default_python_exe()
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

        let ucum = client
            .execute(
                &PythonWorkerOp::UcumNormalize {
                    value: serde_json::json!(120),
                    from_unit: "mg/dL".to_owned(),
                    to_unit: "g/L".to_owned(),
                },
                &cancel,
            )
            .expect("ucum_normalize");
        assert_eq!(ucum["proposal_only"], Value::Bool(true));
        assert_eq!(ucum["result"]["status"], "ok");

        let rec = client
            .execute(
                &PythonWorkerOp::MedReconcile {
                    mentions: serde_json::json!([
                        {"text": "metformin 500 mg", "ingredient": "metformin", "status": "continued", "offset": [0, 16]},
                        {"text": "metformin 1000 mg", "ingredient": "metformin", "status": "changed", "offset": [20, 37]}
                    ]),
                },
                &cancel,
            )
            .expect("med_reconcile");
        assert_eq!(rec["reconciled_count"], 1);

        let spec = client
            .execute(
                &PythonWorkerOp::SpecialtyExtract {
                    specialty: "pathology".to_owned(),
                    text: "SPECIMEN: Core biopsy\nDIAGNOSIS: Adenocarcinoma".to_owned(),
                },
                &cancel,
            )
            .expect("specialty_extract");
        assert_eq!(spec["specialty"], "pathology");
        assert!(
            spec["profile"]["diagnosis"]
                .as_array()
                .is_some_and(|a| a.len() == 1)
        );

        let pre_cancelled = CancelHandle::new();
        pre_cancelled.cancel();
        assert!(matches!(
            client.execute(&PythonWorkerOp::Ping, &pre_cancelled),
            Err(PythonBridgeError::Cancelled)
        ));
    }

    #[test]
    fn recursive_symlink_walk_rejects_nested_symlinks_and_allows_plain_subdirs() {
        let dir =
            std::env::temp_dir().join(format!("medscale-pybridge-walk-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let nested = dir.join("medscale_clinical").join("nested");
        std::fs::create_dir_all(&nested).unwrap();
        let target = dir.join("outside.py");
        std::fs::write(&target, b"# target\n").unwrap();
        std::fs::write(nested.join("plain.py"), b"# ok\n").unwrap();
        assert!(reject_symlinks_recursive(&dir.join("medscale_clinical"), &dir).is_ok());

        let link = nested.join("evil_link.py");
        #[cfg(unix)]
        let link_res = std::os::unix::fs::symlink(&target, &link);
        #[cfg(windows)]
        let link_res = std::os::windows::fs::symlink_file(&target, &link);
        if link_res.is_ok() {
            assert!(matches!(
                reject_symlinks_recursive(&dir.join("medscale_clinical"), &dir),
                Err(PythonBridgeError::InvalidPackageRoot(_))
            ));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
