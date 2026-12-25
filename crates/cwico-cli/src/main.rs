//! `cwico` - the headless interface to TsuCwico.
//!
//! Everything the GUI can do, scriptable. Three reasons it exists:
//!
//! * **Auditing.** `cwico scan --json` gives you the classified inventory of a
//!   machine as data, which is what you want when you are deciding what a
//!   fleet-wide policy should say.
//! * **Automation.** Imaging a hundred laptops should not involve clicking.
//! * **Testing on real hardware.** A GUI is a poor place to find out that a
//!   registry pass has a bug.
//!
//! The safety model is identical to the GUI's, because it is the same engine:
//! `Critical` items are refused, `Caution` items need `--confirm`, and a plan
//! is a dry run unless `--apply` is passed.

use cwico_core::backend::{Event, EventSink, LogLevel, PlatformBackend, StepStatus};
use cwico_core::integrity;
use cwico_core::{
    Action, Engine, ItemFilter, PlanOptions, RemovalPlan, SafetyClass, SafetyDatabase, ScanOptions,
    ScanReport, Selection, SortBy, SourceKind,
};
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = concat!(
    "TsuCwico ",
    env!("CARGO_PKG_VERSION"),
    r#" - gỡ phần mềm thừa và dọn sạch Windows
https://tsumind.com

CÁCH DÙNG
    cwico <LỆNH> [TUỲ CHỌN]

LỆNH
    scan                 Quét máy và phân loại mọi thứ tìm thấy
    plan                 Xem trước việc sẽ làm nếu gỡ các mục đã chọn
    remove               Gỡ các mục đã chọn (chỉ chạy thử nếu thiếu --apply).
                         Từ chối với mã thoát 3 khi app đã thấy bản mới
                         (cập nhật trước rồi mới gỡ).
    tweaks               Liệt kê các tinh chỉnh hệ thống
    info                 Nền tảng, quyền đang có và cơ sở dữ liệu an toàn
    help                 Hiện trợ giúp này

CHỌN MỤC (plan / remove)
    --id <MÃ>            Chọn một mục theo mã. Dùng được nhiều lần.
    --name <CHỮ>         Chọn mọi mục có tên chứa CHỮ.
    --safe-only          Chọn mọi mục loại An toàn. Không bao giờ chọn mục
                         Cẩn trọng, Chưa rõ hay Trọng yếu.
    --confirm            Xác nhận các mục Cẩn trọng và Chưa rõ. Thiếu tuỳ
                         chọn này thì chúng được báo ra rồi bỏ qua.

TUỲ CHỌN QUÉT
    --quick              Chỉ chương trình đã cài và gói AppX
    --deep               Mọi lượt quét, gồm tàn dư và đo dung lượng
    --kind <LOẠI>        Lọc: reg, appx, appxprov, svc, task, startup
    --safety <MỨC>       Lọc: safe, caution, unknown, critical
    --search <CHỮ>       Lọc theo tên, nhà phát hành hoặc mã

ĐẦU RA
    --json               Dữ liệu cho máy đọc, ra stdout
    --quiet              Chỉ hiện lỗi

KHI GỠ
    --apply              Thay đổi thật. Thiếu tuỳ chọn này thì mọi lệnh chỉ
                         chạy thử.
    --deep-clean         Dọn cả thư mục và khoá registry sót lại
    --no-restore-point   Không tạo điểm khôi phục. Không khuyến nghị: lượt
                         chạy sẽ không hoàn tác được bằng một thao tác.
    --backup-dir <THƯ MỤC>
                         Nơi lưu bản sao .reg và nhật ký thao tác
                         (mặc định: %LOCALAPPDATA%\tsudev-cwico\backups)

VÍ DỤ
    cwico scan --safety safe
    cwico scan --json > inventory.json
    cwico remove --name OneDrive --deep-clean --apply
    cwico remove --safe-only --apply
"#
);

// ---------------------------------------------------------------------------
// Output
// ---------------------------------------------------------------------------

