//! Pure seeded dungeon generation: connected room graphs, doors, corridors,
//! a tile-level walkability check and a handcrafted fallback layout.
//! No Bevy rendering here — fully unit-testable.

use crate::config::*;
use bevy::log::warn;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum RoomKind {
    Start,
    Combat,
    Treasure,
    /// sacrifice health for an upgrade
    Altar,
    /// enemies arrive in waves; guaranteed chest
    Arena,
    Boss,
}

#[derive(Clone, Debug)]
pub struct Room {
    pub id: usize,
    pub cell: (i32, i32),
    pub kind: RoomKind,
    pub doors: Vec<usize>,
}

#[derive(Clone, Debug)]
pub struct Door {
    pub id: usize,
    pub a: usize,
    pub b: usize,
    /// the 4 wall tiles occupied by the door (2 per room side)
    pub tiles: Vec<(i32, i32)>,
    /// true when rooms are side by side (door on a vertical wall)
    pub horizontal: bool,
    pub boss: bool,
}

#[derive(Clone, Debug)]
pub struct Layout {
    pub rooms: Vec<Room>,
    pub doors: Vec<Door>,
    pub start: usize,
    pub boss: usize,
    pub w: i32,
    pub h: i32,
    pub seed: u64,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cell {
    Void,
    Floor,
    Wall,
    Door(usize),
    CorrFloor,
}

pub fn room_origin(cell: (i32, i32)) -> (i32, i32) {
    (cell.0 * PITCH_X, cell.1 * PITCH_Y)
}

/// interior tile rect, inclusive
pub fn room_rect(room: &Room) -> (i32, i32, i32, i32) {
    let (ox, oy) = room_origin(room.cell);
    (ox + 1, oy + 1, ox + ROOM_W, oy + ROOM_H)
}

/// world-space centre of the whole room (walls included)
pub fn room_center_world(room: &Room) -> bevy::math::Vec2 {
    let (ox, oy) = room_origin(room.cell);
    bevy::math::Vec2::new(
        (ox as f32 + OUTER_W as f32 / 2.0) * TILE,
        -(oy as f32 + OUTER_H as f32 / 2.0) * TILE,
    )
}

pub fn tile_center(tx: i32, ty: i32) -> bevy::math::Vec2 {
    bevy::math::Vec2::new(
        tx as f32 * TILE + TILE / 2.0,
        -(ty as f32 * TILE + TILE / 2.0),
    )
}

pub fn world_to_tile(p: bevy::math::Vec2) -> (i32, i32) {
    ((p.x / TILE).floor() as i32, (-p.y / TILE).floor() as i32)
}

pub fn door_between(a: (i32, i32), b: (i32, i32), id: usize, boss: bool) -> Door {
    let (ox, oy) = room_origin(a);
    let horizontal = a.1 == b.1;
    // doors sit in the middle of each wall
    let mid_x = OUTER_W / 2;
    let mid_y = OUTER_H / 2;
    let tiles = if horizontal {
        let (lx, rx) = if a.0 < b.0 {
            (ox, ox + PITCH_X)
        } else {
            (ox - PITCH_X, ox)
        };
        vec![
            (lx + OUTER_W - 1, oy + mid_y),
            (lx + OUTER_W - 1, oy + mid_y + 1),
            (rx, oy + mid_y),
            (rx, oy + mid_y + 1),
        ]
    } else {
        let (ty, by) = if a.1 < b.1 {
            (oy, oy + PITCH_Y)
        } else {
            (oy - PITCH_Y, oy)
        };
        vec![
            (ox + mid_x, ty + OUTER_H - 1),
            (ox + mid_x + 1, ty + OUTER_H - 1),
            (ox + mid_x, by),
            (ox + mid_x + 1, by),
        ]
    };
    Door {
        id,
        a: 0,
        b: 0,
        tiles,
        horizontal,
        boss,
    }
}

fn corridor_cells(d: &Door) -> (Vec<(i32, i32)>, Vec<(i32, i32)>) {
    // (floor tiles, wall tiles) of the corridor between the two door sides
    let mut floor = vec![];
    let mut walls = vec![];
    if d.horizontal {
        let x0 = d.tiles[0].0 + 1;
        let y = d.tiles[0].1;
        for x in x0..x0 + CORR {
            floor.push((x, y));
            floor.push((x, y + 1));
            walls.push((x, y - 1));
            walls.push((x, y + 2));
        }
    } else {
        let y0 = d.tiles[0].1 + 1;
        let x = d.tiles[0].0;
        for y in y0..y0 + CORR {
            floor.push((x, y));
            floor.push((x + 1, y));
            walls.push((x - 1, y));
            walls.push((x + 2, y));
        }
    }
    (floor, walls)
}

pub fn build_cells(l: &Layout) -> Vec<Cell> {
    let mut cells = vec![Cell::Void; (l.w * l.h) as usize];
    let mut put = |x: i32, y: i32, c: Cell| {
        if x >= 0 && y >= 0 && x < l.w && y < l.h {
            cells[(y * l.w + x) as usize] = c;
        }
    };
    for r in &l.rooms {
        let (ox, oy) = room_origin(r.cell);
        for y in oy..oy + OUTER_H {
            for x in ox..ox + OUTER_W {
                let interior = x > ox && x < ox + OUTER_W - 1 && y > oy && y < oy + OUTER_H - 1;
                put(x, y, if interior { Cell::Floor } else { Cell::Wall });
            }
        }
    }
    for d in &l.doors {
        let (floor, walls) = corridor_cells(d);
        for (x, y) in walls {
            put(x, y, Cell::Wall);
        }
        for (x, y) in floor {
            put(x, y, Cell::CorrFloor);
        }
        for (x, y) in &d.tiles {
            put(*x, *y, Cell::Door(d.id));
        }
    }
    cells
}

pub fn base_solid(c: Cell) -> bool {
    matches!(c, Cell::Void | Cell::Wall)
}

fn neighbors(c: (i32, i32)) -> Vec<(i32, i32)> {
    let mut v = vec![];
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let n = (c.0 + dx, c.1 + dy);
        if n.0 >= 0 && n.0 < GRID_COLS && n.1 >= 0 && n.1 < GRID_ROWS {
            v.push(n);
        }
    }
    v
}

