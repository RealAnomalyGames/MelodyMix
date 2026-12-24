
use eframe::egui;

use crate::app::Section;
use crate::assets::AssetStore;

const RED: egui::Color32 =
    egui::Color32::from_rgb(235, 48, 55);

const GREEN: egui::Color32 =
    egui::Color32::from_rgb(165, 255, 53);

const TEXT: egui::Color32 =
    egui::Color32::from_rgb(240, 245, 239);

const MUTED: egui::Color32 =
    egui::Color32::from_rgb(155, 170, 156);

const PANEL: egui::Color32 =
    egui::Color32::from_rgb(16, 25, 18);

const SELECTED: egui::Color32 =
    egui::Color32::from_rgb(35, 55, 38);

struct Pack {
    name: &'static str,
    tier: &'static str,
    id: &'static str,
}

const PACKS: [Pack; 6] = [
    Pack {
        name: "Starter",
        tier: "FREE",
        id: "starter",
    },
    Pack {
        name: "Essential",
        tier: "BASIC",
        id: "essential",
    },
    Pack {
        name: "Rock",
        tier: "ADVANCED",
        id: "rock",
    },
    Pack {
        name: "House",
        tier: "PRO",
        id: "house",
    },
    Pack {
        name: "Classical",
        tier: "ULTIMATE",
        id: "classical",
    },
    Pack {
        name: "Jazz",
        tier: "BASIC",
        id: "jazz",
    },
];

pub fn top_bar(
    ui: &mut egui::Ui,
    section: &mut Section,
) {
    ui.horizontal(|ui| {
        ui.add_space(8.0);

        // Temporary text logo. Replace with the actual logo image later.
        ui.label(
            egui::RichText::new("Melody")
                .size(25.0)
                .strong()
                .color(RED),
        );

        ui.label(
            egui::RichText::new("Mix")
                .size(25.0)
                .strong()
                .color(GREEN),
        );

        ui.add_space(24.0);
        ui.separator();

        navigation_button(ui, "Home", Section::Home, section);
        navigation_button(
            ui,
            "Instruments",
            Section::Instruments,
            section,
        );
        navigation_button(
            ui,
            "Sound Packs",
            Section::SoundPacks,
            section,
        );
        navigation_button(
            ui,
            "Settings",
            Section::Settings,
            section,
        );

        ui.with_layout(
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                ui.add_space(12.0);

                ui.label(
                    egui::RichText::new("v1.0.0")
                        .color(MUTED)
                        .size(12.0),
                );
            },
        );
    });
}

fn navigation_button(
    ui: &mut egui::Ui,
    label: &str,
    target: Section,
    current: &mut Section,
) {
    let selected = *current == target;

    let button = egui::Button::new(
        egui::RichText::new(label)
            .color(if selected { GREEN } else { TEXT }),
    )
    .fill(if selected {
        SELECTED
    } else {
        egui::Color32::TRANSPARENT
    });

    if ui.add(button).clicked() {
        *current = target;
    }
}

pub fn sidebar(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    section: &mut Section,
    selected_pack: &mut Option<usize>,
    assets: &mut AssetStore,
) {
    ui.add_space(12.0);

    ui.horizontal(|ui| {
        ui.add_space(12.0);

        ui.label(
            egui::RichText::new("LIBRARY")
                .strong()
                .size(12.0)
                .color(MUTED),
        );
    });

    ui.add_space(8.0);

    sidebar_item(ui, "Home", Section::Home, section);
    sidebar_item(
        ui,
        "Instruments",
        Section::Instruments,
        section,
    );
    sidebar_item(
        ui,
        "Sound Packs",
        Section::SoundPacks,
        section,
    );

    ui.add_space(22.0);
    ui.separator();
    ui.add_space(12.0);

    ui.horizontal(|ui| {
        ui.add_space(12.0);

        ui.label(
            egui::RichText::new("SOUND PACKS")
                .strong()
                .size(12.0)
                .color(MUTED),
        );
    });

    ui.add_space(8.0);

    for (index, pack) in PACKS.iter().enumerate() {
        let selected = *selected_pack == Some(index);

        egui::Frame::new()
            .fill(if selected {
                SELECTED
            } else {
                PANEL
            })
            .inner_margin(egui::Margin::symmetric(8, 6))
            .corner_radius(egui::CornerRadius::same(5))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());

                ui.horizontal(|ui| {
                    if let Some(texture) =
                        assets.load_icon(ctx, "soundpacks", pack.id)
                    {
                        ui.image((
                            texture.id(),
                            egui::vec2(30.0, 30.0),
                        ));
                    } else {
                        egui::Frame::new()
                            .fill(egui::Color32::from_rgb(23, 35, 26))
                            .corner_radius(egui::CornerRadius::same(4))
                            .show(ui, |ui| {
                                ui.set_min_size(egui::vec2(30.0, 30.0));

                                ui.centered_and_justified(|ui| {
                                    ui.label(
                                        egui::RichText::new("♫")
                                            .size(19.0)
                                            .color(GREEN),
                                    );
                                });
                            });
                    }

                    let label = egui::RichText::new(pack.name)
                        .strong()
                        .size(13.0)
                        .color(if selected { GREEN } else { TEXT });

                    if ui.selectable_label(selected, label).clicked() {
                        *selected_pack = Some(index);
                        *section = Section::SoundPacks;
                    }
                });

                ui.add_space(2.0);

                ui.horizontal(|ui| {
                    ui.add_space(38.0);

                    ui.label(
                        egui::RichText::new(pack.tier)
                            .size(9.0)
                            .color(GREEN),
                    );

                    ui.label(
                        egui::RichText::new(pack.id)
                            .size(9.0)
                            .color(MUTED),
                    );
                });
            });

        ui.add_space(5.0);
    }

    ui.add_space(12.0);
    ui.separator();
    ui.add_space(12.0);

    sidebar_item(
        ui,
        "Settings",
        Section::Settings,
        section,
    );
}

fn sidebar_item(
    ui: &mut egui::Ui,
    label: &str,
    target: Section,
    current: &mut Section,
) {
    let selected = *current == target;

    let response = ui.add_sized(
        [ui.available_width(), 36.0],
        egui::Button::new(
            egui::RichText::new(label)
                .color(if selected { GREEN } else { TEXT }),
        )
        .fill(if selected {
            SELECTED
        } else {
            egui::Color32::TRANSPARENT
        }),
    );

    if response.clicked() {
        *current = target;
    }
}
