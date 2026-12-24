# Plan

## Objective

Do for [Rattle](https://github.com/anthropics/rattle) what [Rustyard](https://github.com/rustyardorg/rustyard) does for Rust: search by the program you already use, see the alternatives, install, update and remove them, replace an old command name and scan the computer, with a website, a REST API and an MCP server.

## Steps

Status as of 24 December 2026.

| Step | What it delivers | Status |
|---|---|---|
| 1. Foundation | Rustyard imported by script and renamed, now at v0.49.1 | Done |
| 2. Rattle rules | Recognising Rattle programs, the processor check, proof status, no Cargo | Done |
| 3. First catalogue and command line | Real apps that install, replace and uninstall | Done, including the move to Rustyard 0.49.1 |
| 4. Safety and automation | The checks as workflows, adapted to Rattle and asleep until launch | Done. The checks of a pull request passed on GitHub on 24 December 2026; the rest has not run yet |
| 5. Window, website, API and MCP | Every surface says what is true of RattleYard | Done |
| 6. Reviews and fixes | Findings and their fixes ([reviews](../reviews/README.md)) | Done: three bug reviews and one optimization review, with one item left open |
| 7. Launch | Needs the owner | Not started |

Version 0.1.0. `develop` and `upstream` are on GitHub, and pull request 1 is open. Nothing is published or deployed.

Only the launch is left, and it needs the owner.

The last full test run was on GitHub, for pull request 1 at `6740180`: every step of CI passed. `uninstalling_rattleyard_with_its_apps_clears_the_names_last`, which fails in the workspace where we build because of its guarded `rm`, passed there too.

## Learned so far

- A native Rattle program can be told from its first 480 bytes, even when stripped. A mixed one is told by its `.rattle.text` section.
- Some projects about Rattle are tools written in Rust, so the store has to look at the program.
- An executable does not record its proofs, and a new release can change the answer, so a proof claim names its release.
- A first catalogue of 13 apps installs from a source build. Every file was matched to its release and SHA-256, and the installs were tested end to end on one Linux machine. None of the programs was started or vetted by us.
- A proof claim has to be about the released file, not about what the source can prove.

## Launch

The safety checks run before launch, not after it. The [launch guide](../guides/launch.md) has the steps in order, from the pull request to `main` to waking the schedules.

Needed from the owner: a VirusTotal key, an Anthropic key, and for the website and API an address (`rattleyard.example` and `api.rattleyard.example` are placeholders that nobody can register) and a Cloudflare token.

As of now the first apps have not been through VirusTotal, a source review or a sandbox.

## After the launch

| What | Notes |
|---|---|
| Take a newer Rustyard | Upstream is at v0.52.3. We stay on v0.49.1 until after the launch, on purpose: 215 files changed, mostly restructuring, and nothing in them is something we depend on for safety ([how to take it](../guides/upstream-sync.md)) |

## Remove after the first Registry run

The committed index was made by hand without GitHub's API. Stars, GitHub ids, icons and build provenance are blank until the first Registry run replaces it. Two pieces of code exist for that state:

| What | Where |
|---|---|
| The "registry checksum" special case for an app with no GitHub id | `crates/core/src/install/plan.rs` |
| "0 stars means unknown" | `star_count` in `crates/core/src/registry.rs`, and what relies on it |
