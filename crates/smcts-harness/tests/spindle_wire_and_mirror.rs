use smcts_harness::a2ui::{A2uiFrame, bootstrap_frame};
use smcts_harness::live_emitter::LiveEmitter;
use smcts_harness::pilot::{PilotOptions, run_pilot_with_options};
use smcts_harness::report::load_records_from_dir;
use smcts_harness::spindle::SpindleSink;
use smcts_harness::watch_server::{WatchConfig, start_watch_server_with_spindle};
use smcts_harness::watch_spindle::WatchSpindleTailer;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("smcts_wire_{}_{}", std::process::id(), tag));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn write_sh(path: &Path, body: &str) {
    fs::write(path, body).expect("write shell script");
    let mut perms = fs::metadata(path).expect("stat script").permissions();
    perms.set_mode(0o755);
    fs::set_permissions(path, perms).expect("chmod +x script");
}

fn adapter_sh(on_rec: &str) -> String {
    format!(
        "#!/bin/sh\nn=0\nwhile IFS= read -r l; do\ncase \"$l\" in \
         *'\"command\":\"flush\"'*) printf '{{\"receipt\":null}}\\n' ;; \
         *) n=$((n+1)); {on_rec} ;; esac\ndone\nprintf '{{\"eof_receipt\":null}}\\n'\n"
    )
}

fn with_mock(p: PathBuf, sock: &Path, body: &str, f: impl FnOnce(&mut SpindleSink)) -> SpindleSink {
    write_sh(&p, body);
    let mut s = SpindleSink::connect_with_adapter(Some(sock), p.to_str());
    f(&mut s);
    s.finish();
    s
}

fn sample_json(seed: u64) -> String {
    format!(
        "{{\"env\":\"zendo\",\"task\":\"SingleFeature\",\"config\":\"A3\",\"epsilon\":0.0,\
         \"budget\":64,\"seed\":{seed},\"solved\":true,\"steps\":3,\"predictor_step_evals\":10,\
         \"verifier_calls\":2,\"symbolic_cpu_ns\":500,\"ood_events\":0,\"cegar_splits\":1,\
         \"core_clauses\":2,\"cache_evictions\":0}}"
    )
}

