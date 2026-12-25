//! Three bosses with distinct attack sets and a mid-fight phase change.

use crate::assets::GameAssets;
use crate::audio::SfxEvent;
use crate::config::*;
use crate::game::enemies::{self, Enemy, Health, Knockback};
use crate::game::floor::{slide_move, FloorGrid, FloorState};
use crate::game::player::Player;
use crate::game::projectiles::spawn_enemy_shot;
use crate::game::{DamagePlayerEvent, RunRng};
use crate::states::{FloorEntity, RunEntity};
use bevy::prelude::*;
use rand::Rng;

pub struct BossDef {
    pub name: &'static str,
    pub char: &'static str,
    pub base_def: usize,
    pub scale: f32,
    pub hp: f32,
    pub speed: f32,
    pub contact: i32,
    pub minion: usize,
}

pub const BOSS_DEFS: [BossDef; 3] = [
    BossDef {
        name: "Каменный Страж",
        char: "golem",
        base_def: 9,
        scale: 2.4,
        hp: 220.0,
        speed: 40.0,
        contact: 5,
        minion: 0,
    },
    BossDef {
        name: "Матка Роя",
        char: "spider",
        base_def: 8,
        scale: 2.4,
        hp: 300.0,
        speed: 62.0,
        contact: 4,
        minion: 8,
    },
    BossDef {
        name: "Король Костей",
        char: "skeleton",
        base_def: 3,
        scale: 2.4,
        hp: 400.0,
        speed: 52.0,
        contact: 4,
        minion: 3,
    },
];

#[derive(Component)]
pub struct Boss {
    pub kind: u8,
    pub phase2: bool,
    pub attack_t: f32,
    pub attack_idx: u8,
    pub summoned: bool,
    pub telegraph_t: f32,
    pub charge_t: f32,
    pub charge_dir: Vec2,
}

pub fn spawn_boss(
    commands: &mut Commands,
    assets: &GameAssets,
    kind: u8,
    pos: Vec2,
    room: usize,
    floor: u8,
) -> Entity {
    // milestone floors 5/10/15 use the campaign boss trio, tougher;
    // other floors reuse a biome boss at reduced strength.
    let milestone = floor % 5 == 4;
    let kind = if milestone { (floor / 5).min(2) } else { kind };
    let def = &BOSS_DEFS[kind as usize];
    let hp = def.hp * (1.0 + 0.10 * floor as f32) * if milestone { 1.6 } else { 0.9 };
    let e = crate::anim::spawn_character(commands, assets, def.char, pos, Z_ENEMY + 0.5, def.scale)
        .expect("boss character missing");
    commands.entity(e).insert((
        Enemy {
            def: def.base_def,
            room,
            active: false,
            hurt_t: 0.0,
            attack_t: 0.0,
            dash_t: 0.0,
            dash_dir: Vec2::X,
            unstick_t: 0.0,
            unstick_dir: Vec2::X,
            radius: 8.0 * def.scale,
            speed: def.speed,
            contact: def.contact,
            frozen_t: 0.0,
        },
        Health { cur: hp, max: hp },
        Knockback::default(),
        Boss {
            kind,
            phase2: false,
            attack_t: 1.5,
            attack_idx: 0,
            summoned: false,
            telegraph_t: 0.0,
            charge_t: 0.0,
            charge_dir: Vec2::X,
        },
        RunEntity,
        FloorEntity,
    ));
    e
}

fn radial(
    commands: &mut Commands,
    assets: &GameAssets,
    base: &crate::game::projectiles::ShotDesc,
    count: u8,
    phase: f32,
) {
    for i in 0..count {
        let a = phase + i as f32 / count as f32 * std::f32::consts::TAU;
        let d = Vec2::new(a.cos(), a.sin());
        let shot = crate::game::projectiles::ShotDesc {
            visual: base.visual,
            anim: base.anim,
            tint: base.tint,
            scale: base.scale,
            pos: base.pos + d * 14.0,
            dir: d,
            speed: base.speed,
            damage: base.damage,
            life: base.life,
            pierce: 0,
            aoe: 0.0,
            knockback: 0.0,
            from_player: false,
        };
        crate::game::projectiles::spawn_shot(commands, assets, &shot);
    }
}

