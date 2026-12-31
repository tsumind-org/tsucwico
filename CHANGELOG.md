# Changelog

All notable changes to this project are documented here, following
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## Versioning

From 19 November 2026 releases follow tsudev-standards `VERSIONING.md` 2.2:
version `YY.M.DDNN`, tag `v` + version, title `Tsu Cwico {version}`.

| Release | Tag | semver |
|---|---|---|
| first on 19 Nov 2026 | `v26.11.1901` | `26.11.1901` |
| second that day | `v26.11.1902` | `26.11.1902` |
| 3 Dec 2026 | `v26.12.0301` | `26.12.301` |

Older releases were tagged `tsudev-cwico-v26.8.19` (= `26.8.1901`) and
`tsudev-cwico-v26.11.10.2` (= `26.11.1002`); those tags never change.
`tools/version.py` is the only thing that should ever compute a version;
`tools/test_version.py` checks the mapping still sorts in release order.

## Unreleased

## 26.12.3101 - 31/12/2026

### An toàn khi dọn sâu

- Khoá registry nào không sao lưu được thì giữ nguyên, không xoá. Trước đây app chỉ cảnh báo rồi vẫn xoá.
- Mỗi lần gỡ có thư mục sao lưu registry riêng, lần sau không ghi đè bản sao của lần trước.
- Đường dẫn được kiểm ở đúng nơi Windows sẽ xoá, và danh sách vùng được bảo vệ rộng hơn.
- Dòng lệnh `cwico` và mọi thông báo của bộ máy nay bằng tiếng Việt; dữ liệu `--json` giữ nguyên tên trường.
- Sửa lỗi app dừng đột ngột khi sao lưu khoá registry có tên dài chứa chữ tiếng Việt.

### Chỉ tiếng Việt (ADR-0021)

- Giao diện, bộ cài, cơ sở dữ liệu an toàn và danh mục tinh chỉnh chỉ còn tiếng Việt; bỏ mục chọn ngôn ngữ và việc dò
  ngôn ngữ của Windows. Lựa chọn "English" đã lưu được coi như tiếng Việt.
- CLI bỏ cờ `--locale`.

### Removed

- The donation link in About. TsuCwico does not ask for or accept money.
- TsuMIND Pro and the optional TsuMIND sign-in are gone. TsuCwico has no
  accounts. On start the new version deletes the sign-in token and
  `account.json` that older versions may have left on the PC.

### Changed

- Every link that leaves the app for your browser now asks first and shows the
  full address. Only `tsumind.com` addresses can be opened.

### Security

- "Update now" no longer stages the installer in your user `%TEMP%` folder:
  the app asks for administrator rights once, downloads the update itself,
  checks it again against the key built into the app, and runs it from a
  folder inside the install directory that only administrators can write.
  A package signed for a different or older version is refused.

### Changed

- "Update now" shows a Cancel button while downloading, explains a failure in
  one sentence with Try again and Download manually, and reopens the tab you
  were on after the restart.

- One installer: the NSIS setup, still per machine (ADR-0004). The MSI is no
  longer built. Copies installed from an MSI or from the old `tsudev-cwico`
  setup are upgraded in place by the in-app update - the setup removes the
  earlier install first, so Add/Remove Programs keeps a single "Tsu Cwico"
  entry; settings and backups stay. The Start menu shortcut moves into a
  `TsuMIND` group. Updates install quietly: one Windows UAC prompt when the app
  is not already running as administrator, no installer window.

### Security

- `cwico` CLI honours the version gate without going online (ADR-0003 §11): it
  re-verifies the signature of the manifest the app cached, and honours the
  `426` mark (this version only, 24 hours) the app left, both under
  `%LOCALAPPDATA%\tsudev-cwico\versions`. While a newer version is known,
  `remove --apply` is refused with exit code **3** and the update notice;
  `scan`, `plan`, `tweaks`, `info` and dry runs keep working and print a
  warning. `info --json` reports `versionGate` (`channel`, `locked`, `latest`,
  `exitCode`). Nothing cached, or a cache that fails verification, never blocks.

