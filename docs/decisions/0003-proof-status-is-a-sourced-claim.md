# 0003. Proof status is a sourced claim

## Context

Rattle can build with proofs skipped, and then even safe code can corrupt memory. An executable does not record whether its proofs were checked.

## Decision

Each proof status is a claim with a link and an exact quote from the project, for one release. No claim means "unknown".

## Consequences

- RattleYard does not repeat the proofs, and must not say or imply that it did.
- A claim made for one release says nothing about a later one.
- Re-running the proofs in CI is a possible later step. It needs a prebuilt compiler, much memory and time.
