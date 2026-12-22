//! Pause overlay.

use crate::assets::GameAssets;
use crate::states::PauseRoot;
use crate::ui::*;
use bevy::prelude::*;

pub fn spawn_pause(mut commands: Commands, assets: Res<GameAssets>) {
    let root = fullscreen(&mut commands, PANEL_BG);
    commands.entity(root).insert(PauseRoot);
    let title = label(&mut commands, &assets, "Пауза", 44.0, TEXT_GOLD);
    let resume = button(
        &mut commands,
        &assets,
        "Продолжить",
        UiAction::Resume,
        260.0,
    );
    let to_menu = button(
        &mut commands,
        &assets,
        "В меню (сохранить забег)",
        UiAction::ToMenu,
        320.0,
    );
    let quit = button(
        &mut commands,
        &assets,
        "Выйти из игры",
        UiAction::Quit,
        260.0,
    );
    let controls = label(
        &mut commands,
        &assets,
        "WASD — движение · ЛКМ — огонь · Space — рывок · E — взаимодействие · Q — смена оружия",
        14.0,
        Color::srgb(0.7, 0.68, 0.62),
    );
    commands
        .entity(root)
        .add_children(&[title, resume, to_menu, quit, controls]);
}
