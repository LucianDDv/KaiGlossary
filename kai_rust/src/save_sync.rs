use ruzstd::StreamingDecoder;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MIN_MAIN_SAVE_LEN: usize = 0x298C18;

#[derive(Debug, Clone, Deserialize)]
pub struct SaveDb {
    #[serde(default)]
    pub items: HashMap<String, Vec<u16>>,
    #[serde(default)]
    pub gourmet: HashMap<String, usize>,
    #[serde(default)]
    pub quests: HashMap<String, u16>,
    #[serde(default)]
    pub enemies: HashMap<String, Vec<u16>>,
    #[serde(default)]
    pub chest_map: HashMap<String, usize>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StageItem {
    #[serde(default)]
    pub rec: Option<u16>,
    pub id: String,
    #[serde(default)]
    pub n: String,
    #[serde(default)]
    pub ty: String,
    #[serde(default)]
    pub auto: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StageQuest {
    pub id: String,
    #[serde(default)]
    pub t: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StageData {
    #[allow(dead_code)]
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub todos: Vec<StageItem>,
    #[serde(default)]
    pub chests: Vec<StageItem>,
    #[serde(default)]
    pub enemies: Vec<StageItem>,
    #[serde(default)]
    pub exchange: Vec<StageItem>,
    #[serde(default)]
    pub quests: Vec<StageQuest>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SaveSnapshot {
    pub location_code: String,
    pub recs: Vec<u16>,
    pub item_ids: Vec<u16>,
    pub slot: String,
    pub save_sig: String,
    pub title: String,
    pub subtitle: String,
    pub detail: String,
    pub mira: Option<u32>,
    pub items_got: usize,
    pub chests_opened: usize,
    pub enemies_found: usize,
    pub quests_done: usize,
    pub quests_active: usize,
    pub gourmet_eaten: usize,
    pub fish_caught: usize,
    pub fish_a_rank: usize,
    pub achievements_done: usize,
    pub auto_checked: Vec<String>,
    pub matched_stage_idx: Option<usize>,
    pub crc_ok: bool,
    pub trophies: Vec<usize>,
    pub sync_epoch: u64,
    pub warning: Option<String>,
}

/// Falcom ed9 save checksum (sub_14071F840): standard CRC32 table 0xEDB88320,
/// init = payload.len() as u32, no final XOR.
pub fn ed9_save_crc32(payload: &[u8]) -> u32 {
    let mut crc: u32 = payload.len() as u32;
    for &b in payload {
        let mut x = (crc ^ (b as u32)) & 0xFF;
        for _ in 0..8 {
            if (x & 1) != 0 {
                x = (x >> 1) ^ 0xEDB8_8320;
            } else {
                x >>= 1;
            }
        }
        crc = (crc >> 8) ^ x;
    }
    crc
}

pub fn norm_sync(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_bracket = 0usize;
    let mut in_paren = 0usize;
    let mut prev_space = true;
    for ch in s.chars() {
        match ch {
            '[' => {
                in_bracket += 1;
                continue;
            }
            ']' => {
                in_bracket = in_bracket.saturating_sub(1);
                continue;
            }
            '(' => {
                in_paren += 1;
                continue;
            }
            ')' => {
                in_paren = in_paren.saturating_sub(1);
                continue;
            }
            _ if in_bracket > 0 || in_paren > 0 => continue,
            _ => {}
        }
        let lc = ch.to_ascii_lowercase();
        if lc.is_ascii_alphanumeric() {
            out.push(lc);
            prev_space = false;
        } else if !prev_space {
            out.push(' ');
            prev_space = true;
        }
    }
    out.trim().to_string()
}

pub fn save_folder(root: &str) -> PathBuf {
    let dir = if root.is_empty() {
        match std::env::var_os("USERPROFILE") {
            Some(p) => PathBuf::from(p).join("Saved Games/Falcom/Kai"),
            None => return PathBuf::new(),
        }
    } else {
        PathBuf::from(root)
    };
    dir
}
pub fn slots(root: &str) -> Vec<(u64, PathBuf, String)> {
    let dir = save_folder(root);
    let mut result = vec![];
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        if !e.file_name().to_string_lossy().starts_with("save") {
            continue;
        }
        let dat = e.path().join("user.dat");
        if let Ok(m) = dat.metadata() {
            if !m.is_file() {
                continue;
            }
            let mt = |m: &fs::Metadata| {
                m.modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_nanos() as u64)
                    .unwrap_or_default()
            };
            let stamp = mt(&m);
            let detail = e
                .path()
                .join("detail.json")
                .metadata()
                .map(|m| mt(&m))
                .unwrap_or_default();
            let sig = format!("{}|{}|{}|{}", dat.display(), stamp, m.len(), detail);
            result.push((stamp, dat, sig));
        }
    }
    result.sort_unstable_by(|a, b| b.cmp(a));
    result
}
pub fn slot_name(dat: &Path) -> String {
    dat.parent()
        .and_then(|p| p.file_name())
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn read_u16_le(buf: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([buf[off], buf[off + 1]])
}

fn read_u32_le(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

fn read_u64_le(buf: &[u8], off: usize) -> u64 {
    u64::from_le_bytes([
        buf[off],
        buf[off + 1],
        buf[off + 2],
        buf[off + 3],
        buf[off + 4],
        buf[off + 5],
        buf[off + 6],
        buf[off + 7],
    ])
}

fn has_word(hay: &str, word: &str) -> bool {
    let bytes = hay.as_bytes();
    let wlen = word.len();
    if wlen == 0 || wlen > bytes.len() {
        return false;
    }
    let mut pos = 0;
    while let Some(idx) = hay[pos..].find(word) {
        let abs = pos + idx;
        let before_ok = abs == 0 || !bytes[abs - 1].is_ascii_alphanumeric();
        let after_ok = abs + wlen == bytes.len() || !bytes[abs + wlen].is_ascii_alphanumeric();
        if before_ok && after_ok {
            return true;
        }
        pos = abs + 1;
    }
    false
}

fn find_stage_by_label(stages: &[StageData], needle: &str) -> Option<usize> {
    stages
        .iter()
        .position(|st| st.label.to_ascii_lowercase().contains(needle))
}

fn location_name_from_code(code: &str) -> &'static str {
    match code {
        "c0000" => "Edith - Old Town",
        "c0200" => "Edith - Riverside",
        "c0400" => "Edith - Station Street",
        "c0600" => "Edith - Tyrell District",
        "c0800" => "Edith - Seiden District",
        "c1000" => "Edith - Chardin District",
        "c1200" => "Edith - Blacklight District",
        "c1800" => "Edith - Trion Mall",
        "c2000" => "Edith - Centre Marché",
        "d6010" => "VAR-halla Sector",
        "d6500" => "Western Outskirts",
        "f0010" => "Reception Hall",
        "m2000" => "Seiden Waterworks",
        _ => "",
    }
}

/// Exact chapter / route / part matcher that prevents "act i" from matching "act ii"/"act iii",
/// handles "(autosave)" prefixes, possessive route names ("Van's Route"), and cleanly
/// distinguishes (1/2) vs (2/2) sub-segments.
pub fn match_stage_idx(
    title: &str,
    subtitle: &str,
    detail: &str,
    stages: &[StageData],
) -> Option<usize> {
    let clean_title = title
        .to_ascii_lowercase()
        .replace("(autosave)", " ")
        .replace("[autosave]", " ");
    let t = clean_title.trim().to_string();
    let sub = subtitle.to_ascii_lowercase();
    let hay = format!("{} {} {}", t, sub, detail.to_ascii_lowercase());

    let unique = |indices: Vec<usize>| {
        if indices.len() == 1 {
            Some(indices[0])
        } else {
            None
        }
    };
    let exact: Vec<_> = stages
        .iter()
        .enumerate()
        .filter(|(_, st)| hay.contains(&st.label.to_ascii_lowercase()))
        .map(|(i, _)| i)
        .collect();
    if !exact.is_empty() {
        return unique(exact);
    }
    for label in ["prologue", "intermission", "finale"] {
        if has_word(&t, label) {
            return find_stage_by_label(stages, label);
        }
    }
    let later = has_word(&t, "act ii") || has_word(&t, "act iii");
    if has_word(&t, "act i") {
        let mut parts = vec![];
        for (i, name) in ["morning", "afternoon", "night"].iter().enumerate() {
            if has_word(&t, &format!("part {}", i + 1)) || has_word(&hay, name) {
                parts.push(i)
            }
        }
        let i = unique(parts)?;
        let second: [&[&str]; 3] = [
            &["outskirts", "western", "d6500"],
            &["blacklight", "culvert", "chardin", "c1000", "c1200"],
            &["junction", "lèvre", "levre"],
        ];
        let phase = if hay.contains("(2/2)") {
            2
        } else if hay.contains("(1/2)") {
            1
        } else if second[i].iter().any(|v| sub.contains(v) || hay.contains(v)) {
            2
        } else {
            1
        };
        return find_stage_by_label(
            stages,
            &format!(
                "july 9th {} ({phase}/2)",
                ["morning", "afternoon", "night"][i]
            ),
        );
    }
    let normalized = hay
        .replace("'s", "")
        .replace('\u{2019}', "")
        .replace(['-', ':', '#', '(', ')'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let mut routes = vec![];
    for (i, st) in stages.iter().enumerate() {
        let label = st.label.to_ascii_lowercase();
        if let Some((_, route)) = label.split_once("• ") {
            if route.contains(" route ") && has_word(&normalized, route) {
                routes.push(i);
            }
        }
    }
    if !routes.is_empty() {
        return unique(routes);
    }
    // Canonical Act II / Act III route & unique location fallback (check title + subtitle only,
    // never `detail`, so party levels like "Van Lv6" never falsely match "Van Route 6")
    let ts_norm = format!("{} {}", t, sub)
        .replace("'s", "")
        .replace('\u{2019}', "")
        .replace(['-', ':', '#', '(', ')'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let route_rules: &[(&[&str], &str)] = &[
        (&["rean", "3"], "rean route 3"),
        (&["longlai"], "rean route 3"),
        (&["kunlun"], "rean route 3"),
        (&["rean", "2"], "rean route 2"),
        (&["rean", "1"], "rean route 1"),
        (&["basel"], "rean route 1"),
        (&["auge"], "rean route 1"),
        (&["kevin", "3"], "kevin route 3"),
        (&["creil"], "kevin route 3"),
        (&["kevin", "2"], "kevin route 2"),
        (&["kevin", "1"], "kevin route 1"),
        (&["tharbad"], "kevin route 1"),
        (&["sandsea"], "kevin route 1"),
        (&["van", "6"], "van route 6"),
        (&["ruined city hall"], "van route 6"),
        (&["van", "5"], "van route 5"),
        (&["logistics"], "van route 5"),
        (&["van", "4"], "van route 4"),
        (&["anchorville"], "van route 4"),
        (&["van", "3"], "van route 3"),
        (&["grand circuit"], "van route 3"),
        (&["van", "2"], "van route 2"),
        (&["van", "1"], "van route 1"),
    ];
    for (tokens, target) in route_rules {
        if tokens.iter().all(|tok| has_word(&ts_norm, tok)) {
            if let Some(idx) = find_stage_by_label(stages, target) {
                return Some(idx);
            }
        }
    }
    if !later && (hay.contains("var-halla") || hay.contains("reception hall") || hay.contains("d6010") || hay.contains("f0010")) {
        return find_stage_by_label(stages, "prologue");
    }
    if !later && (hay.contains("vantail") || hay.contains("presidential")) {
        return find_stage_by_label(stages, "finale");
    }
    None
}

fn read_and_decompress_with_retry(dat: &Path) -> Result<Vec<u8>, String> {
    let mut last_err = String::from("Failed to read save file");
    for attempt in 0..3 {
        if attempt > 0 {
            thread::sleep(Duration::from_millis(150));
        }
        const MAX: usize = 16 * 1024 * 1024;
        let raw = match fs::File::open(dat).and_then(|f| {
            let mut b = Vec::new();
            f.take(MAX as u64 + 1).read_to_end(&mut b)?;
            Ok(b)
        }) {
            Ok(r) if (16..=MAX).contains(&r.len()) => r,
            Ok(_) => {
                last_err = "Save file is truncated or empty".into();
                continue;
            }
            Err(e) => {
                last_err = format!("Read error: {}", e);
                continue;
            }
        };
        let buf = if raw[..4] == [0x28, 0xB5, 0x2F, 0xFD] {
            match StreamingDecoder::new(raw.as_slice()) {
                Ok(dec) => {
                    let mut out = Vec::with_capacity(MIN_MAIN_SAVE_LEN);
                    match dec.take(MAX as u64 + 1).read_to_end(&mut out) {
                        Ok(_) => out,
                        Err(e) => {
                            last_err = format!("Zstd decompress error: {}", e);
                            continue;
                        }
                    }
                }
                Err(e) => {
                    last_err = format!("Zstd header error: {}", e);
                    continue;
                }
            }
        } else {
            raw
        };
        if !(MIN_MAIN_SAVE_LEN..=MAX).contains(&buf.len()) {
            last_err = format!(
                "Unexpected save size ({} bytes; expected >= {})",
                buf.len(),
                MIN_MAIN_SAVE_LEN
            );
            continue;
        }
        if read_u32_le(&buf, 8) != ed9_save_crc32(&buf[12..]) {
            last_err = "CRC mismatch. Progress unchanged.".into();
            continue;
        }
        return Ok(buf);
    }
    Err(last_err)
}

pub fn read_latest_save_snapshot(
    stages: &[StageData],
    db: &SaveDb,
    dat: &Path,
    save_sig: String,
) -> Result<SaveSnapshot, String> {
    let slot = dat
        .parent()
        .and_then(|p| p.file_name())
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "unknown".into());

    let mut title = String::new();
    let mut subtitle = String::new();
    let mut detail = String::new();
    if let Some(dj) = dat.parent().map(|p| p.join("detail.json")) {
        if let Ok(raw_j) = fs::read_to_string(&dj) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw_j) {
                title = val
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                subtitle = val
                    .get("subtitle")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                detail = val
                    .get("detail")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
            }
        }
    }

    let buf = read_and_decompress_with_retry(&dat)?;
    let crc_ok = true;
    let warning = None;
    let sync_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let location_code = String::from_utf8_lossy(&buf[0x4250c..0x4251c])
        .split('\0')
        .next()
        .unwrap_or("")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect::<String>();
    if subtitle.is_empty() {
        subtitle = location_name_from_code(&location_code).into();
    }
    let match_detail = if detail.is_empty() {
        location_code.clone()
    } else {
        format!("{} {}", detail, location_code)
    };
    let mut snap = SaveSnapshot {
        location_code,
        recs: vec![],
        item_ids: vec![],
        slot,
        save_sig,
        title: title.clone(),
        subtitle: subtitle.clone(),
        detail: detail.clone(),
        mira: Some(read_u32_le(&buf, 0x297980)),
        items_got: 0,
        chests_opened: 0,
        enemies_found: 0,
        quests_done: 0,
        quests_active: 0,
        gourmet_eaten: 0,
        fish_caught: 0,
        fish_a_rank: 0,
        achievements_done: 0,
        auto_checked: Vec::new(),
        matched_stage_idx: match_stage_idx(&title, &subtitle, &match_detail, stages),
        crc_ok,
        trophies: vec![],
        sync_epoch,
        warning,
    };

    // 1. Items obtained & gourmet dishes consumed (0x1BB4B0 + item_id * 4)
    //    flg bit 0 (1): obtained at least once; flg bit 2 (4): consumed/sampled
    let mut got_items = HashSet::with_capacity(256);
    let mut consumed_items = HashSet::with_capacity(128);
    for iid in 0u16..5000 {
        let off = 0x1BB4B0 + (iid as usize) * 4;
        let cnt = read_u16_le(&buf, off);
        let flg = read_u16_le(&buf, off + 2);
        if (flg & 1) != 0 || cnt > 0 {
            got_items.insert(iid);
        }
        if (flg & 4) != 0 {
            consumed_items.insert(iid);
        }
    }
    snap.items_got = got_items.len();

    // 2. Treasure chests opened (0x0000A0, bit 316 + tbox_idx)
    let mut opened_tboxes = HashSet::with_capacity(64);
    for tidx in 0usize..333 {
        let bit = 316 + tidx;
        if ((buf[0x0000A0 + (bit >> 3)] >> (bit & 7)) & 1) != 0 {
            opened_tboxes.insert(tidx);
        }
    }
    snap.chests_opened = opened_tboxes.len();

    // 3. Battle Notes enemies (0x295AE0 + rec_id * 4)
    let mut found_enemies = HashSet::with_capacity(128);
    for rec_id in 0u16..1024 {
        let v = read_u32_le(&buf, 0x295AE0 + (rec_id as usize) * 4);
        if (v & 0xFFFF) != 0 {
            found_enemies.insert(rec_id);
        }
    }
    snap.enemies_found = found_enemies.len();
    snap.recs = found_enemies.iter().copied().collect();
    snap.recs.sort_unstable();
    snap.item_ids = got_items.iter().copied().collect();
    snap.item_ids.sort_unstable();

    // 4. Quests (0x2907A0 + qid * 0x50)
    let mut completed_qids = HashSet::with_capacity(64);
    let mut active_qids = HashSet::with_capacity(16);
    for qid in 0u16..256 {
        let qv = read_u32_le(&buf, 0x2907A0 + (qid as usize) * 0x50);
        if ((qv >> 24) & 1) != 0 {
            completed_qids.insert(qid);
        } else if qv != 0 {
            active_qids.insert(qid);
        }
    }
    snap.quests_done = completed_qids.len();
    snap.quests_active = active_qids.len();

    // 5. Gourmet dishes sampled (0x296AE0 + row_idx * 8)
    let mut gourmet_rows = HashSet::with_capacity(64);
    for gi in 0usize..191 {
        if read_u64_le(&buf, 0x296AE0 + gi * 8) != 0 {
            gourmet_rows.insert(gi);
        }
    }
    snap.gourmet_eaten = gourmet_rows.len();

    // 6. Achievements / Records (0x2976E0 + aid)
    let ach_done = |aid: usize| -> bool { buf.get(0x2976E0 + aid).copied().unwrap_or(0) != 0 };
    snap.achievements_done = (0..320).filter(|&aid| ach_done(aid)).count();

    snap.trophies = (0..307).into_iter().filter(|&id| ach_done(id)).collect();
    let mut movie_brochures_got = 0usize;
    for id in 330u16..=341 {
        if got_items.contains(&id) {
            movie_brochures_got += 1;
            snap.auto_checked.push(format!("movie:{id}"));
        }
    }
    // Fishing Notes table @ 0x2957A0 (28 entries, 12-byte stride: f32 max_size, u32 count, u32 flags)
    // Order matches Fishing_Notes (0 = Kasagin .. 27 = Lion King) with exact A-Rank size thresholds.
    const FISH_SPECS: [(u16, f32); 28] = [
        (2050, 23.0),  (2054, 20.0),  (2051, 19.0),  (2066, 154.0),
        (2053, 34.0),  (2057, 19.0),  (2060, 29.0),  (2058, 29.0),
        (2061, 38.0),  (2055, 70.0),  (2059, 52.0),  (2056, 23.0),
        (2063, 54.0),  (2062, 34.0),  (2064, 51.0),  (2076, 43.0),
        (2072, 54.0),  (2067, 87.0),  (2052, 43.0),  (2074, 77.0),
        (2073, 120.0), (2068, 46.0),  (2070, 75.0),  (2069, 125.0),
        (2071, 130.0), (2065, 154.0), (2075, 111.0), (2079, 205.0),
    ];
    let all_fish_ach = ach_done(176);
    for (idx, (id, a_min)) in FISH_SPECS.iter().enumerate() {
        let off = 0x2957A0 + idx * 12;
        let max_size = f32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]]);
        let catch_cnt = read_u32_le(&buf, off + 4);
        if all_fish_ach || catch_cnt > 0 || got_items.contains(id) {
            snap.fish_caught += 1;
            snap.auto_checked.push(format!("fish:{id}"));
        }
        if max_size.is_finite() && max_size + 0.001 >= *a_min {
            snap.fish_a_rank += 1;
            snap.auto_checked.push(format!("fishA:{id}"));
        }
    }

    let match_quest_done = |qtitle: &str| -> bool {
        let stripped = qtitle
            .split_once(':')
            .filter(|(p, _)| {
                let pl = p.to_ascii_lowercase();
                pl.contains("4spg") || pl.contains("topic")
            })
            .map(|(_, rest)| rest)
            .unwrap_or(qtitle);
        let nt = norm_sync(stripped);
        if nt.is_empty() {
            return false;
        }
        if let Some(&qid) = db.quests.get(&nt) {
            return completed_qids.contains(&qid);
        }
        db.quests.iter().any(|(k, &v)| {
            k.len() >= 6
                && (nt.contains(k.as_str()) || k.contains(nt.as_str()))
                && completed_qids.contains(&v)
        })
    };

    let match_item_got = |iname: &str| -> bool {
        let nn = norm_sync(iname);
        if nn.is_empty() {
            return false;
        }
        if db
            .items
            .get(&nn)
            .map(|ids| ids.iter().any(|id| got_items.contains(id)))
            .unwrap_or(false)
        {
            return true;
        }
        // Strip trailing quantity suffix such as " x5" (e.g. "Assorted Grains x5")
        if let Some((base, suffix)) = nn.rsplit_once(' ') {
            if let Some(digits) = suffix.strip_prefix('x') {
                if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
                    return db
                        .items
                        .get(base)
                        .map(|ids| ids.iter().any(|id| got_items.contains(id)))
                        .unwrap_or(false);
                }
            }
        }
        false
    };

