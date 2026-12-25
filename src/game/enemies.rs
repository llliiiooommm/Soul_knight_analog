//! Enemy archetype table, spawning and AI behaviours.

use crate::assets::GameAssets;
use crate::audio::SfxEvent;
use crate::config::*;
use crate::game::elite_fx::{EliteFx, EliteVisual};
use crate::game::elites::{self, Elite, EliteKind};
use crate::game::floor::{slide_move, FloorGrid};
use crate::game::player::Player;
use crate::game::projectiles::ExplosionEvent;
use crate::game::{pickups, projectiles, DamagePlayerEvent, EnemyDiedEvent, RunRng};
use crate::states::{FloorEntity, RunEntity};
use bevy::prelude::*;
use rand::rngs::StdRng;
use rand::Rng;

#[derive(Clone, Copy)]
pub enum Behavior {
    Chaser,
    Shooter { range: f32, interval: f32 },
    Dasher { interval: f32 },
    Radial { interval: f32, count: u8 },
    Heavy,
    Phaser,
}

pub struct EnemyDef {
    pub name: &'static str,
    pub char: &'static str,
    pub scale: f32,
    pub hp: f32,
    pub speed: f32,
    pub radius: f32,
    pub contact: i32,
    pub coins: (u8, u8),
    pub behavior: Behavior,
}

pub const ENEMY_DEFS: [EnemyDef; 10] = [
    EnemyDef {
        name: "Слизень",
        char: "slime",
        scale: 1.0,
        hp: 10.0,
        speed: 45.0,
        radius: 6.0,
        contact: 2,
        coins: (1, 2),
        behavior: Behavior::Chaser,
    },
    EnemyDef {
        name: "Гоблин-метатель",
        char: "goblin",
        scale: 1.0,
        hp: 12.0,
        speed: 55.0,
        radius: 6.0,
        contact: 2,
        coins: (1, 3),
        behavior: Behavior::Shooter {
            range: 110.0,
            interval: 1.8,
        },
    },
    EnemyDef {
        name: "Нетопырь",
        char: "bat",
        scale: 1.0,
        hp: 6.0,
        speed: 85.0,
        radius: 5.0,
        contact: 1,
        coins: (0, 1),
        behavior: Behavior::Dasher { interval: 2.2 },
    },
    EnemyDef {
        name: "Костяк",
        char: "skeleton",
        scale: 1.0,
        hp: 18.0,
        speed: 50.0,
        radius: 6.0,
        contact: 3,
        coins: (2, 3),
        behavior: Behavior::Chaser,
    },
    EnemyDef {
        name: "Призрак",
        char: "ghost",
        scale: 1.0,
        hp: 14.0,
        speed: 38.0,
        radius: 6.0,
        contact: 2,
        coins: (1, 2),
        behavior: Behavior::Phaser,
    },
    EnemyDef {
        name: "Споровик",
        char: "mushroom",
        scale: 1.0,
        hp: 16.0,
        speed: 0.0,
        radius: 6.0,
        contact: 2,
        coins: (1, 2),
        behavior: Behavior::Radial {
            interval: 3.2,
            count: 8,
        },
    },
    EnemyDef {
        name: "Крыса",
        char: "rat",
        scale: 1.0,
        hp: 7.0,
        speed: 95.0,
        radius: 5.0,
        contact: 1,
        coins: (0, 1),
        behavior: Behavior::Chaser,
    },
    EnemyDef {
        name: "Волк",
        char: "wolf",
        scale: 1.0,
        hp: 16.0,
        speed: 80.0,
        radius: 6.0,
        contact: 3,
        coins: (1, 3),
        behavior: Behavior::Dasher { interval: 2.6 },
    },
    EnemyDef {
        name: "Паук",
        char: "spider",
        scale: 1.0,
        hp: 12.0,
        speed: 70.0,
        radius: 6.0,
        contact: 2,
        coins: (1, 2),
        behavior: Behavior::Chaser,
    },
    EnemyDef {
        name: "Голем",
        char: "golem",
        scale: 1.3,
        hp: 45.0,
        speed: 30.0,
        radius: 8.0,
        contact: 4,
        coins: (3, 5),
        behavior: Behavior::Heavy,
    },
];

#[derive(Component)]
pub struct Enemy {
    pub def: usize,
    pub room: usize,
    pub active: bool,
    pub hurt_t: f32,
    pub attack_t: f32,
    pub dash_t: f32,
    pub dash_dir: Vec2,
    pub unstick_t: f32,
    pub unstick_dir: Vec2,
    pub radius: f32,
    pub speed: f32,
    pub contact: i32,
    pub frozen_t: f32,
}

#[derive(Component)]
pub struct Health {
    pub cur: f32,
    pub max: f32,
}

#[derive(Component, Default)]
pub struct Knockback(pub Vec2);

#[derive(Component)]
pub struct Dying;

