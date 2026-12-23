//! Spawn helpers for menu decorations: tiles, effects, creatures and glows.

use super::menu_fx::*;
use crate::assets::{GameAssets, TileSheet};
use bevy::prelude::*;

type Kids<'a, 'b> = &'a mut ChildSpawnerCommands<'b>;

#[allow(clippy::too_many_arguments)]
pub fn spawn_tile(
    p: Kids,
    sheet: &TileSheet,
    name: &str,
    pos: Vec2,
    size: f32,
    tint: Color,
    animated: bool,
    phase: f32,
) {
    let frames = tile_frames(sheet, name, animated);
    let Some(&first) = frames.first() else {
        return;
    };
    let mut e = p.spawn((
        abs(pos.x, pos.y, size, size),
        atlas_img(&sheet.image, &sheet.layout, first, tint),
    ));
    if frames.len() > 1 {
        e.insert(MenuSprite {
            frames,
            fps: 6.0,
            t: phase,
        });
    }
}

/// Looping effect sprite from the effects pack (smoke, sparkles, auras...).
#[allow(clippy::too_many_arguments)]
pub fn spawn_fx<B: Bundle>(
    p: Kids,
    a: &GameAssets,
    name: &str,
    anim: &str,
    pos: Vec2,
    size: f32,
    tint: Color,
    phase: f32,
    extra: B,
) {
    let Some(fx) = a.effects.get(name) else {
        return;
    };
    let Some(an) = fx.anims.get(anim) else {
        return;
    };
    let Some(&first) = an.indices.first() else {
        return;
    };
    p.spawn((
        abs(pos.x, pos.y, size, size),
        atlas_img(&fx.image, &fx.layout, first, tint),
        MenuSprite {
            frames: an.indices.clone(),
            fps: an.fps,
            t: phase,
        },
        extra,
    ));
}

/// Character with a soft shadow. `motion` = (amplitude, speed, phase) makes it
/// walk around `pos`, switching between the `dirs` (left, right) animations.
#[allow(clippy::too_many_arguments)]
pub fn spawn_creature(
    p: Kids,
    a: &GameAssets,
    name: &str,
    anim: &str,
    dirs: Option<(&str, &str)>,
    pos: Vec2,
    size: f32,
    tint: Color,
    motion: Option<(Vec2, f32, f32)>,
) {
    let Some(c) = a.chars.get(name) else {
        return;
    };
    let Some(an) = c.anims.get(anim) else {
        return;
    };
    let Some(&first) = an.indices.first() else {
        return;
    };
    let mut e = p.spawn(abs(pos.x, pos.y, size, size));
    if let Some((amp, speed, phase)) = motion {
        let get = |n: &str| {
            c.anims
                .get(n)
                .map(|x| x.indices.clone())
                .unwrap_or_default()
        };
        let (left, right) = dirs.map(|(l, r)| (get(l), get(r))).unwrap_or_default();
        e.insert(Wander {
            base: pos,
            amp,
            speed,
            phase,
            left,
            right,
        });
    }
    let sprite = MenuSprite {
        frames: an.indices.clone(),
        fps: an.fps,
        t: 0.0,
    };
    e.with_children(|k| {
        k.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(size * 0.15),
                top: Val::Px(size * 0.78),
                width: Val::Px(size * 0.7),
                height: Val::Px(size * 0.2),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.38)),
            BorderRadius::MAX,
        ));
        k.spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            atlas_img(&c.image, &c.layout, first, tint),
            sprite,
        ));
    });
}

/// Stepped (pixel-art friendly) flickering light: concentric translucent discs.
pub fn spawn_glow(p: Kids, center: Vec2, radius: f32, rgb: [f32; 3], alpha: f32, seed: f32) {
    // many faint layers: the sum looks like a smooth falloff, not hard rings
    let alpha = alpha * 0.45;
    for i in 0..7 {
        let r = radius * (1.0 - i as f32 * 0.13);
        p.spawn((
            abs(center.x - r, center.y - r, r * 2.0, r * 2.0),
            BackgroundColor(Color::srgba(rgb[0], rgb[1], rgb[2], alpha)),
            BorderRadius::MAX,
            Glow {
                rgb,
                alpha,
                amp: 0.35,
                seed: seed + i as f32 * 0.4,
            },
        ));
    }
}
