use smcts_harness::a2ui::{A2UI_VERSION, A2uiFrame, bootstrap_frame};
use smcts_harness::live_emitter::LiveEmitter;
use smcts_harness::watch_server::{EMBEDDED_INDEX_HTML, WatchConfig, start_watch_server};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("smcts_watch_test_{}_{}", std::process::id(), tag));
    if dir.exists() {
        let _ = fs::remove_dir_all(&dir);
    }
    fs::create_dir_all(&dir).expect("create temp watch dir");
    dir
}

fn http_get(addr: std::net::SocketAddr, path: &str) -> (u16, String, String) {
    let mut stream = TcpStream::connect(addr).expect("connect test tcp");
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .expect("set timeout");
    let req = format!("GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n");
    stream.write_all(req.as_bytes()).expect("write request");
    let mut raw = String::new();
    stream.read_to_string(&mut raw).expect("read http response");
    let (head, body) = raw.split_once("\r\n\r\n").expect("split http head/body");
    let status: u16 = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse().ok())
        .expect("parse http status");
    (status, head.to_string(), body.to_string())
}

#[test]
fn embedded_html_follows_mwg_color_scheme_and_zero_cdn_rules() {
    assert!(EMBEDDED_INDEX_HTML.contains("<meta name=\"color-scheme\" content=\"light dark\">"));
    assert!(EMBEDDED_INDEX_HTML.contains("<link rel=\"icon\" href=\"data:,\">"));
    assert!(EMBEDDED_INDEX_HTML.contains("light-dark("));
    assert!(EMBEDDED_INDEX_HTML.contains("100dvh"));
    assert!(EMBEDDED_INDEX_HTML.contains("content-visibility: auto"));
    assert!(EMBEDDED_INDEX_HTML.contains("scrollWidth"));
    assert!(EMBEDDED_INDEX_HTML.contains(".theme-toggle"));
    assert!(EMBEDDED_INDEX_HTML.contains("min-height: 44px"));
    assert!(EMBEDDED_INDEX_HTML.contains("min-width: 44px"));
    assert!(EMBEDDED_INDEX_HTML.contains("html[data-theme=\"dark\"]"));
    assert!(EMBEDDED_INDEX_HTML.contains("html[data-theme=\"warm-light\"]"));
    assert!(EMBEDDED_INDEX_HTML.contains("/api/events"));
    assert!(EMBEDDED_INDEX_HTML.contains("a2ui"));
    assert!(!EMBEDDED_INDEX_HTML.contains("https://"));
    assert!(!EMBEDDED_INDEX_HTML.contains("http://"));
}

