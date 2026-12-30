//! Floor runtime: collision grid, tile/door rendering, room activation,
//! door open/close logic, traps and clear detection.

use crate::assets::GameAssets;
use crate::audio::SfxEvent;
use crate::config::*;
use crate::game::dungeon::{self, Cell, Layout, RoomKind, RoomTracker};
use crate::game::elites::{self, EliteKind};
use crate::game::extras::Altar;
use crate::game::progression::RunStats;
use crate::game::{bosses, enemies, pickups, DamagePlayerEvent, EnemyDiedEvent};
use crate::states::{FloorEntity, RunEntity};
use bevy::prelude::*;
use rand::rngs::StdRng;
use rand::Rng;
use std::collections::{HashMap, HashSet};

#[derive(Resource)]
pub struct FloorGrid {
    pub w: i32,
    pub h: i32,
    pub solid: Vec<bool>,
}

impl FloorGrid {
    pub fn new(cells: &[Cell], w: i32, h: i32) -> Self {
        Self {
            w,
            h,
            solid: cells.iter().map(|&c| dungeon::base_solid(c)).collect(),
        }
    }
    pub fn idx(&self, x: i32, y: i32) -> Option<usize> {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            Some((y * self.w + x) as usize)
        } else {
            None
        }
    }
    pub fn is_solid(&self, x: i32, y: i32) -> bool {
        self.idx(x, y).map(|i| self.solid[i]).unwrap_or(true)
    }
    pub fn set_solid(&mut self, x: i32, y: i32, v: bool) {
        if let Some(i) = self.idx(x, y) {
            self.solid[i] = v;
        }
    }
    pub fn solid_at_world(&self, p: Vec2) -> bool {
        let (x, y) = dungeon::world_to_tile(p);
        self.is_solid(x, y)
    }
    pub fn box_blocked(&self, x: f32, y: f32, half: f32) -> bool {
        for (cx, cy) in [
            (x - half, y - half),
            (x + half, y - half),
            (x - half, y + half),
            (x + half, y + half),
        ] {
            if self.solid_at_world(Vec2::new(cx, cy)) {
                return true;
            }
        }
        false
    }
}

/// Axis-separated sliding movement with substeps (no tunneling on dash).
pub fn slide_move(grid: &FloorGrid, pos: Vec2, delta: Vec2, half: f32) -> Vec2 {
    let mut p = pos;
    let steps = ((delta.x.abs().max(delta.y.abs()) / 6.0).ceil() as i32).max(1);
    let d = delta / steps as f32;
    for _ in 0..steps {
        let nx = p.x + d.x;
        if !grid.box_blocked(nx, p.y, half) {
            p.x = nx;
        } else if d.x > 0.0 {
            let edge = ((nx + half) / TILE).floor() * TILE - half - 0.01;
            p.x = p.x.max(edge.min(nx));
        } else if d.x < 0.0 {
            let edge = (((nx - half) / TILE).floor() + 1.0) * TILE + half + 0.01;
            p.x = p.x.min(edge.max(nx));
        }
        let ny = p.y + d.y;
        if !grid.box_blocked(p.x, ny, half) {
            p.y = ny;
        } else if d.y > 0.0 {
            let edge = ((ny + half) / TILE).floor() * TILE - half - 0.01;
            p.y = p.y.max(edge.min(ny));
        } else if d.y < 0.0 {
            let edge = (((ny - half) / TILE).floor() + 1.0) * TILE + half + 0.01;
            p.y = p.y.min(edge.max(ny));
        }
    }
    p
}

#[derive(Resource)]
pub struct FloorState {
    pub layout: Layout,
    pub tracker: RoomTracker,
    pub doors_open: Vec<bool>,
    pub active_room: Option<usize>,
    pub pending_close: Option<usize>,
    pub chest_counter: usize,
    pub biome: usize,
    pub visited: HashSet<usize>,
    /// arena rooms: waves still to come
    pub waves: HashMap<usize, u8>,
}

#[derive(Component)]
pub struct DoorTile {
    pub door: usize,
}

#[derive(Component)]
pub struct TileAnim {
    pub frames: Vec<usize>,
    pub fps: f32,
    pub t: f32,
}

#[derive(Component)]
pub struct SpikeTrap {
    pub t: f32,
    pub pos: Vec2,
    /// first animation frame (spikes or fire vent)
    pub base: usize,
    pub frames: usize,
}

pub struct BiomeDef {
    pub name: &'static str,
    pub cave: bool,
    pub floors: &'static [&'static str],
    pub cap_prefix: &'static str,
    pub face_upper: &'static str,
    pub face_lower: &'static str,
    pub torch: bool,
    pub props: &'static [&'static str],
    pub decor: &'static [&'static str],
    pub enemy_pool: &'static [usize],
    pub spikes: bool,
}

