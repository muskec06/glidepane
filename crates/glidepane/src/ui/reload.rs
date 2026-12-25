//! Hot reload: the files a `Ui` was loaded from are watched by
//! their modification time and size (std only, polled by the app); `reload`
//! checks them again and rebuilds the UI, keeping `in`/`out` values, the
//! built screens, the current screen, the theme and the app's callbacks. A
//! file with errors keeps the old UI.

use super::{Transition, Ui, Value};
use glidepane_lang::Error;
use glidepane_lang::ast::{DeclKind, File, Item};
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

/// The root file and a stamp of every file read.
pub(super) struct Watch {
    pub path: PathBuf,
    /// Folders the files may come from (None: the root file's folder).
    pub allowed: Option<Vec<PathBuf>>,
    pub stamps: Vec<(PathBuf, Option<(SystemTime, u64)>)>,
}

fn stamp(p: &Path) -> Option<(SystemTime, u64)> {
    let m = std::fs::metadata(p).ok()?;
    Some((m.modified().ok()?, m.len()))
}

impl Watch {
    pub fn new(path: &Path, files: &[PathBuf], allowed: Option<&[PathBuf]>) -> Watch {
        Watch {
            path: path.to_path_buf(),
            allowed: allowed.map(<[PathBuf]>::to_vec),
            stamps: files.iter().map(|p| (p.clone(), stamp(p))).collect(),
        }
    }

    fn changed(&self) -> bool {
        self.stamps.iter().any(|(p, s)| stamp(p) != *s)
    }

    /// Takes the current stamps (after a failed reload, so the same broken
    /// state is reported once) and also watches `tried`: files the failed
    /// load wanted, a `use` added in the broken version among them.
    fn touch(&mut self, tried: &[PathBuf]) {
        for (p, s) in &mut self.stamps {
            *s = stamp(p);
        }
        for p in tried {
            if !self.stamps.iter().any(|(q, _)| q == p) {
                self.stamps.push((p.clone(), stamp(p)));
            }
        }
    }
}

/// What a reload did.
#[derive(Clone, Debug)]
pub struct Reloaded {
    /// Load, check and rebuild time in ms.
    pub ms: f64,
    /// `in`/`out` values carried over.
    pub kept: usize,
    /// Files watched now.
    pub files: usize,
}

/// `in` and `out` names of screen `name`.
fn io_names<'a>(files: &'a [File], name: &str) -> Vec<&'a str> {
    let Some(sc) = files.iter().flat_map(|f| f.screens.iter()).find(|s| s.name.text == name) else {
        return vec![];
    };
    sc.body
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Decl { kind: DeclKind::In | DeclKind::Out, name, .. } => Some(name.text.as_str()),
            _ => None,
        })
        .collect()
}

impl Ui {
    /// Whether a watched file changed since the last load or reload (false
    /// for a UI not loaded from a file).
    pub fn files_changed(&self) -> bool {
        self.watch.as_ref().is_some_and(Watch::changed)
    }

    /// Loads the files again and rebuilds the UI at time `now_ms`. On errors
    /// the UI stays as it was and the errors are returned.
    pub fn reload(&mut self, now_ms: f64) -> Result<Reloaded, Vec<Error>> {
        let start = Instant::now();
        let Some((path, allowed)) = self.watch.as_ref().map(|w| (w.path.clone(), w.allowed.clone())) else {
            return Err(vec![Error::bare(glidepane_lang::Kind::File, "", "not loaded from a file")]);
        };
        let loader = super::loader_for(&path, allowed.as_deref());
        let mut tried = vec![];
        let program = match loader.map_err(|e| vec![e]).and_then(|l| l.load_seen(&path, &mut tried)) {
            Ok(p) => p,
            Err(e) => {
                if let Some(w) = &mut self.watch {
                    w.touch(&tried);
                }
                return Err(e);
            }
        };
        let mut next = Ui::new(program.files, self.fonts.clone());
        next.watch = Some(Watch::new(&path, &program.paths, allowed.as_deref()));
        next.display = self.display;
        {
            let old = self.images.borrow();
            let mut imgs = next.images.borrow_mut();
            imgs.allowed = old.allowed.clone();
            for (name, img) in old.app_images() {
                imgs.set_shared(&mut next.store, &name, img);
            }
        }
        next.scale = self.scale;
        if let Some(t) = self.theme() {
            next.set_theme(t, 0.0);
        }
        if let Some(t) = self.strings() {
            next.set_strings(t);
        }
        // the screens built before, in the same order (the first sets the size)
        let current = self.current_screen().to_string();
        let mut kept = 0;
        for i in 0..self.screens.len() {
            let name = self.screens[i].name.clone();
            let Some(ni) = next.add_screen(&name) else { continue };
            let names: Vec<String> = io_names(&next.files, &name).into_iter().map(String::from).collect();
            for n in names {
                let (Some(old), Some(&new)) = (self.screens[i].env.decls.get(&n), next.screens[ni].env.decls.get(&n))
                else {
                    continue;
                };
                let v: Value = self.store.get(*old).clone();
                if std::mem::discriminant(&v) == std::mem::discriminant(next.store.get(new)) {
                    next.store.set(new, v);
                    kept += 1;
                }
            }
        }
        if next.screens.is_empty() {
            // the screens were renamed: show the first one
            if let Some(first) = next.files.iter().flat_map(|f| f.screens.iter()).next().map(|s| s.name.text.clone()) {
                next.add_screen(&first);
            }
        } else if next.screens.iter().any(|s| s.name == current) {
            next.show(&current, Transition::None);
        }
        if let Err(e) = next.check_built(&path) {
            if let Some(w) = &mut self.watch {
                w.touch(&program.paths);
            }
            return Err(e);
        }
        next.callbacks = std::mem::take(&mut self.callbacks);
        next.timers = std::mem::take(&mut self.timers);
        next.clipboard = std::mem::take(&mut self.clipboard);
        next.last_frame = now_ms;
        next.frame(now_ms);
        // the host's next frame repaints everything: nothing of the old scene is valid
        next.repaint = true;
        let files = program.paths.len();
        *self = next;
        Ok(Reloaded { ms: start.elapsed().as_secs_f64() * 1000.0, kept, files })
    }
}
