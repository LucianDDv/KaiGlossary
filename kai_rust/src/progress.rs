use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub stage_idx: usize,
    #[serde(default = "primary")]
    pub profile: String,
    #[serde(default)]
    pub profiles: HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub options: serde_json::Value,
    #[serde(default)]
    pub history: Vec<serde_json::Value>,
    #[serde(default)]
    pub snapshot: serde_json::Value,
    #[serde(default)]
    pub notes: HashMap<String, String>,
    #[serde(default)]
    pub markers: serde_json::Value,
    #[serde(default)]
    pub unlocked: usize,
    #[serde(default)]
    pub ng_plus: bool,
    #[serde(default)]
    pub save_root: String,
    #[serde(default)]
    pub slot: String,
    #[serde(default)]
    pub monitor: usize,
    #[serde(default)]
    pub keys: [u32; 2],
    #[serde(default)]
    pub last_sig: String,
    #[serde(default)]
    pub last_modified: u64,
    #[serde(default)]
    pub trophies: Vec<usize>,
    /// Manual user checkboxes (never overwritten by background save sync)
    #[serde(default)]
    pub checked: HashMap<String, u8>,
    /// Automatically synced checkboxes from user.dat
    #[serde(default)]
    pub auto_checked: HashMap<String, u8>,
    #[serde(default)]
    pub positions: HashMap<String, [i32; 2]>,
    #[serde(default)]
    pub sizes: HashMap<String, [i32; 2]>,
    #[serde(default)]
    pub hidden_panels: HashMap<String, bool>,
    #[serde(default = "default_font_size")]
    pub font_size: u32,
    #[serde(default = "default_sync_interval")]
    pub sync_interval_min: u32,
    #[serde(default = "default_auto_switch")]
    pub auto_switch_stage: bool,
    #[serde(default = "default_opacity")]
    pub opacity: f64,
    #[serde(default)]
    pub hide_done: bool,
    #[serde(default)]
    pub last_sync_slot: String,
    #[serde(default)]
    pub last_sync_epoch: u64,
}

fn primary() -> String {
    "Main".into()
}
fn default_version() -> u32 {
    4
}
fn default_font_size() -> u32 {
    10
}
fn default_sync_interval() -> u32 {
    10
}
fn default_auto_switch() -> bool {
    true
}
fn default_opacity() -> f64 {
    0.92
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            version: default_version(),
            stage_idx: 0,
            profile: primary(),
            profiles: HashMap::new(),
            options: serde_json::json!({}),
            history: vec![],
            snapshot: serde_json::Value::Null,
            notes: HashMap::new(),
            markers: serde_json::json!({}),
            unlocked: 0,
            ng_plus: false,
            save_root: String::new(),
            slot: String::new(),
            monitor: 0,
            keys: [9, 10],
            last_sig: String::new(),
            last_modified: 0,
            trophies: vec![],
            checked: HashMap::new(),
            auto_checked: HashMap::new(),
            positions: HashMap::new(),
            sizes: HashMap::new(),
            hidden_panels: HashMap::new(),
            font_size: default_font_size(),
            sync_interval_min: default_sync_interval(),
            auto_switch_stage: default_auto_switch(),
            opacity: default_opacity(),
            hide_done: false,
            last_sync_slot: String::new(),
            last_sync_epoch: 0,
        }
    }
}

impl Progress {
    pub fn sanitize(&mut self) {
        if self.version < 3 {
            self.checked.retain(|_, v| *v != 0);
        }
        if self.version < 4 {
            self.last_sig.clear();
            self.unlocked = self.stage_idx;
        }
        self.version = default_version();
        self.unlocked = self.unlocked.max(self.stage_idx).min(20);
        if !self.options.is_object() {
            self.options = serde_json::json!({})
        }
        if !self.markers.is_object() {
            self.markers = serde_json::json!({})
        }
        self.history.truncate(80);
        if self.keys[0] == self.keys[1] || self.keys.iter().any(|k| !(1..=12).contains(k)) {
            self.keys = [9, 10];
        }
        self.auto_checked.retain(|_, v| *v == 1);
        self.checked.retain(|_, v| *v <= 1);
        for size in self.sizes.values_mut() {
            for v in size {
                *v = (*v).clamp(32, 16384);
            }
        }
        self.font_size = self.font_size.clamp(8, 15);
        self.sync_interval_min = self.sync_interval_min.min(120);
        self.opacity = self.opacity.clamp(0.0, 1.0);
    }

