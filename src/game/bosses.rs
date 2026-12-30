//! Five act bosses, each with its own attack set and a second phase.

use crate::assets::GameAssets;
use crate::audio::SfxEvent;
use crate::config::*;
use crate::game::dungeon;
use crate::game::enemies::{self, Enemy, Health, Knockback, NoLoot};
use crate::game::floor::{slide_move, FloorGrid, FloorState};
use crate::game::hazards::{spawn_hazard, HazardTex};
use crate::game::player::Player;
use crate::game::progression::RunStats;
use crate::game::projectiles::spawn_enemy_shot;
use crate::game::{DamagePlayerEvent, RunRng};
use crate::states::{FloorEntity, RunEntity};
use bevy::prelude::*;
use rand::rngs::StdRng;
use rand::Rng;
use std::f32::consts::TAU;

pub struct BossDef {
    pub name: &'static str,
    pub char: &'static str,
    pub base_def: usize,
    pub scale: f32,
    pub hp: f32,
    pub speed: f32,
    pub contact: i32,
    pub minion: usize,
    pub tint: [f32; 3],
}

/// index = act (floors 3, 6, 9, 12, 15)
pub const BOSS_DEFS: [BossDef; 5] = [
    BossDef {
        name: "Каменный Страж",
        char: "b_golem",
        base_def: 9,
        scale: 3.0,
        hp: 250.0,
        speed: 36.0,
        contact: 4,
        minion: 0,
        tint: [1.0, 1.0, 1.0],
    },
    BossDef {
        name: "Матка Роя",
        char: "b_queen",
        base_def: 8,
        scale: 3.0,
        hp: 320.0,
        speed: 56.0,
        contact: 4,
        minion: 8,
        tint: [1.0, 1.0, 1.0],
    },
    BossDef {
        name: "Король Костей",
        char: "b_king",
        base_def: 3,
        scale: 3.0,
        hp: 390.0,
        speed: 48.0,
        contact: 4,
        minion: 3,
        tint: [1.0, 1.0, 1.0],
    },
    BossDef {
        name: "Вожак Стаи",
        char: "b_wolf",
        base_def: 7,
        scale: 3.0,
        hp: 430.0,
        speed: 68.0,
        contact: 4,
        minion: 7,
        tint: [1.0, 1.0, 1.0],
    },
    BossDef {
        name: "Архимаг Пороха",
        char: "b_arch",
        base_def: 10,
        scale: 3.0,
        hp: 540.0,
        speed: 44.0,
        contact: 4,
        minion: 10,
        tint: [1.0, 1.0, 1.0],
    },
];

#[derive(Clone, Copy, PartialEq)]
pub enum Act {
    Idle,
    /// telegraph before a charge
    Windup,
    Charge,
    /// rotating stream of shots
    Spiral,
    LeapWindup,
    Leap,
}

#[derive(Component)]
pub struct Boss {
    pub kind: u8,
    pub phase2: bool,
    pub attack_t: f32,
    pub attack_idx: u8,
    pub act: Act,
    pub act_t: f32,
    pub emit_t: f32,
    pub angle: f32,
    pub repeats: u8,
    pub summons: u8,
    pub dir: Vec2,
    pub from: Vec2,
    pub to: Vec2,
}

pub fn spawn_boss(
    commands: &mut Commands,
    assets: &GameAssets,
    kind: u8,
    pos: Vec2,
    room: usize,
    floor: u8,
) -> Entity {
    let kind = (kind as usize).min(BOSS_DEFS.len() - 1);
    let def = &BOSS_DEFS[kind];
    let hp = def.hp * (1.0 + 0.08 * floor as f32) * 1.2;
    let e = crate::anim::spawn_character(commands, assets, def.char, pos, Z_ENEMY + 0.5, def.scale)
        .expect("boss character missing");
    let color = Color::srgb(def.tint[0], def.tint[1], def.tint[2]);
    commands
        .entity(e)
        .entry::<Sprite>()
        .and_modify(move |mut s| s.color = color);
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
            radius: 6.0 * def.scale,
            speed: def.speed,
            contact: def.contact,
            frozen_t: 0.0,
            chill_cd: 0.0,
            windup_t: 0.0,
            charges: 0,
        },
        Health { cur: hp, max: hp },
        Knockback::default(),
        Boss {
            kind: kind as u8,
            phase2: false,
            attack_t: 1.5,
            attack_idx: 2,
            act: Act::Idle,
            act_t: 0.0,
            emit_t: 0.0,
            angle: 0.0,
            repeats: 0,
            summons: 0,
            dir: Vec2::X,
            from: pos,
            to: pos,
        },
        RunEntity,
        FloorEntity,
    ));
    e
}

