# Contributing

RattleYard has not launched. The repository is private and the workflows have not run. This guide says how adding an app and changing the code work, and what will run once it launches.

| I want to | Go to |
| --- | --- |
| Add an app | [Add an app](#add-an-app) |
| Say whether a release was proved | [Proof status](#proof-status) |
| Check a program before submitting it | [Inspect your program](#inspect-your-program) |
| Say what an app can do | [Say what an app can do](#say-what-an-app-can-do) |
| Look up a manifest field | [Manifest reference](#manifest-reference) |
| Change RattleYard's code | [Work on RattleYard](#work-on-rattleyard) |
| Pull a bad release (maintainers) | [Maintainers](#maintainers) |

## Add an app

### Rules

| Rule | Detail |
| --- | --- |
| Open source | A public GitHub repository with an open-source license |
| Linux download | A release with a Linux x86-64 download: a `.tar.gz`, `.tar.xz`, `.zip` or the program itself |
| Built by Rattle | Every program it installs was compiled by Rattle, native or mixed with C or Rust code. If only some were, it is labelled **Partly Rattle** |
| One app per repository | |
| Data only | A manifest has no commands or scripts |

Rattle is recognised from the released program, not from GitHub's language list ([decision 0002](docs/decisions/0002-recognise-rattle-from-the-program.md)). The registry downloads the Linux x86-64 file and reads its programs without running them. It refuses an app when:

- there is no Linux x86-64 download. A package manager package does not count,
- the download is an AppImage, `.deb`, `.rpm` or another format it cannot open,
- it finds no program in it, or none that Rattle compiled,
- a program in it has a name RattleYard does not accept.

A download that unpacks to more than 1 GiB, or a program over 256 MB, gets no answer, so that release is not offered.

An app that was already listed keeps its previous release when a new one fails this, and a maintainer is told. A `library` or `framework` is never installed, so it is not checked this way.

Some apps were left out of the first catalogue on purpose ([decision 0009](docs/decisions/0009-first-catalogue-left-out.md)).

### Steps

1. Create `registry/apps/<id>.toml`. The file name is the app's id: lowercase letters, digits, `-`, `_` or `.`.

   ```toml
   name = "Example"
   repository = "https://github.com/owner/example"
   alternatives_to = ["jq"]
   category = "terminal"
   ```

   That is all most apps need. Description, license, stars, releases and download files come from GitHub.

2. If the project says how its release was proved, add a [proof claim](#proof-status).

3. Check it:

   ```bash
   GITHUB_TOKEN=... cargo run -p rattleyard-core --bin rattleyard-registry -- check registry <id>
   ```

4. Open a pull request.

The tool also rejects unknown fields, an app that is already listed, more than one release file that could match a platform (fix that with an [`asset_pattern`](#platform-overrides)) and an app with no way to install it.

RattleYard offers the latest stable release, the one GitHub marks as Latest. Pre-releases and drafts are never offered.

### Inspect your program

`inspect` says what the registry would find in a program or archive on your computer. It works offline and runs none of the programs.

```bash
cargo run -p rattleyard-core --bin rattleyard-registry -- inspect <file>
```

It takes a program, or a `.tar.gz`, `.tar.xz` or `.zip`, and prints one line per Linux program:

| It says | Meaning |
| --- | --- |
| compiled and linked by Rattle | Native |
| compiled by Rattle and joined with C or Rust code | Mixed. Proofs do not cover the other code |
| not compiled by Rattle | |

It fails when it finds no program that Rattle compiled. It accepts formats by content, so also check that your release file is one of those [the registry can open](#rules).

### How a new app is checked

The check is inherited from Rustyard and adapted to Rattle. It has not run for RattleYard. **The first apps have not been through VirusTotal, a source review or a sandbox.** A maintainer can start it by hand on listed apps, and [the launch](docs/guides/launch.md#3-check-the-apps) does that before anything is public. Pull requests are checked once RattleYard is launched.

A pull request that adds an app is checked in this order:

1. the checks in the table below that cost nothing,
2. VirusTotal and the sandbox run,
3. the source review by Claude, only once every other check is clear,
4. a person merges it.

"Clear" means no check failed, is still waiting, did not finish or needs a maintainer. A note does not hold the source review back. When a check needs a maintainer, the review waits until a maintainer accepts it.

| Check | What it looks at | Can stop a listing |
| --- | --- | --- |
| Compiled by Rattle | The programs in the Linux x86-64 download. All native or mixed passes. If only some are Rattle's, a maintainer decides | Yes, when none is |
| Provenance | Where each release file came from | No |
| Publisher | The age and track record of the account that owns the repository (new projects) | No |
| VirusTotal | Each file of the release, for every new app | Yes |
| Red flags | Fixed rules over the source, such as credential stores named in code that sends data out, or a compiled file kept in the repository | No |
| Sandbox run | The Linux x86-64 programs, run with no network and fake credentials | No |
| Source review | Claude reads the source at the release tag for signs of malware | Yes |

On VirusTotal a file is **clean** when Microsoft Defender finds nothing and at most two other engines flag it. It is **flagged** when Defender flags it or more than two other engines do. In this check, a file that only Defender flags goes to a maintainer, and any other flagged file fails. The registry also refuses a flagged release, so listing one that only Defender flags needs an [`[[accept]]`](#maintainers) with the file's `sha256`. The version alone is not enough.

What does not stop a listing is noted for the reader and the maintainer. The checks read the source and download the files. None of them builds or proves the code.

A repository is **established** when it has 1,000 or more stars, or 100 or more stars and is at least 6 months old. Every other app is labelled **New project**. After an app is listed, each new release of it is offered only once VirusTotal has scanned its Linux x86-64 file and it is clean, as above ([decision 0008](docs/decisions/0008-scan-every-new-release.md)).

### Verified build

RattleYard shows a **Verified build** badge when every file it downloads came from GitHub Actions in the app's own repository: GitHub attests the build, or GitHub Actions uploaded the file from a tag on the default branch. Without it an app is still listed, labelled **Unverified build**. A repository with at least 10,000 stars that is more than a year old is labelled **Large repo** instead. To get the badge, build release files in GitHub Actions and attest them with [`actions/attest-build-provenance`](https://github.com/actions/attest-build-provenance).

A verified build says where a file came from. It says nothing about proofs.

## Proof status

A program file does not record whether its proofs were checked. So RattleYard shows what the project says, and nothing more ([decision 0003](docs/decisions/0003-proof-status-is-a-sourced-claim.md)). The status is about the Linux x86-64 file only: the command line and window show no label on other systems.

### The claim

It goes in `registry/claims/<id>.toml`, next to any other claims of the app. For example, for `rattle-gz`:

```toml
[proofs-checked]
state = "yes"
version = "v0.3.0"
source = "extracted"
evidence = "https://github.com/babang1da/rattle-gz/blob/4b127cf4c39483db863986807f01e09c52ed793c/README.md"
quote = "Release binaries are built by CI with every proof checked and ship with gz-linux-x86_64.build-log."
```

| Field | What to write |
| --- | --- |
| `state` | `yes`: the release was built with all its proofs checked. `partial`: only part of it was. `no`: proofs were skipped |
| `version` | The release the claim is about, such as `v0.3.0`. Required |
| `source`, `evidence`, `quote`, `checked`, `note`, `os` | As for [other claims](#write-a-claim), except that a `quote` is always needed, also with `source = "maintainer"`. A claim with `os` counts only if it includes `linux`. A `note` is shown after RattleYard's own |

Rules:

- **Quote exactly**, word for word.
- **For the release on offer.** A claim says nothing about a later release.
- **Unknown rather than guess.** With nothing to quote, add no claim.
- **The release, not the source.** Say `yes` only when the project says the release itself was built that way, not that the source can be proved.

The drafting tool never writes this claim. A person decides.

### What people see

| Claim | Programs | Label |
| --- | --- | --- |
| `yes` | Native | Proofs checked |
| `yes` | Mixed, or only partly Rattle's | Partly proved |
| `partial` | Any | Partly proved |
| `no` | Any | No proofs |
| None | Any | Proofs unknown |

A claim for another release than the one offered also gives **Proofs unknown**, with a note such as "Checked for v0.3.0; not looked at for v0.4.0 yet." So does a `yes` for programs that have not been looked at yet. `rattleyard-registry check` lists claims that are out of date. `rattleyard-registry build` also writes them to `stale-claims.md`, next to the index, and the Registry workflow is set to show them in its run summary. No issue is opened for them.

For an installed app, the label is shown as it stands only when the install came from the very file that was looked at. Otherwise it names the release, as in "Proofs checked in 0.3.0". An install plan for another file than that one, such as a `.deb`, says "Proofs unknown".

A proved build rules out undefined behaviour under the assumptions Rattle lists. It does not rule out bugs. RattleYard does not repeat the proofs. Proof status never blocks an install. It is also not the [Verified build](#verified-build) badge, which is about where a file came from.

## Say what an app can do

Search and app pages can show features, such as Vim keybindings, with the project's own words as proof.

- The features are listed in [`registry/features.toml`](registry/features.toml).
- What one app has goes in `registry/claims/<id>.toml`.

### Write a claim

```toml
[gitignore-aware]
state = "yes"
source = "extracted"
evidence = "https://github.com/owner/example/blob/<commit>/README.md"
quote = "The exact words from that page."
```

| Field | What to write |
| --- | --- |
| `state` | `yes`, `partial`, `plugin` (with a plugin for the app), `planned` or `no` |
| `source` | `extracted` for words read from the project's pages, by you or by an AI. `author` when you make the app. `upstream` for the project's own metadata, such as its GitHub topics or description. `maintainer` is for RattleYard's maintainers |
| `evidence` | An https page in the app's GitHub repository, or on a site listed in `sites`, at most 300 characters. Link to a commit rather than a branch |
| `quote` | The words on that page, word for word, on one line of at most 240 characters. Needed unless `source = "maintainer"`. A [proof claim](#proof-status) always needs one |
| `checked` | The day a person opened the page and agreed, as `YYYY-MM-DD`. Leave it out otherwise |
| `note` | Optional: one plain line of at most 240 characters |
| `os` | Optional: the systems it holds on when not all (`windows`, `macos`, `linux`) |
| `sites` | Optional, at the top of the file: the project's own sites that evidence may be on, each `https://` and a host with no path. Shared code hosts do not count |

Rules:

- **Quote exactly.** Don't reword, and don't quote another project or a review.
- **Match the description.** The quote must say the app has the feature as `features.toml` describes it.
- **Unknown is never "no".** Leave a feature out when you don't know. A `no` needs a quote where the project says so.
- **Partial, not yes,** for a feature that is experimental, off until you turn it on, or reached only through a separate program (add a `note`). `plugin` is only for plugins the app itself loads.
- **AI-drafted claims are welcome** when every quote is exact. A claim says "not checked" until a person opens its page and sets `checked`.

### Draft claims from a README

The registry tool can draft claims. It uses no AI: it looks for sentences in the app's README and GitHub topics that name a feature the way search reads them.

```bash
GITHUB_TOKEN=... cargo run -q -p rattleyard-core --bin rattleyard-registry -- suggest registry registry/index.json <id>...
```

It prints drafts as TOML. `--write` adds them to the end of `registry/claims/<id>.toml`. Drafts are a start, not claims: some use a feature's word in another sense. Open the page, read each sentence, fix the state and delete what is wrong before you commit.

### Check your changes

```bash
cargo run -q -p rattleyard-core --bin rattleyard-registry -- validate registry
cargo run -q -p rattleyard-core --bin rattleyard-registry -- quotes registry [<id>...]
```

`quotes` fetches each evidence page and fails when a quote is not on it, word for word.

### Add a feature

Add a `[[feature]]` to `registry/features.toml`:

```toml
[[feature]]
id = "session-restore"
name = "Session restore"
aliases = ["restore session", "reopen last session"]
applies_to = ["development", "productivity", "terminal"]   # leave it out for all categories
description = "Reopens the windows, tabs and files you had open when you last quit."
```

- `applies_to` takes `data`, `development`, `games`, `productivity`, `server`, `social`, `system` and `terminal`.
- `description` is one plain line of at most 240 characters.
- Name a feature by what it is, not what it lacks ("Telemetry-free", not "No telemetry").
- A renamed feature keeps its old id in `renamed_from`. When the meaning changes, give it a new id.
- Each alias is a phrase people type for this feature, not an ordinary word with other meanings.
- No name, alias or id may be the name, an alias or the maker of a program in [`registry/incumbents.toml`](registry/incumbents.toml).
- An alias cannot be only a word search skips, such as "app" or "with", or contain a word about replacing, such as "alternative" or "instead".

Run `rattleyard resolve <words>` to see how a query reads.

## Manifest reference

### Optional fields

```toml
id = "example"               # when it should differ from the file name
description = "..."          # replaces the GitHub description
icon = "https://raw.githubusercontent.com/<owner>/<repo>/HEAD/logo.png"
                             # square PNG or JPEG
binaries = ["example"]       # programs to put on PATH (detected when left out)
gui = true                   # a windowed app
kind = "application"         # or "library" / "framework": searchable, never installed
unofficial = "Instagram"     # an unofficial client of this service
keywords = ["slides", "pptx"]  # up to 12 words people search for that the name
                             # and description don't contain

[packages]                   # package names, for people who use a package manager
apt = "example"
pacman = "example"
homebrew = "example"
```

The package fields are `homebrew`, `homebrew-cask`, `winget`, `scoop`, `flatpak`, `apt`, `dnf` and `pacman`. They do not replace the Linux x86-64 release download. There is no Cargo option ([decision 0005](docs/decisions/0005-no-cargo.md)). List a package only after checking, in that manager's own source, that it points to the app's repository. The same name is not enough.

### Alternatives

`alternatives_to` names programs from [`registry/incumbents.toml`](registry/incumbents.toml). Add a program there if it is missing, with the command names (and for windowed programs the app menu names) that show it is installed. Give it a `maker` when the company's name isn't part of the program's.

A plain name means a full replacement. When an app replaces only part of a program, mark it `partial` and fill in the three fields:

```toml
alternatives_to = [
  "jq",
  { name = "curl", relation = "partial",
    notes = "Covers HTTP requests only. Keep curl for the other protocols.",
    compared_on = "linux",
    checked = "2026-12-22" },
]
```

| Field | What to write |
| --- | --- |
| `notes` | What is missing, and when people should keep the old program |
| `compared_on` | The system you compared them on: `windows`, `macos` or `linux` |
| `checked` | The day you last checked the comparison, as `YYYY-MM-DD` |

Be honest. Don't claim an app is better because it is written in Rattle.

An unofficial client of someone else's service must set `unofficial` to the service's name. Say in its notes what users risk, such as their account being restricted.

### Platform overrides

When RattleYard can't match an app's release files on its own, add `[install.linux]`. The code also accepts `[install.windows]` and `[install.macos]`, but only Linux ships.

| `type` | Means |
|---|---|
| `github-release` | Pick from the latest release; narrow it with `asset_pattern` |
| `zip`, `tar.gz`, `tar.xz`, `binary`, `appimage`, `dmg`, `pkg`, `msi`, `exe`, `deb`, `rpm` | The same, but the file must be this format. On Linux x86-64 only `zip`, `tar.gz`, `tar.xz` and `binary` pass the [Rattle check](#rules) |
| `url`, or a format above with `url` | Download a fixed HTTPS URL. An application needs `sha256` with it |
| `homebrew`, `homebrew-cask`, `winget`, `scoop`, `flatpak`, `apt`, `dnf`, `pacman` | Use that package manager, with `package`. On Linux this leaves nothing to check, so the app is refused |

```toml
[install.linux]
type = "github-release"
asset_pattern = "example-*-linux-x86_64.tar.gz"   # wildcards * and ?, any case
arches = ["x86_64"]                               # when the file names don't say
```

An override is the only source used on that system: if the release has no matching file, the install stops instead of trying package managers.

## Work on RattleYard

```bash
cargo build --release -p rattleyard                        # app and command line
cargo build --release -p rattleyard --no-default-features  # command line only
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p <crate>                                      # while working
cargo test --workspace                                     # before you finish
```

The app needs `libxkbcommon-dev` and `libwayland-dev` on Linux.

### Branches

| Branch | What it holds |
| --- | --- |
| `develop` | Our work. Work here |
| `upstream` | Rustyard as renamed by the import script. Generated, never edited by hand |
| `main` | Not for direct work |

See [Taking a newer Rustyard](docs/guides/upstream-sync.md).

### Rules

- **Keep merges easy.** Put Rattle-specific code in few, separate files.
- **Keep it small.** A new dependency, module or abstraction needs a reason a reviewer can check.
- **Test lightly.** Keep tests that guard real behaviour.
- **No AI decides installs.** Discovery and installation follow fixed rules.
- **Adding an app never needs Rust code.** Teach the file matcher a general naming rule instead, with a test in `crates/core/src/assets.rs`.
- **Be honest in the UI.** What is unknown is shown as unknown. If RattleYard can't verify, automate or undo something, it says so.
- **Don't break the API.** The JSON in `crates/core/src/api.rs` only gains fields. Update `site/openapi.json` in the same change.
- **Use only our own addresses.** Until one is chosen, the placeholders are `rattleyard.example` and `api.rattleyard.example`.
- **Commit messages** are short and plain.

More: [Development](docs/DEVELOPMENT.md) and [How RattleYard works](docs/HOW-IT-WORKS.md).

## Maintainers

A maintainer merges a pull request once its checks are clear and the source review is clean. Three labels steer the check:

| Label | What it does |
| --- | --- |
| `merge` | Accepts what the check asked a maintainer to decide. Claude reads the source, and a pull request that only adds apps merges once CI passes, if no check failed and nothing looked suspicious. Otherwise the check says why and removes the label |
| `hold` | Claude does not read the source. Drafts are not read either |
| `recheck` | Runs the check again |

Before merging a registry pull request by hand:

```bash
cargo build -p rattleyard-core --bin rattleyard-registry
bash .github/app-check/fits-main.sh <number> target/debug/rattleyard-registry
```

The source review needs the `ANTHROPIC_API_KEY` secret and VirusTotal needs `VIRUSTOTAL_API_KEY`. Without them those checks have not run, and must not be read as passed.

[`registry/security.toml`](registry/security.toml) pulls releases and accepts upstream changes. Once the Registry workflow is publishing, a merge publishes a new index.

```toml
[[block]]                    # never offer this
app = "example"
versions = ["v1.4.0"]        # leave out versions and sha256 to pull the whole app
sha256 = ["<64 hex digits>"] # optional: one exact file, if it was swapped
reason = "v1.4.0 was uploaded from a compromised account."   # shown to people who have it
date = "2026-12-22"

[[accept]]                   # a change you have checked, from the alert issue
app = "example"
repo_id = 123456789          # and/or owner_id, version, or sha256 = ["<new file's hash>"]
```

When an app's repository is re-created or changes owner, a release file is replaced, or a new project's release was made less verifiably than the one before, the registry keeps offering the previous release and opens a `Registry alert: <id>` issue. Check what changed, add an `[[accept]]` or a `[[block]]`, and close the issue.
