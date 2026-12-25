//! Run stats, run-scoped upgrades and permanent (meta) upgrades.

use crate::game::heroes::HEROES;
use crate::save::{Meta, RunSnapshot, UPGRADE_COUNT};
use bevy::prelude::*;
use rand::Rng;

pub const MAX_STACKS: u8 = 5;

#[derive(Resource, Clone, Debug)]
pub struct RunStats {
    pub seed: u64,
    pub floor: u8,
    pub hp: i32,
    pub max_hp: i32,
    pub coins: u32,
    pub kills: u32,
    pub elapsed: f32,
    pub weapons: [usize; 2],
    pub slot: usize,
    pub upgrades: [u8; UPGRADE_COUNT],
    pub boss_dead: bool,
    pub opened_chests: Vec<usize>,
    pub hero: usize,
}

impl RunStats {
    pub fn new(seed: u64, meta: &Meta, floor: u8) -> Self {
        let hero = meta.hero.min(HEROES.len() - 1);
        let max_hp =
            crate::config::PLAYER_BASE_HP + HEROES[hero].hp_bonus + meta.perm[0] as i32;
        Self {
            seed,
            floor,
            hp: max_hp,
            max_hp,
            coins: 10 * meta.perm[2] as u32,
            kills: 0,
            elapsed: 0.0,
            weapons: [HEROES[hero].weapon, 0],
            hero,
            slot: 0,
            upgrades: [0; UPGRADE_COUNT],
            boss_dead: false,
            opened_chests: vec![],
        }
    }
    pub fn from_snapshot(s: &RunSnapshot) -> Self {
        let mut upgrades = [0; UPGRADE_COUNT];
        for (i, v) in s.upgrades.iter().take(UPGRADE_COUNT).enumerate() {
            upgrades[i] = (*v).min(MAX_STACKS);
        }
        Self {
            seed: s.seed,
            floor: s.floor,
            hp: s.hp,
            max_hp: s.max_hp,
            coins: s.coins,
            kills: s.kills,
            elapsed: s.elapsed,
            weapons: s.weapons,
            slot: s.slot.min(1),
            upgrades,
            boss_dead: s.boss_dead,
            opened_chests: s.opened_chests.clone(),
            hero: s.hero.min(HEROES.len() - 1),
        }
    }
    pub fn snapshot(&self, cleared: &std::collections::HashSet<usize>) -> RunSnapshot {
        RunSnapshot {
            seed: self.seed,
            floor: self.floor,
            hp: self.hp,
            max_hp: self.max_hp,
            coins: self.coins,
            kills: self.kills,
            weapons: self.weapons,
            slot: self.slot,
            upgrades: self.upgrades.to_vec(),
            elapsed: self.elapsed,
            cleared: cleared.iter().copied().collect(),
            opened_chests: self.opened_chests.clone(),
            boss_dead: self.boss_dead,
            hero: self.hero,
        }
    }
    pub fn weapon(&self) -> usize {
        self.weapons[self.slot]
    }
    pub fn damage_mult(&self, meta: &Meta) -> f32 {
        (1.0 + 0.15 * self.upgrades[0] as f32) * (1.0 + 0.05 * meta.perm[1] as f32)
    }
    pub fn fire_rate_mult(&self) -> f32 {
        1.0 + 0.12 * self.upgrades[1] as f32
    }
    pub fn speed_mult(&self) -> f32 {
        (1.0 + 0.08 * self.upgrades[2] as f32) * HEROES[self.hero].speed
    }
    pub fn dash_cd_mult(&self) -> f32 {
        (0.85f32).powi(self.upgrades[4] as i32)
    }
    pub fn proj_speed_mult(&self) -> f32 {
        1.0 + 0.15 * self.upgrades[5] as f32
    }
    pub fn magnet(&self) -> f32 {
        crate::config::BASE_MAGNET * (1.0 + 0.4 * self.upgrades[6] as f32)
    }
    pub fn crit_chance(&self) -> f32 {
        0.10 * self.upgrades[7] as f32
    }
    pub fn vamp_chance(&self) -> f32 {
        0.05 * self.upgrades[8] as f32
    }
    pub fn armor_mult(&self) -> f32 {
        (0.9f32).powi(self.upgrades[9] as i32)
    }
    pub fn burn_chance(&self) -> f32 {
        0.2 * self.upgrades[11] as f32
    }
    pub fn freeze_chance(&self) -> f32 {
        0.08 * self.upgrades[12] as f32
    }
    pub fn chain_chance(&self) -> f32 {
        0.15 * self.upgrades[13] as f32
    }
}

pub struct UpgradeDef {
    pub name: &'static str,
    pub desc: &'static str,
    pub icon: &'static str,
}

