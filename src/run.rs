//! Run lifecycle: start/continue, floor transitions, run end, meta banking.

use crate::assets::GameAssets;
use crate::audio::SfxEvent;
use crate::game::dungeon;
use crate::game::extras::populate_floor;
use crate::game::floor;
use crate::game::heroes::{spawn_pet, HEROES};
use crate::game::player::spawn_player;
use crate::game::progression::{offer_upgrades, RunStats};
use crate::game::relics::{random_relic, spawn_relic};
use crate::game::{EnemyDiedEvent, NextFloorEvent, OfferUpgradeEvent, RunEndedEvent, RunRng};
use crate::save::{self, Meta, RunRecord, SaveData};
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
    /// the same map and hero for everyone on a given day
    Daily,
}

#[derive(Resource, Default)]
pub struct RunRequest {
    pub pending: Option<RunMode>,
    pub cli_seed: Option<u64>,
    pub cli_floor: u8,
    /// Kept in memory so retry never depends on the mutable run snapshot.
    pub retry_seed: Option<u64>,
    pub retry_daily: bool,
}

/// days since the Unix epoch (UTC)
pub fn today() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| (d.as_secs() / 86_400) as u32)
}

/// "DD.MM" for a day number
pub fn date_label(day: u32) -> String {
    let z = day as i64 + 719_468;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{d:02}.{m:02}")
}

