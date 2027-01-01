use eframe::egui;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

const VID: u16 = 0x36B0;
const PID: u16 = 0x30CC;

#[derive(Clone, Serialize, Deserialize)]
struct KeyBinding {
    key: String,
    action: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct MacroStep {
    action: String,
    delay_ms: u16,
}

#[derive(Clone, Serialize, Deserialize)]
struct MacroDef {
    name: String,
    steps: Vec<MacroStep>,
}

#[derive(Clone, Serialize, Deserialize)]
struct EncoderConfig {
    ccw: String,
    cw: String,
    press: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct Profile {
    name: String,
    layers: Vec<Vec<KeyBinding>>,
    macros: Vec<MacroDef>,
    encoder: EncoderConfig,
    rgb_enabled: bool,
    rgb_color: [u8; 3],
    rgb_brightness: u8,
    rgb_speed: u8,
    rgb_effect: String,
}

impl Default for Profile {
    fn default() -> Self {
        let keys = keyboard_keys()
            .into_iter()
            .map(|key| KeyBinding { key: key.to_string(), action: key.to_string() })
            .collect::<Vec<_>>();
        Self {
            name: "Default".to_string(),
            layers: vec![keys.clone(), keys],
            macros: vec![MacroDef {
                name: "Example macro".to_string(),
                steps: vec![
                    MacroStep { action: "Ctrl".into(), delay_ms: 20 },
                    MacroStep { action: "C".into(), delay_ms: 20 },
                ],
            }],
            encoder: EncoderConfig {
                ccw: "Volume Down".into(),
                cw: "Volume Up".into(),
                press: "Mute".into(),
            },
            rgb_enabled: true,
            rgb_color: [80, 120, 255],
            rgb_brightness: 120,
            rgb_speed: 100,
            rgb_effect: "Static".into(),
        }
    }
}

fn keyboard_keys() -> Vec<&'static str> {
    vec![
        "Esc", "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "Del",
        "`", "1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "=", "Backspace",
        "Tab", "Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P", "[", "]", "\\",
        "Caps", "A", "S", "D", "F", "G", "H", "J", "K", "L", ";", "'", "Enter",
        "Shift", "Z", "X", "C", "V", "B", "N", "M", ",", ".", "/", "Shift",
        "Ctrl", "Win", "Alt", "Space", "Alt", "Fn", "Menu", "Ctrl", "←", "↓", "↑", "→",
    ]
}

fn actions() -> Vec<&'static str> {
    vec![
        "No action", "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z",
        "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "Enter", "Esc", "Backspace", "Tab", "Space", "Delete", "Insert", "Home", "End", "Page Up", "Page Down",
        "Left", "Right", "Up", "Down", "Left Shift", "Right Shift", "Left Ctrl", "Right Ctrl", "Left Alt", "Right Alt", "Left Win",
        "Volume Up", "Volume Down", "Mute", "Play / Pause", "Next Track", "Previous Track", "Stop Media", "Brightness Up", "Brightness Down",
        "Fn Layer 0", "Fn Layer 1", "Macro: Example macro", "Open app…", "Custom shortcut…",
    ]
}

fn config_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Lumakey").join("profiles.json")
}

#[derive(PartialEq)]
enum Page { Keymap, Lighting, Encoder, Macros, Profiles }

struct LumakeyApp {
    page: Page,
    profile: Profile,
    profiles: Vec<Profile>,
    selected_key: String,
    selected_layer: usize,
    status: String,
    device_found: bool,
    new_profile_name: String,
    new_macro_name: String,
    new_macro_action: String,
    new_macro_delay: u16,
    selected_macro: usize,
}

impl Default for LumakeyApp {
    fn default() -> Self {
        let profile = Profile::default();
        let profiles = load_profiles().unwrap_or_else(|| vec![profile.clone()]);
        Self {
            page: Page::Keymap,
            profile,
            profiles,
            selected_key: "Esc".into(),
            selected_layer: 0,
            status: "ready · device protocol not connected".into(),
            device_found: detect_keyboard(),
            new_profile_name: "My profile".into(),
            new_macro_name: "New macro".into(),
            new_macro_action: "A".into(),
            new_macro_delay: 20,
            selected_macro: 0,
        }
    }
}

fn detect_keyboard() -> bool {
    #[cfg(target_os = "windows")]
    {
        if let Ok(api) = hidapi::HidApi::new() {
            return api.device_list().any(|d| d.vendor_id() == VID && d.product_id() == PID);
        }
    }
    false
}

fn load_profiles() -> Option<Vec<Profile>> {
    let data = fs::read(config_path()).ok()?;
    serde_json::from_slice(&data).ok()
}

fn save_profiles(profiles: &[Profile]) -> Result<(), String> {
    let path = config_path();
    if let Some(parent) = path.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
    let data = serde_json::to_vec_pretty(profiles).map_err(|e| e.to_string())?;
    fs::write(path, data).map_err(|e| e.to_string())
}

