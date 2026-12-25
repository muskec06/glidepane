//! Loads a screen file and the files it `use`s, inside the allowed folders
//! and the limits of docs/ui-language-v0.md §9, checks everything and expands
//! each screen into a tree of elements (components inlined).

use crate::ast::*;
use crate::check::{ComponentSig, Ctx, child_span};
use crate::error::{Error, Kind, Source, Span};
use crate::parser::parse_file;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub file_bytes: u64,
    pub files: usize,
    pub elements: usize,
    pub repeat: usize,
    pub depth: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self { file_bytes: 1 << 20, files: 256, elements: 20_000, repeat: 10_000, depth: crate::parser::MAX_DEPTH }
    }
}

pub struct Loader {
    pub(crate) allowed: Vec<PathBuf>,
    pub limits: Limits,
    /// Files built into the app, named `@name/file.gp` (the kit
    /// as `@kit`). `use "@kit"` reads `@kit/all.gp`.
    pub(crate) builtin: HashMap<String, String>,
}

/// One element of an expanded screen.
#[derive(Clone, Debug)]
pub struct Node {
    /// Index into `Program::files` of the file the node comes from.
    pub file: usize,
    pub kind: NodeKind,
    /// The element's properties (from the component body, then the instance's).
    pub props: Vec<Property>,
    pub children: Vec<Node>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum NodeKind {
    Element {
        name: String,
        arg: Option<Expr>,
    },
    /// The root of an inlined component: `params` are the instance's
    /// parameter values; the component body is the node's only child.
    Instance {
        component: String,
        params: Vec<Property>,
        file_of_params: usize,
    },
    /// Children are repeated for each item; the count is a literal or an app list.
    Repeat {
        var: String,
        over: Expr,
    },
    If {
        cond: Expr,
    },
}

pub struct Program {
    pub files: Vec<File>,
    /// Screens by name: (file index, expanded tree).
    pub screens: Vec<(String, usize, Node)>,
    /// Token names (equal in every theme).
    pub tokens: Vec<String>,
    /// Number of elements after expansion (a repeat over a list counts once).
    pub elements: usize,
    /// The files read, root first (canonical paths; empty from
    /// `check_program`). Hot reload watches them.
    pub paths: Vec<PathBuf>,
}

impl Program {
    pub fn screen(&self, name: &str) -> Option<&Node> {
        self.screens.iter().find(|s| s.0 == name).map(|s| &s.2)
    }
}

impl Loader {
    /// `allowed`: folders the loader may read (`use`, `image`). They must exist.
    /// The folders files may be read from (canonical).
    pub fn allowed(&self) -> &[PathBuf] {
        &self.allowed
    }

    pub fn new(allowed: &[impl AsRef<Path>]) -> Result<Self, Error> {
        let mut out = vec![];
        for a in allowed {
            let p = a.as_ref();
            out.push(
                p.canonicalize()
                    .map_err(|e| Error::bare(Kind::File, &p.display().to_string(), format!("allowed folder: {e}")))?,
            );
        }
        Ok(Self { allowed: out, limits: Limits::default(), builtin: HashMap::new() })
    }

    /// Adds built-in files: (`@name/file.gp`, text).
    pub fn with_builtin(mut self, files: &[(&str, &str)]) -> Self {
        for (n, t) in files {
            self.builtin.insert(n.to_string(), t.to_string());
        }
        self
    }

    /// A built-in file named by `raw` from a file in `base_dir`.
    fn builtin_path(
        &self,
        raw: &str,
        base_dir: &Path,
        src: &Arc<Source>,
        span: Span,
    ) -> Option<Result<PathBuf, Error>> {
        let base = base_dir.to_str().unwrap_or_default();
        let key = if raw.starts_with('@') {
            if raw.contains('/') { raw.to_string() } else { format!("{raw}/all.gp") }
        } else if base.starts_with('@') {
            format!("{base}/{raw}")
        } else {
            return None;
        };
        Some(if !key.contains("..") && self.builtin.contains_key(&key) {
            Ok(PathBuf::from(key))
        } else {
            let names: Vec<&str> = self.builtin.keys().map(String::as_str).filter(|k| k.ends_with("/all.gp")).collect();
            let mut e = Error::new(Kind::File, src, span, format!("no built-in file `{raw}`"));
            if !names.is_empty() {
                e = e.hint(format!("built in: {}", names.join(", ").replace("/all.gp", "")));
            }
            Err(e)
        })
    }

