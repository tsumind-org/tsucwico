//! Tên, ngày, phiên bản và quy tắc đọc từ máy: không panic; tên tệp sao lưu không thoát khỏi thư mục của nó.
#![no_main]

use cwico_core::version::Release;
use cwico_core::SafetyDatabase;
use cwico_win::{naming, protected};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|raw: &str| {
    let stem = naming::safe_file_stem(raw);
    assert!(
        !stem.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']),
        "{stem:?}"
    );
    if let Some(date) = naming::normalise_install_date(raw) {
        assert_eq!(date.len(), 10, "{raw:?}");
    }
    let _ = naming::family_from_full_name(raw);
    let _ = naming::split_task_path(raw);
    let _ = naming::correct_product_name(raw, Some(22_631));
    let _ = protected::is_protected(raw);
    let _ = SafetyDatabase::from_json(raw);
    if let Ok(release) = Release::parse_semver(raw) {
        assert!(
            Release::parse_semver(&release.to_semver()).is_ok(),
            "{raw:?}"
        );
    }
    let _ = Release::parse_name(raw);
});
