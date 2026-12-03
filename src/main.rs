// Tests may panic freely; the panic-path lints in Cargo.toml target game code only.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

use bevy::ecs::schedule::ScheduleConfigs;
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::*;

mod background;
mod camera;
mod constants;
mod enemy;
mod movement;
mod player;
mod projectile;
#[cfg(test)]
mod test_support;

use background::spawn_background;
use camera::{fit_camera_viewport, spawn_pixel_camera};
use constants::*;
use enemy::{enemy_movement, spawn_enemy};
use movement::apply_velocity;
use player::{apply_gravity, player_movement, shoot_chemical, spawn_player};
use projectile::{cleanup_projectiles, rotate_projectiles};

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Scienteer".into(),
                        resolution: (WINDOW_WIDTH, WINDOW_HEIGHT).into(),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_systems(Startup, setup)
        .add_systems(Update, gameplay_systems())
        .add_systems(PostUpdate, fit_camera_viewport)
        .run();
}

/// Gameplay systems in their required order. Kept in one place so tests run the same
/// chain as the game.
fn gameplay_systems() -> ScheduleConfigs<ScheduleSystem> {
    (
        player_movement,
        apply_gravity,
        apply_velocity,
        shoot_chemical,
        cleanup_projectiles,
        rotate_projectiles,
        enemy_movement,
    )
        .chain()
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    spawn_pixel_camera(&mut commands);

    spawn_background(&mut commands, &asset_server);
    spawn_player(&mut commands, &asset_server);
    spawn_enemy(&mut commands, &asset_server);
}