    /// A loader that may read only the folder of `screen_file`.
    pub fn for_file(screen_file: &Path) -> Result<Self, Error> {
        let dir = screen_file.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
        Self::new(&[dir])
    }

    fn check_path(&self, raw: &str, base_dir: &Path, src: &Arc<Source>, span: Span) -> Result<PathBuf, Error> {
        if let Some(r) = self.builtin_path(raw, base_dir, src, span) {
            return r;
        }
        if raw.contains("://") || raw.starts_with("//") {
            return Err(Error::new(Kind::File, src, span, "URLs are not allowed").hint("use a file path"));
        }
        let joined = base_dir.join(raw);
        // outside by name: the same answer whether the file exists or not
        if !self.allowed.iter().any(|a| lexical(&joined).starts_with(a)) {
            return Err(Error::new(Kind::File, src, span, format!("`{raw}` is outside the allowed folders"))
                .hint("the app decides which folders a screen may read"));
        }
        let canon = joined
            .canonicalize()
            .map_err(|e| Error::new(Kind::File, src, span, format!("cannot open `{raw}`: {e}")))?;
        if !self.allowed.iter().any(|a| canon.starts_with(a)) {
            return Err(Error::new(Kind::File, src, span, format!("`{raw}` is outside the allowed folders"))
                .hint("the app decides which folders a screen may read"));
        }
        Ok(canon)
    }

    fn read(&self, path: &Path, shown: &str, from: Option<(&Arc<Source>, Span)>) -> Result<Arc<Source>, Error> {
        let fail = |kind: Kind, msg: String| match from {
            Some((src, span)) => Error::new(kind, src, span, msg),
            None => Error::bare(kind, shown, msg),
        };
        if let Some(text) = path.to_str().and_then(|p| self.builtin.get(p)) {
            return Ok(Source::new(path.display().to_string(), text.clone()));
        }
        let meta = std::fs::metadata(path).map_err(|e| fail(Kind::File, format!("cannot open `{shown}`: {e}")))?;
        if !meta.is_file() {
            return Err(fail(Kind::File, format!("`{shown}` is not a regular file")));
        }
        if meta.len() > self.limits.file_bytes {
            return Err(fail(Kind::Limit, format!("`{shown}` is larger than {} bytes", self.limits.file_bytes)));
        }
        // read at most the limit, even if the file grew since metadata()
        let mut text = String::new();
        std::fs::File::open(path)
            .and_then(|f| {
                std::io::Read::read_to_string(&mut std::io::Read::take(f, self.limits.file_bytes + 1), &mut text)
            })
            .map_err(|e| fail(Kind::File, format!("cannot read `{shown}`: {e}")))?;
        if text.len() as u64 > self.limits.file_bytes {
            return Err(fail(Kind::Limit, format!("`{shown}` is larger than {} bytes", self.limits.file_bytes)));
        }
        Ok(Source::new(shown, text))
    }

    /// Loads, checks and expands. Errors are all errors found (at least one).
    pub fn load(&self, path: &Path) -> Result<Program, Vec<Error>> {
        self.load_seen(path, &mut vec![])
    }

