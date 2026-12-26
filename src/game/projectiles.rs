//! Projectiles: movement, wall/enemy/player collision, pierce and AoE.
//! Damage application is event-based so each contact hits exactly once.

use crate::assets::GameAssets;
use crate::audio::SfxEvent;
use crate::config::*;
use crate::game::elites::{self, Elite};
use crate::game::enemies::{Dying, Enemy, Health, Knockback};
use crate::game::floor::FloorGrid;
use crate::game::player::Player;
use crate::game::DamagePlayerEvent;
use crate::states::{FloorEntity, RunEntity};
use bevy::prelude::*;

#[derive(Component)]
pub struct Projectile {
    pub vel: Vec2,
    pub damage: f32,
    pub life: f32,
    pub from_player: bool,
    pub pierce: u8,
    pub aoe: f32,
    pub knockback: f32,
    pub radius: f32,
    pub hit: Vec<Entity>,
}

/// remaining wall bounces (ricochet upgrade)
#[derive(Component)]
pub struct Bounce(pub u8);

#[derive(Event)]
pub struct HitEnemyEvent {
    pub target: Entity,
    pub damage: f32,
    pub dir: Vec2,
    pub knockback: f32,
    /// weapon hits roll burn / freeze / chain effects; abilities and pets do not
    pub procs: bool,
}

/// shots fired by a hero ability: no on-hit effects, do not set off barrels
#[derive(Component)]
pub struct AbilityShot;

#[derive(Event)]
pub struct ExplosionEvent {
    pub pos: Vec2,
    pub radius: f32,
    pub damage: f32,
}

/// hit-once bookkeeping: false if this entity was already hit
pub fn register_hit(hit: &mut Vec<Entity>, e: Entity) -> bool {
    if hit.contains(&e) {
        return false;
    }
    hit.push(e);
    true
}

pub struct ShotDesc {
    pub visual: &'static str,
    pub anim: &'static str,
    pub tint: Color,
    pub scale: f32,
    pub pos: Vec2,
    pub dir: Vec2,
    pub speed: f32,
    pub damage: f32,
    pub life: f32,
    pub pierce: u8,
    pub aoe: f32,
    pub knockback: f32,
    pub from_player: bool,
}

pub fn spawn_shot(
    commands: &mut Commands,
    assets: &GameAssets,
    d: &ShotDesc,
) -> Option<Entity> {
    let fx = assets.effects.get(d.visual)?;
    let a = fx.anims.get(d.anim)?;
    let angle = d.dir.y.atan2(d.dir.x);
    let shot = commands.spawn((
        Sprite {
            image: fx.image.clone(),
            texture_atlas: Some(TextureAtlas {
                layout: fx.layout.clone(),
                index: a.indices[0],
            }),
            color: d.tint,
            ..default()
        },
        Transform::from_xyz(d.pos.x, d.pos.y, Z_PROJ)
            .with_rotation(Quat::from_rotation_z(angle))
            .with_scale(Vec3::splat(d.scale)),
        crate::anim::AnimState::effect(d.visual, d.anim),
        Projectile {
            vel: d.dir * d.speed,
            damage: d.damage,
            life: d.life,
            from_player: d.from_player,
            pierce: d.pierce,
            aoe: d.aoe,
            knockback: d.knockback,
            radius: 3.0 * d.scale,
            hit: vec![],
        },
        RunEntity,
        FloorEntity,
    ));
    Some(shot.id())
}

pub fn spawn_enemy_shot(
    commands: &mut Commands,
    assets: &GameAssets,
    visual: &'static str,
    anim: &'static str,
    pos: Vec2,
    dir: Vec2,
    speed: f32,
    damage: i32,
    life: f32,
    tint: Color,
    scale: f32,
) {
    spawn_shot(
        commands,
        assets,
        &ShotDesc {
            visual,
            anim,
            tint,
            scale,
            pos,
            dir,
            speed,
            damage: damage as f32,
            life,
            pierce: 0,
            aoe: 0.0,
            knockback: 0.0,
            from_player: false,
        },
    );
}

