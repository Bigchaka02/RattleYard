# Changelog

What changed, by date. Nothing has been released.

## 22 December 2026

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
