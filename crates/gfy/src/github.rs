//! GitHub snapshot ingestion: resolve a repo + ref to an immutable commit SHA,
//! download and extract that commit's tarball, and build a cached graph snapshot.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use gfy_core::arena::GraphArena;
use serde_json::{json, Value};

const DEFAULT_API_URL: &str = "https://api.github.com";
const CACHE_FILES: &[&str] = &[
    "graph.bin",
    "graph.json",
    "manifest.json",
    "extractions-cache.json",
    "GRAPH_REPORT.md",
    "metadata.json",
];

// ---------------------------------------------------------------------------
// Argument parsing
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
enum RefSelector {
    Default,
    Generic(String),
    Branch(String),
    Tag(String),
    Release(Option<String>),
    Commit(String),
}

impl RefSelector {
    fn is_set(&self) -> bool {
        !matches!(self, RefSelector::Default)
    }
}

struct BuildGithubArgs {
    owner: String,
    repo: String,
    selector: RefSelector,
    out_dir: String,
    cache_dir: String,
    token: Option<String>,
    max_download_mb: u64,
}

fn build_github_usage() -> &'static str {
    "usage: gfy build-github <owner/repo|github-url> [ref]\n\
       [--ref <branch|tag|sha>] [--branch <name>] [--tag <name>]\n\
       [--release <tag|latest>] [--commit <sha>]\n\
       [--out <dir>] [--cache-dir <dir>] [--token <token>]\n\
       [--max-download-mb N]"
}

fn take_arg_value(
    rest: &[String],
    i: &mut usize,
    name: &str,
    usage: &str,
) -> Result<String, String> {
    if *i + 1 >= rest.len() {
        return Err(format!("missing value for {name}\n{usage}"));
    }
    let value = rest[*i + 1].clone();
    *i += 2;
    Ok(value)
}

fn parse_build_github_args(rest: &[String]) -> Result<BuildGithubArgs, String> {
    let usage = build_github_usage();
    let mut repo_spec: Option<String> = None;
    let mut positional_ref: Option<String> = None;
    let mut selector = RefSelector::Default;
    let mut out_dir: Option<String> = None;
    let mut cache_dir: Option<String> = None;
    let mut token: Option<String> = None;
    let mut max_download_mb: u64 = crate::config::get().github_max_download_mb;

    let mut i = 0;
    while i < rest.len() {
        let arg = rest[i].as_str();
        match arg {
            "--ref" | "--branch" | "--tag" | "--release" | "--commit" => {
                let value = take_arg_value(rest, &mut i, arg, usage)?;
                if selector.is_set() {
                    return Err(format!("multiple ref selectors provided\n{usage}"));
                }
                selector = match arg {
                    "--ref" => RefSelector::Generic(value),
                    "--branch" => RefSelector::Branch(value),
                    "--tag" => RefSelector::Tag(value),
                    "--release" => {
                        if value == "latest" {
                            RefSelector::Release(None)
                        } else {
                            RefSelector::Release(Some(value))
                        }
                    }
                    "--commit" => RefSelector::Commit(value),
                    _ => unreachable!(),
                };
            }
            "--out" => {
                let value = take_arg_value(rest, &mut i, "--out", usage)?;
                if out_dir.is_some() {
                    return Err("duplicate --out option".to_string());
                }
                out_dir = Some(value);
            }
            "--cache-dir" => {
                let value = take_arg_value(rest, &mut i, "--cache-dir", usage)?;
                if cache_dir.is_some() {
                    return Err("duplicate --cache-dir option".to_string());
                }
                cache_dir = Some(value);
            }
            "--token" => {
                token = Some(take_arg_value(rest, &mut i, "--token", usage)?);
            }
            "--max-download-mb" => {
                let value = take_arg_value(rest, &mut i, "--max-download-mb", usage)?;
                max_download_mb = value
                    .parse::<u64>()
                    .map_err(|_| format!("invalid --max-download-mb value: {value}"))?;
                if max_download_mb == 0 {
                    return Err("--max-download-mb must be > 0".to_string());
                }
            }
            _ if arg.starts_with("--") => {
                return Err(format!("unknown option: {arg}\n{usage}"));
            }
            _ if repo_spec.is_none() => {
                repo_spec = Some(arg.to_string());
                i += 1;
            }
            _ if positional_ref.is_none() => {
                positional_ref = Some(arg.to_string());
                i += 1;
            }
            _ => return Err(usage.to_string()),
        }
    }

    let repo_spec = repo_spec.ok_or_else(|| usage.to_string())?;
    let (owner, repo) = parse_repo_spec(&repo_spec)?;
    if let Some(value) = positional_ref {
        if selector.is_set() {
            return Err(format!(
                "ref provided both positionally and via flag\n{usage}"
            ));
        }
        selector = RefSelector::Generic(value);
    }

    let cache_dir = cache_dir
        .or_else(|| {
            std::env::var("GRAPHIFY_GITHUB_CACHE")
                .ok()
                .filter(|v| !v.is_empty())
        })
        .unwrap_or_else(|| crate::config::get().github_cache_dir.clone());
    let token = token
        .or_else(|| std::env::var("GITHUB_TOKEN").ok().filter(|v| !v.is_empty()))
        .or_else(|| std::env::var("GH_TOKEN").ok().filter(|v| !v.is_empty()));

    Ok(BuildGithubArgs {
        owner,
        repo,
        selector,
        out_dir: out_dir.unwrap_or_else(|| "graphify-out".to_string()),
        cache_dir,
        token,
        max_download_mb,
    })
}

// ---------------------------------------------------------------------------
// Repo spec / URL helpers
// ---------------------------------------------------------------------------

fn parse_repo_spec(input: &str) -> Result<(String, String), String> {
    let mut spec = input.trim();
    if spec.is_empty() {
        return Err("empty repository specification".to_string());
    }
    for prefix in [
        "https://github.com/",
        "http://github.com/",
        "github.com/",
        "git@github.com:",
    ] {
        if let Some(rest) = spec.strip_prefix(prefix) {
            spec = rest;
            break;
        }
    }
    let spec = spec.trim_end_matches('/');
    let spec = spec.strip_suffix(".git").unwrap_or(spec);
    let mut parts = spec.split('/');
    let owner = parts.next().unwrap_or("");
    let repo = parts.next().unwrap_or("");
    if owner.is_empty() || repo.is_empty() || parts.next().is_some() {
        return Err(format!(
            "invalid repository '{input}'; expected owner/repo or a GitHub URL"
        ));
    }
    if !valid_github_name(owner) || !valid_github_name(repo) {
        return Err(format!("invalid repository name in '{input}'"));
    }
    Ok((owner.to_string(), repo.to_string()))
}

fn valid_github_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 100
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

fn percent_encode_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn is_full_sha(value: &str) -> bool {
    value.len() == 40 && value.chars().all(|c| c.is_ascii_hexdigit())
}

fn api_base() -> String {
    let raw = std::env::var("GRAPHIFY_GITHUB_API")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| crate::config::get().github_api_url.clone());
    let raw = if raw.trim().is_empty() {
        DEFAULT_API_URL.to_string()
    } else {
        raw
    };
    raw.trim_end_matches('/').to_string()
}

// ---------------------------------------------------------------------------
// GitHub API via curl (keeps the CLI free of TLS crate dependencies)
// ---------------------------------------------------------------------------

fn curl_command() -> Command {
    Command::new("curl")
}

fn spawn_error(context: &str, err: std::io::Error) -> String {
    if err.kind() == std::io::ErrorKind::NotFound {
        format!("{context} failed: required executable not found (is curl installed?)")
    } else {
        format!("{context} failed: {err}")
    }
}