- Version-manifest gate pins only `tsu-versions-2026b` (tsumind tickets HD-0029, HD-0198 / XK-0001, key rotation).
  tsumind.com signs with it and dropped `tsu-versions-2026` from its JWKS on 11 Dec 2026; a manifest signed with the
  old key is now rejected as an unknown key. Tests: the pinned key equals `data/versions/jwks.json` (same bytes as
  production on 14 Dec 2026), a production manifest signed with the new key verifies, genuine manifests signed with the
  old key are rejected, and a withdrawn `kid` cannot come back into the table.

### Changed

- Account section follows the single sign-in gateway rule (tsudev-standards
  v9.0.0, AUTH_AND_ACCOUNT 2.1): the button reads "Sign in in your browser";
  new "Open account page", "Delete account" (with a confirmation step, opens
  the gateway's deletion page) and "Why sign in?" links. Sign-in endpoints
  come from the tsudev.com OpenID discovery document - fetched only after you
  press Sign in - instead of being written into the app, and the browser's
  answer must name tsudev.com as its issuer (RFC 9207).
- An expired session now says "Your session expired - sign in again" in the
  Account section (no dialog) instead of silently signing out, and an account
  that tsudev.com restricted or suspended shows a badge, the reason and an
  Appeal link. Everything that runs on this PC keeps working either way.

### Added

- Website page `/security/` ("Bảo mật và tin cậy"): how to report a
  vulnerability (security@tsudev.com, GitHub private advisory, reply within
  7 days) and a table of trust evidence you can check yourself - SSL Labs,
  Mozilla Observatory, HSTS preload, OpenSSF Best Practices and Scorecard,
  VirusTotal for each installer, release checksums and signatures - each with
  a link to the third-party result page and the date it was measured. Low
  scores are shown as they are; what is missing is listed with the reason.
  Data comes from `docs/security/trust.json` at build time; the build stops
  when a measurement is older than 120 days. `security.txt` now lists
  `mailto:security@tsudev.com` and points `Policy:` to `/security/`; the build
  stops when its `Expires` is less than 30 days away.

### Changed

- No more notices that open by themselves to ask for something
  (tsudev-standards PRODUCT_POLICY 3.8, AUTH_AND_ACCOUNT 14.4, v8.0.0): the
  "several devices, no Pro" notice (PRODUCT_POLICY 7.3) is gone, and its local
  mark plus the shared sign-in reminder keys are deleted at start-up. Signing
  in, Pro and Donate only open when you click them (Account, About). The one
  notice kept is the Pro renewal / expiry reminder of 7.6, shown only to
  people who bought Pro.
- Pro screen and Pro notices follow tsudev-standards PRODUCT_POLICY 3.7 / 7.5 /
  7.6 (v8.3.0): Pro is an optional way to support the author; the only benefit
  shown is the one that works today (the Pro badge). Pro no longer promises
  settings sync or a cloud copy - your data never leaves this PC.

- Tsu Cwico gets its own look, in the app and on cwico.tsudev.com: a petrol
  blue accent taken from the logo's arrow (`#0EB5CE` dark / `#087485`
  light), sharp 2-4 px corners, and Be Vietnam Pro for headings. Colours
  now come straight from the ecosystem tokens; the old local palette, the
  orange "dev" shades and the retired Warm theme (a saved Warm choice now
  opens as Light) are gone.
- The app now shows the Tsu Cwico logo and name (header, About, empty state,
  update and error screens, window favicon), matching cwico.tsudev.com; the
  TsuDEV logo stays in the "made by" block. Every image comes from the brand
  pipeline, checked in CI.
- Signature layout `trinh-dien`: cwico.tsudev.com opens on a two-column hero
  (words left, a large app screenshot running off the right edge) with a
  bento grid for "six places Windows hides software"; the app's first screen
  pairs the scan button with the safety rules that guard the machine. A
  static scan-line motif (`luoi-quet`) sits behind both heroes and the
  share image.

### Added

- Optional "Sign in with TsuDEV" in About (never required, never prompted):
  the system browser signs in, the app listens on a random 127.0.0.1 port
  with PKCE, keeps the refresh token in Windows Credential Manager and only
  ever asks tsudev.com for the account's Pro status. Signed out, the app
  makes no request to tsudev.com at all. About also shows the TsuDEV Pro
  plan (490,000 ₫ for 1 year, no auto-renewal) with its terms before the
  button, and the Pro / supporter badges. See `docs/THREAT_MODEL.md`.
