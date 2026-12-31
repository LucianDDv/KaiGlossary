use std::borrow::Cow;
use std::collections::HashMap;
use std::fs::File;
use std::io::{Cursor, Read};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use zip::ZipArchive;

static ASSETS_ZIP: &[u8] = include_bytes!("../assets.zip");

/// Zero-copy index into the embedded ZIP_STORED `assets.zip`, with optional
/// runtime override from a user-supplied `guide_pack.zip` on disk.
pub struct AssetStore {
    index: HashMap<String, (usize, usize)>,
    external: Option<(PathBuf, Mutex<ZipArchive<File>>)>,
}

fn find_external_pack() -> Option<PathBuf> {
    let candidates = [
        crate::progress::app_data_dir().join("guide_pack.zip"),
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("guide_pack.zip")))
            .unwrap_or_default(),
    ];
    candidates.into_iter().find(|p| p.is_file())
}

impl AssetStore {
    pub fn load() -> Arc<Self> {
        let mut index = HashMap::with_capacity(1700);
        let cursor = Cursor::new(ASSETS_ZIP);
        if let Ok(mut archive) = ZipArchive::new(cursor) {
            for i in 0..archive.len() {
                if let Ok(f) = archive.by_index(i) {
                    if f.is_file() && f.compression() == zip::CompressionMethod::Stored {
                        let start = f.data_start() as usize;
                        let len = f.size() as usize;
                        if start + len <= ASSETS_ZIP.len() {
                            index.insert(f.name().to_string(), (start, len));
                        }
                    }
                }
            }
        }
        let external = find_external_pack().and_then(|path| {
            File::open(&path)
                .ok()
                .and_then(|f| ZipArchive::new(f).ok())
                .map(|z| (path, Mutex::new(z)))
        });
        Arc::new(Self { index, external })
    }

    pub fn external_pack_path(&self) -> Option<String> {
        self.external
            .as_ref()
            .map(|(p, _)| p.display().to_string())
    }

    pub fn get(&self, path: &str) -> Option<Cow<'static, [u8]>> {
        let key = path.trim_start_matches('/');
        if let Some((_, ref mtx)) = self.external {
            if let Ok(mut z) = mtx.lock() {
                if let Ok(mut f) = z.by_name(key) {
                    let mut buf = Vec::with_capacity(f.size() as usize);
                    if f.read_to_end(&mut buf).is_ok() {
                        return Some(Cow::Owned(buf));
                    }
                }
            }
        }
        let &(start, len) = self.index.get(key)?;
        Some(Cow::Borrowed(&ASSETS_ZIP[start..start + len]))
    }
}

pub fn content_type_for(path: &str) -> &'static str {
    let p = path.to_ascii_lowercase();
    if p.ends_with(".html") {
        "text/html; charset=utf-8"
    } else if p.ends_with(".json") {
        "application/json; charset=utf-8"
    } else if p.ends_with(".png") {
        "image/png"
    } else if p.ends_with(".jpg") || p.ends_with(".jpeg") {
        "image/jpeg"
    } else if p.ends_with(".webp") {
        "image/webp"
    } else if p.ends_with(".gif") {
        "image/gif"
    } else if p.ends_with(".mp4") {
        "video/mp4"
    } else if p.ends_with(".webm") {
        "video/webm"
    } else if p.ends_with(".svg") {
        "image/svg+xml"
    } else if p.ends_with(".css") {
        "text/css; charset=utf-8"
    } else if p.ends_with(".js") {
        "application/javascript; charset=utf-8"
    } else {
        "application/octet-stream"
    }
}
