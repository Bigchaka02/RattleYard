# 0001. Fork Rustyard rather than rewrite

## Context

Rustyard already does this job for Rust. It is MIT licensed and about 75,000 lines. It moves fast. Rattle programs cannot start another process yet (Rattle's guide says so), and a store must.

## Decision

Fork Rustyard's Rust code and swap the Rust-specific parts for Rattle ones. The client stays in Rust. The import is a script, `tools/upstream/rebrand.py`, that produces a generated `upstream` branch.

## Consequences

- Much of the source is Rustyard's. It is credited in [NOTICE.md](../../NOTICE.md).
- Nobody edits `upstream` by hand. `develop` merges it and carries our changes.
- Rattle-specific code is kept apart, so merges stay small.
- Taking a newer version is described in [upstream-sync.md](../guides/upstream-sync.md).
