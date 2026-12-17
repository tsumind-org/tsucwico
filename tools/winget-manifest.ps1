<#
.SYNOPSIS
    Generate the winget installer manifest for the built NSIS setup.

.DESCRIPTION
    A winget installer manifest needs two values that change with every build:
    the installer's SHA256 and its URL. Copying either by hand at
    release time is how a manifest ends up pointing at the wrong binary, so the
    release workflow runs this instead.

    Run from the repository root, after `cargo tauri build`.

.PARAMETER BundleDir
    Where the Tauri bundler put its output.

.PARAMETER Tag
    The git tag the release was published under, used verbatim in the download
    URL. The tag and the version are *different strings* - the tag is
    `v26.12.0301` and the version is `26.12.301` (days 1-9), and up to
    26.11.1002 the tag was `tsudev-cwico-v26.11.10.2` - and treating one
    as the other produces a URL that 404s. Defaults to the tag this version
    would be published under.

.PARAMETER Repository
    `owner/name`, used to build the release download URL.

.PARAMETER OutFile
    Where to write the manifest.

.EXAMPLE
    ./tools/winget-manifest.ps1 -Tag v26.11.1901
#>
[CmdletBinding()]
param(
    [string]$BundleDir = "app/src-tauri/target/release/bundle",
    [string]$Tag = "",
    [string]$Repository = "tsumind-org/tsucwico",
    [string]$OutFile = "winget-installer-manifest.yaml"
)

$ErrorActionPreference = "Stop"

if (-not (Test-Path $BundleDir)) {
    # A cargo workspace puts the bundle under the workspace target dir.
    $BundleDir = "target/release/bundle"
}
if (-not (Test-Path $BundleDir)) {
    throw "no bundle directory found; run `cargo tauri build` first"
}

# NSIS only since ADR-0004 (Tauri's MSI always installs per machine and is gone).
$setup = Get-ChildItem -Path $BundleDir -Recurse -Filter *-setup.exe | Select-Object -First 1
if (-not $setup) { throw "no NSIS setup (*-setup.exe) in $BundleDir" }

$sha = (Get-FileHash $setup.FullName -Algorithm SHA256).Hash

# Tauri's NSIS template registers the product under
# HKLM\...\Uninstall\<productName>; winget matches that key name as the
# ProductCode of a `nullsoft` installer.
$conf0 = Get-Content (Join-Path $PSScriptRoot "../app/src-tauri/tauri.conf.json") -Raw | ConvertFrom-Json
$productCode = $conf0.productName

# The version always comes from the manifests. An earlier revision derived it
# from `github.ref_name`, which produced `.../download/v26.8.1901/...` - the
# version where the tag belongs, and a URL that 404s.
$conf = Get-Content (Join-Path $PSScriptRoot "../app/src-tauri/tauri.conf.json") -Raw | ConvertFrom-Json
$Version = $conf.version

# The tag goes into the URL verbatim, because that is what the asset path
# contains. On a manual run `github.ref_name` is a branch name, so derive the
# tag this version would be published under instead.
if (-not $Tag -or $Tag -notmatch '^v\d') {
    if ($Tag) { Write-Host "ref '$Tag' is not a release tag; deriving it from the version" }
    $Tag = (python3 tools/version.py to-name $Version).Trim()
}

# The bundler names the setup after productName ("Tsu Cwico_<v>_x64-setup.exe", productName kept until B8);
# release.yml uploads it as `tsucwico_<v>_windows-x64-setup.exe` (releaseAssetNamePattern,
# VERSIONING.md 2.2),
# and the download URL has to use the uploaded name.
$assetName = "tsucwico_$($Version)_windows-x64-setup.exe"
$url = "https://github.com/$Repository/releases/download/$Tag/$assetName"
$today = Get-Date -Format 'yyyy-MM-dd'

# Matches the house style of microsoft/winget-pkgs: the schema comment and
# nothing else. The reasoning belongs in this repository, not in theirs.
$lines = @(
    '# yaml-language-server: $schema=https://aka.ms/winget-manifest.installer.1.12.0.schema.json'
    ''
    'PackageIdentifier: tsumind.TsuCwico'
    "PackageVersion: $Version"
    'Platform:'
    '- Windows.Desktop'
    'MinimumOSVersion: 10.0.19041.0'
    'InstallerType: nullsoft'
    'Scope: machine'
    'InstallModes:'
    '- interactive'
    '- silent'
    '- silentWithProgress'
    'UpgradeBehavior: install'
    'ElevationRequirement: elevatesSelf'
    "ReleaseDate: $today"
    'Installers:'
    '- Architecture: x64'
    "  InstallerUrl: $url"
    "  InstallerSha256: $sha"
    "  ProductCode: '$productCode'"
    'ManifestType: installer'
    'ManifestVersion: 1.12.0'
)

$lines -join "`n" | Set-Content -Path $OutFile -Encoding utf8
Write-Host "wrote $OutFile"
Write-Host "  tag         $Tag"
Write-Host "  installer   $assetName (built as $($setup.Name))"
Write-Host "  sha256      $sha"
Write-Host "  productCode $productCode"
