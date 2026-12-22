# Plan

## Objective

Do for [Rattle](https://github.com/anthropics/rattle) what [Rustyard](https://github.com/rustyardorg/rustyard) does for Rust: search by the program you already use, see the alternatives, install, update and remove them, replace an old command name and scan the computer, with a website, a REST API and an MCP server.

## Steps

Status as of 22 December 2026.

| Step | What it delivers | Status |
|---|---|---|
| 1. Foundation | Rustyard v0.48.1 imported by script and renamed | Done |
| 2. Rattle rules | Recognising Rattle programs, the processor check, proof status, no Cargo | In progress |
| 3. First catalogue and command line | Real apps that install, replace and uninstall | Not started |
| 4. Safety and automation | The checks as workflows, adapted to Rattle and asleep until launch | Not started |
| 5. Window, website, API and MCP | Every surface says what is true of RattleYard | Not started |
| 6. Reviews and fixes | Findings and their fixes | Not started |
| 7. Launch | Needs the owner | Not started |

Version 0.1.0. Nothing is pushed, published or deployed.

## Left for launch

These need the owner:

| Item | Why |
|---|---|
| Make the repository public | Contributions and downloads need it |
| Choose the website address | `rattleyard.example` and `api.rattleyard.example` are placeholders that nobody can register |
| Set the API keys | VirusTotal and the source review each need one (`VIRUSTOTAL_API_KEY`, `ANTHROPIC_API_KEY`) |
| Set up hosting for the API | The Worker deploys with `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` |
| Make the first release | Linux x86-64 |
| Switch the workflows on | Set the repository variable `RATTLEYARD_LIVE` to `true` ([decision 0006](../decisions/0006-asleep-until-launch.md)). The switch is added in step 4 |

The first apps have not been through VirusTotal, a source review, a sandbox or an install test. Those are to run after launch.
