//! One-click update: the checks between "the package is downloaded" and "the
//! installer runs" (APP_INTEGRITY 2.7, PLAN HD-0073, ADR-0004).
//!
//! ## Why this exists next to `tauri-plugin-updater`
//!
//! The plugin's `download()` checks the package's minisign signature on the
//! bytes in memory - that part is sound. Its `install()` then writes the bytes
//! to `%TEMP%\<app>-<v>-updater-*\`, closes the file and asks the shell to run
//! it. Tsu Cwico installs per machine (ADR-0004), so that run raises UAC, and
//! `%TEMP%` belongs to the unprivileged user: any process of theirs can swap
//! the file between the close and the elevated start. That is a privilege
//! escalation, not a theoretical one.
//!
//! So the app never calls `install()`. The elevated process (relaunched with
//! `runas` before the download - one UAC prompt, for a binary in Program
//! Files) downloads, then hands the bytes to this module, which:
//!
//! 1. checks them again against the pinned key, requiring the signature's
//!    trusted comment to name the version (`requireSignedVersion`) and that
//!    version to equal the one announced and be newer than this build -
//!    a tampered `latest.json` cannot pair a new number with an old package
//!    or replay an old one;
//! 2. writes them into `<install dir>\updates\` - a child of Program Files,
//!    writable by administrators only - refusing a reparse point there;
//! 3. reopens the file denying write and delete to everyone else, and hashes
//!    it through that handle: what gets started is what was verified, and the
//!    handle is held until the installer process exists.
//!
//! Everything here is plain `std` and runs on Linux, so `cargo test` covers
//! the six cases the standard asks for (`tests/selfupdate.rs`). The parts
//! that only Windows has - Program Files, elevation, starting the process -
//! live in the app (`app/src-tauri/src/update.rs`).

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use base64::Engine as _;
use semver::Version;
use sha2::{Digest, Sha256};

/// Sub-folder of the install folder that holds the downloaded installer.
/// Removed by the uninstaller (`installer/hooks.nsh`).
pub const PACKAGE_DIR: &str = "updates";

/// Sub-folder of [`PACKAGE_DIR`] handed to the installer as `TEMP`/`TMP`, so
/// the NSIS plug-in DLLs it unpacks (`$PLUGINSDIR`) land in a folder only
/// administrators can write, not in the user's `%TEMP%`.
pub const TEMP_SUBDIR: &str = "tmp";

/// Arguments for the NSIS installer: silent (no installer window), update
/// mode (keeps data, shortcuts and autostart), then restart the app as the
/// signed-in user (`nsis_tauri_utils::RunAsUser`, not elevated).
pub const INSTALLER_ARGS: &[&str] = &["/S", "/UPDATE", "/R"];

/// Write granularity, and how often a cancel is noticed while writing.
const CHUNK: usize = 1 << 20;

/// Why an update stopped. Every variant leaves the running build untouched
/// and no file behind (APP_INTEGRITY 2.7 bước 2, 5).
#[derive(Debug, thiserror::Error)]
pub enum UpdateError {
    /// The package does not match its signature, or the signature or the
    /// pinned key does not decode.
    #[error("the update package failed its signature check: {0}")]
    Signature(String),
    /// The signature does not say which version it was made for.
    #[error("the update signature does not name the version it was made for")]
    MissingSignedVersion,
    /// Signed for one version, announced as another.
    #[error("the package was signed for {signed}, but {announced} was announced")]
    VersionMismatch { signed: String, announced: String },
    /// Not newer than the running build: a downgrade or a replay.
    #[error("version {offered} is not newer than the running {current}")]
    NotNewer { offered: String, current: String },
    /// A version string that is not semver.
    #[error("unreadable version {0:?}")]
    BadVersion(String),
    /// The user pressed "Huỷ".
    #[error("the update was cancelled")]
    Cancelled,
    /// The folder the installer would run from is not one only
    /// administrators can write to.
    #[error("refusing to stage the update in {0}")]
    UnsafeLocation(String),
    /// The bytes read back are not the bytes that were verified.
    #[error("the staged installer does not match the verified package")]
    HashMismatch,
    #[error(transparent)]
    Io(#[from] io::Error),
}

impl UpdateError {
    /// Stable code for the UI, which words the one-sentence message.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Signature(_) | Self::MissingSignedVersion | Self::VersionMismatch { .. } => {
                "update_signature"
            }
            Self::NotNewer { .. } | Self::BadVersion(_) => "update_not_newer",
            Self::Cancelled => "update_cancelled",
            Self::UnsafeLocation(_) => "update_location",
            Self::HashMismatch => "update_signature",
            Self::Io(_) => "update_disk",
        }
    }
}

/// A package that passed every check, and the fingerprint the staged copy
/// must match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedPackage {
    pub version: Version,
    pub size: u64,
    pub sha256: [u8; 32],
}

