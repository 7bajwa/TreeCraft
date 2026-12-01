//! Library target: shared by the native binary (src/main.rs) and the web demo.
//! The web entry point `start(canvas_id)` is built only for wasm and is what
//! docs/try.html calls after loading the generated pkg/treecraft.js.

pub mod app;
pub mod curve;
pub mod cutout;
pub mod gen;
pub mod logo;
pub mod math;
pub mod model;
pub mod panels;
pub mod props;
pub mod render;
pub mod spec;
pub mod spm;
pub mod texgen;

/// The app icon picture (the Tree icon, shaded and embossed; tools/make_icons.py), PNG.
const APP_ICON_PNG: &[u8] = include_bytes!("../assets/app_icon.png");

/// The app icon as RGBA at its own size (256), or the drawn logo if it can't be read.
pub fn app_icon() -> (Vec<u8>, u32) {
    match image::load_from_memory(APP_ICON_PNG) {
        Ok(img) => {
            let img = img.to_rgba8();
            let n = img.width();
            (img.into_raw(), n)
        }
        Err(_) => (logo::logo_rgba(64), 64),
    }
}

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

/// Mount TreeCraft on the given `<canvas>` and run it in the browser.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn start(canvas_id: &str) {
    console_error_panic_hook::set_once();

    let canvas = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id(canvas_id))
        .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
        .expect("the canvas element to exist");

    // Open a specific preset from the URL, e.g. try.html?t=Conifer. Whitelisted.
    let template = web_sys::window()
        .and_then(|w| w.location().search().ok())
        .and_then(|s| s.trim_start_matches('?').split('&').find_map(|kv| kv.strip_prefix("t=").map(|v| v.to_string())))
        .filter(|t| matches!(t.as_str(), "Broadleaf" | "Conifer" | "Palm" | "Grass" | "Blank"))
        .unwrap_or_else(|| "Broadleaf".to_string());

    let web_options = eframe::WebOptions::default();
    wasm_bindgen_futures::spawn_local(async move {
        eframe::WebRunner::new()
            .start(
                canvas,
                web_options,
                Box::new(move |cc| Ok(Box::new(app::TreeCraft::new(cc, None, &template)))),
            )
            .await
            .expect("failed to start eframe");
    });
}
