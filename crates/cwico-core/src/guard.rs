//! Guard rails for destructive filesystem and registry operations.
//!
//! The deep-clean engine deletes directories that a safety rule or an
//! `InstallLocation` pointed at. Those inputs come from the registry, which
//! means they come from software vendors, which means they are occasionally
//! wrong - an `InstallLocation` of `C:\` is a real thing that ships in real
//! products. A single unchecked `remove_dir_all` on such a value destroys the
//! machine.
//!
//! Every path and every registry key therefore passes through this module
//! before anything is removed. The checks are pure string logic so they run
//! identically on the Windows target and in tests on any host.

use crate::error::{Error, Result};

/// Directories that must never be deleted, nor have their parents deleted.
/// Compared case-insensitively after normalisation, with the drive letter
/// replaced by `?:` so the rules hold on any system drive.
const PROTECTED_DIRS: &[&str] = &[
    r"?:",
    r"?:\",
    r"?:\windows",
    r"?:\windows\system32",
    r"?:\windows\syswow64",
    r"?:\windows\winsxs",
    r"?:\windows\system",
    r"?:\windows\fonts",
    r"?:\windows\boot",
    r"?:\windows\inf",
    r"?:\windows\servicing",
    r"?:\windows\assembly",
    r"?:\windows\microsoft.net",
    r"?:\windows\temp",
    r"?:\program files",
    r"?:\program files (x86)",
    r"?:\program files\common files",
    r"?:\program files (x86)\common files",
    r"?:\program files\windowsapps",
    r"?:\programdata",
    r"?:\programdata\microsoft",
    r"?:\programdata\microsoft\windows",
    r"?:\programdata\package cache",
    r"?:\users",
    r"?:\users\public",
    r"?:\users\default",
    r"?:\perflogs",
    r"?:\recovery",
    r"?:\$recycle.bin",
    r"?:\system volume information",
    r"?:\boot",
    r"?:\efi",
];

/// Leaf folder names that are never safe to delete wherever they appear:
/// they are shared containers, not one product's residue. Deleting
/// `...\AppData\Local` takes every application's state with it.
const PROTECTED_LEAF_NAMES: &[&str] = &[
    "appdata",
    "local",
    "locallow",
    "roaming",
    "packages",
    "temp",
    "tmp",
    "programs",
    "start menu",
    "startup",
    "public",
    "default",
    "common files",
    "windowsapps",
];

/// Known folders under a user profile. These hold the user's own documents,
/// so nothing below them is application residue and the whole subtree is off
/// limits - an `InstallLocation` pointing at `C:\Users\me\Documents\App`
/// means the user installed into their documents, not that we may delete it.
///
/// Note this is deliberately narrower than the leaf-name list: a folder
/// *named* `OneDrive` deep under `AppData\Local\Microsoft` is the OneDrive
/// client's own residue and is perfectly safe to remove; `C:\Users\me\OneDrive`
/// is the user's synced files and is not.
const USER_DATA_FOLDERS: &[&str] = &[
    "desktop",
    "documents",
    "downloads",
    "pictures",
    "videos",
    "music",
    "favorites",
    "contacts",
    "links",
    "searches",
    "saved games",
    "3d objects",
    "onedrive",
];

/// Trees Windows itself owns outside its own folder; off limits at every depth.
const SYSTEM_TREES: &[&str] = &[
    r"?:\efi\",
    r"?:\boot\",
    r"?:\recovery\",
    r"?:\system volume information\",
    r"?:\$recycle.bin\",
    r"?:\program files\windowsapps\",
    r"?:\program files\windows defender",
    r"?:\program files (x86)\windows defender",
    r"?:\programdata\microsoft\windows defender",
];

/// Registry hives and keys that must never be deleted.
const PROTECTED_KEYS: &[&str] = &[
    r"hkey_local_machine",
    r"hkey_current_user",
    r"hkey_classes_root",
    r"hkey_users",
    r"hkey_current_config",
    r"hklm",
    r"hkcu",
    r"hkcr",
    r"hku",
    r"hkcc",
    r"hklm\software",
    r"hklm\software\microsoft",
    r"hklm\software\microsoft\windows",
    r"hklm\software\microsoft\windows nt",
    r"hklm\software\microsoft\windows nt\currentversion",
    r"hklm\software\microsoft\windows\currentversion",
    r"hklm\software\wow6432node",
    r"hklm\software\wow6432node\microsoft",
    r"hklm\software\classes",
    r"hklm\system",
    r"hklm\system\currentcontrolset",
    r"hklm\system\currentcontrolset\services",
    r"hklm\system\currentcontrolset\control",
    r"hklm\hardware",
    r"hklm\sam",
    r"hklm\security",
    r"hklm\bcd00000000",
    r"hkcu\software",
    r"hkcu\software\microsoft",
    r"hkcu\software\microsoft\windows",
    r"hkcu\software\microsoft\windows\currentversion",
    r"hkcu\software\classes",
    r"hkcu\control panel",
    r"hkcu\environment",
];

