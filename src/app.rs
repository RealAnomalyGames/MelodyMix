
use eframe::egui;

use crate::assets::AssetStore;
use crate::ui::{navigation, workspace};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Home,
    Instruments,
    SoundPacks,
    Settings,
}

pub struct MelodyMixApp {
    pub section: Section,
    pub selected_pack: Option<usize>,
    pub assets: AssetStore,
}

impl MelodyMixApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();

        let background = egui::Color32::from_rgb(8, 13, 9);
        let panel = egui::Color32::from_rgb(16, 25, 18);
        let secondary = egui::Color32::from_rgb(23, 35, 26);
        let border = egui::Color32::from_rgb(41, 56, 44);
        let text = egui::Color32::from_rgb(240, 245, 239);
        let muted = egui::Color32::from_rgb(155, 170, 156);
        let green = egui::Color32::from_rgb(165, 255, 53);
        let red = egui::Color32::from_rgb(235, 48, 55);

        // Global backgrounds.
        visuals.panel_fill = background;
        visuals.window_fill = panel;
        visuals.extreme_bg_color = background;
        visuals.faint_bg_color = secondary;
        visuals.code_bg_color = panel;

        // Text and links.
        visuals.override_text_color = Some(text);
        visuals.hyperlink_color = green;

        // Borders and separators.
        visuals.window_stroke = egui::Stroke::new(1.0, border);
        visuals.widgets.noninteractive.bg_fill = panel;
        visuals.widgets.noninteractive.fg_stroke =
            egui::Stroke::new(1.0, muted);

        // Inactive controls.
        visuals.widgets.inactive.bg_fill = secondary;
        visuals.widgets.inactive.fg_stroke =
            egui::Stroke::new(1.0, text);
        visuals.widgets.inactive.bg_stroke =
            egui::Stroke::new(1.0, border);

        // Hovered controls.
        visuals.widgets.hovered.bg_fill =
            egui::Color32::from_rgb(35, 55, 38);
        visuals.widgets.hovered.fg_stroke =
            egui::Stroke::new(1.5, green);
        visuals.widgets.hovered.bg_stroke =
            egui::Stroke::new(1.0, green);

        // Active controls.
        visuals.widgets.active.bg_fill =
            egui::Color32::from_rgb(48, 75, 39);
        visuals.widgets.active.fg_stroke =
            egui::Stroke::new(1.5, green);
        visuals.widgets.active.bg_stroke =
            egui::Stroke::new(1.0, green);

        // Selection.
        visuals.selection.bg_fill =
            egui::Color32::from_rgb(55, 85, 38);
        visuals.selection.stroke =
            egui::Stroke::new(1.0, green);

        // Window and menu shadows.
        visuals.window_shadow = egui::epaint::Shadow::NONE;
        visuals.popup_shadow = egui::epaint::Shadow::NONE;

        // Apply the theme.
        cc.egui_ctx.set_visuals(visuals);

        Self {
            section: Section::Home,
            selected_pack: None,
            assets: AssetStore::new(),
        }
    }
}

impl eframe::App for MelodyMixApp {
    fn update(
        &mut self,
        ctx: &egui::Context,
        _frame: &mut eframe::Frame,
    ) {
        ctx.set_visuals(egui::Visuals::dark());

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(egui::Color32::from_rgb(8, 13, 9))
            )
            .show(ctx, |ui| {
                workspace::main_workspace(
                    ui,
                    ctx,
                    self.section,
                    &mut self.selected_pack,
                    &mut self.assets,
                );
            });
        
        egui::TopBottomPanel::top("top_bar")
            .exact_height(58.0)
            .show(ctx, |ui| {
                navigation::top_bar(ui, &mut self.section);
            });

        egui::TopBottomPanel::bottom("transport")
            .exact_height(58.0)
            .show(ctx, |ui| {
                workspace::transport_bar(ui);
            });

        egui::SidePanel::left("sidebar")
            .default_width(225.0)
            .min_width(180.0)
            .resizable(true)
            .show(ctx, |ui| {
                navigation::sidebar(
                    ui,
                    ctx,
                    &mut self.section,
                    &mut self.selected_pack,
                    &mut self.assets,
                );
            });

        egui::CentralPanel::default()
            .show(ctx, |ui| {
                workspace::main_workspace(
                    ui,
                    ctx,
                    self.section,
                    &mut self.selected_pack,
                    &mut self.assets,
                );
            });
    }
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Color32::from_rgb(8, 13, 9).to_normalized_gamma_f32()
    }
}
