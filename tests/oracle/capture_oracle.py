#!/usr/bin/env python3
"""Capture frozen Python-oracle fixtures for the graphify repository itself.

This script runs the upstream ``graphify`` pipeline directly through its Python
library on ``<repo>/graphify`` and freezes the canonical intermediate and final
artifacts under ``tests/oracle/fixtures/graphify/``:

    manifest.json       detect()/save_manifest() file discovery + hashes
    extractions.json    extract() nodes/edges before build()
    graph.json          build() -> cluster() -> export.to_json()
    GRAPH_REPORT.md     analyze() -> report.generate()
    queries.json        query/path/explain outputs against the frozen graph

The run is code-only (local tree-sitter AST extraction): it requires no LLM API
key and never sends source code anywhere.

Usage:
    python tests/oracle/capture_oracle.py

The script exits non-zero and prints the exact missing distribution names when a
required Python dependency is unavailable.
"""

from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

SCRIPT_PATH = Path(__file__).resolve()
REPO_ROOT = SCRIPT_PATH.parents[2]
GRAPHIFY_REPO = Path(
    os.environ.get("GRAPHIFY_ORACLE_REPO", REPO_ROOT / "graphify")
).resolve()
FIXTURES_DIR = SCRIPT_PATH.parent / "fixtures" / "graphify"

# Core dependencies from graphify/pyproject.toml (import/package names).
REQUIRED_DISTRIBUTIONS = [
    "networkx",
    "numpy",
    "rapidfuzz",
    "pyyaml",
    "tree-sitter",
    "tree-sitter-python",
    "tree-sitter-javascript",
    "tree-sitter-typescript",
    "tree-sitter-go",
    "tree-sitter-rust",
    "tree-sitter-java",
    "tree-sitter-groovy",
    "tree-sitter-c",
    "tree-sitter-cpp",
    "tree-sitter-ruby",
    "tree-sitter-c-sharp",
    "tree-sitter-kotlin",
    "tree-sitter-scala",
    "tree-sitter-php",
    "tree-sitter-swift",
    "tree-sitter-lua",
    "tree-sitter-zig",
    "tree-sitter-powershell",
    "tree-sitter-elixir",
    "tree-sitter-objc",
    "tree-sitter-julia",
    "tree-sitter-verilog",
    "tree-sitter-fortran",
    "tree-sitter-bash",
    "tree-sitter-json",
]

QUERY_QUESTIONS = [
    "How does detect build the manifest?",
    "How does extract use tree-sitter?",
    "How does build merge extractions?",
    "How does cluster detect communities?",
    "How does query select seed nodes?",
]

PORTABLE_GRAPH_REF = "tests/oracle/fixtures/graphify/graph.json"


def missing_distributions() -> list[str]:
    from importlib import metadata

    missing: list[str] = []
    for dist in REQUIRED_DISTRIBUTIONS:
        try:
            metadata.version(dist)
        except metadata.PackageNotFoundError:
            missing.append(dist)
    return missing


def write_json(path: Path, payload: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        json.dumps(payload, indent=2, ensure_ascii=False, sort_keys=False) + "\n",
        encoding="utf-8",
    )


