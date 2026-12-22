# Plan

## Objective

Do for [Rattle](https://github.com/anthropics/rattle) what [Rustyard](https://github.com/rustyardorg/rustyard) does for Rust: search by the program you already use, see the alternatives, install, update and remove them, replace an old command name and scan the computer, with a website, a REST API and an MCP server.

## Steps

Status as of 22 December 2026.

| Step | What it delivers | Status |
|---|---|---|
| 1. Foundation | Rustyard imported by script and renamed, now at v0.49.1 | Done |
| 2. Rattle rules | Recognising Rattle programs, the processor check, proof status, no Cargo | Done |
| 3. First catalogue and command line | Real apps that install, replace and uninstall | Done, including the move to Rustyard 0.49.1 |
| 4. Safety and automation | The checks as workflows, adapted to Rattle and asleep until launch | In progress |
| 5. Window, website, API and MCP | Every surface says what is true of RattleYard | Not started |
| 6. Reviews and fixes | Findings and their fixes ([reviews](../reviews/README.md)) | In progress |
| 7. Launch | Needs the owner | Not started |

Version 0.1.0. Nothing is pushed, published or deployed.

## Learned so far

- A native Rattle program can be told from its first 480 bytes, even when stripped. A mixed one is told by its `.rattle.text` section.
- Some projects about Rattle are tools written in Rust, so the store has to look at the program.
- An executable does not record its proofs, and a new release can change the answer, so a proof claim names its release.
- The New app check's workflow no longer matches the code after step 2: its `inspect` job calls removed files and passes arguments the tool no longer takes. Step 4 rewrites it.
- A first catalogue of 15 apps installs from a source build. Every file was matched to its release and SHA-256, and the installs were tested end to end on one Linux machine. None of the programs was started or vetted by us.
- A proof claim has to be about the released file, not about what the source can prove.

## Launch

The safety checks run before launch, not after it. The order:

| # | Do | Notes |
|---|---|---|
| 1 | Push the repository | It stays private. The workflows need the launch switch from step 4 first ([decision 0006](../decisions/0006-asleep-until-launch.md)) |
| 2 | Add the keys | `VIRUSTOTAL_API_KEY` and `ANTHROPIC_API_KEY` |
| 3 | Run the registry build and the install tests by hand | |
| 4 | Run the New app check on the first 15 apps by hand | VirusTotal, source review and sandbox. Step 4 gives it a manual start that takes app ids |
| 5 | Look at the results | |
| 6 | Make the repository public | |
| 7 | Make the first release | Linux x86-64 |
| 8 | Switch the schedules on | Set the repository variable `RATTLEYARD_LIVE` to `true` |

Also needed from the owner: the website address (`rattleyard.example` and `api.rattleyard.example` are placeholders that nobody can register), and `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` to deploy the API.

As of now the first apps have not been through VirusTotal, a source review or a sandbox.

## Remove after the first Registry run

The committed index was made by hand without GitHub's API. Stars, GitHub ids, icons and build provenance are blank until the first Registry run replaces it. Two pieces of code exist for that state:

| What | Where |
|---|---|
| The "registry checksum" special case for an app with no GitHub id | `crates/core/src/install/plan.rs` |
| "0 stars means unknown" | `star_count` in `crates/core/src/registry.rs`, and what relies on it |
