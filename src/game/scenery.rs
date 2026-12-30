//! The look of a floor: thick rock walls with tall faces, varied floors,
//! shadows, lamps, wall decor, forest canopy and drifting dust.

use crate::assets::{GameAssets, TileSheet};
use crate::config::*;
use crate::game::dungeon::{self, Cell, Layout, Room, RoomKind};
use crate::game::floor::{TileAnim, BIOMES};
use crate::game::player::Player;
use crate::states::{FloorEntity, RunEntity};
use bevy::prelude::*;
use rand::rngs::StdRng;
use rand::Rng;

/// how far the rock / canopy extends past the map
const MARGIN: i32 = 12;
const Z_SHADOW: f32 = 0.3;
const Z_CAP: f32 = 1.1;
const Z_GLOW: f32 = 1.6;

#[derive(Component)]
pub struct Glow {
    pub rgb: [f32; 3],
    pub alpha: f32,
    pub phase: f32,
    pub flicker: f32,
}

#[derive(Component)]
pub struct PlayerGlow;

#[derive(Component)]
pub struct Mote {
    pub vel: Vec2,
    pub t: f32,
}

fn tile(
    commands: &mut Commands,
    sheet: &TileSheet,
    name: &str,
    pos: Vec2,
    z: f32,
    color: Color,
) -> Entity {
    commands
        .spawn((
            Sprite {
                image: sheet.image.clone(),
                texture_atlas: Some(TextureAtlas {
                    layout: sheet.layout.clone(),
                    index: sheet.id(name),
                }),
                color,
                ..default()
            },
            Transform::from_xyz(pos.x, pos.y, z),
            RunEntity,
            FloorEntity,
        ))
        .id()
}

fn image(commands: &mut Commands, image: Handle<Image>, pos: Vec2, z: f32, flip_x: bool) {
    commands.spawn((
        Sprite {
            image,
            flip_x,
            ..default()
        },
        Transform::from_xyz(pos.x, pos.y, z),
        RunEntity,
        FloorEntity,
    ));
}

/// soft coloured light; `flicker` makes flames breathe
pub fn spawn_glow(
    commands: &mut Commands,
    assets: &GameAssets,
    pos: Vec2,
    size: f32,
    rgb: [f32; 3],
    alpha: f32,
    flicker: f32,
) -> Entity {
    commands
        .spawn((
            Sprite {
                image: assets.glow.clone(),
                custom_size: Some(Vec2::splat(size)),
                color: Color::srgba(rgb[0], rgb[1], rgb[2], alpha),
                ..default()
            },
            Transform::from_xyz(pos.x, pos.y, Z_GLOW),
            Glow {
                rgb,
                alpha,
                phase: pos.x * 0.13 + pos.y * 0.07,
                flicker,
            },
            RunEntity,
            FloorEntity,
        ))
        .id()
}

fn gray(f: f32) -> Color {
    Color::srgb(f, f, f)
}

fn hash(i: i32, j: i32) -> f32 {
    let n = i.wrapping_mul(374_761_393) ^ j.wrapping_mul(668_265_263);
    let n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) as u32 % 1000) as f32 / 1000.0
}

/// smooth value noise on a 4-tile lattice
fn noise(x: i32, y: i32) -> f32 {
    let (fx, fy) = (x as f32 / 4.0, y as f32 / 4.0);
    let (i, j) = (fx.floor() as i32, fy.floor() as i32);
    let (u, v) = (fx - i as f32, fy - j as f32);
    let a = hash(i, j) * (1.0 - u) + hash(i + 1, j) * u;
    let b = hash(i, j + 1) * (1.0 - u) + hash(i + 1, j + 1) * u;
    a * (1.0 - v) + b * v
}

/// brightness by distance from the walkable floor
fn shade(d: u8) -> Option<f32> {
    match d {
        0 | 1 => Some(1.0),
        2 => Some(0.74),
        3 => Some(0.52),
        4 => Some(0.34),
        _ => None,
    }
}

fn in_room(room: &Room, x: i32, y: i32) -> bool {
    let (x0, y0, x1, y1) = dungeon::room_rect(room);
    x >= x0 && x <= x1 && y >= y0 && y <= y1
}

