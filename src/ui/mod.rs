//! UI helpers, button styling and centralized action routing.

pub mod achievements;
pub mod codex;
pub mod history;
pub mod hud;
pub mod menu;
pub mod menu_anim;
pub mod menu_atmo;
pub mod menu_btn;
pub mod menu_foot;
pub mod menu_fx;
pub mod menu_hud;
pub mod menu_life;
pub mod menu_props;
pub mod menu_scene;
pub mod menu_stage;
pub mod pause;
pub mod results;
pub mod scale;
pub mod screen;
pub mod settings;
pub mod shop;
pub mod toast;
pub mod upgrade;

use crate::assets::GameAssets;
use crate::audio::SfxEvent;
use crate::save::{self, SaveData};
use crate::states::GameState;
use bevy::prelude::*;
use bevy::sprite::{BorderRect, SliceScaleMode, TextureSlicer};
use bevy::ui::widget::NodeImageMode;
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};

pub const BTN_BASE: Color = Color::srgb(0.16, 0.13, 0.22);
pub const TEXT_MAIN: Color = Color::srgb(0.92, 0.9, 0.85);
pub const TEXT_GOLD: Color = Color::srgb(1.0, 0.85, 0.4);
pub const PANEL_BG: Color = Color::srgba(0.07, 0.05, 0.1, 0.92);

#[derive(Component, Clone, Copy, Debug)]
pub enum UiAction {
    Continue,
    OpenShop,
    OpenSettings,
    Quit,
    BackMenu,
    Back,
    Resume,
    ToMenu,
    Retry,
    VolDown,
    VolUp,
    WindowCycle,
    FullscreenToggle,
    ShakeToggle,
    ShopTab(u8),
    ShopBuy(u8),
    OpenHistory,
    OpenVillage,
    ClaimQuest(u8),
    EquipSkin(u8),
    ChooseUpgrade(u8),
    PauseGame,
    OpenAchievements,
    OpenSettingsFromPause,
    ConfirmToMenu,
    CancelToMenu,
    RestartRun,
    ToggleMinimap,
}

#[derive(Event)]
pub struct UiClickEvent(pub UiAction);

/// Images a sprite button swaps between. Buttons without a skin only get a
/// colour tint on hover/press (e.g. round icon buttons whose image is driven
/// by game state).
#[derive(Component, Clone)]
pub struct ButtonSkin {
    pub normal: Handle<Image>,
    pub hover: Handle<Image>,
    pub pressed: Handle<Image>,
}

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

/// Button height in UI px: the 16 px sprite drawn at an exact 3x scale.
pub const BTN_H: f32 = 48.0;
const BTN_SCALE: f32 = 3.0;
const BTN_BORDER_PX: f32 = 4.0;
/// 48x48 panel sprite: ornate frame is 9 px thick, drawn at 2x.
const PANEL_BORDER_PX: f32 = 9.0;
const PANEL_SCALE: f32 = 2.0;

/// 9-slice mode for the 48x16 button sprite: corners keep their pixel size
/// (3x), only the flat middle stretches with the button width.
fn button_image(image: Handle<Image>) -> ImageNode {
    ImageNode {
        image,
        image_mode: NodeImageMode::Sliced(TextureSlicer {
            border: BorderRect::all(BTN_BORDER_PX),
            center_scale_mode: SliceScaleMode::Stretch,
            sides_scale_mode: SliceScaleMode::Stretch,
            max_corner_scale: BTN_SCALE,
        }),
        ..default()
    }
}

pub fn button(
    commands: &mut Commands,
    assets: &GameAssets,
    label: &str,
    action: UiAction,
    width: f32,
) -> Entity {
    button_sized(commands, assets, label, action, width, BTN_H, 19.0)
}

