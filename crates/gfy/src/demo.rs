//! `gfy demo`: serve the embedded zero-CDN browser explorer on localhost.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

const INDEX_HTML: &[u8] = include_bytes!("../web/index.html");
const HYPERVISOR_JS: &[u8] = include_bytes!("../web/hypervisor.js");
const WORKER_JS: &[u8] = include_bytes!("../web/worker.js");
const INGEST_JS: &[u8] = include_bytes!("../web/ingest.js");
const GRAPHIFY_WASM: &[u8] = include_bytes!("../web/graphify_wasm.wasm");
const EMPTY_MANIFEST: &[u8] = b"[]";

struct DemoGraph {
    bytes: Vec<u8>,
    manifest: Vec<u8>,
}

struct DemoArgs {
    host: String,
    port: u16,
    graph: Option<String>,
    open: bool,
}

struct Response<'a> {
    status: &'static str,
    content_type: &'static str,
    body: &'a [u8],
}

fn demo_usage() -> &'static str {
    "usage: gfy demo [--host ADDR] [--port N] [--graph <graph.bin>] [--no-open]"
}

fn parse_demo_args(rest: &[String]) -> Result<DemoArgs, String> {
    let usage = demo_usage();
    let cfg = crate::config::get();
    let mut args = DemoArgs {
        host: cfg.demo_host.clone(),
        port: cfg.demo_port,
        graph: None,
        open: cfg.demo_open_browser,
    };
    let mut i = 0;
    while i < rest.len() {
        let arg = rest[i].as_str();
        match arg {
            "--host" => {
                if i + 1 >= rest.len() {
                    return Err(format!("missing value for --host\n{usage}"));
                }
                args.host = rest[i + 1].clone();
                i += 2;
            }
            "--port" => {
                if i + 1 >= rest.len() {
                    return Err(format!("missing value for --port\n{usage}"));
                }
                args.port = rest[i + 1]
                    .parse::<u16>()
                    .map_err(|_| format!("invalid --port value: {}\n{usage}", rest[i + 1]))?;
                i += 2;
            }
            "--graph" => {
                if i + 1 >= rest.len() {
                    return Err(format!("missing value for --graph\n{usage}"));
                }
                args.graph = Some(rest[i + 1].clone());
                i += 2;
            }
            "--no-open" => {
                args.open = false;
                i += 1;
            }
            other => return Err(format!("unknown option: {other}\n{usage}")),
        }
    }
    Ok(args)
}

fn not_found<'a>() -> Response<'a> {
    Response {
        status: "404 Not Found",
        content_type: "text/plain; charset=utf-8",
        body: b"Not found\n",
    }
}

fn resolve_response<'a>(target: &str, graph: Option<&'a DemoGraph>) -> Response<'a> {
    let path = target.split(['?', '#']).next().unwrap_or("/");
    match path {
        "/" | "/index.html" => Response {
            status: "200 OK",
            content_type: "text/html; charset=utf-8",
            body: INDEX_HTML,
        },
        "/hypervisor.js" => Response {
            status: "200 OK",
            content_type: "application/javascript; charset=utf-8",
            body: HYPERVISOR_JS,
        },
        "/worker.js" => Response {
            status: "200 OK",
            content_type: "application/javascript; charset=utf-8",
            body: WORKER_JS,
        },
        "/ingest.js" => Response {
            status: "200 OK",
            content_type: "application/javascript; charset=utf-8",
            body: INGEST_JS,
        },
        "/graphify_wasm.wasm" => Response {
            status: "200 OK",
            content_type: "application/wasm",
            body: GRAPHIFY_WASM,
        },
        "/snapshots/manifest.json" => Response {
            status: "200 OK",
            content_type: "application/json; charset=utf-8",
            body: graph
                .map(|g| g.manifest.as_slice())
                .unwrap_or(EMPTY_MANIFEST),
        },
        "/snapshots/graphify.bin" => match graph {
            Some(g) => Response {
                status: "200 OK",
                content_type: "application/octet-stream",
                body: g.bytes.as_slice(),
            },
            None => not_found(),
        },
        _ => not_found(),
    }
}

fn load_demo_graph(path: &str) -> Result<DemoGraph, String> {
    let bytes = fs::read(path).map_err(|e| format!("failed to read graph '{path}': {e}"))?;
    let name = Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("local graph")
        .to_string();
    let manifest = serde_json::json!([{
        "name": name,
        "url": "./snapshots/graphify.bin",
    }]);
    let manifest = serde_json::to_vec(&manifest)
        .map_err(|e| format!("failed to serialize demo manifest: {e}"))?;
    Ok(DemoGraph { bytes, manifest })
}

fn write_response(
    stream: &mut TcpStream,
    method: &str,
    response: &Response<'_>,
) -> std::io::Result<()> {
    let header = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\n\r\n",
        response.status,
        response.content_type,
        response.body.len()
    );
    stream.write_all(header.as_bytes())?;
    if method != "HEAD" {
        stream.write_all(response.body)?;
    }
    stream.flush()
}

