//! Weapon archetype table + pure firing math (unit-testable).

use bevy::prelude::*;
use rand::Rng;

#[derive(Clone)]
pub struct WeaponDef {
    pub name: &'static str,
    /// gun crop index; magic weapon uses an item icon instead
    pub gun: Option<usize>,
    pub icon: Option<&'static str>,
    pub damage: f32,
    pub fire_rate: f32,
    pub proj_speed: f32,
    pub spread_deg: f32,
    pub pellets: u8,
    pub lifetime: f32,
    pub pierce: u8,
    pub aoe: f32,
    pub knockback: f32,
    pub visual: &'static str,
    pub visual_anim: &'static str,
    pub tint: [f32; 3],
    pub proj_scale: f32,
    pub sound: &'static str,
}

/// melee weapons swing an arc instead of firing
pub fn is_melee(def: &WeaponDef) -> bool {
    def.visual == "slash"
}

pub const WEAPONS: [WeaponDef; 14] = [
    WeaponDef {
        name: "Искра",
        gun: Some(7),
        icon: None,
        damage: 6.0,
        fire_rate: 3.0,
        proj_speed: 270.0,
        spread_deg: 2.0,
        pellets: 1,
        lifetime: 0.9,
        pierce: 0,
        aoe: 0.0,
        knockback: 40.0,
        visual: "magic_bolt",
        visual_anim: "fly_right",
        tint: [1.0, 0.95, 0.5],
        proj_scale: 0.7,
        sound: "shoot_pistol",
    },
    WeaponDef {
        name: "Оса",
        gun: Some(16),
        icon: None,
        damage: 2.5,
        fire_rate: 9.0,
        proj_speed: 300.0,
        spread_deg: 7.0,
        pellets: 1,
        lifetime: 0.8,
        pierce: 0,
        aoe: 0.0,
        knockback: 20.0,
        visual: "magic_bolt",
        visual_anim: "fly_right",
        tint: [1.0, 0.8, 0.3],
        proj_scale: 0.55,
        sound: "shoot_smg",
    },
    WeaponDef {
        name: "Веер",
        gun: Some(20),
        icon: None,
        damage: 4.0,
        fire_rate: 1.3,
        proj_speed: 240.0,
        spread_deg: 24.0,
        pellets: 6,
        lifetime: 0.42,
        pierce: 0,
        aoe: 0.0,
        knockback: 55.0,
        visual: "energy_orb",
        visual_anim: "fly",
        tint: [1.0, 0.7, 0.35],
        proj_scale: 0.5,
        sound: "shoot_shotgun",
    },
    WeaponDef {
        name: "Гром",
        gun: Some(14),
        icon: None,
        damage: 14.0,
        fire_rate: 1.1,
        proj_speed: 430.0,
        spread_deg: 0.5,
        pellets: 1,
        lifetime: 1.1,
        pierce: 2,
        aoe: 0.0,
        knockback: 90.0,
        visual: "arrow",
        visual_anim: "fly_right",
        tint: [1.0, 1.0, 1.0],
        proj_scale: 0.9,
        sound: "shoot_rifle",
    },
    WeaponDef {
        name: "Мортира",
        gun: Some(28),
        icon: None,
        damage: 18.0,
        fire_rate: 0.8,
        proj_speed: 150.0,
        spread_deg: 3.0,
        pellets: 1,
        lifetime: 1.4,
        pierce: 0,
        aoe: 42.0,
        knockback: 120.0,
        visual: "rock",
        visual_anim: "fly",
        tint: [1.0, 0.85, 0.7],
        proj_scale: 1.0,
        sound: "shoot_launcher",
    },
    WeaponDef {
        name: "Посох гроз",
        gun: None,
        icon: Some("staff_sapphire"),
        damage: 8.0,
        fire_rate: 2.5,
        proj_speed: 210.0,
        spread_deg: 4.0,
        pellets: 1,
        lifetime: 1.3,
        pierce: 1,
        aoe: 0.0,
        knockback: 50.0,
        visual: "magic_bolt",
        visual_anim: "fly_right",
        tint: [0.6, 0.7, 1.0],
        proj_scale: 1.0,
        sound: "shoot_magic",
    },
    WeaponDef {
        name: "Рельса",
        gun: Some(18),
        icon: None,
        damage: 10.0,
        fire_rate: 1.6,
        proj_speed: 520.0,
        spread_deg: 0.3,
        pellets: 1,
        lifetime: 1.2,
        pierce: 4,
        aoe: 0.0,
        knockback: 70.0,
        visual: "arrow",
        visual_anim: "fly_right",
        tint: [0.5, 0.95, 1.0],
        proj_scale: 0.9,
        sound: "shoot_rifle",
    },
    WeaponDef {
        name: "Плазма",
        gun: Some(26),
        icon: None,
        damage: 12.0,
        fire_rate: 1.4,
        proj_speed: 200.0,
        spread_deg: 2.0,
        pellets: 1,
        lifetime: 1.3,
        pierce: 0,
        aoe: 26.0,
        knockback: 80.0,
        visual: "energy_orb",
        visual_anim: "fly",
        tint: [1.0, 0.4, 0.9],
        proj_scale: 1.0,
        sound: "shoot_magic",
    },
    WeaponDef {
        name: "Лук охотника",
        gun: None,
        icon: Some("bow_gold"),
        damage: 11.0,
        fire_rate: 2.0,
        proj_speed: 360.0,
        spread_deg: 1.0,
        pellets: 1,
        lifetime: 1.0,
        pierce: 1,
        aoe: 0.0,
        knockback: 50.0,
        visual: "arrow",
        visual_anim: "fly_right",
        tint: [1.0, 1.0, 1.0],
        proj_scale: 0.9,
        sound: "shoot_rifle",
    },
    WeaponDef {
        name: "Пчелиный рой",
        gun: Some(22),
        icon: None,
        damage: 3.0,
        fire_rate: 4.0,
        proj_speed: 260.0,
        spread_deg: 16.0,
        pellets: 3,
        lifetime: 0.7,
        pierce: 0,
        aoe: 0.0,
        knockback: 20.0,
        visual: "magic_bolt",
        visual_anim: "fly_right",
        tint: [1.0, 0.85, 0.2],
        proj_scale: 0.5,
        sound: "shoot_smg",
    },
    WeaponDef {
        name: "Огнемёт",
        gun: Some(24),
        icon: None,
        damage: 2.0,
        fire_rate: 12.0,
        proj_speed: 170.0,
        spread_deg: 20.0,
        pellets: 1,
        lifetime: 0.4,
        pierce: 1,
        aoe: 0.0,
        knockback: 10.0,
        visual: "fireball",
        visual_anim: "fly_right",
        tint: [1.0, 1.0, 1.0],
        proj_scale: 0.6,
        sound: "shoot_smg",
    },
    WeaponDef {
        name: "Морозник",
        gun: Some(19),
        icon: None,
        damage: 9.0,
        fire_rate: 2.2,
        proj_speed: 280.0,
        spread_deg: 2.0,
        pellets: 1,
        lifetime: 1.0,
        pierce: 2,
        aoe: 0.0,
        knockback: 40.0,
        visual: "ice_shard",
        visual_anim: "fly_right",
        tint: [1.0, 1.0, 1.0],
        proj_scale: 0.9,
        sound: "shoot_magic",
    },
    WeaponDef {
        name: "Судный день",
        gun: Some(32),
        icon: None,
        damage: 30.0,
        fire_rate: 0.6,
        proj_speed: 160.0,
        spread_deg: 1.0,
        pellets: 1,
        lifetime: 1.5,
        pierce: 0,
        aoe: 36.0,
        knockback: 140.0,
        visual: "fireball",
        visual_anim: "fly_right",
        tint: [1.0, 0.7, 0.5],
        proj_scale: 1.3,
        sound: "shoot_launcher",
    },
    WeaponDef {
        name: "Клинок стража",
        gun: None,
        icon: Some("sword_steel"),
        damage: 13.0,
        fire_rate: 2.4,
        proj_speed: 0.0,
        spread_deg: 0.0,
        pellets: 1,
        lifetime: 0.2,
        pierce: 0,
        aoe: 0.0,
        knockback: 170.0,
        visual: "slash",
        visual_anim: "slash_right",
        tint: [1.0, 1.0, 1.0],
        proj_scale: 1.8,
        sound: "dash",
    },
];

