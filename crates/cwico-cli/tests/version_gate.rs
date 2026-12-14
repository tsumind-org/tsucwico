//! The CLI side of the version gate (ADR-0003 mục 11), run as a real process.
//!
//! The CLI reads the `426` mark the GUI leaves under
//! `%LOCALAPPDATA%\tsudev-cwico\versions`; pointing `LOCALAPPDATA` at a temp // TMNC-EXCEPTION: thư mục dữ liệu giữ nguyên (DL1)
//! folder is how the GUI's own folder is found, so nothing here is a test-only
//! switch. A signed manifest cannot be forged with the production keys, so the
//! manifest path is covered by the unit tests of `cwico_core::integrity`.

use cwico_core::integrity::store::{ServerLock, Store};
use cwico_core::integrity::{now_unix, CLI_EXIT_UPDATE_REQUIRED};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn temp_root(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cwico-cli-gate-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn lock(root: &Path, version: &str) {
    let store = Store::new(root.join("tsudev-cwico").join("versions")); // TMNC-EXCEPTION: thư mục dữ liệu giữ nguyên (DL1)
    let mark = ServerLock::new(version, Some("99.12.3101".into()), None, now_unix());
    store.save_server_lock(&mark).unwrap();
}

fn cwico(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cwico"))
        .args(args)
        .env("LOCALAPPDATA", root)
        .env_remove("CWICO_LOG")
        .output()
        .unwrap()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn a_426_mark_refuses_remove_apply_with_its_own_exit_code() {
    let root = temp_root("refuse");
    lock(&root, cwico_core::VERSION);
    let out = cwico(&root, &["remove", "--safe-only", "--apply"]);
    assert_eq!(
        out.status.code(),
        Some(CLI_EXIT_UPDATE_REQUIRED as i32),
        "{}",
        stderr(&out)
    );
    let err = stderr(&out);
    assert!(err.contains("Cần cập nhật ứng dụng"), "{err}");
    assert!(err.contains("Đã có phiên bản 99.12.3101."), "{err}");
    assert!(err.contains("Lệnh ghi bị từ chối"), "{err}");
    // Nothing was scanned or planned before the refusal.
    assert!(out.stdout.is_empty());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn read_only_commands_still_run_when_locked() {
    let root = temp_root("readonly");
    lock(&root, cwico_core::VERSION);
    for args in [
        &["tweaks"][..],
        &["info", "--json"][..],
        &["scan", "--json"][..],
        &["plan", "--safe-only"][..],
        &["remove", "--safe-only"][..],
    ] {
        let out = cwico(&root, args);
        // On a real Windows backend `plan`/`remove` may find nothing Safe and
        // exit 2; what matters is that the gate did not refuse them.
        let code = out.status.code();
        assert!(
            matches!(code, Some(0) | Some(2)),
            "{args:?}: {code:?} {}",
            stderr(&out)
        );
        assert!(stderr(&out).contains("Cần cập nhật ứng dụng"), "{args:?}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn info_json_reports_the_gate() {
    let root = temp_root("info");
    let open = cwico(&root, &["info", "--json"]);
    let v: serde_json::Value = serde_json::from_slice(&open.stdout).unwrap();
    assert_eq!(v["versionGate"]["locked"], false);
    lock(&root, cwico_core::VERSION);
    let locked = cwico(&root, &["info", "--json"]);
    let v: serde_json::Value = serde_json::from_slice(&locked.stdout).unwrap();
    assert_eq!(v["versionGate"]["locked"], true);
    assert_eq!(v["versionGate"]["latest"], "99.12.3101");
    assert_eq!(v["versionGate"]["exitCode"], CLI_EXIT_UPDATE_REQUIRED);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn no_cache_or_a_mark_for_another_version_does_not_block() {
    let root = temp_root("open");
    let out = cwico(&root, &["plan", "--safe-only"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(!stderr(&out).contains("Cần cập nhật"));
    // The user has updated since: the old mark names another version.
    lock(&root, "26.1.101");
    let out = cwico(&root, &["remove", "--id", "does-not-exist", "--apply"]);
    assert_ne!(out.status.code(), Some(CLI_EXIT_UPDATE_REQUIRED as i32));
    assert!(!stderr(&out).contains("Cần cập nhật"));
    let _ = std::fs::remove_dir_all(&root);
}
