use bevy::prelude::*;
use serde::Deserialize;

#[derive(Debug, Clone)] // core
#[derive(Deserialize)] // serde
pub(super) struct KenneyTextureAtlas<SubTextureName = String> {
    #[serde(rename = "@imagePath")]
    pub image_path: String,
    #[serde(rename = "SubTexture")]
    pub sub_textures: Vec<KenneySubTexture<SubTextureName>>,
}

#[derive(Debug, Clone)] // core
#[derive(Deserialize)] // serde
pub(super) struct KenneySubTexture<SubTextureName> {
    #[allow(unused)]
    #[serde(rename = "@name")]
    pub name: SubTextureName,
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
        // Note "image" width/height here is actually just the farthest right/down SubTextures listed in the XML.
        let mut image_width = 0;
        let mut image_height = 0;
        for subtex in &self.sub_textures {
            image_width = image_width.max(subtex.x + subtex.width);
            image_height = image_height.max(subtex.y + subtex.height);
        }
        let mut atlas = TextureAtlasLayout::new_empty(UVec2::new(image_width, image_height));

        for subtex in &self.sub_textures {
            let _index = atlas.add_texture(URect::new(
                subtex.x,
                subtex.y,
                subtex.x + subtex.width,
                subtex.y + subtex.height,
            ));
        }

        atlas
    }
}

#[test]
fn space_spritesheet() {
    let s = include_str!(
        "../../../assets/kenney_space-shooter-remastered/Spritesheet/sheet.kenneyspritesheet.xml"
    );
    let atlas: KenneyTextureAtlas<String> = serde_xml_rs::from_str(s).unwrap();
    let bevy_atlas = atlas.bevy_atlas_layout();
    assert!(bevy_atlas.size.x <= 1024);
    assert!(bevy_atlas.size.y <= 1024);
}
