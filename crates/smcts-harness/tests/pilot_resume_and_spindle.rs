use smcts_harness::pilot::{PilotOptions, run_pilot, run_pilot_with_options};
use smcts_harness::report::load_records_from_dir;
use smcts_harness::spindle::SpindleSink;
use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("smcts_res_sp_{}_{}", std::process::id(), tag));
    if dir.exists() {
        let _ = fs::remove_dir_all(&dir);
    }
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn write_lockstep_mock_adapter(script: &Path, args_out: Option<&Path>, capture: &Path) {
    let args_line = match args_out {
        Some(p) => format!("printf '%s\\n' \"$1|$2\" > \"{}\"\n", p.display()),
        None => String::new(),
    };
    let body = format!(
        "#!/bin/sh\n{args_line}seq=0\nwhile IFS= read -r line; do\n\
         printf '%s\\n' \"$line\" >> \"{}\"\n\
         case \"$line\" in\n\
         *'\"command\":\"flush\"'*) printf '{{\"receipt\":null}}\\n' ;;\n\
         *) seq=$((seq + 1)); printf '{{\"admission\":{{\"accepted\":{{\"sequence\":%d}}}}}}\\n' \"$seq\" ;;\n\
         esac\n\
         done\n\
         printf '{{\"eof_receipt\":null}}\\n'\n",
        capture.display()
    );
    fs::write(script, body).expect("write mock adapter script");
    let mut perms = fs::metadata(script).expect("stat script").permissions();
    perms.set_mode(0o755);
    fs::set_permissions(script, perms).expect("chmod +x script");
}

fn keys(obj: &serde_json::Map<String, serde_json::Value>) -> BTreeSet<&str> {
    obj.keys().map(String::as_str).collect()
}

fn assert_strict_fabric_line(v: &serde_json::Value) {
    let top = v.as_object().expect("top-level object");
    match top.get("command").and_then(|c| c.as_str()) {
        Some("flush") => {
            assert_eq!(keys(top), BTreeSet::from(["command", "timeout_ms"]));
            assert!(top["timeout_ms"].as_u64().is_some());
        }
        Some("record") => {
            assert_eq!(
                keys(top),
                BTreeSet::from(["command", "timestamp_ns", "data"])
            );
            assert!(top["timestamp_ns"].as_u64().is_some());
            let data = top["data"].as_object().expect("data object");
            match data.get("kind").and_then(|k| k.as_str()) {
                Some("json_log") => {
                    assert_eq!(keys(data), BTreeSet::from(["kind", "fields"]));
                    assert!(data.get("source").is_none());
                    assert!(data.get("level").is_none());
                    let fields = data["fields"].as_object().expect("fields object");
                    assert!(fields["source"].as_str().is_some_and(|s| !s.is_empty()));
                    assert!(fields["level"].as_str().is_some_and(|s| !s.is_empty()));
                }
                Some("event") => {
                    assert_eq!(keys(data), BTreeSet::from(["kind", "name", "message"]));
                    assert!(data.get("attrs").is_none());
                    assert!(data["name"].as_str().is_some_and(|s| !s.is_empty()));
                    assert!(data["message"].as_str().is_some_and(|s| !s.is_empty()));
                }
                Some("agent_run") => {
                    assert_eq!(
                        keys(data),
                        BTreeSet::from(["kind", "agent", "run_id", "duration_ns", "status"])
                    );
                    assert!(data.get("summary").is_none());
                    assert!(data["agent"].as_str().is_some_and(|s| !s.is_empty()));
                    assert!(data["run_id"].as_str().is_some_and(|s| !s.is_empty()));
                    assert!(data["duration_ns"].as_u64().is_some());
                    let st = data["status"].as_str().expect("status str");
                    assert!(matches!(st, "ok" | "error" | "cancelled"));
                }
                Some("metric") => {
                    assert_eq!(
                        keys(data),
                        BTreeSet::from(["kind", "name", "unit", "value", "metric_type", "reset"])
                    );
                    assert!(data["name"].as_str().is_some_and(|s| !s.is_empty()));
                    assert!(data["unit"].as_str().is_some_and(|s| !s.is_empty()));
                    assert!(data["value"].as_f64().is_some_and(f64::is_finite));
                    let mt = data["metric_type"].as_str().expect("metric_type str");
                    assert!(matches!(mt, "counter" | "gauge"));
                    assert!(data["reset"].is_boolean());
                }
                other => panic!("unexpected data.kind: {other:?}"),
            }
        }
        other => panic!("unexpected command: {other:?}"),
    }
}

