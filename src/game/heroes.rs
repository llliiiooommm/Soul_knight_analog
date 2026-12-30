//! Playable heroes, their active abilities (RMB / F), melee swings and pets.

use crate::anim::{AnimState, FxTtl};
use crate::assets::GameAssets;
use crate::audio::SfxEvent;
use crate::config::*;
use crate::game::bosses::Boss;
use crate::game::enemies::{set_dir_anim, Dying, Enemy};
use crate::game::floor::{slide_move, FloorGrid};
use crate::game::player::Player;
use crate::game::progression::RunStats;
use crate::game::projectiles::{spawn_shot, AbilityShot, HitEnemyEvent, Projectile, ShotDesc};
use crate::save::SaveData;
use bevy::prelude::*;

pub struct HeroDef {
    pub name: &'static str,
    pub char: &'static str,
    pub desc: &'static str,
    pub ability: &'static str,
    pub cooldown: f32,
    /// signature weapon (slot 1); the pistol is always in slot 2
    pub weapon: usize,
    pub hp_bonus: i32,
    pub speed: f32,
    pub cost: u32,
}

pub const HEROES: [HeroDef; 4] = [
    HeroDef {
        name: "Рыцарь",
        char: "knight",
        desc: "Клинок и пистолет. Щит отражает пули",
        ability: "Зеркало",
        cooldown: 9.0,
        weapon: 13,
        hp_bonus: 0,
        speed: 1.0,
        cost: 0,
    },
    HeroDef {
        name: "Разбойник",
        char: "rogue",
        desc: "Быстрый и хрупкий. Веер ножей",
        ability: "Ножи",
        cooldown: 10.0,
        weapon: 1,
        hp_bonus: -3,
        speed: 1.12,
        cost: 100,
    },
    HeroDef {
        name: "Маг",
        char: "mage",
        desc: "Посох. Замораживает толпу",
        ability: "Мороз",
        cooldown: 12.0,
        weapon: 5,
        hp_bonus: -2,
        speed: 1.0,
        cost: 130,
    },
    HeroDef {
        name: "Лучник",
        char: "archer",
        desc: "Лук. Молнии бьют 4 врагов",
        ability: "Гроза",
        cooldown: 11.0,
        weapon: 8,
        hp_bonus: -2,
        speed: 1.08,
        cost: 160,
    },
];

pub struct PetDef {
    pub name: &'static str,
    pub char: &'static str,
    pub desc: &'static str,
    pub damage: f32,
    pub interval: f32,
    pub speed: f32,
    pub cost: u32,
}

pub const PETS: [PetDef; 4] = [
    PetDef {
        name: "Волк",
        char: "wolf",
        desc: "Сильно кусает раз в секунду",
        damage: 6.0,
        interval: 1.0,
        speed: 120.0,
        cost: 90,
    },
    PetDef {
        name: "Нетопырь",
        char: "bat",
        desc: "Летает и быстро клюёт",
        damage: 3.0,
        interval: 0.5,
        speed: 140.0,
        cost: 70,
    },
    PetDef {
        name: "Призрак",
        char: "ghost",
        desc: "Летает сквозь стены",
        damage: 5.0,
        interval: 0.8,
        speed: 115.0,
        cost: 0,
    },
    PetDef {
        name: "Слизень",
        char: "slime",
        desc: "Медленный, но бьёт больно",
        damage: 11.0,
        interval: 1.4,
        speed: 95.0,
        cost: 0,
    },
];

/// (weapon id, price) sold in the Lavka for the next run only
pub const SHOP_WEAPONS: [(usize, u32); 4] = [(2, 25), (3, 35), (6, 45), (12, 55)];

/// how far the blade reaches from the hero's centre
pub const SWING_REACH: f32 = 34.0;

#[derive(Component)]
pub struct Pet {
    pub kind: usize,
    pub attack_t: f32,
}

#[derive(Component)]
pub struct AbilityText;

/// one melee swing, resolved on the frame after it is spawned
#[derive(Component)]
pub struct Swing {
    pub pos: Vec2,
    pub dir: Vec2,
    pub damage: f32,
    pub knockback: f32,
}

