use crate::constants::{ENEMY_SIZE, ENEMY_SPEED, VIEW_HALF_WIDTH, WAVE_AMPLITUDE, WAVE_FREQUENCY};
use crate::movement::Velocity;
use bevy::prelude::*;

/// Simple enemy that moves horizontally in a wave pattern.
#[derive(Component)]
pub struct Enemy {
    pub start_y: f32,
    pub time: f32,
    pub moving_right: bool,
}

/// Patrol edge: the enemy turns once its center passes this distance from x = 0, so it
/// stays inside the visible area. Ref: docs/features/bevy-upgrade.md.
const PATROL_EDGE: f32 = VIEW_HALF_WIDTH - ENEMY_SIZE;

/// Spawns the enemy at the left patrol edge, inside the view.
///
/// Side effects: spawns an entity via `Commands`.
pub fn spawn_enemy(commands: &mut Commands, asset_server: &Res<AssetServer>) {
    commands.spawn((
        Sprite {
            image: asset_server.load("alien.png"),
            custom_size: Some(Vec2::new(ENEMY_SIZE / 2.0, ENEMY_SIZE)),
            ..default()
        },
        Transform::from_xyz(-PATROL_EDGE, 0.0, 0.0),
        Enemy {
            start_y: 0.0,
            time: 0.0,
            moving_right: true,
        },
        Velocity { speed: Vec2::ZERO },
    ));
}

pub fn enemy_movement(time: Res<Time>, mut query: Query<(&mut Transform, &mut Enemy)>) {
    for (mut transform, mut enemy) in query.iter_mut() {
        enemy.time += time.delta_secs();

        let y_offset = (enemy.time * WAVE_FREQUENCY).sin() * WAVE_AMPLITUDE;
        transform.translation.y = enemy.start_y + y_offset;

        if enemy.moving_right {
            transform.translation.x += ENEMY_SPEED * time.delta_secs();
            if transform.translation.x > PATROL_EDGE {
                enemy.moving_right = false;
                transform.scale.x = -1.0;
            }
        } else {
            transform.translation.x -= ENEMY_SPEED * time.delta_secs();
            if transform.translation.x < -PATROL_EDGE {
                enemy.moving_right = true;
                transform.scale.x = 1.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::VIEW_HALF_WIDTH;
    use crate::test_support::{game_app, run_frames};

    fn app_with_enemy() -> App {
        game_app(|mut commands: Commands, assets: Res<AssetServer>| {
            spawn_enemy(&mut commands, &assets)
        })
    }

    fn enemy_x(app: &mut App) -> f32 {
        app.world_mut()
            .query_filtered::<&Transform, With<Enemy>>()
            .single(app.world())
            .unwrap()
            .translation
            .x
    }

    #[test]
    fn enemy_spawns_inside_the_view() {
        let mut app = app_with_enemy();
        app.update();
        assert!(enemy_x(&mut app).abs() <= VIEW_HALF_WIDTH - ENEMY_SIZE);
    }

    #[test]
    fn enemy_patrols_between_the_view_edges() {
        let mut app = app_with_enemy();
        let edge = VIEW_HALF_WIDTH - ENEMY_SIZE;
        // One frame of movement past the edge is allowed before the enemy turns.
        let step = ENEMY_SPEED / 60.0 + 0.01;
        let (mut min_x, mut max_x) = (f32::MAX, f32::MIN);
        // A full crossing takes about 3.2 s; 10 s covers turns at both edges.
        for _ in 0..600 {
            run_frames(&mut app, 1);
            let x = enemy_x(&mut app);
            min_x = min_x.min(x);
            max_x = max_x.max(x);
        }
        assert!(max_x <= edge + step && max_x >= edge, "max x {max_x}");
        assert!(
            min_x >= -edge - step && min_x <= -edge + step,
            "min x {min_x}"
        );
    }
}