#[test]
fn live_dir_emits_valid_a2ui_surface_and_events_for_crafter_and_zendo() {
    let dir = temp_dir("a2ui_cli");
    let bin = env!("CARGO_BIN_EXE_smcts");

    for (env_name, task_name) in [("crafter", "WoodTable"), ("zendo", "SingleFeature")] {
        let live_dir = dir.join(env_name);
        let out = Command::new(bin)
            .args([
                "run",
                "--env",
                env_name,
                "--task",
                task_name,
                "--config",
                "A3",
                "--epsilon",
                "0",
                "--budget",
                "256",
                "--seed",
                "1",
                "--live-dir",
                live_dir.to_str().expect("utf8 path"),
            ])
            .output()
            .expect("run smcts --live-dir");
        assert!(
            out.status.success(),
            "smcts run --live-dir failed for {env_name}: {}",
            String::from_utf8_lossy(&out.stderr)
        );

        let surface_text =
            fs::read_to_string(live_dir.join("surface.json")).expect("read surface.json");
        let frame: A2uiFrame = serde_json::from_str(&surface_text).expect("parse A2uiFrame");
        assert_eq!(frame.version, A2UI_VERSION);
        assert!(frame.seq >= 1);
        assert!(!frame.components.is_empty());

        let events_text =
            fs::read_to_string(live_dir.join("events.jsonl")).expect("read events.jsonl");
        let lines: Vec<&str> = events_text
            .lines()
            .filter(|l| !l.trim().is_empty())
            .collect();
        assert!(
            !lines.is_empty(),
            "events.jsonl must be non-empty for {env_name}"
        );
        for line in lines {
            let v: serde_json::Value = serde_json::from_str(line).expect("valid event json line");
            assert!(v["seq"].as_u64().is_some());
            assert!(v["kind"].as_str().is_some());
        }
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn watch_server_serves_http_and_streams_30fps_sse_surface_updates() {
    let dir = temp_dir("sse_30fps");
    let mut emitter = LiveEmitter::new(&dir).expect("create LiveEmitter");
    let mut init_frame = bootstrap_frame();
    emitter
        .emit_frame("init", &mut init_frame, serde_json::json!({"ok": true}))
        .expect("emit initial frame");

    let mut handle = start_watch_server(WatchConfig {
        watch_path: dir.clone(),
        port: 0,
        fps: 30,
        live_episode: None,
    })
    .expect("start watch server on port 0");

    let (st_root, head_root, body_root) = http_get(handle.addr, "/");
    assert_eq!(st_root, 200);
    assert!(head_root.to_ascii_lowercase().contains("text/html"));
    assert!(body_root.contains("color-scheme"));

    let (st_ico, _, _) = http_get(handle.addr, "/favicon.ico");
    assert!(
        st_ico == 204 || st_ico == 200,
        "unexpected /favicon.ico HTTP status: {st_ico}"
    );

    let (st_health, _, body_health) = http_get(handle.addr, "/healthz");
    assert_eq!(st_health, 200);
    let health_json: serde_json::Value =
        serde_json::from_str(&body_health).expect("parse healthz json");
    assert_eq!(health_json["status"], "ok");
    assert_eq!(health_json["fps"], 30);

    let (st_surf, _, body_surf) = http_get(handle.addr, "/api/surface");
    assert_eq!(st_surf, 200);
    let surf_frame: A2uiFrame = serde_json::from_str(&body_surf).expect("parse /api/surface");
    assert_eq!(surf_frame.version, A2UI_VERSION);
    assert_eq!(surf_frame.seq, 1);

    // Connect SSE stream and verify initial frame + 30 FPS update within <= 250ms.
    let mut sse = TcpStream::connect(handle.addr).expect("connect SSE");
    sse.set_read_timeout(Some(Duration::from_millis(600)))
        .expect("set sse read timeout");
    let req = format!(
        "GET /api/events HTTP/1.1\r\nHost: {}\r\nAccept: text/event-stream\r\n\r\n",
        handle.addr
    );
    sse.write_all(req.as_bytes()).expect("write SSE request");
    let mut reader = BufReader::new(sse);

    let mut saw_initial = false;
    let mut line = String::new();
    for _ in 0..32 {
        line.clear();
        if reader
            .read_line(&mut line)
            .expect("read SSE header/initial")
            == 0
        {
            break;
        }
        if let Some(payload) = line.strip_prefix("data: ")
            && let Ok(f) = serde_json::from_str::<A2uiFrame>(payload.trim())
            && f.seq == 1
        {
            saw_initial = true;
            break;
        }
    }
    assert!(saw_initial, "expected initial seq=1 SSE surface frame");

    let t_start = Instant::now();
    let mut next_frame = bootstrap_frame();
    next_frame.data_model.pilot_stream.completed_runs = 42;
    emitter
        .emit_frame("update", &mut next_frame, serde_json::json!({"step": 2}))
        .expect("emit updated surface.json");

    let mut saw_update = false;
    while t_start.elapsed() <= Duration::from_millis(500) {
        line.clear();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            continue;
        }
        if let Some(payload) = line.strip_prefix("data: ")
            && let Ok(f) = serde_json::from_str::<A2uiFrame>(payload.trim())
            && f.seq == 2
        {
            assert_eq!(f.data_model.pilot_stream.completed_runs, 42);
            saw_update = true;
            break;
        }
    }
    let elapsed = t_start.elapsed();
    assert!(saw_update, "expected seq=2 SSE update after atomic rename");
    assert!(
        elapsed <= Duration::from_millis(250),
        "30 FPS watcher took {:?} (> 250ms)",
        elapsed
    );

    handle.stop();
    let _ = fs::remove_dir_all(&dir);
}
