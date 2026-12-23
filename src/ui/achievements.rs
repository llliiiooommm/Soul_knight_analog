//! Achievements screen: all achievements, progress, unlocked state, counter.

use crate::achievements::{RunSignals, ACH_DEFS};
use crate::assets::GameAssets;
use crate::save::SaveData;
use crate::states::AchievementsRoot;
use crate::ui::*;
use bevy::prelude::*;

pub fn spawn_achievements(
    mut commands: Commands,
    assets: Res<GameAssets>,
    save: Res<SaveData>,
    signals: Res<RunSignals>,
) {
    let root = crate::ui::screen::root(
        &mut commands,
        AchievementsRoot,
        "ДОСТИЖЕНИЯ",
        UiAction::BackMenu,
        &assets,
    );
    let unlocked = save.ach.unlocked.iter().filter(|&&u| u).count();
    let title = crate::ui::screen::section_title(&mut commands, &assets, "Летопись крипты");
    let counter = label(
        &mut commands,
        &assets,
        &format!("Открыто {} / {}", unlocked, ACH_DEFS.len()),
        18.0,
        TEXT_MAIN,
    );
    let grid = commands
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            max_width: Val::Px(1240.0),
            padding: UiRect::all(Val::Px(8.0)),
            row_gap: Val::Px(4.0),
            column_gap: Val::Px(4.0),
            ..default()
        })
        .id();
    let mut cards = vec![];
    for (id, def) in ACH_DEFS.iter().enumerate() {
        let is_open = save.ach.unlocked[id];
        let (cur, target) = crate::achievements::progress(id, &save.meta, &signals, is_open);
        let card = ui_panel(
            &mut commands,
            &assets,
            Node {
                width: Val::Px(250.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(6.0)),
                margin: UiRect::all(Val::Px(6.0)),
                ..default()
            },
            false,
        );
        let icon_img = assets
            .ach_icons
            .get(def.icon)
            .cloned()
            .unwrap_or_else(|| assets.gun(0));
        let ic = commands
            .spawn((
                ImageNode {
                    image: icon_img,
                    color: if is_open {
                        Color::WHITE
                    } else {
                        Color::srgb(0.35, 0.35, 0.4)
                    },
                    ..default()
                },
                Node {
                    width: Val::Px(24.0),
                    height: Val::Px(24.0),
                    ..default()
                },
            ))
            .id();
        let name = label(
            &mut commands,
            &assets,
            def.name,
            12.0,
            if is_open {
                TEXT_GOLD
            } else {
                Color::srgb(0.6, 0.6, 0.65)
            },
        );
        let desc = label(&mut commands, &assets, def.desc, 10.0, TEXT_MAIN);
        commands.entity(name).insert((
            Node {
                width: Val::Px(200.0),
                ..default()
            },
            TextLayout::new_with_justify(JustifyText::Center),
        ));
        commands.entity(desc).insert((
            Node {
                width: Val::Px(200.0),
                ..default()
            },
            TextLayout::new_with_justify(JustifyText::Center),
        ));
        let prog = label(
            &mut commands,
            &assets,
            &if is_open {
                format!("Получено (#{})", save.ach.order[id])
            } else {
                format!("{cur} / {target}")
            },
            10.0,
            if is_open {
                Color::srgb(0.5, 0.9, 0.6)
            } else {
                Color::srgb(0.7, 0.7, 0.75)
            },
        );
        commands.entity(card).add_children(&[ic, name, desc, prog]);
        cards.push(card);
    }
    commands.entity(grid).add_children(&cards);
    let back = crate::ui::screen::footer(&mut commands, &assets);
    commands
        .entity(root)
        .add_children(&[title, counter, grid, back]);
}
