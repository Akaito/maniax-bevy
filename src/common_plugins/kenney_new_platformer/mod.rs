use std::io::Read;

use bevy::prelude::*;
use serde::Deserialize;

pub const CHARACTER_GREEN_FRONT: &str =
    "kenney_new-platformer-pack-1.1/Sprites/Characters/Double/character_green_front.png";
pub const SHEET_CHARACTERS_FRONT_PNG: &str =
    "kenney_new-platformer-pack-1.1/Spritesheets/spritesheet-characters-double.png";
pub const SHEET_CHARACTERS_FRONT_XML: &str =
    "kenney_new-platformer-pack-1.1/Spritesheets/spritesheet-characters-double.xml";

pub struct AssetsPlugin;

impl Plugin for AssetsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(KenneyNewPlatformer_Characters::default())
            .add_systems(PreStartup, pre_startup);
    }
}

fn pre_startup(
    mut commands: Commands,
    mut asset_server: ResMut<AssetServer>,
    meshes: Res<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut characters_handles: ResMut<KenneyNewPlatformer_Characters>,
) {
    characters_handles.image = asset_server.load(SHEET_CHARACTERS_FRONT_PNG);

    let mut f = std::fs::File::open(format!("assets/{SHEET_CHARACTERS_FRONT_XML}"))
        .expect("Kenney characters atlas XML file should exist");
    let mut buffer = vec![];
    f.read_to_end(&mut buffer)
        .expect("should be able to read whole Kenney characters XML file");
    drop(f);
    let atlas: KenneyTextureAtlas = serde_xml_rs::from_reader(buffer.as_slice())
        .expect("parse of tested Kenney texture atlas should succeed");
    characters_handles.atlas_layout = asset_server.add(atlas.bevy_atlas_layout());
}

////////////////////////////////////////////////////////////////////////////////

#[allow(non_camel_case_types)]
#[derive(Resource, Default)]
pub struct KenneyNewPlatformer_Characters {
    pub image: Handle<Image>,
    pub atlas_layout: Handle<TextureAtlasLayout>,
}

impl KenneyNewPlatformer_Characters {
    pub fn frame_index(
        character: KenneyNewPlatformerCharacters,
        anim: &[u32],
        frame: u32,
    ) -> usize {
        (KENNEY_NEW_PLATFORMER_CHARACTERS_FRAMES_EACH * (character as u32)
            + anim[frame as usize % anim.len()]) as usize
    }
}

/////

#[derive(Debug, Clone)] // core
#[derive(Deserialize)] // serde
struct KenneyTextureAtlas {
    #[serde(rename = "@imagePath")]
    pub image_path: String,
    #[serde(rename = "SubTexture")]
    pub sub_textures: Vec<KenneySubTexture>,
}

#[derive(Debug, Clone)] // core
#[derive(Deserialize)] // serde
struct KenneySubTexture {
    #[serde(rename = "@name")]
    pub name: String,
    #[serde(rename = "@x")]
    pub x: u32,
    #[serde(rename = "@y")]
    pub y: u32,
    #[serde(rename = "@width")]
    pub width: u32,
    #[serde(rename = "@height")]
    pub height: u32,
}

impl KenneyTextureAtlas {
    pub fn bevy_atlas_layout(&self) -> TextureAtlasLayout {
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

////////////////////////////////////////////////////////////////////////////////

#[allow(unused)]
#[repr(u32)]
pub enum KenneyNewPlatformerCharacters {
    Beige = 0,
    Green,
    Pink,
    Purple,
    Yellow,
}

pub const KENNEY_NEW_PLATFORMER_CHARACTERS_ANIM_CLIMB: [u32; 2] = [0, 1];
pub const KENNEY_NEW_PLATFORMER_CHARACTERS_ANIM_DUCK: [u32; 1] = [2];
pub const KENNEY_NEW_PLATFORMER_CHARACTERS_ANIM_FRONT: [u32; 1] = [3];
pub const KENNEY_NEW_PLATFORMER_CHARACTERS_ANIM_HIT: [u32; 1] = [4];
pub const KENNEY_NEW_PLATFORMER_CHARACTERS_ANIM_IDLE: [u32; 1] = [5];
pub const KENNEY_NEW_PLATFORMER_CHARACTERS_ANIM_JUMP: [u32; 1] = [6];
pub const KENNEY_NEW_PLATFORMER_CHARACTERS_ANIM_WALK: [u32; 2] = [7, 8];
const KENNEY_NEW_PLATFORMER_CHARACTERS_FRAMES_EACH: u32 = 9;

#[test]
fn kenney_spritesheet_characters() {
    let s = include_str!(
        "../../../assets/kenney_new-platformer-pack-1.1/Spritesheets/spritesheet-characters-double.xml"
    );
    let atlas: KenneyTextureAtlas = serde_xml_rs::from_str(s).unwrap();
    assert!(!atlas.sub_textures.is_empty());

    // ensure consistently-sized grid
    let first = atlas.sub_textures.first().unwrap();
    assert!(
        !atlas
            .sub_textures
            .iter()
            .any(|subtex| subtex.width != first.width || subtex.height != first.height)
    );

    let bevy_atlas = atlas.bevy_atlas_layout();
    assert!(bevy_atlas.textures.len() <= 7 * 7);
    assert_eq!(bevy_atlas.size, UVec2::new(1798, 1798));
}
