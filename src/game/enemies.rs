//! Enemy archetype table, spawning and AI behaviours.

use crate::anim::FxTtl;
use crate::assets::GameAssets;
use crate::audio::SfxEvent;
use crate::config::*;
use crate::game::elite_fx::{EliteFx, EliteVisual};
use crate::game::elites::{self, Elite, EliteKind};
use crate::game::floor::{slide_move, FloorGrid, FloorState};
use crate::game::hazards::{spawn_hazard, HazardTex};
use crate::game::player::Player;
use crate::game::progression::RunStats;
use crate::game::projectiles::ExplosionEvent;
use crate::game::{pickups, projectiles, DamagePlayerEvent, EnemyDiedEvent, RunRng};
use crate::states::{FloorEntity, RunEntity};
use bevy::prelude::*;
use rand::rngs::StdRng;
use rand::Rng;

#[derive(Clone, Copy, PartialEq)]
pub enum Behavior {
    Chaser,
    Shooter {
        range: f32,
        interval: f32,
    },
    Dasher {
        interval: f32,
    },
    Radial {
        interval: f32,
        count: u8,
    },
    Heavy,
    Phaser,
    /// marks the ground under the player, then it explodes
    Caster {
        interval: f32,
    },
    /// teleports behind the player and lunges
    Blink {
        interval: f32,
    },
    /// keeps away and calls rats
    Summoner {
        interval: f32,
    },
    /// runs up and blows itself up
    Bomber,
    /// aims along a visible line, then fires a very fast arrow
    Sniper {
        interval: f32,
    },
    /// heals nearby enemies (see healer_pulse)
    Healer {
        interval: f32,
    },
    /// bursts into small slimes on death
    Splitter,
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
    pub tint: [f32; 3],
}

const fn foe(
    name: &'static str,
    char: &'static str,
    hp: f32,
    speed: f32,
    contact: i32,
    coins: (u8, u8),
    behavior: Behavior,
) -> EnemyDef {
    EnemyDef {
        name,
        char,
        scale: 1.0,
        hp,
        speed,
        radius: 6.0,
        contact,
        coins,
        behavior,
        tint: [1.0, 1.0, 1.0],
    }
}

pub const RAT: usize = 6;
pub const CASTER: usize = 10;
pub const ASSASSIN: usize = 11;
pub const NECRO: usize = 12;
pub const BOMBER: usize = 13;
pub const SNIPER: usize = 14;
pub const BIG_SLIME: usize = 15;
pub const PRIEST: usize = 16;
pub const MIMIC: usize = 17;
pub const SLIMELING: usize = 18;

