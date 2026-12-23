//! Bottom strip of the menu: controls hint, credits and game version.

use super::menu_fx::Metrics;
use super::menu_hud::txt;
use crate::assets::GameAssets;
use crate::ui::TEXT_GOLD;
use bevy::prelude::*;

pub fn footer(commands: &mut Commands, a: &GameAssets, m: Metrics) -> Entity {
    let strip = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                bottom: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(Val::Px(m.pad()), Val::Px(6.0 * m.f)),
                row_gap: Val::Px(3.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.01, 0.0, 0.03, 0.62)),
        ))
        .id();
    let controls = txt(
        commands,
        a,
        "WASD ход · Мышь прицел · ЛКМ огонь · Space рывок · E действие · Q оружие · Esc пауза · F12 снимок",
        m.s(9.0),
        Color::srgb(0.78, 0.74, 0.66),
    );
    let bottom = commands
        .spawn(Node {
            justify_content: JustifyContent::SpaceBetween,
            width: Val::Percent(100.0),
            ..default()
        })
        .id();
    let credits = txt(
        commands,
        a,
        "Графика: Larchrow · UI: chunkcraft · Иконки: GTORAVERSE · Звук: oGnomo · Шрифт: GGBot",
        m.s(8.0),
        Color::srgb(0.5, 0.48, 0.55),
    );
    let ver = txt(
        commands,
        a,
        &format!("v{}", env!("CARGO_PKG_VERSION")),
        m.s(9.0),
        TEXT_GOLD,
    );
    commands.entity(bottom).add_children(&[credits, ver]);
    commands.entity(strip).add_children(&[controls, bottom]);
    strip
}