    pub fn is_done(&self, id: &str) -> bool {
        self.checked
            .get(id)
            .or_else(|| self.auto_checked.get(id))
            .copied()
            == Some(1)
    }
}

use std::sync::OnceLock;

static STORAGE_PORTABLE: OnceLock<bool> = OnceLock::new();

pub fn app_data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("APPDATA"))
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("KaiGlossary");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn storage_config_path() -> PathBuf {
    app_data_dir().join("storage_mode.txt")
}

/// Initialize profile storage mode ("appdata" vs "portable").
/// If `ask_if_unset` is true and no config exists yet, prompts the user once via native dialog.
pub fn init_storage_mode(ask_if_unset: bool) {
    let cfg = storage_config_path();
    let portable = if let Ok(raw) = fs::read_to_string(&cfg) {
        raw.trim().eq_ignore_ascii_case("portable")
    } else if ask_if_unset {
        let prompt: Vec<u16> = "Where should KaiGlossary store your profiles and progress?\n\n\
            • YES — AppData (%LOCALAPPDATA%\\KaiGlossary\\Profiles)  [Recommended]\n\
            • NO — Portable (in the same folder as the EXE)\0"
            .encode_utf16()
            .collect();
        let title: Vec<u16> = "KaiGlossary — Profile Storage Location\0"
            .encode_utf16()
            .collect();
        // MB_YESNO (0x04) | MB_ICONQUESTION (0x20) = 0x24; IDNO = 7
        let choice = unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW(
                std::ptr::null_mut(),
                prompt.as_ptr(),
                title.as_ptr(),
                0x24,
            )
        };
        let is_portable = choice == 7;
        let _ = fs::write(&cfg, if is_portable { "portable" } else { "appdata" });
        is_portable
    } else {
        false
    };
    let _ = STORAGE_PORTABLE.set(portable);
}

pub fn profiles_dir() -> PathBuf {
    let portable = STORAGE_PORTABLE.get().copied().unwrap_or_else(|| {
        fs::read_to_string(storage_config_path())
            .map(|s| s.trim().eq_ignore_ascii_case("portable"))
            .unwrap_or(false)
    });
    if portable {
        return std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."));
    }
    let dir = app_data_dir().join("Profiles");
    let _ = fs::create_dir_all(&dir);
    dir
}

#[cfg(test)]
thread_local! {pub static TEST_PATH:std::cell::RefCell<Option<PathBuf>>=const{std::cell::RefCell::new(None)};}
pub fn progress_path() -> PathBuf {
    #[cfg(test)]
    if let Some(p) = TEST_PATH.with(|p| p.borrow().clone()) {
        return p;
    }
    profiles_dir().join("kai_glossary_progress.json")
}

/// One-time migration: if AppData\KaiGlossary\Profiles has no progress file yet,
/// copy any legacy kai_glossary_progress.json / custom_data.json from beside the EXE.
pub fn migrate_legacy_beside_exe() {
    let Some(exe_dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())) else {
        return;
    };
    let dest_dir = profiles_dir();
    if exe_dir == dest_dir {
        return;
    }
    for name in ["kai_glossary_progress.json", "custom_data.json"] {
        let src = exe_dir.join(name);
        let dst = dest_dir.join(name);
        if src.is_file() && !dst.exists() {
            let _ = fs::copy(&src, &dst);
        }
    }
}