fn make_layout(
    cells: &[(i32, i32)],
    edges: &[(usize, usize)],
    seed: u64,
    rng: &mut StdRng,
) -> Layout {
    let n = cells.len();
    let mut adj: Vec<Vec<usize>> = vec![vec![]; n];
    for (a, b) in edges {
        adj[*a].push(*b);
        adj[*b].push(*a);
    }
    // graph distances from start (room 0)
    let mut dist = vec![usize::MAX; n];
    dist[0] = 0;
    let mut q = VecDeque::from([0]);
    while let Some(u) = q.pop_front() {
        for &v in &adj[u] {
            if dist[v] == usize::MAX {
                dist[v] = dist[u] + 1;
                q.push_back(v);
            }
        }
    }
    let boss = (1..n)
        .max_by_key(|&i| (dist[i], rng.gen::<u32>()))
        .unwrap_or(n - 1);
    let mut leaves: Vec<usize> = (1..n).filter(|&i| i != boss && adj[i].len() == 1).collect();
    for i in (1..leaves.len()).rev() {
        let j = rng.gen_range(0..=i);
        leaves.swap(i, j);
    }
    let treasures: Vec<usize> = if leaves.is_empty() {
        vec![(1..n).find(|&i| i != boss).unwrap_or(boss)]
    } else {
        leaves.into_iter().take(2).collect()
    };
    // special rooms: one arena, sometimes an altar
    let mut others: Vec<usize> = (1..n)
        .filter(|&i| i != boss && !treasures.contains(&i))
        .collect();
    let mut arena = None;
    let mut altar = None;
    if others.len() > 2 {
        arena = Some(others.swap_remove(rng.gen_range(0..others.len())));
    }
    if others.len() > 2 && rng.gen_bool(0.6) {
        altar = Some(others.swap_remove(rng.gen_range(0..others.len())));
    }
    let mut rooms = cells
        .iter()
        .enumerate()
        .map(|(i, &cell)| Room {
            id: i,
            cell,
            kind: if i == 0 {
                RoomKind::Start
            } else if i == boss {
                RoomKind::Boss
            } else if treasures.contains(&i) {
                RoomKind::Treasure
            } else if arena == Some(i) {
                RoomKind::Arena
            } else if altar == Some(i) {
                RoomKind::Altar
            } else {
                RoomKind::Combat
            },
            doors: vec![],
        })
        .collect::<Vec<_>>();
    let doors: Vec<Door> = edges
        .iter()
        .enumerate()
        .map(|(id, &(a, b))| {
            let mut d = door_between(cells[a], cells[b], id, a == boss || b == boss);
            d.a = a;
            d.b = b;
            rooms[a].doors.push(id);
            rooms[b].doors.push(id);
            d
        })
        .collect();
    Layout {
        rooms,
        doors,
        start: 0,
        boss,
        w: (GRID_COLS - 1) * PITCH_X + OUTER_W,
        h: (GRID_ROWS - 1) * PITCH_Y + OUTER_H,
        seed,
    }
}

