use serde_json::{Map, Value};
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const MAX_FRAME: usize = 65_536;
const MAX_FIELD_KEYS: usize = 64;
const MAX_INNER_DEPTH: usize = 13;
const MAX_BUDGET: usize = 4_096;

pub(crate) enum RecordReply {
    Accepted,
    Retryable(String),
    Rejected(String),
    Closed(String),
    Error(String),
}

pub(crate) fn now_ns() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos().min(u128::from(u64::MAX)) as u64)
}

pub(crate) fn truncate_utf8(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

pub(crate) fn sanitize_text(s: &str, max_bytes: usize, fallback: &str) -> String {
    let cleaned: String = s.chars().filter(|&c| c != '\0').collect();
    let trimmed = truncate_utf8(&cleaned, max_bytes);
    if trimmed.is_empty() {
        truncate_utf8(fallback, max_bytes).to_string()
    } else {
        trimmed.to_string()
    }
}

fn sanitize_map(
    obj: &Map<String, Value>,
    depth: usize,
    max_keys: usize,
    skip_meta: bool,
    budget: &mut usize,
    bytes: &mut usize,
) -> Map<String, Value> {
    let mut out = Map::new();
    for (k, val) in obj {
        if out.len() >= max_keys || *budget == 0 {
            break;
        }
        let cleaned_k: String = k.chars().filter(|&c| c != '\0').collect();
        let key = truncate_utf8(&cleaned_k, 256).to_string();
        let reserved = skip_meta && (key == "source" || key == "level");
        if key.is_empty() || reserved || bytes.saturating_add(key.len()) > MAX_FRAME {
            continue;
        }
        *bytes = bytes.saturating_add(key.len());
        out.insert(key, sanitize_json_value(val, depth, budget, bytes));
    }
    out
}

fn sanitize_json_value(v: &Value, depth: usize, budget: &mut usize, bytes: &mut usize) -> Value {
    if *budget == 0 {
        return Value::Null;
    }
    *budget -= 1;
    match v {
        Value::Null | Value::Bool(_) | Value::Number(_) => v.clone(),
        Value::String(s) => {
            let cleaned: String = s.chars().filter(|&c| c != '\0').collect();
            let avail = MAX_FRAME.saturating_sub(*bytes).min(32_768);
            let out = truncate_utf8(&cleaned, avail).to_string();
            *bytes = bytes.saturating_add(out.len());
            Value::String(out)
        }
        Value::Array(arr) if depth < MAX_INNER_DEPTH => {
            let mut out = Vec::with_capacity(arr.len().min(MAX_FIELD_KEYS));
            for item in arr.iter().take(MAX_FIELD_KEYS) {
                if *budget == 0 {
                    break;
                }
                out.push(sanitize_json_value(item, depth + 1, budget, bytes));
            }
            Value::Array(out)
        }
        Value::Object(obj) if depth < MAX_INNER_DEPTH => Value::Object(sanitize_map(
            obj,
            depth + 1,
            MAX_FIELD_KEYS,
            false,
            budget,
            bytes,
        )),
        _ => Value::Null,
    }
}

pub(crate) fn build_json_log_command(source: &str, level: &str, fields: Value) -> Value {
    let src = sanitize_text(source, 32_768, "smcts-harness");
    let lvl = sanitize_text(level, 32_768, "info");
    let mut budget = MAX_BUDGET.saturating_sub(2);
    let mut bytes = "source".len() + src.len() + "level".len() + lvl.len();
    let max_extra = MAX_FIELD_KEYS.saturating_sub(2);
    let mut map = match fields {
        Value::Object(ref obj) => sanitize_map(obj, 0, max_extra, true, &mut budget, &mut bytes),
        Value::Null => Map::new(),
        other => {
            let mut m = Map::new();
            if bytes.saturating_add("payload".len()) <= MAX_FRAME && budget > 0 {
                bytes = bytes.saturating_add("payload".len());
                m.insert(
                    "payload".into(),
                    sanitize_json_value(&other, 0, &mut budget, &mut bytes),
                );
            }
            m
        }
    };

    map.insert("source".to_string(), Value::String(src));
    map.insert("level".to_string(), Value::String(lvl));
    serde_json::json!({
        "command": "record",
        "timestamp_ns": now_ns(),
        "data": { "kind": "json_log", "fields": Value::Object(map) }
    })
}

pub(crate) fn build_event_command(name: &str, attrs: Value) -> Value {
    let ev_name = sanitize_text(name, 256, "event");
    let raw_msg = match attrs {
        Value::String(s) => s,
        other => serde_json::to_string(&other).unwrap_or_default(),
    };
    let ev_msg = sanitize_text(&raw_msg, 32_768, "empty");
    serde_json::json!({
        "command": "record",
        "timestamp_ns": now_ns(),
        "data": { "kind": "event", "name": ev_name, "message": ev_msg }
    })
}

fn check_text(s: &str, max_bytes: usize, label: &str) -> Result<(), String> {
    if !s.is_empty() && s.len() <= max_bytes && !s.contains('\0') {
        Ok(())
    } else {
        Err(format!("invalid {label} (empty, >{max_bytes}B, or NUL)"))
    }
}

pub(crate) fn build_agent_run_command(
    agent: &str,
    run_id: &str,
    duration_ns: u64,
    status: &str,
) -> Result<Value, String> {
    check_text(agent, 256, "agent_run.agent")?;
    check_text(run_id, 128, "agent_run.run_id")?;
    if !matches!(status, "ok" | "error" | "cancelled") {
        return Err(format!("invalid agent_run.status `{status}`"));
    }
    Ok(serde_json::json!({
        "command": "record",
        "timestamp_ns": now_ns(),
        "data": { "kind": "agent_run", "agent": agent, "run_id": run_id, "duration_ns": duration_ns, "status": status }
    }))
}

pub(crate) fn build_metric_command(
    name: &str,
    unit: &str,
    value: f64,
    metric_type: &str,
    reset: bool,
) -> Result<Value, String> {
    check_text(name, 256, "metric.name")?;
    check_text(unit, 64, "metric.unit")?;
    if !value.is_finite() {
        return Err("invalid metric.value (non-finite)".to_string());
    }
    if !matches!(metric_type, "counter" | "gauge") {
        return Err(format!("invalid metric.metric_type `{metric_type}`"));
    }
    if metric_type == "counter" && value < 0.0 {
        return Err("invalid counter metric.value (< 0)".to_string());
    }
    Ok(serde_json::json!({
        "command": "record",
        "timestamp_ns": now_ns(),
        "data": { "kind": "metric", "name": name, "unit": unit, "value": value, "metric_type": metric_type, "reset": reset }
    }))
}

pub(crate) fn read_stdout_loop(stdout: ChildStdout, tx: mpsc::Sender<Result<String, String>>) {
    let mut reader = BufReader::new(stdout);
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_until(b'\n', &mut buf) {
            Ok(0) => break,
            Ok(_)
                if tx
                    .send(Ok(String::from_utf8_lossy(&buf).into_owned()))
                    .is_err() =>
            {
                break;
            }
            Ok(_) => {}
            Err(e) => {
                let _ = tx.send(Err(e.to_string()));
                break;
            }
        }
    }
}

