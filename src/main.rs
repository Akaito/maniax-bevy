use bevy::{ecs::system::SystemId, log::LogPlugin, prelude::*, window::WindowResolution};
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};

use crate::common_plugins::{
    Velocity,
    kenney::{self, space_shooter::SpaceShooterResources},
};

mod action_game;
mod common_plugins;
pub mod config;

#[derive(Resource)]
struct GameModeLoaders {
    //unload_current_level: SystemId,
    //load_action_game: SystemId,
    shooting_game: SystemId,
}

#[derive(Component)]
struct PerLevelEntity;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins.set(LogPlugin {
                                level: bevy::log::Level::TRACE,
                                filter: "info,gilrs_core=warn,bevy_pbr=warn,bevy_render=warn,bevy_egui=warn,bevy_winit=warn,wgpu_hal=warn".into(),
                                ..default()
                            })
                            .set(WindowPlugin {
                                primary_window: Some(Window {
                                    resolution: WindowResolution::new(1920, 1200).with_scale_factor_override(1.25),
                                    ..default()
                                }),
                                ..default()
                            }
                            )
        )
        .add_plugins(EguiPlugin::default())
        .add_plugins(WorldInspectorPlugin::new())
        .add_plugins(common_plugins::AppQuitButtonsPlugin)
        .add_plugins(common_plugins::VelocityPlugin)
        .add_plugins(common_plugins::KenneyNewPlatformerAssets)
        .add_plugins(action_game::ActionGamePlugin)
        .add_plugins(common_plugins::load_waiter::LoadWaiterPlugin)
        .add_systems(Startup, (setup, setup2))
        .insert_resource(ClearColor(config::colors::DRACULA.background))
        .run();
}

// BSN/scene style.
fn setup2(world: &mut World) {
    world.queue_spawn_scene_list(bsn_list! {
        Camera2d
        --
        action_game::LeverDashMan
        Transform::from_xyz(0., 0., 1.).with_scale(Vec3::splat(0.5))
        Sprite
        kenney::characters::SpriteController {
            character: kenney::characters::Character::Purple,
            animation: kenney::characters::Animation::Walk,
        }
        Velocity
        --
        action_game::ButtonDashMan
        Transform::from_xyz(0., 100., 1.).with_scale(Vec3::splat(0.5))
        Sprite
        kenney::characters::SpriteController {
            character: kenney::characters::Character::Green,
            animation: kenney::characters::Animation::Front,
        }
        Velocity
    });
}

// Original style.
fn setup(
    mut commands: Commands,
    //asset_server: Res<AssetServer>,
    space_shooter_resource: Res<SpaceShooterResources>,
    //kenney_asset_handles: Res<KenneyAssetHandles>,
    //kenney_sheets: Res<Assets<kenney::kenney_sheet_loader::KenneySpritesheet>>,
) {
    let level_loaders = GameModeLoaders {
        //unload_current_level: commands.register_system(unload_current_level),
        //load_action_game: commands.register_system(load_action_game),
        shooting_game: commands.register_system(kenney::space_shooter::load_game_mode_assets),
    };
    commands.run_system(level_loaders.shooting_game);
    commands.insert_resource(level_loaders);

    /*
    let sheet: Handle<kenney::kenney_sheet_loader::KenneySpritesheet> = asset_server
        .get_handle(kenney::space_shooter::SHEET_XML)
        .expect("assuming space-shooter sheet is loaded");
    let sheet = kenney_sheets
        .get(sheet.id())
        .expect("assuming space-shooter sheet can be got");
    */
    commands.spawn((
        Transform::from_xyz(0., 200., 1.).with_scale(Vec3::splat(0.5)),
        /*
        kenney::space_shooter::sprite_component(
            kenney::space_shooter::Element::PlayerShip1Green,
            &space_shooter_resource,
        ),
        */
        /*
        Sprite::from_atlas_image(
            sheet.image.clone(),
            TextureAtlas {
                layout: sheet.bevy_atlas_layout.clone(),
                index: kenney::space_shooter::Element::LaserBlue03 as usize,
            },
        ),
        */
        Velocity::default(),
        action_game::ButtonDashMan::default(),
    ));
}