    // Distinct records with the same name must not all be checked by one encounter.
    let mut occurrences: HashMap<String, usize> = HashMap::new();
    for st in stages {
        for c in &st.chests {
            if let Some(&tidx) = db.chest_map.get(&c.id) {
                if opened_tboxes.contains(&tidx) {
                    snap.auto_checked.push(c.id.clone());
                }
            }
        }
        for en in &st.enemies {
            let ne = norm_sync(&en.n);
            if let Some(recs) = db.enemies.get(&ne) {
                let n = occurrences.entry(ne).or_default();
                let matched = en
                    .rec
                    .or_else(|| recs.get(*n).copied())
                    .is_some_and(|r| found_enemies.contains(&r));
                *n += 1;
                if matched {
                    snap.auto_checked.push(en.id.clone());
                }
            }
        }
        for q in &st.quests {
            if match_quest_done(&q.t) {
                snap.auto_checked.push(q.id.clone());
            }
        }
        for td in &st.todos {
            let ty = td.ty.to_ascii_lowercase();
            let name_lc = td.n.to_ascii_lowercase();
            let matched = if td.auto {
                match_item_got(&td.n)
            } else if ty.contains("quest") {
                match_quest_done(&td.n)
            } else if ty.contains("gourmet") {
                let nk = norm_sync(&td.n);
                db.items
                    .get(&nk)
                    .map(|ids| ids.iter().any(|id| consumed_items.contains(id)))
                    .unwrap_or_else(|| {
                        db.gourmet
                            .get(&nk)
                            .map(|g| gourmet_rows.contains(g))
                            .unwrap_or(false)
                    })
            } else if ty.contains("brochure") {
                // Auto-check each chapter's Brochure (N/12) window once N movie brochures (330..=341) are collected.
                ty.split('(')
                    .nth(1)
                    .and_then(|s| s.split('/').next())
                    .and_then(|n| n.trim().parse::<usize>().ok())
                    .map(|target| target > 0 && movie_brochures_got >= target)
                    .unwrap_or(false)
            } else if ty.contains("bath") {
                if ty.contains("(1/4)") {
                    ach_done(111) // EX: Edith Sauna Visited
                } else if ty.contains("(2/4)") {
                    ach_done(113) // EX: Tharbad Sauna Visited
                } else if ty.contains("(3/4)") {
                    ach_done(112) // EX: Holy Spirit Spring in the Interstitial Sanctum
                } else if ty.contains("(4/4)") {
                    ach_done(114) // EX: Longlai Hot Springs Visited
                } else {
                    false
                }
            } else if name_lc.contains("basketball") {
                ach_done(198) || ach_done(199)
            } else {
                match_item_got(&td.n)
            };
            if matched {
                snap.auto_checked.push(td.id.clone());
            }
        }
        for ex in &st.exchange {
            if match_item_got(&ex.n) {
                snap.auto_checked.push(ex.id.clone());
            }
        }
    }

