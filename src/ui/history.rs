//! Run history: the hero, weapons and upgrades every finished run ended with.

use crate::assets::GameAssets;
use crate::config::TOTAL_FLOORS;
use crate::game::heroes::{HEROES, PETS};
use crate::game::progression::UPGRADES;
use crate::game::weapons::WEAPONS;
use crate::save::SaveData;
use crate::states::HistoryRoot;
use crate::ui::achievements::AchievementGrid;
use crate::ui::shop::{picture, portrait};
use crate::ui::*;
use bevy::prelude::*;

/// hero (and pet), both weapons and all upgrades in one wrapping row
pub fn build_summary(
    commands: &mut Commands,
    assets: &GameAssets,
    hero: usize,
    pet: Option<usize>,
    weapons: [usize; 2],
    upgrades: &[u8],
) -> Entity {
    let hero_def = &HEROES[hero.min(HEROES.len() - 1)];
    let mut parts = vec![portrait(commands, assets, hero_def.char)];
    if let Some(p) = pet.and_then(|p| PETS.get(p)) {
        parts.push(portrait(commands, assets, p.char));
    }
    let mut weapon_rows = vec![];
    for w in weapons {
        let w = w.min(WEAPONS.len() - 1);
        let def = &WEAPONS[w];
        let sprite = crate::game::player::gun_sprite(assets, w);
        let image = ImageNode {
            image: sprite.image,
            texture_atlas: sprite.texture_atlas,
            flip_x: sprite.flip_x,
            ..default()
        };
        let (width, height) = if def.gun.is_some() {
            (40.0, 24.0)
        } else {
            (28.0, 28.0)
        };
        let img = picture(commands, image, width, height);
        let name = label(commands, assets, def.name, 12.0, TEXT_MAIN);
        let row = commands
            .spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(4.0),
                ..default()
            })
            .add_children(&[img, name])
            .id();
        weapon_rows.push(row);
    }
    let weapon_column = commands
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            ..default()
        })
        .add_children(&weapon_rows)
        .id();
    parts.push(weapon_column);
    let mut chips = vec![];
    for (i, &n) in upgrades.iter().enumerate() {
        if n == 0 || i >= UPGRADES.len() {
            continue;
        }
        let img = icon(commands, assets, UPGRADES[i].icon, 28.0);
        let count = label(commands, assets, &format!("x{n}"), 11.0, TEXT_GOLD);
        let chip = commands
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            })
            .add_children(&[img, count])
            .id();
        chips.push(chip);
    }
    if chips.is_empty() {
        chips.push(label(commands, assets, "без усилений", 12.0, TEXT_MAIN));
    }
    let chip_row = commands
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(6.0),
            row_gap: Val::Px(4.0),
            max_width: Val::Px(520.0),
            ..default()
        })
        .add_children(&chips)
        .id();
    parts.push(chip_row);
    commands
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(16.0),
            row_gap: Val::Px(6.0),
            ..default()
        })
        .add_children(&parts)
        .id()
}

pub fn spawn_history(mut commands: Commands, assets: Res<GameAssets>, save: Res<SaveData>) {
    let root = crate::ui::screen::root(
        &mut commands,
        HistoryRoot,
        "ИСТОРИЯ",
        UiAction::BackMenu,
        &assets,
    );
    // same scroll marker as the achievements grid: the wheel scrolls it
    let list = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            max_width: Val::Px(1100.0),
            flex_grow: 1.0,
            min_height: Val::Px(0.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(10.0),
            overflow: Overflow::scroll_y(),
            ..default()
        })
        .insert(AchievementGrid)
        .id();
    let mut cards = vec![];
    if save.meta.history.is_empty() {
        cards.push(label(
            &mut commands,
            &assets,
            "Пока пусто: завершите забег, и он появится здесь",
            16.0,
            TEXT_MAIN,
        ));
    }
    for r in &save.meta.history {
        let hero = HEROES[r.hero.min(HEROES.len() - 1)].name;
        let mut title = format!(
            "{} · этаж {} из {} · {hero}",
            if r.victory {
                "ПОБЕДА"
            } else {
                "Гибель"
            },
            r.floor + 1,
            TOTAL_FLOORS
        );
        if r.daily > 0 {
            title = format!(
                "Забег дня {} · счёт {} · {title}",
                crate::run::date_label(r.daily),
                crate::run::score(r)
            );
        }
        let color = if r.victory {
            TEXT_GOLD
        } else {
            Color::srgb(0.9, 0.5, 0.45)
        };
        let title = label(&mut commands, &assets, &title, 16.0, color);
        let secs = r.time as u32;
        let info = format!(
            "Убийств {} · монет {} · время {}:{:02}",
            r.kills,
            r.coins,
            secs / 60,
            secs % 60
        );
        let info = label(&mut commands, &assets, &info, 12.0, TEXT_MAIN);
        let summary = build_summary(
            &mut commands,
            &assets,
            r.hero,
            r.pet,
            r.weapons,
            &r.upgrades,
        );
        let card = ui_panel(
            &mut commands,
            &assets,
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(12.0)),
                row_gap: Val::Px(4.0),
                flex_shrink: 0.0,
                ..default()
            },
            false,
        );
        commands.entity(card).add_children(&[title, info, summary]);
        cards.push(card);
    }
    commands.entity(list).add_children(&cards);
    let foot = crate::ui::screen::footer(&mut commands, &assets);
    commands.entity(root).add_children(&[list, foot]);
}
