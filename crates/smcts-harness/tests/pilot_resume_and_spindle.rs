use smcts_harness::pilot::{PilotOptions, run_pilot, run_pilot_with_options};
use smcts_harness::report::load_records_from_dir;
use smcts_harness::spindle::SpindleSink;
use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("smcts_res_sp_{}_{}", std::process::id(), tag));
    if dir.exists() {
        let _ = fs::remove_dir_all(&dir);
    }
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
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

    // Simulate preemption after the first 25 valid lines + a half-written corrupted line.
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
        // Truncated trailing JSON line (no newline, malformed JSON)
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
    sink.record_agent_run("run-0", "ok", serde_json::json!({"solved": true}));
    sink.flush(2000);
    sink.finish();
}

#[test]
fn spindle_sink_emits_valid_fabric_o11y_jsonl_and_flush_to_mock_adapter() {
    let dir = temp_dir("spindle_mock");
    let capture_file = dir.join("captured.jsonl");
    let mock_script = dir.join("mock_adapter.sh");
    let sock_path = dir.join("spindle.sock");
    fs::write(&sock_path, b"").expect("create dummy sock path");

    let script_body = format!(
        "#!/bin/sh\necho \"$1|$2\" > \"{}\"\ncat >> \"{}\"\n",
        dir.join("args.txt").display(),
        capture_file.display()
    );
    fs::write(&mock_script, script_body).expect("write mock adapter script");
    let mut perms = fs::metadata(&mock_script)
        .expect("stat script")
        .permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&mock_script, perms).expect("chmod +x script");

    {
        let mut sink = SpindleSink::connect_with_adapter(
            Some(&sock_path),
            Some(mock_script.to_str().expect("utf8 script")),
        );
        assert!(sink.is_active());
        sink.record_json_log("smcts-harness", "info", serde_json::json!({"solved": true}));
        sink.record_event("resume", serde_json::json!({"skipped": 10}));
        sink.record_agent_run("ep-1", "completed", serde_json::json!({"steps": 12}));
        sink.flush(2000);
        sink.finish();
    }

    let args_txt = fs::read_to_string(dir.join("args.txt")).expect("read adapter args");
    assert_eq!(
        args_txt.trim(),
        format!("{}|smcts-harness", sock_path.display())
    );

    let captured = fs::read_to_string(&capture_file).expect("read captured jsonl");
    let lines: Vec<&str> = captured.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(lines.len(), 4);

    let v0: serde_json::Value = serde_json::from_str(lines[0]).expect("line 0 json");
    assert_eq!(v0["command"], "record");
    assert!(v0["timestamp_ns"].as_u64().is_some());
    assert_eq!(v0["data"]["kind"], "json_log");

    let v1: serde_json::Value = serde_json::from_str(lines[1]).expect("line 1 json");
    assert_eq!(v1["command"], "record");
    assert_eq!(v1["data"]["kind"], "event");

    let v2: serde_json::Value = serde_json::from_str(lines[2]).expect("line 2 json");
    assert_eq!(v2["command"], "record");
    assert_eq!(v2["data"]["kind"], "agent_run");

    let v3: serde_json::Value = serde_json::from_str(lines[3]).expect("line 3 json");
    assert_eq!(v3["command"], "flush");
    assert_eq!(v3["timeout_ms"], 2000);

    // Also test CLI subprocess with FABRIC_ADAPTER env var & --spindle-socket.
    let cli_capture = dir.join("cli_captured.jsonl");
    let cli_script = dir.join("cli_adapter.sh");
    fs::write(
        &cli_script,
        format!("#!/bin/sh\ncat >> \"{}\"\n", cli_capture.display()),
    )
    .expect("write cli mock");
    let mut cperms = fs::metadata(&cli_script)
        .expect("stat cli mock")
        .permissions();
    cperms.set_mode(0o755);
    fs::set_permissions(&cli_script, cperms).expect("chmod cli mock");

    let bin = env!("CARGO_BIN_EXE_smcts");
    let out = Command::new(bin)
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

    let cli_lines = fs::read_to_string(&cli_capture).expect("read cli captured");
    assert!(cli_lines.contains("\"kind\":\"json_log\""));
    assert!(cli_lines.contains("\"kind\":\"agent_run\""));
    assert!(cli_lines.contains("\"command\":\"flush\""));

    let _ = fs::remove_dir_all(&dir);
}
