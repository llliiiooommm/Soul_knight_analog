//! Coins, hearts, weapon drops, chests, portal and E-interactions.

use crate::assets::GameAssets;
use crate::audio::SfxEvent;
use crate::config::*;
use crate::game::floor::FloorGrid;
use crate::game::player::Player;
use crate::game::progression::RunStats;
use crate::game::weapons::WEAPONS;
use crate::game::{NextFloorEvent, OfferUpgradeEvent, RunRng};
use crate::states::{FloorEntity, RunEntity};
use bevy::prelude::*;
use rand::Rng;

#[derive(Resource, Default)]
pub struct HudHint(pub String);

#[derive(Component)]
pub struct Coin {
    pub vel: Vec2,
}

#[derive(Component)]
pub struct Heart;

#[derive(Component)]
pub struct WeaponPickup {
    pub weapon: usize,
    pub base_y: f32,
    pub bob: f32,
}

#[derive(Component)]
pub struct Chest {
    pub id: usize,
    pub kind: u8,
    pub opened: bool,
    pub room: usize,
}

#[derive(Component)]
pub struct Portal;

fn icon_sprite(assets: &GameAssets, name: &str) -> Sprite {
    let (image, atlas) = assets.icon_atlas(name);
    Sprite {
        image,
        texture_atlas: Some(atlas),
        ..default()
    }
}

pub fn spawn_coins(
    commands: &mut Commands,
    assets: &GameAssets,
    pos: Vec2,
    n: u32,
    rng: &mut impl Rng,
) {
    for _ in 0..n {
        let a = rng.gen_range(0.0..std::f32::consts::TAU);
        let vel = Vec2::new(a.cos(), a.sin()) * rng.gen_range(30.0..80.0);
        commands.spawn((
            icon_sprite(assets, "coin_gold"),
            Transform::from_xyz(pos.x, pos.y, Z_PICKUP),
            Coin { vel },
            RunEntity,
            FloorEntity,
        ));
    }
}

pub fn spawn_heart(commands: &mut Commands, assets: &GameAssets, pos: Vec2) {
    commands.spawn((
        Sprite::from_image(assets.gun(0)),
        Transform::from_xyz(pos.x, pos.y, Z_PICKUP),
        Heart,
        RunEntity,
        FloorEntity,
    ));
}

pub fn spawn_weapon_pickup(commands: &mut Commands, assets: &GameAssets, pos: Vec2, weapon: usize) {
    commands.spawn((
        crate::game::player::gun_sprite(assets, weapon),
        Transform::from_xyz(pos.x, pos.y, Z_PICKUP).with_scale(Vec3::splat(WEAPON_HOLD_SCALE)),
        WeaponPickup {
            weapon,
            base_y: pos.y,
            bob: 0.0,
        },
        RunEntity,
        FloorEntity,
    ));
}

pub fn chest_tile(kind: u8, opened: bool) -> &'static str {
    match (kind, opened) {
        (0, false) => "chest_wood",
        (0, true) => "chest_wood_open",
        (1, false) => "chest_iron",
        (1, true) => "chest_iron_open",
        (_, false) => "chest_gold",
        (_, true) => "chest_gold_open",
    }
}

pub fn spawn_chest(
    commands: &mut Commands,
    assets: &GameAssets,
    grid: &mut FloorGrid,
    tile: (i32, i32),
    kind: u8,
    id: usize,
    opened: bool,
    room: usize,
) {
    let p = crate::game::dungeon::tile_center(tile.0, tile.1);
    grid.set_solid(tile.0, tile.1, true);
    commands.spawn((
        Sprite {
            image: assets.dungeon.image.clone(),
            texture_atlas: Some(TextureAtlas {
                layout: assets.dungeon.layout.clone(),
                index: assets.dungeon.id(chest_tile(kind, opened)),
            }),
            ..default()
        },
        Transform::from_xyz(p.x, p.y, Z_PROP),
        Chest {
            id,
            kind,
            opened,
            room,
        },
        RunEntity,
        FloorEntity,
    ));
}

/// Pick a nearby open tile for a revealed mimic, biased away from the player.
/// Returning None lets a chest use its ordinary payout if the room is packed.
fn safe_mimic_position(grid: &FloorGrid, chest: Vec2, player: Vec2) -> Option<Vec2> {
    let away = (chest - player).try_normalize().unwrap_or(Vec2::X);
    let (cx, cy) = crate::game::dungeon::world_to_tile(chest);
    let min_player_gap = PLAYER_RADIUS + 6.0 + 4.0;
    let mut best: Option<(f32, Vec2)> = None;
    for ty in cy - 4..=cy + 4 {
        for tx in cx - 4..=cx + 4 {
            let pos = crate::game::dungeon::tile_center(tx, ty);
            if grid.box_blocked(pos.x, pos.y, 5.0) || (pos - player).length() < min_player_gap {
                continue;
            }
            let offset = pos - chest;
            let score = offset.length_squared() - offset.dot(away) * 20.0;
            if best.is_none_or(|(best_score, _)| score < best_score) {
                best = Some((score, pos));
            }
        }
    }
    best.map(|(_, pos)| pos)
}

