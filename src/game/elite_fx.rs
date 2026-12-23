//! Elite visuals and per-frame systems: tint pulse, aura, particles and
//! regeneration. All textures are generated procedurally (no new assets).

use crate::assets::GameAssets;
use crate::config::*;
use crate::game::elites::{Elite, EliteKind};
use crate::game::enemies::{Dying, Enemy, Health};
use crate::states::{FloorEntity, RunEntity};
use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use rand::Rng;
use std::f32::consts::TAU;

/// Regenerating elites wait this long after being hurt before healing.
pub const REGEN_DELAY: f32 = 1.5;
/// Fraction of max HP restored per second while regenerating.
const REGEN_PER_SEC: f32 = 0.04;
/// Hard cap on live elite particles so effects never pile up.
const MAX_PARTICLES: usize = 160;

/// Link from an elite to its aura child (so it can be removed on death).
#[derive(Component)]
pub struct EliteVisual(pub Entity);

#[derive(Component)]
pub struct EliteAura;

#[derive(Component)]
pub struct EliteParticle {
    vel: Vec2,
    life: f32,
    max_life: f32,
    color: (f32, f32, f32),
}

/// Procedurally generated textures for the elite effects.
#[derive(Resource)]
pub struct EliteFx {
    pub aura: Handle<Image>,
    pub dot: Handle<Image>,
}

pub fn glow_image(size: u32, alpha: impl Fn(f32) -> f32) -> Image {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 + 0.5) / size as f32 * 2.0 - 1.0;
            let dy = (y as f32 + 0.5) / size as f32 * 2.0 - 1.0;
            let a = alpha((dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0);
            data.extend_from_slice(&[255, 255, 255, (a * 255.0) as u8]);
        }
    }
    Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

impl FromWorld for EliteFx {
    fn from_world(world: &mut World) -> Self {
        let mut images = world.resource_mut::<Assets<Image>>();
        // soft disc with a bright rim
        let aura = glow_image(32, |r| {
            if r > 1.0 {
                0.0
            } else {
                0.22 * (1.0 - r) + 0.8 * (1.0 - ((r - 0.82) / 0.14).abs()).max(0.0)
            }
        });
        let dot = glow_image(8, |r| (1.0 - r).max(0.0).powf(0.6));
        Self {
            aura: images.add(aura),
            dot: images.add(dot),
        }
    }
}

pub fn spawn_particle(
    commands: &mut Commands,
    fx: &EliteFx,
    pos: Vec2,
    vel: Vec2,
    life: f32,
    size: f32,
    color: (f32, f32, f32),
) {
    commands.spawn((
        Sprite {
            image: fx.dot.clone(),
            color: Color::srgba(color.0, color.1, color.2, 0.9),
            custom_size: Some(Vec2::splat(size)),
            ..default()
        },
        Transform::from_xyz(pos.x, pos.y, Z_ENEMY + 0.2),
        EliteParticle {
            vel,
            life,
            max_life: life,
            color,
        },
        RunEntity,
        FloorEntity,
    ));
}

/// Give new elites their aura child.
pub fn elite_attach_visuals(
    mut commands: Commands,
    fx: Res<EliteFx>,
    q: Query<(Entity, &Elite), (Without<EliteVisual>, Without<Dying>)>,
) {
    for (e, el) in &q {
        let (r, g, b) = el.kind.color();
        let aura = commands
            .spawn((
                Sprite {
                    image: fx.aura.clone(),
                    color: Color::srgba(r, g, b, 0.6),
                    custom_size: Some(Vec2::splat(28.0)),
                    ..default()
                },
                Transform::from_xyz(0.0, -1.0, -0.05),
                EliteAura,
            ))
            .id();
        commands.entity(e).add_child(aura).insert(EliteVisual(aura));
    }
}

fn pulse_hz(kind: EliteKind) -> f32 {
    match kind {
        EliteKind::Fast => 2.5,
        EliteKind::Explosive => 3.0,
        _ => 1.0,
    }
}

fn particle_interval(kind: EliteKind) -> f32 {
    match kind {
        EliteKind::Fast => 0.05,
        EliteKind::Explosive => 0.07,
        _ => 0.12,
    }
}

