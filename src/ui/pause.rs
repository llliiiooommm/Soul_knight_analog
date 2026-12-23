//! Pause overlay with settings access and leave-to-menu confirmation.

use crate::assets::GameAssets;
use crate::states::PauseRoot;
use crate::ui::*;
use bevy::prelude::*;

#[derive(Component)]
pub struct PauseConfirmPanel;

pub fn spawn_pause(mut commands: Commands, assets: Res<GameAssets>) {
    let root = fullscreen(&mut commands, PANEL_BG);
    commands.entity(root).insert(PauseRoot);
    let col = ui_panel(
        &mut commands,
        &assets,
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::all(Val::Px(24.0)),
            ..default()
        },
        false,
    );
    let title = label(&mut commands, &assets, "Пауза", 44.0, TEXT_GOLD);
    let resume = button(
        &mut commands,
        &assets,
        "Продолжить",
        UiAction::Resume,
        300.0,
    );
    let settings = button(
        &mut commands,
        &assets,
        "Настройки",
        UiAction::OpenSettingsFromPause,
        300.0,
    );
    let to_menu = button(
        &mut commands,
        &assets,
        "В главное меню",
        UiAction::ToMenu,
        300.0,
    );
    let quit = button(
        &mut commands,
        &assets,
        "Выйти из игры",
        UiAction::Quit,
        300.0,
    );
    let controls = label(
        &mut commands,
        &assets,
        "WASD — движение · ЛКМ — огонь · Space — рывок · E — взаимодействие · Q — смена оружия · M — карта",
        13.0,
        Color::srgb(0.7, 0.68, 0.62),
    );
    commands
        .entity(col)
        .add_children(&[title, resume, settings, to_menu, quit, controls]);

    // confirmation sub-panel (hidden until ToMenu pressed)
    let confirm = ui_panel(
        &mut commands,
        &assets,
        Node {
            position_type: PositionType::Absolute,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::all(Val::Px(20.0)),
            ..default()
        },
        false,
    );
    commands
        .entity(confirm)
        .insert((PauseConfirmPanel, Visibility::Hidden));
    let q = label(
        &mut commands,
        &assets,
        "Выйти в меню? Забег будет сохранён.",
        18.0,
        TEXT_MAIN,
    );
    let yes = button(
        &mut commands,
        &assets,
        "Да, в меню",
        UiAction::ConfirmToMenu,
        200.0,
    );
    let no = button(
        &mut commands,
        &assets,
        "Отмена",
        UiAction::CancelToMenu,
        200.0,
    );
    commands.entity(confirm).add_children(&[q, yes, no]);

    commands.entity(root).add_children(&[col, confirm]);
}

pub fn update_pause_confirm(
    confirm: Res<PauseConfirm>,
    mut q: Query<&mut Visibility, With<PauseConfirmPanel>>,
) {
    for mut vis in &mut q {
        *vis = if confirm.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}
