//! The Tauri shell: a thin IPC layer over `cwico-core`.
//!
//! Deliberately thin. No safety decision is made here - the engine refuses
//! `Critical` items and the guard vets every delete target, so a bug in the
//! UI cannot talk the backend into doing something dangerous. What this layer
//! owns is: which backend to use, where backups go, keeping the last scan so
//! the front end can build a plan against it, and streaming progress.

use cwico_core::backend::{Event, EventSink, PlatformBackend, PlatformInfo};
use cwico_core::{
    Engine, PlanOptions, RemovalPlan, RunReport, SafetyDatabase, ScanOptions, ScanReport,
    Selection, TweakCatalog,
};
pub mod integrity;
mod legacy_cleanup;
pub mod update;

use serde::Serialize;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, State};

/// The channel progress events are emitted on.
pub const PROGRESS_EVENT: &str = "cwico://progress";

/// A serialisable error for the front end.
///
/// Carries a stable `code` so the UI can translate the message rather than
/// showing an English string to a Vietnamese user.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiError {
    pub code: String,
    pub message: String,
}

impl From<cwico_core::Error> for ApiError {
    fn from(error: cwico_core::Error) -> Self {
        Self {
            code: error.code().to_string(),
            message: error.to_string(),
        }
    }
}

impl ApiError {
    fn other(message: impl Into<String>) -> Self {
        Self {
            code: "other".into(),
            message: message.into(),
        }
    }
}

type ApiResult<T> = Result<T, ApiError>;

/// Forwards engine progress to the web view.
struct WindowSink {
    app: AppHandle,
}

impl EventSink for WindowSink {
    fn emit(&self, event: Event) {
        // A failed emit means the window is closing. Losing a progress event
        // then is fine; the run itself keeps going and is reported at the end.
        if let Err(e) = self.app.emit(PROGRESS_EVENT, &event) {
            tracing::debug!(error = %e, "could not deliver a progress event");
        }
    }
}

pub struct AppState {
    backend: Arc<dyn PlatformBackend>,
    db: Arc<SafetyDatabase>,
    /// The last scan, so `build_plan` can resolve item ids without the front
    /// end having to send the whole inventory back.
    last_scan: Arc<Mutex<Option<ScanReport>>>,
    backup_dir: PathBuf,
}

impl AppState {
    fn new(backend: Arc<dyn PlatformBackend>, backup_dir: PathBuf) -> Self {
        Self {
            backend,
            db: Arc::new(SafetyDatabase::builtin()),
            last_scan: Arc::new(Mutex::new(None)),
            backup_dir,
        }
    }
}

/// `%LOCALAPPDATA%\tsudev-cwico`: backups, and the version-gate cache the  // TMNC-EXCEPTION: thư mục dữ liệu giữ nguyên (DL1)
/// CLI also reads. The folder name stays as installed builds wrote it (DL1).
fn data_root() -> PathBuf {
    std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir())
        .join("tsudev-cwico") // TMNC-EXCEPTION: thư mục dữ liệu giữ nguyên (DL1)
}

/// Where `.reg` backups and transaction logs are written.
fn default_backup_dir() -> PathBuf {
    data_root().join("backups")
}

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

/// Summary shown in the "About" panel: how much protection is actually loaded.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AboutInfo {
    /// The raw semver, for support reports.
    pub app_version: String,
    /// The version users see (VERSIONING.md 2.5): `26.11.1901`.
    pub app_release: String,
    pub product_url: String,
    pub platform: PlatformInfo,
    pub safety_db_version: String,
    pub safety_db_updated: String,
    pub safety_rules: usize,
    pub safe_rules: usize,
    pub caution_rules: usize,
    pub critical_rules: usize,
    pub backup_dir: String,
}

#[tauri::command]
fn about(state: State<'_, AppState>) -> AboutInfo {
    let (safe, caution, critical) = state.db.class_counts();
    AboutInfo {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        app_release: cwico_core::current_release_name(),
        product_url: cwico_core::PRODUCT_URL.to_string(),
        platform: state.backend.platform_info(),
        safety_db_version: state.db.version().to_string(),
        safety_db_updated: state.db.updated().to_string(),
        safety_rules: state.db.rules().len(),
        safe_rules: safe,
        caution_rules: caution,
        critical_rules: critical,
        backup_dir: state.backup_dir.display().to_string(),
    }
}

