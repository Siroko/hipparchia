use hipparchia_editor::app::EditorApp;
use std::path::PathBuf;

fn main() -> eframe::Result {
    let initial_path = std::env::args_os().nth(1).map(PathBuf::from);

    let native_options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Hipparchia Editor")
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([640.0, 420.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Hipparchia Editor",
        native_options,
        Box::new(move |cc| Ok(Box::new(EditorApp::new(cc, initial_path)))),
    )
}