/// Pulsing body tint and aura.
pub fn elite_visuals(
    time: Res<Time>,
    mut parents: Query<
        (&Elite, Option<&EliteVisual>, &mut Sprite),
        (Without<Dying>, Without<EliteAura>),
    >,
    mut auras: Query<(&mut Sprite, &mut Transform), With<EliteAura>>,
) {
    let t = time.elapsed_secs();
    for (el, vis, mut sprite) in &mut parents {
        let w = 0.5 + 0.5 * (t * TAU * pulse_hz(el.kind) + el.phase).sin();
        let k = 0.55 + 0.45 * w;
        let (r, g, b) = el.kind.color();
        sprite.color = Color::srgb(
            1.0 - k * (1.0 - r),
            1.0 - k * (1.0 - g),
            1.0 - k * (1.0 - b),
        );
        if let Some(v) = vis {
            if let Ok((mut a, mut tf)) = auras.get_mut(v.0) {
                a.color = Color::srgba(r, g, b, 0.35 + 0.4 * w);
                tf.scale = Vec3::splat(0.9 + 0.2 * w);
            }
        }
    }
}

/// Regenerating elites heal while they are not being damaged.
pub fn elite_regen(
    time: Res<Time>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut q: Query<(&mut Elite, &mut Health, &Enemy, &Transform), Without<Dying>>,
) {
    let dt = time.delta_secs().min(0.05);
    for (mut el, mut hp, en, tf) in &mut q {
        if el.kind != EliteKind::Regenerating || !en.active {
            continue;
        }
        if el.last_hp >= 0.0 && hp.cur < el.last_hp - 1e-3 {
            el.since_hit = 0.0;
        } else {
            el.since_hit += dt;
        }
        if hp.cur > 0.0 && hp.cur < hp.max && el.since_hit >= REGEN_DELAY {
            hp.cur = (hp.cur + hp.max * REGEN_PER_SEC * dt).min(hp.max);
            el.sparkle_t -= dt;
            if el.sparkle_t <= 0.0 {
                el.sparkle_t = 0.7;
                crate::anim::spawn_effect(
                    &mut commands,
                    &assets,
                    "heal_sparkle",
                    "loop",
                    tf.translation.truncate(),
                    0.6,
                    Color::WHITE,
                );
            }
        }
        el.last_hp = hp.cur;
    }
}

/// Ambient particles per kind: trail, sparks, embers, rising motes.
pub fn elite_particles(
    time: Res<Time>,
    mut commands: Commands,
    fx: Res<EliteFx>,
    mut q: Query<(&mut Elite, &Enemy, &Transform), Without<Dying>>,
    existing: Query<(), With<EliteParticle>>,
) {
    let dt = time.delta_secs().min(0.05);
    let mut count = existing.iter().count();
    let mut rng = rand::thread_rng();
    for (mut el, en, tf) in &mut q {
        if !en.active {
            continue;
        }
        el.part_t -= dt;
        if el.part_t > 0.0 || count >= MAX_PARTICLES {
            continue;
        }
        el.part_t = particle_interval(el.kind);
        let a = rng.gen_range(0.0..TAU);
        let dir = Vec2::new(a.cos(), a.sin());
        let pos = tf.translation.truncate() + dir * rng.gen_range(0.0..en.radius + 2.0);
        let (vel, life, size) = match el.kind {
            EliteKind::Fast => (Vec2::ZERO, 0.35, 5.0),
            EliteKind::Armored => (dir * 14.0, 0.6, 3.0),
            EliteKind::Explosive => (
                Vec2::new(rng.gen_range(-8.0..8.0), rng.gen_range(25.0..45.0)),
                0.5,
                3.5,
            ),
            EliteKind::Regenerating => (
                Vec2::new(rng.gen_range(-6.0..6.0), rng.gen_range(12.0..22.0)),
                0.8,
                3.5,
            ),
        };
        spawn_particle(&mut commands, &fx, pos, vel, life, size, el.kind.color());
        count += 1;
    }
}

pub fn elite_particle_step(
    time: Res<Time>,
    mut commands: Commands,
    mut q: Query<(Entity, &mut EliteParticle, &mut Transform, &mut Sprite)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (e, mut p, mut tf, mut sprite) in &mut q {
        p.life -= dt;
        if p.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        tf.translation += (p.vel * dt).extend(0.0);
        let (r, g, b) = p.color;
        sprite.color = Color::srgba(r, g, b, 0.9 * p.life / p.max_life);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glow_image_has_expected_size() {
        let img = glow_image(8, |r| 1.0 - r);
        assert_eq!(img.data.as_ref().map(|d| d.len()), Some(8 * 8 * 4));
    }
}
