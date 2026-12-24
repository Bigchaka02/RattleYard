# The registry

The registry is the list of applications behind RattleYard: each one, the programs it replaces and how to install it. It is kept in this repository and changed through pull requests.

Nothing is published yet. The repository holds the first 13 apps. Their index was made by hand, without GitHub's API, and the first Registry run replaces it.

```
registry/apps/*.toml ──▶ Registry workflow ──▶ index.json ──▶ RattleYard app and command line
  one file per app        validates, resolves    attested       data files and API
                          releases and assets
```

| Path | What it holds |
|---|---|
| `registry/apps` | One manifest per application |
| `registry/claims` | What an application can do, and whether its release was [proved](../CONTRIBUTING.md#proof-status), with the project's words |
| `registry/features.toml` | The features claims can name |
| `registry/incumbents.toml` | The programs that applications replace |
| `registry/security.toml` | Pulled releases and accepted upstream changes |
| `registry/index.json` | The index built into the program |

## Manifests

Each application is a short TOML file:

```toml
name = "Example"
repository = "https://github.com/owner/example"
alternatives_to = ["jq"]
category = "terminal"
```

Description, license, releases and download files come from GitHub. Every field is in the [manifest reference](../CONTRIBUTING.md#manifest-reference), and [Add an app](../CONTRIBUTING.md#add-an-app) has the rules.

## What is checked

Manifests are data only: unknown fields are rejected and there is no field for scripts or commands. For every app the tool checks that:

- the repository exists and has an open-source license,
- the newest release has a file for it, and file matching is unambiguous,
- the Linux x86-64 download has at least one program [compiled by Rattle](HOW-IT-WORKS.md#compiled-by-rattle),
- claims are well formed. A proof claim names its release and quotes the project.

A pull request that adds an app also goes through the [New app check](../CONTRIBUTING.md#how-a-new-app-is-checked). For what happens after an app is accepted, see the [security model](HOW-IT-WORKS.md#security).

## In the index

For each application the index stores what was found in its Linux x86-64 download: the file's name and, for each program, `native`, `mixed` or neither. The language share, crate name and RustSec advisories that Rustyard's index carries are gone.

## Commands

```bash
rattleyard-registry validate registry          # offline: manifests, features, claims
rattleyard-registry check registry [<id>...]   # also GitHub and the download; lists out-of-date proof claims
rattleyard-registry inspect <file>             # offline: did Rattle compile this program or archive?
rattleyard-registry build <registry-dir> <out.json> [--publish]   # makes the index; also writes stale-claims.md
```

Run them as `cargo run -p rattleyard-core --bin rattleyard-registry -- <command>`. `check` uses `GITHUB_TOKEN` if set. `build` asks VirusTotal about new releases with `VIRUSTOTAL_API_KEY`; with `--publish` it fails without the key.

## Reading the registry

The index and one record per app are meant to be published as [JSON data files](API.md#data-files), through the [REST API](API.md#rest-api) and the [MCP server](MCP.md).
