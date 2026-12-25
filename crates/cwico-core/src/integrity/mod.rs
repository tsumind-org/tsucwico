//! App integrity: the version gate of APP_INTEGRITY 2 (docs/adr/0003).
//!
//! Pure decisions, no network: the app (INT1-2) downloads the manifest and
//! talks to tsudev.com, the CLI (INT1-4) only reads what the app cached. Both
//! come here to decide whether this build is locked.
//!
//! The rule that shapes everything: a network failure, a broken manifest or a
//! version this module cannot read NEVER locks the user out. Only a manifest
//! that passed the signature check, or a `426` from the server, does.

pub mod keys;
pub mod manifest;
pub mod store;

pub use manifest::{verify, ChannelEntry, Manifest, ProductEntry, Rejected};

use crate::version::{Release, PRODUCT};
use std::cmp::Ordering;

/// The manifest and its detached signature. One place, so moving to
/// tsumind.com (TM7 B9) is one line - but only once that host serves them.
pub const MANIFEST_URL: &str = "https://tsudev.com/.well-known/tsudev/versions.json";
pub const SIGNATURE_URL: &str = "https://tsudev.com/.well-known/tsudev/versions.json.sig";

/// Name of the header every call to tsudev.com carries (APP_INTEGRITY 2.1).
pub const APP_HEADER: &str = "X-Tsu-App";

/// Where this copy gets its updates from (ADR-0003 mục 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Channel {
    /// GitHub Releases: the NSIS installer, winget (same installer) and the
    /// in-app updater, which all update from GitHub.
    Github,
    /// `scoop install tsumind/tsucwico`: Scoop updates it, not the app.
    Scoop,
}

impl Channel {
    pub fn as_str(self) -> &'static str {
        match self {
            Channel::Github => "github",
            Channel::Scoop => "scoop",
        }
    }

    /// Channel of the executable at `path`. Scoop installs (per user or
    /// `--global`) live under `...\scoop\apps\tsucwico\`; anything else is
    /// GitHub. Plain string work, so it is testable on any host.
    pub fn from_exe_path(path: &str) -> Self {
        let normalised = path.replace('/', "\\").to_ascii_lowercase();
        if normalised.contains(&format!("\\scoop\\apps\\{PRODUCT}\\")) {
            Channel::Scoop
        } else {
            Channel::Github
        }
    }
}

/// A version this module can compare: a release plus, for test builds, a
/// pre-release number. A pre-release is OLDER than the release of the same
/// number (VERSIONING mục 2: `26.11.2501-beta.1` < `26.11.2501`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppVersion {
    pub release: Release,
    /// `None` for a release; `Some(n)` for `-beta.n`, `-rc.n` and the like.
    pub pre: Option<u32>,
}

impl AppVersion {
    /// The version a build carries (`crate::VERSION`): Cargo semver, with an
    /// optional pre-release suffix. `None` for a self-built copy whose version
    /// is not in the scheme - the gate then does not apply (ADR-0003 mục 6).
    pub fn from_semver(semver: &str) -> Option<Self> {
        let (base, pre) = match semver.trim().split_once('-') {
            Some((base, pre)) => (base, Some(pre_number(pre)?)),
            None => (semver.trim(), None),
        };
        Some(Self {
            release: Release::parse_semver(base).ok()?,
            pre,
        })
    }

    /// A manifest `latest`: always an official `YY.M.DDNN` (the server refuses
    /// anything else), so a suffix means "not for us" and yields `None`.
    pub fn from_manifest(latest: &str) -> Option<Self> {
        let latest = latest.trim();
        if latest.is_empty()
            || latest.contains('-')
            || latest.starts_with(|c: char| !c.is_ascii_digit())
        {
            return None;
        }
        Some(Self {
            release: Release::parse_name(latest).ok()?,
            pre: None,
        })
    }

    /// `26.11.1901`, `26.11.2501-beta.1`.
    pub fn display(self) -> String {
        match self.pre {
            None => self.release.display(),
            Some(n) => format!("{}-beta.{n}", self.release.display()),
        }
    }
}

