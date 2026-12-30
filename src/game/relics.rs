//! Relics, secret stashes, caged prisoners, cursed deals and living decor.

use crate::anim::FxTtl;
use crate::assets::GameAssets;
use crate::audio::SfxEvent;
use crate::config::*;
use crate::game::bosses::Boss;
use crate::game::dungeon::{self, RoomKind};
use crate::game::elites::Elite;
use crate::game::enemies::{Dying, Enemy, Health};
use crate::game::floor::{FloorGrid, FloorState, TileAnim, BIOMES};
use crate::game::juice::spawn_popup;
use crate::game::pickups::{self, HudHint, Portal};
use crate::game::player::Player;
use crate::game::progression::RunStats;
use crate::game::projectiles::{ExplosionEvent, HitEnemyEvent};
use crate::game::{BossDiedEvent, EnemyDiedEvent, RunRng};
use crate::save::{SaveData, BESTIARY_SIZE};
use crate::states::{FloorEntity, RunEntity};
use crate::ui::{label, ui_panel, TEXT_GOLD, TEXT_MAIN};
use bevy::prelude::*;
use rand::rngs::StdRng;
use rand::Rng;

pub struct RelicDef {
    pub name: &'static str,
    pub desc: &'static str,
    pub icon: &'static str,
}

pub const CROWN: u8 = 0;
pub const RING: u8 = 1;
pub const FIRE_TRAIL: u8 = 2;
pub const PHOENIX: u8 = 3;
pub const SKULL: u8 = 4;
pub const HOURGLASS: u8 = 5;
pub const STORM: u8 = 6;
pub const HEART: u8 = 7;

pub const RELICS: [RelicDef; 8] = [
    RelicDef {
        name: "Корона жадности",
        desc: "враги роняют больше монет",
        icon: "crown",
    },
    RelicDef {
        name: "Кольцо вампира",
        desc: "каждые 10 убийств +1 ХП",
        icon: "ring_gold_ruby",
    },
    RelicDef {
        name: "Огненный след",
        desc: "рывок оставляет пламя",
        icon: "rune_fire",
    },
    RelicDef {
        name: "Перо феникса",
        desc: "один раз воскрешает",
        icon: "feather",
    },
    RelicDef {
        name: "Череп охотника",
        desc: "+30% урона боссам и элите",
        icon: "skull",
    },
    RelicDef {
        name: "Песочные часы",
        desc: "способность на 35% чаще",
        icon: "hourglass",
    },
    RelicDef {
        name: "Камень грозы",
        desc: "убийства бьют молнией",
        icon: "rune_storm",
    },
    RelicDef {
        name: "Взрывное сердце",
        desc: "враги взрываются",
        icon: "gem_heart_locket",
    },
];

#[derive(Component)]
pub struct RelicDrop {
    pub id: u8,
}
#[derive(Component)]
pub struct Flame {
    pub tick: f32,
}
#[derive(Component)]
pub struct Cage {
    pub room: usize,
}
#[derive(Component)]
pub struct Cracked;
#[derive(Component)]
pub struct Obelisk;

/// UI card with the exact curse terms, shown while the player stands at the
/// obelisk and has not accepted the deal yet (one at a time).
#[derive(Component)]
pub struct DealCard;

fn deal_card_plan(near: bool, accepted: bool, existing: usize) -> (bool, usize) {
    let target = usize::from(near && !accepted);
    (existing < target, existing.saturating_sub(target))
}

/// ids stored in `opened_chests` so freed prisoners stay free
const CAGE_ID: usize = 3000;
const SECRET_ID: usize = 4000;

/// A deal can only be offered when there is a later floor to pay its relic.
fn can_offer_cursed_deal(floor: u8) -> bool {
    floor.saturating_add(2) < TOTAL_FLOORS
}

fn icon_sprite(assets: &GameAssets, name: &str) -> Sprite {
    let (image, atlas) = assets.icon_atlas(name);
    Sprite {
        image,
        texture_atlas: Some(atlas),
        ..default()
    }
}