/// index order matches RunStats::upgrades
pub const UPGRADES: [UpgradeDef; UPGRADE_COUNT] = [
    UpgradeDef {
        name: "Порох крупнее",
        desc: "+15% урона оружия",
        icon: "bomb",
    },
    UpgradeDef {
        name: "Лёгкий спуск",
        desc: "+12% скорострельности",
        icon: "ring_gold_ruby",
    },
    UpgradeDef {
        name: "Крылатые сапоги",
        desc: "+8% скорости движения",
        icon: "boots_winged",
    },
    UpgradeDef {
        name: "Красный настой",
        desc: "+2 макс. здоровья и лечение 2",
        icon: "potion_flask_red",
    },
    UpgradeDef {
        name: "Плащ ветра",
        desc: "−15% перезарядки рывка",
        icon: "cape_red",
    },
    UpgradeDef {
        name: "Тугая тетива",
        desc: "+15% скорости снарядов",
        icon: "arrow",
    },
    UpgradeDef {
        name: "Кошель-магнит",
        desc: "+40% радиуса подбора",
        icon: "coin_bag",
    },
    UpgradeDef {
        name: "Кости судьбы",
        desc: "+10% шанс крита (×2 урон)",
        icon: "dice",
    },
    UpgradeDef {
        name: "Рубиновый амулет",
        desc: "+5% шанс лечения при убийстве",
        icon: "amulet_ruby",
    },
    UpgradeDef {
        name: "Звёздный щит",
        desc: "−10% получаемого урона",
        icon: "shield_kite_star",
    },
    UpgradeDef {
        name: "Рикошет",
        desc: "Пули отскакивают от стен",
        icon: "shield_round_iron",
    },
    UpgradeDef {
        name: "Горящий порох",
        desc: "+20% шанс поджечь",
        icon: "fire_essence",
    },
    UpgradeDef {
        name: "Иней на дуле",
        desc: "+8% шанс заморозить",
        icon: "frost_shard",
    },
    UpgradeDef {
        name: "Искры бури",
        desc: "+15% шанс цепной молнии",
        icon: "rune_storm",
    },
];

pub fn apply_upgrade(stats: &mut RunStats, id: usize) -> bool {
    if id >= UPGRADE_COUNT || stats.upgrades[id] >= MAX_STACKS {
        return false;
    }
    stats.upgrades[id] += 1;
    if id == 3 {
        stats.max_hp += 2;
        stats.hp = (stats.hp + 2).min(stats.max_hp);
    }
    true
}

/// three distinct upgrades that are not at the stack cap
pub fn offer_upgrades(rng: &mut impl Rng, stats: &RunStats) -> Vec<usize> {
    let mut pool: Vec<usize> = (0..UPGRADE_COUNT)
        .filter(|&i| stats.upgrades[i] < MAX_STACKS)
        .collect();
    let mut out = vec![];
    while !pool.is_empty() && out.len() < 3 {
        let i = rng.gen_range(0..pool.len());
        out.push(pool.remove(i));
    }
    out
}

pub struct PermDef {
    pub name: &'static str,
    pub desc: &'static str,
    pub icon: &'static str,
    pub max: u8,
    pub base_cost: u32,
}

pub const PERMS: [PermDef; 3] = [
    PermDef {
        name: "Крепкое сердце",
        desc: "+1 стартовое здоровье",
        icon: "potion_bottle_red",
        max: 5,
        base_cost: 25,
    },
    PermDef {
        name: "Стойка стрелка",
        desc: "+5% постоянного урона",
        icon: "sword_flame",
        max: 5,
        base_cost: 30,
    },
    PermDef {
        name: "Заначка",
        desc: "+10 стартовых монет",
        icon: "coin_pile",
        max: 3,
        base_cost: 20,
    },
];

pub fn perm_cost(id: usize, level: u8) -> u32 {
    PERMS[id].base_cost * (level as u32 + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgrades_change_stats_and_cap() {
        let mut s = RunStats::new(1, &Meta::default(), 0);
        let meta = Meta::default();
        let d0 = s.damage_mult(&meta);
        assert!(apply_upgrade(&mut s, 0));
        assert!(s.damage_mult(&meta) > d0);
        for _ in 0..10 {
            apply_upgrade(&mut s, 0);
        }
        assert_eq!(s.upgrades[0], MAX_STACKS);
        assert!(!apply_upgrade(&mut s, 0));
    }

    #[test]
    fn max_hp_upgrade_heals() {
        let mut s = RunStats::new(1, &Meta::default(), 0);
        s.hp = 5;
        apply_upgrade(&mut s, 3);
        assert_eq!(s.max_hp, crate::config::PLAYER_BASE_HP + 2);
        assert_eq!(s.hp, 7);
    }

    #[test]
    fn offers_distinct_and_not_maxed() {
        use rand::SeedableRng;
        let mut s = RunStats::new(1, &Meta::default(), 0);
        s.upgrades = [MAX_STACKS; UPGRADE_COUNT];
        s.upgrades[2] = 0;
        s.upgrades[5] = 0;
        let mut rng = rand::rngs::StdRng::seed_from_u64(3);
        let offer = offer_upgrades(&mut rng, &s);
        assert_eq!(offer.len(), 2);
        assert!(offer.contains(&2) && offer.contains(&5));
    }

    #[test]
    fn snapshot_roundtrip() {
        let mut s = RunStats::new(9, &Meta::default(), 1);
        s.coins = 17;
        apply_upgrade(&mut s, 7);
        let cleared = std::collections::HashSet::from([2, 4]);
        let snap = s.snapshot(&cleared);
        let back = RunStats::from_snapshot(&snap);
        assert_eq!(back.coins, 17);
        assert_eq!(back.upgrades[7], 1);
        assert_eq!(back.seed, 9);
    }
}
