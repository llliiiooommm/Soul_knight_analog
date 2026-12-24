//! Menu background: a dark dungeon hall assembled from the dungeon tile sheet
//! (walls, floor, decals, animated torches) with warm flickering light.

use super::menu_atmo::atmosphere;
use super::menu_fx::*;
use super::menu_props::*;
use super::menu_stage::stage;
use crate::assets::GameAssets;
use bevy::prelude::*;

/// Free rectangle on the right where the hero stage is drawn.
#[derive(Clone, Copy)]
pub struct Stage {
    pub x: f32,
    pub w: f32,
    pub y0: f32,
}

pub fn build_scene(commands: &mut Commands, root: Entity, a: &GameAssets, m: Metrics, st: Stage) {
    commands.entity(root).with_children(|p| {
        hall(p, a, m);
        torches(p, a, m);
        stage(p, a, m, st);
        atmosphere(p, m);
    });
}

pub fn secondary_hall(commands: &mut Commands, root: Entity, a: &GameAssets) {
    // Overscan the supported presets; the screen root clips the decorative layer.
    let m = Metrics {
        h: 1080.0,
        ..Metrics::new(1920.0, 720.0)
    };
    commands.entity(root).with_children(|p| {
        hall(p, a, m);
        torches(p, a, m);
        p.spawn((
            abs(0.0, 0.0, m.w, m.h),
            BackgroundColor(Color::srgba(0.035, 0.02, 0.055, 0.64)),
        ));
    });
}

/// 0 = window, 1 = arch, 2..=3 = alternate brick, otherwise plain wall
pub fn wall_kind(c: usize) -> u32 {
    hash(c, 0) % 11
}

fn hall(p: &mut ChildSpawnerCommands, a: &GameAssets, m: Metrics) {
    let d = &a.dungeon;
    let t = m.t;
    let cols = (m.w / t).ceil() as usize + 1;
    let rows = (m.h / t).ceil() as usize + 1;
    let wall = Color::srgb(0.6, 0.56, 0.72);
    let floor = Color::srgb(0.5, 0.46, 0.62);

    for c in 0..cols {
        let st = if hash(c, 7).is_multiple_of(5) {
            "wall_mossy"
        } else {
            "wall_dungeon"
        };
        let (top, face) = match wall_kind(c) {
            0 => (format!("{st}_window_top"), format!("{st}_window")),
            1 => (format!("{st}_arch_top"), format!("{st}_arch")),
            2 | 3 => (format!("{st}_upper_b"), format!("{st}_b")),
            _ => (format!("{st}_upper"), st.to_string()),
        };
        let x = c as f32 * t;
        spawn_tile(p, d, &top, Vec2::new(x, 0.0), t, wall, false, 0.0);
        spawn_tile(p, d, &face, Vec2::new(x, t), t, wall, false, 0.0);
    }

    for r in 2..rows {
        for c in 0..cols {
            let name = match hash(c, r) % 12 {
                0..=6 => "floor_dungeon_0",
                7 | 8 => "floor_dungeon_1",
                9 => "floor_dungeon_2",
                _ => "floor_dungeon_3",
            };
            let pos = Vec2::new(c as f32 * t, r as f32 * t);
            spawn_tile(p, d, name, pos, t, floor, false, 0.0);
            if hash(c, r + 99).is_multiple_of(9) {
                let decal = [
                    "floor_cracks",
                    "moss_patch",
                    "dried_stain",
                    "puddle",
                    "rubble_small",
                ][hash(r, c) as usize % 5];
                spawn_tile(
                    p,
                    d,
                    decal,
                    pos,
                    t,
                    Color::srgba(0.7, 0.66, 0.8, 0.8),
                    false,
                    0.0,
                );
            }
        }
    }

    // cobwebs in the wall corners
    let web = Color::srgba(0.8, 0.78, 0.9, 0.55);
    spawn_tile(p, d, "cobweb_tl", Vec2::new(0.0, 0.0), t, web, false, 0.0);
    spawn_tile(
        p,
        d,
        "cobweb_tr",
        Vec2::new(m.w - t, 0.0),
        t,
        web,
        false,
        0.0,
    );

    // soft shadow the wall casts on the floor
    for (h, alpha) in [(0.45, 0.3), (0.25, 0.25)] {
        p.spawn((
            abs(0.0, 2.0 * t, m.w, t * h),
            BackgroundColor(Color::srgba(0.01, 0.0, 0.03, alpha)),
        ));
    }
}

fn torches(p: &mut ChildSpawnerCommands, a: &GameAssets, m: Metrics) {
    let t = m.t;
    let cols = (m.w / t).ceil() as usize + 1;
    for c in (2..cols).step_by(5) {
        if wall_kind(c) <= 1 {
            continue;
        }
        let x = c as f32 * t;
        spawn_tile(
            p,
            &a.dungeon,
            "wall_torch",
            Vec2::new(x, t),
            t,
            Color::WHITE,
            true,
            c as f32 * 0.37,
        );
        spawn_glow(
            p,
            Vec2::new(x + t * 0.5, t * 1.35),
            t * 1.5,
            [1.0, 0.52, 0.14],
            0.05,
            c as f32,
        );
    }
}