pub const BIOMES: [BiomeDef; 3] = [
    BiomeDef {
        name: "Катакомбы",
        cave: false,
        floors: &[
            "floor_dungeon_0",
            "floor_dungeon_1",
            "floor_dungeon_2",
            "floor_dungeon_3",
        ],
        cap_prefix: "cap_dungeon_",
        face_upper: "wall_dungeon_upper",
        face_lower: "wall_dungeon",
        torch: true,
        props: &["barrel", "crate", "urn"],
        decor: &["bones_scatter", "rubble_small", "straw_pile", "skull"],
        enemy_pool: &[0, 1, 2, 3],
        spikes: true,
    },
    BiomeDef {
        name: "Пещеры",
        cave: true,
        floors: &[
            "cave_floor_0",
            "cave_floor_1",
            "cave_floor_2",
            "cave_floor_3",
        ],
        cap_prefix: "cave_wall_",
        face_upper: "",
        face_lower: "",
        torch: false,
        props: &["stalagmite_0", "stalagmite_1", "crystal_glow_0", "ore_iron"],
        decor: &["cave_mushrooms_0", "cave_mushrooms_1", "bones_pile"],
        enemy_pool: &[6, 7, 8, 5, 2],
        spikes: false,
    },
    BiomeDef {
        name: "Крипта",
        cave: false,
        floors: &["floor_crypt_0", "floor_crypt_1"],
        cap_prefix: "cap_crypt_",
        face_upper: "wall_crypt_upper",
        face_lower: "wall_crypt",
        torch: true,
        props: &["tombstone", "skull_pile", "urn_tall"],
        decor: &["bones_scatter", "ribcage", "skull", "rubble_small"],
        enemy_pool: &[4, 3, 1, 9],
        spikes: true,
    },
];

/// five acts of three floors; a boss guards the last floor of each act
pub fn biome_for(floor: u8) -> usize {
    [0, 1, 2, 1, 2][((floor / 3) as usize).min(4)]
}

pub fn is_boss_floor(floor: u8) -> bool {
    floor % 3 == 2
}

/// champion that guards the portal on floors without a boss, per biome
const CHAMPIONS: [usize; 3] = [9, 7, 9];

fn tile_sprite(
    commands: &mut Commands,
    sheet: &crate::assets::TileSheet,
    index: usize,
    tx: i32,
    ty: i32,
    z: f32,
) -> Entity {
    let p = dungeon::tile_center(tx, ty);
    commands
        .spawn((
            Sprite {
                image: sheet.image.clone(),
                texture_atlas: Some(TextureAtlas {
                    layout: sheet.layout.clone(),
                    index,
                }),
                ..default()
            },
            Transform::from_xyz(p.x, p.y, z),
            RunEntity,
            FloorEntity,
        ))
        .id()
}

fn floor_like(c: Cell) -> bool {
    matches!(c, Cell::Floor | Cell::CorrFloor | Cell::Door(_))
}

