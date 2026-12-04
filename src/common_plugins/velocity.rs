use bevy::prelude::*;

#[derive(Debug, Default, Clone, Copy)] // core
#[derive(Component, Reflect)] // bevy
pub struct Velocity {
    pub v: Vec2,
}

pub struct VelocityPlugin;
impl Plugin for VelocityPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update);
    }
}

fn update(query: Query<(&mut Transform, &Velocity)>) {
    for (mut transform, velocity) in query {
        transform.translation.x += velocity.v.x;
        transform.translation.y += velocity.v.y;
    }
}