fn api_get_request(path: &str, token: Option<&str>) -> Result<Value, String> {
    let url = format!("{}/{}", api_base(), path.trim_start_matches('/'));
    let mut cmd = curl_command();
    cmd.args([
        "-sS",
        "-L",
        "--connect-timeout",
        "15",
        "--max-time",
        "60",
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        "X-GitHub-Api-Version: 2022-11-28",
        "-H",
        "User-Agent: graphify-rs",
    ]);
    if let Some(token) = token {
        cmd.args(["-H", &format!("Authorization: Bearer {token}")]);
    }
    cmd.args(["-w", "\n%{http_code}", &url]);
    let output = cmd
        .output()
        .map_err(|e| spawn_error("GitHub API request", e))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let (body, status) = stdout
        .rsplit_once('\n')
        .map(|(body, status)| (body, status.trim()))
        .ok_or_else(|| "GitHub API returned an unexpected response".to_string())?;
    let status_code = status
        .parse::<u16>()
        .map_err(|_| format!("GitHub API returned invalid status: {status}"))?;
    if !(200..300).contains(&status_code) {
        let detail = extract_api_error(body);
        return Err(format!(
            "GitHub API {} for {}: {}",
            status_code, url, detail
        ));
    }
    serde_json::from_str(body)
        .map_err(|e| format!("failed to parse GitHub API response for {url}: {e}"))
}

fn api_get_json(
    owner: &str,
    repo: &str,
    suffix: &str,
    token: Option<&str>,
) -> Result<Value, String> {
    let path = if suffix.is_empty() {
        format!("repos/{owner}/{repo}")
    } else {
        format!("repos/{owner}/{repo}/{suffix}")
    };
    api_get_request(&path, token)
}

fn extract_api_error(body: &str) -> String {
    if let Ok(value) = serde_json::from_str::<Value>(body) {
        if let Some(message) = value.get("message").and_then(Value::as_str) {
            return message.to_string();
        }
    }
    let trimmed = body.trim();
    if trimmed.is_empty() {
        "empty response".to_string()
    } else {
        trimmed.chars().take(300).collect()
    }
}

fn download_file(
    owner: &str,
    repo: &str,
    sha: &str,
    token: Option<&str>,
    dest: &Path,
    max_download_mb: u64,
) -> Result<(), String> {
    let url = format!("{}/repos/{owner}/{repo}/tarball/{sha}", api_base());
    let max_bytes = max_download_mb.saturating_mul(1024 * 1024);
    let mut cmd = curl_command();
    cmd.args([
        "-fsSL",
        "--connect-timeout",
        "15",
        "--max-time",
        "1800",
        "--max-filesize",
        &max_bytes.to_string(),
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        "User-Agent: graphify-rs",
    ]);
    if let Some(token) = token {
        cmd.args([
            "-H",
            &format!("Authorization: Bearer {token}"),
            "--location-trusted",
        ]);
    }
    cmd.args(["-o", &dest.to_string_lossy(), &url]);
    let output = cmd
        .output()
        .map_err(|e| spawn_error("GitHub tarball download", e))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "failed to download tarball for {owner}/{repo}@{sha}: {}",
            stderr.trim()
        ));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Ref resolution
// ---------------------------------------------------------------------------

struct ResolvedRef {
    sha: String,
    label: String,
    kind: &'static str,
}

fn commit_sha_from_value(value: &Value, context: &str) -> Result<String, String> {
    let sha = value
        .get("sha")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("GitHub response missing commit sha for {context}"))?;
    validate_sha(sha)?;
    Ok(sha.to_string())
}

fn validate_sha(sha: &str) -> Result<(), String> {
    if is_full_sha(sha) {
        Ok(())
    } else {
        Err(format!("invalid commit SHA returned by GitHub: '{sha}'"))
    }
}

fn resolve_commit_ref(
    owner: &str,
    repo: &str,
    reference: &str,
    token: Option<&str>,
) -> Result<String, String> {
    if is_full_sha(reference) {
        return Ok(reference.to_ascii_lowercase());
    }
    let encoded = percent_encode_component(reference);
    let value = api_get_json(owner, repo, &format!("commits/{encoded}"), token)?;
    commit_sha_from_value(&value, reference)
}

fn resolve_release_tag(
    owner: &str,
    repo: &str,
    tag: Option<&str>,
    token: Option<&str>,
) -> Result<String, String> {
    let value = match tag {
        None => api_get_json(owner, repo, "releases/latest", token)?,
        Some(tag) => {
            let encoded = percent_encode_component(tag);
            api_get_json(owner, repo, &format!("releases/tags/{encoded}"), token)?
        }
    };
    value
        .get("tag_name")
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| "GitHub release response missing tag_name".to_string())
}

fn resolve_ref(
    owner: &str,
    repo: &str,
    selector: &RefSelector,
    token: Option<&str>,
) -> Result<ResolvedRef, String> {
    match selector {
        RefSelector::Default => {
            let repo_value = api_get_json(owner, repo, "", token)?;
            let branch = repo_value
                .get("default_branch")
                .and_then(Value::as_str)
                .ok_or_else(|| format!("could not determine default branch for {owner}/{repo}"))?;
            let sha = resolve_commit_ref(owner, repo, branch, token)?;
            Ok(ResolvedRef {
                sha,
                label: branch.to_string(),
                kind: "branch",
            })
        }
        RefSelector::Branch(name) => Ok(ResolvedRef {
            sha: resolve_commit_ref(owner, repo, name, token)?,
            label: name.clone(),
            kind: "branch",
        }),
        RefSelector::Tag(name) => Ok(ResolvedRef {
            sha: resolve_commit_ref(owner, repo, name, token)?,
            label: name.clone(),
            kind: "tag",
        }),
        RefSelector::Commit(sha) => Ok(ResolvedRef {
            sha: resolve_commit_ref(owner, repo, sha, token)?,
            label: sha.clone(),
            kind: "commit",
        }),
        RefSelector::Release(tag) => {
            let release_tag = resolve_release_tag(owner, repo, tag.as_deref(), token)?;
            let sha = resolve_commit_ref(owner, repo, &release_tag, token)?;
            Ok(ResolvedRef {
                sha,
                label: release_tag,
                kind: "release",
            })
        }
        RefSelector::Generic(reference) => {
            let sha = resolve_commit_ref(owner, repo, reference, token)?;
            Ok(ResolvedRef {
                sha,
                label: reference.clone(),
                kind: "ref",
            })
        }
    }
}

// ---------------------------------------------------------------------------
// Download / extract / cache
// ---------------------------------------------------------------------------

fn unique_temp_dir(prefix: &str) -> Result<PathBuf, String> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("{prefix}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir)
        .map_err(|e| format!("failed to create temp dir {}: {e}", dir.display()))?;
    Ok(dir)
}

fn extract_tarball(tar_path: &Path, extract_dir: &Path) -> Result<PathBuf, String> {
    let output = Command::new("tar")
        .args(["-xzf"])
        .arg(tar_path)
        .arg("-C")
        .arg(extract_dir)
        .output()
        .map_err(|e| spawn_error("tar extraction", e))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("failed to extract tarball: {}", stderr.trim()));
    }

    let entries: Vec<PathBuf> = fs::read_dir(extract_dir)
        .map_err(|e| {
            format!(
                "failed to read extraction dir {}: {e}",
                extract_dir.display()
            )
        })?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("failed to read extraction dir: {e}"))?
        .into_iter()
        .map(|entry| entry.path())
        .collect();
    if entries.len() == 1 && entries[0].is_dir() {
        return Ok(entries[0].clone());
    }
    if entries.is_empty() {
        return Err("downloaded tarball extracted no files".to_string());
    }
    Ok(extract_dir.to_path_buf())
}

fn snapshot_dir(cache_root: &Path, owner: &str, repo: &str, sha: &str) -> PathBuf {
    cache_root.join(owner).join(repo).join(sha)
}

