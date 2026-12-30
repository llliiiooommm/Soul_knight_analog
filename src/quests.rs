//! The elder's quests, their rewards and hero skins.

use crate::save::{Meta, SaveData};

pub struct QuestDef {
    pub name: &'static str,
    pub desc: &'static str,
    pub reward: &'static str,
    pub target: u32,
}

pub const QUESTS: [QuestDef; 8] = [
    QuestDef {
        name: "Охота на мимиков",
        desc: "Убейте 3 мимиков",
        reward: "питомец Призрак",
        target: 3,
    },
    QuestDef {
        name: "Освободитель",
        desc: "Спасите 3 пленников",
        reward: "питомец Слизень",
        target: 3,
    },
    QuestDef {
        name: "Гроза боссов",
        desc: "Победите 5 боссов",
        reward: "скин Золотой",
        target: 5,
    },
    QuestDef {
        name: "Коллекционер",
        desc: "Найдите 8 реликвий",
        reward: "скин Теневой",
        target: 8,
    },
    QuestDef {
        name: "Без царапины",
        desc: "Зачистите этаж без урона",
        reward: "скин Призрачный",
        target: 1,
    },
    QuestDef {
        name: "Шахтёр",
        desc: "Соберите 40 монет на вагонетке",
        reward: "150 монет",
        target: 40,
    },
    QuestDef {
        name: "Глубже",
        desc: "Дойдите до 10-го этажа",
        reward: "200 монет",
        target: 10,
    },
    QuestDef {
        name: "Чемпион",
        desc: "Пройдите кампанию",
        reward: "скин Кровавый",
        target: 1,
    },
];

pub const SKINS: [(&str, [f32; 3]); 5] = [
    ("Обычный", [1.0, 1.0, 1.0]),
    ("Золотой", [1.25, 1.05, 0.45]),
    ("Теневой", [0.55, 0.5, 0.75]),
    ("Призрачный", [0.65, 1.15, 1.2]),
    ("Кровавый", [1.2, 0.5, 0.5]),
];

pub fn progress(i: usize, m: &Meta) -> u32 {
    let v = match i {
        0 => m.mimics,
        1 => m.rescued,
        2 => m.bosses_killed,
        3 => m.relics_found,
        4 => m.flawless,
        5 => m.minecart_coins,
        6 => {
            if m.runs > 0 {
                m.best_floor as u32 + 1
            } else {
                0
            }
        }
        _ => m.wins,
    };
    v.min(QUESTS[i].target)
}

/// hand out the reward once the target is reached
pub fn claim(save: &mut SaveData, i: usize) -> bool {
    let m = &mut save.meta;
    if i >= QUESTS.len() || m.quests_claimed.contains(&i) || progress(i, m) < QUESTS[i].target {
        return false;
    }
    m.quests_claimed.push(i);
    match i {
        0 => m.pets_owned.push(2),
        1 => m.pets_owned.push(3),
        2 => m.skins_owned.push(1),
        3 => m.skins_owned.push(2),
        4 => m.skins_owned.push(3),
        5 => m.bank += 150,
        6 => m.bank += 200,
        _ => m.skins_owned.push(4),
    }
    true
}