/// Shared containers just below keys that are otherwise fair game: one
/// product's entry in them may go, the container may not. Checked in the
/// canonical form of [`normalize_key`], so HKLM also covers WOW6432Node.
const PROTECTED_KEY_CONTAINERS: &[&str] = &[
    r"hklm\software\microsoft\windows\currentversion\uninstall",
    r"hklm\software\microsoft\windows\currentversion\run",
    r"hklm\software\microsoft\windows\currentversion\runonce",
    r"hklm\software\microsoft\windows\currentversion\explorer",
    r"hklm\software\microsoft\windows\currentversion\policies",
    r"hklm\software\microsoft\windows\currentversion\app paths",
    r"hklm\software\policies",
    r"hklm\software\policies\microsoft",
    r"hklm\software\classes\clsid",
    r"hklm\software\classes\interface",
    r"hklm\software\classes\typelib",
    r"hklm\software\classes\appid",
    r"hkcu\software\microsoft\windows\currentversion\uninstall",
    r"hkcu\software\microsoft\windows\currentversion\run",
    r"hkcu\software\microsoft\windows\currentversion\runonce",
    r"hkcu\software\microsoft\windows\currentversion\explorer",
    r"hkcu\software\microsoft\windows\currentversion\policies",
    r"hkcu\software\policies",
    r"hkcu\software\policies\microsoft",
    r"hklm\software\classes\installer",
    r"hklm\software\classes\directory",
    r"hklm\software\microsoft\windows\currentversion\installer",
    r"hklm\software\clients",
    r"hklm\software\registeredapplications",
    r"hklm\software\microsoft\windows nt\currentversion\winlogon",
    r"hklm\software\microsoft\windows nt\currentversion\profilelist",
    r"hklm\software\microsoft\windows nt\currentversion\image file execution options",
    r"hkcu\software\classes\local settings",
    r"hkcu\software\classes\clsid",
    r"hkcu\software\classes\interface",
    r"hkcu\software\classes\typelib",
    r"hkcu\software\classes\appid",
];

/// Minimum number of path segments below the drive root. `C:\Foo` (1) is
/// rejected; `C:\Program Files\Vendor` (2) is accepted.
const MIN_PATH_DEPTH: usize = 2;

/// Minimum number of key segments below the hive. `HKLM\Software` (1) is
/// rejected; `HKLM\Software\Vendor` (2) is accepted.
const MIN_KEY_DEPTH: usize = 2;

/// Normalise a Windows path for comparison: lowercase, forward slashes folded
/// to backslashes, trailing separators and duplicate separators removed, and
/// the drive letter replaced by `?` so rules are drive-agnostic.
fn normalize_path(raw: &str) -> String {
    let lowered = raw.trim().replace('/', "\\").to_lowercase();
    let mut out = String::with_capacity(lowered.len());
    let mut prev_sep = false;
    for ch in lowered.chars() {
        if ch == '\\' {
            if !prev_sep {
                out.push(ch);
            }
            prev_sep = true;
        } else {
            out.push(ch);
            prev_sep = false;
        }
    }
    while out.len() > 3 && out.ends_with('\\') {
        out.pop();
    }
    // `c:\foo` -> `?:\foo`
    let bytes: Vec<char> = out.chars().collect();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == ':' {
        out.replace_range(0..1, "?");
    }
    out
}