    /// [`Loader::load`] that also lists in `seen` every file it tried to
    /// read (allowed paths only), also when loading fails: a host watching
    /// for a fix watches these.
    pub fn load_seen(&self, path: &Path, tried: &mut Vec<PathBuf>) -> Result<Program, Vec<Error>> {
        let shown = path.display().to_string();
        let root =
            path.canonicalize().map_err(|e| vec![Error::bare(Kind::File, &shown, format!("cannot open: {e}"))])?;
        if !self.allowed.iter().any(|a| root.starts_with(a)) {
            return Err(vec![Error::bare(Kind::File, &shown, "outside the allowed folders")]);
        }
        let src = self.read(&root, &shown, None).map_err(|e| vec![e])?;
        let mut files = vec![parse_file(&src).map_err(|e| vec![e])?];
        let mut dirs = vec![root.parent().map(Path::to_path_buf).unwrap_or_default()];
        let mut paths = vec![root.clone()];
        tried.push(root.clone());
        let mut seen: HashSet<PathBuf> = HashSet::from([root]);
        let mut errors = vec![];
        let mut i = 0;
        while i < files.len() {
            let uses = files[i].uses.clone();
            let fsrc = files[i].source.clone();
            for u in uses {
                let p = match self.check_path(&u.path, &dirs[i], &fsrc, u.span) {
                    Ok(p) => p,
                    Err(e) => {
                        // a missing file inside the allowed folders: watched until it appears
                        let want = lexical(&dirs[i].join(&u.path));
                        if e.kind == Kind::File && self.allowed.iter().any(|a| want.starts_with(a)) {
                            tried.push(want);
                        }
                        errors.push(e);
                        continue;
                    }
                };
                if !seen.insert(p.clone()) {
                    continue;
                }
                tried.push(p.clone());
                if files.len() >= self.limits.files {
                    errors.push(Error::new(
                        Kind::Limit,
                        &fsrc,
                        u.span,
                        format!("more than {} files", self.limits.files),
                    ));
                    break;
                }
                match self.read(&p, &u.path, Some((&fsrc, u.span))).and_then(|s| parse_file(&s)) {
                    Ok(f) => {
                        dirs.push(p.parent().map(Path::to_path_buf).unwrap_or_default());
                        paths.push(p.clone());
                        files.push(f);
                    }
                    Err(e) => errors.push(e),
                }
            }
            i += 1;
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        let mut program = self.check_program(files, &dirs)?;
        program.paths = paths;
        Ok(program)
    }

    /// Checks parsed files (the first is the root) and expands the screens.
    pub fn check_program(&self, files: Vec<File>, dirs: &[PathBuf]) -> Result<Program, Vec<Error>> {
        let mut errors = vec![];
        // declarations
        let mut comps: HashMap<String, (usize, usize)> = HashMap::new();
        let mut names: HashMap<String, Span> = HashMap::new();
        for (fi, f) in files.iter().enumerate() {
            let decl_names = f
                .themes
                .iter()
                .chain(f.strings.iter())
                .map(|t| &t.name)
                .chain(f.components.iter().map(|c| &c.name))
                .chain(f.screens.iter().map(|s| &s.name));
            for n in decl_names {
                if names.insert(n.text.clone(), n.span).is_some() {
                    errors.push(Error::new(Kind::Duplicate, &f.source, n.span, format!("`{}` defined twice", n.text)));
                }
            }
            for (ci, c) in f.components.iter().enumerate() {
                comps.insert(c.name.text.clone(), (fi, ci));
            }
        }
        // themes: same tokens everywhere; strings tables: same keys everywhere
        let tokens = same_keys(&files, |f| &f.themes, "theme", "tokens", &mut errors);
        let keys = same_keys(&files, |f| &f.strings, "strings", "keys", &mut errors);
        if let Some(k) = keys.iter().find(|k| tokens.contains(k))
            && let Some((f, p)) = files
                .iter()
                .find_map(|f| f.strings.iter().flat_map(|t| &t.tokens).find(|p| &p.name.text == k).map(|p| (f, p)))
        {
            errors.push(
                Error::new(
                    Kind::Duplicate,
                    &f.source,
                    p.name.span,
                    format!("`${k}` is a theme token and a strings key"),
                )
                .hint("give the text another name"),
            );
        }
        let tokens: Vec<String> = tokens.into_iter().chain(keys).collect();
        let token_set: HashSet<String> = tokens.iter().cloned().collect();
        let sigs: HashMap<String, ComponentSig> = comps
            .iter()
            .map(|(n, (fi, ci))| {
                let c = &files[*fi].components[*ci];
                (
                    n.clone(),
                    ComponentSig {
                        params: c.params.iter().map(|p| p.name.text.clone()).collect(),
                        base: c.base.text.clone(),
                        events: c
                            .body
                            .items
                            .iter()
                            .filter_map(|i| match i {
                                crate::ast::Item::Events(n) => Some(n.iter().map(|n| n.text.clone())),
                                _ => None,
                            })
                            .flatten()
                            .collect(),
                    },
                )
            })
            .collect();
        let mut ctx = Ctx { components: &sigs, tokens: &token_set, errors: vec![] };
        for f in &files {
            for c in &f.components {
                ctx.component(&f.source, c);
            }
            for s in &f.screens {
                ctx.screen(&f.source, s);
            }
        }
        errors.append(&mut ctx.errors);
        // images: inside the allowed folders
        for (fi, f) in files.iter().enumerate() {
            let mut check =
                |b: &Block| self.images(b, &f.source, &dirs[fi.min(dirs.len().saturating_sub(1))], &mut errors);
            f.components.iter().for_each(|c| check(&c.body));
            f.screens.iter().for_each(|s| check(&s.body));
        }
        // component cycles
        let mut done = HashSet::new();
        for (name, (fi, ci)) in &comps {
            let c = &files[*fi].components[*ci];
            let mut path = vec![name.clone()];
            if let Some(cycle) = cycle(&files, &comps, &c.body, &mut path, &mut done) {
                errors.push(
                    Error::new(Kind::Cycle, &files[*fi].source, c.name.span, format!("component `{name}` uses itself"))
                        .hint(cycle.join(" → ")),
                );
            }
        }
        if !errors.is_empty() {
            errors.sort_by_key(|e| (e.file().to_string(), e.span.start));
            errors.dedup_by(|a, b| a.span == b.span && a.message == b.message && a.file() == b.file());
            return Err(errors);
        }
        // expansion
        let mut ex = Expander { files: &files, comps: &comps, limits: self.limits, count: 0, depth: 0, errors: vec![] };
        let mut screens = vec![];
        for (fi, f) in files.iter().enumerate() {
            for s in &f.screens {
                let mut root = Node {
                    file: fi,
                    kind: NodeKind::Element { name: "screen".into(), arg: None },
                    props: vec![],
                    children: vec![],
                    span: s.name.span.to(s.body.span),
                };
                ex.count += 1;
                ex.fill(&mut root, fi, &s.body, 1);
                if depth(&root) > self.limits.depth {
                    ex.errors.push(
                        Error::new(
                            Kind::Limit,
                            &f.source,
                            s.name.span,
                            format!("nesting deeper than {} after expanding components", self.limits.depth),
                        )
                        .hint("flatten the screen or its components"),
                    );
                }
                screens.push((s.name.text.clone(), fi, root));
            }
        }
        if !ex.errors.is_empty() {
            return Err(ex.errors);
        }
        let elements = ex.count;
        Ok(Program { files, screens, tokens, elements, paths: vec![] })
    }

    fn images(&self, block: &Block, src: &Arc<Source>, dir: &Path, errors: &mut Vec<Error>) {
        for item in &block.items {
            if let Item::Child(c) = item {
                match c {
                    Child::Element { name, arg, block } => {
                        if name.text == "image"
                            && let Some(a) = arg
                        {
                            match a.plain_str() {
                                // `@name`: an image the app sets
                                Some(p) if p.starts_with('@') => {}
                                Some(p) => {
                                    if let Err(e) = self.check_path(p, dir, src, a.span) {
                                        errors.push(e);
                                    }
                                }
                                None => {
                                    // a computed path is checked when it is opened (runtime)
                                }
                            }
                        }
                        self.images(block, src, dir, errors);
                    }
                    Child::Instance { block, .. } | Child::Repeat { block, .. } | Child::If { block, .. } => {
                        self.images(block, src, dir, errors)
                    }
                }
            }
        }
    }
}

/// `p` with `.` and `..` resolved by name only (no file system access).
pub fn lexical(p: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other),
        }
    }
    out
}

