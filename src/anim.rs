//! Data-driven sprite animation: characters and one-shot/looping effects.

use crate::assets::{Anim, GameAssets};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum AnimLib {
    Char,
    Effect,
}

#[derive(Component)]
pub struct AnimState {
    pub lib: AnimLib,
    pub name: String,
    pub anim: String,
    pub frame: usize,
    pub t: f32,
    pub done: bool,
}

impl AnimState {
    pub fn character(name: &str, anim: &str) -> Self {
        Self {
            lib: AnimLib::Char,
            name: name.to_string(),
            anim: anim.to_string(),
            frame: 0,
            t: 0.0,
            done: false,
        }
    }
    pub fn effect(name: &str, anim: &str) -> Self {
        Self {
            lib: AnimLib::Effect,
            name: name.to_string(),
            anim: anim.to_string(),
            frame: 0,
            t: 0.0,
            done: false,
        }
    }
    pub fn set(&mut self, anim: &str) {
        if self.anim != anim {
            self.anim = anim.to_string();
            self.frame = 0;
            self.t = 0.0;
            self.done = false;
        }
    }
}

/// One-shot effect entity: despawned when its animation finishes.
#[derive(Component)]
pub struct OneShot;

/// Safety TTL so looping/one-shot effects never leak entities.
#[derive(Component)]
pub struct FxTtl(pub f32);

pub fn fx_ttl(time: Res<Time>, mut commands: Commands, mut q: Query<(Entity, &mut FxTtl)>) {
    let dt = time.delta_secs();
    for (e, mut ttl) in &mut q {
        ttl.0 -= dt;
        if ttl.0 <= 0.0 {
            commands.entity(e).despawn();
        }
    }
}

fn lookup<'a>(assets: &'a GameAssets, s: &AnimState) -> Option<&'a Anim> {
    match s.lib {
        AnimLib::Char => assets.chars.get(&s.name)?.anims.get(&s.anim),
        AnimLib::Effect => assets.effects.get(&s.name)?.anims.get(&s.anim),
    }
}

pub fn tick_animations(
    time: Res<Time>,
    assets: Res<GameAssets>,
    mut q: Query<(&mut AnimState, &mut Sprite)>,
) {
    let dt = time.delta_secs();
    for (mut st, mut sprite) in &mut q {
        let Some(anim) = lookup(&assets, &st) else {
            continue;
        };
        if anim.indices.is_empty() {
            continue;
        }
        if !st.done {
            st.t += dt;
            let step = 1.0 / anim.fps;
            while st.t >= step {
                st.t -= step;
                st.frame += 1;
                if st.frame >= anim.indices.len() {
                    if anim.looping {
                        st.frame = 0;
                    } else {
                        st.frame = anim.indices.len() - 1;
                        st.done = true;
                        break;
                    }
                }
            }
        }
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = anim.indices[st.frame.min(anim.indices.len() - 1)];
        }
    }
}

pub fn despawn_finished(mut commands: Commands, q: Query<(Entity, &AnimState), With<OneShot>>) {
    for (e, st) in &q {
        if st.done {
            commands.entity(e).despawn();
        }
    }
}

/// Spawn a one-shot animated effect sprite.
pub fn spawn_effect(
    commands: &mut Commands,
    assets: &GameAssets,
    name: &str,
    anim: &str,
    pos: Vec2,
    scale: f32,
    tint: Color,
) -> Option<Entity> {
    let fx = assets.effects.get(name)?;
    let a = fx.anims.get(anim)?;
    let first = a.indices.first().copied().unwrap_or(0);
    let ttl = if a.looping {
        0.5
    } else {
        a.indices.len() as f32 / a.fps + 0.3
    };
    Some(
        commands
            .spawn((
                Sprite {
                    image: fx.image.clone(),
                    texture_atlas: Some(TextureAtlas {
                        layout: fx.layout.clone(),
                        index: first,
                    }),
                    color: tint,
                    ..default()
                },
                Transform::from_xyz(pos.x, pos.y, crate::config::Z_FX)
                    .with_scale(Vec3::splat(scale)),
                AnimState::effect(name, anim),
                OneShot,
                FxTtl(ttl),
                crate::states::RunEntity,
                crate::states::FloorEntity,
            ))
            .id(),
    )
}

/// Spawn an animated character sprite with a soft shadow.
pub fn spawn_character(
    commands: &mut Commands,
    assets: &GameAssets,
    name: &str,
    pos: Vec2,
    z: f32,
    scale: f32,
) -> Option<Entity> {
    let c = assets.chars.get(name)?;
    let first = c
        .anims
        .get("idle")
        .or_else(|| c.anims.get("idle_down"))
        .and_then(|a| a.indices.first().copied())
        .unwrap_or(0);
    let anim = if c.anims.contains_key("idle") {
        "idle"
    } else {
        "idle_down"
    };
    Some(
        commands
            .spawn((
                Sprite {
                    image: c.image.clone(),
                    texture_atlas: Some(TextureAtlas {
                        layout: c.layout.clone(),
                        index: first,
                    }),
                    ..default()
                },
                Transform::from_xyz(pos.x, pos.y, z).with_scale(Vec3::splat(scale)),
                AnimState::character(name, anim),
                crate::states::RunEntity,
                crate::states::FloorEntity,
            ))
            .with_children(|p| {
                p.spawn((
                    Sprite::from_color(Color::srgba(0.0, 0.0, 0.0, 0.3), Vec2::new(10.0, 4.0)),
                    Transform::from_xyz(0.0, -6.5, -0.1),
                ));
            })
            .id(),
    )
}