/// Build the whole floor: tiles, doors, props, traps, chests, enemies.
pub fn build_floor(
    commands: &mut Commands,
    assets: &GameAssets,
    stats: &RunStats,
    cleared: &HashSet<usize>,
    rng: &mut StdRng,
) -> (FloorState, FloorGrid) {
    let seed = stats.seed.wrapping_add(stats.floor as u64 * 7919);
    let layout = dungeon::generate(seed);
    info!(
        "этаж {}: seed={}, комнат={}, босс в комнате {}",
        stats.floor + 1,
        layout.seed,
        layout.rooms.len(),
        layout.boss
    );
    let biome_idx = biome_for(stats.floor);
    let biome = &BIOMES[biome_idx];
    let cells = dungeon::build_cells(&layout);
    let mut grid = FloorGrid::new(&cells, layout.w, layout.h);
    let sheet = if biome.cave {
        &assets.cave
    } else {
        &assets.dungeon
    };
    let at = |x: i32, y: i32| -> Cell {
        if x >= 0 && y >= 0 && x < layout.w && y < layout.h {
            cells[(y * layout.w + x) as usize]
        } else {
            Cell::Wall
        }
    };

    // floors + wall faces / caps
    let torch_frames = vec![
        assets.dungeon.id("wall_torch"),
        assets.dungeon.id("wall_torch_f1"),
        assets.dungeon.id("wall_torch_f2"),
    ];
    for y in 0..layout.h {
        for x in 0..layout.w {
            let c = at(x, y);
            match c {
                Cell::Floor | Cell::CorrFloor | Cell::Door(_) => {
                    let name = biome.floors[rng.gen_range(0..biome.floors.len())];
                    tile_sprite(commands, sheet, sheet.id(name), x, y, Z_FLOOR);
                }
                Cell::Wall => {
                    let below_floor = floor_like(at(x, y + 1));
                    let above_is_face =
                        floor_like(at(x, y + 2)) && matches!(at(x, y + 1), Cell::Wall);
                    if !biome.cave && below_floor {
                        if biome.torch && rng.gen_bool(0.14) {
                            let e = tile_sprite(commands, sheet, torch_frames[0], x, y, Z_WALL);
                            commands.entity(e).insert(TileAnim {
                                frames: torch_frames.clone(),
                                fps: 6.0,
                                t: rng.gen_range(0.0..1.0),
                            });
                        } else {
                            tile_sprite(commands, sheet, sheet.id(biome.face_lower), x, y, Z_WALL);
                        }
                    } else if !biome.cave && above_is_face {
                        tile_sprite(commands, sheet, sheet.id(biome.face_upper), x, y, Z_WALL);
                    } else {
                        let near_floor = [
                            (-1, -1),
                            (0, -1),
                            (1, -1),
                            (-1, 0),
                            (1, 0),
                            (-1, 1),
                            (0, 1),
                            (1, 1),
                        ]
                        .iter()
                        .any(|&(dx, dy)| floor_like(at(x + dx, y + dy)));
                        if !near_floor {
                            continue;
                        }
                        let corner = |dx: i32, dy: i32| {
                            !floor_like(at(x + dx, y + dy))
                                && !floor_like(at(x + dx, y))
                                && !floor_like(at(x, y + dy))
                        };
                        let mut code = 0;
                        if corner(-1, -1) {
                            code |= 1;
                        }
                        if corner(1, -1) {
                            code |= 2;
                        }
                        if corner(-1, 1) {
                            code |= 4;
                        }
                        if corner(1, 1) {
                            code |= 8;
                        }
                        if code == 0 && !biome.cave {
                            code = 15;
                        }
                        let name = format!("{}{code:02}", biome.cap_prefix);
                        tile_sprite(commands, sheet, sheet.id(&name), x, y, Z_WALL);
                    }
                }
                Cell::Void => {}
            }
        }
    }

    // doors (barred gates; boss doors tinted red)
    for d in &layout.doors {
        for &(tx, ty) in &d.tiles {
            let e = tile_sprite(
                commands,
                &assets.dungeon,
                assets.dungeon.id("bars_door_open"),
                tx,
                ty,
                Z_DOOR,
            );
            let mut ec = commands.entity(e);
            ec.insert(DoorTile { door: d.id });
            if d.boss {
                ec.insert(BossDoorTint);
            }
        }
    }

    let mut state = FloorState {
        layout,
        tracker: RoomTracker::default(),
        doors_open: vec![],
        active_room: None,
        pending_close: None,
        chest_counter: 0,
        biome: biome_idx,
        visited: HashSet::new(),
        waves: HashMap::new(),
    };
    state.doors_open = vec![true; state.layout.doors.len()];
    state.visited.insert(state.layout.start);

    spawn_room_contents(
        commands, assets, stats, cleared, rng, &mut state, &mut grid, biome,
    );
    (state, grid)
}

#[derive(Component)]
pub struct BossDoorTint;

fn room_free_tiles(room: &dungeon::Room, grid: &FloorGrid) -> Vec<(i32, i32)> {
    let (x0, y0, x1, y1) = dungeon::room_rect(room);
    let mut v = vec![];
    for y in y0..=y1 {
        for x in x0..=x1 {
            if !grid.is_solid(x, y) {
                v.push((x, y));
            }
        }
    }
    v
}

/// door-adjacent interior tiles that must stay reachable
fn room_targets(room: &dungeon::Room, layout: &Layout) -> Vec<(i32, i32)> {
    let (x0, y0, x1, y1) = dungeon::room_rect(room);
    let mut targets = vec![((x0 + x1) / 2, (y0 + y1) / 2)];
    for &did in &room.doors {
        for &(tx, ty) in &layout.doors[did].tiles {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (tx + dx, ty + dy);
                if nx >= x0 && nx <= x1 && ny >= y0 && ny <= y1 {
                    targets.push((nx, ny));
                }
            }
        }
    }
    targets
}

/// every free interior tile is reachable from the room centre
fn room_open(room: &dungeon::Room, grid: &FloorGrid) -> bool {
    let (x0, y0, x1, y1) = dungeon::room_rect(room);
    let start = ((x0 + x1) / 2, (y0 + y1) / 2);
    let mut seen = HashSet::from([start]);
    let mut q = std::collections::VecDeque::from([start]);
    while let Some((x, y)) = q.pop_front() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let n = (x + dx, y + dy);
            if n.0 >= x0
                && n.0 <= x1
                && n.1 >= y0
                && n.1 <= y1
                && !grid.is_solid(n.0, n.1)
                && seen.insert(n)
            {
                q.push_back(n);
            }
        }
    }
    room_free_tiles(room, grid).iter().all(|t| seen.contains(t))
}