    // Record scenario-flag bit diffs (0x0000A0..0x0010A0, excluding chest bits 316..648)
    // into <profiles_dir>/event_flag_diffs.log whenever a new save flips bits 0 -> 1.
    #[cfg(not(test))]
    record_flag_diff_from_buf(&buf, &snap.slot, &snap.subtitle);

    Ok(snap)
}

pub fn record_flag_diff_from_buf(buf: &[u8], slot: &str, location: &str) -> Vec<usize> {
    use std::io::Write;
    const BASE: usize = 0x0000A0;
    const LEN: usize = 4096;
    if buf.len() < BASE + LEN {
        return vec![];
    }
    let cur = &buf[BASE..BASE + LEN];
    let state_path = crate::progress::progress_path().with_file_name("last_flags.bin");
    let mut flipped = Vec::new();
    if let Ok(prev) = fs::read(&state_path) {
        if prev.len() == LEN {
            for (byte_i, (&old_b, &new_b)) in prev.iter().zip(cur.iter()).enumerate() {
                let gained = new_b & !old_b;
                if gained != 0 {
                    for b in 0..8 {
                        if (gained >> b) & 1 != 0 {
                            let bit_idx = byte_i * 8 + b;
                            // Skip known treasure chest bits (316..649)
                            if !(316..649).contains(&bit_idx) {
                                flipped.push(bit_idx);
                            }
                        }
                    }
                }
            }
        }
    }
    let _ = fs::write(&state_path, cur);
    if !flipped.is_empty() {
        let sec = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let preview: Vec<String> = flipped.iter().take(32).map(|b| b.to_string()).collect();
        let suffix = if flipped.len() > 32 {
            format!(" (+{} more)", flipped.len() - 32)
        } else {
            String::new()
        };
        let line = format!(
            "{sec}  [{slot}] {location} | +{} flag bits: [{}]{suffix}",
            flipped.len(),
            preview.join(", ")
        );
        crate::desktop::log(&format!("Flag diff: {line}"));
        let log_path = crate::progress::progress_path().with_file_name("event_flag_diffs.log");
        if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(log_path) {
            let _ = writeln!(f, "{line}");
        }
    }
    flipped
}

