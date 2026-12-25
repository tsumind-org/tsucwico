//! What the gate keeps on disk, under `%LOCALAPPDATA%\tsudev-cwico\versions\`
//! (ADR-0003 mục 5, 7): the last manifest that verified, and the `426` mark.
//!
//! Both are plain files a local user can edit, so nothing here is trusted on
//! read: the cached manifest is verified again in full every time, and the
//! `426` mark only ever LOCKS (a user who forges one locks themselves out of
//! their own copy). Every write goes to a temporary file first and is then
//! renamed over the target, so a crash leaves the old file or the new one.

use super::keys::PinnedKey;
use super::manifest::{self, Manifest, Rejected, MAX_MANIFEST_BYTES, MAX_SIGNATURE_BYTES};
use super::{AppVersion, Gate, LockSource};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// Cached manifest: first line the `.sig`, then the manifest bytes exactly.
/// One file, so the signature and the bytes it covers are replaced together.
pub const CACHE_FILE: &str = "versions.cache";
/// The `426` mark.
pub const SERVER_LOCK_FILE: &str = "server-lock.json";
/// How long a `426` keeps the app locked without asking the server again.
pub const SERVER_LOCK_SECS: i64 = 24 * 60 * 60;
const MAX_SERVER_LOCK_BYTES: u64 = 4 * 1024;

/// The gate's directory: `versions` under the app's data directory.
#[derive(Debug, Clone)]
pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    // --- Cached manifest ----------------------------------------------------

    /// Raw cached manifest and signature, if a readable cache exists.
    pub fn load_raw(&self) -> Option<(Vec<u8>, Vec<u8>)> {
        let limit = (MAX_SIGNATURE_BYTES + 1 + MAX_MANIFEST_BYTES) as u64;
        let bytes = read_capped(&self.dir.join(CACHE_FILE), limit)?;
        let newline = bytes.iter().position(|&b| b == b'\n')?;
        let (sig, rest) = bytes.split_at(newline);
        Some((rest[1..].to_vec(), sig.to_vec()))
    }

    /// The cached manifest, verified again with `keys` at `now`.
    pub fn load(&self, now: i64, keys: &[PinnedKey]) -> Option<Manifest> {
        let (body, sig) = self.load_raw()?;
        manifest::verify(&body, &sig, now, None, keys).ok()
    }

    /// Verify a download against the cache and keep it if it passes.
    /// Returns the manifest to decide with: the download if it verified,
    /// otherwise the cached one (with why the download was dropped).
    pub fn accept(
        &self,
        body: &[u8],
        sig: &[u8],
        now: i64,
        keys: &[PinnedKey],
    ) -> (Option<Manifest>, Option<Rejected>) {
        let cached = self.load(now, keys);
        match manifest::verify(body, sig, now, cached.as_ref().map(|m| m.issued_at), keys) {
            Ok(fresh) => {
                // A full disk must not turn a good manifest into no decision.
                let _ = self.save(body, sig);
                (Some(fresh), None)
            }
            Err(why) => (cached, Some(why)),
        }
    }

    /// Store a manifest that already verified.
    pub fn save(&self, body: &[u8], sig: &[u8]) -> io::Result<()> {
        if sig.contains(&b'\n') {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "signature spans lines",
            ));
        }
        let mut bytes = Vec::with_capacity(sig.len() + 1 + body.len());
        bytes.extend_from_slice(sig);
        bytes.push(b'\n');
        bytes.extend_from_slice(body);
        write_atomic(&self.dir, CACHE_FILE, &bytes)
    }

    // --- `426` mark ---------------------------------------------------------

    /// Record `426 update_required` for the version that got it.
    pub fn save_server_lock(&self, lock: &ServerLock) -> io::Result<()> {
        let json = serde_json::to_vec_pretty(lock).map_err(io::Error::other)?;
        write_atomic(&self.dir, SERVER_LOCK_FILE, &json)
    }

    /// The lock that applies to `current` at `now`, if any. A mark left by
    /// another version (the user has since updated) or past its 24 hours is
    /// ignored, so a stale mark never outlives its reason.
    pub fn server_lock(&self, current: &str, now: i64) -> Option<Gate> {
        let bytes = read_capped(&self.dir.join(SERVER_LOCK_FILE), MAX_SERVER_LOCK_BYTES)?;
        let lock: ServerLock = serde_json::from_slice(&bytes).ok()?;
        lock.applies(current, now).then(|| Gate::Locked {
            source: LockSource::Server,
            latest: lock.latest.clone(),
            url: lock.url.clone(),
            behind: 1,
        })
    }

    pub fn clear_server_lock(&self) -> io::Result<()> {
        match fs::remove_file(self.dir.join(SERVER_LOCK_FILE)) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            other => other,
        }
    }
}

