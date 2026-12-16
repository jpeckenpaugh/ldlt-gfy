//! GitHub snapshot ingestion: resolve a repo + ref to an immutable commit SHA,
//! download and extract that commit's tarball, and build a cached graph snapshot.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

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
            return Err(format!("ref provided both positionally and via flag\n{usage}"));
        }
        selector = RefSelector::Generic(value);
    }

    let cache_dir = cache_dir
        .or_else(|| std::env::var("GRAPHIFY_GITHUB_CACHE").ok().filter(|v| !v.is_empty()))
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
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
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

fn api_get_json(
    owner: &str,
    repo: &str,
    suffix: &str,
    token: Option<&str>,
) -> Result<Value, String> {
    let url = format!("{}/repos/{owner}/{repo}/{suffix}", api_base());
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
        return Err(format!("GitHub API {} for {}: {}", status_code, url, detail));
    }
    serde_json::from_str(body)
        .map_err(|e| format!("failed to parse GitHub API response for {url}: {e}"))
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
    let url = format!(
        "{}/repos/{owner}/{repo}/tarball/{sha}",
        api_base()
    );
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
        .map_err(|e| format!("failed to read extraction dir {}: {e}", extract_dir.display()))?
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
    fs::write(&path, text)
        .map_err(|e| format!("failed to write {}: {e}", path.display()))
}

pub(crate) fn cmd_build_github(rest: &[String]) -> Result<(), String> {
    let args = parse_build_github_args(rest)?;
    let token = args.token.as_deref();

    let resolved = resolve_ref(&args.owner, &args.repo, &args.selector, token)?;
    let cache_root = PathBuf::from(&args.cache_dir);
    let snapshot = snapshot_dir(&cache_root, &args.owner, &args.repo, &resolved.sha);
    let out_dir = PathBuf::from(&args.out_dir);
    let cache_ready = snapshot.join("graph.bin").is_file() && snapshot.join("metadata.json").is_file();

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
    if !matches!(kind.as_str(), "all" | "branches" | "tags" | "releases" | "commits") {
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
        let value = api_get_json(
            owner,
            repo,
            &format!("{kind}?per_page={limit}"),
            token,
        )?;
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
        assert_eq!(parsed.selector, RefSelector::Release(Some("v1.0.0".to_string())));
        assert_eq!(parsed.out_dir, "out");

        let latest = parse_build_github_args(&[
            "owner/repo".to_string(),
            "--release".to_string(),
            "latest".to_string(),
        ])
        .expect("parse");
        assert_eq!(latest.selector, RefSelector::Release(None));

        let positional = parse_build_github_args(&[
            "owner/repo".to_string(),
            "main".to_string(),
        ])
        .expect("parse");
        assert_eq!(positional.selector, RefSelector::Generic("main".to_string()));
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
        let resolved = resolve_ref(
            "owner",
            "repo",
            &RefSelector::Commit(sha.to_string()),
            None,
        )
        .expect("resolve");
        assert_eq!(resolved.sha, sha);
        assert_eq!(resolved.kind, "commit");
    }
}