/// Prints progress to stderr so `--json` on stdout stays clean.
struct ConsoleSink {
    quiet: bool,
}

impl EventSink for ConsoleSink {
    fn emit(&self, event: Event) {
        if self.quiet {
            if let Event::Log {
                level: LogLevel::Error,
                message,
            } = &event
            {
                eprintln!("lỗi: {message}");
            }
            return;
        }
        match event {
            Event::ScanPassStarted { pass, index, total } => {
                eprint!("  [{index}/{total}] đang quét {}… ", pass_label(&pass));
                let _ = std::io::stderr().flush();
            }
            Event::ScanPassFinished { found, .. } => eprintln!("{found} mục"),
            Event::ScanFinished { total, duration_ms } => {
                eprintln!("  {total} mục trong {duration_ms} ms\n");
            }
            Event::RunStarted {
                total_steps,
                dry_run,
            } => {
                eprintln!(
                    "  {} {total_steps} bước\n",
                    if dry_run {
                        "Chạy thử"
                    } else {
                        "Đang chạy"
                    }
                );
            }
            Event::StepStarted {
                step, index, total, ..
            } => {
                eprint!("  [{index}/{total}] {}… ", step_label(&step));
                let _ = std::io::stderr().flush();
            }
            Event::StepFinished { status, detail, .. } => {
                eprintln!("[{}] {detail}", status_label(status));
            }
            Event::ItemFinished { name, status, .. } => {
                eprintln!("  -> {name}: {}\n", status_label(status));
            }
            Event::RunFinished {
                succeeded,
                failed,
                skipped,
                duration_ms,
            } => {
                eprintln!(
                    "\n  {succeeded} xong, {failed} lỗi, {skipped} bỏ qua \
                     trong {duration_ms} ms"
                );
            }
            Event::Log { level, message } => {
                let label = match level {
                    LogLevel::Debug => "chi tiết",
                    LogLevel::Info => "thông tin",
                    LogLevel::Warn => "lưu ý",
                    LogLevel::Error => "lỗi",
                };
                eprintln!("  {label}: {message}");
            }
            Event::ScanStarted { .. } => {}
        }
    }
}

fn status_label(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Succeeded => "xong",
        StepStatus::Skipped => "bỏ qua",
        StepStatus::Simulated => "chạy thử",
        StepStatus::Failed => "LỖI",
    }
}

fn step_label(slug: &str) -> &str {
    match cwico_core::plan::step_label_vi(slug) {
        "" => slug,
        label => label,
    }
}

fn pass_label(pass: &str) -> &str {
    match pass {
        "registry" | "reg" => "chương trình",
        "appx" => "ứng dụng UWP",
        "appx_provisioned" | "appxprov" => "gói nạp sẵn",
        "services" | "svc" => "dịch vụ",
        "scheduled_tasks" | "task" => "tác vụ lập lịch",
        "startup" => "mục khởi động cùng máy",
        other => other,
    }
}

fn human_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

fn safety_tag(class: SafetyClass) -> &'static str {
    match class {
        SafetyClass::Safe => "An toàn  ",
        SafetyClass::Caution => "Cẩn trọng",
        SafetyClass::Unknown => "Chưa rõ  ",
        SafetyClass::Critical => "Trọng yếu",
    }
}

// ---------------------------------------------------------------------------
// Argument parsing
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
struct Args {
    command: String,
    ids: Vec<String>,
    names: Vec<String>,
    safe_only: bool,
    confirm: bool,
    scan: Option<ScanOptions>,
    kinds: Vec<SourceKind>,
    safety: Vec<SafetyClass>,
    search: String,
    json: bool,
    quiet: bool,
    apply: bool,
    deep_clean: bool,
    no_restore_point: bool,
    backup_dir: Option<PathBuf>,
}

