# `gfy` Agent Guide

`gfy` (formerly `graphify-rs`) is a clean-room Rust port and architectural inversion of `Graphify-Labs/graphify` (in `./graphify`, read-only oracle reference). See `concept.md` for the architectural specification and `README.md` for user-facing docs.

## Workspace Layout
- `crates/gfy-core`: `#![no_std]` + `alloc` only, **zero external dependencies**. Contains `arena.rs`, `ir.rs`, `resolve.rs`, `cluster.rs`, `analyze.rs`, `query.rs`, `codec.rs`, `abi.rs`.
- `crates/gfy-parse`: `tree-sitter` C grammar bindings and table-driven AST extractors.
- `crates/gfy`: Native host wrapper (`std`), `HostAbi` (`host_std.rs`), CLI binary `gfy` (`build`, `update`, `build-github`, `github-refs`, `demo`, `verify-oracle`, etc.), and embedded web demo assets in `crates/gfy/web/`.
- `crates/gfy-wasm`: `wasm32-unknown-unknown` guest binary and browser ingest/render helpers (not yet published to crates.io).
- `web/`: Static development copy of the browser explorer; keep its viewer assets in sync with `crates/gfy/web/`.
- `tests/oracle/fixtures/graphify/`: Frozen Python oracle snapshots (`manifest.json`, `extractions.json`, `graph.json`, `GRAPH_REPORT.md`, `queries.json`).

## Publishing
- Published crates: `gfy-core`, `gfy-parse`, `gfy` (0.1.0). Publish in that order.
- Manifests use `version` + `path` for inter-crate dependencies; keep versions in sync when releasing.
- Each crate includes its own `LICENSE` and `NOTICE` copies; update them alongside the root files.

## Rules & Verification
- Do **not** modify `./graphify/` (upstream submodule).
- Keep `gfy-core` strictly `#![no_std]` + `alloc` with no external crates.
- Run `cargo check --workspace` and `cargo test --workspace` after changes.
- Run `cargo run --release -p gfy -- verify-oracle tests/oracle/fixtures/graphify/extractions.json tests/oracle/fixtures/graphify/graph.json` to check oracle parity.
