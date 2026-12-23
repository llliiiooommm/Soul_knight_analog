//! Main menu: title, run buttons, meta stats, controls and credits.

use crate::assets::GameAssets;
use crate::save::SaveData;
use crate::states::MenuRoot;
use crate::ui::*;
use bevy::prelude::*;

pub fn spawn_menu(mut commands: Commands, assets: Res<GameAssets>, save: Res<SaveData>) {
    let root = fullscreen(&mut commands, Color::srgb(0.05, 0.04, 0.08));
    commands.entity(root).insert(MenuRoot);

    let title = label(&mut commands, &assets, "GUNPOWDER CRYPT", 58.0, TEXT_GOLD);
    let subtitle = label(
        &mut commands,
        &assets,
        "Пороховая крипта — roguelite-шутер по подземельям",
        18.0,
        TEXT_MAIN,
    );
    let new_game = button(
        &mut commands,
        &assets,
        "Новая игра",
        UiAction::NewRun,
        260.0,
    );
    // spawned only when there is a run to continue: an unparented UI node
    // would be drawn as a stray root in the top-left corner
    let cont = save.run.is_some().then(|| {
        button(
            &mut commands,
            &assets,
            "Продолжить",
            UiAction::Continue,
            260.0,
        )
    });
    let shop = button(
        &mut commands,
        &assets,
        "Улучшения",
        UiAction::OpenShop,
        260.0,
    );
    let achievements = button(
        &mut commands,
        &assets,
        "Достижения",
        UiAction::OpenAchievements,
        260.0,
    );
    let settings = button(
        &mut commands,
        &assets,
        "Настройки",
        UiAction::OpenSettings,
        260.0,
    );
    let quit = button(&mut commands, &assets, "Выход", UiAction::Quit, 260.0);

    let m = &save.meta;
    let stats = label(
        &mut commands,
        &assets,
        &format!(
            "Банк: {} монет   Забегов: {}   Побед: {}   Лучший этаж: {}   Убийств: {}",
            m.bank,
            m.runs,
            m.wins,
            m.best_floor + 1,
            m.total_kills
        ),
        16.0,
        TEXT_GOLD,
    );
    let controls = label(
        &mut commands, &assets,
        "WASD — движение · Мышь — прицел · ЛКМ — огонь · Space — рывок · E — взаимодействие · Q/колесо — смена оружия · Esc — пауза · F12 — скриншот",
        14.0, Color::srgb(0.7, 0.68, 0.62),
    );
    let credits = label(
        &mut commands, &assets,
        "Графика: Larchrow · UI: chunkcraft · Иконки достижений: GTORAVERSE · Звук: oGnomo (CC0) · Шрифт: GGBot Public Pixel (CC0) · Credits: README.md",
        12.0, Color::srgb(0.5, 0.48, 0.45),
    );

    // recent achievements panel
    let recent_panel = ui_panel(
        &mut commands,
        &assets,
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            width: Val::Px(460.0),
            padding: UiRect::all(Val::Px(8.0)),
            margin: UiRect::vertical(Val::Px(6.0)),
            ..default()
        },
        false,
    );
    let recent_title = label(
        &mut commands,
        &assets,
        "Недавно получено / Recent",
        14.0,
        TEXT_GOLD,
    );
    let mut recent_kids = vec![recent_title];
    if save.ach.recent.is_empty() {
        recent_kids.push(label(
            &mut commands,
            &assets,
            "Пока нет достижений — начните забег!",
            13.0,
            Color::srgb(0.6, 0.6, 0.65),
        ));
    } else {
        for &id in save.ach.recent.iter().take(3) {
            let def = &crate::achievements::ACH_DEFS[id];
            let row = commands
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .id();
            let img = assets
                .ach_icons
                .get(def.icon)
                .cloned()
                .unwrap_or_else(|| assets.gun(0));
            let ic = commands
                .spawn((
                    ImageNode::new(img),
                    Node {
                        width: Val::Px(20.0),
                        height: Val::Px(20.0),
                        margin: UiRect::right(Val::Px(6.0)),
                        ..default()
                    },
                ))
                .id();
            let nm = label(&mut commands, &assets, def.name, 13.0, TEXT_MAIN);
            commands.entity(row).add_children(&[ic, nm]);
            recent_kids.push(row);
        }
    }
    commands.entity(recent_panel).add_children(&recent_kids);

    let mut children = vec![title, subtitle, new_game];
    if let Some(cont) = cont {
        children.push(cont);
    }
    children.extend([
        shop,
        achievements,
        settings,
        quit,
        recent_panel,
        stats,
        controls,
        credits,
    ]);
    commands.entity(root).add_children(&children);
}
