use bevy::prelude::*;

mod common_plugins;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(common_plugins::AppQuitButtonsPlugin)
        .run();
}
