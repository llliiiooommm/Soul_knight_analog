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
    let title =
        crate::ui::screen::section_title(&mut commands, &assets, "Арсенал постоянных улучшений");
    let bank = label(
        &mut commands,
        &assets,
        &format!("Банк: {}", save.meta.bank),
        22.0,
        TEXT_GOLD,
    );
    commands.entity(bank).insert(BankText);
    let body = crate::ui::screen::panel(&mut commands, &assets, 920.0, 360.0);
    let mut children = vec![title, bank];
    for (i, def) in PERMS.iter().enumerate() {
        let ic = icon(&mut commands, &assets, def.icon, 32.0);
        let name = label(
            &mut commands,
            &assets,
            &format!("{} — {}", def.name, def.desc),
            18.0,
            TEXT_MAIN,
        );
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
        let buy = button(
            &mut commands,
            &assets,
            "Купить",
            UiAction::BuyPerm(i as u8),
            170.0,
        );
        let r = commands
            .spawn(Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(18.0),
                margin: UiRect::vertical(Val::Px(6.0)),
                ..default()
            })
            .add_children(&[ic, name, lvl, cost, buy])
            .id();
        children.push(r);
    }
    commands.entity(body).add_children(&children);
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