fn block(v: &mut Vec<(i32, i32)>, x0: i32, y0: i32, x1: i32, y1: i32) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            v.push((x, y));
        }
    }
}

/// obstacle layouts in interior coordinates of a 19x13 room; the central
/// cross that links the doors is filtered out afterwards
fn obstacle_pattern(pattern: u32, rng: &mut StdRng) -> Vec<(i32, i32)> {
    let mut v = vec![];
    match pattern {
        // four pillars
        0 => {
            block(&mut v, 3, 2, 4, 3);
            block(&mut v, 14, 2, 15, 3);
            block(&mut v, 3, 9, 4, 10);
            block(&mut v, 14, 9, 15, 10);
        }
        // two colonnades
        1 => {
            for x in [2, 5, 7, 11, 13, 16] {
                v.push((x, 3));
                v.push((x, 9));
            }
        }
        // long walls
        2 => {
            block(&mut v, 3, 3, 7, 3);
            block(&mut v, 11, 3, 15, 3);
            block(&mut v, 3, 9, 7, 9);
            block(&mut v, 11, 9, 15, 9);
        }
        // side screens
        3 => {
            block(&mut v, 5, 2, 5, 4);
            block(&mut v, 5, 8, 5, 10);
            block(&mut v, 13, 2, 13, 4);
            block(&mut v, 13, 8, 13, 10);
        }
        // broken ring
        4 => {
            block(&mut v, 6, 3, 8, 3);
            block(&mut v, 11, 3, 12, 3);
            block(&mut v, 6, 9, 8, 9);
            block(&mut v, 11, 9, 12, 9);
            block(&mut v, 4, 4, 4, 5);
            block(&mut v, 14, 4, 14, 5);
            v.push((4, 8));
            v.push((14, 8));
        }
        // corner nooks
        5 => {
            for (x, y, dx, dy) in [
                (2, 2, 1, 1),
                (16, 2, -1, 1),
                (2, 10, 1, -1),
                (16, 10, -1, -1),
            ] {
                v.push((x, y));
                v.push((x + dx, y));
                v.push((x + 2 * dx, y));
                v.push((x, y + dy));
            }
        }
        // diagonals
        6 => {
            for i in 0..3 {
                v.push((4 + i, 2 + i));
                v.push((14 - i, 2 + i));
                v.push((4 + i, 10 - i));
                v.push((14 - i, 10 - i));
            }
        }
        // scattered props
        _ => {
            for _ in 0..rng.gen_range(6..=11) {
                v.push((rng.gen_range(1..18), rng.gen_range(1..12)));
            }
        }
    }
    v
}

/// place a group of enemies away from the doorways; returns how many
#[allow(clippy::too_many_arguments)]
fn spawn_group(
    commands: &mut Commands,
    assets: &GameAssets,
    grid: &FloorGrid,
    rng: &mut StdRng,
    room: &dungeon::Room,
    layout: &Layout,
    floor: u8,
    natives: &[usize],
    count: usize,
    avoid: Option<Vec2>,
    active: bool,
) -> usize {
    let doors = room_targets(room, layout);
    let cand: Vec<(i32, i32)> = room_free_tiles(room, grid)
        .into_iter()
        .filter(|&t| {
            doors
                .iter()
                .skip(1)
                .all(|d| (t.0 - d.0).abs() + (t.1 - d.1).abs() >= 5)
                && avoid.is_none_or(|p| (dungeon::tile_center(t.0, t.1) - p).length() > 64.0)
        })
        .collect();
    if cand.is_empty() {
        return 0;
    }
    let pool = enemies::roster(floor, natives);
    let mut counts: HashMap<usize, usize> = HashMap::new();
    let mut elites_in_room = 0u8;
    for _ in 0..count {
        let (tx, ty) = cand[rng.gen_range(0..cand.len())];
        let mut def = pool[rng.gen_range(0..pool.len())];
        if counts.get(&def).copied().unwrap_or(0) >= enemies::room_cap(def) {
            def = natives[rng.gen_range(0..natives.len())];
        }
        *counts.entry(def).or_insert(0) += 1;
        let pos = dungeon::tile_center(tx, ty);
        let enemy = enemies::spawn_enemy(commands, assets, def, pos, room.id, floor, rng, active);
        if let Some(kind) = elites::roll_elite(rng, floor, def, elites_in_room) {
            elites::make_elite(commands, enemy, kind, floor);
            elites_in_room += 1;
        }
        // reinforcements arrive with a puff of smoke
        if active {
            crate::anim::spawn_effect(
                commands,
                assets,
                "smoke_puff",
                "puff",
                pos,
                1.2,
                Color::WHITE,
            );
        }
    }
    count
}