pub fn decode(raw: &str) -> io::Result<Progress> {
    let value: serde_json::Value = serde_json::from_str(raw)?;
    if !value.is_object()
        || !value["checked"].is_object()
        || !value["stageIdx"].is_u64()
        || value["version"].as_u64().unwrap_or(1) > 4
    {
        return Err(io::Error::other("Invalid or newer progress file"));
    }
    let mut p: Progress = serde_json::from_value(value)?;
    p.sanitize();
    Ok(p)
}
fn write_synced(path: &Path, data: &[u8]) -> io::Result<()> {
    use std::io::Write;
    let mut f = fs::File::create(path)?;
    f.write_all(data)?;
    f.sync_all()
}
pub fn load_progress_from(p: &Path) -> io::Result<Progress> {
    let mut damaged = false;
    for path in [
        p.to_owned(),
        p.with_extension("json.bak"),
        p.with_extension("json.tmp"),
    ] {
        match fs::read_to_string(&path) {
            Ok(raw) => {
                if let Ok(prog) = decode(&raw) {
                    if path != p {
                        save_progress_to(p, &prog)?;
                    }
                    return Ok(prog);
                } else {
                    damaged = true
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) if e.kind() == io::ErrorKind::InvalidData => damaged = true,
            Err(e) => return Err(e),
        }
    }
    if damaged {
        Err(io::Error::other(
            "No valid progress file. Preserve and inspect .json, .bak and .tmp before restarting.",
        ))
    } else {
        Ok(Progress::default())
    }
}
pub fn load_progress() -> io::Result<Progress> {
    migrate_legacy_beside_exe();
    load_progress_from(&progress_path())
}
pub fn save_progress_to(p: &Path, prog: &Progress) -> io::Result<()> {
    let data = serde_json::to_vec_pretty(prog)?;
    if p.try_exists()? {
        let old = fs::read(p)?;
        if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&old) {
            if v["version"].as_u64().unwrap_or(1) > 4 {
                return Err(io::Error::other(
                    "Newer progress version. Refusing downgrade.",
                ));
            }
        }
        let valid = std::str::from_utf8(&old)
            .ok()
            .and_then(|s| decode(s).ok())
            .is_some();
        let target = if valid {
            p.with_extension("json.bak")
        } else {
            p.with_extension("json.corrupt")
        };
        let staged = p.with_extension("json.backup-new");
        write_synced(&staged, &old)?;
        fs::rename(staged, target)?;
    }
    let tmp = p.with_extension("json.tmp");
    let staged = p.with_extension("json.new");
    write_synced(&staged, &data)?;
    fs::rename(staged, &tmp)?;
    fs::rename(tmp, p)
}

