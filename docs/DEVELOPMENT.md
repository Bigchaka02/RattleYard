# Development

Details for working on RattleYard's code. Start with [CONTRIBUTING.md](../CONTRIBUTING.md#work-on-rattleyard) for the build commands and rules.

## Repository layout

| Path | What it is |
| --- | --- |
| `crates/core` | Registry, search, file matching and the install engine, plus `rattleyard-registry`, the tool that builds the index, `rattleyard-site`, which builds the website, and `rattleyard-compat`, the install tests. Shared by most of what is below ([architecture](architecture/README.md)). |
| `crates/rattleyard` | The CLI, the desktop app (iced) and the local MCP server |
| `crates/api` | Everything the API answers: REST endpoints and the remote MCP server |
| `crates/site-web` | What the website runs in the browser (search, filters, theme, downloads), compiled to WebAssembly |
| `crates/app-check` | The New app check: rules over a submitted app's source, and Claude reading it |
| `crates/xtask` | Project tasks, below |
| `worker` | The Cloudflare Worker around `crates/api` ([worker/README.md](../worker/README.md)) |
| `registry` | App manifests, the programs they replace, and pulled releases |
| `site` | The website's stylesheet, pictures, fonts, the OpenAPI file and `theme.js`, which sets a picked theme before the page is drawn |
| `packaging` | The `.deb` and `.rpm` builds. [packaging/README.md](../packaging/README.md) is carried over and describes channels RattleYard does not have |
| `tools` | `upstream/rebrand.py`, the [import from Rustyard](guides/upstream-sync.md), and `brand`, which draws the artwork |

`cargo xtask` tasks:

- `set-version <version>`: writes a new version number.
- `packages`: builds the `.deb` and `.rpm` ([packaging/README.md](../packaging/README.md#linux-packages)).
- `e2e <path-to-rattleyard>`: searches, installs, updates and removes `rjq`, `gz` and `mojian` with a built RattleYard, and runs `molt`. It downloads from GitHub and never starts an installed program. `replace` and `restore` are tried only when `CI` is set, because they edit your shell profile. Set `RATTLEYARD_HOME` to keep it away from your own installs.
- `macos-app`: builds the macOS app bundle, below.
- `site-web`: builds the website's browser code as WebAssembly: `site` for every page, and `home`, with the search, for the front page.

## The API and WebAssembly

`crates/core/src/api.rs` defines the JSON that `--json`, `rattleyard mcp`, the website's data files and the Worker return. Other people's programs read it, so within `api::SCHEMA` fields are only added, never renamed or removed. Update `site/openapi.json` in the same change.

The Worker compiles `crates/core` to WebAssembly, so core must keep building with no network client and no processes:

```
cargo check -p rattleyard-core --lib --no-default-features --target wasm32-unknown-unknown
```

The Worker workflow is there to check it.

## Dependencies

| Crate | Why |
| --- | --- |
| `iced` | The native UI. It draws with the GPU (wgpu) and falls back to software rendering (tiny-skia) ([PERFORMANCE.md](PERFORMANCE.md)). |
| `reqwest` with rustls | HTTPS |
| `serde`, `serde_json`, `toml` | Index, manifests, receipts |
| `clap` | The CLI |
| `sha2` | Checksums |
| `zip`, `tar`, `flate2`, `lzma-rust2` | Archives, in pure Rust |
| `dirs` | Platform folders |
| `image` | Logos, PNG and JPEG only |
| `frizbee` | Search that forgives typos |
| `libc` | A terminal for package managers to draw their progress on, and file permission checks, macOS and Linux only |
| `windows` | Start menu shortcuts, the user PATH and the entry in Installed apps, Windows only |

Tokio is not a direct dependency: background work in the app runs on short-lived threads.

## macOS app bundle

macOS does not ship. The task is kept for upstream merges: `cargo xtask macos-app` builds a universal bundle, ad-hoc signed unless `MACOS_SIGN_IDENTITY` is set.

## Releases

Nothing has been released. The first release will be Linux x86-64.

`.github/workflows/release.yml` is carried over from Rustyard and builds for more systems than will ship. It is to be replaced by a short Linux x86-64 one. Rustyard's automatic versioning (semantic-release) is not here.

### The embedded index

Every binary contains a registry index, so that a first start without a network shows the catalogue. `crates/core/build.rs` embeds the committed `registry/index.json`, which tests, development builds and builds from source use. To embed another one, set `RATTLEYARD_INDEX` to its absolute path when building.

The committed index holds the first 15 apps. It was first made by hand, without GitHub's API, so it has no stars, GitHub ids, icons, donation links or build provenance. The first Registry run replaces it ([what to remove then](plan/README.md#remove-after-the-first-registry-run)).

## Pages we own

`CONTRIBUTING.md` and `docs/*.md` are ours alone. The import from Rustyard no longer brings upstream's versions, so a change there that matters to us is carried over by hand.

## Detection tests

`crates/core/src/rattle.rs` is tested against the first 480 bytes of real programs in `crates/core/tests/data/elf` (names starting `rust-` are programs Rattle did not compile) and a synthetic mixed program. To check a whole file by hand, use `rattleyard-registry inspect <file>`.