fn tile(commands: &mut Commands, assets: &GameAssets, name: &str, pos: Vec2, z: f32) -> Entity {
    commands
        .spawn((
            Sprite {
                image: assets.dungeon.image.clone(),
                texture_atlas: Some(TextureAtlas {
                    layout: assets.dungeon.layout.clone(),
                    index: assets.dungeon.id(name),
                }),
                ..default()
            },
            Transform::from_xyz(pos.x, pos.y, z),
            RunEntity,
            FloorEntity,
        ))
        .id()
}

/// a random relic the hero does not have yet
pub fn random_relic(owned: &[u8], rng: &mut StdRng) -> Option<u8> {
    let pool: Vec<u8> = (0..RELICS.len() as u8)
        .filter(|i| !owned.contains(i))
        .collect();
    if pool.is_empty() {
        None
    } else {
        Some(pool[rng.gen_range(0..pool.len())])
    }
}

pub fn spawn_relic(commands: &mut Commands, assets: &GameAssets, pos: Vec2, id: u8) {
    let sprite = icon_sprite(assets, RELICS[id as usize].icon);
    commands.spawn((
        sprite,
        Transform::from_xyz(pos.x, pos.y, Z_PICKUP + 0.2),
        RelicDrop { id },
        RunEntity,
        FloorEntity,
    ));
    crate::anim::spawn_effect(
        commands,
        assets,
        "level_up",
        "burst",
        pos,
        1.0,
        Color::WHITE,
    );
}

/// decor, prisoner cage, cracked stone: called after the floor is built
pub fn decorate_floor(
    commands: &mut Commands,
    assets: &GameAssets,
    stats: &RunStats,
    state: &FloorState,
    grid: &FloorGrid,
    rng: &mut StdRng,
) {
    let forest = BIOMES[state.biome].forest;
    let mut combat = vec![];
    for room in &state.layout.rooms {
        let (x0, y0, x1, _) = dungeon::room_rect(room);
        let cx = (x0 + x1) / 2;
        if room.kind == RoomKind::Combat {
            combat.push(room.id);
        }
        if forest || BIOMES[state.biome].cave {
            continue;
        }
        tile(
            commands,
            assets,
            "cobweb_tl",
            dungeon::tile_center(x0, y0),
            Z_DECAL,
        );
        tile(
            commands,
            assets,
            "cobweb_tr",
            dungeon::tile_center(x1, y0),
            Z_DECAL,
        );
        if rng.gen_bool(0.5) {
            let e = tile(
                commands,
                assets,
                "candles",
                dungeon::tile_center(x0 + 1, y0),
                Z_DECAL,
            );
            commands.entity(e).insert(TileAnim {
                frames: vec![
                    assets.dungeon.id("candles"),
                    assets.dungeon.id("candles_f1"),
                    assets.dungeon.id("candles_f2"),
                ],
                fps: 6.0,
                t: rng.gen_range(0.0..1.0),
            });
        }
        if room.kind == RoomKind::Boss {
            // a throne and banners for the master of the floor
            tile(
                commands,
                assets,
                "throne_top",
                dungeon::tile_center(cx, y0 - 1),
                Z_WALL + 0.2,
            );
            tile(
                commands,
                assets,
                "throne_bottom",
                dungeon::tile_center(cx, y0),
                Z_DECAL,
            );
            for dx in [-4, -2, 2, 4] {
                let name = if dx % 4 == 0 {
                    "banner_skull"
                } else {
                    "banner_red"
                };
                tile(
                    commands,
                    assets,
                    name,
                    dungeon::tile_center(cx + dx, y0 - 1),
                    Z_WALL + 0.1,
                );
            }
        }
    }
    if forest {
        // shallow pools that splash underfoot
        let frames: Vec<usize> = (0..4)
            .map(|i| assets.nature.id(&format!("water_anim_{i}")))
            .collect();
        for room in &state.layout.rooms {
            let (x0, y0, x1, y1) = dungeon::room_rect(room);
            for _ in 0..rng.gen_range(1..=3) {
                let (tx, ty) = (rng.gen_range(x0 + 1..x1), rng.gen_range(y0 + 1..y1));
                for dx in 0..2 {
                    if grid.is_solid(tx + dx, ty) {
                        continue;
                    }
                    let p = dungeon::tile_center(tx + dx, ty);
                    commands.spawn((
                        Sprite {
                            image: assets.nature.image.clone(),
                            texture_atlas: Some(TextureAtlas {
                                layout: assets.nature.layout.clone(),
                                index: frames[0],
                            }),
                            ..default()
                        },
                        Transform::from_xyz(p.x, p.y, Z_DECAL),
                        TileAnim {
                            frames: frames.clone(),
                            fps: 4.0,
                            t: 0.0,
                        },
                        crate::game::juice::Water,
                        RunEntity,
                        FloorEntity,
                    ));
                }
            }
        }
    }
    if combat.is_empty() {
        return;
    }
    let free_in = |id: usize, rng: &mut StdRng| -> Option<Vec2> {
        let (x0, y0, x1, y1) = dungeon::room_rect(&state.layout.rooms[id]);
        for _ in 0..30 {
            let (tx, ty) = (rng.gen_range(x0 + 1..x1), rng.gen_range(y0 + 1..y1));
            if !grid.is_solid(tx, ty) {
                return Some(dungeon::tile_center(tx, ty));
            }
        }
        None
    };
    // one prisoner per act, on its middle floor
    if stats.floor % 3 == 1 && stats.daily == 0 {
        let room = combat[rng.gen_range(0..combat.len())];
        if !stats.opened_chests.contains(&(CAGE_ID + room)) {
            if let Some(pos) = free_in(room, &mut *rng) {
                let e = tile(commands, assets, "cage", pos, Z_PICKUP);
                commands.entity(e).insert(Cage { room });
                crate::anim::spawn_character(
                    commands,
                    assets,
                    "villager",
                    pos,
                    Z_PICKUP - 0.1,
                    1.0,
                );
            }
        }
    }
    // a cracked stone hides a stash: blow it up (a barrel waits nearby)
    let room = combat[rng.gen_range(0..combat.len())];
    if !stats.opened_chests.contains(&(SECRET_ID + room)) {
        if let Some(pos) = free_in(room, &mut *rng) {
            let e = tile(commands, assets, "pillar_broken", pos, Z_PROP + 0.1);
            commands.entity(e).insert(Cracked);
            let barrel = tile(
                commands,
                assets,
                "barrel",
                pos + Vec2::new(16.0, 0.0),
                Z_PROP,
            );
            commands
                .entity(barrel)
                .insert(crate::game::extras::Barrel { fuse: None })
                .entry::<Sprite>()
                .and_modify(|mut s| s.color = Color::srgb(1.0, 0.4, 0.3));
        }
    }
}

