# Plan

## Objective

Do for [Rattle](https://github.com/anthropics/rattle) what [Rustyard](https://github.com/rustyardorg/rustyard) does for Rust: search by the program you already use, see the alternatives, install, update and remove them, replace an old command name and scan the computer, with a website, a REST API and an MCP server.

## Steps

Status as of 22 December 2026.

| Step | What it delivers | Status |
|---|---|---|
| 1. Foundation | Rustyard v0.48.1 imported by script and renamed | Done |
| 2. Rattle rules | Recognising Rattle programs, the processor check, proof status, no Cargo | Done |
| 3. First catalogue and command line | Real apps that install, replace and uninstall | In progress |
| 4. Safety and automation | The checks as workflows, adapted to Rattle and asleep until launch | Not started |
| 5. Window, website, API and MCP | Every surface says what is true of RattleYard | Not started |
| 6. Reviews and fixes | Findings and their fixes | Not started |
| 7. Launch | Needs the owner | Not started |

Version 0.1.0. Nothing is pushed, published or deployed.

## Learned so far

- A native Rattle program can be told from its first 480 bytes, even when stripped. A mixed one is told by its `.rattle.text` section.
- Some projects about Rattle are tools written in Rust, so the store has to look at the program.
- An executable does not record its proofs, and a new release can change the answer, so a proof claim names its release.
- The New app check's workflow no longer matches the code after step 2: its `inspect` job calls removed files and passes arguments the tool no longer takes. Step 4 rewrites it.

## Launch

The safety checks run before launch, not after it. The order:

| # | Do | Notes |
|---|---|---|
| 1 | Push the repository | It stays private. The workflows need the launch switch from step 4 first ([decision 0006](../decisions/0006-asleep-until-launch.md)) |
| 2 | Add the keys | `VIRUSTOTAL_API_KEY` and `ANTHROPIC_API_KEY` |
| 3 | Run the registry build and the install tests by hand | |
| 4 | Look at the results | |
| 5 | Make the repository public | |
| 6 | Make the first release | Linux x86-64 |
| 7 | Switch the schedules on | Set the repository variable `RATTLEYARD_LIVE` to `true` |

Also needed from the owner: the website address (`rattleyard.example` and `api.rattleyard.example` are placeholders that nobody can register), and `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` to deploy the API.

As of now the first apps have not been through VirusTotal, a source review, a sandbox or an install test.
