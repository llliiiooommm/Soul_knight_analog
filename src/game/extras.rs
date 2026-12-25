//! Explosive powder barrels, the in-run merchant and bullet upgrade effects.

use crate::assets::GameAssets;
use crate::audio::SfxEvent;
use crate::config::*;
use crate::game::dungeon::{self, RoomKind};
use crate::game::elites::{self, Elite};
use crate::game::enemies::{Dying, Enemy, Health};
use crate::game::floor::{FloorGrid, FloorState};
use crate::game::pickups::{self, HudHint};
use crate::game::player::{gun_sprite, Player};
use crate::game::progression::RunStats;
use crate::game::projectiles::{ExplosionEvent, HitEnemyEvent, Projectile};
use crate::game::weapons::WEAPONS;
use crate::game::{DamagePlayerEvent, OfferUpgradeEvent, RunRng};
use crate::states::{FloorEntity, RunEntity};
use crate::ui::TEXT_GOLD;
use bevy::prelude::*;
use rand::rngs::StdRng;
use rand::Rng;

/// ids pushed into `opened_chests` so a bought item stays sold after "Continue"
const STALL_ID: usize = 1000;

#[derive(Component)]
pub struct Barrel {
    pub fuse: Option<f32>,
}

#[derive(Component)]
pub struct StallItem {
    pub slot: usize,
    pub price: u32,
    pub weapon: usize,
}

#[derive(Component)]
pub struct Burn {
    pub t: f32,
    pub tick: f32,
    pub damage: f32,
}

pub fn populate_floor(
    commands: &mut Commands,
    assets: &GameAssets,
    stats: &RunStats,
    state: &FloorState,
    grid: &FloorGrid,
    start: Vec2,
    rng: &mut StdRng,
) {
    for room in &state.layout.rooms {
        if room.kind != RoomKind::Combat || state.tracker.cleared.contains(&room.id) {
            continue;
        }
        let (x0, y0, x1, y1) = dungeon::room_rect(room);
        for _ in 0..rng.gen_range(1..=3) {
            let tx = rng.gen_range(x0 + 1..x1);
            let ty = rng.gen_range(y0 + 1..y1);
            if grid.is_solid(tx, ty) {
                continue;
            }
            let p = dungeon::tile_center(tx, ty);
            commands.spawn((
                Sprite {
                    image: assets.dungeon.image.clone(),
                    texture_atlas: Some(TextureAtlas {
                        layout: assets.dungeon.layout.clone(),
                        index: assets.dungeon.id("barrel"),
                    }),
                    color: Color::srgb(1.0, 0.4, 0.3),
                    ..default()
                },
                Transform::from_xyz(p.x, p.y, Z_PROP),
                Barrel { fuse: None },
                RunEntity,
                FloorEntity,
            ));
        }
    }
    if stats.floor > 0 {
        spawn_stall(commands, assets, stats, start, rng);
    }
}

/// merchant in the (safe) start room: heal, weapon, upgrade
fn spawn_stall(
    commands: &mut Commands,
    assets: &GameAssets,
    stats: &RunStats,
    center: Vec2,
    rng: &mut StdRng,
) {
    // the merchant's shadow and animation come from the shared character spawner
    crate::anim::spawn_character(
        commands,
        assets,
        "merchant",
        center + Vec2::new(0.0, 58.0),
        Z_PLAYER - 0.3,
        1.0,
    );
    let floor = stats.floor as u32;
    let weapon = rng.gen_range(1..WEAPONS.len());
    let goods = [
        (0usize, 12 + floor, -40.0),
        (1, 25 + 2 * floor, 0.0),
        (2, 40 + 3 * floor, 40.0),
    ];
    for (slot, price, x) in goods {
        if stats.opened_chests.contains(&(STALL_ID + slot)) {
            continue;
        }
        let sprite = if slot == 1 {
            gun_sprite(assets, weapon)
        } else {
            let name = if slot == 0 {
                "potion_flask_red"
            } else {
                "scroll_arcane"
            };
            let (image, atlas) = assets.icon_atlas(name);
            Sprite {
                image,
                texture_atlas: Some(atlas),
                ..default()
            }
        };
        let pos = center + Vec2::new(x, 36.0);
        commands
            .spawn((
                sprite,
                Transform::from_xyz(pos.x, pos.y, Z_PICKUP),
                StallItem {
                    slot,
                    price,
                    weapon,
                },
                RunEntity,
                FloorEntity,
            ))
            .with_children(|p| {
                p.spawn((
                    Text2d::new(format!("{price}")),
                    TextFont {
                        font: assets.font.clone(),
                        font_size: 24.0,
                        ..default()
                    },
                    TextColor(TEXT_GOLD),
                    Transform::from_xyz(0.0, -12.0, 0.1).with_scale(Vec3::splat(0.25)),
                ));
            });
    }
}

