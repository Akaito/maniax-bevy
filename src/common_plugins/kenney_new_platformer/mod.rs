use std::io::Read;

use bevy::prelude::*;

pub mod characters;
pub mod kenney_atlas;

pub const CHARACTER_GREEN_FRONT: &str =
    "kenney_new-platformer-pack-1.1/Sprites/Characters/Double/character_green_front.png";
pub const SHEET_CHARACTERS_FRONT_PNG: &str =
    "kenney_new-platformer-pack-1.1/Spritesheets/spritesheet-characters-double.png";
pub const SHEET_CHARACTERS_FRONT_XML: &str =
    "kenney_new-platformer-pack-1.1/Spritesheets/spritesheet-characters-double.xml";

pub struct AssetsPlugin;

impl Plugin for AssetsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(characters::CharacterResources::default())
            .add_systems(PreStartup, load_assets)
            .add_systems(Update, characters::animate_characters);
    }
}

fn load_assets(
    mut asset_server: ResMut<AssetServer>,
    mut characters_handles: ResMut<characters::CharacterResources>,
) {
    characters_handles.image = asset_server.load(SHEET_CHARACTERS_FRONT_PNG);

    let mut f = std::fs::File::open(format!("assets/{SHEET_CHARACTERS_FRONT_XML}"))
        .expect("Kenney characters atlas XML file should exist");
    let mut buffer = vec![];
    f.read_to_end(&mut buffer)
        .expect("should be able to read whole Kenney characters XML file");
    drop(f);
    let atlas: kenney_atlas::KenneyTextureAtlas = serde_xml_rs::from_reader(buffer.as_slice())
        .expect("parse of tested Kenney texture atlas should succeed");
    characters_handles.atlas_layout = asset_server.add(atlas.bevy_atlas_layout());
}
