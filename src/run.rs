//! Run lifecycle: start/continue, floor transitions, run end, meta banking.

use crate::assets::GameAssets;
use crate::audio::SfxEvent;
use crate::game::dungeon;
use crate::game::floor;
use crate::game::player::spawn_player;
use crate::game::progression::{offer_upgrades, RunStats};
use crate::game::{EnemyDiedEvent, NextFloorEvent, OfferUpgradeEvent, RunEndedEvent, RunRng};
use crate::save::{self, SaveData};
use crate::states::{FloorEntity, GameState, HudRoot, ResultsKind, RunEntity};
use crate::ui::upgrade::UpgradeOffer;
use bevy::prelude::*;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::collections::HashSet;

#[derive(Clone)]
pub enum RunMode {
    New(Option<u64>),
    Continue,
}

#[derive(Resource, Default)]
pub struct RunRequest {
    pub pending: Option<RunMode>,
    pub cli_seed: Option<u64>,
    pub cli_floor: u8,
}

/// OnEnter(Playing): rebuild the world only when a run was actually requested
/// (resuming from pause/upgrade keeps the existing world).
pub fn start_run(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut request: ResMut<RunRequest>,
    mut save: ResMut<SaveData>,
    existing: Query<Entity, With<RunEntity>>,
) {
    let Some(mode) = request.pending.take() else {
        return;
    };
    for e in &existing {
        commands.entity(e).despawn();
    }
    let (stats, cleared) = match mode {
        RunMode::New(seed) => {
            let seed = seed
                .or(request.cli_seed)
                .unwrap_or_else(|| rand::thread_rng().gen());
            let floor = request.cli_floor.min(2);
            (RunStats::new(seed, &save.meta, floor), HashSet::new())
        }
        RunMode::Continue => match save.run.clone() {
            Some(snap) => {
                let cleared: HashSet<usize> = snap.cleared.iter().copied().collect();
                (RunStats::from_snapshot(&snap), cleared)
            }
            None => (
                RunStats::new(rand::thread_rng().gen(), &save.meta, 0),
                HashSet::new(),
            ),
        },
    };
    let mut rng = StdRng::seed_from_u64(stats.seed ^ 0x9e37_79b9 ^ stats.floor as u64);
    let (state, grid) = floor::build_floor(&mut commands, &assets, &stats, &cleared, &mut rng);
    let start_room = &state.layout.rooms[state.layout.start];
    let (x0, y0, x1, y1) = dungeon::room_rect(start_room);
    let start_pos = dungeon::tile_center((x0 + x1) / 2, (y0 + y1) / 2);
    spawn_player(&mut commands, &assets, start_pos, stats.weapon());
    commands.insert_resource(state);
    commands.insert_resource(grid);
    commands.insert_resource(RunRng(rng));
    commands.insert_resource(stats.clone());
    crate::ui::hud::spawn_hud(&mut commands, &assets);
    save.run = Some(stats.snapshot(&cleared));
    save::persist(&save);
}

pub fn next_floor(
    mut events: EventReader<NextFloorEvent>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut stats: ResMut<RunStats>,
    mut save: ResMut<SaveData>,
    floor_q: Query<Entity, With<FloorEntity>>,
    mut ended: EventWriter<RunEndedEvent>,
) {
    for _ in events.read() {
        if stats.floor >= 2 {
            ended.write(RunEndedEvent { victory: true });
            return;
        }
        stats.floor += 1;
        stats.boss_dead = false;
        stats.opened_chests.clear();
        for e in &floor_q {
            commands.entity(e).despawn();
        }
        let mut rng = StdRng::seed_from_u64(stats.seed ^ 0x9e37_79b9 ^ stats.floor as u64);
        let cleared = HashSet::new();
        let (state, grid) = floor::build_floor(&mut commands, &assets, &stats, &cleared, &mut rng);
        let start_room = &state.layout.rooms[state.layout.start];
        let (x0, y0, x1, y1) = dungeon::room_rect(start_room);
        let start_pos = dungeon::tile_center((x0 + x1) / 2, (y0 + y1) / 2);
        spawn_player(&mut commands, &assets, start_pos, stats.weapon());
        commands.insert_resource(state);
        commands.insert_resource(grid);
        commands.insert_resource(RunRng(rng));
        save.run = Some(stats.snapshot(&cleared));
        save::persist(&save);
    }
}

pub fn run_ended(
    mut events: EventReader<RunEndedEvent>,
    mut save: ResMut<SaveData>,
    stats: Res<RunStats>,
    mut kind: ResMut<ResultsKind>,
    mut next: ResMut<NextState<GameState>>,
    mut sfx: EventWriter<SfxEvent>,
) {
    for ev in events.read() {
        *kind = if ev.victory {
            ResultsKind::Victory
        } else {
            ResultsKind::Defeat
        };
        save.meta.bank += stats.coins + if ev.victory { 50 } else { 0 };
        save.meta.runs += 1;
        save.meta.wins += u32::from(ev.victory);
        save.meta.best_floor = save.meta.best_floor.max(stats.floor);
        save.meta.total_kills += stats.kills;
        save.run = None;
        save::persist(&save);
        sfx.write(SfxEvent::new(if ev.victory { "victory" } else { "defeat" }));
        next.set(GameState::Results);
    }
}

/// kill counting + vampirism upgrade
pub fn on_enemy_died(
    mut events: EventReader<EnemyDiedEvent>,
    mut stats: ResMut<RunStats>,
    mut rng: ResMut<RunRng>,
    mut commands: Commands,
    assets: Res<GameAssets>,
) {
    for ev in events.read() {
        stats.kills += 1;
        if rng.0.gen_bool(stats.vamp_chance() as f64) && stats.hp < stats.max_hp {
            stats.hp += 1;
            crate::anim::spawn_effect(
                &mut commands,
                &assets,
                "heal_sparkle",
                "loop",
                ev.pos,
                0.8,
                Color::WHITE,
            );
        }
    }
}

pub fn offer_upgrade(
    mut events: EventReader<OfferUpgradeEvent>,
    stats: Res<RunStats>,
    mut rng: ResMut<RunRng>,
    mut offer: ResMut<UpgradeOffer>,
    mut next: ResMut<NextState<GameState>>,
    mut sfx: EventWriter<SfxEvent>,
) {
    for _ in events.read() {
        let choices = offer_upgrades(&mut rng.0, &stats);
        if choices.is_empty() {
            continue;
        }
        offer.choices = choices;
        sfx.write(SfxEvent::new("upgrade"));
        next.set(GameState::Upgrade);
    }
}

pub fn cleanup_run(mut commands: Commands, q: Query<Entity, With<RunEntity>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
}

pub fn cleanup_hud(mut commands: Commands, q: Query<Entity, With<HudRoot>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
}