/// Canonical form of a registry key: lowercase, short hive name, single
/// separators, and one spelling for the several names Windows gives the same
/// key (`WOW6432Node`, `ControlSet001`, `HKEY_USERS\<SID>`, `HKCR`).
fn normalize_key(raw: &str) -> String {
    let lowered = raw.trim().replace('/', "\\").to_lowercase();
    let mut segs: Vec<&str> = lowered.split('\\').filter(|s| !s.is_empty()).collect();
    if segs.first() == Some(&"computer") {
        segs.remove(0);
    }
    let Some(hive) = segs.first_mut() else {
        return String::new();
    };
    *hive = match *hive {
        "hkey_local_machine" => "hklm",
        "hkey_current_user" => "hkcu",
        "hkey_classes_root" => "hkcr",
        "hkey_users" => "hku",
        "hkey_current_config" => "hkcc",
        other => other,
    };
    // Two segments stay as they are: too close to the hive root either way.
    if segs.len() > 2 && segs[0] == "hku" {
        // A user's hive by SID; `<SID>_Classes` is its Software\Classes.
        let classes = segs[1].ends_with("_classes");
        segs.splice(0..2, ["hkcu"]);
        if classes {
            segs.splice(1..1, ["software", "classes"]);
        }
    }
    if segs.len() > 2 && segs[0] == "hkcr" {
        segs.splice(0..1, ["hklm", "software", "classes"]);
    }
    if segs.len() > 2
        && segs[0] == "hklm"
        && segs[1] == "system"
        && segs[2].starts_with("controlset")
    {
        segs[2] = "currentcontrolset";
    }
    // Keep a trailing `WOW6432Node`: the node itself is a protected key.
    let views = ["wow6432node", "wowaa32node"];
    if segs.last().is_some_and(|s| !views.contains(s)) {
        segs.retain(|s| !views.contains(s));
    }
    segs.join("\\")
}

/// Whether deleting `a` could touch `b`: the same key, or one inside the other.
pub fn keys_overlap(a: &str, b: &str) -> bool {
    let (a, b) = (normalize_key(a), normalize_key(b));
    a == b || a.starts_with(&format!("{b}\\")) || b.starts_with(&format!("{a}\\"))
}

/// Why `raw` is not a plain spelling of a path. Win32 drops trailing dots and
/// spaces from every segment, resolves `.`, expands 8.3 short names and reads
/// `name:stream`, so comparing such a path with the protected list proves
/// nothing. Genuine residue never needs these; refuse instead of guessing.
fn odd_spelling(raw: &str) -> Option<&'static str> {
    if raw.chars().any(char::is_control) {
        return Some("có ký tự điều khiển");
    }
    // Past the drive (`C:`); a path without one is refused by the caller.
    let mut chars = raw.trim().chars();
    chars.by_ref().take(2).for_each(drop);
    let rest = chars.as_str();
    if rest.contains([':', '"', '<', '>', '|']) {
        return Some("có ký tự không hợp lệ trong đường dẫn");
    }
    for seg in rest.split(['\\', '/']).filter(|s| !s.is_empty()) {
        if seg.ends_with('.') || seg.ends_with(char::is_whitespace) {
            return Some("có tên thư mục kết thúc bằng dấu chấm hoặc khoảng trắng");
        }
        if seg
            .split('~')
            .skip(1)
            .any(|t| t.starts_with(|c: char| c.is_ascii_digit()))
        {
            return Some("dùng tên rút gọn 8.3 nên không xác định được thư mục thật");
        }
    }
    None
}

fn segments(normalized: &str) -> Vec<&str> {
    normalized
        .split('\\')
        .filter(|s| !s.is_empty() && *s != "?:")
        .collect()
}

