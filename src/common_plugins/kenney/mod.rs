use bevy::prelude::*;

pub mod characters;
pub mod kenney_atlas;
pub mod kenney_sheet_loader;
pub mod space_shooter;

pub const SHEET_CHARACTERS_FRONT_PNG: &str =
    "kenney_new-platformer-pack-1.1/Spritesheets/spritesheet-characters-double.png";
pub const SHEET_CHARACTERS_FRONT_XML: &str =
    "kenney_new-platformer-pack-1.1/Spritesheets/spritesheet-characters-double.xml";

pub struct AssetsPlugin;

impl Plugin for AssetsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(characters::CharacterResources::default())
            .insert_resource(space_shooter::SpaceShooterResources::default())
            .init_asset::<kenney_sheet_loader::KenneySpritesheet>()
            .init_asset::<kenney_sheet_loader::KenneySubTextureAtlas>()
            .init_asset_loader::<kenney_sheet_loader::KenneySpritesheetLoader>()
            .add_systems(
                PreStartup,
                (
                    characters::load_assets,
                    //space_shooter::load_assets,
                ),
            )
            .add_systems(Update, characters::animate_characters);
    }
}
