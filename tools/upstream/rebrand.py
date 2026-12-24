#!/usr/bin/env python3
"""Turns a Rustyard checkout into a RattleYard tree.

    rebrand.py <rustyard checkout> <empty output dir>   write the renamed tree
    rebrand.py --check <tree>                           fail if the old name survives

Same input, same output. Everything that decides what happens is in the tables
below; the code under them only applies them, in this order: leave out, move,
patch, reword, swap test data, recolour, format. A patch that no longer matches
stops the script, so a change upstream is noticed instead of skipped.

Needs Python 3.9+, git and rustfmt, nothing else.
See docs/guides/upstream-sync.md.
"""

import json
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

# ---------------------------------------------------------------- the tables

# Not needed here, or not ours to use. `*` stands for anything but `/`; a
# trailing `/` for everything below. RattleYard's own versions of some of
# these are added by hand on `develop`.
LEAVE_OUT = [
    "README.md", "LICENSE", "AGENTS.md", ".claude/", ".releaserc.json",
    "link-worker/", "nix/", "flake.*", "server.json", "packaging/aur/",
    "docs/plans/", "docs/assets/", "docs/readme/button-*",
    "registry/apps/", "registry/claims/", "registry/security.toml",
    ".github/dependabot.yml", ".github/DISCUSSION_TEMPLATE/",
    # Rustyard's and Rust's brand images.
    "crates/rustyard/assets/logo-*", "crates/rustyard/assets/rust-logo.*",
    "crates/rustyard/assets/rustyard.ico", "crates/rustyard/assets/art/band.svg",
    "site/favicon.ico", "site/apple-touch-icon.png", "site/badge.svg",
    "site/art/band.svg", "site/art/footer.svg", "site/art/footer-night.svg",
    "site/art/wordmark.svg", "site/art/rust-r.svg", "site/art/discord-*.svg",
    # It names the people who make Rustyard.
    "crates/core/src/credits.rs",
    # Cargo, crates.io and RustSec: Rattle has none of them.
    "crates/core/src/bin/rustyard-registry/advisories.rs",
    "crates/app-check/src/build.rs", "crates/app-check/src/deny.rs", "crates/app-check/src/patches.rs",
    ".github/app-check/crates.sh", ".github/app-check/deny.toml",
    # App requests and votes: a service that Rustyard runs and RattleYard does not.
    "votes-worker/",
    "crates/core/src/failed_search.rs", "crates/core/src/bin/rustyard-site/requests.rs",
    # The chart of a project's stars over time.
    "crates/core/src/bin/rustyard-site/star_chart.rs", "crates/xtask/tests/star_history.rs",
    # Written anew for RattleYard and kept up by hand: see the guide on what to read upstream.
    # The scripts that the workflows call, in .github and .github/app-check, still come from there.
    "CONTRIBUTING.md", "docs/*.md", "packaging/README.md", "worker/README.md", "crates/xtask/src/e2e.rs",
    ".github/workflows/", ".github/ISSUE_TEMPLATE/", ".github/pull_request_template.md", ".github/SECURITY.md",
    # Only Rustyard's own pages show these.
    "docs/readme/icon-book.svg", "docs/readme/icon-shield.svg", "docs/readme/icon-truck.svg",
]

# Files the tests need, kept as test data. Checked before LEAVE_OUT.
TEST_DATA = "crates/core/tests/data"
TEST_CLAIMS = [
    "alacritty", "deno", "ferrite", "helix", "lapce", "meilisearch", "nushell", "ripgrep", "typst", "uv", "yazi", "zed",
]
MOVE = {
    "registry/index.json": f"{TEST_DATA}/sample-index.json",
    "registry/apps/czkawka.toml": f"{TEST_DATA}/apps/czkawka.toml",
    **{f"registry/claims/{id}.toml": f"{TEST_DATA}/claims/{id}.toml" for id in TEST_CLAIMS},
}

