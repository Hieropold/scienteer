//! Pixel-perfect 2D camera. Replaces `bevy_pixel_camera`, which stopped at Bevy 0.13.
//! Ref: docs/features/bevy-upgrade.md.

use bevy::camera::{ScalingMode, Viewport};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::constants::{VIRTUAL_HEIGHT, VIRTUAL_WIDTH};

const VIRTUAL_SIZE: UVec2 = UVec2::new(VIRTUAL_WIDTH as u32, VIRTUAL_HEIGHT as u32);

/// Where the virtual screen is drawn inside the window, in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PixelViewport {
    pub zoom: u32,
    pub position: UVec2,
    pub size: UVec2,
}

/// Picks the largest whole-number zoom at which the virtual screen fits in the window.
/// Centers the result, so every virtual pixel covers the same square of physical pixels.
/// The leftover border stays black (letterbox).
pub fn pixel_viewport(window: UVec2, virtual_size: UVec2) -> PixelViewport {
    let fit = window / virtual_size;
    let zoom = fit.x.min(fit.y).max(1);
    // A window smaller than the virtual screen gets a downscaled image; the viewport must
    // never be larger than its render target.
    let size = (virtual_size * zoom).min(window);
    PixelViewport {
        zoom,
        position: (window - size) / 2,
        size,
    }
}

/// Spawns the game camera. `ScalingMode::Fixed` maps exactly the virtual screen onto the
/// viewport, so the visible world area does not depend on window size.
///
/// Side effects: spawns the camera entity via `Commands`.
pub fn spawn_pixel_camera(commands: &mut Commands) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed {
                width: VIRTUAL_SIZE.x as f32,
                height: VIRTUAL_SIZE.y as f32,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

/// Keeps the camera viewport matched to the window, so resizes keep whole-pixel zoom.
///
/// Runs every frame instead of on `WindowResized`. Scale-factor changes and the first
/// frame do not always send that message. The check is only a few integer operations.
/// Writes only when the value changes, so the camera is not marked changed every frame.
///
/// Side effects: mutates `Camera::viewport`.
pub fn fit_camera_viewport(
    window: Single<&Window, With<PrimaryWindow>>,
    mut camera: Single<&mut Camera>,
) {
    let window_size = window.physical_size();
    // A minimized window reports 0×0; a zero-size viewport is invalid, so keep the last one.
    if window_size.cmpeq(UVec2::ZERO).any() {
        return;
    }
    let fit = pixel_viewport(window_size, VIRTUAL_SIZE);
    let unchanged = camera
        .viewport
        .as_ref()
        .is_some_and(|v| v.physical_position == fit.position && v.physical_size == fit.size);
    if !unchanged {
        camera.viewport = Some(Viewport {
            physical_position: fit.position,
            physical_size: fit.size,
            ..default()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIRTUAL: UVec2 = UVec2::new(320, 240);

    fn app_with_window(width: u32, height: u32) -> App {
        let mut app = App::new();
        app.add_systems(Update, fit_camera_viewport);
        app.world_mut().spawn((
            Window {
                resolution: (width, height).into(),
                ..default()
            },
            PrimaryWindow,
        ));
        app.world_mut().spawn(Camera2d);
        app
    }

    fn camera_viewport(app: &mut App) -> Option<Viewport> {
        app.world_mut()
            .query::<&Camera>()
            .single(app.world())
            .unwrap()
            .viewport
            .clone()
    }

    #[test]
    fn camera_viewport_follows_window_size() {
        let mut app = app_with_window(800, 600);
        app.update();
        let viewport = camera_viewport(&mut app).unwrap();
        assert_eq!(viewport.physical_position, UVec2::new(80, 60));
        assert_eq!(viewport.physical_size, UVec2::new(640, 480));

        app.world_mut()
            .query::<&mut Window>()
            .single_mut(app.world_mut())
            .unwrap()
            .resolution
            .set_physical_resolution(960, 720);
        app.update();
        let viewport = camera_viewport(&mut app).unwrap();
        assert_eq!(viewport.physical_position, UVec2::ZERO);
        assert_eq!(viewport.physical_size, UVec2::new(960, 720));
    }

    #[test]
    fn camera_shows_exactly_the_virtual_screen() {
        let mut app = App::new();
        app.add_systems(Startup, |mut commands: Commands| {
            spawn_pixel_camera(&mut commands)
        });
        app.update();
        let projection = app
            .world_mut()
            .query_filtered::<&Projection, With<Camera>>()
            .single(app.world())
            .unwrap();
        let Projection::Orthographic(ortho) = projection else {
            panic!("expected an orthographic projection, got {projection:?}");
        };
        assert!(matches!(
            ortho.scaling_mode,
            ScalingMode::Fixed {
                width: 320.0,
                height: 240.0
            }
        ));
    }

    #[test]
    fn default_window_gets_2x_zoom_with_centered_letterbox() {
        assert_eq!(
            pixel_viewport(UVec2::new(800, 600), VIRTUAL),
            PixelViewport {
                zoom: 2,
                position: UVec2::new(80, 60),
                size: UVec2::new(640, 480),
            }
        );
    }

    #[test]
    fn exact_multiple_window_fills_without_border() {
        assert_eq!(
            pixel_viewport(UVec2::new(960, 720), VIRTUAL),
            PixelViewport {
                zoom: 3,
                position: UVec2::ZERO,
                size: UVec2::new(960, 720),
            }
        );
    }

    #[test]
    fn zoom_never_drops_below_one() {
        assert_eq!(
            pixel_viewport(UVec2::new(500, 200), VIRTUAL),
            PixelViewport {
                zoom: 1,
                position: UVec2::new(90, 0),
                size: UVec2::new(320, 200),
            }
        );
    }
}
