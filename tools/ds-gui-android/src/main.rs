//! Preview for the Android GUI: native window or wasm in the browser.

#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([844.0, 390.0])
            .with_min_inner_size([640.0, 360.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Calcio Vero Android Preview",
        options,
        Box::new(|_cc| Ok(Box::new(ds_gui_android::AndroidApp::default()))),
    )
}

#[cfg(target_os = "android")]
fn main() {}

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
    // `#giorni=N` opens the preview N days into the career.
    let days = eframe::web_sys::window()
        .and_then(|w| w.location().hash().ok())
        .and_then(|h| h.strip_prefix("#giorni=").and_then(|n| n.parse().ok()))
        .unwrap_or(0);
    let runner = eframe::WebRunner::new();
    wasm_bindgen_futures::spawn_local(async move {
        runner
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(move |_cc| Ok(Box::new(ds_gui_android::AndroidApp::after_days(days)))),
            )
            .await
            .expect("the egui web app starts");
    });
    Ok(())
}