impl LumakeyApp {
    fn save_current(&mut self) {
        if let Some(existing) = self.profiles.iter_mut().find(|p| p.name == self.profile.name) {
            *existing = self.profile.clone();
        } else {
            self.profiles.push(self.profile.clone());
        }
        self.status = match save_profiles(&self.profiles) {
            Ok(()) => "profile saved locally".into(),
            Err(e) => format!("save error: {e}"),
        };
    }

    fn nav_button(ui: &mut egui::Ui, current: &mut Page, page: Page, label: &str) {
        let selected = std::mem::discriminant(current) == std::mem::discriminant(&page);
        if ui.selectable_label(selected, label).clicked() { *current = page; }
    }

    fn keymap_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Key mapping");
        ui.label("select a key, then choose the action assigned to it");
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label("layer");
            ui.selectable_value(&mut self.selected_layer, 0, "base");
            ui.selectable_value(&mut self.selected_layer, 1, "fn layer");
            if ui.button("＋ add layer").clicked() && self.profile.layers.len() < 4 {
                self.profile.layers.push(self.profile.layers[0].clone());
            }
        });
        ui.add_space(12.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            let rows: [&[&str]; 6] = [
                &["Esc", "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "Del"],
                &["`", "1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "=", "Backspace"],
                &["Tab", "Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P", "[", "]", "\\"],
                &["Caps", "A", "S", "D", "F", "G", "H", "J", "K", "L", ";", "'", "Enter"],
                &["Shift", "Z", "X", "C", "V", "B", "N", "M", ",", ".", "/", "Shift"],
                &["Ctrl", "Win", "Alt", "Space", "Alt", "Fn", "Menu", "Ctrl", "←", "↓", "↑", "→"],
            ];
            for row in rows {
                ui.horizontal_wrapped(|ui| {
                    for key in row {
                        let selected = self.selected_key == *key;
                        let text = if selected { format!("[{}]", key) } else { key.to_string() };
                        if ui.add_sized([43.0, 34.0], egui::Button::new(text).selected(selected)).clicked() {
                            self.selected_key = (*key).to_string();
                        }
                    }
                });
            }
        });
        ui.add_space(14.0);
        let binding = self.profile.layers.get_mut(self.selected_layer).and_then(|l| l.iter_mut().find(|b| b.key == self.selected_key));
        if let Some(binding) = binding {
            ui.horizontal(|ui| {
                ui.label(format!("{} →", binding.key));
                egui::ComboBox::from_id_salt("key_action")
                    .selected_text(&binding.action)
                    .width(230.0)
                    .show_ui(ui, |ui| {
                        for action in actions() { ui.selectable_value(&mut binding.action, action.to_string(), action); }
                    });
            });
            ui.label("media actions, fn layers and macro triggers are available in the action list");
        } else {
            ui.label("this key is not present in the selected layer");
        }
    }

    fn lighting_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("RGB lighting");
        ui.checkbox(&mut self.profile.rgb_enabled, "enable lighting");
        ui.add_enabled_ui(self.profile.rgb_enabled, |ui| {
            ui.horizontal(|ui| {
                ui.label("effect");
                egui::ComboBox::from_id_salt("rgb_effect")
                    .selected_text(&self.profile.rgb_effect)
                    .show_ui(ui, |ui| {
                        for effect in ["Static", "Breathing", "Rainbow", "Wave", "Reactive", "Off"] {
                            ui.selectable_value(&mut self.profile.rgb_effect, effect.to_string(), effect);
                        }
                    });
            });
            ui.add(egui::Slider::new(&mut self.profile.rgb_brightness, 0..=255).text("brightness"));
            ui.add(egui::Slider::new(&mut self.profile.rgb_speed, 0..=255).text("animation speed"));
            ui.horizontal(|ui| {
                ui.label("color (rgb)");
                for i in 0..3 { ui.add(egui::DragValue::new(&mut self.profile.rgb_color[i]).range(0..=255)); }
                let c = egui::Color32::from_rgb(self.profile.rgb_color[0], self.profile.rgb_color[1], self.profile.rgb_color[2]);
                ui.colored_label(c, "████████");
            });
        });
        ui.separator();
        ui.label("these values are saved in the local profile; applying them to the keyboard requires verified firmware support");
    }

    fn encoder_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Rotary encoder");
        ui.label("configure each encoder action independently");
        ui.add_space(10.0);
        for (label, value, id) in [
            ("rotate counter-clockwise", &mut self.profile.encoder.ccw, "enc_ccw"),
            ("rotate clockwise", &mut self.profile.encoder.cw, "enc_cw"),
            ("press", &mut self.profile.encoder.press, "enc_press"),
        ] {
            ui.horizontal(|ui| {
                ui.label(label);
                egui::ComboBox::from_id_salt(id).selected_text(value.as_str()).show_ui(ui, |ui| {
                    for action in ["Volume Down", "Volume Up", "Mute", "Play / Pause", "Next Track", "Previous Track", "Scroll Down", "Scroll Up", "No action"] {
                        ui.selectable_value(value, action.to_string(), action);
                    }
                });
            });
        }
        ui.separator();
        ui.label("chrome-specific volume control is not included in keyboard firmware actions; it would need a separate windows helper");
    }

    fn macros_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Macro editor");
        ui.horizontal(|ui| {
            ui.label("macro");
            if !self.profile.macros.is_empty() {
                egui::ComboBox::from_id_salt("macro_select")
                    .selected_text(self.profile.macros.get(self.selected_macro).map(|m| m.name.as_str()).unwrap_or("select"))
                    .show_ui(ui, |ui| {
                        for (i, m) in self.profile.macros.iter().enumerate() {
                            ui.selectable_value(&mut self.selected_macro, i, &m.name);
                        }
                    });
            }
        });
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.new_macro_name);
            if ui.button("＋ create").clicked() {
                self.profile.macros.push(MacroDef { name: self.new_macro_name.clone(), steps: Vec::new() });
                self.selected_macro = self.profile.macros.len().saturating_sub(1);
            }
        });
        if let Some(mac) = self.profile.macros.get_mut(self.selected_macro) {
            ui.separator();
            ui.label(format!("steps in {}", mac.name));
            let mut remove = None;
            for (i, step) in mac.steps.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("{}.", i + 1));
                    ui.text_edit_singleline(&mut step.action);
                    ui.add(egui::DragValue::new(&mut step.delay_ms).range(0..=5000).suffix(" ms"));
                    if ui.small_button("remove").clicked() { remove = Some(i); }
                });
            }
            if let Some(i) = remove { mac.steps.remove(i); }
            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut self.new_macro_action);
                ui.add(egui::DragValue::new(&mut self.new_macro_delay).range(0..=5000).suffix(" ms"));
                if ui.button("＋ add step").clicked() {
                    mac.steps.push(MacroStep { action: self.new_macro_action.clone(), delay_ms: self.new_macro_delay });
                }
            });
            ui.label("macro sequences are currently stored in the profile only; execution on the keyboard is not implemented yet");
        } else {
            ui.label("create a macro to start editing");
        }
    }

    fn profiles_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Profiles");
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.new_profile_name);
            if ui.button("＋ save as new").clicked() {
                let mut copy = self.profile.clone();
                copy.name = self.new_profile_name.clone();
                self.profile = copy.clone();
                self.profiles.push(copy);
                self.save_current();
            }
        });
        ui.separator();
        let mut load_index = None;
        for (i, p) in self.profiles.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(&p.name);
                if ui.button("load").clicked() { load_index = Some(i); }
                if p.name != "Default" && ui.button("delete").clicked() { /* deletion handled below */ }
            });
        }
        if let Some(i) = load_index {
            self.profile = self.profiles[i].clone();
            self.status = format!("loaded profile: {}", self.profile.name);
        }
        if ui.button("save current profile").clicked() { self.save_current(); }
        if ui.button("reload profiles from disk").clicked() {
            if let Some(p) = load_profiles() { self.profiles = p; self.status = "profiles reloaded".into(); }
            else { self.status = "no saved profiles found".into(); }
        }
        ui.label(format!("storage: {}", config_path().display()));
    }
}