pub fn check_latest_flag_diff(save_root: &str, wanted_slot: &str) -> Option<Vec<usize>> {
    let (_, dat, _) = slots(save_root)
        .into_iter()
        .find(|(_, d, _)| wanted_slot.is_empty() || slot_name(d) == wanted_slot)?;
    let buf = read_and_decompress_with_retry(&dat).ok()?;
    let slot = slot_name(&dat);
    let loc_code = String::from_utf8_lossy(&buf[0x4250c..0x4251c])
        .split('\0')
        .next()
        .unwrap_or("")
        .to_string();
    let loc = location_name_from_code(&loc_code);
    let loc_label = if loc.is_empty() { loc_code } else { loc.to_string() };
    Some(record_flag_diff_from_buf(&buf, &slot, &loc_label))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_stages() -> Vec<StageData> {
        [
            "Prologue",
            "Act I • July 9th Morning (1/2)",
            "Act I • July 9th Morning (2/2)",
            "Act I • July 9th Afternoon (1/2)",
            "Act I • July 9th Afternoon (2/2)",
            "Act I • July 9th Night (1/2)",
            "Act I • July 9th Night (2/2)",
            "Act II • Van Route 1",
            "Act II • Rean Route 1",
            "Act II • Kevin Route 1",
            "Intermission",
            "Finale",
        ]
        .iter()
        .map(|l| StageData {
            id: l.to_string(),
            label: l.to_string(),
            todos: vec![],
            chests: vec![],
            enemies: vec![],
            exchange: vec![],
            quests: vec![],
        })
        .collect()
    }

    #[test]
    fn act_ii_does_not_match_act_i() {
        let st = mk_stages();
        assert_eq!(
            match_stage_idx("Act II - Van Route 1", "Edith", "", &st),
            Some(7)
        );
        assert_eq!(
            match_stage_idx("Act II - Rean Route 1", "Basel", "", &st),
            Some(8)
        );
        assert_eq!(
            match_stage_idx("Act I - Part 1", "Western Outskirts", "", &st),
            Some(2)
        );
        assert_eq!(
            match_stage_idx("Act I - Part 2", "Blacklight District", "", &st),
            Some(4)
        );
        assert_eq!(
            match_stage_idx("Act I - Part 3", "Lèvre District", "", &st),
            Some(6)
        );
    }

    #[test]
    fn ed9_crc32_deterministic() {
        let crc = ed9_save_crc32(b"FalcomED9");
        assert_ne!(crc, 0);
        assert_eq!(crc, ed9_save_crc32(b"FalcomED9"));
    }
}

