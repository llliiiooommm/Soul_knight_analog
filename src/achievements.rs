//! Achievement definitions, unlock conditions and progress (pure, testable).

use crate::save::{Meta, ACH_COUNT};
use bevy::prelude::*;

/// Transient per-run signals that some achievements depend on.
#[derive(Resource, Default, Clone)]
pub struct RunSignals {
    pub floor_no_damage: bool,
    pub won_with_magic: bool,
}

/// Pending achievement toast notifications (ids), consumed by the UI.
#[derive(Resource, Default)]
pub struct ToastQueue(pub Vec<usize>);

/// Unlock an achievement once; returns true if newly unlocked.
pub fn unlock(save: &mut crate::save::SaveData, queue: &mut ToastQueue, id: usize) -> bool {
    if id >= crate::save::ACH_COUNT || save.ach.unlocked[id] {
        return false;
    }
    save.ach.unlocked[id] = true;
    save.ach.order[id] = save.ach.next_order;
    save.ach.next_order += 1;
    save.ach.recent.insert(0, id);
    save.ach.recent.truncate(5);
    queue.0.push(id);
    true
}

pub struct AchDef {
    pub name: &'static str,
    pub desc: &'static str,
    pub icon: &'static str,
    /// Some(target) for cumulative achievements, None for one-shot feats.
    pub target: Option<u32>,
}

pub const ACH_DEFS: [AchDef; ACH_COUNT] = [
    AchDef {
        name: "Первая кровь",
        desc: "Убейте первого врага",
        icon: "pin_bronze.png",
        target: Some(1),
    },
    AchDef {
        name: "Убийца стражей",
        desc: "Победите первого босса",
        icon: "trophy_bronze.png",
        target: Some(1),
    },
    AchDef {
        name: "Охотник за сокровищами",
        desc: "Откройте первый сундук",
        icon: "chest_brown.png",
        target: Some(1),
    },
    AchDef {
        name: "Мелочь в кармане",
        desc: "Накопите 100 монет за все забеги",
        icon: "coin_bronze.png",
        target: Some(100),
    },
    AchDef {
        name: "Сундук золота",
        desc: "Накопите 500 монет за все забеги",
        icon: "coin_gold.png",
        target: Some(500),
    },
    AchDef {
        name: "Жнец",
        desc: "Убейте 25 врагов",
        icon: "medal_bronze.png",
        target: Some(25),
    },
    AchDef {
        name: "Центурион",
        desc: "Убейте 100 врагов",
        icon: "medal_gold.png",
        target: Some(100),
    },
    AchDef {
        name: "Глубина 5",
        desc: "Дойдите до 5-го этажа",
        icon: "star_bronze.png",
        target: Some(5),
    },
    AchDef {
        name: "Глубина 10",
        desc: "Дойдите до 10-го этажа",
        icon: "star_silver.png",
        target: Some(10),
    },
    AchDef {
        name: "Глубина 15",
        desc: "Дойдите до 15-го этажа",
        icon: "star_gold.png",
        target: Some(15),
    },
    AchDef {
        name: "Чемпион крипты",
        desc: "Пройдите кампанию до победы",
        icon: "trophy_gold.png",
        target: Some(1),
    },
    AchDef {
        name: "Повелитель гроз",
        desc: "Победите с посохом гроз в руках",
        icon: "crystal.png",
        target: None,
    },
    AchDef {
        name: "Неприкасаемый",
        desc: "Зачистите этаж без получения урона",
        icon: "shield_gold.png",
        target: None,
    },
    AchDef {
        name: "Мастер рывка",
        desc: "Сделайте 50 рывков",
        icon: "heart_bronze.png",
        target: Some(50),
    },
    AchDef {
        name: "Коллекционер усилений",
        desc: "Возьмите 10 улучшений",
        icon: "gift_red.png",
        target: Some(10),
    },
    AchDef {
        name: "Арсенал",
        desc: "Подберите 8 единиц оружия",
        icon: "gift_green_open.png",
        target: Some(8),
    },
    AchDef {
        name: "Охотник на мимиков",
        desc: "Убейте 5 мимиков",
        icon: "chest_gold_open.png",
        target: Some(5),
    },
    AchDef {
        name: "Спаситель",
        desc: "Освободите 3 пленников",
        icon: "heart_red.png",
        target: Some(3),
    },
    AchDef {
        name: "Деревня растёт",
        desc: "Освободите 6 пленников",
        icon: "heart_gold.png",
        target: Some(6),
    },
    AchDef {
        name: "Искатель тайн",
        desc: "Взорвите 3 тайника",
        icon: "diamond.png",
        target: Some(3),
    },
    AchDef {
        name: "Реликварий",
        desc: "Найдите 10 реликвий",
        icon: "crown_silver.png",
        target: Some(10),
    },
    AchDef {
        name: "Сделка с тьмой",
        desc: "Примите проклятие",
        icon: "pin_gold.png",
        target: Some(1),
    },
    AchDef {
        name: "Вагонетчик",
        desc: "Соберите 50 монет на вагонетке",
        icon: "coin_silver.png",
        target: Some(50),
    },
    AchDef {
        name: "Соперник",
        desc: "Сыграйте 3 забега дня",
        icon: "medal_silver.png",
        target: Some(3),
    },
    AchDef {
        name: "Гроза боссов",
        desc: "Победите 10 боссов",
        icon: "trophy_silver.png",
        target: Some(10),
    },
    AchDef {
        name: "Мясник",
        desc: "Убейте 500 врагов",
        icon: "shield_bronze.png",
        target: Some(500),
    },
    AchDef {
        name: "Сквозь тьму",
        desc: "Победите на высокой сложности",
        icon: "shield_silver.png",
        target: Some(1),
    },
    AchDef {
        name: "Легенда",
        desc: "Победите 3 раза",
        icon: "crown_gold.png",
        target: Some(3),
    },
];