pub fn relic_pickup(
    keys: Res<ButtonInput<KeyCode>>,
    keymap: Res<KeyMap>,
    mut stats: ResMut<RunStats>,
    mut save: ResMut<SaveData>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    player_q: Query<&Transform, With<Player>>,
    drops: Query<(Entity, &RelicDrop, &Transform)>,
    mut hint: ResMut<HudHint>,
    mut sfx: EventWriter<SfxEvent>,
) {
    let Ok(player) = player_q.single() else {
        return;
    };
    let pp = player.translation.truncate();
    for (e, drop, tf) in &drops {
        if (tf.translation.truncate() - pp).length() > 20.0 {
            continue;
        }
        let def = &RELICS[drop.id as usize];
        hint.0 = format!("E — {}: {}", def.name, def.desc);
        if keys.just_pressed(keymap.interact) && !stats.relics.contains(&drop.id) {
            stats.relics.push(drop.id);
            save.meta.relics_found += 1;
            spawn_popup(
                &mut commands,
                &assets,
                pp + Vec2::new(0.0, 18.0),
                def.name,
                Color::srgb(1.0, 0.85, 0.3),
            );
            commands.entity(e).despawn();
            sfx.write(SfxEvent::new("achievement"));
            break;
        }
    }
}

/// kill-triggered relics, quest counters, boss relic drops
pub fn relic_effects(
    mut stats: ResMut<RunStats>,
    mut save: ResMut<SaveData>,
    mut rng: ResMut<RunRng>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut died: EventReader<EnemyDiedEvent>,
    mut boss_died: EventReader<BossDiedEvent>,
    enemies: Query<(Entity, &Transform, &Enemy), Without<Dying>>,
    mut hits: EventWriter<HitEnemyEvent>,
    mut explosions: EventWriter<ExplosionEvent>,
    mut ring: Local<u32>,
) {
    let power = 1.0 + 0.1 * stats.floor as f32;
    for ev in died.read() {
        if save.meta.bestiary.len() < BESTIARY_SIZE {
            save.meta.bestiary.resize(BESTIARY_SIZE, 0);
        }
        if ev.def < save.meta.bestiary.len() {
            save.meta.bestiary[ev.def] += 1;
        }
        if ev.def == crate::game::enemies::MIMIC {
            save.meta.mimics += 1;
        }
        if stats.relics.contains(&CROWN) && rng.0.gen_bool(0.5) {
            pickups::spawn_coins(&mut commands, &assets, ev.pos, 1, &mut rng.0);
        }
        if stats.relics.contains(&RING) {
            *ring += 1;
            if *ring >= 10 {
                *ring = 0;
                stats.hp = (stats.hp + 1).min(stats.max_hp);
            }
        }
        if stats.relics.contains(&STORM) && rng.0.gen_bool(0.25) {
            let next = enemies.iter().find(|(_, t, en)| {
                en.active && (t.translation.truncate() - ev.pos).length() < 90.0
            });
            if let Some((target, t, _)) = next {
                hits.write(HitEnemyEvent {
                    target,
                    damage: 9.0 * power,
                    dir: Vec2::ZERO,
                    knockback: 0.0,
                    procs: false,
                });
                crate::anim::spawn_effect(
                    &mut commands,
                    &assets,
                    "lightning_strike",
                    "strike",
                    t.translation.truncate(),
                    1.2,
                    Color::WHITE,
                );
            }
        }
        if stats.relics.contains(&HEART) {
            explosions.write(ExplosionEvent {
                pos: ev.pos,
                radius: 26.0,
                damage: 6.0 * power,
            });
        }
    }
    for ev in boss_died.read() {
        let kind = crate::game::bosses::BOSS_DEFS.len();
        let idx = crate::game::enemies::ENEMY_DEFS.len() + (stats.floor / 3) as usize % kind;
        if idx < save.meta.bestiary.len() {
            save.meta.bestiary[idx] += 1;
        }
        if let Some(id) = random_relic(&stats.relics, &mut rng.0) {
            spawn_relic(&mut commands, &assets, ev.pos + Vec2::new(24.0, 0.0), id);
        }
    }
}