fn parse_kind(s: &str) -> Option<SourceKind> {
    Some(match s.to_ascii_lowercase().as_str() {
        "reg" | "registry" | "program" => SourceKind::RegistryUninstall,
        "appx" | "uwp" | "msix" => SourceKind::AppxPackage,
        "appxprov" | "provisioned" => SourceKind::AppxProvisioned,
        "svc" | "service" => SourceKind::WindowsService,
        "task" | "scheduled" => SourceKind::ScheduledTask,
        "startup" | "autostart" => SourceKind::StartupEntry,
        _ => return None,
    })
}

fn parse_safety(s: &str) -> Option<SafetyClass> {
    Some(match s.to_ascii_lowercase().as_str() {
        "safe" => SafetyClass::Safe,
        "caution" => SafetyClass::Caution,
        "unknown" => SafetyClass::Unknown,
        "critical" => SafetyClass::Critical,
        _ => return None,
    })
}

fn parse_args() -> Result<Args, String> {
    let mut raw = std::env::args().skip(1);
    let mut args = Args {
        command: raw.next().unwrap_or_else(|| "help".into()),
        ..Default::default()
    };
    let mut scan = ScanOptions::default();
    let mut scan_touched = false;

    while let Some(flag) = raw.next() {
        let mut value = || {
            raw.next()
                .ok_or_else(|| format!("`{flag}` cần một giá trị"))
        };
        match flag.as_str() {
            "--id" => args.ids.push(value()?),
            "--name" => args.names.push(value()?),
            "--safe-only" => args.safe_only = true,
            "--confirm" => args.confirm = true,
            "--quick" => {
                scan = ScanOptions::quick();
                scan_touched = true;
            }
            "--deep" => {
                scan = ScanOptions::deep();
                scan_touched = true;
            }
            "--kind" => {
                let v = value()?;
                args.kinds
                    .push(parse_kind(&v).ok_or_else(|| format!("không có loại `{v}`"))?);
            }
            "--safety" => {
                let v = value()?;
                args.safety
                    .push(parse_safety(&v).ok_or_else(|| format!("không có mức an toàn `{v}`"))?);
            }
            "--search" => args.search = value()?,
            "--json" => args.json = true,
            "--quiet" => args.quiet = true,
            "--apply" => args.apply = true,
            "--deep-clean" => args.deep_clean = true,
            "--no-restore-point" => args.no_restore_point = true,
            "--backup-dir" => args.backup_dir = Some(PathBuf::from(value()?)),
            "-h" | "--help" => args.command = "help".into(),
            other => return Err(format!("không có tuỳ chọn `{other}`")),
        }
    }

    args.scan = scan_touched.then_some(scan);
    Ok(args)
}

// ---------------------------------------------------------------------------
// Backend selection
// ---------------------------------------------------------------------------

/// The real backend: a Windows target without the `mock` override.
#[cfg(all(windows, not(feature = "mock")))]
fn make_backend() -> Box<dyn PlatformBackend> {
    Box::new(cwico_win::WindowsBackend::new())
}

/// The fixture backend: any non-Windows host, or `--features mock` on Windows.
///
/// A non-Windows build has no Windows to inspect, so this is the only sensible
/// backend there. `platform_info().platform` reports `mock`, and the CLI's
/// `info` command shows it, so it is never mistaken for a real inventory.
#[cfg(any(not(windows), feature = "mock"))]
fn make_backend() -> Box<dyn PlatformBackend> {
    Box::new(cwico_core::mock::MockBackend::new())
}

/// `%LOCALAPPDATA%\tsudev-cwico`, the folder the GUI writes to (DL1).
fn data_root() -> PathBuf {
    std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir())
        .join("tsudev-cwico")
}

fn default_backup_dir() -> PathBuf {
    data_root().join("backups")
}

/// The version gate from what the GUI cached (ADR-0003 mục 11): no network.
fn version_gate() -> (integrity::Channel, integrity::Gate) {
    let channel = std::env::current_exe()
        .map(|p| integrity::Channel::from_exe_path(&p.to_string_lossy()))
        .unwrap_or(integrity::Channel::Github);
    let store = integrity::store::Store::new(data_root().join("versions"));
    let gate = integrity::offline_gate(
        &store,
        integrity::keys::PRODUCTION,
        channel,
        cwico_core::VERSION,
        integrity::now_unix(),
    );
    (channel, gate)
}

