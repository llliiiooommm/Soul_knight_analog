//! Player: movement, dash, mouse aim, firing, i-frames and death.

use crate::assets::GameAssets;
use crate::audio::SfxEvent;
use crate::config::*;
use crate::game::enemies::set_dir_anim;
use crate::game::floor::{slide_move, FloorGrid};
use crate::game::heroes::{Swing, HEROES};
use crate::game::progression::RunStats;
use crate::game::projectiles::{spawn_shot, Bounce, ShotDesc};
use crate::game::weapons::{
    fire_cooldown, is_melee, pellet_dirs, weapon_damage, weapon_mirrored, WEAPONS,
};
use crate::game::{DamagePlayerEvent, RunEndedEvent, RunRng};
use crate::save::SaveData;
use crate::states::{FloorEntity, RunEntity};
use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use rand::Rng;

#[derive(Component)]
pub struct Player {
    pub dash_t: f32,
    pub dash_cd: f32,
    pub dash_dir: Vec2,
    pub iframes: f32,
    pub fire_cd: f32,
    pub aim: Vec2,
    pub shield_t: f32,
    pub ability_cd: f32,
    /// blade sweep animation
    pub swing_t: f32,
}

#[derive(Component)]
pub struct GunView;

pub fn spawn_player(
    commands: &mut Commands,
    assets: &GameAssets,
    pos: Vec2,
    weapon: usize,
    hero: usize,
) -> Entity {
    let e = crate::anim::spawn_character(commands, assets, HEROES[hero].char, pos, Z_PLAYER, 1.0)
        .expect("hero character missing");
    commands.entity(e).insert((
        Player {
            dash_t: 0.0,
            dash_cd: 0.0,
            dash_dir: Vec2::X,
            iframes: 0.0,
            fire_cd: 0.0,
            aim: Vec2::X,
            shield_t: 0.0,
            ability_cd: 0.0,
            swing_t: 0.0,
        },
        RunEntity,
        FloorEntity,
    ));
    commands.entity(e).with_children(|p| {
        p.spawn((
            gun_sprite(assets, weapon),
            Transform::from_xyz(7.0, -2.0, 0.5).with_scale(Vec3::splat(WEAPON_HOLD_SCALE)),
            GunView,
        ));
    });
    e
}

pub fn gun_sprite(assets: &GameAssets, weapon: usize) -> Sprite {
    let def = &WEAPONS[weapon];
    let mut sprite = if let Some(g) = def.gun {
        Sprite::from_image(assets.gun(g))
    } else {
        let (image, atlas) = assets.icon_atlas(def.icon.unwrap_or("wand_star"));
        Sprite {
            image,
            texture_atlas: Some(atlas),
            ..default()
        }
    };
    // bow artwork faces -X; mirror it so the held weapon points along the aim
    sprite.flip_x = weapon_mirrored(def);
    sprite
}

