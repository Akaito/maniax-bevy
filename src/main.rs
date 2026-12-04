use bevy::{log::LogPlugin, prelude::*, window::WindowResolution};
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};

use crate::common_plugins::{
    Velocity,
    kenney_new_platformer::{
        KENNEY_NEW_PLATFORMER_CHARACTERS_ANIM_FRONT, KENNEY_NEW_PLATFORMER_CHARACTERS_ANIM_WALK,
        KenneyNewPlatformer_Characters, KenneyNewPlatformerCharacters,
    },
};

mod action_game;
mod common_plugins;
pub mod config;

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
        .add_systems(Startup, setup)
        .insert_resource(ClearColor(config::colors::DRACULA.background))
        .run();
}

fn setup(
    mut commands: Commands,
    mut asset_server: ResMut<AssetServer>,
    kenney_characters: Res<KenneyNewPlatformer_Characters>,
) {
    commands.spawn(Camera2d);
    commands.spawn((
        Transform::from_xyz(0., 0., 1.).with_scale(Vec3::splat(0.5)),
        Sprite {
            image: kenney_characters.image.clone(),
            texture_atlas: Some(TextureAtlas {
                layout: kenney_characters.atlas_layout.clone(),
                index: KenneyNewPlatformer_Characters::frame_index(
                    KenneyNewPlatformerCharacters::Purple,
                    &KENNEY_NEW_PLATFORMER_CHARACTERS_ANIM_WALK,
                    0,
                ),
            }),
            ..default()
        },
        Velocity::default(),
        action_game::LeverDashMan::default(),
    ));
    commands.spawn((
        Transform::from_xyz(0., 100., 1.).with_scale(Vec3::splat(0.5)),
        Sprite::from_image(asset_server.load(
            "kenney_new-platformer-pack-1.1/Sprites/Characters/Double/character_green_front.png",
        )),
        Velocity::default(),
        action_game::ButtonDashMan::default(),
    ));
}