fn attach_fx(
    commands: &mut Commands,
    assets: &GameAssets,
    parent: Entity,
    name: &str,
    ttl: f32,
    scale: f32,
) {
    let Some(fx) = assets.effects.get(name) else {
        return;
    };
    let sprite = Sprite {
        image: fx.image.clone(),
        texture_atlas: Some(TextureAtlas {
            layout: fx.layout.clone(),
            index: 0,
        }),
        ..default()
    };
    commands.entity(parent).with_children(|p| {
        p.spawn((
            sprite,
            Transform::from_xyz(0.0, 0.0, 0.6).with_scale(Vec3::splat(scale)),
            AnimState::effect(name, "loop"),
            FxTtl(ttl),
        ));
    });
}

pub fn hero_ability(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    keymap: Res<KeyMap>,
    stats: Res<RunStats>,
    save: Res<SaveData>,
    assets: Res<GameAssets>,
    mut commands: Commands,
    mut player_q: Query<(Entity, &mut Player, &Transform)>,
    mut enemy_q: Query<(Entity, &Transform, &mut Enemy, Option<&Boss>), Without<Dying>>,
    mut hits: EventWriter<HitEnemyEvent>,
    mut sfx: EventWriter<SfxEvent>,
) {
    let Ok((player, mut pl, tf)) = player_q.single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    pl.ability_cd = (pl.ability_cd - dt).max(0.0);
    pl.shield_t = (pl.shield_t - dt).max(0.0);
    let pressed = mouse.just_pressed(MouseButton::Right) || keys.just_pressed(keymap.ability);
    if !pressed || pl.ability_cd > 0.0 {
        return;
    }
    let pos = tf.translation.truncate();
    let power = stats.damage_mult(&save.meta) * (1.0 + 0.06 * stats.floor as f32);
    let mut near: Vec<(f32, Entity, Vec2)> = enemy_q
        .iter()
        .filter(|(_, _, en, _)| en.active)
        .map(|(e, t, _, _)| {
            let p = t.translation.truncate();
            ((p - pos).length(), e, p)
        })
        .filter(|n| n.0 < 160.0)
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));

    match stats.hero {
        0 => {
            // shockwave now, then three seconds of reflecting (see reflect_shots)
            pl.shield_t = 3.0;
            attach_fx(&mut commands, &assets, player, "shield_bubble", 3.0, 1.6);
            for &(_, e, p) in near.iter().filter(|n| n.0 < 60.0) {
                hits.write(HitEnemyEvent {
                    target: e,
                    damage: 10.0 * power,
                    dir: (p - pos).normalize_or_zero(),
                    knockback: 260.0,
                    procs: false,
                });
            }
            crate::anim::spawn_effect(
                &mut commands,
                &assets,
                "magic_aura",
                "loop",
                pos,
                4.0,
                Color::srgb(1.0, 0.85, 0.4),
            );
            sfx.write(SfxEvent::new("upgrade"));
        }
        1 => {
            for i in 0..8 {
                let a = i as f32 / 8.0 * std::f32::consts::TAU;
                let d = Vec2::new(a.cos(), a.sin());
                let knife = spawn_shot(
                    &mut commands,
                    &assets,
                    &ShotDesc {
                        visual: "throwing_knife",
                        anim: "fly",
                        tint: Color::srgb(0.7, 1.0, 0.7),
                        scale: 0.9,
                        pos: pos + d * 8.0,
                        dir: d,
                        speed: 250.0,
                        damage: 7.0 * power,
                        life: 0.5,
                        pierce: 0,
                        aoe: 0.0,
                        knockback: 40.0,
                        from_player: true,
                    },
                );
                if let Some(k) = knife {
                    commands.entity(k).insert(AbilityShot);
                }
            }
            pl.shield_t = 0.35;
            sfx.write(SfxEvent::new("dash"));
        }
        2 => {
            near.retain(|n| n.0 < 90.0);
            if near.is_empty() {
                return;
            }
            for &(_, e, p) in &near {
                if let Ok((_, _, mut en, boss)) = enemy_q.get_mut(e) {
                    let t = if boss.is_some() { 0.6 } else { 2.2 };
                    en.frozen_t = t;
                    en.chill_cd = t + 3.0;
                    attach_fx(&mut commands, &assets, e, "status_freeze", t, 1.0);
                }
                hits.write(HitEnemyEvent {
                    target: e,
                    damage: 8.0 * power,
                    dir: (p - pos).normalize_or_zero(),
                    knockback: 0.0,
                    procs: false,
                });
            }
            crate::anim::spawn_effect(
                &mut commands,
                &assets,
                "ice_shatter",
                "burst",
                pos,
                5.0,
                Color::WHITE,
            );
            sfx.write(SfxEvent::new("shoot_magic"));
        }
        _ => {
            near.retain(|n| n.0 < 150.0);
            if near.is_empty() {
                return;
            }
            for &(_, e, p) in near.iter().take(4) {
                hits.write(HitEnemyEvent {
                    target: e,
                    damage: 16.0 * power,
                    dir: (p - pos).normalize_or_zero(),
                    knockback: 30.0,
                    procs: false,
                });
                crate::anim::spawn_effect(
                    &mut commands,
                    &assets,
                    "lightning_strike",
                    "strike",
                    p + Vec2::new(0.0, 8.0),
                    1.6,
                    Color::WHITE,
                );
            }
            sfx.write(SfxEvent::new("explosion"));
        }
    }
    let haste = if stats.relics.contains(&crate::game::relics::HOURGLASS) {
        0.65
    } else {
        1.0
    };
    pl.ability_cd = HEROES[stats.hero].cooldown * haste;
}