pub fn stall_interact(
    keys: Res<ButtonInput<KeyCode>>,
    keymap: Res<KeyMap>,
    mut stats: ResMut<RunStats>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    player_q: Query<&Transform, With<Player>>,
    items: Query<(Entity, &StallItem, &Transform)>,
    mut hint: ResMut<HudHint>,
    mut sfx: EventWriter<SfxEvent>,
    mut offer: EventWriter<OfferUpgradeEvent>,
) {
    let Ok(player) = player_q.single() else {
        return;
    };
    let pp = player.translation.truncate();
    let dist = |t: &Transform| (t.translation.truncate() - pp).length();
    let Some((e, item, tf)) = items
        .iter()
        .filter(|(_, _, t)| dist(t) < 22.0)
        .min_by(|a, b| dist(a.2).total_cmp(&dist(b.2)))
    else {
        return;
    };
    let what = match item.slot {
        0 => "лечение +4",
        1 => WEAPONS[item.weapon].name,
        _ => "усиление",
    };
    hint.0 = format!("E — купить: {what} ({} мон.)", item.price);
    if !keys.just_pressed(keymap.interact) || stats.coins < item.price {
        return;
    }
    match item.slot {
        0 => {
            if stats.hp >= stats.max_hp {
                return;
            }
            stats.hp = (stats.hp + 4).min(stats.max_hp);
        }
        1 => {
            let slot = stats.slot;
            let old = stats.weapons[slot];
            stats.weapons[slot] = item.weapon;
            if old != item.weapon {
                pickups::spawn_weapon_pickup(
                    &mut commands,
                    &assets,
                    tf.translation.truncate(),
                    old,
                );
            }
        }
        _ => {
            offer.write(OfferUpgradeEvent);
        }
    }
    stats.coins -= item.price;
    stats.opened_chests.push(STALL_ID + item.slot);
    commands.entity(e).despawn();
    sfx.write(SfxEvent::new("coin"));
}

fn segment_distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(0.0001)).clamp(0.0, 1.0);
    (a + ab * t - p).length()
}

