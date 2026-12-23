//! Right-hand hero stage: banners, pillars with braziers, ritual circle,
//! candles, the knight and his target.

use super::menu_fx::*;
use super::menu_life::{creatures, loot};
use super::menu_props::*;
use super::menu_scene::{wall_kind, Stage};
use crate::assets::GameAssets;
use bevy::prelude::*;

fn pick_wall_column(mut c: usize) -> usize {
    while c % 5 == 2 || wall_kind(c) <= 1 {
        c += 1;
    }
    c
}

pub fn stage(p: &mut ChildSpawnerCommands, a: &GameAssets, m: Metrics, st: Stage) {
    let d = &a.dungeon;
    let t = m.t;
    let dim = Color::srgb(0.82, 0.78, 0.95);
    let hx = st.x + st.w * 0.3;
    let cyc = st.y0 + (m.h - st.y0) * 0.5 + t * 0.15;

    // banners hanging on the wall above the stage
    let c1 = pick_wall_column(((hx - 1.5 * t) / t).max(1.0) as usize);
    let c2 = pick_wall_column(c1 + 2);
    spawn_tile(
        p,
        d,
        "banner_red",
        Vec2::new(c1 as f32 * t, t),
        t,
        Color::WHITE,
        false,
        0.0,
    );
    spawn_tile(
        p,
        d,
        "banner_skull",
        Vec2::new(c2 as f32 * t, t),
        t,
        Color::WHITE,
        false,
        0.0,
    );

    // pillars with braziers
    for (i, &x) in [st.x - 0.2 * t, st.x + st.w - 0.8 * t].iter().enumerate() {
        spawn_tile(p, d, "pillar_top", Vec2::new(x, t), t, dim, false, 0.0);
        spawn_tile(
            p,
            d,
            "pillar_bottom",
            Vec2::new(x, 2.0 * t),
            t,
            dim,
            false,
            0.0,
        );
        spawn_tile(
            p,
            d,
            "brazier",
            Vec2::new(x, 3.0 * t),
            t,
            Color::WHITE,
            true,
            i as f32 * 0.4,
        );
        spawn_glow(
            p,
            Vec2::new(x + 0.5 * t, 3.4 * t),
            2.6 * t,
            [1.0, 0.5, 0.12],
            0.07,
            10.0 + i as f32 * 3.0,
        );
        let smoke = Color::srgba(0.8, 0.75, 0.85, 0.3);
        spawn_fx(
            p,
            a,
            "smoke_puff",
            "puff",
            Vec2::new(x, 2.4 * t),
            t,
            smoke,
            i as f32 * 0.5,
            (),
        );
    }

    // ritual circle under the hero
    let circle = Color::srgba(0.85, 0.65, 1.0, 0.95);
    for r in 0..2 {
        for c in 0..2 {
            let pos = Vec2::new(hx - t + c as f32 * t, cyc - t + r as f32 * t);
            spawn_tile(
                p,
                d,
                &format!("ritual_circle_{r}{c}"),
                pos,
                t,
                circle,
                false,
                0.0,
            );
        }
    }
    spawn_glow(
        p,
        Vec2::new(hx, cyc),
        2.8 * t,
        [0.55, 0.25, 0.95],
        0.06,
        3.0,
    );
    let aura = Color::srgba(0.75, 0.55, 1.0, 0.55);
    spawn_fx(
        p,
        a,
        "magic_aura",
        "loop",
        Vec2::new(hx - t, cyc - 1.6 * t),
        2.0 * t,
        aura,
        0.0,
        (),
    );

    // candles on the circle
    for (i, dx) in [-1.5_f32, 0.6].iter().enumerate() {
        let pos = Vec2::new(hx + dx * t, cyc - 0.2 * t);
        spawn_tile(p, d, "candles", pos, t, Color::WHITE, true, i as f32 * 0.3);
        spawn_glow(
            p,
            pos + Vec2::splat(0.5 * t),
            1.1 * t,
            [1.0, 0.72, 0.3],
            0.07,
            20.0 + i as f32 * 2.0,
        );
    }

    creatures(p, a, m, st, hx, cyc);
    loot(p, a, m, st, hx, cyc);
}
