//! Every `.gp` file of the repository is already in `glidepane fmt` layout,
//! and formatting is stable.

use std::path::Path;

fn gp_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if p.is_dir() && !name.starts_with('.') && name != "target" {
            gp_files(&p, out);
        } else if name.ends_with(".gp") {
            out.push(p);
        }
    }
}

#[test]
fn repository_files_are_formatted() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = vec![];
    gp_files(&root, &mut files);
    assert!(files.len() > 30, "{} files", files.len());
    let mut bad = vec![];
    for f in &files {
        let text = std::fs::read_to_string(f).unwrap();
        let out = glidepane_lang::format_source(&f.display().to_string(), &text).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(glidepane_lang::format_source("again", &out).unwrap(), out);
        if out != text {
            bad.push(f.display().to_string());
        }
    }
    assert!(bad.is_empty(), "run `glidepane fmt` on: {bad:?}");
}
