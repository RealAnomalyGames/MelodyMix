use eframe::egui;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

pub struct AssetStore {
    textures: HashMap<String, egui::TextureHandle>,
    attempted: HashSet<String>,
}

impl AssetStore {
    pub fn new() -> Self {
        Self {
            textures: HashMap::new(),
            attempted: HashSet::new(),
        }
    }

    pub fn load_icon(
        &mut self,
        ctx: &egui::Context,
        category: &str,
        name: &str,
    ) -> Option<&egui::TextureHandle> {
        let key = format!("{category}/{name}");

        if !self.attempted.contains(&key) {
            self.attempted.insert(key.clone());

            let path = PathBuf::from("assets")
                .join("icons")
                .join(category)
                .join(format!("{name}.png"));

            if let Ok(image) = image::open(&path) {
                let rgba = image.to_rgba8();

                let size = [
                    rgba.width() as usize,
                    rgba.height() as usize,
                ];

                let color_image =
                    egui::ColorImage::from_rgba_unmultiplied(
                        size,
                        rgba.as_raw(),
                    );

                let texture = ctx.load_texture(
                    key.clone(),
                    color_image,
                    egui::TextureOptions::LINEAR,
                );

                self.textures.insert(key.clone(), texture);
            }
        }

        self.textures.get(&key)
    }
}
