# Taking a newer Rustyard

RattleYard is a fork of [Rustyard](https://github.com/rustyardorg/rustyard). The branch `upstream` holds nothing but Rustyard as renamed by [`tools/upstream/rebrand.py`](../../tools/upstream/rebrand.py); nobody edits it by hand. `develop` merges it and carries our own changes, so git brings in only what changed upstream.

## Before you start

- See what the new version adds. For anything we will not run or will write ourselves, add it to `LEAVE_OUT` or `PATCHES` in the script and commit that on `develop` first. For 0.49.1 this was app requests and their voting service, and the pages we rewrote.
- The import does not bring `CONTRIBUTING.md`, `docs/*.md`, `packaging/README.md`, `worker/README.md`, `crates/xtask/src/e2e.rs`, `.github/workflows/`, `.github/ISSUE_TEMPLATE/`, `.github/pull_request_template.md` or `.github/SECURITY.md`. Read what upstream changed in them and carry over by hand what matters, security fixes first. The scripts in `.github/app-check/` still come from the import.

  ```bash
  git -C ../rustyard diff <old> <new> -- docs CONTRIBUTING.md .github packaging/README.md worker/README.md crates/xtask/src/e2e.rs
  ```

- Look for rules upstream removed that we want to keep. 0.49 stopped scanning later releases on VirusTotal ([decision 0008](../decisions/0008-scan-every-new-release.md)).

## Import and merge

From `develop`, with Rustyard cloned at the new tag in `../rustyard`. `upstream` is written in a folder of its own, so nothing in this one is touched before the merge:

```bash
python3 tools/upstream/rebrand.py ../rustyard /tmp/renamed
git worktree add ../rattleyard-upstream upstream && cd ../rattleyard-upstream
git rm -rq . && git checkout HEAD -- LICENSE README.md && cp -r /tmp/renamed/. . && git add -A
git commit -m "Rustyard <tag> (<commit>), renamed by tools/upstream/rebrand.py"
cd - && git worktree remove ../rattleyard-upstream && git merge upstream
python3 tools/upstream/rebrand.py --check . && cargo fmt --all --check && cargo test --workspace --all-features
```

When the script stops, upstream changed something one of its tables names: update the table on `develop` first, then start over. When `--check` finds an old name, add a rule instead of editing the file.

## What to expect

The next merge will have about 16 "modify/delete" conflicts once, for the workflows, issue forms and other files the script has started to leave out since the last one. Keep ours.

For v0.52.3, expect two things. Upstream moved `.github/app-check/*.sh` into Rust (`crates/app-check/src/{sandbox,download,kept_reviews}.rs`), so our `review.yml` has to follow. It also removed comments all over, so there will be more conflicts than last time.

The merge of v0.49.1:

| Conflict | Files | What to do |
|---|---|---|
| Both sides changed the same lines | `crates/app-check/src/main.rs`, `rattleyard-registry.rs`, `rattleyard-registry/audit.rs`, `rattleyard-registry/new_projects.rs`, `gui/alternatives.rs` | Resolve by hand |
| "modify/delete": deleted on `upstream`, changed by us | Twelve files (eleven pages and `e2e.rs`) that the script had just started to leave out | Keep ours: `git add <path>`. This happens once, when a path is first left out |

Preparing the script took a few minutes. From the import to the merge commit took about 4½ minutes. Five files conflicted on changed lines, in nine places. The twelve "modify/delete" conflicts were a one-time cost. Two tests needed small repairs afterwards.

Check two things by hand after a merge:

- New upstream tests in `crates/rattleyard/tests/unreadable_cli.rs` use Cargo. Convert them to Homebrew.
- The renaming can also change enum names that end up in saved files, such as `InstalledBy`. A `PATCHES` entry keeps the saved name.
