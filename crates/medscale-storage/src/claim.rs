//! Claim-scoped path validation.

use std::path::{Component, Path, PathBuf};

use thiserror::Error;

/// Path claim errors.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ClaimError {
    #[error("path escapes claim root")]
    Escape,
    #[error("sync/remote root refused for durability claim: {0}")]
    SyncRootRefused(String),
    #[error("invalid path: {0}")]
    Invalid(String),
}

/// Refuse known sync-root path markers for claim scope.
pub fn assert_claim_path(path: &Path) -> Result<PathBuf, ClaimError> {
    let anchored = if path.is_relative() {
        std::env::current_dir()
            .map_err(|e| ClaimError::Invalid(format!("unresolvable working directory: {e}")))?
            .join(path)
    } else {
        path.to_path_buf()
    };
    let raw = anchored
        .to_str()
        .ok_or_else(|| ClaimError::Invalid("non-utf8 path".to_owned()))?;
    let lower = raw.to_ascii_lowercase();
    for marker in [
        "onedrive",
        "dropbox",
        "google drive",
        "googledrive",
        "icloud",
        "box sync",
        "boxsync",
        "\\mega\\",
        "/mega/",
        "\\remote\\",
        "/mnt/sync",
        "\\\\remote",
    ] {
        if lower.contains(marker) {
            return Err(ClaimError::SyncRootRefused(marker.to_owned()));
        }
    }
    let mut cur = PathBuf::new();
    for component in anchored.components() {
        if matches!(component, Component::ParentDir) {
            return Err(ClaimError::Escape);
        }
        cur.push(component.as_os_str());
        if let Ok(meta) = std::fs::symlink_metadata(&cur)
            && meta.file_type().is_symlink()
        {
            return Err(ClaimError::Escape);
        }
    }
    Ok(path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claim_path_rejects_parent_dir_sync_markers_and_symlinks() {
        assert!(matches!(
            assert_claim_path(Path::new("/tmp/OneDrive/vault")),
            Err(ClaimError::SyncRootRefused(_))
        ));
        assert!(matches!(
            assert_claim_path(Path::new("/tmp/../escape")),
            Err(ClaimError::Escape)
        ));
        let root = std::env::temp_dir().join(format!("ms-claim-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("real")).unwrap();
        #[cfg(windows)]
        let sym_res = std::os::windows::fs::symlink_dir(root.join("real"), root.join("link"));
        #[cfg(unix)]
        let sym_res = std::os::unix::fs::symlink(root.join("real"), root.join("link"));
        if sym_res.is_ok() {
            assert!(matches!(
                assert_claim_path(&root.join("link").join("db.sqlite3")),
                Err(ClaimError::Escape)
            ));
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}
