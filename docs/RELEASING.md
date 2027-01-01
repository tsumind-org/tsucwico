<div align="center">
<a href="https://tsumind.com"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/brand/tsumind/tsumind-wordmark-240w.png"><img src="../assets/brand/tsumind/tsumind-wordmark-light-240w.png" alt="TsuMIND" height="24"></picture></a>

# Releasing

<a href="https://tsumind.com">tsumind.com</a>
</div>

---

Publishing a release here is not only publishing a download. Every installed
copy checks GitHub Releases on startup and **blocks until it has installed
whatever is newest**. Publishing pushes a mandatory update to everyone.

That is deliberate - see [`SAFETY.md`](SAFETY.md) for why a stale safety
database is worth interrupting people over - but it makes the publish step the
one that deserves care.

---

## Version naming

Releases follow tsumind-standards `VERSIONING.md` 2.2 (v3, from 19 November
2026): version `YY.M.DDNN`, tag `v` + version, release title
`TsuCwico {version}`, files `tsucwico_{version}_windows-x64[-kind].ext`.

| Situation | Tag | Semver in the manifests |
|---|---|---|
| First release on 19 November 2026 | `v26.11.1901` | `26.11.1901` |
| A second release the same day | `v26.11.1902` | `26.11.1902` |
| 3 December 2026 | `v26.12.0301` | `26.12.301` |

Cargo, the MSI bundler and the updater need semver, which has no leading
zeros: on days 1-9 the manifests (and the file names tauri-action derives from
them) drop the day's zero; the tag, the title and the About screen keep it.
The updater *compares* the semver, and `patch = day × 100 + n` sorts in
release order either way.

Tags up to 26.11.1002 (`tsudev-cwico-v26.8.19`, `tsudev-cwico-v26.11.10.2`)
are immutable and stay; `tools/version.py` still parses them, and
`data/version-cases.json` (`updaterOrder`, checked in Python and in Rust with
the `semver` crate the updater uses) proves an installed 26.8.1901 or
26.11.1002 sees the next release as newer.

Never write a version by hand. `tools/version.py` owns the mapping:

```bash
tools/version.py current      # what the project claims right now
tools/version.py next         # the next release tag for today (v26.11.1901)
tools/version.py check        # do all three manifests agree?
```

---

## Cutting a release

