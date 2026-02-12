mod app;
mod audio;
mod config;
mod osc;
mod recognizer;

fn main() -> eyre::Result<()> {
    tracing_subscriber::fmt::init();

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([480.0, 360.0])
            .with_title("vrc-tools"),
        ..Default::default()
    };

    eframe::run_native(
        "vrc-tools",
        options,
        Box::new(|cc| {
            setup_fonts(cc);
            Ok(Box::new(app::App::new(cc)))
        }),
    )
    .map_err(|e| eyre::eyre!("{e}"))
}

fn setup_fonts(cc: &eframe::CreationContext) {
    use eframe::egui;

    // Support Chinese
    let mut fonts = egui::FontDefinitions::default();

    fonts.font_data.insert(
        "Harmony OS Sans".to_string(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/HarmonyOS_Sans_SC_Regular.ttf"
        ))),
    );

    // Put my font first (highest priority):
    // fonts
    //     .families
    //     .get_mut(&FontFamily::Proportional)
    //     .unwrap()
    //     .insert(0, "Harmony OS Sans".to_owned());

    // Put my font as last fallback:
    fonts
        .families
        .get_mut(&egui::FontFamily::Proportional)
        .unwrap()
        .push("Harmony OS Sans".to_owned());
    fonts
        .families
        .get_mut(&egui::FontFamily::Monospace)
        .unwrap()
        .push("Harmony OS Sans".to_owned());
    cc.egui_ctx.set_fonts(fonts);
}