/// Held weapon sprites are rotated so their local +X follows the aim vector,
/// which assumes the artwork points right. The `bow_gold` icon is drawn facing
/// left (its string sits on the right, so the shot direction is -X), so it gets
/// mirrored horizontally to shoot outward. Gun crops and the other icons
/// already face right and must stay untouched.
pub fn weapon_mirrored(def: &WeaponDef) -> bool {
    matches!(def.icon, Some("bow_gold"))
}

pub fn fire_cooldown(def: &WeaponDef, fire_rate_mult: f32) -> f32 {
    1.0 / (def.fire_rate * fire_rate_mult.max(0.1))
}

/// Directions for one shot: evenly spread pellets + random jitter inside spread.
pub fn pellet_dirs(base: Vec2, def: &WeaponDef, rng: &mut impl Rng) -> Vec<Vec2> {
    let base_angle = base.y.atan2(base.x);
    let spread = def.spread_deg.to_radians();
    let n = def.pellets.max(1);
    (0..n)
        .map(|i| {
            let t = if n == 1 {
                rng.gen_range(-0.5..0.5)
            } else {
                i as f32 / (n - 1) as f32 - 0.5 + rng.gen_range(-0.08..0.08)
            };
            let a = base_angle + t * spread;
            Vec2::new(a.cos(), a.sin())
        })
        .collect()
}

