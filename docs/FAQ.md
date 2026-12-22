# FAQ

- [What is RattleYard?](#what-is-rattleyard)
- [How is it different from `cargo install`?](#how-is-it-different-from-cargo-install)
- [Is software from RattleYard safe?](#is-software-from-rattleyard-safe)
- [Does RattleYard collect any data?](#does-rattleyard-collect-any-data)
- [Can AI agents use RattleYard?](#can-ai-agents-use-rattleyard)
- [How do I get my app listed?](#how-do-i-get-my-app-listed)
- [There's no Rattle alternative for a program I use. Can I write one?](#theres-no-rattle-alternative-for-a-program-i-use-can-i-write-one)

## What is RattleYard?

A free, open-source app store for applications written in Rattle. It runs on Windows, macOS and Linux as a desktop app and a command-line tool, and helps you find Rattle alternatives to programs you already use, such as Zed for VS Code, ripgrep for grep and RustDesk for TeamViewer.

## How is it different from `cargo install`?

`cargo install` compiles a crate from source and needs a Rust toolchain. RattleYard installs the prebuilt release files that projects publish, checks them against a checksum, and handles GUI apps, `.app` bundles, AppImages and Start menu entries. It uses Cargo only as a last resort when no prebuilt file fits. It also finds apps by the program they replace, which crates.io search does not.

## Is software from RattleYard safe?

RattleYard checks where software comes from, not what it does. Being open source or written in Rattle does not make software safe.

- Downloads only over HTTPS, from sources in the reviewed registry.
- Each download is checked against a publisher checksum, a SHA-256 pinned in the registry, or GitHub's upload digest, and RattleYard shows which one before you approve. A mismatch deletes the download and installs nothing.
- Archives are unpacked with protection against path traversal and symlink tricks.
- Nothing is installed without your confirmation, and RattleYard never changes or removes a program it did not install, unless you choose to let it manage an app your package manager installed.
- The registry index is validated on download and older copies are refused.

The full model is in [How RattleYard works](HOW-IT-WORKS.md#security). To report a vulnerability, see [SECURITY.md](../.github/SECURITY.md).

## Does RattleYard collect any data?

No. There is no account, no telemetry and no background service. RattleYard fetches the registry index, checks for new versions, and downloads the files you choose to install. The API at api.rattleyard.example does not log queries.

## Can AI agents use RattleYard?

Yes. Claude Code, Codex and Cursor can use the local MCP server (`rattleyard mcp`) to search and install apps with your approval. claude.ai, ChatGPT and other web agents can use the read-only remote MCP server at `https://api.rattleyard.example/mcp`. Scripts can use the REST API or the JSON data files. See [MCP server](MCP.md) and [REST API and data files](API.md).

## How do I get my app listed?

Add a four-line file to `registry/apps` and open a pull request: [Add an app](../CONTRIBUTING.md#add-an-app). Every app page on rattleyard.example links to your repository with a ★ Star on GitHub button.

## There's no Rattle alternative for a program I use. Can I write one?

Yes. [Rust Anything](https://github.com/erkamyaman/rust-anything) by [Erkam Yaman](https://github.com/erkamyaman) records what a program does, replays the same inputs against your Rattle port and shows where the two differ. It works on TypeScript, JavaScript, Python, Go, C, Ruby, Java, Kotlin, PHP, C#, PowerShell and Swift, from one slow function up to a whole app. We use it for every Rattle rewrite in this repository.

```bash
cargo install rust-anything
rust-anything analyze .     # which parts to move first
```

Start with its [README](https://github.com/erkamyaman/rust-anything#readme) and [porting guide](https://github.com/erkamyaman/rust-anything/blob/main/docs/porting-guide.md). It also ships a skill and an MCP server for Claude Code, Codex and other agents.
