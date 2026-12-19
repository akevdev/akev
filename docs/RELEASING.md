# Releasing Akev

Releases are built by [`.github/workflows/release.yml`](../.github/workflows/release.yml) on
GitHub's runners. A tag produces a **draft** GitHub Release with every package attached and
a Docker image on GHCR; nothing is public until you publish the draft.

## Cut a release

```bash
scripts/release.sh 0.2.0        # bumps every version, commits "Release v0.2.0", tags v0.2.0
git push origin HEAD v0.2.0     # starts the release workflow
```

`scripts/release.sh` keeps the three places the version lives in step: `Cargo.toml`
(`[workspace.package]`, shared by all crates, and `Cargo.lock`),
`desktop/src-tauri/tauri.conf.json` and `ui/package.json`. The workflow stops if they or
the tag disagree. For a pre-release use a numeric suffix (`0.2.0-1`): Windows MSI versions
can't contain letters. A version with a suffix is marked as a pre-release on GitHub.

It also stamps today's date (UTC) as `RELEASE_DATE` in `crates/akev-core/src/lib.rs`. An Akev
Pro licence covers every version released up to its *updates until* date, so this date decides
which licences unlock the build (a build can also be given one with the `AKEV_RELEASE_DATE`
environment variable at compile time).

Before tagging, the script also:

- **Release notes.** Moves the notes under `## Unreleased` in `CHANGELOG.md` below the new
  version. It refuses to run while that section is empty, so write the notes first.
- **Revocations.** Regenerates the licence revocation list
  (`crates/akev-api/src/revoked.txt`) from Stripe with the website's licensing CLI
  (`bun licensing/cli.ts revoked`). It needs the website checkout (`AKEV_WEBSITE_DIR`, default
  `../akev-website`) and an env file with the Stripe settings (`AKEV_LICENSING_ENV`, default
  `~/.config/akev/production.env`). Refunded and charged-back licences stop unlocking new
  builds. `AKEV_SKIP_REVOCATION=1` releases with the list unchanged. These settings can live in
  `.env` (see `.env.example`), which the script reads.
- **Canary.** Runs the canary test, which proves the build trusts the production licence key
  (see below).

### Licence public key

Release builds trust the production licence-signing key: its public half is committed in
`PUBLIC_KEYS` in `crates/akev-api/src/license.rs` (forks can add their own with
`AKEV_LICENSE_PUBLIC_KEY` at build time). The private half lives only in the licensing service
(`akev-website/licensing`) and an offline backup; never commit it.

- **The canary.** `canary_key_verifies_in_release_builds` checks a committed key, `canary-0001`.
  The production signer signed it with updates that ended on 2026-01-01, so it unlocks nothing,
  but it fails the release if `PUBLIC_KEYS` is missing or wrong.
- **Rotating the key.** Generate a new pair (`bun licensing/cli.ts keygen`), *add* its public
  key to `PUBLIC_KEYS` (never remove the old one: every key it signed would stop working),
  release, then switch the service's `LICENSE_SIGNING_KEY`. Sign a new canary with the new key.
- **Custody.** The signing seed and `ACCOUNT_SECRET` belong in the hosting provider's secret
  store and one offline backup (a password manager), not in a plaintext file on a laptop.