/// Knight's mirror shield: enemy shots that touch it fly back.
pub fn reflect_shots(
    stats: Res<RunStats>,
    save: Res<SaveData>,
    player_q: Query<(&Player, &Transform)>,
    mut proj_q: Query<(&mut Projectile, &mut Transform, &mut Sprite), Without<Player>>,
) {
    if stats.hero != 0 {
        return;
    }
    let Ok((pl, tf)) = player_q.single() else {
        return;
    };
    if pl.shield_t <= 0.0 {
        return;
    }
    let pos = tf.translation.truncate();
    for (mut proj, mut ptf, mut sprite) in &mut proj_q {
        if proj.from_player || (ptf.translation.truncate() - pos).length() > 24.0 {
            continue;
        }
        proj.from_player = true;
        proj.vel = -proj.vel * 1.3;
        proj.damage = 14.0 * stats.damage_mult(&save.meta);
        proj.life = 1.2;
        proj.knockback = 60.0;
        ptf.rotate_z(std::f32::consts::PI);
        sprite.color = Color::srgb(1.0, 0.85, 0.3);
    }
}

pub fn melee_step(
    mut commands: Commands,
    swings: Query<(Entity, &Swing)>,
    enemy_q: Query<(Entity, &Transform, &Enemy), Without<Dying>>,
    proj_q: Query<(Entity, &Projectile, &Transform)>,
    mut hits: EventWriter<HitEnemyEvent>,
    mut sfx: EventWriter<SfxEvent>,
) {
    for (se, swing) in &swings {
        for (e, tf, en) in &enemy_q {
            if !en.active {
                continue;
            }
            let to = tf.translation.truncate() - swing.pos;
            let dist = to.length();
            if dist > SWING_REACH + en.radius {
                continue;
            }
            // point-blank enemies are hit regardless of the aim
            if dist > 8.0 + en.radius && to.normalize_or_zero().dot(swing.dir) < 0.25 {
                continue;
            }
            hits.write(HitEnemyEvent {
                target: e,
                damage: swing.damage,
                dir: to.normalize_or_zero(),
                knockback: swing.knockback,
                procs: true,
            });
            sfx.write(SfxEvent::new("hit"));
        }
        // the blade cuts enemy shots out of the air
        for (pe, proj, tf) in &proj_q {
            let to = tf.translation.truncate() - swing.pos;
            if !proj.from_player
                && to.length() < SWING_REACH
                && to.normalize_or_zero().dot(swing.dir) > 0.2
            {
                commands.entity(pe).despawn();
            }
        }
        commands.entity(se).despawn();
    }
}