### 1. Confirm the tree is green

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
npm --prefix ui run build
python3 tools/check_docs.py --with-tests
python3 tools/test_version.py
```

### 2. Set the version

```bash
tools/version.py set "$(tools/version.py next)"
tools/version.py check
```

This rewrites `Cargo.toml`, `app/src-tauri/tauri.conf.json` and
`ui/package.json`. Nothing else should carry a version.

### 3. Write the changelog entry

Add a section to `CHANGELOG.md` under the new release name. Its body becomes
the release notes users read **inside the mandatory update screen**, so write
it for them rather than for other developers: what changed about what the tool
will and will not remove, and anything they should know before it installs.

The build fails if the section is missing. A blocking screen with no
explanation is worse than no blocking screen - check what it will look like:

```bash
tools/changelog_section.py "$(tools/version.py current | awk '{print $1}')"
```

### 4. Commit and tag

```bash
git status --short   # every change must be a file of this release
git commit -a -m "Release $(tools/version.py current | awk '{print $1}')"
git tag "$(tools/version.py current | awk '{print $1}')"
git push origin main --tags
```

The workflow refuses to build a tag whose version disagrees with the
manifests, so a forgotten step 2 fails in CI rather than shipping a build that
reports the previous version - which, since the updater compares exactly that
number, would tell every user they were already current.

### 5. Check the draft

The workflow drafts a release; it does not publish one. The updater endpoint
resolves `releases/latest`, and **GitHub does not count drafts as latest**, so
nothing reaches users yet.

Before publishing, confirm on the draft:

- [ ] **The whole `build` job is green** and `latest.json` **and** `latest-2026b.json` are both attached, with different signatures (ADR-0006). tauri-action uploads a `latest.json` signed with the new key early in the job; only the last steps replace it with the one older copies accept. Without the two feeds no update is ever delivered. Once `frozen_at` is set, `latest.json` keeps naming that release
- [ ] **First release signed with the 2026B key** (ADR-0006, step 3): `tsumind.com` already serves the `v: 2` key statement that names `tsucwico-updater-2026b`, with its Sigstore bundle. The old statement calls a release signed with any other key unofficial
- [ ] The NSIS installer is attached and its size looks sane (no MSI since ADR-0004)
- [ ] Title is `TsuCwico <version>`; files are `tsucwico_<semver>_windows-x64-setup.exe`, `..._windows-x64-cli.exe` (`cli.exe info` runs), `..._sbom.spdx.json`
- [ ] `SHA256SUMS.txt`, `SHA256SUMS.txt.sigstore.json` and `SHA256SUMS.txt.sig` are attached; the sums list every `.exe`, `.sig`, both feeds and the SBOM; the `cosign verify-blob` command in the notes passes
- [ ] The build job is green, including both "carries no build-machine path" checks (ADR-0003 section 12). They run after tauri-action has already uploaded the installers, so if one fails **delete the draft** (and its tag) instead of publishing it, fix, and tag again
- [ ] The `virustotal` job is green (or skipped without `VT_API_KEY`); a flagged file means a false-positive report first (DISTRIBUTION_TRUST.md 3)
- [ ] **First release named TsuCwico only** (ADR-0001): on a Windows VM with a snapshot, install 26.11.1002 by MSI, launch, accept the update - one "TsuCwico" entry in Add/Remove Programs, none called tsudev-cwico; repeat with the 26.11.1002 NSIS setup
- [ ] The release notes read the way you want them to, in a blocking dialog
- [ ] **The signature verifies against the key this build carries:**

  ```bash
  gh run download <run-id> -n installers -D /tmp/release
  python3 tools/verify_update_signature.py /tmp/release
  ```

  This is the check worth not skipping. A payload signed by the wrong key -
  a rotation applied to the `ky-updater` secrets but not to `tauri.conf.json` -
  produces a release that every installed copy shows as a mandatory update and
  then refuses to install. Users are stuck behind a wall with a broken button,
  and the only way out is downloading a fresh installer by hand.

- [ ] **First release without MSI** (ADR-0004): `tools/sandbox/` both paths (`msi`, `nsis`) - after `setup.exe /P /UPDATE` one "Tsu Cwico" entry in Add/Remove Programs, data kept, shortcut in `Start Menu\Programs\TsuMIND` (TMNC-EXCEPTION: the entry shows productName, kept until TM7-B8)
- [ ] Ideally: install the setup on a Windows machine and run it once

### 6. Publish

Publishing is the moment every installed copy starts blocking on this version.
There is no staged rollout - press it when you are confident.

Publishing also starts `.github/workflows/kenh-phat-hanh.yml` (ADR-0003 section 13),
which raises `products.tsucwico.channels.github.latest` on the signed version
manifest (`tsumind.com/.well-known/tsudev/versions.json`) to this version. From <!-- TMNC-EXCEPTION: đường dẫn /tsudev/ do máy chủ trung tâm đặt -->
then on even copies whose `latest.json` check fails show the lock screen. The
`scoop` channel is raised only once `bucket/tsucwico.json` in
`tsumind-org/scoop-bucket` carries this version and its CLI file; the workflow
re-checks every 6 hours. A failure opens (or comments on) an Issue titled
"Chưa nâng latest bản kê cho v<version>" and never touches the release. To
re-run by hand: `gh workflow run kenh-phat-hanh.yml -f version=<YY.M.DDNN>`.

### 7. Update winget

The build attaches `winget-installer-manifest.yaml` with the real SHA256 and
ProductCode. The package id is `tsumind.TsuCwico` (DP-0006).
`python3 tools/apply_winget_manifest.py <artefact>/winget-installer-manifest.yaml`
writes all three manifests to
`packaging/winget/manifests/t/tsumind/TsuCwico/<version>/`, rendering the version
and locale files from `packaging/winget/template/`. Once the owner has approved
the submission (G8), `scripts/submit-winget.sh <semver>` forks (if needed),
pushes the manifest files and opens the pull request against
[`microsoft/winget-pkgs`](https://github.com/microsoft/winget-pkgs) without
cloning it. Deploy the website first: the manifest's `PrivacyUrl` points at
`cwico.tsumind.com/security/`, which must carry the privacy statement. After the
pull request is merged, change the install command in `README.md`, `winget` in
`packaging/package.json` and the winget-pkgs link in
`website/src/pages/tai-ve.astro` to the new id.

---

## Checking packaging without releasing

```bash
gh workflow run release.yml   # from main only: the ky-updater Environment refuses other branches
```

A manual run builds the installers and uploads them as artefacts without
drafting a release or touching any user. Use it after changing anything about
packaging, the bundler configuration or the build hooks - `cargo build` does
not exercise those, so CI's Windows job will not catch a break there.

---

## If a release turns out to be broken

Because updates are mandatory, a broken release reaches everyone who opens the
app. In order of preference:

1. **Fix forward.** Cut the next release the same day -
   `v26.11.1902` - and publish it. Users who have not yet updated
   go straight to the fixed build; users who did get the fix on next start.
   This is almost always the right answer, and it is what the same-day
   counter exists for.
2. **Unpublish**, if the release is minutes old and the damage is contained.
   Reverting it to a draft removes it from `releases/latest`, so copies that
   have not yet checked stop being told to update. Copies that already
   installed it are not helped.
   The version manifest is **not** rolled back: the server never lowers
   `latest`, so copies still below it stay locked until a newer release is
   published - another reason fix-forward comes first.
3. **Never delete a published release's assets** while leaving the release
   itself up. Installed copies then get a `latest.json` pointing at a file
   that no longer exists, and the mandatory gate becomes a wall with a broken
   button behind it.

The blast radius of a bad release is the reason the workflow drafts rather
than publishes, and the reason step 5 asks you to install it once by hand.
