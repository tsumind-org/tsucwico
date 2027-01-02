; Tsu Cwico - NSIS installer hooks (docs/adr/0001-ten-san-pham-tsu-cwico.md,
; docs/adr/0004-bo-msi-mot-bo-cai.md).
;
; The installer runs elevated (installMode perMachine, ADR-0004), so everything
; below may touch HKLM, Program Files and the all-users Start menu.
;
; 1. Old NSIS install named "tsudev-cwico" (up to 26.11.1002). Tauri keys its
;    NSIS installer on productName - uninstall entry, install folder, Start menu
;    shortcut - so the first "Tsu Cwico" setup does not see the old install and
;    would put a second copy beside it. That includes the mandatory in-app
;    update, which runs this setup with /UPDATE. Remove it by running its own
;    uninstaller silently with /UPDATE: that flag keeps the user's data and
;    autostart entry (the uninstaller only deletes app data when it is NOT
;    updating), exactly as a normal version-to-version update does. Backups in
;    %LOCALAPPDATA%\tsudev-cwico\backups are never touched by the uninstaller.
;
; 2. Any MSI install (26.8.19 - 26.11.1901 shipped an MSI too; ADR-0004 drops
;    it). Installed copies take the NSIS setup from latest.json's
;    `windows-x86_64` entry once the `-msi` entry is gone (tauri-plugin-updater
;    falls back to `{os}-{arch}`), and the setup would then sit beside the MSI:
;    two entries in Add/Remove Programs. Tauri's own WiX migration does not
;    help - it matches DisplayName (the old MSI says "tsudev-cwico") and only
;    runs on the reinstall page, which a silent update never shows. So every
;    product that shares our MSI UpgradeCode is uninstalled with msiexec /qn.
;    Tauri's MSI keeps no user data in its components: %APPDATA% and the
;    backups stay.
;
; 3. Start menu: the shortcut goes in the "TsuMIND" group
;    (INSTALL_LOCATIONS.md section 2). Tauri creates it on a fresh install but
;    not in update mode, so an updated copy would keep the old shortcut at the
;    root of the Start menu - or none at all, after the MSI was removed. Move
;    or create it here.

; UpgradeCode of every Tsu Cwico / tsudev-cwico MSI ever published (it was
; pinned in tauri.conf.json bundle.windows.wix.upgradeCode until ADR-0004).
!define CWICO_MSI_UPGRADE_CODE "{96371EC9-5FCD-5EDB-A65D-8641D9975827}"

; Phông Segoe UI thay Tahoma/MS Shell Dlg của NSIS (chữ đậm dính nhau, dấu lệch).
SetFont "Segoe UI" 9

; Bỏ màn chọn thư mục: còn màn chào, nhóm Start (nút "Cài đặt"), màn cuối = 3 lần bấm. Cài chỗ khác thì chạy bộ cài kèm /D=...
; Mẫu đã nạp MUI2 trước tệp này nên ghi đè được. Macro mới phải bỏ CUSTOMFUNCTION_PRE, nếu không màn kế khai trùng và makensis dừng.
!macroundef MUI_PAGE_DIRECTORY
!macro MUI_PAGE_DIRECTORY
  !undef MUI_PAGE_CUSTOMFUNCTION_PRE
!macroend

Var CwicoNeedShortcut

