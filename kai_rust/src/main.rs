#![windows_subsystem = "windows"]

mod assets;
mod desktop;
mod discord;
mod overlay_ui;
mod progress;
mod save_sync;

use assets::{content_type_for, AssetStore};
use progress::{load_progress, save_progress, Progress};
use save_sync::{read_latest_save_snapshot, SaveDb, StageData};
use std::io::Read;
use std::sync::{Arc, Mutex};
use std::thread;
use tao::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::{WindowBuilderExtWindows, WindowExtWindows};
use tao::window::WindowBuilder;
use tiny_http::{Header, Method, Response, Server};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Dwm::{
    DwmEnableBlurBehindWindow, DWM_BB_BLURREGION, DWM_BB_ENABLE, DWM_BLURBEHIND,
};
use windows_sys::Win32::Graphics::Gdi::{CreateRectRgn, DeleteObject};

use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, GetWindowLongPtrW, SetLayeredWindowAttributes, SetWindowLongPtrW,
    SetWindowPos, GWL_EXSTYLE, HWND_TOPMOST, LWA_ALPHA, SM_CXSCREEN, SM_CYSCREEN, SWP_FRAMECHANGED,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_EX_TRANSPARENT,
};
use wry::{Rect, Theme, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows};

fn webview_data_dir() -> std::path::PathBuf {
    let dir = progress::app_data_dir().join("WebView2");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn extract_lead_party(detail: &str) -> Option<String> {
    // detail.json lines look like: " Van \tLv12 Risette \tLv11"
    for line in detail.lines() {
        if let Some(pos) = line.find("Lv") {
            let before = line[..pos].trim();
            let name = before.split_whitespace().last().unwrap_or("").trim();
            let digits: String = line[pos + 2..]
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            if !name.is_empty() && !digits.is_empty() {
                return Some(format!("{name} Lv{digits}"));
            }
        }
    }
    None
}

fn build_discord_presence(p: &Progress, stages: &[StageData]) -> discord::PresenceUpdate {
    let enabled = p.options["discord"] == true;
    let stage_label = stages
        .get(p.stage_idx)
        .map(|s| s.label.as_str())
        .unwrap_or("Trails beyond the Horizon");
    let lead = p
        .snapshot
        .get("lead_party")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let details = if lead.is_empty() {
        stage_label.to_string()
    } else {
        format!("{stage_label} • {lead}")
    };
    let chests_done: usize = stages
        .iter()
        .flat_map(|s| s.chests.iter())
        .filter(|c| p.is_done(&c.id))
        .count();
    let foes_done: usize = stages
        .iter()
        .flat_map(|s| s.enemies.iter())
        .filter(|e| !e.id.contains(":enx:") && p.is_done(&e.id))
        .count();
    const FISH_IDS: [u16; 28] = [
        2050, 2051, 2052, 2053, 2054, 2055, 2056, 2057, 2058, 2059, 2060, 2061, 2062, 2063,
        2064, 2065, 2066, 2067, 2068, 2069, 2070, 2071, 2072, 2073, 2074, 2075, 2076, 2079,
    ];
    let fish_done: usize = FISH_IDS
        .iter()
        .filter(|id| p.is_done(&format!("fish:{id}")))
        .count();
    let fish_a_done: usize = FISH_IDS
        .iter()
        .filter(|id| p.is_done(&format!("fishA:{id}")))
        .count();
    let gourmet = p
        .snapshot
        .get("gourmet_eaten")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    discord::PresenceUpdate {
        enabled,
        client_id: String::new(),
        details,
        state: format!("Chests {chests_done}/187 • Foes {foes_done}/336 • Fish {fish_done}/28 (A: {fish_a_done})"),
        large_text: format!("The Legend of Heroes: Trails beyond the Horizon • Gourmet {gourmet}/191"),
    }
}

const MAX_BODY_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Debug, Clone)]
enum UserEvent {
    SetOverlayMode(bool),
    OpenGuideUrl(String),
    Verification(u8),
    Quit,
    SaveChanged,
    Follow(Option<(i32, i32, u32, u32)>),
    ToggleClickThrough,
    ToggleHudVisible,
    HotkeyConflict(String),
}

const PYWEBVIEW_SHIM_JS: &str = r#"
let pending=Promise.resolve();
function writeKai(url,body='{}'){
  const task=pending.then(async()=>{
    const r=await fetch('/api/'+url,{method:'POST',body});
    const result=await r.json();
    if(!r.ok||!result.ok)throw Error(result.msg||'Save failed');
    return JSON.stringify(result);
  });
  pending=task.catch(e=>{alert(e.message);setTimeout(()=>window.loadProgress?.(),0)});
  return task;
}
window.pywebview={api:{
  load_progress:()=>pending.then(()=>fetch('/api/progress')).then(r=>r.text()),
  save_progress:data=>writeKai('progress',data),
  get_settings:()=>pending.then(()=>fetch('/api/settings')).then(r=>r.text()),
  update_settings:data=>writeKai('settings',data),
  sync_save_now:()=>writeKai('sync',JSON.stringify({force:true})),
  reset_positions:()=>writeKai('reset_pos'),
  set_overlay_mode:on=>writeKai('overlay_mode',JSON.stringify({enabled:!!on})),
  check:(id,value)=>writeKai('check',JSON.stringify({id,value}))
}};
"#;

