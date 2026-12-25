# Performance

RattleYard should feel instantaneous and cost nothing while idle. Correctness and security come first: no target justifies skipping verification.

RattleYard's own performance has not been measured. The targets and design choices below come from Rustyard. Rustyard 0.48.1's measurements are not repeated here, because they were taken on Rustyard with its catalogue of Rust apps.

## Targets

| Metric | Target | How it is measured |
|---|---|---|
| Release binary size | < 30 MiB | CI `Benchmark` step fails above the budget (Linux, built without link-time optimization) |
| CLI cold start (`rattleyard search grep`) | < 150 ms | CI `Benchmark` step fails above the target: mean of 20 runs |
| GUI first frame | < 500 ms | Manual: time from launch to window content |
| GUI scrolling | Smooth at the display's refresh rate | Manual: scroll the full Discover list |
| GUI idle memory | < 80 MiB with the software renderer; GPU renderer reported, not budgeted | Manual: `ps` after start, Discover page |
| Idle CPU | ~0% | No timers or polling; iced redraws only on input or completed work |
| Network on start | 1 conditional request | `If-None-Match` on the registry index; a 304 when unchanged |
| Search | < 5 ms over the full registry | In-memory scan of every entry |

## Why these choices

- **GPU rendering (wgpu) with a software fallback (tiny-skia).** Drawing on the CPU is light but scrolls badly on high-DPI screens. The price of the GPU is driver memory and a larger binary. Machines without a usable GPU fall back to tiny-skia, and `ICED_BACKEND=tiny-skia` forces it.
- **Compact JSON index** downloaded once instead of GitHub API calls per application: one request, works offline, no rate limits.
- **Registry snapshot in the binary**: the first start shows the catalogue without waiting for the network.
- **Logos are shrunk once and cached** as 96 px PNGs, so later starts decode only tiny images and work offline.
- **No database**: a few hundred entries fit in memory; receipts are one small TOML file each.
- **No async runtime of our own**: work runs on short-lived threads that exit when done.
- **Release profile**: `opt-level = "z"`, fat LTO, one codegen unit, `panic = "abort"`, stripped symbols, with `opt-level = 3` for the crates that hash, decompress and decode, and for rattleyard-core, which searches and reads the index. See `Cargo.toml`.
- **The website's WebAssembly has its own profile** (`site` in `Cargo.toml`): the release profile with rattleyard-core back at `"z"`, because every visitor downloads it.
- **One string type for typo search.** frizbee compiles its matcher again for each string type it is called with, so both callers pass `&str`.
- **DX12 on Windows** (not shipped): only that GPU backend is built there, because Vulkan stalled for seconds on window resizing in Rustyard's tests.
