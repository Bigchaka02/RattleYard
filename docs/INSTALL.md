# Install and update RattleYard

Nothing is published yet. There are no downloads, no packages, no install script, no website and nothing is signed. The only way to get RattleYard today is to build it from source.

## From source

You need Linux and Rust 1.89 or later. Build from a checkout of the `develop` branch.

The desktop app and the command line together:

```bash
sudo apt install libxkbcommon-dev libwayland-dev   # Debian and Ubuntu; other systems name them differently
cargo build --release -p rattleyard
```

The command line only, for terminals, servers and containers:

```bash
cargo build --release -p rattleyard --no-default-features
```

The program is `target/release/rattleyard`. Copy it to a folder on your PATH if you like. The window needs X11 or Wayland.

The first catalogue is still being put together, and there is no published one to download yet.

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