/// current metric value for an achievement (for progress display)
pub fn metric(id: usize, m: &Meta, sig: &RunSignals) -> u32 {
    match id {
        0 | 5 | 6 => m.total_kills,
        1 => m.bosses_killed,
        2 => m.chests_opened,
        3 | 4 => m.coins_total,
        7 => (m.best_floor + 1) as u32,
        8 => (m.best_floor + 1) as u32,
        9 => (m.best_floor + 1) as u32,
        10 => m.wins,
        11 => u32::from(sig.won_with_magic),
        12 => u32::from(sig.floor_no_damage),
        13 => m.dashes,
        14 => m.upgrades_taken,
        15 => m.weapons_picked,
        16 => m.mimics,
        17 => m.rescued,
        18 => m.rescued,
        19 => m.secrets,
        20 => m.relics_found,
        21 => m.deals,
        22 => m.minecart_coins,
        23 => m.daily_runs,
        24 => m.bosses_killed,
        25 => m.total_kills,
        26 => m.hard_wins,
        27 => m.wins,
        _ => 0,
    }
}

pub fn condition_met(id: usize, m: &Meta, sig: &RunSignals) -> bool {
    match ACH_DEFS[id].target {
        Some(t) => metric(id, m, sig) >= t,
        None => metric(id, m, sig) >= 1,
    }
}

/// (current, target) for progress UI; one-shot feats report 0/1 or 1/1
pub fn progress(id: usize, m: &Meta, sig: &RunSignals, unlocked: bool) -> (u32, u32) {
    let t = ACH_DEFS[id].target.unwrap_or(1);
    if unlocked {
        (t, t)
    } else {
        (metric(id, m, sig).min(t), t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_blood_unlocks_on_kill() {
        let mut m = Meta::default();
        let sig = RunSignals::default();
        assert!(!condition_met(0, &m, &sig));
        m.total_kills = 1;
        assert!(condition_met(0, &m, &sig));
    }

    #[test]
    fn depth_uses_floor_number() {
        let mut m = Meta::default();
        let sig = RunSignals::default();
        m.best_floor = 4; // reached floor 5
        assert!(condition_met(7, &m, &sig));
        assert!(!condition_met(8, &m, &sig));
        m.best_floor = 14;
        assert!(condition_met(9, &m, &sig));
    }

    #[test]
    fn progress_caps_and_reports_unlocked() {
        let mut m = Meta::default();
        let sig = RunSignals::default();
        m.total_kills = 40;
        assert_eq!(progress(5, &m, &sig, false), (25, 25));
        assert_eq!(progress(5, &m, &sig, true), (25, 25));
        m.total_kills = 3;
        assert_eq!(progress(5, &m, &sig, false), (3, 25));
    }

    #[test]
    fn signal_achievements() {
        let m = Meta::default();
        let mut sig = RunSignals::default();
        assert!(!condition_met(11, &m, &sig));
        sig.won_with_magic = true;
        assert!(condition_met(11, &m, &sig));
        sig.floor_no_damage = true;
        assert!(condition_met(12, &m, &sig));
    }
}
