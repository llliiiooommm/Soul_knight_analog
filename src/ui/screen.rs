//! Shared dark-fantasy screen framing for secondary menus.
use crate::assets::GameAssets;
use crate::states::GameState;
use crate::ui::*;
use bevy::prelude::*;

pub fn root(
    commands: &mut Commands,
    marker: impl Component,
    title: &str,
    action: UiAction,
    a: &GameAssets,
) -> Entity {
    let r = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(24.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.035, 0.025, 0.065)),
            marker,
        ))
        .id();
    let head = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            max_width: Val::Percent(100.0),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            margin: UiRect::bottom(Val::Px(18.0)),
            ..default()
        })
        .id();
    let t = commands
        .spawn((
            Text::new(title),
            TextFont {
                font: a.font_bold.clone(),
                font_size: 32.0,
                ..default()
            },
            TextColor(TEXT_GOLD),
        ))
        .id();
    let line = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                height: Val::Px(2.0),
                margin: UiRect::horizontal(Val::Px(18.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 0.7, 0.25, 0.65)),
        ))
        .id();
    let back = button(commands, a, "Назад", action, 180.0);
    commands.entity(head).add_children(&[t, line, back]);
    commands.entity(r).add_child(head);
    r
}

pub fn panel(commands: &mut Commands, a: &GameAssets, width: f32, height: f32) -> Entity {
    ui_panel(
        commands,
        a,
        Node {
            width: Val::Px(width),
            height: Val::Px(height),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(Val::Px(22.0)),
            row_gap: Val::Px(10.0),
            ..default()
        },
        false,
    )
}

pub fn section_title(commands: &mut Commands, a: &GameAssets, text: &str) -> Entity {
    commands
        .spawn((
            Text::new(text),
            TextFont {
                font: a.font_bold.clone(),
                font_size: 16.0,
                ..default()
            },
            TextColor(TEXT_GOLD),
            Node {
                margin: UiRect::bottom(Val::Px(4.0)),
                ..default()
            },
        ))
        .id()
}

pub fn footer(commands: &mut Commands, a: &GameAssets) -> Entity {
    commands
        .spawn((
            Text::new("GUNPOWDER CRYPT  ·  ESC — назад  ·  F12 — снимок"),
            TextFont {
                font: a.font.clone(),
                font_size: 12.0,
                ..default()
            },
            TextColor(Color::srgb(0.5, 0.48, 0.55)),
            Node {
                margin: UiRect::top(Val::Px(16.0)),
                ..default()
            },
        ))
        .id()
}

pub fn _state_marker(_: GameState) {}