fn copy_cached_outputs(snapshot: &Path, out_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(out_dir)
        .map_err(|e| format!("failed to create {}: {e}", out_dir.display()))?;
    for name in CACHE_FILES {
        let src = snapshot.join(name);
        if src.is_file() {
            let dest = out_dir.join(name);
            fs::copy(&src, &dest).map_err(|e| {
                format!(
                    "failed to copy {} to {}: {e}",
                    src.display(),
                    dest.display()
                )
            })?;
        }
    }
    Ok(())
}

fn write_metadata(
    snapshot: &Path,
    owner: &str,
    repo: &str,
    resolved: &ResolvedRef,
) -> Result<(), String> {
    let generated_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let metadata = json!({
        "repository": format!("{owner}/{repo}"),
        "ref": resolved.label,
        "ref_kind": resolved.kind,
        "commit": resolved.sha,
        "generated_at_unix": generated_at,
        "format": 1,
    });
    let path = snapshot.join("metadata.json");
    let text = serde_json::to_string_pretty(&metadata)
        .map_err(|e| format!("failed to serialize metadata: {e}"))?;
    fs::write(&path, text).map_err(|e| format!("failed to write {}: {e}", path.display()))
}

pub(crate) fn cmd_build_github(rest: &[String]) -> Result<(), String> {
    let args = parse_build_github_args(rest)?;
    let token = args.token.as_deref();

    let resolved = resolve_ref(&args.owner, &args.repo, &args.selector, token)?;
    let cache_root = PathBuf::from(&args.cache_dir);
    let snapshot = snapshot_dir(&cache_root, &args.owner, &args.repo, &resolved.sha);
    let out_dir = PathBuf::from(&args.out_dir);
    let cache_ready =
        snapshot.join("graph.bin").is_file() && snapshot.join("metadata.json").is_file();

    if cache_ready {
        copy_cached_outputs(&snapshot, &out_dir)?;
        println!(
            "Graphify GitHub build complete (cache hit)\n\
             ==========================================\n\
             Repository: {}/{}@{}\n\
             Commit:     {}\n\
             Snapshot:   {}\n\
             Output:     {}\n\
             Nodes/Edges: see GRAPH_REPORT.md in the output directory",
            args.owner,
            args.repo,
            resolved.label,
            resolved.sha,
            snapshot.display(),
            out_dir.display()
        );
        return Ok(());
    }

    let work = unique_temp_dir("graphify-github")?;
    let result = (|| -> Result<(), String> {
        let tar_path = work.join("snapshot.tar.gz");
        let extract_dir = work.join("extract");
        fs::create_dir_all(&extract_dir)
            .map_err(|e| format!("failed to create {}: {e}", extract_dir.display()))?;

        println!(
            "Resolved {}/{}@{} ({}) -> {}",
            args.owner, args.repo, resolved.label, resolved.kind, resolved.sha
        );
        println!("Downloading tarball...");
        download_file(
            &args.owner,
            &args.repo,
            &resolved.sha,
            token,
            &tar_path,
            args.max_download_mb,
        )?;
        println!("Extracting...");
        let repo_root = extract_tarball(&tar_path, &extract_dir)?;

        fs::create_dir_all(&snapshot)
            .map_err(|e| format!("failed to create snapshot dir {}: {e}", snapshot.display()))?;
        let repo_name = format!("{}/{}@{}", args.owner, args.repo, resolved.label);
        println!("Building graph for {}...", repo_name);
        super::build_named(
            &repo_root.to_string_lossy(),
            &snapshot.to_string_lossy(),
            Some(&repo_name),
            false,
        )?;
        write_metadata(&snapshot, &args.owner, &args.repo, &resolved)?;
        copy_cached_outputs(&snapshot, &out_dir)?;
        Ok(())
    })();

    let _ = fs::remove_dir_all(&work);
    result?;

    println!(
        "Graphify GitHub build complete\n\
         ===============================\n\
         Repository: {}/{}@{}\n\
         Commit:     {}\n\
         Snapshot:   {}\n\
         Output:     {}",
        args.owner,
        args.repo,
        resolved.label,
        resolved.sha,
        snapshot.display(),
        out_dir.display()
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// github-refs: list branches, tags, releases, and/or commits for a repo
// ---------------------------------------------------------------------------

struct RefsArgs {
    owner: String,
    repo: String,
    kind: String,
    limit: usize,
    json: bool,
    token: Option<String>,
}

fn refs_usage() -> &'static str {
    "usage: gfy github-refs <owner/repo|github-url>\n\
       [--kind branches|tags|releases|commits|all] [--limit N] [--json] [--token <token>]"
}

fn parse_refs_args(rest: &[String]) -> Result<RefsArgs, String> {
    let usage = refs_usage();
    let mut repo_spec: Option<String> = None;
    let mut kind = "all".to_string();
    let mut limit: usize = 20;
    let mut json = false;
    let mut token: Option<String> = None;
    let mut i = 0;
    while i < rest.len() {
        let arg = rest[i].as_str();
        match arg {
            "--kind" => {
                if i + 1 >= rest.len() {
                    return Err(format!("missing value for --kind\n{usage}"));
                }
                kind = rest[i + 1].to_ascii_lowercase();
                i += 2;
            }
            "--limit" => {
                if i + 1 >= rest.len() {
                    return Err(format!("missing value for --limit\n{usage}"));
                }
                limit = rest[i + 1]
                    .parse::<usize>()
                    .map_err(|_| format!("invalid --limit value: {}", rest[i + 1]))?;
                if limit == 0 || limit > 100 {
                    return Err("--limit must be between 1 and 100".to_string());
                }
                i += 2;
            }
            "--json" => {
                json = true;
                i += 1;
            }
            "--token" => {
                if i + 1 >= rest.len() {
                    return Err(format!("missing value for --token\n{usage}"));
                }
                token = Some(rest[i + 1].clone());
                i += 2;
            }
            _ if arg.starts_with("--") => {
                return Err(format!("unknown option: {arg}\n{usage}"));
            }
            _ if repo_spec.is_none() => {
                repo_spec = Some(arg.to_string());
                i += 1;
            }
            _ => return Err(usage.to_string()),
        }
    }
    let repo_spec = repo_spec.ok_or_else(|| usage.to_string())?;
    let (owner, repo) = parse_repo_spec(&repo_spec)?;
    if !matches!(
        kind.as_str(),
        "all" | "branches" | "tags" | "releases" | "commits"
    ) {
        return Err(format!("invalid --kind '{kind}'\n{usage}"));
    }
    let token = token
        .or_else(|| std::env::var("GITHUB_TOKEN").ok().filter(|v| !v.is_empty()))
        .or_else(|| std::env::var("GH_TOKEN").ok().filter(|v| !v.is_empty()));
    Ok(RefsArgs {
        owner,
        repo,
        kind,
        limit,
        json,
        token,
    })
}

fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or("").trim()
}

fn collect_refs(
    owner: &str,
    repo: &str,
    kind: &str,
    limit: usize,
    token: Option<&str>,
) -> Result<Vec<Value>, String> {
    let mut items = Vec::new();
    let kinds: Vec<&str> = if kind == "all" {
        vec!["branches", "tags", "releases", "commits"]
    } else {
        vec![kind]
    };
    for kind in kinds {
        let value = api_get_json(owner, repo, &format!("{kind}?per_page={limit}"), token)?;
        let array = value
            .as_array()
            .ok_or_else(|| format!("GitHub {kind} response was not an array"))?;
        for item in array {
            match kind {
                "branches" => {
                    items.push(json!({
                        "kind": "branch",
                        "name": item.get("name").and_then(Value::as_str).unwrap_or(""),
                        "sha": item.pointer("/commit/sha").and_then(Value::as_str).unwrap_or(""),
                    }));
                }
                "tags" => {
                    items.push(json!({
                        "kind": "tag",
                        "name": item.get("name").and_then(Value::as_str).unwrap_or(""),
                        "sha": item.pointer("/commit/sha").and_then(Value::as_str).unwrap_or(""),
                    }));
                }
                "releases" => {
                    items.push(json!({
                        "kind": "release",
                        "name": item.get("tag_name").and_then(Value::as_str).unwrap_or(""),
                        "title": item.get("name").and_then(Value::as_str).unwrap_or(""),
                        "published_at": item.get("published_at").and_then(Value::as_str).unwrap_or(""),
                        "prerelease": item.get("prerelease").and_then(Value::as_bool).unwrap_or(false),
                    }));
                }
                "commits" => {
                    items.push(json!({
                        "kind": "commit",
                        "name": first_line(item.pointer("/commit/message").and_then(Value::as_str).unwrap_or("")),
                        "sha": item.get("sha").and_then(Value::as_str).unwrap_or(""),
                    }));
                }
                _ => unreachable!(),
            }
        }
    }
    Ok(items)
}