# The version of our own packages on this branch, so that upstream's releases
# never touch those lines. RattleYard's own version is set on `develop`.
PLACEHOLDER_VERSION = "0.0.0"

# What the sample index and the test manifest lose: package managers RattleYard refuses, and facts
# about crates and GitHub's language count that it does not keep.
SAMPLE_PACKAGES = ["cargo", "cargo-binstall"]
SAMPLE_META = ["rust_percent", "partial_rust", "crate_name", "advisories"]

# Exact changes to one upstream file each: (path, old, new). Each `old` must
# be there. Written in upstream's words; the renaming below comes after.
PATCHES = [
    ("Cargo.toml", 'exclude = ["worker", "link-worker", "votes-worker"]', 'exclude = ["worker"]'),
    # The New app check that a maintainer starts by hand reuses reviews too.
    (".github/app-check/kept-reviews.sh", """artifact with any name. Only runs of review.yml for `pull_request_target`,
# which always run main's workflow, are trusted.
#
# usage: kept-reviews.sh <pull request number> <out-dir>
""", """artifact with any name. Only runs of review.yml that used main's workflow
# are trusted: all for `pull_request_target`, and those by hand on main.
#
# usage: kept-reviews.sh <pull request number | by-hand> <out-dir>
"""),
    (".github/app-check/kept-reviews.sh", r"""jq -r '"\(.event) \(.path)"') || continue
  [ "$origin" = "pull_request_target .github/workflows/review.yml" ] || continue
""", r"""jq -r '"\(.event) \(.path | split("@")[0]) \(.head_branch)"') || continue
  case "$origin" in
    "pull_request_target .github/workflows/review.yml "* | "workflow_dispatch .github/workflows/review.yml main") ;;
    *) continue ;;
  esac
"""),
    # The page of the App requests. WORDS takes it out of the calls.
    ("crates/core/src/lib.rs", "pub mod failed_search;\n", ""),
    ("crates/core/src/bin/rustyard-site.rs", '#[path = "rustyard-site/requests.rs"]\nmod requests;\n', ""),
    ("crates/core/src/bin/rustyard-site/generate.rs", "        (requests::PATH.into(), requests_page(index, requests)),\n", ""),
    ("crates/core/src/bin/rustyard-site/generate.rs", "test_support::{page_at, requests}", "test_support::page_at"),
    ("crates/core/src/bin/rustyard-site/test_support.rs", '''/// A request of each kind, on the bundled index: open, being built and ready.
pub(super) fn requests() -> Requests {
    let request = |id, name: &str, votes, building| Request {
        id,
        name: name.into(),
        votes,
        building,
    };
    Requests(Some(vec![
        request(1, "Blender", 14, false),
        request(2, "Audacity", 9, true),
        request(3, "Notion", 2, false),
        request(4, "vscode", 5, false),
    ]))
}

''', ""),
    ("site/style.css", '''/* App requests: the letter, the name with its status, and the votes */
.requests { list-style: none; margin: 0; padding: 0; border-top: 1px solid var(--hair); }
.requests li { display: flex; align-items: center; gap: 14px; padding: 14px 6px; border-bottom: 1px solid var(--hair); }
.requests .name { flex: 1; min-width: 0; overflow-wrap: anywhere; }
.requests strong { font-size: 18px; }
.requests .votes { color: var(--body); white-space: nowrap; font-variant-numeric: tabular-nums; }

''', ""),
    # The name a receipt keeps, which would become "rattle-yard".
    ("crates/core/src/receipts.rs", "pub enum InstalledBy {\n    Rustyard,", 'pub enum InstalledBy {\n    #[serde(rename = "rustyard")]\n    Rustyard,'),
    # "rust" stays a filler word in searches, and "rattle" becomes one.
    ("crates/core/src/search.rs", "FILLER: [&str; 30]", "FILLER: [&str; 31]"),
    ("crates/core/src/search.rs", '    "rust",\n', '    "rattle",\n    "rust",\n'),
    ("crates/core/src/bin/rustyard-site/home.rs", '"productivity" | "data" => "rust"', '"productivity" | "data" => "moss"'),
    ("crates/core/src/bin/rustyard-site/cards.rs", 'Relation::Direct, "rust", DIRECT', 'Relation::Direct, "moss", DIRECT'),
    ("crates/core/src/bin/rustyard-site/cards.rs", 'Relation::Partial, "rust", PARTIAL', 'Relation::Partial, "moss", PARTIAL'),
    ("packaging/linux/io.github.rustyardorg.rustyard.desktop", "Keywords=rust;", "Keywords=rattle;"),
    # Test data that is no longer under registry/.
    ("crates/core/src/install/layout_tests.rs", "../../../../registry/apps/czkawka.toml", "../../tests/data/apps/czkawka.toml"),
    ("crates/core/tests/site_programs.rs", 'repo("registry/index.json")', f'repo("{TEST_DATA}/sample-index.json")'),
    ("crates/site-web/src/search.rs", '"../../../registry/claims/zed.toml"', '"../../core/tests/data/claims/zed.toml"'),
    ("crates/site-web/src/search.rs", '"../../../registry/claims/helix.toml"', '"../../core/tests/data/claims/helix.toml"'),
    ("crates/site-web/src/search.rs", '"../../../registry/claims/alacritty.toml"', '"../../core/tests/data/claims/alacritty.toml"'),
    ("crates/core/src/bin/rustyard-site/home.rs", 'registry.join(format!("claims/{}.toml", app.id()))',
     'Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/data/claims/{}.toml", app.id()))'),
    # Its own `sample` would hide `registry::sample`.
    ("crates/core/src/bin/rustyard-registry/build.rs", "fn sample(manifests", "fn pick_sample(manifests"),
    ("crates/core/src/bin/rustyard-registry/build.rs", "sample(&manifests", "pick_sample(&manifests"),
]

