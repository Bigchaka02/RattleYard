# Packaging

> Carried over from upstream and not set up for RattleYard yet: no channel below is live, and the Windows and install-test workflows are not in this repository.

Where RattleYard is published, how each channel gets a new version, and what a maintainer sets up once. The Release workflow (`.github/workflows/release.yml`) builds and publishes every release.

| Channel | Files | How a release gets there | One-time setup |
|---|---|---|---|
| GitHub Releases: zip, tar.gz, Windows setup, macOS app | `cargo xtask macos-app` ([`crates/xtask/src/macos_app.rs`](../crates/xtask/src/macos_app.rs)) | `build` job; `macos-app` joins, signs and uploads the universal app; `windows` (`.github/workflows/windows.yml`) builds, signs and packages the Windows files | see [Windows signing](#windows-signing) |
| `.deb` and `.rpm` | `packaging/nfpm.yaml`, `packaging/linux/` | `build` job, Linux legs: `cargo xtask packages` | none |
| Homebrew cask | [Bigchaka02/homebrew-tap](https://github.com/Bigchaka02/homebrew-tap) | `publish` job starts the tap's `update-cask.yml` | `HOMEBREW_TAP_TOKEN` secret (done) |
| Scoop bucket | [Bigchaka02/scoop-bucket](https://github.com/Bigchaka02/scoop-bucket) | the bucket's Excavator workflow checks for a new release every four hours and updates the manifest from the release's Windows zips and their `.sha256` files; its Install workflow then installs it on Windows and runs `rattleyard --version` | none |
| WinGet `RattleYard.RattleYard` | none in this repo; the manifests live in microsoft/winget-pkgs | `winget` job | see [WinGet](#winget) |
| Windows install script | `site/install.ps1`, served at `https://rattleyard.example/install.ps1` | nothing: it downloads `releases/latest/download/rattleyard-<target>-setup.exe` and its `.sha256`, so it needs those names to stay as they are | none |

The `aur` and `winget` jobs skip themselves until their secrets exist, and run after the release is public. When one fails, the release itself is already out; rerun the job.

Every installed copy finds out about a new version from the registry index. A copy that a package manager installed does not replace itself: `managed_elsewhere` in `crates/core/src/self_update.rs` recognizes Homebrew, Cargo, WinGet, Scoop (any folder laid out as `apps\rattleyard\<version>`, so a custom Scoop root too), Nix and `/usr/bin` (the `.deb`, `.rpm` and AUR packages). For the Homebrew cask RattleYard runs `brew upgrade --cask Bigchaka02/tap/rattleyard` itself and checks the new version; for the others it shows the command to copy, or what to do. A new channel that installs somewhere else needs a line there. The copy that `rattleyard self install` puts in `%LOCALAPPDATA%\Programs\RattleYard` is not managed elsewhere: it updates itself in place, and `rattleyard self uninstall` removes it.

## Windows setup

Each Windows release has three files per CPU: the portable zip, `rattleyard-<tag>-<target>-setup.exe` and a version-less copy of it, `rattleyard-<target>-setup.exe`, so `releases/latest/download/rattleyard-<target>-setup.exe` always gives the newest setup. The setup is `rattleyard.exe` itself under another name: started with no arguments under a file name that contains `setup`, it opens a small window with Install and Cancel, runs `rattleyard self install` and offers to open the installed copy. `--silent` installs with no questions and opens nothing, for scripts. The website's Windows button gives the setup and links the zip as the portable option. The install script downloads the version-less setup, checks its `.sha256` and runs it with `--silent`. WinGet and the self-updater keep using the zip. Uninstall from Settings, Apps, or with `rattleyard self uninstall`.

## Windows signing

[SignPath Foundation](https://signpath.org) signs `rattleyard.exe` for free, with [SignPath.io](https://about.signpath.io). `.github/workflows/windows.yml` builds it on GitHub-hosted runners for both CPUs, uploads both copies as one workflow artifact and sends one signing request to SignPath. One of the approvers approves the request by hand in SignPath. The job then checks each signature, product name and version, and makes the zip, both setup files, their checksums and attestations from the signed file. One request covers both CPUs, so each release needs one approval.

Set up once in the repository's settings (Secrets and variables, Actions):

- Secret `SIGNPATH_API_TOKEN`: the API token of a SignPath user who may submit signing requests to the project.
- Variables `SIGNPATH_ORGANIZATION_ID` and `SIGNPATH_PROJECT_SLUG`, from SignPath.
- Variable `SIGNPATH_SIGNING_POLICY`: the policy releases are signed with, `release-signing` once SignPath Foundation has issued the certificate. Windows does not trust the test certificate, so a release signed with `test-signing` fails its signature check and is not published.

While `SIGNPATH_SIGNING_POLICY` is unset, releases ship unsigned Windows files, as before signing, with a warning in the run and its summary. Once it is set, a missing secret or variable stops the release instead.

In SignPath the project uses the GitHub.com trusted build system and this artifact configuration:

```xml
<artifact-configuration xmlns="http://signpath.io/artifact-configuration/v1">
  <parameters>
    <parameter name="version" required="true" />
  </parameters>
  <zip-file>
    <pe-file-set product-name="RattleYard" product-version="${version}">
      <include path="windows-x86_64-pc-windows-msvc/rattleyard.exe" />
      <include path="windows-aarch64-pc-windows-msvc/rattleyard.exe" />
      <for-each>
        <authenticode-sign />
      </for-each>
    </pe-file-set>
  </zip-file>
</artifact-configuration>
```

`version` is the package version in `Cargo.toml`, which `crates/rattleyard/build.rs` writes into the program as its product version.

To test the setup, run the Windows workflow by hand (Actions, Windows, Run workflow). It signs the chosen branch with the `test-signing` policy and SignPath's test certificate, checks the signatures and keeps the signed files for seven days as the run's `windows-signed` artifact. It publishes nothing. Windows does not trust the test certificate, so the check shows a status other than `Valid`.

While a request waits for approval, the release stays a draft and the Windows job waits, for up to 5 hours. Later releases do not wait for it: only the step that picks the version number runs one at a time. A request that is refused or not approved within 5 hours fails the job and the release stays a draft, never published with unsigned Windows files. Rerun the run's failed jobs to send a new request. A release published after a newer one is not marked latest, and Homebrew, the AUR, WinGet and the MCP Registry keep the newer version.

## Linux packages

`cargo xtask packages <tag> <target> <program> <out dir>` ([`crates/xtask/src/packages.rs`](../crates/xtask/src/packages.rs)) stages the program and a changelog in `target/nfpm/` and runs nFPM for both formats. It uses `nfpm` from PATH, or downloads the pinned version and checks its SHA-256. On a system other than Linux, install nFPM first. To change nFPM's version, change `NFPM_VERSION` and both checksums together.

The program links only glibc 2.35+ and libgcc. The window libraries (xkbcommon, Wayland, X11, Vulkan, EGL) are loaded at runtime, so `nfpm.yaml` lists them by hand: the command line runs without them, so they are recommendations. The rpm names libraries (`libX11.so.6()(64bit)`), not packages, so one file works on Fedora and openSUSE.

CI builds the `.deb` on every pull request, installs it and checks that it runs.

The desktop entry, `linux/io.github.bigchaka02.rattleyard.desktop`, is named after the window's application id (`APP_ID` in `crates/rattleyard/src/gui/chrome.rs`), which is how desktops match the window to its icon. Change both together. The `.deb`, `.rpm`, AUR and Nix packages all install it.

## Scoop

The bucket uses the portable zip, so the zip name, its top folder `rattleyard-<tag>-<target>` and the `.zip.sha256` file must stay as they are. Scoop makes its own Start menu entry, under Scoop Apps, and RattleYard does not offer another one. Scoop will not update a program that is running, so RattleYard tells a Scoop copy to close first and run `scoop update rattleyard`.

## WinGet

WinGet takes a package once a moderator approves it, so the first version goes in by hand. After that, Komac in the `winget` job opens a pull request at microsoft/winget-pkgs for every release.

1. Fork [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs) with the account that will submit. Keep the name `winget-pkgs`.
2. Open the first pull request, for the newest release: `manifests/r/RattleYard/RattleYard/<version>/` with the version, installer and `en-US` locale manifests (schema 1.28.0). [Komac](https://github.com/russellbanks/Komac)'s `komac new RattleYard.RattleYard` writes them; check them with `winget validate` and `winget install --manifest` on Windows. Sign the Microsoft CLA when the bot asks. New packages wait weeks for review.
3. Once RattleYard.RattleYard is listed, add a classic personal access token from the fork's account, with the `public_repo` scope, as the `WINGET_TOKEN` secret. Fine-grained tokens do not work.

What the manifests say about the program:

- `InstallerType: zip`, `NestedInstallerType: portable`, `RelativeFilePath: rattleyard-<tag>-<target>\rattleyard.exe`, `PortableCommandAlias: rattleyard`, one installer each for x64 and arm64. Komac finds the new path in each release's zip, as long as the zip holds one `.exe`.
- No dependencies: `.cargo/config.toml` links the C runtime into `rattleyard.exe`, so it needs no Visual C++ Redistributable.

## Not published, and why

- Flathub and Snap: their sandboxes stop RattleYard from installing to your home folder and running other package managers, which is what it does.
- An APT and DNF repository, so `apt upgrade` and `dnf upgrade` update RattleYard: needs a package signing key and a place to host it.
- cargo-binstall: the crates.io name `rattleyard` belongs to another project.
