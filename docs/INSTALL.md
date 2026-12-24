# Install and update RattleYard

Nothing is published yet. There are no downloads, no packages, no install script, no website and nothing is signed. The only way to get RattleYard today is to build it from source.

## From source

You need Linux on x86-64, Rust 1.89 or later and git. On Windows, use WSL2.

This way works before and after the launch's first merge, because it names the `develop` branch:

```bash
sudo apt install libxkbcommon-dev libwayland-dev   # Debian and Ubuntu; other systems name them differently
git clone --branch develop https://github.com/Bigchaka02/RattleYard
cd RattleYard
cargo build --release --locked -p rattleyard
```

For the command line only, for terminals, servers and containers, leave out the first line and build with:

```bash
cargo build --release --locked -p rattleyard --no-default-features
```

It needs `develop` to be on GitHub, which it is not yet. Until then, build in the copy of the code you have. While the repository is private, you also need access to it.

The website shows a shorter command, `cargo install --locked --git https://github.com/Bigchaka02/RattleYard rattleyard`. It builds the `main` branch, which has the code only **after** the first merge ([launch guide, stage 1](guides/launch.md#1-put-the-code-on-main)).

The program is `target/release/rattleyard`. Copy it to a folder on your PATH if you like. The window needs X11 or Wayland.

A first catalogue of 13 apps is built into the program. No catalogue is published online yet.

Rattle programs themselves need an x86-64-v3 processor (AVX2). RattleYard refuses to install one on an older processor.

## Releases

| System | Plan |
|---|---|
| Linux x86-64 | First release |
| Windows | Through WSL2, using the Linux release |
| macOS | Later, if at all |

## Updates

There is no release to update to. Pull the newer source and build again.

The program has code to update itself from GitHub releases and to update the apps it installed. See [Updates](HOW-IT-WORKS.md#updates).

## Remove

Delete the `rattleyard` program. Remove the apps you installed with it first, with `rattleyard uninstall <app>`. [Where files go](HOW-IT-WORKS.md#where-files-go) lists its folders.
