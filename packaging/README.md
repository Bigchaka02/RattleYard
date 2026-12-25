# Packaging

RattleYard is released for Linux x86-64 only, the one system Rattle compiles for. The Release workflow ([`release.yml`](../.github/workflows/release.yml)) builds every file below and puts them in a **draft** release on GitHub. A maintainer reads the draft and publishes it by hand. No release has been made yet.

| File | What it is |
|---|---|
| `rattleyard-<tag>-x86_64-unknown-linux-gnu.tar.gz` | The program with its window and every command. Needs glibc 2.35 or newer |
| `rattleyard-cli-<tag>-x86_64-unknown-linux-static.tar.gz` | Only the commands, as one static program for any distribution. `site/install.sh` installs this one |
| `rattleyard_<version>-1_amd64.deb`, `rattleyard-<version>-1.x86_64.rpm` | The program with its window as a package, with a menu entry. Made by `cargo xtask packages` from `nfpm.yaml` and `linux/` |
| `<file>.sha256`, `SHA256SUMS` | Checksums of each file, and of all of them |

The files of a public repository also get a build attestation, which `gh attestation verify <file> -R Bigchaka02/RattleYard` checks. GitHub offers none for a private one.

**Updates.** An installed copy hears of a new version from the registry index and finds its file by these names, so do not change them: `crates/xtask/tests/release.rs` fails if `install.sh` or the updater no longer finds them. A copy from the `.deb` or `.rpm` does not replace itself. There is no package repository, so people download the newer package.

**To make a release:**

1. Check that the Registry workflow has published an index. The program carries it, and without one the release stops.
2. `cargo xtask set-version <version>`, and merge that.
3. Run the Release workflow by hand, or push the tag `v<version>` once RattleYard is live. The tag must match the version.
4. Read the draft, then publish it. The files of a published release never change.
5. Run the Registry workflow, or wait for its next run: that tells installed copies.

There are no builds for Windows or macOS and no Homebrew, Scoop, WinGet, AUR or Nix packages.