/// `server-lock.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerLock {
    /// The version that was refused, as users see it (`26.11.1901`).
    pub version: String,
    #[serde(default)]
    pub latest: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    pub expires_at: i64,
}

impl ServerLock {
    /// A `426` for `current_semver`, received at `now`.
    pub fn new(
        current_semver: &str,
        latest: Option<String>,
        url: Option<String>,
        now: i64,
    ) -> Self {
        Self {
            version: display(current_semver),
            latest,
            url,
            expires_at: now.saturating_add(SERVER_LOCK_SECS),
        }
    }

    pub fn applies(&self, current_semver: &str, now: i64) -> bool {
        self.version == display(current_semver)
            && now < self.expires_at
            // A mark claiming more than 24 hours was not written by us.
            && self.expires_at.saturating_sub(now) <= SERVER_LOCK_SECS
    }
}

fn display(semver: &str) -> String {
    AppVersion::from_semver(semver)
        .map(AppVersion::display)
        .unwrap_or_else(|| semver.trim().to_string())
}

fn read_capped(path: &Path, limit: u64) -> Option<Vec<u8>> {
    let file = fs::File::open(path).ok()?;
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= limit).then_some(bytes)
}

fn write_atomic(dir: &Path, name: &str, bytes: &[u8]) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let tmp = dir.join(format!("{name}.tmp"));
    {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    fs::rename(&tmp, dir.join(name))
}

#[cfg(test)]
mod tests {
    use super::super::manifest::tests::{body, sign, test_keys, DAY, T0};
    use super::*;

    fn temp_store(tag: &str) -> Store {
        let dir = std::env::temp_dir().join(format!(
            "cwico-integrity-{tag}-{}-{}",
            std::process::id(),
            T0
        ));
        let _ = fs::remove_dir_all(&dir);
        Store::new(dir)
    }

    #[test]
    fn verified_download_is_cached_and_reverified_on_load() {
        let store = temp_store("cache");
        let keys = test_keys();
        let b = body(T0, T0 + 7 * DAY, "{}");
        let (m, why) = store.accept(&b, &sign(&b), T0 + 1, &keys);
        assert_eq!(m.unwrap().issued_at, T0);
        assert!(why.is_none());
        assert_eq!(store.load(T0 + 2, &keys).unwrap().issued_at, T0);
        // Expired by the time it is read again: not used.
        assert!(store.load(T0 + 7 * DAY, &keys).is_none());
        let _ = fs::remove_dir_all(store.dir());
    }

    #[test]
    fn edited_cache_is_not_used() {
        let store = temp_store("edited");
        let keys = test_keys();
        let b = body(T0, T0 + DAY, "{}");
        store.save(&b, &sign(&b)).unwrap();
        let path = store.dir().join(CACHE_FILE);
        let mut bytes = fs::read(&path).unwrap();
        let last = bytes.len() - 2;
        bytes[last] = b'9';
        fs::write(&path, bytes).unwrap();
        assert!(store.load(T0 + 1, &keys).is_none());
        fs::write(&path, b"no newline").unwrap();
        assert!(store.load(T0 + 1, &keys).is_none());
        fs::write(
            &path,
            vec![b'x'; MAX_SIGNATURE_BYTES + MAX_MANIFEST_BYTES + 2],
        )
        .unwrap();
        assert!(store.load_raw().is_none());
        let _ = fs::remove_dir_all(store.dir());
    }