/// hunter's skull: extra damage to bosses and elites
pub fn skull_bonus(
    stats: Res<RunStats>,
    mut hits: EventReader<HitEnemyEvent>,
    mut q: Query<(&mut Health, Has<Boss>, Has<Elite>), Without<Dying>>,
) {
    for h in hits.read() {
        if !stats.relics.contains(&SKULL) {
            continue;
        }
        if let Ok((mut hp, boss, elite)) = q.get_mut(h.target) {
            if boss || elite {
                hp.cur -= h.damage * 0.3;
            }
        }
    }
}

pub fn fire_trail(
    time: Res<Time>,
    stats: Res<RunStats>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    player_q: Query<(&Player, &Transform)>,
    mut flames: Query<(&mut Flame, &Transform), Without<Player>>,
    enemies: Query<(Entity, &Transform, &Enemy), Without<Dying>>,
    mut hits: EventWriter<HitEnemyEvent>,
    mut last: Local<Vec2>,
) {
    if let Ok((pl, tf)) = player_q.single() {
        let pos = tf.translation.truncate();
        if stats.relics.contains(&FIRE_TRAIL) && pl.dash_t > 0.0 && (pos - *last).length() > 9.0 {
            *last = pos;
            if let Some(e) = crate::anim::spawn_effect(
                &mut commands,
                &assets,
                "status_burn",
                "loop",
                pos,
                1.3,
                Color::WHITE,
            ) {
                commands.entity(e).insert((Flame { tick: 0.0 }, FxTtl(1.6)));
            }
        }
    }
    let dt = time.delta_secs();
    for (mut flame, tf) in &mut flames {
        flame.tick -= dt;
        if flame.tick > 0.0 {
            continue;
        }
        flame.tick = 0.35;
        let pos = tf.translation.truncate();
        for (e, t, en) in &enemies {
            if en.active && (t.translation.truncate() - pos).length() < 12.0 {
                hits.write(HitEnemyEvent {
                    target: e,
                    damage: 4.0 + stats.floor as f32 * 0.4,
                    dir: Vec2::ZERO,
                    knockback: 0.0,
                    procs: false,
                });
            }
        }
    }
}

