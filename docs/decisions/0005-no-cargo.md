# 0005. No Cargo

## Context

Rustyard can fall back to Cargo to build an app from source. A Rattle project may also build with `rustc`, but that gives a different program from the one that was proved.

## Decision

RattleYard does not use Cargo to install apps.

## Consequences

- An app needs a released download. There is no build-from-source fallback.
- Cargo is still how RattleYard itself is built.
