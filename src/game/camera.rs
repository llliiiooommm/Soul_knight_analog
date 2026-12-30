//! Follow camera: integer zoom, whole rooms framed inside the HUD-free part
//! of the window, screen shake.

use crate::config::*;
use crate::game::dungeon::{self, Layout};
use crate::game::floor::FloorState;
use crate::game::player::Player;
use crate::save::SaveData;
use bevy::prelude::*;
use bevy::render::camera::ScalingMode;
use bevy::window::PrimaryWindow;

/// If the camera is further than this from its target (new floor / new run),
/// jump instead of sliding across the whole map.
const SNAP_DISTANCE: f32 = 500.0;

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

/// Integer zoom: never above the base view zoom, and small enough that a
/// whole room fits between the HUD panels (never below 1).
#[cfg(test)]
pub fn pick_zoom(w: f32, h: f32) -> i32 {
    pick_zoom_scaled(w, h, 1.0)
}

/// the same with the HUD drawn `ui` times larger
pub fn pick_zoom_scaled(w: f32, h: f32, ui: f32) -> i32 {
    let base = (w / VIEW_BASE_W).min(h / VIEW_BASE_H).floor() as i32;
    let free_w = w - (HUD_RESERVE_LEFT + HUD_RESERVE_RIGHT) * ui;
    let free_h = h - (HUD_RESERVE_TOP + HUD_RESERVE_BOTTOM) * ui;
    let fit = (free_w / ROOM_PX_W).min(free_h / ROOM_PX_H).floor() as i32;
    base.min(fit).clamp(1, 6)
}

/// What the camera looks at: the centre of the room the player stands in
/// (the whole room stays visible and is never pushed into a screen corner by
/// the floor edge), or the player himself while in a corridor.
pub fn focus_point(layout: &Layout, player: Vec2) -> Vec2 {
    let (tx, ty) = dungeon::world_to_tile(player);
    layout
        .rooms
        .iter()
        .find(|r| {
            let (ox, oy) = dungeon::room_origin(r.cell);
            tx >= ox && tx < ox + OUTER_W && ty >= oy && ty < oy + OUTER_H
        })
        .map(dungeon::room_center_world)
        .unwrap_or(player)
}

/// World-space camera shift that moves the focus point from the window
/// centre to the centre of the HUD-free area.
pub fn hud_shift(zoom: f32) -> Vec2 {
    Vec2::new(
        -(HUD_RESERVE_LEFT - HUD_RESERVE_RIGHT) / 2.0 / zoom,
        (HUD_RESERVE_TOP - HUD_RESERVE_BOTTOM) / 2.0 / zoom,
    )
}

pub fn follow_camera(
    time: Res<Time>,
    save: Res<SaveData>,
    mut shake: ResMut<Shake>,
    floor: Res<FloorState>,
    windows: Query<&Window, With<PrimaryWindow>>,
    player_q: Query<&Transform, With<Player>>,
    mut cam_q: Query<(&mut Transform, &mut Projection), (With<Camera2d>, Without<Player>)>,
    ui: Res<bevy::ui::UiScale>,
) {
    let Ok(window) = windows.single() else { return };
    let Ok((mut cam_tf, mut proj)) = cam_q.single_mut() else {
        return;
    };
    let (w, h) = (window.resolution.width(), window.resolution.height());
    if w < 1.0 || h < 1.0 {
        return;
    }
    let zoom = pick_zoom_scaled(w, h, ui.0);
    let zf = zoom as f32;
    if let Projection::Orthographic(p) = &mut *proj {
        p.scale = 1.0 / zf;
        p.scaling_mode = ScalingMode::WindowSize;
    }

    let Ok(player) = player_q.single() else {
        return;
    };
    let dt = time.delta_secs();
    let target = focus_point(&floor.layout, player.translation.truncate()) + hud_shift(zf / ui.0);
    let cur = cam_tf.translation.truncate();
    let mut pos = if (target - cur).length() > SNAP_DISTANCE {
        target
    } else {
        cur.lerp(target, 1.0 - (-CAMERA_LERP * dt).exp())
    };

    if save.settings.shake && shake.0 > 0.0 {
        let s = shake.0;
        pos += Vec2::new(
            (rand::random::<f32>() - 0.5) * s,
            (rand::random::<f32>() - 0.5) * s,
        );
        shake.0 = (shake.0 - dt * 30.0).max(0.0);
    }
    // snap to the physical pixel grid to avoid shimmer
    pos = (pos * zf).round() / zf;
    cam_tf.translation.x = pos.x;
    cam_tf.translation.y = pos.y;
}

pub fn apply_shake(mut events: EventReader<super::ShakeEvent>, mut shake: ResMut<Shake>) {
    for ev in events.read() {
        shake.0 = (shake.0 + ev.amount).min(10.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::dungeon::Cell;

    #[test]
    fn room_fits_between_hud_panels() {
        for (w, h) in [(1280.0, 720.0), (1366.0, 768.0), (1920.0, 1200.0)] {
            let z = pick_zoom(w, h);
            assert!((1..=6).contains(&z));
            if z > 1 {
                let z = z as f32;
                assert!(
                    ROOM_PX_W * z <= w - HUD_RESERVE_LEFT - HUD_RESERVE_RIGHT,
                    "{w}x{h}"
                );
                assert!(
                    ROOM_PX_H * z <= h - HUD_RESERVE_TOP - HUD_RESERVE_BOTTOM,
                    "{w}x{h}"
                );
            }
        }
    }

    #[test]
    fn default_window_keeps_zoom_2() {
        assert_eq!(pick_zoom(1280.0, 720.0), 2);
    }

    #[test]
    fn inside_a_room_the_camera_looks_at_the_room_centre() {
        let l = dungeon::generate(7);
        for r in &l.rooms {
            let (x0, y0, x1, y1) = dungeon::room_rect(r);
            // any interior position, including next to the walls
            for (tx, ty) in [(x0, y0), (x1, y1), (x0, y1), (x1, y0)] {
                let p = dungeon::tile_center(tx, ty);
                assert_eq!(focus_point(&l, p), dungeon::room_center_world(r));
            }
        }
    }

    #[test]
    fn in_a_corridor_the_camera_follows_the_player() {
        let l = dungeon::generate(7);
        let cells = dungeon::build_cells(&l);
        let i = cells.iter().position(|&c| c == Cell::CorrFloor).unwrap();
        let (tx, ty) = ((i as i32) % l.w, (i as i32) / l.w);
        let p = dungeon::tile_center(tx, ty);
        assert_eq!(focus_point(&l, p), p);
    }
}