/// blasts shatter cracked stones and reveal the stash
pub fn break_cracked(
    mut explosions: EventReader<ExplosionEvent>,
    mut stats: ResMut<RunStats>,
    mut save: ResMut<SaveData>,
    mut rng: ResMut<RunRng>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    state: Res<FloorState>,
    cracked: Query<(Entity, &Transform), With<Cracked>>,
    mut sfx: EventWriter<SfxEvent>,
) {
    let blasts: Vec<(Vec2, f32)> = explosions.read().map(|e| (e.pos, e.radius)).collect();
    let mut broke_secret = false;
    for (e, tf) in &cracked {
        let pos = tf.translation.truncate();
        if !blasts.iter().any(|(p, r)| (*p - pos).length() < r + 10.0) {
            continue;
        }
        commands.entity(e).despawn();
        broke_secret = true;
        save.meta.secrets += 1;
        let room = state
            .layout
            .rooms
            .iter()
            .find(|r| {
                let (x0, y0, x1, y1) = dungeon::room_rect(r);
                let (tx, ty) = dungeon::world_to_tile(pos);
                tx >= x0 && tx <= x1 && ty >= y0 && ty <= y1
            })
            .map_or(0, |r| r.id);
        stats.opened_chests.push(SECRET_ID + room);
        pickups::spawn_coins(&mut commands, &assets, pos, 12, &mut rng.0);
        if let Some(id) = random_relic(&stats.relics, &mut rng.0) {
            spawn_relic(&mut commands, &assets, pos, id);
        }
        spawn_popup(
            &mut commands,
            &assets,
            pos + Vec2::new(0.0, 14.0),
            "Тайник!",
            Color::srgb(0.6, 1.0, 0.9),
        );
        sfx.write(SfxEvent::new("chest_open"));
    }
    if broke_secret {
        crate::run::checkpoint(&mut save, &stats, &state, stats.pos);
    }
}

