use crate::constants::{
    CHEMICAL_PROJECTILE_COOLDOWN, CHEMICAL_PROJECTILE_SIZE, CHEMICAL_PROJECTILE_SPEED, GRAVITY,
    GROUND_LEVEL, JUMP_FORCE, PLAYER_SPEED, SPRITE_SIZE,
};
use crate::movement::Velocity;
use crate::projectile::ChemicalProjectile;
use bevy::prelude::*;

/// Marker component for the player character.
#[derive(Component)]
pub struct Player {
    pub is_jumping: bool,
    pub facing_right: bool,
    pub last_shot_time: f32,
}

pub fn spawn_player(commands: &mut Commands, asset_server: &Res<AssetServer>) {
    commands.spawn((
        Sprite {
            image: asset_server.load("scientist.png"),
            custom_size: Some(Vec2::new(SPRITE_SIZE, SPRITE_SIZE)),
            ..default()
        },
        Transform::from_xyz(0.0, GROUND_LEVEL, 0.0),
        Player {
            is_jumping: false,
            facing_right: true,
            last_shot_time: 0.0,
        },
        Velocity { speed: Vec2::ZERO },
    ));
}

pub fn player_movement(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&mut Velocity, &mut Player, &Transform, &mut Sprite)>,
) {
    let Ok((mut velocity, mut player, _transform, mut sprite)) = query.single_mut() else {
        return;
    };

    let mut direction = 0.0;
    if keyboard.pressed(KeyCode::KeyA) || keyboard.pressed(KeyCode::ArrowLeft) {
        direction -= 1.0;
        player.facing_right = false;
        sprite.flip_x = true;
    }
    if keyboard.pressed(KeyCode::KeyD) || keyboard.pressed(KeyCode::ArrowRight) {
        direction += 1.0;
        player.facing_right = true;
        sprite.flip_x = false;
    }

    if (keyboard.just_pressed(KeyCode::Space) || keyboard.just_pressed(KeyCode::ArrowUp))
        && !player.is_jumping
    {
        velocity.speed.y = JUMP_FORCE;
        player.is_jumping = true;
    }

    velocity.speed.x = direction * PLAYER_SPEED;
}

pub fn apply_gravity(mut query: Query<(&mut Velocity, &mut Player, &Transform)>, time: Res<Time>) {
    let Ok((mut velocity, mut player, transform)) = query.single_mut() else {
        return;
    };

    velocity.speed.y += GRAVITY * time.delta_secs();

    if transform.translation.y <= GROUND_LEVEL && velocity.speed.y <= 0.0 {
        velocity.speed.y = 0.0;
        player.is_jumping = false;
    }
}

pub fn shoot_chemical(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    mut query: Query<(&mut Player, &Transform)>,
) {
    let Ok((mut player, transform)) = query.single_mut() else {
        return;
    };

    if (keyboard.pressed(KeyCode::ControlLeft) || keyboard.pressed(KeyCode::ControlRight))
        && time.elapsed_secs() >= player.last_shot_time + CHEMICAL_PROJECTILE_COOLDOWN
    {
        let direction = if player.facing_right { 1.0 } else { -1.0 };

        commands.spawn((
            Sprite {
                image: asset_server.load("bottle.png"),
                custom_size: Some(Vec2::new(
                    CHEMICAL_PROJECTILE_SIZE,
                    CHEMICAL_PROJECTILE_SIZE,
                )),
                flip_x: !player.facing_right,
                ..default()
            },
            Transform::from_xyz(transform.translation.x, transform.translation.y, 0.0),
            ChemicalProjectile,
            Velocity {
                speed: Vec2::new(CHEMICAL_PROJECTILE_SPEED * direction, 0.0),
            },
        ));

        player.last_shot_time = time.elapsed_secs();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{game_app, press, release, run_frames};

    fn app_with_player() -> App {
        game_app(|mut commands: Commands, assets: Res<AssetServer>| {
            spawn_player(&mut commands, &assets)
        })
    }

    fn player_y(app: &mut App) -> f32 {
        app.world_mut()
            .query_filtered::<&Transform, With<Player>>()
            .single(app.world())
            .unwrap()
            .translation
            .y
    }

    fn projectile_count(app: &mut App) -> usize {
        app.world_mut()
            .query::<&ChemicalProjectile>()
            .iter(app.world())
            .count()
    }

    #[test]
    fn idle_player_stays_on_the_ground() {
        let mut app = app_with_player();
        run_frames(&mut app, 60);
        assert_eq!(player_y(&mut app), GROUND_LEVEL);
    }

    #[test]
    fn jump_rises_then_lands_back_on_the_ground() {
        let mut app = app_with_player();
        run_frames(&mut app, 2);
        press(&mut app, KeyCode::Space);
        release(&mut app, KeyCode::Space);
        run_frames(&mut app, 20);
        assert!(player_y(&mut app) > GROUND_LEVEL + 20.0);

        // JUMP_FORCE / -GRAVITY ≈ 0.75 s of flight; 2 s is enough to land.
        run_frames(&mut app, 120);
        assert_eq!(player_y(&mut app), GROUND_LEVEL);
    }

    #[test]
    fn cannot_jump_again_in_mid_air() {
        let mut app = app_with_player();
        run_frames(&mut app, 2);
        press(&mut app, KeyCode::Space);
        release(&mut app, KeyCode::Space);
        run_frames(&mut app, 30);
        let velocity_before = app
            .world_mut()
            .query_filtered::<&Velocity, With<Player>>()
            .single(app.world())
            .unwrap()
            .speed
            .y;

        press(&mut app, KeyCode::Space);
        let velocity_after = app
            .world_mut()
            .query_filtered::<&Velocity, With<Player>>()
            .single(app.world())
            .unwrap()
            .speed
            .y;
        assert!(velocity_after < velocity_before);
    }

    #[test]
    fn arrow_keys_move_the_player_horizontally() {
        let mut app = app_with_player();
        run_frames(&mut app, 2);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ArrowRight);
        run_frames(&mut app, 30);
        let x = app
            .world_mut()
            .query_filtered::<&Transform, With<Player>>()
            .single(app.world())
            .unwrap()
            .translation
            .x;
        assert!(x > 0.0);
    }

    #[test]
    fn holding_fire_respects_the_cooldown() {
        let mut app = app_with_player();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ControlLeft);

        // The first shot is ready only after one cooldown period (0.6 s ≈ 36 frames).
        run_frames(&mut app, 30);
        assert_eq!(projectile_count(&mut app), 0);
        run_frames(&mut app, 10);
        assert_eq!(projectile_count(&mut app), 1);
        // The next shot is one more cooldown later.
        run_frames(&mut app, 30);
        assert_eq!(projectile_count(&mut app), 1);
        run_frames(&mut app, 10);
        assert_eq!(projectile_count(&mut app), 2);
    }
}
