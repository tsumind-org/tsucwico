//! Version gate, second source: the signed TsuMIND version manifest
//! (ADR-0003, APP_INTEGRITY 1-2).
//!
//! `update.rs` asks GitHub's `latest.json` whether a newer *installable*
//! package exists. This module asks the ecosystem manifest whether a newer
//! version exists *on this build's channel*, and listens for the server
//! saying so directly (`426 update_required`) or refusing the build
//! (`403 untrusted_client`). Either source reporting a newer version locks
//! the app; both failing leaves it running (fail open, see `update.rs`).
//!
//! Everything that decides - signature check, freshness, replay, channel
//! choice, version order, the 24-hour `426` mark - lives in
//! `cwico_core::integrity` and is tested there. This file only does I/O:
//! one HTTPS GET pair with a dedicated client, the cache folder, and turning
//! the result into something the UI can show.
//!
//! What leaves the machine: `GET versions.json` + `.sig` with `User-Agent`
//! and `X-Tsu-App: tsucwico/<version>/<channel>`. No cookie, no id.

use cwico_core::integrity::store::{ServerLock, Store};
use cwico_core::integrity::{
    allowed_update_url, app_header_value, decide, keys, manifest, now_unix, Channel, Gate,
    LockSource, APP_HEADER, MANIFEST_URL, SIGNATURE_URL,
};
use cwico_core::version::PRODUCT;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::update::UpdateStatus;

/// The manifest fetch has its own, shorter budget than the start-up check
/// (ADR-0003 mục 1): a slow tsumind.com must never hold the window back.
pub const FETCH_TIMEOUT: Duration = Duration::from_secs(5);

/// Error bodies of a refused manifest request are read up to this size.
pub const MAX_ERROR_BODY: usize = 4 * 1024;

/// The command a Scoop user runs: shared with the CLI, so both say the same.
pub use cwico_core::integrity::scoop_command;

/// The channel of the running executable (`scoop` or `github`).
pub fn current_channel() -> Channel {
    std::env::current_exe()
        .map(|p| Channel::from_exe_path(&p.to_string_lossy()))
        .unwrap_or(Channel::Github)
}

/// `X-Tsu-App` for this build - sent by every client that talks to tsumind.com.
pub fn header_value() -> String {
    app_header_value(cwico_core::VERSION, current_channel())
}

/// `(name, value)` ready for `reqwest::ClientBuilder::default_headers`.
pub fn default_headers() -> reqwest::header::HeaderMap {
    let mut headers = reqwest::header::HeaderMap::new();
    // The value is built from the crate version and a fixed channel name, so
    // it is always a valid header; skip it rather than panic if not.
    if let Ok(value) = reqwest::header::HeaderValue::from_str(&header_value()) {
        headers.insert(APP_HEADER, value);
    }
    headers
}

/// Reads a body up to `cap` bytes; more than that is an error, not a
/// truncation (a truncated manifest would only fail later, less clearly).
pub async fn read_capped(mut reply: reqwest::Response, cap: usize) -> Result<Vec<u8>, String> {
    if reply.content_length().is_some_and(|n| n > cap as u64) {
        return Err(format!("body larger than {cap} bytes"));
    }
    let mut out = Vec::new();
    while let Some(chunk) = reply.chunk().await.map_err(|e| e.to_string())? {
        if out.len() + chunk.len() > cap {
            return Err(format!("body larger than {cap} bytes"));
        }
        out.extend_from_slice(&chunk);
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// Server replies: 426 / 403 (APP_INTEGRITY 1, 2.3)
// ---------------------------------------------------------------------------

/// What a tsumind.com error reply means for the gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServerReply {
    /// `426 {"error":"update_required","latest":..,"url":..}`.
    UpdateRequired {
        latest: Option<String>,
        url: Option<String>,
    },
    /// `403 {"error":"untrusted_client"}`.
    Untrusted,
}

#[derive(Deserialize)]
struct ErrorBody {
    #[serde(default)]
    error: String,
    #[serde(default)]
    latest: Option<String>,
    #[serde(default)]
    url: Option<String>,
}

/// Classifies an error reply. A `426` counts whatever its body says (the
/// status itself is the server's verdict); a `403` only with the
/// `untrusted_client` code - any other `403` is an ordinary refusal.
pub fn classify(status: u16, body: &[u8]) -> Option<ServerReply> {
    let parsed: Option<ErrorBody> = serde_json::from_slice(body).ok();
    match status {
        426 => {
            let (latest, url) = parsed.map(|b| (b.latest, b.url)).unwrap_or((None, None));
            Some(ServerReply::UpdateRequired {
                // Shown to the user: only a version-shaped value.
                latest: latest.filter(|l| {
                    (1..=32).contains(&l.len())
                        && l.bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
                }),
                // Opened by "Update now": only an allow-listed URL.
                url: url.as_deref().and_then(allowed_update_url),
            })
        }
        403 if parsed.is_some_and(|b| b.error == "untrusted_client") => {
            Some(ServerReply::Untrusted)
        }
        _ => None,
    }
}

/// Where a `426` or `403 untrusted_client` seen on a request is recorded.
pub struct Signals {
    store: Store,
    unofficial: AtomicBool,
}

impl Signals {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            store: Store::new(dir),
            unofficial: AtomicBool::new(false),
        }
    }

    /// Records what a reply means and returns it. A `426` is written as the
    /// 24-hour mark the next start (and the CLI) will also honour.
    pub fn observe(&self, status: u16, body: &[u8]) -> Option<ServerReply> {
        let reply = classify(status, body)?;
        match &reply {
            ServerReply::UpdateRequired { latest, url } => {
                tracing::warn!(latest = ?latest, "server requires an update (426)");
                let lock =
                    ServerLock::new(cwico_core::VERSION, latest.clone(), url.clone(), now_unix());
                if let Err(e) = self.store.save_server_lock(&lock) {
                    tracing::warn!(error = %e, "could not record the 426 mark");
                }
            }
            ServerReply::Untrusted => {
                tracing::warn!("server refused this build as unofficial (403)");
                self.unofficial.store(true, Ordering::SeqCst);
            }
        }
        Some(reply)
    }

    pub fn is_unofficial(&self) -> bool {
        self.unofficial.load(Ordering::SeqCst)
    }
}