fn pre_number(pre: &str) -> Option<u32> {
    let digits = pre.rsplit('.').next().unwrap_or(pre);
    if pre.is_empty() || !pre.is_ascii() {
        return None;
    }
    // `beta` alone counts as the first test build.
    Some(digits.parse().unwrap_or(0))
}

impl Ord for AppVersion {
    fn cmp(&self, other: &Self) -> Ordering {
        self.release
            .cmp(&other.release)
            .then_with(|| match (self.pre, other.pre) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => a.cmp(&b),
            })
    }
}

impl PartialOrd for AppVersion {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// What made the gate close.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockSource {
    /// The signed manifest lists a newer version on our channel.
    Manifest,
    /// tsudev.com answered `426 update_required`.
    Server,
}

/// Outcome of the gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gate {
    /// Latest on our channel, or the manifest says nothing about us.
    Open,
    /// A newer version exists: lock the app (APP_INTEGRITY I2).
    Locked {
        source: LockSource,
        latest: Option<String>,
        url: Option<String>,
        /// How many published versions are newer than this build, at least 1.
        behind: u32,
    },
    /// This build's version is not in the scheme (a self-built copy).
    NotApplicable,
}

impl Gate {
    pub fn is_locked(&self) -> bool {
        matches!(self, Gate::Locked { .. })
    }
}

/// Channel firewall: compare only with `latest` of OUR product on OUR channel.
/// A missing product or channel, or a `latest` that is not a release, is no
/// reason to lock.
pub fn decide(manifest: &Manifest, product: &str, channel: Channel, current: &str) -> Gate {
    let Some(current) = AppVersion::from_semver(current) else {
        return Gate::NotApplicable;
    };
    let Some(entry) = manifest.channel(product, channel.as_str()) else {
        return Gate::Open;
    };
    match entry.latest.as_deref().and_then(AppVersion::from_manifest) {
        Some(latest) if latest > current => Gate::Locked {
            source: LockSource::Manifest,
            latest: Some(latest.display()),
            url: entry.url.clone(),
            behind: count_behind(&entry.recent, latest, current),
        },
        _ => Gate::Open,
    }
}

const MAX_RECENT: usize = 10;

/// Versions of `recent` newer than `current`. A list that is missing, too
/// long, out of order or does not start with `latest` is not trusted: 1.
fn count_behind(recent: &[String], latest: AppVersion, current: AppVersion) -> u32 {
    let parsed: Option<Vec<AppVersion>> = recent
        .iter()
        .map(|v| AppVersion::from_manifest(v))
        .collect();
    match parsed {
        Some(list)
            if list.len() <= MAX_RECENT
                && list.first() == Some(&latest)
                && list.windows(2).all(|w| w[0] > w[1]) =>
        {
            let newer = list.iter().filter(|v| **v > current).count();
            u32::try_from(newer).unwrap_or(1).max(1)
        }
        _ => 1,
    }
}

/// The "out of date" badge (APP_INTEGRITY 2.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeLevel {
    /// Exactly one version behind.
    Warning,
    /// Two or more versions behind.
    Critical,
}

impl BadgeLevel {
    pub fn for_behind(behind: u32) -> Option<Self> {
        match behind {
            0 => None,
            1 => Some(Self::Warning),
            _ => Some(Self::Critical),
        }
    }

    /// Accessible label (APP_INTEGRITY 2.6, verbatim).
    pub fn label_vi(self) -> &'static str {
        match self {
            Self::Warning => "Có phiên bản mới - cần cập nhật",
            Self::Critical => "Đã cũ nhiều phiên bản - cần cập nhật ngay",
        }
    }
}

/// `X-Tsu-App: tsucwico/<YY.M.DDNN>/<channel>` for this build.
pub fn app_header_value(current_semver: &str, channel: Channel) -> String {
    let version = AppVersion::from_semver(current_semver)
        .map(AppVersion::display)
        .unwrap_or_else(|| current_semver.trim().to_string());
    format!("{PRODUCT}/{version}/{}", channel.as_str())
}

