//! Removes what builds with the optional TsuMIND login left behind
//! (ADR-0030, PLAN HD-0100): the refresh token in Windows Credential Manager
//! and `account.json` (installation id and a cached token) in the app's data
//! folder. Neither is read: both are deleted by name. No network, so nothing
//! is revoked remotely.
//!
//! Runs on every start. It is idempotent and cheap, and a "done" marker would
//! be wrong after a downgrade to an old build that writes them again.

use std::io::ErrorKind;
use std::path::Path;

/// File names the old builds wrote in `app_local_data_dir`, including the
/// temporary file of an interrupted atomic save.
const FILES: [&str; 2] = ["account.json", "account.json.tmp"];

/// Credential Manager target the old builds used.
#[cfg(windows)]
const KEYRING_SERVICE: &str = "com.tsudev.cwico"; // TMNC-EXCEPTION: mục cũ cần xoá
#[cfg(windows)]
const KEYRING_USER: &str = "tsudev-refresh-token"; // TMNC-EXCEPTION: mục cũ cần xoá

/// Best effort: a failure is logged and tried again on the next start.
pub fn run(data_dir: Option<&Path>) {
    if let Some(dir) = data_dir {
        remove_files(dir);
    }
    remove_credential();
}

fn remove_files(dir: &Path) {
    for name in FILES {
        match std::fs::remove_file(dir.join(name)) {
            Ok(()) => tracing::info!(file = name, "removed a file left by an older build"),
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => tracing::warn!(file = name, error = %e, "could not remove a legacy file"),
        }
    }
}

#[cfg(windows)]
fn remove_credential() {
    let result = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
        .and_then(|entry| entry.delete_credential());
    match result {
        Ok(()) => tracing::info!("removed a credential left by an older build"),
        Err(keyring::Error::NoEntry) => {}
        Err(e) => tracing::warn!(error = %e, "could not remove the legacy credential"),
    }
}

#[cfg(not(windows))]
fn remove_credential() {}

#[cfg(test)]
mod tests {
    use super::remove_files;

    #[test]
    fn removes_only_the_legacy_files_and_is_idempotent() {
        let dir = std::env::temp_dir().join(format!("tsucwico-legacy-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for name in ["account.json", "account.json.tmp", "keep.json"] {
            std::fs::write(dir.join(name), b"test-value-not-real").unwrap();
        }
        remove_files(&dir);
        assert!(!dir.join("account.json").exists());
        assert!(!dir.join("account.json.tmp").exists());
        assert!(dir.join("keep.json").exists());
        remove_files(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