#[tauri::command]
async fn scan(
    app: AppHandle,
    state: State<'_, AppState>,
    options: Option<ScanOptions>,
) -> ApiResult<ScanReport> {
    let backend = Arc::clone(&state.backend);
    let db = Arc::clone(&state.db);
    let last_scan = Arc::clone(&state.last_scan);
    let options = options.unwrap_or_default();

    // A full scan takes seconds and blocks; keep it off the UI thread.
    let report = tauri::async_runtime::spawn_blocking(move || {
        let sink = WindowSink { app };
        let engine = Engine::new(backend.as_ref(), &db);
        let report = engine.scan(&options, &sink)?;
        *last_scan.lock().expect("scan mutex") = Some(report.clone());
        Ok::<_, cwico_core::Error>(report)
    })
    .await
    .map_err(|e| ApiError::other(format!("the scan task did not finish: {e}")))??;

    Ok(report)
}

/// Build a plan from the current selection, without executing it.
///
/// The front end calls this on every selection change so the confirmation
/// panel can show exactly which items were refused and why.
#[tauri::command]
fn build_plan(
    state: State<'_, AppState>,
    selections: Vec<Selection>,
    options: Option<PlanOptions>,
) -> ApiResult<RemovalPlan> {
    let guard = state.last_scan.lock().expect("scan mutex");
    let report = guard
        .as_ref()
        .ok_or_else(|| ApiError::other("no scan has been run yet"))?;

    let mut options = options.unwrap_or_default();
    if options.backup_dir.is_none() {
        options.backup_dir = Some(state.backup_dir.clone());
    }
    Ok(RemovalPlan::build(report, &selections, options))
}

#[tauri::command]
async fn execute_plan(
    app: AppHandle,
    state: State<'_, AppState>,
    plan: RemovalPlan,
) -> ApiResult<RunReport> {
    let backend = Arc::clone(&state.backend);
    let db = Arc::clone(&state.db);

    let report = tauri::async_runtime::spawn_blocking(move || {
        let sink = WindowSink { app };
        let engine = Engine::new(backend.as_ref(), &db);
        engine.execute(&plan, &sink)
    })
    .await
    .map_err(|e| ApiError::other(format!("the removal task did not finish: {e}")))??;

    Ok(report)
}

#[tauri::command]
fn tweak_catalog() -> TweakCatalog {
    TweakCatalog::builtin()
}

