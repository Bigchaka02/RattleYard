# Optimization review 1

Looked at commit `d2126e5`. Status as of 24 December 2026.

| # | Found | What was done or planned | Status |
|---|---|---|---|
| 1 | The import script's `exclude` patch does not fit 0.49 | Fixed | Done, `91e100b` |
| 2 | 0.49 brings a votes service we do not run | Left out, with its page | Done, `91e100b` |
| 3 | Files we rewrote would conflict at every import | The import leaves them out; upstream changes to them are carried over by hand. The star chart followed when step 5 removed it | Done, `91e100b` and `ce909be` |
| 4 | Our incumbents sit where upstream appends | Moved below the file's header | Done, `91e100b` |
| 5 | A Cargo-to-Homebrew conversion is edited in an upstream file | Move it into the import script if it is small | Open: still converted by hand |
| 6 | Nine places decide separately whether to show a proof | One place decides; nothing is said of a library's proofs | Done, `ae6cd60` |
| 7 | The New app check dropped upstream's build-script rules | Put back: a mixed app can contain Rust that runs at build time | Done, `e8ba43c` |
| 8 | The two checks can look at different files | One rule for the Linux file | Done, `f00474f` |
| 9 | "0 stars means unknown" is decided in several places | Decided in one | Done, `035597a` |

With the same merge, upstream removed the rule that held unscanned releases. We took the removal and put our own rule in `compiled.rs` (`d92dc03`, [decision 0008](../decisions/0008-scan-every-new-release.md)).
