use eframe::egui;

use crate::app::Section;
use crate::assets::AssetStore;
use crate::audio::AudioEngine;

const RED: egui::Color32 =
    egui::Color32::from_rgb(235, 48, 55);

const GREEN: egui::Color32 =
    egui::Color32::from_rgb(165, 255, 53);

struct SoundPack {
    name: &'static str,
    tier: &'static str,
    description: &'static str,
    id: &'static str,
}

const PACKS: [SoundPack; 6] = [
    SoundPack {
        name: "Starter Pack",
        tier: "FREE",
        description: "Get started on your musical journey with the Starter Pack!",
        id: "starter",
    },
    SoundPack {
        name: "Essential Pack",
        tier: "BASIC",
        description: "Add various sounds to expand your music style!",
        id: "essential",
    },
    SoundPack {
        name: "Rock Pack",
        tier: "ADVANCED",
        description: "Rock out with various electric guitars, bass, and drums!",
        id: "rock",
    },
    SoundPack {
        name: "House Pack",
        tier: "PRO",
        description: "Get the party moving and grooving with analog synths and four-on-the-floor beats!",
        id: "house",
    },
    SoundPack {
        name: "Classical Pack",
        tier: "ULTIMATE",
        description: "Become a music maestro and conduct your own orchestra!",
        id: "classical",
    },
    SoundPack {
        name: "Jazz Pack",
        tier: "BASIC",
        description: "Get a swing in your groove with various sounds to start your jazz journey!",
        id: "jazz",
    },
];

pub fn main_workspace(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    section: Section,
    selected_pack: &mut Option<usize>,
    assets: &mut AssetStore,
    audio: &mut AudioEngine,
) {
    ui.add_space(20.0);

    match section {
        Section::Home => home_page(ui),

        Section::Instruments => instruments_page(ui),

        Section::SoundPacks => {
            soundpacks_page(
                ui,
                ctx,
                selected_pack,
                assets,
            );
        }

        Section::Settings => settings_page(ui, audio),
    }
}

fn home_page(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.heading(
            egui::RichText::new("Welcome to ")
                .size(28.0)
                .color(egui::Color32::WHITE),
        );

        ui.heading(
            egui::RichText::new("MelodyMix")
                .size(28.0)
                .strong()
                .color(RED),
        );
    });

    ui.add_space(5.0);

    ui.label(
        egui::RichText::new(
            "Your music production workspace.",
        )
        .size(15.0)
        .color(egui::Color32::GRAY),
    );

    ui.add_space(35.0);

    section_heading(ui, "GET STARTED");

    ui.add_space(12.0);

    ui.columns(2, |columns| {
        dashboard_card(
            &mut columns[0],
            "New Project",
            "Create a new music project.",
            GREEN,
        );

        dashboard_card(
            &mut columns[1],
            "Sound Library",
            "Browse your available sound packs.",
            RED,
        );
    });

    ui.add_space(35.0);

    section_heading(ui, "YOUR WORKSPACE");

    ui.add_space(12.0);

    egui::Frame::group(ui.style())
        .show(ui, |ui| {
            ui.set_min_height(180.0);

            ui.vertical_centered(|ui| {
                ui.add_space(35.0);

                ui.label(
                    egui::RichText::new("♪")
                        .size(42.0)
                        .color(GREEN),
                );

                ui.add_space(8.0);

                ui.label(
                    egui::RichText::new(
                        "Your workspace is ready.",
                    )
                    .size(17.0)
                    .strong()
                    .color(egui::Color32::from_rgb(240, 245, 239)),
                );

                ui.label(
                    egui::RichText::new(
                        "The sequencer will arrive in M4.",
                    )
                    .color(egui::Color32::GRAY),
                );
            });
        });
}

fn dashboard_card(
    ui: &mut egui::Ui,
    title: &str,
    description: &str,
    accent: egui::Color32,
) {
    egui::Frame::group(ui.style())
        .show(ui, |ui| {
            ui.set_min_height(115.0);

            ui.label(
                egui::RichText::new(title)
                    .size(19.0)
                    .strong()
                    .color(accent),
            );

            ui.add_space(8.0);

            ui.label(
                egui::RichText::new(description)
                    .color(egui::Color32::GRAY),
            );
        });
}

fn instruments_page(ui: &mut egui::Ui) {
    ui.heading("Instruments");

    ui.add_space(8.0);

    ui.label(
        egui::RichText::new(
            "Browse and manage your instruments.",
        )
        .color(egui::Color32::GRAY),
    );

    ui.add_space(25.0);

    egui::Frame::group(ui.style())
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(35.0);

                ui.label(
                    egui::RichText::new("♫")
                        .size(42.0)
                        .color(GREEN),
                );

                ui.heading("Instrument System");

                ui.label(
                    egui::RichText::new(
                        "Instrument management will be implemented in M3.",
                    )
                    .color(egui::Color32::GRAY),
                );

                ui.add_space(35.0);
            });
        });
}

