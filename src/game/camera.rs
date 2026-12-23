//! Pixel-perfect follow camera: integer zoom, floor clamping, screen shake.

use crate::config::*;
use crate::game::floor::FloorState;
use crate::game::player::Player;
use crate::save::SaveData;
use bevy::prelude::*;
use bevy::render::camera::ScalingMode;
use bevy::window::PrimaryWindow;

#[derive(Resource, Default)]
pub struct Shake(pub f32);

pub fn camera_setup(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::WindowSize,
            scale: 1.0 / 3.0,
            ..OrthographicProjection::default_2d()
        }),
        Msaa::Off,
    ));
}

pub fn follow_camera(
    time: Res<Time>,
    save: Res<SaveData>,
    mut shake: ResMut<Shake>,
    floor: Res<FloorState>,
    windows: Query<&Window, With<PrimaryWindow>>,
    player_q: Query<&Transform, With<Player>>,
    mut cam_q: Query<(&mut Transform, &mut Projection), (With<Camera2d>, Without<Player>)>,
) {
    let Ok(window) = windows.single() else { return };
    let Ok((mut cam_tf, mut proj)) = cam_q.single_mut() else {
        return;
    };
    let (w, h) = (window.resolution.width(), window.resolution.height());
    if w < 1.0 || h < 1.0 {
        return;
    }
    let zoom = ((w / VIEW_BASE_W).min(h / VIEW_BASE_H).floor() as i32).clamp(1, 6);
    if let Projection::Orthographic(p) = &mut *proj {
        p.scale = 1.0 / zoom as f32;
        p.scaling_mode = ScalingMode::WindowSize;
    }

    let Ok(player) = player_q.single() else {
        return;
    };
    let dt = time.delta_secs();
    // look slightly above the player so more space ahead/above is visible;
    // this is a framing offset, NOT a zoom change.
    let offset = (h / zoom as f32) * CAMERA_OFFSET_FRAC;
    let target = player.translation.truncate() + Vec2::new(0.0, offset);
    let k = 1.0 - (-CAMERA_LERP * dt).exp();
    let mut pos = cam_tf.translation.truncate().lerp(target, k);

    // clamp so the camera never shows outside the floor
    let half_view = Vec2::new(w, h) / (2.0 * zoom as f32);
    let floor_min = Vec2::new(0.0, -(floor.layout.h as f32) * TILE);
    let floor_max = Vec2::new(floor.layout.w as f32 * TILE, 0.0);
    let size = floor_max - floor_min;
    if size.x > half_view.x * 2.0 {
        pos.x = pos
            .x
            .clamp(floor_min.x + half_view.x, floor_max.x - half_view.x);
    } else {
        pos.x = (floor_min.x + floor_max.x) / 2.0;
    }
    if size.y > half_view.y * 2.0 {
        pos.y = pos
            .y
            .clamp(floor_min.y + half_view.y, floor_max.y - half_view.y);
    } else {
        pos.y = (floor_min.y + floor_max.y) / 2.0;
    }

    if save.settings.shake && shake.0 > 0.0 {
        let s = shake.0;
        pos += Vec2::new(
            (rand::random::<f32>() - 0.5) * s,
            (rand::random::<f32>() - 0.5) * s,
        );
        shake.0 = (shake.0 - dt * 30.0).max(0.0);
    }
    // snap to the physical pixel grid to avoid shimmer
    let zf = zoom as f32;
    pos = (pos * zf).round() / zf;
    cam_tf.translation.x = pos.x;
    cam_tf.translation.y = pos.y;
}

pub fn apply_shake(mut events: EventReader<super::ShakeEvent>, mut shake: ResMut<Shake>) {
    for ev in events.read() {
        shake.0 = (shake.0 + ev.amount).min(10.0);
    }
}
