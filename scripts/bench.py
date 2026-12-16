#!/usr/bin/env python3
"""Cold-build speed benchmark: upstream Python graphify vs graphify-rs.

For each timed run both implementations build the same corpus into fresh
temporary output directories, so neither AST cache can influence the timing.
"""

from __future__ import annotations

import argparse
import os
import re
import shlex
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def find_python_graphify() -> list[str]:
    override = os.environ.get("PYTHON_GRAPHIFY")
    if override:
        return shlex.split(override)

    venv_bin = ROOT / "graphify" / ".venv" / "bin" / "graphify"
    if venv_bin.is_file():
        return [str(venv_bin)]

    found = shutil.which("graphify")
    if found:
        return [found]

    sys.exit(
        "error: Python graphify not found.\n"
        "  Install it in graphify/.venv, put `graphify` on PATH, or set PYTHON_GRAPHIFY."
    )


def find_rust_cli() -> Path:
    override = os.environ.get("GFY_CLI") or os.environ.get("GRAPHIFY_CLI")
    if override:
        path = Path(override)
        if not path.is_file():
            sys.exit(f"error: GFY_CLI does not exist: {path}")
        return path

    path = ROOT / "target" / "release" / "gfy"
    if not path.is_file():
        sys.exit(
            f"error: Rust binary not found at {path}\n"
            "  Build it with: cargo build --release -p gfy"
        )
    return path


def run_once(cmd: list[str], env: dict[str, str], verbose: bool) -> tuple[float, str, str]:
    result = subprocess.run(
        cmd,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        env=env,
    )
    if result.returncode != 0:
        sys.stderr.write(f"\ncommand failed ({result.returncode}): {' '.join(cmd)}\n")
        sys.stderr.write(result.stdout)
        sys.stderr.write(result.stderr)
        sys.exit(result.returncode)
    if verbose:
        sys.stdout.write(result.stdout)
        sys.stderr.write(result.stderr)
    return result.stdout, result.stderr


def time_command(cmd: list[str], env: dict[str, str], verbose: bool) -> tuple[float, str, str]:
    started = time.perf_counter()
    stdout, stderr = run_once(cmd, env, verbose)
    elapsed = time.perf_counter() - started
    return elapsed, stdout, stderr


def parse_rust_counts(output: str) -> tuple[int | None, int | None]:
    match = re.search(r"Nodes:\s*(\d+)\s+Edges:\s*(\d+)", output)
    if not match:
        return None, None
    return int(match.group(1)), int(match.group(2))


def parse_python_counts(output: str) -> tuple[int | None, int | None]:
    match = re.search(r"(\d+)\s+nodes,\s+(\d+)\s+edges", output)
    if not match:
        return None, None
    return int(match.group(1)), int(match.group(2))


def fmt_counts(nodes: int | None, edges: int | None) -> str:
    if nodes is None or edges is None:
        return "?"
    return f"{nodes} nodes / {edges} edges"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", default="crates", help="corpus directory (default: crates)")
    parser.add_argument("--runs", type=int, default=3, help="timed runs per implementation")
    parser.add_argument("--warmup", type=int, default=1, help="untimed warmup runs")
    parser.add_argument("-v", "--verbose", action="store_true", help="print full command output")
    args = parser.parse_args()

    repo = Path(args.repo).resolve()
    if not repo.is_dir():
        sys.exit(f"error: benchmark corpus is not a directory: {repo}")
    if args.runs < 1:
        sys.exit("error: --runs must be >= 1")
    if args.warmup < 0:
        sys.exit("error: --warmup must be >= 0")

    rust_cli = find_rust_cli()
    python_graphify = find_python_graphify()

    base_env = os.environ.copy()
    # Keep the Python run fully offline / code-only.
    base_env["GRAPHIFY_BACKEND"] = "none"
    base_env.setdefault("PYTHONHASHSEED", "0")

    py_times: list[float] = []
    rs_times: list[float] = []
    py_counts = (None, None)
    rs_counts = (None, None)

    total_runs = args.warmup + args.runs
    for i in range(total_runs):
        timed = i >= args.warmup
        label = "warmup" if not timed else f"run {i - args.warmup + 1}/{args.runs}"
        print(f"[{label}] Python ...", flush=True)
        with tempfile.TemporaryDirectory(prefix="graphify-bench-py-") as out:
            cmd = python_graphify + [
                "extract",
                str(repo),
                "--out",
                out,
                "--code-only",
                "--force",
                "--timing",
            ]
            elapsed, stdout, _ = time_command(cmd, base_env, args.verbose)
            py_counts = parse_python_counts(stdout)
        if timed:
            py_times.append(elapsed)
        print(f"[{label}] Python: {elapsed:.3f}s", flush=True)

        print(f"[{label}] Rust ...", flush=True)
        with tempfile.TemporaryDirectory(prefix="graphify-bench-rs-") as out:
            cmd = [str(rust_cli), "build", str(repo), "--out", out]
            elapsed, stdout, _ = time_command(cmd, base_env, args.verbose)
            rs_counts = parse_rust_counts(stdout)
        if timed:
            rs_times.append(elapsed)
        print(f"[{label}] Rust:   {elapsed:.3f}s", flush=True)

    py_median = statistics.median(py_times)
    rs_median = statistics.median(rs_times)
    py_best = min(py_times)
    rs_best = min(rs_times)
    speedup = py_median / rs_median if rs_median > 0 else float("inf")

    print()
    print(f"Corpus: {repo}")
    print(f"Runs:   {args.runs} (warmup {args.warmup})")
    print()
    print("| Run | Python (s) | Rust (s) | Rust speedup |")
    print("| --- | ---: | ---: | ---: |")
    for idx, (py_t, rs_t) in enumerate(zip(py_times, rs_times), 1):
        ratio = py_t / rs_t if rs_t > 0 else float("inf")
        print(f"| {idx} | {py_t:.3f} | {rs_t:.3f} | {ratio:.2f}x |")
    print()
    print(f"Median: Python {py_median:.3f}s vs Rust {rs_median:.3f}s -> {speedup:.2f}x speedup")
    print(f"Best:   Python {py_best:.3f}s vs Rust {rs_best:.3f}s")
    print(f"Python output: {fmt_counts(*py_counts)}")
    print(f"Rust output:   {fmt_counts(*rs_counts)}")


if __name__ == "__main__":
    main()