fn apply_hud_win32(hwnd: HWND, click_through: bool) {
    unsafe {
        let mut ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        ex |= (WS_EX_TOOLWINDOW | WS_EX_TOPMOST) as isize;
        if click_through {
            ex |= (WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT) as isize;
        } else {
            // Keep WS_EX_LAYERED cleared in interactive mode so DWM per-pixel alpha
            // transparency does not collide with layered-window compositing (white box bug).
            ex &= !((WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT) as isize);
        }
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex);
        if click_through {
            SetLayeredWindowAttributes(hwnd, 0, 255, LWA_ALPHA);
        }
        let region = CreateRectRgn(0, 0, -1, -1);
        let bb = DWM_BLURBEHIND {
            dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION,
            fEnable: 1,
            hRgnBlur: region,
            fTransitionOnMaximized: 0,
        };
        let _ = DwmEnableBlurBehindWindow(hwnd, &bb);
        if !region.is_null() {
            let _ = DeleteObject(region);
        }
        SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
}

use serde_json::{json, Value};
fn update(
    path: &str,
    v: Value,
    current: &mut Progress,
    stages: &[StageData],
    db: &SaveDb,
) -> Result<Value, String> {
    let mut p = current.clone();
    let mut response = json!({"ok":true});
    match path {
        "/api/profile" => {
            p.activate(
                v["name"].as_str().ok_or("Missing name")?,
                v["new"] == true,
                v["ng"] == true,
            )?;
            response = json!({"ok":true,"prog":p});
        }
        "/api/custom" => {
            if v.to_string().len() > 1024 * 1024 || !v["entries"].is_object() {
                return Err("Invalid custom data".into());
            }
            progress::save_custom(&v).map_err(|e| e.to_string())?;
            return Ok(json!({"ok":true}));
        }
        "/api/export" => {
            use std::io::Write;
            let name = format!(
                "KaiProgress-{}.json",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis()
            );
            let file = progress::progress_path().with_file_name(&name);
            let mut f = std::fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(file)
                .map_err(|e| e.to_string())?;
            f.write_all(&serde_json::to_vec_pretty(&p).map_err(|e| e.to_string())?)
                .and_then(|_| f.sync_all())
                .map_err(|e| e.to_string())?;
            return Ok(json!({"ok":true,"msg":format!("Saved beside EXE: {name}")}));
        }
        "/api/check" => {
            let id = v["id"]
                .as_str()
                .filter(|s| !s.is_empty() && s.len() < 256)
                .ok_or("Invalid ID")?;
            match v.get("value") {
                Some(Value::Bool(b)) => {
                    p.checked.insert(id.into(), u8::from(*b));
                }
                Some(Value::Null) => {
                    p.checked.remove(id);
                }
                _ => return Err("Expected boolean or null".into()),
            }
        }
        "/api/reset_pos" => {
            p.positions.clear();
            p.sizes.clear();
            p.hidden_panels.clear();
        }
        "/api/restore_auto" => {
            p.checked.retain(|_, n| *n != 0);
        }
        "/api/import" => {
            p = progress::decode(&v.to_string()).map_err(|e| e.to_string())?;
            p.last_sig.clear();
        }
        "/api/slots" => {
            let list = save_sync::slots(v["root"].as_str().unwrap_or(&p.save_root));
            return Ok(
                json!({"ok":true,"slots":list.iter().map(|(_,d,_)|save_sync::slot_name(d)).collect::<Vec<_>>()}),
            );
        }
        "/api/progress" | "/api/settings" => {
            let mut merged = json!(&p);
            for (key, val) in v.as_object().ok_or("Expected object")? {
                if !matches!(
                    key.as_str(),
                    "stageIdx"
                        | "positions"
                        | "sizes"
                        | "hiddenPanels"
                        | "fontSize"
                        | "syncIntervalMin"
                        | "autoSwitchStage"
                        | "opacity"
                        | "hideDone"
                        | "keys"
                        | "slot"
                        | "monitor"
                        | "saveRoot"
                        | "options"
                        | "notes"
                        | "markers"
                ) {
                    return Err(format!("Unsupported setting: {key}"));
                }
                merged[key] = val.clone();
            }
            p = serde_json::from_value(merged).map_err(|e| e.to_string())?;
            if !p.save_root.is_empty() && !std::path::Path::new(&p.save_root).is_absolute() {
                return Err("Use an absolute save folder".into());
            }
            if p.save_root != current.save_root || p.slot != current.slot {
                p.last_sig.clear();
            }
            p.sanitize();
        }
        "/api/sync" => {
            let pick = || {
                save_sync::slots(&p.save_root)
                    .into_iter()
                    .find(|(_, d, _)| p.slot.is_empty() || save_sync::slot_name(d) == p.slot)
            };
            let (mt, dat, sig) = pick().ok_or("Save not found. Check the folder and slot.")?;
            let force = v["force"] == true;
            if !force && v["automatic"] == true && p.sync_interval_min == 0 {
                return Ok(json!({"ok":true,"unchanged":true}));
            }
            if !force && sig == p.last_sig {
                return Ok(json!({"ok":true,"unchanged":true,"prog":p}));
            }
            if !force && mt < p.last_modified {
                return Err("Older save detected. Use Sync to confirm replacement.".into());
            }
            let mut snap = read_latest_save_snapshot(stages, db, &dat, sig.clone())?;
            let custom = progress::read_custom().map_err(|e| e.to_string())?;
            if let Some(entries) = custom["entries"].as_object() {
                for (id, e) in entries {
                    let matched = if let Some(rec) = e["rec"].as_u64().filter(|i| *i < 1024) {
                        snap.recs.contains(&(rec as u16))
                    } else if let Some(item) = e["item"].as_u64().filter(|i| *i < 5000) {
                        snap.item_ids.contains(&(item as u16))
                    } else {
                        continue;
                    };
                    snap.auto_checked.retain(|x| x != id);
                    if matched {
                        snap.auto_checked.push(id.clone())
                    }
                }
            }
            if let Some(stage) = custom["locations"]
                .get(&snap.location_code)
                .and_then(|v| v.as_u64())
                .filter(|v| (*v as usize) < stages.len())
            {
                snap.matched_stage_idx = Some(stage as usize);
            }
            if let Some(index) = snap.matched_stage_idx {
                p.unlocked = p.unlocked.max(index);
            }
            let mut view = json!(&snap);
            if let Some(lead) = extract_lead_party(&snap.detail) {
                view["lead_party"] = json!(lead);
            }
            for k in ["auto_checked", "save_sig", "item_ids", "detail"] {
                view.as_object_mut().unwrap().remove(k);
            }
            if p.last_sig != sig {
                p.history.insert(0,json!({"at":snap.sync_epoch,"slot":snap.slot,"stage":snap.matched_stage_idx,"location":snap.subtitle,"code":snap.location_code,"mira":snap.mira,"chests":snap.chests_opened,"foes":snap.enemies_found,"food":snap.gourmet_eaten,"fish":snap.fish_caught,"fishA":snap.fish_a_rank,"quests":snap.quests_done,"records":snap.achievements_done}));
                p.history.truncate(80);
            }
            p.snapshot = view;
            if pick().map(|x| x.2) != Some(sig.clone()) {
                return Err("Save changed during read. Retry sync.".into());
            }
            if let Err(e) = progress::backup_profile_save(&p.profile, &dat) {
                desktop::log(&format!("Personal save copy failed: {e}"));
            }
            let added = snap
                .auto_checked
                .iter()
                .filter(|id| !p.is_done(id) && !p.checked.contains_key(*id))
                .count();
            p.auto_checked = snap.auto_checked.iter().map(|id| (id.clone(), 1)).collect();
            p.last_sync_slot = snap.slot.clone();
            p.last_sync_epoch = snap.sync_epoch;
            p.trophies = snap.trophies.clone();
            p.last_sig = sig;
            p.last_modified = mt;
            if p.auto_switch_stage {
                if let Some(i) = snap.matched_stage_idx {
                    p.stage_idx = i;
                }
            }
            response = json!({"ok":true,"msg":format!("Synced {} • +{} new",snap.slot,added),"snap":snap,"newly_added":added});
        }
        _ => return Err("Unknown command".into()),
    }
    if p.stage_idx >= stages.len() {
        return Err("Invalid stage".into());
    }
    if serde_json::to_vec(&p).map_err(|e| e.to_string())?.len() > MAX_BODY_BYTES as usize - 1024 {
        return Err("Progress too large".into());
    }
    save_progress(&p).map_err(|e| format!("Cannot save progress: {e}"))?;
    *current = p;
    if matches!(path, "/api/sync" | "/api/import" | "/api/restore_auto") {
        response["prog"] = json!(&*current)
    }
    Ok(response)
}

