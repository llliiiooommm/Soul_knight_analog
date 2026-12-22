//! UI helpers, button styling and centralized action routing.

pub mod hud;
pub mod menu;
pub mod pause;
pub mod results;
pub mod settings;
pub mod shop;
pub mod upgrade;

use crate::assets::GameAssets;
use crate::audio::SfxEvent;
use crate::save::{self, SaveData};
use crate::states::GameState;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

pub const BTN_BASE: Color = Color::srgb(0.16, 0.13, 0.22);
pub const BTN_HOVER: Color = Color::srgb(0.28, 0.22, 0.38);
pub const BTN_PRESS: Color = Color::srgb(0.42, 0.32, 0.55);
pub const TEXT_MAIN: Color = Color::srgb(0.92, 0.9, 0.85);
pub const TEXT_GOLD: Color = Color::srgb(1.0, 0.85, 0.4);
pub const PANEL_BG: Color = Color::srgba(0.07, 0.05, 0.1, 0.92);

#[derive(Component, Clone, Copy, Debug)]
pub enum UiAction {
    NewRun,
    Continue,
    OpenShop,
    OpenSettings,
    Quit,
    BackMenu,
    Resume,
    ToMenu,
    Retry,
    VolDown,
    VolUp,
    WindowCycle,
    ShakeToggle,
    BuyPerm(u8),
    ChooseUpgrade(u8),
}

#[derive(Event)]
pub struct UiClickEvent(pub UiAction);

pub fn button(
    commands: &mut Commands,
    assets: &GameAssets,
    label: &str,
    action: UiAction,
    width: f32,
) -> Entity {
    commands
        .spawn((
            Button,
            Node {
                width: Val::Px(width),
                height: Val::Px(42.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                margin: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            BackgroundColor(BTN_BASE),
            BorderRadius::all(Val::Px(6.0)),
            action,
        ))
        .with_children(|p| {
            p.spawn((
                Text::new(label),
                TextFont {
                    font: assets.font_bold.clone(),
                    font_size: 19.0,
                    ..default()
                },
                TextColor(TEXT_MAIN),
            ));
        })
        .id()
}

pub fn label(
    commands: &mut Commands,
    assets: &GameAssets,
    text: &str,
    size: f32,
    color: Color,
) -> Entity {
    commands
        .spawn((
            Text::new(text),
            TextFont {
                font: assets.font.clone(),
                font_size: size,
                ..default()
            },
            TextColor(color),
            Node {
                margin: UiRect::vertical(Val::Px(4.0)),
                ..default()
            },
        ))
        .id()
}

pub fn icon(commands: &mut Commands, assets: &GameAssets, name: &str, size: f32) -> Entity {
    let (image, atlas) = assets.icon_atlas(name);
    commands
        .spawn((
            ImageNode {
                image,
                texture_atlas: Some(atlas),
                ..default()
            },
            Node {
                width: Val::Px(size),
                height: Val::Px(size),
                margin: UiRect::all(Val::Px(4.0)),
                ..default()
            },
        ))
        .id()
}

pub fn fullscreen(commands: &mut Commands, bg: Color) -> Entity {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(bg),
        ))
        .id()
}

/// hover/press visuals + click events for every screen
pub fn button_visuals(
    mut q: Query<(&Interaction, &mut BackgroundColor, &UiAction), Changed<Interaction>>,
    mut clicks: EventWriter<UiClickEvent>,
    mut sfx: EventWriter<SfxEvent>,
) {
    for (interaction, mut bg, action) in &mut q {
        match *interaction {
            Interaction::Pressed => {
                *bg = BTN_PRESS.into();
                clicks.write(UiClickEvent(*action));
                sfx.write(SfxEvent::new("click"));
            }
            Interaction::Hovered => *bg = BTN_HOVER.into(),
            Interaction::None => *bg = BTN_BASE.into(),
        }
    }
}

pub const WINDOW_PRESETS: [[u32; 2]; 4] = [[960, 540], [1280, 720], [1600, 900], [1920, 1080]];

pub fn handle_actions(
    mut clicks: EventReader<UiClickEvent>,
    state: Res<State<GameState>>,
    mut next: ResMut<NextState<GameState>>,
    mut save: ResMut<SaveData>,
    mut exit: EventWriter<AppExit>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut run_request: ResMut<crate::run::RunRequest>,
    offer: Res<upgrade::UpgradeOffer>,
    mut stats: Option<ResMut<crate::game::progression::RunStats>>,
    floor: Option<Res<crate::game::floor::FloorState>>,
) {
    for ev in clicks.read() {
        match ev.0 {
            UiAction::NewRun | UiAction::Retry => {
                run_request.pending = Some(crate::run::RunMode::New(None));
                next.set(GameState::Playing);
            }
            UiAction::Continue => {
                if save.run.is_some() {
                    run_request.pending = Some(crate::run::RunMode::Continue);
                    next.set(GameState::Playing);
                }
            }
            UiAction::OpenShop => next.set(GameState::Shop),
            UiAction::OpenSettings => next.set(GameState::Settings),
            UiAction::BackMenu => next.set(GameState::Menu),
            UiAction::Resume => next.set(GameState::Playing),
            UiAction::ToMenu => {
                if let (Some(s), Some(f)) = (stats.as_ref(), floor.as_ref()) {
                    save.run = Some(s.snapshot(&f.tracker.cleared));
                    save::persist(&save);
                }
                next.set(GameState::Menu);
            }
            UiAction::Quit => {
                exit.write(AppExit::Success);
            }
            UiAction::VolDown => {
                save.settings.volume = (save.settings.volume - 0.1).max(0.0);
                save::persist(&save);
            }
            UiAction::VolUp => {
                save.settings.volume = (save.settings.volume + 0.1).min(1.0);
                save::persist(&save);
            }
            UiAction::WindowCycle => {
                let cur = save.settings.window;
                let idx = WINDOW_PRESETS.iter().position(|&p| p == cur).unwrap_or(1);
                let next_p = WINDOW_PRESETS[(idx + 1) % WINDOW_PRESETS.len()];
                save.settings.window = next_p;
                if let Ok(mut w) = windows.single_mut() {
                    w.resolution.set(next_p[0] as f32, next_p[1] as f32);
                }
                save::persist(&save);
            }
            UiAction::ShakeToggle => {
                save.settings.shake = !save.settings.shake;
                save::persist(&save);
            }
            UiAction::BuyPerm(i) => {
                let i = i as usize;
                let def = &crate::game::progression::PERMS[i];
                let level = save.meta.perm[i];
                let cost = crate::game::progression::perm_cost(i, level);
                if level < def.max && save.meta.bank >= cost {
                    save.meta.bank -= cost;
                    save.meta.perm[i] += 1;
                    save::persist(&save);
                }
            }
            UiAction::ChooseUpgrade(i) => {
                if *state.get() == GameState::Upgrade {
                    if let Some(s) = stats.as_deref_mut() {
                        if let Some(&id) = offer.choices.get(i as usize) {
                            crate::game::progression::apply_upgrade(s, id);
                        }
                    }
                    next.set(GameState::Playing);
                }
            }
        }
    }
}
