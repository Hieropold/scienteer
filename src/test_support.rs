//! Headless app for gameplay tests: no window, no GPU, and a fixed frame time so physics
//! results are exact and repeatable.

use std::time::Duration;

use bevy::asset::AssetPlugin;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;

/// Frame time used by every test frame.
pub const FRAME: Duration = Duration::from_millis(1000 / 60);

/// Builds an app that runs the real gameplay chain. `spawn` runs once at startup.
pub fn game_app<M>(spawn: impl IntoScheduleConfigs<bevy::ecs::system::ScheduleSystem, M>) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .add_systems(Startup, spawn)
        .add_systems(Update, crate::gameplay_systems());
    app
}

/// Runs `frames` updates.
pub fn run_frames(app: &mut App, frames: u32) {
    for _ in 0..frames {
        app.update();
    }
}

/// Holds `key` down from the next frame on. Clears `just_pressed` after one frame, as the
/// input plugin does in the real game.
pub fn press(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .clear();
}

/// Releases `key`.
pub fn release(app: &mut App, key: KeyCode) {
    let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    input.release(key);
    input.clear();
}
