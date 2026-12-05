use bevy::{log::LogPlugin, prelude::*, window::WindowResolution};
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};

use crate::common_plugins::{
    Velocity,
    kenney_new_platformer::{self, space_shooter::SpaceShooterResources},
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

fn setup(mut commands: Commands, space_shooter_resource: Res<SpaceShooterResources>) {
    commands.spawn(Camera2d);
    commands.spawn((
        Transform::from_xyz(0., 0., 1.).with_scale(Vec3::splat(0.5)),
        Sprite::default(),
        kenney_new_platformer::characters::SpriteController {
            character: kenney_new_platformer::characters::Character::Purple,
            animation: kenney_new_platformer::characters::Animation::Walk,
            ..default()
        },
        Velocity::default(),
        action_game::LeverDashMan::default(),
    ));
    commands.spawn((
        Transform::from_xyz(0., 100., 1.).with_scale(Vec3::splat(0.5)),
        Sprite::default(),
        kenney_new_platformer::characters::SpriteController {
            character: kenney_new_platformer::characters::Character::Green,
            animation: kenney_new_platformer::characters::Animation::Front,
            ..default()
        },
        Velocity::default(),
        action_game::ButtonDashMan::default(),
    ));
    commands.spawn((
        Transform::from_xyz(0., 200., 1.).with_scale(Vec3::splat(0.5)),
        kenney_new_platformer::space_shooter::sprite_component(
            kenney_new_platformer::space_shooter::Element::PlayerShip1Green,
            &space_shooter_resource,
        ),
        Velocity::default(),
        action_game::ButtonDashMan::default(),
    ));
}