pub fn paint(
    commands: &mut Commands,
    assets: &GameAssets,
    cells: &[Cell],
    layout: &Layout,
    biome_idx: usize,
    rng: &mut StdRng,
) {
    let biome = &BIOMES[biome_idx];
    let (w, h) = (layout.w, layout.h);
    let at = |x: i32, y: i32| {
        if x >= 0 && y >= 0 && x < w && y < h {
            cells[(y * w + x) as usize]
        } else {
            Cell::Void
        }
    };
    let floor = |x: i32, y: i32| matches!(at(x, y), Cell::Floor | Cell::CorrFloor | Cell::Door(_));
    let face = |x: i32, y: i32| !floor(x, y) && floor(x, y + 1);
    let upper = |x: i32, y: i32| !floor(x, y) && !floor(x, y + 1) && face(x, y + 1);
    // catacombs and crypt have built walls with faces
    let stone = biome_idx == 0 || biome_idx == 2;
    let solid = |x: i32, y: i32| !floor(x, y) && !(stone && (face(x, y) || upper(x, y)));

    // distance of every cell from the floor, for depth shading
    let lo = -MARGIN - 1;
    let dw = w + 2 * MARGIN + 3;
    let dh = h + 2 * MARGIN + 3;
    let index = |x: i32, y: i32| ((y - lo) * dw + (x - lo)) as usize;
    let mut dist = vec![9u8; (dw * dh) as usize];
    let mut frontier = vec![];
    for y in 0..h {
        for x in 0..w {
            if floor(x, y) {
                dist[index(x, y)] = 0;
                frontier.push((x, y));
            }
        }
    }
    for d in 1..=5u8 {
        let mut next = vec![];
        for (x, y) in frontier {
            for dx in -1..=1 {
                for dy in -1..=1 {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < lo || ny < lo || nx >= lo + dw || ny >= lo + dh {
                        continue;
                    }
                    let i = index(nx, ny);
                    if dist[i] > d {
                        dist[i] = d;
                        next.push((nx, ny));
                    }
                }
            }
        }
        frontier = next;
    }
    let dist_at = |x: i32, y: i32| {
        if x < lo || y < lo || x >= lo + dw || y >= lo + dh {
            9
        } else {
            dist[index(x, y)]
        }
    };

    let sheet = if biome.forest {
        &assets.nature
    } else if biome.cave {
        &assets.cave
    } else {
        &assets.dungeon
    };

    // ---- floors and contact shadows ----
    for y in 0..h {
        for x in 0..w {
            if !floor(x, y) {
                continue;
            }
            let pos = dungeon::tile_center(x, y);
            let r = rng.gen_range(0..100);
            let corridor = matches!(at(x, y), Cell::CorrFloor | Cell::Door(_));
            let hall = !corridor
                && layout.rooms.iter().any(|room| {
                    matches!(room.kind, RoomKind::Boss | RoomKind::Treasure) && in_room(room, x, y)
                });
            let name = match biome_idx {
                1 => match r {
                    0..=89 => "cave_floor_0",
                    90..=95 => "cave_floor_1",
                    96..=98 => "cave_floor_2",
                    _ => "cave_floor_3",
                },
                3 => match r {
                    0..=69 => "grass_0",
                    70..=84 => "grass_1",
                    85..=96 => "grass_3",
                    _ => "grass_2",
                },
                _ if corridor => {
                    if r < 12 {
                        "floor_brick_1"
                    } else {
                        "floor_brick_0"
                    }
                }
                _ if hall => {
                    if (x + y) % 2 == 0 {
                        "floor_castle_0"
                    } else {
                        "floor_castle_1"
                    }
                }
                2 => {
                    if r < 90 {
                        "floor_crypt_0"
                    } else {
                        "floor_crypt_1"
                    }
                }
                _ => match r {
                    0..=85 => "floor_dungeon_0",
                    86..=92 => "floor_dungeon_1",
                    93..=97 => "floor_dungeon_3",
                    _ => "floor_dungeon_2",
                },
            };
            let mut tint = 0.86 + 0.2 * noise(x, y);
            if biome_idx == 2 {
                tint *= 0.78;
            }
            let ground = tile(commands, sheet, name, pos, Z_FLOOR, gray(tint));
            // flipping organic ground at random hides the tile repetition
            if biome_idx == 1 || biome_idx == 3 {
                let (fx, fy) = (rng.gen_bool(0.5), rng.gen_bool(0.5));
                commands
                    .entity(ground)
                    .entry::<Sprite>()
                    .and_modify(move |mut s| {
                        s.flip_x = fx;
                        s.flip_y = fy;
                    });
            }
            if !floor(x, y - 1) {
                image(commands, assets.shadow_n.clone(), pos, Z_SHADOW, false);
            }
            if !floor(x - 1, y) {
                image(commands, assets.shadow_w.clone(), pos, Z_SHADOW, false);
            }
            if !floor(x + 1, y) {
                image(commands, assets.shadow_w.clone(), pos, Z_SHADOW, true);
            }
            // cracks, moss and puddles
            if stone && !corridor && !hall && rng.gen_bool(0.015) {
                let decal = ["floor_cracks", "moss_patch", "puddle"][rng.gen_range(0..3)];
                tile(commands, &assets.dungeon, decal, pos, 0.4, Color::WHITE);
            }
        }
    }

    // ---- rock: dual-grid wall caps, offset by half a tile ----
    if biome_idx != 3 {
        let (cap_sheet, prefix, cap_z) = match biome_idx {
            1 => (&assets.cave, "cave_wall_", 0.2),
            2 => (&assets.dungeon, "cap_crypt_", Z_CAP),
            _ => (&assets.dungeon, "cap_dungeon_", Z_CAP),
        };
        let caps: Vec<String> = (1..16).map(|m| format!("{prefix}{m:02}")).collect();
        for y in -MARGIN..=h + MARGIN {
            for x in -MARGIN..=w + MARGIN {
                let corners = [(x - 1, y - 1), (x, y - 1), (x - 1, y), (x, y)];
                let mut mask = 0usize;
                let mut d = 9u8;
                for (bit, &(cx, cy)) in corners.iter().enumerate() {
                    if solid(cx, cy) {
                        mask |= 1 << bit;
                    }
                    d = d.min(dist_at(cx, cy));
                }
                if mask == 0 {
                    continue;
                }
                let Some(mut f) = shade(d) else {
                    continue;
                };
                if biome_idx == 2 {
                    f *= 0.6;
                }
                let pos = dungeon::tile_center(x, y) + Vec2::new(-TILE / 2.0, TILE / 2.0);
                tile(commands, cap_sheet, &caps[mask - 1], pos, cap_z, gray(f));
            }
        }
    }

    // ---- wall faces, windows and torches ----
    if stone {
        let style = if biome_idx == 2 {
            "wall_crypt"
        } else {
            "wall_dungeon"
        };
        let face_tint = if biome_idx == 2 {
            gray(0.75)
        } else {
            Color::WHITE
        };
        let torch_frames = vec![
            assets.dungeon.id("wall_torch"),
            assets.dungeon.id("wall_torch_f1"),
            assets.dungeon.id("wall_torch_f2"),
        ];
        for y in 0..h {
            for x in 0..w {
                if !face(x, y) {
                    continue;
                }
                let k = hash(x, y);
                let (lower, top) = if x % 6 == 3 {
                    ("_window", "_window_top")
                } else if x % 17 == 8 {
                    ("_arch", "_arch_top")
                } else if k < 0.1 {
                    ("_b", "_upper_b")
                } else {
                    ("", "_upper")
                };
                let pos = dungeon::tile_center(x, y);
                let name = format!("{style}{lower}");
                tile(commands, &assets.dungeon, &name, pos, Z_WALL, face_tint);
                if upper(x, y - 1) {
                    let name = format!("{style}{top}");
                    let up = dungeon::tile_center(x, y - 1);
                    tile(commands, &assets.dungeon, &name, up, Z_WALL, face_tint);
                }
                if biome.torch && x % 6 == 0 && biome_idx == 0 {
                    let e = tile(
                        commands,
                        &assets.dungeon,
                        "wall_torch",
                        pos,
                        Z_WALL + 0.05,
                        Color::WHITE,
                    );
                    commands.entity(e).insert(TileAnim {
                        frames: torch_frames.clone(),
                        fps: 7.0,
                        t: hash(x, y + 1),
                    });
                    let lamp = pos + Vec2::new(0.0, -10.0);
                    spawn_glow(commands, assets, lamp, 96.0, [1.0, 0.55, 0.2], 0.28, 0.18);
                }
                // ghost fire lights the crypt
                if biome_idx == 2 && x % 8 == 4 {
                    let e = tile(
                        commands,
                        &assets.dungeon,
                        "brazier_ghost",
                        pos,
                        Z_WALL + 0.2,
                        Color::WHITE,
                    );
                    commands.entity(e).insert(TileAnim {
                        frames: vec![
                            assets.dungeon.id("brazier_ghost"),
                            assets.dungeon.id("brazier_ghost_f1"),
                            assets.dungeon.id("brazier_ghost_f2"),
                        ],
                        fps: 6.0,
                        t: hash(x, y + 1),
                    });
                    spawn_glow(commands, assets, pos, 100.0, [0.35, 0.75, 1.0], 0.2, 0.15);
                }
            }
        }
    }

    // ---- per-room dressing ----
    if stone {
        for room in &layout.rooms {
            let (x0, y0, x1, y1) = dungeon::room_rect(room);
            let (cx, cy) = ((x0 + x1) / 2, (y0 + y1) / 2);
            let rug = match room.kind {
                RoomKind::Boss => Some((cx - 2, y0 + 1, cx + 2, y1 - 1)),
                RoomKind::Treasure => Some((cx - 3, cy - 2, cx + 3, cy + 2)),
                _ => None,
            };
            if let Some((rx0, ry0, rx1, ry1)) = rug {
                for y in ry0..=ry1 {
                    for x in rx0..=rx1 {
                        let row = if y == ry0 {
                            0
                        } else if y == ry1 {
                            2
                        } else {
                            1
                        };
                        let col = if x == rx0 {
                            0
                        } else if x == rx1 {
                            2
                        } else {
                            1
                        };
                        let name = format!("carpet_royal_{row}{col}");
                        let pos = dungeon::tile_center(x, y);
                        tile(commands, &assets.dungeon, &name, pos, 0.35, gray(0.95));
                    }
                }
            }
            if room.kind == RoomKind::Altar {
                for (dx, dy, name) in [
                    (0, 0, "ritual_circle_00"),
                    (1, 0, "ritual_circle_01"),
                    (0, 1, "ritual_circle_10"),
                    (1, 1, "ritual_circle_11"),
                ] {
                    let pos = dungeon::tile_center(cx + dx, cy + dy);
                    tile(commands, &assets.dungeon, name, pos, 0.35, Color::WHITE);
                }
            }
            if room.kind == RoomKind::Boss {
                continue;
            }
            // barrels, statues and coffins standing against the north wall
            for _ in 0..rng.gen_range(2..=4) {
                let x = rng.gen_range(x0..=x1);
                if x % 6 == 0 || floor(x, y0 - 1) || (biome_idx == 2 && x % 8 == 4) {
                    continue;
                }
                let base = dungeon::tile_center(x, y0 - 1) + Vec2::new(0.0, -2.0);
                let pick = if biome_idx == 2 {
                    ["sarcophagus", "coffin", "skull_pile", "urn_tall"][rng.gen_range(0..4)]
                } else {
                    [
                        "barrel",
                        "crate",
                        "urn",
                        "urn_tall",
                        "barrel_broken",
                        "statue_knight",
                        "statue_gargoyle",
                        "pillar",
                    ][rng.gen_range(0..8)]
                };
                if matches!(pick, "sarcophagus" | "coffin" | "statue_knight" | "pillar") {
                    let bottom = format!("{pick}_bottom");
                    let top = format!("{pick}_top");
                    tile(
                        commands,
                        &assets.dungeon,
                        &bottom,
                        base,
                        Z_WALL + 0.2,
                        Color::WHITE,
                    );
                    tile(
                        commands,
                        &assets.dungeon,
                        &top,
                        base + Vec2::new(0.0, TILE),
                        Z_WALL + 0.2,
                        Color::WHITE,
                    );
                } else {
                    tile(
                        commands,
                        &assets.dungeon,
                        pick,
                        base,
                        Z_WALL + 0.2,
                        Color::WHITE,
                    );
                }
            }
        }
    }

    // ---- glowing crystals and mushrooms in the caves ----
    if biome_idx == 1 {
        for y in -1..=h {
            for x in -1..=w {
                if floor(x, y) || dist_at(x, y) != 1 || !rng.gen_bool(0.12) {
                    continue;
                }
                let pos = dungeon::tile_center(x, y);
                let roll = rng.gen_range(0..3);
                if roll == 0 {
                    let e = tile(
                        commands,
                        &assets.cave,
                        "crystal_glow_0",
                        pos,
                        Z_WALL + 0.2,
                        Color::WHITE,
                    );
                    commands.entity(e).insert(TileAnim {
                        frames: (0..4)
                            .map(|i| assets.cave.id(&format!("crystal_glow_{i}")))
                            .collect(),
                        fps: 5.0,
                        t: hash(x, y),
                    });
                    spawn_glow(commands, assets, pos, 70.0, [0.3, 0.6, 1.0], 0.22, 0.1);
                } else if roll == 1 {
                    let name = if hash(x, y) < 0.5 {
                        "cave_mushrooms_0"
                    } else {
                        "cave_mushrooms_1"
                    };
                    tile(
                        commands,
                        &assets.cave,
                        name,
                        pos,
                        Z_WALL + 0.2,
                        Color::WHITE,
                    );
                    spawn_glow(commands, assets, pos, 48.0, [0.4, 1.0, 0.8], 0.16, 0.05);
                } else {
                    let name = if hash(x, y) < 0.5 {
                        "stalagmite_0"
                    } else {
                        "stalagmite_1"
                    };
                    tile(commands, &assets.cave, name, pos, Z_WALL + 0.2, gray(0.9));
                }
            }
        }
    }

    // ---- forest: canopy walls with ponds ----
    if biome.forest {
        let pond = |x: i32, y: i32| {
            let d = dist_at(x, y);
            !floor(x, y) && (2..=4).contains(&d) && noise(x + 31, y + 17) > 0.72
        };
        for y in -MARGIN..h + MARGIN {
            for x in -MARGIN..w + MARGIN {
                if floor(x, y) {
                    continue;
                }
                let d = dist_at(x, y);
                let Some(f) = shade(d) else {
                    continue;
                };
                let pos = dungeon::tile_center(x, y);
                tile(
                    commands,
                    &assets.nature,
                    "grass_0",
                    pos,
                    Z_FLOOR,
                    gray(f * 0.8),
                );
                if pond(x, y) {
                    continue;
                }
                let k = hash(x, y);
                // whole-pixel jitter keeps the art crisp
                let jitter = Vec2::new(
                    ((hash(x + 7, y) * 5.0) as i32 - 2) as f32,
                    ((hash(x, y + 7) * 3.0) as i32 - 1) as f32,
                );
                // lower rows stand in front
                let z = Z_WALL + (y + MARGIN) as f32 * 0.001;
                if d <= 1 {
                    let name = if k < 0.4 {
                        "bush_0"
                    } else if k < 0.7 {
                        "bush_1"
                    } else if k < 0.92 {
                        "tree_small"
                    } else {
                        "rock_medium"
                    };
                    tile(commands, &assets.nature, name, pos + jitter, z, gray(f));
                } else if k < 0.55 {
                    let at_pos = pos + jitter;
                    tile(commands, &assets.nature, "pine_10", at_pos, z, gray(f));
                    let tip = at_pos + Vec2::new(0.0, TILE);
                    tile(
                        commands,
                        &assets.nature,
                        "pine_00",
                        tip,
                        z + 0.0005,
                        gray(f),
                    );
                } else {
                    let name = if k < 0.8 { "tree_small" } else { "bush_0" };
                    tile(commands, &assets.nature, name, pos + jitter, z, gray(f));
                }
            }
        }
        let water: Vec<String> = (1..16).map(|m| format!("water_grass_{m:02}")).collect();
        for y in -MARGIN..=h + MARGIN {
            for x in -MARGIN..=w + MARGIN {
                let corners = [(x - 1, y - 1), (x, y - 1), (x - 1, y), (x, y)];
                let mut mask = 0usize;
                let mut d = 9u8;
                for (bit, &(cx, cy)) in corners.iter().enumerate() {
                    if pond(cx, cy) {
                        mask |= 1 << bit;
                    }
                    d = d.min(dist_at(cx, cy));
                }
                if mask == 0 {
                    continue;
                }
                let pos = dungeon::tile_center(x, y) + Vec2::new(-TILE / 2.0, TILE / 2.0);
                let f = shade(d).unwrap_or(0.34);
                tile(
                    commands,
                    &assets.nature,
                    &water[mask - 1],
                    pos,
                    0.2,
                    gray(f),
                );
            }
        }
    }

    // ---- the hero's lantern and floating dust ----
    let (x0, y0, x1, y1) = dungeon::room_rect(&layout.rooms[layout.start]);
    let start = dungeon::tile_center((x0 + x1) / 2, (y0 + y1) / 2);
    let lantern = spawn_glow(commands, assets, start, 170.0, [1.0, 0.85, 0.6], 0.08, 0.04);
    commands.entity(lantern).insert(PlayerGlow);
    let mote_color = if biome.forest {
        Color::srgba(0.8, 1.0, 0.5, 0.45)
    } else {
        Color::srgba(1.0, 0.9, 0.75, 0.22)
    };
    for _ in 0..55 {
        let offset = Vec2::new(rng.gen_range(-260.0..260.0), rng.gen_range(-160.0..160.0));
        commands.spawn((
            Sprite::from_color(mote_color, Vec2::splat(1.0)),
            Transform::from_xyz(start.x + offset.x, start.y + offset.y, Z_FX - 0.3),
            Mote {
                vel: Vec2::new(rng.gen_range(-3.0..3.0), rng.gen_range(1.0..6.0)),
                t: rng.gen_range(0.0..6.0),
            },
            RunEntity,
            FloorEntity,
        ));
    }

    let clear = match biome_idx {
        1 => Color::srgb(0.055, 0.045, 0.055),
        2 => Color::srgb(0.07, 0.072, 0.09),
        3 => Color::srgb(0.035, 0.08, 0.055),
        _ => Color::srgb(0.06, 0.065, 0.085),
    };
    commands.insert_resource(ClearColor(clear));
}

