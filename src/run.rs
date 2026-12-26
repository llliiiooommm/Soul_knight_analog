//! Run lifecycle: start/continue, floor transitions, run end, meta banking.

use crate::assets::GameAssets;
use crate::audio::SfxEvent;
use crate::game::dungeon;
use crate::game::extras::populate_floor;
use crate::game::floor;
use crate::game::heroes::spawn_pet;
use crate::game::player::spawn_player;
use crate::game::progression::{offer_upgrades, RunStats};
use crate::game::{EnemyDiedEvent, NextFloorEvent, OfferUpgradeEvent, RunEndedEvent, RunRng};
use crate::save::{self, RunRecord, SaveData};
use crate::states::{FloorEntity, GameState, HudRoot, ResultsKind, RunEntity};
use crate::ui::upgrade::UpgradeOffer;
use bevy::prelude::*;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::collections::HashSet;

#[derive(Clone)]
pub enum RunMode {
    New(Option<u64>),
    /// Restart the current attempt with its original layout seed.
    Retry,
    Continue,
}

#[derive(Resource, Default)]
pub struct RunRequest {
    pub pending: Option<RunMode>,
    pub cli_seed: Option<u64>,
    pub cli_floor: u8,
    /// Kept in memory so retry never depends on the mutable run snapshot.
    pub retry_seed: Option<u64>,
}

