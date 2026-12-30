//! In-game HUD: hp, coins, weapon, dash, floor, upgrades, boss bar, hints.

use crate::assets::GameAssets;
use crate::game::bosses::{Boss, BOSS_DEFS};
use crate::game::enemies::{Dying, Enemy, Health};
use crate::game::floor::{FloorState, BIOMES};
use crate::game::pickups::HudHint;
use crate::game::player::Player;
use crate::game::progression::{RunStats, UPGRADES};
use crate::game::weapons::WEAPONS;
use crate::states::HudRoot;
use crate::ui::*;
use bevy::prelude::*;

#[derive(Component)]
pub struct HpText;
#[derive(Component)]
pub struct HpBarFill;
#[derive(Component)]
pub struct CoinText;
#[derive(Component)]
pub struct FloorText;
#[derive(Component)]
pub struct UpgradeRow;
#[derive(Component)]
pub struct WeaponIcon;
#[derive(Component)]
pub struct WeaponNameText;
#[derive(Component)]
pub struct WeaponStatsText;
#[derive(Component)]
pub struct DashBarFill;
#[derive(Component)]
pub struct HintText;
#[derive(Component)]
pub struct BossPanel;
#[derive(Component)]
pub struct BossNameText;
#[derive(Component)]
pub struct BossBarFill;

fn panel(
    commands: &mut Commands,
    assets: &GameAssets,
    left: Option<f32>,
    right: Option<f32>,
    top: Option<f32>,
    bottom: Option<f32>,
    width: Option<f32>,
) -> Entity {
    ui_panel(
        commands,
        assets,
        Node {
            position_type: PositionType::Absolute,
            left: left.map(Val::Px).unwrap_or(Val::Auto),
            right: right.map(Val::Px).unwrap_or(Val::Auto),
            top: top.map(Val::Px).unwrap_or(Val::Auto),
            bottom: bottom.map(Val::Px).unwrap_or(Val::Auto),
            width: width.map(Val::Px).unwrap_or(Val::Auto),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(Val::Px(HUD_PAD)),
            ..default()
        },
        false,
    )
}

fn bar(commands: &mut Commands, assets: &GameAssets, width: f32, color: Color) -> (Entity, Entity) {
    status_bar(commands, assets, width, color)
}

/// Width of the minimap image in UI px (whole floor grid, `MINIMAP_TILE_PX` per tile).
fn minimap_w() -> f32 {
    crate::config::GRID_COLS as f32 * crate::config::PITCH_X as f32 * crate::config::MINIMAP_TILE_PX
}

/// Vertical gap between the minimap panel and the hp panel below it.
const HUD_GAP: f32 = 12.0;