- TsuDEV Pro engine pieces (PRO1 P2, PRO2): the entitlement token from
  tsudev.com is checked offline against its published ES256 key (anything
  but ES256 / `tsu-ent+jwt`, an unknown key or a tampered body is refused),
  and the renewal rules of PRODUCT_POLICY 7.6 - a reminder at every app open
  in the last 7 days of the 1-year term, an "expired" notice exactly once.

- About shows "Your data stays on this PC": no account, nothing sent to the
  internet or the cloud; the only connection is the update check (ADR-0002).
- Groundwork for TsuDEV Pro (settings sync across PCs, later, with optional
  sign-in): entitlement rules and the "several devices, no Pro" notice from
  tsudev-standards PRODUCT_POLICY 7.3, in Vietnamese and English. It cannot
  appear yet - there is no sign-in.

### Changed

- The Support button opens `tsudev.com/ung-ho?app=tsucwico`.
- tsudev-standards v3.9.1.

## v26.11.1901 - 2026-11-19

> **Tên mới: Tsu Cwico.** Phần mềm đổi tên từ tsudev-cwico thành Tsu Cwico,
> có logo riêng, giao diện xanh TsuDEV, và lần chạy đầu theo ngôn ngữ + chế
> độ sáng/tối của Windows. Cập nhật thay thế bản cũ tại chỗ: Add/Remove
> Programs chỉ còn một mục "Tsu Cwico", dữ liệu và nhật ký giữ nguyên. Việc
> phần mềm được hay không được gỡ không thay đổi.
>
> **New name: Tsu Cwico.** tsudev-cwico is now Tsu Cwico, with its own logo,
> the TsuDEV blue look, and a first run that follows Windows' language and
> light/dark mode. The update replaces the old build in place: one "Tsu Cwico"
> entry in Add/Remove Programs, your data and logs kept. Nothing changed about
> what the tool will or will not remove.

From this release tags follow tsudev-standards `VERSIONING.md` 2.2:
`v26.11.1901`, title `Tsu Cwico 26.11.1901`, files
`tsucwico_26.11.1901_windows-x64-setup.exe` / `_windows-x64.msi` /
`_windows-x64-cli.exe` (before: `tsudev-cwico-v26.11.10.2`,
`tsudev-cwico_26.11.1002_x64-setup.exe`). Installed 26.8.1901 and 26.11.1002
builds see this release as newer - tested with the `semver` crate their
updater uses.

### Added

- Language picker with **Match system** (Theo hệ thống) next to Tiếng Việt
  and English. A first run follows Windows' language (vi, en; anything else
  falls back to English) and keeps following it; picking a language stores
  it. The theme picker is Light / Dark / **System**, and System is the
  default for a first run.
- Own product logo (app icon, installer, website) and the display name
  **TsuDEV** throughout.
- Releases carry `SHA256SUMS.txt` signed keyless with Sigstore
  (`SHA256SUMS.txt.sigstore.json`) and with the updater key, an SPDX SBOM,
  build provenance for every file (`gh attestation verify`), and a VirusTotal
  scan of the draft. The command-line `cwico.exe` carries Windows version
  information (CompanyName TsuDEV).
- Scoop: `scoop install tsudev/tsucwico` (command-line build).

### Changed

- Renamed Tsu Cwico (repository `tsudev-org/tsucwico`, docs/adr/0001). The
  MSI keeps the old UpgradeCode and the NSIS setup removes a tsudev-cwico
  install silently first, so either installer upgrades in place. The winget
  identifier `tsudev.cwico`, the command `cwico` and the updater key are
  unchanged.
- TsuDEV look: black and the logo's blue replace the earlier violet;
  primary button, progress bar, checkboxes and the selected row use the
  `primary` token. The About screen and the update dialog show the version as
  `26.11.1901`.
- "Support the project" points to `tsudev.com/ung-ho`.

### Fixed

- `cwico plan` now lists the run preamble - the System Restore point and the
  registry backup taken before anything is removed. The plan was built as a
  dry run, which drops the preamble, so the person reviewing it never saw the
  two safety steps `remove --apply` performs first.

