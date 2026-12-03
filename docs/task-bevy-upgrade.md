# Task: Review and update dependencies (Bevy upgrade)

Original request: "Review the dependencies and update them."
Feature summary doc (to be created during implementation): `docs/features/bevy-upgrade.md`.

## Context (findings at refinement time, 2026-12-03)

- `bevy` 0.12 in use; latest is 0.20.1 (2026-10-28) — 8 breaking minor releases behind.
- `bevy_pixel_camera` 0.12 in use; last release 0.13.0 (2024-02) supports only Bevy 0.13 — abandoned, blocks upgrade.
- Current `PixelZoom::FitSize { 320, 240 }` in an 800×600 window yields integer zoom 2× without letterbox, so the actual visible world is **400×300**, not 320×240.
- `src/enemy.rs:17,42,48` and `src/projectile.rs:13-14` use `WINDOW_WIDTH / 2` (±400) as world-space bounds, while the visible area is ±200 (and will become ±160).
- The crate has no tests.
- Game uses only sprites, PNG assets, keyboard input and a desktop window (no text, UI, audio, gamepad, glTF, 3D, animation, scenes, gizmos).

## Key decisions

1. **Target:** Bevy 0.12 → **0.20.1**; **remove `bevy_pixel_camera`**.
2. **Camera:** in-house projection scaling (`Camera2d` + `ScalingMode::Fixed { 320, 240 }`); no render-to-texture.
3. **Visible area:** **320×240** (deliberate change from the accidental 400×300). The 320×240 background now fills the view.
4. **Scaling:** integer zoom with a centered letterbox viewport. 800×600 → 2×, 640×480 viewport at offset (80, 60). Recompute zoom and viewport on window resize (e.g. 960×720 → 3×, no border; minimum zoom 1×). Zoom/viewport math lives in a pure function.
5. **World bounds:** replace `WINDOW_WIDTH / 2` with `VIRTUAL_WIDTH / 2`: enemy bounces at ±(160 − 32), enemy spawns inside the view, projectiles despawn beyond ±160. `GROUND_LEVEL` stays −90.
6. **Tests:**
   - Headless ECS tests (`App::new()` + `MinimalPlugins`, `app.update()`, manual `Time` advance) for new/changed behavior: enemy bounce bounds, enemy spawn inside view, projectile despawn bounds.
   - Unit tests for the pure zoom/viewport function (800×600, 960×720, 500×400 cases).
   - Characterization tests for behavior the migration may break: gravity + ground clamp, jump only from ground, shot cooldown, projectile rotation.
   - No rendering/screenshot tests; a manual visual checklist goes in `docs/features/bevy-upgrade.md`.
7. **Coverage floor:** not in this PR. Measure coverage after merge; add `--fail-under-lines` (pre-push + CI) in a follow-up ticket.
8. **Bevy features:** minimal 2D set — sprite, render, core pipeline, asset, `png`, `bevy_winit`, `x11`, `wayland`, `multi-threaded`. Drop `tonemapping_luts`, 3D/PBR, glTF, audio, UI, text, gamepad, animation, scene, gizmos, `webgl2`, `android_shared_stdcxx`. Verify exact 0.20.1 feature names / collections (e.g. `2d`) via docs; use a collection only if it does not re-add unused features.
9. **Housekeeping:** verify Bevy 0.20.1 MSRV against the pinned toolchain 1.100.1 (bump only if needed); full `cargo update`; `cargo audit` must pass in CI, and any remaining advisory is documented with justification.
10. **Docs:** create `docs/features/bevy-upgrade.md`; update `CLAUDE.md` (Key Dependencies table, `bevy_pixel_camera` references, "upgrade both together" note), `README.md` if it lists versions, `docs/features/quality-gates.md:58` (audit warnings), and the doc comments on `VIRTUAL_WIDTH` / `VIRTUAL_HEIGHT`.

## Deferred questions

None.

## Follow-up tickets

- Set a coverage floor (`--fail-under-lines`) in pre-push and CI based on post-upgrade coverage.

## Proposed GLOSSARY.md additions

No `GLOSSARY.md` exists yet. Candidates:

- **Virtual resolution** — the 320×240 world area the camera shows, regardless of window size.
- **Integer zoom** — the largest whole-number scale at which the virtual resolution fits in the window; leftover space is letterboxed.

## Proposed ADRs

No `docs/adr/` exists yet.

- **ADR-0001: In-house pixel-perfect camera instead of a third-party plugin.** `bevy_pixel_camera` stopped at Bevy 0.13 and blocked upgrades. We replace it with integer-zoom orthographic scaling plus a letterbox viewport (small amount of code) instead of a render-to-texture pipeline, to avoid an extra render pass. Trade-off: we maintain the camera code ourselves, and sub-pixel shimmer can still happen at fractional sprite positions.

## Security Considerations

- **Removed dependencies:** `bevy_pixel_camera` (unmaintained) and many transitive crates via Bevy feature trimming — smaller supply-chain surface.
- **Upgraded dependencies:** Bevy 0.20.1 and a full lockfile refresh. `cargo audit` must pass in CI; any accepted advisory needs a written justification.
- **No new third-party crates**, no new outbound network calls, no PII, no secrets, no authn/authz changes.
- **System libraries:** the `wayland` feature needs `libwayland` at build time (already in the sandbox setup in `CLAUDE.md`).
