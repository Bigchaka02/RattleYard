# 0008. Every new release is scanned before it is offered

## Context

Rustyard 0.49 dropped its rule that held unscanned releases, and now scans only new listings. Our catalogue is young projects with files uploaded by hand.

## Decision

Keep scanning every new release. The registry asks VirusTotal about the file's hash in our own `compiled.rs`, which already downloads each new release.

| VirusTotal says | What happens |
|---|---|
| Flagged | Refused, with an alert |
| Never seen | The file is uploaded and the answer is unknown. The previous release stays on offer; a first listing waits |
| Clean | The release goes on |

An unchanged release is not asked about again. Without a key, a build for publishing fails; other builds say so and go on.

Status: decided, being built. It has not run for RattleYard.

## Consequences

- A new release can reach people later than it was published.
- The rule is our own code, so taking a newer Rustyard does not remove it.
- A clean scan does not show that a file is safe.