pub fn ability_hud(
    stats: Res<RunStats>,
    player_q: Query<&Player>,
    mut q: Query<&mut Text, With<AbilityText>>,
) {
    let Ok(pl) = player_q.single() else {
        return;
    };
    for mut t in &mut q {
        let status = if pl.ability_cd <= 0.0 {
            "готово".to_string()
        } else {
            format!("{:.0} с", pl.ability_cd.ceil())
        };
        **t = format!("ПКМ/F {}: {status}", HEROES[stats.hero].ability);
    }
}

pub fn spawn_pet(commands: &mut Commands, assets: &GameAssets, kind: usize, pos: Vec2) {
    let Some(def) = PETS.get(kind) else {
        return;
    };
    if let Some(e) = crate::anim::spawn_character(
        commands,
        assets,
        def.char,
        pos + Vec2::new(-14.0, 0.0),
        Z_PLAYER - 0.2,
        1.0,
    ) {
        commands.entity(e).insert(Pet {
            kind,
            attack_t: 0.0,
        });
    }
}

pub fn pet_ai(
    time: Res<Time>,
    stats: Res<RunStats>,
    grid: Res<FloorGrid>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    player_q: Query<&Transform, (With<Player>, Without<Pet>)>,
    enemy_q: Query<(Entity, &Transform, &Enemy), (Without<Dying>, Without<Pet>)>,
    mut pet_q: Query<
        (&mut Pet, &mut Transform, &mut AnimState, &mut Sprite),
        (Without<Player>, Without<Enemy>),
    >,
    mut hits: EventWriter<HitEnemyEvent>,
) {
    let Ok(player) = player_q.single() else {
        return;
    };
    let pp = player.translation.truncate();
    let dt = time.delta_secs().min(0.05);
    for (mut pet, mut tf, mut st, mut sprite) in &mut pet_q {
        let def = &PETS[pet.kind];
        let pos = tf.translation.truncate();
        pet.attack_t = (pet.attack_t - dt).max(0.0);
        // warm tint so the pet never looks like an enemy
        sprite.color = Color::srgb(1.0, 0.85, 0.45);
        let target = enemy_q
            .iter()
            .filter(|(_, t, en)| en.active && (t.translation.truncate() - pp).length() < 130.0)
            .map(|(e, t, en)| (e, t.translation.truncate(), en.radius))
            .min_by(|a, b| (a.1 - pos).length().total_cmp(&(b.1 - pos).length()));
        let (goal, stop) = match target {
            Some((_, p, r)) => (p, r + 5.0),
            None => (pp + Vec2::new(-16.0, -4.0), 6.0),
        };
        let to = goal - pos;
        let moving = to.length() > stop;
        let dir = to.normalize_or_zero();
        let mut new = pos;
        if moving {
            let delta = dir * def.speed * dt;
            new = if def.char == "bat" || def.char == "ghost" {
                pos + delta
            } else {
                slide_move(&grid, pos, delta, 4.0)
            };
        }
        if (new - pp).length() > 180.0 {
            new = pp;
        }
        tf.translation.x = new.x;
        tf.translation.y = new.y;
        set_dir_anim(&mut st, def.char, moving, dir);
        if let Some((e, p, r)) = target {
            if pet.attack_t <= 0.0 && (p - new).length() < r + 9.0 {
                pet.attack_t = def.interval;
                hits.write(HitEnemyEvent {
                    target: e,
                    damage: def.damage * (1.0 + 0.08 * stats.floor as f32),
                    dir,
                    knockback: 15.0,
                    procs: false,
                });
                crate::anim::spawn_effect(
                    &mut commands,
                    &assets,
                    "claw_swipe",
                    "swipe",
                    p,
                    0.8,
                    Color::WHITE,
                );
            }
        }
    }
}