# Plain replacements, in this order, in text and in paths.
NAMES = [
    ("io.github.rustyardorg", "io.github.bigchaka02"),
    ("rustyardorg/rustyard", "Bigchaka02/RattleYard"),
    ("rustyardorg", "Bigchaka02"),
    # The repository's name where it is a value of its own.
    ('REPO: &str = "rustyard"', 'REPO: &str = "RattleYard"'),
    ("rustyard.store", "rattleyard.example"),
    # Homebrew wants one capital.
    ("class Rustyard", "class Rattleyard"),
    ("Rustyard", "RattleYard"),
    ("rustyard", "rattleyard"),
    ("RUSTYARD", "RATTLEYARD"),
    # Packages name a maintainer.
    ("Mikkel Skretteberg <mikkel@mskre.no>", "Bigchaka02 <71452132+Bigchaka02@users.noreply.github.com>"),
    # The scan.
    ("Oxidize", "Molt"), ("oxidize", "molt"),
    ("Oxidizing", "Molting"), ("oxidizing", "molting"),
    ("Oxidized", "Molted"), ("oxidized", "molted"),
    # Fields and functions named after the language of the listed software.
    ("rust_percent", "rattle_percent"), ("partial_rust", "partial_rattle"),
    ("partly_rust", "partly_rattle"), ("rust_share", "rattle_share"),
    ("RustShare", "RattleShare"), ("MIN_RUST_PERCENT", "MIN_RATTLE_PERCENT"),
    ("fn rust_must_be", "fn rattle_must_be"), ("share_of_rust", "share_of_rattle"),
    ("partly_in_rust", "partly_in_rattle"),
    ("no-rust-alternative", "no-rattle-alternative"),
]

