//! Cross-platform OS host resource queries (RAM, process RSS, free disk) with zero external dependencies.
//!
//! Workspace `unsafe_code` is `deny`; this module confines platform FFI calls
//! to `kernel32` (Windows, explicitly zero `psapi.dll`) and `libc` (Unix).

#![allow(unsafe_code)]

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::ecosystem_v4::{DeviceTier, MIB};

/// Live host memory, current process RSS, and free disk snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostResourceSnapshot {
    pub total_ram_bytes: u64,
    pub available_ram_bytes: u64,
    pub current_rss_bytes: u64,
    pub free_disk_bytes: u64,
}

/// Maps host total physical RAM (MiB) into MedScale [`DeviceTier`].
#[must_use]
pub fn infer_device_tier(total_ram_mb: f64) -> DeviceTier {
    if !total_ram_mb.is_finite() || total_ram_mb <= 0.0 {
        return DeviceTier::Laptop;
    }
    if total_ram_mb <= 6_144.0 {
        DeviceTier::Phone
    } else if total_ram_mb <= 20_480.0 {
        DeviceTier::Laptop
    } else if total_ram_mb <= 65_536.0 {
        DeviceTier::Workstation
    } else {
        DeviceTier::Server
    }
}

/// Resolves the closest existing directory for `probe_path` so disk-space queries
/// work even when a target destination file/directory has not been created yet.
pub(crate) fn resolve_probe_dir(probe_path: &Path) -> Result<PathBuf, String> {
    let candidate = if probe_path.as_os_str().is_empty() {
        std::env::current_dir().map_err(|e| format!("current_dir failed: {e}"))?
    } else if probe_path.is_absolute() {
        probe_path.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| format!("current_dir failed: {e}"))?
            .join(probe_path)
    };
    for ancestor in candidate.ancestors() {
        if ancestor.is_dir() {
            return Ok(ancestor.to_path_buf());
        }
    }
    std::env::current_dir().map_err(|e| format!("fallback current_dir failed: {e}"))
}

/// Queries live OS physical/available RAM, current process RSS, and free disk space
/// at `probe_path`'s filesystem mount.
pub fn detect_host_resources(probe_path: &Path) -> Result<HostResourceSnapshot, String> {
    let dir = resolve_probe_dir(probe_path)?;
    platform::detect(&dir)
}

/// Convenience helper returning `(available_ram_mb, free_disk_mb, inferred_device_tier)`.
pub fn detect_host_preflight_context(probe_path: &Path) -> Result<(f64, f64, DeviceTier), String> {
    let snap = detect_host_resources(probe_path)?;
    let available_ram_mb = (snap.available_ram_bytes as f64) / (MIB as f64);
    let free_disk_mb = (snap.free_disk_bytes as f64) / (MIB as f64);
    let total_ram_mb = (snap.total_ram_bytes as f64) / (MIB as f64);
    Ok((
        available_ram_mb,
        free_disk_mb,
        infer_device_tier(total_ram_mb),
    ))
}

#[cfg(windows)]
mod platform {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    use super::HostResourceSnapshot;

    #[repr(C)]
    #[allow(non_snake_case)]
    struct MemoryStatusEx {
        dwLength: u32,
        dwMemoryLoad: u32,
        ullTotalPhys: u64,
        ullAvailPhys: u64,
        ullTotalPageFile: u64,
        ullAvailPageFile: u64,
        ullTotalVirtual: u64,
        ullAvailVirtual: u64,
        ullAvailExtendedVirtual: u64,
    }

    #[repr(C)]
    #[allow(non_snake_case)]
    struct ProcessMemoryCounters {
        cb: u32,
        PageFaultCount: u32,
        PeakWorkingSetSize: usize,
        WorkingSetSize: usize,
        QuotaPeakPagedPoolUsage: usize,
        QuotaPagedPoolUsage: usize,
        QuotaPeakNonPagedPoolUsage: usize,
        QuotaNonPagedPoolUsage: usize,
        PagefileUsage: usize,
        PeakPagefileUsage: usize,
    }