/// Check a downloaded package.
///
/// * `signature_b64` - the `signature` field of `latest.json`: base64 of the
///   minisign `.sig` text the Tauri CLI wrote at release time.
/// * `pubkey_b64` - `plugins.updater.pubkey` of `tauri.conf.json`: base64 of
///   the minisign public key text.
/// * `announced` - the `version` field of `latest.json` (unsigned).
/// * `current` - this build's version.
///
/// The trusted comment is read only after the global signature over it has
/// been checked.
pub fn verify_package(
    bytes: &[u8],
    signature_b64: &str,
    pubkey_b64: &str,
    announced: &str,
    current: &str,
) -> Result<VerifiedPackage, UpdateError> {
    let key_text = decode_text(pubkey_b64, "public key")?;
    let key = minisign_verify::PublicKey::decode(&key_text)
        .map_err(|e| UpdateError::Signature(format!("public key: {e}")))?;
    let sig_text = decode_text(signature_b64, "signature")?;
    let sig = minisign_verify::Signature::decode(&sig_text)
        .map_err(|e| UpdateError::Signature(format!("signature: {e}")))?;
    // `true` accepts the non-prehashed form too, exactly as the plugin does;
    // both are Ed25519 under the same pinned key.
    key.verify(bytes, &sig, true)
        .map_err(|e| UpdateError::Signature(e.to_string()))?;

    let signed = signed_version(sig.trusted_comment()).ok_or(UpdateError::MissingSignedVersion)?;
    let signed_v = parse(signed)?;
    let announced_v = parse(announced)?;
    if signed_v != announced_v {
        return Err(UpdateError::VersionMismatch {
            signed: signed.to_string(),
            announced: announced.to_string(),
        });
    }
    let current_v = parse(current)?;
    if signed_v <= current_v {
        return Err(UpdateError::NotNewer {
            offered: signed.to_string(),
            current: current.to_string(),
        });
    }

    Ok(VerifiedPackage {
        version: signed_v,
        size: bytes.len() as u64,
        sha256: Sha256::digest(bytes).into(),
    })
}

/// `version:` field of a Tauri signature's trusted comment
/// (`timestamp:…\tfile:…\tversion:26.12.1501`).
fn signed_version(trusted_comment: &str) -> Option<&str> {
    trusted_comment
        .split('\t')
        .find_map(|field| field.strip_prefix("version:"))
        .map(str::trim)
        .filter(|v| !v.is_empty())
}

fn parse(v: &str) -> Result<Version, UpdateError> {
    Version::parse(v.trim().trim_start_matches('v')).map_err(|_| UpdateError::BadVersion(v.into()))
}

fn decode_text(b64: &str, what: &str) -> Result<String, UpdateError> {
    let bin = base64::engine::general_purpose::STANDARD
        .decode(b64.trim())
        .map_err(|e| UpdateError::Signature(format!("{what}: {e}")))?;
    String::from_utf8(bin).map_err(|_| UpdateError::Signature(format!("{what}: not UTF-8")))
}

/// File name of the staged installer - the release's own asset name
/// (`PACKAGING.md`), never anything taken from `latest.json`.
pub fn package_file_name(version: &Version) -> String {
    format!("tsucwico_{version}_windows-x64-setup.exe")
}

/// The staged installer, with a handle that keeps it from being changed,
/// renamed or deleted until this value is dropped. Start the installer while
/// holding it.
#[derive(Debug)]
pub struct Staged {
    path: PathBuf,
    _guard: File,
}

impl Staged {
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Folder for the installer's `TEMP`/`TMP` ([`TEMP_SUBDIR`]).
    pub fn temp_dir(&self) -> PathBuf {
        self.path
            .parent()
            .map(|p| p.join(TEMP_SUBDIR))
            .unwrap_or_else(|| PathBuf::from(TEMP_SUBDIR))
    }
}

/// Write a verified package into `dir` (the install folder's
/// [`PACKAGE_DIR`]) and lock it.
///
/// `dir` is created if missing; its parent must exist. Anything already in it
/// is removed first - an older package, a half-written one, a stale `tmp`. On
/// any error, including a cancel, nothing is left behind.
///
/// The caller is responsible for `dir` being writable by administrators only
/// (the app checks it is under Program Files). This function refuses a `dir`
/// that is a link or junction, so that check cannot be sidestepped by
/// redirecting the folder somewhere else.
pub fn stage(
    dir: &Path,
    package: &VerifiedPackage,
    bytes: &[u8],
    cancel: &AtomicBool,
) -> Result<Staged, UpdateError> {
    if bytes.len() as u64 != package.size {
        return Err(UpdateError::HashMismatch);
    }
    prepare_dir(dir)?;
    let path = dir.join(package_file_name(&package.version));
    match write_and_lock(&path, package, bytes, cancel) {
        Ok(guard) => Ok(Staged {
            path,
            _guard: guard,
        }),
        Err(e) => {
            // The half-written package and the `tmp` folder made above.
            let _ = fs::remove_file(&path);
            let _ = empty_dir(dir);
            Err(e)
        }
    }
}