# Words, as regular expressions, not applied to VERBATIM files.
WORDS = [
    # The App requests that every page of the website is handed (left out above).
    (r"(?m)^ *use crate::requests::.*\n", ""), (r", (requests: )?&[Rr]equests(::\w+)?(\(\))?", ""),
    (r"There['’]s a Rust alternative for that\.", "Software written in Rattle, ready to run."),
    (r"\bInk::Rust\b", "Ink::Moss"), (r"(?m)^    Rust,(?=\n    Char,)", "    Moss,"),
    (r"\bink-rust\b", "ink-moss"),
    (r"\bRust orange\b", "Mojave green"), (r"\bthe Rust gear\b", "the logo"),
    (r"\brust-coloured\b", "green"), (r"\ba rust frame\b", "a dark green frame"),
    (r"\b([Aa])n orange\b", r"\1 green"), (r"\borange\b", "green"),
    (r"\bOrange\b", "Green"), (r"\bORANGE\b", "GREEN"),
    # The software being listed. RUST_STAYS is set aside first.
    (r"\bRust\b", "Rattle"),
]

# Where Rust is the language RattleYard itself is written in, or a name.
RUST_STAYS = [
    r"\bRust 1\.", r"Rust's standard library", r"\b([Pp]lain|pure) Rust\b", r"Rust toolchain", r"Rust target triples",
    r"\bRust compiled to WebAssembly", r"written in Rust and compiled", r"\(Rust, as WebAssembly\)",
    r"where Rust rounds", r"differ between Rust", r"needs Rust code", r"to a Rust project",
    r"Rust Foundation", r"Rust logo", r"Rust Anything",
]

# Only NAMES are applied: data about other people's programs, and their notices.
VERBATIM = ["registry/", "site/programs/", "site/fonts/", "crates/rustyard/assets/fonts/", "Cargo.lock", "worker/Cargo.lock"]
# These read the listed projects' `.rs` files, so "Rust" is right there.
RUST_FILES = ["crates/app-check/"]
# Third-party text and programs, copied byte for byte.
UNTOUCHED = ["*OFL.txt"]

# Upstream's orange becomes Mojave green. Greys stay.
COLOURS = {
    "fd5501": "7ab51d", "fe8a4f": "a5d64c", "ffc2a0": "d6efaa", "ff7f3a": "93c93a", "c23e02": "5a8a12",
    "b5400f": "4f7a10", "87300b": "365507", "d65a1e": "6b9f1a", "6b2a10": "2f4a08", "b83c0a": "4a7309",
    "8f2e07": "365507", "f0814a": "a9d455", "f6a67f": "c4e587", "f5a273": "c4e587", "c2410c": "4f7a10",
    "f2e4d4": "e9efd6", "f8f1e7": "f3f6e9", "2a221c": "23281a", "221d19": "1e2118",
    # Selection, the star chart, the ground under the footer, glyphs on the pixel icons.
    "fdd9c4": "d6efaa", "f05000": "5a8a12", "3b2a22": "2a3120", "7a6a5c": "666d58", "eadccb": "dde3cb",
    "fffaf3": "fcfdf7", "352d32": "30342a", "1d191c": "191b16", "2b1a14": "1e2118", "17120f": "12140d",
    "fff1e0": "f3f6e9",
}

# In test code `registry::bundled()` becomes `registry::sample()`, except in
# these, which test the catalogue we ship.
BUNDLED_STAYS = [
    "bundled_index_is_valid", "load_uses_the_cache_only_when_it_is_valid_and_not_older",
    "another_registry_is_used_though_its_index_is_older_than_the_snapshot",
]
TEST_FILES = r"/tests/|tests?\.rs$|/test_support\.rs$"

# Where the old names may stand after the renaming.
CHECK = r"rustyard|\boxidi[sz]"
CHECK_ALLOWS = [
    "LICENSE", "NOTICE.md", "README.md", "packaging/linux/copyright", "crates/core/src/credits.rs",
    # Written by hand; they say what came from Rustyard.
    "CONTRIBUTING.md", "docs/", "tools/upstream/rebrand.py",
]

