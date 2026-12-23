//! Menu overlay panels: player profile stats and recent achievements.

use super::menu_fx::Metrics;
use crate::achievements::ACH_DEFS;
use crate::assets::GameAssets;
use crate::save::SaveData;
use crate::ui::*;
use bevy::prelude::*;

const DIM: Color = Color::srgb(0.62, 0.6, 0.7);

pub fn txt(commands: &mut Commands, a: &GameAssets, s: &str, size: f32, color: Color) -> Entity {
    commands
        .spawn((
            Text::new(s),
            TextFont {
                font: a.font.clone(),
                font_size: size,
                ..default()
            },
            TextColor(color),
        ))
        .id()
}

fn row(commands: &mut Commands, gap: f32) -> Entity {
    commands
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(gap),
            ..default()
        })
        .id()
}

fn panel(commands: &mut Commands, a: &GameAssets, width: f32) -> Entity {
    ui_panel(
        commands,
        a,
        Node {
            flex_direction: FlexDirection::Column,
            width: Val::Px(width),
            padding: UiRect::all(Val::Px(HUD_PAD)),
            row_gap: Val::Px(4.0),
            ..default()
        },
        false,
    )
}

fn chip(c: &mut Commands, a: &GameAssets, m: Metrics, icon: &str, name: &str, v: u32) -> Entity {
    let r = row(c, 4.0);
    let ic = ui_icon(c, a, icon, 16.0 * (m.k / 3).max(1) as f32);
    let n = txt(c, a, name, m.s(10.0), DIM);
    let val = txt(c, a, &v.to_string(), m.s(10.0), TEXT_GOLD);
    c.entity(r).add_children(&[ic, n, val]);
    r
}

fn stats_panel(c: &mut Commands, a: &GameAssets, save: &SaveData, m: Metrics, w: f32) -> Entity {
    let p = panel(c, a, w);
    let title = txt(c, a, "ПРОФИЛЬ", m.s(11.0), TEXT_MAIN);
    let chips = c
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(12.0 * m.f),
            row_gap: Val::Px(2.0),
            ..default()
        })
        .id();
    let s = &save.meta;
    let items = [
        ("coin.png", "Банк", s.bank),
        ("skull.png", "Убийств", s.total_kills),
        ("map.png", "Забегов", s.runs),
        ("star_full.png", "Побед", s.wins),
        ("arrow_up.png", "Этаж", s.best_floor as u32 + 1),
    ];
    let kids: Vec<Entity> = items
        .iter()
        .map(|&(i, n, v)| chip(c, a, m, i, n, v))
        .collect();
    c.entity(chips).add_children(&kids);
    c.entity(p).add_children(&[title, chips]);
    p
}

fn ach_panel(c: &mut Commands, a: &GameAssets, save: &SaveData, m: Metrics, w: f32) -> Entity {
    let p = panel(c, a, w);
    let head = c
        .spawn(Node {
            justify_content: JustifyContent::SpaceBetween,
            width: Val::Percent(100.0),
            ..default()
        })
        .id();
    let done = save.ach.unlocked.iter().filter(|&&u| u).count();
    let t1 = txt(c, a, "ДОСТИЖЕНИЯ", m.s(11.0), TEXT_MAIN);
    let t2 = txt(
        c,
        a,
        &format!("{done}/{}", ACH_DEFS.len()),
        m.s(11.0),
        TEXT_GOLD,
    );
    c.entity(head).add_children(&[t1, t2]);
    let mut kids = vec![head];
    let isz = m.icon();
    let take = if m.h >= 900.0 { 3 } else { 2 };
    let mut shown: Vec<(&str, String)> = save
        .ach
        .recent
        .iter()
        .take(take)
        .map(|&id| (ACH_DEFS[id].icon, ACH_DEFS[id].name.to_string()))
        .collect();
    if shown.is_empty() {
        shown.push(("chest_brown.png", "Пока пусто. Начните забег!".to_string()));
    }
    for (icon, name) in shown {
        let r = row(c, 6.0);
        let img = a.ach_icons.get(icon).cloned().unwrap_or_else(|| a.gun(0));
        let node = Node {
            width: Val::Px(isz),
            height: Val::Px(isz),
            ..default()
        };
        let ic = c.spawn((ImageNode::new(img), node)).id();
        let n = txt(c, a, &name, m.s(10.0), TEXT_MAIN);
        c.entity(r).add_children(&[ic, n]);
        kids.push(r);
    }
    c.entity(p).add_children(&kids);
    p
}

/// Top-right column: stats panel above the recent achievements block.
pub fn right_column(
    c: &mut Commands,
    a: &GameAssets,
    save: &SaveData,
    m: Metrics,
    max_w: f32,
) -> Entity {
    let w = (380.0 * m.f).round().min(max_w);
    let col = c
        .spawn(Node {
            position_type: PositionType::Absolute,
            right: Val::Px(m.pad()),
            top: Val::Px(m.pad() * 0.5),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0 * m.f),
            ..default()
        })
        .id();
    let s = stats_panel(c, a, save, m, w);
    let ac = ach_panel(c, a, save, m, w);
    c.entity(col).add_children(&[s, ac]);
    col
}
