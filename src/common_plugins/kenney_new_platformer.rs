use bevy::prelude::*;

pub struct AssetsPlugin;

impl Plugin for AssetsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, pre_startup);
    }
}

fn pre_startup(
    mut commands: Commands,
    mut asset_server: ResMut<AssetServer>,
    meshes: Res<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    //asset_server.load("assets/kenny_new-platformer-pack-1.1/Vector/Characters/character_green_front.svg");
}