/// points for comparing daily runs with friends
pub fn score(r: &RunRecord) -> u32 {
    (r.floor as u32 + 1) * 1000 + r.kills * 10 + r.coins + if r.victory { 5000 } else { 0 }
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
    let mode = match mode {
        RunMode::Retry if request.retry_daily => RunMode::Daily,
        m => m,
    };
    let fresh = matches!(mode, RunMode::New(_) | RunMode::Retry);
    // --floor is a testing aid: any real campaign floor (1..=TOTAL_FLOORS)
    let cli_floor = request.cli_floor.min(crate::config::TOTAL_FLOORS - 1);
    let (mut stats, cleared) = match mode {
        RunMode::New(seed) => {
            let seed = seed
                .or(request.cli_seed)
                .unwrap_or_else(|| rand::thread_rng().gen());
            (RunStats::new(seed, &save.meta, cli_floor), HashSet::new())
        }
        RunMode::Retry => {
            let seed = request
                .retry_seed
                .or(request.cli_seed)
                .unwrap_or_else(|| rand::thread_rng().gen());
            (RunStats::new(seed, &save.meta, cli_floor), HashSet::new())
        }
        RunMode::Daily => {
            let day = today();
            let meta = Meta {
                hero: day as usize % HEROES.len(),
                ..default()
            };
            let mut stats = RunStats::new(day as u64 * 7_368_787 + 11, &meta, 0);
            stats.daily = day;
            (stats, HashSet::new())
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
    request.retry_daily = stats.daily > 0;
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
    let room_center = dungeon::tile_center((x0 + x1) / 2, (y0 + y1) / 2);
    // Continue restores the saved position when it is still walkable;
    // otherwise the hero falls back to the start room centre.
    let start_pos = if matches!(mode, RunMode::Continue) {
        stats
            .pos
            .filter(|p| !grid.box_blocked(p.x, p.y, crate::config::PLAYER_RADIUS))
            .unwrap_or(room_center)
    } else {
        room_center
    };
    spawn_player(
        &mut commands,
        &assets,
        start_pos,
        stats.weapon(),
        stats.hero,
    );
    if let Some(pet) = save.meta.pet.filter(|_| stats.daily == 0) {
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
            save.meta.flawless += 1;
        }
        save.meta.best_floor = save.meta.best_floor.max(stats.floor);
        if stats.floor >= crate::config::TOTAL_FLOORS - 1 {
            ended.write(RunEndedEvent { victory: true });
            return;
        }
        stats.floor += 1;
        stats.boss_dead = false;
        stats.opened_chests.clear();
        // a deal struck at the portal now takes effect; the last one pays out
        let was_cursed = stats.cursed;
        stats.cursed = stats.deal;
        stats.deal = false;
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
        if let Some(pet) = save.meta.pet.filter(|_| stats.daily == 0) {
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
        if was_cursed {
            if let Some(id) = random_relic(&stats.relics, &mut rng) {
                spawn_relic(
                    &mut commands,
                    &assets,
                    start_pos + Vec2::new(0.0, -36.0),
                    id,
                );
                crate::game::juice::spawn_popup(
                    &mut commands,
                    &assets,
                    start_pos + Vec2::new(0.0, -18.0),
                    "Дар проклятия: реликвия!",
                    Color::srgb(0.8, 0.5, 1.0),
                );
            }
        }
        if stats.cursed && !was_cursed {
            crate::game::juice::spawn_popup(
                &mut commands,
                &assets,
                start_pos + Vec2::new(0.0, 26.0),
                "Проклятие действует!",
                Color::srgb(0.8, 0.5, 1.0),
            );
        }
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
            // pets never join a daily run, so the history must not show one
            pet: save.meta.pet.filter(|_| stats.daily == 0),
            weapons: stats.weapons,
            upgrades: stats.upgrades.to_vec(),
            floor: stats.floor,
            kills: stats.kills,
            coins: stats.coins,
            time: stats.elapsed,
            victory: ev.victory,
            daily: stats.daily,
        };
        if stats.daily > 0 {
            save.meta.daily_runs += 1;
        }
        if ev.victory && stats.difficulty > 0 {
            save.meta.hard_wins += 1;
        }
        save.meta.history.insert(0, record);
        save.meta.history.truncate(save::HISTORY_MAX);
        save.meta.runs += 1;
        save.meta.wins += u32::from(ev.victory);
        save.meta.best_floor = save.meta.best_floor.max(stats.floor);
        // total_kills is already counted per kill in on_enemy_died
        save.run = None;
        save::persist(&save);
        sfx.write(SfxEvent::new(if ev.victory { "victory" } else { "defeat" }));
        next.set(GameState::Results);
    }
}

/// Snapshot the run as a *floor checkpoint*: hp/coins/kills/upgrades/relics,
/// cleared rooms, opened chests and the player position are kept. The combat
/// scene itself is not serialized: unfinished rooms respawn their enemies on
/// Continue (documented in README), while cleared rooms stay cleared and
/// opened chests / freed prisoners never pay out twice.
pub fn checkpoint(
    save: &mut SaveData,
    stats: &RunStats,
    floor: &crate::game::floor::FloorState,
    player_pos: Option<Vec2>,
) {
    save.run = Some(checkpoint_snapshot(stats, floor, player_pos.or(stats.pos)));
    save::persist(save);
}

/// Persist a checkpoint only when both active-run resources exist.
pub fn checkpoint_if_active(
    save: &mut SaveData,
    stats: Option<&RunStats>,
    floor: Option<&crate::game::floor::FloorState>,
    player_pos: Option<Vec2>,
) -> bool {
    let (Some(stats), Some(floor)) = (stats, floor) else {
        return false;
    };
    checkpoint(save, stats, floor, player_pos.or(stats.pos));
    true
}

/// Keep the latest safe player position available to menu checkpointing.
pub fn record_player_position(
    player: Query<&Transform, With<crate::game::player::Player>>,
    mut stats: ResMut<RunStats>,
) {
    if let Ok(tf) = player.single() {
        stats.pos = Some(tf.translation.truncate());
    }
}

fn checkpoint_snapshot(
    stats: &RunStats,
    floor: &crate::game::floor::FloorState,
    player_pos: Option<Vec2>,
) -> crate::save::RunSnapshot {
    let mut snap_stats = stats.clone();
    snap_stats.pos = player_pos;
    snap_stats.snapshot(&floor.tracker.cleared)
}

/// Pure kill accounting shared by the real system path: run kills and meta
/// total_kills advance together, exactly once per death event.
pub fn count_kill(stats: &mut RunStats, save: &mut SaveData) {
    stats.kills += 1;
    // counted towards meta immediately so kill achievements unlock mid-run;
    // run_ended must NOT add stats.kills again
    save.meta.total_kills += 1;
}

/// kill counting + vampirism upgrade
pub fn on_enemy_died(
    mut events: EventReader<EnemyDiedEvent>,
    mut stats: ResMut<RunStats>,
    mut save: ResMut<SaveData>,
    mut rng: ResMut<RunRng>,
    mut commands: Commands,
    assets: Res<GameAssets>,
) {
    for ev in events.read() {
        count_kill(&mut stats, &mut save);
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

/// Evaluate all cumulative achievements after counters change. The gameplay
/// system and the kill-path test both use this exact unlock routine.
fn unlock_eligible_achievements(
    save: &mut SaveData,
    signals: &crate::achievements::RunSignals,
    queue: &mut crate::achievements::ToastQueue,
) -> usize {
    let mut unlocked = 0;
    for id in 0..crate::save::ACH_COUNT {
        if id == 12 || save.ach.unlocked[id] {
            continue;
        }
        if crate::achievements::condition_met(id, &save.meta, signals) {
            crate::achievements::unlock(save, queue, id);
            unlocked += 1;
        }
    }
    unlocked
}

/// unlock achievements whose cumulative conditions are met (except the
/// per-floor no-damage feat, which is granted on floor clear / victory).
pub fn check_achievements(
    mut save: ResMut<SaveData>,
    signals: Res<crate::achievements::RunSignals>,
    mut queue: ResMut<crate::achievements::ToastQueue>,
    mut sfx: EventWriter<SfxEvent>,
) {
    let count = unlock_eligible_achievements(&mut save, &signals, &mut queue);
    for _ in 0..count {
        sfx.write(SfxEvent::new("achievement"));
    }
    if count > 0 {
        save::persist(&save);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::achievements::{RunSignals, ToastQueue};
    use crate::game::progression::RunStats;

    /// the real update path: kill events -> count_kill -> check conditions.
    /// Achievements 0/5/6/25 must unlock mid-run, without double counting.
    #[test]
    fn kill_achievements_unlock_during_the_run() {
        let mut save = SaveData::default();
        let mut stats = RunStats::new(1, &save.meta, 0);
        let sig = RunSignals::default();
        let mut queue = ToastQueue::default();
        for kill in 1..=500u32 {
            count_kill(&mut stats, &mut save);
            assert_eq!(save.meta.total_kills, kill, "no double counting");
            assert_eq!(stats.kills, kill);
            unlock_eligible_achievements(&mut save, &sig, &mut queue);
            if kill == 1 {
                assert!(save.ach.unlocked[0], "first blood at kill 1");
            }
            if kill == 25 {
                assert!(save.ach.unlocked[5], "reaper at kill 25");
            }
            if kill == 100 {
                assert!(save.ach.unlocked[6], "centurion at kill 100");
            }
            if kill == 500 {
                assert!(save.ach.unlocked[25], "butcher at kill 500");
            }
        }
        // run end must not add the run kills to the meta counter again
        assert_eq!(save.meta.total_kills, 500);
        assert_eq!(queue.0.len(), 4);
    }

    #[test]
    fn daily_record_has_no_pet() {
        let mut save = SaveData::default();
        save.meta.pet = Some(0);
        let mut stats = RunStats::new(1, &save.meta, 0);
        stats.daily = 5;
        let record = RunRecord {
            hero: stats.hero,
            pet: save.meta.pet.filter(|_| stats.daily == 0),
            weapons: stats.weapons,
            upgrades: stats.upgrades.to_vec(),
            floor: stats.floor,
            kills: stats.kills,
            coins: stats.coins,
            time: stats.elapsed,
            victory: false,
            daily: stats.daily,
        };
        assert_eq!(record.pet, None);
        stats.daily = 0;
        assert_eq!(save.meta.pet.filter(|_| stats.daily == 0), Some(0));
    }

    #[test]
    fn checkpoint_keeps_position_and_cleared_rooms() {
        let mut save = SaveData::default();
        let mut stats = RunStats::new(7, &save.meta, 2);
        stats.opened_chests.extend([2, 1001, 2003, 4004, 3001]);
        let mut floor = crate::game::floor::FloorState {
            layout: crate::game::dungeon::generate(7),
            tracker: Default::default(),
            doors_open: vec![],
            active_room: None,
            pending_close: None,
            chest_counter: 0,
            biome: 0,
            visited: Default::default(),
            waves: Default::default(),
        };
        floor.tracker.mark_cleared(2);
        let pos = Vec2::new(123.0, -45.0);
        // write to a temp file instead of the real save
        let p = std::env::temp_dir().join(format!("gc_ckpt_{}.json", std::process::id()));
        save.run = Some(checkpoint_snapshot(&stats, &floor, Some(pos)));
        save::save_to(&p, &save).unwrap();
        let loaded = save::load_from(&p);
        let snap = loaded.run.unwrap();
        assert_eq!(snap.pos, Some([123.0, -45.0]));
        assert!(snap.cleared.contains(&2));
        for marker in [2, 1001, 2003, 4004, 3001] {
            assert!(
                snap.opened_chests.contains(&marker),
                "missing marker {marker}"
            );
        }
        let back = RunStats::from_snapshot(&snap);
        assert_eq!(back.pos, Some(pos));
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn active_checkpoint_is_skipped_without_a_run_or_floor() {
        let mut save = SaveData::default();
        assert!(!checkpoint_if_active(&mut save, None, None, None));
        assert!(save.run.is_none());
    }
}