/// URL prefixes "Update now" may open (ADR-0003 mục 9). The web view never
/// hands a URL to Rust; Rust only opens a manifest/`426` URL that starts
/// with one of these.
pub const ALLOWED_UPDATE_URLS: &[&str] = &[
    "https://github.com/tsumind-org/tsucwico/",
    // TMNC-EXCEPTION: org renamed 30/11/2026; links signed before that still redirect.
    "https://github.com/tsudev-org/tsucwico/",
    "https://tsudev.com/",
    "https://cwico.tsudev.com/",
    "https://tsumind.com/",
    "https://cwico.tsumind.com/",
];

/// `url` if it is one "Update now" may open, after normalising it.
pub fn allowed_update_url(url: &str) -> Option<String> {
    let parsed = url::Url::parse(url.trim()).ok()?;
    if parsed.scheme() != "https"
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.port().is_some()
    {
        return None;
    }
    let normalised = parsed.as_str();
    ALLOWED_UPDATE_URLS
        .iter()
        .any(|prefix| normalised.starts_with(prefix))
        .then(|| normalised.to_string())
}

/// Unix seconds now.
pub fn now_unix() -> i64 {
    time::OffsetDateTime::now_utc().unix_timestamp()
}

// ---------------------------------------------------------------------------
// Offline gate: what the CLI decides with (ADR-0003 mục 11)
// ---------------------------------------------------------------------------

/// The command a Scoop user runs to update (ADR-0003 mục 9).
pub fn scoop_command() -> String {
    format!("scoop update {PRODUCT}")
}

/// Exit code of `cwico` when a write command is refused because this build
/// is locked. 0, 1 and 2 are taken (success, failure, nothing selected), so a
/// script can tell "update first" apart from every other outcome.
pub const CLI_EXIT_UPDATE_REQUIRED: u8 = 3;

/// The gate from what is already on disk, with no network: a `426` mark that
/// applies to `current`, else the cached manifest verified again with `keys`
/// at `now`. Nothing cached, a stale or foreign mark, or a cache that fails
/// verification ⇒ [`Gate::Open`] - the CLI never locks on a guess.
pub fn offline_gate(
    store: &store::Store,
    keys: &[keys::PinnedKey],
    channel: Channel,
    current: &str,
    now: i64,
) -> Gate {
    if let Some(gate) = store.server_lock(current, now) {
        return gate;
    }
    match store.load(now, keys) {
        Some(manifest) => decide(&manifest, PRODUCT, channel, current),
        None => Gate::Open,
    }
}

/// Title of the lock (APP_INTEGRITY 2.2, verbatim).
pub const LOCK_TITLE_VI: &str = "Cần cập nhật ứng dụng";

/// Body of the lock (APP_INTEGRITY 2.2, verbatim). `latest` unknown (a `426`
/// that named no version) ⇒ "mới nhất" stands in for `{mới}`.
pub fn lock_body_vi(latest: Option<&str>, current_semver: &str) -> String {
    // `server-lock.json` is a plain file the user can edit: print only what
    // looks like a version, never control characters or ANSI escapes.
    let next = latest
        .filter(|l| {
            (1..=32).contains(&l.len())
                && l.chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
        })
        .unwrap_or("mới nhất");
    let current = AppVersion::from_semver(current_semver)
        .map(AppVersion::display)
        .unwrap_or_else(|| current_semver.trim().to_string());
    format!(
        "Đã có phiên bản {next}. Để bảo vệ an toàn cho bạn và hệ thống, phiên bản {current} \
         không còn được sử dụng. Vui lòng cập nhật lên phiên bản mới nhất."
    )
}

/// How to update this copy, as one line: the Scoop command, or a page to
/// open. The manifest may name a GitHub page, but a person is only ever shown a
/// TsuMIND one (ADR-0036), else [`crate::DOWNLOAD_URL`].
pub fn update_hint_vi(channel: Channel, gate: &Gate) -> String {
    if channel == Channel::Scoop {
        return format!("Cập nhật bằng lệnh: {}", scoop_command());
    }
    let url = match gate {
        Gate::Locked { url: Some(url), .. } => crate::external::allowed_external_url(url),
        _ => None,
    }
    .unwrap_or_else(|| crate::DOWNLOAD_URL.to_string());
    format!("Tải bản mới tại: {url}")
}

