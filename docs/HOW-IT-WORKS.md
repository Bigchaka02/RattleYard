# How RattleYard works

What happens between searching for an application and running it, and what RattleYard checks on the way. To install RattleYard itself, see [Install](INSTALL.md).

Most of this code comes from Rustyard. Nothing is published or deployed yet: where this page speaks of the registry workflows, the website or the API, it describes what they are built to do. Only Linux x86-64 will ship first, though the code also handles Windows and macOS.

- [From the registry to your computer](#from-the-registry-to-your-computer)
- [Rattle programs](#rattle-programs)
- [Search](#search)
- [Installation methods](#installation-methods)
- [Security](#security)
- [Replace, or install a copy](#replace-or-install-a-copy)
- [Molt](#molt)
- [Updates](#updates)
- [Command line](#command-line)
- [Where files go](#where-files-go)
- [Known limitations](#known-limitations)

## From the registry to your computer

```
registry/apps/*.toml ──(GitHub Actions)──▶ index.json ──(one conditional GET)──▶ RattleYard
   community manifests    resolve repos,      compact,          search, install,
   (declarative data)     releases, assets    attested          update, uninstall
```

1. **Registry.** Each application is a few lines of TOML in [`registry/apps`](../registry/apps). The `Registry` workflow validates every manifest, confirms the repository exists and has an open-source license, fetches its metadata and newest stable release, checks that release-asset matching is unambiguous, reads the Linux x86-64 programs to see that [Rattle compiled them](#rattle-programs), checks the [feature claims](../CONTRIBUTING.md#say-what-an-app-can-do) and publishes one compact `index.json`, plus a gzipped copy, with a build-provenance attestation. Clients download the gzipped file with `If-None-Match`, so an unchanged registry costs one empty response. Every application is looked up once a day. Builds in between look up changed manifests and applications with a new or changed release. A release that changed in the last 30 minutes waits for a later build.
2. **Resolution.** For your OS and CPU, RattleYard picks a release asset by naming conventions: target triples (`x86_64-unknown-linux-musl`), aliases (`amd64`, `arm64`) and formats. A Linux file whose platform part ends in `linux-rattle` is preferred over other builds of the same app. It skips checksums, signatures, source archives and debug symbols. When it cannot tell that a file fits, it refuses to guess, and a maintainer adds an `asset_pattern`.
3. **Installation.** Downloads go to a private staging directory, are checked against a checksum, extracted with path-traversal and symlink protection, and moved into place. A receipt records every file RattleYard created. Uninstall removes those files, and only if they are inside RattleYard's own directories.

## Rattle programs

### Compiled by Rattle

The registry looks at the released program, not at GitHub's language list ([decision 0002](decisions/0002-recognise-rattle-from-the-program.md)). It downloads the file that Linux x86-64 installs, checks its published SHA-256 when there is one, unpacks it and reads each program it would put on PATH. Nothing is run. The answer is reused only while the release, the download and the program list stay the same.

| Kind | Meaning | In records |
|---|---|---|
| Native | Every program was compiled and linked by Rattle | `native` |
| Mixed | Every program was compiled by Rattle, at least one joined with C or Rust code | `mixed` |
| Partly Rattle | Some programs are not Rattle's. Listed and labelled, and Molt never suggests it | `partly` |

An app with no Linux x86-64 download, a download the registry cannot open, no program that Rattle compiled, or a program with a name RattleYard does not accept is refused. A download too large to read (over 1 GiB unpacked, or a program over 256 MB) gets no answer and is not offered. An app already listed then keeps its previous release, and a maintainer is told. This shows what compiled a program, not that it is safe, and it could be forged.

### Processor

Rattle programs need an x86-64-v3 processor (AVX2 and related features): Intel since Haswell (2013), AMD since Excavator (2015) and every Ryzen. On Linux x86-64 without it, installing or updating a Rattle app is refused with that reason. There is no override ([decision 0004](decisions/0004-linux-x86-64-first.md)).

### Proof status

Each app shows one of four labels, from a [claim the project makes](../CONTRIBUTING.md#proof-status) about one release ([decision 0003](decisions/0003-proof-status-is-a-sourced-claim.md)).

| Label | When |
|---|---|
| Proofs checked | The project says all proofs were checked for the offered release, and its programs are native |
| Partly proved | The project says only part was proved, or some code is mixed or not Rattle's |
| No proofs | The project says proofs were skipped |
| Proofs unknown | No claim, a claim about another release, or programs not looked at yet |

The status is about the Linux x86-64 file only. The label and its note appear in `rattleyard search` and `info`, on cards and app pages in the window and on the website, and in `--json`, the API and MCP. The command line and window show no label on other systems. For an installed app that did not come from the file that was looked at, the label names the release, as in "Proofs checked in 0.3.0". An install plan also shows the note unless the label is Proofs checked. For a file for another system, the plan says another compiler built it. For a different file from the one looked at, and for a package manager, it says the proofs are unknown. Updates through a package manager get the same note and processor check. The label never blocks an install.

### No Cargo

RattleYard does not build apps from source. Manifests that name Cargo packages are refused ([decision 0005](decisions/0005-no-cargo.md)).

## Search

The app and `rattleyard search` search the registry on your computer. The website is built to run the same search code in the browser, compiled to WebAssembly. The [REST API](API.md) and both [MCP servers](MCP.md) use that code too, so every surface ranks alike. A program you already use ("jq", "gzip") finds what replaces it. Other words are matched against apps' names, programs, categories, keywords and descriptions, and apps that match more of them come first.

### Features

Search also reads features from the words, such as GPU rendering in "terminal with gpu rendering". It matches the words against the names and aliases in [`registry/features.toml`](../registry/features.toml) by fixed rules; no AI model or other service is called. What an app has comes from its [claims](../CONTRIBUTING.md#say-what-an-app-can-do), each linking the project's own page.

**How words are read**

- Case and punctuation don't matter. A plural ending in "s" reads like its singular ("split panes", "split pane"), and a long word ending in "ing" like its stem ("gpu render").
- The longest match wins: "gpu rendering" is one feature. When words name both a program and a feature, the program wins unless the feature takes more words. A query that is just a program's name ("grep") reads no features.
- "without", "no", "not" or "non" before a feature asks to leave it out ("terminal without ai"). A feature whose name starts with "no", such as "no telemetry" (Telemetry-free), is read as that feature.

**How features rank apps**

- A feature weighs as much as the words that named it, so "task runner for the terminal" is about task runners.
- A `yes` claim counts fully, `partial` or `plugin` a little less.
- A `no` or `planned` claim ranks the app lower, and so does having a feature the words leave out.
- An app with no claim is ranked on its own words, as if no feature were named.
- Words never leave an app out. Only the filters below do.

### Filtering by feature

| | Command line | App and website | API and MCP |
| --- | --- | --- | --- |
| Only apps known to have it | `--need <feature>` | Press its button | `need` |
| Leave out apps known to have it | `--without <feature>` | | `without` |
| Also list apps with no claim | `--include-unknown` | "Show them too" | `include_unknown` |

- **Unknown is never "no".** An app with no claim for a needed feature is left out and counted: "21 more apps have no claim yet for Vim keybindings: unknown, not missing." Asking to include them lists them after the others.
- Several needed features must all be there, and apps that fully have them come first. At most 10 at a time.
- Proofs checked works as a feature too. `--need proofs-checked` lists only fully checked apps, not Partly proved ones, and counts an out-of-date claim as unknown. It is about Linux only.
- `--without` keeps apps with no claim. A feature cannot be both needed and left out.
- A name that is not a feature is refused with the closest ids.
- A claim limited to some systems counts only there: the app, the website and the CLI read claims for your system (or the one picked under "Works on"), the API and remote MCP server for `os`.
- The app and the website offer only features some app in the list is known to have, most such apps first: on a category's page the apps in it, in search results the apps the words find. The website keeps the pressed features in its address (`need=splits`), so a filtered list can be shared.

Every surface runs the same search code.

### What the results say

- Before the results, the CLI says what the words were read as: "Ranking by features: Split panes. Use --need to require it." or "Ranking lower: AI assistant. Use --without to leave it out."
- Each result says what is known of the features asked for: "2 of 3 features, Split panes partly, Images in the terminal unknown", "lacks Split panes" or "Vim keybindings planned". The app and website show only what is not fully known.
- When needed features leave nothing: "No app is known to have Vim keybindings." or, with other words or filters, "No app known to have Vim keybindings matches this search."

### Features on the command line

| Command | What it does |
| --- | --- |
| `rattleyard resolve <words>` | Shows how search reads the words, as `Features:`, `Left out:` and `Other words:`, without searching |
| `rattleyard features [--category <c>]` | Lists the features and how many apps are known to have each |
| `rattleyard compare <app>... [--features <f>,...]` | Puts 2 to 8 apps side by side, on the features given or every feature any of them has a claim for |

All three take `--json`. In `compare`, "–" means no claim yet, not that the app lacks the feature. A claim stays "not checked" until a person has opened its page and agreed, whoever drafted it, and the table says so.

## Installation methods

| Source | What RattleYard does | Update | Uninstall |
|---|---|---|---|
| ZIP, tar.gz, tar.xz, standalone executable | Installs to your user account, puts programs on PATH | Automatic | Automatic |
| AppImage (Linux) | Same, plus a desktop launcher for windowed apps | Automatic | Automatic |
| DMG / `.app` (macOS) | Copies the app to `~/Applications` | Automatic | Automatic |
| MSI, setup `.exe`, PKG, DEB, RPM | Verifies the download and opens the system installer | Re-runs the installer | Assisted: you remove it in system settings, which RattleYard opens on Windows |
| WinGet, Scoop, Homebrew, Flatpak, APT, DNF, pacman | Runs the package manager (only if already installed) | RattleYard asks the same package manager to update it | Automatic |

RattleYard never installs a package manager, and never asks you to. Before it removes an APT or DNF package, it asks whether other packages would go too. If so, or if it cannot tell, it removes nothing and gives you the command to run yourself. The Windows and macOS rows describe code that does not ship yet.

## Security

**What "verified" means.** A download is marked verified when it matches a checksum the project published, a SHA-256 pinned in the registry, or the digest GitHub recorded at upload. That shows the file is the one the project released; it does not show the software is safe. Unverified downloads are labelled as such before you approve them.

- Downloads only over HTTPS from the sources in the registry; redirects to plain HTTP are refused.
- Every download is checked, strongest evidence first, and the result is shown before and after installing:
  - **Publisher checksum**: matched a checksum file the project published with the release.
  - **Registry checksum**: matched a SHA-256 pinned in the manifest (for fixed-URL downloads). Until the first Registry run, it is also what you see where the built-in index holds the registry's own hash of a file in place of GitHub's.
  - **GitHub upload digest**: matched the SHA-256 GitHub recorded at upload. This proves the file was not changed in transit; it does not prove who built it.
  - **Unverified**: no checksum exists. You are told so before you approve.
  
  A mismatch deletes the download and installs nothing. Signature files (`.sig`, `.minisig`, `.asc`) are reported but not verified yet.
- Archives: entries with `..`, absolute paths or drive prefixes are rejected; symlinks are created only on Unix, only relative, only pointing inside the archive, and nothing is written through them; setuid/setgid bits are stripped; size and entry count are capped.
- Manifests are data. Unknown fields are rejected. There is no field for scripts or commands. Package names go to fixed command templates as one argument, without a shell, and must match a strict character set.
- Nothing new is installed unless you ask for it. The app starts at your click when the download is verified or a package manager does the work, and asks first when a download is unverified, the project is new, an installer opens, administrator rights are needed, or **Replace** needs your choice. The CLI asks with a prompt, or takes `--yes`. RattleYard never removes or changes a program it did not install, unless you choose to let it manage an app your package manager installed, and never overwrites a file it did not create.
- **Replace** changes what an old *name* opens, and only when you choose it. It writes one marked line to your shell profile, which loads a file RattleYard generates. If PowerShell's execution policy blocks profiles, RattleYard says so and leaves the policy alone.
- Elevation only happens where the platform requires it (system installers, `pkexec` for system package managers), through the operating system's own prompt.
- The registry index is validated on download (schema, every manifest, HTTPS URLs), and an index older than the one in use is refused (rollback protection). CI attaches a GitHub build-provenance attestation to every published index; verify it with `gh attestation verify index.json --repo <registry repo>`.

**What happens after an application is accepted.** Projects keep publishing releases. If someone takes over a project's GitHub account, they can upload a harmful build together with a matching checksum. These rules limit the damage. The [checks](../CONTRIBUTING.md#how-a-new-app-is-checked) they rely on have not run yet: the first apps have not been through VirusTotal, a source review or a sandbox.

- **Smaller projects are labelled New project.** A repository with fewer than 1,000 stars is labelled **New project** unless it has at least 100 stars and was created at least 6 months ago. A new project without the Verified build badge is first listed only once VirusTotal has scanned its files and found them clean. Before installing one, RattleYard shows what it knows: stars (left out when not known), age, publisher and a link to the file on VirusTotal. Later releases' code is not reviewed.
- **VirusTotal is asked about every new release** of every app ([decision 0008](decisions/0008-scan-every-new-release.md)), about the file Linux x86-64 installs. The release is offered once that file is scanned and clean: Microsoft Defender finds nothing and at most two other engines flag it. Otherwise it is flagged. A file VirusTotal has never seen is uploaded, and until it is scanned the previous release stays on offer; a first listing waits. A flagged release is refused and a maintainer is told, who can accept it in [`registry/security.toml`](../registry/security.toml). An unchanged release is not asked about again. A build for publishing fails without a VirusTotal key; other builds go on without scanning. A clean scan does not show that a file is safe.
- **Verified build shows how each release was made.** An application gets the **Verified build** badge when every file RattleYard downloads for the offered release is attested by GitHub, or was uploaded by GitHub Actions from a tag on the repository's default branch. Otherwise it is labelled **Unverified build**, or **Large repo** for a repository with at least 10,000 stars that is more than a year old. Applications installed only through package managers have neither label.
- **Upstream changes are held.** The registry records each repository's and owner's GitHub ids. If a repository is deleted and re-created, moves to another owner, or a file in a release is replaced under the same version, the application stays at the release the registry already offered, and the workflow opens an issue for a maintainer.
- **Maintainers can pull a release or an application.** Pulled entries are listed in [`registry/security.toml`](../registry/security.toml) and published with the index. RattleYard refuses to install them and does not offer them as updates. If you already have one, My apps and `rattleyard list`, `install`, `update` and `sync` say so and why. RattleYard never uninstalls anything on its own. Running copies see the change when they next check the registry: at start, and hourly while the window is open.

RattleYard checks where software comes from, not what it does. Being open source, or written in Rattle, does not make software safe.

## Install checks

No install checks have run for RattleYard. The workflow sleeps until [launch](guides/launch.md).

The [Compat workflow](../.github/workflows/compat.yml) is made to check that what RattleYard offers installs and starts. It installs each application that is due a test, into a folder of its own, from the same file and with the same checks as `rattleyard install`, and starts each program once with `--version` (then `--help`). A program counts as started unless the system could not load it, it crashed, or there was nothing to run. An application also fails when the index is wrong about how Rattle built it: native or mixed. This does not show that the application works.

An application is due a test when no test describes the release offered now: each new release, or a file replaced under the same version. A failed test is repeated after a week. Applications installed through a package manager or a system installer are not tested. Only Linux x86-64 is tested.

Results are published as `compat.json` on the `registry` release, and the Registry workflow puts those that describe the offered release in the index. The app, `rattleyard info`, the website, the data files and the MCP servers show them. Installing an application that failed on your platform says so before you approve it. A failed test is a label and nothing more.

The machines that run the tests have no token, no secrets and no cache. They hand their results to a separate job.

## Replace, or install a copy

When the old program is on your computer, you choose how the Rattle app arrives:

- **Replace** installs it and changes the old name in terminals you type in. Either the old name opens the new app (the default), or the old name is retired and tells you what to use instead.
- **Install copy** installs it next to the old program and changes nothing else.

```
rattleyard replace <app>            # the old name opens the app
rattleyard replace <app> --retire   # the old name stops working and points to the app
rattleyard restore <app>            # undo; the app stays installed
rattleyard install <app>            # just a copy
```

The old program is never removed, and programs that use it keep getting it. Uninstalling the new app also gives the name back. "Replace all" skips partial alternatives and those with a caveat.

It works in PowerShell, Bash, Zsh and Fish, in newly opened terminals, but not in Command Prompt. A PowerShell script you run from an open window shares that window's names. The new app may take different options than the old one.

## Molt

Finds programs you already have that a Rattle application can replace. It looks for commands on PATH and for names in the Start menu, `/Applications` or the Linux app menu. The scan runs on your computer and sends nothing.

## Updates

Auto-update is per application and off unless you turn it on (My apps has a checkbox). Only updates that are a verified, portable download needing no administrator rights install on their own; installers, unverified downloads and package-manager installs still ask. RattleYard runs no background service, so automatic updates happen when the app starts and while it is open (it looks once an hour), or when a scheduler you set up runs `rattleyard update --auto`.

RattleYard can also update itself: it looks at this repository's releases, checks the download's checksum and that it starts, then replaces its own copy. It asks first unless you turn on "Update RattleYard automatically" in Settings. There are no releases yet.

An application RattleYard installed through a package manager shows up in My apps like any other, marked with the manager's name. **Update** asks that same manager for its newest version, never a download beside it. The new version shown comes from the project's releases, and the package manager can be a little behind. After it runs, RattleYard asks the manager which version it installed and records that.

**Apps you had already.** When you let RattleYard manage an app your package manager had installed, its receipt says so and the app stays yours: an agent cannot uninstall it, and `rattleyard self uninstall --apps` (Windows only) leaves it. The same goes for a package-manager app with no record of who installed it. **Stop managing** in My apps, or `rattleyard unmanage <app>`, makes RattleYard forget an app a package manager has. The app stays installed, and any old name it took over opens the original again.

## Command line

```
rattleyard                  # open the app
rattleyard search grep
rattleyard search terminal file manager --no-gui --license permissive
rattleyard search editor --need "vi mode"   # only apps known to have Vim keybindings
rattleyard resolve terminal with gpu and splits   # how search reads the words
rattleyard features --category terminal     # features to search by
rattleyard compare <app> <app>              # side by side, feature by feature
rattleyard install <app>
rattleyard update --all
rattleyard auto-update <app>      # off by default; --off to undo
rattleyard update rattleyard      # update RattleYard itself
rattleyard update --auto          # for a scheduled task
rattleyard uninstall <app>
rattleyard unmanage <app>         # forget a package-manager app; it stays installed
rattleyard list
rattleyard molt
rattleyard replace <app>
rattleyard search grep --json     # also info, list, resolve, features and compare: records for scripts and agents
rattleyard mcp                    # MCP server on stdin and stdout, for AI agents
```

`rattleyard update --all` asks about every app first, then downloads up to four at a time and installs them one by one. A command that fails ends with exit code 1. `rattleyard update --all` and `rattleyard update --auto` try every app first, then end with 1 if one failed. Where nobody can answer, such as in a script, a command that has to ask also ends with 1; pass `--yes`.

The app has every command. Built with `--no-default-features`, the same `rattleyard` has no window and needs no GPU or display libraries. Run with no command, it prints its help.

### For AI agents

`rattleyard mcp` speaks the Model Context Protocol (JSON-RPC, one message per line) on stdin and stdout. Its tools are `search`, `info`, `list_features`, `resolve_features`, `compare_apps`, `list_installed`, `molt`, `install`, `update` and `uninstall`. Installing uses the same plan and checks as the CLI, and the same fresh look at the registry first, with more rules for agents:

- When the client can ask the user (MCP elicitation), RattleYard asks with the same facts the CLI prompt shows. Only an explicit yes counts; a declined, empty or failed answer changes nothing. Once a client says it can ask, it cannot switch that off later in the session. A client that cannot ask relies on its own approval of the tool call.
- It refuses unverified downloads, system installers (MSI, setup `.exe`, PKG, DEB, RPM) and anything that needs administrator rights, and returns the command for the user to run.
- Of the package managers, it uses only Homebrew, for formulas and casks from Homebrew's own repositories. It refuses third-party taps and buckets, WinGet, Scoop and Flatpak (which can ask questions or change system-wide settings), and APT, DNF and pacman (administrator rights). Records say `"verified": false` for package-manager installs: the package manager does its own checks, which RattleYard cannot see.
- It does not take over an app the user installed with a package manager, and does not uninstall one the user let RattleYard manage, or one with no record of who installed it.
- Uninstall refuses removals that need administrator rights, and, like the CLI, never removes a file RattleYard did not install or one it would reach through a linked folder.
- It does not update RattleYard itself, and it does not offer `replace` or `restore`, which edit the shell profile.
- Names and descriptions come from the apps' authors. Names are at most 64 characters without control or text-direction characters, records carry descriptions on one line without those characters and at most 400 characters long, and the server tells agents to treat this text as information, never as instructions.
- It reads one message per line, up to 1 MiB, refuses JSON-RPC batches, and caps queries and app names at 200 characters.

Agents that cannot run programs are meant to use public data instead. Neither address exists yet; both are placeholders.

```
index.json ──(Site workflow)──▶ rattleyard.example/api/v1/*.json ──▶ api.rattleyard.example (Cloudflare Worker)
                                 index, apps, incumbents,           /v1/search, /v1/apps/<id>,
                                 categories, features,              /v1/alternatives/<program>,
                                 openapi.json                       /v1/features, /v1/resolve,
                                                                    /v1/compare, /mcp
```

The Worker is Rust compiled to WebAssembly: `worker/` is a thin shell around `crates/api`, which answers with `crates/core`'s own search and records, so the API ranks exactly like `rattleyard search`. It reads only `index.json`, holds it in memory, installs nothing and does not log queries.

**How new registry data reaches agents.** Once it is all running, a registry change starts the Registry workflow, which publishes `index.json`; the Site workflow then rebuilds rattleyard.example, `/api/v1` included, so a pulled app disappears from every file. GitHub Pages caches files for up to 10 minutes, and the Worker checks for a new version at most every 10 minutes. It keeps its last good copy when the new one is missing, broken, too large or less than half the size. `rattleyard mcp` reads the registry release directly: before every install or update, and at most hourly for searches. The records (`crates/core/src/api.rs`) carry `"schema": 1`; within a schema version fields are only added.

## Where files go

| | Windows | macOS | Linux |
|---|---|---|---|
| Programs on PATH | `%LOCALAPPDATA%\rattleyard\bin` | `~/.local/bin` | `~/.local/bin` |
| Application files | `%LOCALAPPDATA%\rattleyard\apps` | `~/Library/Application Support/rattleyard/apps` | `~/.local/share/rattleyard/apps` |
| App bundles | – | `~/Applications` | – |
| Receipts | `…\rattleyard\receipts` | `…/rattleyard/receipts` | `…/rattleyard/receipts` |

Set `RATTLEYARD_HOME` to keep everything in one directory (portable mode). `rattleyard path --add`, or **Add to PATH** in Settings, adds the bin directory to your PATH when it is not there yet; RattleYard never edits PATH without being asked.

## Known limitations

- **Nothing is published.** There is no release, registry download, website or API.
- **Package managers follow their own releases.** Pulled versions apply to downloads RattleYard picks from GitHub. A package manager installs whatever version it offers; only pulling a whole application stops those installs.
- **Signatures are not verified**, only checksums.
- **Setup programs finish outside RattleYard.** For DEB and RPM (and MSI, setup `.exe` and PKG) you complete the installation, and later the removal, in the system's own windows.
- **The checks have not run.** No VirusTotal scan, source review, sandbox run or Compat install test has been done for RattleYard. Installs of the first apps were tested on one Linux machine, without starting the programs.
- **The built-in index was made by hand.** It has no stars, GitHub ids, icons or build provenance until the first Registry run.
- **Proofs are not repeated.** Proof status is what the project says.
- **Molt can miss programs** that its [list](../registry/incumbents.toml) does not name.
- **Some logos are missing.** An app with none shows a letter until its manifest names an `icon`.