/// Only `remove --apply` changes the machine; everything else stays usable.
fn is_write(args: &Args) -> bool {
    args.command == "remove" && args.apply
}

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

/// Does `needle` name this item?
///
/// Deliberately **not** a plain substring test. `--name Edge` matching
/// "Acme L-edge-r Desktop" is the kind of surprise that removes software the
/// user never asked about, so a match must begin at a word boundary: the
/// start of the haystack, or after a character that is not alphanumeric.
///
/// A multi-word needle ("microsoft edge") requires every word to match under
/// the same rule, so it narrows rather than widens.
fn name_matches(haystack_lower: &str, needle: &str) -> bool {
    let words: Vec<String> = needle
        .split_whitespace()
        .map(str::to_lowercase)
        .filter(|w| !w.is_empty())
        .collect();
    if words.is_empty() {
        return false;
    }
    words
        .iter()
        .all(|word| word_boundary_contains(haystack_lower, word))
}

fn word_boundary_contains(haystack_lower: &str, needle_lower: &str) -> bool {
    let mut from = 0usize;
    while let Some(found) = haystack_lower[from..].find(needle_lower) {
        let start = from + found;
        let preceding = haystack_lower[..start].chars().next_back();
        if preceding.is_none_or(|c| !c.is_alphanumeric()) {
            return true;
        }
        from = start + needle_lower.len().max(1);
        if from >= haystack_lower.len() {
            break;
        }
    }
    false
}

fn build_selections(report: &ScanReport, args: &Args) -> Vec<Selection> {
    let action = if args.deep_clean {
        Action::UninstallAndDeepClean
    } else {
        Action::Uninstall
    };

    let mut picked: Vec<&cwico_core::SoftwareItem> = Vec::new();

    for id in &args.ids {
        if let Some(item) = report.get(id) {
            picked.push(item);
        } else {
            eprintln!("lưu ý: không có mục nào mang mã `{id}`");
        }
    }
    for needle in &args.names {
        let matches: Vec<_> = report
            .items
            .iter()
            .filter(|i| name_matches(&i.search_haystack(), needle))
            .collect();
        if matches.is_empty() {
            eprintln!("lưu ý: không mục nào khớp `{needle}`");
        }
        picked.extend(matches);
    }
    if args.safe_only {
        picked.extend(report.bulk_selectable());
    }

    picked.sort_by(|a, b| a.id.cmp(&b.id));
    picked.dedup_by(|a, b| a.id == b.id);

    picked
        .into_iter()
        .map(|item| {
            let selection = Selection::uninstall(&item.id).with_action(action);
            if args.confirm {
                selection.confirmed()
            } else {
                selection
            }
        })
        .collect()
}

fn print_report(report: &ScanReport, args: &Args) {
    let filter = ItemFilter {
        query: args.search.clone(),
        kinds: args.kinds.clone(),
        safety: args.safety.clone(),
        tags: Vec::new(),
        removable_only: false,
    };
    let mut items = filter.apply(&report.items);
    cwico_core::scan::sort_items(&mut items, SortBy::Safety);

    println!(
        "\n  {:<9}  {:<9}  {:<46}  {:>10}  PHIÊN BẢN",
        "MỨC", "LOẠI", "TÊN", "DUNG LƯỢNG"
    );
    println!("  {}", "-".repeat(96));

    for item in &items {
        let name = if item.name.chars().count() > 45 {
            let truncated: String = item.name.chars().take(42).collect();
            format!("{truncated}...")
        } else {
            item.name.clone()
        };
        println!(
            "  {}  {:<9}  {:<46}  {:>10}  {}",
            safety_tag(item.safety),
            item.source.slug(),
            name,
            item.size_bytes.map(human_bytes).unwrap_or_default(),
            item.version.clone().unwrap_or_default()
        );
    }

    println!(
        "\n  hiện {} trên tổng {} mục",
        items.len(),
        report.stats.total
    );
    for (class, count) in &report.stats.by_safety {
        let label = parse_safety(class).map_or(class.as_str(), |c| safety_tag(c).trim_end());
        print!("  {label}: {count}");
    }
    println!(
        "\n  có thể lấy lại: {}",
        human_bytes(report.stats.reclaimable_bytes)
    );
    if !report.elevated {
        println!(
            "\n  lưu ý: đang chạy không có quyền Administrator - chương trình cài cho cả máy và \
             cấu hình dịch vụ có thể thiếu."
        );
    }
    for warning in &report.warnings {
        println!("  lưu ý [{}]: {}", warning.pass, warning.message);
    }
    println!();
}

