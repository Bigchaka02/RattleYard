# 0009. First catalogue: what was left out and why

## Context

The first catalogue was picked by hand. Some candidates did not fit.

## Decision

| Left out | Why |
|---|---|
| `hiss`, `maraca`, `unrattle` | Tools for Rattle that are written in Rust |
| `recuva` | Shares its name with a well-known product, Piriform's Recuva |
| `rattledex` | Ships Pokémon artwork |
| `aino`, `rattle-lsp` | Need Python and other setup to work |
| `pcapinfo` | GitHub lists no stable release of it, and we offer stable releases only. Back in when it has one |
| `lanternwold` | Has to be started through a separate script. Started by its name, as we install it, keys arrive only after Enter |
| `unpack`, from `rattle-gz` | One app per repository for now |

Status: done. The 13 apps are in `registry/apps`.

## Consequences

- These are not verdicts on safety or quality.
- Any of them can be looked at again if the reason goes away.