When the workflow finishes (about 30–40 minutes), open **Releases**, check the draft (its
notes are this version's section of `CHANGELOG.md`; edit them freely) and press
**Publish release**. Publishing starts the [publish workflow](#the-publish-workflow): the
apt and dnf repositories, the AUR and the MCP Registry. If a job fails, fix it and re-run the
workflow for the same tag: uploads replace the existing files. A re-run uses the workflow
files as they were at the tag, so a fix to the workflow itself doesn't reach it.

Publish only when every job is green. **CI passed on this commit** waits for `ci.yml` on
the tagged commit (it starts when you push) and fails if it fails. The last job,
**Checksums**, waits for it, then writes `SHA256SUMS`, its Sigstore bundle, the SBOM, the
package-manager zip and `latest.json`. A published release without `latest.json` breaks
update checks for every installed app, because they fetch it from the latest release.

Checksums is its own workflow, `release-checksums.yml`. If it fails (or its files need
redoing), fix it on `main` and run it for the tag. It takes the packages already attached to
the release and replaces its own files there, even on a published release:

```sh
gh workflow run release-checksums.yml -f tag=vX.Y.Z
```

## Test build (nothing published)

**Actions → Release → Run workflow** on any branch builds the same packages and keeps them as
workflow artifacts (`release-linux-x64`, `release-linux-arm64`, `release-macos-universal`,
`release-windows-x64`, `release-windows-arm64`, `release-checksums`) for 90 days; the Docker
image is built but not pushed. Use it before a
release, or after changing anything that affects packaging. (CI no longer builds desktop
bundles on every push.)

## What a release contains

| File | What |
|---|---|
| `Akev_<v>_universal.dmg` | macOS app (Apple Silicon + Intel) |
| `Akev_<v>_universal.app.tar.gz` | the same `.app`, zipped (for scripted installs) |
| `Akev_<v>_x64-setup.exe`, `Akev_<v>_x64_en-US.msi` (and `_arm64`) | Windows installers (NSIS, MSI) for x64 and Arm64 |
| `Akev_<v>_amd64.AppImage`, `Akev_<v>_amd64.deb`, `Akev-<v>-1.x86_64.rpm` (and the `aarch64` / `arm64` builds) | Linux desktop app for x64 and Arm64 |
| `akev-<v>-<target>.tar.gz` / `.zip` | the `akev` command-line tool alone, for Linux x64 and Arm64 (glibc 2.35+), macOS (universal) and Windows x64 and Arm64 |
| `SHA256SUMS` | checksums of all of the above |
| `ghcr.io/akevdev/akev:<v>` (and `:<major>.<minor>`, `:latest`) | headless Docker image (linux/amd64, linux/arm64) |

## Code signing

Without signing, the packages work but the operating system warns first-time users. That's
acceptable for a test build and a poor first impression for a launch.

### macOS (Developer ID + notarization)

Needs an Apple Developer Program membership. Add these repository secrets
(**Settings → Secrets and variables → Actions**) and the workflow signs and notarizes the app
automatically:

| Secret | Value |
|---|---|
| `APPLE_CERTIFICATE` | your *Developer ID Application* certificate exported as `.p12`, base64-encoded (`base64 -i cert.p12`) |
| `APPLE_CERTIFICATE_PASSWORD` | the `.p12` export password |
| `APPLE_SIGNING_IDENTITY` | e.g. `Developer ID Application: Your Name (TEAMID)` |
| `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID` | for notarization: your Apple ID, an [app-specific password](https://support.apple.com/102654) and team ID |

With no secrets the app is ad-hoc signed: it runs, but on first launch macOS asks the user to
allow it in **System Settings → Privacy & Security → Open Anyway**. The CLI archive isn't
signed; downloaded with a browser it needs `xattr -d com.apple.quarantine akev` once.

### Windows (Azure Trusted Signing)

The workflow signs every executable and installer through Tauri's
`bundle.windows.signCommand` with [trusted-signing-cli](https://github.com/Levminer/trusted-signing-cli)
when these repository secrets exist:

| Secret | Value |
|---|---|
| `AZURE_CLIENT_ID`, `AZURE_CLIENT_SECRET`, `AZURE_TENANT_ID` | an app registration with the *Trusted Signing Certificate Profile Signer* role |
| `TRUSTED_SIGNING_ENDPOINT` | e.g. `https://weu.codesigning.azure.net/` |
| `TRUSTED_SIGNING_ACCOUNT`, `TRUSTED_SIGNING_PROFILE` | the signing account and certificate profile names |

Without them the installers are unsigned and SmartScreen warns ("Windows protected your PC" →
*More info* → *Run anyway*).

### Linux packages (the repository key)

One OpenPGP key signs the apt and dnf repositories at `packages.akev.dev` and every `.rpm`
(from 0.1.4): RSA 4096, because older apt and rpm can't check newer key types, user ID
`Akev Packages <support@akev.dev>`, no expiry. Its fingerprint:

```
59F4 3832 B047 F454 381B  5F66 0BB7 B4B9 E1F9 D463
```

- **Public key.** Committed as `packaging/linux/akev.asc`. The release workflow checks every
  `.rpm` against it. The publish workflow refuses a secret key that doesn't match it, and
  serves it as `packages.akev.dev/akev.asc` (and `akev.gpg`).
- **Secret key.** The key (passphrase-protected), its passphrase and a revocation certificate
  are in `~/.config/akev/linux-repo/` and `~/.config/akev/linux-repo.env`. Add `secret.asc` as
  the `LINUX_REPO_GPG_KEY` secret and the passphrase as `LINUX_REPO_GPG_PASSPHRASE`. Keep all
  three in a password manager and an offline copy, then delete the files.

Tauri signs each `.rpm` with it (`TAURI_SIGNING_RPM_KEY`) before making the updater signature,
so both signatures cover the same bytes. Without the secrets the `.rpm` files are unsigned
(the workflow warns), and the publish workflow can't update the repositories.

**If the key leaks or is lost**, make a new one (`gpg --quick-gen-key "Akev Packages
<support@akev.dev>" rsa4096 sign never`). Replace `packaging/linux/akev.asc` and the secrets,
publish, and tell users (release notes, website) to fetch the key again with the
[setup commands](#installing-from-the-apt-and-dnf-repositories). Their copy of the old key
keeps trusting whatever it signed, so after a leak, publishing the revocation certificate
isn't enough on its own.

### In-app updates

The desktop app updates itself from `latest.json` on the latest GitHub release
(`plugins.updater` in `tauri.conf.json`), and only installs packages signed with the updater
key. The key pair was made with `cargo tauri signer generate`:

- the public key is in `tauri.conf.json`;
- the private key and its password are in `~/.config/akev/updater.key` and
  `~/.config/akev/updater.env`. Add them as the `TAURI_SIGNING_PRIVATE_KEY` (the key file's
  contents) and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` secrets, keep a copy in a password manager,
  then delete the files.

**Losing the private key means installed apps can never update again**, and a leaked key
lets someone ship updates to every user. With the secrets set, the workflow builds the update
packages (`.sig` files) and the checksums job writes `latest.json`. Without them no update
packages are made and installed apps don't see the release (they can still download it).

An installed app updates from the same kind of package it was installed from. It first looks
for `<os>-<arch>-<installer>` in `latest.json` (`linux-x86_64-rpm`, `windows-x86_64-msi`, …)
and then `<os>-<arch>` (AppImage, NSIS setup, macOS `.app`). If a `.deb` or `.rpm` install
fell back to the AppImage, it would fail with "invalid updater binary format". So every
package type needs its `.sig`, and the checksums job fails if one is missing. The app
upgrades an RPM itself with `pkexec rpm -U --nosignature`. The updater signature has already
been checked, and RPM 6 (Fedora 43+) would otherwise refuse the package unless the repository
key happens to be imported (RPMs before 0.1.4 aren't signed at all).

The CLI and browser UI only *check* (`GET /api/update`, `akev update`): users install with
their package manager or the download.

## Third-party notices

Every archive, app bundle and the Docker image ship `THIRD-PARTY-NOTICES.md`: the licences of
the Rust crates (cargo-about, `packaging/notices/`), BoringSSL and the UI's npm packages
and fonts. The release workflow generates it with `scripts/third-party-notices.sh`; run it
locally with `make notices` (needs `cargo install cargo-about --features cli --locked`). A new
licence type must be added to both `deny.toml` and `packaging/notices/about.toml`.

## Package managers

The release's `akev-<version>-packaging.zip` holds the manifests from `packaging/`, filled in
with that release's checksums (`scripts/package-manifests.sh`). Fix a manifest here in
`packaging/`, never only in the channel: the next release overwrites it.

| Channel | File | How it's published |
|---|---|---|
| Homebrew | `homebrew/akev.rb` (CLI), `homebrew/akev-desktop.rb` (cask) | the `akevdev/homebrew-tap` sync workflow, every 6 hours (`brew install akevdev/tap/akev`); later homebrew-core/cask once eligible |
| Scoop | `scoop/akev.json` | the `akevdev/scoop-bucket` sync workflow, every 6 hours (`scoop install akev/akev`) |
| apt / dnf | the release's `.deb` and `.rpm` (the desktop app) | the publish workflow |
| AUR | `aur/PKGBUILD` (`akev-bin`: the CLI with shell completions) | the publish workflow |
| MCP Registry | `server.json` (its version is set by `scripts/release.sh`) | the publish workflow |
| winget | `winget/*.yaml` (schema 1.12) | by hand: a PR to `microsoft/winget-pkgs` under `manifests/a/Akev/Akev/<version>/` (or `wingetcreate submit`) |

The tap and the bucket check the zip against the signed `SHA256SUMS` before copying it, then
test the result.

### The publish workflow

Publishing a release starts `.github/workflows/publish.yml` (pre-releases are skipped). Each
job checks the release's files against its signed `SHA256SUMS` and tests the result before it
publishes anything:

- **apt and dnf** (`linux-repo`):
  1. Takes the `.deb` and `.rpm` packages of the last three releases. An `.rpm` that isn't
     signed with the repository key is left out, which means every release before 0.1.4.
  2. Builds signed repositories with `scripts/linux-repos.sh`.
  3. Installs Akev from them in clean Ubuntu 22.04, Debian 13 and Fedora containers
     (`scripts/linux-repos-test.sh`).
  4. Force-pushes them as a single commit to the `gh-pages` branch of `akevdev/packages`,
     which GitHub Pages serves as `packages.akev.dev`.
- **AUR** (`aur`): builds `akev-bin` with `makepkg` in an Arch container, installs it and runs
  `namcap`. Then, if the repository variable `AUR_ENABLED` is `true`, it pushes `PKGBUILD` and
  `.SRCINFO` to `ssh://aur@aur.archlinux.org/akev-bin.git`. **Not published yet:** AUR
  registrations were paused when 0.1.4 came out, so no AUR account holds `AUR_SSH_KEY` and
  `AUR_ENABLED` is unset. Once an account has the key, run
  `gh variable set AUR_ENABLED --body true`, then the `aur` channel for the latest release
  (below); the first push creates the package.
- **MCP Registry** (`mcp-registry`):
  1. Checks that `server.json` names this version.
  2. Checks that the image's `io.modelcontextprotocol.server.name` label matches.
  3. Checks that the image answers an MCP `initialize`.
  4. Runs `mcp-publisher publish`, logged in with GitHub OIDC. The `io.github.akevdev/`
     namespace needs no secret.

Publish the draft only after Checksums has finished: the jobs need `SHA256SUMS`. To redo a
channel, or to try the workflow, run it by hand (**Actions → Publish → Run workflow**: tag,
channel, dry run). A dry run does everything except publish, and it is the only way a
pre-release runs:

```sh
gh workflow run publish.yml -f tag=v0.2.0-1                                # dry run (the default)
gh workflow run publish.yml -f tag=v0.2.0 -f channel=aur -f dry_run=false  # publish one channel
```

It needs these repository secrets:

| Secret | Value |
|---|---|
| `LINUX_REPO_GPG_KEY`, `LINUX_REPO_GPG_PASSPHRASE` | the [repository key](#linux-packages-the-repository-key) |
| `PACKAGES_DEPLOY_KEY` | private half of an SSH key whose public half is a deploy key, with write access, on `akevdev/packages` |
| `AUR_SSH_KEY` | private half of an SSH key registered on the AUR account that maintains `akev-bin` (used only while the variable `AUR_ENABLED` is `true`) |

`packages.akev.dev` is a public repository, `akevdev/packages`, with GitHub Pages serving
the root of its `gh-pages` branch:
- the custom domain is `packages.akev.dev`, with HTTPS enforced;
- the DNS record is `packages CNAME akevdev.github.io` at Cloudflare, *DNS only* (proxied, it
  would break GitHub's certificate).

Pages sites are limited to 1 GB: three releases take about 250 MB, and the job stops at
900 MB.

### Installing from the apt and dnf repositories

The commands for users (they belong on the website's download page):

```sh
# Debian, Ubuntu and derivatives
curl -fsSL https://packages.akev.dev/akev.gpg | sudo tee /usr/share/keyrings/akev.gpg >/dev/null
echo "deb [signed-by=/usr/share/keyrings/akev.gpg] https://packages.akev.dev/apt stable main" |
  sudo tee /etc/apt/sources.list.d/akev.list
sudo apt update && sudo apt install akev

# Fedora, RHEL and derivatives
sudo curl -fsSLo /etc/yum.repos.d/akev.repo https://packages.akev.dev/rpm/akev.repo
sudo dnf install akev
```

The package is the desktop app (`akev-desktop`), for x64 and Arm64. Updates then come with
the system's other updates, and the app's own updater keeps working too.

**Not offered:**
- **Flatpak / Flathub.** The sandbox would stop Akev from launching browsers and terminals,
  changing the system proxy or trusting its CA, so the app would install but not work.
- **Snap.** Strict confinement has the same problem.
- **crates.io.** The crates aren't published; `cargo install --path crates/akev-cli` from a
  checkout works.

## The website repository

The website ([akev.dev](https://akev.dev), with the user docs, pricing and the licensing
service) is a separate repository, checked out next to this one as `../akev-website`. The two
meet in a few places, all by hand:

| What | This repository | The website |
|---|---|---|
| Licence revocations | `crates/akev-api/src/revoked.txt`, refreshed by `scripts/release.sh` | `licensing/cli.ts revoked` (`AKEV_WEBSITE_DIR`) |
| Licence public key | `PUBLIC_KEYS` in `crates/akev-api/src/license.rs` | checked before every production build by `scripts/check-launch.ts` (`AKEV_APP_DIR`) |
| README screenshots | `docs/screenshots/*.png` | made by `scripts/screenshots.ts --format png --scale 1 --out ../akev/docs/screenshots` |
| Version | `Cargo.toml`, `tauri.conf.json`, `ui/package.json` (set by `scripts/release.sh`) | `lib/site.ts` (`version`): update it after each release |
| Release file names | `.github/workflows/release.yml` | `lib/downloads.ts` |
| apt / dnf setup commands | [Installing from the apt and dnf repositories](#installing-from-the-apt-and-dnf-repositories) | the download page |
| Pro feature ids | `crates/akev-core/src/license.rs` | `ProFeature` in `lib/plans.ts` |
| Brand icon | `brand/akev-icon.svg`, `ui/public/favicon.svg` | copies in `public/brand/akev-icon.svg` and `app/icon.svg` |
| Changelog | `CHANGELOG.md` | `content/changelog.md` (longer, for users) |
| Doc links | `README.md` and the UI link to `akev.dev/docs/<slug>/` | `content/docs/<slug>.md`: renaming a page breaks those links |

Two scripts here are only run by hand: `scripts/make-public-repo.sh` creates the public
repository as a single fresh commit (it never pushes), and `scripts/demo-traffic.ts` sends a mix
of realistic requests through a running proxy, for demos and manual QA.

## Not automated yet

* **winget**: the PR to `microsoft/winget-pkgs` is by hand (see [Package managers](#package-managers)).