pub fn spawn_hud(commands: &mut Commands, assets: &GameAssets) {
    let root = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            HudRoot,
        ))
        .id();
    // darkened screen edges, drawn under the HUD panels
    let vignette = commands
        .spawn((
            ImageNode::new(assets.vignette.clone()),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
        ))
        .id();
    commands.entity(root).add_child(vignette);

    // top-left column: minimap, a small gap, then hp + coins under it
    let mw = minimap_w();
    let left = commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(10.0),
            top: Val::Px(10.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(HUD_GAP),
            ..default()
        })
        .id();
    spawn_minimap(commands, assets, left);
    let tl = ui_panel(
        commands,
        assets,
        Node {
            flex_direction: FlexDirection::Column,
            width: Val::Px(mw + 2.0 * HUD_PAD),
            padding: UiRect::all(Val::Px(HUD_PAD)),
            ..default()
        },
        false,
    );
    commands.entity(left).add_child(tl);
    let hp_row = commands
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            ..default()
        })
        .id();
    let heart_ic = ui_icon(commands, assets, "heart_full.png", 32.0);
    let hp_text = label(commands, assets, "HP", 17.0, TEXT_MAIN);
    commands.entity(hp_text).insert(HpText);
    commands.entity(hp_row).add_children(&[heart_ic, hp_text]);
    let (hp_bg, hp_fill) = bar(commands, assets, mw, Color::srgb(0.85, 0.3, 0.3));
    commands.entity(hp_fill).insert(HpBarFill);
    let coin_row = commands
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            ..default()
        })
        .id();
    let coin_ic = ui_icon(commands, assets, "coin.png", 32.0);
    let coin_text = label(commands, assets, "0", 17.0, TEXT_GOLD);
    commands.entity(coin_text).insert(CoinText);
    commands
        .entity(coin_row)
        .add_children(&[coin_ic, coin_text]);
    commands.entity(tl).add_children(&[hp_row, hp_bg, coin_row]);

    // top-right: floor + upgrades (below the pause button)
    let tr = panel(
        commands,
        assets,
        None,
        Some(10.0),
        Some(70.0),
        None,
        Some(crate::config::HUD_RIGHT_PANEL_W),
    );
    let floor_text = label(commands, assets, "Этаж 1", 17.0, TEXT_GOLD);
    commands.entity(floor_text).insert(FloorText);
    let up_row = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                max_width: Val::Px(crate::config::HUD_RIGHT_PANEL_W - 2.0 * HUD_PAD),
                ..default()
            },
            UpgradeRow,
        ))
        .id();
    commands.entity(tr).add_children(&[floor_text, up_row]);

    // bottom-left: weapon
    let bl = panel(commands, assets, Some(10.0), None, None, Some(10.0), None);
    let wrow = commands
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            ..default()
        })
        .id();
    let wicon = commands
        .spawn((
            ImageNode::new(assets.gun(7)),
            Node {
                width: Val::Px(40.0),
                height: Val::Px(32.0),
                ..default()
            },
            WeaponIcon,
        ))
        .id();
    // weapon sits in the kit's selected-slot frame
    let slot_img = assets
        .ui_icons
        .get("slot_selected.png")
        .cloned()
        .unwrap_or_else(|| assets.gun(0));
    let wslot = commands
        .spawn((
            Node {
                width: Val::Px(64.0),
                height: Val::Px(64.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                margin: UiRect::right(Val::Px(12.0)),
                ..default()
            },
            slot_frame(slot_img),
        ))
        .id();
    commands.entity(wslot).add_child(wicon);
    let wcol = commands
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            ..default()
        })
        .id();
    let wname = label(commands, assets, "Искра", 17.0, TEXT_GOLD);
    commands.entity(wname).insert(WeaponNameText);
    let wstats = label(commands, assets, "", 13.0, TEXT_MAIN);
    commands.entity(wstats).insert(WeaponStatsText);
    let whint = label(
        commands,
        assets,
        "Q / колесо — смена оружия",
        12.0,
        Color::srgb(0.65, 0.62, 0.58),
    );
    commands.entity(wcol).add_children(&[wname, wstats, whint]);
    commands.entity(wrow).add_children(&[wslot, wcol]);
    commands.entity(bl).add_child(wrow);
    // bottom-right: dash
    let br = panel(commands, assets, None, Some(10.0), None, Some(10.0), None);
    let dash_text = label(commands, assets, "Рывок (Space)", 14.0, TEXT_MAIN);
    let (dash_bg, dash_fill) = bar(commands, assets, 200.0, Color::srgb(0.4, 0.75, 0.9));
    commands.entity(dash_fill).insert(DashBarFill);
    let ability = label(commands, assets, "", 13.0, TEXT_GOLD);
    commands
        .entity(ability)
        .insert(crate::game::heroes::AbilityText);
    commands
        .entity(br)
        .add_children(&[dash_text, dash_bg, ability]);
    let relics = commands
        .spawn((
            Node {
                flex_wrap: FlexWrap::Wrap,
                max_width: Val::Px(220.0),
                column_gap: Val::Px(2.0),
                ..default()
            },
            crate::game::relics::RelicRow(0),
        ))
        .id();
    commands.entity(br).add_child(relics);

    // bottom-center: interaction hint
    let hint = label(commands, assets, "", 18.0, TEXT_GOLD);
    commands.entity(hint).insert((
        HintText,
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(84.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        TextLayout::new_with_justify(JustifyText::Center),
    ));

    // top-center: boss bar
    let boss_panel = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                left: Val::Percent(30.0),
                width: Val::Percent(40.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            Visibility::Hidden,
            BossPanel,
        ))
        .id();
    let boss_name = label(commands, assets, "", 18.0, Color::srgb(1.0, 0.5, 0.45));
    commands.entity(boss_name).insert(BossNameText);
    let (boss_bg, boss_fill) = bar(commands, assets, 360.0, Color::srgb(0.9, 0.35, 0.3));
    commands.entity(boss_fill).insert(BossBarFill);
    commands
        .entity(boss_panel)
        .add_children(&[boss_name, boss_bg]);

    commands
        .entity(root)
        .add_children(&[left, tr, bl, br, hint, boss_panel]);
    spawn_pause_button(commands, assets, root);
}

