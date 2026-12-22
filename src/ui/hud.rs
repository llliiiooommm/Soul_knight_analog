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
    left: Option<f32>,
    right: Option<f32>,
    top: Option<f32>,
    bottom: Option<f32>,
) -> Entity {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: left.map(Val::Px).unwrap_or(Val::Auto),
                right: right.map(Val::Px).unwrap_or(Val::Auto),
                top: top.map(Val::Px).unwrap_or(Val::Auto),
                bottom: bottom.map(Val::Px).unwrap_or(Val::Auto),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.04, 0.08, 0.75)),
            BorderRadius::all(Val::Px(6.0)),
        ))
        .id()
}

fn bar(commands: &mut Commands, width: f32, color: Color) -> (Entity, Entity) {
    let bg = commands
        .spawn((
            Node {
                width: Val::Px(width),
                height: Val::Px(9.0),
                margin: UiRect::vertical(Val::Px(3.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.15, 0.12, 0.2)),
        ))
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
    commands.entity(bg).add_child(fill);
    (bg, fill)
}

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

    // top-left: hp + coins
    let tl = panel(commands, Some(10.0), None, Some(10.0), None);
    let hp_text = label(commands, assets, "HP", 17.0, TEXT_MAIN);
    commands.entity(hp_text).insert(HpText);
    let (hp_bg, hp_fill) = bar(commands, 170.0, Color::srgb(0.85, 0.3, 0.3));
    commands.entity(hp_fill).insert(HpBarFill);
    let coin_row = commands
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            ..default()
        })
        .id();
    let coin_ic = icon(commands, assets, "coin_gold", 20.0);
    let coin_text = label(commands, assets, "0", 17.0, TEXT_GOLD);
    commands.entity(coin_text).insert(CoinText);
    commands
        .entity(coin_row)
        .add_children(&[coin_ic, coin_text]);
    commands
        .entity(tl)
        .add_children(&[hp_text, hp_bg, coin_row]);

    // top-right: floor + upgrades
    let tr = panel(commands, None, Some(10.0), Some(10.0), None);
    let floor_text = label(commands, assets, "Этаж 1", 17.0, TEXT_GOLD);
    commands.entity(floor_text).insert(FloorText);
    let up_row = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                max_width: Val::Px(260.0),
                ..default()
            },
            UpgradeRow,
        ))
        .id();
    commands.entity(tr).add_children(&[floor_text, up_row]);

    // bottom-left: weapon
    let bl = panel(commands, Some(10.0), None, None, Some(10.0));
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
                margin: UiRect::right(Val::Px(8.0)),
                ..default()
            },
            WeaponIcon,
        ))
        .id();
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
    commands.entity(wrow).add_children(&[wicon, wcol]);
    commands.entity(bl).add_child(wrow);
    // bottom-right: dash
    let br = panel(commands, None, Some(10.0), None, Some(10.0));
    let dash_text = label(commands, assets, "Рывок (Space)", 14.0, TEXT_MAIN);
    let (dash_bg, dash_fill) = bar(commands, 130.0, Color::srgb(0.4, 0.75, 0.9));
    commands.entity(dash_fill).insert(DashBarFill);
    commands.entity(br).add_children(&[dash_text, dash_bg]);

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
    let (boss_bg, boss_fill) = bar(commands, 360.0, Color::srgb(0.9, 0.35, 0.3));
    commands.entity(boss_fill).insert(BossBarFill);
    commands
        .entity(boss_panel)
        .add_children(&[boss_name, boss_bg]);

    commands
        .entity(root)
        .add_children(&[tl, tr, bl, br, hint, boss_panel]);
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
            **t = format!("Этаж {} — {}", stats.floor + 1, BIOMES[floor.biome].name);
        } else if wn.is_some() {
            **t = def.name.to_string();
        } else if ws.is_some() {
            **t = format!(
                "Урон {:.0} · {:.1}/с · снарядов {}",
                def.damage * stats.damage_mult(&save.meta),
                def.fire_rate * stats.fire_rate_mult(),
                def.pellets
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
        if img.image != want.image {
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
