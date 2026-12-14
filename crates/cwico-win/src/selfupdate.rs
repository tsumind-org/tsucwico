//! The Windows half of the one-click update (APP_INTEGRITY 2.7, PLAN
//! HD-0073): where the installer may be staged, and the one UAC prompt.
//! The checks themselves are `cwico_core::selfupdate`.

use std::ffi::OsStr;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use windows::core::{HRESULT, PCWSTR};
use windows::Win32::Foundation::ERROR_CANCELLED;
use windows::Win32::System::Com::CoTaskMemFree;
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
            .map_err(|_| io::Error::other("Program Files path is not valid UTF-16"))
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
        .ok_or_else(|| io::Error::other("the executable has no parent folder"))?;
    let install = std::fs::canonicalize(install)?;
    let root = std::fs::canonicalize(program_files()?)?;
    if install == root || !install.starts_with(&root) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("{} is not inside Program Files", install.display()),
        ));
    }
    Ok(install.join(cwico_core::selfupdate::PACKAGE_DIR))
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
pub fn relaunch_elevated(exe: &Path, args: &str) -> Result<(), RelaunchError> {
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
