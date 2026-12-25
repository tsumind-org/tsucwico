//! Update checking and installation.
//!
//! ## Why this is a blocking gate rather than a notification
//!
//! The safety database decides what this tool will and will not remove. When a
//! rule turns out to be wrong - something classified `Safe` that costs a user
//! a feature, or worse, something that should have been `Critical` - the fix
//! ships as a new version. A user running last month's build is running last
//! month's idea of what is safe to delete on their machine.
//!
//! For an ordinary application an ignorable "update available" banner is the
//! right call. For one that deletes system components with Administrator
//! rights, it is not.
//!
//! ## Why it nonetheless fails open
//!
//! The gate closes only when a newer version is *confirmed*. A network error,
//! a DNS failure or a GitHub outage leaves the app running normally with a
//! quiet note in the UI.
//!
//! The reasoning: a mandatory update protects users from a stale safety
//! database, which is a slow, bounded risk. A check that fails closed turns
//! any outage into every user losing the tool at once - including the user who
//! needs it right now to undo something. Trading a bounded risk for an
//! unbounded one is the wrong way round.

use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};

use serde::Serialize;
use tauri::AppHandle;
#[cfg(windows)]
use tauri::Emitter;

/// The channel install progress is emitted on.
pub const PROGRESS_EVENT: &str = "cwico://update-progress";

/// Command-line flag of the elevated instance that installs the update.
pub const UPDATE_FLAG: &str = "--cap-nhat";

/// `true` when this process was started by "Cập nhật ngay" to install the
/// update: the UI starts it at once, without a second click.
pub fn launched_for_update() -> bool {
    std::env::args().skip(1).any(|a| a == UPDATE_FLAG)
}

/// Why "Cập nhật ngay" stopped. `code` is what the UI words in one sentence
/// (APP_INTEGRITY 2.7 bước 5); `message` goes to the details and the log.
#[derive(Debug)]
pub struct UpdateFailure {
    pub code: &'static str,
    pub message: String,
}

#[cfg_attr(not(windows), allow(dead_code))]
impl UpdateFailure {
    fn other(e: impl std::fmt::Display) -> Self {
        Self {
            code: "update_failed",
            message: e.to_string(),
        }
    }

    fn network(e: impl std::fmt::Display) -> Self {
        Self {
            code: "update_network",
            message: e.to_string(),
        }
    }

    fn cancelled() -> Self {
        cwico_core::selfupdate::UpdateError::Cancelled.into()
    }

    #[cfg(windows)]
    fn from_plugin(e: tauri_plugin_updater::Error) -> Self {
        use tauri_plugin_updater::Error as E;
        match e {
            E::Reqwest(_) | E::Network(_) => Self::network(e),
            E::Minisign(_) | E::SignedVersionMismatch { .. } | E::MissingSignedVersion => Self {
                code: "update_signature",
                message: e.to_string(),
            },
            other => Self::other(other),
        }
    }
}

impl From<cwico_core::selfupdate::UpdateError> for UpdateFailure {
    fn from(e: cwico_core::selfupdate::UpdateError) -> Self {
        Self {
            code: e.code(),
            message: e.to_string(),
        }
    }
}

/// One update at a time, and the "Huỷ" button's way in.
#[derive(Debug, Default)]
pub struct Flow {
    cancel: Arc<AtomicBool>,
    waker: Mutex<Option<Waker>>,
    running: AtomicBool,
}

#[cfg_attr(not(windows), allow(dead_code))]
/// Clears [`Flow`]'s "running" mark when the attempt ends, however it ends.
#[derive(Debug)]
pub struct Running<'a>(&'a Flow);

