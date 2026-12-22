# Bug review 2

Looked at the commits `0348d55..8d6506a`. 12 findings: 11 accepted, one not. Status as of 22 December 2026: in progress.

| Finding | Found | Decision | Status |
|---|---|---|---|
| 1 | `[[accept]] version`, meant for a file uploaded by hand, also switched off VirusTotal | A flagged file is accepted by its SHA-256 only, so a replaced file is scanned again | In progress |
| 2, the first part of 9, most of 6 | Files for other systems could be offered without anyone reading or scanning them, and surfaces spoke about them. A second check with other rules let a file that only Defender flagged through | The index keeps one Linux file, and one place decides ([decision 0010](../decisions/0010-one-app-one-file.md)) | In progress |
| 3 | "Verified build" could be said of a program that was committed to the repository and only uploaded by GitHub Actions | Look at the files at the tag first, and answer no if the program is among them | In progress |
| 4 | A fixed `url` in a manifest needed no `sha256` | It needs one | In progress |
| 5 | The red-flag rules did not read all they should, and overstated how many files were checked | Read the build files and workflows, and say how many files nobody opened | Partly done in `23ea60a` |
| The second part of 9 | A VirusTotal report with few answers could count as clean | With fewer than 20 engines it is not finished | In progress |
| 7, 8, 11 | Errors in the first catalogue | Lanternwold goes out: it does not work when started by its name. Correct the entries for gz, mojian, bob and spex | In progress |
| 10 | An alert about a refused release does not mention a new owner | Not accepted: the release is refused either way, and the maintainer opens the alert anyway | Left as it is |
| 12 | `accept` compared versions differently from `block` | Compare them the same way | In progress |

## From the review's notes

| Found | Decision | Status |
|---|---|---|
| A release could be built with the committed index, which nothing had scanned | Without a published index the release fails | Done in `e79afa9` |
| The check skipped VirusTotal for established projects, against [decision 0008](../decisions/0008-scan-every-new-release.md) | Scan them too | Done in `23ea60a` |
| The sandbox runs the first five programs in an archive | Run the programs the manifest names | In progress |
| When only Defender flags a file, the check's comment does not say that the registry also needs an `[[accept]]` | Say so | In progress |