// ---------------------------------------------------------------------------
// The gate
// ---------------------------------------------------------------------------

/// Which source closed the gate. `github` = `latest.json` (an installable
/// package exists); `manifest` = the signed manifest; `server` = a `426`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GateSource {
    Github,
    Manifest,
    Server,
}

impl From<LockSource> for GateSource {
    fn from(s: LockSource) -> Self {
        match s {
            LockSource::Manifest => GateSource::Manifest,
            LockSource::Server => GateSource::Server,
        }
    }
}

pub struct Integrity {
    store: Store,
    channel: Channel,
    http: reqwest::Client,
    signals: Arc<Signals>,
    /// The last decision, so `open_update` acts on a URL this side verified
    /// rather than on anything the web view sends.
    last: Mutex<Gate>,
}

impl Integrity {
    pub fn new(dir: PathBuf, signals: Arc<Signals>) -> Self {
        // Same TLS stack as the updater (ring, no C toolchain).
        let _ = rustls::crypto::ring::default_provider().install_default();
        let http = reqwest::Client::builder()
            .user_agent(concat!("TsuCwico/", env!("CARGO_PKG_VERSION")))
            .default_headers(default_headers())
            .timeout(FETCH_TIMEOUT)
            .https_only(true)
            // Fixed host (ADR-0003 mục 4): a redirect is a failed fetch.
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .expect("static HTTP client configuration");
        Self {
            store: Store::new(dir),
            channel: current_channel(),
            http,
            signals,
            last: Mutex::new(Gate::Open),
        }
    }

    pub fn channel(&self) -> Channel {
        self.channel
    }

    pub fn signals(&self) -> &Arc<Signals> {
        &self.signals
    }

    /// Fetches (or falls back to the cache), verifies and decides. Never
    /// fails: anything that goes wrong is logged and the gate stays open.
    pub async fn check(&self) -> Gate {
        let current = cwico_core::VERSION;
        let now = now_unix();

        // A 426 seen in the last 24 hours (by this run or an earlier one) keeps the app locked even offline.
        let gate = if let Some(gate) = self.store.server_lock(current, now) {
            gate
        } else {
            let manifest = match self.fetch().await {
                Ok((body, sig)) => {
                    let (manifest, rejected) =
                        self.store.accept(&body, &sig, now, keys::PRODUCTION);
                    if let Some(why) = rejected {
                        tracing::warn!(
                            ?why,
                            "version manifest rejected; using the cached copy if any"
                        );
                    }
                    manifest
                }
                Err(e) => {
                    tracing::info!(error = %e, "version manifest unavailable; using the cached copy if any");
                    self.store.load(now, keys::PRODUCTION)
                }
            };
            match manifest {
                Some(m) => decide(&m, PRODUCT, self.channel, current),
                None => Gate::Open,
            }
        };
        // `server_lock` may have just been written by the fetch above.
        let gate = match gate {
            Gate::Locked { .. } => gate,
            _ => self.store.server_lock(current, now).unwrap_or(Gate::Open),
        };
        *self.last.lock().expect("gate mutex") = gate.clone();
        gate
    }

    async fn fetch(&self) -> Result<(Vec<u8>, Vec<u8>), String> {
        let (body, sig) = tokio_join(
            self.get(MANIFEST_URL, manifest::MAX_MANIFEST_BYTES),
            self.get(SIGNATURE_URL, manifest::MAX_SIGNATURE_BYTES),
        )
        .await;
        Ok((body?, sig?))
    }

