//! `ds-gui-desktop` — Calcio Vero desktop GUI (ADR-061).
//!
//! Riferimento: `context/previews/gui-live-preview.html`.

use ds_gui_desktop::gui::GuiApp;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Calcio Vero")
            .with_maximized(true),
        ..Default::default()
    };
    eframe::run_native(
        "Calcio Vero",
        options,
        Box::new(|_cc| Ok(Box::new(GuiApp::default()))),
    )
}

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
fn start() -> Result<(), JsValue> {
    let document = eframe::web_sys::window()
        .ok_or("no window")?
        .document()
        .ok_or("no document")?;
    let canvas = document
        .get_element_by_id("canvas")
        .ok_or("no canvas")?
        .dyn_into::<eframe::web_sys::HtmlCanvasElement>()?;
    let runner = eframe::WebRunner::new();
    wasm_bindgen_futures::spawn_local(async move {
        runner
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|_cc| Ok(Box::new(GuiApp::default()))),
            )
            .await
            .expect("the egui web app starts");
    });
    Ok(())
}