def run_graphify_cli(args: list[str], *, cwd: Path) -> str:
    """Run a graphify CLI subcommand against a frozen graph (query/path/explain)."""
    env = dict(os.environ)
    env["GRAPHIFY_QUERY_LOG_DISABLE"] = "1"
    env.setdefault("PYTHONIOENCODING", "utf-8")
    pythonpath = env.get("PYTHONPATH")
    env["PYTHONPATH"] = (
        f"{GRAPHIFY_REPO}{os.pathsep}{pythonpath}" if pythonpath else str(GRAPHIFY_REPO)
    )
    proc = subprocess.run(
        [sys.executable, "-m", "graphify", *args],
        cwd=str(cwd),
        env=env,
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        detail = (proc.stderr or proc.stdout).strip()
        raise RuntimeError(
            f"graphify {' '.join(args)} failed with exit code {proc.returncode}: {detail}"
        )
    return proc.stdout.strip()


def choose_query_targets(G, gods: list[dict]) -> tuple[str, str, str]:
    """Pick deterministic explain/path node ids from the built graph."""
    import networkx as nx

    sorted_nodes = sorted(str(n) for n in G.nodes)
    if not sorted_nodes:
        raise RuntimeError("cannot choose query targets: graph has no nodes")

    god_ids = [str(g.get("id")) for g in gods if g.get("id") and str(g["id"]) in G]
    explain_id = god_ids[0] if god_ids else sorted_nodes[0]

    # Prefer a path between two high-degree god nodes in the same component;
    # fall back to an edge endpoint pair, then any two nodes in one component.
    candidates = [nid for nid in god_ids if nid != explain_id][:12]
    path_source = path_target = None
    for other in candidates:
        if nx.has_path(G, explain_id, other):
            path_source, path_target = explain_id, other
            break
    if path_source is None:
        for u, v in sorted((str(a), str(b)) for a, b in G.edges()):
            if u != v:
                path_source, path_target = u, v
                break
    if path_source is None:
        comp = max(nx.connected_components(G), key=len)
        pair = sorted(str(n) for n in comp)
        if len(pair) >= 2:
            path_source, path_target = pair[0], pair[1]
        else:
            path_source = path_target = pair[0]
    return explain_id, str(path_source), str(path_target)


def capture() -> dict:
    if not GRAPHIFY_REPO.is_dir():
        raise SystemExit(f"graphify repository not found: {GRAPHIFY_REPO}")

    missing = missing_distributions()
    if missing:
        print(
            "Missing Python packages: " + ", ".join(missing),
            file=sys.stderr,
        )
        raise SystemExit(2)
    if sys.version_info < (3, 11):
        raise SystemExit("graphify requires Python >=3.11")

    sys.path.insert(0, str(GRAPHIFY_REPO))

    # Keep query logging out of ~/.cache while importing/running the pipeline.
    os.environ.setdefault("GRAPHIFY_QUERY_LOG_DISABLE", "1")

    from graphify.analyze import (
        god_nodes,
        suggest_questions,
        surprising_connections,
    )
    from graphify.build import build
    from graphify.cluster import cluster, label_communities_by_hub, score_all
    from graphify.detect import detect, save_manifest
    from graphify.export import to_json
    from graphify.extract import extract
    from graphify.report import generate

    repo = GRAPHIFY_REPO
    FIXTURES_DIR.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory(prefix="graphify-oracle-cache-") as cache_dir:
        cache_root = Path(cache_dir)

        # 1. detect()
        print(f"[oracle] detect: {repo}", flush=True)
        detection = detect(repo, cache_root=cache_root)
        files_by_type = detection.get("files", {})
        code_paths = [Path(p) for p in files_by_type.get("code", [])]
        all_paths = [
            Path(p)
            for paths in files_by_type.values()
            for p in paths
        ]
        print(
            f"[oracle] detect: {len(code_paths)} code files, "
            f"{len(all_paths)} total discovered files",
            flush=True,
        )

        # Save the code-only incremental manifest (matching `graphify extract
        # --code-only`): only files extracted by the local AST pass are stamped.
        manifest_files = {
            "code": [str(p) for p in code_paths],
            "document": [],
            "paper": [],
            "image": [],
            "video": [],
        }
        scan_corpus = {str(p) for p in all_paths}
        scan_corpus.update(str(p) for p in detection.get("resolution_inputs", []))
        save_manifest(
            manifest_files,
            manifest_path=str(FIXTURES_DIR / "manifest.json"),
            kind="both",
            root=repo,
            scan_corpus=scan_corpus,
        )

        # 2. extract()
        print(f"[oracle] extract: {len(code_paths)} code files", flush=True)
        extraction = extract(code_paths, root=repo, cache_root=cache_root)
        extraction_payload = {
            "nodes": extraction.get("nodes", []),
            "edges": extraction.get("edges", []),
            "hyperedges": extraction.get("hyperedges", []),
            "input_tokens": extraction.get("input_tokens", 0),
            "output_tokens": extraction.get("output_tokens", 0),
        }
        # Serialize before build() normalizes/mutates the raw extraction.
        write_json(FIXTURES_DIR / "extractions.json", extraction_payload)
        failed = extraction.get("failed_sources") or []
        print(
            f"[oracle] extract: {len(extraction_payload['nodes'])} nodes, "
            f"{len(extraction_payload['edges'])} edges"
            + (f", {len(failed)} failed source(s)" if failed else ""),
            flush=True,
        )

        # 3. build()
        print("[oracle] build", flush=True)
        G = build([extraction], root=repo)
        if G.number_of_nodes() == 0:
            raise RuntimeError("build produced an empty graph")
        print(
            f"[oracle] build: {G.number_of_nodes()} nodes, {G.number_of_edges()} edges",
            flush=True,
        )

        # 4. cluster()
        print("[oracle] cluster", flush=True)
        communities = cluster(G, cache_dir=None)
        cohesion = score_all(G, communities)
        labels = label_communities_by_hub(G, communities)
        print(f"[oracle] cluster: {len(communities)} communities", flush=True)

        # 5. analyze()
        print("[oracle] analyze", flush=True)
        gods = god_nodes(G)
        surprises = surprising_connections(G, communities)
        questions = suggest_questions(G, communities, labels)
        token_cost = {
            "input": extraction_payload["input_tokens"],
            "output": extraction_payload["output_tokens"],
        }
        print(
            f"[oracle] analyze: {len(gods)} god nodes, "
            f"{len(surprises)} surprising connections, "
            f"{len(questions)} suggested questions",
            flush=True,
        )

        # Write graph.json through the canonical exporter.
        graph_path = FIXTURES_DIR / "graph.json"
        wrote = to_json(
            G,
            communities,
            str(graph_path),
            force=True,
            community_labels=labels,
            built_at_commit=None,
        )
        if not wrote:
            raise RuntimeError(f"export.to_json refused to write {graph_path}")

        # Generate GRAPH_REPORT.md from the real analysis results.
        report_detection = {
            "total_files": detection.get("total_files"),
            "total_words": detection.get("total_words"),
            "warning": detection.get("warning"),
            "unclassified": detection.get("unclassified", []),
            "unclassified_warning": detection.get("unclassified_warning"),
        }
        report = generate(
            G,
            communities,
            cohesion,
            labels,
            gods,
            surprises,
            report_detection,
            token_cost,
            str(repo),
            suggested_questions=questions,
            built_at_commit=None,
        )
        (FIXTURES_DIR / "GRAPH_REPORT.md").write_text(report, encoding="utf-8")

        # 6. query / path / explain against the frozen graph.json.
        print("[oracle] query fixtures", flush=True)
        explain_id, path_source, path_target = choose_query_targets(G, gods)
        query_entries = []
        for question in QUERY_QUESTIONS:
            answer = run_graphify_cli(
                [
                    "query",
                    question,
                    "--graph",
                    str(graph_path),
                    "--depth",
                    "2",
                    "--budget",
                    "2000",
                ],
                cwd=repo,
            )
            query_entries.append(
                {
                    "kind": "query",
                    "input": {
                        "question": question,
                        "mode": "bfs",
                        "depth": 2,
                        "token_budget": 2000,
                    },
                    "output": answer.replace(str(graph_path), PORTABLE_GRAPH_REF),
                }
            )
        path_answer = run_graphify_cli(
            [
                "path",
                path_source,
                path_target,
                "--graph",
                str(graph_path),
                "--undirected",
            ],
            cwd=repo,
        )
        query_entries.append(
            {
                "kind": "path",
                "input": {
                    "source": path_source,
                    "target": path_target,
                    "directed": False,
                },
                "output": path_answer.replace(str(graph_path), PORTABLE_GRAPH_REF),
            }
        )
        explain_answer = run_graphify_cli(
            [
                "explain",
                explain_id,
                "--graph",
                str(graph_path),
            ],
            cwd=repo,
        )
        query_entries.append(
            {
                "kind": "explain",
                "input": {"node": explain_id},
                "output": explain_answer.replace(str(graph_path), PORTABLE_GRAPH_REF),
            }
        )
        write_json(
            FIXTURES_DIR / "queries.json",
            {
                "corpus": "graphify",
                "queries": query_entries,
            },
        )
        # The CLI query/path/explain commands write a freshness stamp next to
        # the graph; keep the frozen fixture directory limited to the artifacts.
        shutil.rmtree(FIXTURES_DIR / "cache", ignore_errors=True)

    return {
        "fixtures_dir": str(FIXTURES_DIR),
        "files": [
            "manifest.json",
            "extractions.json",
            "graph.json",
            "GRAPH_REPORT.md",
            "queries.json",
        ],
    }


def main() -> int:
    # Remove stale outputs only after dependency checks would pass inside capture?
    # Keep existing fixtures on failure: capture writes each artifact atomically
    # enough for local oracle generation, and an aborted run should be obvious.
    result = capture()
    print(f"[oracle] wrote fixtures to {result['fixtures_dir']}:", flush=True)
    for name in result["files"]:
        path = FIXTURES_DIR / name
        size = path.stat().st_size if path.exists() else 0
        print(f"  - {name} ({size:,} bytes)" if path.exists() else f"  - {name} (MISSING)", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
