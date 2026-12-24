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

        visuals.panel_fill = egui::Color32::from_rgb(24, 25, 29);
        visuals.window_fill = egui::Color32::from_rgb(30, 31, 36);

        visuals.widgets.noninteractive.bg_fill =
            egui::Color32::from_rgb(30, 31, 36);

        visuals.widgets.inactive.bg_fill =
            egui::Color32::from_rgb(43, 45, 52);

        visuals.widgets.hovered.bg_fill =
            egui::Color32::from_rgb(65, 48, 52);

        visuals.widgets.active.bg_fill =
            egui::Color32::from_rgb(150, 35, 45);

        visuals.selection.bg_fill =
            egui::Color32::from_rgb(165, 255, 53);

        visuals.selection.stroke =
            egui::Stroke::new(
                1.0,
                egui::Color32::from_rgb(20, 25, 15),
            );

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
        // Application header
        egui::TopBottomPanel::top("top_bar")
            .exact_height(58.0)
            .show(ctx, |ui| {
                navigation::top_bar(ui, &mut self.section);
            });

        // Transport area
        egui::TopBottomPanel::bottom("transport")
            .exact_height(58.0)
            .show(ctx, |ui| {
                workspace::transport_bar(ui);
            });

        // Navigation sidebar
        egui::SidePanel::left("sidebar")
            .default_width(225.0)
            .min_width(180.0)
            .resizable(true)
            .show(ctx, |ui| {
                navigation::sidebar(
                    ui,
                    &mut self.section,
                    &mut self.selected_pack,
                );
            });

        // Main workspace
        egui::CentralPanel::default().show(ctx, |ui| {
            workspace::main_workspace(
                ui,
                ctx,
                self.section,
                &mut self.selected_pack,
                &mut self.assets,
            );
        });
    }
}