# ------------------------------------------------------------ the machinery


def matches(path, patterns):
    for p in patterns:
        rx = re.escape(p).replace(r"\*", "[^/]*")
        if p.startswith("*"):
            rx = ".*" + rx[len("[^/]*"):]
        if re.fullmatch(rx + (".*" if p.endswith("/") else ""), path):
            return True
    return False


def rename(text):
    for old, new in NAMES:
        text = text.replace(old, new)
    return text


def reword(text, rust_stays):
    kept = []

    def keep(m):
        kept.append(m.group())
        return f"\0{len(kept) - 1}\0"

    text = re.sub("|".join(rust_stays), keep, text)
    for old, new in WORDS:
        text = re.sub(old, new, text)
    return re.sub("\0(\\d+)\0", lambda m: kept[int(m.group(1))], text)


def recolour(text):
    def swap(m):
        new = COLOURS.get(m.group(2).lower())
        if new is None:
            return m.group()
        return m.group(1) + (new.upper() if m.group(2).isupper() else new)

    return re.sub(r"(#|0x)([0-9a-fA-F]{6})\b", swap, text)


def use_sample(path, text):
    """Points test code at the sample index instead of the shipped one."""
    start = 0
    if not re.search(TEST_FILES, path):
        inline = re.search(r"#\[cfg\(test\)\]\n(pub\(crate\) )?mod \w+ \{", text)
        if not inline:
            return text
        start = inline.start()
    code, tests = text[:start], text[start:]
    # A test ends at the closing brace on the indentation of its `fn`.
    stays = "|".join(rf"[ ]*fn {name}\(.*?\n    \}}\n" for name in BUNDLED_STAYS)

    def swap(m):
        return m.group() if m.group().lstrip().startswith("fn ") and "\n" in m.group() else m.group().replace("bundled", "sample")

    rx = rf"(?s:{stays})|\bbundled\(\)|\bregistry::bundled\b|\bregistry::\{{[^}}]*\bbundled\b[^}}]*\}}"
    return code + re.sub(rx, swap, tests)


def sort_lock(text):
    """Cargo keeps packages and dependencies in order; renaming moves ours."""
    head, *packages = text.split("[[package]]\n")
    packages = [p.rstrip("\n") for p in packages]
    # Ours are the ones that come from no registry.
    packages = [p if "\nsource = " in p else re.sub(r'(?m)^version = ".*"', f'version = "{PLACEHOLDER_VERSION}"', p, count=1)
                for p in packages]

    def key(package):
        name, version = re.match(r'name = "(.+)"\nversion = "(.+)"', package).groups()
        return name, [int(n) if n.isdigit() else -1 for n in re.split(r"[.+-]", version)]

    def deps(m):
        return m.group(1) + "".join(sorted(m.group(2).splitlines(keepends=True))) + "]"

    packages = [re.sub(r"(dependencies = \[\n)((?: .*\n)*)\]", deps, p) for p in packages]
    # A stable sort by name alone keeps cargo's order of versions.
    packages.sort(key=lambda p: key(p)[0])
    return head + "\n\n".join("[[package]]\n" + p for p in packages) + "\n"


def trim_sample(text):
    index = json.loads(text)
    for app in index["apps"]:
        packages = app["manifest"].get("packages", {})
        for name in SAMPLE_PACKAGES:
            packages.pop(name, None)
        if not packages:
            app["manifest"].pop("packages", None)
        for name in SAMPLE_META:
            app["meta"].pop(name, None)
    return json.dumps(index, separators=(",", ":"), ensure_ascii=False)


def rustfmt(path, text, options):
    done = subprocess.run(["rustfmt", "--edition", "2024", *options], input=text, capture_output=True, text=True)
    if done.returncode:
        sys.exit(f"rustfmt {path}: {done.stderr}")
    return done.stdout