pub fn save_progress(prog: &Progress) -> io::Result<()> {
    save_progress_to(&progress_path(), prog)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_save_and_backup_recovery() {
        let dir = std::env::temp_dir().join(format!("kai_prog_test_{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let p = dir.join("test_progress.json");
        let _ = fs::remove_file(&p);
        let _ = fs::remove_file(p.with_extension("json.bak"));

        let mut pr = Progress::default();
        pr.stage_idx = 3;
        pr.checked.insert("Prologue:c:0".into(), 1);
        save_progress_to(&p, &pr).unwrap();
        // Second save creates .bak
        pr.stage_idx = 4;
        save_progress_to(&p, &pr).unwrap();

        // Corrupt primary file and verify recovery from .bak
        fs::write(&p, b"{corrupted json").unwrap();
        let recovered = load_progress_from(&p).unwrap();
        assert_eq!(
            decode(&fs::read_to_string(p.with_extension("json.bak")).unwrap())
                .unwrap()
                .stage_idx,
            3
        );
        assert!(p.with_extension("json.corrupt").exists());
        assert_eq!(recovered.stage_idx, 3);
        assert!(recovered.is_done("Prologue:c:0"));

        let _ = fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod extra_tests {
    use super::*;
    #[test]
    fn legacy_and_manual_override() {
        let mut p = decode(r#"{"stageIdx":0,"checked":{"x":1}}"#).unwrap();
        assert!(p.is_done("x"));
        p.auto_checked.insert("y".into(), 1);
        p.checked.insert("y".into(), 0);
        assert!(!decode(&serde_json::to_string(&p).unwrap())
            .unwrap()
            .is_done("y"));
        assert!(decode("{}").is_err());
        assert!(decode(r#"{"stageIdx":0,"checked":{},"version":100}"#).is_err());
    }
    #[test]
    fn recover_tmp() {
        let path = std::env::temp_dir().join(format!("kai-temp-{}.json", std::process::id()));
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, r#"{"stageIdx":4,"checked":{}}"#).unwrap();
        assert_eq!(load_progress_from(&path).unwrap().stage_idx, 4);
        fs::remove_file(path).unwrap();
    }
}

impl Progress {
    pub fn activate(&mut self, name: &str, new: bool, ng: bool) -> Result<(), String> {
        let name = name.trim();
        if name.is_empty()
            || name.chars().count() > 36
            || name.chars().any(|c| c.is_control())
            || ["__proto__", "constructor", "prototype"].contains(&name)
        {
            return Err("Invalid profile name".into());
        }
        if name == self.profile || new == self.profiles.contains_key(name) {
            return Err("Choose a different profile name".into());
        }
        if new && self.profiles.len() >= 11 {
            return Err("12 profiles maximum".into());
        }
        let mut next = if new {
            Self {
                profile: name.into(),
                ng_plus: ng,
                options: self.options.clone(),
                keys: self.keys,
                monitor: self.monitor,
                save_root: self.save_root.clone(),
                sync_interval_min: 0,
                ..Self::default()
            }
        } else {
            let mut q = decode(&self.profiles[name].to_string()).map_err(|e| e.to_string())?;
            q.profile = name.into();
            q
        };
        let mut profiles = std::mem::take(&mut self.profiles);
        profiles.remove(name);
        profiles.insert(self.profile.clone(), serde_json::json!(&self));
        next.profiles = profiles;
        *self = next;
        Ok(())
    }
}
#[test]
fn profile_isolation() {
    let mut p = Progress::default();
    p.checked.insert("a".into(), 1);
    p.slot = "save001".into();
    p.activate("NG+", true, true).unwrap();
    assert!(p.ng_plus && !p.is_done("a") && p.slot.is_empty() && p.sync_interval_min == 0);
    p.activate("Main", false, false).unwrap();
    assert!(p.is_done("a"));
    assert_eq!(p.slot, "save001");
    assert!(p.activate("Main", true, false).is_err());
}

pub fn read_custom() -> io::Result<serde_json::Value> {
    let file = progress_path().with_file_name("custom_data.json");
    if !file.try_exists()? {
        return Ok(serde_json::json!({"entries":{},"locations":{}}));
    }
    let data: serde_json::Value = serde_json::from_slice(&fs::read(file)?)?;
    if !data["entries"].is_object() {
        return Err(io::Error::other("Invalid custom_data.json"));
    }
    Ok(data)
}
pub fn save_custom(data: &serde_json::Value) -> io::Result<()> {
    let file = progress_path().with_file_name("custom_data.json");
    let tmp = file.with_extension("json.new");
    write_synced(&tmp, &serde_json::to_vec_pretty(data)?)?;
    if file.try_exists()? {
        fs::copy(&file, file.with_extension("json.bak"))?;
    }
    fs::rename(tmp, file)
}

fn safe_profile_dir_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('_');
    if trimmed.is_empty() {
        "Main".into()
    } else {
        trimmed.to_string()
    }
}

/// Copies the synced save slot (`user.dat` + optional `detail.json`) into the active
/// profile's personal save folder (`<profiles_dir>/saves/<profile>/`) atomically.
pub fn backup_profile_save(profile_name: &str, dat: &Path) -> io::Result<PathBuf> {
    let base = progress_path()
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(profiles_dir);
    let dest_dir = base.join("saves").join(safe_profile_dir_name(profile_name));
    fs::create_dir_all(&dest_dir)?;

    let copy_atomic = |src: &Path, dst: &Path| -> io::Result<()> {
        let data = fs::read(src)?;
        let tmp = dst.with_extension("tmp");
        write_synced(&tmp, &data)?;
        fs::rename(tmp, dst)
    };

    copy_atomic(dat, &dest_dir.join("user.dat"))?;
    if let Some(dj) = dat.parent().map(|p| p.join("detail.json")) {
        if dj.is_file() {
            let _ = copy_atomic(&dj, &dest_dir.join("detail.json"));
        }
    }
    Ok(dest_dir)
}