pub fn boss_ai(
    time: Res<Time>,
    grid: Res<FloorGrid>,
    mut floor: ResMut<FloorState>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut rng: ResMut<RunRng>,
    player_q: Query<&Transform, With<Player>>,
    mut q: Query<
        (
            &mut Boss,
            &mut Enemy,
            &Health,
            &mut Transform,
            &mut crate::anim::AnimState,
            &mut Knockback,
            &mut Sprite,
        ),
        (Without<enemies::Dying>, Without<Player>),
    >,
    mut sfx: EventWriter<SfxEvent>,
    mut dmg: EventWriter<DamagePlayerEvent>,
    mut shake: EventWriter<super::ShakeEvent>,
) {
    let Ok(player_tf) = player_q.single() else {
        return;
    };
    let pp = player_tf.translation.truncate();
    let dt = time.delta_secs().min(0.05);
    for (mut boss, mut en, hp, mut tf, mut st, mut kb, mut sprite) in &mut q {
        let def = &BOSS_DEFS[boss.kind as usize];
        let pos = tf.translation.truncate();
        let to_player = pp - pos;
        let dist = to_player.length();
        let dir = if dist > 0.001 {
            to_player / dist
        } else {
            Vec2::X
        };
        en.hurt_t = (en.hurt_t - dt).max(0.0);
        if !en.active {
            enemies::set_dir_anim(&mut st, def.char, false, Vec2::X);
            continue;
        }
        if en.frozen_t > 0.0 {
            en.frozen_t -= dt;
            kb.0 = Vec2::ZERO;
            continue;
        }
        // phase change at 50%: roar + summon minions once
        if !boss.phase2 && hp.cur < hp.max * 0.5 {
            boss.phase2 = true;
            sfx.write(SfxEvent::new("boss_roar"));
            shake.write(super::ShakeEvent { amount: 6.0 });
            if !boss.summoned {
                boss.summoned = true;
                for i in 0..2 {
                    let off = Vec2::new(if i == 0 { -40.0 } else { 40.0 }, 20.0);
                    enemies::spawn_enemy(
                        &mut commands,
                        &assets,
                        def.minion,
                        pos + off,
                        en.room,
                        0,
                        &mut rng.0,
                        true,
                    );
                    floor.tracker.register(en.room);
                }
            }
        }
        let speed_mult = if boss.phase2 { 1.25 } else { 1.0 };
        boss.attack_t -= dt;
        let mut wish = dir;
        if boss.charge_t > 0.0 {
            boss.charge_t -= dt;
            wish = boss.charge_dir * 6.0;
            sprite.color = Color::srgb(1.0, 0.7, 0.7);
        } else if boss.telegraph_t > 0.0 {
            boss.telegraph_t -= dt;
            wish = Vec2::ZERO;
            sprite.color = Color::srgb(1.0, 0.5, 0.5);
            if boss.telegraph_t <= 0.0 {
                boss.charge_t = 0.55;
                boss.charge_dir = dir;
            }
        } else {
            sprite.color = if en.hurt_t > 0.0 {
                Color::srgb(1.0, 0.6, 0.6)
            } else {
                Color::WHITE
            };
        }
        if boss.attack_t <= 0.0 && boss.charge_t <= 0.0 && boss.telegraph_t <= 0.0 {
            boss.attack_idx = (boss.attack_idx + 1) % 3;
            boss.attack_t = if boss.phase2 { 1.7 } else { 2.5 };
            let phase = rng.0.gen_range(0.0..std::f32::consts::TAU);
            match (boss.kind, boss.attack_idx) {
                (_, 0) => {
                    // radial burst, flavour per boss
                    let (visual, anim, tint, count, speed) = match boss.kind {
                        0 => (
                            "rock",
                            "fly",
                            Color::WHITE,
                            if boss.phase2 { 16 } else { 12 },
                            110.0,
                        ),
                        1 => (
                            "ice_shard",
                            "fly_right",
                            Color::srgb(0.7, 0.9, 1.0),
                            10,
                            125.0,
                        ),
                        _ => (
                            "throwing_knife",
                            "fly",
                            Color::srgb(0.95, 0.95, 0.85),
                            if boss.phase2 { 14 } else { 10 },
                            130.0,
                        ),
                    };
                    radial(
                        &mut commands,
                        &assets,
                        &crate::game::projectiles::ShotDesc {
                            visual,
                            anim,
                            tint,
                            scale: 1.0,
                            pos,
                            dir,
                            speed,
                            damage: 3.0,
                            life: 2.4,
                            pierce: 0,
                            aoe: 0.0,
                            knockback: 0.0,
                            from_player: false,
                        },
                        count,
                        phase,
                    );
                    sfx.write(SfxEvent::new("enemy_shoot"));
                }
                (0, 1) | (1, 1) => {
                    boss.telegraph_t = 0.5;
                }
                (2, 1) => {
                    // teleport near the player + aimed triple shot
                    crate::anim::spawn_effect(
                        &mut commands,
                        &assets,
                        "teleport",
                        "out",
                        pos,
                        2.0,
                        Color::WHITE,
                    );
                    let a = rng.0.gen_range(0.0..std::f32::consts::TAU);
                    let target = pp + Vec2::new(a.cos(), a.sin()) * rng.0.gen_range(60.0..90.0);
                    let target = slide_move(&grid, target, Vec2::ZERO, 10.0);
                    tf.translation.x = target.x;
                    tf.translation.y = target.y;
                    crate::anim::spawn_effect(
                        &mut commands,
                        &assets,
                        "teleport",
                        "in",
                        target,
                        2.0,
                        Color::WHITE,
                    );
                    let d = (pp - target).normalize_or_zero();
                    for k in -1..=1 {
                        let ang = d.y.atan2(d.x) + k as f32 * 0.22;
                        let dd = Vec2::new(ang.cos(), ang.sin());
                        spawn_enemy_shot(
                            &mut commands,
                            &assets,
                            "throwing_knife",
                            "fly",
                            target + dd * 14.0,
                            dd,
                            170.0,
                            3,
                            1.8,
                            Color::WHITE,
                            1.0,
                        );
                    }
                    sfx.write(SfxEvent::new("enemy_shoot"));
                }
                (_, 2) if dist < 60.0 => {
                    crate::anim::spawn_effect(
                        &mut commands,
                        &assets,
                        "explosion_medium",
                        "explode",
                        pos,
                        2.5,
                        Color::WHITE,
                    );
                    shake.write(super::ShakeEvent { amount: 5.0 });
                    sfx.write(SfxEvent::new("explosion"));
                    if dist < 52.0 {
                        dmg.write(DamagePlayerEvent {
                            amount: 5,
                            source: pos,
                        });
                    }
                }
                _ => {}
            }
        }
        let delta = wish * en.speed * speed_mult * dt + kb.0 * dt;
        kb.0 *= (-6.0 * dt).exp();
        let new_pos = slide_move(&grid, pos, delta, en.radius * 0.6);
        tf.translation.x = new_pos.x;
        tf.translation.y = new_pos.y;
        if en.hurt_t > 0.0 && boss.charge_t <= 0.0 && boss.telegraph_t <= 0.0 {
            st.set("hit");
        } else {
            enemies::set_dir_anim(&mut st, def.char, wish.length_squared() > 0.01, dir);
        }
        if dist < en.radius + PLAYER_RADIUS + 2.0 {
            dmg.write(DamagePlayerEvent {
                amount: en.contact,
                source: pos,
            });
        }
    }
}