pub(crate) fn cmd_github_refs(rest: &[String]) -> Result<(), String> {
    let args = parse_refs_args(rest)?;
    let items = collect_refs(
        &args.owner,
        &args.repo,
        &args.kind,
        args.limit,
        args.token.as_deref(),
    )?;
    if args.json {
        let text = serde_json::to_string_pretty(&items)
            .map_err(|e| format!("failed to serialize refs: {e}"))?;
        println!("{text}");
    } else {
        for item in &items {
            let kind = item.get("kind").and_then(Value::as_str).unwrap_or("");
            let name = item.get("name").and_then(Value::as_str).unwrap_or("");
            let sha = item.get("sha").and_then(Value::as_str).unwrap_or("-");
            if kind == "commit" {
                println!("{kind}\t{sha}\t{name}");
            } else {
                println!("{kind}\t{name}\t{sha}");
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// SHA-256 helpers (kept dependency-free, matching the curl/tar external tools)
// ---------------------------------------------------------------------------

fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, word) in w.iter_mut().take(16).enumerate() {
            let base = i * 4;
            *word = u32::from_be_bytes([
                chunk[base],
                chunk[base + 1],
                chunk[base + 2],
                chunk[base + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut out = String::with_capacity(64);
    for word in h {
        out.push_str(&format!("{word:08x}"));
    }
    out
}

fn parse_sha256sums(text: &str) -> BTreeMap<String, String> {
    let mut sums = BTreeMap::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((digest, rest)) = line.split_once(|c: char| c.is_whitespace()) else {
            continue;
        };
        if digest.len() != 64 || !digest.chars().all(|c| c.is_ascii_hexdigit()) {
            continue;
        }
        let filename = rest
            .trim_start()
            .trim_start_matches('*')
            .trim()
            .trim_start_matches("./");
        if filename.is_empty() {
            continue;
        }
        sums.insert(filename.to_string(), digest.to_ascii_lowercase());
    }
    sums
}

fn verify_sha256sum(text: &str, filename: &str, bytes: &[u8]) -> Result<(), String> {
    let sums = parse_sha256sums(text);
    let key = filename.trim_start_matches("./");
    let expected = sums
        .get(key)
        .ok_or_else(|| format!("SHA256SUMS does not contain an entry for {filename}"))?;
    let actual = sha256_hex(bytes);
    if actual.eq_ignore_ascii_case(expected) {
        Ok(())
    } else {
        Err(format!(
            "SHA256 mismatch for {filename}: expected {expected}, got {actual}"
        ))
    }
}

// ---------------------------------------------------------------------------
// Release asset fetching: `fetch-github`
// ---------------------------------------------------------------------------

fn find_release_asset(release: &Value, name: &str) -> Option<String> {
    release
        .get("assets")?
        .as_array()?
        .iter()
        .find(|asset| asset.get("name").and_then(Value::as_str) == Some(name))
        .and_then(|asset| {
            asset
                .get("browser_download_url")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
}

fn download_url(
    url: &str,
    dest: &Path,
    token: Option<&str>,
    max_download_mb: u64,
) -> Result<(), String> {
    let max_bytes = max_download_mb.saturating_mul(1024 * 1024);
    let mut cmd = curl_command();
    cmd.args([
        "-fsSL",
        "--connect-timeout",
        "15",
        "--max-time",
        "1800",
        "--max-filesize",
        &max_bytes.to_string(),
        "-H",
        "User-Agent: graphify-rs",
    ]);
    if let Some(token) = token {
        cmd.args([
            "-H",
            &format!("Authorization: Bearer {token}"),
            "--location-trusted",
        ]);
    }
    cmd.args(["-o", &dest.to_string_lossy(), url]);
    let output = cmd
        .output()
        .map_err(|e| spawn_error("GitHub asset download", e))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("failed to download {url}: {}", stderr.trim()));
    }
    Ok(())
}

fn decompress_gzip(src: &Path, dest: &Path) -> Result<(), String> {
    let output = Command::new("gzip")
        .args(["-dc"])
        .arg(src)
        .output()
        .map_err(|e| spawn_error("gzip decompression", e))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "failed to decompress {}: {}",
            src.display(),
            stderr.trim()
        ));
    }
    fs::write(dest, &output.stdout).map_err(|e| format!("failed to write {}: {e}", dest.display()))
}

fn fetch_release_graph(
    owner: &str,
    repo: &str,
    release_tag: Option<&str>,
    out_dir: &Path,
    token: Option<&str>,
    max_download_mb: u64,
) -> Result<PathBuf, String> {
    let release = match release_tag {
        None => api_get_json(owner, repo, "releases/latest", token)?,
        Some(tag) => {
            let encoded = percent_encode_component(tag);
            api_get_json(owner, repo, &format!("releases/tags/{encoded}"), token)?
        }
    };
    let (asset_name, asset_url) = if let Some(url) = find_release_asset(&release, "graph.bin") {
        ("graph.bin", url)
    } else if let Some(url) = find_release_asset(&release, "graph.bin.gz") {
        ("graph.bin.gz", url)
    } else {
        return Err(format!(
            "release for {owner}/{repo} has no graph.bin or graph.bin.gz asset"
        ));
    };
    let checksum_url = find_release_asset(&release, "SHA256SUMS");
    let work = unique_temp_dir("graphify-fetch")?;
    let result = (|| -> Result<PathBuf, String> {
        let asset_path = work.join(asset_name);
        download_url(&asset_url, &asset_path, token, max_download_mb)?;
        let graph_source = if asset_name == "graph.bin.gz" {
            let decompressed = work.join("graph.bin");
            decompress_gzip(&asset_path, &decompressed)?;
            decompressed
        } else {
            asset_path.clone()
        };

        if let Some(url) = checksum_url {
            let sums_path = work.join("SHA256SUMS");
            download_url(&url, &sums_path, token, max_download_mb)?;
            let sums_text = fs::read_to_string(&sums_path)
                .map_err(|e| format!("failed to read {}: {e}", sums_path.display()))?;
            let sums = parse_sha256sums(&sums_text);
            if sums.contains_key(asset_name) {
                let bytes = fs::read(&asset_path)
                    .map_err(|e| format!("failed to read {}: {e}", asset_path.display()))?;
                verify_sha256sum(&sums_text, asset_name, &bytes)?;
            } else if asset_name == "graph.bin.gz" && sums.contains_key("graph.bin") {
                let bytes = fs::read(&graph_source)
                    .map_err(|e| format!("failed to read {}: {e}", graph_source.display()))?;
                verify_sha256sum(&sums_text, "graph.bin", &bytes)?;
            } else {
                return Err(format!(
                    "SHA256SUMS does not contain an entry for {asset_name}"
                ));
            }
        }

        fs::create_dir_all(out_dir)
            .map_err(|e| format!("failed to create {}: {e}", out_dir.display()))?;
        let dest = out_dir.join("graph.bin");
        fs::copy(&graph_source, &dest).map_err(|e| {
            format!(
                "failed to write {} from {}: {e}",
                dest.display(),
                graph_source.display()
            )
        })?;
        Ok(dest)
    })();
    let _ = fs::remove_dir_all(&work);
    result
}

struct FetchGithubArgs {
    owner: String,
    repo: String,
    release: Option<String>,
    out_dir: String,
    fallback: bool,
    token: Option<String>,
    max_download_mb: u64,
}

fn fetch_github_usage() -> &'static str {
    "usage: gfy fetch-github <owner/repo|github-url> [--release <tag|latest>]\n\
       [--out <dir>] [--fallback] [--token <token>]"
}

fn parse_fetch_github_args(rest: &[String]) -> Result<FetchGithubArgs, String> {
    let usage = fetch_github_usage();
    let mut repo_spec: Option<String> = None;
    let mut release: Option<String> = None;
    let mut release_set = false;
    let mut out_dir: Option<String> = None;
    let mut fallback = false;
    let mut token: Option<String> = None;
    let mut max_download_mb: u64 = crate::config::get().github_max_download_mb;
    let mut i = 0;
    while i < rest.len() {
        let arg = rest[i].as_str();
        match arg {
            "--release" => {
                let value = take_arg_value(rest, &mut i, arg, usage)?;
                if release_set {
                    return Err(format!("duplicate --release option\n{usage}"));
                }
                release_set = true;
                release = if value == "latest" { None } else { Some(value) };
            }
            "--out" => {
                let value = take_arg_value(rest, &mut i, "--out", usage)?;
                if out_dir.is_some() {
                    return Err("duplicate --out option".to_string());
                }
                out_dir = Some(value);
            }
            "--fallback" => {
                fallback = true;
                i += 1;
            }
            "--token" => {
                token = Some(take_arg_value(rest, &mut i, "--token", usage)?);
            }
            "--max-download-mb" => {
                let value = take_arg_value(rest, &mut i, "--max-download-mb", usage)?;
                max_download_mb = value
                    .parse::<u64>()
                    .map_err(|_| format!("invalid --max-download-mb value: {value}"))?;
                if max_download_mb == 0 {
                    return Err("--max-download-mb must be > 0".to_string());
                }
            }
            _ if arg.starts_with("--") => {
                return Err(format!("unknown option: {arg}\n{usage}"));
            }
            _ if repo_spec.is_none() => {
                repo_spec = Some(arg.to_string());
                i += 1;
            }
            _ => return Err(usage.to_string()),
        }
    }
    let repo_spec = repo_spec.ok_or_else(|| usage.to_string())?;
    let (owner, repo) = parse_repo_spec(&repo_spec)?;
    let out_dir = out_dir.unwrap_or_else(|| crate::config::get().build_out_dir.clone());
    let token = token
        .or_else(|| std::env::var("GITHUB_TOKEN").ok().filter(|v| !v.is_empty()))
        .or_else(|| std::env::var("GH_TOKEN").ok().filter(|v| !v.is_empty()));
    Ok(FetchGithubArgs {
        owner,
        repo,
        release,
        out_dir,
        fallback,
        token,
        max_download_mb,
    })
}

pub(crate) fn cmd_fetch_github(rest: &[String]) -> Result<(), String> {
    let args = parse_fetch_github_args(rest)?;
    let out_dir = PathBuf::from(&args.out_dir);
    match fetch_release_graph(
        &args.owner,
        &args.repo,
        args.release.as_deref(),
        &out_dir,
        args.token.as_deref(),
        args.max_download_mb,
    ) {
        Ok(path) => {
            println!(
                "Fetched release graph for {}/{} -> {}",
                args.owner,
                args.repo,
                path.display()
            );
            Ok(())
        }
        Err(err) if args.fallback => {
            eprintln!(
                "fetch-github failed: {err}\nfalling back to build-github for {}/{}",
                args.owner, args.repo
            );
            let mut build_args = vec![
                format!("{}/{}", args.owner, args.repo),
                "--release".to_string(),
                args.release.clone().unwrap_or_else(|| "latest".to_string()),
                "--out".to_string(),
                args.out_dir.clone(),
            ];
            if let Some(token) = args.token {
                build_args.push("--token".to_string());
                build_args.push(token);
            }
            cmd_build_github(&build_args)
        }
        Err(err) => Err(err),
    }
}

// ---------------------------------------------------------------------------
// Reproducibility verification: `verify`
// ---------------------------------------------------------------------------

struct VerifyArgs {
    owner: String,
    repo: String,
    commit: String,
    graph: String,
    token: Option<String>,
}

fn verify_usage() -> &'static str {
    "usage: gfy verify <owner/repo|github-url> --commit <sha> --graph <pulled.bin> [--token <token>]"
}