fn start_http_server(
    store: Arc<AssetStore>,
    stages: Arc<Vec<StageData>>,
    save_db: Arc<SaveDb>,
    prog_lock: Arc<Mutex<Progress>>,
    hk_warn: Arc<Mutex<Option<String>>>,
    rpc: Arc<discord::DiscordRpc>,
    proxy: EventLoopProxy<UserEvent>,
) -> u16 {
    let server = Arc::new(Server::http("127.0.0.1:0").expect("bind localhost"));
    let port = server.server_addr().to_ip().unwrap().port();

    for _ in 0..4 {
        let srv = Arc::clone(&server);
        let store = Arc::clone(&store);
        let stages = Arc::clone(&stages);
        let save_db = Arc::clone(&save_db);
        let prog_lock = Arc::clone(&prog_lock);
        let hk_warn = Arc::clone(&hk_warn);
        let rpc = Arc::clone(&rpc);
        let proxy = proxy.clone();

        thread::spawn(move || {
            for mut req in srv.incoming_requests() {
                let raw_url = req.url().to_string();
                let path = raw_url.split('?').next().unwrap_or("/");
                let method = req.method().clone();
                if !req.headers().iter().any(|h| {
                    h.field.equiv("Host") && h.value.as_str() == format!("127.0.0.1:{port}")
                }) {
                    let _ = req.respond(Response::empty(403));
                    continue;
                }

                let json_hdr = || {
                    Header::from_bytes("Content-Type", "application/json; charset=utf-8").unwrap()
                };

                match (method, path) {
                    (Method::Get, "/overlay.html") => {
                        let hdr =
                            Header::from_bytes("Content-Type", "text/html; charset=utf-8").unwrap();
                        let _ = req.respond(
                            Response::from_string(overlay_ui::OVERLAY_HTML).with_header(hdr),
                        );
                    }
                    (Method::Get, "/api/hotkey_status") => {
                        let w = hk_warn.lock().unwrap().clone();
                        let body = serde_json::json!({ "warning": w }).to_string();
                        let _ = req.respond(Response::from_string(body).with_header(json_hdr()));
                    }
                    (Method::Get, "/api/progress") => {
                        let body = {
                            let p = prog_lock.lock().unwrap();
                            serde_json::to_string(&*p).unwrap_or_else(|_| "{}".into())
                        };
                        let _ = req.respond(Response::from_string(body).with_header(json_hdr()));
                    }
                    (Method::Get, "/api/custom") => {
                        let body = progress::read_custom()
                            .unwrap_or_else(|e| json!({"entries":{},"error":e.to_string()}));
                        let _ = req.respond(
                            Response::from_string(body.to_string()).with_header(json_hdr()),
                        );
                    }
                    (Method::Get, "/api/log") => {
                        let _ = req.respond(
                            Response::from_string(desktop::log_text()).with_header(json_hdr()),
                        );
                    }
                    (Method::Get, "/api/guide_status") => {
                        let url = prog_lock
                            .lock()
                            .unwrap()
                            .options
                            .get("guideUrl")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        let data = json!({
                            "guideUrl": url,
                            "externalPack": store.external_pack_path().is_some(),
                            "packPath": store.external_pack_path().unwrap_or_default()
                        });
                        let _ = req.respond(
                            Response::from_string(data.to_string()).with_header(json_hdr()),
                        );
                    }
                    (Method::Get, "/api/settings") => {
                        let p = prog_lock.lock().unwrap();
                        let data = json!({"fontSize":p.font_size,"syncIntervalMin":p.sync_interval_min,"autoSwitchStage":p.auto_switch_stage,"opacity":p.opacity,"hideDone":p.hide_done});
                        drop(p);
                        let _ = req.respond(
                            Response::from_string(data.to_string()).with_header(json_hdr()),
                        );
                    }
                    (Method::Post, route) => {
                        let expected = format!("http://127.0.0.1:{port}");
                        let same = req
                            .headers()
                            .iter()
                            .any(|h| h.field.equiv("Origin") && h.value.as_str() == expected);
                        let mut bytes = Vec::new();
                        let result = (|| -> Result<Value, String> {
                            if !same {
                                return Err("Invalid source".into());
                            }
                            req.as_reader()
                                .take(MAX_BODY_BYTES + 1)
                                .read_to_end(&mut bytes)
                                .map_err(|e| e.to_string())?;
                            if bytes.len() > MAX_BODY_BYTES as usize {
                                return Err("Request too large".into());
                            }
                            let v: Value =
                                serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
                            if !v.is_object() {
                                return Err("Expected object".into());
                            }
                            if route == "/api/overlay_mode" {
                                let on = v["enabled"].as_bool().ok_or("Expected enabled")?;
                                proxy
                                    .send_event(UserEvent::SetOverlayMode(on))
                                    .map_err(|_| "Window closed")?;
                                return Ok(json!({"ok":true}));
                            }
                            if route == "/api/open_folder" {
                                let kind = v["kind"].as_str().unwrap_or("save");
                                let dir = if kind == "profiles" {
                                    progress::progress_path()
                                        .parent()
                                        .map(|p| p.to_path_buf())
                                        .unwrap_or_else(progress::app_data_dir)
                                } else if kind == "data" {
                                    progress::app_data_dir()
                                } else {
                                    let custom_root = v["root"]
                                        .as_str()
                                        .map(str::trim)
                                        .filter(|s| !s.is_empty());
                                    if let Some(r) = custom_root {
                                        std::path::PathBuf::from(r)
                                    } else {
                                        let guard = prog_lock.lock().unwrap();
                                        if !guard.save_root.trim().is_empty() {
                                            std::path::PathBuf::from(guard.save_root.trim())
                                        } else {
                                            let home = std::env::var_os("USERPROFILE")
                                                .map(std::path::PathBuf::from)
                                                .unwrap_or_else(|| std::path::PathBuf::from("C:\\"));
                                            home.join("Saved Games").join("Falcom").join("Kai")
                                        }
                                    }
                                };
                                if !dir.exists() {
                                    let _ = std::fs::create_dir_all(&dir);
                                }
                                let _ = std::process::Command::new("explorer.exe").arg(&dir).spawn();
                                return Ok(json!({"ok":true,"path":dir.display().to_string()}));
                            }
                            if route == "/api/open_guide" {
                                let url = v["url"]
                                    .as_str()
                                    .map(str::trim)
                                    .filter(|u| {
                                        (u.starts_with("https://") || u.starts_with("http://"))
                                            && u.len() <= 2048
                                    })
                                    .ok_or("Enter a valid http:// or https:// walkthrough URL")?
                                    .to_string();
                                {
                                    let mut guard = prog_lock.lock().unwrap();
                                    if !guard.options.is_object() {
                                        guard.options = json!({});
                                    }
                                    guard.options["guideUrl"] = json!(url);
                                    let _ = save_progress(&guard);
                                }
                                proxy
                                    .send_event(UserEvent::OpenGuideUrl(url.clone()))
                                    .map_err(|_| "Window closed")?;
                                return Ok(json!({"ok":true,"url":url}));
                            }
                            let mut guard = prog_lock.lock().unwrap();
                            let out = update(route, v, &mut guard, &stages, &save_db);
                            if out.is_ok() {
                                rpc.update(build_discord_presence(&guard, &stages));
                            }
                            out
                        })();
                        let (status, body) = match result {
                            Ok(b) => (200, b),
                            Err(e) => {
                                desktop::log(&format!("{route}: {e}"));
                                (400, json!({"ok":false,"msg":e}))
                            }
                        };
                        let _ = req.respond(
                            Response::from_string(body.to_string())
                                .with_status_code(status)
                                .with_header(json_hdr()),
                        );
                    }
                    (Method::Get, p) => {
                        let key = if p == "/" {
                            "KaiGlossary.html"
                        } else {
                            p.trim_start_matches('/')
                        };
                        if key == "KaiGlossary.html" {
                            let bytes = store
                                .get("KaiGlossary.html.gz")
                                .expect("Missing compressed glossary");
                            let _ = req.respond(
                                Response::from_data(bytes.into_owned())
                                    .with_header(
                                        Header::from_bytes(
                                            "Content-Type",
                                            "text/html; charset=utf-8",
                                        )
                                        .unwrap(),
                                    )
                                    .with_header(
                                        Header::from_bytes("Content-Encoding", "gzip").unwrap(),
                                    ),
                            );
                        } else if let Some(bytes) = store.get(key) {
                            let hdr =
                                Header::from_bytes("Content-Type", content_type_for(key)).unwrap();
                            let _ =
                                req.respond(Response::from_data(bytes.into_owned()).with_header(hdr));
                        } else {
                            let _ = req
                                .respond(Response::from_string("Not Found").with_status_code(404));
                        }
                    }
                    _ => {
                        let _ = req.respond(
                            Response::from_string("Method Not Allowed").with_status_code(405),
                        );
                    }
                }
            }
        });
    }
    port
}