fn soundpacks_page(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    selected_pack: &mut Option<usize>,
    assets: &mut AssetStore,
) {
    ui.heading("Sound Packs");

    ui.add_space(5.0);

    ui.label(
        egui::RichText::new(
            "Explore the MelodyMix sound library.",
        )
        .color(egui::Color32::GRAY),
    );

    ui.add_space(20.0);

    egui::ScrollArea::vertical().show(ui, |ui| {
        for (index, pack) in PACKS.iter().enumerate() {
            let selected = *selected_pack == Some(index);

            egui::Frame::group(ui.style())
                .fill(if selected {
                    egui::Color32::from_rgb(35, 55, 38)
                } else {
                    egui::Color32::from_rgb(16, 25, 18)
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if let Some(texture) =
                            assets.load_icon(
                                ctx,
                                "soundpacks",
                                pack.id,
                            )
                        {
                            ui.image((
                                texture.id(),
                                egui::vec2(64.0, 64.0),
                            ));
                        } else {
                            egui::Frame::new()
                                .fill(
                                    egui::Color32::from_rgb(
                                        23, 35, 26,
                                    ),
                                )
                                .show(ui, |ui| {
                                    ui.set_min_size(
                                        egui::vec2(64.0, 64.0),
                                    );

                                    ui.centered_and_justified(
                                        |ui| {
                                            ui.label(
                                                egui::RichText::new("♫")
                                                    .size(27.0)
                                                    .color(GREEN),
                                            );
                                        },
                                    );
                                });
                        }

                        ui.add_space(12.0);

                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new(pack.name)
                                    .size(19.0)
                                    .strong()
                                    .color(egui::Color32::from_rgb(240, 245, 239)),
                            );

                            ui.label(
                                egui::RichText::new(pack.description)
                                    .color(egui::Color32::GRAY),
                            );

                            ui.add_space(5.0);

                            ui.label(
                                egui::RichText::new(
                                    format!("{} TIER", pack.tier),
                                )
                                .size(10.0)
                                .color(GREEN),
                            );
                        });

                        ui.with_layout(
                            egui::Layout::right_to_left(
                                egui::Align::Center,
                            ),
                            |ui| {
                                let label = if selected {
                                    "Selected"
                                } else {
                                    "Select"
                                };

                                if ui.button(label).clicked() {
                                    *selected_pack = Some(index);
                                }
                            },
                        );
                    });
                });

            ui.add_space(10.0);
        }
    });
}

fn settings_page(
    ui: &mut egui::Ui,
    audio: &mut AudioEngine,
) {
    ui.heading("Settings");

    ui.add_space(8.0);

    ui.label("Configure your MelodyMix application.");

    ui.add_space(25.0);

    egui::Frame::group(ui.style())
        .show(ui, |ui| {
            ui.heading("Audio Output");

            ui.add_space(10.0);

            ui.horizontal(|ui| {
                ui.label("Output device:");

                let selected = audio
                    .selected_device()
                    .unwrap_or("No device selected")
                    .to_string();

                egui::ComboBox::from_id_salt("audio_output_device")
                    .selected_text(selected)
                    .show_ui(ui, |ui| {
                        let devices = audio.device_names().to_vec();

                        for device in devices {
                            if ui.selectable_label(
                                audio.selected_device() == Some(&device),
                                &device,
                            ).clicked() {
                                if let Err(error) =
                                    audio.select_output_device(&device)
                                {
                                    audio.status = error;
                                }
                            }
                        }
                    });

                if ui.button("Refresh").clicked() {
                    audio.refresh_devices();
                }
            });

            ui.add_space(12.0);

            ui.heading("WAV Playback Test");

            ui.label("WAV file path:");

            ui.text_edit_singleline(
                &mut audio.test_sample_path,
            );

            if ui.button("Load WAV").clicked() {
                audio.load_test_sample();
            }

            ui.add_space(8.0);

            ui.horizontal(|ui| {
                if ui.button("Play C4").clicked() {
                    audio.play_test_melodic(60);
                }

                if ui.button("Play C5").clicked() {
                    audio.play_test_melodic(72);
                }

                if ui.button("Play One-Shot").clicked() {
                    audio.play_test_one_shot();
                }
            });

            ui.add_space(12.0);

            ui.label(
                egui::RichText::new(&audio.status)
                    .color(egui::Color32::from_rgb(165, 255, 53)),
            );
        });

    ui.add_space(20.0);

    egui::Frame::group(ui.style())
        .show(ui, |ui| {
            ui.heading("Application");

            ui.add_space(8.0);

            ui.label("Version: 1.0.0");
            ui.label("Language: Rust");
            ui.label("Interface: egui");
            ui.label("Audio: CPAL");
            ui.label("WAV Decoder: Hound");
        });
}

fn section_heading(
    ui: &mut egui::Ui,
    title: &str,
) {
    ui.label(
        egui::RichText::new(title)
            .strong()
            .size(12.0)
            .color(GREEN),
    );
}

pub fn transport_bar(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.add_space(12.0);

        ui.add_enabled(
            false,
            egui::Button::new("◀"),
        );

        ui.add_enabled(
            false,
            egui::Button::new("▶"),
        );

        ui.add_enabled(
            false,
            egui::Button::new("■"),
        );

        ui.separator();

        ui.label(
            egui::RichText::new("00:00:00")
                .monospace()
                .size(16.0)
                .color(GREEN),
        );

        ui.separator();

        ui.label("120 BPM");

        ui.separator();

        ui.label("4/4");

        ui.with_layout(
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                ui.label(
                    egui::RichText::new(
                        "Audio engine: M2",
                    )
                    .size(11.0)
                    .color(egui::Color32::GRAY),
                );
            },
        );
    });
}
