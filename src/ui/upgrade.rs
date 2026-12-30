//! Upgrade choice overlay: pick 1 of 3 after bosses / golden chests.

use crate::assets::GameAssets;
use crate::game::progression::{RunStats, UPGRADES};
use crate::states::UpgradeRoot;
use crate::ui::*;
use bevy::prelude::*;

#[derive(Resource, Default)]
pub struct UpgradeOffer {
    pub choices: Vec<usize>,
}

pub fn spawn_upgrade(
    mut commands: Commands,
    assets: Res<GameAssets>,
    offer: Res<UpgradeOffer>,
    stats: Option<Res<RunStats>>,
) {
    let root = fullscreen(&mut commands, PANEL_BG);
    commands.entity(root).insert(UpgradeRoot);
    let title = label(&mut commands, &assets, "Выбери усиление", 36.0, TEXT_GOLD);
    let row = commands
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Stretch,
            justify_content: JustifyContent::Center,
            ..default()
        })
        .id();
    let mut cards = vec![];
    for (i, &id) in offer.choices.iter().enumerate() {
        let def = &UPGRADES[id];
        let stacks = stats.as_ref().map(|s| s.upgrades[id]).unwrap_or(0);
        let card = commands
            .spawn((
                Button,
                Node {
                    width: Val::Px(230.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(Val::Px(14.0)),
                    margin: UiRect::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(BTN_BASE),
                BorderRadius::all(Val::Px(8.0)),
                UiAction::ChooseUpgrade(i as u8),
            ))
            .id();
        let ic = icon(&mut commands, &assets, def.icon, 40.0);
        let name = label(&mut commands, &assets, def.name, 19.0, TEXT_GOLD);
        let desc = label(&mut commands, &assets, def.desc, 15.0, TEXT_MAIN);
        let st = label(
            &mut commands,
            &assets,
            &format!(
                "Стаки: {}/{}",
                stacks,
                crate::game::progression::max_stacks(id)
            ),
            13.0,
            Color::srgb(0.7, 0.68, 0.62),
        );
        commands.entity(card).add_children(&[ic, name, desc, st]);
        cards.push(card);
    }
    commands.entity(row).add_children(&cards);
    commands.entity(root).add_children(&[title, row]);
}