fn main() {
    let verify_mode = std::env::args().any(|a| a == "--self-test");
    progress::init_storage_mode(!verify_mode);
    // One writer for a portable installation. The OS releases the lock on exit.
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(progress::progress_path().with_extension("lock"));
    if let Err(e) = lock
        .as_ref()
        .map_err(|e| e.to_string())
        .and_then(|f| f.try_lock().map_err(|e| e.to_string()))
    {
        let msg:Vec<u16>=format!("KaiGlossary: cannot lock progress. Close other copies or move the EXE to a writable folder.\n{e}\0").encode_utf16().collect();
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW(
                std::ptr::null_mut(),
                msg.as_ptr(),
                std::ptr::null(),
                16,
            );
        }
        return;
    }
    let store = AssetStore::load();
    let stages: Arc<Vec<StageData>> = Arc::new(
        serde_json::from_slice(
            store
                .get("glossary_stages.json")
                .expect("Missing stages")
                .as_ref(),
        )
        .expect("Invalid stages"),
    );
    let save_db: Arc<SaveDb> = Arc::new(
        serde_json::from_slice(
            store
                .get("kai_save_db.json")
                .expect("Missing database")
                .as_ref(),
        )
        .expect("Invalid database"),
    );
    let mut initial = match if std::env::args().any(|a| a == "--self-test") {
        Ok(Progress::default())
    } else {
        load_progress()
    } {
        Ok(p) => p,
        Err(e) => {
            let msg: Vec<u16> = format!("KaiGlossary: {e}\0").encode_utf16().collect();
            unsafe {
                windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW(
                    std::ptr::null_mut(),
                    msg.as_ptr(),
                    std::ptr::null(),
                    16,
                );
            }
            return;
        }
    };
    initial.stage_idx = initial.stage_idx.min(stages.len().saturating_sub(1));
    if std::env::args().any(|a| a == "--self-test") {
        initial.sync_interval_min = 0;
    }

    let prog_lock = Arc::new(Mutex::new(initial));
    let prefs = Arc::clone(&prog_lock);
    let hk_warn: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let rpc = Arc::new(discord::DiscordRpc::start());
    let verify = std::env::args().any(|a| a == "--self-test");
    if !verify {
        rpc.update(build_discord_presence(&prog_lock.lock().unwrap(), &stages));
    }

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let port = start_http_server(
        store,
        stages,
        save_db,
        prog_lock,
        Arc::clone(&hk_warn),
        Arc::clone(&rpc),
        proxy.clone(),
    );
    if !verify {
        desktop::watch(prefs.clone(), proxy.clone(), hk_warn);
    }
    let main_proxy = proxy.clone();
    let mut verified = 0;
    if verify {
        let timer = proxy.clone();
        thread::spawn(move || {
            thread::sleep(std::time::Duration::from_secs(22));
            let _ = timer.send_event(UserEvent::Verification(0));
        });
    }

    let start_overlay = verify || std::env::args().any(|a| a == "--overlay");

    let app_icon = tao::window::Icon::from_rgba(
        include_bytes!("../app_icon_64.rgba").to_vec(),
        64,
        64,
    )
    .ok();
    let main_win = WindowBuilder::new()
        .with_title("Kai no Kiseki — Offline Glossary & Overlay v2.10.10")
        .with_window_icon(app_icon.clone())
        .with_inner_size(LogicalSize::new(1280.0, 820.0))
        .with_min_inner_size(LogicalSize::new(860.0, 560.0))
        .with_visible(!start_overlay)
        .build(&event_loop)
        .expect("build main window");

    let mut web_ctx = WebContext::new(Some(webview_data_dir()));
    let main_wv = WebViewBuilder::new_with_web_context(&mut web_ctx)
        .with_initialization_script(PYWEBVIEW_SHIM_JS)
        .with_initialization_script(if verify {r#"window.addEventListener('load',async()=>{
            try{const p=JSON.parse(await window.pywebview.api.load_progress());
            if(window!==window.top)return;
            document.querySelector('#btnSettings').click();
            const frame=document.querySelector('#embeddedHub');
            for(let i=0;i<80&&!frame.contentDocument?.querySelector('#hub[open]');i++)await new Promise(r=>setTimeout(r,80));
            const journal=frame.contentDocument?.querySelector('#hub[open]');
            window.ipc.postMessage(journal&&p.checked&&document.querySelector('#hudStageSelect').options.length===21?'ready':'main failed')}catch(e){window.ipc.postMessage(String(e))}
        });"#}else{""})
        .with_ipc_handler(move|req|{if req.body()=="drained" && !verify{let _=main_proxy.send_event(UserEvent::Quit);}else if verify{let _=main_proxy.send_event(UserEvent::Verification(if req.body()=="ready"{1}else{0}));}})
        .with_url(&format!("http://127.0.0.1:{}/KaiGlossary.html", port))
        .build(&main_win)
        .expect("build main webview");

    // 1 px shorter than full screen height prevents Windows DWM from promoting the
    // borderless popup to exclusive fullscreen (which disables per-pixel alpha).
    let (sw, sh) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    let mut hud_w = sw.max(1) as u32;
    let mut hud_h = (sh - 1).max(1) as u32;
    let hud_win = WindowBuilder::new()
        .with_title("Kai no Kiseki — HUD Overlay")
        .with_decorations(false)
        .with_undecorated_shadow(false)
        .with_skip_taskbar(true)
        .with_resizable(false)
        .with_focused(false)
        .with_transparent(true)
        .with_always_on_top(true)
        .with_visible(false)
        .with_position(PhysicalPosition::new(0i32, 0i32))
        .with_inner_size(PhysicalSize::new(hud_w, hud_h))
        .build(&event_loop)
        .expect("build hud window");

    let hud_hwnd = hud_win.hwnd() as HWND;
    let hud_url = format!("http://127.0.0.1:{}/overlay.html", port);
    let mut hud_wv: Option<WebView> = None;
    let mut guide_win: Option<tao::window::Window> = None;
    let mut guide_wv: Option<WebView> = None;

    let main_id = main_win.id();
    let mut in_overlay = false;
    let mut hud_visible = false;
    let mut click_through = false;

    if start_overlay {
        let _ = event_loop
            .create_proxy()
            .send_event(UserEvent::SetOverlayMode(true));
    }

    let mut hidden_by_focus = false;
    let mut closing = false;
    event_loop.run(move |event, elwt, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { window_id, event: WindowEvent::CloseRequested, .. } => {
                if window_id==main_id {
                    if closing||verify||main_wv.evaluate_script("Promise.resolve(typeof pending==='undefined'?null:pending).finally(()=>window.ipc.postMessage('drained'))").is_err(){
                        *control_flow=ControlFlow::Exit;
                    }else{closing=true;}
                }else if guide_win.as_ref().map(|w| w.id()) == Some(window_id) {
                    if let Some(ref gw) = guide_win { gw.set_visible(false); }
                }else if window_id==hud_win.id()&&in_overlay{
                    if let Some(ref wv)=hud_wv{let _=wv.evaluate_script("document.getElementById('btnFull').click()");}
                }
            }
            Event::UserEvent(UserEvent::OpenGuideUrl(url)) => {
                if let (Some(ref gw), Some(ref wv)) = (&guide_win, &guide_wv) {
                    let _ = wv.load_url(&url);
                    gw.set_visible(true);
                    gw.set_focus();
                } else if let Ok(gw) = WindowBuilder::new()
                    .with_title("Kai no Kiseki — Walkthrough Reader")
                    .with_window_icon(app_icon.clone())
                    .with_inner_size(LogicalSize::new(1180.0, 800.0))
                    .with_min_inner_size(LogicalSize::new(720.0, 480.0))
                    .build(elwt)
                {
                    if let Ok(wv) = WebViewBuilder::new_with_web_context(&mut web_ctx)
                        .with_url(&url)
                        .build(&gw)
                    {
                        guide_wv = Some(wv);
                        guide_win = Some(gw);
                    }
                }
            }
            Event::WindowEvent {window_id,event:WindowEvent::Resized(sz),..} if window_id==hud_win.id() && in_overlay=>{
                if let Some(ref wv)=hud_wv{let _=wv.set_bounds(Rect{position:PhysicalPosition::new(0,0).into(),size:sz.into()});}
            }
            Event::UserEvent(UserEvent::Quit)=>{if closing{*control_flow=ControlFlow::Exit;}}
            Event::UserEvent(UserEvent::Verification(bit))=>{
                if bit==0{*control_flow=ControlFlow::ExitWithCode(10+verified);}
                else {verified|=bit as i32;if verified==3{*control_flow=ControlFlow::Exit;}}
            }
            Event::UserEvent(UserEvent::SaveChanged)=>{
                if in_overlay{
                    if let Some(ref wv)=hud_wv{let _=wv.evaluate_script("window.kaiLive?.()");}
                }else{let _=main_wv.evaluate_script("window.kaiLive?.()");}
            }
            Event::UserEvent(UserEvent::Follow(rect))=>{
                if in_overlay && hud_visible{
                    if let Some((x,y,w,h))=rect{
                        if w>0&&h>0{
                            hud_w=w;hud_h=h.saturating_sub(1).max(1);
                            hud_win.set_outer_position(PhysicalPosition::new(x,y));
                            hud_win.set_inner_size(PhysicalSize::new(hud_w,hud_h));
                        }
                        if hidden_by_focus{hidden_by_focus=false;hud_win.set_visible(true);apply_hud_win32(hud_hwnd,click_through);}
                    }else if !hidden_by_focus {hidden_by_focus=true;hud_win.set_visible(false);}
                }
            }
            Event::UserEvent(UserEvent::HotkeyConflict(msg)) => {
                if let Some(ref wv) = hud_wv {
                    if let Ok(lit) = serde_json::to_string(&msg) {
                        let _ = wv.evaluate_script(&format!(
                            "window.onHotkeyWarning && window.onHotkeyWarning({});",
                            lit
                        ));
                    }
                }
            }
            Event::UserEvent(UserEvent::SetOverlayMode(on)) => {
                in_overlay = on;
                if on {
                    hidden_by_focus=false;
                    main_win.set_visible(false);
                    hud_visible = true;
                    click_through = false;
                    let number=prefs.lock().unwrap().monitor;
                    let chosen=if number>0 {main_win.available_monitors().nth(number-1)}else{None};
                    if let Some(mon)=chosen.or_else(||main_win.current_monitor()).or_else(||main_win.primary_monitor()){
                        hud_w=mon.size().width;hud_h=mon.size().height.saturating_sub(1).max(1);
                        hud_win.set_outer_position(mon.position());
                    }
                    hud_win.set_inner_size(PhysicalSize::new(hud_w, hud_h));
                    hud_win.set_visible(!verify);
                    apply_hud_win32(hud_hwnd, false);
                    let bounds = Rect {
                        position: PhysicalPosition::new(0i32, 0i32).into(),
                        size: PhysicalSize::new(hud_w, hud_h).into(),
                    };
                    if hud_wv.is_none() {
                        let ipc=proxy.clone();
                        let wv = WebViewBuilder::new_with_web_context(&mut web_ctx)
                            .with_initialization_script(if verify{r#"window.addEventListener('load',async()=>{
                                try{
                                 for(let i=0;i<60&&!document.querySelector('#body-trophy details');i++)await new Promise(r=>setTimeout(r,100));
                                 const result=await post('slots',{root:''});
                                 openTab('trophies');
                                 const total=document.querySelectorAll('#journalBody .entry').length;
                                 openTab('records');
                                 const records=document.querySelectorAll('#journalBody .entry').length;
                                 openTab('editor');openTab('profiles');openTab('settings');openTab('items');openTab('overview');
                                 window.ipc.postMessage(result.ok&&total===53&&records===298&&document.querySelector('#body-trophy details')?'ready':'HUD failed');
                                }catch(e){window.ipc.postMessage(String(e))}
                            });"#}else{""})
                            .with_ipc_handler(move|req|{if verify{let _=ipc.send_event(UserEvent::Verification(if req.body()=="ready"{2}else{0}));}})
                            .with_transparent(true)
                            .with_background_color((0, 0, 0, 0))
                            .with_focused(false)
                            .with_theme(Theme::Dark)
                            .with_bounds(bounds)
                            .with_url(&hud_url)
                            .build(&hud_win)
                            .expect("build hud webview");
                        let _ = wv.set_bounds(bounds);
                        let _ = wv.set_visible(true);
                        hud_wv = Some(wv);
                    } else if let Some(ref wv) = hud_wv {
                        let _ = wv.set_bounds(bounds);
                        let _ = wv.set_visible(true);
                        let _ = wv.evaluate_script("window.reloadFromHost && window.reloadFromHost(); window.onLockChange && window.onLockChange(false);");
                    }
                } else {
                    hud_visible = false;
                    if let Some(ref wv) = hud_wv {
                        let _=wv.evaluate_script("clearInterval(SYNC_TIMER);");
                        let _ = wv.set_visible(false);
                    }
                    hud_win.set_visible(false);
                    main_win.set_visible(true);
                    let _ = main_wv.evaluate_script("document.body.classList.remove('overlay-mode'); typeof loadProgress==='function' && loadProgress();");
                }
            }
            Event::UserEvent(UserEvent::ToggleClickThrough) => {
                if in_overlay && hud_visible {
                    click_through = !click_through;
                    apply_hud_win32(hud_hwnd, click_through);
                    if let Some(ref wv) = hud_wv {
                        let js = format!("window.onLockChange && window.onLockChange({});", click_through);
                        let _ = wv.evaluate_script(&js);
                    }
                }
            }
            Event::UserEvent(UserEvent::ToggleHudVisible) => {
                if in_overlay {
                    hidden_by_focus=false;
                    hud_visible = !hud_visible;
                    hud_win.set_visible(hud_visible);
                    if hud_visible {
                        apply_hud_win32(hud_hwnd, click_through);
                        if let Some(ref wv) = hud_wv {
                            let bounds = Rect {
                                position: PhysicalPosition::new(0i32, 0i32).into(),
                                size: PhysicalSize::new(hud_w, hud_h).into(),
                            };
                            let _ = wv.set_bounds(bounds);
                            let _ = wv.set_visible(true);
                        }
                    } else if let Some(ref wv) = hud_wv {
                        let _ = wv.set_visible(false);
                    }
                }
            }
            _ => {}
        }
    });
}