fn validate_commit_sha(value: &str) -> Result<String, String> {
    if is_full_sha(value) {
        Ok(value.to_ascii_lowercase())
    } else {
        Err(format!(
            "invalid --commit SHA '{value}': expected 40 hex characters"
        ))
    }
}

fn parse_verify_args(rest: &[String]) -> Result<VerifyArgs, String> {
    let usage = verify_usage();
    let mut repo_spec: Option<String> = None;
    let mut commit: Option<String> = None;
    let mut graph: Option<String> = None;
    let mut token: Option<String> = None;
    let mut i = 0;
    while i < rest.len() {
        let arg = rest[i].as_str();
        match arg {
            "--commit" => {
                let value = take_arg_value(rest, &mut i, "--commit", usage)?;
                if commit.is_some() {
                    return Err("duplicate --commit option".to_string());
                }
                commit = Some(value);
            }
            "--graph" => {
                let value = take_arg_value(rest, &mut i, "--graph", usage)?;
                if graph.is_some() {
                    return Err("duplicate --graph option".to_string());
                }
                graph = Some(value);
            }
            "--token" => {
                token = Some(take_arg_value(rest, &mut i, "--token", usage)?);
            }
            _ if arg.starts_with("--") => {
                return Err(format!("unknown option: {arg}\n{usage}"));
            }
            _ if repo_spec.is_none() => {
                repo_spec = Some(arg.to_string());
                i += 1;
            }
            _ => return Err(usage.to_string()),
        }
    }
    let repo_spec = repo_spec.ok_or_else(|| usage.to_string())?;
    let (owner, repo) = parse_repo_spec(&repo_spec)?;
    let commit = commit.ok_or_else(|| format!("missing required --commit\n{usage}"))?;
    let commit = validate_commit_sha(&commit)?;
    let graph = graph.ok_or_else(|| format!("missing required --graph\n{usage}"))?;
    let token = token
        .or_else(|| std::env::var("GITHUB_TOKEN").ok().filter(|v| !v.is_empty()))
        .or_else(|| std::env::var("GH_TOKEN").ok().filter(|v| !v.is_empty()));
    Ok(VerifyArgs {
        owner,
        repo,
        commit,
        graph,
        token,
    })
}

fn compare_graph_bytes(expected: &[u8], actual: &[u8]) -> Result<(), String> {
    if expected == actual {
        return Ok(());
    }
    let expected_hash = sha256_hex(expected);
    let actual_hash = sha256_hex(actual);
    let min_len = expected.len().min(actual.len());
    let offset = (0..min_len)
        .find(|&i| expected[i] != actual[i])
        .unwrap_or(min_len);
    let detail = if offset < expected.len() && offset < actual.len() {
        format!(
            "first difference at byte {offset} (pulled=0x{:02x}, rebuilt=0x{:02x})",
            expected[offset], actual[offset]
        )
    } else {
        format!(
            "length differs at byte {offset} (pulled={} bytes, rebuilt={} bytes)",
            expected.len(),
            actual.len()
        )
    };
    Err(format!(
        "graph mismatch: pulled sha256={expected_hash}, rebuilt sha256={actual_hash}; {detail}"
    ))
}

