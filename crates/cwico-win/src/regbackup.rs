//! Registry backup: exporting `.reg` files before anything is changed.
//!
//! The second line of rollback, and the more useful one in practice. A System
//! Restore Point is all-or-nothing and can be days old by the time the user
//! notices a problem; a `.reg` file is a surgical undo the user can
//! double-click.
//!
//! `reg.exe export` is used rather than `RegSaveKeyEx` on purpose:
//! `RegSaveKeyEx` writes a binary hive that only `RegRestoreKey` understands,
//! while a `.reg` file is plain text a user can read, diff and re-import from
//! Explorer without this tool being installed at all.

use crate::naming::safe_file_stem;
use crate::registry::{self, RegView};
use cwico_core::backend::{BackupFailure, RegistryBackup, RegistryBackupReport};
use cwico_core::{Error, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Export one key to `<out_dir>/<index>-<sanitised key>.reg`. The index keeps
/// two keys apart when their sanitised names are the same.
///
/// A key that does not exist is **not** an error: the planner collects keys
/// optimistically, and a missing key simply has nothing to back up.
pub fn export_key(
    index: usize,
    key: &str,
    out_dir: &Path,
    view: RegView,
) -> Result<Option<RegistryBackup>> {
    // Ask the registry, not `reg.exe`: it exits with 1 for every failure, a
    // full disk included, and its message follows the display language.
    if !registry::key_exists(key, view)? {
        tracing::debug!(key, "nothing to back up: the key does not exist");
        return Ok(None);
    }

    std::fs::create_dir_all(out_dir).map_err(|e| Error::io(out_dir, e))?;

    let file: PathBuf = out_dir.join(format!(
        "{index:03}-{}-{}.reg",
        safe_file_stem(key),
        view.label()
    ));

    let output = Command::new("reg.exe")
        .arg("export")
        .arg(key)
        .arg(&file)
        .arg("/y")
        .arg(match view {
            RegView::Bits64 => "/reg:64",
            RegView::Bits32 => "/reg:32",
        })
        .output()
        .map_err(|e| Error::RegistryBackup {
            key: key.to_string(),
            source_msg: format!("không chạy được reg.exe: {e}"),
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(Error::RegistryBackup {
            key: key.to_string(),
            source_msg: format!(
                "reg.exe export báo lỗi ({:?}): {}",
                output.status.code(),
                stderr.trim()
            ),
        });
    }

    let bytes = std::fs::metadata(&file).map(|m| m.len()).unwrap_or(0);
    if bytes == 0 {
        // An empty export is not a backup; do not let it look like one.
        let _ = std::fs::remove_file(&file);
        return Err(Error::RegistryBackup {
            key: key.to_string(),
            source_msg: "tệp sao lưu rỗng".into(),
        });
    }

    tracing::info!(key, file = %file.display(), bytes, "registry key exported");
    Ok(Some(RegistryBackup {
        key: key.to_string(),
        file,
        bytes,
    }))
}

/// Export every key, in both registry views, skipping the ones that do not
/// exist.
///
/// One key failing does not abort the batch: it is listed in `failed`, and the
/// engine leaves that key alone.
pub fn export_all(keys: &[String], out_dir: &Path) -> RegistryBackupReport {
    let mut report = RegistryBackupReport::default();

    for (index, key) in keys.iter().enumerate() {
        for view in [RegView::Bits64, RegView::Bits32] {
            match export_key(index + 1, key, out_dir, view) {
                Ok(Some(backup)) => report.backups.push(backup),
                Ok(None) => {}
                Err(e) => {
                    tracing::warn!(key = %key, error = %e, "a registry key could not be exported");
                    report.failed.push(BackupFailure {
                        key: key.clone(),
                        reason: e.to_string(),
                    });
                }
            }
        }
    }

    report
}

/// Write a small `restore.cmd` next to the exports so the user can undo the
/// whole run without this tool.
pub fn write_restore_script(out_dir: &Path, backups: &[RegistryBackup]) -> Result<PathBuf> {
    let path = out_dir.join("restore-registry.cmd");
    let mut script = String::from(
        "@echo off\r\n\
         REM ---------------------------------------------------------------\r\n\
         REM  TsuCwico -- registry rollback\r\n\
         REM  https://tsumind.com\r\n\
         REM\r\n\
         REM  Re-imports every registry key this run backed up.\r\n\
         REM  Right-click this file and choose \"Run as administrator\".\r\n\
         REM ---------------------------------------------------------------\r\n\
         setlocal\r\n\
         echo Restoring registry keys backed up by TsuCwico...\r\n\r\n",
    );

    for backup in backups {
        let name = backup
            .file
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        script.push_str(&format!("echo   {}\r\n", backup.key));
        script.push_str(&format!("reg.exe import \"%~dp0{name}\"\r\n"));
    }

    script.push_str("\r\necho.\r\necho Done. A restart is recommended.\r\npause\r\n");

    std::fs::write(&path, script).map_err(|e| Error::io(&path, e))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_key_is_not_a_failure_but_a_failed_export_is() {
        let dir = std::env::temp_dir().join("cwico-regbackup-test");
        let missing = vec![r"HKCU\Software\CwicoKhongCo".to_string()];
        let report = export_all(&missing, &dir);
        assert!(report.backups.is_empty() && report.failed.is_empty());

        // An existing key whose backup folder cannot be created: its parent
        // is a file.
        let file = std::env::temp_dir().join("cwico-regbackup-test-file");
        std::fs::write(&file, b"x").unwrap();
        let existing = vec![r"HKCU\Environment".to_string()];
        let report = export_all(&existing, &file.join("sub"));
        assert!(report.backups.is_empty());
        assert!(
            !report.failed.is_empty(),
            "a failed export must be reported"
        );
        std::fs::remove_file(&file).ok();
    }
}
