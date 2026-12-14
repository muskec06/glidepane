//! phase-4/01i: `image` elements: PNG and JPEG files, `fit`, natural size,
//! app images set per frame (`image "@name"`, Ui::set_image), limits.

use glidepane::demo;
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::session::Session;
use glidepane::ui::Ui;
use serde_json::json;
use std::path::{Path, PathBuf};

fn guide() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/guide")
}

fn load(path: &Path) -> Ui {
    let mut ui = Ui::load(path, None, demo::shared_fonts().unwrap())
        .unwrap_or_else(|e| panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
    ui.frame(0.0);
    ui
}

fn write(name: &str, src: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gp-images-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("s.gp");
    std::fs::write(&f, src).unwrap();
    f
}

fn solid(w: u32, h: u32, c: [u8; 4]) -> Pixmap {
    Pixmap { width: w, height: h, data: c.repeat((w * h) as usize) }
}

#[test]
fn jpeg_draws_like_its_png() {
    let png = Pixmap::decode_image(&std::fs::read(guide().join("images/hills.png")).unwrap(), 1 << 24).unwrap();
    let jpg = Pixmap::decode_image(&std::fs::read(guide().join("images/hills.jpg")).unwrap(), 1 << 24).unwrap();
    assert_eq!((jpg.width, jpg.height), (png.width, png.height));
    let n = (png.width * png.height) as usize;
    let mut sum = 0u64;
    let mut far = 0;
    for i in 0..n {
        let d = (0..3).map(|c| (png.data[i * 4 + c] as i32 - jpg.data[i * 4 + c] as i32).unsigned_abs()).max().unwrap();
        sum += d as u64;
        far += (d > 24) as usize;
        assert_eq!(jpg.data[i * 4 + 3], 255);
    }
    let mean = sum as f64 / n as f64;
    assert!(mean < 3.0 && far < n / 100, "mean {mean:.2}, {far} pixels off by more than 24");
    // the screen draws them: natural size from the file, cover fills its box
    let ui = load(&guide().join("image.gp"));
    let d = ui.dump();
    assert!(d.contains("\"box\":[24,260,320,200]"), "natural size");
    assert!(ui.lint().is_empty(), "{:?}", ui.lint());
}

#[test]
fn an_app_image_updated_every_frame_is_drawn_and_only_its_box_redrawn() {
    let f = write(
        "app",
        r#"screen S {
  size: 320, 240; fill: #101010
  image "@cam" { at: 40, 30; size: 160, 120 }
  rect { at: 240, 30; size: 40, 40; fill: #ff0000 }
}"#,
    );
    let mut ui = load(&f);
    assert_eq!(ui.lint().iter().map(|l| l.rule).collect::<Vec<_>>(), ["image"], "nothing set yet");
    let mut cpu = CpuRenderer::new(Fonts::inter().unwrap(), 0);
    let s = ui.scene();
    let mut pm = Pixmap::new(s.width, s.height);
    cpu.render(s, &mut pm, &[s.full_rect()]);
    assert_eq!(pm.pixel(120, 90), [16, 16, 16, 255]);
    for i in 1..=30u32 {
        let c = [(i * 8) as u8, 255 - (i * 8) as u8, 60, 255];
        assert!(ui.set_image("cam", solid(64, 48, c)));
        let damage = ui.frame(i as f64 * 16.7);
        assert!(!damage.is_empty(), "frame {i}");
        for r in &damage {
            assert!(r.x >= 39 && r.y >= 29 && r.x + r.w <= 201 && r.y + r.h <= 151, "frame {i}: {r:?}");
        }
        cpu.render(ui.scene(), &mut pm, &damage);
        assert_eq!(pm.pixel(120, 90), c, "frame {i}");
        assert_eq!(pm.pixel(260, 50), [255, 0, 0, 255]);
    }
    assert!(ui.lint().is_empty());
    // a new size keeps the box (fit: contain, centred)
    assert!(ui.set_image("cam", solid(32, 48, [0, 0, 255, 255])));
    let damage = ui.frame(600.0);
    cpu.render(ui.scene(), &mut pm, &damage);
    assert_eq!(pm.pixel(120, 90), [0, 0, 255, 255]);
    assert_eq!(pm.pixel(50, 90), [16, 16, 16, 255]);
    // refused: empty, too large, wrong data length
    assert!(!ui.set_image("cam", solid(0, 0, [0; 4])));
    assert!(!ui.set_image("cam", Pixmap { width: 5000, height: 4000, data: vec![] }));
    assert!(!ui.set_image("cam", Pixmap { width: 2, height: 2, data: vec![0; 3] }));
}

#[test]
fn files_outside_broken_or_huge_show_nothing() {
    let f = write(
        "bad",
        r#"screen S {
  size: 320, 240
  in which: string = "../../etc/passwd"
  image which { at: 0, 0; size: 50, 50 }
  image "bad.png" { at: 60, 0; size: 50, 50 }
  image "huge.png" { at: 120, 0; size: 50, 50 }
}"#,
    );
    let dir = f.parent().unwrap();
    std::fs::write(dir.join("bad.png"), b"\x89PNG\r\n\x1a\nnot really").unwrap();
    // a PNG claiming 30000 x 30000: refused before any allocation
    let chunk = |kind: &[u8], body: &[u8]| {
        let mut c = (body.len() as u32).to_be_bytes().to_vec();
        c.extend_from_slice(kind);
        c.extend_from_slice(body);
        c.extend_from_slice(&crc32(&[kind, body].concat()).to_be_bytes());
        c
    };
    let ihdr = [&30000u32.to_be_bytes()[..], &30000u32.to_be_bytes(), &[8, 6, 0, 0, 0]].concat();
    let huge =
        [b"\x89PNG\r\n\x1a\n".to_vec(), chunk(b"IHDR", &ihdr), chunk(b"IDAT", &[]), chunk(b"IEND", &[])].concat();
    std::fs::write(dir.join("huge.png"), &huge).unwrap();
    let ui = load(&f);
    let lints = ui.lint();
    let msgs: Vec<&str> = lints.iter().filter(|l| l.rule == "image").map(|l| l.message.as_str()).collect();
    assert_eq!(msgs.len(), 3, "{msgs:?}");
    assert!(msgs[0].contains("outside the allowed folders"), "{}", msgs[0]);
    assert!(msgs[2].contains("megapixels"), "{}", msgs[2]);
    // a static path outside is a load error
    let g = write("static", "screen S {\n  image \"/etc/hostname\" { }\n}\n");
    assert!(Ui::load(&g, None, demo::shared_fonts().unwrap()).is_err());
}

