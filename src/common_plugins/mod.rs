pub mod kenney;
pub mod load_waiter;
mod quit_buttons;
mod velocity;

pub use kenney::AssetsPlugin as KenneyNewPlatformerAssets;

pub use quit_buttons::AppQuitButtonsPlugin;

pub use velocity::{Velocity, VelocityPlugin};
