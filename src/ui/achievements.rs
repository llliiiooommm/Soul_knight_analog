//! Achievements screen: all achievements, progress, unlocked state, counter.

use crate::achievements::{RunSignals, ACH_DEFS};
use crate::assets::GameAssets;
use crate::save::SaveData;
use crate::states::AchievementsRoot;
use crate::ui::*;
use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;

#[derive(Component)]
pub struct AchievementGrid;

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
    let title = crate::ui::screen::section_title(
        &mut commands,
        &assets,
        "ЛЕТОПИСЬ КРИПТЫ  ·  ИСПЫТАНИЯ И НАГРАДЫ",
    );
    let counter = label(
        &mut commands,
        &assets,
        &format!("Открыто {} / {}", unlocked, ACH_DEFS.len()),
        16.0,
        TEXT_MAIN,
    );
    let grid = commands
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            width: Val::Percent(100.0),
            max_width: Val::Px(1420.0),
            flex_grow: 1.0,
            overflow: Overflow::scroll_y(),
            padding: UiRect::all(Val::Px(10.0)),
            row_gap: Val::Px(14.0),
            column_gap: Val::Px(14.0),
            ..default()
        })
        .insert(AchievementGrid)
        .id();
    let mut cards = vec![];
    for (id, def) in ACH_DEFS.iter().enumerate() {
        let is_open = save.ach.unlocked[id];
        let (cur, target) = crate::achievements::progress(id, &save.meta, &signals, is_open);
        let card = ui_panel(
            &mut commands,
            &assets,
            Node {
                width: Val::Px(270.0),
                min_width: Val::Px(220.0),
                max_width: Val::Px(330.0),
                min_height: Val::Px(196.0),
                flex_grow: 1.0,
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(12.0)),
                ..default()
            },
            true,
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
                    width: Val::Px(48.0),
                    height: Val::Px(48.0),
                    ..default()
                },
            ))
            .id();
        let name = label(
            &mut commands,
            &assets,
            def.name,
            15.0,
            if is_open {
                TEXT_GOLD
            } else {
                Color::srgb(0.6, 0.6, 0.65)
            },
        );
        let desc = label(&mut commands, &assets, def.desc, 10.0, TEXT_MAIN);
        commands.entity(name).insert((
            Node {
                width: Val::Percent(100.0),
                ..default()
            },
            TextLayout::new_with_justify(JustifyText::Center),
        ));
        commands.entity(desc).insert((
            Node {
                width: Val::Percent(100.0),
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
            12.0,
            if is_open {
                Color::srgb(0.5, 0.9, 0.6)
            } else {
                Color::srgb(0.7, 0.7, 0.75)
            },
        );
        let (bar, fill) = status_bar(
            &mut commands,
            &assets,
            220.0,
            if is_open {
                Color::srgb(0.35, 0.85, 0.48)
            } else {
                Color::srgb(0.72, 0.42, 0.18)
            },
        );
        commands.entity(fill).insert(Node {
            width: Val::Percent((cur as f32 / target.max(1) as f32 * 100.0).min(100.0)),
            height: Val::Percent(100.0),
            ..default()
        });
        commands
            .entity(card)
            .add_children(&[ic, name, desc, prog, bar]);
        cards.push(card);
    }
    commands.entity(grid).add_children(&cards);
    let back = crate::ui::screen::footer(&mut commands, &assets);
    commands
        .entity(root)
        .add_children(&[title, counter, grid, back]);
}

/// The grid is intentionally scrollable on compact windows. Mouse-wheel input
/// is kept local to this screen and does not affect gameplay state.
pub fn scroll_achievements(
    mut wheel: EventReader<MouseWheel>,
    mut grid: Query<&mut ScrollPosition, With<AchievementGrid>>,
) {
    let dy: f32 = wheel.read().map(|event| event.y).sum();
    if dy == 0.0 {
        return;
    }
    for mut scroll in &mut grid {
        scroll.offset_y = (scroll.offset_y - dy * 48.0).max(0.0);
    }
}
