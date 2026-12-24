mod app;
mod assets;
mod ui;
mod audio;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("MelodyMix")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "MelodyMix",
        options,
        Box::new(|cc| Ok(Box::new(app::MelodyMixApp::new(cc)))),
    )
}