pub fn player_control(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wheel: EventReader<MouseWheel>,
    keymap: Res<KeyMap>,
    grid: Res<FloorGrid>,
    assets: Res<GameAssets>,
    mut save: ResMut<SaveData>,
    mut stats: ResMut<RunStats>,
    mut rng: ResMut<RunRng>,
    mut commands: Commands,
    windows: Query<&Window, With<PrimaryWindow>>,
    cam_q: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    mut q: Query<(
        &mut Player,
        &mut Transform,
        &mut crate::anim::AnimState,
        &mut Sprite,
        &Children,
    )>,
    mut gun_q: Query<&mut Sprite, (With<GunView>, Without<Player>)>,
    mut sfx: EventWriter<SfxEvent>,
) {
    let dt = time.delta_secs().min(0.05);
    stats.elapsed += dt;
    let Ok((mut pl, mut tf, mut st, mut sprite, children)) = q.single_mut() else {
        return;
    };
    let pos = tf.translation.truncate();

    // aim at cursor
    if let (Ok(window), Ok((camera, cam_tf))) = (windows.single(), cam_q.single()) {
        if let Some(cursor) = window.cursor_position() {
            if let Ok(world) = camera.viewport_to_world_2d(cam_tf, cursor) {
                let d = world - pos;
                if d.length_squared() > 0.5 {
                    pl.aim = d.normalize();
                }
            }
        }
    }

    // movement (normalized diagonals)
    let x = keys.pressed(keymap.right) as i32 - keys.pressed(keymap.left) as i32;
    let y = keys.pressed(keymap.up) as i32 - keys.pressed(keymap.down) as i32;
    let dir = move_dir(x as f32, y as f32);
    pl.dash_cd = (pl.dash_cd - dt).max(0.0);
    if keys.just_pressed(keymap.dash) && pl.dash_cd <= 0.0 {
        pl.dash_t = DASH_TIME;
        pl.dash_cd = DASH_COOLDOWN * stats.dash_cd_mult();
        save.meta.dashes += 1;
        pl.dash_dir = if dir.length_squared() > 0.01 {
            dir
        } else {
            pl.aim
        };
        sfx.write(SfxEvent::new("dash"));
        crate::anim::spawn_effect(
            &mut commands,
            &assets,
            "dust_step",
            "puff",
            pos,
            1.2,
            Color::WHITE,
        );
    }
    let vel = if pl.dash_t > 0.0 {
        pl.dash_t -= dt;
        pl.dash_dir * DASH_SPEED
    } else {
        dir * PLAYER_SPEED * stats.speed_mult()
    };
    let new_pos = slide_move(&grid, pos, vel * dt, PLAYER_RADIUS);
    tf.translation.x = new_pos.x;
    tf.translation.y = new_pos.y;
    let face = if dir.length_squared() > 0.01 {
        dir
    } else {
        pl.aim
    };
    set_dir_anim(
        &mut st,
        HEROES[stats.hero].char,
        vel.length_squared() > 1.0,
        face,
    );

    pl.swing_t = (pl.swing_t - dt).max(0.0);

    // i-frame blink
    pl.iframes = (pl.iframes - dt).max(0.0);
    sprite.color = if pl.iframes > 0.0 && (pl.iframes * 12.0) as i32 % 2 == 0 {
        Color::srgb(1.0, 0.45, 0.45)
    } else {
        let tint = crate::quests::SKINS[save.meta.skin.min(crate::quests::SKINS.len() - 1)].1;
        Color::srgb(tint[0], tint[1], tint[2])
    };

    // keep the gun sprite in sync with the active weapon
    let want = gun_sprite(&assets, stats.weapon());
    for child in children.iter() {
        if let Ok(mut gs) = gun_q.get_mut(child) {
            // flip_y keeps the weapon upright when aiming left, flip_x mirrors
            // artwork that faces -X (the bow) so it still points outward
            gs.flip_y = pl.aim.x < 0.0;
            gs.flip_x = want.flip_x;
            let index = |s: &Sprite| s.texture_atlas.as_ref().map(|a| a.index);
            if gs.image != want.image || index(&gs) != index(&want) {
                gs.image = want.image.clone();
                gs.texture_atlas = want.texture_atlas.clone();
            }
        }
    }

    // weapon swap: Q or mouse wheel
    let swapped = keys.just_pressed(keymap.swap_weapon) || wheel.read().any(|w| w.y.abs() > 0.01);
    if swapped {
        stats.slot ^= 1;
        sfx.write(SfxEvent::new("click"));
    }

    // firing
    pl.fire_cd = (pl.fire_cd - dt).max(0.0);
    if mouse.pressed(MouseButton::Left) && pl.fire_cd <= 0.0 && pl.dash_t <= 0.0 {
        let def = &WEAPONS[stats.weapon()];
        pl.fire_cd = fire_cooldown(def, stats.fire_rate_mult());
        let crit = rng.0.gen_bool(stats.crit_chance() as f64);
        let dmg = weapon_damage(def, stats.damage_mult(&save.meta), crit);
        if is_melee(def) {
            pl.swing_t = 0.18;
            commands.spawn((
                Swing {
                    pos: new_pos,
                    dir: pl.aim,
                    damage: dmg,
                    knockback: def.knockback,
                },
                RunEntity,
                FloorEntity,
            ));
            let anim = if pl.aim.x.abs() > pl.aim.y.abs() {
                if pl.aim.x >= 0.0 {
                    "slash_right"
                } else {
                    "slash_left"
                }
            } else if pl.aim.y >= 0.0 {
                "slash_up"
            } else {
                "slash_down"
            };
            crate::anim::spawn_effect(
                &mut commands,
                &assets,
                "slash",
                anim,
                new_pos + pl.aim * 18.0,
                def.proj_scale,
                Color::WHITE,
            );
        } else {
            let muzzle = new_pos + pl.aim * 10.0;
            for d in pellet_dirs(pl.aim, def, &mut rng.0) {
                let shot = spawn_shot(
                    &mut commands,
                    &assets,
                    &ShotDesc {
                        visual: def.visual,
                        anim: def.visual_anim,
                        tint: Color::srgb(def.tint[0], def.tint[1], def.tint[2]),
                        scale: def.proj_scale * if crit { 1.3 } else { 1.0 },
                        pos: muzzle,
                        dir: d,
                        speed: def.proj_speed * stats.proj_speed_mult(),
                        damage: dmg,
                        life: def.lifetime,
                        pierce: def.pierce,
                        aoe: def.aoe,
                        knockback: def.knockback,
                        from_player: true,
                    },
                );
                if let Some(e) = shot.filter(|_| stats.upgrades[10] > 0) {
                    commands.entity(e).insert(Bounce(stats.upgrades[10]));
                }
            }
            crate::anim::spawn_effect(
                &mut commands,
                &assets,
                "hit_spark",
                "burst",
                muzzle,
                0.6,
                Color::srgb(1.0, 0.9, 0.5),
            );
        }
        sfx.write(SfxEvent::new(def.sound));
    }
}

