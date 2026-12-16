# Plan: Attested, Deterministic Graph Index Pipeline

## Core Principle: Instrument Invariance

The reliability of a generated graph artifact (`graph.bin`, `graph.json`) is directly tied to the invariance guarantees of the tooling that produced it. If the measuring instrument mutates—through non-deterministic traversal, timestamps, thread scheduling, or unpinned dependencies—its readings are distorted. Attesting provenance without instrument invariance only proves *when* a reading was taken, not that readings are comparable across time or across repositories.

This plan establishes:
1. **A hermetic, deterministic `gfy` container** pinned by digest.
2. **A reusable GitHub Actions workflow (`workflow_call`)** triggered on release to generate, validate, and attest graph indexes.
3. **A phased rollout** starting with the `ldlt-*` `no_std` Rust repositories as the first test case, culminating in a unified `ldlt-*` network graph at a given build number / release date.

---

## Phase 1: Instrument Invariance (`gfy` Determinism)

**Goal:** Guarantee that running `gfy` on the same source tree produces byte-for-byte identical `graph.bin` and `graph.json` outputs regardless of host OS, filesystem order, thread scheduling, or wall-clock time.

### Steps
- Audit `gfy-core` and `gfy` for any non-deterministic sources:
  - Filesystem `readdir` order (ensure sorted path traversal).
  - Parallel extraction (`std::thread::scope`) aggregation order (ensure deterministic sort/merge before arena insertion).
  - Wall-clock timestamps or environment-dependent metadata in `graph.bin`, `graph.json`, or `GRAPH_REPORT.md`.
  - Path normalization (relative paths from repo root, forward slashes).
- Add a determinism regression test in `cargo test` that runs `gfy build` twice (and/or with shuffled input order) and asserts byte-for-byte equality of `graph.bin` and `graph.json`.

### Milestone
- `M1`: `gfy build` is proven byte-for-byte deterministic across repeated runs on the same commit.

---

## Phase 2: Minimal Hermetic Container & Tooling Provenance

**Goal:** Package `gfy` into a minimal, immutable container image whose own build provenance is attested.

### Target Platform & ABI Baseline
- **Baseline:** Linux 5 LTS ABI (e.g., 5.15.x) with a static `musl` userspace.
- **Architectures:** Support `linux/amd64` (`x86_64`), `linux/arm64`, and 32-bit edge targets (e.g., `linux/386` / `armv7`) rather than locking to a single architecture.
- **Rationale:**
  - *Frozen floor:* Linux 5 LTS provides a settled, unchanging syscall surface, preventing underlying ABI drift from distorting measurements over time.
  - *Edge & agent-tooling fit:* Static `musl` binaries on a minimal base (`FROM scratch` or `distroless`) keep RSS and cold-start overhead negligible on constrained edge devices, multiplying memory and context-window efficiency when used in parallel autonomous agent workflows.
  - *Headroom for network graphs:* Keeping `x86_64` and `arm64` available avoids the 32-bit ~3 GB virtual address ceiling when composing large multi-repo network graphs (Phase 5).

### Steps
- Create a multi-stage `Dockerfile` (or dedicated release target) that builds a static `musl` binary of `gfy` and copies it into `FROM scratch` or `gcr.io/distroless/static-debian12:nonroot`.
- Ensure the container runs with no network access required for local builds, a fixed working directory mount (e.g., `/work`), and pinned base image digests.
- Publish the container image to GHCR (`ghcr.io/<owner>/gfy`) on `gfy` releases, signed/attested with `actions/attest-build-provenance`.

### Milestone
- `M2`: A minimal `gfy` container image is published to GHCR with verifiable SLSA build provenance and a pinned `@sha256:...` digest.

---

## Phase 3: Reusable GitHub Release Workflow (`workflow_call`)

**Goal:** Provide a drop-in reusable workflow that any repository can call on `release` (or `workflow_dispatch`) to produce, validate, and attest its graph index.

