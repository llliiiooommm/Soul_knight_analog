//! The Lavka: permanent upgrades, heroes, pets and a one-run weapon,
//! all bought with banked coins.

use crate::assets::GameAssets;
use crate::game::heroes::{HEROES, PETS, SHOP_WEAPONS};
use crate::game::progression::{perm_cost, PERMS};
use crate::game::weapons::WEAPONS;
use crate::save::{self, SaveData};
use crate::states::ShopRoot;
use crate::ui::scale::PortraitAnim;
use crate::ui::*;
use bevy::prelude::*;

#[derive(Resource, Default)]
pub struct ShopUi {
    pub tab: u8,
    /// set after a click: the screen is rebuilt on the next frame
    pub dirty: bool,
}

const TABS: [&str; 4] = ["Усиления", "Герои", "Питомцы", "Оружие"];

pub fn spawn_shop(
    mut commands: Commands,
    assets: Res<GameAssets>,
    save: Res<SaveData>,
    mut shop: ResMut<ShopUi>,
) {
    shop.dirty = false;
    build(&mut commands, &assets, &save, shop.tab);
}

pub fn update_shop(
    mut commands: Commands,
    assets: Res<GameAssets>,
    save: Res<SaveData>,
    mut shop: ResMut<ShopUi>,
    roots: Query<Entity, With<ShopRoot>>,
) {
    if !shop.dirty {
        return;
    }
    shop.dirty = false;
    for e in &roots {
        commands.entity(e).despawn();
    }
    build(&mut commands, &assets, &save, shop.tab);
}

pub fn buy(save: &mut SaveData, tab: u8, i: usize) {
    let meta = &mut save.meta;
    match tab {
        0 => {
            if let Some(def) = PERMS.get(i) {
                let level = meta.perm[i];
                let cost = perm_cost(i, level);
                if level < def.max && meta.bank >= cost {
                    meta.bank -= cost;
                    meta.perm[i] += 1;
                }
            }
        }
        1 => {
            if let Some(def) = HEROES.get(i) {
                if i == 0 || meta.heroes_owned.contains(&i) {
                    meta.hero = i;
                } else if meta.bank >= def.cost {
                    meta.bank -= def.cost;
                    meta.heroes_owned.push(i);
                    meta.hero = i;
                }
            }
        }
        2 => {
            if let Some(def) = PETS.get(i) {
                if meta.pets_owned.contains(&i) {
                    meta.pet = if meta.pet == Some(i) { None } else { Some(i) };
                } else if def.cost > 0 && meta.bank >= def.cost {
                    meta.bank -= def.cost;
                    meta.pets_owned.push(i);
                    meta.pet = Some(i);
                }
            }
        }
        _ => {
            if let Some(&(weapon, cost)) = SHOP_WEAPONS.get(i) {
                let price_of = |w: usize| {
                    SHOP_WEAPONS
                        .iter()
                        .find(|(id, _)| *id == w)
                        .map_or(0, |(_, c)| *c)
                };
                if meta.next_weapon == Some(weapon) {
                    // changed your mind before the run: full refund
                    meta.bank += cost;
                    meta.next_weapon = None;
                } else {
                    let refund = meta.next_weapon.map_or(0, price_of);
                    if meta.bank + refund >= cost {
                        meta.bank = meta.bank + refund - cost;
                        meta.next_weapon = Some(weapon);
                    }
                }
            }
        }
    }
    save::persist(save);
}

pub fn picture(commands: &mut Commands, image: ImageNode, width: f32, height: f32) -> Entity {
    commands
        .spawn((
            image,
            Node {
                width: Val::Px(width),
                height: Val::Px(height),
                margin: UiRect::all(Val::Px(4.0)),
                ..default()
            },
        ))
        .id()
}

pub fn portrait(commands: &mut Commands, assets: &GameAssets, name: &str) -> Entity {
    let c = &assets.chars[name];
    // a walk cycle brings the cards to life
    let cycle = c
        .anims
        .get("walk_down")
        .or_else(|| c.anims.get("move"))
        .or_else(|| c.anims.get("move_right"))
        .or_else(|| c.anims.get("idle"));
    let frames = cycle.map(|a| a.indices.clone()).unwrap_or_default();
    let fps = cycle.map_or(1.0, |a| a.fps);
    let index = frames.first().copied().unwrap_or(0);
    let image = ImageNode {
        image: c.image.clone(),
        texture_atlas: Some(TextureAtlas {
            layout: c.layout.clone(),
            index,
        }),
        ..default()
    };
    let e = picture(commands, image, 64.0, 64.0);
    commands.entity(e).insert(PortraitAnim {
        frames,
        fps,
        t: 0.0,
    });
    e
}

