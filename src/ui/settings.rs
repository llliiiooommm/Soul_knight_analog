//! Settings screen: volume, window size, screen shake.

use crate::assets::GameAssets;
use crate::audio::AudioBus;
use crate::save::SaveData;
use crate::states::SettingsRoot;
use crate::ui::*;
use bevy::prelude::*;

#[derive(Component)]
pub struct VolumeText(pub AudioBus);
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

fn volume_control(
    commands: &mut Commands,
    assets: &GameAssets,
    bus: AudioBus,
    title: &str,
    value: f32,
) -> Entity {
    let title = label(commands, assets, title, 16.0, TEXT_MAIN);
    commands.entity(title).insert(Node {
        width: Val::Px(128.0),
        ..default()
    });
    let down = button(
        commands,
        assets,
        "−",
        UiAction::VolumeStep { bus, direction: -1 },
        52.0,
    );
    let text = label(
        commands,
        assets,
        &format!("{:.0}%", value * 100.0),
        17.0,
        TEXT_GOLD,
    );
    commands.entity(text).insert(VolumeText(bus));
    commands.entity(text).insert(Node {
        width: Val::Px(58.0),
        justify_content: JustifyContent::Center,
        ..default()
    });
    let up = button(
        commands,
        assets,
        "+",
        UiAction::VolumeStep { bus, direction: 1 },
        52.0,
    );
    commands
        .spawn(Node {
            width: Val::Px(438.0),
            max_width: Val::Percent(100.0),
            min_height: Val::Px(54.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(4.0),
            flex_wrap: FlexWrap::Wrap,
            ..default()
        })
        .add_children(&[title, down, text, up])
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
    let master = volume_control(
        &mut commands,
        &assets,
        AudioBus::Master,
        "Общая",
        save.settings.volume,
    );
    let music = volume_control(
        &mut commands,
        &assets,
        AudioBus::Music,
        "Музыка",
        save.settings.music_volume,
    );
    let sfx = volume_control(
        &mut commands,
        &assets,
        AudioBus::Sfx,
        "Эффекты",
        save.settings.sfx_volume,
    );
    let ambient = volume_control(
        &mut commands,
        &assets,
        AudioBus::Ambient,
        "Атмосфера",
        save.settings.ambient_volume,
    );
    let ui = volume_control(
        &mut commands,
        &assets,
        AudioBus::Ui,
        "Интерфейс",
        save.settings.ui_volume,
    );
    let master_row = row(&mut commands, &[master]);
    let music_sfx_row = row(&mut commands, &[music, sfx]);
    let ambient_ui_row = row(&mut commands, &[ambient, ui]);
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
        intro,
        graphics,
        win_row,
        fs_row,
        sound,
        master_row,
        music_sfx_row,
        ambient_ui_row,
        gameplay,
        shake_row,
        controls,
    ]);
    let foot = crate::ui::screen::footer(&mut commands, &assets);
    commands.entity(root).add_children(&[body, foot]);
}

pub fn update_settings(
    save: Res<SaveData>,
    mut vol_q: Query<
        (&mut Text, &VolumeText),
        (
            Without<WindowText>,
            Without<FullscreenText>,
            Without<ShakeText>,
        ),
    >,
    mut win_q: Query<
        &mut Text,
        (
            Without<VolumeText>,
            With<WindowText>,
            Without<FullscreenText>,
            Without<ShakeText>,
        ),
    >,
    mut fs_q: Query<
        &mut Text,
        (
            Without<VolumeText>,
            With<FullscreenText>,
            Without<WindowText>,
            Without<ShakeText>,
        ),
    >,
    mut shake_q: Query<
        &mut Text,
        (
            Without<VolumeText>,
            With<ShakeText>,
            Without<WindowText>,
            Without<FullscreenText>,
        ),
    >,
) {
    for (mut t, volume) in &mut vol_q {
        **t = format!("{:.0}%", volume.0.volume(&save.settings) * 100.0);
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
