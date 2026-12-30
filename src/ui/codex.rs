//! The elder's quest board and the bestiary.

use crate::assets::GameAssets;
use crate::game::bosses::BOSS_DEFS;
use crate::game::enemies::ENEMY_DEFS;
use crate::quests::{progress, QUESTS, SKINS};
use crate::save::{SaveData, BESTIARY_SIZE};
use crate::states::CodexRoot;
use crate::ui::achievements::AchievementGrid;
use crate::ui::scale::PortraitAnim;
use crate::ui::*;
use bevy::prelude::*;

/// set after a click so the quest board is rebuilt
#[derive(Resource, Default)]
pub struct CodexDirty(pub bool);

/// one line per enemy (in ENEMY_DEFS order), then per boss
const LORE: [&str; BESTIARY_SIZE] = [
    "Ползёт прямо на тебя.",
    "Держит дистанцию и кидает ножи.",
    "Пикирует рывком.",
    "Крепкий и упрямый.",
    "Проходит сквозь стены.",
    "Не ходит, но плюётся спорами кольцом.",
    "Мелкая и быстрая.",
    "Бросается рывком.",
    "Быстрый охотник.",
    "Медленный. Топает так, что дрожит пол.",
    "Поджигает землю у тебя под ногами.",
    "Появляется за спиной.",
    "Зовёт крыс на помощь.",
    "Подбегает и взрывается.",
    "Видишь красную линию - уходи с неё.",
    "Распадается на маленьких.",
    "Лечит своих. Убивай первым.",
    "Сундук, который кусается.",
    "Обломок большого слизня.",
    "Камни, тараны и землетрясение.",
    "Паутина, выводок и прыжок.",
    "Телепорт, спираль клинков и свита.",
    "Несётся раз за разом и зовёт стаю.",
    "Метеоры, огненные спирали и порох.",
];

pub fn spawn_quests(
    mut commands: Commands,
    assets: Res<GameAssets>,
    save: Res<SaveData>,
    mut dirty: ResMut<CodexDirty>,
) {
    dirty.0 = false;
    build_quests(&mut commands, &assets, &save);
}

pub fn update_quests(
    mut commands: Commands,
    assets: Res<GameAssets>,
    save: Res<SaveData>,
    mut dirty: ResMut<CodexDirty>,
    roots: Query<Entity, With<CodexRoot>>,
) {
    if !dirty.0 {
        return;
    }
    dirty.0 = false;
    for e in &roots {
        commands.entity(e).despawn();
    }
    build_quests(&mut commands, &assets, &save);
}

fn scroll_list(commands: &mut Commands, wrap: bool) -> Entity {
    commands
        .spawn(Node {
            width: Val::Percent(100.0),
            max_width: Val::Px(1120.0),
            flex_grow: 1.0,
            min_height: Val::Px(0.0),
            flex_direction: if wrap {
                FlexDirection::Row
            } else {
                FlexDirection::Column
            },
            flex_wrap: if wrap {
                FlexWrap::Wrap
            } else {
                FlexWrap::NoWrap
            },
            justify_content: if wrap {
                JustifyContent::Center
            } else {
                JustifyContent::FlexStart
            },
            align_content: AlignContent::FlexStart,
            column_gap: Val::Px(10.0),
            row_gap: Val::Px(10.0),
            overflow: Overflow::scroll_y(),
            ..default()
        })
        .insert(AchievementGrid)
        .id()
}

fn card(commands: &mut Commands, assets: &GameAssets, width: Val) -> Entity {
    ui_panel(
        commands,
        assets,
        Node {
            width,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::all(Val::Px(12.0)),
            row_gap: Val::Px(5.0),
            flex_shrink: 0.0,
            ..default()
        },
        false,
    )
}

