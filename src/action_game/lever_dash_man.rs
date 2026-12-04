//! List 1-1: CLeverDashMan (page 19)
use bevy::prelude::*;

use crate::common_plugins::Velocity;

#[derive(Debug, Clone, Copy, Default)] // core
#[derive(Component)] // bevy
pub struct LeverDashMan {
    pub angle: f32,
}

impl LeverDashMan {
    pub fn update(
        keys: Res<ButtonInput<KeyCode>>,
        query: Query<(&mut Transform, &mut Velocity, &mut LeverDashMan)>,
    ) {
        for (mut transform, mut velocity, mut lever_dash_man) in query {
            let max_speed = 0.5f32;
            let accel = 0.01f32;

            if keys.pressed(KeyCode::KeyD) {
                velocity.v.x += accel;
            } else if keys.pressed(KeyCode::KeyA) {
                velocity.v.x -= accel;
            }

            if velocity.v.x < 0. {
                velocity.v.x = 0.;
            } else if velocity.v.x > max_speed {
                velocity.v.x = max_speed;
            }

            lever_dash_man.angle = velocity.v.x / max_speed * 0.1;
            transform.rotation = Quat::from_rotation_y(lever_dash_man.angle);
        }
    }
}