pub fn spawn_enemy(
    commands: &mut Commands,
    assets: &GameAssets,
    def_id: usize,
    pos: Vec2,
    room: usize,
    floor: u8,
    rng: &mut StdRng,
    active: bool,
) -> Entity {
    let def = &ENEMY_DEFS[def_id];
    let hp = def.hp * (1.0 + 0.18 * floor as f32);
    let speed = def.speed * rng.gen_range(0.9..1.1);
    let e = crate::anim::spawn_character(commands, assets, def.char, pos, Z_ENEMY, def.scale)
        .expect("enemy character missing from asset library");
    commands.entity(e).insert((
        Enemy {
            def: def_id,
            room,
            active,
            hurt_t: 0.0,
            attack_t: rng.gen_range(0.5..1.5),
            dash_t: 0.0,
            dash_dir: Vec2::X,
            unstick_t: 0.0,
            unstick_dir: Vec2::X,
            radius: def.radius * def.scale,
            speed,
            contact: def.contact,
            frozen_t: 0.0,
        },
        Health { cur: hp, max: hp },
        Knockback::default(),
        RunEntity,
        FloorEntity,
    ));
    e
}

pub fn set_dir_anim(st: &mut crate::anim::AnimState, character: &str, moving: bool, dir: Vec2) {
    let four_dir = matches!(character, "skeleton" | "goblin" | "knight" | "mage" | "archer" | "rogue");
    let two_dir = matches!(character, "ghost" | "rat" | "wolf");
    let action = if moving {
        if four_dir {
            "walk"
        } else {
            "move"
        }
    } else {
        "idle"
    };
    let anim = if four_dir {
        let suffix = if dir.x.abs() > dir.y.abs() {
            if dir.x >= 0.0 {
                "right"
            } else {
                "left"
            }
        } else if dir.y >= 0.0 {
            "up"
        } else {
            "down"
        };
        format!("{action}_{suffix}")
    } else if two_dir {
        let suffix = if dir.x >= 0.0 { "right" } else { "left" };
        format!("{action}_{suffix}")
    } else {
        action.to_string()
    };
    st.set(&anim);
}

pub fn enemy_ai(
    time: Res<Time>,
    grid: Res<FloorGrid>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut rng: ResMut<RunRng>,
    player_q: Query<&Transform, With<Player>>,
    mut q: Query<
        (
            Entity,
            &mut Enemy,
            &mut Transform,
            &mut crate::anim::AnimState,
            &mut Knockback,
            Option<&Elite>,
        ),
        (
            Without<Dying>,
            Without<super::bosses::Boss>,
            Without<Player>,
        ),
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
    for (_e, mut en, mut tf, mut st, mut kb, elite) in &mut q {
        let def = &ENEMY_DEFS[en.def];
        let pos = tf.translation.truncate();
        let to_player = pp - pos;
        let dist = to_player.length();
        // fast elites pursue relentlessly and act more often
        let aggressive = elite.is_some_and(|e| e.kind == EliteKind::Fast);
        let attack_rate = elite.map_or(1.0, |e| e.kind.attack_rate());
        en.hurt_t = (en.hurt_t - dt).max(0.0);
        en.attack_t -= dt * attack_rate;
        if !en.active {
            set_dir_anim(&mut st, def.char, false, Vec2::X);
            continue;
        }
        if en.frozen_t > 0.0 {
            en.frozen_t -= dt;
            kb.0 = Vec2::ZERO;
            continue;
        }
        let dir = if dist > 0.001 {
            to_player / dist
        } else {
            Vec2::X
        };
        let mut wish = Vec2::ZERO;
        let mut moving = true;
        match def.behavior {
            Behavior::Chaser => wish = dir,
            Behavior::Phaser => wish = dir,
            Behavior::Heavy => {
                wish = dir;
                if dist < 36.0 && en.attack_t <= 0.0 {
                    en.attack_t = 2.2;
                    crate::anim::spawn_effect(
                        &mut commands,
                        &assets,
                        "explosion_small",
                        "explode",
                        pos,
                        2.0,
                        Color::WHITE,
                    );
                    shake.write(super::ShakeEvent { amount: 4.0 });
                    sfx.write(SfxEvent::new("explosion"));
                    if dist < 40.0 {
                        dmg.write(DamagePlayerEvent {
                            amount: 4,
                            source: pos,
                        });
                    }
                }
            }
            Behavior::Shooter { range, interval } => {
                if dist > range || aggressive {
                    wish = dir;
                } else if dist < range * 0.55 {
                    wish = -dir;
                } else {
                    wish = Vec2::new(-dir.y, dir.x);
                    moving = en.attack_t < interval * 0.5;
                }
                if en.attack_t <= 0.0 && dist < range * 1.6 {
                    en.attack_t = interval;
                    projectiles::spawn_enemy_shot(
                        &mut commands,
                        &assets,
                        "throwing_knife",
                        "fly",
                        pos + dir * 8.0,
                        dir,
                        150.0,
                        2,
                        1.6,
                        Color::WHITE,
                        0.8,
                    );
                    sfx.write(SfxEvent::new("enemy_shoot"));
                }
            }
            Behavior::Dasher { interval } => {
                if en.dash_t > 0.0 {
                    en.dash_t -= dt;
                    wish = en.dash_dir * 2.8;
                } else {
                    wish = dir * 0.8;
                    if en.attack_t <= 0.0 && dist < 150.0 {
                        en.attack_t = interval;
                        en.dash_t = 0.3;
                        en.dash_dir = dir;
                        crate::anim::spawn_effect(
                            &mut commands,
                            &assets,
                            "dust_step",
                            "puff",
                            pos,
                            1.0,
                            Color::WHITE,
                        );
                    }
                }
            }
            Behavior::Radial { interval, count } => {
                moving = false;
                if en.attack_t <= 0.0 && dist < 180.0 {
                    en.attack_t = interval;
                    let phase = rng.0.gen_range(0.0..std::f32::consts::TAU);
                    for i in 0..count {
                        let a = phase + i as f32 / count as f32 * std::f32::consts::TAU;
                        let d = Vec2::new(a.cos(), a.sin());
                        projectiles::spawn_enemy_shot(
                            &mut commands,
                            &assets,
                            "energy_orb",
                            "fly",
                            pos + d * 8.0,
                            d,
                            90.0,
                            2,
                            2.2,
                            Color::srgb(0.6, 1.0, 0.5),
                            0.7,
                        );
                    }
                    sfx.write(SfxEvent::new("enemy_shoot"));
                }
            }
        }
        // unstick: if we barely moved while trying, sidestep for a moment
        if en.unstick_t > 0.0 {
            en.unstick_t -= dt;
            wish = en.unstick_dir;
        }
        let delta = wish * en.speed * dt + kb.0 * dt;
        kb.0 *= (-6.0 * dt).exp();
        let new_pos = if matches!(def.behavior, Behavior::Phaser) {
            pos + delta
        } else {
            slide_move(&grid, pos, delta, en.radius * 0.7)
        };
        if wish.length_squared() > 0.01
            && (new_pos - pos).length() < wish.length() * en.speed * dt * 0.3
            && en.unstick_t <= 0.0
            && !matches!(def.behavior, Behavior::Phaser)
        {
            en.unstick_t = 0.35;
            en.unstick_dir = if rng.0.gen_bool(0.5) {
                Vec2::new(-wish.y, wish.x)
            } else {
                Vec2::new(wish.y, -wish.x)
            };
        }
        tf.translation.x = new_pos.x;
        tf.translation.y = new_pos.y;
        if en.hurt_t > 0.0 {
            st.set("hit");
        } else {
            set_dir_anim(
                &mut st,
                def.char,
                moving && wish.length_squared() > 0.01,
                dir,
            );
        }
        if dist < en.radius + PLAYER_RADIUS + 1.0 {
            dmg.write(DamagePlayerEvent {
                amount: en.contact,
                source: pos,
            });
        }
    }
}

