use bevy::prelude::*;

pub struct AppQuitButtonsPlugin;

impl Plugin for AppQuitButtonsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, app_quit_buttons);
    }
}

fn app_quit_buttons(mut commands: Commands, keys: Res<ButtonInput<KeyCode>>) {
    if keys.pressed(KeyCode::Escape) {
        commands.write_message(AppExit::Success);
    }
}