/// Apply or revert tweaks by id.
#[tauri::command]
async fn apply_tweaks(
    _app: AppHandle,
    state: State<'_, AppState>,
    ids: Vec<String>,
    enable: bool,
    dry_run: bool,
) -> ApiResult<Vec<TweakOutcome>> {
    let elevated = state.backend.is_elevated();
    if !dry_run && !elevated {
        return Err(ApiError {
            code: "needs_elevation".into(),
            message: "changing system settings requires running as Administrator".into(),
        });
    }

    tauri::async_runtime::spawn_blocking(move || run_tweaks(ids, enable, dry_run))
        .await
        .map_err(|e| ApiError::other(format!("the tweak task did not finish: {e}")))?
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TweakOutcome {
    pub id: String,
    pub ok: bool,
    pub detail: String,
}

#[cfg(windows)]
fn run_tweaks(ids: Vec<String>, enable: bool, dry_run: bool) -> ApiResult<Vec<TweakOutcome>> {
    let catalog = TweakCatalog::builtin();
    let mut out = Vec::with_capacity(ids.len());

    for id in ids {
        let Some(tweak) = catalog.get(&id) else {
            out.push(TweakOutcome {
                id,
                ok: false,
                detail: "no such tweak".into(),
            });
            continue;
        };
        match cwico_win::tweak_apply::apply(tweak, enable, dry_run) {
            Ok(results) => out.push(TweakOutcome {
                id,
                ok: true,
                detail: results
                    .iter()
                    .map(|r| r.detail.as_str())
                    .collect::<Vec<_>>()
                    .join("; "),
            }),
            Err(e) => out.push(TweakOutcome {
                id,
                ok: false,
                detail: e.to_string(),
            }),
        }
    }
    Ok(out)
}

#[cfg(not(windows))]
fn run_tweaks(ids: Vec<String>, enable: bool, _dry_run: bool) -> ApiResult<Vec<TweakOutcome>> {
    // The fixture build reports what it would do so the UI can be exercised.
    Ok(ids
        .into_iter()
        .map(|id| TweakOutcome {
            id: id.clone(),
            ok: true,
            detail: format!(
                "simulated {} of `{id}` (this build has no Windows backend)",
                if enable { "apply" } else { "revert" }
            ),
        })
        .collect())
}

// ---------------------------------------------------------------------------
// Updates
// ---------------------------------------------------------------------------

/// Ask whether a newer release exists - `latest.json` and the signed version
/// manifest, side by side (ADR-0003 mục 1).
///
/// Never fails: a check that could not run reports `checked: false` and the
/// app carries on. See `update.rs` for why the gate fails open.
#[tauri::command]
async fn check_for_update(
    app: AppHandle,
    integrity: State<'_, Arc<integrity::Integrity>>,
) -> Result<update::UpdateStatus, ()> {
    let gate = {
        let integrity = Arc::clone(&integrity);
        tauri::async_runtime::spawn(async move { integrity.check().await })
    };
    let status = update::check(&app).await;
    let gate = gate.await.unwrap_or(cwico_core::integrity::Gate::Open);
    Ok(integrity.merge(status, &gate))
}

/// The "out of date" badge on the taskbar button (APP_INTEGRITY 2.6). Tauri's
/// overlay takes no description, so the label goes into the window title.
#[tauri::command]
fn update_badge(window: tauri::WebviewWindow, behind: u32, high_contrast: bool) {
    use cwico_core::integrity::BadgeLevel;
    const TITLE: &str = "TsuCwico - Windows Debloater";
    let level = BadgeLevel::for_behind(behind);
    let title = level.map_or_else(
        || TITLE.to_string(),
        |l| format!("TsuCwico - {}", l.label_vi()),
    );
    if let Err(error) = window.set_title(&title) {
        tracing::warn!(%error, "could not set the window title");
    }
    // Built on every platform so a Linux check catches a missing file.
    let icon = level.map(|l| match (l, high_contrast) {
        (BadgeLevel::Warning, false) => tauri::include_image!("badges/warning.png"),
        (BadgeLevel::Warning, true) => tauri::include_image!("badges/warning-hc.png"),
        (BadgeLevel::Critical, false) => tauri::include_image!("badges/critical.png"),
        (BadgeLevel::Critical, true) => tauri::include_image!("badges/critical-hc.png"),
    });
    #[cfg(windows)]
    if let Err(error) = window.set_overlay_icon(icon) {
        tracing::warn!(%error, "could not set the taskbar badge");
    }
    #[cfg(not(windows))]
    drop(icon);
}

/// "Update now" when the updater has no package to install (the manifest or
/// a `426` got there first, or Scoop manages the install). Opens nothing: it
/// returns the Scoop command to show and copy, or the allow-listed page for
/// the UI to ask about and then hand to `mo_ngoai` (ADR-0003 mục 9, ADR-0005).
#[tauri::command]
fn open_update(integrity: State<'_, Arc<integrity::Integrity>>) -> integrity::UpdateAction {
    integrity.update_action()
}

/// "Xuất dữ liệu" (APP_INTEGRITY I6, ADR-0003 mục 10): a native save dialog
/// opened from Rust - the web view gets no filesystem permission - then a
/// `.tsubak` with the backup folder, display settings and a SHA-256 manifest.
/// `None` when the user cancelled the dialog.
#[tauri::command]
async fn export_data(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Option<cwico_core::export::Settings>,
) -> ApiResult<Option<cwico_core::export::ExportSummary>> {
    use tauri_plugin_dialog::DialogExt;
    let backup_dir = state.backup_dir.clone();
    let settings = settings.unwrap_or_default();
    tauri::async_runtime::spawn_blocking(move || {
        let now = time::OffsetDateTime::now_utc();
        let Some(picked) = app
            .dialog()
            .file()
            .set_file_name(cwico_core::export::default_file_name(now))
            .add_filter("TsuCwico", &[cwico_core::export::EXTENSION])
            .blocking_save_file()
        else {
            return Ok(None);
        };
        let mut dest = picked
            .into_path()
            .map_err(|e| ApiError::other(format!("unusable destination: {e}")))?;
        if dest.extension().and_then(|e| e.to_str()) != Some(cwico_core::export::EXTENSION) {
            dest.set_extension(cwico_core::export::EXTENSION);
        }
        cwico_core::export::export_to_path(&dest, &backup_dir, &settings, cwico_core::VERSION, now)
            .map(Some)
            .map_err(|e| ApiError {
                code: "export_failed".into(),
                message: e.to_string(),
            })
    })
    .await
    .map_err(|e| ApiError::other(format!("the export task did not finish: {e}")))?
}

/// "Cập nhật ngay" with a signed package (APP_INTEGRITY 2.7): relaunch
/// elevated, or - already elevated - download, check, stage, install and
/// restart. See `update::install`.
#[tauri::command]
async fn install_update(
    app: AppHandle,
    state: State<'_, AppState>,
    flow: State<'_, update::Flow>,
) -> ApiResult<()> {
    let elevated = state.backend.is_elevated();
    update::install(&app, &flow, elevated)
        .await
        .map_err(|e| ApiError {
            code: e.code.into(),
            message: e.message,
        })
}

/// "Huỷ" during the download or the write after it. The modal stays locked.
#[tauri::command]
fn cancel_update(flow: State<'_, update::Flow>) {
    flow.cancel();
}

/// `true` in the elevated instance "Cập nhật ngay" started: the update
/// screen begins at once instead of waiting for a second click.
#[tauri::command]
fn update_launch() -> bool {
    update::launched_for_update()
}

/// The only command that opens the browser. The UI calls it after the user
/// confirmed (PRODUCT_POLICY 3.9); the URL is checked again here, because a
/// command that opens any URL is a phishing primitive if the web view is ever
/// compromised.
#[tauri::command]
fn mo_ngoai(app: AppHandle, url: String) -> ApiResult<()> {
    let Some(url) = cwico_core::external::allowed_external_url(&url) else {
        return Err(ApiError {
            code: "url_not_allowed".into(),
            message: "this address is not one TsuCwico opens".into(),
        });
    };
    use tauri_plugin_opener::OpenerExt;
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| ApiError::other(format!("could not open the browser: {e}")))
}

