//! "Xuất dữ liệu" (APP_INTEGRITY I6, LOCAL_SYNC 9, ADR-0003 mục 10).
//!
//! A locked or unofficial build must still let the user take their data
//! with them. What Cwico keeps that a user would miss on another machine:
//! the backup folder (`.reg` exports, restore scripts, transaction logs) and
//! a few display settings. The package is a plain zip (`.tsubak`) with a
//! `manifest.json` listing every file and its SHA-256, so the receiving side
//! can tell a damaged copy from a good one.
//!
//! What never goes in: the refresh token (Credential Manager), `account.json`
//! (installation id + entitlement JWS - device-bound), anything that looks
//! like a token or key, and half-written `.tmp` files. The data is D1, so the
//! package is not encrypted (LOCAL_SYNC 9 requires that from D2).
//!
//! Pure file I/O, no UI: the Tauri shell picks the destination with a native
//! save dialog and calls [`export_to_path`]; the CLI can do the same later.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read, Seek, Write};
use std::path::{Path, PathBuf};

/// File extension of the package (without the dot).
pub const EXTENSION: &str = "tsubak";
/// `manifest.json` `format` value.
pub const FORMAT: &str = "tsucwico-export";
/// `manifest.json` `version` value.
pub const FORMAT_VERSION: u32 = 1;
/// Folder inside the zip that holds the backup folder's files.
pub const BACKUPS_PREFIX: &str = "backups/";
pub const SETTINGS_FILE: &str = "settings.json";
pub const MANIFEST_FILE: &str = "manifest.json";

/// Page sizes the UI offers (DATA_TABLE); anything else is dropped.
const PAGE_SIZES: &[u32] = &[10, 20, 50, 100, 200];
/// At most this many remembered page sizes are exported.
const MAX_PAGE_SIZES: usize = 32;
/// Refuse to walk deeper than this (a junction loop would otherwise recurse).
const MAX_DEPTH: usize = 16;

/// Display settings, sent by the web view (they live in its storage).
///
/// Treated as untrusted input: unknown values are dropped by
/// [`Settings::sanitized`], so the package never carries free text from the
/// web view.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// List id → rows per page.
    #[serde(default)]
    pub page_sizes: BTreeMap<String, u32>,
}

impl Settings {
    /// Keeps only values the app itself would write.
    pub fn sanitized(&self) -> Self {
        let pick = |v: &Option<String>, allowed: &[&str]| {
            v.as_deref()
                .filter(|v| allowed.contains(v))
                .map(str::to_string)
        };
        Self {
            theme: pick(&self.theme, &["light", "dark", "system"]),
            language: pick(&self.language, &["system", "vi", "en"]),
            page_sizes: self
                .page_sizes
                .iter()
                .filter(|(k, v)| is_list_id(k) && PAGE_SIZES.contains(v))
                .take(MAX_PAGE_SIZES)
                .map(|(k, v)| (k.clone(), *v))
                .collect(),
        }
    }
}

fn is_list_id(id: &str) -> bool {
    (1..=48).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

/// One entry of `manifest.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEntry {
    pub path: String,
    pub size: u64,
    pub sha256: String,
}

/// `manifest.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportManifest {
    pub format: String,
    pub version: u32,
    pub product: String,
    pub app_version: String,
    /// RFC 3339, UTC.
    pub created_at: String,
    pub files: Vec<FileEntry>,
}

/// What was written, for the UI's confirmation line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportSummary {
    pub files: usize,
    pub bytes: u64,
}

/// `true` for files that must never leave the device, whatever folder they
/// turn up in.
pub fn is_excluded(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower == "account.json"
        || lower.ends_with(".tmp")
        || lower.ends_with(".key")
        || lower.ends_with(".pem")
        || lower.contains("token")
        || lower.contains("secret")
        || lower == ".env"
        || lower.ends_with(".env")
}

