use calnotes_pure_rust::CalNotesApp;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "CalNotes (Pure Rust · egui + wgpu)",
        options,
        Box::new(|cc| Ok(Box::new(CalNotesApp::new(cc)))),
    )
}