fn json_err_str(err: &Value) -> String {
    err.as_str()
        .map(str::to_string)
        .unwrap_or_else(|| err.to_string())
}

pub(crate) fn spawn_adapter_with_retry(adapter: &str, sock: &Path) -> Result<Child, String> {
    for attempt in 0..6 {
        let mut cmd = Command::new(adapter);
        cmd.args([sock.as_os_str(), "smcts-harness".as_ref()])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());
        match cmd.spawn() {
            Ok(child) => return Ok(child),
            Err(e) if e.raw_os_error() == Some(26) && attempt < 5 => {
                thread::sleep(Duration::from_millis(5));
            }
            Err(e) => return Err(e.to_string()),
        }
    }
    Err("ETXTBSY retry budget exhausted".to_string())
}

pub(crate) fn parse_record_reply(reply_line: &str) -> RecordReply {
    let val = match serde_json::from_str::<Value>(reply_line.trim()) {
        Ok(v) => v,
        Err(e) => return RecordReply::Error(format!("invalid adapter JSON reply: {e}")),
    };
    if let Some(adm) = val.get("admission") {
        if adm.get("accepted").is_some() {
            return RecordReply::Accepted;
        }
        if let Some(kind) = adm.as_str() {
            return match kind {
                "contended" | "full" => RecordReply::Retryable(kind.to_string()),
                "invalid" | "too_large" => RecordReply::Rejected(format!("admission `{kind}`")),
                "closed" | "exhausted" | "expired" => {
                    RecordReply::Closed(format!("admission `{kind}`"))
                }
                other => RecordReply::Error(format!("unknown admission `{other}`")),
            };
        }
    }
    if val.get("admissions").is_some() && val.get("error").is_none() {
        return RecordReply::Accepted;
    }
    let err_msg = val
        .get("error")
        .map(json_err_str)
        .unwrap_or_else(|| format!("unexpected reply: {}", reply_line.trim()));
    RecordReply::Error(err_msg)
}

pub(crate) fn parse_flush_reply(reply_line: &str) -> Result<(), (bool, String)> {
    match serde_json::from_str::<Value>(reply_line.trim()) {
        Ok(val) if val.get("receipt").is_some() => Ok(()),
        Ok(val) => Err((
            false,
            val.get("error")
                .map(json_err_str)
                .unwrap_or_else(|| format!("unexpected flush reply: {}", reply_line.trim())),
        )),
        Err(e) => Err((true, format!("invalid flush reply JSON: {e}"))),
    }
}

pub(crate) fn drain_eof_replies(
    rx: &mpsc::Receiver<Result<String, String>>,
    eof_confirmed: &mut bool,
    errors: &mut u64,
    last_error: &mut Option<String>,
) {
    let deadline = Instant::now() + Duration::from_millis(2500);
    while let Some(rem) = deadline.checked_duration_since(Instant::now()) {
        let Ok(Ok(line)) = rx.recv_timeout(rem) else {
            break;
        };
        let Ok(val) = serde_json::from_str::<Value>(line.trim()) else {
            continue;
        };
        if val.get("eof_receipt").is_some() {
            *eof_confirmed = true;
            break;
        }
        if let Some(err) = val.get("error") {
            let msg = json_err_str(err);
            eprintln!("smcts spindle: eof error: {msg}");
            *errors += 1;
            *last_error = Some(msg);
            if val.get("at").and_then(|v| v.as_str()) == Some("eof") {
                break;
            }
        }
    }
}

pub(crate) fn wait_child_bounded(mut child: Child) {
    let deadline = Instant::now() + Duration::from_millis(500);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
            Ok(None) | Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
        }
    }
}