/// OnEnter(Playing): rebuild the world only when a run was actually requested
/// (resuming from pause/upgrade keeps the existing world).
pub fn start_run(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut request: ResMut<RunRequest>,
    mut save: ResMut<SaveData>,
    existing: Query<Entity, With<RunEntity>>,
    hud: Query<Entity, With<HudRoot>>,
) {
    let Some(mode) = request.pending.take() else {
        return;
    };
    for e in &existing {
        commands.entity(e).despawn();
    }
    // HUD is not a RunEntity, so explicitly remove it before rebuilding a run.
    for e in &hud {
        commands.entity(e).despawn();
    }
    let fresh = matches!(mode, RunMode::New(_) | RunMode::Retry);
    let (mut stats, cleared) = match mode {
        RunMode::New(seed) => {
            let seed = seed
                .or(request.cli_seed)
                .unwrap_or_else(|| rand::thread_rng().gen());
            let floor = request.cli_floor.min(2);
            (RunStats::new(seed, &save.meta, floor), HashSet::new())
        }
        RunMode::Retry => {
            let seed = request
                .retry_seed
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
    request.retry_seed = Some(stats.seed);
    // a weapon bought in the Lavka is used up by the next new run
    if fresh {
        if let Some(w) = save.meta.next_weapon.take() {
            stats.weapons = [w, stats.weapons[0]];
        }
    }
    let mut rng = StdRng::seed_from_u64(stats.seed ^ 0x9e37_79b9 ^ stats.floor as u64);
    let (state, grid) = floor::build_floor(&mut commands, &assets, &stats, &cleared, &mut rng);
    let start_room = &state.layout.rooms[state.layout.start];
    let (x0, y0, x1, y1) = dungeon::room_rect(start_room);
    let start_pos = dungeon::tile_center((x0 + x1) / 2, (y0 + y1) / 2);
    spawn_player(
        &mut commands,
        &assets,
        start_pos,
        stats.weapon(),
        stats.hero,
    );
    if let Some(pet) = save.meta.pet {
        spawn_pet(&mut commands, &assets, pet, start_pos);
    }
    populate_floor(
        &mut commands,
        &assets,
        &stats,
        &state,
        &grid,
        start_pos,
        &mut rng,
    );
    commands.insert_resource(state);
    commands.insert_resource(grid);
    commands.insert_resource(RunRng(rng));
    commands.insert_resource(stats.clone());
    commands.insert_resource(crate::achievements::RunSignals {
        floor_no_damage: true,
        won_with_magic: false,
    });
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
    mut signals: ResMut<crate::achievements::RunSignals>,
    mut queue: ResMut<crate::achievements::ToastQueue>,
    floor_q: Query<Entity, With<FloorEntity>>,
    mut ended: EventWriter<RunEndedEvent>,
) {
    for _ in events.read() {
        // cleared the current floor without taking damage -> achievement
        if signals.floor_no_damage {
            crate::achievements::unlock(&mut save, &mut queue, 12);
        }
        save.meta.best_floor = save.meta.best_floor.max(stats.floor);
        if stats.floor >= crate::config::TOTAL_FLOORS - 1 {
            ended.write(RunEndedEvent { victory: true });
            return;
        }
        stats.floor += 1;
        stats.boss_dead = false;
        stats.opened_chests.clear();
        signals.floor_no_damage = true;
        for e in &floor_q {
            commands.entity(e).despawn();
        }
        let mut rng = StdRng::seed_from_u64(stats.seed ^ 0x9e37_79b9 ^ stats.floor as u64);
        let cleared = HashSet::new();
        let (state, grid) = floor::build_floor(&mut commands, &assets, &stats, &cleared, &mut rng);
        let start_room = &state.layout.rooms[state.layout.start];
        let (x0, y0, x1, y1) = dungeon::room_rect(start_room);
        let start_pos = dungeon::tile_center((x0 + x1) / 2, (y0 + y1) / 2);
        spawn_player(
            &mut commands,
            &assets,
            start_pos,
            stats.weapon(),
            stats.hero,
        );
        if let Some(pet) = save.meta.pet {
            spawn_pet(&mut commands, &assets, pet, start_pos);
        }
        populate_floor(
            &mut commands,
            &assets,
            &stats,
            &state,
            &grid,
            start_pos,
            &mut rng,
        );
        commands.insert_resource(state);
        commands.insert_resource(grid);
        commands.insert_resource(RunRng(rng));
        save.run = Some(stats.snapshot(&cleared));
        save::persist(&save);
    }
}

/// coins added to the bank for how deep the run got
pub fn run_bonus(floor: u8, victory: bool) -> u32 {
    5 * floor as u32 + if victory { 100 } else { 0 }
}

pub fn run_ended(
    mut events: EventReader<RunEndedEvent>,
    mut save: ResMut<SaveData>,
    stats: Res<RunStats>,
    mut signals: ResMut<crate::achievements::RunSignals>,
    mut queue: ResMut<crate::achievements::ToastQueue>,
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
        if ev.victory {
            signals.won_with_magic = stats.weapon() == 5;
            if signals.floor_no_damage {
                crate::achievements::unlock(&mut save, &mut queue, 12);
            }
        }
        save.meta.bank += stats.coins + run_bonus(stats.floor, ev.victory);
        let record = RunRecord {
            hero: stats.hero,
            pet: save.meta.pet,
            weapons: stats.weapons,
            upgrades: stats.upgrades.to_vec(),
            floor: stats.floor,
            kills: stats.kills,
            coins: stats.coins,
            time: stats.elapsed,
            victory: ev.victory,
        };
        save.meta.history.insert(0, record);
        save.meta.history.truncate(save::HISTORY_MAX);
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

/// count boss kills for achievements
pub fn on_boss_died(
    mut events: EventReader<crate::game::BossDiedEvent>,
    mut save: ResMut<SaveData>,
) {
    for _ in events.read() {
        save.meta.bosses_killed += 1;
    }
}

/// unlock achievements whose cumulative conditions are met (except the
/// per-floor no-damage feat, which is granted on floor clear / victory).
pub fn check_achievements(
    mut save: ResMut<SaveData>,
    signals: Res<crate::achievements::RunSignals>,
    mut queue: ResMut<crate::achievements::ToastQueue>,
    mut sfx: EventWriter<SfxEvent>,
) {
    for id in 0..crate::save::ACH_COUNT {
        if id == 12 || save.ach.unlocked[id] {
            continue;
        }
        if crate::achievements::condition_met(id, &save.meta, &signals) {
            crate::achievements::unlock(&mut save, &mut queue, id);
            sfx.write(SfxEvent::new("achievement"));
            save::persist(&save);
        }
    }
}
