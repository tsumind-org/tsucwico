//! Gói cập nhật, chữ ký và phiên bản trong `latest.json`: không panic; không có khoá riêng thì không gói nào đạt.
#![no_main]

use cwico_core::selfupdate::verify_package;
use libfuzzer_sys::fuzz_target;

/// Khoá công khai của updater trong bản phát hành.
const CONF: &str = include_str!("../../app/src-tauri/tauri.conf.json");

fuzz_target!(|input: (&str, &str, &str, &[u8])| {
    let (signature, pubkey, version, package) = input;
    let pinned = CONF
        .split_once("\"pubkey\"")
        .and_then(|(_, rest)| rest.split('"').nth(1))
        .expect("tauri.conf.json có pubkey");
    assert!(verify_package(package, signature, pinned, version, "26.11.1901").is_err());
    let _ = verify_package(package, signature, pubkey, version, version);
});
