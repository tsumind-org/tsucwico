//! The deep-clean pass: removing what the vendor's uninstaller left behind.
//!
//! This is the most dangerous code in the project, so it is also the most
//! constrained. Every path and every key goes through
//! [`cwico_core::guard`] first, without exception and without an override.
//! The guard rejects drive roots, Windows and Program Files, user profile
//! roots, the user's own document folders and every registry hive root - see
//! that module for the full rule set and its tests.
//!
//! A path that fails the guard is reported to the user as skipped, with the
//! reason. It is never deleted "because the rule said so": rules are data,
//! and data can be wrong.

use crate::env;
use crate::registry::{self, RegView};
use cwico_core::backend::CleanSummary;
use cwico_core::guard;
use cwico_core::Result;
use std::path::Path;

/// Sum the size of a directory tree, following no symlinks.
fn directory_size(path: &Path) -> u64 {
    walkdir::WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        .filter_map(std::result::Result::ok)
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum()
}

/// Delete one directory tree, retrying briefly.
///
/// A folder that is still locked immediately after the uninstaller exited is
/// common - antivirus scanners and the shell hold handles for a moment - so
/// a short retry turns a spurious failure into a success.
fn remove_tree(path: &Path) -> std::io::Result<()> {
    const ATTEMPTS: usize = 3;
    let mut last = Ok(());
    for attempt in 0..ATTEMPTS {
        match std::fs::remove_dir_all(path) {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => {
                last = Err(e);
                if attempt + 1 < ATTEMPTS {
                    std::thread::sleep(std::time::Duration::from_millis(250));
                }
            }
        }
    }
    last
}

/// The path as Windows resolves it, without the verbatim prefix. For a link
/// itself, only its parent is resolved.
fn real_path(path: &Path, is_link: bool) -> std::io::Result<String> {
    let resolved = match (is_link, path.parent(), path.file_name()) {
        (true, Some(parent), Some(name)) => parent.canonicalize()?.join(name),
        _ => path.canonicalize()?,
    };
    let text = resolved.to_string_lossy().into_owned();
    Ok(match text.strip_prefix(r"\\?\") {
        // Network and volume paths keep the prefix: the guard refuses them.
        Some(rest) if rest.as_bytes().get(1) == Some(&b':') => rest.to_string(),
        _ => text,
    })
}

/// Delete residual filesystem paths.
///
/// `dry_run` reports what would happen and changes nothing.
pub fn delete_paths(paths: &[String], dry_run: bool) -> Result<CleanSummary> {
    let mut summary = CleanSummary::default();

    for raw in paths {
        let expanded = env::expand_path(raw);

        // --- Guard rail. Nothing gets past this. --------------------------
        if let Err(e) = guard::validate_delete_path(&expanded) {
            tracing::warn!(path = %expanded, error = %e, "refused an unsafe delete target");
            summary.skipped.push(format!("{expanded} - {e}"));
            continue;
        }

        let path = Path::new(&expanded);
        if !path.exists() {
            summary.skipped.push(format!("{expanded} - không có"));
            continue;
        }

        // Do not follow a symlink or junction out of the validated path: a
        // reparse point under AppData could otherwise redirect the delete
        // anywhere on the system.
        let is_link = match std::fs::symlink_metadata(path) {
            Ok(meta) => meta.file_type().is_symlink(),
            Err(e) => {
                summary.failed.push(format!("{expanded} - {e}"));
                continue;
            }
        };

        // The guard has to see where the target really is, not only how the
        // path is spelled.
        let real = match real_path(path, is_link) {
            Ok(real) => real,
            Err(e) => {
                summary.failed.push(format!("{expanded} - {e}"));
                continue;
            }
        };
        if let Err(e) = guard::validate_delete_path(&real) {
            tracing::warn!(path = %expanded, real = %real, error = %e, "refused an unsafe delete target");
            summary.skipped.push(format!("{expanded} - {e}"));
            continue;
        }
        let path = Path::new(&real);

        if is_link {
            if dry_run {
                summary.removed.push(expanded);
                continue;
            }
            // Removes the link itself: a folder link first, then a file link.
            match std::fs::remove_dir(path).or_else(|_| std::fs::remove_file(path)) {
                Ok(()) => summary.removed.push(expanded),
                Err(e) => summary.failed.push(format!("{expanded} - {e}")),
            }
            continue;
        }

        let size = if path.is_dir() {
            directory_size(path)
        } else {
            std::fs::metadata(path).map(|m| m.len()).unwrap_or(0)
        };

        if dry_run {
            summary.removed.push(expanded);
            summary.bytes_freed = summary.bytes_freed.saturating_add(size);
            continue;
        }

        let result = if path.is_dir() {
            remove_tree(path)
        } else {
            std::fs::remove_file(path)
        };

        match result {
            Ok(()) => {
                tracing::info!(path = %expanded, bytes = size, "removed residue");
                summary.removed.push(expanded);
                summary.bytes_freed = summary.bytes_freed.saturating_add(size);
            }
            Err(e) => {
                tracing::warn!(path = %expanded, error = %e, "could not remove residue");
                summary.failed.push(format!("{expanded} - {e}"));
            }
        }
    }

    Ok(summary)
}

