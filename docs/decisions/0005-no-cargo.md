# 0005. No Cargo

## Context

Rustyard can fall back to Cargo to build an app from source. A Rattle project may also build with `rustc`, but that gives a different program from the one that was proved.

## Decision

RattleYard does not use Cargo to install apps.

Status: built (step 2).

## Consequences

- An app needs a released download. There is no build-from-source fallback.
- Manifests that name `cargo` or `cargo-binstall` are refused.
- Rustyard's RustSec advisory check, which read `Cargo.lock`, was removed with it, so dependencies are not checked for known vulnerabilities.
- Cargo is still how RattleYard itself is built.