fn build_quests(commands: &mut Commands, assets: &GameAssets, save: &SaveData) {
    let meta = &save.meta;
    let root = crate::ui::screen::root(
        commands,
        CodexRoot,
        "СТАРЕЙШИНА",
        UiAction::BackMenu,
        assets,
    );
    let list = scroll_list(commands, false);
    let mut skins = vec![label(commands, assets, "Скин героя:", 14.0, TEXT_MAIN)];
    for (i, (name, _)) in SKINS.iter().enumerate() {
        if i != 0 && !meta.skins_owned.contains(&i) {
            continue;
        }
        let text = if meta.skin == i {
            format!("> {name} <")
        } else {
            name.to_string()
        };
        skins.push(button_sized(
            commands,
            assets,
            &text,
            UiAction::EquipSkin(i as u8),
            180.0,
            38.0,
            12.0,
        ));
    }
    let skin_row = commands
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            flex_shrink: 0.0,
            ..default()
        })
        .add_children(&skins)
        .id();
    let mut cards = vec![skin_row];
    for (i, q) in QUESTS.iter().enumerate() {
        let name = label(commands, assets, q.name, 16.0, TEXT_GOLD);
        let desc = label(
            commands,
            assets,
            &format!("{} · награда: {}", q.desc, q.reward),
            12.0,
            TEXT_MAIN,
        );
        let now = progress(i, meta);
        let done = meta.quests_claimed.contains(&i);
        let last = if done {
            label(
                commands,
                assets,
                "награда получена",
                12.0,
                Color::srgb(0.6, 0.9, 0.5),
            )
        } else if now >= q.target {
            button(
                commands,
                assets,
                "Забрать",
                UiAction::ClaimQuest(i as u8),
                170.0,
            )
        } else {
            label(
                commands,
                assets,
                &format!("{now} / {}", q.target),
                14.0,
                TEXT_MAIN,
            )
        };
        let c = card(commands, assets, Val::Percent(100.0));
        commands.entity(c).add_children(&[name, desc, last]);
        cards.push(c);
    }
    commands.entity(list).add_children(&cards);
    let foot = crate::ui::screen::footer(commands, assets);
    commands.entity(root).add_children(&[list, foot]);
}

pub fn spawn_bestiary(mut commands: Commands, assets: Res<GameAssets>, save: Res<SaveData>) {
    let root = crate::ui::screen::root(
        &mut commands,
        CodexRoot,
        "БЕСТИАРИЙ",
        UiAction::BackMenu,
        &assets,
    );
    let list = scroll_list(&mut commands, true);
    let mut cards = vec![];
    for (i, lore) in LORE.iter().enumerate() {
        let (name, who, tint) = if i < ENEMY_DEFS.len() {
            let d = &ENEMY_DEFS[i];
            (d.name, d.char, d.tint)
        } else {
            let d = &BOSS_DEFS[i - ENEMY_DEFS.len()];
            (d.name, d.char, d.tint)
        };
        let kills = save.meta.bestiary.get(i).copied().unwrap_or(0);
        let known = kills > 0;
        let c = &assets.chars[who];
        let cycle = c
            .anims
            .get("walk_down")
            .or_else(|| c.anims.get("move"))
            .or_else(|| c.anims.get("move_right"))
            .or_else(|| c.anims.get("idle"));
        let frames = cycle.map(|a| a.indices.clone()).unwrap_or_default();
        let fps = cycle.map_or(1.0, |a| a.fps);
        let index = frames.first().copied().unwrap_or(0);
        // unknown creatures are only a silhouette
        let color = if known {
            Color::srgb(tint[0], tint[1], tint[2])
        } else {
            Color::srgb(0.02, 0.02, 0.04)
        };
        let size = if i < ENEMY_DEFS.len() { 56.0 } else { 80.0 };
        let picture = commands
            .spawn((
                ImageNode {
                    image: c.image.clone(),
                    texture_atlas: Some(TextureAtlas {
                        layout: c.layout.clone(),
                        index,
                    }),
                    color,
                    ..default()
                },
                Node {
                    width: Val::Px(size),
                    height: Val::Px(size),
                    ..default()
                },
            ))
            .id();
        if known {
            commands.entity(picture).insert(PortraitAnim {
                frames,
                fps,
                t: 0.0,
            });
        }
        let title = label(
            &mut commands,
            &assets,
            if known { name } else { "???" },
            14.0,
            TEXT_GOLD,
        );
        let text = if known {
            *lore
        } else {
            "Победите, чтобы узнать."
        };
        let body = label(&mut commands, &assets, text, 11.0, TEXT_MAIN);
        crate::ui::screen::centered(&mut commands, body);
        let count = label(
            &mut commands,
            &assets,
            &format!("Убито: {kills}"),
            11.0,
            TEXT_MAIN,
        );
        let c = card(&mut commands, &assets, Val::Px(260.0));
        commands
            .entity(c)
            .add_children(&[picture, title, body, count]);
        cards.push(c);
    }
    commands.entity(list).add_children(&cards);
    let foot = crate::ui::screen::footer(&mut commands, &assets);
    commands.entity(root).add_children(&[list, foot]);
}
