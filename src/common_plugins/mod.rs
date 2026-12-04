pub mod kenney_new_platformer;
mod quit_buttons;
mod velocity;

pub use kenney_new_platformer::AssetsPlugin as KenneyNewPlatformerAssets;

pub use quit_buttons::AppQuitButtonsPlugin;

pub use velocity::{Velocity, VelocityPlugin};