pub const ENEMY_DEFS: [EnemyDef; 19] = [
    foe("Слизень", "slime", 10.0, 45.0, 2, (0, 1), Behavior::Chaser),
    foe(
        "Гоблин-метатель",
        "goblin",
        12.0,
        55.0,
        2,
        (0, 1),
        Behavior::Shooter {
            range: 110.0,
            interval: 1.8,
        },
    ),
    EnemyDef {
        radius: 5.0,
        ..foe(
            "Нетопырь",
            "bat",
            6.0,
            85.0,
            1,
            (0, 1),
            Behavior::Dasher { interval: 2.2 },
        )
    },
    foe(
        "Костяк",
        "skeleton",
        18.0,
        50.0,
        3,
        (0, 1),
        Behavior::Chaser,
    ),
    foe("Призрак", "ghost", 14.0, 38.0, 2, (0, 1), Behavior::Phaser),
    foe(
        "Споровик",
        "mushroom",
        16.0,
        0.0,
        2,
        (0, 1),
        Behavior::Radial {
            interval: 3.2,
            count: 8,
        },
    ),
    EnemyDef {
        radius: 5.0,
        ..foe("Крыса", "rat", 7.0, 95.0, 1, (0, 1), Behavior::Chaser)
    },
    foe(
        "Волк",
        "wolf",
        16.0,
        80.0,
        3,
        (0, 1),
        Behavior::Dasher { interval: 2.6 },
    ),
    foe("Паук", "spider", 12.0, 70.0, 2, (0, 1), Behavior::Chaser),
    EnemyDef {
        scale: 1.3,
        radius: 8.0,
        ..foe("Голем", "golem", 45.0, 30.0, 4, (1, 3), Behavior::Heavy)
    },
    EnemyDef {
        tint: [1.0, 0.45, 0.35],
        ..foe(
            "Пиромант",
            "mage",
            14.0,
            45.0,
            2,
            (0, 1),
            Behavior::Caster { interval: 2.8 },
        )
    },
    EnemyDef {
        tint: [0.75, 0.4, 1.0],
        ..foe(
            "Ассасин",
            "rogue",
            14.0,
            62.0,
            3,
            (0, 1),
            Behavior::Blink { interval: 3.2 },
        )
    },
    EnemyDef {
        tint: [0.5, 1.0, 0.5],
        ..foe(
            "Некромант",
            "elder",
            24.0,
            40.0,
            2,
            (1, 2),
            Behavior::Summoner { interval: 4.5 },
        )
    },
    EnemyDef {
        scale: 1.2,
        tint: [1.0, 0.5, 0.25],
        ..foe(
            "Крыса-подрывник",
            "rat",
            9.0,
            78.0,
            1,
            (0, 1),
            Behavior::Bomber,
        )
    },
    EnemyDef {
        tint: [1.0, 0.5, 0.55],
        ..foe(
            "Снайпер",
            "archer",
            12.0,
            50.0,
            2,
            (0, 1),
            Behavior::Sniper { interval: 3.2 },
        )
    },
    EnemyDef {
        scale: 1.7,
        radius: 6.0,
        tint: [0.65, 1.0, 0.75],
        ..foe(
            "Большой слизень",
            "slime",
            30.0,
            32.0,
            3,
            (0, 1),
            Behavior::Splitter,
        )
    },
    EnemyDef {
        tint: [1.0, 0.95, 0.55],
        ..foe(
            "Жрец",
            "villager",
            20.0,
            42.0,
            1,
            (1, 2),
            Behavior::Healer { interval: 3.0 },
        )
    },
    EnemyDef {
        radius: 7.0,
        ..foe(
            "Мимик",
            "mimic",
            45.0,
            70.0,
            3,
            (6, 10),
            Behavior::Dasher { interval: 1.8 },
        )
    },
    EnemyDef {
        scale: 0.7,
        radius: 5.0,
        tint: [0.65, 1.0, 0.75],
        ..foe("Слизнёк", "slime", 5.0, 62.0, 1, (0, 0), Behavior::Chaser)
    },
];

/// enemy pool for a floor: biome natives plus newcomers unlocked by depth
pub fn roster(floor: u8, natives: &[usize]) -> Vec<usize> {
    let mut pool = natives.to_vec();
    for (from, id) in [
        (1, BOMBER),
        (2, BIG_SLIME),
        (3, CASTER),
        (4, SNIPER),
        (6, ASSASSIN),
        (7, NECRO),
        (9, PRIEST),
    ] {
        if floor >= from {
            pool.push(id);
        }
    }
    pool
}

/// at most this many of one support enemy per room
pub fn room_cap(def: usize) -> usize {
    match def {
        NECRO | PRIEST => 1,
        CASTER | SNIPER => 2,
        _ => usize::MAX,
    }
}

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
    /// no bullet freeze while this runs, so nobody is stun-locked
    pub chill_cd: f32,
    /// telegraph before an attack
    pub windup_t: f32,
    /// brief reveal window for a mimic before it becomes dangerous
    pub wake_t: f32,
    /// summons left (necromancer) / fuse not yet spent (bomber)
    pub charges: u8,
}

const MIMIC_WAKE_TIME: f32 = 0.85;
const HEAVY_WINDUP_TIME: f32 = 0.55;

fn wake_time(def_id: usize) -> f32 {
    if def_id == MIMIC {
        MIMIC_WAKE_TIME
    } else {
        0.0
    }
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

/// summoned and split enemies drop no coins (no farming)
#[derive(Component)]
pub struct NoLoot;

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
    let color = Color::srgb(def.tint[0], def.tint[1], def.tint[2]);
    commands
        .entity(e)
        .entry::<Sprite>()
        .and_modify(move |mut s| s.color = color);
    let charges = match def.behavior {
        Behavior::Summoner { .. } => 3,
        Behavior::Bomber => 1,
        _ => 0,
    };
    commands.entity(e).insert((
        Enemy {
            def: def_id,
            room,
            active,
            hurt_t: 0.0,
            attack_t: rng.gen_range(0.8..1.8),
            dash_t: 0.0,
            dash_dir: Vec2::X,
            unstick_t: 0.0,
            unstick_dir: Vec2::X,
            radius: def.radius * def.scale,
            speed,
            contact: def.contact,
            frozen_t: 0.0,
            chill_cd: 0.0,
            windup_t: 0.0,
            wake_t: wake_time(def_id),
            charges,
        },
        Health { cur: hp, max: hp },
        Knockback::default(),
        RunEntity,
        FloorEntity,
    ));
    e
}