fn handle_connection(mut stream: TcpStream, graph: Option<&DemoGraph>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let reader_stream = match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    };
    let mut reader = BufReader::new(reader_stream);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).unwrap_or(0) == 0 {
        return;
    }
    // Drain request headers.
    let mut header = String::new();
    loop {
        header.clear();
        match reader.read_line(&mut header) {
            Ok(0) | Err(_) => break,
            Ok(_) if header == "\r\n" || header == "\n" => break,
            Ok(_) => {}
        }
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let target = parts.next().unwrap_or("/");
    if method != "GET" && method != "HEAD" {
        let response = Response {
            status: "405 Method Not Allowed",
            content_type: "text/plain; charset=utf-8",
            body: b"Method not allowed\n",
        };
        let _ = write_response(&mut stream, method, &response);
        return;
    }
    let response = resolve_response(target, graph);
    let _ = write_response(&mut stream, method, &response);
}

fn open_browser(url: &str) {
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = Command::new("open");
        c.arg(url);
        c
    };
    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = Command::new("cmd");
        c.args(["/C", "start", "", url]);
        c
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut cmd = {
        let mut c = Command::new("xdg-open");
        c.arg(url);
        c
    };
    #[cfg(not(any(unix, windows)))]
    let mut cmd = {
        let _ = url;
        return;
    };
    let _ = cmd.stdout(Stdio::null()).stderr(Stdio::null()).spawn();
}

pub(crate) fn cmd_demo(rest: &[String]) -> Result<(), String> {
    let args = parse_demo_args(rest)?;
    let graph = match args.graph.as_deref() {
        Some(path) => Some(load_demo_graph(path)?),
        None => None,
    };
    let bind_addr = format!("{}:{}", args.host, args.port);
    let listener =
        TcpListener::bind(&bind_addr).map_err(|e| format!("failed to bind {bind_addr}: {e}"))?;
    let addr = listener
        .local_addr()
        .map_err(|e| format!("failed to read listener address: {e}"))?;
    let url = format!("http://{addr}/");
    println!("gfy web demo running at {url}");
    match args.graph.as_deref() {
        Some(path) => println!("Serving graph snapshot: {path}"),
        None => println!(
            "No --graph provided; use \"Load local .bin\" or \"Open Repo Folder\" in the browser."
        ),
    }
    println!("Press Ctrl+C to stop.");
    if args.open {
        open_browser(&url);
    }
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => handle_connection(stream, graph.as_ref()),
            Err(err) => eprintln!("connection error: {err}"),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_demo_args() {
        let parsed = parse_demo_args(&strings(&[
            "--port",
            "8080",
            "--graph",
            "out/graph.bin",
            "--no-open",
        ]))
        .expect("parse");
        assert_eq!(parsed.port, 8080);
        assert_eq!(parsed.graph.as_deref(), Some("out/graph.bin"));
        assert!(!parsed.open);

        let defaults = parse_demo_args(&[]).expect("parse");
        let cfg = crate::config::get();
        assert_eq!(defaults.host, cfg.demo_host);
        assert_eq!(defaults.port, cfg.demo_port);
        assert_eq!(defaults.open, cfg.demo_open_browser);
        assert!(defaults.graph.is_none());

        let custom =
            parse_demo_args(&strings(&["--host", "0.0.0.0", "--port", "3000"])).expect("parse");
        assert_eq!(custom.host, "0.0.0.0");
        assert_eq!(custom.port, 3000);

        assert!(parse_demo_args(&strings(&["--port", "not-a-port"])).is_err());
        assert!(parse_demo_args(&strings(&["--port"])).is_err());
        assert!(parse_demo_args(&strings(&["--wat"])).is_err());
    }

    #[test]
    fn routes_embedded_assets_and_rejects_unknown_paths() {
        let root = resolve_response("/", None);
        assert_eq!(root.status, "200 OK");
        assert_eq!(root.content_type, "text/html; charset=utf-8");
        assert!(root.body.starts_with(b"<!DOCTYPE html>"));

        let wasm = resolve_response("/graphify_wasm.wasm", None);
        assert_eq!(wasm.content_type, "application/wasm");
        assert!(wasm.body.len() > 100_000);

        let js = resolve_response("/hypervisor.js?v=1", None);
        assert_eq!(js.content_type, "application/javascript; charset=utf-8");
        assert!(!js.body.is_empty());

        let manifest = resolve_response("/snapshots/manifest.json", None);
        assert_eq!(manifest.body, b"[]");

        assert_eq!(
            resolve_response("/snapshots/graphify.bin", None).status,
            "404 Not Found"
        );
        assert_eq!(
            resolve_response("/../Cargo.toml", None).status,
            "404 Not Found"
        );
        assert_eq!(
            resolve_response("/missing.js", None).status,
            "404 Not Found"
        );
    }

    #[test]
    fn serves_optional_graph_snapshot() {
        let graph = DemoGraph {
            bytes: vec![1, 2, 3, 4],
            manifest: br#"[{"name":"graph.bin","url":"./snapshots/graphify.bin"}]"#.to_vec(),
        };
        let bin = resolve_response("/snapshots/graphify.bin", Some(&graph));
        assert_eq!(bin.status, "200 OK");
        assert_eq!(bin.content_type, "application/octet-stream");
        assert_eq!(bin.body, &[1, 2, 3, 4]);

        let manifest = resolve_response("/snapshots/manifest.json", Some(&graph));
        assert_eq!(manifest.content_type, "application/json; charset=utf-8");
        assert!(String::from_utf8_lossy(manifest.body).contains("graph.bin"));
    }
}
