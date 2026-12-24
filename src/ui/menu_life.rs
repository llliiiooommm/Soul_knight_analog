//! Living part of the hero stage: the knight shooting a skeleton, flying and
//! crawling monsters, and the loot lying around.

use super::menu_fx::*;
use super::menu_props::*;
use super::menu_scene::Stage;
use crate::assets::GameAssets;
use bevy::prelude::*;

pub fn creatures(
    p: &mut ChildSpawnerCommands,
    a: &GameAssets,
    m: Metrics,
    st: Stage,
    hx: f32,
    cyc: f32,
) {
    let t = m.t;
    let hero = 2.0 * t;
    let white = Color::WHITE;

    // knight with a gun, shooting at the skeleton
    let hero_pos = Vec2::new(hx - t, cyc - 1.6 * t);
    spawn_creature(
        p,
        a,
        "knight",
        "idle_right",
        None,
        hero_pos,
        hero,
        white,
        None,
    );
    // WEAPONS[0] uses gun crop 7 (13x9 px), drawn at 2k screen px per source px
    // The menu gun is a separate decorative sprite; keep gameplay weapon scale
    // untouched and make this prop sit naturally in the knight's hands.
    let px = 1.1 * m.k as f32;
    let (gw, gh) = (13.0 * px, 9.0 * px);
    let gun_pos = Vec2::new(hero_pos.x + hero * 0.55, hero_pos.y + hero * 0.5);
    p.spawn((abs(gun_pos.x, gun_pos.y, gw, gh), ImageNode::new(a.gun(7))));
    let muzzle = Vec2::new(gun_pos.x + gw, gun_pos.y + gh * 0.4);

    let target = Vec2::new(st.x + st.w - 2.2 * t, cyc - 1.5 * t);
    spawn_creature(
        p,
        a,
        "skeleton",
        "idle_left",
        None,
        target,
        hero,
        white,
        None,
    );
    let aim = Vec2::new(target.x + 0.35 * t, muzzle.y);
    let (from, to) = (muzzle - Vec2::splat(t * 0.5), aim - Vec2::splat(t * 0.5));
    for (i, phase) in [0.0_f32, 0.5].iter().enumerate() {
        let shot = Shot {
            from,
            to,
            speed: 0.8,
            phase: *phase,
        };
        spawn_fx(
            p,
            a,
            "fireball",
            "fly_right",
            from,
            t,
            white,
            i as f32 * 0.1,
            shot,
        );
    }
    let spark = Color::srgba(1.0, 0.9, 0.6, 0.9);
    spawn_fx(p, a, "hit_spark", "burst", to, t, spark, 0.0, ());

    // flying and crawling creatures
    let ghost = Color::srgba(1.0, 1.0, 1.0, 0.7);
    let pos = Vec2::new(st.x + st.w * 0.5, st.y0 + 0.5 * t);
    let walk = Some((Vec2::new(1.3 * t, 0.3 * t), 0.6, 0.0));
    spawn_creature(
        p,
        a,
        "ghost",
        "idle_right",
        Some(("move_left", "move_right")),
        pos,
        t,
        ghost,
        walk,
    );
    let pos = Vec2::new(st.x + st.w * 0.12, st.y0 + 0.9 * t);
    let walk = Some((Vec2::new(1.1 * t, 0.4 * t), 0.9, 1.0));
    spawn_creature(p, a, "bat", "move", None, pos, t, white, walk);
    let pos = Vec2::new(st.x + st.w * 0.58, cyc + 0.9 * t);
    let walk = Some((Vec2::new(0.6 * t, 0.08 * t), 0.7, 2.0));
    spawn_creature(p, a, "slime", "move", None, pos, t, white, walk);
}

pub fn loot(
    p: &mut ChildSpawnerCommands,
    a: &GameAssets,
    m: Metrics,
    st: Stage,
    hx: f32,
    cyc: f32,
) {
    let t = m.t;
    let d = &a.dungeon;
    let dim = Color::srgb(0.82, 0.78, 0.95);
    let w = Color::WHITE;

    let chest = Vec2::new(st.x + st.w * 0.06, cyc + 0.9 * t);
    spawn_tile(p, d, "chest_gold", chest, t, w, false, 0.0);
    spawn_fx(
        p,
        a,
        "pickup_sparkle",
        "loop",
        chest - Vec2::new(0.0, 0.7 * t),
        t,
        w,
        0.0,
        (),
    );
    spawn_tile(
        p,
        d,
        "coins",
        chest + Vec2::new(t, 0.2 * t),
        t,
        w,
        false,
        0.0,
    );
    spawn_fx(
        p,
        a,
        "coin_glint",
        "loop",
        chest + Vec2::new(t, -0.3 * t),
        t,
        w,
        0.4,
        (),
    );
    spawn_tile(
        p,
        d,
        "skull_pile",
        Vec2::new(hx - 2.2 * t, cyc + t),
        t,
        dim,
        false,
        0.0,
    );
    spawn_tile(
        p,
        d,
        "bones_scatter",
        Vec2::new(st.x + st.w * 0.38, cyc + 1.2 * t),
        t,
        dim,
        false,
        0.0,
    );
    spawn_tile(
        p,
        d,
        "barrel",
        Vec2::new(st.x + st.w - 1.3 * t, cyc + 1.1 * t),
        t,
        dim,
        false,
        0.0,
    );
    spawn_tile(
        p,
        d,
        "crate",
        Vec2::new(st.x + st.w - 2.3 * t, cyc + 1.3 * t),
        t,
        dim,
        false,
        0.0,
    );
}
