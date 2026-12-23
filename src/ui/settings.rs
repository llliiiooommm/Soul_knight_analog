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
pub struct ShakeText;

fn row(commands: &mut Commands, children: &[Entity]) -> Entity {
    commands
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            width: Val::Px(700.0),
            column_gap: Val::Px(8.0),
            ..default()
        })
        .add_children(children)
        .id()
}

pub fn spawn_settings(mut commands: Commands, assets: Res<GameAssets>, save: Res<SaveData>) {
    let root = fullscreen(&mut commands, Color::srgb(0.05, 0.04, 0.08));
    commands.entity(root).insert(SettingsRoot);
    let title = label(&mut commands, &assets, "Настройки", 40.0, TEXT_GOLD);

    let vol_label = label(&mut commands, &assets, "Громкость:", 20.0, TEXT_MAIN);
    let vol_down = button(&mut commands, &assets, "−", UiAction::VolDown, 50.0);
    let vol_val = label(
        &mut commands,
        &assets,
        &format!("{:.0}%", save.settings.volume * 100.0),
        20.0,
        TEXT_GOLD,
    );
    commands.entity(vol_val).insert(VolumeText);
    let vol_up = button(&mut commands, &assets, "+", UiAction::VolUp, 50.0);
    let vol_row = row(&mut commands, &[vol_label, vol_down, vol_val, vol_up]);

    let win_label = label(&mut commands, &assets, "Окно:", 20.0, TEXT_MAIN);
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
        270.0,
    );
    let win_row = row(&mut commands, &[win_label, win_val, win_btn]);

    let shake_label = label(&mut commands, &assets, "Тряска экрана:", 20.0, TEXT_MAIN);
    let shake_val = label(
        &mut commands,
        &assets,
        if save.settings.shake {
            "вкл"
        } else {
            "выкл"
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
        270.0,
    );
    let shake_row = row(&mut commands, &[shake_label, shake_val, shake_btn]);

    let back = button(&mut commands, &assets, "Назад", UiAction::Back, 220.0);
    commands
        .entity(root)
        .add_children(&[title, vol_row, win_row, shake_row, back]);
}

pub fn update_settings(
    save: Res<SaveData>,
    mut vol_q: Query<&mut Text, (With<VolumeText>, Without<WindowText>, Without<ShakeText>)>,
    mut win_q: Query<&mut Text, (With<WindowText>, Without<VolumeText>, Without<ShakeText>)>,
    mut shake_q: Query<&mut Text, (With<ShakeText>, Without<VolumeText>, Without<WindowText>)>,
) {
    for mut t in &mut vol_q {
        **t = format!("{:.0}%", save.settings.volume * 100.0);
    }
    for mut t in &mut win_q {
        **t = format!("{}×{}", save.settings.window[0], save.settings.window[1]);
    }
    for mut t in &mut shake_q {
        **t = if save.settings.shake {
            "вкл".into()
        } else {
            "выкл".into()
        };
    }
}
