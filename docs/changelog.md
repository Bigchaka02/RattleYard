# Changelog

What changed, by date. Nothing has been released.

## 24 December 2026

### First run on GitHub

- `develop` and `upstream` were pushed and pull request 1 was opened. CI, Registry, Dependencies and Workflows passed on their first run.
- Rattle programs are still recognised when a project rewrites the start of the file, as Bob does since 1.2.1.
- pcapinfo is out: GitHub lists no stable release of it. 13 apps: 7 checked, 1 partly, 3 no proofs, 2 unknown.

### Fixes from the third review

- The New app check can work in a private repository.
- A run by hand is not green when the sandbox or the red flags found something.
- The sandbox does not pass a program that could not start.
- The registry refuses `[install.windows]`, `[install.macos]` and `[packages]` for applications.
- The `[[accept]]` entry in an alert can be pasted as it is.

### Window, website, API and MCP server (step 5)

- The website says Linux only. Until there is a release it shows how to build from source; download buttons then appear by themselves.
- The website has a [proof labels](HOW-IT-WORKS.md#proof-status) page at `/proofs/`, a "Proofs checked" filter and a figure for how many apps have it.
- The Why and Code signing pages and the star chart are gone. What RattleYard sends over the network is now under [Privacy](HOW-IT-WORKS.md#privacy).
- The window shows a proof label on every card, has the "Proofs checked" filter and calls nothing popular.
- The `proof` object in the API and MCP answers has `quote`, the project's words. `rattleyard info` shows them.
- The MCP servers' texts use our examples and no longer speak of other systems or package managers.

## 22 December 2026

### Automation (step 4)

- The workflows sleep until the repository variable `RATTLEYARD_LIVE` is `true`, and the website also needs `RATTLEYARD_SITE` ([decision 0006](decisions/0006-asleep-until-launch.md)).
- The New app check reads Rattle projects, can be started by hand on listed apps, and never passes a check that did not run. It scans established projects too.
- Compat tests Linux x86-64 only, and an app fails when the index is wrong about how Rattle built it.
- Release builds Linux x86-64 files into a draft that a maintainer publishes. It carries the published index or stops.
- CI is one Linux job with Rust 1.97.0.
- The import from Rustyard leaves out the workflows, issue forms, pull request template, `SECURITY.md` and the Worker's page.
- Added a [launch guide](guides/launch.md). Nothing has run on GitHub yet.

### Fixes from the second review

- The index keeps one file of an app: the Linux x86-64 file that was read, scanned and run, with its checksums ([decision 0010](decisions/0010-one-app-one-file.md)).
- Accepting a version uploaded by hand no longer skips VirusTotal. A flagged file is accepted by its SHA-256 only.
- No Verified build badge for a program that was committed to the repository.
- The red-flag rules read Bazel files, workflows and scripts without an extension.
- Lanternwold is out, and gz replaces gzip and pigz in part. 14 apps: 8 checked, 1 partly, 3 no proofs, 2 unknown.

### Rustyard 0.49.1

- Merged Rustyard v0.49.1 (`447881c`) by following the [guide](guides/upstream-sync.md).
- RattleYard remembers which apps a package manager had installed before it managed them. `self uninstall --apps` leaves those, and an agent cannot remove them.
- Added `rattleyard unmanage <app>`, which forgets an app a package manager has and leaves it installed.
- APT and DNF removals that would take other packages along are refused.
- Registry builds between the daily ones also look up apps with a new release.
- Every new release is scanned on VirusTotal before it is offered, and a build for publishing needs the key ([decision 0008](decisions/0008-scan-every-new-release.md)). Upstream stopped scanning later releases.
- Left out Rustyard's app requests: the page and its voting service.

### Fixes from the first reviews

- `--need proofs-checked` returns only fully checked apps.
- The proof label speaks only for the Linux x86-64 file and is not shown on other systems. An installed app from another file names the release.
- A proof claim always needs a quote.
- `rattleyard-registry build` lists out-of-date proof claims in `stale-claims.md`.
- Closed gaps in how releases are inspected: see [bug review 1](reviews/bug-review-1.md).

### First catalogue (step 3)

- Added 15 apps and a first index made by hand without GitHub's API.
- 13 of the 15 apps have a proof claim: 9 checked, 1 partly, 3 no proofs. The other 2 have none, so their proofs are unknown.
- Better evidence for the claims of `strictpatch`, `pcapinfo` and `plotlet`. `plotlet`'s names the SHA-256 of the released file.
- Unknown star counts are hidden; `stars` in app records can be `null`.
- Examples and featured apps are Rattle's own: jq, gzip, Hugo, Mermaid CLI.
- A catalogue that cannot be refreshed is reported calmly.
- `cargo xtask e2e` tests `rjq`, `gz` and `mojian`.

### Rattle rules (step 2)

- The registry recognises Rattle programs from the released file and refuses apps with none. GitHub's language share is gone.
- Added `rattleyard-registry inspect <file>`.
- A Linux file named `linux-rattle` is preferred.
- Installing a Rattle app is refused on processors older than x86-64-v3.
- Added proof status: four labels, from a claim that names its release.
- Removed Cargo packages and RustSec advisories.
- In the New app check, "Build match" became "Compiled by Rattle", "Dependencies" was removed, and the rules and review prompt now read Rattle sources.
- App records gained `rattle` and `proof`, and lost `rattle_percent`, `partly_rattle` and `advisories`.

### Foundation (step 1)

- Imported Rustyard v0.48.1 (`c6bf388`) with `tools/upstream/rebrand.py`, onto the `upstream` branch, and merged it into `develop`.
- Added the [guide to taking a newer Rustyard](guides/upstream-sync.md).
- Added the license, notices and credits.
- Added RattleYard's logo and artwork, and the scripts that draw them.
- Started with an empty catalogue. Tests use a sample one.
- Gave the app and website their own headline, credit and links, and removed the Discord, Glama and Rust logo parts.

### Documentation

- Added the plan, this changelog and the decision records.
- Rewrote the pages carried over from Rustyard so that they describe RattleYard as it is.
- Added the architecture page.
