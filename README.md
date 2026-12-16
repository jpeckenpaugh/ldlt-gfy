# `gfy`

[![crates.io](https://img.shields.io/crates/v/gfy.svg)](https://crates.io/crates/gfy)

Deterministic Rust & WebAssembly knowledge-graph engine and zero-CDN browser explorer — a clean-room Rust port and architectural inversion of [`Graphify-Labs/graphify`](https://github.com/Graphify-Labs/graphify). Published on crates.io as [`gfy`](https://crates.io/crates/gfy), [`gfy-core`](https://crates.io/crates/gfy-core), and [`gfy-parse`](https://crates.io/crates/gfy-parse).

**Live web demo:** https://gfy.lodolite.net/

## Overview

`gfy` extracts symbols, imports, calls, and cross-file references from source repositories, resolves them into a compact integer-indexed graph arena, partitions subsystems via deterministic seeded modularity clustering, and exports both zero-copy binary snapshots (`graph.bin`) and Python-oracle-compatible `graph.json` + `GRAPH_REPORT.md`. It can also resolve a GitHub branch, tag, release, or commit, build or fetch cached snapshots of that point in time, fetch and verify attested release graphs, traverse and merge multi-repository networks order-invariantly, and serve an embedded browser explorer locally.

### Workspace Architecture

| Crate / Dir | crates.io | Description |
| --- | --- | --- |
| `crates/gfy-core` | [`gfy-core`](https://crates.io/crates/gfy-core) | `#![no_std]` + `alloc` core engine with **zero external dependencies** (arena, IR, cross-file resolution, deterministic Louvain/Leiden clustering, god-node/bridge analysis, query/path/explain, order-invariant multi-repo merge, binary & JSON codec, `HostAbi`). |
| `crates/gfy-parse` | [`gfy-parse`](https://crates.io/crates/gfy-parse) | `tree-sitter` C grammar bindings and table-driven AST extractors across 40+ languages. |
| `crates/gfy` | [`gfy`](https://crates.io/crates/gfy) | Native CLI host (`std`) with parallel file extraction (`std::thread::scope`), incremental hash caching, GitHub snapshot builds and release-graph fetch/verify/traverse, deterministic multi-repo merge, embedded web demo, `GRAPH_REPORT.md` generation, and oracle verification. |
| `crates/gfy-wasm` | Not published yet | `wasm32-unknown-unknown` guest binary and interactive software/canvas renderer. |
| `web/` | — | Static development copy of the zero-CDN explorer (`index.html`, `hypervisor.js`, `worker.js`, `ingest.js`, `snapshots/manifest.json`, and the bundled snapshot collection including `ldlt-network.bin` and individual `ldlt-*.bin` graphs). The `gfy` crate embeds its viewer assets from `crates/gfy/web/`. |

## Installation

Install the CLI from crates.io:

```bash
cargo install gfy
```

Or build the release binary from this checkout:

```bash
cargo build --release -p gfy
# binary: target/release/gfy
```

The examples below assume `gfy` is on your `PATH`; from a checkout, prefix commands with `cargo run --release -p gfy --` instead.

### Docker

```bash
docker build -t gfy .
docker run --rm -p 8080:8080 gfy          # serves the embedded web demo on port 8080
docker run --rm -v "$PWD:/work" gfy build . --out graphify-out
```

### Configuration

Defaults live in [`config/default.toml`](config/default.toml) and are loaded from `./config/default.toml` (or the path in `$GFY_CONFIG`); CLI flags override file values.

| Setting | Default | Used by |
| --- | --- | --- |
| `build.out_dir` | `graphify-out` | `build`, `update`, `fetch-github`, `traverse` |
| `github.cache_dir` | `.graphify-github-cache` | `build-github` (and source-build fallbacks in `fetch-github`, `verify`, `traverse`) |
| `github.api_url` | `https://api.github.com` | `build-github`, `github-refs`, `fetch-github`, `verify`, `traverse` |
| `github.max_download_mb` | `512` | `build-github`, `fetch-github`, `traverse` |
| `demo.host` | `127.0.0.1` | `demo` |
| `demo.port` | `0` (ephemeral) | `demo` |
| `demo.open_browser` | `true` | `demo` |

### Build a knowledge graph

Walks a repository, extracts files in parallel, resolves symbols, clusters communities, and writes `graph.bin`, `graph.json`, `manifest.json`, `extractions-cache.json`, and `GRAPH_REPORT.md`:

```bash
gfy build <repo_dir> --out graphify-out
```

### Incremental update

Reuses unchanged files from `manifest.json` + `extractions-cache.json` and only re-parses modified or newly added files:

```bash
gfy update <repo_dir> --out graphify-out
```

### Merge Multiple Repositories

Combine per-repository graph snapshots into one network graph. Node keys are namespaced as `<repo>::<original key>`, edges and metadata are preserved, and inputs are sorted by repository name before insertion so the output is byte-for-byte identical regardless of input order:

```bash
gfy merge ldlt-core=out/ldlt-core/graph.bin \
          ldlt-gpu=out/ldlt-gpu/graph.bin \
          --out ldlt-network-out
```

Writes `graph.bin`, `graph.json`, and `GRAPH_REPORT.md` to the output directory, with fresh deterministic clustering over the merged graph.

### Query, Path, Explain, and Export

```bash
# Token-budgeted neighborhood search around a symbol or term
gfy query graphify-out/graph.bin extract --depth 2 --budget 2000

# Weighted shortest path with edge provenance between two nodes
gfy path graphify-out/graph.bin <src_node> <dst_node>

# Inspect a node's neighborhood, community, and architectural role
gfy explain graphify-out/graph.bin <node>

# Export a binary snapshot back to oracle-compatible graph.json
gfy export graphify-out/graph.bin out.json
```

### Build from GitHub

Resolve a repository + branch/tag/release/commit to an immutable commit SHA, download and extract that snapshot, and build a graph cached under `owner/repo/<sha>` (default cache: `.graphify-github-cache/`):

```bash
# List selectable branches, tags, releases, and commits
gfy github-refs rust-lang/rust --kind all --limit 20

# Branch, tag, release (or "latest"), or commit
gfy build-github rust-lang/rust --branch stable --out graphify-out
gfy build-github rust-lang/rust --release latest --out graphify-out
gfy build-github rust-lang/rust --commit <sha> --out graphify-out

# Generic ref / positional form
gfy build-github octocat/Hello-World master
```

Supports `owner/repo` or full GitHub URLs. Private repos and higher API limits use `--token` or `GITHUB_TOKEN`/`GH_TOKEN`. Each build writes `metadata.json` alongside the graph outputs with the repository, ref, kind, and commit SHA.

### Fetch, Verify, and Traverse Attested Release Graphs

For repositories that publish attested graph assets via the reusable graph-index workflow (see below):

```bash
# Download graph.bin (or graph.bin.gz, transparently decompressed) from the latest
# release or a specific tag, verifying SHA256SUMS when present
gfy fetch-github ldlt-org/ldlt-gfy --release latest --out out/gfy
gfy fetch-github ldlt-org/ldlt-gfy --release v0.2.0 --out out/gfy

# If the release has no graph assets, rebuild from source with build-github instead of failing
gfy fetch-github ldlt-org/ldlt-gfy --fallback --out out/gfy

# Rebuild a repository at an exact commit and verify byte-for-byte equality
# with a pulled/released graph.bin (reports SHA-256 and first differing byte on mismatch)
gfy verify ldlt-org/ldlt-gfy --commit <40-hex-sha> --graph out/gfy/graph.bin

# Discover same-owner repos matching Cargo.toml dependencies up to a depth
# (falling back to all owner repos if none match), fetch their release graphs
# (falling back to source builds), and merge them order-invariantly
gfy traverse ldlt-org/ldlt-gfy --depth 1 --out ldlt-network-out
```

`fetch-github` accepts `--token` and `--max-download-mb`. `verify` requires a full 40-character commit SHA. `traverse` defaults to `--depth 1` and writes merged `graph.bin`, `graph.json`, and `GRAPH_REPORT.md`.

### Deterministic Release Index Pipeline

This repository ships the CI building blocks for attested, deterministic graph indexes:

- `Dockerfile.index` builds a minimal static `musl` `gfy-index` image (`FROM scratch`) for reproducible offline builds (`--network none` against `/work`).
- `.github/workflows/release-index.yml` builds and attests `ghcr.io/<owner>/gfy-index` with build provenance on release, and self-indexes this repository using the pinned image digest.
- `.github/workflows/graph-index.yml` is a reusable `workflow_call` workflow that checks out a ref, builds `graph.bin`/`graph.json` in the pinned container, validates the binary header and JSON, creates deterministic gzip archives (`graph.bin.gz`, `graph.json.gz`) plus `SHA256SUMS`, attests provenance, and uploads workflow artifacts and release assets. `gfy fetch-github` consumes those release assets.

### Run the Embedded Web Demo

The `gfy` binary embeds the zero-CDN browser explorer (HTML, JS, and `graphify_wasm.wasm`) and serves it from `127.0.0.1`:

```bash
# Serve the explorer on an ephemeral port and open it in the browser
gfy demo

# Serve a specific graph snapshot and pick a fixed port
gfy demo --graph graphify-out/graph.bin --port 8080

# Do not launch a browser automatically
gfy demo --graph graphify-out/graph.bin --no-open
```

If `--graph` is omitted, the explorer starts empty and you can load a local `.bin`/`.bin.gz` file, load a graph URL, or open a repo folder from the browser UI. No sample graph snapshot is embedded in the published crate to keep downloads small.

### Verify Oracle Parity

Compare `gfy-core` resolution and analysis against frozen Python oracle fixtures:

```bash
gfy verify-oracle \
  tests/oracle/fixtures/graphify/extractions.json \
  tests/oracle/fixtures/graphify/graph.json
```

## Browser Explorer (`web/`)

The browser explorer runs `gfy-wasm` directly in a Web Worker with zero external CDN dependencies. It is deployed to **https://gfy.lodolite.net/** from `web/` via GitHub Pages (`.github/workflows/pages.yml`). For local use, `gfy demo` serves the embedded copy. The repository `web/` directory is the static development copy and includes `snapshots/manifest.json` plus the bundled snapshot collection: the Python oracle reference, `ldlt-network.bin` (v0.2.0 network graph combining all 13 `ldlt-*` crates), and each individual `ldlt-*.bin` repository snapshot.

Explorer features:

- **Snapshot picker** populated from `snapshots/manifest.json` (includes `ldlt-network.bin` and the 13 individual `ldlt-*` snapshots).
- **File and URL loading** for `.bin` and `.bin.gz`: load a local snapshot, load any URL from the input (or `?graph=<url>` query parameter), and transparently gunzip via gzip magic/extension using the browser's `DecompressionStream`.
- **Repository filter** in the sidebar for merged graphs whose keys use the `<repo>::<key>` namespace (e.g. `ldlt-network.bin`) to isolate a single repository view.
- **Interactive exploration**: communities, god nodes, search neighborhoods, shortest paths, hover contextual labels, and automatic OPFS caching.

1. Serve the `web/` directory over HTTP (required for WebAssembly and Web Workers):

   ```bash
   python3 -m http.server -d web 8080
   ```

2. Open `http://localhost:8080` in a modern browser (Chromium-based browsers support local directory picking via the File System Access API).
3. Load a bundled snapshot, a local `graph.bin`/`graph.bin.gz`, a URL, or pick a repository directory to inspect communities, god nodes, search neighborhoods, and shortest paths interactively, with automatic OPFS caching.

When changing browser assets, keep the viewer assets in `web/` and `crates/gfy/web/` in sync (the latter is embedded in the published CLI). Snapshot binaries live in `web/snapshots/` for GitHub Pages; the published crate does not embed them.

## Verification & Testing

```bash
make check          # cargo check --workspace
make test           # cargo test --workspace
make verify-oracle  # Python oracle parity check
make bench          # Python vs Rust cold-build speed benchmark
```

GitHub Actions runs `make check`, `make test`, and `make verify-oracle` on every push to `main` and pull request (`.github/workflows/ci.yml`). Releases build the attested `gfy-index` image and self-index this repository via `.github/workflows/release-index.yml` and `.github/workflows/graph-index.yml`.

## License & Attribution

Licensed under the **Apache License, Version 2.0**. See [`NOTICE`](NOTICE) for clean-room attribution to Safi Shamsi and the Graphify contributors.