fn spawn_altar(commands: &mut Commands, assets: &GameAssets, room: usize, cx: i32, cy: i32) {
    let sheet = &assets.dungeon;
    tile_sprite(commands, sheet, sheet.id("altar_l"), cx, cy, Z_PICKUP);
    tile_sprite(commands, sheet, sheet.id("altar_r"), cx + 1, cy, Z_PICKUP);
    let frames = vec![
        sheet.id("brazier"),
        sheet.id("brazier_f1"),
        sheet.id("brazier_f2"),
    ];
    for tx in [cx - 2, cx + 3] {
        let e = tile_sprite(commands, sheet, frames[0], tx, cy, Z_PICKUP);
        commands.entity(e).insert(TileAnim {
            frames: frames.clone(),
            fps: 6.0,
            t: 0.0,
        });
    }
    let pos = dungeon::tile_center(cx, cy) + Vec2::new(TILE / 2.0, 0.0);
    commands.spawn((
        Transform::from_xyz(pos.x, pos.y, Z_PICKUP),
        Altar { id: room },
        RunEntity,
        FloorEntity,
    ));
}

fn spawn_room_contents(
    commands: &mut Commands,
    assets: &GameAssets,
    stats: &RunStats,
    cleared: &HashSet<usize>,
    rng: &mut StdRng,
    state: &mut FloorState,
    grid: &mut FloorGrid,
    biome: &BiomeDef,
) {
    let sheet = if biome.cave {
        &assets.cave
    } else {
        &assets.dungeon
    };
    let layout = state.layout.clone();
    // interior columns / rows of the doorways
    let lane_x = OUTER_W / 2 - 1;
    let lane_y = OUTER_H / 2 - 1;
    let in_lane = move |ix: i32, iy: i32| {
        ix == lane_x || ix == lane_x + 1 || iy == lane_y || iy == lane_y + 1
    };
    let mut golden_placed = false;
    for room in &layout.rooms {
        let (x0, y0, x1, y1) = dungeon::room_rect(room);
        let (cx, cy) = ((x0 + x1) / 2, (y0 + y1) / 2);
        let center = dungeon::tile_center(cx, cy);
        let is_cleared = cleared.contains(&room.id);
        let free = room_free_tiles(room, grid);
        for _ in 0..rng.gen_range(3..=6) {
            if !free.is_empty() {
                let (tx, ty) = free[rng.gen_range(0..free.len())];
                let name = biome.decor[rng.gen_range(0..biome.decor.len())];
                tile_sprite(commands, sheet, sheet.id(name), tx, ty, Z_DECAL);
            }
        }
        match room.kind {
            RoomKind::Start => {}
            RoomKind::Treasure => {
                // one golden chest (a free upgrade) per act
                let golden = stats.floor % 3 == 1 && !golden_placed;
                golden_placed |= golden;
                for (i, kind) in [if golden { 2u8 } else { 1 }, 0].into_iter().enumerate() {
                    let tx = cx + (i as i32 * 4 - 2);
                    let id = state.chest_counter;
                    state.chest_counter += 1;
                    pickups::spawn_chest(
                        commands,
                        assets,
                        grid,
                        (tx, cy),
                        kind,
                        id,
                        stats.opened_chests.contains(&id),
                        room.id,
                    );
                }
            }
            RoomKind::Altar => spawn_altar(commands, assets, room.id, cx, cy),
            RoomKind::Combat | RoomKind::Arena | RoomKind::Boss => {
                if room.kind == RoomKind::Combat {
                    let pattern = rng.gen_range(0..8);
                    let prop = biome.props[rng.gen_range(0..biome.props.len())];
                    for (ix, iy) in obstacle_pattern(pattern, rng) {
                        if in_lane(ix, iy) {
                            continue;
                        }
                        let (tx, ty) = (x0 + ix, y0 + iy);
                        if grid.is_solid(tx, ty) {
                            continue;
                        }
                        grid.set_solid(tx, ty, true);
                        if room_open(room, grid) {
                            tile_sprite(commands, sheet, sheet.id(prop), tx, ty, Z_PROP);
                        } else {
                            grid.set_solid(tx, ty, false);
                        }
                    }
                }
                if room.kind == RoomKind::Combat && !is_cleared {
                    let (name, frames, n) = if biome.spikes {
                        ("spikes", 4, 2 + (stats.floor / 2).min(5))
                    } else {
                        ("fire_vent", 3, 1 + (stats.floor / 3).min(3))
                    };
                    let base = assets.dungeon.id(name);
                    let cand: Vec<(i32, i32)> = room_free_tiles(room, grid)
                        .into_iter()
                        .filter(|&(tx, ty)| !in_lane(tx - x0, ty - y0))
                        .collect();
                    for _ in 0..n {
                        if cand.is_empty() {
                            break;
                        }
                        let (tx, ty) = cand[rng.gen_range(0..cand.len())];
                        let e = tile_sprite(commands, &assets.dungeon, base, tx, ty, Z_DECAL + 0.1);
                        commands.entity(e).insert(SpikeTrap {
                            t: rng.gen_range(0.0..2.6),
                            pos: dungeon::tile_center(tx, ty),
                            base,
                            frames,
                        });
                    }
                }
                if is_cleared {
                    state.tracker.mark_cleared(room.id);
                    if room.kind == RoomKind::Boss && stats.boss_dead {
                        pickups::spawn_portal(commands, assets, center);
                    }
                    continue;
                }
                let spawned = match room.kind {
                    RoomKind::Boss if is_boss_floor(stats.floor) => {
                        bosses::spawn_boss(
                            commands,
                            assets,
                            stats.floor / 3,
                            center,
                            room.id,
                            stats.floor,
                        );
                        1
                    }
                    RoomKind::Boss => {
                        // portal guardian: an elite champion with an escort
                        let champion = enemies::spawn_enemy(
                            commands,
                            assets,
                            CHAMPIONS[state.biome],
                            center,
                            room.id,
                            stats.floor,
                            rng,
                            false,
                        );
                        let kind = if rng.gen_bool(0.5) {
                            EliteKind::Armored
                        } else {
                            EliteKind::Regenerating
                        };
                        elites::make_elite(commands, champion, kind, stats.floor);
                        1 + spawn_group(
                            commands,
                            assets,
                            grid,
                            rng,
                            room,
                            &layout,
                            stats.floor,
                            biome.enemy_pool,
                            3 + (stats.floor / 4).min(3) as usize,
                            None,
                            false,
                        )
                    }
                    RoomKind::Arena => {
                        state
                            .waves
                            .insert(room.id, if stats.floor < 3 { 1 } else { 2 });
                        spawn_group(
                            commands,
                            assets,
                            grid,
                            rng,
                            room,
                            &layout,
                            stats.floor,
                            biome.enemy_pool,
                            4 + (stats.floor / 4).min(2) as usize,
                            None,
                            false,
                        )
                    }
                    _ => {
                        let count =
                            5 + (stats.floor / 3).min(4) as usize + rng.gen_range(0..=1usize);
                        spawn_group(
                            commands,
                            assets,
                            grid,
                            rng,
                            room,
                            &layout,
                            stats.floor,
                            biome.enemy_pool,
                            count,
                            None,
                            false,
                        )
                    }
                };
                for _ in 0..spawned {
                    state.tracker.register(room.id);
                }
            }
        }
    }
}

