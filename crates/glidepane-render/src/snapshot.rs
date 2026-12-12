//! PNG snapshot tests with a tolerance.
//!
//! `assert_snapshot("name", &pixmap, Tolerance::EXACT)` compares against
//! `<root>/snapshots/name.png`, where `<root>` is `GLIDEPANE_SNAPSHOT_ROOT`
//! if set, else the package being tested (`CARGO_MANIFEST_DIR` of the test
//! run). Set `GLIDEPANE_UPDATE_SNAPSHOTS=1` to (re)write the reference. On
//! failure the actual image and a difference image go to
//! `<root>/target/snapshot-failures/`.

use crate::Pixmap;
use std::path::PathBuf;

/// How different two images may be and still match.
#[derive(Clone, Copy, Debug)]
pub struct Tolerance {
    /// Largest allowed difference of one channel of one pixel (0–255).
    pub max_channel: u8,
    /// Pixels whose largest channel difference is at most this are not counted.
    pub noise: u8,
    /// Largest allowed share of counted pixels (0.0–1.0).
    pub max_differing: f64,
}

impl Tolerance {
    pub const EXACT: Self = Self { max_channel: 0, noise: 0, max_differing: 0.0 };
    /// For comparing two different renderers (CPU against GPU): edge and glyph
    /// anti-aliasing may differ freely on up to 3% of the pixels (phase-0/03).
    pub const CROSS_RENDERER: Self = Self { max_channel: 255, noise: 8, max_differing: 0.03 };
}

/// Result of comparing two images of the same size.
#[derive(Clone, Debug, PartialEq)]
pub struct Diff {
    pub max_channel: u8,
    pub mean_channel: f64,
    pub differing_pixels: usize,
    pub total_pixels: usize,
    /// Largest channel difference of each pixel, row-major.
    pub per_pixel: Vec<u8>,
}

impl Diff {
    pub fn differing_share(&self) -> f64 {
        if self.total_pixels == 0 { 0.0 } else { self.differing_pixels as f64 / self.total_pixels as f64 }
    }

    /// Share of pixels whose difference exceeds `noise`.
    pub fn share_above(&self, noise: u8) -> f64 {
        let n = self.per_pixel.iter().filter(|d| **d > noise).count();
        if self.total_pixels == 0 { 0.0 } else { n as f64 / self.total_pixels as f64 }
    }

    pub fn within(&self, t: Tolerance) -> bool {
        self.max_channel <= t.max_channel && self.share_above(t.noise) <= t.max_differing
    }
}

/// Compares two pixmaps; `None` if their sizes differ.
pub fn compare(a: &Pixmap, b: &Pixmap) -> Option<(Diff, Pixmap)> {
    if (a.width, a.height) != (b.width, b.height) {
        return None;
    }
    let mut image = Pixmap::new(a.width, a.height);
    let (mut max, mut sum, mut differing) = (0u8, 0u64, 0usize);
    let mut per_pixel = Vec::with_capacity(a.width as usize * a.height as usize);
    for ((pa, pb), out) in a.data.chunks(4).zip(b.data.chunks(4)).zip(image.data.chunks_mut(4)) {
        let d = pa.iter().zip(pb).map(|(x, y)| x.abs_diff(*y)).max().unwrap_or(0);
        sum += pa.iter().zip(pb).map(|(x, y)| x.abs_diff(*y) as u64).sum::<u64>();
        max = max.max(d);
        per_pixel.push(d);
        if d > 0 {
            differing += 1;
            out.copy_from_slice(&[255, 0, 255, 255]);
        } else {
            out.copy_from_slice(&[pa[0] / 4, pa[1] / 4, pa[2] / 4, 255]);
        }
    }
    let total = a.width as usize * a.height as usize;
    let mean = if total == 0 { 0.0 } else { sum as f64 / (total * 4) as f64 };
    Some((
        Diff { max_channel: max, mean_channel: mean, differing_pixels: differing, total_pixels: total, per_pixel },
        image,
    ))
}

/// Where `snapshots/` is: read at run time, never this crate's own folder
/// (which is read-only when it comes from crates.io).
fn snapshot_root() -> PathBuf {
    let root = std::env::var_os("GLIDEPANE_SNAPSHOT_ROOT")
        .or_else(|| std::env::var_os("CARGO_MANIFEST_DIR"))
        .map_or_else(|| PathBuf::from("."), PathBuf::from);
    root.canonicalize().unwrap_or(root)
}

/// Panics with a readable message if `actual` does not match the stored snapshot.
pub fn assert_snapshot(name: &str, actual: &Pixmap, tolerance: Tolerance) {
    assert!(
        !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'),
        "snapshot name must be [A-Za-z0-9_-]+: {name:?}"
    );
    let root = snapshot_root();
    let path = root.join("snapshots").join(format!("{name}.png"));
    let update = std::env::var_os("GLIDEPANE_UPDATE_SNAPSHOTS").is_some_and(|v| v == "1");
    let encoded = actual.encode_png().expect("encode PNG");
    if update || !path.exists() {
        if !update {
            panic!("missing snapshot {}; run with GLIDEPANE_UPDATE_SNAPSHOTS=1 to create it", path.display());
        }
        std::fs::create_dir_all(path.parent().unwrap()).expect("create snapshots/");
        std::fs::write(&path, encoded).expect("write snapshot");
        return;
    }
    let expected = Pixmap::decode_png(&std::fs::read(&path).expect("read snapshot")).expect("decode snapshot");
    let fail_dir = root.join("target/snapshot-failures");
    let fail = |msg: String, diff: Option<&Pixmap>| -> ! {
        std::fs::create_dir_all(&fail_dir).ok();
        std::fs::write(fail_dir.join(format!("{name}.actual.png")), &encoded).ok();
        if let Some(d) = diff {
            std::fs::write(fail_dir.join(format!("{name}.diff.png")), d.encode_png().unwrap_or_default()).ok();
        }
        panic!("snapshot {name}: {msg}; images in {}", fail_dir.display());
    };
    match compare(&expected, actual) {
        None => fail(
            format!("size {}x{} != stored {}x{}", actual.width, actual.height, expected.width, expected.height),
            None,
        ),
        Some((diff, image)) if !diff.within(tolerance) => fail(
            format!(
                "max channel {}, {:.4} of pixels above noise {}; allowed {tolerance:?}",
                diff.max_channel,
                diff.share_above(tolerance.noise),
                tolerance.noise
            ),
            Some(&image),
        ),
        Some(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_counts_differences() {
        let a = Pixmap::new(2, 1);
        let mut b = a.clone();
        b.data[0] = 10;
        let (d, _) = compare(&a, &b).unwrap();
        assert_eq!((d.max_channel, d.differing_pixels), (10, 1));
        assert!(!d.within(Tolerance::EXACT));
        assert!(d.within(Tolerance { max_channel: 10, noise: 0, max_differing: 0.5 }));
        assert!(d.within(Tolerance { max_channel: 10, noise: 10, max_differing: 0.0 }));
        assert!(compare(&a, &Pixmap::new(1, 1)).is_none());
    }
}
