//! List 1-1: CLeverDashMan (page 19)
use bevy::prelude::*;

use crate::{action_game::ACTION_GAME_SPEED_SCALE, common_plugins::Velocity};

#[derive(Debug, Clone, Copy, Default)] // core
#[derive(Component)] // bevy
pub struct LeverDashMan {
    pub angle: f32,
}

pub(super) fn update(
    keys: Res<ButtonInput<KeyCode>>,
    query: Query<(&mut Transform, &mut Velocity, &mut LeverDashMan)>,
) {
    for (mut transform, mut velocity, mut lever_dash_man) in query {
        let max_speed = 0.5f32 * ACTION_GAME_SPEED_SCALE;
        let accel = 0.01f32 * ACTION_GAME_SPEED_SCALE;

        if keys.pressed(crate::config::keys::MOVE_RIGHT) {
            velocity.v.x += accel;
        } else if keys.pressed(crate::config::keys::MOVE_LEFT) {
            velocity.v.x -= accel;
        } else {
            velocity.v.x -= accel * 0.5;
        }

        if velocity.v.x < 0. {
            velocity.v.x = 0.;
        } else if velocity.v.x > max_speed {
            velocity.v.x = max_speed;
        }

        lever_dash_man.angle = (velocity.v.x / max_speed) * 25.;
        transform.rotation = Quat::from_rotation_z(-lever_dash_man.angle.to_radians());
    }
}