fn set_doors(state: &mut FloorState, grid: &mut FloorGrid, room: usize, open: bool) {
    for &did in &state.layout.rooms[room].doors {
        state.doors_open[did] = open;
        for &(tx, ty) in &state.layout.doors[did].tiles {
            grid.set_solid(tx, ty, !open);
        }
    }
}

pub fn room_logic(
    mut commands: Commands,
    mut state: ResMut<FloorState>,
    mut grid: ResMut<FloorGrid>,
    mut stats: ResMut<RunStats>,
    assets: Res<GameAssets>,
    mut rng: ResMut<super::RunRng>,
    player_q: Query<&Transform, With<super::player::Player>>,
    mut enemy_q: Query<
        (Entity, &mut super::enemies::Enemy, &Transform),
        Without<super::enemies::Dying>,
    >,
    mut died: EventReader<EnemyDiedEvent>,
    mut boss_died: EventReader<super::BossDiedEvent>,
    mut sfx: EventWriter<SfxEvent>,
    mut offer: EventWriter<super::OfferUpgradeEvent>,
    mut shake: EventWriter<super::ShakeEvent>,
) {
    let Ok(player_tf) = player_q.single() else {
        return;
    };
    let pp = player_tf.translation.truncate();
    let (ptx, pty) = dungeon::world_to_tile(pp);
    let current_id = state
        .layout
        .rooms
        .iter()
        .find(|r| {
            let (x0, y0, x1, y1) = dungeon::room_rect(r);
            ptx >= x0 && ptx <= x1 && pty >= y0 && pty <= y1
        })
        .map(|r| r.id);
    // the player left a room before its doors closed (stepped back into the
    // corridor): cancel the fight so he can neither shoot the enemies from
    // outside nor get locked out; entering again restarts it
    if let Some(room_id) = state.pending_close {
        if current_id != Some(room_id) {
            state.pending_close = None;
            if state.active_room == Some(room_id) {
                state.active_room = None;
            }
            for (_, mut en, _) in &mut enemy_q {
                if en.room == room_id {
                    en.active = false;
                }
            }
        }
    }
    if let Some(room_id) = current_id {
        if state.active_room != Some(room_id) {
            state.active_room = Some(room_id);
            state.visited.insert(room_id);
            let kind = state.layout.rooms[room_id].kind;
            let combat = matches!(kind, RoomKind::Combat | RoomKind::Boss | RoomKind::Arena);
            if combat && !state.tracker.cleared.contains(&room_id) {
                for (_, mut en, _) in &mut enemy_q {
                    if en.room == room_id {
                        en.active = true;
                    }
                }
                state.pending_close = Some(room_id);
                if kind == RoomKind::Boss && is_boss_floor(stats.floor) {
                    sfx.write(SfxEvent::new("boss_roar"));
                    shake.write(super::ShakeEvent { amount: 6.0 });
                }
            }
        }
    }
    // close doors once the player is fully inside (not standing in a doorway)
    if let Some(room_id) = state.pending_close {
        let half = PLAYER_RADIUS + 2.0;
        let blocked = state.layout.rooms[room_id]
            .doors
            .iter()
            .flat_map(|&d| state.layout.doors[d].tiles.iter())
            .any(|&(tx, ty)| {
                let c = dungeon::tile_center(tx, ty);
                (pp.x - c.x).abs() < TILE / 2.0 + half && (pp.y - c.y).abs() < TILE / 2.0 + half
            });
        if !blocked {
            set_doors(&mut state, &mut grid, room_id, false);
            state.pending_close = None;
            sfx.write(SfxEvent::new("door_close"));
        }
    }
    for ev in died.read() {
        // arena: send the next wave before the last death clears the room
        let waves = state.waves.get(&ev.room).copied().unwrap_or(0);
        if waves > 0 && state.tracker.alive.get(&ev.room) == Some(&1) {
            state.waves.insert(ev.room, waves - 1);
            let layout = state.layout.clone();
            let natives = BIOMES[state.biome].enemy_pool;
            let spawned = spawn_group(
                &mut commands,
                &assets,
                &grid,
                &mut rng.0,
                &layout.rooms[ev.room],
                &layout,
                stats.floor,
                natives,
                4 + (stats.floor / 4).min(2) as usize,
                Some(pp),
                true,
            );
            for _ in 0..spawned {
                state.tracker.register(ev.room);
            }
            sfx.write(SfxEvent::new("boss_roar"));
        }
        if state.tracker.on_death(ev.room) {
            clear_room(
                &mut commands,
                &mut state,
                &mut grid,
                &assets,
                &mut rng,
                &mut sfx,
                ev.room,
                pp,
            );
            // no boss here: beating the guardians opens the way down
            if state.layout.rooms[ev.room].kind == RoomKind::Boss && !is_boss_floor(stats.floor) {
                stats.boss_dead = true;
                let (x0, y0, x1, y1) = dungeon::room_rect(&state.layout.rooms[ev.room]);
                let center = dungeon::tile_center((x0 + x1) / 2, (y0 + y1) / 2);
                pickups::spawn_portal(&mut commands, &assets, center);
                sfx.write(SfxEvent::new("upgrade"));
            }
        }
    }
    for ev in boss_died.read() {
        stats.boss_dead = true;
        state.tracker.mark_cleared(ev.room);
        // remaining minions collapse with their master
        for (e, en, tf) in &mut enemy_q {
            if en.room == ev.room {
                crate::anim::spawn_effect(
                    &mut commands,
                    &assets,
                    "smoke_puff",
                    "puff",
                    tf.translation.truncate(),
                    1.0,
                    Color::WHITE,
                );
                commands.entity(e).despawn();
            }
        }
        set_doors(&mut state, &mut grid, ev.room, true);
        pickups::spawn_portal(&mut commands, &assets, ev.pos);
        offer.write(super::OfferUpgradeEvent);
        sfx.write(SfxEvent::new("door_open"));
    }
}