pub(crate) fn cmd_verify(rest: &[String]) -> Result<(), String> {
    let args = parse_verify_args(rest)?;
    let expected =
        fs::read(&args.graph).map_err(|e| format!("failed to read {}: {e}", args.graph))?;
    let work = unique_temp_dir("graphify-verify")?;
    let out_dir = work.join("out");
    let result = (|| -> Result<(), String> {
        let mut build_args = vec![
            format!("{}/{}", args.owner, args.repo),
            "--commit".to_string(),
            args.commit.clone(),
            "--out".to_string(),
            out_dir.to_string_lossy().to_string(),
        ];
        if let Some(token) = &args.token {
            build_args.push("--token".to_string());
            build_args.push(token.clone());
        }
        cmd_build_github(&build_args)?;
        let generated = out_dir.join("graph.bin");
        let actual = fs::read(&generated)
            .map_err(|e| format!("failed to read {}: {e}", generated.display()))?;
        compare_graph_bytes(&expected, &actual)?;
        println!(
            "verify ok: {}/{}@{} sha256={} ({} bytes)",
            args.owner,
            args.repo,
            args.commit,
            sha256_hex(&expected),
            expected.len()
        );
        Ok(())
    })();
    let _ = fs::remove_dir_all(&work);
    result
}

// ---------------------------------------------------------------------------
// Dependency traversal: `traverse`
// ---------------------------------------------------------------------------

struct TraverseArgs {
    owner: String,
    repo: String,
    depth: usize,
    out_dir: String,
    token: Option<String>,
    max_download_mb: u64,
}

fn traverse_usage() -> &'static str {
    "usage: gfy traverse <owner/repo|github-url> [--depth N] [--out <out_dir>] [--token <token>]"
}

fn parse_traverse_args(rest: &[String]) -> Result<TraverseArgs, String> {
    let usage = traverse_usage();
    let mut repo_spec: Option<String> = None;
    let mut depth: usize = 1;
    let mut depth_set = false;
    let mut out_dir: Option<String> = None;
    let mut token: Option<String> = None;
    let mut max_download_mb: u64 = crate::config::get().github_max_download_mb;
    let mut i = 0;
    while i < rest.len() {
        let arg = rest[i].as_str();
        match arg {
            "--depth" => {
                let value = take_arg_value(rest, &mut i, "--depth", usage)?;
                if depth_set {
                    return Err("duplicate --depth option".to_string());
                }
                depth_set = true;
                depth = value
                    .parse::<usize>()
                    .map_err(|_| format!("invalid --depth value: {value}"))?;
            }
            "--out" => {
                let value = take_arg_value(rest, &mut i, "--out", usage)?;
                if out_dir.is_some() {
                    return Err("duplicate --out option".to_string());
                }
                out_dir = Some(value);
            }
            "--token" => {
                token = Some(take_arg_value(rest, &mut i, "--token", usage)?);
            }
            "--max-download-mb" => {
                let value = take_arg_value(rest, &mut i, "--max-download-mb", usage)?;
                max_download_mb = value
                    .parse::<u64>()
                    .map_err(|_| format!("invalid --max-download-mb value: {value}"))?;
                if max_download_mb == 0 {
                    return Err("--max-download-mb must be > 0".to_string());
                }
            }
            _ if arg.starts_with("--") => {
                return Err(format!("unknown option: {arg}\n{usage}"));
            }
            _ if repo_spec.is_none() => {
                repo_spec = Some(arg.to_string());
                i += 1;
            }
            _ => return Err(usage.to_string()),
        }
    }
    let repo_spec = repo_spec.ok_or_else(|| usage.to_string())?;
    let (owner, repo) = parse_repo_spec(&repo_spec)?;
    let out_dir = out_dir.unwrap_or_else(|| crate::config::get().build_out_dir.clone());
    let token = token
        .or_else(|| std::env::var("GITHUB_TOKEN").ok().filter(|v| !v.is_empty()))
        .or_else(|| std::env::var("GH_TOKEN").ok().filter(|v| !v.is_empty()));
    Ok(TraverseArgs {
        owner,
        repo,
        depth,
        out_dir,
        token,
        max_download_mb,
    })
}

fn base64_decode(input: &str) -> Result<String, String> {
    let bytes: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let mut out = Vec::with_capacity(bytes.len() * 3 / 4);
    let mut buf: u32 = 0;
    let mut bits: u32 = 0;
    for b in bytes {
        let value = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            _ => return Err(format!("invalid base64 byte: {b}")),
        };
        buf = (buf << 6) | value as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    String::from_utf8(out).map_err(|e| format!("base64 content was not UTF-8: {e}"))
}

fn fetch_repo_file(
    owner: &str,
    repo: &str,
    path: &str,
    token: Option<&str>,
) -> Result<Option<String>, String> {
    let suffix = format!("contents/{path}");
    match api_get_json(owner, repo, &suffix, token) {
        Ok(value) => {
            if let Some(content) = value.get("content").and_then(Value::as_str) {
                if value.get("encoding").and_then(Value::as_str) == Some("base64") {
                    let cleaned: String = content.chars().filter(|c| !c.is_whitespace()).collect();
                    return Ok(Some(base64_decode(&cleaned)?));
                }
                return Ok(Some(content.to_string()));
            }
            Ok(None)
        }
        Err(err) if err.contains("GitHub API 404") => Ok(None),
        Err(err) => Err(err),
    }
}

fn strip_toml_comment(line: &str) -> &str {
    let mut in_double = false;
    let mut in_single = false;
    for (idx, ch) in line.char_indices() {
        match ch {
            '"' if !in_single => in_double = !in_double,
            '\'' if !in_double => in_single = !in_single,
            '#' if !in_double && !in_single => return &line[..idx],
            _ => {}
        }
    }
    line
}

fn parse_cargo_dependencies(text: &str) -> Vec<String> {
    let mut deps: BTreeSet<String> = BTreeSet::new();
    let mut in_dep_table = false;
    for raw in text.lines() {
        let line = strip_toml_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') {
            let header = line
                .trim_start_matches('[')
                .split(']')
                .next()
                .unwrap_or("")
                .trim();
            let is_dep_table = matches!(
                header,
                "dependencies"
                    | "dev-dependencies"
                    | "build-dependencies"
                    | "workspace.dependencies"
            ) || header.ends_with(".dependencies")
                || header.ends_with(".dev-dependencies")
                || header.ends_with(".build-dependencies");
            in_dep_table = is_dep_table;
            for prefix in [
                "dependencies.",
                "dev-dependencies.",
                "build-dependencies.",
                "workspace.dependencies.",
            ] {
                if let Some(rest) = header.strip_prefix(prefix) {
                    let name = rest.trim().trim_matches('"').trim_matches('\'');
                    if !name.is_empty() {
                        deps.insert(name.to_string());
                    }
                }
            }
            continue;
        }
        if in_dep_table {
            if let Some((key, _)) = line.split_once('=') {
                let name = key
                    .trim()
                    .trim_matches('"')
                    .trim_matches('\'')
                    .split('.')
                    .next()
                    .unwrap_or("");
                if !name.is_empty() && !name.contains(char::is_whitespace) {
                    deps.insert(name.to_string());
                }
            }
        }
    }
    deps.into_iter().collect()
}

fn normalize_crate_name(name: &str) -> String {
    name.trim()
        .trim_matches('"')
        .trim_matches('\'')
        .to_ascii_lowercase()
        .replace('_', "-")
}

fn select_dependency_repos(deps: &[String], owner_repos: &[String]) -> Vec<String> {
    let dep_set: BTreeSet<String> = deps.iter().map(|d| normalize_crate_name(d)).collect();
    let mut matched: Vec<String> = owner_repos
        .iter()
        .filter(|repo| dep_set.contains(&normalize_crate_name(repo)))
        .cloned()
        .collect();
    matched.sort();
    matched.dedup();
    matched
}

