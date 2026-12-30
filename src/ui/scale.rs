//! Keeps the interface proportional at any resolution.

use crate::game::camera::pick_zoom_scaled;
use crate::states::GameState;
use bevy::prelude::*;
use bevy::ui::UiScale;
use bevy::window::PrimaryWindow;

/// menus are designed for 1280x720 and grow with the window
fn menu_scale(w: f32, h: f32) -> f32 {
    (w / 1280.0).min(h / 720.0).clamp(1.0, 2.5)
}

/// the HUD grows only when that does not shrink the room on screen
fn hud_scale(w: f32, h: f32) -> f32 {
    let full = pick_zoom_scaled(w, h, 1.0);
    for s in [1.75, 1.5, 1.25] {
        if s <= menu_scale(w, h) && pick_zoom_scaled(w, h, s) == full {
            return s;
        }
    }
    1.0
}

pub fn auto_ui_scale(
    state: Res<State<GameState>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut scale: ResMut<UiScale>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let (w, h) = (window.width(), window.height());
    if w < 1.0 || h < 1.0 {
        return;
    }
    let want = match state.get() {
        // the main menu computes its own pixel-art metrics
        GameState::Boot | GameState::Menu => 1.0,
        GameState::Playing | GameState::Paused | GameState::Upgrade => hud_scale(w, h),
        _ => menu_scale(w, h),
    };
    if (scale.0 - want).abs() > 0.001 {
        scale.0 = want;
    }
}

/// idle / walk cycle for character portraits on menu screens
#[derive(Component)]
pub struct PortraitAnim {
    pub frames: Vec<usize>,
    pub fps: f32,
    pub t: f32,
}

pub fn animate_portraits(
    time: Res<Time<Real>>,
    mut q: Query<(&mut PortraitAnim, &mut ImageNode)>,
) {
    for (mut anim, mut image) in &mut q {
        if anim.frames.is_empty() {
            continue;
        }
        anim.t += time.delta_secs();
        let frame = anim.frames[(anim.t * anim.fps) as usize % anim.frames.len()];
        let stale = image
            .texture_atlas
            .as_ref()
            .is_some_and(|a| a.index != frame);
        if stale {
            if let Some(atlas) = image.texture_atlas.as_mut() {
                atlas.index = frame;
            }
        }
    }
}
