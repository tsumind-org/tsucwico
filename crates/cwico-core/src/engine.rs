//! The executor: walks a validated [`RemovalPlan`] and drives the backend.
//!
//! Failure policy: an individual step failing records the error and moves on
//! to the next *item*; the remaining steps of the failed item are skipped,
//! because running a deep clean after a failed uninstall is how you end up
//! with a half-removed product. The preamble is different - if the restore
//! point was required and could not be created, the run does not start at all.

use crate::backend::{
    CleanSummary, Event, EventSink, LogLevel, PlatformBackend, RegistryBackup, RestorePointInfo,
    StepResult, StepStatus,
};
use crate::error::{Error, Result};
use crate::plan::{RemovalPlan, Step};
use crate::safety::SafetyDatabase;
use crate::scan::{ScanOptions, ScanReport};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Instant;

/// Result of one step, as recorded in the run report.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StepOutcome {
    pub step: String,
    pub status: StepStatus,
    pub detail: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub artifacts: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    pub duration_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes_freed: Option<u64>,
}

/// Result of one item's worth of work.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemOutcome {
    pub item_id: String,
    pub name: String,
    pub status: StepStatus,
    pub steps: Vec<StepOutcome>,
    pub bytes_freed: u64,
}

/// Everything that happened during a run. Written to disk as the transaction
/// log so a later session - or a support engineer - can see exactly what was
/// changed and which `.reg` files restore it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunReport {
    pub started_at: String,
    pub finished_at: String,
    pub dry_run: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restore_point: Option<RestorePointInfo>,
    /// Always serialised, even when empty: the front end types the report's
    /// collections as required arrays (see `SoftwareItem::executables`).
    #[serde(default)]
    pub registry_backups: Vec<RegistryBackup>,
    pub items: Vec<ItemOutcome>,
    pub succeeded: usize,
    pub failed: usize,
    pub skipped: usize,
    pub bytes_freed: u64,
    /// `true` when any uninstaller returned 3010.
    pub reboot_required: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_log: Option<PathBuf>,
    /// Preamble problems that did not abort the run (e.g. registry backup
    /// failed for one key while the rest succeeded).
    /// Always serialised, even when empty - a clean run has no warnings, and
    /// the run panel maps over this list unconditionally.
    #[serde(default)]
    pub warnings: Vec<String>,
}

impl RunReport {
    pub fn all_succeeded(&self) -> bool {
        self.failed == 0
    }
}

/// Drives a backend through scans and plans.
pub struct Engine<'a> {
    backend: &'a dyn PlatformBackend,
    db: &'a SafetyDatabase,
}

impl std::fmt::Debug for Engine<'_> {
    /// `PlatformBackend` is a trait object, so report the facts that identify
    /// this engine instead of trying to format the backend itself.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let info = self.backend.platform_info();
        f.debug_struct("Engine")
            .field("platform", &info.platform)
            .field("elevated", &info.elevated)
            .field("safety_db", &self.db)
            .finish()
    }
}

impl<'a> Engine<'a> {
    pub fn new(backend: &'a dyn PlatformBackend, db: &'a SafetyDatabase) -> Self {
        Self { backend, db }
    }

    pub fn backend(&self) -> &dyn PlatformBackend {
        self.backend
    }

    pub fn safety_db(&self) -> &SafetyDatabase {
        self.db
    }

    pub fn scan(&self, options: &ScanOptions, sink: &dyn EventSink) -> Result<ScanReport> {
        let started = Instant::now();
        sink.emit(Event::ScanStarted {
            passes: options.enabled_pass_count(),
        });
        let mut report = self.backend.scan(options, self.db, sink)?;
        report.finalize(started.elapsed().as_millis() as u64);
        sink.emit(Event::ScanFinished {
            total: report.stats.total,
            duration_ms: report.stats.duration_ms,
        });
        Ok(report)
    }

