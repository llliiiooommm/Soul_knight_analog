//! Telegraphed ground attacks: a ring warns, the disc grows, then it blows.

use crate::assets::GameAssets;
use crate::audio::SfxEvent;
use crate::config::*;
use crate::game::player::Player;
use crate::game::projectiles::ExplosionEvent;
use crate::game::DamagePlayerEvent;
use crate::states::{FloorEntity, RunEntity};
use bevy::prelude::*;

const TEX: u32 = 64;

/// circle textures generated at startup (no extra art files needed)
#[derive(Resource)]
pub struct HazardTex {
    pub ring: Handle<Image>,
    pub disc: Handle<Image>,
}

#[derive(Component)]
pub struct Hazard {
    pub t: f32,
    pub delay: f32,
    pub radius: f32,
    pub damage: i32,
    /// damage to enemies caught in the blast (0 = only hurts the player)
    pub enemy_damage: f32,
}

#[derive(Component)]
pub struct HazardFill;

fn circle(images: &mut Assets<Image>, inner: f32, alpha: u8) -> Handle<Image> {
    let mut data = vec![0u8; (TEX * TEX * 4) as usize];
    let c = TEX as f32 / 2.0;
    for y in 0..TEX {
        for x in 0..TEX {
            let d = Vec2::new(x as f32 + 0.5 - c, y as f32 + 0.5 - c).length();
            if d <= c && d >= inner {
                let i = ((y * TEX + x) * 4) as usize;
                data[i..i + 4].copy_from_slice(&[255, 255, 255, alpha]);
            }
        }
    }
    images.add(Image::new_fill(
        bevy::render::render_resource::Extent3d {
            width: TEX,
            height: TEX,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        &data,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    ))
}

pub fn setup_hazards(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let ring = circle(&mut images, TEX as f32 / 2.0 - 3.0, 230);
    let disc = circle(&mut images, 0.0, 80);
    commands.insert_resource(HazardTex { ring, disc });
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_hazard(
    commands: &mut Commands,
    tex: &HazardTex,
    pos: Vec2,
    radius: f32,
    delay: f32,
    damage: i32,
    enemy_damage: f32,
    color: Color,
) {
    let size = Some(Vec2::splat(radius * 2.0));
    commands
        .spawn((
            Sprite {
                image: tex.ring.clone(),
                color,
                custom_size: size,
                ..default()
            },
            Transform::from_xyz(pos.x, pos.y, Z_DECAL + 0.3),
            Hazard {
                t: 0.0,
                delay,
                radius,
                damage,
                enemy_damage,
            },
            RunEntity,
            FloorEntity,
        ))
        .with_children(|p| {
            p.spawn((
                Sprite {
                    image: tex.disc.clone(),
                    color,
                    custom_size: size,
                    ..default()
                },
                Transform::from_xyz(0.0, 0.0, 0.01).with_scale(Vec3::ZERO),
                HazardFill,
            ));
        });
}

pub fn hazard_step(
    time: Res<Time>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut q: Query<(Entity, &mut Hazard, &Transform, &Children)>,
    mut fill_q: Query<&mut Transform, (With<HazardFill>, Without<Hazard>)>,
    player_q: Query<&Transform, (With<Player>, Without<HazardFill>, Without<Hazard>)>,
    mut dmg: EventWriter<DamagePlayerEvent>,
    mut explosions: EventWriter<ExplosionEvent>,
    mut sfx: EventWriter<SfxEvent>,
) {
    let dt = time.delta_secs().min(0.05);
    let player = player_q.single().ok().map(|t| t.translation.truncate());
    for (e, mut h, tf, children) in &mut q {
        h.t += dt;
        let f = (h.t / h.delay.max(0.01)).clamp(0.0, 1.0);
        for c in children.iter() {
            if let Ok(mut t) = fill_q.get_mut(c) {
                t.scale = Vec3::splat(f);
            }
        }
        if h.t < h.delay {
            continue;
        }
        let pos = tf.translation.truncate();
        crate::anim::spawn_effect(
            &mut commands,
            &assets,
            "explosion_medium",
            "explode",
            pos,
            h.radius / 10.0,
            Color::WHITE,
        );
        sfx.write(SfxEvent::new("explosion"));
        if player.is_some_and(|p| (p - pos).length() < h.radius + 2.0) {
            dmg.write(DamagePlayerEvent {
                amount: h.damage,
                source: pos,
            });
        }
        if h.enemy_damage > 0.0 {
            explosions.write(ExplosionEvent {
                pos,
                radius: h.radius,
                damage: h.enemy_damage,
            });
        }
        commands.entity(e).despawn();
    }
}