/// Open the folder holding `.reg` backups and transaction logs.
#[tauri::command]
fn open_backup_dir(app: AppHandle, state: State<'_, AppState>) -> ApiResult<()> {
    use tauri_plugin_opener::OpenerExt;
    std::fs::create_dir_all(&state.backup_dir)
        .map_err(|e| ApiError::other(format!("could not create the backup folder: {e}")))?;
    app.opener()
        .open_path(state.backup_dir.to_string_lossy(), None::<&str>)
        .map_err(|e| ApiError::other(format!("could not open the folder: {e}")))
}

/// Relaunch the application with an elevation prompt.
#[tauri::command]
fn relaunch_as_admin(app: AppHandle) -> ApiResult<()> {
    #[cfg(windows)]
    {
        let exe = std::env::current_exe()
            .map_err(|e| ApiError::other(format!("could not locate the executable: {e}")))?;
        // `runas` is the shell verb that raises the UAC prompt. Going through
        // the opener plugin keeps this a single, auditable path.
        use tauri_plugin_opener::OpenerExt;
        app.opener()
            .open_path(exe.to_string_lossy(), Some("runas"))
            .map_err(|e| ApiError::other(format!("the elevation prompt failed: {e}")))?;
        app.exit(0);
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        Err(ApiError::other(
            "elevation is a Windows concept; this build has no Windows backend",
        ))
    }
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

#[cfg(all(windows, not(feature = "mock")))]
fn make_backend() -> Arc<dyn PlatformBackend> {
    Arc::new(cwico_win::WindowsBackend::new())
}

/// The fixture backend: any non-Windows host, or `--features mock` on Windows.
#[cfg(any(not(windows), feature = "mock"))]
fn make_backend() -> Arc<dyn PlatformBackend> {
    Arc::new(cwico_core::mock::MockBackend::new())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_env("CWICO_LOG")
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    // The dialog plugin is used from Rust only (`export_data`); no capability
    // grants the web view its commands.
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init());

    #[cfg(windows)]
    let builder = builder.plugin(tauri_plugin_updater::Builder::new().build());

    builder
        .setup(|app| {
            let state = AppState::new(make_backend(), default_backup_dir());
            tracing::info!(
                version = env!("CARGO_PKG_VERSION"),
                platform = %state.backend.platform_info().platform,
                elevated = state.backend.is_elevated(),
                "TsuCwico starting"
            );
            app.manage(state);
            app.manage(update::Flow::default());
            legacy_cleanup::run(app.path().app_local_data_dir().ok().as_deref());
            let signals = Arc::new(integrity::Signals::new(
                integrity::default_dir(&data_root()),
            ));
            app.manage(Arc::new(integrity::Integrity::new(
                integrity::default_dir(&data_root()),
                signals,
            )));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            about,
            scan,
            build_plan,
            execute_plan,
            tweak_catalog,
            apply_tweaks,
            check_for_update,
            update_badge,
            install_update,
            cancel_update,
            update_launch,
            open_update,
            export_data,
            mo_ngoai,
            open_backup_dir,
            relaunch_as_admin,
        ])
        .run(tauri::generate_context!())
        .expect("failed to start the TsuCwico window");
}
