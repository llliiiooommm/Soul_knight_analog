//! Menu buttons and the GUNPOWDER CRYPT logo.

use super::menu_fx::*;
use super::menu_hud::txt;
use crate::assets::GameAssets;
use crate::ui::*;
use bevy::prelude::*;
use bevy::sprite::{BorderRect, SliceScaleMode, TextureSlicer};
use bevy::ui::widget::NodeImageMode;

fn sliced(image: Handle<Image>, scale: f32) -> ImageNode {
    ImageNode {
        image,
        image_mode: NodeImageMode::Sliced(TextureSlicer {
            border: BorderRect::all(4.0),
            center_scale_mode: SliceScaleMode::Stretch,
            sides_scale_mode: SliceScaleMode::Stretch,
            max_corner_scale: scale,
        }),
        ..default()
    }
}

#[allow(clippy::too_many_arguments)]
pub fn menu_button(
    commands: &mut Commands,
    a: &GameAssets,
    m: Metrics,
    title: &str,
    action: UiAction,
    icon: &str,
    accent: bool,
    detail: Option<String>,
) -> Entity {
    let bh = 16.0 * (m.k as f32 - 1.0);
    let isz = 16.0 * (bh / 32.0).floor().max(1.0);
    let base = if accent {
        [1.0, 0.85, 0.4]
    } else {
        [0.92, 0.9, 0.85]
    };
    let btn = commands
        .spawn((
            Button,
            Node {
                width: Val::Px(m.left_w()),
                height: Val::Px(bh),
                margin: UiRect::bottom(Val::Px((6.0 * m.f).round())),
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(Val::Px((16.0 * m.f).round())),
                column_gap: Val::Px(6.0 * m.f),
                ..default()
            },
            BackgroundColor(Color::NONE),
            sliced(a.ui_button.clone(), bh / 16.0),
            ButtonSkin {
                normal: a.ui_button.clone(),
                hover: a.ui_button.clone(),
                pressed: a.ui_button_pressed.clone(),
            },
            action,
            MenuBtn {
                t: 0.0,
                slide: 6.0 * m.f,
                base,
                hot: [1.0, 0.95, 0.65],
            },
        ))
        .id();
    // arrow marker shown on hover
    let marker = ui_icon(commands, a, "play.png", isz);
    commands
        .entity(marker)
        .insert((BtnMarker, Visibility::Hidden));
    let text = commands
        .spawn((
            Text::new(title),
            TextFont {
                font: a.font_bold.clone(),
                font_size: m.s(18.0),
                ..default()
            },
            TextColor(Color::srgb(base[0], base[1], base[2])),
            Node {
                flex_grow: 1.0,
                ..default()
            },
            BtnLabel,
        ))
        .id();
    let right = match detail {
        Some(d) => txt(commands, a, &d, m.s(10.0), Color::srgb(0.75, 0.72, 0.6)),
        None => ui_icon(commands, a, icon, isz),
    };
    commands.entity(btn).add_children(&[marker, text, right]);
    btn
}

/// One logo line: dark red + black drop shadows under a pulsing gold face.
fn logo_line(commands: &mut Commands, a: &GameAssets, s: &str, size: f32, seed: f32) -> Entity {
    let off = (size / 14.0).round().max(2.0);
    let font = TextFont {
        font: a.font_bold.clone(),
        font_size: size,
        ..default()
    };
    let wrap = commands.spawn(Node::default()).id();
    let mut layers = Vec::new();
    for (mult, color) in [
        (2.0, Color::srgb(0.32, 0.07, 0.03)),
        (1.0, Color::srgb(0.02, 0.0, 0.04)),
    ] {
        layers.push(
            commands
                .spawn((
                    Text::new(s),
                    font.clone(),
                    TextColor(color),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(off * mult),
                        top: Val::Px(off * mult),
                        ..default()
                    },
                ))
                .id(),
        );
    }
    let base = [1.0, 0.8, 0.3];
    layers.push(
        commands
            .spawn((
                Text::new(s),
                font,
                TextColor(Color::srgb(base[0], base[1], base[2])),
                LogoPulse {
                    seed,
                    base,
                    hot: [1.0, 0.97, 0.75],
                },
            ))
            .id(),
    );
    commands.entity(wrap).add_children(&layers);
    wrap
}

pub fn logo(commands: &mut Commands, a: &GameAssets, m: Metrics) -> Entity {
    let col = commands
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            width: Val::Percent(100.0),
            ..default()
        })
        .id();
    let l1 = logo_line(commands, a, "GUNPOWDER", m.s(40.0), 0.0);
    let l2 = logo_line(commands, a, "CRYPT", m.s(68.0), 1.7);
    let orn = ornament(commands, a, m);
    let sub = label(
        commands,
        a,
        "Пороховая крипта",
        m.s(11.0),
        Color::srgb(0.78, 0.72, 0.62),
    );
    commands.entity(col).add_children(&[l1, l2, orn, sub]);
    col
}

fn ornament(commands: &mut Commands, a: &GameAssets, m: Metrics) -> Entity {
    let r = commands
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(6.0),
            margin: UiRect::top(Val::Px(8.0 * m.f)),
            ..default()
        })
        .id();
    let line = |c: &mut Commands| {
        c.spawn((
            Node {
                width: Val::Px(90.0 * m.f),
                height: Val::Px((m.k / 2).max(1) as f32),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 0.8, 0.3, 0.7)),
        ))
        .id()
    };
    let (l, r2) = (line(commands), line(commands));
    let skull = ui_icon(commands, a, "skull.png", 16.0 * (m.k / 3).max(1) as f32);
    commands.entity(r).add_children(&[l, skull, r2]);
    r
}