impl Drop for Running<'_> {
    fn drop(&mut self) {
        self.0.running.store(false, Ordering::SeqCst);
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
impl Flow {
    /// Start an attempt: refuses a second one, clears an old cancel.
    pub fn begin(&self) -> Result<Running<'_>, UpdateFailure> {
        if self.running.swap(true, Ordering::SeqCst) {
            return Err(UpdateFailure {
                code: "update_busy",
                message: "đang có một lượt cập nhật chạy".into(),
            });
        }
        self.cancel.store(false, Ordering::SeqCst);
        Ok(Running(self))
    }

    /// "Huỷ": stops the download, or the write that follows it.
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::SeqCst);
        if let Some(w) = self.waker.lock().ok().and_then(|mut w| w.take()) {
            w.wake();
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }

    /// The flag `cwico_core::selfupdate::stage` polls between writes.
    pub fn flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.cancel)
    }

    /// Run `f` unless "Huỷ" comes first; `None` when it did (and `f` was
    /// dropped).
    pub async fn or_cancel<F: Future>(&self, f: F) -> Option<F::Output> {
        let mut f = std::pin::pin!(f);
        std::future::poll_fn(|cx| {
            if let Poll::Ready(v) = f.as_mut().poll(cx) {
                return Poll::Ready(Some(v));
            }
            if self.is_cancelled() {
                return Poll::Ready(None);
            }
            if let Ok(mut w) = self.waker.lock() {
                *w = Some(cx.waker().clone());
            }
            // A cancel between the check and storing the waker would be lost.
            if self.is_cancelled() {
                return Poll::Ready(None);
            }
            Poll::Pending
        })
        .await
    }
}

/// What the front end needs to decide whether to show the gate.
#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct UpdateStatus {
    /// `true` only when a newer version was confirmed. This is the one field
    /// that closes the gate.
    pub available: bool,
    /// `false` when the check itself could not complete - offline, DNS,
    /// GitHub down. The app runs normally; the UI says so quietly.
    pub checked: bool,
    /// Why the check failed, when it did. Shown in the details pane, not as
    /// an error dialog: a failed update check is not the user's problem.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_error: Option<String>,

    /// The running build, as users see it (`26.11.1901`).
    pub current_release: String,
    /// …and as the raw semver, for support reports.
    pub current_version: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_release: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_version: Option<String>,
    /// Release notes from `latest.json`, if the release had a body.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_at: Option<String>,

    // -- Version gate, second source (ADR-0003; filled by `integrity::merge`) --
    /// Which source closed the gate: `github` (an installable package),
    /// `manifest` (signed version manifest) or `server` (`426`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock_source: Option<crate::integrity::GateSource>,
    /// The newer version, whichever source reported it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest: Option<String>,
    /// Download page from the verified manifest/`426`, allow-listed. The UI
    /// shows it; "Update now" goes through `open_update`, never this string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Published versions newer than this build; 0 when current (APP_INTEGRITY 2.6).
    pub behind: u32,
    /// `github` or `scoop`.
    pub channel: String,
    /// The server refused this build (`403 untrusted_client`).
    pub unofficial: bool,
}

impl UpdateStatus {
    fn current() -> Self {
        Self {
            current_release: cwico_core::current_release_name(),
            current_version: cwico_core::VERSION.to_string(),
            ..Default::default()
        }
    }

    /// The check completed and the build is current.
    pub fn up_to_date() -> Self {
        Self {
            checked: true,
            ..Self::current()
        }
    }

    /// The check could not run. Fail open: `available` stays false.
    pub fn check_failed(reason: impl Into<String>) -> Self {
        let reason = reason.into();
        tracing::warn!(error = %reason, "update check failed; continuing without it");
        Self {
            checked: false,
            check_error: Some(reason),
            ..Self::current()
        }
    }
}

/// Progress of an in-flight download, streamed to the update screen.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProgress {
    pub downloaded: u64,
    /// `None` when the server sent no `Content-Length`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<u64>,
    /// `true` once the download is complete and the installer is running.
    pub installing: bool,
}

// ---------------------------------------------------------------------------
// Windows
// ---------------------------------------------------------------------------