pub fn set_dir_anim(st: &mut crate::anim::AnimState, character: &str, moving: bool, dir: Vec2) {
    let four_dir = matches!(
        character,
        "skeleton"
            | "goblin"
            | "knight"
            | "mage"
            | "archer"
            | "rogue"
            | "elder"
            | "villager"
            | "guard"
            | "merchant"
    );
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
            &mut Enemy,
            &mut Transform,
            &mut crate::anim::AnimState,
            &mut Knockback,
            Option<&Elite>,
            &mut Sprite,
            &mut Health,
        ),
        (
            Without<Dying>,
            Without<super::bosses::Boss>,
            Without<Player>,
        ),
    >,
    mut sfx: EventWriter<SfxEvent>,
    mut dmg: EventWriter<DamagePlayerEvent>,
    mut floor: ResMut<FloorState>,
    stats: Res<RunStats>,
    tex: Res<HazardTex>,
) {
    let Ok(player_tf) = player_q.single() else {
        return;
    };
    let pp = player_tf.translation.truncate();
    let dt = time.delta_secs().min(0.05);
    // from the third act on, the old foes get new tricks
    let veteran = stats.floor >= 6;
    for (mut en, mut tf, mut st, mut kb, elite, mut sprite, mut hp) in &mut q {
        let def = &ENEMY_DEFS[en.def];
        let mut pos = tf.translation.truncate();
        let to_player = pp - pos;
        let dist = to_player.length();
        // fast elites pursue relentlessly and act more often
        let aggressive = elite.is_some_and(|e| e.kind == EliteKind::Fast);
        let attack_rate = elite.map_or(1.0, |e| e.kind.attack_rate());
        en.hurt_t = (en.hurt_t - dt).max(0.0);
        en.chill_cd = (en.chill_cd - dt).max(0.0);
        en.attack_t -= dt * attack_rate;
        if !en.active {
            set_dir_anim(&mut st, def.char, false, Vec2::X);
            continue;
        }
        if en.frozen_t > 0.0 {
            en.frozen_t -= dt;
            kb.0 = Vec2::ZERO;
            if elite.is_none() {
                sprite.color = Color::srgb(0.5, 0.75, 1.0);
            }
            continue;
        }
        let dir = if dist > 0.001 {
            to_player / dist
        } else {
            Vec2::X
        };
        let side = Vec2::new(-dir.y, dir.x);
        let mut wish = Vec2::ZERO;
        let mut moving = true;
        let mut flash = false;
        match def.behavior {
            Behavior::Chaser => wish = if veteran { dir * 1.12 } else { dir },
            Behavior::Phaser | Behavior::Splitter => wish = dir,
            Behavior::Heavy => {
                if en.windup_t > 0.0 {
                    en.windup_t = (en.windup_t - dt).max(0.0);
                    moving = false;
                    flash = true;
                } else {
                    wish = dir;
                    if dist < 36.0 && en.attack_t <= 0.0 {
                        en.attack_t = 2.2;
                        en.windup_t = HEAVY_WINDUP_TIME;
                        moving = false;
                        crate::game::hazards::spawn_hazard(
                            &mut commands,
                            &tex,
                            pos,
                            40.0,
                            HEAVY_WINDUP_TIME,
                            4,
                            0.0,
                            Color::srgb(1.0, 0.4, 0.25),
                        );
                    }
                }
            }
            Behavior::Shooter { range, interval } => {
                if dist > range || aggressive {
                    wish = dir;
                } else if dist < range * 0.55 {
                    wish = -dir;
                } else {
                    wish = side;
                    moving = en.attack_t < interval * 0.5;
                }
                if en.attack_t <= 0.0 && dist < range * 1.6 {
                    en.attack_t = interval;
                    let base = dir.y.atan2(dir.x);
                    let spread: &[f32] = if veteran { &[-0.28, 0.0, 0.28] } else { &[0.0] };
                    for off in spread {
                        let d = Vec2::from_angle(base + off);
                        projectiles::spawn_enemy_shot(
                            &mut commands,
                            &assets,
                            "throwing_knife",
                            "fly",
                            pos + d * 8.0,
                            d,
                            150.0,
                            2,
                            1.6,
                            Color::WHITE,
                            0.8,
                        );
                    }
                    sfx.write(SfxEvent::new("enemy_shoot"));
                }
            }
            Behavior::Dasher { interval } => {
                if en.wake_t > 0.0 {
                    en.wake_t = (en.wake_t - dt).max(0.0);
                    moving = false;
                    flash = true;
                    if en.wake_t == 0.0 {
                        en.attack_t = en.attack_t.max(0.55);
                        crate::anim::spawn_effect(
                            &mut commands,
                            &assets,
                            "smoke_puff",
                            "puff",
                            pos,
                            0.9,
                            Color::srgb(1.0, 0.55, 0.35),
                        );
                    }
                } else if en.windup_t > 0.0 {
                    en.windup_t = (en.windup_t - dt).max(0.0);
                    moving = false;
                    flash = true;
                    if en.windup_t == 0.0 {
                        en.dash_t = 0.3;
                    }
                } else if en.dash_t > 0.0 {
                    en.dash_t -= dt;
                    wish = en.dash_dir * 2.8;
                } else {
                    wish = dir * 0.8;
                    if en.attack_t <= 0.0 && dist < 150.0 {
                        en.attack_t = interval;
                        en.dash_dir = dir;
                        en.windup_t = 0.3;
                        crate::anim::spawn_effect(
                            &mut commands,
                            &assets,
                            "dust_step",
                            "puff",
                            pos,
                            1.0,
                            Color::WHITE,
                        );
                        sfx.write(SfxEvent::new("enemy_shoot"));
                    }
                }
            }
            Behavior::Radial { interval, count } => {
                moving = false;
                if en.attack_t <= 0.0 && dist < 220.0 {
                    en.attack_t = interval;
                    let count = if veteran { count + 4 } else { count };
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
                            2.4,
                            Color::srgb(0.6, 1.0, 0.5),
                            0.7,
                        );
                    }
                    sfx.write(SfxEvent::new("enemy_shoot"));
                }
            }
            Behavior::Caster { interval } => {
                if dist > 130.0 {
                    wish = dir;
                } else if dist < 70.0 {
                    wish = -dir;
                } else {
                    moving = false;
                }
                if en.attack_t <= 0.0 && dist < 230.0 {
                    en.attack_t = interval;
                    spawn_hazard(
                        &mut commands,
                        &tex,
                        pp,
                        24.0,
                        1.0,
                        3,
                        0.0,
                        Color::srgb(1.0, 0.45, 0.2),
                    );
                    crate::anim::spawn_effect(
                        &mut commands,
                        &assets,
                        "magic_burst",
                        "burst",
                        pos,
                        1.2,
                        Color::srgb(1.0, 0.5, 0.3),
                    );
                    sfx.write(SfxEvent::new("shoot_magic"));
                }
            }
            Behavior::Blink { interval } => {
                if en.windup_t > 0.0 {
                    en.windup_t -= dt;
                    moving = false;
                    flash = true;
                    if en.windup_t <= 0.0 {
                        en.dash_t = 0.22;
                        en.dash_dir = dir;
                    }
                } else if en.dash_t > 0.0 {
                    en.dash_t -= dt;
                    wish = en.dash_dir * 3.0;
                } else {
                    wish = dir * 0.7;
                    // appear on the far side of the player, but never
                    // outside the room (the doors are shut)
                    let target = pp + dir * 34.0;
                    let (x0, y0, x1, y1) =
                        crate::game::dungeon::room_rect(&floor.layout.rooms[en.room]);
                    let (tx, ty) = crate::game::dungeon::world_to_tile(target);
                    let inside = tx >= x0 && tx <= x1 && ty >= y0 && ty <= y1;
                    if en.attack_t <= 0.0
                        && dist < 180.0
                        && inside
                        && !grid.box_blocked(target.x, target.y, en.radius)
                    {
                        en.attack_t = interval;
                        en.windup_t = 0.45;
                        for (anim, at) in [("out", pos), ("in", target)] {
                            crate::anim::spawn_effect(
                                &mut commands,
                                &assets,
                                "teleport",
                                anim,
                                at,
                                1.0,
                                Color::srgb(0.8, 0.5, 1.0),
                            );
                        }
                        pos = target;
                        wish = Vec2::ZERO;
                        moving = false;
                    }
                }
            }
            Behavior::Summoner { interval } => {
                if dist > 150.0 {
                    wish = dir;
                } else if dist < 90.0 {
                    wish = -dir;
                } else {
                    moving = false;
                }
                if en.attack_t <= 0.0 && en.charges > 0 {
                    en.attack_t = interval;
                    en.charges -= 1;
                    for off in [-14.0, 14.0] {
                        let mut at = pos + Vec2::new(off, -6.0);
                        if grid.box_blocked(at.x, at.y, 5.0) {
                            at = pos;
                        }
                        let rat = spawn_enemy(
                            &mut commands,
                            &assets,
                            RAT,
                            at,
                            en.room,
                            stats.floor,
                            &mut rng.0,
                            true,
                        );
                        commands.entity(rat).insert(NoLoot);
                        floor.tracker.register(en.room);
                        crate::anim::spawn_effect(
                            &mut commands,
                            &assets,
                            "smoke_puff",
                            "puff",
                            at,
                            1.0,
                            Color::srgb(0.5, 1.0, 0.5),
                        );
                    }
                    sfx.write(SfxEvent::new("shoot_magic"));
                }
            }
            Behavior::Bomber => {
                if en.windup_t > 0.0 {
                    en.windup_t -= dt;
                    moving = false;
                    flash = true;
                    if en.windup_t <= 0.0 {
                        en.charges = 0;
                        hp.cur = 0.0;
                        spawn_hazard(
                            &mut commands,
                            &tex,
                            pos,
                            32.0,
                            0.05,
                            4,
                            20.0,
                            Color::srgb(1.0, 0.5, 0.2),
                        );
                    }
                } else {
                    wish = dir;
                    if dist < 26.0 {
                        en.windup_t = 0.55;
                    }
                }
            }
            Behavior::Sniper { interval } => {
                if en.windup_t > 0.0 {
                    let before = en.windup_t;
                    en.windup_t -= dt;
                    moving = false;
                    flash = true;
                    // the aim follows the player, then locks and shows a line
                    if before > 0.35 {
                        en.dash_dir = dir;
                    }
                    if before > 0.35 && en.windup_t <= 0.35 {
                        let aim = en.dash_dir;
                        let mid = pos + aim * 106.0;
                        commands.spawn((
                            Sprite::from_color(
                                Color::srgba(1.0, 0.25, 0.2, 0.55),
                                Vec2::new(200.0, 1.0),
                            ),
                            Transform::from_xyz(mid.x, mid.y, Z_PROJ)
                                .with_rotation(Quat::from_rotation_z(aim.y.atan2(aim.x))),
                            FxTtl(0.36),
                            RunEntity,
                            FloorEntity,
                        ));
                    }
                    if en.windup_t <= 0.0 {
                        let aim = en.dash_dir;
                        projectiles::spawn_enemy_shot(
                            &mut commands,
                            &assets,
                            "arrow",
                            "fly_right",
                            pos + aim * 8.0,
                            aim,
                            340.0,
                            3,
                            1.2,
                            Color::srgb(1.0, 0.6, 0.6),
                            0.9,
                        );
                        sfx.write(SfxEvent::new("shoot_rifle"));
                    }
                } else {
                    if dist > 180.0 {
                        wish = dir;
                    } else if dist < 100.0 {
                        wish = -dir;
                    } else {
                        wish = side * 0.5;
                    }
                    if en.attack_t <= 0.0 && dist < 250.0 {
                        en.attack_t = interval;
                        en.windup_t = 0.85;
                    }
                }
            }
            Behavior::Healer { .. } => {
                if dist > 140.0 {
                    wish = dir;
                } else if dist < 90.0 {
                    wish = -dir;
                } else {
                    moving = false;
                }
            }
        }
        // unstick: if we barely moved while trying, sidestep for a moment
        if en.unstick_t > 0.0 && en.windup_t <= 0.0 {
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
        if elite.is_none() {
            let flash_clock = if en.wake_t > 0.0 {
                en.wake_t
            } else {
                en.windup_t
            };
            sprite.color = if flash && (flash_clock * 16.0) as i32 % 2 == 0 {
                Color::srgb(1.0, 0.2, 0.2)
            } else {
                Color::srgb(def.tint[0], def.tint[1], def.tint[2])
            };
        }
        let contact_enabled =
            en.wake_t <= 0.0 && !(matches!(def.behavior, Behavior::Heavy) && en.windup_t > 0.0);
        if contact_enabled && dist < en.radius + PLAYER_RADIUS + 1.0 {
            dmg.write(DamagePlayerEvent {
                amount: en.contact,
                source: pos,
            });
        }
    }
}

