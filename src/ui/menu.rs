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
    let cont = button(
        &mut commands,
        &assets,
        "Продолжить",
        UiAction::Continue,
        260.0,
    );
    let shop = button(
        &mut commands,
        &assets,
        "Улучшения",
        UiAction::OpenShop,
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
        "Графика: Larchrow (larchrow.itch.io) · Шрифт: Noto Sans (OFL) · Звуки: оригинальный синтез · Подробности: docs/ASSET_CREDITS.md",
        12.0, Color::srgb(0.5, 0.48, 0.45),
    );

    let mut children = vec![title, subtitle, new_game];
    if save.run.is_some() {
        children.push(cont);
    }
    children.extend([shop, settings, quit, stats, controls, credits]);
    commands.entity(root).add_children(&children);
}
