//! List 1-2: CButtonDashMan
use bevy::prelude::*;

use crate::{action_game::ACTION_GAME_SPEED_SCALE, common_plugins::Velocity};

const BUTTON_MAX_SPEED: f32 = 0.3 * ACTION_GAME_SPEED_SCALE;
const BUTTON_ACCEL: f32 = 0.006 * ACTION_GAME_SPEED_SCALE;
const LEVER_MAX_SPEED: f32 = 0.2 * ACTION_GAME_SPEED_SCALE;
const LEVER_ACCEL: f32 = 0.004 * ACTION_GAME_SPEED_SCALE;

#[derive(Debug, Clone, Copy, Default)] // core
#[derive(Component)] // bevy
pub struct ButtonDashMan {
    lever_vx: f32,
    button_vx: f32,
}

pub(super) fn update(
    keys: Res<ButtonInput<KeyCode>>,
    query: Query<(&mut Transform, &mut Velocity, &mut ButtonDashMan)>,
) {
    for (mut transform, mut velocity, mut dash_man) in query {
        // lever acceleration
        if keys.pressed(crate::config::keys::MOVE_RIGHT) {
            dash_man.lever_vx += LEVER_ACCEL;
        } else if keys.pressed(crate::config::keys::MOVE_LEFT) {
            dash_man.lever_vx -= LEVER_ACCEL;
        } else {
            dash_man.lever_vx -= LEVER_ACCEL * 0.5;
        }

        if dash_man.lever_vx < 0. {
            dash_man.lever_vx = 0.;
        } else if dash_man.lever_vx > LEVER_MAX_SPEED {
            dash_man.lever_vx = LEVER_MAX_SPEED;
        }

        // button acceleration
        if keys.pressed(crate::config::keys::BUTTON_A) {
            dash_man.button_vx += BUTTON_ACCEL;
        } else {
            dash_man.button_vx -= BUTTON_ACCEL;
        }

        if dash_man.button_vx < 0. {
            dash_man.button_vx = 0.;
        } else if dash_man.button_vx > BUTTON_MAX_SPEED {
            dash_man.button_vx = BUTTON_MAX_SPEED;
        }

        velocity.v.x = dash_man.lever_vx + dash_man.button_vx;
        let angle: f32 = (velocity.v.x / (LEVER_MAX_SPEED + BUTTON_MAX_SPEED)) * 25.;
        transform.rotation = Quat::from_rotation_z(-angle.to_radians());
    }
}
