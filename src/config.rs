//! Central tuning constants and the default key map.
//! All balance numbers that are not per-weapon/per-enemy live here.

use bevy::prelude::*;

pub const GAME_TITLE: &str = "Gunpowder Crypt";
pub const SAVE_DIR_NAME: &str = "gunpowder_crypt";

/// Campaign length: 15 floors in five acts, a boss on every third floor.
pub const TOTAL_FLOORS: u8 = 15;
/// Held / ground weapon sprites are drawn at 85% of their previous scale.
pub const WEAPON_HOLD_SCALE: f32 = 0.85;
/// Minimap pixels per world tile.
pub const MINIMAP_TILE_PX: f32 = 2.0;

// --- world geometry (pixels == world units) ---
pub const TILE: f32 = 16.0;
pub const ROOM_W: i32 = 19; // interior tiles
pub const ROOM_H: i32 = 13;
pub const OUTER_W: i32 = ROOM_W + 2;
pub const OUTER_H: i32 = ROOM_H + 2;
pub const CORR: i32 = 3; // corridor length between room outer walls
pub const PITCH_X: i32 = OUTER_W + CORR;
pub const PITCH_Y: i32 = OUTER_H + CORR;
pub const GRID_COLS: i32 = 4;
pub const GRID_ROWS: i32 = 3;

// --- player ---
pub const PLAYER_BASE_HP: i32 = 12;
pub const PLAYER_SPEED: f32 = 105.0;
pub const PLAYER_RADIUS: f32 = 5.0;
pub const DASH_SPEED: f32 = 340.0;
pub const DASH_TIME: f32 = 0.16;
pub const DASH_COOLDOWN: f32 = 1.4;
pub const HURT_IFRAMES: f32 = 0.7;
pub const INTERACT_RANGE: f32 = 26.0;
pub const BASE_MAGNET: f32 = 34.0;

// --- camera ---
pub const VIEW_BASE_W: f32 = 480.0;
pub const VIEW_BASE_H: f32 = 270.0;
pub const CAMERA_LERP: f32 = 8.0;
/// Whole room (walls included) in world px; the camera zoom is chosen so it
/// fits between the HUD panels.
pub const ROOM_PX_W: f32 = OUTER_W as f32 * TILE;
pub const ROOM_PX_H: f32 = OUTER_H as f32 * TILE;

// --- HUD footprint in screen px: the camera keeps rooms out of these bands ---
pub const HUD_MARGIN: f32 = 10.0;
/// Width of the top-right panel (floor + upgrades).
pub const HUD_RIGHT_PANEL_W: f32 = 240.0;
/// Left column = minimap panel (map width + panel padding on both sides).
pub const HUD_RESERVE_LEFT: f32 = HUD_MARGIN
    + GRID_COLS as f32 * PITCH_X as f32 * MINIMAP_TILE_PX
    + 2.0 * crate::ui::HUD_PAD
    + HUD_MARGIN;
pub const HUD_RESERVE_RIGHT: f32 = HUD_MARGIN + HUD_RIGHT_PANEL_W + HUD_MARGIN;
/// Boss bar / pause button row.
pub const HUD_RESERVE_TOP: f32 = 80.0;
/// Weapon + dash panels and the interaction hint.
pub const HUD_RESERVE_BOTTOM: f32 = 130.0;

// --- z layers ---
pub const Z_FLOOR: f32 = 0.0;
pub const Z_DECAL: f32 = 0.5;
pub const Z_WALL: f32 = 1.0;
pub const Z_DOOR: f32 = 1.5;
pub const Z_PICKUP: f32 = 2.0;
pub const Z_PROP: f32 = 2.5;
pub const Z_ENEMY: f32 = 3.0;
pub const Z_PLAYER: f32 = 4.0;
pub const Z_PROJ: f32 = 5.0;
pub const Z_FX: f32 = 6.0;

// --- default key map (centralized controls configuration) ---
#[derive(Resource, Clone)]
pub struct KeyMap {
    pub up: KeyCode,
    pub down: KeyCode,
    pub left: KeyCode,
    pub right: KeyCode,
    pub dash: KeyCode,
    pub interact: KeyCode,
    pub swap_weapon: KeyCode,
    pub pause: KeyCode,
    pub confirm: KeyCode,
    pub screenshot: KeyCode,
    pub minimap: KeyCode,
    pub ability: KeyCode,
}

impl Default for KeyMap {
    fn default() -> Self {
        Self {
            up: KeyCode::KeyW,
            down: KeyCode::KeyS,
            left: KeyCode::KeyA,
            right: KeyCode::KeyD,
            dash: KeyCode::Space,
            interact: KeyCode::KeyE,
            swap_weapon: KeyCode::KeyQ,
            pause: KeyCode::Escape,
            confirm: KeyCode::Enter,
            screenshot: KeyCode::F12,
            minimap: KeyCode::KeyM,
            ability: KeyCode::KeyF,
        }
    }
}

/// Normalize input direction so diagonals are not faster.
pub fn move_dir(x: f32, y: f32) -> Vec2 {
    let v = Vec2::new(x, y);
    if v.length_squared() > 1.0 {
        v.normalize()
    } else {
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagonal_speed_not_faster() {
        let d = move_dir(1.0, 1.0);
        assert!((d.length() - 1.0).abs() < 1e-5);
        let d = move_dir(-1.0, 1.0);
        assert!((d.length() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn single_axis_unchanged() {
        assert_eq!(move_dir(1.0, 0.0), Vec2::new(1.0, 0.0));
        assert_eq!(move_dir(0.0, 0.0), Vec2::ZERO);
    }
}