/// tile-level BFS: every room center must be reachable from the start room
pub fn validate(l: &Layout) -> bool {
    if l.rooms.len() < 8 {
        return false;
    }
    let cells = build_cells(l);
    let (w, h) = (l.w, l.h);
    let idx = |x: i32, y: i32| (y * w + x) as usize;
    let center = |r: &Room| {
        let (x0, y0, x1, y1) = room_rect(r);
        ((x0 + x1) / 2, (y0 + y1) / 2)
    };
    let (sx, sy) = center(&l.rooms[l.start]);
    let mut seen = vec![false; cells.len()];
    let mut q = VecDeque::from([(sx, sy)]);
    seen[idx(sx, sy)] = true;
    while let Some((x, y)) = q.pop_front() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= w || ny >= h {
                continue;
            }
            let i = idx(nx, ny);
            if !seen[i] && !base_solid(cells[i]) {
                seen[i] = true;
                q.push_back((nx, ny));
            }
        }
    }
    l.rooms.iter().all(|r| {
        let (cx, cy) = center(r);
        seen[idx(cx, cy)]
    })
}

pub fn fallback_layout(seed: u64) -> Layout {
    let cells = [
        (0, 1),
        (1, 1),
        (2, 1),
        (3, 1),
        (3, 0),
        (2, 0),
        (1, 0),
        (0, 0),
        (1, 2),
    ];
    let edges = [
        (0, 1),
        (1, 2),
        (2, 3),
        (3, 4),
        (4, 5),
        (5, 6),
        (6, 7),
        (1, 8),
    ];
    let mut rng = StdRng::seed_from_u64(seed);
    make_layout(&cells, &edges, seed, &mut rng)
}

pub fn generate(seed: u64) -> Layout {
    let mut rng = StdRng::seed_from_u64(seed);
    let target = rng.gen_range(8..=10);
    let start = (0, rng.gen_range(0..GRID_ROWS));
    let mut cells = vec![start];
    let mut edges: Vec<(usize, usize)> = vec![];
    let mut frontier: Vec<(usize, (i32, i32))> =
        neighbors(start).into_iter().map(|n| (0, n)).collect();
    while cells.len() < target && !frontier.is_empty() {
        let i = rng.gen_range(0..frontier.len());
        let (from, cell) = frontier.remove(i);
        if cells.contains(&cell) {
            continue;
        }
        let new_id = cells.len();
        cells.push(cell);
        edges.push((from, new_id));
        frontier.retain(|(_, c)| !cells.contains(c));
        for n in neighbors(cell) {
            if !cells.contains(&n) {
                frontier.push((new_id, n));
            }
        }
    }
    // a couple of extra connections so cleared floors offer route choice
    let mut extra = 0;
    for a in 0..cells.len() {
        for b in a + 1..cells.len() {
            let adjacent = (cells[a].0 - cells[b].0).abs() + (cells[a].1 - cells[b].1).abs() == 1;
            let linked = edges
                .iter()
                .any(|&(x, y)| (x == a && y == b) || (x == b && y == a));
            if adjacent && !linked && extra < 2 && rng.gen_bool(0.18) {
                edges.push((a, b));
                extra += 1;
            }
        }
    }
    let layout = make_layout(&cells, &edges, seed, &mut rng);
    if validate(&layout) {
        layout
    } else {
        warn!("dungeon seed {seed}: generation failed validation, using fallback");
        fallback_layout(seed)
    }
}