def convert(path, data):
    """The new contents of upstream's `path`."""
    if matches(path, UNTOUCHED) or b"\0" in data:
        return data
    try:
        text = data.decode()
    except UnicodeDecodeError:
        return data
    for file, old, new in PATCHES:
        if file == path:
            if old not in text:
                sys.exit(f"{path}: the patch for {old!r} no longer matches; look at what changed and update PATCHES")
            text = text.replace(old, new)
    if path == "registry/index.json":
        text = trim_sample(text)
    if path.startswith("registry/apps/"):
        text = re.sub(rf'(?m)^({"|".join(SAMPLE_PACKAGES)}) = .*\n', "", text)
    if path == "Cargo.toml":
        text = re.sub(r'(?m)^(\[workspace\.package\]\nversion = )".*"', rf'\1"{PLACEHOLDER_VERSION}"', text)
    if path.endswith(".rs"):
        text = use_sample(path, text)
    if not matches(path, VERBATIM):
        stays = RUST_STAYS + ([r"\bRust\b"] if matches(path, RUST_FILES) else [])
        text = recolour(reword(text, stays))
    text = rename(text)
    if path.endswith("Cargo.lock"):
        text = sort_lock(text)
    return text.encode()


def new_path(path):
    return rename(path).replace("orange", "green")


def build(source, out):
    if out.exists() and any(out.iterdir()):
        sys.exit(f"{out} is not empty")
    listed = subprocess.run(["git", "-C", source, "ls-files", "-z"], check=True, capture_output=True).stdout
    paths = [p for p in listed.decode().split("\0") if p]
    for wanted in [*MOVE, *(file for file, _, _ in PATCHES)]:
        if wanted not in paths:
            sys.exit(f"{wanted} is gone from Rustyard; update the tables")
    files = {}
    for path in paths:
        if path not in MOVE and matches(path, LEAVE_OUT):
            continue
        files[MOVE.get(path) or new_path(path)] = path

    options = []
    if (source / ".rustfmt.toml").exists():
        settings = re.findall(r"(?m)^(\w+) = (.+)$", (source / ".rustfmt.toml").read_text())
        options = ["--config", ",".join(f"{k}={v}" for k, v in settings)]

    def write(item):
        new, path = item
        data = convert(path, (source / path).read_bytes())
        if new.endswith(".rs"):
            data = rustfmt(path, data.decode(), options).encode()
        target = out / new
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
        target.chmod(0o755 if (source / path).stat().st_mode & 0o100 else 0o644)

    with ThreadPoolExecutor() as pool:
        list(pool.map(write, sorted(files.items())))
    print(f"{len(files)} files written, {len(paths) - len(files)} left out")


def check(tree):
    listed = subprocess.run(["git", "-C", tree, "ls-files", "-co", "--exclude-standard", "-z"], capture_output=True)
    if listed.returncode == 0:
        paths = [p for p in listed.stdout.decode().split("\0") if p and (tree / p).is_file()]
    else:
        paths = [str(p.relative_to(tree)) for p in tree.rglob("*") if p.is_file()]
    found = []
    for path in sorted(paths):
        if matches(path, CHECK_ALLOWS):
            continue
        if re.search(CHECK, path, re.I):
            found.append(f"{path}: the file's name")
        text = (tree / path).read_bytes().decode("utf-8", "ignore")
        for n, line in enumerate(text.splitlines(), 1):
            if m := re.search(CHECK, line, re.I):
                found.append(f"{path}:{n}: {line[max(0, m.start() - 40):m.end() + 40].strip()}")
    if found:
        sys.exit("\n".join(found) + f"\n{len(found)} places still have an old name")
    print(f"{len(paths)} files checked: no old name left")


def main():
    args = sys.argv[1:]
    if len(args) == 2 and args[0] == "--check":
        check(Path(args[1]))
    elif len(args) == 2:
        build(Path(args[0]).resolve(), Path(args[1]).resolve())
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