/// rotate/position the gun child toward the aim direction
pub fn gun_follow(
    stats: Res<RunStats>,
    player_q: Query<(&Player, &Children)>,
    mut gun_q: Query<&mut Transform, With<GunView>>,
) {
    let def = &WEAPONS[stats.weapon()];
    let melee = is_melee(def);
    // blade and staff icons point up-right, unlike the gun sprites
    let diagonal = def.gun.is_none() && !weapon_mirrored(def);
    for (pl, children) in &player_q {
        let mut hold = pl.aim;
        let mut angle = hold.y.atan2(hold.x);
        // the blade sweeps through an arc while attacking
        if melee && pl.swing_t > 0.0 {
            let sweep = 1.3 - 2.6 * (1.0 - pl.swing_t / 0.18);
            angle += if pl.aim.x < 0.0 { -sweep } else { sweep };
            hold = Vec2::from_angle(angle);
        }
        if diagonal {
            // turn the art back by 45° (mirrored when flipped)
            let tilt = std::f32::consts::FRAC_PI_4;
            angle += if pl.aim.x < 0.0 { tilt } else { -tilt };
        }
        for child in children.iter() {
            if let Ok(mut t) = gun_q.get_mut(child) {
                t.translation = Vec3::new(hold.x * 7.0, hold.y * 7.0 - 2.0, 0.5);
                t.rotation = Quat::from_rotation_z(angle);
                t.scale = Vec3::splat(WEAPON_HOLD_SCALE);
            }
        }
    }
}

pub fn player_damage(
    mut events: EventReader<DamagePlayerEvent>,
    mut stats: ResMut<RunStats>,
    mut signals: ResMut<crate::achievements::RunSignals>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut q: Query<(&mut Player, &Transform)>,
    mut sfx: EventWriter<SfxEvent>,
    mut shake: EventWriter<super::ShakeEvent>,
    mut ended: EventWriter<RunEndedEvent>,
) {
    let Ok((mut pl, tf)) = q.single_mut() else {
        events.clear();
        return;
    };
    let pos = tf.translation.truncate();
    for ev in events.read() {
        if pl.iframes > 0.0 || pl.dash_t > 0.0 || pl.shield_t > 0.0 {
            continue;
        }
        // enemies hit harder from floor 6 and again from floor 11
        let raw = ev.amount
            + (stats.floor / 5) as i32
            + stats.difficulty as i32
            + i32::from(stats.cursed);
        let amount = ((raw as f32 * stats.armor_mult()).round() as i32).max(1);
        stats.hp -= amount;
        signals.floor_no_damage = false;
        pl.iframes = HURT_IFRAMES;
        sfx.write(SfxEvent::new("hurt"));
        shake.write(super::ShakeEvent { amount: 5.0 });
        let hit_dir = (pos - ev.source).normalize_or_zero();
        crate::anim::spawn_effect(
            &mut commands,
            &assets,
            "hit_spark",
            "burst",
            pos + hit_dir * 5.0,
            1.2,
            Color::srgb(1.0, 0.4, 0.4),
        );
        if stats.hp <= 0 && stats.relics.contains(&crate::game::relics::PHOENIX) && !stats.revived {
            // the phoenix feather burns instead of the hero
            stats.revived = true;
            stats.hp = stats.max_hp / 2 + 1;
            pl.iframes = 2.5;
            crate::game::juice::spawn_popup(
                &mut commands,
                &assets,
                pos + Vec2::new(0.0, 18.0),
                "Феникс!",
                Color::srgb(1.0, 0.6, 0.2),
            );
            break;
        }
        if stats.hp <= 0 {
            stats.hp = 0;
            crate::anim::spawn_effect(
                &mut commands,
                &assets,
                "smoke_puff",
                "puff",
                pos,
                1.5,
                Color::WHITE,
            );
            crate::anim::spawn_effect(
                &mut commands,
                &assets,
                "teleport",
                "out",
                pos,
                1.2,
                Color::srgb(1.0, 0.5, 0.5),
            );
            ended.write(RunEndedEvent { victory: false });
            break;
        }
    }
}
