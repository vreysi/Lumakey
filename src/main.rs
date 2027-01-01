#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;

struct LumakeyApp {
    device_status: String,
}

impl Default for LumakeyApp {
    fn default() -> Self {
        Self {
            device_status: "Keyboard not connected".to_string(),
        }
    }
}

impl eframe::App for LumakeyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("◈ L U M A K E Y");
            ui.label("Advanced Keyboard Control Suite");
            ui.separator();

            ui.heading("Device");
            ui.label(&self.device_status);

            if ui.button("Refresh devices").clicked() {
                self.device_status = "Device scan is not implemented yet".to_string();
            }

            ui.separator();
            ui.heading("Configuration");

            ui.add_enabled(false, egui::Button::new("Key Remapping"));
            ui.add_enabled(false, egui::Button::new("RGB Lighting"));
            ui.add_enabled(false, egui::Button::new("Encoder Settings"));
            ui.add_enabled(false, egui::Button::new("Profiles"));

            ui.separator();
            ui.label("Lumakey 0.1.0 — Development build");
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 600.0])
            .with_min_inner_size([700.0, 450.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Lumakey",
        options,
        Box::new(|_cc| Ok(Box::new(LumakeyApp::default()))),
    )
}