pub fn projectile_step(
    time: Res<Time>,
    grid: Res<FloorGrid>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut q: Query<
        (
            Entity,
            &mut Projectile,
            &mut Transform,
            Option<&mut Bounce>,
            Option<&AbilityShot>,
        ),
        (Without<Enemy>, Without<Player>),
    >,
    enemy_q: Query<
        (Entity, &Transform, &Enemy),
        (Without<Dying>, Without<Projectile>, Without<Player>),
    >,
    player_q: Query<&Transform, With<Player>>,
    mut hits: EventWriter<HitEnemyEvent>,
    mut explosions: EventWriter<ExplosionEvent>,
    mut dmg: EventWriter<DamagePlayerEvent>,
    mut sfx: EventWriter<SfxEvent>,
) {
    let dt = time.delta_secs().min(0.05);
    let player_pos = player_q.single().ok().map(|t| t.translation.truncate());
    for (e, mut proj, mut tf, mut bounce, ability) in &mut q {
        let mut pos = tf.translation.truncate();
        let mut dead = false;
        let steps = ((proj.vel.length() * dt / 5.0).ceil() as i32).max(1);
        let step = proj.vel * dt / steps as f32;
        for _ in 0..steps {
            pos += step;
            if grid.solid_at_world(pos) {
                if let Some(b) = bounce.as_mut() {
                    if b.0 > 0 && proj.aoe <= 0.0 {
                        b.0 -= 1;
                        let prev = pos - step;
                        if grid.solid_at_world(Vec2::new(pos.x, prev.y)) {
                            proj.vel.x = -proj.vel.x;
                        } else {
                            proj.vel.y = -proj.vel.y;
                        }
                        pos = prev;
                        proj.hit.clear();
                        tf.rotation = Quat::from_rotation_z(proj.vel.y.atan2(proj.vel.x));
                        break;
                    }
                }
                if proj.aoe > 0.0 {
                    explosions.write(ExplosionEvent {
                        pos,
                        radius: proj.aoe,
                        damage: proj.damage,
                    });
                } else {
                    crate::anim::spawn_effect(
                        &mut commands,
                        &assets,
                        "hit_spark",
                        "burst",
                        pos,
                        0.8,
                        Color::WHITE,
                    );
                }
                dead = true;
                break;
            }
            if proj.from_player {
                for (ee, etf, en) in &enemy_q {
                    // enemies of a room the player has not entered yet cannot
                    // be shot through an open door from the corridor
                    if !en.active {
                        continue;
                    }
                    let ep = etf.translation.truncate();
                    if (ep - pos).length() < proj.radius + en.radius
                        && register_hit(&mut proj.hit, ee)
                    {
                        let dir = proj.vel.normalize_or_zero();
                        hits.write(HitEnemyEvent {
                            target: ee,
                            damage: proj.damage,
                            dir,
                            knockback: proj.knockback,
                            procs: ability.is_none(),
                        });
                        crate::anim::spawn_effect(
                            &mut commands,
                            &assets,
                            "hit_spark",
                            "burst",
                            pos,
                            1.0,
                            Color::WHITE,
                        );
                        sfx.write(SfxEvent::new("hit"));
                        if proj.aoe > 0.0 {
                            explosions.write(ExplosionEvent {
                                pos,
                                radius: proj.aoe,
                                damage: proj.damage,
                            });
                            dead = true;
                        } else if proj.pierce > 0 {
                            proj.pierce -= 1;
                        } else {
                            dead = true;
                        }
                        break;
                    }
                }
            } else if let Some(pp) = player_pos {
                if (pp - pos).length() < proj.radius + PLAYER_RADIUS {
                    dmg.write(DamagePlayerEvent {
                        amount: proj.damage as i32,
                        source: pos,
                    });
                    dead = true;
                }
            }
            if dead {
                break;
            }
        }
        proj.life -= dt;
        if proj.life <= 0.0 && !dead {
            if proj.aoe > 0.0 {
                explosions.write(ExplosionEvent {
                    pos,
                    radius: proj.aoe,
                    damage: proj.damage,
                });
            }
            dead = true;
        }
        tf.translation.x = pos.x;
        tf.translation.y = pos.y;
        if dead {
            commands.entity(e).despawn();
        }
    }
}

pub fn apply_combat(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut hits: EventReader<HitEnemyEvent>,
    mut explosions: EventReader<ExplosionEvent>,
    mut enemy_q: Query<
        (
            Entity,
            &Transform,
            &mut Health,
            &mut Enemy,
            &mut Knockback,
            Option<&Elite>,
        ),
        Without<Dying>,
    >,
    mut sfx: EventWriter<SfxEvent>,
    mut shake: EventWriter<super::ShakeEvent>,
) {
    for ev in hits.read() {
        if let Ok((_, _, mut hp, mut en, mut kb, elite)) = enemy_q.get_mut(ev.target) {
            let (dm, km) = elites::mitigation(elite);
            hp.cur -= ev.damage * dm;
            en.hurt_t = 0.12;
            kb.0 += ev.dir * ev.knockback * km;
        }
    }
    for ev in explosions.read() {
        crate::anim::spawn_effect(
            &mut commands,
            &assets,
            "explosion_medium",
            "explode",
            ev.pos,
            ev.radius / 8.0,
            Color::WHITE,
        );
        sfx.write(SfxEvent::new("explosion"));
        shake.write(super::ShakeEvent { amount: 5.0 });
        for (_, tf, mut hp, mut en, mut kb, elite) in &mut enemy_q {
            if !en.active {
                continue;
            }
            let ep = tf.translation.truncate();
            let d = ep - ev.pos;
            if d.length() < ev.radius + en.radius {
                let (dm, km) = elites::mitigation(elite);
                hp.cur -= ev.damage * dm;
                en.hurt_t = 0.12;
                kb.0 += d.normalize_or_zero() * 120.0 * km;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_registered_once_per_contact() {
        let mut hit = vec![];
        let e = Entity::from_raw(1);
        assert!(register_hit(&mut hit, e));
        assert!(!register_hit(&mut hit, e));
        assert!(register_hit(&mut hit, Entity::from_raw(2)));
        assert_eq!(hit.len(), 2);
    }
}