/// Remove everything [`stage`] may have left in `dir`: after a cancel or a
/// failed launch, and before the staging folder is recreated. A missing `dir`
/// is fine. (A package that did install stays until the next update or the
/// uninstall - the folder is administrators-only.)
pub fn clear(dir: &Path) -> Result<(), UpdateError> {
    match fs::symlink_metadata(dir) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
        Ok(meta) => {
            if is_link(&meta) {
                return Err(UpdateError::UnsafeLocation(dir.display().to_string()));
            }
            empty_dir(dir)
        }
    }
}

fn prepare_dir(dir: &Path) -> Result<(), UpdateError> {
    match fs::create_dir(dir) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e.into()),
    }
    let meta = fs::symlink_metadata(dir)?;
    if is_link(&meta) || !meta.is_dir() {
        return Err(UpdateError::UnsafeLocation(dir.display().to_string()));
    }
    empty_dir(dir)?;
    fs::create_dir(dir.join(TEMP_SUBDIR))?;
    Ok(())
}

/// Delete the entries of `dir`, never following a link out of it.
fn empty_dir(dir: &Path) -> Result<(), UpdateError> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        if meta.is_dir() && !is_link(&meta) {
            // `remove_dir_all` does not follow links inside (CVE-2022-21658).
            fs::remove_dir_all(&path)?;
        } else if fs::remove_file(&path).is_err() {
            // A directory symlink or junction on Windows.
            fs::remove_dir(&path)?;
        }
    }
    Ok(())
}

fn write_and_lock(
    path: &Path,
    package: &VerifiedPackage,
    bytes: &[u8],
    cancel: &AtomicBool,
) -> Result<File, UpdateError> {
    {
        let mut out = exclusive_new(path)?;
        for chunk in bytes.chunks(CHUNK) {
            if cancel.load(Ordering::Relaxed) {
                return Err(UpdateError::Cancelled);
            }
            out.write_all(chunk)?;
        }
        out.sync_all()?;
    }
    if cancel.load(Ordering::Relaxed) {
        return Err(UpdateError::Cancelled);
    }

    // Read it back through a handle that denies write and delete: from here
    // on the file cannot change, so the hash below is the hash of what runs.
    let mut guard = locked_read(path)?;
    let meta = guard.metadata()?;
    if !meta.is_file() || meta.len() != package.size {
        return Err(UpdateError::HashMismatch);
    }
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; CHUNK];
    loop {
        let n = guard.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let got: [u8; 32] = hasher.finalize().into();
    if got != package.sha256 {
        return Err(UpdateError::HashMismatch);
    }
    Ok(guard)
}

#[cfg(windows)]
fn is_link(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    meta.file_type().is_symlink() || meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn is_link(meta: &fs::Metadata) -> bool {
    meta.file_type().is_symlink()
}

/// A new file nobody else may open while it is being written.
fn exclusive_new(path: &Path) -> io::Result<File> {
    let mut o = OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        o.share_mode(0).custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    o.open(path)
}

/// Read access, sharing read only: the installer process can open the image,
/// nobody can write, rename or delete it while this handle lives.
fn locked_read(path: &Path) -> io::Result<File> {
    let mut o = OpenOptions::new();
    o.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_SHARE_READ: u32 = 0x1;
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        o.share_mode(FILE_SHARE_READ)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    o.open(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_version_is_read_from_the_tab_separated_comment() {
        assert_eq!(
            signed_version("timestamp:1\tfile:a.exe\tversion:26.12.1501"),
            Some("26.12.1501")
        );
        assert_eq!(signed_version("timestamp:1\tfile:a.exe"), None);
        assert_eq!(signed_version("version:"), None);
    }

    #[test]
    fn package_name_follows_the_release_asset_pattern() {
        let v = Version::parse("26.12.1501").unwrap();
        assert_eq!(
            package_file_name(&v),
            "tsucwico_26.12.1501_windows-x64-setup.exe"
        );
    }

    #[test]
    fn the_pinned_key_in_tauri_conf_decodes() {
        let conf: serde_json::Value =
            serde_json::from_str(include_str!("../../../app/src-tauri/tauri.conf.json")).unwrap();
        let b64 = conf["plugins"]["updater"]["pubkey"].as_str().unwrap();
        let text = decode_text(b64, "public key").unwrap();
        minisign_verify::PublicKey::decode(&text).unwrap();
        assert_eq!(
            conf["plugins"]["updater"]["requireSignedVersion"],
            serde_json::Value::Bool(true),
            "requireSignedVersion must stay on (PLAN HD-0073)"
        );
    }
}
