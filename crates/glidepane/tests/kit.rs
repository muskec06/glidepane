//! phase-2/01: the kit mock-ups of examples/ui/kit.gp, one snapshot per
//! component screen (the reference pictures of docs/kit-v0.md).

use glidepane::demo;
use glidepane::render::snapshot::{Tolerance, assert_snapshot};
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::Ui;
use std::path::Path;

const ARCH: Tolerance = Tolerance { max_channel: 255, noise: 2, max_differing: 0.002 };
pub const SCREENS: [&str; 20] = [
    "Buttons",
    "IconButtons",
    "Toggles",
    "Checkboxes",
    "Radios",
    "Sliders",
    "TextFields",
    "Progress",
    "Gauges",
    "Charts",
    "Lists",
    "TabsScreen",
    "Dialogs",
    "Toasts",
    "Cards",
    "Badges",
    "Tooltips",
    "Dropdowns",
    "ScrollViews",
    "PageStacks",
];

#[test]
fn kit_mockups() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/ui/kit.gp");
    let bg = [0x0c, 0x0f, 0x14];
    for name in SCREENS {
        let mut ui = Ui::load(&path, Some(name), demo::shared_fonts().unwrap())
            .unwrap_or_else(|e| panic!("{name}: {}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
        ui.frame(0.0);
        ui.frame(2000.0); // animations at rest
        let s = ui.scene();
        let mut pm = Pixmap::new(s.width, s.height);
        CpuRenderer::new(Fonts::inter().unwrap(), 0).render(s, &mut pm, &[s.full_rect()]);
        let drawn = (0..s.height)
            .flat_map(|y| (0..s.width).map(move |x| (x, y)))
            .filter(|&(x, y)| pm.pixel(x, y)[..3] != bg)
            .count();
        eprintln!("{name}: {drawn} pixels drawn");
        assert!(drawn > 500, "{name}: almost nothing drawn");
        assert_snapshot(&format!("kit_{}", name.to_lowercase()), &pm, ARCH);
    }
}