pub fn spawn_portal(commands: &mut Commands, assets: &GameAssets, pos: Vec2) {
    commands
        .spawn((
            Sprite {
                image: assets.dungeon.image.clone(),
                texture_atlas: Some(TextureAtlas {
                    layout: assets.dungeon.layout.clone(),
                    index: assets.dungeon.id("stairs_down"),
                }),
                ..default()
            },
            Transform::from_xyz(pos.x, pos.y, Z_DECAL + 0.2),
            Portal,
            RunEntity,
            FloorEntity,
        ))
        .with_children(|p| {
            if let Some(fx) = assets.effects.get("pickup_sparkle") {
                p.spawn((
                    Sprite {
                        image: fx.image.clone(),
                        texture_atlas: Some(TextureAtlas {
                            layout: fx.layout.clone(),
                            index: 0,
                        }),
                        ..default()
                    },
                    Transform::from_xyz(0.0, 4.0, 0.3),
                    crate::anim::AnimState::effect("pickup_sparkle", "loop"),
                ));
            }
        });
}

pub fn coin_magnet(
    time: Res<Time>,
    mut stats: ResMut<RunStats>,
    mut save: ResMut<crate::save::SaveData>,
    player_q: Query<&Transform, With<Player>>,
    mut q: Query<(Entity, &mut Coin, &mut Transform), Without<Player>>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut sfx: EventWriter<SfxEvent>,
) {
    let Ok(player) = player_q.single() else {
        return;
    };
    let pp = player.translation.truncate();
    let dt = time.delta_secs().min(0.05);
    let magnet = stats.magnet();
    for (e, mut coin, mut tf) in &mut q {
        let pos = tf.translation.truncate();
        let d = pp - pos;
        let dist = d.length();
        coin.vel *= (-4.0 * dt).exp();
        let mut new = pos + coin.vel * dt;
        if dist < magnet {
            new = new.lerp(pp, (1.0 - (-10.0 * dt).exp()).min(1.0));
        }
        tf.translation.x = new.x;
        tf.translation.y = new.y;
        if dist < 9.0 {
            stats.coins += 1;
            save.meta.coins_total += 1;
            sfx.write(SfxEvent::new("coin"));
            crate::anim::spawn_effect(
                &mut commands,
                &assets,
                "coin_glint",
                "loop",
                pos,
                0.8,
                Color::WHITE,
            );
            commands.entity(e).despawn();
        }
    }
}

pub fn heart_pickup(
    mut stats: ResMut<RunStats>,
    player_q: Query<&Transform, With<Player>>,
    q: Query<(Entity, &Transform), With<Heart>>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut sfx: EventWriter<SfxEvent>,
) {
    let Ok(player) = player_q.single() else {
        return;
    };
    let pp = player.translation.truncate();
    for (e, tf) in &q {
        if (tf.translation.truncate() - pp).length() < 10.0 && stats.hp < stats.max_hp {
            stats.hp = (stats.hp + 2).min(stats.max_hp);
            sfx.write(SfxEvent::new("heal"));
            crate::anim::spawn_effect(
                &mut commands,
                &assets,
                "heal_sparkle",
                "loop",
                pp,
                1.0,
                Color::WHITE,
            );
            commands.entity(e).despawn();
        }
    }
}

pub fn weapon_bob(time: Res<Time>, mut q: Query<(&mut WeaponPickup, &mut Transform)>) {
    for (mut w, mut tf) in &mut q {
        w.bob += time.delta_secs();
        tf.translation.y = w.base_y + (w.bob * 3.0).sin() * 2.0;
    }
}

