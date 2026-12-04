use bevy::{log::LogPlugin, prelude::*, window::WindowResolution};
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};

mod colors;
mod common_plugins;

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
        .add_systems(Startup, setup)
        .insert_resource(ClearColor(colors::DRACULA.background))
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
}
