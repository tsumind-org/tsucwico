//! The six cases of APP_INTEGRITY 2.7 for the one-click update
//! (`app-integrity.json` → `update_gate.silent_test`).
//!
//! Signatures are made here with a throw-away Ed25519 key in minisign's
//! format (the format `tauri signer` writes), so no key or package is checked
//! in. Case (a)'s "reopen on the same screen" half is the UI's: see
//! `ui/src/resume.test.ts`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine as _;
use cwico_core::selfupdate::{
    package_file_name, stage, verify_package, UpdateError, INSTALLER_ARGS, PACKAGE_DIR, TEMP_SUBDIR,
};
use ring::signature::{Ed25519KeyPair, KeyPair};

const CURRENT: &str = "26.11.1901";
const NEXT: &str = "26.12.1501";

/// A minisign key: `tauri signer generate`'s public half, plus a signer.
struct Key {
    pair: Ed25519KeyPair,
    id: [u8; 8],
}

impl Key {
    fn new(seed: u8) -> Self {
        Self {
            pair: Ed25519KeyPair::from_seed_unchecked(&[seed; 32]).unwrap(),
            id: [seed; 8],
        }
    }

    /// `plugins.updater.pubkey`: base64 of the `.pub` text.
    fn pubkey_b64(&self) -> String {
        let mut bin = b"Ed".to_vec();
        bin.extend_from_slice(&self.id);
        bin.extend_from_slice(self.pair.public_key().as_ref());
        let text = format!(
            "untrusted comment: minisign public key test\n{}\n",
            B64.encode(bin)
        );
        B64.encode(text)
    }

    /// `latest.json`'s `signature`: base64 of the `.sig` text.
    fn sign(&self, data: &[u8], trusted_comment: &str) -> String {
        let sig = self.pair.sign(data);
        let mut bin = b"Ed".to_vec();
        bin.extend_from_slice(&self.id);
        bin.extend_from_slice(sig.as_ref());
        let mut global = sig.as_ref().to_vec();
        global.extend_from_slice(trusted_comment.as_bytes());
        let global = self.pair.sign(&global);
        let text = format!(
            "untrusted comment: signature from tauri secret key\n{}\ntrusted comment: {}\n{}\n",
            B64.encode(bin),
            trusted_comment,
            B64.encode(global.as_ref()),
        );
        B64.encode(text)
    }

    fn sign_for(&self, data: &[u8], version: &str) -> String {
        self.sign(
            data,
            &format!("timestamp:1765700000\tfile:tsucwico_{version}_windows-x64-setup.exe\tversion:{version}"),
        )
    }
}

fn package() -> Vec<u8> {
    // Larger than one write chunk, so a cancel can land mid-write.
    (0..(3 << 20) + 17).map(|i| (i % 251) as u8).collect()
}