pub fn weapon_damage(def: &WeaponDef, damage_mult: f32, crit: bool) -> f32 {
    def.damage * damage_mult * if crit { 2.0 } else { 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    #[test]
    fn cooldown_matches_fire_rate() {
        let def = &WEAPONS[0];
        assert!((fire_cooldown(def, 1.0) - 1.0 / 3.0).abs() < 1e-6);
        assert!(fire_cooldown(def, 2.0) < fire_cooldown(def, 1.0));
    }

    #[test]
    fn shotgun_pellet_count_and_spread() {
        let mut rng = rand::rngs::StdRng::seed_from_u64(1);
        let def = &WEAPONS[2];
        let dirs = pellet_dirs(Vec2::X, def, &mut rng);
        assert_eq!(dirs.len(), def.pellets as usize);
        let half = def.spread_deg.to_radians() / 2.0 + 0.1;
        for d in dirs {
            assert!((d.length() - 1.0).abs() < 1e-5);
            assert!(d.y.atan2(d.x).abs() <= half);
        }
    }

    #[test]
    fn crit_doubles_damage() {
        let def = &WEAPONS[0];
        assert_eq!(weapon_damage(def, 1.0, false), 6.0);
        assert_eq!(weapon_damage(def, 1.0, true), 12.0);
        assert_eq!(weapon_damage(def, 1.5, false), 9.0);
    }

    #[test]
    fn only_bow_gold_is_mirrored() {
        let mirrored: Vec<usize> = WEAPONS
            .iter()
            .enumerate()
            .filter(|(_, w)| weapon_mirrored(w))
            .map(|(i, _)| i)
            .collect();
        assert_eq!(mirrored, vec![8]);
        assert_eq!(WEAPONS[8].icon, Some("bow_gold"));
    }

    #[test]
    fn weapons_are_distinct() {
        for (i, a) in WEAPONS.iter().enumerate() {
            for b in &WEAPONS[i + 1..] {
                assert!(
                    a.damage != b.damage
                        || a.fire_rate != b.fire_rate
                        || a.pellets != b.pellets
                        || a.aoe != b.aoe
                );
            }
        }
    }
}