fn list_owner_repos(owner: &str, token: Option<&str>) -> Result<Vec<String>, String> {
    let encoded_owner = percent_encode_component(owner);
    let users_path = format!("users/{encoded_owner}/repos?per_page=100");
    let value = match api_get_request(&users_path, token) {
        Ok(value) => value,
        Err(err) if err.contains("GitHub API 404") => {
            let orgs_path = format!("orgs/{encoded_owner}/repos?per_page=100");
            api_get_request(&orgs_path, token)?
        }
        Err(err) => return Err(err),
    };
    let array = value
        .as_array()
        .ok_or_else(|| format!("GitHub repositories response for {owner} was not an array"))?;
    let mut names: Vec<String> = array
        .iter()
        .filter_map(|item| item.get("name").and_then(Value::as_str))
        .map(str::to_string)
        .collect();
    names.sort();
    names.dedup();
    Ok(names)
}

fn discover_neighbors(owner: &str, repo: &str, token: Option<&str>) -> Result<Vec<String>, String> {
    let cargo_text = match fetch_repo_file(owner, repo, "Cargo.toml", token) {
        Ok(value) => value,
        Err(err) => {
            eprintln!("warning: could not fetch Cargo.toml for {owner}/{repo}: {err}");
            None
        }
    };
    let deps = cargo_text
        .as_deref()
        .map(parse_cargo_dependencies)
        .unwrap_or_default();
    let owner_repos = list_owner_repos(owner, token)?;
    let mut neighbors = if deps.is_empty() {
        Vec::new()
    } else {
        select_dependency_repos(&deps, &owner_repos)
    };
    if neighbors.is_empty() {
        neighbors = owner_repos;
    }
    let self_norm = normalize_crate_name(repo);
    neighbors.retain(|name| normalize_crate_name(name) != self_norm);
    neighbors.sort_by_key(|name| name.to_ascii_lowercase());
    neighbors.dedup();
    Ok(neighbors)
}