/// A fresh stand-in for `<install dir>`; `updates` does not exist yet.
fn install_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cwico-selfupdate-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn entries(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(dir)
        .map(|r| {
            r.map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

// (a) A valid package is staged under the release's own name, with a private
// TEMP for the installer, and the installer runs silent in update mode.
#[test]
fn a_valid_package_is_staged_and_locked() {
    let key = Key::new(7);
    let bytes = package();
    let sig = key.sign_for(&bytes, NEXT);
    let verified = verify_package(&bytes, &sig, &key.pubkey_b64(), NEXT, CURRENT).unwrap();
    assert_eq!(verified.version.to_string(), NEXT);
    assert_eq!(verified.size, bytes.len() as u64);

    let root = install_dir("a");
    let dir = root.join(PACKAGE_DIR);
    // A package from an earlier attempt is replaced, not kept beside it.
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("tsucwico_26.12.101_windows-x64-setup.exe"), b"old").unwrap();

    let staged = stage(&dir, &verified, &bytes, &AtomicBool::new(false)).unwrap();
    assert_eq!(
        staged.path(),
        dir.join(package_file_name(&verified.version))
    );
    assert_eq!(fs::read(staged.path()).unwrap(), bytes);
    assert_eq!(staged.temp_dir(), dir.join(TEMP_SUBDIR));
    assert!(staged.temp_dir().is_dir());
    assert_eq!(
        entries(&dir),
        vec![
            TEMP_SUBDIR.to_string(),
            package_file_name(&verified.version)
        ]
    );
    assert_eq!(INSTALLER_ARGS, &["/S", "/UPDATE", "/R"]);
    drop(staged);
    fs::remove_dir_all(&root).unwrap();
}

// (b) Bytes changed after signing: stop, nothing reaches the disk. And a
// staged copy that does not hash to what was verified is refused and removed.
#[test]
fn b_tampered_bytes_are_refused() {
    let key = Key::new(7);
    let bytes = package();
    let sig = key.sign_for(&bytes, NEXT);
    let mut tampered = bytes.clone();
    tampered[1234] ^= 0x01;
    let err = verify_package(&tampered, &sig, &key.pubkey_b64(), NEXT, CURRENT).unwrap_err();
    assert!(matches!(err, UpdateError::Signature(_)), "{err:?}");
    assert_eq!(err.code(), "update_signature");

    let verified = verify_package(&bytes, &sig, &key.pubkey_b64(), NEXT, CURRENT).unwrap();
    let root = install_dir("b");
    let dir = root.join(PACKAGE_DIR);
    let err = stage(&dir, &verified, &tampered, &AtomicBool::new(false)).unwrap_err();
    assert!(matches!(err, UpdateError::HashMismatch), "{err:?}");
    assert!(entries(&dir).is_empty(), "{:?}", entries(&dir));
    fs::remove_dir_all(&root).unwrap();
}

// (c) Signed by a key other than the pinned one: stop.
#[test]
fn c_a_foreign_signature_is_refused() {
    let pinned = Key::new(7);
    let other = Key::new(9);
    let bytes = package();
    let sig = other.sign_for(&bytes, NEXT);
    let err = verify_package(&bytes, &sig, &pinned.pubkey_b64(), NEXT, CURRENT).unwrap_err();
    assert!(matches!(err, UpdateError::Signature(_)), "{err:?}");

    // Same key id, different key: the signature itself fails.
    let mut forged = Key::new(9);
    forged.id = pinned.id;
    let sig = forged.sign_for(&bytes, NEXT);
    let err = verify_package(&bytes, &sig, &pinned.pubkey_b64(), NEXT, CURRENT).unwrap_err();
    assert!(matches!(err, UpdateError::Signature(_)), "{err:?}");

    // Garbage in either field never panics.
    assert!(verify_package(&bytes, "%%%", &pinned.pubkey_b64(), NEXT, CURRENT).is_err());
    assert!(verify_package(
        &bytes,
        &B64.encode("x"),
        &pinned.pubkey_b64(),
        NEXT,
        CURRENT
    )
    .is_err());
}

// (d) A genuine package that is not newer than the running build - the same
// version, or an older one replayed: stop.
#[test]
fn d_not_newer_is_refused() {
    let key = Key::new(7);
    let bytes = package();
    for v in [CURRENT, "26.11.1002", "26.8.19"] {
        let sig = key.sign_for(&bytes, v);
        let err = verify_package(&bytes, &sig, &key.pubkey_b64(), v, CURRENT).unwrap_err();
        assert!(matches!(err, UpdateError::NotNewer { .. }), "{v}: {err:?}");
        assert_eq!(err.code(), "update_not_newer");
    }
}

// (e) Cancel while writing: back to the modal with no file and no temp
// folder left over.
#[test]
fn e_cancel_leaves_nothing_behind() {
    let key = Key::new(7);
    let bytes = package();
    let sig = key.sign_for(&bytes, NEXT);
    let verified = verify_package(&bytes, &sig, &key.pubkey_b64(), NEXT, CURRENT).unwrap();
    let root = install_dir("e");
    let dir = root.join(PACKAGE_DIR);
    let err = stage(&dir, &verified, &bytes, &AtomicBool::new(true)).unwrap_err();
    assert!(matches!(err, UpdateError::Cancelled), "{err:?}");
    assert_eq!(err.code(), "update_cancelled");
    assert!(entries(&dir).is_empty(), "{:?}", entries(&dir));
    fs::remove_dir_all(&root).unwrap();
}

// (f) A genuine signature for one version announced as another (a tampered
// `latest.json` pairing a new number with an old package), or a signature
// that names no version at all (`requireSignedVersion`): stop.
#[test]
fn f_signed_version_must_match_the_announced_one() {
    let key = Key::new(7);
    let bytes = package();
    let sig = key.sign_for(&bytes, "26.12.101");
    let err = verify_package(&bytes, &sig, &key.pubkey_b64(), NEXT, CURRENT).unwrap_err();
    assert!(
        matches!(err, UpdateError::VersionMismatch { .. }),
        "{err:?}"
    );

    let sig = key.sign(&bytes, "timestamp:1765700000\tfile:tsucwico-setup.exe");
    let err = verify_package(&bytes, &sig, &key.pubkey_b64(), NEXT, CURRENT).unwrap_err();
    assert!(matches!(err, UpdateError::MissingSignedVersion), "{err:?}");

    // `v` prefix is the same version, as the plugin treats it.
    let sig = key.sign_for(&bytes, NEXT);
    verify_package(
        &bytes,
        &sig,
        &key.pubkey_b64(),
        &format!("v{NEXT}"),
        CURRENT,
    )
    .unwrap();
}

// The staging folder must be a real folder: a link pointing somewhere a
// normal user can write is refused before anything is written.
#[cfg(unix)]
#[test]
fn a_linked_staging_folder_is_refused() {
    let key = Key::new(7);
    let bytes = package();
    let sig = key.sign_for(&bytes, NEXT);
    let verified = verify_package(&bytes, &sig, &key.pubkey_b64(), NEXT, CURRENT).unwrap();
    let root = install_dir("link");
    let elsewhere = root.join("elsewhere");
    fs::create_dir(&elsewhere).unwrap();
    let dir = root.join(PACKAGE_DIR);
    std::os::unix::fs::symlink(&elsewhere, &dir).unwrap();
    let err = stage(&dir, &verified, &bytes, &AtomicBool::new(false)).unwrap_err();
    assert!(matches!(err, UpdateError::UnsafeLocation(_)), "{err:?}");
    assert!(entries(&elsewhere).is_empty());
    fs::remove_dir_all(&root).unwrap();
}
