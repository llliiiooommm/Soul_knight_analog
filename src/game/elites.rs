//! Elite enemies: a modifier layered on top of regular enemies.
//! Four kinds (fast, armored, explosive, regenerating), rolled when a room is
//! populated, with a per-room cap and a chance that grows with the floor.
//! Visual effects and per-frame systems live in `elite_fx`.

use crate::assets::GameAssets;
use crate::config::*;
use crate::game::elite_fx::{self, EliteFx, EliteVisual};
use crate::game::enemies::{Enemy, Health, ENEMY_DEFS};
use crate::game::projectiles::ExplosionEvent;
use crate::game::{pickups, DamagePlayerEvent};
use bevy::prelude::*;
use rand::rngs::StdRng;
use rand::Rng;
use std::f32::consts::TAU;

/// Blast radius of an exploding elite (world px).
pub const BLAST_RADIUS: f32 = 42.0;
/// Damage the blast deals to the player (before armor upgrades).
pub const BLAST_PLAYER_DAMAGE: i32 = 3;
/// Chance that any elite drops a heart on top of the coin reward.
const HEART_CHANCE: f64 = 0.25;
/// Elites are drawn (and collide) slightly larger than regular enemies.
const ELITE_SCALE: f32 = 1.12;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EliteKind {
    Fast,
    Armored,
    Explosive,
    Regenerating,
}

pub const ALL_KINDS: [EliteKind; 4] = [
    EliteKind::Fast,
    EliteKind::Armored,
    EliteKind::Explosive,
    EliteKind::Regenerating,
];

impl EliteKind {
    /// Signature color used for tint, aura and particles.
    pub fn color(self) -> (f32, f32, f32) {
        match self {
            EliteKind::Fast => (1.0, 0.85, 0.2),
            EliteKind::Armored => (0.55, 0.75, 1.0),
            EliteKind::Explosive => (1.0, 0.35, 0.15),
            EliteKind::Regenerating => (0.4, 1.0, 0.45),
        }
    }
    pub fn speed_mult(self) -> f32 {
        match self {
            EliteKind::Fast => 1.55,
            EliteKind::Armored => 0.9,
            _ => 1.0,
        }
    }
    pub fn hp_mult(self) -> f32 {
        match self {
            EliteKind::Fast => 0.9,
            EliteKind::Armored => 1.15,
            _ => 1.0,
        }
    }
    /// Multiplier on incoming damage.
    pub fn damage_taken(self) -> f32 {
        match self {
            EliteKind::Armored => 0.5,
            _ => 1.0,
        }
    }
    /// Multiplier on incoming knockback.
    pub fn knockback_taken(self) -> f32 {
        match self {
            EliteKind::Armored => 0.35,
            _ => 1.0,
        }
    }
    /// How much faster attack cooldowns tick down (aggressive pursuit).
    pub fn attack_rate(self) -> f32 {
        match self {
            EliteKind::Fast => 1.5,
            _ => 1.0,
        }
    }
    /// Stationary enemies (speed 0) cannot be "fast".
    pub fn can_roll(self, def: usize) -> bool {
        !(self == EliteKind::Fast && ENEMY_DEFS[def].speed <= 0.0)
    }
}

#[derive(Component)]
pub struct Elite {
    pub kind: EliteKind,
    pub blast_damage: f32,
    pub reward: u32,
    pub last_hp: f32,
    pub since_hit: f32,
    pub sparkle_t: f32,
    pub part_t: f32,
    pub phase: f32,
}

/// Probability that a freshly placed enemy is elite; grows with the floor.
pub fn elite_chance(floor: u8) -> f32 {
    (0.04 + 0.03 * floor as f32).min(0.28)
}

/// Max elites per room: one on early floors, two later.
pub fn max_per_room(floor: u8) -> u8 {
    if floor < 4 {
        1
    } else {
        2
    }
}

pub fn reward_coins(floor: u8) -> u32 {
    4 + floor as u32 / 2
}

pub fn blast_damage(floor: u8) -> f32 {
    8.0 + 1.5 * floor as f32
}

/// Decide whether the enemy being placed becomes elite (and which kind).
pub fn roll_elite(rng: &mut StdRng, floor: u8, def: usize, in_room: u8) -> Option<EliteKind> {
    if in_room >= max_per_room(floor) || !rng.gen_bool(elite_chance(floor) as f64) {
        return None;
    }
    let pool: Vec<EliteKind> = ALL_KINDS
        .iter()
        .copied()
        .filter(|k| k.can_roll(def))
        .collect();
    if pool.is_empty() {
        return None;
    }
    Some(pool[rng.gen_range(0..pool.len())])
}