pub fn interact(
    keys: Res<ButtonInput<KeyCode>>,
    keymap: Res<KeyMap>,
    mut stats: ResMut<RunStats>,
    mut save: ResMut<crate::save::SaveData>,
    mut rng: ResMut<RunRng>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    player_q: Query<&Transform, With<Player>>,
    mut chest_q: Query<(Entity, &mut Chest, &Transform, &mut Sprite)>,
    weapon_q: Query<(Entity, &WeaponPickup, &Transform)>,
    portal_q: Query<&Transform, With<Portal>>,
    mut hint: ResMut<HudHint>,
    mut events: ParamSet<(
        EventWriter<SfxEvent>,
        EventWriter<NextFloorEvent>,
        EventWriter<OfferUpgradeEvent>,
    )>,
    mut grid: ResMut<FloorGrid>,
    floor: Res<crate::game::floor::FloorState>,
) {
    hint.0.clear();
    let Ok(player) = player_q.single() else {
        return;
    };
    let pp = player.translation.truncate();
    let pressed = keys.just_pressed(keymap.interact);

    // nearest interactable wins
    let mut best: Option<(f32, u8, Entity)> = None;
    for (e, chest, tf, _) in &chest_q {
        if chest.opened {
            continue;
        }
        let d = (tf.translation.truncate() - pp).length();
        if d < INTERACT_RANGE && best.map(|b| d < b.0).unwrap_or(true) {
            best = Some((d, 0, e));
        }
    }
    for (e, w, tf) in &weapon_q {
        let d = (tf.translation.truncate() - pp).length();
        if d < INTERACT_RANGE && best.map(|b| d < b.0).unwrap_or(true) {
            best = Some((d, 1, e));
            let _ = w;
        }
    }
    for tf in &portal_q {
        let d = (tf.translation.truncate() - pp).length();
        if d < INTERACT_RANGE && best.map(|b| d < b.0).unwrap_or(true) {
            best = Some((d, 2, Entity::PLACEHOLDER));
        }
    }
    let Some((_, kind, e)) = best else { return };
    match kind {
        0 => {
            hint.0 = "E — открыть сундук".to_string();
            if pressed {
                if let Ok((_, mut chest, tf, mut sprite)) = chest_q.get_mut(e) {
                    chest.opened = true;
                    save.meta.chests_opened += 1;
                    stats.opened_chests.push(chest.id);
                    let pos = tf.translation.truncate();
                    // some wooden and iron chests bite back: the mimic reveals
                    // itself with a shake/transform animation and a safe window
                    // before its first (telegraphed) lunge
                    if chest.kind < 2 && rng.0.gen_bool(0.12) {
                        let (tx, ty) = crate::game::dungeon::world_to_tile(pos);
                        grid.set_solid(tx, ty, false);
                        if let Some(mimic_pos) = safe_mimic_position(&grid, pos, pp) {
                            let mimic = crate::game::enemies::spawn_enemy(
                                &mut commands,
                                &assets,
                                crate::game::enemies::MIMIC,
                                mimic_pos,
                                chest.room,
                                stats.floor,
                                &mut rng.0,
                                true,
                            );
                            commands.entity(mimic).insert((
                                crate::game::enemies::MimicReveal {
                                    t: 0.0,
                                    origin: mimic_pos,
                                },
                                crate::game::enemies::MimicFirstAttackPending,
                                crate::game::floor::RoomKill(chest.room),
                            ));
                            crate::anim::spawn_effect(
                                &mut commands,
                                &assets,
                                "smoke_puff",
                                "puff",
                                mimic_pos,
                                1.5,
                                Color::WHITE,
                            );
                            commands.entity(e).despawn();
                            crate::run::checkpoint(&mut save, &stats, &floor, Some(pp));
                            events.p0().write(SfxEvent::new("boss_roar"));
                            return;
                        }
                        // Keep the opened chest's collision and normal payout
                        // when there is no safe nearby tile for a mimic.
                        grid.set_solid(tx, ty, true);
                    }
                    if let Some(atlas) = &mut sprite.texture_atlas {
                        atlas.index = assets.dungeon.id(chest_tile(chest.kind, true));
                    }
                    let coins = 3 + rng.0.gen_range(0..=4) + chest.kind as u32 * 3;
                    spawn_coins(&mut commands, &assets, pos, coins, &mut rng.0);
                    if rng.0.gen_bool(0.3) {
                        spawn_heart(&mut commands, &assets, pos + Vec2::new(12.0, 6.0));
                    }
                    if rng.0.gen_bool(0.3) {
                        let w = rng.0.gen_range(0..WEAPONS.len());
                        spawn_weapon_pickup(&mut commands, &assets, pos + Vec2::new(-12.0, 6.0), w);
                    }
                    if chest.kind == 2 {
                        events.p2().write(OfferUpgradeEvent);
                    }
                    crate::run::checkpoint(&mut save, &stats, &floor, Some(pp));
                    events.p0().write(SfxEvent::new("chest_open"));
                }
            }
        }
        1 => {
            if let Ok((_, w, _)) = weapon_q.get(e) {
                hint.0 = format!("E — подобрать «{}»", WEAPONS[w.weapon].name);
                if pressed {
                    let slot = stats.slot;
                    let old = stats.weapons[slot];
                    stats.weapons[slot] = w.weapon;
                    save.meta.weapons_picked += 1;
                    let pos = Vec2::new(0.0, 0.0);
                    if let Ok((_, _, tf)) = weapon_q.get(e) {
                        let p = tf.translation.truncate();
                        commands.entity(e).despawn();
                        if old != w.weapon {
                            spawn_weapon_pickup(&mut commands, &assets, p + pos, old);
                        }
                    }
                    events.p0().write(SfxEvent::new("click"));
                }
            }
        }
        _ => {
            hint.0 = "E — спуститься глубже".to_string();
            if pressed {
                events.p0().write(SfxEvent::new("stairs"));
                events.p1().write(NextFloorEvent);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mimic_appears_on_an_open_tile_outside_the_player_hit_radius() {
        let grid = FloorGrid {
            w: 12,
            h: 12,
            solid: vec![false; 12 * 12],
        };
        let chest = crate::game::dungeon::tile_center(6, 6);
        let player = chest;
        let mimic = safe_mimic_position(&grid, chest, player).unwrap();
        assert_ne!(mimic, chest);
        assert!((mimic - player).length() >= PLAYER_RADIUS + 10.0);
        assert!(!grid.box_blocked(mimic.x, mimic.y, 5.0));
    }
}
