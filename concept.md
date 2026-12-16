# `graphify-rs` (now `gfy`): Deterministic Rust & WebAssembly Knowledge-Graph Appliance

> **Implementation status:** This document is the original architectural specification. The project is now published as `gfy` (`gfy-core`, `gfy-parse`, and `gfy` on crates.io). The native CLI implements `build`, `update`, `query`, `path`, `explain`, `export`, `verify-oracle`, `build-github`, `github-refs`, and `demo` (embedded localhost web explorer). Several Phase 2 ideas below remain future goals rather than current behavior: `gfy-wasm` uses pure-Rust structural ingestion rather than compiling the C `tree-sitter` grammars to WebAssembly, OPFS stores `graph.bin` directly (no SQLite-WASM tables), and GitHub snapshot fetching uses `curl`/`tar` (native host) rather than in-browser archive fetching. See `README.md` for current usage.

## 1. Vision & Architectural Thesis

`graphify-rs` is a clean-room Rust port and architectural inversion of [`Graphify-Labs/graphify`](https://github.com/Graphify-Labs/graphify) (Apache-2.0).

In the upstream Python implementation, the user runs a local Python CLI (`tree-sitter`, `networkx`, `leidenalg`) that batch-processes a repository into `graph.json` and emits a static, CDN-dependent `graph.html` snapshot for read-only viewing. **The browser is reduced to a passive display terminal.**

`graphify-rs` inverts that topology:
* **Core Engine as a `#![no_std]` State Machine:** All graph construction, cross-file symbol resolution, community detection, pathfinding, and query traversal live inside a dependency-free `#![no_std]` (+ `alloc`) Rust core (`gfy-core`) backed by an integer-indexed arena graph.
* **Byte-for-Byte Runtime Parity:** The exact same core executes natively as a zero-dependency CLI binary (`gfy`) and inside a browser tab compiled to `wasm32-unknown-unknown` (`gfy-wasm`).
* **Zero-Backend Browser Appliance:** In the browser, repositories are ingested directly via the File System Access API (or zip/tar archives), parsed via WASM-compiled `tree-sitter` grammars, persisted locally in OPFS / SQLite-in-WASM, and rendered directly to an interactive canvas/framebuffer with zero server round-trips and zero external CDNs.

---

## 2. Two-Phase Execution Strategy

### Phase 1: Brute-Force Rust Port Against the Python Oracle
Before optimizing or inverting the UI, build a faithful, deterministic Rust equivalent verified stage-by-stage against the upstream Python implementation (`graphify` as golden oracle):
1. **Freeze Oracle Fixtures:** Run upstream Python `graphify` across a curated benchmark corpus (including `Graphify-Labs/graphify` itself, a TypeScript/React app, and a Rust workspace) to capture canonical intermediate artifacts:
   * `manifest.json` (file discovery, ignore rules, SHA-256 content hashes)
   * `extractions.json` (per-file AST nodes, definitions, imports, call edges)
   * `graph.json` (merged nodes, resolved edges, confidence tags: `EXTRACTED`, `INFERRED`, `AMBIGUOUS`)
   * `communities.json` & `GRAPH_REPORT.md` (cluster partitions, god-node degree rankings, surprise edges)
   * Query fixtures (`query`, `path`, `explain` outputs)
2. **Vertical-Slice Language Coverage First:** Port the full pipeline end-to-end for **Python, JavaScript/TypeScript, Rust, and Markdown/JSON** first. Once differential tests pass across all pipeline stages, expand the table-driven `tree-sitter` extractors to cover the remaining ~36 languages.
3. **Normalized Oracle Diffing:** Because Leiden/Louvain community integer IDs vary across random seeds and implementations, the differential test harness compares:
   * Exact node set, normalized symbol IDs, and `file:line` spans.
   * Exact edge set, directionality, relation types, and provenance labels (`EXTRACTED` vs. `INFERRED`).
   * Partition similarity via Normalized Mutual Information (NMI) / Adjusted Rand Index (ARI) rather than raw cluster ID equality.
   * Exact shortest-path hop sequences and god-node top-$K$ rankings.

### Phase 2: Architectural Inversion & Seam Extraction
Once `gfy` reaches parity with the Python oracle, inspect the seams and lower the runtime into a self-contained browser appliance:
* Compile `gfy-core` + `gfy-parse` to `wasm32-unknown-unknown` with a custom bump/arena allocator for C `tree-sitter` parsers.
* Replace filesystem I/O with a capability-gated host ABI (`HostAbi`) supporting native OS paths (CLI) and File System Access API + OPFS handles (Browser).
* Replace static `vis-network` / `d3` HTML templates with a self-contained interactive WebGL2 / `rgba8888` framebuffer explorer (with `ldlt-fiveseven` crisp bitmap HUD overlays for metrics, node inspection, and query input).

---

## 3. Cargo Workspace Layout

```text
graphify-rs/
├── Cargo.toml                  # Workspace manifest (resolver = "2")
├── concept.md                  # This architectural specification
├── crates/
│   ├── gfy-core/          # #![no_std] + alloc pure graph, resolution, Leiden, query & serialization
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── arena.rs        # String interner, NodeId(u32), EdgeId(u32), CSR adjacency tables
│   │       ├── ir.rs           # Language-agnostic ExtractionIR (symbols, imports, calls, docs)
│   │       ├── resolve.rs      # Cross-file import & call-target resolution (EXTRACTED/INFERRED/AMBIGUOUS)
│   │       ├── cluster.rs      # Deterministic Leiden / Louvain modularity optimization
│   │       ├── analyze.rs      # God-node centrality, bridge detection, surprise-edge scoring
│   │       ├── query.rs        # BFS/DFS neighborhood expansion, shortest-path, node explain
│   │       ├── codec.rs        # Zero-copy binary snapshot format (graph.bin) + Oracle JSON emitter
│   │       └── abi.rs          # Capability-gated HostAbi trait (read_file, write_artifact, clock)
│   ├── gfy-parse/         # Tree-sitter C grammar bindings + table-driven AST extractors
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── languages/      # python.rs, ts_js.rs, rust.rs, markdown.rs, ...
│   │       └── wasm_alloc.rs   # Custom malloc/calloc/realloc/free shim for wasm32-unknown-unknown
│   ├── gfy/           # Native host wrapper (std): directory walker, incremental cache, oracle diff
│   │   └── src/
│   │       ├── main.rs         # Subcommands: build, update, query, path, explain, export, verify-oracle
│   │       └── host_std.rs     # Native filesystem implementation of HostAbi
│   └── gfy-wasm/          # Browser guest binary (wasm32-unknown-unknown)
│       └── src/
│           ├── lib.rs          # C-ABI / wasm-bindgen exports for JS hypervisor
│           └── render.rs       # Force-directed layout stepper + rgba8888 software/HUD renderer
├── web/                        # Static single-origin SPA (GitHub Pages deployable)
│   ├── index.html              # Zero-CDN host shell
│   ├── hypervisor.js           # File System Access API walker, OPFS persistence, WASM memory bridge
│   └── worker.js               # Dedicated Web Worker for non-blocking AST parse & Leiden clustering
└── tests/
    └── oracle/                 # Python oracle runner & golden snapshot diff suite

```

---

## 4. Core Data Model (`gfy-core`)

Rather than mirroring Python `dict` and NetworkX objects internally, `gfy-core` uses flat, cache-friendly integer-indexed tables that serialize directly to a binary blob (`graph.bin`) or SQLite-WASM tables, emitting Python-compatible `graph.json` only at the export/oracle boundary.

### Arena & Identifiers

* `StringId(u32)` — Deduplicated UTF-8 string pool (paths, symbol names, docstrings, snippets).
* `NodeId(u32)` — Dense index into `NodeTable`.
* `EdgeId(u32)` — Dense index into `EdgeTable`.
* `CommunityId(u32)` — Assigned Leiden subsystem cluster index.

### Node Schema (`NodeRecord`)

| Field | Type | Description |
| --- | --- | --- |
| `id` | `NodeId` | Dense internal identifier |
| `key` | `StringId` | Canonical Python-compatible node ID (e.g., `src/auth.py::verify_token`) |
| `label` | `StringId` | Human-readable display name (`verify_token`) |
| `kind` | `NodeKind` | `File`, `Module`, `Class`, `Struct`, `Trait`, `Function`, `Method`, `Variable`, `Document`, `Concept` |
| `file_path` | `StringId` | Repo-relative POSIX path |
| `line_start` | `u32` | 1-based start line (`0` if file-level) |
| `line_end` | `u32` | 1-based end line |
| `community` | `CommunityId` | Assigned Leiden cluster ID |
| `degree_in` | `u32` | Cached in-degree for O(1) hub ranking |
| `degree_out` | `u32` | Cached out-degree |

### Edge Schema (`EdgeRecord`)

| Field | Type | Description |
| --- | --- | --- |
| `id` | `EdgeId` | Dense internal identifier |
| `src` | `NodeId` | Source node |
| `dst` | `NodeId` | Target node |
| `relation` | `EdgeKind` | `Defines`, `Imports`, `Calls`, `Inherits`, `Implements`, `References`, `Documents` |
| `provenance` | `Provenance` | `Extracted` (direct AST symbol match), `Inferred` (heuristic/cross-file resolution), `Ambiguous` (multiple candidate targets) |
| `weight` | `f32` | Confidence / structural weight (`1.0` for `Extracted`, `0.5–0.85` for `Inferred`) |

---

## 5. Pipeline Stages & Parity Contracts

1. **`detect` (Manifest & Incremental Hashing)**
* Respects `.gitignore`, `.graphifyignore`, and binary/vendor exclusions.
* Computes fast content hashes (BLAKE3 or SHA-256) per file so `update` re-parses only modified files and invalidates stale outgoing edges.


2. **`extract` (`gfy-parse` $\rightarrow$ `ExtractionIR`)**
* Runs `tree-sitter` queries per file to emit raw definitions, local scopes, import statements, call expressions, and doc comments without cross-file state—enabling embarrassingly parallel execution via `rayon` on native CLI or a pool of Web Workers in the browser.


3. **`build` & `resolve` (Symbol Table & Edge Synthesis)**
* Merges per-file `ExtractionIR` batches into the global `NodeTable`.
* Resolves module paths, aliases, class method receivers, and re-exports to bind raw call/import references to concrete `NodeId`s, tagging confidence (`Extracted`, `Inferred`, `Ambiguous`).


4. **`cluster` (Deterministic Modularity Partitioning)**
* Implements Leiden modularity optimization (with explicit PRNG seed `u64` stored in graph metadata) so runs are 100% deterministic across CLI and WASM.
* Auto-labels clusters by TF-IDF / frequency of top directory prefixes and high-degree symbol tokens.


5. **`analyze` & `query` (Sub-Millisecond Graph Traversal)**
* Computes god nodes (top degree/betweenness hubs), cross-community bridge edges ("surprising connections"), and disconnected components.
* Exposes `query(term, depth, budget)` (token-budgeted subgraph extraction), `path(src, dst)` (weighted shortest path with edge provenance), and `explain(node)` (neighborhood & architectural role summary).



---

## 6. Capability-Gated Host ABI (`HostAbi`)

To keep `gfy-core` strictly `#![no_std]` and free of platform assumptions, all external side effects cross a minimal trait boundary:

```rust
pub trait HostAbi {
    /// Read raw bytes for a repo-relative path into caller-provided buffer or arena.
    fn read_file(&mut self, path: &str, out: &mut alloc::vec::Vec<u8>) -> Result<(), AbiError>;

    /// Persist a serialized artifact (graph.bin, graph.json, GRAPH_REPORT.md) to disk or OPFS.
    fn write_artifact(&mut self, name: &str, data: &[u8]) -> Result<(), AbiError>;

    /// Monotonic timestamp in milliseconds for benchmarking and cache metadata.
    fn now_ms(&self) -> u64;
}

```

* **CLI Host (`gfy`):** Backs `HostAbi` with `std::fs` and `std::time::Instant`.
* **Browser Hypervisor (`web/hypervisor.js` + `gfy-wasm`):** Backs `HostAbi` with in-memory file buffers streamed from `window.showDirectoryPicker()` (File System Access API) and persists compiled `graph.bin` snapshots in the Origin Private File System (`navigator.storage.getDirectory()`).

---

## 7. Implementation Roadmap

### Milestone 1: Oracle Harness & Workspace Bootstrap

* [ ] Clone `Graphify-Labs/graphify` locally as a read-only oracle reference (`./oracle/graphify`) with Attribution/Notice preserved.
* [ ] Generate frozen Python oracle snapshots (`manifest.json`, `extractions.json`, `graph.json`, `GRAPH_REPORT.md`, `queries.json`) on 3 reference repositories.
* [ ] Initialize Cargo workspace (`gfy-core`, `gfy-parse`, `gfy`) compiling cleanly with `#![no_std]` verified on `gfy-core`.

### Milestone 2: Core Graph Engine & Oracle JSON Parity

* [ ] Implement string interner, `NodeTable`, `EdgeTable`, and CSR adjacency structure in `gfy-core`.
* [ ] Implement `resolve.rs`, `cluster.rs` (seeded Leiden), `analyze.rs`, and `query.rs`.
* [ ] Add `verify-oracle` subcommand to `gfy` that ingests Python's `extractions.json` and verifies 100% node/edge/query parity against Python's `graph.json`.

### Milestone 3: Vertical-Slice `tree-sitter` Extractors

* [ ] Port AST extractors in `gfy-parse` for **Python**, **TypeScript/JavaScript**, **Rust**, and **Markdown**.
* [ ] Run end-to-end differential tests (`detect` $\rightarrow$ `extract` $\rightarrow$ `build` $\rightarrow$ `cluster` $\rightarrow$ `query`) against the Python oracle without intermediate Python files.
* [ ] Expand table-driven grammar extractors for remaining languages (Go, C/C++, Java, SQL, etc.).

### Milestone 4: Architectural Inversion (`gfy-wasm` + Zero-Backend SPA)

* [ ] Compile `gfy-core` + `gfy-parse` to `wasm32-unknown-unknown` (verifying C `tree-sitter` allocator shim).
* [ ] Build `web/hypervisor.js` + `web/worker.js` with File System Access API ingestion and OPFS `graph.bin` caching.
* [ ] Build interactive canvas/WebGL2 + bitmap-HUD graph explorer (`web/index.html`) deployable as a single static bundle on GitHub Pages.

---

## 8. Licensing & Attribution

* Upstream `Graphify-Labs/graphify` is licensed under **Apache-2.0** (with legacy portions under **MIT**).
* `graphify-rs` is a clean-room Rust implementation. Any test fixtures, schemas, or reference logic derived from upstream will retain upstream copyright notices and include an explicit `NOTICE` file attributing Safi Shamsi and the Graphify contributors.