!macro NSIS_HOOK_PREINSTALL
  Push $0
  Push $1
  Push $2
  Push $3
  Push $4
  StrCpy $CwicoNeedShortcut 0

  ; --- 1. NSIS "tsudev-cwico" -------------------------------------------
  ReadRegStr $0 SHCTX "Software\Microsoft\Windows\CurrentVersion\Uninstall\tsudev-cwico" "UninstallString"
  ReadRegStr $1 SHCTX "Software\tsudev\tsudev-cwico" ""
  ${If} $0 != ""
  ${AndIf} $1 != ""
    DetailPrint "Đang gỡ bản cài cũ (tsudev-cwico) ở $1"
    ; `_?=` runs the uninstaller in place and must come last, unquoted.
    ExecWait '$0 /S /UPDATE _?=$1' $2
    ${If} $2 = 0
      Delete "$1\uninstall.exe"
      RMDir "$1"
      ; The uninstaller leaves these behind in update mode; nothing reads them
      ; once the old product is gone.
      DeleteRegKey SHCTX "Software\Microsoft\Windows\CurrentVersion\Uninstall\tsudev-cwico"
      DeleteRegKey SHCTX "Software\tsudev\tsudev-cwico"
      ; Update mode also keeps its Start menu shortcut, which now points at
      ; nothing.
      Delete "$SMPROGRAMS\tsudev-cwico.lnk"
      StrCpy $CwicoNeedShortcut 1
    ${Else}
      DetailPrint "Trình gỡ cũ trả về mã $2; giữ nguyên bản cũ"
    ${EndIf}
  ${EndIf}

  ; --- 2. MSI installs ---------------------------------------------------
  ; The MSI of 26.11.1901 lives in the same folder as this install. A running
  ; copy (an elevated relaunch that has not exited yet) would make msiexec
  ; schedule its deletes for the next reboot - and then remove the files this
  ; setup is about to copy. The template's own CheckIfAppIsRunning comes later
  ; (and has labels, so it cannot be inserted twice): stop the app here first.
  nsis_tauri_utils::FindProcess "${MAINBINARYNAME}.exe"
  Pop $0
  ${If} $0 = 0
    nsis_tauri_utils::KillProcess "${MAINBINARYNAME}.exe"
    Pop $0
    Sleep 500
  ${EndIf}

  ; Always ask for index 0: each uninstall shrinks the list. Four rounds cover
  ; any realistic leftover; a product that refuses to go stops the loop.
  StrCpy $3 0
  ${Do}
    System::Call 'msi::MsiEnumRelatedProductsW(w "${CWICO_MSI_UPGRADE_CODE}", i 0, i 0, w .r4) i .r0'
    ${If} $0 <> 0
      ${Break}
    ${EndIf}
    DetailPrint "Đang gỡ bản cài MSI cũ $4"
    ExecWait '"$SYSDIR\msiexec.exe" /x $4 /qn /norestart' $2
    ; 0 = done, 1605 = already gone, 3010 = done but files are pending a
    ; reboot (kept as a warning: the app was stopped above).
    ${If} $2 = 3010
      DetailPrint "msiexec: đã gỡ $4, cần khởi động lại máy (3010)"
    ${ElseIf} $2 <> 0
    ${AndIf} $2 <> 1605
      ; Not aborted: a silent update has nobody to answer, and the user keeps a
      ; working app. The non-zero exit code is what tools/sandbox and the
      ; updater log see; the old entry stays in Add/Remove Programs.
      DetailPrint "msiexec trả về mã $2; giữ nguyên $4"
      SetErrorLevel 2
      ${Break}
    ${EndIf}
    StrCpy $CwicoNeedShortcut 1
    IntOp $3 $3 + 1
  ${LoopUntil} $3 >= 4

  Pop $4
  Pop $3
  Pop $2
  Pop $1
  Pop $0
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ; Shortcut left at the Start menu root by an install from before ADR-0004.
  ; The group is fixed to "TsuMIND" (bundle.windows.nsis.startMenuFolder,
  ; INSTALL_LOCATIONS.md section 2); a folder picked on the Start menu page of
  ; an interactive install is Tauri's to manage, which it does on that path.
  ${If} ${FileExists} "$SMPROGRAMS\${PRODUCTNAME}.lnk"
    Delete "$SMPROGRAMS\${PRODUCTNAME}.lnk"
    StrCpy $CwicoNeedShortcut 1
  ${EndIf}

  ; /NS (no shortcuts) is honoured like the template does.
  ${If} $CwicoNeedShortcut = 1
  ${AndIf} $NoShortcutMode <> 1
  ${AndIfNot} ${FileExists} "$SMPROGRAMS\TsuMIND\${PRODUCTNAME}.lnk"
    CreateDirectory "$SMPROGRAMS\TsuMIND"
    CreateShortcut "$SMPROGRAMS\TsuMIND\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    !ifmacrodef SetLnkAppUserModelId
      !insertmacro SetLnkAppUserModelId "$SMPROGRAMS\TsuMIND\${PRODUCTNAME}.lnk"
    !endif
  ${EndIf}

  ; Chép xong tự sang màn cuối, bớt một lần bấm. Lỗi thì Abort vẫn giữ trang lại.
  SetAutoClose true
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; 4. "Cập nhật ngay" stages the installer in $INSTDIR\updates (with a tmp
  ;    folder it hands the installer as TEMP; PLAN HD-0073, APP_INTEGRITY 2.7).
  ;    Tauri's uninstaller only removes the files it installed, then
  ;    `RMDir "$INSTDIR"`, which fails while updates\ is there. A real uninstall
  ;    removes both; an update (/UPDATE) leaves them - the running installer
  ;    may be the very file in that folder.
  ${If} $UpdateMode <> 1
    RMDir /r "$INSTDIR\updates"
    RMDir "$INSTDIR"
  ${EndIf}
!macroend