#[test]
fn pilot_resume_recovers_from_partial_and_corrupted_tail_without_duplicates() {
    let dir = temp_dir("resume");
    let clean_dir = dir.join("clean");
    let resume_dir = dir.join("resumed");

    let clean_summary = run_pilot(&PilotOptions {
        out_dir: clean_dir.clone(),
        seeds: 1,
        max_budget: 64,
    })
    .expect("clean pilot");
    let clean_records = load_records_from_dir(&clean_dir).expect("load clean records");
    assert_eq!(clean_summary.records_written, 8 * 9 * 4);
    assert_eq!(clean_records.len(), 8 * 9 * 4);

    fs::create_dir_all(&resume_dir).expect("create resume dir");
    let clean_jsonl =
        fs::read_to_string(clean_dir.join("pilot.jsonl")).expect("read clean pilot.jsonl");
    let first_25: Vec<&str> = clean_jsonl.lines().take(25).collect();
    assert_eq!(first_25.len(), 25);
    {
        let mut f = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(resume_dir.join("pilot.jsonl"))
            .expect("write partial pilot.jsonl");
        for line in &first_25 {
            writeln!(f, "{line}").expect("write valid line");
        }
        write!(f, "{{\"env\":\"crafter\",\"task\":\"WoodTable\",\"trunc")
            .expect("write corrupt tail");
    }

    let resumed_summary = run_pilot_with_options(
        &PilotOptions {
            out_dir: resume_dir.clone(),
            seeds: 1,
            max_budget: 64,
        },
        None,
        true,
        None,
    )
    .expect("resumed pilot");

    let resumed_records = load_records_from_dir(&resume_dir).expect("load resumed records");
    assert_eq!(resumed_summary.records_written, clean_records.len());
    assert_eq!(resumed_records.len(), clean_records.len());

    let mut seen_keys = BTreeSet::new();
    for rec in &resumed_records {
        let eps_bp = (rec.epsilon * 10_000.0).round() as u64;
        let key = (
            rec.env.clone(),
            rec.task.clone(),
            rec.seed,
            eps_bp,
            rec.config.clone(),
            rec.budget,
        );
        assert!(
            seen_keys.insert(key.clone()),
            "duplicate key after resume: {key:?}"
        );
    }
    for (resumed, clean) in resumed_records.iter().zip(clean_records.iter()) {
        assert_eq!(resumed.env, clean.env);
        assert_eq!(resumed.task, clean.task);
        assert_eq!(resumed.config, clean.config);
        assert_eq!(resumed.epsilon.to_bits(), clean.epsilon.to_bits());
        assert_eq!(resumed.budget, clean.budget);
        assert_eq!(resumed.seed, clean.seed);
        assert_eq!(resumed.solved, clean.solved);
        assert_eq!(resumed.steps, clean.steps);
        assert_eq!(resumed.predictor_step_evals, clean.predictor_step_evals);
        assert_eq!(resumed.verifier_calls, clean.verifier_calls);
        assert_eq!(resumed.ood_events, clean.ood_events);
        assert_eq!(resumed.cegar_splits, clean.cegar_splits);
        assert_eq!(resumed.core_clauses, clean.core_clauses);
        assert_eq!(resumed.cache_evictions, clean.cache_evictions);
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn spindle_sink_degrades_gracefully_when_socket_or_adapter_absent() {
    let missing = PathBuf::from("/tmp/definitely_missing_spindle_socket_999999.sock");
    let mut sink = SpindleSink::connect_with_adapter(
        Some(&missing),
        Some("/tmp/definitely_missing_fabric_adapter_bin"),
    );
    assert!(!sink.is_active());
    sink.record_json_log("smcts-harness", "info", serde_json::json!({"ok": true}));
    sink.record_event("pilot_step", serde_json::json!({"step": 1}));
    sink.record_agent_run("smcts-harness", "run-0", 1_000, "ok");
    sink.record_metric("smcts.episode.steps", "steps", 4.0, "gauge", false);
    sink.flush(2000);
    sink.finish();
}

#[test]
fn spindle_sink_emits_valid_fabric_o11y_jsonl_and_flush_to_mock_adapter() {
    let dir = temp_dir("spindle_mock");
    let capture_file = dir.join("captured.jsonl");
    let args_file = dir.join("args.txt");
    let mock_script = dir.join("mock_adapter.sh");
    let sock_path = dir.join("spindle.sock");
    fs::write(&sock_path, b"").expect("create dummy sock path");
    write_lockstep_mock_adapter(&mock_script, Some(&args_file), &capture_file);

    let mut sink = SpindleSink::connect_with_adapter(
        Some(&sock_path),
        Some(mock_script.to_str().expect("utf8 script")),
    );
    assert!(sink.is_active());
    sink.record_json_log("smcts-harness", "info", serde_json::json!({"solved": true}));
    sink.record_event("resume", serde_json::json!({"skipped": 10}));
    sink.record_agent_run("smcts-harness", "ep-1", 42_000_000, "ok");
    sink.flush(2000);
    sink.finish();

    let stats = sink.stats();
    assert_eq!(stats.accepted, 3);
    assert_eq!(stats.flushes, 1);
    assert_eq!(stats.retried, 0);
    assert_eq!(stats.rejected, 0);
    assert_eq!(stats.errors, 0);
    assert!(stats.eof_confirmed);
    assert!(sink.last_error().is_none());

    let args_txt = fs::read_to_string(&args_file).expect("read adapter args");
    assert_eq!(
        args_txt.trim(),
        format!("{}|smcts-harness", sock_path.display())
    );

    let captured = fs::read_to_string(&capture_file).expect("read captured jsonl");
    let lines: Vec<&str> = captured.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(lines.len(), 4);

    let parsed: Vec<serde_json::Value> = lines
        .iter()
        .map(|l| serde_json::from_str(l).expect("valid json line"))
        .collect();
    for v in &parsed {
        assert_strict_fabric_line(v);
    }
    assert_eq!(parsed[0]["data"]["kind"], "json_log");
    assert_eq!(parsed[0]["data"]["fields"]["source"], "smcts-harness");
    assert_eq!(parsed[0]["data"]["fields"]["level"], "info");
    assert_eq!(parsed[0]["data"]["fields"]["solved"], true);

    assert_eq!(parsed[1]["data"]["kind"], "event");
    assert_eq!(parsed[1]["data"]["name"], "resume");

    assert_eq!(parsed[2]["data"]["kind"], "agent_run");
    assert_eq!(parsed[2]["data"]["agent"], "smcts-harness");
    assert_eq!(parsed[2]["data"]["run_id"], "ep-1");
    assert_eq!(parsed[2]["data"]["duration_ns"], 42_000_000);
    assert_eq!(parsed[2]["data"]["status"], "ok");

    assert_eq!(parsed[3]["command"], "flush");
    assert_eq!(parsed[3]["timeout_ms"], 2000);

    let cli_capture = dir.join("cli_captured.jsonl");
    let cli_script = dir.join("cli_adapter.sh");
    write_lockstep_mock_adapter(&cli_script, None, &cli_capture);

    let out = Command::new(env!("CARGO_BIN_EXE_smcts"))
        .env("FABRIC_ADAPTER", &cli_script)
        .args([
            "run",
            "--env",
            "zendo",
            "--task",
            "SingleFeature",
            "--config",
            "A3",
            "--epsilon",
            "0",
            "--budget",
            "64",
            "--seed",
            "0",
            "--spindle-socket",
            sock_path.to_str().expect("utf8 sock"),
        ])
        .output()
        .expect("run smcts --spindle-socket");
    assert!(out.status.success());

    let cli_raw = fs::read_to_string(&cli_capture).expect("read cli captured");
    let cli_vals: Vec<serde_json::Value> = cli_raw
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("valid cli json"))
        .collect();
    for v in &cli_vals {
        assert_strict_fabric_line(v);
    }
    assert!(cli_vals.iter().any(
        |v| v["data"]["kind"] == "json_log" && v["data"]["fields"]["source"] == "smcts-harness"
    ));
    assert!(
        cli_vals
            .iter()
            .any(|v| v["data"]["kind"] == "event" && v["data"]["name"] == "episode_complete")
    );
    assert!(cli_vals.iter().any(|v| {
        v["data"]["kind"] == "agent_run"
            && v["data"]["agent"] == "smcts-harness"
            && v["data"]["status"] == "ok"
    }));
    assert!(
        cli_vals
            .iter()
            .any(|v| v["data"]["kind"] == "metric" && v["data"]["name"] == "smcts.episode.solved")
    );
    assert!(
        cli_vals
            .iter()
            .any(|v| v["command"] == "flush" && v["timeout_ms"] == 2000)
    );

    let _ = fs::remove_dir_all(&dir);
}