/// Sprite button with an explicit height. The 9-slice corners scale with the
/// height (16 px sprite: 48 -> 3x, 32 -> 2x), so small buttons stay crisp.
pub fn button_sized(
    commands: &mut Commands,
    assets: &GameAssets,
    label: &str,
    action: UiAction,
    width: f32,
    height: f32,
    font_size: f32,
) -> Entity {
    commands
        .spawn((
            Button,
            Node {
                width: Val::Px(width),
                height: Val::Px(height),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                margin: UiRect::all(Val::Px(3.0)),
                padding: UiRect::bottom(Val::Px(height / 12.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            button_image(assets.ui_button.clone()),
            ButtonSkin {
                normal: assets.ui_button.clone(),
                hover: assets.ui_button.clone(),
                pressed: assets.ui_button_pressed.clone(),
            },
            action,
        ))
        .with_children(|p| {
            p.spawn((
                Text::new(label),
                TextFont {
                    font: assets.font_bold.clone(),
                    font_size,
                    ..default()
                },
                TextColor(TEXT_MAIN),
            ));
        })
        .id()
}

/// Inner padding for panels drawn with the 2x ornate frame (frame is 18 px
/// thick on screen); smaller paddings make the content overlap the frame.
pub const HUD_PAD: f32 = 20.0;
/// Height of a status bar: the 16 px bar frame sprite drawn at 2x.
pub const BAR_H: f32 = 32.0;
const BAR_SCALE: f32 = 2.0;
const SLOT_BORDER_PX: f32 = 3.0;

/// Status bar built on the kit's bar frame sprite (9-sliced). Returns
/// `(frame, fill)`; the caller sets `fill`'s width in percent to show a value.
pub fn status_bar(
    commands: &mut Commands,
    assets: &GameAssets,
    width: f32,
    color: Color,
) -> (Entity, Entity) {
    let frame = commands
        .spawn((
            Node {
                width: Val::Px(width),
                height: Val::Px(BAR_H),
                margin: UiRect::vertical(Val::Px(2.0)),
                ..default()
            },
            ImageNode {
                image: assets.ui_bar_frame.clone(),
                image_mode: NodeImageMode::Sliced(TextureSlicer {
                    // 3 px of side frame; 5 px = 3 transparent + outline + gold
                    border: BorderRect {
                        left: 3.0,
                        right: 3.0,
                        top: 5.0,
                        bottom: 5.0,
                    },
                    center_scale_mode: SliceScaleMode::Stretch,
                    sides_scale_mode: SliceScaleMode::Stretch,
                    max_corner_scale: BAR_SCALE,
                }),
                ..default()
            },
        ))
        .id();
    // the sprite's interior: 3 px from the sides, rows 6..=9 of 16
    let track = commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(3.0 * BAR_SCALE),
            right: Val::Px(3.0 * BAR_SCALE),
            top: Val::Px(6.0 * BAR_SCALE),
            bottom: Val::Px(6.0 * BAR_SCALE),
            ..default()
        })
        .id();
    let fill = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(color),
        ))
        .id();
    commands.entity(track).add_child(fill);
    commands.entity(frame).add_child(track);
    (frame, fill)
}

/// 9-sliced slot frame (item / weapon slot background).
pub fn slot_frame(image: Handle<Image>) -> ImageNode {
    ImageNode {
        image,
        image_mode: NodeImageMode::Sliced(TextureSlicer {
            border: BorderRect::all(SLOT_BORDER_PX),
            center_scale_mode: SliceScaleMode::Stretch,
            sides_scale_mode: SliceScaleMode::Stretch,
            max_corner_scale: 3.0,
        }),
        ..default()
    }
}

