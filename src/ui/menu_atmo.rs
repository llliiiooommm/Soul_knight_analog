//! Full-screen atmosphere: shade behind the buttons, vignette, drifting fog
//! bands and rising embers.

use super::menu_fx::*;
use bevy::prelude::*;
use rand::Rng;

pub fn atmosphere(p: &mut ChildSpawnerCommands, m: Metrics) {
    let mut rng = rand::thread_rng();
    let shade = Color::srgba(0.01, 0.0, 0.03, 0.14);
    let w = m.left_w() + 2.0 * m.pad();

    // stepped horizontal falloff behind the button column
    for i in 0..6 {
        let width = w + i as f32 * 28.0 * m.f;
        p.spawn((abs(0.0, 0.0, width, m.h), BackgroundColor(shade)));
    }
    // bottom and top vignette
    for i in 0..4 {
        let hgt = m.t * (0.5 + i as f32 * 0.5);
        p.spawn((abs(0.0, m.h - hgt, m.w, hgt), BackgroundColor(shade)));
    }
    for i in 0..3 {
        let hgt = m.t * (0.3 + i as f32 * 0.3);
        let c = Color::srgba(0.0, 0.0, 0.02, 0.12);
        p.spawn((abs(0.0, 0.0, m.w, hgt), BackgroundColor(c)));
    }

    // fog bands
    for i in 0..3 {
        let x = i as f32 * 40.0 - 30.0;
        p.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(x),
                top: Val::Px(m.h * (0.45 + i as f32 * 0.16)),
                width: Val::Percent(70.0),
                height: Val::Px(m.t * (1.4 + i as f32 * 0.3)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.5, 0.45, 0.72, 0.045)),
            BorderRadius::MAX,
            Drift {
                x,
                speed: 1.6 + i as f32 * 0.9,
            },
        ));
    }

    // embers and dust motes, one source pixel = k screen px
    let palette: [[f32; 3]; 4] = [
        [1.0, 0.6, 0.2],
        [1.0, 0.85, 0.4],
        [0.95, 0.35, 0.15],
        [0.75, 0.7, 0.95],
    ];
    let px = m.k.max(2) as f32;
    for _ in 0..48 {
        let size = px * rng.gen_range(1..=2) as f32;
        let x = rng.gen_range(0.0..1.0);
        let y = rng.gen_range(0.0..1.0);
        p.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(x * 100.0),
                top: Val::Percent(y * 100.0),
                width: Val::Px(size),
                height: Val::Px(size),
                ..default()
            },
            BackgroundColor(Color::NONE),
            Ember {
                x,
                y,
                vy: rng.gen_range(0.025..0.11),
                sway: rng.gen_range(0.4..2.0),
                freq: rng.gen_range(0.4..1.8),
                flick: rng.gen_range(3.0..9.0),
                phase: rng.gen_range(0.0..std::f32::consts::TAU),
                alpha: rng.gen_range(0.45..0.95),
                rgb: palette[rng.gen_range(0..palette.len())],
            },
        ));
    }
}
