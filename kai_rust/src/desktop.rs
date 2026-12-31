use super::*;
use std::os::windows::ffi::OsStrExt;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetForegroundWindow, GetWindowTextW, PeekMessageW, MSG, PM_REMOVE, WM_HOTKEY,
};
#[link(name = "kernel32")]
extern "system" {
    fn FindFirstChangeNotificationW(path: *const u16, tree: i32, filter: u32) -> isize;
    fn FindNextChangeNotification(handle: isize) -> i32;
    fn FindCloseChangeNotification(handle: isize) -> i32;
    fn WaitForSingleObject(handle: isize, ms: u32) -> u32;
}
static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
pub fn log(message: &str) {
    use std::io::Write;
    let mut lines = LOG.lock().unwrap();
    let sec = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let entry = format!("{sec}  {}", message.chars().take(360).collect::<String>());
    lines.insert(0, entry.clone());
    lines.truncate(80);
    let f = progress::progress_path().with_file_name("kai_diagnostics.log");
    if f.metadata().map(|m| m.len() > 256000).unwrap_or(false) {
        let _ = std::fs::rename(&f, f.with_extension("log.1"));
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(f)
    {
        let _ = writeln!(file, "{entry}");
    }
}
pub fn log_text() -> String {
    json!(LOG.lock().unwrap().clone()).to_string()
}
pub fn watch(
    prefs: Arc<Mutex<Progress>>,
    proxy: EventLoopProxy<UserEvent>,
    warning: Arc<Mutex<Option<String>>>,
) {
    let config = prefs.clone();
    let events = proxy.clone();
    thread::spawn(move || {
        watch_folder(config, || events.send_event(UserEvent::SaveChanged).is_ok())
    });
    // Periodic 5-minute save bit-diff check (compares current vs previous save scenario flags)
    let diff_prefs = prefs.clone();
    let diff_proxy = proxy.clone();
    thread::spawn(move || loop {
        thread::sleep(Duration::from_secs(300));
        let (root, slot) = {
            let p = diff_prefs.lock().unwrap();
            (p.save_root.clone(), p.slot.clone())
        };
        if let Some(flipped) = save_sync::check_latest_flag_diff(&root, &slot) {
            if !flipped.is_empty() {
                let _ = diff_proxy.send_event(UserEvent::SaveChanged);
            }
        }
    });
    thread::spawn(move || unsafe {
        let mut prev = [0, 0];
        let mut timer = Instant::now();
        let mut last = None;
        let mut following = false;
        loop {
            if Instant::now() >= timer {
                timer = Instant::now() + Duration::from_millis(200);
                let (keys, follow, title) = {
                    let p = prefs.lock().unwrap();
                    (
                        p.keys,
                        p.options["follow"] == true,
                        p.options["gameTitle"]
                            .as_str()
                            .unwrap_or("")
                            .trim()
                            .to_lowercase(),
                    )
                };
                if keys != prev {
                    for i in 1..=2 {
                        UnregisterHotKey(std::ptr::null_mut(), i);
                    }
                    let mut bad = vec![];
                    for (i, k) in keys.iter().enumerate() {
                        if RegisterHotKey(std::ptr::null_mut(), 1 + i as i32, 0x4000, 111 + *k) == 0
                        {
                            bad.push(format!("F{k}"));
                        }
                    }
                    prev = keys;
                    let msg = if bad.is_empty() {
                        None
                    } else {
                        Some(format!(
                            "Hotkey unavailable: {}. Choose another key.",
                            bad.join(", ")
                        ))
                    };
                    *warning.lock().unwrap() = msg.clone();
                    if let Some(t) = msg {
                        log(&t);
                        let _ = proxy.send_event(UserEvent::HotkeyConflict(t));
                    }
                }
                if follow {
                    let hwnd = GetForegroundWindow();
                    let mut buf = [0u16; 512];
                    let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), 512);
                    let name = String::from_utf16_lossy(&buf[..len.max(0) as usize]).to_lowercase();
                    let game = if title.is_empty() {
                        [
                            "beyond the horizon",
                            "kai no kiseki",
                            "界の軌跡",
                            "界之軌跡",
                        ]
                        .iter()
                        .any(|k| name.contains(k))
                    } else {
                        name.contains(&title)
                    };
                    let mut rect: RECT = std::mem::zeroed();
                    let mut pt: POINT = std::mem::zeroed();
                    if !name.contains("hud overlay")
                        && !name.contains("offline glossary")
                        && !name.is_empty()
                    {
                        let geo = if game
                            && GetClientRect(hwnd, &mut rect) != 0
                            && ClientToScreen(hwnd, &mut pt) != 0
                            && rect.right > 0
                            && rect.bottom > 0
                        {
                            Some((pt.x, pt.y, rect.right as u32, rect.bottom as u32))
                        } else {
                            None
                        };
                        if last != Some(geo) || !following {
                            let _ = proxy.send_event(UserEvent::Follow(geo));
                            last = Some(geo);
                        }
                    }
                } else if following {
                    let _ = proxy.send_event(UserEvent::Follow(Some((0, 0, 0, 0))));
                    last = None;
                }
                following = follow;
            }
            let mut m: MSG = std::mem::zeroed();
            while PeekMessageW(
                &mut m,
                std::ptr::null_mut(),
                WM_HOTKEY,
                WM_HOTKEY,
                PM_REMOVE,
            ) != 0
            {
                if proxy
                    .send_event(if m.wParam == 1 {
                        UserEvent::ToggleClickThrough
                    } else {
                        UserEvent::ToggleHudVisible
                    })
                    .is_err()
                {
                    return;
                }
            }
            thread::sleep(Duration::from_millis(35));
        }
    });
}

