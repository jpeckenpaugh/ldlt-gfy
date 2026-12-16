# `graphify-rs`

Deterministic Rust & WebAssembly knowledge-graph engine and zero-CDN browser explorer — a clean-room Rust port and architectural inversion of [`Graphify-Labs/graphify`](https://github.com/Graphify-Labs/graphify).

## Overview

`graphify-rs` extracts symbols, imports, calls, and cross-file references from source repositories, resolves them into a compact integer-indexed graph arena, partitions subsystems via deterministic seeded modularity clustering, and exports both zero-copy binary snapshots (`graph.bin`) and Python-oracle-compatible `graph.json` + `GRAPH_REPORT.md`.

### Workspace Architecture

| Crate / Dir | Description |
| --- | --- |
| `crates/gfy-core` | `#![no_std]` + `alloc` core engine with **zero external dependencies** (arena, IR, cross-file resolution, deterministic Louvain/Leiden clustering, god-node/bridge analysis, query/path/explain, binary & JSON codec, `HostAbi`). |
| `crates/gfy-parse` | `tree-sitter` C grammar bindings and table-driven AST extractors across 40+ languages. |
| `crates/gfy` | Native CLI host (`std`) with parallel file extraction (`std::thread::scope`), incremental hash caching, `GRAPH_REPORT.md` generation, and oracle verification. |
| `crates/gfy-wasm` | `wasm32-unknown-unknown` guest binary and interactive software/canvas renderer. |
| `web/` | Zero-CDN single-origin SPA (`index.html`, `hypervisor.js`, `worker.js`) with File System Access API ingestion and OPFS snapshot caching. |

## CLI Quickstart

Build the release binary:

```bash
cargo build --release -p gfy
```

### Build a knowledge graph

Walks a repository, extracts files in parallel, resolves symbols, clusters communities, and writes `graph.bin`, `graph.json`, `manifest.json`, `extractions-cache.json`, and `GRAPH_REPORT.md`:

```bash
cargo run --release -p gfy -- build <repo_dir> --out graphify-out
```

### Incremental update

Reuses unchanged files from `manifest.json` + `extractions-cache.json` and only re-parses modified or newly added files:

```bash
cargo run --release -p gfy -- update <repo_dir> --out graphify-out
```

### Query, Path, Explain, and Export

```bash
# Token-budgeted neighborhood search around a symbol or term
cargo run --release -p gfy -- query graphify-out/graph.bin extract --depth 2 --budget 2000

# Weighted shortest path with edge provenance between two nodes
cargo run --release -p gfy -- path graphify-out/graph.bin <src_node> <dst_node>

# Inspect a node's neighborhood, community, and architectural role
cargo run --release -p gfy -- explain graphify-out/graph.bin <node>

# Export a binary snapshot back to oracle-compatible graph.json
cargo run --release -p gfy -- export graphify-out/graph.bin out.json
```

### Build from GitHub

Resolve a repository + branch/tag/release/commit to an immutable commit SHA, download and extract that snapshot, and build a graph cached under `owner/repo/<sha>` (default cache: `.graphify-github-cache/`):

```bash
# List selectable branches, tags, releases, and commits
cargo run --release -p gfy -- github-refs rust-lang/rust --kind all --limit 20

# Branch, tag, release (or "latest"), or commit
cargo run --release -p gfy -- build-github rust-lang/rust --branch stable --out graphify-out
cargo run --release -p gfy -- build-github rust-lang/rust --release latest --out graphify-out
cargo run --release -p gfy -- build-github rust-lang/rust --commit <sha> --out graphify-out

# Generic ref / positional form
cargo run --release -p gfy -- build-github octocat/Hello-World master
```

Supports `owner/repo` or full GitHub URLs. Private repos and higher API limits use `--token` or `GITHUB_TOKEN`/`GH_TOKEN`. Each build writes `metadata.json` alongside the graph outputs with the repository, ref, kind, and commit SHA.

### Run the Embedded Web Demo

The `gfy` binary embeds the zero-CDN browser explorer and serves it from `127.0.0.1`:

```bash
# Serve the explorer on an ephemeral port and open it in the browser
cargo run --release -p gfy -- demo

# Serve a specific graph snapshot and pick a fixed port
cargo run --release -p gfy -- demo --graph graphify-out/graph.bin --port 8080

# Do not launch a browser automatically
cargo run --release -p gfy -- demo --graph graphify-out/graph.bin --no-open
```

If `--graph` is omitted, the explorer starts empty and you can load a local `.bin` file or open a repo folder from the browser UI.

### Verify Oracle Parity

Compare `gfy-core` resolution and analysis against frozen Python oracle fixtures:

```bash
cargo run --release -p gfy -- verify-oracle \
  tests/oracle/fixtures/graphify/extractions.json \
  tests/oracle/fixtures/graphify/graph.json
```

## Browser Explorer (`web/`)

The browser explorer runs `gfy-wasm` directly in a Web Worker with zero external CDN dependencies.

1. Serve the `web/` directory over HTTP (required for WebAssembly and Web Workers):

   ```bash
   python3 -m http.server -d web 8080
   ```

2. Open `http://localhost:8080` in a modern browser (Chromium-based browsers support local directory picking via the File System Access API).
3. Load a local `graph.bin` snapshot or pick a repository directory to inspect communities, god nodes, search neighborhoods, and shortest paths interactively, with automatic OPFS caching.

## Verification & Testing

```bash
cargo check --workspace
cargo test --workspace
```

## License & Attribution

Licensed under the **Apache License, Version 2.0**. See [`NOTICE`](NOTICE) for clean-room attribution to Safi Shamsi and the Graphify contributors.