pub fn enemy_death(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut rng: ResMut<RunRng>,
    fx: Res<EliteFx>,
    player_q: Query<&Transform, (With<Player>, Without<Enemy>)>,
    mut q: Query<
        (
            Entity,
            &Health,
            &Enemy,
            &Transform,
            &mut crate::anim::AnimState,
            Option<&super::bosses::Boss>,
            Option<&Elite>,
            Option<&EliteVisual>,
        ),
        Without<Dying>,
    >,
    mut died: EventWriter<EnemyDiedEvent>,
    mut boss_died: EventWriter<super::BossDiedEvent>,
    mut sfx: EventWriter<SfxEvent>,
    mut explosions: EventWriter<ExplosionEvent>,
    mut dmg: EventWriter<DamagePlayerEvent>,
) {
    let player_pos = player_q.single().ok().map(|t| t.translation.truncate());
    for (e, hp, en, tf, mut st, boss, elite, vis) in &mut q {
        if hp.cur > 0.0 {
            continue;
        }
        let pos = tf.translation.truncate();
        commands.entity(e).insert(Dying);
        st.set("death");
        let def = &ENEMY_DEFS[en.def];
        let coins = rng.0.gen_range(def.coins.0..=def.coins.1) as u32;
        pickups::spawn_coins(&mut commands, &assets, pos, coins, &mut rng.0);
        if let Some(el) = elite {
            elites::on_elite_death(
                &mut commands,
                &assets,
                &fx,
                &mut rng.0,
                el,
                vis,
                pos,
                player_pos,
                &mut explosions,
                &mut dmg,
            );
        }
        debug!("{} погибает в комнате {}", def.name, en.room);
        died.write(EnemyDiedEvent { room: en.room, pos });
        sfx.write(SfxEvent::new("enemy_die"));
        if boss.is_some() {
            boss_died.write(super::BossDiedEvent { room: en.room, pos });
        }
    }
}

pub fn dying_cleanup(
    mut commands: Commands,
    assets: Res<GameAssets>,
    q: Query<(Entity, &crate::anim::AnimState, &Transform), With<Dying>>,
) {
    for (e, st, tf) in &q {
        if st.done {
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
}