#[allow(clippy::too_many_arguments)]
fn ring(
    commands: &mut Commands,
    assets: &GameAssets,
    visual: &'static str,
    anim: &'static str,
    tint: Color,
    pos: Vec2,
    count: u32,
    phase: f32,
    speed: f32,
) {
    for i in 0..count {
        let d = Vec2::from_angle(phase + i as f32 / count as f32 * TAU);
        spawn_enemy_shot(
            commands,
            assets,
            visual,
            anim,
            pos + d * 14.0,
            d,
            speed,
            3,
            2.6,
            tint,
            1.0,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn fan(
    commands: &mut Commands,
    assets: &GameAssets,
    visual: &'static str,
    anim: &'static str,
    tint: Color,
    pos: Vec2,
    aim: Vec2,
    count: i32,
    spread: f32,
    speed: f32,
) {
    let base = aim.y.atan2(aim.x);
    for k in 0..count {
        let off = (k - count / 2) as f32 * spread;
        let d = Vec2::from_angle(base + off);
        spawn_enemy_shot(
            commands,
            assets,
            visual,
            anim,
            pos + d * 14.0,
            d,
            speed,
            3,
            2.2,
            tint,
            1.0,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn summon(
    commands: &mut Commands,
    assets: &GameAssets,
    floor: &mut FloorState,
    grid: &FloorGrid,
    rng: &mut StdRng,
    room: usize,
    def: usize,
    around: Vec2,
    level: u8,
) {
    for off in [Vec2::new(-36.0, 16.0), Vec2::new(36.0, 16.0)] {
        let mut at = around + off;
        // a wide offset could land behind a closed door
        if !free_spot(floor, grid, room, at) {
            at = around;
        }
        let minion = enemies::spawn_enemy(commands, assets, def, at, room, level, rng, true);
        commands.entity(minion).insert(NoLoot);
        floor.tracker.register(room);
        crate::anim::spawn_effect(
            commands,
            assets,
            "smoke_puff",
            "puff",
            at,
            1.2,
            Color::WHITE,
        );
    }
}

/// inside the boss room and not in a wall
fn free_spot(floor: &FloorState, grid: &FloorGrid, room: usize, p: Vec2) -> bool {
    let (x0, y0, x1, y1) = dungeon::room_rect(&floor.layout.rooms[room]);
    let (tx, ty) = dungeon::world_to_tile(p);
    tx > x0 && tx < x1 && ty > y0 && ty < y1 && !grid.box_blocked(p.x, p.y, 12.0)
}

fn blink_fx(commands: &mut Commands, assets: &GameAssets, from: Vec2, to: Vec2) {
    crate::anim::spawn_effect(commands, assets, "teleport", "out", from, 2.0, Color::WHITE);
    crate::anim::spawn_effect(commands, assets, "teleport", "in", to, 2.0, Color::WHITE);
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
    stats: Res<RunStats>,
    tex: Res<HazardTex>,
) {
    let Ok(player_tf) = player_q.single() else {
        return;
    };
    let pp = player_tf.translation.truncate();
    let dt = time.delta_secs().min(0.05);
    let level = stats.floor / 2;
    for (mut boss, mut en, hp, mut tf, mut st, mut kb, mut sprite) in &mut q {
        let def = &BOSS_DEFS[boss.kind as usize];
        let tint = Color::srgb(def.tint[0], def.tint[1], def.tint[2]);
        let mut pos = tf.translation.truncate();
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
            sprite.color = Color::srgb(0.5, 0.75, 1.0);
            continue;
        }
        // second phase at half health: roar and call help
        if !boss.phase2 && hp.cur < hp.max * 0.5 {
            boss.phase2 = true;
            sfx.write(SfxEvent::new("boss_roar"));
            shake.write(super::ShakeEvent { amount: 6.0 });
            summon(
                &mut commands,
                &assets,
                &mut floor,
                &grid,
                &mut rng.0,
                en.room,
                def.minion,
                pos,
                level,
            );
        }
        let phase2 = boss.phase2;
        let speed_mult = if phase2 { 1.25 } else { 1.0 };
        let mut wish = dir;
        let warn_color = Color::srgb(1.0, 0.4, 0.4);
        let mut color = if en.hurt_t > 0.06 {
            Color::srgb(2.4, 2.0, 2.0)
        } else {
            tint
        };
        match boss.act {
            Act::Idle => {
                // the archmage keeps its distance
                if boss.kind == 4 {
                    wish = if dist < 90.0 {
                        -dir
                    } else if dist > 160.0 {
                        dir
                    } else {
                        Vec2::new(-dir.y, dir.x) * 0.7
                    };
                }
                boss.attack_t -= dt;
                if boss.attack_t <= 0.0 {
                    boss.attack_idx = (boss.attack_idx + 1) % 3;
                    // harder modes attack faster and drop extra blasts
                    let mode = [1.0, 0.82, 0.68][(stats.difficulty as usize).min(2)];
                    boss.attack_t = if phase2 { 1.6 } else { 2.4 } * mode;
                    if stats.difficulty > 0 {
                        let n = if stats.difficulty > 1 { 3 } else { 1 };
                        for i in 0..n {
                            let at = pp + Vec2::from_angle(i as f32 * 2.1) * (i as f32 * 26.0);
                            let color = Color::srgb(1.0, 0.25, 0.5);
                            spawn_hazard(&mut commands, &tex, at, 20.0, 1.3, 3, 0.0, color);
                        }
                    }
                    let phase = rng.0.gen_range(0.0..TAU);
                    sfx.write(SfxEvent::new("enemy_shoot"));
                    match (boss.kind, boss.attack_idx) {
                        // ---- stone guard: rocks, charges, quake ----
                        (0, 0) => ring(
                            &mut commands,
                            &assets,
                            "rock",
                            "fly",
                            Color::WHITE,
                            pos,
                            if phase2 { 18 } else { 12 },
                            phase,
                            100.0,
                        ),
                        (0, 1) => {
                            boss.act = Act::Windup;
                            boss.act_t = 0.6;
                            boss.repeats = if phase2 { 2 } else { 0 };
                        }
                        (0, _) => {
                            let orange = Color::srgb(1.0, 0.6, 0.25);
                            spawn_hazard(&mut commands, &tex, pp, 30.0, 1.0, 4, 0.0, orange);
                            let n = if phase2 { 8 } else { 5 };
                            for i in 0..n {
                                let at =
                                    pp + Vec2::from_angle(phase + i as f32 / n as f32 * TAU) * 56.0;
                                spawn_hazard(&mut commands, &tex, at, 20.0, 1.25, 3, 0.0, orange);
                            }
                        }
                        // ---- swarm queen: webs, brood, leap ----
                        (1, 0) => fan(
                            &mut commands,
                            &assets,
                            "ice_shard",
                            "fly_right",
                            Color::srgb(0.85, 0.95, 1.0),
                            pos,
                            dir,
                            if phase2 { 11 } else { 7 },
                            0.2,
                            115.0,
                        ),
                        (1, 1) => {
                            if boss.summons < 3 {
                                boss.summons += 1;
                                summon(
                                    &mut commands,
                                    &assets,
                                    &mut floor,
                                    &grid,
                                    &mut rng.0,
                                    en.room,
                                    def.minion,
                                    pos,
                                    level,
                                );
                            } else {
                                ring(
                                    &mut commands,
                                    &assets,
                                    "energy_orb",
                                    "fly",
                                    Color::srgb(0.6, 1.0, 0.5),
                                    pos,
                                    12,
                                    phase,
                                    90.0,
                                );
                            }
                        }
                        (1, _) => {
                            boss.to = if free_spot(&floor, &grid, en.room, pp) {
                                pp
                            } else {
                                pos
                            };
                            boss.act = Act::LeapWindup;
                            boss.act_t = 0.55;
                            spawn_hazard(
                                &mut commands,
                                &tex,
                                boss.to,
                                42.0,
                                0.95,
                                4,
                                0.0,
                                Color::srgb(0.8, 0.4, 1.0),
                            );
                        }
                        // ---- bone king: blink volley, spiral, court ----
                        (2, 0) => {
                            let target = pp + Vec2::from_angle(phase) * rng.0.gen_range(60.0..90.0);
                            if free_spot(&floor, &grid, en.room, target) {
                                blink_fx(&mut commands, &assets, pos, target);
                                pos = target;
                            }
                            fan(
                                &mut commands,
                                &assets,
                                "throwing_knife",
                                "fly",
                                Color::WHITE,
                                pos,
                                (pp - pos).normalize_or_zero(),
                                if phase2 { 5 } else { 3 },
                                0.22,
                                170.0,
                            );
                        }
                        (2, 1) => {
                            boss.act = Act::Spiral;
                            boss.act_t = 2.2;
                            boss.emit_t = 0.25;
                        }
                        (2, _) => {
                            if dist < 62.0 {
                                spawn_hazard(
                                    &mut commands,
                                    &tex,
                                    pos,
                                    58.0,
                                    0.7,
                                    5,
                                    0.0,
                                    Color::srgb(0.9, 0.9, 0.8),
                                );
                            } else if boss.summons < 2 {
                                boss.summons += 1;
                                summon(
                                    &mut commands,
                                    &assets,
                                    &mut floor,
                                    &grid,
                                    &mut rng.0,
                                    en.room,
                                    def.minion,
                                    pos,
                                    level,
                                );
                            } else {
                                ring(
                                    &mut commands,
                                    &assets,
                                    "throwing_knife",
                                    "fly",
                                    Color::srgb(0.95, 0.95, 0.85),
                                    pos,
                                    14,
                                    phase,
                                    125.0,
                                );
                            }
                        }
                        // ---- pack leader: rushes, howl, claws ----
                        (3, 0) => {
                            boss.act = Act::Windup;
                            boss.act_t = 0.45;
                            boss.repeats = if phase2 { 3 } else { 2 };
                        }
                        (3, 1) => {
                            sfx.write(SfxEvent::new("boss_roar"));
                            if boss.summons < 3 {
                                boss.summons += 1;
                                summon(
                                    &mut commands,
                                    &assets,
                                    &mut floor,
                                    &grid,
                                    &mut rng.0,
                                    en.room,
                                    def.minion,
                                    pos,
                                    level,
                                );
                            }
                            ring(
                                &mut commands,
                                &assets,
                                "energy_orb",
                                "fly",
                                Color::srgb(1.0, 0.6, 0.3),
                                pos,
                                if phase2 { 16 } else { 10 },
                                phase,
                                105.0,
                            );
                        }
                        (3, _) => fan(
                            &mut commands,
                            &assets,
                            "throwing_knife",
                            "fly",
                            Color::srgb(1.0, 0.6, 0.3),
                            pos,
                            dir,
                            if phase2 { 7 } else { 5 },
                            0.17,
                            195.0,
                        ),
                        // ---- archmage: meteors, double spiral, blink ----
                        (_, 0) => {
                            let n = if phase2 { 13 } else { 9 };
                            for i in 0..n {
                                let at = if i == 0 {
                                    pp
                                } else {
                                    pp + Vec2::new(
                                        rng.0.gen_range(-90.0..90.0),
                                        rng.0.gen_range(-70.0..70.0),
                                    )
                                };
                                spawn_hazard(
                                    &mut commands,
                                    &tex,
                                    at,
                                    22.0,
                                    0.9 + i as f32 * 0.08,
                                    3,
                                    0.0,
                                    Color::srgb(1.0, 0.4, 0.2),
                                );
                            }
                        }
                        (_, 1) => {
                            boss.act = Act::Spiral;
                            boss.act_t = 2.4;
                            boss.emit_t = 0.35;
                        }
                        _ => {
                            let (x0, y0, x1, y1) = dungeon::room_rect(&floor.layout.rooms[en.room]);
                            for _ in 0..10 {
                                let target = dungeon::tile_center(
                                    rng.0.gen_range(x0 + 2..x1 - 1),
                                    rng.0.gen_range(y0 + 2..y1 - 1),
                                );
                                if (target - pp).length() > 70.0
                                    && free_spot(&floor, &grid, en.room, target)
                                {
                                    blink_fx(&mut commands, &assets, pos, target);
                                    pos = target;
                                    break;
                                }
                            }
                            ring(
                                &mut commands,
                                &assets,
                                "fireball",
                                "fly_right",
                                Color::WHITE,
                                pos,
                                if phase2 { 18 } else { 14 },
                                phase,
                                105.0,
                            );
                        }
                    }
                }
            }
            Act::Windup => {
                wish = Vec2::ZERO;
                color = warn_color;
                boss.act_t -= dt;
                if boss.act_t <= 0.0 {
                    boss.act = Act::Charge;
                    boss.act_t = 0.45;
                    boss.dir = dir;
                }
            }
            Act::Charge => {
                wish = boss.dir * 5.0;
                color = warn_color;
                boss.act_t -= dt;
                if boss.act_t <= 0.0 {
                    if boss.repeats > 0 {
                        boss.repeats -= 1;
                        boss.act = Act::Windup;
                        boss.act_t = 0.3;
                    } else {
                        boss.act = Act::Idle;
                    }
                }
            }
            Act::Spiral => {
                wish = dir * 0.25;
                boss.act_t -= dt;
                boss.emit_t -= dt;
                if boss.emit_t <= 0.0 {
                    boss.emit_t = 0.12;
                    boss.angle += 0.37;
                    let (arms, visual, anim) = if boss.kind == 4 {
                        (if phase2 { 4 } else { 3 }, "fireball", "fly_right")
                    } else {
                        (if phase2 { 3 } else { 2 }, "throwing_knife", "fly")
                    };
                    for k in 0..arms {
                        let d = Vec2::from_angle(boss.angle + k as f32 / arms as f32 * TAU);
                        spawn_enemy_shot(
                            &mut commands,
                            &assets,
                            visual,
                            anim,
                            pos + d * 14.0,
                            d,
                            100.0,
                            3,
                            2.6,
                            Color::WHITE,
                            0.9,
                        );
                    }
                }
                if boss.act_t <= 0.0 {
                    boss.act = Act::Idle;
                }
            }
            Act::LeapWindup => {
                wish = Vec2::ZERO;
                color = warn_color;
                boss.act_t -= dt;
                if boss.act_t <= 0.0 {
                    boss.act = Act::Leap;
                    boss.act_t = 0.4;
                    boss.from = pos;
                }
            }
            Act::Leap => {
                wish = Vec2::ZERO;
                boss.act_t -= dt;
                let f = (1.0 - boss.act_t / 0.4).clamp(0.0, 1.0);
                pos = boss.from.lerp(boss.to, f);
                if boss.act_t <= 0.0 {
                    pos = boss.to;
                    boss.act = Act::Idle;
                    shake.write(super::ShakeEvent { amount: 6.0 });
                    ring(
                        &mut commands,
                        &assets,
                        "energy_orb",
                        "fly",
                        Color::srgb(0.7, 0.5, 1.0),
                        pos,
                        if phase2 { 14 } else { 9 },
                        0.3,
                        95.0,
                    );
                }
            }
        }
        sprite.color = color;
        let new_pos = if boss.act == Act::Leap {
            pos
        } else {
            let delta = wish * en.speed * speed_mult * dt + kb.0 * dt;
            slide_move(&grid, pos, delta, en.radius * 0.6)
        };
        kb.0 *= (-6.0 * dt).exp();
        tf.translation.x = new_pos.x;
        tf.translation.y = new_pos.y;
        if en.hurt_t > 0.0 && boss.act == Act::Idle {
            st.set("hit");
        } else {
            enemies::set_dir_anim(&mut st, def.char, wish.length_squared() > 0.01, dir);
        }
        if boss.act != Act::Leap && dist < en.radius + PLAYER_RADIUS + 2.0 {
            dmg.write(DamagePlayerEvent {
                amount: en.contact,
                source: pos,
            });
        }
    }
}