/// Tracks alive enemies per combat room; pure logic, unit-testable.
#[derive(Default)]
pub struct RoomTracker {
    pub alive: std::collections::HashMap<usize, usize>,
    pub cleared: std::collections::HashSet<usize>,
}

impl RoomTracker {
    pub fn register(&mut self, room: usize) {
        *self.alive.entry(room).or_insert(0) += 1;
    }
    pub fn mark_cleared(&mut self, room: usize) {
        self.alive.remove(&room);
        self.cleared.insert(room);
    }
    /// returns true exactly when this death cleared the room
    pub fn on_death(&mut self, room: usize) -> bool {
        if self.cleared.contains(&room) {
            return false;
        }
        if let Some(n) = self.alive.get_mut(&room) {
            *n = n.saturating_sub(1);
            if *n == 0 {
                self.alive.remove(&room);
                self.cleared.insert(room);
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_seeds_connected_and_boss_reachable() {
        for seed in 0..300u64 {
            let l = generate(seed);
            assert!(l.rooms.len() >= 8, "seed {seed}: too few rooms");
            assert!(validate(&l), "seed {seed}: tile BFS failed");
            assert_eq!(l.rooms[l.start].kind, RoomKind::Start);
            assert_eq!(l.rooms[l.boss].kind, RoomKind::Boss);
            assert_eq!(
                l.rooms.iter().filter(|r| r.kind == RoomKind::Boss).count(),
                1
            );
            assert!(l.rooms.iter().any(|r| r.kind == RoomKind::Treasure));
            for d in &l.doors {
                assert_eq!(d.tiles.len(), 4);
            }
        }
    }

    #[test]
    fn deterministic_seed() {
        let a = generate(12345);
        let b = generate(12345);
        assert_eq!(a.rooms.len(), b.rooms.len());
        for (ra, rb) in a.rooms.iter().zip(&b.rooms) {
            assert_eq!(ra.cell, rb.cell);
            assert_eq!(ra.kind, rb.kind);
        }
    }

    #[test]
    fn fallback_valid() {
        let l = fallback_layout(1);
        assert!(l.rooms.len() >= 8);
        assert!(validate(&l));
    }

    #[test]
    fn all_15_floors_valid_across_seeds() {
        for base in [0u64, 1, 7, 42, 999] {
            for floor in 0..crate::config::TOTAL_FLOORS as u64 {
                let seed = base.wrapping_add(floor * 7919);
                let l = generate(seed);
                assert!(validate(&l), "base {base} floor {floor}: invalid layout");
                assert!(l.rooms.len() >= 8);
                // boss reachable & exactly one boss room
                assert_eq!(
                    l.rooms.iter().filter(|r| r.kind == RoomKind::Boss).count(),
                    1
                );
            }
        }
    }

    #[test]
    fn room_clear_on_last_death_only() {
        let mut t = RoomTracker::default();
        t.register(3);
        t.register(3);
        assert!(!t.on_death(3));
        assert!(t.on_death(3));
        assert!(!t.on_death(3)); // no double-clear
        assert!(t.cleared.contains(&3));
    }

    #[test]
    fn door_tiles_are_on_room_walls() {
        let l = generate(7);
        let cells = build_cells(&l);
        for d in &l.doors {
            for &(x, y) in &d.tiles {
                assert_eq!(cells[(y * l.w + x) as usize], Cell::Door(d.id));
            }
        }
    }
}
