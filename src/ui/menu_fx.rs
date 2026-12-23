//! Main menu building blocks: pixel-scale metrics, animation components and
//! small helpers shared by the scene builder and the animation systems.

use crate::assets::TileSheet;
use bevy::prelude::*;

/// Pixel-scale metrics derived from the window height, so the menu keeps
/// integer pixel-art scaling (3x..6x) at every supported resolution.
#[derive(Clone, Copy)]
pub struct Metrics {
    pub w: f32,
    pub h: f32,
    pub k: u32,
    pub t: f32,
    pub f: f32,
}

impl Metrics {
    pub fn new(w: f32, h: f32) -> Self {
        let k = ((h / 180.0).floor() as u32).clamp(3, 6);
        Self {
            w,
            h,
            k,
            t: 16.0 * k as f32,
            f: k as f32 / 4.0,
        }
    }
    /// scaled font size snapped to a multiple of 8 px: the pixel font is drawn
    /// on an 8 px grid and gets blurry glyphs at other sizes
    pub fn s(&self, base: f32) -> f32 {
        ((base * self.f / 8.0).round().max(1.0)) * 8.0
    }
    pub fn pad(&self) -> f32 {
        (24.0 * self.f).round()
    }
    pub fn left_w(&self) -> f32 {
        (430.0 * self.f).round()
    }
    /// icon size that is an integer multiple of the 16 px source art
    pub fn icon(&self) -> f32 {
        16.0 * (self.k as f32 / 2.0).floor().max(1.0)
    }
}

/// Frame animation of an atlas image node.
#[derive(Component)]
pub struct MenuSprite {
    pub frames: Vec<usize>,
    pub fps: f32,
    pub t: f32,
}

/// Sinusoidal walk of a creature container; swaps left/right frames.
#[derive(Component)]
pub struct Wander {
    pub base: Vec2,
    pub amp: Vec2,
    pub speed: f32,
    pub phase: f32,
    pub left: Vec<usize>,
    pub right: Vec<usize>,
}

/// Projectile that loops from `from` to `to`.
#[derive(Component)]
pub struct Shot {
    pub from: Vec2,
    pub to: Vec2,
    pub speed: f32,
    pub phase: f32,
}

/// One translucent disc of a stepped light glow.
#[derive(Component)]
pub struct Glow {
    pub rgb: [f32; 3],
    pub alpha: f32,
    pub amp: f32,
    pub seed: f32,
}

/// Rising ember / dust mote; x and y are fractions of the screen.
#[derive(Component)]
pub struct Ember {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub sway: f32,
    pub freq: f32,
    pub flick: f32,
    pub phase: f32,
    pub alpha: f32,
    pub rgb: [f32; 3],
}

/// Horizontally drifting fog band (x in percent of the screen width).
#[derive(Component)]
pub struct Drift {
    pub x: f32,
    pub speed: f32,
}

#[derive(Component)]
pub struct LogoPulse {
    pub seed: f32,
    pub base: [f32; 3],
    pub hot: [f32; 3],
}

/// Hover / press animation state of a menu button.
#[derive(Component)]
pub struct MenuBtn {
    pub t: f32,
    pub slide: f32,
    pub base: [f32; 3],
    pub hot: [f32; 3],
}

#[derive(Component)]
pub struct BtnMarker;

#[derive(Component)]
pub struct BtnLabel;

/// Deterministic per-cell hash used for floor / wall variation.
pub fn hash(c: usize, r: usize) -> u32 {
    let x = (c as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((r as u32).wrapping_mul(668_265_263));
    (x ^ (x >> 13)).wrapping_mul(1_274_126_177) >> 8
}

/// Smooth flicker in roughly -1..1.
pub fn noise(t: f32, seed: f32) -> f32 {
    (t * 7.0 + seed).sin() * 0.5
        + (t * 13.0 + seed * 1.7).sin() * 0.3
        + (t * 3.1 + seed * 0.3).sin() * 0.2
}

pub fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> Color {
    Color::srgb(
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    )
}

/// Absolutely positioned node in UI px.
pub fn abs(left: f32, top: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(left),
        top: Val::Px(top),
        width: Val::Px(w),
        height: Val::Px(h),
        ..default()
    }
}

pub fn atlas_img(
    image: &Handle<Image>,
    layout: &Handle<TextureAtlasLayout>,
    index: usize,
    color: Color,
) -> ImageNode {
    ImageNode {
        image: image.clone(),
        texture_atlas: Some(TextureAtlas {
            layout: layout.clone(),
            index,
        }),
        color,
        ..default()
    }
}

/// Frames of a tile; animated tiles are stored as `name`, `name_f1`, `name_f2`.
pub fn tile_frames(sheet: &TileSheet, name: &str, animated: bool) -> Vec<usize> {
    let mut v = Vec::new();
    match sheet.index.get(name) {
        Some(&i) => v.push(i),
        None => return v,
    }
    if animated {
        for suffix in ["_f1", "_f2"] {
            if let Some(&i) = sheet.index.get(&format!("{name}{suffix}")) {
                v.push(i);
            }
        }
    }
    v
}