pub fn barrels(
    time: Res<Time>,
    stats: Res<RunStats>,
    mut commands: Commands,
    proj_q: Query<(Entity, &Projectile, &Transform)>,
    mut barrel_q: Query<(Entity, &mut Barrel, &Transform)>,
    player_q: Query<&Transform, With<Player>>,
    mut explosions: EventWriter<ExplosionEvent>,
    mut dmg: EventWriter<DamagePlayerEvent>,
) {
    let dt = time.delta_secs().min(0.05);
    let mut blasts = vec![];
    let mut spent: Vec<Entity> = vec![];
    for (e, mut barrel, tf) in &mut barrel_q {
        let pos = tf.translation.truncate();
        if barrel.fuse.is_none() {
            for (pe, proj, ptf) in &proj_q {
                if spent.contains(&pe) {
                    continue;
                }
                let a = ptf.translation.truncate();
                if proj.from_player && segment_distance(pos, a, a + proj.vel * dt) < 9.0 {
                    barrel.fuse = Some(0.0);
                    if proj.pierce == 0 && proj.aoe <= 0.0 {
                        spent.push(pe);
                        commands.entity(pe).despawn();
                    }
                    break;
                }
            }
        }
        let Some(fuse) = barrel.fuse else {
            continue;
        };
        if fuse > dt {
            barrel.fuse = Some(fuse - dt);
            continue;
        }
        blasts.push(pos);
        explosions.write(ExplosionEvent {
            pos,
            radius: 40.0,
            damage: 30.0 * (1.0 + 0.15 * stats.floor as f32),
        });
        if player_q
            .single()
            .is_ok_and(|p| (p.translation.truncate() - pos).length() < 34.0)
        {
            dmg.write(DamagePlayerEvent {
                amount: 3,
                source: pos,
            });
        }
        commands.entity(e).despawn();
    }
    // chain reaction
    for (_, mut barrel, tf) in &mut barrel_q {
        let pos = tf.translation.truncate();
        if barrel.fuse.is_none() && blasts.iter().any(|b| {
            let d = (*b - pos).length();
            d > 1.0 && d < 48.0
        }) {
            barrel.fuse = Some(0.15);
        }
    }
}

/// burn / freeze / chain lightning rolled on every hit, plus burn ticks
pub fn bullet_effects(
    time: Res<Time>,
    stats: Res<RunStats>,
    mut rng: ResMut<RunRng>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut hits: EventReader<HitEnemyEvent>,
    mut q: Query<
        (
            Entity,
            &Transform,
            &mut Health,
            &mut Enemy,
            Option<&Elite>,
            Option<&mut Burn>,
        ),
        Without<Dying>,
    >,
) {
    let events: Vec<(Entity, f32)> = hits.read().map(|h| (h.target, h.damage)).collect();
    for (target, damage) in events {
        let Ok((_, tf, ..)) = q.get(target) else {
            continue;
        };
        let at = tf.translation.truncate();
        if rng.0.gen_bool(stats.burn_chance() as f64) {
            commands.entity(target).try_insert(Burn {
                t: 3.0,
                tick: 0.5,
                damage: damage * 0.2,
            });
        }
        if rng.0.gen_bool(stats.freeze_chance() as f64) {
            if let Ok((_, _, _, mut en, _, _)) = q.get_mut(target) {
                en.frozen_t = en.frozen_t.max(0.8);
            }
        }
        if rng.0.gen_bool(stats.chain_chance() as f64) {
            let other = q
                .iter()
                .filter(|(e, t, _, en, _, _)| {
                    *e != target && en.active && (t.translation.truncate() - at).length() < 60.0
                })
                .map(|(e, t, ..)| (e, t.translation.truncate()))
                .next();
            if let Some((o, p)) = other {
                if let Ok((_, _, mut hp, mut en, elite, _)) = q.get_mut(o) {
                    hp.cur -= damage * 0.6 * elites::mitigation(elite).0;
                    en.hurt_t = 0.12;
                }
                crate::anim::spawn_effect(
                    &mut commands,
                    &assets,
                    "lightning_strike",
                    "strike",
                    p,
                    1.0,
                    Color::WHITE,
                );
            }
        }
    }
    let dt = time.delta_secs().min(0.05);
    for (e, tf, mut hp, _, elite, burn) in &mut q {
        let Some(mut burn) = burn else {
            continue;
        };
        burn.t -= dt;
        burn.tick -= dt;
        if burn.tick <= 0.0 {
            burn.tick = 0.5;
            hp.cur -= burn.damage * elites::mitigation(elite).0;
            crate::anim::spawn_effect(
                &mut commands,
                &assets,
                "status_burn",
                "loop",
                tf.translation.truncate(),
                1.0,
                Color::WHITE,
            );
        }
        if burn.t <= 0.0 {
            commands.entity(e).remove::<Burn>();
        }
    }
}