/// Slots the runtime builds at most for a repeat over a non-literal list
/// (glidepane's MAX_REPEAT); counted so that nested repeats hit the limit
/// at load time instead of exhausting memory at run time.
pub const RUNTIME_REPEAT: usize = 1000;

/// A component that uses itself, directly or through others: the path to it
/// (None: no cycle). Depth-first over the component graph with a visited
/// set, so a wide or deep graph is linear, not exponential.
fn cycle(
    files: &[File],
    comps: &HashMap<String, (usize, usize)>,
    block: &Block,
    path: &mut Vec<String>,
    done: &mut HashSet<String>,
) -> Option<Vec<String>> {
    if path.len() > 4 * crate::parser::MAX_DEPTH {
        return None; // too deep to be a screen: the expansion reports the nesting
    }
    for item in &block.items {
        let Item::Child(c) = item else { continue };
        let found = match c {
            Child::Instance { name, block } => {
                if path.contains(&name.text) {
                    let mut p = path.clone();
                    p.push(name.text.clone());
                    return Some(p);
                }
                let mut r = None;
                if !done.contains(&name.text)
                    && let Some((fi, ci)) = comps.get(&name.text)
                {
                    path.push(name.text.clone());
                    r = cycle(files, comps, &files[*fi].components[*ci].body, path, done);
                    path.pop();
                    if r.is_none() {
                        done.insert(name.text.clone());
                    }
                }
                r.or_else(|| cycle(files, comps, block, path, done))
            }
            Child::Element { block, .. } | Child::Repeat { block, .. } | Child::If { block, .. } => {
                cycle(files, comps, block, path, done)
            }
        };
        if found.is_some() {
            return found;
        }
    }
    None
}

