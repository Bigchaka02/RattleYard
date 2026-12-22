# RattleYard

Software written in Rattle, ready to run.

RattleYard is an app store and package manager for programs made with [Rattle](https://github.com/anthropics/rattle), Anthropic's Rust-like verified language. You search by the program you already use, see what can replace it, and install, update or remove it.

**Early. Not launched. Unofficial.** RattleYard is not affiliated with or endorsed by Anthropic or by Rustyard's makers.

## State

As of 22 December 2026:

- Nothing is released, published or deployed. There are no downloads and no website.
- The code is [Rustyard](https://github.com/rustyardorg/rustyard) v0.48.1, renamed, with Rattle's rules added: recognising Rattle programs, refusing processors that cannot run them, and proof labels.
- The first catalogue is being put together.

The [plan](docs/plan/README.md) has the steps and what is left.

## Install

The only way today is to build from source on Linux, from a checkout of the `develop` branch. You need Rust 1.89 or later.

```bash
# The desktop app and the command line (needs libxkbcommon-dev and libwayland-dev)
cargo build --release -p rattleyard

# The command line only
cargo build --release -p rattleyard --no-default-features
```

The program is `target/release/rattleyard`. Run `target/release/rattleyard --help` for the commands. There is no published catalogue to download yet. More in [Install](docs/INSTALL.md).

The first release will be for Linux x86-64. On Windows that means WSL2. macOS may come later, if at all.

## What it is built to do

| Job | How |
|---|---|
| Find a replacement | Search by the name of a program you use, such as `grep` |
| Install, update, remove | From the desktop app or the command line |
| Take over an old command name | `rattleyard replace`, undone with `rattleyard restore` |
| Scan this computer | `rattleyard molt` lists programs that have a Rattle alternative |
| Serve scripts and agents | A website, a REST API and MCP servers (none deployed yet) |

## What it lists

An app is listed when:

- it has a public GitHub repository with an open-source license,
- a release has a Linux x86-64 download,
- the programs it installs were compiled by Rattle. If only some were, it is labelled **Partly Rattle**.

Its manifest is data only, with no commands or scripts. See [Add an app](CONTRIBUTING.md#add-an-app).

## What you should know about safety

- Rattle is a research preview. It is not maintained and not security audited.
- Rattle programs need an x86-64-v3 processor (AVX2). Nothing in a program checks this when it starts.
- A build with proofs skipped gives no guarantees: even safe code can corrupt memory. A proved build rules out undefined behaviour under listed assumptions. It does not rule out bugs.
- Each app is labelled **Proofs checked**, **Partly proved**, **No proofs** or **Proofs unknown**. This is the project's own claim about one release, with a link. RattleYard does not repeat the proofs. See [what the labels mean](docs/FAQ.md#what-do-the-proof-labels-mean).
- A matching checksum shows you got the file the project released, not that it is safe.
- The first apps have not been through VirusTotal, a source review, a sandbox or an install test. Checks are to run before launch.

## Documentation

[docs/README.md](docs/README.md) lists every page. To add an app or work on the code, see [CONTRIBUTING.md](CONTRIBUTING.md). To report a vulnerability, see [SECURITY.md](.github/SECURITY.md).

## Credits

RattleYard by [Bigchaka02](https://github.com/Bigchaka02), based on [Rustyard](https://github.com/rustyardorg/rustyard) by Einar Holt, Mikkel Skretteberg, Oscar Westbye and contributors. MIT licensed: see [LICENSE](LICENSE) and [NOTICE.md](NOTICE.md).
