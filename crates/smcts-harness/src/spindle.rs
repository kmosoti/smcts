use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct SpindleSink {
    child: Option<Child>,
    stdin: Option<BufWriter<ChildStdin>>,
    warned: bool,
    flushed_clean: bool,
}

#[must_use]
pub fn resolve_spindle_socket(explicit: Option<&Path>) -> Option<PathBuf> {
    if let Some(p) = explicit {
        return Some(p.to_path_buf());
    }
    std::env::var_os("FABRIC_SPINDLE_SOCKET")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

fn now_ns() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64)
}

impl SpindleSink {
    #[must_use]
    pub fn inactive() -> Self {
        Self {
            child: None,
            stdin: None,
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
        let using_default_adapter = adapter_override.is_none() && env_adapter.is_none();
        let adapter = adapter_override
            .map(str::to_string)
            .or(env_adapter)
            .unwrap_or_else(|| "fabric-adapter".to_string());

        if using_default_adapter && !sock.exists() {
            eprintln!(
                "smcts spindle: socket {} absent; continuing without FabricO11y sink",
                sock.display()
            );
            return Self {
                child: None,
                stdin: None,
                warned: true,
                flushed_clean: true,
            };
        }

        match Command::new(&adapter)
            .arg(sock)
            .arg("smcts-harness")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .spawn()
        {
            Ok(mut child) => {
                let stdin = child.stdin.take().map(BufWriter::new);
                Self {
                    child: Some(child),
                    stdin,
                    warned: false,
                    flushed_clean: true,
                }
            }
            Err(e) => {
                eprintln!(
                    "smcts spindle: failed to spawn `{adapter}` ({e}); continuing without sink"
                );
                Self {
                    child: None,
                    stdin: None,
                    warned: true,
                    flushed_clean: true,
                }
            }
        }
    }

    #[must_use]
    pub fn is_active(&self) -> bool {
        self.stdin.is_some()
    }

    fn write_json(&mut self, msg: &serde_json::Value) {
        let Some(writer) = self.stdin.as_mut() else {
            return;
        };
        let Ok(line) = serde_json::to_string(msg) else {
            return;
        };
        if writeln!(writer, "{line}").is_err() || writer.flush().is_err() {
            if !self.warned {
                eprintln!("smcts spindle: pipe write failed; disabling FabricO11y sink");
                self.warned = true;
            }
            self.stdin = None;
        }
    }

    pub fn record_json_log(&mut self, source: &str, level: &str, fields: serde_json::Value) {
        self.flushed_clean = false;
        self.write_json(&serde_json::json!({
            "command": "record",
            "timestamp_ns": now_ns(),
            "data": {
                "kind": "json_log",
                "source": source,
                "level": level,
                "fields": fields,
            }
        }));
    }

    pub fn record_event(&mut self, name: &str, attrs: serde_json::Value) {
        self.flushed_clean = false;
        self.write_json(&serde_json::json!({
            "command": "record",
            "timestamp_ns": now_ns(),
            "data": {
                "kind": "event",
                "name": name,
                "attrs": attrs,
            }
        }));
    }

    pub fn record_agent_run(&mut self, run_id: &str, status: &str, summary: serde_json::Value) {
        self.flushed_clean = false;
        self.write_json(&serde_json::json!({
            "command": "record",
            "timestamp_ns": now_ns(),
            "data": {
                "kind": "agent_run",
                "run_id": run_id,
                "status": status,
                "summary": summary,
            }
        }));
    }

    pub fn flush(&mut self, timeout_ms: u64) {
        self.write_json(&serde_json::json!({
            "command": "flush",
            "timeout_ms": timeout_ms,
        }));
        self.flushed_clean = true;
    }

    pub fn finish(&mut self) {
        if self.stdin.is_some() {
            if !self.flushed_clean {
                self.flush(2000);
            }
            self.stdin.take();
        }
        if let Some(mut child) = self.child.take() {
            let _ = child.wait();
        }
    }
}

impl Drop for SpindleSink {
    fn drop(&mut self) {
        self.finish();
    }
}
