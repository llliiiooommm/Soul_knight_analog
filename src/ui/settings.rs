//! Settings screen: volume, window size, screen shake.

use crate::assets::GameAssets;
use crate::save::SaveData;
use crate::states::SettingsRoot;
use crate::ui::*;
use bevy::prelude::*;

#[derive(Component)]
pub struct VolumeText;
#[derive(Component)]
pub struct WindowText;
#[derive(Component)]
pub struct FullscreenText;
#[derive(Component)]
pub struct ShakeText;

fn row(commands: &mut Commands, children: &[Entity]) -> Entity {
    commands
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            width: Val::Percent(100.0),
            min_height: Val::Px(54.0),
            column_gap: Val::Px(8.0),
            flex_wrap: FlexWrap::Wrap,
            ..default()
        })
        .add_children(children)
        .id()
}

pub fn spawn_settings(mut commands: Commands, assets: Res<GameAssets>, save: Res<SaveData>) {
    let root = crate::ui::screen::root(
        &mut commands,
        SettingsRoot,
        "НАСТРОЙКИ",
        UiAction::Back,
        &assets,
    );
    let body = crate::ui::screen::panel(&mut commands, &assets, 940.0);
    let intro = label(
        &mut commands,
        &assets,
        "ПАРАМЕТРЫ ПОДЗЕМЕЛЬЯ  ·  ИЗМЕНЕНИЯ СОХРАНЯЮТСЯ СРАЗУ",
        18.0,
        Color::srgb(0.65, 0.62, 0.7),
    );
    commands.entity(intro).insert((
        Node {
            width: Val::Percent(100.0),
            ..default()
        },
        TextLayout::new_with_justify(JustifyText::Center),
    ));
    let graphics = crate::ui::screen::section_title(&mut commands, &assets, "ГРАФИКА");
    let sound = crate::ui::screen::section_title(&mut commands, &assets, "ЗВУК");
    let gameplay = crate::ui::screen::section_title(&mut commands, &assets, "ИГРОВОЙ ПРОЦЕСС");
    let vol_label = label(&mut commands, &assets, "Общая громкость", 18.0, TEXT_MAIN);
    let vol_down = button(&mut commands, &assets, "−", UiAction::VolDown, 64.0);
    let vol_val = label(
        &mut commands,
        &assets,
        &format!("{:.0}%", save.settings.volume * 100.0),
        20.0,
        TEXT_GOLD,
    );
    commands.entity(vol_val).insert(VolumeText);
    let vol_up = button(&mut commands, &assets, "+", UiAction::VolUp, 64.0);
    let vol_row = row(&mut commands, &[vol_label, vol_down, vol_val, vol_up]);
    let win_label = label(&mut commands, &assets, "Разрешение", 18.0, TEXT_MAIN);
    let win_val = label(
        &mut commands,
        &assets,
        &format!("{}×{}", save.settings.window[0], save.settings.window[1]),
        20.0,
        TEXT_GOLD,
    );
    commands.entity(win_val).insert(WindowText);
    let win_btn = button(
        &mut commands,
        &assets,
        "Сменить",
        UiAction::WindowCycle,
        250.0,
    );
    let win_row = row(&mut commands, &[win_label, win_val, win_btn]);
    let fs_label = label(
        &mut commands,
        &assets,
        "Полноэкранный режим",
        18.0,
        TEXT_MAIN,
    );
    let fs_val = label(
        &mut commands,
        &assets,
        if save.settings.fullscreen {
            "ВКЛ"
        } else {
            "ВЫКЛ"
        },
        20.0,
        TEXT_GOLD,
    );
    commands.entity(fs_val).insert(FullscreenText);
    let fs_btn = button(
        &mut commands,
        &assets,
        "Переключить",
        UiAction::FullscreenToggle,
        250.0,
    );
    let fs_row = row(&mut commands, &[fs_label, fs_val, fs_btn]);
    let shake_label = label(&mut commands, &assets, "Тряска экрана", 18.0, TEXT_MAIN);
    let shake_val = label(
        &mut commands,
        &assets,
        if save.settings.shake {
            "ВКЛ"
        } else {
            "ВЫКЛ"
        },
        20.0,
        TEXT_GOLD,
    );
    commands.entity(shake_val).insert(ShakeText);
    let shake_btn = button(
        &mut commands,
        &assets,
        "Переключить",
        UiAction::ShakeToggle,
        250.0,
    );
    let shake_row = row(&mut commands, &[shake_label, shake_val, shake_btn]);
    let controls = label(
        &mut commands,
        &assets,
        "WASD движение  ·  ЛКМ огонь  ·  ПКМ умение  ·  Space рывок  ·  E действие",
        12.0,
        Color::srgb(0.72, 0.69, 0.62),
    );
    commands.entity(body).add_children(&[
        intro, graphics, win_row, fs_row, sound, vol_row, gameplay, shake_row, controls,
    ]);
    let foot = crate::ui::screen::footer(&mut commands, &assets);
    commands.entity(root).add_children(&[body, foot]);
}

pub fn update_settings(
    save: Res<SaveData>,
    mut vol_q: Query<
        &mut Text,
        (
            With<VolumeText>,
            Without<WindowText>,
            Without<FullscreenText>,
            Without<ShakeText>,
        ),
    >,
    mut win_q: Query<
        &mut Text,
        (
            With<WindowText>,
            Without<VolumeText>,
            Without<FullscreenText>,
            Without<ShakeText>,
        ),
    >,
    mut fs_q: Query<
        &mut Text,
        (
            With<FullscreenText>,
            Without<VolumeText>,
            Without<WindowText>,
            Without<ShakeText>,
        ),
    >,
    mut shake_q: Query<
        &mut Text,
        (
            With<ShakeText>,
            Without<VolumeText>,
            Without<WindowText>,
            Without<FullscreenText>,
        ),
    >,
) {
    for mut t in &mut vol_q {
        **t = format!("{:.0}%", save.settings.volume * 100.0);
    }
    for mut t in &mut win_q {
        **t = format!("{}×{}", save.settings.window[0], save.settings.window[1]);
    }
    for mut t in &mut fs_q {
        **t = if save.settings.fullscreen {
            "ВКЛ".into()
        } else {
            "ВЫКЛ".into()
        };
    }
    for mut t in &mut shake_q {
        **t = if save.settings.shake {
            "вкл".into()
        } else {
            "выкл".into()
        };
    }
}
