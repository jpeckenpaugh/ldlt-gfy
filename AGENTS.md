# `gfy` Agent Guide

`gfy` (formerly `graphify-rs`) is a clean-room Rust port and architectural inversion of `Graphify-Labs/graphify` (in `./graphify`, read-only oracle reference). See `concept.md` for the architectural specification and `README.md` for user-facing docs.

## Workspace Layout
- `crates/gfy-core`: `#![no_std]` + `alloc` only, **zero external dependencies**. Contains `arena.rs`, `ir.rs`, `resolve.rs`, `cluster.rs`, `analyze.rs`, `query.rs`, `codec.rs`, `abi.rs`.
- `crates/gfy-parse`: `tree-sitter` C grammar bindings and table-driven AST extractors.
- `crates/gfy`: Native host wrapper (`std`), `HostAbi` (`host_std.rs`), CLI binary `gfy` (`build`, `update`, `build-github`, `github-refs`, `demo`, `verify-oracle`, etc.), and embedded web demo assets in `crates/gfy/web/`.
- `crates/gfy-wasm`: `wasm32-unknown-unknown` guest binary and browser ingest/render helpers (not yet published to crates.io).
- `web/`: Static development copy of the browser explorer; keep its viewer assets in sync with `crates/gfy/web/`.
- `config/default.toml`: Runtime defaults loaded by the `gfy` CLI (override path with `$GFY_CONFIG`).
- `tests/oracle/fixtures/graphify/`: Frozen Python oracle snapshots (`manifest.json`, `extractions.json`, `graph.json`, `GRAPH_REPORT.md`, `queries.json`).

## CI & Tooling
- `.github/workflows/ci.yml` runs `make check`, `make test`, and `make verify-oracle` on pushes to `main` and pull requests.
- `.github/workflows/pages.yml` deploys the `web/` demo to GitHub Pages at https://gfy.lodolite.net/ (`web/CNAME`).
- `Makefile` targets: `check`, `test`, `verify-oracle`, `build`, `bench`.
- `Dockerfile` builds the release `gfy` binary and serves the embedded demo on port 8080.

## Publishing
- Published crates: `gfy-core`, `gfy-parse`, `gfy` (0.1.0). Publish in that order.
- Manifests use `version` + `path` for inter-crate dependencies; keep versions in sync when releasing.
- Each crate includes its own `LICENSE` and `NOTICE` copies; update them alongside the root files.

## Rules & Verification
- Do **not** modify `./graphify/` (upstream submodule).
- Keep `gfy-core` strictly `#![no_std]` + `alloc` with no external crates.
- Run `make check` and `make test` after changes (equivalently `cargo check --workspace` and `cargo test --workspace`).
- Run `make verify-oracle` to check oracle parity.
