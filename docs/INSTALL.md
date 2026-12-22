# Install and update RattleYard

The quick commands for each system are in the [README](../README.md#install). This page covers the rest: which file to download, notes for Windows, macOS and NixOS, building from source, letting an AI assistant install it, and updates.

- [Download](#download)
- [Command line only](#command-line-only)
- [From source](#from-source)
- [Windows, macOS and NixOS](#windows-macos-and-nixos)
- [Let an AI assistant install it](#let-an-ai-assistant-install-it)
- [Updates](#updates)

## Download

No package manager? Download RattleYard from [rattleyard.example](https://rattleyard.example/get/). On macOS and Linux, unpack it and run it.

On Windows the download is the RattleYard setup: open it and choose Install. It installs RattleYard as the [script](#windows) does, and Open RattleYard then starts it. If SmartScreen warns you, choose More info, then Run anyway. `rattleyard-...-setup.exe --silent` installs with no questions, for scripts. The zip is the portable option: run `rattleyard` from it to try RattleYard without installing.

Or take the file for your system from the [latest release](https://github.com/Bigchaka02/RattleYard/releases/latest):

| System | x64 | ARM64 |
|---|---|---|
| Windows setup | `rattleyard-v<version>-x86_64-pc-windows-msvc-setup.exe` | `rattleyard-v<version>-aarch64-pc-windows-msvc-setup.exe` |
| Windows portable | `rattleyard-v<version>-x86_64-pc-windows-msvc.zip` | `rattleyard-v<version>-aarch64-pc-windows-msvc.zip` |
| macOS | `RattleYard-v<version>-macos-universal.zip` | same file |
| Linux | `rattleyard-v<version>-x86_64-unknown-linux-gnu.tar.gz` | `rattleyard-v<version>-aarch64-unknown-linux-gnu.tar.gz` |
| Debian, Ubuntu | `rattleyard_<version>-1_amd64.deb` | `rattleyard_<version>-1_arm64.deb` |
| Fedora, openSUSE | `rattleyard-<version>-1.x86_64.rpm` | `rattleyard-<version>-1.aarch64.rpm` |

Install a `.deb` with `sudo apt install ./rattleyard_*.deb` and an `.rpm` with `sudo dnf install ./rattleyard-*.rpm`. On openSUSE: `sudo zypper install --allow-unsigned-rpm ./rattleyard-*.rpm`.

Linux needs glibc 2.35 or later and X11 or Wayland. Every file has a `.sha256` next to it, and `gh attestation verify <file> --repo Bigchaka02/RattleYard` checks where it was built. The `.deb` and `.rpm` are not signed with a package key, and there is no APT or DNF repository yet.

## Command line only

The `rattleyard` command without the window, for terminals, servers and containers: the same commands as the app, built without the GPU and display libraries. On macOS and Linux, x86-64 and ARM64:

```bash
curl -fsSL https://rattleyard.example/install.sh | sh
```

[The script](../site/install.sh) downloads `rattleyard-cli-v<version>-<target>.tar.gz` from the latest release, checks its SHA-256 and that it starts, puts `rattleyard` in `~/.local/bin` (next to the programs RattleYard installs) and runs `rattleyard path --add` if that folder is not on PATH. `RATTLEYARD_VERSION=v1.2.3` picks a release and `RATTLEYARD_NO_MODIFY_PATH=1` leaves your shell profiles alone. To remove it, delete `~/.local/bin/rattleyard`. On Linux it is a static build, so it runs on any distribution, including Alpine, RHEL and Rocky 8 or 9, Amazon Linux and older Debian and Ubuntu. It needs the system's CA certificates (the `ca-certificates` package) to download anything.

With Homebrew, on macOS or Linux:

```bash
brew install Bigchaka02/tap/rattleyard-cli
```

The app and the Homebrew cask already include the same command, so install one or the other.

## From source

Rust 1.89 or later:

```bash
cargo install --git https://github.com/Bigchaka02/RattleYard --locked rattleyard
```

On Linux, install `libxkbcommon-dev` and `libwayland-dev` first, or add `--no-default-features` to build the command line only.

## Windows, macOS and NixOS

### Windows

`irm https://rattleyard.example/install.ps1 | iex` in PowerShell runs [a script](../site/install.ps1) that downloads the newest RattleYard setup for this PC, checks its SHA-256 and runs it with `--silent`: RattleYard goes to `%LOCALAPPDATA%\Programs\RattleYard`, the Start menu, Installed apps and your PATH, with no administrator rights. `rattleyard self uninstall` or Installed apps removes it.

With [Scoop](https://scoop.sh): `scoop bucket add rattleyard https://github.com/Bigchaka02/scoop-bucket`, then `scoop install rattleyard/rattleyard`. Scoop puts RattleYard in `scoop\apps\rattleyard` and in the Start menu under Scoop Apps, and `scoop update rattleyard` updates it. The [bucket](https://github.com/Bigchaka02/scoop-bucket) checks for a new release every four hours.

### macOS

Since 0.8.1 the app is signed with a Developer ID and notarized by Apple, so it opens like any other app, from Homebrew or from the downloaded zip.

### NixOS

Add `inputs.rattleyard.url = "github:Bigchaka02/RattleYard";` to your flake and `inputs.rattleyard.packages.${pkgs.stdenv.hostPlatform.system}.default` to `environment.systemPackages`. Most applications RattleYard installs are built for other Linux systems and need [`programs.nix-ld.enable = true;`](https://github.com/nix-community/nix-ld) to run.

## Let an AI assistant install it

Paste this into an assistant that can run commands on your computer, such as Claude Code or another coding agent:

```text
Install RattleYard (https://github.com/Bigchaka02/RattleYard) on this computer.
1. Find the operating system, its version and the CPU (x64 or ARM64).
2. Use the first method that fits:
   - Windows 10 or 11, in PowerShell: irm https://rattleyard.example/install.ps1 | iex
     (or with Scoop: scoop bucket add rattleyard https://github.com/Bigchaka02/scoop-bucket,
     then scoop install rattleyard/rattleyard; or winget install RattleYard.RattleYard once WinGet lists it)
   - macOS 11 or later with Homebrew: brew install --cask Bigchaka02/tap/rattleyard
   - Arch Linux: yay -S rattleyard-bin (or paru -S rattleyard-bin)
   - Debian 12+ or Ubuntu 22.04+: the .deb for this CPU, then sudo apt install ./<file>.deb
   - Fedora or RHEL 10: the .rpm for this CPU, then sudo dnf install ./<file>.rpm
   - openSUSE: the .rpm, then sudo zypper install --allow-unsigned-rpm ./<file>.rpm
   - Nix: nix profile install github:Bigchaka02/RattleYard
   - Anything else, or if a method fails or finds no RattleYard package: unpack the zip
     or tar.gz for this system and put the rattleyard program (rattleyard.exe on Windows)
     in a folder on PATH. On macOS, move RattleYard.app from the macos-universal zip to
     /Applications.
3. Take files from https://github.com/Bigchaka02/RattleYard/releases/latest and check
   each against its .sha256 file before using it.
4. Run rattleyard --version to confirm it works, then tell me how to open it.
Ask me before running anything with sudo or administrator rights.
```

## Updates

RattleYard tells you when a new version is out. A copy you downloaded for Windows or Linux, or one from `install.sh`, [updates itself](HOW-IT-WORKS.md#updates). On macOS, download the new `RattleYard.app` and put it in place of the old one. A copy from the Homebrew cask updates with one click: RattleYard runs `brew upgrade --cask Bigchaka02/tap/rattleyard` for you and shows its progress.

The `rattleyard-cli` formula updates with `brew upgrade Bigchaka02/tap/rattleyard-cli`. Other package managers update there, and My apps gives the command to copy: `scoop update rattleyard`, `winget upgrade --exact --id RattleYard.RattleYard`, `yay -Syu`, `nix profile upgrade rattleyard`, or the new `.deb` or `.rpm`.