/// free prisoners after the room is safe, and strike cursed deals
pub fn interact_extras(
    keys: Res<ButtonInput<KeyCode>>,
    keymap: Res<KeyMap>,
    mut stats: ResMut<RunStats>,
    mut save: ResMut<SaveData>,
    state: Res<FloorState>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    player_q: Query<&Transform, With<Player>>,
    cages: Query<(Entity, &Cage, &Transform)>,
    obelisks: Query<(Entity, &Transform), With<Obelisk>>,
    cards: Query<Entity, With<DealCard>>,
    mut hint: ResMut<HudHint>,
    mut sfx: EventWriter<SfxEvent>,
) {
    let Ok(player) = player_q.single() else {
        for e in &cards {
            commands.entity(e).despawn();
        }
        return;
    };
    let pp = player.translation.truncate();
    let near_deal = obelisks
        .iter()
        .any(|(_, tf)| (tf.translation.truncate() - pp).length() <= 22.0);
    let mut card_entities: Vec<Entity> = cards.iter().collect();
    card_entities.sort_by_key(|e| e.index());
    let (need_card, remove_count) =
        deal_card_plan(near_deal, stats.deal || stats.cursed, card_entities.len());
    for e in card_entities.iter().take(remove_count) {
        commands.entity(*e).despawn();
    }
    for (e, cage, tf) in &cages {
        if (tf.translation.truncate() - pp).length() > 24.0 {
            continue;
        }
        if !state.tracker.cleared.contains(&cage.room) {
            hint.0 = "Сначала зачистите комнату".to_string();
            continue;
        }
        hint.0 = "E — освободить пленника".to_string();
        if keys.just_pressed(keymap.interact) {
            save.meta.rescued += 1;
            stats.coins += 20;
            stats.opened_chests.push(CAGE_ID + cage.room);
            // persist right away: a crash must not undo the rescue, and the
            // CAGE_ID marker keeps this cell from paying out a second time
            crate::run::checkpoint(&mut save, &stats, &state, Some(pp));
            spawn_popup(
                &mut commands,
                &assets,
                pp + Vec2::new(0.0, 18.0),
                "Спасибо! Жду в деревне",
                Color::srgb(0.7, 1.0, 0.6),
            );
            commands.entity(e).despawn();
            sfx.write(SfxEvent::new("door_open"));
        }
    }
    for (e, tf) in &obelisks {
        if (tf.translation.truncate() - pp).length() > 22.0 {
            continue;
        }
        if stats.deal || stats.cursed {
            hint.0 = "Проклятие уже принято".to_string();
            continue;
        }
        hint.0 = "E — принять проклятие (условия ниже)".to_string();
        // exact deal terms, shown BEFORE the player commits
        if need_card && !keys.just_pressed(keymap.interact) {
            let card = ui_panel(
                &mut commands,
                &assets,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(crate::config::HUD_RESERVE_BOTTOM + 10.0),
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    ..default()
                },
                false,
            );
            let lines = [
                (
                    "Сделка сейчас; проклятие начнётся со следующего этажа:",
                    TEXT_GOLD,
                ),
                ("· обычные враги двигаются на 25% быстрее", TEXT_MAIN),
                ("· базовый входящий урон игроку +1 до брони", TEXT_MAIN),
                ("· обычные враги дают вдвое больше монет", TEXT_MAIN),
                (
                    "· после зачистки этажа с проклятием на следующем",
                    TEXT_MAIN,
                ),
                (
                    "  этаже появится случайная ещё доступная реликвия",
                    TEXT_MAIN,
                ),
            ];
            let mut rows = vec![];
            for (text, color) in lines {
                let l = label(&mut commands, &assets, text, 13.0, color);
                rows.push(l);
            }
            commands.entity(card).insert(DealCard);
            commands.entity(card).add_children(&rows);
        }
        if keys.just_pressed(keymap.interact) {
            stats.deal = true;
            save.meta.deals += 1;
            for card in &card_entities {
                commands.entity(*card).despawn();
            }
            spawn_popup(
                &mut commands,
                &assets,
                pp + Vec2::new(0.0, 18.0),
                "Проклятие начнётся на следующем этаже",
                Color::srgb(0.8, 0.5, 1.0),
            );
            commands.entity(e).despawn();
            sfx.write(SfxEvent::new("boss_roar"));
        }
    }
}

/// every portal comes with an obelisk offering a cursed deal
pub fn spawn_obelisk(
    mut commands: Commands,
    assets: Res<GameAssets>,
    stats: Res<RunStats>,
    portals: Query<&Transform, Added<Portal>>,
) {
    for tf in &portals {
        if !can_offer_cursed_deal(stats.floor) {
            continue;
        }
        let pos = tf.translation.truncate() + Vec2::new(-44.0, 0.0);
        let e = tile(&mut commands, &assets, "altar_skull", pos, Z_PICKUP);
        commands.entity(e).insert(Obelisk);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursed_deal_is_hidden_when_its_relic_floor_does_not_exist() {
        assert!(can_offer_cursed_deal(TOTAL_FLOORS - 3));
        assert!(!can_offer_cursed_deal(TOTAL_FLOORS - 2));
        assert!(!can_offer_cursed_deal(TOTAL_FLOORS - 1));
    }

    #[test]
    fn deal_card_is_created_once_and_removed_outside_or_after_acceptance() {
        assert_eq!(deal_card_plan(true, false, 0), (true, 0));
        assert_eq!(deal_card_plan(true, false, 1), (false, 0));
        assert_eq!(deal_card_plan(true, false, 3), (false, 2));
        assert_eq!(deal_card_plan(false, false, 1), (false, 1));
        assert_eq!(deal_card_plan(true, true, 1), (false, 1));
    }
}

/// icons of collected relics in the HUD (relics are only ever added)
#[derive(Component)]
pub struct RelicRow(pub usize);

pub fn relic_hud(
    stats: Res<RunStats>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut rows: Query<(Entity, &mut RelicRow)>,
) {
    for (e, mut row) in &mut rows {
        for &id in stats.relics.iter().skip(row.0) {
            let icon = crate::ui::icon(&mut commands, &assets, RELICS[id as usize].icon, 26.0);
            commands.entity(e).add_child(icon);
        }
        row.0 = stats.relics.len();
    }
}