#[cfg(test)]
mod verification {
    use super::*;
    fn stages() -> Vec<StageData> {
        serde_json::from_slice(include_bytes!("../../glossary_stages.json")).unwrap()
    }
    #[test]
    fn all_labels() {
        let stages = stages();
        assert_eq!(stages.len(), 21);
        for (i, s) in stages.iter().enumerate() {
            assert_eq!(match_stage_idx(&s.label, "", "", &stages), Some(i))
        }
        assert_eq!(
            match_stage_idx("Act II", "Edith", "Rean Lv13 Van Lv6", &stages),
            None
        );
        assert_eq!(
            match_stage_idx(
                "Act I - Part 1",
                "Edith - Centre Marché",
                "Morning",
                &stages
            ),
            Some(1)
        );
        assert_eq!(
            match_stage_idx("Act III", "Van Route 4", "Rean Lv13", &stages),
            Some(14)
        );
        // Verify all 21 chapters including (autosave) prefixes & possessive route names
        let cases: [(&str, &str, &str, usize); 21] = [
            ("Prologue", "VAR-halla Sector", "", 0),
            ("(autosave)Act I - Part 1", "Edith - Old Town", "Morning", 1),
            ("Act I - Part 1", "Western Outskirts", "Morning", 2),
            ("(autosave)Act I - Part 2", "Edith - Tyrell District", "Afternoon", 3),
            ("Act I - Part 2", "Blacklight District", "Afternoon", 4),
            ("(autosave)Act I - Part 3", "Edith - Old Town", "Night", 5),
            ("Act I - Part 3", "Lèvre District", "Night", 6),
            ("Act II - Rean's Route 1", "Basel", "", 7),
            ("(autosave)Act II - Van's Route 1", "Edith", "", 8),
            ("Act II - Kevin's Route 1", "Tharbad", "", 9),
            ("Intermission", "Interstitial Sanctum", "", 10),
            ("Act II - Rean's Route 2", "Basel", "", 11),
            ("Act II - Van's Route 2", "Edith", "", 12),
            ("Act II - Van's Route 3", "Edith", "", 13),
            ("Act III - Van's Route 4", "Anchorville", "", 14),
            ("Act III - Kevin's Route 2", "Tharbad", "", 15),
            ("Act III - Van's Route 5", "Anchorville", "", 16),
            ("Act III - Rean's Route 3", "Longlai", "", 17),
            ("Act III - Van's Route 6", "Edith", "", 18),
            ("Act III - Kevin's Route 3", "Tharbad", "", 19),
            ("(autosave)Finale", "Vantail", "", 20),
        ];
        for (title, sub, det, expected) in cases {
            assert_eq!(
                match_stage_idx(title, sub, det, &stages),
                Some(expected),
                "Stage mismatch for ({title}, {sub}, {det})"
            );
        }
        // Verify all 49 quest panel titles strip prefix to exact DB keys (no Anchorville Bounty 1/2 collision)
        let db: SaveDb = serde_json::from_slice(include_bytes!("../../kai_save_db.json")).unwrap();
        for st in &stages {
            for q in &st.quests {
                let stripped = q
                    .t
                    .split_once(':')
                    .filter(|(p, _)| {
                        let pl = p.to_ascii_lowercase();
                        pl.contains("4spg") || pl.contains("topic")
                    })
                    .map(|(_, rest)| rest)
                    .unwrap_or(&q.t);
                let nk = norm_sync(stripped);
                assert!(
                    db.quests.contains_key(&nk),
                    "Quest '{}' did not exact-match DB key '{}'",
                    q.t,
                    nk
                );
            }
        }
    }
    #[test]
    fn reject_corrupt() {
        let file = std::env::temp_dir().join(format!("kai-crc-{}.test", std::process::id()));
        let mut b = vec![0u8; MIN_MAIN_SAVE_LEN];
        let c = ed9_save_crc32(&b[12..]);
        b[8..12].copy_from_slice(&c.to_le_bytes());
        fs::write(&file, &b).unwrap();
        assert!(read_and_decompress_with_retry(&file).is_ok());
        b[20] ^= 1;
        fs::write(&file, &b).unwrap();
        assert!(read_and_decompress_with_retry(&file).is_err());
        fs::write(&file, &b[..55]).unwrap();
        assert!(read_and_decompress_with_retry(&file).is_err());
        fs::remove_file(file).unwrap();
    }
    #[test]
    #[ignore = "Set KAI_SAMPLE to a copy of user.dat"]
    fn real_slot() {
        let path = PathBuf::from(std::env::var_os("KAI_SAMPLE").unwrap());
        let db: SaveDb = serde_json::from_slice(include_bytes!("../../kai_save_db.json")).unwrap();
        let snap = read_latest_save_snapshot(&stages(), &db, &path, String::new()).unwrap();
        assert!(snap.crc_ok);
        println!("{}", serde_json::to_string(&snap).unwrap());
    }
}
