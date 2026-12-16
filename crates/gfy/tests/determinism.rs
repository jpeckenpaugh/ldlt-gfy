use std::fs;
use std::path::Path;
use std::process::Command;

static FIXTURE_FILES: &[(&str, &str)] = &[
    (
        "src/main.py",
        "from pkg.util import helper\n\n\
         def alpha(x):\n    return helper(x)\n\n\
         class Engine:\n    def run(self):\n        return alpha(1)\n",
    ),
    (
        "pkg/util.py",
        "def helper(value):\n    return value + 1\n",
    ),
    (
        "src/lib.rs",
        "pub fn entry() { helper(); }\nfn helper() {}\n",
    ),
    (
        "web/app.ts",
        "export function greet(name: string) { return formatName(name); }\n\
         function formatName(n: string) { return n; }\n",
    ),
    (
        "docs/notes.md",
        "# Notes\n\nSee `src/main.py` and `web/app.ts`.\n",
    ),
];

fn write_fixture(repo: &Path, reverse_order: bool) {
    let mut entries: Vec<_> = FIXTURE_FILES.iter().collect();
    if reverse_order {
        entries.reverse();
    }
    for (rel_path, contents) in entries {
        let path = repo.join(rel_path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create fixture dir");
        }
        fs::write(path, contents).expect("write fixture file");
    }
}

fn run_build(bin: &str, work_dir: &Path, repo: &Path, out: &Path) {
    let output = Command::new(bin)
        .current_dir(work_dir)
        .env_remove("GFY_CONFIG")
        .arg("build")
        .arg(repo)
        .arg("--out")
        .arg(out)
        .output()
        .expect("spawn gfy build");
    assert!(
        output.status.success(),
        "gfy build failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn build_outputs_are_byte_for_byte_deterministic() {
    let root = std::env::temp_dir().join(format!("gfy_determinism_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("create test root");

    let repo_a = root.join("a").join("repo");
    let repo_b = root.join("b").join("repo");
    write_fixture(&repo_a, false);
    // Same relative files, created in reverse filesystem order under a
    // different absolute root to exercise traversal sorting and path
    // normalization.
    write_fixture(&repo_b, true);

    let out1 = root.join("out1");
    let out2 = root.join("out2");
    let out3 = root.join("out3");
    let bin = env!("CARGO_BIN_EXE_gfy");

    run_build(bin, &root, &repo_a, &out1);
    run_build(bin, &root, &repo_a, &out2);
    run_build(bin, &root, &repo_b, &out3);

    for name in [
        "graph.bin",
        "graph.json",
        "manifest.json",
        "extractions-cache.json",
        "GRAPH_REPORT.md",
    ] {
        let first = fs::read(out1.join(name)).unwrap_or_else(|e| panic!("read {name}: {e}"));
        let second = fs::read(out2.join(name)).unwrap_or_else(|e| panic!("read {name}: {e}"));
        let third = fs::read(out3.join(name)).unwrap_or_else(|e| panic!("read {name}: {e}"));
        assert!(
            !first.is_empty(),
            "{name} should contain generated artifact data"
        );
        assert_eq!(first, second, "{name} differs between repeated builds");
        assert_eq!(
            first, third,
            "{name} differs when the same repo is built from another root path"
        );
    }

    // Sanity check that the fixture actually produced a non-trivial graph.
    let json: serde_json::Value =
        serde_json::from_slice(&fs::read(out1.join("graph.json")).expect("read graph.json"))
            .expect("valid graph.json");
    assert!(!json["nodes"].as_array().expect("nodes array").is_empty());
    assert!(!json["links"].as_array().expect("links array").is_empty());

    let _ = fs::remove_dir_all(&root);
}