/// Regular files under `dir` (recursively), relative paths with `/`, sorted.
/// Symlinks and excluded names are skipped; a missing folder yields nothing.
pub fn collect_backup_files(dir: &Path) -> io::Result<Vec<(String, PathBuf)>> {
    let mut out = Vec::new();
    if fs::symlink_metadata(dir)
        .map(|m| m.is_dir())
        .unwrap_or(false)
    {
        walk(dir, "", 0, &mut out)?;
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}

fn walk(
    dir: &Path,
    prefix: &str,
    depth: usize,
    out: &mut Vec<(String, PathBuf)>,
) -> io::Result<()> {
    if depth > MAX_DEPTH {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let Some(name) = entry.file_name().to_str().map(str::to_string) else {
            continue; // not valid Unicode: cannot be named in the zip faithfully
        };
        if is_excluded(&name) {
            continue;
        }
        let meta = fs::symlink_metadata(entry.path())?;
        let rel = format!("{prefix}{name}");
        if meta.is_dir() {
            walk(&entry.path(), &format!("{rel}/"), depth + 1, out)?;
        } else if meta.is_file() {
            out.push((rel, entry.path()));
        }
    }
    Ok(())
}

/// Writes the package to `out`.
pub fn write_archive<W: Write + Seek>(
    out: W,
    backup_dir: &Path,
    settings: &Settings,
    app_version: &str,
    now: time::OffsetDateTime,
) -> io::Result<ExportSummary> {
    use zip::write::SimpleFileOptions;
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored)
        .unix_permissions(0o644);
    let mut zip = zip::ZipWriter::new(out);
    let mut files = Vec::new();
    let mut bytes = 0u64;

    for (rel, path) in collect_backup_files(backup_dir)? {
        let name = format!("{BACKUPS_PREFIX}{rel}");
        zip.start_file(name.as_str(), options)
            .map_err(io::Error::other)?;
        let mut hasher = Sha256::new();
        let mut size = 0u64;
        let mut file = fs::File::open(&path)?;
        let mut buf = [0u8; 64 * 1024];
        loop {
            let n = file.read(&mut buf)?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
            zip.write_all(&buf[..n])?;
            size += n as u64;
        }
        bytes += size;
        files.push(FileEntry {
            path: name,
            size,
            sha256: hex(&hasher.finalize()),
        });
    }

    let settings_json =
        serde_json::to_vec_pretty(&settings.sanitized()).map_err(io::Error::other)?;
    zip.start_file(SETTINGS_FILE, options)
        .map_err(io::Error::other)?;
    zip.write_all(&settings_json)?;
    bytes += settings_json.len() as u64;
    files.push(FileEntry {
        path: SETTINGS_FILE.into(),
        size: settings_json.len() as u64,
        sha256: hex(&Sha256::digest(&settings_json)),
    });

    let manifest = ExportManifest {
        format: FORMAT.into(),
        version: FORMAT_VERSION,
        product: crate::version::PRODUCT.into(),
        app_version: app_version.into(),
        created_at: now
            .format(&time::format_description::well_known::Rfc3339)
            .map_err(io::Error::other)?,
        files,
    };
    let manifest_json = serde_json::to_vec_pretty(&manifest).map_err(io::Error::other)?;
    zip.start_file(MANIFEST_FILE, options)
        .map_err(io::Error::other)?;
    zip.write_all(&manifest_json)?;

    zip.finish().map_err(io::Error::other)?;
    Ok(ExportSummary {
        files: manifest.files.len(),
        bytes,
    })
}

/// Writes the package to `dest` through a temporary file in the same folder,
/// so a failure never leaves a truncated `.tsubak` behind.
pub fn export_to_path(
    dest: &Path,
    backup_dir: &Path,
    settings: &Settings,
    app_version: &str,
    now: time::OffsetDateTime,
) -> io::Result<ExportSummary> {
    let file_name = dest
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no file name"))?;
    let tmp = dest.with_file_name(format!("{}.partial", file_name.to_string_lossy()));
    let result = (|| {
        let file = fs::File::create(&tmp)?;
        let summary = write_archive(
            io::BufWriter::new(&file),
            backup_dir,
            settings,
            app_version,
            now,
        )?;
        file.sync_all()?;
        Ok(summary)
    })();
    match result {
        Ok(summary) => {
            fs::rename(&tmp, dest)?;
            Ok(summary)
        }
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            Err(e)
        }
    }
}

