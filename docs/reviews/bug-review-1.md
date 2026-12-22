# Bug review 1

Looked at commit `ba4aa77`. 16 findings: 15 from the bug review and one (16) from writing the documentation. All were accepted and fixed in `0348d55`.

| # | Severity | Found | Done |
|---|---|---|---|
| 1 | High | A release swapped in from an older one kept the newer release's Rattle answer | It is inspected itself, and skipped if refused or unknown |
| 2 | High | "Proofs checked" also spoke for systems Rattle does not compile for | It holds only for the Linux x86-64 file; other systems show no label |
| 3 |  | `check <id>` failed once any other app had claims | Claims are checked against all manifests, then the apps are picked |
| 4 |  | An earlier answer was reused after the file or program list changed | Reuse also needs the same download and program list |
| 5 |  | Program names from archives reached people and logs uncleaned | Names are refused or cleaned |
| 6 |  | Out-of-date proof claims were not reported | `build` lists them in `stale-claims.md` and the run summary |
| 7 |  | Package-manager updates skipped the processor check and proof note | Both added |
| 8 |  | The offered release's status was shown beside an installed one | Shown as is only for the same file; otherwise it names the release |
| 9 |  | A claim could be shown as the project's words when it said nothing | A proof claim always needs a quote; "says the project" only for its own answer |
| 10 |  | One release could exhaust the builder's memory | Size limits on unpacking and on programs |
| 11 |  | The file inspected could differ from the file installed | The plan says "Proofs unknown" and why |
| 12 |  | `linux-rattle` also matched inside an app's name | It must end the platform part |
| 13 |  | `rattle` was not treated as a platform word | Added |
| 14 |  | An old Cargo setting stayed in the settings file | Dropped quietly when read |
| 15 |  | An unreadable `rattle` field rejected the whole index | It reads as unknown |
| 16 |  | `--need proofs-checked` also returned partly proved apps | Only fully checked apps count |