    async fn get(&self, url: &str, cap: usize) -> Result<Vec<u8>, String> {
        let reply = self.http.get(url).send().await.map_err(|e| e.to_string())?;
        let status = reply.status().as_u16();
        if !reply.status().is_success() {
            if status == 426 || status == 403 {
                let body = read_capped(reply, MAX_ERROR_BODY).await.unwrap_or_default();
                self.signals.observe(status, &body);
            }
            return Err(format!("HTTP {status}"));
        }
        read_capped(reply, cap).await
    }

    /// Folds the manifest/server decision into the `latest.json` result.
    pub fn merge(&self, status: UpdateStatus, gate: &Gate) -> UpdateStatus {
        merge(status, gate, self.channel, self.signals.is_unofficial())
    }

    /// What "Update now" should do when the updater has no package.
    pub fn update_action(&self) -> UpdateAction {
        let gate = self.last.lock().expect("gate mutex").clone();
        update_action(self.channel, &gate)
    }
}

/// Runs two futures concurrently on the current task.
async fn tokio_join<A, B>(a: A, b: B) -> (A::Output, B::Output)
where
    A: std::future::Future,
    B: std::future::Future,
{
    let mut a = std::pin::pin!(a);
    let mut b = std::pin::pin!(b);
    let (mut ra, mut rb) = (None, None);
    std::future::poll_fn(|cx| {
        use std::task::Poll;
        if ra.is_none() {
            if let Poll::Ready(v) = a.as_mut().poll(cx) {
                ra = Some(v);
            }
        }
        if rb.is_none() {
            if let Poll::Ready(v) = b.as_mut().poll(cx) {
                rb = Some(v);
            }
        }
        if ra.is_some() && rb.is_some() {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    })
    .await;
    (ra.expect("ready"), rb.expect("ready"))
}

/// Pure merge, tested below.
pub fn merge(
    mut status: UpdateStatus,
    gate: &Gate,
    channel: Channel,
    unofficial: bool,
) -> UpdateStatus {
    status.channel = channel.as_str().to_string();
    status.unofficial = unofficial;
    if status.available {
        // An installable package wins: "Update now" installs it.
        status.lock_source = Some(GateSource::Github);
        status.latest = status.new_release.clone();
    } else if let Gate::Locked { source, latest, .. } = gate {
        status.available = true;
        status.lock_source = Some((*source).into());
        status.latest = latest.clone();
    }
    status.behind = match gate {
        Gate::Locked { behind, .. } => *behind,
        _ => u32::from(status.available),
    };
    status.url = match gate {
        Gate::Locked { url: Some(url), .. } => allowed_update_url(url),
        _ => None,
    };
    status
}

/// What `open_update` does (ADR-0003 mục 9).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum UpdateAction {
    /// Scoop manages this install: show (and copy) the command.
    Scoop { command: String },
    /// Open a verified, allow-listed page in the browser.
    Open { url: String },
}

pub fn update_action(channel: Channel, gate: &Gate) -> UpdateAction {
    if channel == Channel::Scoop {
        return UpdateAction::Scoop {
            command: scoop_command(),
        };
    }
    // The manifest may name a GitHub page; the browser is only sent to a
    // TsuMIND one (ADR-0036), otherwise to the product's download page.
    let url = match gate {
        Gate::Locked { url: Some(url), .. } => cwico_core::external::allowed_external_url(url),
        _ => None,
    };
    UpdateAction::Open {
        url: url.unwrap_or_else(|| cwico_core::DOWNLOAD_URL.to_string()),
    }
}

