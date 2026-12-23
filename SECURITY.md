<div align="center">
<a href="https://tsumind.com"><img src="assets/brand/tsumind/tsumind-symbol-256.png" alt="TsuMIND" width="64" height="64"></a>

# Security policy

<a href="https://tsumind.com"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/brand/tsumind/tsumind-wordmark-240w.png"><img src="assets/brand/tsumind/tsumind-wordmark-light-240w.png" alt="TsuMIND" height="24"></picture></a> · <a href="https://tsumind.com">tsumind.com</a>
</div>

---

## Supported versions

| Version | Supported |
|---|---|
| Latest release ([Releases](https://github.com/tsumind-org/tsucwico/releases/latest)) | ✅ |
| Older releases | ❌ - installed copies are moved to the latest release by the mandatory update |

## What counts as a security issue here

This tool runs elevated and deletes things. The threat model is unusual, so it
is worth being explicit about what we treat as a vulnerability:

**High priority - please report privately**

* Any way to make the tool remove an item classified `Critical`.
* Any way to make the deletion guard accept a path it should reject - a drive
  root, a system directory, a user's documents, a registry hive root.
* Any way to make the tool execute a program that is not the vendor's own
  uninstaller or an entry on the tweak allow-list. In particular, a crafted
  `UninstallString` that escapes the command parser.
* A path in which the engine performs a destructive step without having first
  created a restore point and the registry backups, when those are enabled.
* Privilege escalation: a way for an unelevated user to make the elevated
  process act on their behalf.
* Anything that lets a malicious `safety-db.json` or `tweaks.json` achieve
  code execution. These files are data and must stay data.

**Also welcome, lower urgency**

* A misclassification in `data/safety-db.json` - something marked `safe` that
  costs the user a feature, or something removable that is over-classified.
  These are correctness bugs rather than vulnerabilities, but they matter.

**Not security issues**

* The tool requiring Administrator rights. That is inherent.
* The tool being able to remove software the user selected. That is the
  product.

## Reporting

Please **do not open a public issue** for anything in the high-priority list.

* GitHub: [private vulnerability reporting](https://github.com/tsumind-org/tsucwico/security/advisories/new)
* Email: security@tsumind.com

Include the item's `id` and classification if the report involves a specific
piece of software, and the exact path or registry key if it involves the guard.
A failing test case is the most useful thing you can send.

Expect an acknowledgement within 72 hours.

## Design commitments

These are properties the project intends to keep. A change that breaks one is
a bug, not a trade-off:

1. **Network use is limited to finding out about updates.** On startup, every
   6 hours and when the window comes back after 30 minutes, the installed app
   fetches `latest.json` from this repository's GitHub Releases and the signed
   version manifest `https://tsudev.com/.well-known/tsudev/versions.json` <!-- TMNC-EXCEPTION: bản kê phiên bản do máy chủ trung tâm phục vụ, đổi host ở B10 -->
   (+ `.sig`) over HTTPS. Besides the HTTP client's generic headers, the manifest
   request adds only `User-Agent` and `X-Tsu-App: tsucwico/<version>/<channel>`
   - no cookie, no machine id, no
   data about what is installed. It sends no telemetry and fetches no rule
   updates; offline, or when either source fails, it runs normally.
   An update is installed only if it is signed with the minisign (Ed25519) key
   pinned in `app/src-tauri/tauri.conf.json` - a compromised download location
   alone cannot push code. See [docs/SIGNING.md](docs/SIGNING.md).
   The manifest is accepted only with an Ed25519 signature from a key pinned in
   `cwico_core::integrity::keys`, is never older than the copy already cached
   (no replay), and locks the app only when it names a newer version on this
   copy's own channel ([ADR-0003](docs/adr/0003-cong-phien-ban-ban-ke-ky.md)).
   The lock keeps **Export data** available. The `cwico` CLI makes no
   request at all: it re-verifies the manifest the app cached and refuses
   `remove --apply` with exit code 3 while a newer version is known.
2. **`Critical` is absolute.** No flag, configuration file, command-line
   switch or confirmation dialog removes an item classified `Critical`.
3. **Data cannot execute.** `runCommand` tweak effects are restricted to a
   fixed allow-list (`powercfg`, `dism`, `tzutil`, `netsh`) plus internal
   actions implemented in Rust. A poisoned catalogue cannot run arbitrary code.
4. **The web view has no capabilities of its own.** The Tauri capability sets
   grant window controls and, on Windows only, the updater (which can install
   nothing but a payload signed by the pinned key) - no filesystem, shell or
   HTTP plugin. Everything else the front end can do goes through this
   project's own commands, which are individually reviewable.
5. **Links leave the app only through one checked command.** `mo_ngoai` opens
   an `https` address on port 443 whose host is `tsumind.com` or a subdomain,
   and only after the user confirms in a dialog that names the address. The
   front end has no opener permission and the logo marks are buttons, not
   links. A command that accepted an arbitrary URL would be a phishing
   primitive if the web view were ever compromised.
   Windows' WebView2 component, which draws the window, may itself contact
   Microsoft services while the window is open; that traffic is not made by
   this project's code and is described in
   [ADR-0005](docs/adr/0005-du-lieu-o-thiet-bi.md).
6. **Every destructive run is recoverable.** A restore point and `.reg`
   exports precede the first destructive step, and the run aborts if the
   restore point cannot be created.

## Verifying a release

Release binaries are built by
[GitHub Actions](https://github.com/tsumind-org/tsucwico/blob/main/.github/workflows/release.yml)
from a tagged commit. Each release publishes `SHA256SUMS.txt`, signed keyless with Sigstore
(`SHA256SUMS.txt.sigstore.json`, from 26.11.1901) and with the updater key (`SHA256SUMS.txt.sig`), an SPDX SBOM,
and build provenance attestations for every file:

```powershell
Get-FileHash .\tsucwico_<version>_windows-x64-setup.exe -Algorithm SHA256   # compare with SHA256SUMS.txt
gh attestation verify .\tsucwico_<version>_windows-x64-setup.exe --repo tsumind-org/tsucwico
cosign verify-blob SHA256SUMS.txt --bundle SHA256SUMS.txt.sigstore.json `
  --certificate-identity-regexp '^https://github.com/tsumind-org/tsucwico/\.github/workflows/release\.yml@refs/tags/v' `
  --certificate-oidc-issuer https://token.actions.githubusercontent.com
```

Releases built before the GitHub organisation was renamed (`tsumind-org` → `tsumind-org`, 30/11/2026; up to
`v26.11.1901`) carry the old identity in their certificates. Verify them with the old name, anchored to that tag
(TMNC-EXCEPTION: historical signing identity):

```powershell
gh attestation verify .\tsucwico_26.11.1901_windows-x64.msi --repo tsumind-org/tsucwico
cosign verify-blob SHA256SUMS.txt --bundle SHA256SUMS.txt.sigstore.json `
  --certificate-identity-regexp '^https://github.com/tsumind-org/tsucwico/\.github/workflows/release\.yml@refs/tags/v26\.11\.1901$' `
  --certificate-oidc-issuer https://token.actions.githubusercontent.com
```

