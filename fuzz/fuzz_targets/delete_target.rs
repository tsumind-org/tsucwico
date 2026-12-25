//! Lớp chặn cuối trước khi xoá: đường dẫn và khoá đến từ registry của máy, phần mềm nào cũng ghi được.
//! Thứ được nhận phải giữ nguyên kết luận khi viết theo cách Windows vẫn hiểu là cùng một chỗ.
#![no_main]

use cwico_core::guard::{validate_delete_key, validate_delete_path, validate_delete_value};
use libfuzzer_sys::fuzz_target;

fn squeeze(raw: &str, tidy: fn(&str) -> &str) -> String {
    raw.trim()
        .replace('/', "\\")
        .to_lowercase()
        .split('\\')
        .map(tidy)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\\")
}

/// Win32 bỏ dấu chấm và khoảng trắng cuối mỗi tên, bỏ `.` và gộp dấu phân cách.
fn win32(segment: &str) -> &str {
    segment.trim_end_matches(['.', ' '])
}

fuzz_target!(|raw: &str| {
    if validate_delete_path(raw).is_ok() {
        assert!(!raw.contains(".."), "{raw:?}");
        let real = squeeze(raw, win32);
        let below = real.get(3..).unwrap_or("");
        assert!(below.contains('\\'), "{raw:?}");
        assert!(!below.starts_with("windows\\"), "{raw:?}");
        assert!(
            validate_delete_path(&real).is_ok(),
            "{raw:?} được nhận nhưng {real:?} thì không"
        );
    }
    if validate_delete_key(raw).is_ok() {
        let real = squeeze(raw, |s| s);
        for hive in ["hklm", "hkey_local_machine"] {
            assert!(
                !real.starts_with(&format!("{hive}\\system\\currentcontrolset\\services")),
                "{raw:?}"
            );
        }
        // Khoảng trắng cuối là một phần của tên khoá, `validate` cắt khoảng trắng ngoài cùng nên không so được.
        if real == real.trim() {
            assert!(
                validate_delete_key(&real).is_ok(),
                "{raw:?} được nhận nhưng {real:?} thì không"
            );
        }
    }
    let _ = validate_delete_value(raw);
});