#[cfg(windows)]
pub async fn check(app: &AppHandle) -> UpdateStatus {
    use tauri_plugin_updater::UpdaterExt;

    let updater = match app.updater() {
        Ok(updater) => updater,
        Err(e) => return UpdateStatus::check_failed(format!("không dùng được bộ cập nhật: {e}")),
    };

    match updater.check().await {
        Ok(Some(update)) => {
            let new_version = update.version.clone();
            tracing::info!(
                current = %cwico_core::VERSION,
                available = %new_version,
                "a newer release is available"
            );
            UpdateStatus {
                available: true,
                checked: true,
                new_release: Some(cwico_core::name_for_semver(&new_version)),
                new_version: Some(new_version),
                notes: update.body.clone().filter(|b| !b.trim().is_empty()),
                published_at: update.date.map(|d| d.to_string()),
                ..UpdateStatus::current()
            }
        }
        Ok(None) => {
            tracing::info!(version = %cwico_core::VERSION, "this build is current");
            UpdateStatus::up_to_date()
        }
        Err(e) => UpdateStatus::check_failed(e.to_string()),
    }
}

/// "Cập nhật ngay" (APP_INTEGRITY 2.7, PLAN HD-0073).
///
/// Not elevated: checks the install folder first (no point raising UAC for a
/// copy that cannot be updated safely), then relaunches this same binary -
/// in Program Files - with `runas` and [`UPDATE_FLAG`], and exits. That is
/// the only UAC prompt; the elevated instance starts the update on its own.
///
/// Elevated: download (progress, "Huỷ"), check against the pinned key, stage
/// in `<install dir>\updates\` under a handle that blocks changes, start the
/// installer silent in update mode, exit. The installer restarts the app as
/// the signed-in user (`/R`). `tauri-plugin-updater`'s own `install()` is
/// never called: it stages in the user's `%TEMP%` (see
/// `cwico_core::selfupdate`).
///
/// Returns only on failure, or once the process is on its way out.
#[cfg(windows)]
pub async fn install(app: &AppHandle, flow: &Flow, elevated: bool) -> Result<(), UpdateFailure> {
    let exe = std::env::current_exe().map_err(UpdateFailure::other)?;
    let dir = cwico_win::selfupdate::package_dir(&exe).map_err(|e| UpdateFailure {
        code: "update_location",
        message: e.to_string(),
    })?;

    if !elevated {
        // Already the copy `runas` started, yet not elevated (UAC switched
        // off for a standard user): relaunching again would loop forever.
        if launched_for_update() {
            return Err(UpdateFailure {
                code: "update_elevation",
                message: "đã bắt đầu cập nhật nhưng không có quyền Administrator".into(),
            });
        }
        let target = exe.clone();
        let relaunched = tauri::async_runtime::spawn_blocking(move || {
            cwico_win::selfupdate::relaunch_elevated(&target, UPDATE_FLAG)
        })
        .await
        .map_err(UpdateFailure::other)?;
        return match relaunched {
            Ok(()) => {
                tracing::info!("relaunched elevated to install the update");
                app.exit(0);
                Ok(())
            }
            Err(cwico_win::selfupdate::RelaunchError::Declined) => Err(UpdateFailure {
                code: "update_uac_declined",
                message: "hộp thoại xin quyền Administrator đã bị từ chối".into(),
            }),
            Err(cwico_win::selfupdate::RelaunchError::Other(e)) => Err(UpdateFailure::other(e)),
        };
    }

    let _running = flow.begin()?;
    let result = install_elevated(app, flow, dir).await;
    if let Err(e) = &result {
        tracing::warn!(code = e.code, error = %e.message, "update stopped");
    }
    result
}