struct Expander<'a> {
    files: &'a [File],
    comps: &'a HashMap<String, (usize, usize)>,
    limits: Limits,
    count: usize,
    depth: usize,
    errors: Vec<Error>,
}

impl Expander<'_> {
    /// Adds `block`'s properties and children to `node`. `mult`: how many
    /// times this block exists (literal repeat counts multiply).
    fn fill(&mut self, node: &mut Node, fi: usize, block: &Block, mult: usize) {
        let src = self.files[fi].source.clone();
        if self.depth > 2 * self.limits.depth {
            if self.errors.is_empty() {
                self.errors.push(
                    Error::new(Kind::Limit, &src, block.span, format!("nesting deeper than {}", self.limits.depth))
                        .hint("flatten the screen or its components"),
                );
            }
            return;
        }
        self.depth += 1;
        self.fill_items(node, fi, block, mult, &src);
        self.depth -= 1;
    }

    fn fill_items(&mut self, node: &mut Node, fi: usize, block: &Block, mult: usize, src: &Arc<Source>) {
        for item in &block.items {
            match item {
                Item::Property(p) => node.props.push(p.clone()),
                Item::Child(c) => {
                    if !self.errors.is_empty() {
                        return;
                    }
                    let child = self.child(fi, c, mult, src);
                    if let Some(child) = child {
                        node.children.push(child);
                    }
                }
                _ => {}
            }
        }
    }

    fn bump(&mut self, src: &Arc<Source>, span: Span, mult: usize) -> bool {
        self.count = self.count.saturating_add(mult);
        if self.count > self.limits.elements {
            self.errors.push(
                Error::new(
                    Kind::Limit,
                    src,
                    span,
                    format!("more than {} elements after expansion", self.limits.elements),
                )
                .hint("components and literal repeat counts multiply"),
            );
            return false;
        }
        true
    }

    fn child(&mut self, fi: usize, c: &Child, mult: usize, src: &Arc<Source>) -> Option<Node> {
        let span = child_span(c);
        match c {
            Child::Element { name, arg, block } => {
                if !self.bump(src, span, mult) {
                    return None;
                }
                let mut n = Node {
                    file: fi,
                    kind: NodeKind::Element { name: name.text.clone(), arg: arg.clone() },
                    props: vec![],
                    children: vec![],
                    span,
                };
                self.fill(&mut n, fi, block, mult);
                Some(n)
            }
            Child::Instance { name, block } => {
                let (cfi, ci) = *self.comps.get(&name.text)?;
                let comp = &self.files[cfi].components[ci];
                let mut body = Node {
                    file: cfi,
                    kind: NodeKind::Element { name: comp.base.text.clone(), arg: None },
                    props: vec![],
                    children: vec![],
                    span: comp.name.span.to(comp.body.span),
                };
                if !self.bump(src, span, mult) {
                    return None;
                }
                self.fill(&mut body, cfi, &comp.body.clone(), mult);
                // instance properties that are not parameters override the base element's
                let params: HashSet<&str> = comp.params.iter().map(|p| p.name.text.as_str()).collect();
                let mut values = vec![];
                for item in &block.items {
                    if let Item::Property(p) = item {
                        if params.contains(p.name.text.as_str()) {
                            values.push(p.clone());
                        } else {
                            body.props.retain(|q| q.name.text != p.name.text);
                            body.props.push(p.clone());
                        }
                    }
                }
                Some(Node {
                    file: fi,
                    kind: NodeKind::Instance { component: name.text.clone(), params: values, file_of_params: fi },
                    props: vec![],
                    children: vec![body],
                    span,
                })
            }
            Child::Repeat { var, over, block, .. } => {
                let times = match &over.kind {
                    ExprKind::Number(v, _) => {
                        if *v < 0.0 || v.fract() != 0.0 {
                            self.errors.push(Error::new(
                                Kind::Rule,
                                src,
                                over.span,
                                "repeat count must be a whole number",
                            ));
                            return None;
                        }
                        if *v as usize > self.limits.repeat {
                            self.errors.push(Error::new(
                                Kind::Limit,
                                src,
                                over.span,
                                format!("repeat count above {}", self.limits.repeat),
                            ));
                            return None;
                        }
                        (*v as usize).max(1)
                    }
                    ExprKind::List(items) => items.len().max(1),
                    // an app list: up to the run-time cap of slots
                    _ => RUNTIME_REPEAT,
                };
                let mut n = Node {
                    file: fi,
                    kind: NodeKind::Repeat { var: var.text.clone(), over: over.clone() },
                    props: vec![],
                    children: vec![],
                    span,
                };
                self.fill(&mut n, fi, block, mult.saturating_mul(times));
                Some(n)
            }
            Child::If { cond, block, .. } => {
                let mut n =
                    Node { file: fi, kind: NodeKind::If { cond: cond.clone() }, props: vec![], children: vec![], span };
                self.fill(&mut n, fi, block, mult);
                Some(n)
            }
        }
    }
}

