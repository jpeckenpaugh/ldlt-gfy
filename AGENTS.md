# `gfy` Agent Guide

`gfy` (formerly `graphify-rs`) is a clean-room Rust port and architectural inversion of `Graphify-Labs/graphify` (in `./graphify`, read-only oracle reference). See `concept.md` for the architectural specification and `README.md` for user-facing docs.

## Workspace Layout
- `crates/gfy-core`: `#![no_std]` + `alloc` only, **zero external dependencies**. Contains `arena.rs`, `ir.rs`, `resolve.rs`, `cluster.rs`, `analyze.rs`, `merge.rs` (order-invariant `<repo>::<key>` multi-repo merge), `query.rs`, `codec.rs`, `abi.rs`.
- `crates/gfy-parse`: `tree-sitter` C grammar bindings and table-driven AST extractors.
- `crates/gfy`: Native host wrapper (`std`), `HostAbi` (`host_std.rs`), CLI binary `gfy`, and embedded web demo assets in `crates/gfy/web/`. CLI subcommands: `build`, `update`, `merge`, `build-github`, `github-refs`, `fetch-github`, `verify`, `traverse`, `demo`, `query`, `path`, `explain`, `export`, `verify-oracle`.
- `crates/gfy-wasm`: `wasm32-unknown-unknown` guest binary and browser ingest/render helpers (not yet published to crates.io; workspace version matches the other crates).
- `web/`: Static development copy of the browser explorer (`.bin`/`.bin.gz` loading, URL loader, snapshot manifest, repo filter for `<repo>::` namespaces, contextual labels). Keep its viewer assets (`index.html`, `hypervisor.js`, `worker.js`, `ingest.js`, `graphify_wasm.wasm`) in sync with `crates/gfy/web/`. `web/snapshots/` holds `manifest.json`, `ldlt-network.bin` (merged 13-repo network), the individual `ldlt-*.bin` snapshots, and `graphify.bin`; snapshot binaries are not embedded in the published crate.
- `config/default.toml`: Runtime defaults loaded by the `gfy` CLI (override path with `$GFY_CONFIG`).
- `tests/oracle/fixtures/graphify/`: Frozen Python oracle snapshots (`manifest.json`, `extractions.json`, `graph.json`, `GRAPH_REPORT.md`, `queries.json`).
- `docs/plans/attested-deterministic-graph-pipeline.md`: Plan for the deterministic, attested graph-index pipeline (`v0.2.0` baseline, planned `v0.2.1` post-vetting).

## CI & Tooling
- `.github/workflows/ci.yml` runs `make check`, `make test`, and `make verify-oracle` on pushes to `main` and pull requests.
- `.github/workflows/pages.yml` deploys the `web/` demo (including `web/snapshots/`) to GitHub Pages at https://gfy.lodolite.net/ (`web/CNAME`).
- `.github/workflows/graph-index.yml`: Reusable `workflow_call` workflow that builds `graph.bin`/`graph.json` in a pinned `gfy` container, validates them, produces deterministic `graph.bin.gz`, `graph.json.gz`, and `SHA256SUMS`, attests provenance, and uploads workflow artifacts and release assets.
- `.github/workflows/release-index.yml`: On release, builds and attests `ghcr.io/<owner>/gfy-index` from `Dockerfile.index`, then self-indexes this repository with the pinned image digest.
- `Makefile` targets: `check`, `test`, `verify-oracle`, `build`, `bench`.
- `Dockerfile` builds the release `gfy` binary and serves the embedded demo on port 8080.
- `Dockerfile.index` builds the minimal static `musl` `gfy-index` image (`FROM scratch`) used by the release/graph-index workflows.

## Publishing
- Published crates: `gfy-core`, `gfy-parse`, `gfy` (0.2.1). Publish in that order. `gfy-wasm` is at workspace version 0.2.1 but not yet published to crates.io.
- Manifests use `version` + `path` for inter-crate dependencies; keep versions in sync when releasing (`0.2.1` currently across all workspace crates).
- Each crate includes its own `LICENSE` and `NOTICE` copies; update them alongside the root files.

## Rules & Verification
- Do **not** modify `./graphify/` (upstream submodule).
- Keep `gfy-core` strictly `#![no_std]` + `alloc` with no external crates.
- Preserve byte-for-byte determinism and order-invariance guarantees (`gfy merge` output must be independent of input order; `gfy verify` compares rebuilt graphs byte-for-byte).
- Keep `web/` viewer assets in sync with `crates/gfy/web/` when changing browser UI features.
- Run `make check` and `make test` after changes (equivalently `cargo check --workspace` and `cargo test --workspace`).
- Run `make verify-oracle` to check oracle parity.