/// priests periodically heal the wounded around them
pub fn healer_pulse(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut q: Query<
        (Entity, &mut Enemy, &Transform, &mut Health),
        (Without<Dying>, Without<super::bosses::Boss>),
    >,
) {
    let mut sources = vec![];
    for (e, mut en, tf, _) in &mut q {
        let Behavior::Healer { interval } = ENEMY_DEFS[en.def].behavior else {
            continue;
        };
        if en.active && en.frozen_t <= 0.0 && en.attack_t <= 0.0 {
            en.attack_t = interval;
            sources.push((e, en.room, tf.translation.truncate()));
        }
    }
    for (source, room, at) in sources {
        crate::anim::spawn_effect(
            &mut commands,
            &assets,
            "magic_aura",
            "loop",
            at,
            2.0,
            Color::srgb(1.0, 0.95, 0.5),
        );
        for (e, en, tf, mut hp) in &mut q {
            let p = tf.translation.truncate();
            if e == source || en.room != room || hp.cur <= 0.0 || hp.cur >= hp.max {
                continue;
            }
            if (p - at).length() > 90.0 {
                continue;
            }
            hp.cur = (hp.cur + hp.max * 0.25).min(hp.max);
            crate::anim::spawn_effect(
                &mut commands,
                &assets,
                "heal_sparkle",
                "loop",
                p,
                1.0,
                Color::WHITE,
            );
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
            Option<&NoLoot>,
        ),
        Without<Dying>,
    >,
    mut died: EventWriter<EnemyDiedEvent>,
    mut boss_died: EventWriter<super::BossDiedEvent>,
    mut sfx: EventWriter<SfxEvent>,
    mut explosions: EventWriter<ExplosionEvent>,
    mut dmg: EventWriter<DamagePlayerEvent>,
    grid: Res<FloorGrid>,
    mut floor: ResMut<FloorState>,
    stats: Res<RunStats>,
    tex: Res<HazardTex>,
) {
    let player_pos = player_q.single().ok().map(|t| t.translation.truncate());
    for (e, hp, en, tf, mut st, boss, elite, vis, no_loot) in &mut q {
        if hp.cur > 0.0 {
            continue;
        }
        let pos = tf.translation.truncate();
        commands.entity(e).insert(Dying);
        st.set("death");
        let def = &ENEMY_DEFS[en.def];
        if boss.is_some() {
            let coins = 15 + 5 * (stats.floor as u32 / 3);
            pickups::spawn_coins(&mut commands, &assets, pos, coins, &mut rng.0);
        } else if no_loot.is_none() {
            let coins = rng.0.gen_range(def.coins.0..=def.coins.1) as u32;
            pickups::spawn_coins(&mut commands, &assets, pos, coins, &mut rng.0);
        }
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
        match def.behavior {
            Behavior::Splitter => {
                for i in 0..3 {
                    let mut at = pos + Vec2::from_angle(i as f32 * 2.1) * 9.0;
                    if grid.box_blocked(at.x, at.y, 4.0) {
                        at = pos;
                    }
                    let child = spawn_enemy(
                        &mut commands,
                        &assets,
                        SLIMELING,
                        at,
                        en.room,
                        stats.floor,
                        &mut rng.0,
                        true,
                    );
                    commands.entity(child).insert(NoLoot);
                    floor.tracker.register(en.room);
                }
            }
            // shot before it could go off: it still leaves a small blast
            Behavior::Bomber if en.charges > 0 => spawn_hazard(
                &mut commands,
                &tex,
                pos,
                28.0,
                0.55,
                3,
                14.0,
                Color::srgb(1.0, 0.5, 0.2),
            ),
            _ => {}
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
        // humanoid sheets have no death frames: vanish right away
        let has_death = assets
            .chars
            .get(&st.name)
            .is_some_and(|c| c.anims.contains_key("death"));
        if st.done || !has_death {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mimics_get_a_brief_wake_window() {
        assert_eq!(wake_time(MIMIC), MIMIC_WAKE_TIME);
        assert_eq!(wake_time(0), 0.0);
    }
}
