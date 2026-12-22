# Optimization review 1

Looked at commit `d2126e5`. The accepted items are being done together with taking Rustyard 0.49.1. Status as of 22 December 2026.

| # | Found | What is being done | Status |
|---|---|---|---|
| 1 | The import script's `exclude` patch does not fit 0.49 | Fix it | In progress |
| 2 | 0.49 brings a votes service we do not run | Leave it out, or at least unlink its page | In progress |
| 3 | Files we rewrote would conflict at every import | The import leaves them out; upstream changes to them are carried over by hand | In progress |
| 4 | Our incumbents sit where upstream appends | Move them below the file's header | In progress |
| 5 | A Cargo-to-Homebrew conversion is edited in an upstream file | Move it into the import script if it is small | In progress |
| 6 | Nine places decide separately whether to show a proof | Two shared functions; no label on a library | In progress |
| 7 | The New app check dropped upstream's build-script rules | Put them back: a mixed app can contain Rust that runs at build time | In progress |
| 8 | The two checks can look at different files | Use one file choice, upstream's | In progress |
| 9 | "0 stars means unknown" is decided in several places | Decide it in one | In progress |
