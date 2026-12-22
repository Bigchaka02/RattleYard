# 0008. Every new release is scanned before it is offered

## Context

Rustyard 0.49 stopped scanning later releases on VirusTotal: it dropped the rule that held them, and scans only new listings. We differ on purpose:

- our catalogue is young projects, with files uploaded by hand,
- they have few users, so a bad release may go unnoticed,
- they are built by Rattle, a compiler that is not security audited.

## Decision

Every new release of every app is scanned before it is offered. The registry asks VirusTotal about the hash of the file Linux x86-64 installs, in our own `compiled.rs`, which already downloads each new release.

| VirusTotal says | What happens |
|---|---|
| Flagged | Refused, with an alert. The previous release stays on offer. A maintainer can accept the release in `security.toml`. A first listing that is flagged is left out |
| Never seen | The file is uploaded and the answer is unknown. The previous release stays on offer; a first listing waits |
| Clean | The release goes on |

**Clean** means Microsoft Defender finds nothing and at most two other engines flag the file. **Flagged** means Defender flags it, or more than two other engines do. New programs often get one or two false alarms, so a rule that refused on any single engine would hold back harmless releases.

An unchanged release is not asked about again. Without a key, a build for publishing fails; other builds say so and go on.

Status: built, in `crates/core/src/bin/rattleyard-registry/compiled.rs`. It has not run for RattleYard.

## Consequences

- A new release can reach people later than it was published.
- The rule is our own code, so taking a newer Rustyard does not remove it.
- A clean scan does not show that a file is safe.