#[allow(clippy::too_many_arguments)]
fn clear_room(
    commands: &mut Commands,
    state: &mut FloorState,
    grid: &mut FloorGrid,
    assets: &GameAssets,
    rng: &mut super::RunRng,
    sfx: &mut EventWriter<SfxEvent>,
    room: usize,
    player: Vec2,
) {
    set_doors(state, grid, room, true);
    sfx.write(SfxEvent::new("door_open"));
    let chest = match state.layout.rooms[room].kind {
        RoomKind::Arena => Some(1),
        RoomKind::Combat if rng.0.gen_bool(0.25) => Some(0),
        _ => None,
    };
    if let Some(kind) = chest {
        let (x0, y0, x1, y1) = dungeon::room_rect(&state.layout.rooms[room]);
        for _ in 0..30 {
            let tx = rng.0.gen_range(x0..=x1);
            let ty = rng.0.gen_range(y0..=y1);
            // never drop the chest on top of the player
            if !grid.is_solid(tx, ty) && (dungeon::tile_center(tx, ty) - player).length() > 28.0 {
                let id = state.chest_counter;
                state.chest_counter += 1;
                pickups::spawn_chest(commands, assets, grid, (tx, ty), kind, id, false, room);
                break;
            }
        }
    }
}

pub fn door_visuals(
    state: Res<FloorState>,
    assets: Res<GameAssets>,
    mut q: Query<(&DoorTile, &mut Sprite, Option<&BossDoorTint>)>,
) {
    let closed = assets.dungeon.id("bars_door");
    let open = assets.dungeon.id("bars_door_open");
    for (dt, mut sprite, boss) in &mut q {
        let is_open = state.doors_open.get(dt.door).copied().unwrap_or(true);
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = if is_open { open } else { closed };
        }
        sprite.color = if boss.is_some() {
            Color::srgb(1.0, 0.55, 0.55)
        } else {
            Color::WHITE
        };
    }
}

