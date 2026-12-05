use bevy::prelude::*;
use std::io::Read as _;

use crate::common_plugins::kenney_new_platformer::{
    SHEET_CHARACTERS_FRONT_PNG, SHEET_CHARACTERS_FRONT_XML, kenney_atlas,
};

#[allow(non_camel_case_types)]
#[derive(Resource, Default)]
pub struct CharacterResources {
    pub image: Handle<Image>,
    pub atlas_layout: Handle<TextureAtlasLayout>,
}

impl CharacterResources {
    pub fn frame_index(character: Character, anim: Animation, frame: u32) -> usize {
        (Animation::FRAMES_PER_CHARACTER * (character as u32) + anim.frame_offset(frame)) as usize
    }
}

#[derive(Component, Debug, Default)]
pub struct SpriteController {
    pub character: Character,
    pub animation: Animation,
    pub frame: u32,
}

pub fn animate_characters(
    resources: Res<CharacterResources>,
    query: Query<(&mut Sprite, &SpriteController)>,
) {
    for (mut sprite, controller) in query {
        if sprite.image != resources.image {
            sprite.image = resources.image.clone();
        }
        if sprite.texture_atlas.is_none() {
            sprite.texture_atlas = Some(TextureAtlas {
                layout: resources.atlas_layout.clone(),
                index: 0,
            });
        }
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = CharacterResources::frame_index(
                controller.character,
                controller.animation,
                controller.frame,
            );
        }
    }
}

#[allow(unused)]
#[repr(u32)]
#[derive(Debug, Clone, Copy, Default)]
pub enum Character {
    #[default]
    Beige = 0,
    Green,
    Pink,
    Purple,
    Yellow,
}

#[allow(unused)]
#[derive(Debug, Clone, Copy, Default)]
pub enum Animation {
    Climb,
    Duck,
    Front,
    Hit,
    #[default]
    Idle,
    Jump,
    Walk,
}

impl Animation {
    const ANIM_CLIMB: [u32; 2] = [0, 1];
    const ANIM_DUCK: [u32; 1] = [2];
    const ANIM_FRONT: [u32; 1] = [3];
    const ANIM_HIT: [u32; 1] = [4];
    const ANIM_IDLE: [u32; 1] = [5];
    const ANIM_JUMP: [u32; 1] = [6];
    const ANIM_WALK: [u32; 2] = [7, 8];
    const FRAMES_PER_CHARACTER: u32 = 9;

    const fn frame_offset(&self, frame: u32) -> u32 {
        let anim = match self {
            Animation::Climb => Self::ANIM_CLIMB.as_slice(),
            Animation::Duck => Self::ANIM_DUCK.as_slice(),
            Animation::Front => Self::ANIM_FRONT.as_slice(),
            Animation::Hit => Self::ANIM_HIT.as_slice(),
            Animation::Idle => Self::ANIM_IDLE.as_slice(),
            Animation::Jump => Self::ANIM_JUMP.as_slice(),
            Animation::Walk => Self::ANIM_WALK.as_slice(),
        };
        anim[frame as usize % anim.len()]
    }
}

pub(super) fn load_assets(
    asset_server: ResMut<AssetServer>,
    mut characters_handles: ResMut<CharacterResources>,
) {
    characters_handles.image = asset_server.load(SHEET_CHARACTERS_FRONT_PNG);

    let mut f = std::fs::File::open(format!("assets/{SHEET_CHARACTERS_FRONT_XML}"))
        .expect("Kenney characters atlas XML file should exist");
    let mut buffer = vec![];
    f.read_to_end(&mut buffer)
        .expect("should be able to read whole Kenney characters XML file");
    drop(f);
    let atlas: kenney_atlas::KenneyTextureAtlas<String> =
        serde_xml_rs::from_reader(buffer.as_slice())
            .expect("parse of tested Kenney texture atlas should succeed");
    characters_handles.atlas_layout = asset_server.add(atlas.bevy_atlas_layout());
}

#[test]
fn kenney_spritesheet_characters() {
    use kenney_atlas::KenneyTextureAtlas;

    let s = include_str!(
        "../../../assets/kenney_new-platformer-pack-1.1/Spritesheets/spritesheet-characters-double.xml"
    );
    let atlas: KenneyTextureAtlas<String> = serde_xml_rs::from_str(s).unwrap();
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
