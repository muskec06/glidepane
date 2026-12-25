//! Example apps: realistic screens in examples/apps/ with
//! the app side here. The app's logic lives in `Ui` callbacks (`Ui::on` for
//! events, `Ui::every` for its own work), so the same code runs in a window,
//! on a display through DRM/KMS, headless and in tests.
//!
//!   apps NAME [--theme T]                          in a window (X11 or Wayland)
//!   --display WxH                                  the size for a `size: fill` screen
//!   apps NAME --png OUT [--at MS] [--theme T]      a picture after MS of app time
//!   apps NAME --kms [--theme T] [--seconds S]      on a display, no compositor (Linux)
//!
//! Names: pump, kiosk, charger, thermostat, intercom, energy, settings.

use glidepane::demo::shared_fonts;
use glidepane::render::{CpuRenderer, Fonts, Pixmap, Renderer};
use glidepane::ui::Ui;
use std::path::{Path, PathBuf};

mod charger;
mod energy;
mod intercom;
mod kiosk;
mod pump;
mod settings;
mod thermostat;
mod window;

/// What sets up an app's logic on its loaded screen.
type Setup = fn(&mut Ui);

/// The app `name`: its screen file and its setup.
fn app(name: &str) -> Option<(PathBuf, Setup)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/apps");
    match name {
        "pump" => Some((root.join("pump/pump.gp"), pump::setup as Setup)),
        "kiosk" => Some((root.join("kiosk/kiosk.gp"), kiosk::setup as Setup)),
        "charger" => Some((root.join("charger/charger.gp"), charger::setup as Setup)),
        "thermostat" => Some((root.join("thermostat/thermostat.gp"), thermostat::setup as Setup)),
        "intercom" => Some((root.join("intercom/intercom.gp"), intercom::setup as Setup)),
        "energy" => Some((root.join("energy/energy.gp"), energy::setup as Setup)),
        "settings" => Some((root.join("settings/settings.gp"), settings::setup as Setup)),
        _ => None,
    }
}

fn val<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).map(String::as_str)
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let name = args.first().map(String::as_str).unwrap_or("");
    let (file, setup) = app(name).ok_or(
        "usage: apps pump|kiosk|charger|thermostat|intercom|energy|settings [--png OUT [--at MS]] [--kms] [--theme T] [--display WxH]",
    )?;
    let mut ui = Ui::load(&file, None, shared_fonts()?)
        .map_err(|e| e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"))?;
    if let Some(t) = val(&args, "--theme")
        && !ui.set_theme(t, 0.0)
    {
        return Err(format!("no theme {t}"));
    }
    if let Some(d) = val(&args, "--display") {
        let (w, h) = d.split_once('x').ok_or("--display: WxH")?;
        let (w, h): (f64, f64) =
            (w.parse().map_err(|e| format!("--display: {e}"))?, h.parse().map_err(|e| format!("--display: {e}"))?);
        ui.set_display(w, h).map_err(|e| e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"))?;
    }
    setup(&mut ui);
    if let Some(out) = val(&args, "--png") {
        let at: f64 = val(&args, "--at").map_or(Ok(3000.0), str::parse).map_err(|e| format!("--at: {e}"))?;
        // app time in 60 Hz frames, as on a display
        let mut t = 0.0;
        while t < at {
            ui.frame(t);
            t += 1000.0 / 60.0;
        }
        ui.frame(at);
        let s = ui.scene();
        let mut pm = Pixmap::new(s.width, s.height);
        CpuRenderer::new(Fonts::inter()?, 0).render(s, &mut pm, &[s.full_rect()]);
        std::fs::write(out, pm.encode_png().map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        return Ok(());
    }
    if args.iter().any(|a| a == "--kms") {
        return kms(&mut ui, &args);
    }
    window::run(ui, name)
}

#[cfg(target_os = "linux")]
fn kms(ui: &mut Ui, args: &[String]) -> Result<(), String> {
    use glidepane::kms::{Options, Rotation, Scale};
    let seconds = val(args, "--seconds").map(str::parse).transpose().map_err(|e| format!("--seconds: {e}"))?;
    let opts = Options {
        device: None,
        mode: None,
        rotation: Rotation::R0,
        scale: Scale::Auto,
        frames: None,
        seconds,
        grab: None,
        input: vec![],
        no_input: false,
        touch_rotation: Rotation::R0,
        control: None,
    };
    println!("{}", glidepane::kms::run(ui, &opts)?);
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn kms(_: &mut Ui, _: &[String]) -> Result<(), String> {
    Err("--kms needs Linux".into())
}