    /// Execute a plan.
    ///
    /// Returns `Err` only for run-level aborts: a `Critical` item that somehow
    /// reached execution, a missing elevation, or a required restore point
    /// that could not be created. Per-item failures live in the report.
    pub fn execute(&self, plan: &RemovalPlan, sink: &dyn EventSink) -> Result<RunReport> {
        plan.assert_no_protected_items()?;

        let started_at = now_rfc3339();
        let run_start = Instant::now();
        let total_steps = plan.total_steps();

        if !plan.options.dry_run && !self.backend.is_elevated() {
            return Err(Error::NeedsElevation(
                "gỡ phần mềm cần chạy TsuCwico bằng quyền Administrator".into(),
            ));
        }

        sink.emit(Event::RunStarted {
            total_steps,
            dry_run: plan.options.dry_run,
        });

        let mut report = RunReport {
            started_at: started_at.clone(),
            finished_at: String::new(),
            dry_run: plan.options.dry_run,
            restore_point: None,
            registry_backups: Vec::new(),
            items: Vec::new(),
            succeeded: 0,
            failed: 0,
            skipped: 0,
            bytes_freed: 0,
            reboot_required: false,
            transaction_log: None,
            warnings: Vec::new(),
        };
        // Keys that exist but could not be exported; they are never deleted.
        let mut unbacked: Vec<String> = Vec::new();

        let mut step_index = 0usize;

        // ---- Preamble: restore point, then registry backup -----------------
        for step in &plan.preamble {
            step_index += 1;
            sink.emit(Event::StepStarted {
                item_id: None,
                step: step.slug().to_string(),
                index: step_index,
                total: total_steps,
            });

            match step {
                Step::CreateRestorePoint { description } => {
                    match self.backend.create_restore_point(description) {
                        Ok(info) => {
                            sink.emit(Event::StepFinished {
                                item_id: None,
                                step: step.slug().into(),
                                status: StepStatus::Succeeded,
                                detail: format!(
                                    "đã tạo điểm khôi phục số {}",
                                    info.sequence_number
                                ),
                            });
                            report.restore_point = Some(info);
                        }
                        Err(e) if plan.options.require_restore_point => {
                            sink.emit(Event::StepFinished {
                                item_id: None,
                                step: step.slug().into(),
                                status: StepStatus::Failed,
                                detail: e.to_string(),
                            });
                            // A rollback you cannot perform is not a rollback.
                            return Err(Error::SafetyPrecondition(format!(
                                "đã huỷ lượt chạy vì không tạo được điểm khôi phục: {e}. Hãy bật Bảo vệ hệ thống (System Protection) cho ổ hệ thống, hoặc tắt yêu cầu điểm khôi phục để chạy mà không có nó."
                            )));
                        }
                        Err(e) => {
                            let msg = format!("chạy tiếp mà không có điểm khôi phục: {e}");
                            sink.emit(Event::StepFinished {
                                item_id: None,
                                step: step.slug().into(),
                                status: StepStatus::Failed,
                                detail: msg.clone(),
                            });
                            report.warnings.push(msg);
                        }
                    }
                }

                Step::BackupRegistry { keys } => {
                    // One folder per run: exporting into a shared folder would
                    // overwrite the earlier copy of a key this run touches again.
                    let dir = plan
                        .options
                        .backup_dir
                        .clone()
                        .unwrap_or_else(|| PathBuf::from("."))
                        .join(format!("registry-{}", file_stamp(&report.started_at)));
                    match self.backend.backup_registry_keys(keys, &dir) {
                        Ok(done) if done.failed.is_empty() => {
                            sink.emit(Event::StepFinished {
                                item_id: None,
                                step: step.slug().into(),
                                status: StepStatus::Succeeded,
                                detail: format!("đã xuất {} khoá registry", done.backups.len()),
                            });
                            report.registry_backups = done.backups;
                        }
                        Ok(done) => {
                            let list: Vec<String> = done
                                .failed
                                .iter()
                                .map(|f| format!("{} ({})", f.key, f.reason))
                                .collect();
                            let msg = format!(
                                "chưa sao lưu được {} khoá registry nên sẽ giữ nguyên các khoá đó: {}",
                                list.len(),
                                list.join("; ")
                            );
                            sink.emit(Event::StepFinished {
                                item_id: None,
                                step: step.slug().into(),
                                status: StepStatus::Failed,
                                detail: msg.clone(),
                            });
                            report.warnings.push(msg);
                            unbacked = done.failed.into_iter().map(|f| f.key).collect();
                            report.registry_backups = done.backups;
                        }
                        Err(e) => {
                            unbacked.clone_from(keys);
                            let msg = format!(
                                "chưa sao lưu được registry nên sẽ giữ nguyên các khoá liên quan: {e}"
                            );
                            sink.emit(Event::StepFinished {
                                item_id: None,
                                step: step.slug().into(),
                                status: StepStatus::Failed,
                                detail: msg.clone(),
                            });
                            report.warnings.push(msg);
                        }
                    }
                }

                other => {
                    report
                        .warnings
                        .push(format!("bước chuẩn bị không hợp lệ: {}", other.label_vi()));
                }
            }
        }

        // ---- Items ---------------------------------------------------------
        'items: for planned in &plan.items {
            let mut outcome = ItemOutcome {
                item_id: planned.item_id.clone(),
                name: planned.name.clone(),
                status: StepStatus::Succeeded,
                steps: Vec::new(),
                bytes_freed: 0,
            };

            for step in &planned.steps {
                step_index += 1;
                sink.emit(Event::StepStarted {
                    item_id: Some(planned.item_id.clone()),
                    step: step.slug().to_string(),
                    index: step_index,
                    total: total_steps,
                });

                let step_start = Instant::now();
                let result = self.run_step(step, plan.options.dry_run, &unbacked);
                let duration_ms = step_start.elapsed().as_millis() as u64;

                let (status, detail, artifacts, error_code, bytes) = match result {
                    Ok(r) => (r.status, r.detail, r.artifacts, None, r.bytes_freed),
                    Err(e) => (
                        StepStatus::Failed,
                        e.to_string(),
                        Vec::new(),
                        Some(e.code().to_string()),
                        None,
                    ),
                };

                if let Some(b) = bytes {
                    outcome.bytes_freed = outcome.bytes_freed.saturating_add(b);
                }
                if detail.contains("3010") {
                    report.reboot_required = true;
                }

                sink.emit(Event::StepFinished {
                    item_id: Some(planned.item_id.clone()),
                    step: step.slug().to_string(),
                    status,
                    detail: detail.clone(),
                });

                let failed = status.is_failure();
                outcome.steps.push(StepOutcome {
                    step: step.slug().to_string(),
                    status,
                    detail,
                    artifacts,
                    error_code,
                    duration_ms,
                    bytes_freed: bytes,
                });

                if failed {
                    // Stop this item here: the later steps assume the earlier
                    // ones worked.
                    outcome.status = StepStatus::Failed;
                    sink.log(
                        LogLevel::Warn,
                        format!(
                            "`{}` hỏng ở bước `{}`; bỏ qua các bước còn lại của mục này",
                            planned.name,
                            step.label_vi()
                        ),
                    );
                    break;
                }
            }

            if outcome.status != StepStatus::Failed {
                // An item whose every step was a no-op is "skipped", not
                // "succeeded" - it was already gone.
                outcome.status = if outcome
                    .steps
                    .iter()
                    .all(|s| matches!(s.status, StepStatus::Skipped))
                    && !outcome.steps.is_empty()
                {
                    StepStatus::Skipped
                } else if plan.options.dry_run {
                    StepStatus::Simulated
                } else {
                    StepStatus::Succeeded
                };
            }

            match outcome.status {
                StepStatus::Failed => report.failed += 1,
                StepStatus::Skipped => report.skipped += 1,
                _ => report.succeeded += 1,
            }
            report.bytes_freed = report.bytes_freed.saturating_add(outcome.bytes_freed);

            sink.emit(Event::ItemFinished {
                item_id: outcome.item_id.clone(),
                name: outcome.name.clone(),
                status: outcome.status,
            });

            let stop_now = outcome.status.is_failure() && !plan.options.continue_on_error;
            report.items.push(outcome);
            if stop_now {
                sink.log(
                    LogLevel::Error,
                    "dừng lượt chạy sau khi có lỗi (đang tắt chế độ chạy tiếp khi lỗi)".into(),
                );
                break 'items;
            }
        }

