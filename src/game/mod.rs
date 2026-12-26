//! Gameplay module tree and cross-system events.

pub mod bosses;
pub mod camera;
pub mod dungeon;
pub mod elite_fx;
pub mod elites;
pub mod enemies;
pub mod extras;
pub mod floor;
pub mod hazards;
pub mod heroes;
pub mod pickups;
pub mod player;
pub mod progression;
pub mod projectiles;
pub mod weapons;

use bevy::prelude::*;
use rand::rngs::StdRng;

/// Seeded gameplay RNG (drops, crits, offers) — reproducible runs.
#[derive(Resource)]
pub struct RunRng(pub StdRng);

#[derive(Event)]
pub struct DamagePlayerEvent {
    pub amount: i32,
    pub source: Vec2,
}

#[derive(Event)]
pub struct EnemyDiedEvent {
    pub room: usize,
    pub pos: Vec2,
}

#[derive(Event)]
pub struct BossDiedEvent {
    pub room: usize,
    pub pos: Vec2,
}

#[derive(Event)]
pub struct ShakeEvent {
    pub amount: f32,
}

#[derive(Event)]
pub struct NextFloorEvent;

#[derive(Event)]
pub struct RunEndedEvent {
    pub victory: bool,
}

#[derive(Event)]
pub struct OfferUpgradeEvent;
