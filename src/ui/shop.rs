//! Permanent upgrade shop (meta progression, bought with banked coins).

use crate::assets::GameAssets;
use crate::game::progression::{perm_cost, PERMS};
use crate::save::SaveData;
use crate::states::ShopRoot;
use crate::ui::*;
use bevy::prelude::*;

#[derive(Component)]
pub struct BankText;
#[derive(Component)]
pub struct PermLevelText(pub u8);
#[derive(Component)]
pub struct PermCostText(pub u8);

pub fn spawn_shop(mut commands: Commands, assets: Res<GameAssets>, save: Res<SaveData>) {
    let root = crate::ui::screen::root(
        &mut commands,
        ShopRoot,
        "УЛУЧШЕНИЯ",
        UiAction::BackMenu,
        &assets,
    );
    let title = crate::ui::screen::section_title(
        &mut commands,
        &assets,
        "АРСЕНАЛ  ·  СИЛА, КОТОРАЯ ОСТАЁТСЯ",
    );
    let bank = label(
        &mut commands,
        &assets,
        &format!("Банк: {}", save.meta.bank),
        20.0,
        TEXT_GOLD,
    );
    commands.entity(bank).insert(BankText);
    let body = crate::ui::screen::panel(&mut commands, &assets, 1120.0);
    let cards_row = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Stretch,
            column_gap: Val::Px(14.0),
            row_gap: Val::Px(14.0),
            flex_grow: 1.0,
            ..default()
        })
        .id();
    for (i, def) in PERMS.iter().enumerate() {
        let ic = icon(&mut commands, &assets, def.icon, 64.0);
        let name = label(&mut commands, &assets, def.name, 18.0, TEXT_GOLD);
        crate::ui::screen::centered(&mut commands, name);
        let lvl = label(
            &mut commands,
            &assets,
            &format!("ур. {}/{}", save.meta.perm[i], def.max),
            16.0,
            TEXT_GOLD,
        );
        commands.entity(lvl).insert(PermLevelText(i as u8));
        let cost = label(
            &mut commands,
            &assets,
            &format!("{} монет", perm_cost(i, save.meta.perm[i])),
            16.0,
            TEXT_MAIN,
        );
        commands.entity(cost).insert(PermCostText(i as u8));
        let desc = label(
            &mut commands,
            &assets,
            def.desc,
            13.0,
            Color::srgb(0.72, 0.7, 0.66),
        );
        let buy = button(
            &mut commands,
            &assets,
            "Купить",
            UiAction::BuyPerm(i as u8),
            180.0,
        );
        let r = ui_panel(
            &mut commands,
            &assets,
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                flex_basis: Val::Px(0.0),
                min_width: Val::Px(0.0),
                flex_grow: 1.0,
                flex_shrink: 0.0,
                min_height: Val::Px(270.0),
                padding: UiRect::all(Val::Px(20.0)),
                ..default()
            },
            true,
        );
        commands.entity(desc).insert((
            Node {
                width: Val::Percent(100.0),
                ..default()
            },
            TextLayout::new_with_justify(JustifyText::Center),
        ));
        commands
            .entity(r)
            .add_children(&[ic, name, desc, lvl, cost, buy]);
        commands.entity(cards_row).add_child(r);
    }
    let coin = ui_icon(&mut commands, &assets, "coin.png", 32.0);
    let wallet = commands
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            ..default()
        })
        .add_children(&[coin, bank])
        .id();
    let header = commands
        .spawn(Node {
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        })
        .add_children(&[title, wallet])
        .id();
    commands.entity(body).add_children(&[header, cards_row]);
    let foot = crate::ui::screen::footer(&mut commands, &assets);
    commands.entity(root).add_children(&[body, foot]);
}

pub fn update_shop(
    save: Res<SaveData>,
    mut bank_q: Query<
        &mut Text,
        (
            With<BankText>,
            Without<PermLevelText>,
            Without<PermCostText>,
        ),
    >,
    mut lvl_q: Query<(&PermLevelText, &mut Text), (Without<BankText>, Without<PermCostText>)>,
    mut cost_q: Query<(&PermCostText, &mut Text), (Without<BankText>, Without<PermLevelText>)>,
) {
    for mut t in &mut bank_q {
        **t = format!("Банк: {}", save.meta.bank);
    }
    for (m, mut t) in &mut lvl_q {
        let i = m.0 as usize;
        **t = format!("ур. {}/{}", save.meta.perm[i], PERMS[i].max);
    }
    for (m, mut t) in &mut cost_q {
        let i = m.0 as usize;
        let lvl = save.meta.perm[i];
        **t = if lvl >= PERMS[i].max {
            "максимум".to_string()
        } else {
            format!("{} монет", perm_cost(i, lvl))
        };
    }
}
