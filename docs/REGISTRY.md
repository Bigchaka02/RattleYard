# The registry

The registry is the list of applications behind RattleYard: each one, the programs it replaces and how to install it. It is kept in this repository and changed through pull requests.

It has no applications yet, and the workflows that publish it have not run.

```
registry/apps/*.toml ──▶ Registry workflow ──▶ index.json ──▶ RattleYard app and command line
  one file per app        validates, resolves    attested       data files and API
                          releases and assets
```

| Path | What it holds |
|---|---|
| `registry/apps` | One manifest per application |
| `registry/claims` | What an application can do, and whether it was proved, with the project's words |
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
- its programs were compiled by Rattle (being added, see [decision 0002](decisions/0002-recognise-rattle-from-the-program.md)).

A pull request that adds an app also goes through the [New app check](../CONTRIBUTING.md#how-a-new-app-is-checked), once launched. For what happens after an app is accepted, see the [security model](HOW-IT-WORKS.md#security).

## Reading the registry

The index and one record per app are meant to be published as [JSON data files](API.md#data-files), through the [REST API](API.md#rest-api) and the [MCP server](MCP.md).
