//! Main menu screen: dungeon scene, logo, button column and overlay panels.

use super::menu_btn::{logo, menu_button};
use super::menu_foot::footer;
use super::menu_fx::*;
use super::menu_hud::right_column;
use super::menu_scene::{build_scene, Stage};
use crate::assets::GameAssets;
use crate::save::SaveData;
use crate::states::MenuRoot;
use crate::ui::*;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

/// Window size the menu was laid out for; a change triggers a rebuild.
#[derive(Component)]
pub struct MenuSize(pub Vec2);

type WindowQuery<'w, 's> = Query<'w, 's, &'static Window, With<PrimaryWindow>>;

fn window_size(q: &WindowQuery) -> (f32, f32) {
    q.single()
        .map(|w| (w.width(), w.height()))
        .unwrap_or((1280.0, 720.0))
}

pub fn spawn_menu(
    mut commands: Commands,
    assets: Res<GameAssets>,
    save: Res<SaveData>,
    windows: WindowQuery,
) {
    let (w, h) = window_size(&windows);
    build_menu(&mut commands, &assets, &save, w, h);
}

/// Rebuild the menu when the window is resized so the layout stays correct.
pub fn relayout_menu(
    mut commands: Commands,
    assets: Res<GameAssets>,
    save: Res<SaveData>,
    windows: WindowQuery,
    roots: Query<(Entity, &MenuSize), With<MenuRoot>>,
) {
    let (w, h) = window_size(&windows);
    if w < 1.0 || h < 1.0 {
        return;
    }
    for (e, s) in &roots {
        if (s.0.x - w).abs() > 1.0 || (s.0.y - h).abs() > 1.0 {
            commands.entity(e).despawn();
            build_menu(&mut commands, &assets, &save, w, h);
        }
    }
}

fn build_menu(commands: &mut Commands, a: &GameAssets, save: &SaveData, w: f32, h: f32) {
    let m = Metrics::new(w, h);
    let root = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.04, 0.03, 0.07)),
            MenuRoot,
            MenuSize(Vec2::new(w, h)),
        ))
        .id();
    let x = m.pad() * 2.0 + m.left_w();
    let st = Stage {
        x,
        w: (w - x - m.pad()).max(m.t * 4.0),
        y0: 2.0 * m.t,
    };
    build_scene(commands, root, a, m, st);
    let left = left_column(commands, a, save, m);
    let right = right_column(commands, a, save, m, st.w);
    let foot = footer(commands, a, m);
    commands.entity(root).add_children(&[left, right, foot]);
}

type Item = (&'static str, UiAction, &'static str, bool, Option<String>);

fn left_column(commands: &mut Commands, a: &GameAssets, save: &SaveData, m: Metrics) -> Entity {
    let col = commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(m.pad()),
            top: Val::Px(m.pad()),
            width: Val::Px(m.left_w()),
            flex_direction: FlexDirection::Column,
            ..default()
        })
        .id();
    let gap = commands
        .spawn(Node {
            height: Val::Px(m.pad()),
            ..default()
        })
        .id();
    let mut kids = vec![logo(commands, a, m), gap];

    // the continue button exists only when a run is saved
    let mut items: Vec<Item> = Vec::new();
    if let Some(run) = &save.run {
        let info = format!("Этаж {}", run.floor as u32 + 1);
        items.push((
            "Продолжить",
            UiAction::Continue,
            "map.png",
            true,
            Some(info),
        ));
    }
    items.extend([
        ("Играть", UiAction::OpenVillage, "sword.png", false, None),
        ("Лавка", UiAction::OpenShop, "bag.png", false, None),
        ("История", UiAction::OpenHistory, "skull.png", false, None),
        (
            "Достижения",
            UiAction::OpenAchievements,
            "star_full.png",
            false,
            None,
        ),
        ("Настройки", UiAction::OpenSettings, "gear.png", false, None),
        ("Выход", UiAction::Quit, "x.png", false, None),
    ]);
    for (label, action, icon, accent, detail) in items {
        kids.push(menu_button(
            commands, a, m, label, action, icon, accent, detail,
        ));
    }
    commands.entity(col).add_children(&kids);
    col
}