### Steps
- Create `.github/workflows/graph-index.yml` with `on: workflow_call`:
  - **Inputs:** `ref` (default `${{ github.sha }}`), `gfy_image` (pinned `@sha256:...`), `out_dir` (default `graphify-out`), `upload_release_assets` (default `true`).
  - **Permissions:** `contents: write` (for release assets), `id-token: write`, `attestations: write`.
- Workflow steps:
  1. Checkout target repository at `ref` (clean, no extra untracked files).
  2. Run the pinned `gfy` container against `/work` to generate `graph.bin` and `graph.json`.
  3. **Validate:** Verify `graph.bin` header/codec round-trip, valid JSON schema for `graph.json`, and non-empty graph invariants.
  4. **Attest:** Run `actions/attest-build-provenance` on `graph.bin` and `graph.json` (linking the artifact hashes to the workflow, commit, and pinned `gfy` container).
  5. **Publish:** Upload `graph.bin`, `graph.json`, and checksums (`SHA256SUMS`) as release assets (or workflow artifacts).

### Milestone
- `M3`: Calling the reusable workflow on a test release produces `graph.bin` + `graph.json` as release assets, verifiable via `gh attestation verify`.

---

## Phase 4: `ldlt-*` Single-Repo Rollout (First Test Case)

**Goal:** Validate the pipeline end-to-end on individual `ldlt-*` `no_std` Rust repositories.

### Steps
- Select an initial set of `ldlt-*` repositories.
- Wire each repo's release workflow to call the reusable `graph-index.yml` workflow.
- Cut a test release on each repo and verify:
  - Deterministic outputs (re-running on the same tag yields identical `SHA256SUMS`).
  - Validated `graph.bin` + `graph.json` artifacts.
  - Passing `gh attestation verify` against each artifact.

### Milestone
- `M4`: Each `ldlt-*` repository independently emits attested, deterministic `graph.bin` and `graph.json` artifacts on release.

---

## Phase 5: `ldlt-*` Network Graph Composition

**Goal:** Combine individual `ldlt-*` repository snapshots at a given build number / release date into a single, attested `ldlt-*` ecosystem network graph.

### Steps
- Define a snapshot manifest format (e.g., `ldlt-snapshot.toml` or `manifest.json`) pinning each `ldlt-*` repo's exact release tag, commit SHA, and attested `graph.bin` / `graph.json` digest.
- Design/implement order-invariant graph composition in `gfy` (or a dedicated `gfy merge` / multi-root build):
  - Namespace node IDs by repo/crate so there are no collisions.
  - Resolve cross-repo crate dependencies and symbol references.
  - Guarantee that merge order does not alter node IDs, edge weights, or clustering results.
- Run the composition inside the same pinned `gfy` container and attest the resulting network graph (`ldlt-network.bin`, `ldlt-network.json`) along with the snapshot manifest.

### Milestone
- `M5`: A reproducible, attested `ldlt-*` network graph can be generated for any pinned release/build date and verified end-to-end.

---

## Release Strategy: `v0.2.0` Baseline & `v0.2.1` Post-Vetting

1. **`gfy v0.2.0` (Instrument Baseline):**
   - Bump `gfy-core`, `gfy-parse`, `gfy`, and `gfy-wasm` to `0.2.0` (publish to crates.io in order: `gfy-core` → `gfy-parse` → `gfy`).
   - Tag `v0.2.0`, build and publish `Dockerfile.index` to GHCR, and record its `@sha256:...` digest.
2. **`ldlt-*` `v0.2.0` Rollout:**
   - Wire each `ldlt-*` repository's release workflow to `.github/workflows/graph-index.yml@v0.2.0` with `gfy_image` pinned to the `v0.2.0` `@sha256:...` digest.
   - Tag `v0.2.0` across `ldlt-*` repositories to generate attested per-repo `graph.bin` + `graph.json` artifacts.
3. **`gfy v0.2.1` (Vetted Instrument):**
   - Compose and vet the `v0.2.0` `ldlt-*` network graph.
   - Capture any cross-crate resolution, namespacing, or merge-order refinements as `gfy v0.2.1`, with a new pinned `@sha256:...` digest.