fn run() -> Result<ExitCode, String> {
    let args = parse_args()?;

    if args.command == "help" || args.command == "--help" {
        print!("{HELP}");
        return Ok(ExitCode::SUCCESS);
    }

    let (channel, gate) = version_gate();
    if let integrity::Gate::Locked { latest, .. } = &gate {
        let body = integrity::lock_body_vi(latest.as_deref(), cwico_core::VERSION);
        let hint = integrity::update_hint_vi(channel, &gate);
        if is_write(&args) {
            eprintln!("{}\n\n{body}\n{hint}\n", integrity::LOCK_TITLE_VI);
            eprintln!("Lệnh ghi bị từ chối. Lệnh chỉ đọc (scan, plan, tweaks, info) vẫn chạy.");
            return Ok(ExitCode::from(integrity::CLI_EXIT_UPDATE_REQUIRED));
        }
        if !args.quiet {
            eprintln!("{}: {body}\n{hint}\n", integrity::LOCK_TITLE_VI);
        }
    }

    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_env("CWICO_LOG")
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .init();

    let backend = make_backend();
    let db = SafetyDatabase::builtin();
    let engine = Engine::new(backend.as_ref(), &db);
    let sink = ConsoleSink {
        quiet: args.quiet || args.json,
    };

    match args.command.as_str() {
        "info" => {
            let info = backend.platform_info();
            let (safe, caution, critical) = db.class_counts();
            if args.json {
                let value = serde_json::json!({
                    "platform": info,
                    "safetyDatabase": {
                        "version": db.version(),
                        "updated": db.updated(),
                        "rules": db.rules().len(),
                        "safe": safe, "caution": caution, "critical": critical,
                    },
                    "version": env!("CARGO_PKG_VERSION"),
                    "versionGate": {
                        "channel": channel.as_str(),
                        "locked": gate.is_locked(),
                        "latest": match &gate {
                            integrity::Gate::Locked { latest, .. } => latest.clone(),
                            _ => None,
                        },
                        "exitCode": integrity::CLI_EXIT_UPDATE_REQUIRED,
                    },
                });
                println!("{}", serde_json::to_string_pretty(&value).unwrap());
            } else {
                println!("\n  TsuCwico {}", env!("CARGO_PKG_VERSION"));
                println!("  https://tsumind.com\n");
                println!("  nền tảng          {}", info.platform);
                println!("  hệ điều hành      {}", info.os_description);
                println!("  kiến trúc         {}", info.arch);
                println!(
                    "  quyền Administrator {}",
                    if info.elevated { "có" } else { "không" }
                );
                println!(
                    "  điểm khôi phục    {}",
                    if info.system_restore_available {
                        "dùng được"
                    } else {
                        "KHÔNG DÙNG ĐƯỢC - bật Bảo vệ hệ thống trước khi gỡ"
                    }
                );
                println!(
                    "\n  dữ liệu an toàn   v{} ({}), {} quy tắc",
                    db.version(),
                    db.updated(),
                    db.rules().len()
                );
                println!("    {safe} An toàn, {caution} Cẩn trọng, {critical} Trọng yếu");
                println!(
                    "\n  cổng phiên bản    {} ({})\n",
                    if gate.is_locked() {
                        "ĐÃ KHOÁ - cập nhật trước khi gỡ"
                    } else {
                        "mở"
                    },
                    channel.as_str()
                );
            }
            Ok(ExitCode::SUCCESS)
        }

        "tweaks" => {
            let catalog = cwico_core::TweakCatalog::builtin();
            if args.json {
                println!("{}", serde_json::to_string_pretty(&catalog).unwrap());
            } else {
                println!("\n  {} tinh chỉnh\n", catalog.tweaks.len());
                for tweak in &catalog.tweaks {
                    println!(
                        "  {}  {:<34}  {}",
                        safety_tag(tweak.safety),
                        tweak.id,
                        tweak.title.vi
                    );
                    println!("            {}", tweak.description.vi);
                    if !tweak.is_reversible() {
                        println!("            [một chiều: tinh chỉnh này không hoàn tác được]");
                    }
                    println!();
                }
            }
            Ok(ExitCode::SUCCESS)
        }

        "scan" => {
            let options = args.scan.clone().unwrap_or_default();
            let report = engine.scan(&options, &sink).map_err(|e| e.to_string())?;
            if args.json {
                println!("{}", serde_json::to_string_pretty(&report).unwrap());
            } else {
                print_report(&report, &args);
            }
            Ok(ExitCode::SUCCESS)
        }

        command @ ("plan" | "remove") => {
            let options = args.scan.clone().unwrap_or_default();
            let report = engine.scan(&options, &sink).map_err(|e| e.to_string())?;
            let selections = build_selections(&report, &args);

            if selections.is_empty() {
                eprintln!("chưa chọn mục nào. Dùng --id, --name hoặc --safe-only.");
                return Ok(ExitCode::from(2));
            }

            // `plan` never executes (it returns below, before `engine.execute`),
            // so it is built exactly as `remove --apply` would build it. A dry-run
            // build drops the preamble, which hid the restore point and the
            // registry backup from the person reviewing the plan.
            let plan_options = PlanOptions {
                dry_run: command == "remove" && !args.apply,
                create_restore_point: !args.no_restore_point,
                require_restore_point: !args.no_restore_point,
                backup_dir: Some(args.backup_dir.clone().unwrap_or_else(default_backup_dir)),
                ..PlanOptions::default()
            };
            let plan = RemovalPlan::build(&report, &selections, plan_options);

            for rejection in &plan.rejected {
                eprintln!(
                    "  bỏ qua {}: [{}] {}",
                    rejection.name, rejection.code, rejection.detail
                );
            }
            if !plan.rejected.is_empty() {
                eprintln!();
            }

            if plan.is_empty() {
                eprintln!("không còn gì để làm sau khi kiểm an toàn.");
                return Ok(ExitCode::from(2));
            }

            // Say plainly what is about to happen. A destructive command must
            // never surprise the user with an item they did not mean to name.
            if command == "remove" {
                eprintln!(
                    "  đã chọn {} mục{}:",
                    plan.items.len(),
                    if args.apply { "" } else { " (chạy thử)" }
                );
                for item in &plan.items {
                    eprintln!("    {} {}", safety_tag(item.safety), item.name);
                }
                eprintln!();
            }

            if command == "plan" {
                if args.json {
                    println!("{}", serde_json::to_string_pretty(&plan).unwrap());
                } else {
                    println!(
                        "\n  {} mục, {} bước:\n",
                        plan.items.len(),
                        plan.total_steps()
                    );
                    if !plan.preamble.is_empty() {
                        println!("  Chuẩn bị   trước khi gỡ");
                        for step in &plan.preamble {
                            println!("      - {}", step.label_vi());
                        }
                    }
                    for item in &plan.items {
                        println!("  {}  {}", safety_tag(item.safety), item.name);
                        for step in &item.steps {
                            println!("      - {}", step.label_vi());
                        }
                    }
                    println!("\n  Dùng `cwico remove` với --apply để thực hiện.\n");
                }
                return Ok(ExitCode::SUCCESS);
            }

            if !args.apply {
                eprintln!("  (chạy thử - thêm --apply để thay đổi thật)\n");
            }

            let run_report = engine.execute(&plan, &sink).map_err(|e| e.to_string())?;
            if args.json {
                println!("{}", serde_json::to_string_pretty(&run_report).unwrap());
            } else {
                println!("\n  đã giải phóng {}", human_bytes(run_report.bytes_freed));
                if let Some(point) = &run_report.restore_point {
                    println!("  điểm khôi phục số {}", point.sequence_number);
                }
                if let Some(log) = &run_report.transaction_log {
                    println!("  nhật ký thao tác: {}", log.display());
                }
                if run_report.reboot_required {
                    println!("\n  Cần khởi động lại máy để hoàn tất.");
                }
                println!();
            }

            Ok(if run_report.all_succeeded() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            })
        }

        other => Err(format!(
            "không có lệnh `{other}`. Chạy `cwico help` để xem cách dùng."
        )),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(message) => {
            eprintln!("lỗi: {message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_needle_matches_at_a_word_boundary() {
        assert!(name_matches("microsoft edge", "edge"));
        assert!(name_matches("microsoft edge", "Edge"));
        assert!(name_matches("microsoft edge update", "microsoft"));
    }

    #[test]
    fn a_needle_does_not_match_inside_a_longer_word() {
        // The bug this rule exists to prevent: `--name Edge` selecting
        // "Acme Ledger Desktop" and removing a line-of-business application.
        assert!(!name_matches("acme ledger desktop", "edge"));
        assert!(!name_matches("windows subsystem for linux", "ux"));
        assert!(!name_matches("microsoft onedrive", "rive"));
    }

    #[test]
    fn a_prefix_of_a_word_still_matches() {
        // Users type partial names; matching a word's start is expected.
        assert!(name_matches("microsoft onedrive", "one"));
        assert!(name_matches("candy crush saga", "candy"));
    }

    #[test]
    fn a_needle_after_punctuation_matches() {
        assert!(name_matches("king.com.candycrushsaga", "com"));
        assert!(name_matches("microsoft-edge-webview", "edge"));
    }

    #[test]
    fn every_word_of_a_multi_word_needle_must_match() {
        assert!(name_matches("microsoft edge update", "microsoft edge"));
        assert!(!name_matches(
            "microsoft edge update",
            "microsoft photoshop"
        ));
    }

    #[test]
    fn an_empty_needle_matches_nothing() {
        assert!(!name_matches("anything at all", ""));
        assert!(!name_matches("anything at all", "   "));
    }

    #[test]
    fn kinds_and_safety_classes_parse_from_their_cli_spellings() {
        assert_eq!(parse_kind("appx"), Some(SourceKind::AppxPackage));
        assert_eq!(parse_kind("svc"), Some(SourceKind::WindowsService));
        assert_eq!(parse_kind("nonsense"), None);
        assert_eq!(parse_safety("critical"), Some(SafetyClass::Critical));
        assert_eq!(parse_safety("nonsense"), None);
    }

    #[test]
    fn help_and_labels_are_vietnamese_and_complete() {
        for flag in [
            "--id",
            "--name",
            "--safe-only",
            "--confirm",
            "--quick",
            "--deep",
            "--kind",
            "--safety",
            "--search",
            "--json",
            "--quiet",
            "--apply",
            "--deep-clean",
            "--no-restore-point",
            "--backup-dir",
        ] {
            assert!(HELP.contains(flag), "{flag}");
        }
        for pass in [
            "registry",
            "appx",
            "appx_provisioned",
            "services",
            "scheduled_tasks",
            "startup",
        ] {
            assert_ne!(pass_label(pass), pass);
        }
        assert_eq!(step_label("kill_processes"), "Tắt tiến trình");
        assert_eq!(step_label("moi"), "moi");
    }

    #[test]
    fn byte_sizes_are_human_readable() {
        assert_eq!(human_bytes(512), "512 B");
        assert_eq!(human_bytes(1_536), "1.5 KB");
        assert_eq!(human_bytes(1_932_735_283), "1.8 GB");
    }
}