/// Suggested file name: `tsucwico-YYYYMMDD-HHMM.tsubak`.
pub fn default_file_name(now: time::OffsetDateTime) -> String {
    format!(
        "{}-{:04}{:02}{:02}-{:02}{:02}.{EXTENSION}",
        crate::version::PRODUCT,
        now.year(),
        u8::from(now.month()),
        now.day(),
        now.hour(),
        now.minute()
    )
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cwico-export-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn now() -> time::OffsetDateTime {
        time::macros::datetime!(2026-12-01 13:05 UTC)
    }

    /// A backup folder with real data next to things that must stay behind.
    fn sample_backup_dir(tag: &str) -> PathBuf {
        let dir = temp_dir(tag);
        fs::write(
            dir.join("20261201-1300-HKLM-Foo.reg"),
            b"Windows Registry Editor 5.00\r\n",
        )
        .unwrap();
        fs::create_dir_all(dir.join("runs/20261201-1300")).unwrap();
        fs::write(
            dir.join("runs/20261201-1300/transaction.json"),
            br#"{"steps":[]}"#,
        )
        .unwrap();
        fs::write(
            dir.join("runs/20261201-1300/restore.ps1"),
            b"reg import x.reg",
        )
        .unwrap();
        // Must never be exported:
        fs::write(dir.join("account.json"), br#"{"jws":"eyJ..."}"#).unwrap();
        fs::write(dir.join("refresh-token"), b"test-token-not-real").unwrap();
        fs::write(dir.join("runs/half.reg.tmp"), b"partial").unwrap();
        fs::write(dir.join("updater.key"), b"test-key-not-real").unwrap();
        fs::write(dir.join(".env"), b"X=test-secret-not-real").unwrap();
        dir
    }

    fn read_zip(bytes: Vec<u8>) -> BTreeMap<String, Vec<u8>> {
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut out = BTreeMap::new();
        for i in 0..zip.len() {
            let mut f = zip.by_index(i).unwrap();
            let mut data = Vec::new();
            f.read_to_end(&mut data).unwrap();
            out.insert(f.name().unwrap().to_string(), data);
        }
        out
    }

    #[test]
    fn package_holds_backups_settings_and_a_matching_manifest() {
        let dir = sample_backup_dir("content");
        let settings = Settings {
            theme: Some("dark".into()),
            language: Some("vi".into()),
            page_sizes: [("items".to_string(), 50)].into(),
        };
        let mut out = Cursor::new(Vec::new());
        let summary = write_archive(&mut out, &dir, &settings, "26.12.101", now()).unwrap();
        let entries = read_zip(out.into_inner());

        let names: Vec<&str> = entries.keys().map(String::as_str).collect();
        assert_eq!(
            names,
            [
                "backups/20261201-1300-HKLM-Foo.reg",
                "backups/runs/20261201-1300/restore.ps1",
                "backups/runs/20261201-1300/transaction.json",
                "manifest.json",
                "settings.json",
            ]
        );
        assert_eq!(summary.files, 4);

        let manifest: ExportManifest = serde_json::from_slice(&entries["manifest.json"]).unwrap();
        assert_eq!(manifest.format, FORMAT);
        assert_eq!(manifest.version, 1);
        assert_eq!(manifest.product, "tsucwico");
        assert_eq!(manifest.created_at, "2026-12-01T13:05:00Z");
        assert_eq!(manifest.files.len(), 4);
        for f in &manifest.files {
            let data = &entries[&f.path];
            assert_eq!(f.size, data.len() as u64, "{}", f.path);
            assert_eq!(f.sha256, hex(&Sha256::digest(data)), "{}", f.path);
        }

        let s: Settings = serde_json::from_slice(&entries["settings.json"]).unwrap();
        assert_eq!(s, settings);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn package_never_contains_tokens_account_or_key_material() {
        let dir = sample_backup_dir("secrets");
        let mut out = Cursor::new(Vec::new());
        write_archive(&mut out, &dir, &Settings::default(), "26.12.101", now()).unwrap();
        let entries = read_zip(out.into_inner());
        for (name, data) in &entries {
            let lower = name.to_ascii_lowercase();
            assert!(!lower.contains("account.json"), "{name}");
            assert!(
                !lower.contains("token") && !lower.ends_with(".key"),
                "{name}"
            );
            assert!(
                !lower.ends_with(".tmp") && !lower.ends_with(".env"),
                "{name}"
            );
            let text = String::from_utf8_lossy(data);
            assert!(!text.contains("not-real"), "{name} carries a secret");
            assert!(!text.contains("eyJ"), "{name} carries a JWS");
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn settings_from_the_web_view_are_sanitized() {
        let dirty = Settings {
            theme: Some("<script>".into()),
            language: Some("fr".into()),
            page_sizes: [
                ("items".to_string(), 20),
                ("bad id!".to_string(), 20),
                ("tweaks".to_string(), 7),
            ]
            .into(),
        };
        let clean = dirty.sanitized();
        assert_eq!(clean.theme, None);
        assert_eq!(clean.language, None);
        assert_eq!(clean.page_sizes, [("items".to_string(), 20)].into());
    }

    #[test]
    fn missing_backup_folder_still_exports_settings() {
        let dir = std::env::temp_dir().join("cwico-export-does-not-exist-9f2c");
        let mut out = Cursor::new(Vec::new());
        let summary =
            write_archive(&mut out, &dir, &Settings::default(), "26.12.101", now()).unwrap();
        assert_eq!(summary.files, 1);
        let entries = read_zip(out.into_inner());
        assert_eq!(entries.len(), 2);
    }

    #[test]
    fn export_to_path_is_atomic_and_leaves_no_partial_file() {
        let src = sample_backup_dir("atomic-src");
        let dst = temp_dir("atomic-dst");
        let dest = dst.join(default_file_name(now()));
        assert_eq!(dest.file_name().unwrap(), "tsucwico-20261201-1305.tsubak");
        export_to_path(&dest, &src, &Settings::default(), "26.12.101", now()).unwrap();
        assert!(dest.is_file());
        let left: Vec<_> = fs::read_dir(&dst)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(left.len(), 1, "{left:?}");
        // An unwritable destination fails cleanly.
        let bad = dst.join("no-such-folder").join("x.tsubak");
        assert!(export_to_path(&bad, &src, &Settings::default(), "26.12.101", now()).is_err());
        let _ = fs::remove_dir_all(&src);
        let _ = fs::remove_dir_all(&dst);
    }
}
