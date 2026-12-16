BENCH_REPO ?= crates
BENCH_RUNS ?= 3
BENCH_WARMUP ?= 1
BENCH_VERBOSE ?= 0

BENCH_FLAGS := --repo "$(BENCH_REPO)" --runs "$(BENCH_RUNS)" --warmup "$(BENCH_WARMUP)"
ifeq ($(BENCH_VERBOSE),1)
BENCH_FLAGS += --verbose
endif

.PHONY: check test verify-oracle build bench

build:
	cargo build --release -p gfy

check:
	cargo check --workspace

test:
	cargo test --workspace

verify-oracle:
	cargo run --release -p gfy -- verify-oracle \
		tests/oracle/fixtures/graphify/extractions.json \
		tests/oracle/fixtures/graphify/graph.json

bench:
	cargo build --release -p gfy
	python3 scripts/bench.py $(BENCH_FLAGS)
