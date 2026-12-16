//! Minimal runtime config loaded from `config/default.toml` (or `$GFY_CONFIG`).
//!
//! The accepted grammar is the flat subset used by the default file: `[section]`
//! headers, `key = "string"`, `key = 123`, `key = true|false`, and `#` comments.
//! Missing files fall back to the built-in defaults below.

use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AppConfig {
    pub build_out_dir: String,
    pub github_cache_dir: String,
    pub github_api_url: String,
    pub github_max_download_mb: u64,
    pub demo_host: String,
    pub demo_port: u16,
    pub demo_open_browser: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        AppConfig {
            build_out_dir: "graphify-out".to_string(),
            github_cache_dir: ".graphify-github-cache".to_string(),
            github_api_url: "https://api.github.com".to_string(),
            github_max_download_mb: 512,
            demo_host: "127.0.0.1".to_string(),
            demo_port: 0,
            demo_open_browser: true,
        }
    }
}

static CONFIG: OnceLock<AppConfig> = OnceLock::new();

fn config_path() -> Option<PathBuf> {
    if let Some(path) = std::env::var("GFY_CONFIG")
        .ok()
        .filter(|v| !v.trim().is_empty())
    {
        return Some(PathBuf::from(path));
    }
    let default = PathBuf::from("config/default.toml");
    if default.is_file() {
        Some(default)
    } else {
        None
    }
}

fn parse_value(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() >= 2
        && ((trimmed.starts_with('"') && trimmed.ends_with('"'))
            || (trimmed.starts_with('\'') && trimmed.ends_with('\'')))
    {
        trimmed[1..trimmed.len() - 1].to_string()
    } else {
        trimmed.to_string()
    }
}

fn strip_comment(line: &str) -> &str {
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

pub(crate) fn parse_config(text: &str) -> Result<AppConfig, String> {
    let mut cfg = AppConfig::default();
    let mut section = String::new();
    for (line_idx, raw_line) in text.lines().enumerate() {
        let line = strip_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_string();
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| format!("config line {}: expected key = value", line_idx + 1))?;
        let key = key.trim();
        let value = parse_value(value);
        let full_key = if section.is_empty() {
            key.to_string()
        } else {
            format!("{section}.{key}")
        };
        match full_key.as_str() {
            "build.out_dir" => cfg.build_out_dir = value,
            "github.cache_dir" => cfg.github_cache_dir = value,
            "github.api_url" => cfg.github_api_url = value,
            "github.max_download_mb" => {
                cfg.github_max_download_mb = value.parse::<u64>().map_err(|_| {
                    format!("config line {}: invalid max_download_mb", line_idx + 1)
                })?;
                if cfg.github_max_download_mb == 0 {
                    return Err(format!(
                        "config line {}: max_download_mb must be > 0",
                        line_idx + 1
                    ));
                }
            }
            "demo.host" => cfg.demo_host = value,
            "demo.port" => {
                cfg.demo_port = value
                    .parse::<u16>()
                    .map_err(|_| format!("config line {}: invalid demo port", line_idx + 1))?;
            }
            "demo.open_browser" => {
                cfg.demo_open_browser = match value.as_str() {
                    "true" => true,
                    "false" => false,
                    _ => {
                        return Err(format!(
                            "config line {}: open_browser must be true or false",
                            line_idx + 1
                        ))
                    }
                };
            }
            _ => {}
        }
    }
    Ok(cfg)
}

fn load_from_disk() -> Result<AppConfig, String> {
    let Some(path) = config_path() else {
        return Ok(AppConfig::default());
    };
    let text = fs::read_to_string(&path)
        .map_err(|e| format!("failed to read config {}: {e}", path.display()))?;
    parse_config(&text).map_err(|e| format!("{}: {e}", path.display()))
}

pub(crate) fn init() -> Result<(), String> {
    let cfg = load_from_disk()?;
    let _ = CONFIG.set(cfg);
    Ok(())
}

pub(crate) fn get() -> &'static AppConfig {
    CONFIG.get_or_init(AppConfig::default)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_config_yields_defaults() {
        assert_eq!(
            parse_config("").expect("parse empty config"),
            AppConfig::default()
        );
        let text = r#"
            [build]
            out_dir = "graphify-out"
            [github]
            cache_dir = ".graphify-github-cache"
            api_url = "https://api.github.com"
            max_download_mb = 512
            [demo]
            host = "127.0.0.1"
            port = 0
            open_browser = true
        "#;
        assert_eq!(
            parse_config(text).expect("parse default values"),
            AppConfig::default()
        );
    }

    #[test]
    fn parses_overrides_and_comments() {
        let cfg = parse_config(
            r#"
            # comment
            [build]
            out_dir = "custom-out" # trailing comment
            [github]
            cache_dir = '.cache'
            api_url = "https://example.test/api"
            max_download_mb = 64
            [demo]
            host = "0.0.0.0"
            port = 9090
            open_browser = false
            "#,
        )
        .expect("parse");
        assert_eq!(cfg.build_out_dir, "custom-out");
        assert_eq!(cfg.github_cache_dir, ".cache");
        assert_eq!(cfg.github_api_url, "https://example.test/api");
        assert_eq!(cfg.github_max_download_mb, 64);
        assert_eq!(cfg.demo_host, "0.0.0.0");
        assert_eq!(cfg.demo_port, 9090);
        assert!(!cfg.demo_open_browser);
    }

    #[test]
    fn rejects_invalid_values() {
        assert!(parse_config("[github]\nmax_download_mb = 0\n").is_err());
        assert!(parse_config("[demo]\nport = nope\n").is_err());
        assert!(parse_config("[demo]\nopen_browser = maybe\n").is_err());
        assert!(parse_config("not a key value line\n").is_err());
    }
}