/// Turn an already spawned regular enemy into an elite of `kind`.
pub fn make_elite(commands: &mut Commands, e: Entity, kind: EliteKind, floor: u8) {
    let mut ec = commands.entity(e);
    ec.entry::<Enemy>().and_modify(move |mut en| {
        en.speed *= kind.speed_mult();
        en.radius *= ELITE_SCALE;
    });
    ec.entry::<Health>().and_modify(move |mut hp| {
        hp.max *= kind.hp_mult();
        hp.cur = hp.max;
    });
    ec.entry::<Transform>()
        .and_modify(|mut tf| tf.scale *= ELITE_SCALE);
    ec.insert(Elite {
        kind,
        blast_damage: blast_damage(floor),
        reward: reward_coins(floor),
        last_hp: -1.0,
        since_hit: elite_fx::REGEN_DELAY,
        sparkle_t: 0.0,
        part_t: 0.0,
        phase: e.index() as f32 * 0.7,
    });
}

/// (damage multiplier, knockback multiplier) for an enemy that may be elite.
pub fn mitigation(elite: Option<&Elite>) -> (f32, f32) {
    elite.map_or((1.0, 1.0), |e| {
        (e.kind.damage_taken(), e.kind.knockback_taken())
    })
}

/// Death effects: bonus reward, optional blast, burst of particles.
#[allow(clippy::too_many_arguments)]
pub fn on_elite_death(
    commands: &mut Commands,
    assets: &GameAssets,
    fx: &EliteFx,
    rng: &mut StdRng,
    el: &Elite,
    vis: Option<&EliteVisual>,
    pos: Vec2,
    player_pos: Option<Vec2>,
    explosions: &mut EventWriter<ExplosionEvent>,
    dmg: &mut EventWriter<DamagePlayerEvent>,
) {
    if let Some(v) = vis {
        if let Ok(mut aura) = commands.get_entity(v.0) {
            aura.despawn();
        }
    }
    pickups::spawn_coins(commands, assets, pos, el.reward, rng);
    if rng.gen_bool(HEART_CHANCE) {
        pickups::spawn_heart(commands, assets, pos + Vec2::new(0.0, 6.0));
    }
    if el.kind == EliteKind::Explosive {
        explosions.write(ExplosionEvent {
            pos,
            radius: BLAST_RADIUS,
            damage: el.blast_damage,
        });
        if let Some(pp) = player_pos {
            if pp.distance(pos) < BLAST_RADIUS + PLAYER_RADIUS {
                dmg.write(DamagePlayerEvent {
                    amount: BLAST_PLAYER_DAMAGE,
                    source: pos,
                });
            }
        }
    }
    for _ in 0..12 {
        let a = rng.gen_range(0.0..TAU);
        let speed = rng.gen_range(30.0..80.0);
        elite_fx::spawn_particle(
            commands,
            fx,
            pos,
            Vec2::new(a.cos(), a.sin()) * speed,
            rng.gen_range(0.4..0.7),
            4.0,
            el.kind.color(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    #[test]
    fn chance_grows_and_is_capped() {
        assert!(elite_chance(1) > elite_chance(0));
        assert!(elite_chance(5) > elite_chance(1));
        assert!(elite_chance(14) <= 0.28 + 1e-6);
        assert_eq!(elite_chance(14), elite_chance(40));
    }

    #[test]
    fn room_cap_is_respected() {
        let mut rng = StdRng::seed_from_u64(7);
        for floor in 0..15u8 {
            let cap = max_per_room(floor);
            let mut n = 0u8;
            for _ in 0..500 {
                if roll_elite(&mut rng, floor, 0, n).is_some() {
                    n += 1;
                }
                assert!(n <= cap);
            }
        }
    }

    #[test]
    fn elites_appear_more_often_on_deeper_floors() {
        let mut rng = StdRng::seed_from_u64(3);
        let mut count = |floor: u8| {
            (0..5000)
                .filter(|_| roll_elite(&mut rng, floor, 0, 0).is_some())
                .count()
        };
        let early = count(0);
        let late = count(12);
        assert!(late > early * 3, "early {early}, late {late}");
    }

    #[test]
    fn stationary_enemies_are_never_fast() {
        let mushroom = ENEMY_DEFS.iter().position(|d| d.speed <= 0.0).unwrap();
        assert!(!EliteKind::Fast.can_roll(mushroom));
        assert!(EliteKind::Armored.can_roll(mushroom));
        let mut rng = StdRng::seed_from_u64(11);
        for _ in 0..2000 {
            assert_ne!(
                roll_elite(&mut rng, 14, mushroom, 0),
                Some(EliteKind::Fast)
            );
        }
    }

    #[test]
    fn kind_modifiers() {
        assert!(EliteKind::Fast.speed_mult() > 1.0);
        assert!(EliteKind::Armored.damage_taken() < 1.0);
        assert_eq!(EliteKind::Explosive.damage_taken(), 1.0);
        assert_eq!(mitigation(None), (1.0, 1.0));
        assert!(reward_coins(10) > reward_coins(0));
        assert!(blast_damage(10) > blast_damage(0));
    }
}
