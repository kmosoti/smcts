use crate::spindle_wire::{
    MAX_FRAME, RecordReply, build_agent_run_command, build_event_command, build_json_log_command,
    build_metric_command, drain_eof_replies, parse_flush_reply, parse_record_reply,
    read_stdout_loop, spawn_adapter_with_retry, wait_child_bounded,
};
use std::io::{BufWriter, Write};
use std::path::Path;
use std::process::{Child, ChildStdin};
use std::sync::mpsc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

const MAX_ADMISSION_RETRIES: usize = 4;
const RETRY_BACKOFF_MS: [u64; MAX_ADMISSION_RETRIES] = [10, 20, 40, 80];
const RECORD_REPLY_TIMEOUT_MS: u64 = 500;
const MAX_CONSECUTIVE_TRANSIENT: u32 = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RecordOutcome {
    Accepted,
    Transient,
    Rejected,
    Inactive,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpindleStats {
    pub accepted: u64,
    pub retried: u64,
    pub rejected: u64,
    pub errors: u64,
    pub flushes: u64,
    pub eof_confirmed: bool,
    pub last_error: Option<String>,
}

pub struct SpindleSink {
    child: Option<Child>,
    stdin: Option<BufWriter<ChildStdin>>,
    stdout_rx: Option<mpsc::Receiver<Result<String, String>>>,
    stdout_thread: Option<JoinHandle<()>>,
    stats: SpindleStats,
    consecutive_transient: u32,
    warned: bool,
    flushed_clean: bool,
}

pub use crate::pilot_live::resolve_spindle_socket;

impl SpindleSink {
    #[must_use]
    pub fn inactive() -> Self {
        Self {
            child: None,
            stdin: None,
            stdout_rx: None,
            stdout_thread: None,
            stats: SpindleStats::default(),
            consecutive_transient: 0,
            warned: false,
            flushed_clean: true,
        }
    }

    #[must_use]
    pub fn connect(socket_path: Option<&Path>) -> Self {
        Self::connect_with_adapter(socket_path, None)
    }

    #[must_use]
    pub fn connect_with_adapter(
        socket_path: Option<&Path>,
        adapter_override: Option<&str>,
    ) -> Self {
        let Some(sock) = socket_path else {
            return Self::inactive();
        };
        let env_adapter = std::env::var("FABRIC_ADAPTER")
            .ok()
            .filter(|s| !s.trim().is_empty());
        let using_default = adapter_override.is_none() && env_adapter.is_none();
        let adapter = adapter_override
            .map(str::to_string)
            .or(env_adapter)
            .unwrap_or_else(|| "fabric-adapter".to_string());
        let mut s = Self::inactive();
        if using_default && !sock.exists() {
            eprintln!(
                "smcts spindle: socket {} absent; continuing without sink",
                sock.display()
            );
            s.warned = true;
            return s;
        }
        let mut child = match spawn_adapter_with_retry(&adapter, sock) {
            Ok(c) => c,
            Err(e) => {
                eprintln!(
                    "smcts spindle: failed to spawn `{adapter}` ({e}); continuing without sink"
                );
                s.warned = true;
                return s;
            }
        };
        let stdin = child.stdin.take().map(BufWriter::new);
        let (stdout_rx, stdout_thread) = child.stdout.take().map_or((None, None), |out| {
            let (tx, rx) = mpsc::channel();
            let jh = thread::spawn(move || read_stdout_loop(out, tx));
            (Some(rx), Some(jh))
        });
        s.child = Some(child);
        s.stdin = stdin;
        s.stdout_rx = stdout_rx;
        s.stdout_thread = stdout_thread;
        s
    }

    #[must_use]
    pub fn is_active(&self) -> bool {
        self.stdin.is_some() && self.stdout_rx.is_some()
    }

    #[must_use]
    pub fn stats(&self) -> &SpindleStats {
        &self.stats
    }

    #[must_use]
    pub fn last_error(&self) -> Option<&str> {
        self.stats.last_error.as_deref()
    }

    fn fail(&mut self, is_err: bool, disable: bool, msg: String) {
        if is_err {
            if !self.warned {
                eprintln!("smcts spindle: {msg}");
                self.warned = true;
            }
            self.stats.errors += 1;
        } else {
            eprintln!("smcts spindle: rejected: {msg}");
            self.stats.rejected += 1;
        }
        self.stats.last_error = Some(msg);
        if disable {
            self.stdin = None;
        }
    }

    fn write_and_recv(&mut self, line: &str, wait_ms: u64) -> Option<String> {
        let writer = self.stdin.as_mut()?;
        if writeln!(writer, "{line}").is_err() || writer.flush().is_err() {
            self.fail(true, true, "pipe write failed; disabling sink".into());
            return None;
        }
        let Some(rx) = self.stdout_rx.as_ref() else {
            self.stdin = None;
            return None;
        };
        match rx.recv_timeout(Duration::from_millis(wait_ms)) {
            Ok(Ok(reply)) => Some(reply),
            Ok(Err(e)) => {
                self.fail(true, true, format!("stdout read error: {e}"));
                None
            }
            Err(_) => {
                self.fail(true, true, "reply timeout; disabling sink".into());
                None
            }
        }
    }

    fn send_record(&mut self, msg: &serde_json::Value) -> RecordOutcome {
        if !self.is_active() {
            return RecordOutcome::Inactive;
        }
        let Ok(line) = serde_json::to_string(msg) else {
            self.fail(false, false, "serialize spindle record failed".into());
            return RecordOutcome::Rejected;
        };
        if line.len() > MAX_FRAME {
            self.fail(
                false,
                false,
                format!("frame {}B > {MAX_FRAME}B", line.len()),
            );
            return RecordOutcome::Rejected;
        }
        self.flushed_clean = false;
        let backoffs = RETRY_BACKOFF_MS.into_iter().map(Some).chain([None]);
        for backoff in backoffs {
            let Some(reply_line) = self.write_and_recv(&line, RECORD_REPLY_TIMEOUT_MS) else {
                return RecordOutcome::Inactive;
            };
            match parse_record_reply(&reply_line) {
                RecordReply::Accepted => {
                    self.stats.accepted += 1;
                    self.consecutive_transient = 0;
                    return RecordOutcome::Accepted;
                }
                RecordReply::Retryable(_) if backoff.is_some() => {
                    self.stats.retried += 1;
                    thread::sleep(Duration::from_millis(backoff.unwrap_or(0)));
                }
                RecordReply::Retryable(k) => {
                    self.consecutive_transient = self.consecutive_transient.saturating_add(1);
                    let trip = self.consecutive_transient >= MAX_CONSECUTIVE_TRANSIENT;
                    let msg = if trip {
                        format!("admission `{k}` x{MAX_CONSECUTIVE_TRANSIENT}; circuit breaker")
                    } else {
                        format!("admission `{k}` after {MAX_ADMISSION_RETRIES} retries")
                    };
                    self.fail(trip, trip, msg);
                    return if trip {
                        RecordOutcome::Inactive
                    } else {
                        RecordOutcome::Transient
                    };
                }
                RecordReply::Rejected(m) => {
                    self.fail(false, false, m);
                    return RecordOutcome::Rejected;
                }
                RecordReply::Closed(m) => {
                    self.fail(false, true, m);
                    return RecordOutcome::Inactive;
                }
                RecordReply::Error(m) => {
                    eprintln!("smcts spindle: adapter error: {m}");
                    self.stats.errors += 1;
                    self.stats.last_error = Some(m);
                    return RecordOutcome::Rejected;
                }
            }
        }
        RecordOutcome::Transient
    }

    fn send_validated(&mut self, built: Result<serde_json::Value, String>) {
        if !self.is_active() {
            return;
        }
        match built {
            Ok(msg) => {
                let _ = self.send_record(&msg);
            }
            Err(err) => self.fail(false, false, err),
        }
    }

    pub(crate) fn record_json_log_checked(
        &mut self,
        source: &str,
        level: &str,
        fields: serde_json::Value,
    ) -> RecordOutcome {
        self.send_record(&build_json_log_command(source, level, fields))
    }

    pub fn record_json_log(&mut self, source: &str, level: &str, fields: serde_json::Value) {
        let _ = self.record_json_log_checked(source, level, fields);
    }

    pub(crate) fn record_event_checked(
        &mut self,
        name: &str,
        attrs: serde_json::Value,
    ) -> RecordOutcome {
        self.send_record(&build_event_command(name, attrs))
    }

    pub fn record_event(&mut self, name: &str, attrs: serde_json::Value) {
        let _ = self.record_event_checked(name, attrs);
    }

    pub fn record_agent_run(&mut self, agent: &str, run_id: &str, duration_ns: u64, status: &str) {
        self.send_validated(build_agent_run_command(agent, run_id, duration_ns, status));
    }

    pub fn record_metric(
        &mut self,
        name: &str,
        unit: &str,
        value: f64,
        metric_type: &str,
        reset: bool,
    ) {
        self.send_validated(build_metric_command(name, unit, value, metric_type, reset));
    }

    pub fn flush(&mut self, timeout_ms: u64) {
        if !self.is_active() {
            return;
        }
        let Ok(line) = serde_json::to_string(
            &serde_json::json!({"command": "flush", "timeout_ms": timeout_ms}),
        ) else {
            return;
        };
        let Some(reply_line) =
            self.write_and_recv(&line, timeout_ms.min(30_000).saturating_add(1_000))
        else {
            return;
        };
        match parse_flush_reply(&reply_line) {
            Ok(()) => {
                self.stats.flushes += 1;
                self.flushed_clean = true;
            }
            Err((true, msg)) => self.fail(true, false, msg),
            Err((false, msg)) => {
                self.stats.errors += 1;
                self.stats.last_error = Some(msg);
            }
        }
    }

    pub fn finish(&mut self) {
        let had_stdin = self.stdin.is_some();
        if had_stdin {
            if !self.flushed_clean {
                self.flush(2000);
            }
            self.stdin.take();
        }
        if had_stdin && let Some(rx) = self.stdout_rx.as_ref() {
            drain_eof_replies(
                rx,
                &mut self.stats.eof_confirmed,
                &mut self.stats.errors,
                &mut self.stats.last_error,
            );
        }
        self.stdout_rx.take();
        if let Some(child) = self.child.take() {
            wait_child_bounded(child);
        }
        if let Some(jh) = self.stdout_thread.take() {
            let _ = jh.join();
        }
    }
}

impl Drop for SpindleSink {
    fn drop(&mut self) {
        self.finish();
    }
}