### Security

- rustls-webpki 0.103.17 and webpki-root-certs 1.0.12 (RUSTSEC-2026-0382,
  RUSTSEC-2026-0383), used by the update check's HTTPS client.

## tsudev-cwico-v26.11.10.2 - 2026-11-10

> **Bản sửa lỗi quan trọng.** Ở bản 26.8.19, bấm *Quét hệ thống* trên máy
> thật làm cả cửa sổ trắng trơn. Bản này sửa lỗi đó, thêm phân trang cho danh
> sách hàng trăm mục, và không thay đổi việc phần mềm được hay không được gỡ.
>
> **A critical fix.** In 26.8.19, pressing *Scan* on a real machine blanked
> the whole window. This release fixes it, pages long lists, and changes
> nothing about what the tool will or will not remove.

The first build of the day, `tsudev-cwico-v26.11.10`, stopped in the release
pipeline before producing anything (see the last Fixed item below) and was
never published. Its tag remains; this is the same change set.

### Added

- A standalone command-line build, `tsudev-cwico_<version>_x64-cli.exe`, is
  attached to each release - no Rust toolchain needed. See
  [cwico.tsudev.com/dong-lenh](https://cwico.tsudev.com/dong-lenh/).
- Product site [cwico.tsudev.com](https://cwico.tsudev.com): downloads with
  SHA-256, and a searchable catalogue of every safety rule and tweak.

- The installers carry the tsudev mark: NSIS header and sidebar, MSI banner
  and welcome dialog, generated by `tools/gen_installer_images.py` from the
  official mark. The standards gate now fails a build that is missing an
  icon or installer image, or whose `tauri.conf.json` points at one that does
  not exist.
- Every record list - the scan results, the tweak catalogue, the items in the
  removal plan - pages at 10 / 20 / 50 / 100 / 200 rows (default 10, picker
  bottom-left, remembered per list). A real scan returns hundreds of items.
- Search in the software list ignores Vietnamese diacritics: `dich vu` finds
  `Dịch vụ`.

### Changed

- Safety database 1.0.2: the 17 rules that had no display name (Skype,
  Microsoft Edge, Photos, Cortana, Copilot and others) now carry one in both
  languages, so the app groups them under a readable name. No rule changed
  class or what it matches.
- Colours come from the tsudev design tokens. Muted text was 3.6:1 on white,
  below WCAG AA; interactive edges now use the 3:1 `border-control`; safety
  badges and status colours use the status tokens. An automated WCAG 2.2 AA
  check of the scan screen went from 783 contrast failures to 2 (light) and
  951 to 0 (dark).

### Fixed

- **The window went blank after the first scan of a real machine.** Empty
  `extra` and `executables` were left out of the JSON the engine sends the UI,
  which types them as required; one item without them unmounted the whole
  interface. The same gap in `RunReport.warnings` would have blanked the run
  panel after every clean removal. Both are now always sent, and
  `tests/ipc_contract.rs` pins the contract. Found by running 26.8.1901 on
  Windows 11 Pro 25H2 - the first live run of this tool.
- A render error now shows a bilingual error screen with the details and a
  Reload button instead of an empty window.
- Dates read `HH:mm DD/MM/YYYY` / `DD/MM/YYYY` in both languages, as the
  tsudev design system requires, instead of `9 thg 11, 2026` and ISO dates;
  the About panel's Release and Architecture labels are translated.
- Window title, installer copyright and long description no longer contain
  escaped em-dashes; copyright reads `Copyright (c) 2026 tsudev`.
- The release build passed `-Version` to the winget manifest generator, which
  takes `-Tag`; every release run would have failed at that step.
- The release build read `CHANGELOG.md` as cp1252 on the Windows runner and
  died on Vietnamese text; the job now runs Python in UTF-8 mode.

## tsudev-cwico-v26.8.19 - 2026-08-19

> **Read this before installing.** This build compiles, passes 136 tests and
> packages cleanly on a Windows CI runner, but it has never been run on a live
> Windows machine. Every Win32 and WinRT call is exercised only by unit tests
> of its pure logic - no code path has yet touched a real registry, service
> control manager or task scheduler.
>
> Start with the commands that change nothing:
>
> ```
> cwico info                    # what it detects about your machine
> cwico scan                    # the inventory, classified
> cwico plan --safe-only        # what removal would do - a dry run
> ```
>
> The desktop app's **Dry run** button does the same thing. Only `--apply`,
> or the Remove button after the plan dialog, changes anything - and even then
> a System Restore Point is taken first, or the run is cancelled.
>
> The installer is unsigned, so Windows SmartScreen will warn on first run.

First release. The project was previously a single 640-line PowerShell script
(`legacy/Optimize_Win11_For_Dev.ps1`) that applied twelve fixed groups of
changes with no inspection, no selection and no way back.

### Added - scanning

* Registry uninstall keys across `HKLM`, `HKCU` and **both** the 64-bit and
  `WOW6432Node` views, reading `DisplayName`, `DisplayVersion`, `Publisher`,
  `UninstallString`, `QuietUninstallString`, `InstallLocation`,
  `EstimatedSize` and `InstallDate`.
* UWP/MSIX packages via the WinRT `PackageManager`, including framework and
  system-signature flags.
* Provisioned packages - the ones that reinstall themselves for every new user
  account, which is why removed bloatware "comes back".
* Windows services via `EnumServicesStatusExW` / `QueryServiceConfigW`.
* Scheduled tasks via the `ITaskService` COM interfaces.
* Autostart entries: `Run` and `RunOnce` in both hives and views, plus the
  per-user and all-users Startup folders, with detection of entries pointing
  at programs that no longer exist.

### Added - safety

* **Safety database** (`data/safety-db.json`): 58 rules classifying software
  as Safe (29), Caution (11) or Critical (18), each with a bilingual
  explanation. Unmatched items are `Unknown`, never `Safe`.
* **Hard block on Critical items.** `RemovalPlan::build` refuses to plan them;
  no flag, confirmation or CLI switch overrides it, and the engine re-asserts
  the invariant before executing.
* **Per-item confirmation** for Caution and Unknown items. Bulk selection
  cannot supply it.
* **Deletion guard** (`cwico_core::guard`): validates every filesystem path
  and registry key immediately before deletion. Rejects drive roots, system
  directories, parents of protected directories, user profile roots and
  personal folders, shared containers, every registry hive root, the service
  control database, and any path with an unexpanded `%VARIABLE%`, a `..`
  traversal or a wildcard.
* **Process deny-list**: shared hosts (`svchost.exe`), boot-critical
  processes and Defender are never terminated.

### Added - rollback

* System Restore Point via `SRSetRestorePointW` before the first destructive
  step. If it cannot be created the run is cancelled rather than proceeding
  unprotected, and Windows' 24-hour throttle is detected rather than mistaken
  for success.
* `.reg` export of every registry key a run will touch, in both views, plus a
  generated `restore-registry.cmd` that re-imports them without this tool.
* JSON transaction log per run.

### Added - removal

Four-step flow: terminate the software's processes, run the vendor's own
uninstaller silently, remove and deprovision the package, then sweep residue.
A failed step stops that item without stopping the run, and deep clean never
follows a failed uninstall.

### Added - interfaces

* Desktop application (Tauri v2, React 19, TypeScript, Tailwind 4) in
  Vietnamese and English, with light and dark themes.
* Headless CLI (`cwico`) with JSON output for auditing and scripting.
  Everything is a dry run until `--apply`.
* System tweaks catalogue (`data/tweaks.json`): 36 individually selectable
  changes ported from the legacy script, each with a safety class and - where
  possible - a revert path.

### Packaging

* MSI and NSIS installers via the Tauri bundler.
* MSIX manifest and Microsoft Store submission notes.
* `winget` manifests in English and Vietnamese.
* GitHub Actions for CI (engine tests on Linux, Windows type-checking from
  Linux, front-end build, Windows build) and releases.

### Notes

Behaviour deliberately **not** carried over from the legacy script:
`$ErrorActionPreference = "SilentlyContinue"` swallowing every failure;
unconditional removal of Edge, Media Player and Cortana; silently disabling
Windows Search, SysMain and the Program Compatibility Assistant; deleting the
`TEMP` directory rather than its contents; and restarting Explorer without
asking. See [legacy/README.md](legacy/README.md).
