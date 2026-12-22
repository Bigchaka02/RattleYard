# Taking a newer Rustyard

RattleYard is a fork of [Rustyard](https://github.com/rustyardorg/rustyard). The branch `upstream` holds nothing but Rustyard as renamed by [`tools/upstream/rebrand.py`](../../tools/upstream/rebrand.py); nobody edits it by hand. `develop` merges it and carries our own changes, so git brings in only what changed upstream.

From a clean `develop`, with Rustyard cloned at the new tag in `../rustyard`:

```bash
cp tools/upstream/rebrand.py /tmp/ && python3 /tmp/rebrand.py ../rustyard /tmp/renamed
git switch upstream && git rm -rq . && git checkout main -- LICENSE README.md && cp -r /tmp/renamed/. . && git add -A
git commit -m "Rustyard <tag> (<commit>), renamed by tools/upstream/rebrand.py" && git switch develop && git merge upstream
python3 tools/upstream/rebrand.py --check . && cargo fmt --all --check && cargo test --workspace
```

When the script stops, upstream changed something one of its tables names: update the table on `develop` first, then start over. When `--check` finds an old name, add a rule instead of editing the file.
