# Bevy upgrade (0.12 → 0.20.1)

Spec: `docs/task-bevy-upgrade.md`.

## Summary

- `bevy` 0.12 → **0.20.1**. Full `cargo update` of the lockfile.
- **Removed `bevy_pixel_camera`.** Its last release (0.13) supports only Bevy 0.13, so it
  blocked every upgrade. `src/camera.rs` replaces it.
- **Visible area is now exactly 320×240.** The old camera picked a 2× zoom in the 800×600
  window and did not letterbox, so the world area on screen was 400×300 by accident, and the
  320×240 background did not cover it.
- **Gameplay bounds follow the view.** The enemy and projectiles used `WINDOW_WIDTH / 2`
  (±400 world units) as bounds, far outside the view. They now use `VIEW_HALF_WIDTH` (±160).
- **Minimal Bevy feature list.** Only what the game uses.
- **First tests in the crate** (15), all headless.

## Camera (`src/camera.rs`)

- `spawn_pixel_camera`: `Camera2d` with `ScalingMode::Fixed { 320, 240 }`. The camera always
  shows exactly the virtual screen.
- `pixel_viewport` (pure function): the largest whole-number zoom at which 320×240 fits in
  the window, at least 1×, centered. The border stays black (letterbox).
  - 800×600 → 2×, 640×480 viewport at (80, 60).
  - 960×720 → 3×, no border.
  - A window smaller than 320×240 → 1×, viewport clamped to the window (image is downscaled).
- `fit_camera_viewport` (PostUpdate): applies the viewport from the primary window's
  physical size every frame. It writes only when the value changes, and skips a minimized
  (0×0) window.

**Why not render-to-texture:** an extra render pass and more setup code for no gain at this
scale. Trade-off: sprites at fractional positions can show sub-pixel shimmer. The old plugin
had the same behavior.

**Why every frame and not on `WindowResized`:** the first frame and scale-factor changes do
not always send that message. The check costs a few integer operations.

## Gameplay bounds

| Behavior | Before | After |
|---|---|---|
| Enemy spawn x | −400 (off-screen) | −128 (`-(VIEW_HALF_WIDTH - ENEMY_SIZE)`) |
| Enemy turns at | ±368 | ±128 |
| Projectile despawn | beyond ±400 | beyond ±160 |
| `GROUND_LEVEL` | −90 | −90 (unchanged; 30 px above the bottom edge) |

Removing projectiles when they leave the view also stops simulating off-screen entities.

## Bevy features

`std`, `async_executor`, `multi_threaded`, `bevy_asset`, `bevy_log`, `bevy_winit`, `x11`,
`wayland`, `keyboard`, `bevy_render`, `bevy_core_pipeline`, `bevy_sprite`,
`bevy_sprite_render`, `png`.

- The `2d` feature collection was not used: it adds gamepad, clipboard, web, picking, scene,
  text and animation support that the game does not use.
- `tonemapping_luts` stays off (it pulled in `ruzstd`, RUSTSEC-2026-0344).
- No `webgl2` / Android features: no web or Android target is configured.
- Linux builds no longer need ALSA or udev headers (no audio, no gamepad). `README.md` lists
  the new packages.
- Bevy 0.20.1 MSRV is 1.97.1; the pinned toolchain 1.100.1 is newer, so no change.

## API migration notes

- Bundles → required components: `SpriteBundle` → `Sprite { image, .. }` + `Transform`.
- `Input<KeyCode>` → `ButtonInput<KeyCode>`; `KeyCode::A` → `KeyCode::KeyA`,
  `KeyCode::Left` → `KeyCode::ArrowLeft`.
- `Time::delta_seconds`/`elapsed_seconds` → `delta_secs`/`elapsed_secs`.
- `Query::single_mut` returns `Result`. Player systems return early if there is no player
  (the old code panicked).
- `WindowResolution` is built from `(u32, u32)`, so `WINDOW_WIDTH`/`WINDOW_HEIGHT` are now `u32`.
- The gameplay system chain is in `gameplay_systems()` in `main.rs`, so tests run the same
  chain in the same order as the game.

## Tests

Harness: `src/test_support.rs` — `MinimalPlugins` + `AssetPlugin`, fixed 1/60 s frame time
(`TimeUpdateStrategy::ManualDuration`), keyboard input set by hand. No window or GPU.

- `camera`: zoom/viewport math (2×, 3×, minimum 1×), viewport follows a window resize,
  projection shows exactly 320×240.
- `player` (characterization): stays on ground, jump rises and lands, no mid-air jump,
  arrow keys move, fire cooldown. Jump and cooldown tests were mutation-checked.
- `projectile`: rotation speed (characterization), survives inside the view, removed beyond ±160.
- `enemy`: spawns inside the view, patrols between ±128 and turns at both edges.

## Supply chain

`cargo audit`: no vulnerabilities. One unmaintained warning: `ttf-parser`
(RUSTSEC-2026-0192), no fixed release, through winit's Wayland decorations
(`sctk-adwaita`). It does not fail the audit. See `docs/features/quality-gates.md`.

## Manual visual checklist

Run `cargo run` on a desktop and check:

- [ ] 800×600 window: game area is 640×480, centered, with black borders of 80 px left/right
      and 60 px top/bottom.
- [ ] Background fills the game area exactly; pixels are sharp squares (no blur).
- [ ] Resize to 960×720 or larger: zoom goes to 3× and stays sharp. Smaller than 640×480:
      1×. Minimize and restore: no crash.
- [ ] Player moves (A/D, arrows), jumps (Space/Up), lands on the ground.
- [ ] Ctrl throws a spinning bottle; it disappears at the edge of the game area.
- [ ] Alien is visible from the start and turns before it reaches the edge.

## Follow-ups

- Coverage floor (`--fail-under-lines`) in pre-push and CI, based on coverage after this change.
- CI still installs `libasound2-dev` and `libudev-dev`; they are no longer needed.