/// Depth of an expanded tree (screen = 1).
pub fn depth(n: &Node) -> usize {
    1 + n.children.iter().map(depth).max().unwrap_or(0)
}

/// The token names of a kind of table (theme or strings), checked to be the
/// same in every table of that kind.
fn same_keys(
    files: &[File],
    tables: impl Fn(&File) -> &Vec<crate::ast::Theme>,
    kind: &str,
    what: &str,
    errors: &mut Vec<Error>,
) -> Vec<String> {
    let mut tokens: Option<(Vec<String>, String)> = None;
    for f in files {
        for t in tables(f) {
            let mut set: Vec<String> = t.tokens.iter().map(|p| p.name.text.clone()).collect();
            let mut dup = HashSet::new();
            for p in &t.tokens {
                if !dup.insert(&p.name.text) {
                    errors.push(Error::new(
                        Kind::Duplicate,
                        &f.source,
                        p.name.span,
                        format!("{} `{}` defined twice", if kind == "theme" { "token" } else { "key" }, p.name.text),
                    ));
                }
            }
            set.sort();
            set.dedup();
            match &tokens {
                None => tokens = Some((set, t.name.text.clone())),
                Some((first, first_name)) if *first != set => {
                    let missing: Vec<&String> = first
                        .iter()
                        .filter(|x| !set.contains(x))
                        .chain(set.iter().filter(|x| !first.contains(x)))
                        .collect();
                    errors.push(
                        Error::new(
                            Kind::Rule,
                            &f.source,
                            t.name.span,
                            format!("{kind} `{}` and {kind} `{first_name}` define different {what}", t.name.text),
                        )
                        .hint(format!(
                            "differs in: {}",
                            missing.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")
                        )),
                    );
                }
                _ => {}
            }
        }
    }
    tokens.map(|t| t.0).unwrap_or_default()
}
