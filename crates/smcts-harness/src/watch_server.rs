use crate::a2ui::bootstrap_frame;
use crate::config::RunSpec;
use crate::pilot::run_single_live;
use crate::watch_http::{WatchState, handle_client};
use crate::watch_spindle::WatchSpindleTailer;
use smcts_core::registers::fnv1a_64;
use std::collections::VecDeque;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::net::{SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, UNIX_EPOCH};

pub const EMBEDDED_INDEX_HTML: &str = include_str!("../assets/web/index.html");

#[derive(Debug, Clone)]
pub struct LiveEpisodeArgs {
    pub spec: RunSpec,
    pub step_delay_ms: u64,
}

#[derive(Debug, Clone)]
pub struct WatchConfig {
    pub watch_path: PathBuf,
    pub port: u16,
    pub fps: u32,
    pub live_episode: Option<LiveEpisodeArgs>,
}

pub struct WatchHandle {
    pub addr: SocketAddr,
    stop: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
}

impl WatchHandle {
    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }

    pub fn run_until_done(mut self) {
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}

impl Drop for WatchHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

fn resolve_watch_paths(watch_path: &Path) -> (PathBuf, PathBuf, PathBuf) {
    let is_json =
        watch_path.extension().and_then(|s| s.to_str()) == Some("json") || watch_path.is_file();
    if is_json {
        let dir = watch_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf();
        (watch_path.to_path_buf(), dir.join("events.jsonl"), dir)
    } else {
        (
            watch_path.join("surface.json"),
            watch_path.join("events.jsonl"),
            watch_path.to_path_buf(),
        )
    }
}

fn file_sig(path: &Path) -> Option<(u128, u64)> {
    let meta = fs::metadata(path).ok()?;
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos());
    Some((mtime, meta.len()))
}

fn compact_valid_json(bytes: &[u8]) -> Option<String> {
    let val: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    serde_json::to_string(&val).ok()
}

fn watcher_loop(
    surface_file: PathBuf,
    events_file: PathBuf,
    tick_ms: u64,
    stop: Arc<AtomicBool>,
    shared: Arc<(Mutex<WatchState>, Condvar)>,
    mut spindle_tailer: WatchSpindleTailer,
) {
    let mut last_sig: Option<(u128, u64, u64)> = None;
    let mut events_offset = 0u64;

    while !stop.load(Ordering::Relaxed) {
        let mut changed = false;
        if let Some((mt, len)) = file_sig(&surface_file) {
            let need_read = last_sig.is_none_or(|(pm, pl, _)| pm != mt || pl != len);
            if need_read && let Ok(bytes) = fs::read(&surface_file) {
                let hash = fnv1a_64(&bytes);
                if last_sig.is_none_or(|(_, _, ph)| ph != hash)
                    && let Some(compact) = compact_valid_json(&bytes)
                    && let Ok(mut st) = shared.0.lock()
                {
                    st.surface_json = compact;
                    st.surface_rev = st.surface_rev.saturating_add(1);
                    changed = true;
                }
                last_sig = Some((mt, len, hash));
            }
        }

        if let Ok(meta) = fs::metadata(&events_file) {
            let len = meta.len();
            if len < events_offset {
                events_offset = 0;
            }
            if len > events_offset
                && let Ok(mut f) = File::open(&events_file)
                && f.seek(SeekFrom::Start(events_offset)).is_ok()
            {
                let mut buf = String::new();
                if f.read_to_string(&mut buf).is_ok() {
                    events_offset = len;
                    if let Ok(mut st) = shared.0.lock() {
                        for line in buf.lines().map(str::trim).filter(|l| !l.is_empty()) {
                            st.event_rev = st.event_rev.saturating_add(1);
                            let rev = st.event_rev;
                            st.event_lines.push_back((rev, line.to_string()));
                            if st.event_lines.len() > 128 {
                                st.event_lines.pop_front();
                            }
                            changed = true;
                        }
                    }
                }
            }
        }

        if changed {
            shared.1.notify_all();
        }
        spindle_tailer.poll();
        thread::sleep(Duration::from_millis(tick_ms));
    }
    spindle_tailer.finish();
}

pub fn start_watch_server(config: WatchConfig) -> Result<WatchHandle, String> {
    start_watch_server_with_spindle(config, None)
}

pub fn start_watch_server_with_spindle(
    config: WatchConfig,
    spindle_socket: Option<PathBuf>,
) -> Result<WatchHandle, String> {
    let fps = config.fps.clamp(1, 60);
    let tick_ms = (1000 / u64::from(fps)).max(1);
    let (surface_file, events_file, live_dir) = resolve_watch_paths(&config.watch_path);
    fs::create_dir_all(&live_dir)
        .map_err(|e| format!("create watch dir {}: {e}", live_dir.display()))?;

    let initial_json = fs::read(&surface_file)
        .ok()
        .and_then(|b| compact_valid_json(&b))
        .unwrap_or_else(|| {
            serde_json::to_string(&bootstrap_frame()).unwrap_or_else(|_| "{}".to_string())
        });

    let listener = TcpListener::bind(("127.0.0.1", config.port))
        .map_err(|e| format!("bind 127.0.0.1:{}: {e}", config.port))?;
    listener
        .set_nonblocking(true)
        .map_err(|e| format!("set_nonblocking: {e}"))?;
    let addr = listener.local_addr().map_err(|e| e.to_string())?;

    let stop = Arc::new(AtomicBool::new(false));
    let shared = Arc::new((
        Mutex::new(WatchState {
            surface_json: initial_json,
            surface_rev: 0,
            event_lines: VecDeque::new(),
            event_rev: 0,
        }),
        Condvar::new(),
    ));

    if let Some(ep) = config.live_episode {
        let ep_dir = live_dir.clone();
        thread::spawn(move || {
            let _ = run_single_live(ep.spec, Some(&ep_dir), ep.step_delay_ms);
        });
    }

    let spindle_tailer = WatchSpindleTailer::new(&live_dir, spindle_socket.as_deref());
    let w_stop = Arc::clone(&stop);
    let w_shared = Arc::clone(&shared);
    let w_join = thread::spawn(move || {
        watcher_loop(
            surface_file,
            events_file,
            tick_ms,
            w_stop,
            w_shared,
            spindle_tailer,
        );
    });

    let a_stop = Arc::clone(&stop);
    let a_shared = Arc::clone(&shared);
    let accept_join = thread::spawn(move || {
        while !a_stop.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, _)) => {
                    let c_stop = Arc::clone(&a_stop);
                    let c_shared = Arc::clone(&a_shared);
                    thread::spawn(move || {
                        handle_client(stream, EMBEDDED_INDEX_HTML, fps, tick_ms, c_stop, c_shared);
                    });
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(10));
                }
                Err(_) => break,
            }
        }
        a_shared.1.notify_all();
        let _ = w_join.join();
    });

    Ok(WatchHandle {
        addr,
        stop,
        join: Some(accept_join),
    })
}