#[cfg(windows)]
async fn install_elevated(
    app: &AppHandle,
    flow: &Flow,
    dir: std::path::PathBuf,
) -> Result<(), UpdateFailure> {
    use cwico_core::selfupdate;
    use tauri_plugin_updater::UpdaterExt;

    let updater = app.updater().map_err(UpdateFailure::network)?;
    let update = updater
        .check()
        .await
        .map_err(UpdateFailure::network)?
        .ok_or_else(|| UpdateFailure {
            code: "update_not_newer",
            message: "không có bản cập nhật nào để cài".into(),
        })?;
    tracing::info!(version = %update.version, "downloading update");

    let emitter = app.clone();
    let mut downloaded: u64 = 0;
    let download = update.download(
        move |chunk: usize, total: Option<u64>| {
            downloaded += chunk as u64;
            let _ = emitter.emit(
                PROGRESS_EVENT,
                UpdateProgress {
                    downloaded,
                    total,
                    installing: false,
                },
            );
        },
        || tracing::info!("download complete; checking the package"),
    );
    // Dropping the download future on "Huỷ" closes the connection; the bytes
    // only ever lived in memory.
    let bytes = flow
        .or_cancel(download)
        .await
        .ok_or_else(UpdateFailure::cancelled)?
        .map_err(UpdateFailure::from_plugin)?;

    // The plugin checked the signature already; check again here with the
    // same pinned key, plus "newer than this build", in code that is tested.
    let pubkey = pinned_pubkey(app)?;
    let verified = selfupdate::verify_package(
        &bytes,
        &update.signature,
        &pubkey,
        &update.version,
        cwico_core::VERSION,
    )?;

    // Owned by Administrators with a protected DACL, not inherited from the
    // install folder (THREAT_MODEL T15).
    let secured = dir.clone();
    tauri::async_runtime::spawn_blocking(move || {
        cwico_win::selfupdate::create_staging_dir(&secured)
    })
    .await
    .map_err(UpdateFailure::other)?
    .map_err(|e| UpdateFailure {
        code: "update_location",
        message: e.to_string(),
    })?;

    let cancel = flow.flag();
    let stage_dir = dir.clone();
    let staged = tauri::async_runtime::spawn_blocking(move || {
        selfupdate::stage(&stage_dir, &verified, &bytes, &cancel)
    })
    .await
    .map_err(UpdateFailure::other)??;
    if flow.is_cancelled() {
        drop(staged);
        let _ = selfupdate::clear(&dir);
        return Err(UpdateFailure::cancelled());
    }

    let _ = app.emit(
        PROGRESS_EVENT,
        UpdateProgress {
            downloaded: 0,
            total: None,
            installing: true,
        },
    );

    // Started while `staged` still holds the file shut; the installer runs
    // with TEMP/TMP inside `updates\`, so the plug-in DLLs NSIS unpacks are
    // not in a folder the user can write either.
    let temp = staged.temp_dir();
    let spawned = std::process::Command::new(staged.path())
        .args(selfupdate::INSTALLER_ARGS)
        .env("TEMP", &temp)
        .env("TMP", &temp)
        .current_dir(&dir)
        .spawn();
    if let Err(e) = spawned {
        drop(staged);
        let _ = selfupdate::clear(&dir);
        return Err(UpdateFailure::other(e));
    }
    tracing::info!("installer started; exiting so it can replace this build");
    app.exit(0);
    Ok(())
}

/// `plugins.updater.pubkey` - the key compiled into this build.
#[cfg(windows)]
fn pinned_pubkey(app: &AppHandle) -> Result<String, UpdateFailure> {
    use tauri::Manager;
    app.config()
        .plugins
        .0
        .get("updater")
        .and_then(|u| u.get("pubkey"))
        .and_then(|k| k.as_str())
        .map(str::to_owned)
        .ok_or_else(|| UpdateFailure {
            code: "update_signature",
            message: "bản này không ghim khoá cập nhật".into(),
        })
}

// ---------------------------------------------------------------------------
// Everywhere else
// ---------------------------------------------------------------------------

/// A non-Windows build has no installer to replace itself with, so it reports
/// itself current rather than pretending to check.
#[cfg(not(windows))]
pub async fn check(_app: &AppHandle) -> UpdateStatus {
    UpdateStatus::up_to_date()
}

#[cfg(not(windows))]
pub async fn install(_app: &AppHandle, _flow: &Flow, _elevated: bool) -> Result<(), UpdateFailure> {
    Err(UpdateFailure {
        code: "update_failed",
        message: "chỉ bản Windows nhận cập nhật".into(),
    })
}