#[test]
#[ignore = "Set KAI_SAMPLE to a copy of user.dat"]
fn sync_integration() {
    use std::{fs, path::PathBuf};
    let stages: Vec<StageData> =
        serde_json::from_slice(include_bytes!("../../glossary_stages.json")).unwrap();
    let db: SaveDb = serde_json::from_slice(include_bytes!("../../kai_save_db.json")).unwrap();
    let sample = PathBuf::from(std::env::var_os("KAI_SAMPLE").unwrap());
    let root = std::env::temp_dir().join(format!(
        "kai-check-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let slot = root.join("saveTest");
    fs::create_dir(&slot).unwrap();
    let file = slot.join("user.dat");
    fs::copy(&sample, &file).unwrap();
    fs::copy(
        sample.with_file_name("detail.json"),
        slot.join("detail.json"),
    )
    .unwrap();
    progress::TEST_PATH.with(|p| p.replace(Some(root.join("test.json"))));
    let mut state = Progress {
        save_root: root.display().to_string(),
        slot: "saveTest".into(),
        ..Default::default()
    };
    let run = |p: &mut Progress, k: &str, v: Value| update(k, v, p, &stages, &db);
    let response = run(&mut state, "/api/sync", json!({})).unwrap();
    assert_eq!(response["snap"]["crc_ok"], true);
    let id = state.auto_checked.keys().next().unwrap().to_string();
    for _ in 0..2 {
        run(&mut state, "/api/check", json!({"id":id,"value":false})).unwrap();
    }
    run(
        &mut state,
        "/api/progress",
        json!({"positions":{"top":[20,30]}}),
    )
    .unwrap();
    assert!(run(&mut state, "/api/progress", json!({"checked":{}})).is_err());
    assert_eq!(
        run(&mut state, "/api/sync", json!({})).unwrap()["unchanged"],
        true
    );
    run(&mut state, "/api/sync", json!({"force":true})).unwrap();
    assert!(!state.is_done(&id));
    assert!(!load_progress().unwrap().is_done(&id));
    run(&mut state, "/api/check", json!({"id":id,"value":null})).unwrap();
    assert!(state.is_done(&id));
    let before = fs::read(progress::progress_path()).unwrap();
    fs::write(&file, b"broken").unwrap();
    assert!(run(&mut state, "/api/sync", json!({"force":true})).is_err());
    assert_eq!(before, fs::read(progress::progress_path()).unwrap());
    let exported = run(&mut state, "/api/export", json!({})).unwrap();
    let name = exported["msg"]
        .as_str()
        .unwrap()
        .split(": ")
        .last()
        .unwrap();
    let saved = serde_json::from_slice(&fs::read(root.join(name)).unwrap()).unwrap();
    run(&mut state, "/api/import", saved).unwrap();
    assert!(state.is_done(&id));
    fs::remove_dir_all(&root).unwrap();
}

#[test]
#[ignore = "Set KAI_PAIR to the folder containing copies of save028 and save002"]
fn two_slots() {
    use std::{fs, path::PathBuf};
    let root = PathBuf::from(std::env::var_os("KAI_PAIR").unwrap());
    let tmp = std::env::temp_dir().join(format!(
        "kai-pair-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&tmp).unwrap();
    progress::TEST_PATH.with(|p| p.replace(Some(tmp.join("pair.json"))));
    let stages: Vec<StageData> =
        serde_json::from_slice(include_bytes!("../../glossary_stages.json")).unwrap();
    let db: SaveDb = serde_json::from_slice(include_bytes!("../../kai_save_db.json")).unwrap();
    let mut state = Progress {
        save_root: root.display().to_string(),
        slot: "save028".into(),
        ..Default::default()
    };
    let mut run = |k: &str, v: Value| update(k, v, &mut state, &stages, &db).unwrap();
    let a = run("/api/sync", json!({"force":true}));
    assert_eq!(a["snap"]["location_code"], "c2000");
    assert_eq!(a["snap"]["mira"], 6470);
    assert_eq!(a["snap"]["gourmet_eaten"], 42);
    assert_eq!(a["prog"]["stageIdx"], 1);
    assert_eq!(a["snap"]["chests_opened"], 15);
    assert_eq!(a["snap"]["enemies_found"], 17);
    run("/api/check", json!({"id":"example","value":true}));
    run(
        "/api/profile",
        json!({"name":"Second","new":true,"ng":true}),
    );
    run("/api/settings", json!({"slot":"save002"}));
    let b = run("/api/sync", json!({"force":true}));
    assert_eq!(b["snap"]["location_code"], "c1800");
    assert_eq!(b["snap"]["mira"], 4210);
    assert_eq!(b["snap"]["gourmet_eaten"], 45);
    assert_eq!(b["prog"]["stageIdx"], 1);
    assert!(b["prog"]["checked"]["example"].is_null());
    let q = run("/api/profile", json!({"name":"Main"}));
    assert_eq!(q["prog"]["checked"]["example"], 1);
    assert_eq!(q["prog"]["snapshot"]["mira"], 6470);
    run("/api/settings", json!({"slot":"save002"}));
    let c = run("/api/sync", json!({"force":true}));
    assert_eq!(c["prog"]["history"].as_array().unwrap().len(), 2);
    assert_eq!(c["prog"]["snapshot"]["gourmet_eaten"], 45);
    run("/api/custom", json!({"entries":{"custom:a":{"rec":11}}}));
    let edited = run("/api/sync", json!({"force":true}));
    assert_eq!(edited["prog"]["autoChecked"]["custom:a"], 1);
    fs::remove_dir_all(&tmp).unwrap();
}
