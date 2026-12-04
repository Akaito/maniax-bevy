use bevy::prelude::*;

mod lever_dash_man;

pub use lever_dash_man::LeverDashMan;

const ACTION_GAME_SPEED_SCALE: f32 = 5.;

pub struct ActionGamePlugin;
impl Plugin for ActionGamePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (lever_dash_man::update));
    }
}
