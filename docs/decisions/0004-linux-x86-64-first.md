# 0004. Linux x86-64 first

## Context

x86-64 Linux, on an x86-64-v3 processor, is Rattle's only official target.

## Decision

Ship Linux x86-64 first. Refuse to install a Rattle program on an older processor, because it would crash.

## Consequences

- The first release is Linux x86-64. On Windows it runs through WSL2. macOS comes later, if at all.
- The code for other systems stays, unshipped, so that upstream merges stay easy.