fn safe_path_component(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

pub(crate) fn cmd_traverse(rest: &[String]) -> Result<(), String> {
    let args = parse_traverse_args(rest)?;
    let token = args.token.as_deref();

    let mut repos: Vec<(String, usize)> = vec![(args.repo.clone(), 0)];
    let mut seen: BTreeSet<String> = BTreeSet::new();
    seen.insert(args.repo.to_ascii_lowercase());
    let mut idx = 0;
    while idx < repos.len() {
        let (repo, depth) = repos[idx].clone();
        idx += 1;
        if depth >= args.depth {
            continue;
        }
        let neighbors = discover_neighbors(&args.owner, &repo, token)?;
        for neighbor in neighbors {
            if seen.insert(neighbor.to_ascii_lowercase()) {
                repos.push((neighbor, depth + 1));
            }
        }
    }

    let work = unique_temp_dir("graphify-traverse")?;
    let result = (|| -> Result<(), String> {
        let mut loaded: Vec<(String, GraphArena)> = Vec::new();
        for (repo, depth) in &repos {
            println!("Traversing {}/{} (depth {depth})", args.owner, repo);
            let stage = work.join(format!(
                "{}__{}",
                safe_path_component(&args.owner),
                safe_path_component(repo)
            ));
            let arena = match fetch_release_graph(
                &args.owner,
                repo,
                None,
                &stage,
                token,
                args.max_download_mb,
            ) {
                Ok(path) => {
                    let path_str = path.to_string_lossy().to_string();
                    super::load_graph(&path_str)?
                }
                Err(fetch_err) => {
                    eprintln!(
                        "release fetch failed for {}/{}: {fetch_err}; building from source",
                        args.owner, repo
                    );
                    let mut build_args = vec![
                        format!("{}/{}", args.owner, repo),
                        "--out".to_string(),
                        stage.to_string_lossy().to_string(),
                    ];
                    if let Some(token) = token {
                        build_args.push("--token".to_string());
                        build_args.push(token.to_string());
                    }
                    cmd_build_github(&build_args)?;
                    let path_str = stage.join("graph.bin").to_string_lossy().to_string();
                    super::load_graph(&path_str)?
                }
            };
            loaded.push((repo.clone(), arena));
        }

        let inputs: Vec<(&str, &GraphArena)> = loaded
            .iter()
            .map(|(repo, arena)| (repo.as_str(), arena))
            .collect();
        let merged = gfy_core::merge::merge_graphs(&inputs);

        let out_path = Path::new(&args.out_dir);
        fs::create_dir_all(out_path)
            .map_err(|e| format!("failed to create {}: {e}", out_path.display()))?;
        let bin_path = out_path.join("graph.bin");
        let json_path = out_path.join("graph.json");
        let report_path = out_path.join("GRAPH_REPORT.md");
        fs::write(&bin_path, gfy_core::codec::encode(&merged))
            .map_err(|e| format!("failed to write {}: {e}", bin_path.display()))?;
        fs::write(&json_path, gfy_core::codec::emit_graph_json(&merged))
            .map_err(|e| format!("failed to write {}: {e}", json_path.display()))?;
        let mut names: Vec<&str> = loaded.iter().map(|(repo, _)| repo.as_str()).collect();
        names.sort_unstable();
        let report_name = names.join("+");
        let report_md = super::report::generate_report(&report_name, &merged);
        fs::write(&report_path, report_md)
            .map_err(|e| format!("failed to write {}: {e}", report_path.display()))?;

        println!(
            "traversed {} repositories: {} nodes, {} edges",
            loaded.len(),
            merged.nodes.len(),
            merged.edges.len()
        );
        println!(
            "Output:     {}, {}, {}",
            bin_path.display(),
            json_path.display(),
            report_path.display()
        );
        Ok(())
    })();
    let _ = fs::remove_dir_all(&work);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_repo_specs() {
        assert_eq!(
            parse_repo_spec("octocat/Hello-World").unwrap(),
            ("octocat".to_string(), "Hello-World".to_string())
        );
        assert_eq!(
            parse_repo_spec("https://github.com/rust-lang/rust.git").unwrap(),
            ("rust-lang".to_string(), "rust".to_string())
        );
        assert_eq!(
            parse_repo_spec("git@github.com:Graphify-Labs/graphify.git").unwrap(),
            ("Graphify-Labs".to_string(), "graphify".to_string())
        );
        assert!(parse_repo_spec("only-owner").is_err());
        assert!(parse_repo_spec("a/b/c").is_err());
        assert!(parse_repo_spec("bad owner/repo").is_err());
    }

    #[test]
    fn encodes_ref_components() {
        assert_eq!(percent_encode_component("feature/foo"), "feature%2Ffoo");
        assert_eq!(percent_encode_component("v1.2.3-rc_1"), "v1.2.3-rc_1");
    }

    #[test]
    fn validates_full_shas() {
        assert!(is_full_sha("0123456789abcdef0123456789abcdef01234567"));
        assert!(!is_full_sha("0123456"));
        assert!(!is_full_sha("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"));
    }

    #[test]
    fn parses_build_github_args_and_selectors() {
        let args = vec![
            "https://github.com/owner/repo".to_string(),
            "--release".to_string(),
            "v1.0.0".to_string(),
            "--out".to_string(),
            "out".to_string(),
        ];
        let parsed = parse_build_github_args(&args).expect("parse");
        assert_eq!(parsed.owner, "owner");
        assert_eq!(parsed.repo, "repo");
        assert_eq!(
            parsed.selector,
            RefSelector::Release(Some("v1.0.0".to_string()))
        );
        assert_eq!(parsed.out_dir, "out");

        let latest = parse_build_github_args(&[
            "owner/repo".to_string(),
            "--release".to_string(),
            "latest".to_string(),
        ])
        .expect("parse");
        assert_eq!(latest.selector, RefSelector::Release(None));

        let positional = parse_build_github_args(&["owner/repo".to_string(), "main".to_string()])
            .expect("parse");
        assert_eq!(
            positional.selector,
            RefSelector::Generic("main".to_string())
        );
    }

    #[test]
    fn rejects_conflicting_selectors() {
        let args = vec![
            "owner/repo".to_string(),
            "--branch".to_string(),
            "main".to_string(),
            "--tag".to_string(),
            "v1".to_string(),
        ];
        assert!(parse_build_github_args(&args).is_err());
    }

    #[test]
    fn parses_refs_args() {
        let parsed = parse_refs_args(&[
            "owner/repo".to_string(),
            "--kind".to_string(),
            "releases".to_string(),
            "--limit".to_string(),
            "5".to_string(),
            "--json".to_string(),
        ])
        .expect("parse");
        assert_eq!(parsed.kind, "releases");
        assert_eq!(parsed.limit, 5);
        assert!(parsed.json);
        assert!(parse_refs_args(&["owner/repo".to_string()]).is_ok());
        assert!(parse_refs_args(&[
            "owner/repo".to_string(),
            "--kind".to_string(),
            "nope".to_string()
        ])
        .is_err());
    }

    #[test]
    fn resolves_full_sha_without_network() {
        let sha = "0123456789abcdef0123456789abcdef01234567";
        let resolved = resolve_ref("owner", "repo", &RefSelector::Commit(sha.to_string()), None)
            .expect("resolve");
        assert_eq!(resolved.sha, sha);
        assert_eq!(resolved.kind, "commit");
    }
    #[test]
    fn sha256_matches_known_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn parses_and_verifies_sha256sums() {
        let sums = format!(
            "{}  graph.bin\n{} *graph.bin.gz\n# comment\n",
            "0".repeat(64),
            "A".repeat(64)
        );
        let parsed = parse_sha256sums(&sums);
        assert_eq!(
            parsed.get("graph.bin").map(String::as_str),
            Some("0".repeat(64).as_str())
        );
        assert_eq!(
            parsed.get("graph.bin.gz").map(String::as_str),
            Some("a".repeat(64).as_str())
        );
        let ok = format!("{}  graph.bin\n", sha256_hex(b"hello"));
        assert!(verify_sha256sum(&ok, "graph.bin", b"hello").is_ok());
        assert!(verify_sha256sum(&ok, "graph.bin", b"other").is_err());
        assert!(verify_sha256sum(&ok, "missing.bin", b"hello").is_err());
    }

    #[test]
    fn finds_release_assets() {
        let release = json!({
            "assets": [
                {"name": "graph.bin", "browser_download_url": "https://example.test/graph.bin"},
                {"name": "SHA256SUMS", "browser_download_url": "https://example.test/SHA256SUMS"}
            ]
        });
        assert_eq!(
            find_release_asset(&release, "graph.bin").as_deref(),
            Some("https://example.test/graph.bin")
        );
        assert_eq!(
            find_release_asset(&release, "SHA256SUMS").as_deref(),
            Some("https://example.test/SHA256SUMS")
        );
        assert!(find_release_asset(&release, "graph.bin.gz").is_none());
    }

    #[test]
    fn parses_fetch_github_args() {
        let parsed = parse_fetch_github_args(&[
            "owner/repo".to_string(),
            "--release".to_string(),
            "v1.2.3".to_string(),
            "--out".to_string(),
            "out".to_string(),
            "--fallback".to_string(),
        ])
        .expect("parse");
        assert_eq!(parsed.owner, "owner");
        assert_eq!(parsed.repo, "repo");
        assert_eq!(parsed.release.as_deref(), Some("v1.2.3"));
        assert_eq!(parsed.out_dir, "out");
        assert!(parsed.fallback);

        let latest = parse_fetch_github_args(&[
            "owner/repo".to_string(),
            "--release".to_string(),
            "latest".to_string(),
        ])
        .expect("parse");
        assert_eq!(latest.release, None);
        assert!(!latest.fallback);
        assert!(parse_fetch_github_args(&[]).is_err());
        assert!(
            parse_fetch_github_args(&["owner/repo".to_string(), "--bogus".to_string()]).is_err()
        );
    }

    #[test]
    fn parses_verify_args_and_validates_commit() {
        let sha = "0123456789abcdef0123456789abcdef01234567";
        let parsed = parse_verify_args(&[
            "owner/repo".to_string(),
            "--commit".to_string(),
            sha.to_uppercase(),
            "--graph".to_string(),
            "pulled.bin".to_string(),
        ])
        .expect("parse");
        assert_eq!(parsed.commit, sha);
        assert_eq!(parsed.graph, "pulled.bin");
        assert!(parse_verify_args(&[
            "owner/repo".to_string(),
            "--graph".to_string(),
            "pulled.bin".to_string()
        ])
        .is_err());
        assert!(parse_verify_args(&[
            "owner/repo".to_string(),
            "--commit".to_string(),
            "not-a-sha".to_string(),
            "--graph".to_string(),
            "pulled.bin".to_string()
        ])
        .is_err());
        assert!(parse_verify_args(&[
            "owner/repo".to_string(),
            "--commit".to_string(),
            sha.to_string()
        ])
        .is_err());
    }

    #[test]
    fn compares_graph_bytes_with_clear_diff() {
        assert!(compare_graph_bytes(b"same", b"same").is_ok());
        let err = compare_graph_bytes(b"abcd", b"abXd").expect_err("mismatch");
        assert!(err.contains("pulled sha256="));
        assert!(err.contains("rebuilt sha256="));
        assert!(err.contains("byte 2"));
        assert!(err.contains("0x63") && err.contains("0x58"));
        let len_err = compare_graph_bytes(b"abc", b"abcd").expect_err("length mismatch");
        assert!(len_err.contains("length differs"));
    }

    #[test]
    fn parses_traverse_args() {
        let parsed = parse_traverse_args(&[
            "owner/repo".to_string(),
            "--depth".to_string(),
            "3".to_string(),
            "--out".to_string(),
            "out".to_string(),
        ])
        .expect("parse");
        assert_eq!(parsed.depth, 3);
        assert_eq!(parsed.out_dir, "out");
        let defaults = parse_traverse_args(&["owner/repo".to_string()]).expect("parse");
        assert_eq!(defaults.depth, 1);
        assert!(parse_traverse_args(&[
            "owner/repo".to_string(),
            "--depth".to_string(),
            "nope".to_string()
        ])
        .is_err());
        assert!(parse_traverse_args(&[]).is_err());
    }

    #[test]
    fn decodes_base64_content() {
        assert_eq!(base64_decode("aGVsbG8=").expect("decode"), "hello");
        assert_eq!(
            base64_decode("W2RlcGVuZGVuY2llc10KZm9vID0gIjEiCg==").expect("decode"),
            "[dependencies]\nfoo = \"1\"\n"
        );
        assert!(base64_decode("!!").is_err());
    }

    #[test]
    fn parses_cargo_dependencies_from_common_tables() {
        let text = r#"
[package]
name = "demo"
version = "0.1.0"

[dependencies]
serde = { version = "1", features = ["derive"] } # inline comment
"my-crate" = "0.2"
local_dep.path = "../local_dep"

[dependencies.nested]
version = "1"

[dev-dependencies]
tempfile = "3"

[target.'cfg(unix)'.dependencies]
libc = "0.2"

[workspace.dependencies]
anyhow = "1"
"#;
        let deps = parse_cargo_dependencies(text);
        assert_eq!(
            deps,
            vec![
                "anyhow",
                "libc",
                "local_dep",
                "my-crate",
                "nested",
                "serde",
                "tempfile"
            ]
        );
    }

    #[test]
    fn selects_same_owner_dependency_repos() {
        let deps = vec!["my_dep".to_string(), "serde".to_string()];
        let repos = vec![
            "My-Dep".to_string(),
            "other".to_string(),
            "serde".to_string(),
            "my-dep".to_string(),
        ];
        assert_eq!(
            select_dependency_repos(&deps, &repos),
            vec![
                "My-Dep".to_string(),
                "my-dep".to_string(),
                "serde".to_string()
            ]
        );
    }
}
