//! UI helpers, button styling and centralized action routing.

pub mod achievements;
pub mod hud;
pub mod menu;
pub mod pause;
pub mod results;
pub mod settings;
pub mod shop;
pub mod toast;
pub mod upgrade;

use crate::assets::GameAssets;
use crate::audio::SfxEvent;
use crate::save::{self, SaveData};
use crate::states::GameState;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

pub const BTN_BASE: Color = Color::srgb(0.16, 0.13, 0.22);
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
    PauseGame,
    OpenAchievements,
    OpenSettingsFromPause,
    Back,
    ConfirmToMenu,
    CancelToMenu,
    ToggleMinimap,
}

#[derive(Event)]
pub struct UiClickEvent(pub UiAction);

/// where the Settings screen should return to (Menu or Paused)
#[derive(Resource, Clone, Copy)]
pub struct SettingsReturn(pub GameState);
impl Default for SettingsReturn {
    fn default() -> Self {
        Self(GameState::Menu)
    }
}

/// pause-menu "leave to main menu" confirmation flag
#[derive(Resource, Default)]
pub struct PauseConfirm(pub bool);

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
            BackgroundColor(Color::NONE),
            ImageNode::new(assets.ui_button.clone()),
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

/// Free RPG UI Kit panel background applied to a Node via ImageNode.
pub fn ui_panel(commands: &mut Commands, assets: &GameAssets, node: Node, wood: bool) -> Entity {
    let img = if wood {
        assets.ui_panel_wood.clone()
    } else {
        assets.ui_panel.clone()
    };
    commands
        .spawn((node, ImageNode::new(img), BackgroundColor(Color::NONE)))
        .id()
}

/// A UI-kit icon by short name (e.g. "pause.png"), falling back to item icon.
pub fn ui_icon(commands: &mut Commands, assets: &GameAssets, name: &str, size: f32) -> Entity {
    let img = assets
        .ui_icons
        .get(name)
        .cloned()
        .unwrap_or_else(|| assets.gun(0));
    commands
        .spawn((
            ImageNode::new(img),
            Node {
                width: Val::Px(size),
                height: Val::Px(size),
                margin: UiRect::all(Val::Px(3.0)),
                ..default()
            },
        ))
        .id()
}

/// hover/press visuals + click events for every screen
pub fn button_visuals(
    assets: Res<GameAssets>,
    mut q: Query<
        (
            &Interaction,
            &mut BackgroundColor,
            &mut ImageNode,
            &UiAction,
        ),
        Changed<Interaction>,
    >,
    mut clicks: EventWriter<UiClickEvent>,
    mut sfx: EventWriter<SfxEvent>,
) {
    for (interaction, mut bg, mut image, action) in &mut q {
        match *interaction {
            Interaction::Pressed => {
                *bg = Color::NONE.into();
                image.image = assets.ui_button_pressed.clone();
                clicks.write(UiClickEvent(*action));
                sfx.write(SfxEvent::new("click"));
            }
            Interaction::Hovered => {
                *bg = Color::srgb(0.12, 0.12, 0.16).into();
                image.image = assets.ui_button.clone();
            }
            Interaction::None => {
                *bg = Color::NONE.into();
                image.image = assets.ui_button.clone();
            }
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
    mut settings_return: ResMut<SettingsReturn>,
    mut pause_confirm: ResMut<PauseConfirm>,
    mut minimap: ResMut<crate::ui::hud::MinimapState>,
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
            UiAction::OpenSettings => {
                settings_return.0 = *state.get();
                next.set(GameState::Settings);
            }
            UiAction::OpenSettingsFromPause => {
                settings_return.0 = GameState::Paused;
                next.set(GameState::Settings);
            }
            UiAction::OpenAchievements => next.set(GameState::Achievements),
            UiAction::BackMenu => next.set(GameState::Menu),
            UiAction::Back => next.set(settings_return.0),
            UiAction::Resume => next.set(GameState::Playing),
            UiAction::PauseGame => next.set(GameState::Paused),
            UiAction::ToMenu => {
                // from pause: ask confirmation first
                if *state.get() == GameState::Paused {
                    pause_confirm.0 = true;
                } else {
                    if let (Some(s), Some(f)) = (stats.as_ref(), floor.as_ref()) {
                        save.run = Some(s.snapshot(&f.tracker.cleared));
                        save::persist(&save);
                    }
                    next.set(GameState::Menu);
                }
            }
            UiAction::ConfirmToMenu => {
                pause_confirm.0 = false;
                if let (Some(s), Some(f)) = (stats.as_ref(), floor.as_ref()) {
                    save.run = Some(s.snapshot(&f.tracker.cleared));
                    save::persist(&save);
                }
                next.set(GameState::Menu);
            }
            UiAction::CancelToMenu => pause_confirm.0 = false,
            UiAction::ToggleMinimap => minimap.collapsed = !minimap.collapsed,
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
                            save.meta.upgrades_taken += 1;
                        }
                    }
                    next.set(GameState::Playing);
                }
            }
        }
    }
}