#[cfg(test)]
mod tests {
    use super::manifest::tests::{body, sign, test_keys, DAY, T0};
    use super::*;

    fn manifest(products: &str) -> Manifest {
        let b = body(T0, T0 + DAY, products);
        verify(&b, &sign(&b), T0 + 1, None, &test_keys()).unwrap()
    }

    fn cwico(channels: &str) -> Manifest {
        manifest(&format!(r#"{{"tsucwico":{{"channels":{channels}}}}}"#))
    }

    const GH: &str = r#"{"github":{"latest":"26.12.0101","url":"https://github.com/tsumind-org/tsucwico/releases/tag/v26.12.0101"}}"#;

    #[test]
    fn newer_version_on_our_channel_locks() {
        let gate = decide(&cwico(GH), PRODUCT, Channel::Github, "26.11.1901");
        assert_eq!(
            gate,
            Gate::Locked {
                source: LockSource::Manifest,
                latest: Some("26.12.0101".into()),
                url: Some(
                    "https://github.com/tsumind-org/tsucwico/releases/tag/v26.12.0101".into()
                ),
                behind: 1,
            }
        );
    }

    #[test]
    fn badge_counts_only_a_well_formed_recent_list() {
        let level = |recent: &str, current: &str| {
            let m = cwico(&format!(
                r#"{{"github":{{"latest":"26.12.0101"{recent}}}}}"#
            ));
            match decide(&m, PRODUCT, Channel::Github, current) {
                Gate::Locked { behind, .. } => BadgeLevel::for_behind(behind),
                _ => BadgeLevel::for_behind(0),
            }
        };
        let two = r#","recent":["26.12.0101","26.11.2501","26.11.1901"]"#;
        assert_eq!(level(two, "26.12.101"), None);
        assert_eq!(level(two, "26.11.2501"), Some(BadgeLevel::Warning));
        assert_eq!(level(two, "26.11.1901"), Some(BadgeLevel::Critical));
        for odd in [
            "",
            r#","recent":[]"#,
            r#","recent":"26.12.0101""#,
            r#","recent":["26.12.0101",7]"#,
            r#","recent":["26.11.2501","26.12.0101"]"#,
            r#","recent":["26.12.0101","26.11.2501","26.11.2501"]"#,
        ] {
            assert_eq!(level(odd, "26.11.1901"), Some(BadgeLevel::Warning), "{odd}");
        }
    }

    #[test]
    fn same_or_older_version_does_not_lock() {
        let m = cwico(GH);
        assert_eq!(
            decide(&m, PRODUCT, Channel::Github, "26.12.101"),
            Gate::Open
        );
        assert_eq!(
            decide(&m, PRODUCT, Channel::Github, "26.12.102"),
            Gate::Open
        );
        assert_eq!(decide(&m, PRODUCT, Channel::Github, "27.1.101"), Gate::Open);
    }

    #[test]
    fn newer_version_on_another_channel_does_not_lock() {
        let m = cwico(r#"{"scoop":{"latest":"26.12.0101"},"play":{"latest":"27.1.0101"}}"#);
        assert_eq!(
            decide(&m, PRODUCT, Channel::Github, "26.11.1901"),
            Gate::Open
        );
        assert!(decide(&m, PRODUCT, Channel::Scoop, "26.11.1901").is_locked());
    }

    #[test]
    fn missing_product_or_channel_does_not_lock() {
        let m = manifest(r#"{"tsudisk":{"channels":{"github":{"latest":"27.1.0101"}}}}"#);
        assert_eq!(
            decide(&m, PRODUCT, Channel::Github, "26.11.1901"),
            Gate::Open
        );
        assert_eq!(
            decide(&manifest("{}"), PRODUCT, Channel::Github, "26.11.1901"),
            Gate::Open
        );
        let m = manifest(r#"{"tsucwico":{}}"#);
        assert_eq!(
            decide(&m, PRODUCT, Channel::Github, "26.11.1901"),
            Gate::Open
        );
    }

    #[test]
    fn unreadable_latest_does_not_lock() {
        for latest in [
            "",
            "latest",
            "v27.1.0101",
            "27.1.0101-beta.1",
            "27.13.0101",
            "27.1.0100",
        ] {
            let m = cwico(&format!(r#"{{"github":{{"latest":"{latest}"}}}}"#));
            assert_eq!(
                decide(&m, PRODUCT, Channel::Github, "26.11.1901"),
                Gate::Open,
                "{latest}"
            );
        }
        let m = cwico(r#"{"github":{"url":"https://github.com/tsumind-org/tsucwico/"}}"#);
        assert_eq!(
            decide(&m, PRODUCT, Channel::Github, "26.11.1901"),
            Gate::Open
        );
    }

    #[test]
    fn self_built_version_is_not_gated() {
        for current in ["0.1.0", "1.2", "dev", "", "26.11.1900"] {
            assert_eq!(
                decide(&cwico(GH), PRODUCT, Channel::Github, current),
                Gate::NotApplicable,
                "{current}"
            );
        }
    }

    #[test]
    fn test_build_is_older_than_the_release_of_the_same_number() {
        let m = cwico(r#"{"github":{"latest":"26.11.2501"}}"#);
        assert!(decide(&m, PRODUCT, Channel::Github, "26.11.2501-beta.1").is_locked());
        assert!(decide(&m, PRODUCT, Channel::Github, "26.11.2501-rc.3").is_locked());
        assert_eq!(
            decide(&m, PRODUCT, Channel::Github, "26.11.2502-beta.1"),
            Gate::Open
        );
        assert_eq!(
            decide(&m, PRODUCT, Channel::Github, "26.11.2501"),
            Gate::Open
        );
    }

    #[test]
    fn version_ordering() {
        let v = |s| AppVersion::from_semver(s).unwrap();
        assert!(v("26.11.2501-beta.1") < v("26.11.2501-beta.2"));
        assert!(v("26.11.2501-beta.2") < v("26.11.2501"));
        assert!(v("26.11.2501") < v("26.11.2502-beta.1"));
        assert!(v("26.12.301") > v("26.11.3199"));
        assert_eq!(v("26.12.301").display(), "26.12.0301");
        assert_eq!(v("26.12.301-beta.2").display(), "26.12.0301-beta.2");
        assert!(AppVersion::from_semver("26.11.2501-").is_none());
    }

    #[test]
    fn production_manifest_of_14_12_2026_gates_by_product_and_channel() {
        let (b, s) = (
            include_bytes!("../../../../data/versions/versions-20261214.json").as_slice(),
            include_bytes!("../../../../data/versions/versions-20261214.json.sig").as_slice(),
        );
        let issued_at = 1_797_239_677;
        let m = verify(b, s, issued_at + 1, None, keys::PRODUCTION).unwrap();
        assert_eq!(m.issued_at, issued_at);
        // tsucwico is not listed yet: never locked.
        assert_eq!(
            decide(&m, PRODUCT, Channel::Github, "26.11.1901"),
            Gate::Open
        );
        // tsudisk 26.12.1101 is the latest on github, 26.11.2702 on scoop.
        assert!(decide(&m, "tsudisk", Channel::Github, "26.11.2701").is_locked());
        assert_eq!(
            decide(&m, "tsudisk", Channel::Scoop, "26.11.2702"),
            Gate::Open
        );
    }

    #[test]
    fn channel_from_exe_path() {
        for (path, channel) in [
            (
                r"C:\Users\a\scoop\apps\tsucwico\current\cwico.exe",
                Channel::Scoop,
            ),
            (
                r"C:\Users\a\scoop\apps\tsucwico\26.11.1901\cwico-app.exe",
                Channel::Scoop,
            ),
            (
                r"C:\ProgramData\scoop\apps\tsucwico\current\cwico.exe",
                Channel::Scoop,
            ),
            (r"D:\SCOOP\Apps\TsuCwico\current\cwico.exe", Channel::Scoop),
            (
                "C:/Users/a/scoop/apps/tsucwico/current/cwico.exe",
                Channel::Scoop,
            ),
            (r"C:\Program Files\Tsu Cwico\cwico-app.exe", Channel::Github),
            (
                r"C:\Users\a\AppData\Local\Tsu Cwico\cwico-app.exe",
                Channel::Github,
            ),
            (
                r"C:\Users\a\scoop\apps\tsucwico-other\current\cwico.exe",
                Channel::Github,
            ),
            (
                r"C:\Users\a\scoop\apps\tsufiles\current\x.exe",
                Channel::Github,
            ),
            ("", Channel::Github),
        ] {
            assert_eq!(Channel::from_exe_path(path), channel, "{path}");
        }
    }

    #[test]
    fn app_header() {
        assert_eq!(APP_HEADER, "X-Tsu-App");
        assert_eq!(
            app_header_value("26.11.1901", Channel::Github),
            "tsucwico/26.11.1901/github"
        );
        assert_eq!(
            app_header_value("26.12.301", Channel::Scoop),
            "tsucwico/26.12.0301/scoop"
        );
        assert_eq!(
            app_header_value("0.1.0", Channel::Github),
            "tsucwico/0.1.0/github"
        );
        let current = app_header_value(crate::VERSION, Channel::Github);
        assert!(current.starts_with("tsucwico/") && current.ends_with("/github"));
    }

    #[test]
    fn update_urls() {
        for ok in [
            "https://github.com/tsumind-org/tsucwico/releases/tag/v26.12.0101",
            "https://github.com/tsudev-org/tsucwico/releases/latest",
            "https://tsudev.com/tai-ve",
            "https://cwico.tsumind.com/download/",
            "https://GITHUB.com/tsumind-org/tsucwico/releases",
        ] {
            assert!(allowed_update_url(ok).is_some(), "{ok}");
        }
        for bad in [
            "http://github.com/tsumind-org/tsucwico/",
            "https://github.com/tsumind-org/tsucwico-evil/",
            "https://github.com/evil/tsucwico/",
            "https://github.com.evil.com/tsumind-org/tsucwico/",
            "https://tsudev.com.evil.com/",
            "https://evil.com/?https://tsudev.com/",
            "https://user@tsudev.com/",
            "https://tsudev.com:8443/",
            "file:///C:/Windows/System32/cmd.exe",
            "javascript:alert(1)",
            "ms-windows-store://pdp/?productid=x",
            "",
        ] {
            assert!(allowed_update_url(bad).is_none(), "{bad}");
        }
    }

    // --- Offline gate (CLI, ADR-0003 mục 11) ------------------------------

    fn temp_store(tag: &str) -> store::Store {
        let dir = std::env::temp_dir().join(format!(
            "cwico-offline-gate-{tag}-{}-{}",
            std::process::id(),
            T0
        ));
        let _ = std::fs::remove_dir_all(&dir);
        store::Store::new(dir)
    }

    #[test]
    fn offline_gate_is_open_with_nothing_cached() {
        let s = temp_store("empty");
        let gate = offline_gate(&s, &test_keys(), Channel::Github, "26.11.1901", T0);
        assert_eq!(gate, Gate::Open);
    }

    #[test]
    fn offline_gate_locks_on_a_verified_cache_naming_a_newer_version() {
        let s = temp_store("cache");
        let keys = test_keys();
        let b = body(
            T0,
            T0 + DAY,
            &format!(r#"{{"tsucwico":{{"channels":{GH}}}}}"#),
        );
        s.save(&b, &sign(&b)).unwrap();
        let gate = offline_gate(&s, &keys, Channel::Github, "26.11.1901", T0 + 1);
        assert!(gate.is_locked());
        // Other channel, current build, or a cache past its expiry: open.
        assert_eq!(
            offline_gate(&s, &keys, Channel::Scoop, "26.11.1901", T0 + 1),
            Gate::Open
        );
        assert_eq!(
            offline_gate(&s, &keys, Channel::Github, "26.12.101", T0 + 1),
            Gate::Open
        );
        assert_eq!(
            offline_gate(&s, &keys, Channel::Github, "26.11.1901", T0 + DAY),
            Gate::Open
        );
        // A cache that does not verify with the pinned keys never locks.
        assert_eq!(
            offline_gate(&s, &[], Channel::Github, "26.11.1901", T0 + 1),
            Gate::Open
        );
        let _ = std::fs::remove_dir_all(s.dir());
    }

    #[test]
    fn offline_gate_follows_a_426_mark_for_this_version_only() {
        let s = temp_store("mark");
        let lock = store::ServerLock::new("26.11.1901", Some("26.12.0101".into()), None, T0);
        s.save_server_lock(&lock).unwrap();
        let gate = offline_gate(&s, &test_keys(), Channel::Github, "26.11.1901", T0 + 1);
        assert_eq!(
            gate,
            Gate::Locked {
                source: LockSource::Server,
                latest: Some("26.12.0101".into()),
                url: None,
                behind: 1,
            }
        );
        // Updated since, or the 24 hours are over: the mark no longer counts.
        assert_eq!(
            offline_gate(&s, &test_keys(), Channel::Github, "26.12.101", T0 + 1),
            Gate::Open
        );
        assert_eq!(
            offline_gate(
                &s,
                &test_keys(),
                Channel::Github,
                "26.11.1901",
                T0 + store::SERVER_LOCK_SECS
            ),
            Gate::Open
        );
        let _ = std::fs::remove_dir_all(s.dir());
    }

    #[test]
    fn lock_text_is_verbatim() {
        assert_eq!(LOCK_TITLE_VI, "Cần cập nhật ứng dụng");
        assert_eq!(
            lock_body_vi(Some("26.12.0101"), "26.11.1901"),
            "Đã có phiên bản 26.12.0101. Để bảo vệ an toàn cho bạn và hệ thống, phiên bản 26.11.1901 \
             không còn được sử dụng. Vui lòng cập nhật lên phiên bản mới nhất."
        );
        assert!(lock_body_vi(None, "26.11.1901").starts_with("Đã có phiên bản mới nhất. "));
        assert!(lock_body_vi(Some(" "), "26.11.1901").starts_with("Đã có phiên bản mới nhất. "));
        let long = "a".repeat(33);
        for junk in ["\x1b[2J26.12.0101", "26.12\n0101", long.as_str()] {
            assert!(
                lock_body_vi(Some(junk), "26.11.1901").starts_with("Đã có phiên bản mới nhất. "),
                "{junk:?}"
            );
        }
    }

    #[test]
    fn update_hint_never_offers_an_unlisted_url() {
        let locked = |url: &str| Gate::Locked {
            source: LockSource::Manifest,
            latest: None,
            url: Some(url.into()),
            behind: 1,
        };
        let good = "https://tsumind.com/apps";
        assert_eq!(
            update_hint_vi(Channel::Github, &locked(good)),
            format!("Tải bản mới tại: {good}")
        );
        for unlisted in [
            "https://evil.example/x",
            "https://github.com/tsumind-org/tsucwico/releases/latest",
        ] {
            assert_eq!(
                update_hint_vi(Channel::Github, &locked(unlisted)),
                format!("Tải bản mới tại: {}", crate::DOWNLOAD_URL)
            );
        }
        assert_eq!(
            update_hint_vi(Channel::Scoop, &locked(good)),
            "Cập nhật bằng lệnh: scoop update tsucwico"
        );
    }

    #[test]
    fn cli_exit_code_is_its_own() {
        assert!(![0u8, 1, 2].contains(&CLI_EXIT_UPDATE_REQUIRED));
    }

    #[test]
    fn urls_are_fixed_https_on_tsudev() {
        assert!(MANIFEST_URL.starts_with("https://tsudev.com/"));
        assert_eq!(SIGNATURE_URL, format!("{MANIFEST_URL}.sig"));
    }
}
