BENCH_REPO ?= crates
BENCH_RUNS ?= 3
BENCH_WARMUP ?= 1
BENCH_VERBOSE ?= 0

BENCH_FLAGS := --repo "$(BENCH_REPO)" --runs "$(BENCH_RUNS)" --warmup "$(BENCH_WARMUP)"
ifeq ($(BENCH_VERBOSE),1)
BENCH_FLAGS += --verbose
endif

.PHONY: bench

bench:
	cargo build --release -p graphify-cli
	python3 scripts/bench.py $(BENCH_FLAGS)