#[allow(clippy::too_many_arguments)]
fn card(
    commands: &mut Commands,
    assets: &GameAssets,
    image: Entity,
    name: &str,
    desc: &str,
    status: &str,
    action_label: &str,
    action: UiAction,
) -> Entity {
    let name = label(commands, assets, name, 16.0, TEXT_GOLD);
    crate::ui::screen::centered(commands, name);
    let desc = label(commands, assets, desc, 12.0, Color::srgb(0.72, 0.7, 0.66));
    crate::ui::screen::centered(commands, desc);
    let status = label(commands, assets, status, 14.0, TEXT_MAIN);
    let buy = button(commands, assets, action_label, action, 170.0);
    let r = ui_panel(
        commands,
        assets,
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            flex_basis: Val::Px(0.0),
            min_width: Val::Px(0.0),
            flex_grow: 1.0,
            min_height: Val::Px(270.0),
            padding: UiRect::all(Val::Px(20.0)),
            ..default()
        },
        true,
    );
    commands
        .entity(r)
        .add_children(&[image, name, desc, status, buy]);
    r
}

fn build(commands: &mut Commands, assets: &GameAssets, save: &SaveData, tab: u8) {
    let meta = &save.meta;
    let root = crate::ui::screen::root(commands, ShopRoot, "ЛАВКА", UiAction::BackMenu, assets);
    let body = crate::ui::screen::panel(commands, assets, 1120.0);

    let tabs: Vec<Entity> = TABS
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let text = if i == tab as usize {
                format!("> {name} <")
            } else {
                name.to_string()
            };
            button_sized(
                commands,
                assets,
                &text,
                UiAction::ShopTab(i as u8),
                200.0,
                40.0,
                14.0,
            )
        })
        .collect();
    let tab_row = commands.spawn(Node::default()).add_children(&tabs).id();
    let coin = ui_icon(commands, assets, "coin.png", 32.0);
    let bank = label(
        commands,
        assets,
        &format!("Банк: {}", meta.bank),
        20.0,
        TEXT_GOLD,
    );
    let wallet = commands
        .spawn(Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(8.0),
            ..default()
        })
        .add_children(&[coin, bank])
        .id();

    let mut cards = vec![];
    match tab {
        0 => {
            for (i, def) in PERMS.iter().enumerate() {
                let img = icon(commands, assets, def.icon, 64.0);
                let level = meta.perm[i];
                let status = if level >= def.max {
                    format!("ур. {level} — максимум")
                } else {
                    format!("ур. {level} · {} мон.", perm_cost(i, level))
                };
                cards.push(card(
                    commands,
                    assets,
                    img,
                    def.name,
                    def.desc,
                    &status,
                    "Купить",
                    UiAction::ShopBuy(i as u8),
                ));
            }
        }
        1 => {
            for (i, def) in HEROES.iter().enumerate() {
                let img = portrait(commands, assets, def.char);
                let owned = i == 0 || meta.heroes_owned.contains(&i);
                let (status, action) = if meta.hero == i {
                    ("в отряде".to_string(), "Выбран")
                } else if owned {
                    ("куплен".to_string(), "Выбрать")
                } else {
                    (format!("{} мон.", def.cost), "Купить")
                };
                cards.push(card(
                    commands,
                    assets,
                    img,
                    def.name,
                    def.desc,
                    &status,
                    action,
                    UiAction::ShopBuy(i as u8),
                ));
            }
        }
        2 => {
            for (i, def) in PETS.iter().enumerate() {
                let img = portrait(commands, assets, def.char);
                let (status, action) = if meta.pet == Some(i) {
                    ("с тобой".to_string(), "Убрать")
                } else if meta.pets_owned.contains(&i) {
                    ("куплен".to_string(), "Выбрать")
                } else if def.cost == 0 {
                    ("награда старейшины".to_string(), "Закрыто")
                } else {
                    (format!("{} мон.", def.cost), "Купить")
                };
                cards.push(card(
                    commands,
                    assets,
                    img,
                    def.name,
                    def.desc,
                    &status,
                    action,
                    UiAction::ShopBuy(i as u8),
                ));
            }
        }
        _ => {
            for (i, &(w, cost)) in SHOP_WEAPONS.iter().enumerate() {
                let def = &WEAPONS[w];
                let sprite = crate::game::player::gun_sprite(assets, w);
                let image = ImageNode {
                    image: sprite.image,
                    texture_atlas: sprite.texture_atlas,
                    ..default()
                };
                let img = picture(commands, image, 80.0, 50.0);
                let desc = format!("Урон {:.0} · {:.1}/с", def.damage, def.fire_rate);
                let (status, action) = if meta.next_weapon == Some(w) {
                    ("ждёт забега".to_string(), "Вернуть")
                } else if meta.next_weapon.is_some() {
                    (format!("{cost} мон."), "Заменить")
                } else {
                    (format!("{cost} мон."), "Купить")
                };
                cards.push(card(
                    commands,
                    assets,
                    img,
                    def.name,
                    &desc,
                    &status,
                    action,
                    UiAction::ShopBuy(i as u8),
                ));
            }
        }
    }
    let cards_row = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Stretch,
            column_gap: Val::Px(14.0),
            ..default()
        })
        .add_children(&cards)
        .id();
    commands
        .entity(body)
        .add_children(&[tab_row, wallet, cards_row]);
    if tab == 3 {
        let note = label(
            commands,
            assets,
            "На следующую новую игру. До старта можно менять: монеты вернутся",
            12.0,
            TEXT_MAIN,
        );
        commands.entity(body).add_child(note);
    }
    let foot = crate::ui::screen::footer(commands, assets);
    commands.entity(root).add_children(&[body, foot]);
}
