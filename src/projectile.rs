use crate::constants::{CHEMICAL_PROJECTILE_ROTATION_SPEED, VIEW_HALF_WIDTH};
use bevy::prelude::*;

/// Projectile shot by the player.
#[derive(Component)]
pub struct ChemicalProjectile;

/// Removes projectiles once they leave the visible area, so off-screen ones do not keep
/// costing CPU. Ref: docs/features/bevy-upgrade.md.
///
/// Side effects: despawns entities via `Commands`.
pub fn cleanup_projectiles(
    mut commands: Commands,
    query: Query<(Entity, &Transform), With<ChemicalProjectile>>,
) {
    for (entity, transform) in query.iter() {
        if transform.translation.x.abs() > VIEW_HALF_WIDTH {
            commands.entity(entity).despawn();
        }
    }
}

pub fn rotate_projectiles(
    time: Res<Time>,
    mut query: Query<&mut Transform, With<ChemicalProjectile>>,
) {
    for mut transform in query.iter_mut() {
        transform.rotate_z(CHEMICAL_PROJECTILE_ROTATION_SPEED * time.delta_secs());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movement::Velocity;
    use crate::test_support::{game_app, run_frames, FRAME};

    fn app_with_projectile(x: f32, speed_x: f32) -> App {
        game_app(move |mut commands: Commands| {
            commands.spawn((
                ChemicalProjectile,
                Transform::from_xyz(x, 0.0, 0.0),
                Velocity {
                    speed: Vec2::new(speed_x, 0.0),
                },
            ));
        })
    }

    fn projectiles(app: &mut App) -> Vec<Transform> {
        app.world_mut()
            .query_filtered::<&Transform, With<ChemicalProjectile>>()
            .iter(app.world())
            .copied()
            .collect()
    }

    #[test]
    fn projectile_spins_at_constant_speed() {
        let mut app = app_with_projectile(0.0, 0.0);
        run_frames(&mut app, 31);
        // The first frame has zero delta time.
        let expected = CHEMICAL_PROJECTILE_ROTATION_SPEED * FRAME.as_secs_f32() * 30.0;
        let (_, angle) = projectiles(&mut app)[0].rotation.to_axis_angle();
        assert!(
            (angle - expected).abs() < 1e-3,
            "angle {angle}, expected {expected}"
        );
    }

    #[test]
    fn projectile_inside_the_view_survives() {
        let mut app = app_with_projectile(100.0, 0.0);
        run_frames(&mut app, 10);
        assert_eq!(projectiles(&mut app).len(), 1);
    }

    #[test]
    fn projectile_is_removed_once_it_leaves_the_view_on_either_side() {
        for (x, speed) in [(150.0, 200.0), (-150.0, -200.0)] {
            let mut app = app_with_projectile(x, speed);
            // 0.1 s at 200 px/s moves it 20 px, past the ±160 edge.
            run_frames(&mut app, 8);
            assert!(projectiles(&mut app).is_empty(), "start x {x}");
        }
    }
}