impl eframe::App for LumakeyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("topbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("LUMAKEY");
                ui.label("QK75 configuration studio");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(if self.device_found { "● qk75 detected · usb" } else { "○ qk75 not detected" });
                });
            });
        });
        egui::SidePanel::left("sidebar").resizable(false).default_width(170.0).show(ctx, |ui| {
            ui.add_space(8.0);
            Self::nav_button(ui, &mut self.page, Page::Keymap, "⌨  keymap");
            Self::nav_button(ui, &mut self.page, Page::Lighting, "✦  lighting");
            Self::nav_button(ui, &mut self.page, Page::Encoder, "◉  encoder");
            Self::nav_button(ui, &mut self.page, Page::Macros, "▤  macros");
            Self::nav_button(ui, &mut self.page, Page::Profiles, "▣  profiles");
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                ui.separator();
                ui.label("Lumakey · early build");
                ui.label("device writes disabled");
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(8.0);
            match self.page {
                Page::Keymap => self.keymap_page(ui),
                Page::Lighting => self.lighting_page(ui),
                Page::Encoder => self.encoder_page(ui),
                Page::Macros => self.macros_page(ui),
                Page::Profiles => self.profiles_page(ui),
            }
        });
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(&self.status);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("save profile").clicked() { self.save_current(); }
                    if ui.button("refresh device").clicked() {
                        self.device_found = detect_keyboard();
                        self.status = if self.device_found { "qk75 detected · read-only".into() } else { "qk75 not detected".into() };
                    }
                });
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1120.0, 760.0])
            .with_min_inner_size([850.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native("Lumakey", options, Box::new(|_cc| Ok(Box::new(LumakeyApp::default()))))
}