/// Reject a filesystem path that must not be deleted.
///
/// The input may still contain unexpanded `%VARS%`; expand them first, because
/// an unexpanded variable collapses to a short, dangerous path.
pub fn validate_delete_path(raw: &str) -> Result<()> {
    let reject = |reason: &str| {
        Err(Error::UnsafeDeleteTarget {
            path: raw.into(),
            reason: reason.to_string(),
        })
    };

    if raw.trim().is_empty() {
        return reject("đường dẫn trống");
    }
    if raw.contains('%') {
        return reject("còn biến môi trường chưa được thay");
    }
    if raw.contains("..") {
        return reject("có phần đi ngược lên thư mục cha");
    }
    if raw.contains('*') || raw.contains('?') {
        return reject("có ký tự đại diện; dọn sâu chỉ xoá đúng đường dẫn cụ thể");
    }

    if let Some(reason) = odd_spelling(raw) {
        return reject(reason);
    }

    let norm = normalize_path(raw);

    // UNC and device paths are out of scope and too easy to get wrong.
    if norm.starts_with("\\\\") {
        return reject("không xoá đường dẫn mạng (UNC) hay đường dẫn thiết bị");
    }
    if !(norm.len() >= 3 && norm.starts_with("?:\\")) {
        return reject("không phải đường dẫn đầy đủ trên ổ của máy");
    }

    for protected in PROTECTED_DIRS {
        if norm == *protected {
            return reject("thư mục hệ thống được bảo vệ");
        }
        // Deleting a parent of a protected directory takes it with it.
        if protected.starts_with(&format!("{norm}\\")) {
            return reject("là thư mục cha của thư mục hệ thống được bảo vệ");
        }
    }

    // Nothing below the Windows folder is application residue.
    if norm.starts_with(r"?:\windows\") {
        return reject("nằm trong thư mục Windows");
    }
    if SYSTEM_TREES.iter().any(|t| norm.starts_with(t)) {
        return reject("nằm trong vùng khởi động, khôi phục hoặc bảo mật của Windows");
    }

    let segs = segments(&norm);
    if segs.len() < MIN_PATH_DEPTH {
        return reject("quá gần gốc ổ đĩa");
    }

    if let Some(leaf) = segs.last() {
        if PROTECTED_LEAF_NAMES.contains(leaf) {
            return reject("trỏ tới thư mục dữ liệu người dùng hoặc thư mục hệ thống dùng chung");
        }
    }

    // `C:\Users\<name>` and `C:\Users\<name>\AppData\<Local|Roaming>` are
    // containers, not residue; only things below them may be removed.
    if segs.first() == Some(&"users") {
        if segs.len() < 4 {
            return reject("trỏ tới gốc hồ sơ người dùng hoặc thư mục cá nhân");
        }
        if segs.len() == 4 && segs[2] == "appdata" {
            return reject("trỏ tới gốc AppData");
        }
        let shared = match segs.len() {
            5 => segs[4] == "microsoft",
            6 => segs[4] == "microsoft" && segs[5] == "windows",
            _ => false,
        };
        if segs[2] == "appdata" && shared {
            return reject("trỏ tới thư mục dữ liệu dùng chung của Windows");
        }
        // Anything under Documents, Desktop, OneDrive… is the user's data.
        // A work account syncs to `OneDrive - <Organisation>`.
        if USER_DATA_FOLDERS.contains(&segs[2]) || segs[2].starts_with("onedrive - ") {
            return reject("trỏ tới thư mục dữ liệu riêng của người dùng");
        }
    }

    Ok(())
}

/// Reject a registry key that must not be deleted.
pub fn validate_delete_key(raw: &str) -> Result<()> {
    let reject = |reason: &str| {
        Err(Error::UnsafeDeleteTarget {
            path: raw.into(),
            reason: reason.to_string(),
        })
    };

    if raw.trim().is_empty() {
        return reject("khoá registry trống");
    }
    if raw.contains('*') || raw.contains('?') {
        return reject("có ký tự đại diện; dọn sâu chỉ xoá đúng khoá cụ thể");
    }

    if raw.chars().any(char::is_control) {
        return reject("có ký tự điều khiển");
    }

    let norm = normalize_key(raw);

    for protected in PROTECTED_KEYS.iter().chain(PROTECTED_KEY_CONTAINERS) {
        if norm == *protected {
            return reject("khoá registry được bảo vệ");
        }
        if protected.starts_with(&format!("{norm}\\")) {
            return reject("là khoá cha của khoá registry được bảo vệ");
        }
    }

    let segs: Vec<&str> = norm.split('\\').filter(|s| !s.is_empty()).collect();
    // The 32-bit view of a hive is a container wherever it appears.
    if matches!(segs.last(), Some(&"wow6432node" | &"wowaa32node")) {
        return reject("là vùng registry 32-bit dùng chung");
    }
    if segs.len() < MIN_KEY_DEPTH + 1 {
        return reject("quá gần gốc nhánh registry");
    }

    // The service control database is off limits at every depth. A service
    // key *is* the service; a subkey under it holds the parameters the
    // service needs to start. Services are turned off through the service
    // control manager, which is reversible - deep clean has no business here.
    if norm.starts_with(r"hklm\system\currentcontrolset\services") {
        return reject("trỏ tới cơ sở dữ liệu dịch vụ; hãy tắt dịch vụ thay vì xoá");
    }

    // Nor in the rest of the machine's own hives: boot, drivers, accounts.
    if [
        r"hklm\system\",
        r"hklm\bcd",
        r"hklm\sam\",
        r"hklm\security\",
    ]
    .iter()
    .any(|t| norm.starts_with(t))
    {
        return reject("trỏ tới cấu hình khởi động, thiết bị hoặc tài khoản của Windows");
    }

    Ok(())
}

