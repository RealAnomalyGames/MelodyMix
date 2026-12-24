use eframe::egui;

use crate::app::Section;

const RED: egui::Color32 =
    egui::Color32::from_rgb(235, 48, 55);

const GREEN: egui::Color32 =
    egui::Color32::from_rgb(165, 255, 53);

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
                        .color(egui::Color32::GRAY)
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
            .color(if selected {
                GREEN
            } else {
                egui::Color32::LIGHT_GRAY
            }),
    )
    .fill(if selected {
        egui::Color32::from_rgb(48, 53, 42)
    } else {
        egui::Color32::TRANSPARENT
    });

    if ui.add(button).clicked() {
        *current = target;
    }
}

pub fn sidebar(
    ui: &mut egui::Ui,
    section: &mut Section,
    selected_pack: &mut Option<usize>,
) {
    ui.add_space(12.0);

    ui.horizontal(|ui| {
        ui.add_space(12.0);

        ui.label(
            egui::RichText::new("LIBRARY")
                .strong()
                .size(12.0)
                .color(egui::Color32::GRAY),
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
                .color(egui::Color32::GRAY),
        );
    });

    ui.add_space(8.0);

    for (index, pack) in PACKS.iter().enumerate() {
        let selected = *selected_pack == Some(index);

        let response = ui.add_sized(
            [ui.available_width(), 43.0],
            egui::Button::new(
                egui::RichText::new(pack.name)
                    .color(if selected {
                        GREEN
                    } else {
                        egui::Color32::WHITE
                    }),
            )
            .fill(if selected {
                egui::Color32::from_rgb(48, 53, 42)
            } else {
                egui::Color32::TRANSPARENT
            }),
        );

        if response.clicked() {
            *selected_pack = Some(index);
            *section = Section::SoundPacks;
        }

        ui.add_space(2.0);

        ui.horizontal(|ui| {
            ui.add_space(16.0);

            ui.label(
                egui::RichText::new(pack.tier)
                    .size(9.0)
                    .color(egui::Color32::GRAY),
            );

            ui.label(
                egui::RichText::new(pack.id)
                    .size(9.0)
                    .color(egui::Color32::DARK_GRAY),
            );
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
                .color(if selected {
                    GREEN
                } else {
                    egui::Color32::LIGHT_GRAY
                }),
        )
        .fill(if selected {
            egui::Color32::from_rgb(48, 53, 42)
        } else {
            egui::Color32::TRANSPARENT
        }),
    );

    if response.clicked() {
        *current = target;
    }
}
