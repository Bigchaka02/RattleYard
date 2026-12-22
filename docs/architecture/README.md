# Architecture

One Rust workspace, forked from [Rustyard](https://github.com/rustyardorg/rustyard). The registry tool turns manifests into one index file. The app, the command line, the website and the API all read that file and share the same code to search it.

## Crates

| Crate | What it is | Built on `core` |
|---|---|---|
| `crates/core` | Registry types, search, file matching, the install engine, replace, Molt and the records scripts read. Also the programs `rattleyard-registry` (builds the index), `rattleyard-site` (builds the website) and `rattleyard-compat` (install tests) | |
| `crates/rattleyard` | The command line, the desktop app (iced) and the local MCP server | Yes |
| `crates/api` | The REST API and remote MCP server, as plain functions | Yes |
| `worker` | The Cloudflare Worker around `crates/api`. Its own workspace | Through `api` |
| `crates/site-web` | What the website runs in the browser, as WebAssembly | Yes |
| `crates/app-check` | The New app check's fixed rules and source review | No |
| `crates/xtask` | Project tasks | Yes |

## From a manifest to an installed app

```mermaid
flowchart LR
  M["registry/apps and claims"] --> B["rattleyard-registry build"]
  G["GitHub: repository, release, files"] --> B
  B --> I["index.json"]
  I --> C["app and command line"]
  I --> S["website and data files"]
  S --> A["API and remote MCP"]
  C --> P["plan"]
  P --> X["download, check, unpack"]
  X --> R["receipt"]
```

Nothing is published yet, so the arrows from GitHub to the index and from the index outward describe what happens once it is.

| Stage | What happens | Code |
|---|---|---|
| Read the manifest | Parsed and validated. Unknown fields are refused. Claims are checked against `features.toml` | `core`: `manifest.rs`, `features.rs` |
| Look it up | Repository, license, funding, newest release, and which file each platform gets | `rattleyard-registry`: `resolve.rs`, `release_files.rs`, `assets.rs` |
| Check it is Rattle | The Linux x86-64 file is downloaded and its programs are read, not run | `rattleyard-registry/compiled.rs`, `core/rattle.rs` |
| Check the build and hold changes | Where the files were built; suspicious upstream changes keep the previous release | `verified.rs`, `reconcile.rs` |
| Publish | One `index.json`. A copy of the committed one is built into the program | `rattleyard-registry/build.rs`, `core/build.rs` |
| Plan | What would be done, with the notes to show first. Refuses what cannot run here | `core/install/plan.rs` |
| Install | Download, checksum, safe unpacking, placing files | `core/install`, `archive.rs` |
| Remember | A receipt of every file, so uninstall removes only those | `core/receipts.rs` |

[How RattleYard works](../HOW-IT-WORKS.md) covers behaviour in detail.

## The Rattle-specific code

### Files that are ours

| File | What it does |
|---|---|
| `crates/core/src/rattle.rs` | Says whether a program was compiled by Rattle, native or mixed, from its bytes |
| `crates/core/src/proof.rs` | Turns a claim and the program's kind into one of four proof labels and its note |
| `crates/core/src/bin/rattleyard-registry/compiled.rs` | The registry's and New app check's "Compiled by Rattle", and `inspect` |
| `crates/core/tests/data/elf/` | The first 480 bytes of real programs, for the tests |
| `crates/core/src/credits.rs` | Who makes RattleYard and what it is based on |
| `tools/upstream/rebrand.py`, `tools/brand/` | The import from Rustyard, and the artwork |

### Upstream files we change

The new logic sits in the files above. Changes elsewhere are spread over many of Rustyard's files, but most are small: a call into our code, a label to show, or a Rust-specific part taken out. `git diff upstream develop` shows the current list.

| File in `crates/core/src` | The change |
|---|---|
| `platform.rs` | `runs_rattle()`: whether the processor is x86-64-v3 |
| `install/plan.rs` | Refuses an older processor; adds the proof note |
| `install/mod.rs` | `programs_in`: the programs a download would install, without installing |
| `assets.rs` | Prefers a file named `linux-rattle` |
| `features.rs` | Claims about proofs carry a `version` and give no more than `proof.rs` allows |
| `registry.rs` | Stores what was found in each download; the language share and RustSec fields are gone |
| `api.rs` | The `rattle` and `proof` fields |
| `manifest.rs`, `pkgmgr.rs` | No Cargo packages |

Outside `core`, the command line, window and website show the labels, and `crates/app-check` reads Rattle's source files where it read Cargo's.

The reason to keep changes there small is the next merge. Git brings in what Rustyard changed, and each line we edited in the same place is a possible conflict ([decision 0001](../decisions/0001-fork-rustyard.md), [upstream-sync.md](../guides/upstream-sync.md)). Put new Rattle logic in a file of our own and call it from theirs.
