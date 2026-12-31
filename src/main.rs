use eframe::egui::Options;

mod app;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native("Chord Detector",
options,
Box::new(|_cc| {
    Ok(Box::new(app::ChordDetectorApp::default()))

}),
)
}