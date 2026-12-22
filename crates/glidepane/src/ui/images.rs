//! Pictures for `image` elements (phase-4/01i): PNG and JPEG files inside
//! the allowed folders, and images the app sets by name (`image "@camera"`,
//! [`Ui::set_image`](super::Ui::set_image)).

use super::Value;
use super::value::Read;
use crate::core::reactive::{Signal, Store};
use crate::core::scene::{ImageData, ImagePixels};
use crate::render::Pixmap;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Largest picture, files and app images alike (docs/ui-language-v0.md §9).
pub const MAX_IMAGE_PIXELS: u64 = 16_000_000;
/// App image names at most.
pub const MAX_APP_IMAGES: usize = 64;
/// Largest image file read.
pub const MAX_IMAGE_FILE: u64 = 64 << 20;

pub(crate) struct Images {
    /// Folders files may come from; empty: none.
    pub allowed: Vec<PathBuf>,
    files: HashMap<PathBuf, Result<ImageData, String>>,
    /// App images by name, each with a version signal (an update redraws
    /// only the elements showing it).
    app: HashMap<String, (ImageData, Signal<Value>)>,
    /// Bumped when the app sets a name for the first time.
    any: Signal<Value>,
}

impl Images {
    pub fn new(store: &mut Store) -> Self {
        Images { allowed: vec![], files: HashMap::new(), app: HashMap::new(), any: store.signal(Value::Num(0.0)) }
    }

    /// The picture for `src` (a path relative to `dir`, or `@name`), read
    /// through `r` so a binding follows app updates.
    pub fn get(&mut self, src: &str, dir: &Path, r: &dyn Read) -> Result<ImageData, String> {
        if let Some(name) = src.strip_prefix('@') {
            return match self.app.get(name) {
                Some((img, sig)) => {
                    r.read(*sig);
                    Ok(img.clone())
                }
                None => {
                    r.read(self.any);
                    Err(format!("the app has not set image `{src}`"))
                }
            };
        }
        let path = self.resolve(src, dir)?;
        self.files.entry(path.clone()).or_insert_with(|| read(&path)).clone()
    }

    fn resolve(&self, raw: &str, dir: &Path) -> Result<PathBuf, String> {
        if raw.is_empty() {
            return Err("no file named".into());
        }
        if raw.contains("://") || raw.starts_with("//") {
            return Err(format!("`{raw}`: URLs are not allowed"));
        }
        // a screen loaded by a relative path has a relative folder; the
        // allowed folders are absolute
        let joined = std::path::absolute(dir.join(raw)).map_err(|e| format!("cannot open `{raw}`: {e}"))?;
        let outside = || format!("`{raw}` is outside the allowed folders");
        if !self.allowed.iter().any(|a| glidepane_lang::loader::lexical(&joined).starts_with(a)) {
            return Err(outside());
        }
        let canon = joined.canonicalize().map_err(|e| format!("cannot open `{raw}`: {e}"))?;
        if !self.allowed.iter().any(|a| canon.starts_with(a)) {
            return Err(outside());
        }
        Ok(canon)
    }

    /// Sets app image `name`; false when it is too large or empty.
    pub fn set(&mut self, store: &mut Store, name: &str, pm: Pixmap) -> bool {
        let (w, h) = (pm.width, pm.height);
        if w == 0 || h == 0 || w as u64 * h as u64 > MAX_IMAGE_PIXELS || pm.data.len() != w as usize * h as usize * 4 {
            return false;
        }
        if !self.app.contains_key(name) && self.app.len() >= MAX_APP_IMAGES {
            return false;
        }
        let img = ImageData(Arc::new(ImagePixels { width: w, height: h, rgba: pm.data }));
        match self.app.get_mut(name) {
            Some((old, sig)) => {
                *old = img;
                let n = store.get(*sig).num();
                store.set(*sig, Value::Num(n + 1.0));
            }
            None => {
                let sig = store.signal(Value::Num(0.0));
                self.app.insert(name.to_string(), (img, sig));
                let n = store.get(self.any).num();
                store.set(self.any, Value::Num(n + 1.0));
            }
        }
        true
    }

    /// App images by name (to carry them over a reload).
    pub fn app_images(&self) -> Vec<(String, ImageData)> {
        self.app.iter().map(|(k, (img, _))| (k.clone(), img.clone())).collect()
    }

    /// Sets an app image from pixels already shared (a reload).
    pub fn set_shared(&mut self, store: &mut Store, name: &str, img: ImageData) {
        let sig = store.signal(Value::Num(0.0));
        self.app.insert(name.to_string(), (img, sig));
    }
}

/// The bytes of an image file: a regular file (not a FIFO or device, which
/// could block forever) of at most MAX_IMAGE_FILE bytes, also if it grows
/// while it is read.
pub(crate) fn read_file(path: &Path) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let shown = path.display();
    let not_file = || format!("`{shown}` is not a regular file");
    // checked before opening: opening a FIFO waits for a writer
    if !std::fs::metadata(path).map_err(|e| format!("cannot open `{shown}`: {e}"))?.is_file() {
        return Err(not_file());
    }
    let mut open = std::fs::OpenOptions::new();
    open.read(true);
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        open.custom_flags(libc::O_NONBLOCK); // and if it was swapped for one since
    }
    let file = open.open(path).map_err(|e| format!("cannot open `{shown}`: {e}"))?;
    let meta = file.metadata().map_err(|e| format!("cannot open `{shown}`: {e}"))?;
    if !meta.is_file() {
        return Err(not_file());
    }
    let too_big = || format!("`{shown}` is over {} MB", MAX_IMAGE_FILE >> 20);
    if meta.len() > MAX_IMAGE_FILE {
        return Err(too_big());
    }
    let mut bytes = Vec::with_capacity(meta.len() as usize);
    file.take(MAX_IMAGE_FILE + 1).read_to_end(&mut bytes).map_err(|e| format!("cannot read `{shown}`: {e}"))?;
    if bytes.len() as u64 > MAX_IMAGE_FILE {
        return Err(too_big());
    }
    Ok(bytes)
}

fn read(path: &Path) -> Result<ImageData, String> {
    let shown = path.display();
    let bytes = read_file(path)?;
    let pm = Pixmap::decode_image(&bytes, MAX_IMAGE_PIXELS).map_err(|e| format!("`{shown}`: {e}"))?;
    Ok(ImageData(Arc::new(ImagePixels { width: pm.width, height: pm.height, rgba: pm.data })))
}
