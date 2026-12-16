# `graphify-rs` Agent Guide

`graphify-rs` is a clean-room Rust port and architectural inversion of `Graphify-Labs/graphify` (in `./graphify`, read-only oracle reference). See `concept.md` for the full specification.

## Workspace Layout
- `crates/gfy-core`: `#![no_std]` + `alloc` only, **zero external dependencies**. Contains `arena.rs`, `ir.rs`, `resolve.rs`, `cluster.rs`, `analyze.rs`, `query.rs`, `codec.rs`, `abi.rs`.
- `crates/gfy-parse`: `tree-sitter` C grammar bindings and table-driven AST extractors.
- `crates/gfy`: Native host wrapper (`std`), `HostAbi` (`host_std.rs`), and CLI (`build`, `verify-oracle`, etc.).
- `tests/oracle/fixtures/graphify/`: Frozen Python oracle snapshots (`manifest.json`, `extractions.json`, `graph.json`, `GRAPH_REPORT.md`, `queries.json`).

## Rules & Verification
- Do **not** modify `./graphify/` (upstream submodule).
- Keep `gfy-core` strictly `#![no_std]` + `alloc` with no external crates.
- Run `cargo check --workspace` and `cargo test --workspace` after changes.
- Run `cargo run --release -p gfy -- verify-oracle tests/oracle/fixtures/graphify/extractions.json tests/oracle/fixtures/graphify/graph.json` to check oracle parity.
