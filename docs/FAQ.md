# FAQ

- [What is RattleYard?](#what-is-rattleyard)
- [Can I use it yet?](#can-i-use-it-yet)
- [Is it made by Anthropic?](#is-it-made-by-anthropic)
- [Which systems does it run on?](#which-systems-does-it-run-on)
- [Why not build apps from source?](#why-not-build-apps-from-source)
- [Is software from RattleYard safe?](#is-software-from-rattleyard-safe)
- [Are the apps proved?](#are-the-apps-proved)
- [What do the proof labels mean?](#what-do-the-proof-labels-mean)
- [Why was an install refused on my computer?](#why-was-an-install-refused-on-my-computer)
- [Does RattleYard collect any data?](#does-rattleyard-collect-any-data)
- [Can AI agents use RattleYard?](#can-ai-agents-use-rattleyard)
- [How do I get my app listed?](#how-do-i-get-my-app-listed)

## What is RattleYard?

A free, open-source app store and package manager for programs made with [Rattle](https://github.com/anthropics/rattle), as a desktop app and a command-line tool. It helps you find what can replace a program you already use. It is a fork of [Rustyard](https://github.com/rustyardorg/rustyard).

## Can I use it yet?

Only by [building it from source](INSTALL.md). Nothing is released and no catalogue is published online. The program has [15 apps](../README.md#the-first-15-apps) built in, on Linux x86-64.

## Is it made by Anthropic?

No. RattleYard is unofficial. It is not affiliated with or endorsed by Anthropic or by Rustyard's makers.

## Which systems does it run on?

Linux x86-64 will ship first. On Windows that means WSL2. macOS may come later, if at all. Rattle programs need an x86-64-v3 processor (AVX2).

## Why not build apps from source?

A Rattle project may also build with `rustc`, but that gives a different program from the one that was proved. So RattleYard installs the files projects release, and does not use Cargo.

## Is software from RattleYard safe?

RattleYard checks where software comes from, not what it does. Being open source or written in Rattle does not make software safe. Rattle itself is a research preview that is not security audited.

- Downloads come only over HTTPS, from sources in the registry.
- A download is checked against a publisher checksum, a SHA-256 pinned in the registry, or GitHub's upload digest, and RattleYard shows which before you approve. A mismatch deletes the download and installs nothing. With no checksum, you are told it is unverified.
- Archives are unpacked with protection against path traversal and symlink tricks.
- RattleYard never changes or removes a program it did not install, unless you choose to let it manage an app your package manager installed.

The first apps have not been through VirusTotal, a source review or a sandbox. Their installs were tested end to end on one Linux machine, but we never started or vetted the programs. The full model is in [How RattleYard works](HOW-IT-WORKS.md#security). To report a vulnerability, see [SECURITY.md](../.github/SECURITY.md).

## Are the apps proved?

That depends on the release, and on what the project says. A program file does not record whether proofs were checked, so RattleYard shows the project's own claim with a link and a quote. No claim means unknown. RattleYard does not repeat the proofs. A claim is about the Linux x86-64 file only, and the command line and window show no label on other systems.

A proved build rules out undefined behaviour under the assumptions Rattle lists. It does not rule out bugs. With proofs skipped, even safe code can corrupt memory.

## What do the proof labels mean?

Rattle can check, while building a program, mathematical proofs about its code. A project can also skip that. The finished program does not show which happened, so the label reports what the project says.

| Label | In plain words |
|---|---|
| Proofs checked | The project says this release was built with all its proofs checked. That rules out memory errors, as far as Rattle's own assumptions hold |
| Partly proved | Part of the app was built without proofs, or is code in another language that proofs do not cover |
| No proofs | The project says it skipped the proofs. Rattle's safety guarantees do not apply |
| Proofs unknown | The project does not say, or what it said was about another release. It does not mean the proofs were skipped |

No label means the app is free of bugs or safe to run. RattleYard has not repeated any proof.

## Why was an install refused on my computer?

Every Rattle program needs a processor with AVX2 and the rest of x86-64-v3: Intel since Haswell (2013), AMD since Excavator (2015) and every Ryzen. On an older one the program would crash, so RattleYard does not install it.

## Does RattleYard collect any data?

No. There is no account, no telemetry and no background service. RattleYard fetches the registry index and app logos, checks for new versions, and downloads the files you choose to install. The API is built not to log queries.

## Can AI agents use RattleYard?

The code has a local [MCP server](MCP.md) (`rattleyard mcp`) that searches and installs with your approval. A read-only remote server and a [REST API](API.md) are written but not deployed.

## How do I get my app listed?

See [Add an app](../CONTRIBUTING.md#add-an-app). Pull requests open once the repository is public.