pub fn spike_traps(
    time: Res<Time>,
    mut q: Query<(&mut SpikeTrap, &mut Sprite)>,
    player_q: Query<&Transform, With<super::player::Player>>,
    mut dmg: EventWriter<DamagePlayerEvent>,
) {
    let Ok(player) = player_q.single() else {
        return;
    };
    let pp = player.translation.truncate();
    for (mut trap, mut sprite) in &mut q {
        trap.t += time.delta_secs();
        let c = trap.t % 2.6;
        let phase: usize = if c < 1.6 {
            0
        } else if c < 2.0 {
            1
        } else if c < 2.3 {
            2
        } else {
            3
        };
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = trap.base + phase.min(trap.frames - 1);
        }
        if c >= 2.0 && (pp - trap.pos).length() < 11.0 {
            dmg.write(DamagePlayerEvent {
                amount: 3,
                source: trap.pos,
            });
        }
    }
}

pub fn tile_anims(time: Res<Time>, mut q: Query<(&mut TileAnim, &mut Sprite)>) {
    for (mut ta, mut sprite) in &mut q {
        ta.t += time.delta_secs();
        let i = (ta.t * ta.fps) as usize % ta.frames.len().max(1);
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = ta.frames[i];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid_with_wall() -> FloorGrid {
        // 5x5 open room, wall column at x=3
        let mut g = FloorGrid {
            w: 5,
            h: 5,
            solid: vec![false; 25],
        };
        for y in 0..5 {
            g.set_solid(3, y, true);
        }
        g
    }

    #[test]
    fn stops_at_wall() {
        let g = grid_with_wall();
        let start = Vec2::new(24.0, -24.0);
        let p = slide_move(&g, start, Vec2::new(100.0, 0.0), 5.0);
        assert!(p.x < 48.0 - 5.0 + 0.1, "p.x={}", p.x);
        assert!(!g.box_blocked(p.x, p.y, 5.0));
    }

    #[test]
    fn dash_does_not_tunnel() {
        let g = grid_with_wall();
        let start = Vec2::new(24.0, -24.0);
        let p = slide_move(&g, start, Vec2::new(500.0, 0.0), 5.0);
        assert!(p.x < 48.0, "tunneled to {}", p.x);
    }

    #[test]
    fn slides_along_wall() {
        let g = grid_with_wall();
        let start = Vec2::new(40.0, -24.0);
        let p = slide_move(&g, start, Vec2::new(30.0, -30.0), 5.0);
        assert!(p.y < start.y - 20.0, "should slide down: {p:?}");
        assert!(p.x <= 43.0);
    }

    #[test]
    fn out_of_bounds_is_solid() {
        let g = grid_with_wall();
        assert!(g.is_solid(-1, 0));
        assert!(g.is_solid(5, 0));
        assert!(g.solid_at_world(Vec2::new(-10.0, 10.0)));
    }

    #[test]
    fn start_position_not_blocked_for_sample_seeds() {
        for seed in [42u64, 7, 1, 12345] {
            let layout = dungeon::generate(seed);
            let cells = dungeon::build_cells(&layout);
            let grid = FloorGrid::new(&cells, layout.w, layout.h);
            let room = &layout.rooms[layout.start];
            let (x0, y0, x1, y1) = dungeon::room_rect(room);
            let center = dungeon::tile_center((x0 + x1) / 2, (y0 + y1) / 2);
            assert!(
                !grid.box_blocked(center.x, center.y, PLAYER_RADIUS),
                "seed {seed}: start center blocked"
            );
            let moved = slide_move(&grid, center, Vec2::new(40.0, 0.0), PLAYER_RADIUS);
            assert!(
                moved.x > center.x + 10.0,
                "seed {seed}: cannot move right from start ({center:?} -> {moved:?})"
            );
        }
    }
}