/// Delete residual registry keys and values.
///
/// Keys are removed in both registry views, because a 32-bit product writes
/// under `WOW6432Node` and the safety rules record the logical path.
pub fn delete_registry(keys: &[String], values: &[String], dry_run: bool) -> Result<CleanSummary> {
    let mut summary = CleanSummary::default();

    for key in keys {
        // --- Guard rail. --------------------------------------------------
        if let Err(e) = guard::validate_delete_key(key) {
            tracing::warn!(key = %key, error = %e, "refused an unsafe registry target");
            summary.skipped.push(format!("{key} - {e}"));
            continue;
        }

        if dry_run {
            summary.removed.push(key.clone());
            continue;
        }

        let mut removed_any = false;
        let mut errors = Vec::new();
        for view in [RegView::Bits64, RegView::Bits32] {
            match registry::delete_tree(key, view) {
                Ok(true) => removed_any = true,
                Ok(false) => {}
                Err(e) => errors.push(format!("{}-bit: {e}", view.label())),
            }
        }

        if removed_any {
            tracing::info!(key = %key, "removed registry residue");
            summary.removed.push(key.clone());
        } else if errors.is_empty() {
            summary.skipped.push(format!("{key} - không có"));
        } else {
            summary
                .failed
                .push(format!("{key} - {}", errors.join("; ")));
        }
    }

    for spec in values {
        let (key, name) = match guard::validate_delete_value(spec) {
            Ok(pair) => pair,
            Err(e) => {
                summary.skipped.push(format!("{spec} - {e}"));
                continue;
            }
        };

        if dry_run {
            summary.removed.push(spec.clone());
            continue;
        }

        let mut removed_any = false;
        let mut errors = Vec::new();
        for view in [RegView::Bits64, RegView::Bits32] {
            match registry::RegKey::open_path(
                &key,
                view,
                windows::Win32::System::Registry::KEY_READ
                    | windows::Win32::System::Registry::KEY_WRITE,
            ) {
                Ok(reg_key) => match reg_key.delete_value(&name) {
                    Ok(true) => removed_any = true,
                    Ok(false) => {}
                    Err(e) => errors.push(format!("{}-bit: {e}", view.label())),
                },
                // The key not existing in one view is normal.
                Err(_) => {}
            }
        }

        if removed_any {
            summary.removed.push(spec.clone());
        } else if errors.is_empty() {
            summary.skipped.push(format!("{spec} - không có"));
        } else {
            summary
                .failed
                .push(format!("{spec} - {}", errors.join("; ")));
        }
    }

    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsafe_paths_are_skipped_rather_than_deleted() {
        // The whole point of the module: a rule pointing at C:\Windows must
        // produce a skip with a reason, not a deletion and not a hard error.
        let summary = delete_paths(
            &[
                r"C:\Windows".to_string(),
                r"C:\".to_string(),
                r"C:\Users\someone".to_string(),
                r"%DEFINITELY_NOT_SET_CWICO%\App".to_string(),
            ],
            true,
        )
        .unwrap();

        assert!(summary.removed.is_empty(), "{:?}", summary.removed);
        assert_eq!(summary.skipped.len(), 4);
        assert!(summary.failed.is_empty());
        assert!(summary.skipped.iter().all(|s| s.contains('-')));
    }

    #[test]
    fn unsafe_registry_keys_are_skipped() {
        let summary = delete_registry(
            &[
                r"HKLM\SOFTWARE".to_string(),
                r"HKLM\SYSTEM\CurrentControlSet\Services".to_string(),
                r"HKCU".to_string(),
            ],
            &[],
            true,
        )
        .unwrap();
        assert!(summary.removed.is_empty());
        assert_eq!(summary.skipped.len(), 3);
    }

    #[test]
    fn a_dry_run_reports_a_plausible_target_without_touching_it() {
        let dir = std::env::temp_dir().join("cwico-deepclean-dry-run-test");
        let nested = dir.join("Vendor").join("Product");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::write(nested.join("data.bin"), vec![0u8; 4_096]).unwrap();

        let summary = delete_paths(&[nested.to_string_lossy().into_owned()], true).unwrap();

        // Whether the temp path passes the guard depends on the host, so
        // assert the invariant that matters instead: a dry run never deletes.
        assert!(nested.exists(), "a dry run must not delete anything");
        assert!(summary.failed.is_empty());

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn the_guard_sees_the_resolved_path() {
        let base = std::path::PathBuf::from(std::env::var("USERPROFILE").unwrap())
            .join(r"AppData\Local\CwicoLinkTest");
        let link = base.join("Link");
        // Left behind by an earlier run that failed half-way.
        std::fs::remove_dir(&link).ok();
        std::fs::create_dir_all(base.join("Product")).unwrap();
        let made = std::process::Command::new("cmd.exe")
            .args(["/c", "mklink", "/J"])
            .arg(&link)
            .arg(std::env::var("SystemRoot").unwrap())
            .output()
            .unwrap();
        assert!(made.status.success(), "{made:?}");

        // Dry runs only: this test must never be able to delete anything real.
        let run = |p: std::path::PathBuf| {
            delete_paths(&[p.to_string_lossy().into_owned()], true).unwrap()
        };
        let through = run(link.join("Fonts"));
        assert!(through.removed.is_empty(), "{:?}", through.removed);
        assert_eq!(through.skipped.len(), 1);
        assert_eq!(run(base.join("Product")).removed.len(), 1);

        // Unlinks the junction only, then the now empty test folders.
        std::fs::remove_dir(&link).unwrap();
        std::fs::remove_dir(base.join("Product")).unwrap();
        std::fs::remove_dir(&base).unwrap();
    }

    #[test]
    fn a_missing_path_is_skipped_not_failed() {
        // Re-running a plan should be quiet, not a wall of red.
        let summary = delete_paths(
            &[r"C:\Program Files\CwicoDefinitelyNotThere\Product".to_string()],
            false,
        )
        .unwrap();
        assert!(summary.failed.is_empty());
        assert_eq!(summary.removed.len(), 0);
        assert_eq!(summary.skipped.len(), 1);
    }
}
