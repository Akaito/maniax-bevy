use bevy::prelude::*;
use serde::Deserialize;

#[derive(Debug, Clone)] // core
#[derive(Deserialize)] // serde
pub(super) struct KenneyTextureAtlas<FrameName> {
    #[serde(rename = "@imagePath")]
    pub image_path: String,
    #[serde(rename = "SubTexture")]
    pub sub_textures: Vec<KenneySubTexture<FrameName>>,
}

#[derive(Debug, Clone)] // core
#[derive(Deserialize)] // serde
pub(super) struct KenneySubTexture<FrameName> {
    #[serde(rename = "@name")]
    pub name: FrameName,
    #[serde(rename = "@x")]
    pub x: u32,
    #[serde(rename = "@y")]
    pub y: u32,
    #[serde(rename = "@width")]
    pub width: u32,
    #[serde(rename = "@height")]
    pub height: u32,
}

impl<FrameName> KenneyTextureAtlas<FrameName> {
    pub(super) fn bevy_atlas_layout(&self) -> TextureAtlasLayout {
        let first_cell = self
            .sub_textures
            .first()
            .expect("all atlases should be verified by tests.");
        let mut columns = 0;
        let mut rows = 0;
        for (index, subtex) in self.sub_textures.iter().enumerate() {
            if columns == 0 && subtex.y != 0 {
                columns = index as u32;
            }
            if rows == 0 && subtex.x == 0 && index > 0 {
                rows = index as u32;
            }
        }
        TextureAtlasLayout::from_grid(
            UVec2::new(first_cell.width, first_cell.height),
            columns,
            rows,
            Some(UVec2::new(1, 1)), // TODO: Is this actually accurate?
            None,
        )
    }
}