pub fn flicker(time: Res<Time>, mut q: Query<(&Glow, &mut Sprite)>) {
    let t = time.elapsed_secs();
    for (g, mut sprite) in &mut q {
        let wobble = (t * 7.0 + g.phase).sin() * 0.6 + (t * 13.0 + g.phase * 2.0).sin() * 0.4;
        let alpha = (g.alpha * (1.0 + wobble * g.flicker)).clamp(0.0, 1.0);
        sprite.color = Color::srgba(g.rgb[0], g.rgb[1], g.rgb[2], alpha);
    }
}

pub fn follow_lantern(
    player_q: Query<&Transform, (With<Player>, Without<PlayerGlow>)>,
    mut glows: Query<&mut Transform, With<PlayerGlow>>,
) {
    let Ok(player) = player_q.single() else {
        return;
    };
    for mut tf in &mut glows {
        tf.translation.x = player.translation.x;
        tf.translation.y = player.translation.y;
    }
}

pub fn motes(
    time: Res<Time>,
    cams: Query<&Transform, (With<Camera2d>, Without<Mote>)>,
    mut q: Query<(&mut Mote, &mut Transform), Without<Camera2d>>,
) {
    let Ok(cam) = cams.single() else {
        return;
    };
    let dt = time.delta_secs();
    for (mut m, mut tf) in &mut q {
        m.t += dt;
        tf.translation.x += (m.vel.x + (m.t * 1.3).sin() * 3.0) * dt;
        tf.translation.y += m.vel.y * dt;
        let rel = tf.translation.truncate() - cam.translation.truncate();
        if rel.x.abs() > 260.0 {
            tf.translation.x -= rel.x.signum() * 520.0;
        }
        if rel.y.abs() > 160.0 {
            tf.translation.y -= rel.y.signum() * 320.0;
        }
    }
}