/// Validate a `KEY::ValueName` pair used by `DeepCleanRegistry`.
pub fn validate_delete_value(raw: &str) -> Result<(String, String)> {
    let Some((key, value)) = raw.split_once("::") else {
        return Err(Error::UnsafeDeleteTarget {
            path: raw.into(),
            reason: "phải có dạng `KEY::ValueName`".into(),
        });
    };
    if raw.chars().any(char::is_control) {
        return Err(Error::UnsafeDeleteTarget {
            path: raw.into(),
            reason: "có ký tự điều khiển".into(),
        });
    }
    if value.trim().is_empty() {
        return Err(Error::UnsafeDeleteTarget {
            path: raw.into(),
            reason: "tên giá trị trống".into(),
        });
    }
    // Deleting a *value* is far less destructive than deleting a key, so the
    // depth rule is relaxed - but the hive roots are still off limits.
    let norm = normalize_key(key);
    let segs: Vec<&str> = norm.split('\\').filter(|s| !s.is_empty()).collect();
    if segs.len() < 2 {
        return Err(Error::UnsafeDeleteTarget {
            path: raw.into(),
            reason: "giá trị nằm ngay dưới gốc nhánh registry".into(),
        });
    }
    Ok((key.to_string(), value.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[track_caller]
    fn assert_rejected(path: &str) {
        assert!(
            validate_delete_path(path).is_err(),
            "`{path}` must be rejected as a delete target"
        );
    }

    #[track_caller]
    fn assert_allowed(path: &str) {
        validate_delete_path(path)
            .unwrap_or_else(|e| panic!("`{path}` should be deletable, got: {e}"));
    }

    #[test]
    fn drive_roots_and_system_dirs_are_rejected() {
        for p in [
            r"C:\",
            r"C:",
            r"D:\",
            r"C:\Windows",
            r"C:\Windows\System32",
            r"C:\Windows\SysWOW64",
            r"C:\Windows\WinSxS",
            r"C:\Program Files",
            r"C:\Program Files (x86)",
            r"C:\ProgramData",
            r"C:\Users",
            r"C:\Users\Public",
            r"C:\$Recycle.Bin",
            r"C:\System Volume Information",
        ] {
            assert_rejected(p);
        }
    }

    #[test]
    fn case_and_separator_variations_do_not_bypass_the_guard() {
        for p in [
            r"c:\windows\system32",
            r"C:/Windows/System32",
            r"C:\WINDOWS\\SYSTEM32\",
            r"C:\Windows\System32\",
            r"c:/WINDOWS/system32//",
        ] {
            assert_rejected(p);
        }
    }

    #[test]
    fn spellings_windows_resolves_elsewhere_are_rejected() {
        for p in [
            r"C:\Windows.\System32",
            r"C:\Windows \System32.",
            r"C:\Windows\.\System32",
            r"C:\Windows\System32\.",
            r"C:\Program Files.\Common Files.",
            r"C:\Users\me\Documents \x",
            r"C:\PROGRA~1\COMMON~1",
            r"C:\Windows\System32:x",
            r"C:\Windows\System32\drivers",
            "C:\\Program Files\\App\0",
            r"\\?\C:\Vendor\App",
            r"\\.\C:\Vendor\App",
        ] {
            assert_rejected(p);
        }
        assert_allowed(r" C:\Program Files\Vendor\App 2.0\ ");
        assert_allowed(r"C:\Program Files\Vendor\.cache~old");
    }

    #[test]
    fn a_folder_named_like_a_known_folder_is_still_residue_when_deep_in_appdata() {
        // The distinction the guard has to get right: the user's synced
        // OneDrive files are untouchable, the OneDrive client's own state
        // folder is exactly what deep clean exists to remove.
        assert_rejected(r"C:\Users\tsumind\OneDrive");
        assert_rejected(r"C:\Users\tsumind\OneDrive\Work");
        assert_allowed(r"C:\Users\tsumind\AppData\Local\Microsoft\OneDrive");
        assert_allowed(r"C:\ProgramData\Microsoft OneDrive");
    }

    #[test]
    fn shared_containers_are_rejected_but_their_children_are_not() {
        assert_rejected(r"C:\Users\tsumind\AppData\Local\Packages");
        assert_allowed(
            r"C:\Users\tsumind\AppData\Local\Packages\Microsoft.YourPhone_8wekyb3d8bbwe",
        );
        assert_rejected(r"C:\Users\tsumind\AppData\Local\Temp");
        assert_rejected(r"C:\Users\tsumind\AppData\Roaming\Microsoft\Windows\Start Menu\Programs");
    }

    #[test]
    fn anything_under_the_users_own_data_folders_is_rejected() {
        for p in [
            r"C:\Users\tsumind\Documents\MyApp",
            r"C:\Users\tsumind\Desktop\Installer",
            r"C:\Users\tsumind\Downloads\vendor\cache",
            r"C:\Users\tsumind\Pictures\App Cache",
        ] {
            assert_rejected(p);
        }
    }

    #[test]
    fn user_profile_roots_and_known_folders_are_rejected() {
        for p in [
            r"C:\Users\tsumind",
            r"C:\Users\tsumind\Desktop",
            r"C:\Users\tsumind\Documents",
            r"C:\Users\tsumind\Downloads",
            r"C:\Users\tsumind\AppData",
            r"C:\Users\tsumind\AppData\Local",
            r"C:\Users\tsumind\AppData\Roaming",
            r"C:\Users\tsumind\OneDrive",
        ] {
            assert_rejected(p);
        }
    }

    #[test]
    fn genuine_application_residue_is_allowed() {
        for p in [
            r"C:\Users\tsumind\AppData\Local\Microsoft\OneDrive",
            r"C:\Users\tsumind\AppData\Roaming\Skype",
            r"C:\Program Files\Vendor\Product",
            r"C:\Program Files (x86)\Vendor\Product",
            r"C:\ProgramData\Microsoft OneDrive",
            r"D:\Games\SomeGame",
        ] {
            assert_allowed(p);
        }
    }

    #[test]
    fn unexpanded_variables_and_traversal_are_rejected() {
        assert_rejected(r"%LOCALAPPDATA%\Microsoft\OneDrive");
        assert_rejected(r"C:\Program Files\Vendor\..\..\Windows");
        assert_rejected(r"C:\Program Files\*");
        assert_rejected(r"\\server\share\folder");
        assert_rejected("");
        assert_rejected("   ");
    }

    #[test]
    fn a_parent_of_a_protected_dir_is_rejected() {
        // Deleting C:\Windows would take System32 with it; both are listed,
        // but the parent rule is what catches unlisted intermediates.
        assert_rejected(r"C:\Program Files\Common Files");
    }

    #[test]
    fn relative_paths_are_rejected() {
        assert_rejected(r"Windows\System32");
        assert_rejected(r"\Windows");
        assert_rejected("just-a-name");
    }

    #[track_caller]
    fn assert_key_rejected(key: &str) {
        assert!(
            validate_delete_key(key).is_err(),
            "`{key}` must be rejected as a registry delete target"
        );
    }

    #[test]
    fn hive_roots_and_core_keys_are_rejected() {
        for k in [
            r"HKLM",
            r"HKEY_LOCAL_MACHINE",
            r"HKLM\SOFTWARE",
            r"HKLM\SOFTWARE\Microsoft",
            r"HKLM\SOFTWARE\Microsoft\Windows",
            r"HKLM\SYSTEM\CurrentControlSet",
            r"HKLM\SYSTEM\CurrentControlSet\Services",
            r"HKEY_CURRENT_USER\Software",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion",
            r"HKLM\SAM",
            r"HKLM\SECURITY",
        ] {
            assert_key_rejected(k);
        }
    }

    #[test]
    fn the_service_database_is_rejected_at_every_depth() {
        for k in [
            r"HKLM\SYSTEM\CurrentControlSet\Services",
            r"HKLM\SYSTEM\CurrentControlSet\Services\Fax",
            r"HKLM\SYSTEM\CurrentControlSet\Services\WinDefend",
            r"HKLM\SYSTEM\CurrentControlSet\Services\Foo\Parameters",
            r"hklm\system\currentcontrolset\services\bar\deep\nested",
        ] {
            assert_key_rejected(k);
        }
    }

    #[test]
    fn other_names_of_a_protected_key_are_rejected() {
        for k in [
            r"HKLM\SOFTWARE\\Microsoft\Windows",
            r"HKLM\\SOFTWARE\Microsoft",
            r"Computer\HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft",
            r"HKLM\SOFTWARE\WOW6432Node",
            r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows",
            r"HKLM\SYSTEM\ControlSet001\Services\Foo\Parameters",
            r"HKLM\SYSTEM\\CurrentControlSet\Services\Foo",
            r"HKU\S-1-5-21-1\Software\Microsoft\Windows",
            r"HKEY_USERS\S-1-5-21-1_Classes\CLSID",
            r"HKCR\CLSID",
            r"HKCR\.exe",
            r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
            r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
            "HKLM\\SOFTWARE\\Vendor\0",
        ] {
            assert_key_rejected(k);
        }
    }

    #[test]
    fn the_device_registration_database_is_rejected() {
        assert_key_rejected(r"HKLM\SYSTEM\CurrentControlSet\Enum\PCI\VEN_10DE");
        assert_key_rejected(
            r"HKLM\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}",
        );
    }

    #[test]
    fn vendor_keys_are_allowed() {
        for k in [
            r"HKCU\Software\Microsoft\OneDrive",
            r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\MyApp",
            r"HKCU\Software\Vendor\Product",
            r"HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\Vendor\Product",
        ] {
            validate_delete_key(k).unwrap_or_else(|e| panic!("`{k}` should be deletable: {e}"));
        }
    }

    #[test]
    fn hklm_and_hkey_local_machine_spellings_are_equivalent() {
        assert!(validate_delete_key(r"HKEY_LOCAL_MACHINE\SOFTWARE").is_err());
        assert!(validate_delete_key(r"hklm\software").is_err());
    }

    #[test]
    fn registry_values_parse_and_reject_hive_level_writes() {
        let (key, value) =
            validate_delete_value(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run::OneDrive")
                .unwrap();
        assert!(key.ends_with("Run"));
        assert_eq!(value, "OneDrive");

        assert!(validate_delete_value(r"HKCU\Software\Microsoft\Run").is_err());
        assert!(validate_delete_value(r"HKLM::Something").is_err());
        assert!(validate_delete_value(r"HKCU\Software\Vendor::").is_err());
    }

    #[test]
    fn windows_own_trees_and_containers_are_rejected() {
        for p in [
            r"C:\EFI\Microsoft",
            r"C:\Boot\Fonts",
            r"C:\Recovery\WindowsRE",
            r"C:\System Volume Information\x",
            r"C:\Program Files\Windows Defender",
            r"C:\Users\me\AppData\Local\Microsoft",
            r"C:\Users\me\AppData\Roaming\Microsoft\Windows",
            r"C:\Program Files (x86)\Windows Defender",
            r"C:\Users\me\OneDrive - Contoso\App",
        ] {
            assert_rejected(p);
        }
        assert_allowed(r"C:\Users\me\AppData\Local\Microsoft\OneDrive");
        for k in [
            r"HKCU\Software\WOW6432Node",
            r"HKLM\SOFTWARE\Classes\WOW6432Node",
            r"HKLM\SYSTEM\MountedDevices",
            r"HKLM\SOFTWARE\WowAA32Node\Classes\CLSID",
            r"HKLM\SOFTWARE\Classes\Directory",
            r"HKLM\SYSTEM\CurrentControlSet\Control\Lsa",
            r"HKLM\SOFTWARE\Classes\Installer",
            r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon",
        ] {
            assert!(validate_delete_key(k).is_err(), "{k}");
        }
        assert!(validate_delete_key(r"HKLM\SOFTWARE\WOW6432Node\Vendor\App").is_ok());
        assert!(validate_delete_value("HKCU\\Software\\App\0x::v").is_err());
    }

    #[test]
    fn overlapping_keys_are_recognised_in_any_spelling() {
        assert!(keys_overlap(
            r"HKLM\SOFTWARE\App",
            r"hkey_local_machine\software\WOW6432Node\app"
        ));
        assert!(keys_overlap(r"HKCU\Software\App", r"HKCU\Software\App\Sub"));
        assert!(!keys_overlap(r"HKCU\Software\App", r"HKCU\Software\App2"));
    }
}