fn crc32(data: &[u8]) -> u32 {
    let mut c = !0u32;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

#[test]
fn mcp_sets_an_app_image_from_a_file() {
    let f = write("mcp", "screen S {\n  size: 200, 100\n  image \"@cam\" { at: 0, 0; size: 200, 100; fit: fill }\n}\n");
    let dir = f.parent().unwrap();
    std::fs::copy(guide().join("images/hills.jpg"), dir.join("frame.jpg")).unwrap();
    let mut s = Session::new(&[dir.to_path_buf()]).unwrap();
    assert!(!s.call("load", &json!({"path": "s.gp"})).unwrap().error);
    let out = s.call("image", &json!({"name": "cam", "path": "frame.jpg"})).unwrap();
    assert_eq!(out.json["size"], json!([320, 200]));
    assert_eq!(s.call("lint", &json!({})).unwrap().json["lints"], json!([]));
    assert!(s.call("image", &json!({"name": "cam", "path": "/etc/hostname"})).is_err());
}

#[test]
fn a_screen_loaded_by_a_relative_path_finds_its_images() {
    // tests run in crates/glidepane; the guide is reached by a relative path
    let rel = Path::new("../../examples/guide/image.gp");
    assert!(rel.is_relative() && rel.exists());
    let mut ui = load(rel);
    ui.frame(0.0);
    assert!(ui.lint().iter().all(|l| l.rule != "image"), "{:?}", ui.lint());
}