    #[test]
    fn replayed_download_falls_back_to_the_newer_cache() {
        let store = temp_store("replay");
        let keys = test_keys();
        let newer = body(T0, T0 + 7 * DAY, r#"{"a":{}}"#);
        store.save(&newer, &sign(&newer)).unwrap();
        let older = body(T0 - DAY, T0 + 6 * DAY, "{}");
        let (m, why) = store.accept(&older, &sign(&older), T0 + 1, &keys);
        assert_eq!(why, Some(Rejected::Replayed));
        assert!(m.unwrap().products.contains_key("a"));
        // The cache still holds the newer one.
        assert_eq!(store.load(T0 + 1, &keys).unwrap().issued_at, T0);
        let _ = fs::remove_dir_all(store.dir());
    }

    #[test]
    fn bad_download_without_cache_gives_no_manifest() {
        let store = temp_store("nocache");
        let b = body(T0, T0 + DAY, "{}");
        let (m, why) = store.accept(&b, &sign(b"other"), T0 + 1, &test_keys());
        assert!(m.is_none());
        assert_eq!(why, Some(Rejected::BadSignature));
        assert!(!store.dir().join(CACHE_FILE).exists());
    }

    #[test]
    fn signature_with_newline_is_not_stored() {
        let store = temp_store("nl");
        assert!(store.save(b"{}", b"a\nb").is_err());
    }

    #[test]
    fn server_lock_applies_to_the_refused_version_for_24_hours() {
        let store = temp_store("lock");
        assert!(store.server_lock("26.11.1901", T0).is_none());
        let lock = ServerLock::new(
            "26.11.1901",
            Some("26.12.0101".into()),
            Some("https://github.com/tsumind-org/tsucwico/releases/latest".into()),
            T0,
        );
        store.save_server_lock(&lock).unwrap();
        assert_eq!(
            store.server_lock("26.11.1901", T0 + 1),
            Some(Gate::Locked {
                source: LockSource::Server,
                latest: Some("26.12.0101".into()),
                url: Some("https://github.com/tsumind-org/tsucwico/releases/latest".into()),
                behind: 1,
            })
        );
        // Updated since: the mark is about another version.
        assert!(store.server_lock("26.12.101", T0 + 1).is_none());
        // 24 hours later the server is asked again.
        assert!(store
            .server_lock("26.11.1901", T0 + SERVER_LOCK_SECS)
            .is_none());
        store.clear_server_lock().unwrap();
        store.clear_server_lock().unwrap();
        assert!(store.server_lock("26.11.1901", T0 + 1).is_none());
        let _ = fs::remove_dir_all(store.dir());
    }

    #[test]
    fn server_lock_display_form_matches_semver() {
        let lock = ServerLock::new("26.12.301", None, None, T0);
        assert_eq!(lock.version, "26.12.0301");
        assert!(lock.applies("26.12.301", T0));
    }

    #[test]
    fn forged_or_garbled_server_lock_is_ignored() {
        let store = temp_store("forged");
        fs::create_dir_all(store.dir()).unwrap();
        let path = store.dir().join(SERVER_LOCK_FILE);
        let far = format!(
            r#"{{"version":"26.11.1901","expires_at":{}}}"#,
            T0 + 365 * DAY
        );
        fs::write(&path, far).unwrap();
        assert!(store.server_lock("26.11.1901", T0).is_none());
        fs::write(&path, b"{").unwrap();
        assert!(store.server_lock("26.11.1901", T0).is_none());
        fs::write(&path, vec![b' '; 8 * 1024]).unwrap();
        assert!(store.server_lock("26.11.1901", T0).is_none());
        let _ = fs::remove_dir_all(store.dir());
    }
}
