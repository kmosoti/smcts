use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

pub struct WatchState {
    pub surface_json: String,
    pub surface_rev: u64,
    pub event_lines: VecDeque<(u64, String)>,
    pub event_rev: u64,
}

fn write_http_response(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
) -> std::io::Result<()> {
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()
}

fn handle_sse(
    mut stream: TcpStream,
    tick_ms: u64,
    stop: Arc<AtomicBool>,
    shared: Arc<(Mutex<WatchState>, Condvar)>,
) {
    let head = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\n\r\n";
    if stream.write_all(head.as_bytes()).is_err() {
        return;
    }

    let (mut last_surf_rev, mut last_evt_rev, initial_json) = {
        let Ok(st) = shared.0.lock() else { return };
        (st.surface_rev, st.event_rev, st.surface_json.clone())
    };
    let init_msg = format!("event: surface\ndata: {initial_json}\n\n");
    if stream.write_all(init_msg.as_bytes()).is_err() || stream.flush().is_err() {
        return;
    }

    let mut last_ping = Instant::now();
    while !stop.load(Ordering::Relaxed) {
        let (surf_to_send, evts_to_send) = {
            let Ok(guard) = shared.0.lock() else { break };
            let (guard, _) = match shared
                .1
                .wait_timeout(guard, Duration::from_millis(tick_ms.max(5)))
            {
                Ok(res) => res,
                Err(_) => break,
            };
            let surf = if guard.surface_rev != last_surf_rev {
                last_surf_rev = guard.surface_rev;
                Some(guard.surface_json.clone())
            } else {
                None
            };
            let mut evts = Vec::new();
            if guard.event_rev > last_evt_rev {
                for (rev, line) in &guard.event_lines {
                    if *rev > last_evt_rev {
                        evts.push(line.clone());
                    }
                }
                last_evt_rev = guard.event_rev;
            }
            (surf, evts)
        };

        if let Some(json) = surf_to_send {
            let msg = format!("event: surface\ndata: {json}\n\n");
            if stream.write_all(msg.as_bytes()).is_err() || stream.flush().is_err() {
                break;
            }
            last_ping = Instant::now();
        }
        for line in evts_to_send {
            let msg = format!("event: log\ndata: {line}\n\n");
            if stream.write_all(msg.as_bytes()).is_err() || stream.flush().is_err() {
                return;
            }
            last_ping = Instant::now();
        }
        if last_ping.elapsed() >= Duration::from_secs(5) {
            if stream.write_all(b": keepalive\n\n").is_err() || stream.flush().is_err() {
                break;
            }
            last_ping = Instant::now();
        }
    }
}

pub fn handle_client(
    mut stream: TcpStream,
    html: &str,
    fps: u32,
    tick_ms: u64,
    stop: Arc<AtomicBool>,
    shared: Arc<(Mutex<WatchState>, Condvar)>,
) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let mut reader = BufReader::new(match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    });
    let mut req_line = String::new();
    if reader.read_line(&mut req_line).unwrap_or(0) == 0 {
        return;
    }
    let path = req_line
        .split_whitespace()
        .nth(1)
        .unwrap_or("/")
        .split('?')
        .next()
        .unwrap_or("/");

    match path {
        "/" => {
            let _ = write_http_response(
                &mut stream,
                "200 OK",
                "text/html; charset=utf-8",
                html.as_bytes(),
            );
        }
        "/healthz" => {
            let body = format!("{{\"status\":\"ok\",\"fps\":{fps}}}");
            let _ = write_http_response(&mut stream, "200 OK", "application/json", body.as_bytes());
        }
        "/api/surface" => {
            let json = shared
                .0
                .lock()
                .map_or_else(|_| "{}".to_string(), |s| s.surface_json.clone());
            let _ = write_http_response(&mut stream, "200 OK", "application/json", json.as_bytes());
        }
        "/api/events" => {
            handle_sse(stream, tick_ms, stop, shared);
        }
        "/favicon.ico" => {
            let head =
                "HTTP/1.1 204 No Content\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n";
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.flush();
        }
        _ => {
            let _ = write_http_response(&mut stream, "404 Not Found", "text/plain", b"not found");
        }
    }
}
