use eframe::egui;
pub struct ChordDetectorApp{
    file_path: Option<std::path::PathBuf>,
} impl Default for ChordDetectorApp {
    fn default() -> Self {
        Self{
            file_path: None,
        }
    }
} impl eframe::App for ChordDetectorApp {
    fn ui (
        &mut self,
        ui: &mut egui::Ui,
        _frame: &mut eframe::Frame,
    ){
        egui::CentralPanel::default_margins().show_inside(ui, |ui| {
            ui.heading("upload your audio");
            ui.add_space(10.0);
            ui.label("choose an mp3 or wav file");
            ui.add_space(10.0);
            if ui.button("upload audio").clicked(){
                if let Some(path) = rfd::FileDialog::new()
                .add_filter("Audio", &["wav", "mp3"])
                .pick_file(){
                    self.file_path = Some(path);
                }
            }
            if let Some(path) = &self.file_path {
                ui.label(format!("selected, {}", path.display()));
            } else {
                ui.label("no audio selected");
            }

        });

    }
}