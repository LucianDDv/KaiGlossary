//! Zero-dependency native Windows Discord Rich Presence client over `\\.\pipe\discord-ipc-*`.
use serde_json::json;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Default Discord Application Client ID ("The Legend Of Heroes: Trails Beyond The Horizon").
pub const DEFAULT_CLIENT_ID: &str = "1428176936873492501";
/// Official Steam cover art URL for Trails beyond the Horizon (App ID 3316940).
pub const COVER_ART_URL: &str = "https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/3316940/b0313637ada94f14979cf3712552feb50b6aa393/header.jpg?t=1793654761";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresenceUpdate {
    pub enabled: bool,
    pub client_id: String,
    pub details: String,
    pub state: String,
    pub large_text: String,
}

pub struct DiscordRpc {
    tx: Sender<PresenceUpdate>,
}

impl DiscordRpc {
    pub fn start() -> Self {
        let (tx, rx) = mpsc::channel::<PresenceUpdate>();
        thread::spawn(move || worker_loop(rx));
        Self { tx }
    }

    pub fn update(&self, u: PresenceUpdate) {
        let _ = self.tx.send(u);
    }
}

fn connect_pipe() -> Option<File> {
    for idx in 0..10 {
        let path = format!(r"\\.\pipe\discord-ipc-{idx}");
        if let Ok(f) = OpenOptions::new().read(true).write(true).open(&path) {
            return Some(f);
        }
    }
    None
}

fn send_frame(pipe: &mut File, opcode: u32, payload: &str) -> io::Result<()> {
    let bytes = payload.as_bytes();
    let mut hdr = [0u8; 8];
    hdr[0..4].copy_from_slice(&opcode.to_le_bytes());
    hdr[4..8].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
    pipe.write_all(&hdr)?;
    pipe.write_all(bytes)?;
    pipe.flush()
}

fn read_frame(pipe: &mut File) -> io::Result<(u32, String)> {
    let mut hdr = [0u8; 8];
    pipe.read_exact(&mut hdr)?;
    let op = u32::from_le_bytes([hdr[0], hdr[1], hdr[2], hdr[3]]);
    let len = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]) as usize;
    if len > 256 * 1024 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Discord IPC frame too large"));
    }
    let mut buf = vec![0u8; len];
    pipe.read_exact(&mut buf)?;
    Ok((op, String::from_utf8_lossy(&buf).into_owned()))
}

fn handshake(client_id: &str) -> Option<File> {
    let mut pipe = connect_pipe()?;
    let cid = if client_id.trim().is_empty() {
        DEFAULT_CLIENT_ID
    } else {
        client_id.trim()
    };
    let hello = json!({ "v": 1, "client_id": cid }).to_string();
    send_frame(&mut pipe, 0, &hello).ok()?;
    let (op, _) = read_frame(&mut pipe).ok()?;
    if op != 1 {
        return None;
    }
    Some(pipe)
}

fn worker_loop(rx: Receiver<PresenceUpdate>) {
    let started_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut pipe: Option<File> = None;
    let mut active_cid = String::new();
    let mut latest: Option<PresenceUpdate> = None;
    let mut nonce: u64 = 1;

    loop {
        let msg = match rx.recv_timeout(Duration::from_secs(15)) {
            Ok(m) => {
                // Drain queued updates to always send only the freshest state
                let mut cur = m;
                while let Ok(next) = rx.try_recv() {
                    cur = next;
                }
                latest = Some(cur);
                true
            }
            Err(mpsc::RecvTimeoutError::Timeout) => pipe.is_none() && latest.as_ref().is_some_and(|u| u.enabled),
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        };

        if !msg {
            continue;
        }
        let Some(ref u) = latest else {
            continue;
        };

        if !u.enabled {
            if let Some(mut p) = pipe.take() {
                nonce += 1;
                let clear = json!({
                    "cmd": "SET_ACTIVITY",
                    "args": { "pid": std::process::id(), "activity": null },
                    "nonce": format!("kai-clear-{nonce}")
                })
                .to_string();
                let _ = send_frame(&mut p, 1, &clear);
            }
            active_cid.clear();
            continue;
        }

        let cid = if u.client_id.trim().is_empty() {
            DEFAULT_CLIENT_ID.to_string()
        } else {
            u.client_id.trim().to_string()
        };

        if pipe.is_none() || active_cid != cid {
            pipe = handshake(&cid);
            if pipe.is_some() {
                active_cid = cid;
            }
        }

        if let Some(ref mut p) = pipe {
            nonce += 1;
            let payload = json!({
                "cmd": "SET_ACTIVITY",
                "args": {
                    "pid": std::process::id(),
                    "activity": {
                        "details": u.details,
                        "state": u.state,
                        "timestamps": { "start": started_at },
                        "assets": {
                            "large_image": COVER_ART_URL,
                            "large_text": u.large_text
                        }
                    }
                },
                "nonce": format!("kai-{nonce}")
            })
            .to_string();
            if send_frame(p, 1, &payload).is_err() || read_frame(p).is_err() {
                // Discord closed or restarted — drop handle and retry cleanly on next cycle
                pipe = None;
            }
        }
    }
}
