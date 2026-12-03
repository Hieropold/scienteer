/// Initial window size in logical pixels; the camera letterboxes the view to fit.
pub const WINDOW_WIDTH: u32 = 800;
pub const WINDOW_HEIGHT: u32 = 600;
/// Width of the visible world area (the "virtual screen"). The camera shows exactly this
/// many world units and scales them by a whole-number zoom. Ref: docs/features/bevy-upgrade.md.
pub const VIRTUAL_WIDTH: i32 = 320;
/// Height of the visible world area. See [`VIRTUAL_WIDTH`].
pub const VIRTUAL_HEIGHT: i32 = 240;
/// Distance from the camera center (x = 0) to the left or right edge of the view.
/// Gameplay bounds use it so entities stay in or leave the visible area.
pub const VIEW_HALF_WIDTH: f32 = VIRTUAL_WIDTH as f32 / 2.0;
/// Y coordinate that represents the ground level.
pub const GROUND_LEVEL: f32 = -90.0;
pub const PLAYER_SPEED: f32 = 100.0;
pub const JUMP_FORCE: f32 = 300.0;
pub const GRAVITY: f32 = -800.0;
pub const SPRITE_SIZE: f32 = 32.0;
pub const CHEMICAL_PROJECTILE_SPEED: f32 = PLAYER_SPEED * 2.0;
pub const CHEMICAL_PROJECTILE_SIZE: f32 = 16.0;
pub const CHEMICAL_PROJECTILE_COOLDOWN: f32 = 0.6;
pub const CHEMICAL_PROJECTILE_ROTATION_SPEED: f32 = 2.0;
pub const ENEMY_SPEED: f32 = 60.0;
pub const ENEMY_SIZE: f32 = 32.0;
pub const WAVE_AMPLITUDE: f32 = 50.0;
pub const WAVE_FREQUENCY: f32 = 2.0;
