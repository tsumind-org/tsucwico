//! The Windows half of the one-click update (APP_INTEGRITY 2.7, PLAN
//! HD-0073): where the installer may be staged, and the one UAC prompt.
//! The checks themselves are `cwico_core::selfupdate`.

use std::ffi::OsStr;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use windows::core::{HRESULT, PCWSTR};
use windows::Win32::Foundation::{LocalFree, ERROR_CANCELLED, HLOCAL};
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
use windows::Win32::Storage::FileSystem::CreateDirectoryW;
use windows::Win32::System::Com::{
    CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
};
use windows::Win32::UI::Shell::{
    FOLDERID_ProgramFiles, SHGetKnownFolderPath, ShellExecuteExW, KF_FLAG_DEFAULT,
    SEE_MASK_NOASYNC, SHELLEXECUTEINFOW,
};

/// `C:\Program Files`, from the known-folder registry under HKLM - not from
/// `%ProgramFiles%`, which the user's own environment could redefine.
pub fn program_files() -> io::Result<PathBuf> {
    // SAFETY: on success the shell allocates the string; it is copied out and
    // freed with `CoTaskMemFree` on every path.
    unsafe {
        let raw = SHGetKnownFolderPath(&FOLDERID_ProgramFiles, KF_FLAG_DEFAULT, None)
            .map_err(|e| io::Error::other(format!("SHGetKnownFolderPath: {e}")))?;
        let text = raw.to_string();
        CoTaskMemFree(Some(raw.0 as *const core::ffi::c_void));
        text.map(PathBuf::from)
            .map_err(|_| io::Error::other("đường dẫn Program Files không phải UTF-16 hợp lệ"))
    }
}

/// `<install dir>\updates` for the running executable - but only when the
/// install folder sits strictly inside Program Files, which only
/// administrators can write. Anywhere else (a portable copy, a custom folder
/// picked at install time) the staged installer could be replaced before it
/// runs elevated, so the caller falls back to "Tải thủ công".
pub fn package_dir(exe: &Path) -> io::Result<PathBuf> {
    let install = exe
        .parent()
        .ok_or_else(|| io::Error::other("tệp chương trình không có thư mục cha"))?;
    let install = std::fs::canonicalize(install)?;
    let root = std::fs::canonicalize(program_files()?)?;
    if install == root || !install.starts_with(&root) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("{} không nằm trong Program Files", install.display()),
        ));
    }
    Ok(install.join(cwico_core::selfupdate::PACKAGE_DIR))
}

/// Owner Administrators; DACL protected (nothing inherited from the install
/// folder) granting full control to SYSTEM and Administrators only, inherited
/// by `tmp\` and the staged file.
const STAGING_SDDL: &str = "O:BAD:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)";

/// (Re)create `dir` with [`STAGING_SDDL`]. Called by the elevated instance
/// before `cwico_core::selfupdate::stage`, so the staging folder does not rely
/// on whatever ACL the install folder has (a custom folder inside Program
/// Files may let users write). A folder that is already there - possibly made
/// by someone else - is emptied and removed first; failing that, the update
/// stops.
pub fn create_staging_dir(dir: &Path) -> io::Result<()> {
    if std::fs::symlink_metadata(dir).is_ok() {
        cwico_core::selfupdate::clear(dir).map_err(|e| io::Error::other(e.to_string()))?;
        std::fs::remove_dir(dir)?;
    }
    let sddl = wide(OsStr::new(STAGING_SDDL));
    let path = wide(dir.as_os_str());
    // SAFETY: the descriptor is allocated by the conversion call and freed with
    // `LocalFree` on every path; the strings outlive both calls.
    unsafe {
        let mut sd = PSECURITY_DESCRIPTOR::default();
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR(sddl.as_ptr()),
            SDDL_REVISION_1,
            &mut sd,
            None,
        )
        .map_err(|e| io::Error::other(format!("bộ mô tả bảo mật: {e}")))?;
        let attrs = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: sd.0,
            bInheritHandle: false.into(),
        };
        let made = CreateDirectoryW(PCWSTR(path.as_ptr()), Some(&attrs));
        let _ = LocalFree(Some(HLOCAL(sd.0)));
        made.map_err(|e| io::Error::other(format!("CreateDirectoryW: {e}")))
    }
}

/// Why relaunching elevated did not happen.
#[derive(Debug)]
pub enum RelaunchError {
    /// The user answered "No" to the UAC prompt.
    Declined,
    Other(io::Error),
}

/// Start `exe args` elevated (`runas`): one UAC prompt. Returns once the
/// elevated process has started; the caller then exits.
///
/// Blocks while the prompt is up: call it from a blocking thread. COM is
/// initialised on that thread as `ShellExecuteExW` requires.
pub fn relaunch_elevated(exe: &Path, args: &str) -> Result<(), RelaunchError> {
    // SAFETY: paired with `CoUninitialize` below whatever the outcome.
    let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
    let result = shell_runas(exe, args);
    if com.is_ok() {
        // SAFETY: only when this call initialised COM on this thread.
        unsafe { CoUninitialize() };
    }
    result
}

fn shell_runas(exe: &Path, args: &str) -> Result<(), RelaunchError> {
    let verb = wide(OsStr::new("runas"));
    let file = wide(exe.as_os_str());
    let params = wide(OsStr::new(args));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC,
        lpVerb: PCWSTR(verb.as_ptr()),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(params.as_ptr()),
        nShow: 1, // SW_SHOWNORMAL
        ..Default::default()
    };
    // SAFETY: every string outlives the call; `info` is fully initialised.
    match unsafe { ShellExecuteExW(&mut info) } {
        Ok(()) => Ok(()),
        Err(e) if e.code() == HRESULT::from_win32(ERROR_CANCELLED.0) => {
            Err(RelaunchError::Declined)
        }
        Err(e) => Err(RelaunchError::Other(io::Error::other(e.to_string()))),
    }
}

fn wide(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}