fn watch_folder(config: Arc<Mutex<Progress>>, mut notify: impl FnMut() -> bool) {
    unsafe {
        let mut handle = -1isize;
        let mut prior = None;
        let mut pending = None;
        let mut retry = Instant::now();
        let mut check = Instant::now();
        loop {
            let (root, slot, on, mins) = {
                let p = config.lock().unwrap();
                (
                    p.save_root.clone(),
                    p.slot.clone(),
                    p.options["live"] != false && p.sync_interval_min > 0,
                    p.sync_interval_min,
                )
            };
            let current = (root.clone(), slot, on, mins);
            let now = Instant::now();
            if prior.as_ref() != Some(&current) {
                if handle != -1 {
                    FindCloseChangeNotification(handle);
                    handle = -1;
                }
                prior = Some(current);
                pending = None;
                retry = now;
                check = now + Duration::from_secs(mins as u64 * 60);
            }
            if on && handle == -1 && now >= retry {
                retry = now + Duration::from_secs(8);
                let dir = save_sync::save_folder(&root);
                if dir.is_dir() {
                    let name: Vec<u16> = dir.as_os_str().encode_wide().chain([0]).collect();
                    handle = FindFirstChangeNotificationW(name.as_ptr(), 1, 1 | 2 | 8 | 16);
                    if handle == -1 {
                        log("Save watch unavailable, using interval");
                    }
                }
            }
            if handle != -1 {
                match WaitForSingleObject(handle, 200) {
                    0 => {
                        pending = Some(Instant::now() + Duration::from_millis(850));
                        if FindNextChangeNotification(handle) == 0 {
                            FindCloseChangeNotification(handle);
                            handle = -1;
                        }
                    }
                    258 => (),
                    _ => {
                        FindCloseChangeNotification(handle);
                        handle = -1;
                    }
                }
            } else {
                thread::sleep(Duration::from_millis(400));
            }
            if mins > 0 && (pending.is_some_and(|t| Instant::now() >= t) || now >= check) {
                pending = None;
                check = now + Duration::from_secs(mins as u64 * 60);
                if !notify() {
                    break;
                }
            }
        }
        if handle != -1 {
            FindCloseChangeNotification(handle);
        }
    }
}
#[test]
fn native_file_event() {
    use std::fs;
    let temp = std::env::temp_dir().join(format!(
        "kai-watch-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&temp).unwrap();
    fs::create_dir(temp.join("saveTest")).unwrap();
    let p = Progress {
        save_root: temp.display().to_string(),
        sync_interval_min: 10,
        ..Progress::default()
    };
    let (tx, rx) = std::sync::mpsc::channel();
    let worker = thread::spawn(move || {
        watch_folder(Arc::new(Mutex::new(p)), || {
            let _ = tx.send(());
            false
        })
    });
    thread::sleep(Duration::from_millis(450));
    let f = temp.join("saveTest/user.dat");
    fs::write(&f, b"first").unwrap();
    thread::sleep(Duration::from_millis(110));
    fs::write(&f, b"second").unwrap();
    let start = Instant::now();
    rx.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(start.elapsed() >= Duration::from_millis(650));
    worker.join().unwrap();
    fs::remove_dir_all(&temp).unwrap();
}
