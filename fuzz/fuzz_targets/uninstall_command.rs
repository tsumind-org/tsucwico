//! `UninstallString` do phần mềm khác ghi vào registry: không panic, không thêm tham số cho loại chưa rõ.
#![no_main]

use cwico_win::cmdline::{classify, make_silent, parse, tokenize, InstallerKind};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|raw: &str| {
    let _ = tokenize(raw);
    let _ = cwico_win::env::expand_path(raw);
    let Ok(parsed) = parse(raw) else { return };
    let (silent, _) = make_silent(&parsed);
    assert_eq!(silent.program, parsed.program);
    assert!(silent.args.len() >= parsed.args.len());
    if classify(&parsed) == InstallerKind::Unknown {
        assert_eq!(silent.args, parsed.args);
    }
});
