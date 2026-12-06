use bevy::prelude::*;

pub mod characters;
pub mod kenney_atlas;
pub mod kenney_sheet_loader;
pub mod space_shooter;

pub const SHEET_CHARACTERS_FRONT_PNG: &str =
    "kenney_new-platformer-pack-1.1/Spritesheets/spritesheet-characters-double.png";
pub const SHEET_CHARACTERS_FRONT_XML: &str =
    "kenney_new-platformer-pack-1.1/Spritesheets/spritesheet-characters-double.xml";

#[derive(Resource, Default)]
pub struct KenneyAssetHandles {
    pub space_shooter_sheet: Handle<kenney_sheet_loader::KenneySpritesheet>,
}

pub struct AssetsPlugin;

impl Plugin for AssetsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(characters::CharacterResources::default())
            .insert_resource(space_shooter::SpaceShooterResources::default())
            .insert_resource(KenneyAssetHandles::default())
            .init_asset::<kenney_sheet_loader::KenneySpritesheet>()
            .init_asset::<kenney_sheet_loader::KenneySubTextureAtlas>()
            .init_asset_loader::<kenney_sheet_loader::KenneySpritesheetLoader>()
            .add_systems(
                PreStartup,
                (
                    characters::load_assets,
                    //space_shooter::load_assets,
                    load_kenney_assets,
                ),
            )
            .add_systems(Update, characters::animate_characters);
    }
}

fn load_kenney_assets(mut handles: ResMut<KenneyAssetHandles>, asset_server: Res<AssetServer>) {
    handles.space_shooter_sheet = asset_server.load(space_shooter::SHEET_XML);
}