pub fn update_hud(
    mut commands: Commands,
    assets: Res<GameAssets>,
    stats: Res<RunStats>,
    save: Res<crate::save::SaveData>,
    floor: Res<FloorState>,
    hint: Res<HudHint>,
    player_q: Query<&Player>,
    boss_q: Query<(&Health, &Enemy, &Boss), Without<Dying>>,
    mut texts: Query<(
        &mut Text,
        Option<&HpText>,
        Option<&CoinText>,
        Option<&FloorText>,
        Option<&WeaponNameText>,
        Option<&WeaponStatsText>,
        Option<&HintText>,
        Option<&BossNameText>,
    )>,
    mut bars: Query<(
        &mut Node,
        Option<&HpBarFill>,
        Option<&DashBarFill>,
        Option<&BossBarFill>,
    )>,
    mut boss_panel_q: Query<&mut Visibility, With<BossPanel>>,
    mut icon_q: Query<&mut ImageNode, With<WeaponIcon>>,
    row_q: Query<(Entity, &Children), With<UpgradeRow>>,
    mut last_upgrades: Local<Vec<u8>>,
) {
    let def = &WEAPONS[stats.weapon()];
    let dash_frac = player_q
        .single()
        .map(|p| {
            let cd = crate::config::DASH_COOLDOWN * stats.dash_cd_mult();
            1.0 - (p.dash_cd / cd).clamp(0.0, 1.0)
        })
        .unwrap_or(1.0);
    let boss = boss_q.iter().find(|(_, en, _)| en.active);
    let boss_frac = boss
        .map(|(hp, _, _)| (hp.cur / hp.max).clamp(0.0, 1.0))
        .unwrap_or(0.0);
    let boss_name = boss
        .map(|(_, _, b)| BOSS_DEFS[b.kind as usize].name)
        .unwrap_or("");

    for (mut t, hp, coin, fl, wn, ws, h, bn) in &mut texts {
        if hp.is_some() {
            **t = format!("HP {}/{}", stats.hp, stats.max_hp);
        } else if coin.is_some() {
            **t = format!("{}", stats.coins);
        } else if fl.is_some() {
            let boss_floor = if crate::game::floor::is_boss_floor(stats.floor) {
                "\nвпереди босс!"
            } else {
                ""
            };
            let mode = if stats.daily > 0 {
                "\nзабег дня"
            } else if stats.cursed {
                "\nпроклятие!"
            } else {
                ""
            };
            **t = format!(
                "Этаж {} — {}{boss_floor}{mode}",
                stats.floor + 1,
                BIOMES[floor.biome].name
            );
        } else if wn.is_some() {
            **t = def.name.to_string();
        } else if ws.is_some() {
            let extra = if crate::game::weapons::is_melee(def) {
                "ближний бой".to_string()
            } else {
                format!("снарядов {}", def.pellets)
            };
            **t = format!(
                "Урон {:.0} · {:.1}/с · {extra}",
                def.damage * stats.damage_mult(&save.meta),
                def.fire_rate * stats.fire_rate_mult(),
            );
        } else if h.is_some() {
            **t = hint.0.clone();
        } else if bn.is_some() {
            **t = boss_name.to_string();
        }
    }
    for (mut node, hp, dash, boss_bar) in &mut bars {
        if hp.is_some() {
            node.width =
                Val::Percent((stats.hp as f32 / stats.max_hp as f32).clamp(0.0, 1.0) * 100.0);
        } else if dash.is_some() {
            node.width = Val::Percent(dash_frac * 100.0);
        } else if boss_bar.is_some() {
            node.width = Val::Percent(boss_frac * 100.0);
        }
    }
    for mut vis in &mut boss_panel_q {
        *vis = if boss.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    for mut img in &mut icon_q {
        let want = crate::game::player::gun_sprite(&assets, stats.weapon());
        let now = img.texture_atlas.as_ref().map(|a| a.index);
        let next = want.texture_atlas.as_ref().map(|a| a.index);
        if img.image != want.image || now != next {
            img.image = want.image.clone();
            img.texture_atlas = want.texture_atlas.clone();
        }
    }
    // rebuild upgrade icons only when the loadout changes
    if *last_upgrades != stats.upgrades.to_vec() {
        *last_upgrades = stats.upgrades.to_vec();
        if let Ok((row, children)) = row_q.single() {
            for c in children.iter() {
                commands.entity(c).despawn();
            }
            for (i, &n) in stats.upgrades.iter().enumerate() {
                if n == 0 {
                    continue;
                }
                let cell = commands
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .id();
                let ic = icon(&mut commands, &assets, UPGRADES[i].icon, 18.0);
                let cnt = label(&mut commands, &assets, &format!("{n}"), 13.0, TEXT_MAIN);
                commands.entity(cell).add_children(&[ic, cnt]);
                commands.entity(row).add_child(cell);
            }
        }
    }
}

// ---------------- minimap ----------------

#[derive(Resource, Default)]
pub struct MinimapState {
    pub collapsed: bool,
    pub key: (u8, usize, Option<usize>),
    pub handle: Option<Handle<Image>>,
}

#[derive(Component)]
pub struct MinimapBody;
#[derive(Component)]
pub struct MinimapMap;
#[derive(Component)]
pub struct MinimapDot;
#[derive(Component)]
pub struct MinimapRoom;

pub const MM_PAD: f32 = HUD_PAD;

pub fn spawn_minimap(commands: &mut Commands, assets: &GameAssets, parent: Entity) {
    let mw = crate::config::GRID_COLS as f32
        * crate::config::PITCH_X as f32
        * crate::config::MINIMAP_TILE_PX;
    let mh = crate::config::GRID_ROWS as f32
        * crate::config::PITCH_Y as f32
        * crate::config::MINIMAP_TILE_PX;
    let container = ui_panel(
        commands,
        assets,
        Node {
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(Val::Px(MM_PAD)),
            ..default()
        },
        false,
    );
    let header = commands
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            width: Val::Px(mw),
            ..default()
        })
        .id();
    let title = label(commands, assets, "Карта", 16.0, TEXT_GOLD);
    let toggle = button_sized(
        commands,
        assets,
        "M",
        UiAction::ToggleMinimap,
        44.0,
        32.0,
        14.0,
    );
    commands.entity(header).add_children(&[title, toggle]);
    let body = commands
        .spawn((
            Node {
                width: Val::Px(mw),
                height: Val::Px(mh),
                ..default()
            },
            MinimapBody,
        ))
        .id();
    let map = commands
        .spawn((
            ImageNode::new(assets.gun(0)),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Px(mw),
                height: Val::Px(mh),
                ..default()
            },
            MinimapMap,
        ))
        .id();
    let room = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BorderColor(Color::srgb(1.0, 0.85, 0.4)),
            Visibility::Hidden,
            MinimapRoom,
        ))
        .id();
    let dot = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Px(6.0),
                height: Val::Px(6.0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.4, 1.0, 0.6)),
            MinimapDot,
        ))
        .id();
    commands.entity(body).add_children(&[map, room, dot]);
    commands.entity(container).add_children(&[header, body]);
    commands.entity(parent).add_child(container);
}
/// regenerate the minimap texture from the real floor layout when it changes
pub fn build_minimap(
    mut images: ResMut<Assets<Image>>,
    floor: Res<FloorState>,
    stats: Res<RunStats>,
    mut mm: ResMut<MinimapState>,
    mut map_q: Query<&mut ImageNode, With<MinimapMap>>,
) {
    let key = (stats.floor, floor.visited.len(), floor.active_room);
    if mm.key == key && mm.handle.is_some() {
        return;
    }
    mm.key = key;
    let cells = crate::game::dungeon::build_cells(&floor.layout);
    let w = floor.layout.w;
    let h = floor.layout.h;
    let px = crate::config::MINIMAP_TILE_PX as usize;
    let iw = w as usize * px;
    let ih = h as usize * px;
    let mut data = vec![0u8; iw * ih * 4];
    let room_of = |x: i32, y: i32| -> Option<usize> {
        floor
            .layout
            .rooms
            .iter()
            .find(|r| {
                let (x0, y0, x1, y1) = crate::game::dungeon::room_rect(r);
                x >= x0 && x <= x1 && y >= y0 && y <= y1
            })
            .map(|r| r.id)
    };
    for y in 0..h {
        for x in 0..w {
            let c = cells[(y * w + x) as usize];
            let col: Option<[u8; 4]> = match c {
                crate::game::dungeon::Cell::Void | crate::game::dungeon::Cell::Wall => None,
                crate::game::dungeon::Cell::Door(_) => Some([255, 200, 80, 255]),
                crate::game::dungeon::Cell::CorrFloor => Some([120, 120, 130, 255]),
                crate::game::dungeon::Cell::Floor => {
                    let rid = room_of(x, y);
                    let kind = rid.map(|i| floor.layout.rooms[i].kind);
                    let visited = rid.map(|i| floor.visited.contains(&i)).unwrap_or(false);
                    let current = rid == floor.active_room;
                    let base = match kind {
                        Some(crate::game::dungeon::RoomKind::Boss) => [150, 60, 60],
                        Some(crate::game::dungeon::RoomKind::Treasure) => [150, 120, 60],
                        Some(crate::game::dungeon::RoomKind::Start) => [70, 130, 90],
                        Some(crate::game::dungeon::RoomKind::Altar) => [130, 90, 170],
                        Some(crate::game::dungeon::RoomKind::Arena) => [175, 100, 45],
                        _ => [90, 90, 110],
                    };
                    let f = if current {
                        1.5
                    } else if visited {
                        1.0
                    } else {
                        0.55
                    };
                    Some([
                        (base[0] as f32 * f).min(255.0) as u8,
                        (base[1] as f32 * f).min(255.0) as u8,
                        (base[2] as f32 * f).min(255.0) as u8,
                        255,
                    ])
                }
            };
            if let Some(col) = col {
                for dy in 0..px {
                    for dx in 0..px {
                        let i = ((y as usize * px + dy) * iw + (x as usize * px + dx)) * 4;
                        data[i..i + 4].copy_from_slice(&col);
                    }
                }
            }
        }
    }
    let img = Image::new_fill(
        bevy::render::render_resource::Extent3d {
            width: iw as u32,
            height: ih as u32,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        &data,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    );
    let handle = images.add(img);
    mm.handle = Some(handle.clone());
    for mut node in &mut map_q {
        node.image = handle.clone();
    }
}
/// position player dot + current-room highlight; handle collapse + M key
pub fn update_minimap(
    keys: Res<ButtonInput<KeyCode>>,
    keymap: Res<crate::config::KeyMap>,
    floor: Res<FloorState>,
    mut mm: ResMut<MinimapState>,
    player_q: Query<&Transform, With<Player>>,
    mut body_q: Query<
        (&mut Visibility, &mut Node),
        (With<MinimapBody>, Without<MinimapRoom>, Without<MinimapDot>),
    >,
    mut room_vis_q: Query<&mut Visibility, (With<MinimapRoom>, Without<MinimapBody>)>,
    mut dot_q: Query<&mut Node, (With<MinimapDot>, Without<MinimapRoom>, Without<MinimapBody>)>,
    mut room_q: Query<&mut Node, (With<MinimapRoom>, Without<MinimapDot>, Without<MinimapBody>)>,
) {
    if keys.just_pressed(keymap.minimap) {
        mm.collapsed = !mm.collapsed;
    }
    // a collapsed map gives its space back (Display::None), so the panel
    // shrinks to just the header instead of staying an empty frame
    for (mut vis, mut node) in &mut body_q {
        *vis = if mm.collapsed {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        node.display = if mm.collapsed {
            Display::None
        } else {
            Display::Flex
        };
    }
    if mm.collapsed {
        return;
    }
    let s = crate::config::MINIMAP_TILE_PX;
    if let Ok(tf) = player_q.single() {
        let (tx, ty) = crate::game::dungeon::world_to_tile(tf.translation.truncate());
        for mut node in &mut dot_q {
            node.left = Val::Px(tx as f32 * s);
            node.top = Val::Px(ty as f32 * s);
        }
    }
    let has_room = floor.active_room.is_some();
    for mut vis in &mut room_vis_q {
        *vis = if has_room {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if let Some(rid) = floor.active_room {
        let (x0, y0, x1, y1) = crate::game::dungeon::room_rect(&floor.layout.rooms[rid]);
        for mut node in &mut room_q {
            node.left = Val::Px(x0 as f32 * s);
            node.top = Val::Px(y0 as f32 * s);
            node.width = Val::Px((x1 - x0 + 1) as f32 * s);
            node.height = Val::Px((y1 - y0 + 1) as f32 * s);
        }
    }
}

/// visible pause button in the HUD (top-right)
pub fn spawn_pause_button(commands: &mut Commands, assets: &GameAssets, parent: Entity) {
    // 16 px slot sprite drawn at an exact 4x, kit pause icon inside at 2x
    let btn = slot_button(
        commands,
        assets,
        "pause.png",
        UiAction::PauseGame,
        64.0,
        32.0,
    );
    commands.entity(btn).insert(Node {
        position_type: PositionType::Absolute,
        right: Val::Px(10.0),
        top: Val::Px(10.0),
        width: Val::Px(64.0),
        height: Val::Px(64.0),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    });
    commands.entity(parent).add_child(btn);
}