fn run_live_child(test_fn: &str, case: &str, live: &Path, sock: &Path, body: &str) {
    let script = sock.with_extension("sh");
    write_sh(&script, body);
    let out = Command::new(std::env::current_exe().expect("exe"))
        .args(["--exact", test_fn])
        .current_dir(live)
        .env("SMCTS_TEST_CASE", case)
        .env("SMCTS_TEST_DIR", live)
        .env("SMCTS_TEST_SOCK", sock)
        .env("FABRIC_ADAPTER", &script)
        .output()
        .expect("child");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn record_metric_schema_and_local_rejections() {
    let dir = temp_dir("metric_reject");
    let (sock, cap) = (dir.join("s.sock"), dir.join("cap.jsonl"));
    fs::write(&sock, b"").expect("sock");
    let rec = format!(
        "printf '%s\\n' \"$l\" >> \"{}\"; printf '{{\"admission\":{{\"accepted\":{{\"sequence\":%d}}}}}}\\n' \"$n\"",
        cap.display()
    );
    let (mut rej, l257, l129, l65) = (0u64, "a".repeat(257), "r".repeat(129), "u".repeat(65));
    let mut chk = |s: &mut SpindleSink| {
        rej += 1;
        assert!(s.stats().rejected == rej && s.last_error().is_some());
    };
    let sink = with_mock(dir.join("m.sh"), &sock, &adapter_sh(&rec), |s| {
        assert!(s.is_active());
        s.record_metric("smcts.episode.solved", "1", 1.0, "gauge", false);
        s.record_metric("smcts.gauge.neg", "1", -2.5, "gauge", true);
        for (a, r, st) in [
            ("a", "r", "solved"),
            ("a", "r", "completed"),
            ("", "r", "ok"),
            ("a\0b", "r", "ok"),
            (&l257, "r", "ok"),
            ("a", "", "ok"),
            ("a", "r\0x", "ok"),
            ("a", &l129, "ok"),
        ] {
            s.record_agent_run(a, r, 1, st);
            chk(s);
        }
        for (n, u, v, m) in [
            ("", "1", 1.0, "gauge"),
            ("m\0n", "1", 1.0, "gauge"),
            (&l257, "1", 1.0, "gauge"),
            ("m", "", 1.0, "gauge"),
            ("m", "u\0", 1.0, "gauge"),
            ("m", &l65, 1.0, "gauge"),
            ("m", "1", f64::NAN, "gauge"),
            ("m", "1", f64::INFINITY, "gauge"),
            ("m", "1", -0.1, "counter"),
            ("m", "1", 1.0, "histogram"),
        ] {
            s.record_metric(n, u, v, m, false);
            chk(s);
        }
        s.record_json_log(
            "smcts-harness",
            "info",
            serde_json::json!({"a": "\"".repeat(32_760)}),
        );
        chk(s);
    });
    assert_eq!((sink.stats().accepted, sink.stats().flushes), (2, 1));
    let cap_s = fs::read_to_string(&cap).expect("cap");
    let vals: Vec<serde_json::Value> = cap_s
        .lines()
        .map(|l| serde_json::from_str(l).expect("j"))
        .collect();
    assert_eq!(vals.len(), 2);
    let e0: serde_json::Value = serde_json::from_str(r#"{"kind":"metric","name":"smcts.episode.solved","unit":"1","value":1.0,"metric_type":"gauge","reset":false}"#).expect("e0");
    let e1: serde_json::Value = serde_json::from_str(r#"{"kind":"metric","name":"smcts.gauge.neg","unit":"1","value":-2.5,"metric_type":"gauge","reset":true}"#).expect("e1");
    assert_eq!((&vals[0]["data"], &vals[1]["data"]), (&e0, &e1));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn spindle_sink_bounded_retry_and_error_surfacing() {
    let dir = temp_dir("retry_err");
    let sock = dir.join("s.sock");
    fs::write(&sock, b"").expect("sock");
    let c_sh = adapter_sh(
        "if [ \"$n\" -le 2 ]; then printf '{\"admission\":\"contended\"}\\n'; else printf '{\"admission\":{\"accepted\":{\"sequence\":1}}}\\n'; fi",
    );
    let s1 = with_mock(dir.join("c.sh"), &sock, &c_sh, |s| {
        s.record_metric("smcts.m", "1", 1.0, "gauge", false)
    });
    let st1 = s1.stats();
    assert!(st1.retried == 2 && st1.accepted == 1 && st1.rejected == 0);

    let f_sh = adapter_sh("printf '{\"admission\":\"full\"}\\n'");
    let s2 = with_mock(dir.join("f.sh"), &sock, &f_sh, |s| {
        s.record_metric("smcts.m", "1", 1.0, "gauge", false)
    });
    assert!(s2.stats().retried == 4 && s2.stats().rejected == 1 && s2.last_error().is_some());

    let e_sh = adapter_sh("if [ \"$n\" -eq 1 ]; then printf '{\"admission\":\"invalid\"}\\n'; elif [ \"$n\" -eq 2 ]; then printf '{\"admission\":\"too_large\"}\\n'; else printf '{\"error\":\"bad\"}\\n'; fi")
        .replace("{\"eof_receipt\":null}", "{\"error\":\"eof\",\"at\":\"eof\"}");
    let s3 = with_mock(dir.join("e.sh"), &sock, &e_sh, |s| {
        for (n, v) in [("e1", "a"), ("e2", "b"), ("e3", "c")] {
            s.record_event(n, serde_json::json!(v));
        }
    });
    let (st3, has_err) = (s3.stats(), s3.last_error().is_some());
    assert!(st3.rejected == 2 && st3.errors == 2 && !st3.eof_confirmed && has_err);

    let hang = dir.join("hang.sh");
    write_sh(&hang, "#!/bin/sh\nIFS= read -r _\nexec sleep 15\n");
    let mut s4 = SpindleSink::connect_with_adapter(Some(&sock), hang.to_str());
    s4.record_event("timeout", serde_json::json!("x"));
    assert!(!s4.is_active() && s4.stats().errors == 1);
    let t0 = Instant::now();
    s4.finish();
    assert!(t0.elapsed() < Duration::from_secs(5));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn pilot_mirrors_jsonl_to_live_dir_and_handles_resume_and_same_dir() {
    let dir = temp_dir("mirror");
    let mk = |n: &str| PilotOptions {
        out_dir: dir.join(n),
        seeds: 1,
        max_budget: 64,
    };
    run_pilot_with_options(&mk("o1"), Some(&dir.join("l1")), false, None).expect("fresh");
    let clean = fs::read_to_string(dir.join("o1/pilot.jsonl")).expect("out1");
    assert!(clean == fs::read_to_string(dir.join("l1/pilot.jsonl")).expect("live1"));

    fs::create_dir_all(dir.join("o2")).expect("o2");
    fs::create_dir_all(dir.join("l2")).expect("l2");
    let mut partial = clean.lines().take(20).collect::<Vec<_>>().join("\n");
    partial.push_str("\n{\"env\":\"crafter\",\"trunc");
    fs::write(dir.join("o2/pilot.jsonl"), partial).expect("trunc o2");
    fs::write(dir.join("l2/pilot.jsonl"), "stale\n").expect("stale l2");
    run_pilot_with_options(&mk("o2"), Some(&dir.join("l2")), true, None).expect("resumed");
    let o2 = fs::read_to_string(dir.join("o2/pilot.jsonl")).expect("o2");
    assert!(o2 == fs::read_to_string(dir.join("l2/pilot.jsonl")).expect("l2"));
    let r1 = load_records_from_dir(&dir.join("o1")).expect("r1");
    let r2 = load_records_from_dir(&dir.join("o2")).expect("r2");
    assert_eq!(r1.len(), r2.len());
    for (mut a, mut b) in r1.into_iter().zip(r2) {
        (a.symbolic_cpu_ns, b.symbolic_cpu_ns) = (0, 0);
        assert!(a == b && a.epsilon.to_bits() == b.epsilon.to_bits());
    }

    run_pilot_with_options(&mk("same"), Some(&dir.join("same")), false, None).expect("same");
    let same_len = load_records_from_dir(&dir.join("same"))
        .expect("same")
        .len();
    assert_eq!(same_len, 8 * 9 * 4);
    let _ = fs::remove_dir_all(&dir);
}

fn run_tailer_child() {
    let sock = PathBuf::from(std::env::var("SMCTS_TEST_SOCK").expect("sock env"));
    let l: Vec<String> = (1..=4).map(sample_json).collect();
    fs::write("../pilot.jsonl", format!("{}\n{}\n", l[0], l[1])).expect("parent");
    fs::write("pilot.jsonl", format!("{}\n", l[0])).expect("live");
    let mut tailer = WatchSpindleTailer::new(Path::new("."), Some(&sock));
    for _ in 0..4 {
        tailer.poll();
    }
    let mut f = OpenOptions::new()
        .append(true)
        .open("pilot.jsonl")
        .expect("open");
    let split = l[3].len() / 2;
    f.write_all(b"\xff\xfe\xfd\n").expect("bad utf8");
    writeln!(f, "{}", l[2]).expect("l3");
    f.write_all(&l[3].as_bytes()[..split]).expect("part");
    f.flush().expect("flush");
    tailer.poll();
    writeln!(f, "{}", &l[3][split..]).expect("rest");
    f.flush().expect("flush");
    tailer.poll();
    fs::write("../pilot.jsonl", "").expect("trunc parent");
    fs::write("pilot.jsonl", format!("{}\n", l[0])).expect("trunc live");
    tailer.poll();
    tailer.finish();
}

#[test]
fn tailer_mirror_edge_cases() {
    if std::env::var_os("SMCTS_TEST_CASE").as_deref() == Some(std::ffi::OsStr::new("tailer")) {
        return run_tailer_child();
    }
    let dir = temp_dir("tailer_parent");
    let (live, sock, acc) = (dir.join("live"), dir.join("s.sock"), dir.join("acc.jsonl"));
    fs::create_dir_all(&live)
        .and_then(|()| fs::write(&sock, b""))
        .expect("prep");
    let rec = format!(
        "if [ \"$n\" -le 5 ]; then printf '{{\"admission\":\"full\"}}\\n'; else printf '%s\\n' \"$l\" >> \"{}\"; printf '{{\"admission\":{{\"accepted\":{{\"sequence\":%d}}}}}}\\n' \"$n\"; fi",
        acc.display()
    );
    let sh = adapter_sh(&rec);
    run_live_child("tailer_mirror_edge_cases", "tailer", &live, &sock, &sh);
    let acc_s = fs::read_to_string(&acc).expect("acc");
    let seeds: Vec<u64> = acc_s
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|v| v["data"]["kind"] == "json_log")
        .filter_map(|v| v["data"]["fields"]["seed"].as_u64())
        .collect();
    assert_eq!(seeds, vec![1, 2, 3, 4, 1]);
    let _ = fs::remove_dir_all(&dir);
}

fn wait_seq(r: &mut BufReader<TcpStream>, target: u64, lim: Duration) -> bool {
    let (t0, mut line) = (Instant::now(), String::new());
    while t0.elapsed() <= lim {
        line.clear();
        if r.read_line(&mut line).unwrap_or(0) > 0
            && let Some(p) = line.strip_prefix("data: ")
            && serde_json::from_str::<A2uiFrame>(p.trim()).is_ok_and(|f| f.seq == target)
        {
            return true;
        }
    }
    false
}

fn run_sse_child() {
    let live_dir = PathBuf::from(std::env::var("SMCTS_TEST_DIR").expect("dir env"));
    let sock = PathBuf::from(std::env::var("SMCTS_TEST_SOCK").expect("sock env"));
    let mut em = LiveEmitter::new(&live_dir).expect("emitter");
    let mut f1 = bootstrap_frame();
    em.emit_frame("init", &mut f1, serde_json::json!({}))
        .expect("init");
    let cfg = WatchConfig {
        watch_path: live_dir,
        port: 0,
        fps: 30,
        live_episode: None,
    };
    let mut handle = start_watch_server_with_spindle(cfg, Some(sock)).expect("watch");
    let mut sse = TcpStream::connect(handle.addr).expect("sse");
    sse.set_read_timeout(Some(Duration::from_millis(600)))
        .expect("timeout");
    sse.write_all(format!("GET /api/events HTTP/1.1\r\nHost: {}\r\n\r\n", handle.addr).as_bytes())
        .expect("req");
    let mut reader = BufReader::new(sse);
    assert!(wait_seq(&mut reader, 1, Duration::from_millis(600)));
    let t0 = Instant::now();
    let mut f2 = bootstrap_frame();
    f2.data_model.pilot_stream.completed_runs = 77;
    em.emit_frame("update", &mut f2, serde_json::json!({}))
        .expect("f2");
    let ok = wait_seq(&mut reader, 2, Duration::from_millis(500));
    assert!(ok && t0.elapsed() <= Duration::from_millis(250));
    handle.stop();
}

#[test]
fn watch_sse_backlog_non_starvation() {
    if std::env::var_os("SMCTS_TEST_CASE").as_deref() == Some(std::ffi::OsStr::new("sse_slow")) {
        return run_sse_child();
    }
    let dir = temp_dir("sse_backlog");
    let (live, sock) = (dir.join("live"), dir.join("s.sock"));
    fs::create_dir_all(&live)
        .and_then(|()| fs::write(&sock, b""))
        .expect("prep");
    let mut pf = fs::File::create(live.join("pilot.jsonl")).expect("pilot.jsonl");
    for seed in 0..200u64 {
        writeln!(pf, "{}", sample_json(seed)).expect("wr");
    }
    let sh = adapter_sh("sleep 0.15; printf '{\"admission\":\"full\"}\\n'");
    run_live_child(
        "watch_sse_backlog_non_starvation",
        "sse_slow",
        &live,
        &sock,
        &sh,
    );
    let _ = fs::remove_dir_all(&dir);
}