        report.finished_at = now_rfc3339();
        let duration_ms = run_start.elapsed().as_millis() as u64;
        sink.emit(Event::RunFinished {
            succeeded: report.succeeded,
            failed: report.failed,
            skipped: report.skipped,
            duration_ms,
        });

        // ---- Transaction log ------------------------------------------------
        if let Some(dir) = &plan.options.backup_dir {
            if !plan.options.dry_run {
                match self.write_transaction_log(dir, &report) {
                    Ok(path) => report.transaction_log = Some(path),
                    Err(e) => report
                        .warnings
                        .push(format!("không ghi được nhật ký thao tác: {e}")),
                }
            }
        }

        Ok(report)
    }

    /// Split `targets` (keys, or `KEY::Value` pairs) into those that touch a
    /// key without a backup and those that are safe to delete.
    fn split_unbacked(targets: &[String], unbacked: &[String]) -> (Vec<String>, Vec<String>) {
        targets.iter().cloned().partition(|target| {
            let key = target.split_once("::").map_or(target.as_str(), |(k, _)| k);
            unbacked.iter().any(|u| crate::guard::keys_overlap(key, u))
        })
    }

    fn run_step(&self, step: &Step, dry_run: bool, unbacked: &[String]) -> Result<StepResult> {
        match step {
            Step::CreateRestorePoint { .. } | Step::BackupRegistry { .. } => {
                Ok(StepResult::skipped("đã làm ở bước chuẩn bị"))
            }

            Step::KillProcesses { executables } => {
                if dry_run {
                    return Ok(StepResult::simulated(format!(
                        "sẽ tắt các tiến trình khớp: {}",
                        executables.join(", ")
                    )));
                }
                let killed = self.backend.kill_processes(executables)?;
                if killed.is_empty() {
                    Ok(StepResult::skipped(
                        "không có tiến trình nào khớp đang chạy",
                    ))
                } else {
                    let names: Vec<String> = killed
                        .iter()
                        .map(|p| format!("{} (pid {})", p.name, p.pid))
                        .collect();
                    Ok(
                        StepResult::ok(format!("đã tắt {} tiến trình", killed.len()))
                            .with_artifacts(names),
                    )
                }
            }

            Step::StopServices { services } => {
                if dry_run {
                    return Ok(StepResult::simulated(format!(
                        "sẽ dừng: {}",
                        services.join(", ")
                    )));
                }
                self.backend.stop_services(services)
            }

            Step::DisableTasks { tasks } => {
                if dry_run {
                    return Ok(StepResult::simulated(format!(
                        "sẽ tắt {} tác vụ lập lịch",
                        tasks.len()
                    )));
                }
                let mut disabled = 0;
                let mut artifacts = Vec::new();
                for task in tasks {
                    match self.backend.set_task_enabled(task, false) {
                        Ok(r) if r.status == StepStatus::Succeeded => {
                            disabled += 1;
                            artifacts.push(task.clone());
                        }
                        Ok(_) => {}
                        Err(e) => artifacts.push(format!("{task}: {e}")),
                    }
                }
                if disabled == 0 {
                    Ok(StepResult::skipped("không có tác vụ lập lịch nào khớp"))
                } else {
                    Ok(StepResult::ok(format!("đã tắt {disabled} tác vụ lập lịch"))
                        .with_artifacts(artifacts))
                }
            }

            Step::RunOfficialUninstaller { command, silent } => {
                if dry_run {
                    return Ok(StepResult::simulated(format!("sẽ chạy: {command}")));
                }
                let outcome = self.backend.run_uninstaller(command, *silent)?;
                if outcome.is_success() {
                    let mut detail = format!(
                        "trình gỡ cài đặt kết thúc, mã thoát: {}",
                        outcome
                            .exit_code
                            .map(|c| c.to_string())
                            .unwrap_or_else(|| "không có".into())
                    );
                    if outcome.needs_reboot() {
                        detail.push_str(" (3010: cần khởi động lại máy để hoàn tất)");
                    }
                    Ok(StepResult::ok(detail))
                } else {
                    Err(Error::UninstallerProcess {
                        command: command.clone(),
                        source_msg: format!(
                            "mã thoát {:?}{}{}",
                            outcome.exit_code,
                            if outcome.timed_out {
                                ", quá thời gian chờ"
                            } else {
                                ""
                            },
                            if outcome.stderr_tail.is_empty() {
                                String::new()
                            } else {
                                format!(": {}", outcome.stderr_tail)
                            }
                        ),
                    })
                }
            }

            Step::RemoveAppxPackage {
                package_full_name,
                all_users,
            } => {
                if dry_run {
                    return Ok(StepResult::simulated(format!(
                        "sẽ gỡ gói AppX {package_full_name}{}",
                        if *all_users {
                            " cho mọi người dùng"
                        } else {
                            ""
                        }
                    )));
                }
                self.backend
                    .remove_appx_package(package_full_name, *all_users)
            }

            Step::RemoveAppxProvisioned { package_name } => {
                if dry_run {
                    return Ok(StepResult::simulated(format!(
                        "sẽ bỏ nạp sẵn {package_name}"
                    )));
                }
                self.backend.remove_appx_provisioned(package_name)
            }

            Step::DeepCleanFiles { paths } => {
                let summary = self.backend.delete_paths(paths, dry_run)?;
                Ok(Self::summarize_clean(summary, dry_run, "thư mục"))
            }

            Step::DeepCleanRegistry { keys, values } => {
                // No backup, no delete: a key that could not be exported stays.
                let (held_keys, keys) = Self::split_unbacked(keys, unbacked);
                let (held_values, values) = Self::split_unbacked(values, unbacked);
                let mut summary = self.backend.delete_registry(&keys, &values, dry_run)?;
                summary.skipped.extend(
                    held_keys
                        .into_iter()
                        .chain(held_values)
                        .map(|k| format!("{k} - chưa sao lưu được nên giữ nguyên")),
                );
                Ok(Self::summarize_clean(summary, dry_run, "mục registry"))
            }

            Step::SetServiceStartup { service, enabled } => {
                if dry_run {
                    return Ok(StepResult::simulated(format!(
                        "sẽ đặt kiểu khởi động của `{service}` thành {}",
                        if *enabled { "tự động" } else { "tắt" }
                    )));
                }
                self.backend.set_service_startup(service, *enabled)
            }

            Step::SetTaskEnabled { task, enabled } => {
                if dry_run {
                    return Ok(StepResult::simulated(format!(
                        "sẽ {} tác vụ `{task}`",
                        if *enabled { "bật" } else { "tắt" }
                    )));
                }
                self.backend.set_task_enabled(task, *enabled)
            }

            Step::RemoveStartupEntry { location, name } => {
                if dry_run {
                    return Ok(StepResult::simulated(format!(
                        "sẽ xoá mục khởi động `{name}` khỏi {location}"
                    )));
                }
                if !Self::split_unbacked(std::slice::from_ref(location), unbacked)
                    .0
                    .is_empty()
                {
                    return Ok(StepResult::skipped(format!(
                        "giữ nguyên mục khởi động `{name}` vì chưa sao lưu được {location}"
                    )));
                }
                self.backend.remove_startup_entry(location, name)
            }
        }
    }

    fn summarize_clean(summary: CleanSummary, dry_run: bool, noun: &str) -> StepResult {
        let status = if !summary.failed.is_empty() {
            StepStatus::Failed
        } else if dry_run {
            StepStatus::Simulated
        } else if summary.removed.is_empty() {
            StepStatus::Skipped
        } else {
            StepStatus::Succeeded
        };
        let detail = if summary.removed.is_empty()
            && summary.failed.is_empty()
            && summary.skipped.is_empty()
        {
            format!("không còn {noun} nào sót lại")
        } else {
            summary.describe()
        };
        let mut artifacts = summary.removed.clone();
        artifacts.extend(summary.skipped.iter().map(|k| format!("BỎ QUA: {k}")));
        artifacts.extend(summary.failed.iter().map(|f| format!("LỖI: {f}")));
        StepResult {
            status,
            detail,
            artifacts,
            bytes_freed: Some(summary.bytes_freed),
        }
    }

    fn write_transaction_log(&self, dir: &std::path::Path, report: &RunReport) -> Result<PathBuf> {
        std::fs::create_dir_all(dir).map_err(|e| Error::io(dir, e))?;
        let path = dir.join(format!("cwico-run-{}.json", file_stamp(&report.started_at)));
        let json = serde_json::to_string_pretty(report)?;
        std::fs::write(&path, json).map_err(|e| Error::io(&path, e))?;
        Ok(path)
    }
}

/// A timestamp Windows accepts in a file name.
fn file_stamp(rfc3339: &str) -> String {
    rfc3339.replace([':', '.'], "-")
}

/// RFC 3339 timestamp for logs and file names.
pub fn now_rfc3339() -> String {
    use time::format_description::well_known::Rfc3339;
    time::OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_else(|_| "1970-01-01T00:00:00Z".into())
}