/// `%LOCALAPPDATA%\tsudev-cwico\versions` (ADR-0003 mục 5) - the CLI reads
/// the same folder.
pub fn default_dir(root: &std::path::Path) -> PathBuf {
    root.join("versions")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn locked(source: LockSource, url: Option<&str>) -> Gate {
        Gate::Locked {
            source,
            latest: Some("26.12.0101".into()),
            url: url.map(str::to_string),
            behind: 2,
        }
    }

    #[test]
    fn header_names_product_version_and_channel() {
        let v = header_value();
        assert!(v.starts_with("tsucwico/"), "{v}");
        assert!(v.ends_with("/github") || v.ends_with("/scoop"), "{v}");
        assert!(default_headers().contains_key(APP_HEADER));
    }

    #[test]
    fn classify_426_keeps_only_safe_fields() {
        let body = br#"{"error":"update_required","latest":"26.12.0101","url":"https://github.com/tsumind-org/tsucwico/releases/tag/v26.12.0101"}"#;
        assert_eq!(
            classify(426, body),
            Some(ServerReply::UpdateRequired {
                latest: Some("26.12.0101".into()),
                url: Some(
                    "https://github.com/tsumind-org/tsucwico/releases/tag/v26.12.0101".into()
                ),
            })
        );
        let evil =
            br#"{"error":"update_required","latest":"<b>x</b> y","url":"https://evil.example/x"}"#;
        assert_eq!(
            classify(426, evil),
            Some(ServerReply::UpdateRequired {
                latest: None,
                url: None
            })
        );
        // The status alone is the verdict.
        assert!(matches!(
            classify(426, b"not json"),
            Some(ServerReply::UpdateRequired { .. })
        ));
    }

    #[test]
    fn classify_403_only_for_untrusted_client() {
        assert_eq!(
            classify(403, br#"{"error":"untrusted_client"}"#),
            Some(ServerReply::Untrusted)
        );
        assert_eq!(classify(403, br#"{"error":"forbidden"}"#), None);
        assert_eq!(classify(403, b""), None);
        assert_eq!(classify(401, br#"{"error":"untrusted_client"}"#), None);
        assert_eq!(classify(200, b"{}"), None);
    }

    #[test]
    fn observe_426_writes_the_mark_and_403_flags_unofficial() {
        let dir = std::env::temp_dir().join(format!("cwico-app-integrity-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let signals = Signals::new(dir.clone());
        assert!(!signals.is_unofficial());
        signals.observe(426, br#"{"error":"update_required","latest":"99.1.0101"}"#);
        let gate = Store::new(dir.clone()).server_lock(cwico_core::VERSION, now_unix());
        assert!(
            matches!(
                gate,
                Some(Gate::Locked {
                    source: LockSource::Server,
                    ..
                })
            ),
            "{gate:?}"
        );
        signals.observe(403, br#"{"error":"untrusted_client"}"#);
        assert!(signals.is_unofficial());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn merge_prefers_the_installable_package() {
        let status = UpdateStatus {
            available: true,
            checked: true,
            new_release: Some("26.12.0101".into()),
            ..Default::default()
        };
        let m = merge(
            status,
            &locked(LockSource::Manifest, None),
            Channel::Github,
            false,
        );
        assert!(m.available);
        assert_eq!(m.lock_source, Some(GateSource::Github));
        assert_eq!(m.latest.as_deref(), Some("26.12.0101"));
        assert_eq!(m.channel, "github");
    }

    #[test]
    fn merge_locks_on_manifest_or_server_and_filters_the_url() {
        let ok = "https://github.com/tsumind-org/tsucwico/releases/tag/v26.12.0101";
        let m = merge(
            UpdateStatus::default(),
            &locked(LockSource::Manifest, Some(ok)),
            Channel::Github,
            false,
        );
        assert!(m.available);
        assert_eq!(m.lock_source, Some(GateSource::Manifest));
        assert_eq!(m.url.as_deref(), Some(ok));
        assert_eq!(m.behind, 2);

        let m = merge(
            UpdateStatus::default(),
            &locked(LockSource::Server, Some("https://evil.example/")),
            Channel::Scoop,
            true,
        );
        assert_eq!(m.lock_source, Some(GateSource::Server));
        assert_eq!(m.url, None);
        assert_eq!(m.channel, "scoop");
        assert!(m.unofficial);
    }

    #[test]
    fn merge_leaves_an_open_gate_open() {
        for gate in [Gate::Open, Gate::NotApplicable] {
            let m = merge(UpdateStatus::up_to_date(), &gate, Channel::Github, false);
            assert!(!m.available);
            assert_eq!(m.behind, 0);
            assert_eq!(m.lock_source, None);
            assert_eq!(m.url, None);
        }
    }

    #[test]
    fn update_action_never_opens_an_unlisted_url() {
        assert_eq!(
            update_action(
                Channel::Scoop,
                &locked(
                    LockSource::Manifest,
                    Some("https://github.com/tsumind-org/tsucwico/")
                )
            ),
            UpdateAction::Scoop {
                command: "scoop update tsucwico".into()
            }
        );
        let opens = |gate: &Gate, expected: &str| {
            assert_eq!(
                update_action(Channel::Github, gate),
                UpdateAction::Open {
                    url: expected.into()
                },
                "{gate:?}"
            );
        };
        // Outside the browser allowlist, GitHub and the old domain included.
        for url in [
            "https://evil.example/",
            "https://github.com/tsumind-org/tsucwico/releases/latest",
            "https://tsudev.com/tai/cwico",
        ] {
            opens(
                &locked(LockSource::Manifest, Some(url)),
                cwico_core::DOWNLOAD_URL,
            );
        }
        opens(
            &locked(LockSource::Server, Some("https://tsumind.com/apps")),
            "https://tsumind.com/apps",
        );
        opens(&Gate::Open, cwico_core::DOWNLOAD_URL);
    }
}