/// Square icon button: the kit's slot frame (hover = selected frame) with an
/// icon from `game/ui` centred inside. `size` should be a multiple of 16.
pub fn slot_button(
    commands: &mut Commands,
    assets: &GameAssets,
    icon_name: &str,
    action: UiAction,
    size: f32,
    icon_size: f32,
) -> Entity {
    let pick = |name: &str| {
        assets
            .ui_icons
            .get(name)
            .cloned()
            .unwrap_or_else(|| assets.ui_button.clone())
    };
    let normal = pick("slot_normal.png");
    let hover = pick("slot_selected.png");
    let btn = commands
        .spawn((
            Button,
            Node {
                width: Val::Px(size),
                height: Val::Px(size),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::NONE),
            ImageNode::new(normal.clone()),
            ButtonSkin {
                normal,
                hover: hover.clone(),
                pressed: hover,
            },
            action,
        ))
        .id();
    let ic = ui_icon(commands, assets, icon_name, icon_size);
    commands.entity(ic).insert(Node {
        width: Val::Px(icon_size),
        height: Val::Px(icon_size),
        ..default()
    });
    commands.entity(btn).add_child(ic);
    btn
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
    let image = ImageNode {
        image: img,
        image_mode: NodeImageMode::Sliced(TextureSlicer {
            border: BorderRect::all(PANEL_BORDER_PX),
            center_scale_mode: SliceScaleMode::Stretch,
            sides_scale_mode: SliceScaleMode::Stretch,
            max_corner_scale: PANEL_SCALE,
        }),
        ..default()
    };
    commands
        .spawn((node, image, BackgroundColor(Color::NONE)))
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

const CARD_HOVER: Color = Color::srgb(0.24, 0.2, 0.34);
const CARD_PRESSED: Color = Color::srgb(0.1, 0.08, 0.15);
const TINT_HOVER: Color = Color::srgb(1.18, 1.18, 1.18);
const TINT_PRESSED: Color = Color::srgb(0.8, 0.8, 0.8);

/// hover/press visuals + click events for every screen.
/// Sprite buttons swap their image through `ButtonSkin` (if present) and are
/// tinted; plain buttons (upgrade cards, no `ImageNode`) change their
/// background colour instead.
pub fn button_visuals(
    mut q: Query<
        (
            &Interaction,
            &mut BackgroundColor,
            Option<&mut ImageNode>,
            Option<&ButtonSkin>,
            &UiAction,
        ),
        Changed<Interaction>,
    >,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut clicks: EventWriter<UiClickEvent>,
    mut sfx: EventWriter<SfxEvent>,
) {
    for (interaction, mut bg, image, skin, action) in &mut q {
        if *interaction == Interaction::Pressed {
            clicks.write(UiClickEvent(*action));
            sfx.write(SfxEvent::new("click"));
            // the click belongs to the UI: do not let a held LMB fire the
            // weapon once the game resumes
            mouse.reset(MouseButton::Left);
        }
        match image {
            Some(mut img) => {
                *bg = Color::NONE.into();
                let (tint, swap) = match *interaction {
                    Interaction::Pressed => (
                        if skin.is_some() {
                            Color::WHITE
                        } else {
                            TINT_PRESSED
                        },
                        skin.map(|s| &s.pressed),
                    ),
                    Interaction::Hovered => (TINT_HOVER, skin.map(|s| &s.hover)),
                    Interaction::None => (Color::WHITE, skin.map(|s| &s.normal)),
                };
                if let Some(handle) = swap {
                    img.image = handle.clone();
                }
                img.color = tint;
            }
            None => {
                *bg = match *interaction {
                    Interaction::Pressed => CARD_PRESSED,
                    Interaction::Hovered => CARD_HOVER,
                    Interaction::None => BTN_BASE,
                }
                .into();
            }
        }
    }
}

pub const WINDOW_PRESETS: [[u32; 2]; 2] = [[1280, 720], [1920, 1200]];

/// Nearest allowed preset for an arbitrary (possibly legacy) resolution.
pub fn clamp_window_preset(w: [u32; 2]) -> [u32; 2] {
    if WINDOW_PRESETS.contains(&w) {
        return w;
    }
    let area = w[0] as i64 * w[1] as i64;
    WINDOW_PRESETS
        .iter()
        .copied()
        .min_by_key(|p| (p[0] as i64 * p[1] as i64 - area).abs())
        .unwrap_or(WINDOW_PRESETS[0])
}

/// screens opened from the village lead back to it
#[derive(Resource, Default)]
pub struct Hub {
    pub from_village: bool,
    /// hero position saved when leaving the village for a sub-screen;
    /// restored on return, None = first entry (use the start spot)
    pub village_pos: Option<Vec2>,
}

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
    mut shop_ui: ResMut<shop::ShopUi>,
    offer: Res<upgrade::UpgradeOffer>,
    mut stats: Option<ResMut<crate::game::progression::RunStats>>,
    floor: Option<Res<crate::game::floor::FloorState>>,
    hub: Res<Hub>,
    mut codex: ResMut<codex::CodexDirty>,
) {
    for ev in clicks.read() {
        match ev.0 {
            UiAction::Retry => {
                run_request.pending = Some(crate::run::RunMode::Retry);
                next.set(GameState::Playing);
            }
            UiAction::Continue => {
                if save.run.is_some() {
                    run_request.pending = Some(crate::run::RunMode::Continue);
                    next.set(GameState::Playing);
                }
            }
            UiAction::OpenShop => next.set(GameState::Shop),
            UiAction::OpenHistory => next.set(GameState::History),
            UiAction::OpenSettings => {
                settings_return.0 = *state.get();
                next.set(GameState::Settings);
            }
            UiAction::OpenSettingsFromPause => {
                settings_return.0 = GameState::Paused;
                next.set(GameState::Settings);
            }
            UiAction::OpenAchievements => next.set(GameState::Achievements),
            UiAction::BackMenu => next.set(if hub.from_village {
                GameState::Village
            } else {
                GameState::Menu
            }),
            UiAction::OpenVillage => next.set(GameState::Village),
            UiAction::ClaimQuest(i) => {
                if crate::quests::claim(&mut save, i as usize) {
                    save::persist(&save);
                }
                codex.0 = true;
            }
            UiAction::EquipSkin(i) => {
                save.meta.skin = i as usize;
                save::persist(&save);
                codex.0 = true;
            }
            UiAction::Back => next.set(settings_return.0),
            UiAction::Resume => next.set(GameState::Playing),
            UiAction::RestartRun => {
                run_request.pending = Some(crate::run::RunMode::Retry);
                next.set(GameState::Playing);
            }
            UiAction::PauseGame => next.set(GameState::Paused),
            UiAction::ToMenu => {
                // from pause: ask confirmation first
                if *state.get() == GameState::Paused {
                    pause_confirm.0 = true;
                } else {
                    if let (Some(s), Some(f)) = (stats.as_ref(), floor.as_ref()) {
                        crate::run::checkpoint(&mut save, s, f, s.pos);
                    }
                    next.set(GameState::Menu);
                }
            }
            UiAction::ConfirmToMenu => {
                pause_confirm.0 = false;
                if let (Some(s), Some(f)) = (stats.as_ref(), floor.as_ref()) {
                    crate::run::checkpoint(&mut save, s, f, s.pos);
                }
                next.set(GameState::Menu);
            }
            UiAction::CancelToMenu => pause_confirm.0 = false,
            UiAction::ToggleMinimap => minimap.collapsed = !minimap.collapsed,
            UiAction::Quit => {
                crate::run::checkpoint_if_active(
                    &mut save,
                    stats.as_deref(),
                    floor.as_deref(),
                    stats.as_ref().and_then(|s| s.pos),
                );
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
                let idx = WINDOW_PRESETS.iter().position(|&p| p == cur).unwrap_or(0);
                let next_p = WINDOW_PRESETS[(idx + 1) % WINDOW_PRESETS.len()];
                save.settings.window = next_p;
                if let Ok(mut w) = windows.single_mut() {
                    w.resolution.set(next_p[0] as f32, next_p[1] as f32);
                    // the preset applies to the window; fullscreen follows the monitor
                    if save.settings.fullscreen {
                        save.settings.fullscreen = false;
                        w.mode = WindowMode::Windowed;
                    }
                }
                save::persist(&save);
            }
            UiAction::FullscreenToggle => {
                save.settings.fullscreen = !save.settings.fullscreen;
                if let Ok(mut w) = windows.single_mut() {
                    if save.settings.fullscreen {
                        w.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
                    } else {
                        w.mode = WindowMode::Windowed;
                        let p = save.settings.window;
                        w.resolution.set(p[0] as f32, p[1] as f32);
                    }
                }
                save::persist(&save);
            }
            UiAction::ShakeToggle => {
                save.settings.shake = !save.settings.shake;
                save::persist(&save);
            }
            UiAction::ShopTab(i) => {
                shop_ui.tab = i;
                shop_ui.dirty = true;
            }
            UiAction::ShopBuy(i) => {
                shop::buy(&mut save, shop_ui.tab, i as usize);
                shop_ui.dirty = true;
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