    // Explicitly link ONLY kernel32 (never psapi.dll, matching MedScale Tauri policy).
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalMemoryStatusEx(lp_buffer: *mut MemoryStatusEx) -> i32;
        fn GetCurrentProcess() -> *mut c_void;
        fn K32GetProcessMemoryInfo(
            process: *mut c_void,
            ppsmem_counters: *mut ProcessMemoryCounters,
            cb: u32,
        ) -> i32;
        fn GetDiskFreeSpaceExW(
            lp_directory_name: *const u16,
            lp_free_bytes_available_to_caller: *mut u64,
            lp_total_number_of_bytes: *mut u64,
            lp_total_number_of_free_bytes: *mut u64,
        ) -> i32;
    }

    pub(super) fn detect(dir: &Path) -> Result<HostResourceSnapshot, String> {
        let mut mem = MemoryStatusEx {
            dwLength: std::mem::size_of::<MemoryStatusEx>() as u32,
            dwMemoryLoad: 0,
            ullTotalPhys: 0,
            ullAvailPhys: 0,
            ullTotalPageFile: 0,
            ullAvailPageFile: 0,
            ullTotalVirtual: 0,
            ullAvailVirtual: 0,
            ullAvailExtendedVirtual: 0,
        };
        // SAFETY: `mem` is properly initialized with `dwLength == size_of::<MemoryStatusEx>()`.
        let ok_mem = unsafe { GlobalMemoryStatusEx(&raw mut mem) };
        if ok_mem == 0 {
            return Err(format!(
                "GlobalMemoryStatusEx failed: {}",
                std::io::Error::last_os_error()
            ));
        }

        let mut counters = ProcessMemoryCounters {
            cb: std::mem::size_of::<ProcessMemoryCounters>() as u32,
            PageFaultCount: 0,
            PeakWorkingSetSize: 0,
            WorkingSetSize: 0,
            QuotaPeakPagedPoolUsage: 0,
            QuotaPagedPoolUsage: 0,
            QuotaPeakNonPagedPoolUsage: 0,
            QuotaNonPagedPoolUsage: 0,
            PagefileUsage: 0,
            PeakPagefileUsage: 0,
        };
        // SAFETY: `GetCurrentProcess` returns a pseudo-handle valid for the current process,
        // and `counters.cb` matches `size_of::<ProcessMemoryCounters>()`.
        let ok_rss = unsafe {
            let proc_handle = GetCurrentProcess();
            K32GetProcessMemoryInfo(proc_handle, &raw mut counters, counters.cb)
        };
        if ok_rss == 0 {
            return Err(format!(
                "K32GetProcessMemoryInfo failed: {}",
                std::io::Error::last_os_error()
            ));
        }

        let wide: Vec<u16> = dir.as_os_str().encode_wide().chain(Some(0)).collect();
        let mut free_avail: u64 = 0;
        let mut total_bytes: u64 = 0;
        let mut total_free: u64 = 0;
        // SAFETY: `wide` is NUL-terminated UTF-16 pointing to an existing directory and
        // the output pointers reference initialized stack `u64`s.
        let ok_disk = unsafe {
            GetDiskFreeSpaceExW(
                wide.as_ptr(),
                &raw mut free_avail,
                &raw mut total_bytes,
                &raw mut total_free,
            )
        };
        if ok_disk == 0 {
            return Err(format!(
                "GetDiskFreeSpaceExW failed for `{}`: {}",
                dir.display(),
                std::io::Error::last_os_error()
            ));
        }

        Ok(HostResourceSnapshot {
            total_ram_bytes: mem.ullTotalPhys,
            available_ram_bytes: mem.ullAvailPhys,
            current_rss_bytes: counters.WorkingSetSize as u64,
            free_disk_bytes: free_avail,
        })
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    use super::HostResourceSnapshot;

    fn parse_meminfo_kb(meminfo: &str, key: &str) -> Option<u64> {
        for line in meminfo.lines() {
            if let Some(rest) = line.strip_prefix(key) {
                let val_str = rest.split_whitespace().next()?;
                if let Ok(kb) = val_str.parse::<u64>() {
                    return Some(kb.saturating_mul(1024));
                }
            }
        }
        None
    }

    pub(super) fn detect(dir: &Path) -> Result<HostResourceSnapshot, String> {
        let meminfo =
            std::fs::read_to_string("/proc/meminfo").map_err(|e| format!("/proc/meminfo: {e}"))?;
        let total_ram_bytes = parse_meminfo_kb(&meminfo, "MemTotal:")
            .ok_or_else(|| "MemTotal missing in /proc/meminfo".to_owned())?;
        let available_ram_bytes =
            parse_meminfo_kb(&meminfo, "MemAvailable:").unwrap_or_else(|| {
                let free = parse_meminfo_kb(&meminfo, "MemFree:").unwrap_or(0);
                let buffers = parse_meminfo_kb(&meminfo, "Buffers:").unwrap_or(0);
                let cached = parse_meminfo_kb(&meminfo, "Cached:").unwrap_or(0);
                free.saturating_add(buffers).saturating_add(cached)
            });

        let statm = std::fs::read_to_string("/proc/self/statm")
            .map_err(|e| format!("/proc/self/statm: {e}"))?;
        let rss_pages = statm
            .split_whitespace()
            .nth(1)
            .and_then(|v| v.parse::<u64>().ok())
            .ok_or_else(|| "resident field missing in /proc/self/statm".to_owned())?;
        // SAFETY: `sysconf(_SC_PAGESIZE)` is async-signal-safe and requires no pointers.
        let page_size_raw = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
        let page_size = u64::try_from(page_size_raw.max(1)).unwrap_or(4096);
        let current_rss_bytes = rss_pages.saturating_mul(page_size);

        let c_dir = CString::new(dir.as_os_str().as_bytes())
            .map_err(|_| "directory path contains interior NUL".to_owned())?;
        // SAFETY: `libc::statvfs` is zero-initialized on the stack and passed a valid NUL-terminated path.
        let free_disk_bytes = unsafe {
            let mut vfs: libc::statvfs = std::mem::zeroed();
            if libc::statvfs(c_dir.as_ptr(), &raw mut vfs) != 0 {
                return Err(format!(
                    "statvfs failed for `{}`: {}",
                    dir.display(),
                    std::io::Error::last_os_error()
                ));
            }
            let block_size = if vfs.f_frsize > 0 {
                vfs.f_frsize as u64
            } else {
                vfs.f_bsize as u64
            };
            (vfs.f_bavail as u64).saturating_mul(block_size)
        };

        Ok(HostResourceSnapshot {
            total_ram_bytes,
            available_ram_bytes,
            current_rss_bytes,
            free_disk_bytes,
        })
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use std::ffi::{CString, c_char, c_void};
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    use super::HostResourceSnapshot;

    fn sysctl_u64(name: &str) -> Result<u64, String> {
        let c_name = CString::new(name).map_err(|_| format!("invalid sysctl {name}"))?;
        let mut val: u64 = 0;
        let mut size = std::mem::size_of::<u64>();
        // SAFETY: `sysctlbyname` writes at most `size` bytes into `val`.
        let rc = unsafe {
            libc::sysctlbyname(
                c_name.as_ptr().cast::<c_char>(),
                (&raw mut val).cast::<c_void>(),
                &raw mut size,
                std::ptr::null_mut(),
                0,
            )
        };
        if rc != 0 {
            return Err(format!(
                "sysctlbyname({name}) failed: {}",
                std::io::Error::last_os_error()
            ));
        }
        Ok(val)
    }

    pub(super) fn detect(dir: &Path) -> Result<HostResourceSnapshot, String> {
        let total_ram_bytes = sysctl_u64("hw.memsize")?;
        let page_size = sysctl_u64("hw.pagesize").unwrap_or(4096);
        let free_pages = sysctl_u64("vm.page_free_count").unwrap_or(0);

        // SAFETY: `getrusage(RUSAGE_SELF, ...)` initializes `usage` on success; on macOS `ru_maxrss` is bytes.
        let current_rss_bytes = unsafe {
            let mut usage: libc::rusage = std::mem::zeroed();
            if libc::getrusage(libc::RUSAGE_SELF, &raw mut usage) == 0 && usage.ru_maxrss > 0 {
                usage.ru_maxrss as u64
            } else {
                0
            }
        };
        let available_ram_bytes = if free_pages > 0 {
            free_pages.saturating_mul(page_size).min(total_ram_bytes)
        } else {
            total_ram_bytes.saturating_sub(current_rss_bytes)
        };

        let c_dir = CString::new(dir.as_os_str().as_bytes())
            .map_err(|_| "directory path contains interior NUL".to_owned())?;
        // SAFETY: `statvfs` is zero-initialized on the stack and passed a valid NUL-terminated path.
        let free_disk_bytes = unsafe {
            let mut vfs: libc::statvfs = std::mem::zeroed();
            if libc::statvfs(c_dir.as_ptr(), &raw mut vfs) != 0 {
                return Err(format!(
                    "statvfs failed for `{}`: {}",
                    dir.display(),
                    std::io::Error::last_os_error()
                ));
            }
            let block_size = if vfs.f_frsize > 0 {
                vfs.f_frsize as u64
            } else {
                vfs.f_bsize as u64
            };
            u64::from(vfs.f_bavail).saturating_mul(block_size)
        };

        Ok(HostResourceSnapshot {
            total_ram_bytes,
            available_ram_bytes,
            current_rss_bytes,
            free_disk_bytes,
        })
    }
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
mod platform {
    use std::path::Path;

    use super::HostResourceSnapshot;

    pub(super) fn detect(_dir: &Path) -> Result<HostResourceSnapshot, String> {
        Err("host resource detection is unsupported on this OS".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_resources_report_nonzero_ram_rss_and_disk() {
        let probe = std::env::temp_dir().join("nonexistent-subdir-for-probe");
        let snap = detect_host_resources(&probe).expect("host resource detection succeeds");
        assert!(snap.total_ram_bytes > 0, "total RAM must be non-zero");
        assert!(
            snap.available_ram_bytes > 0 && snap.available_ram_bytes <= snap.total_ram_bytes,
            "available RAM ({}) must be in (0, {}]",
            snap.available_ram_bytes,
            snap.total_ram_bytes
        );
        assert!(snap.current_rss_bytes > 0, "process RSS must be non-zero");
        assert!(snap.free_disk_bytes > 0, "free disk must be non-zero");

        let (avail_mb, disk_mb, tier) =
            detect_host_preflight_context(&probe).expect("preflight context");
        assert!(avail_mb > 0.0 && avail_mb.is_finite());
        assert!(disk_mb > 0.0 && disk_mb.is_finite());
        assert!(tier.ram_budget_mb() > 0.0);
    }

    #[test]
    fn tier_inference_maps_ram_boundaries_cleanly() {
        assert_eq!(infer_device_tier(4_096.0), DeviceTier::Phone);
        assert_eq!(infer_device_tier(16_384.0), DeviceTier::Laptop);
        assert_eq!(infer_device_tier(32_768.0), DeviceTier::Workstation);
        assert_eq!(infer_device_tier(131_072.0), DeviceTier::Server);
    }
}
