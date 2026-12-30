//! The walkable village hub between runs.

use crate::anim::AnimState;
use crate::assets::GameAssets;
use crate::audio::SfxEvent;
use crate::config::*;
use crate::game::enemies::set_dir_anim;
use crate::game::floor::TileAnim;
use crate::game::heroes::HEROES;
use crate::quests::{QUESTS, SKINS};
use crate::run::{RunMode, RunRequest};
use crate::save::{self, SaveData};
use crate::states::{GameState, VillageRoot};
use crate::ui::{label, Hub, TEXT_GOLD, TEXT_MAIN};
use bevy::prelude::*;

#[derive(Component, Clone, Copy, PartialEq)]
pub enum Spot {
    Shop,
    Quests,
    Bestiary,
    History,
    Portal,
    Daily,
    Mine,
}

#[derive(Component)]
pub struct VillageHero;
#[derive(Component)]
pub struct VillageHint;

pub const DIFFICULTIES: [&str; 3] = ["Обычная", "Сложная", "Кошмар"];

/// tile coordinates of the 28x16 village picture to world space
fn at(x: f32, y: f32) -> Vec2 {
    Vec2::new((x - 14.0) * 16.0 + 8.0, (8.0 - y) * 16.0 - 8.0)
}

/// solid areas as (x0, y0, x1, y1) in tile edges
const SOLID: [(f32, f32, f32, f32); 8] = [
    (1.7, 1.3, 7.3, 4.9),
    (20.7, 1.3, 26.3, 4.9),
    (7.0, 5.0, 9.0, 6.8),
    (18.1, 6.1, 18.9, 6.9),
    (6.1, 6.1, 6.9, 6.9),
    (9.1, 6.1, 9.9, 6.9),
    (16.1, 4.1, 16.9, 4.9),
    (25.1, 11.1, 25.9, 11.9),
];

fn blocked(p: Vec2) -> bool {
    let tx = (p.x + 224.0) / 16.0;
    let ty = (128.0 - p.y) / 16.0;
    tx < 1.0
        || tx > 27.0
        || ty < 1.2
        || ty > 14.0
        || SOLID
            .iter()
            .any(|&(x0, y0, x1, y1)| tx > x0 && tx < x1 && ty > y0 && ty < y1)
}

fn name_tag(commands: &mut Commands, assets: &GameAssets, pos: Vec2, text: &str) {
    commands.spawn((
        Text2d::new(text.to_string()),
        TextFont {
            font: assets.font.clone(),
            font_size: 24.0,
            ..default()
        },
        TextColor(TEXT_GOLD),
        Transform::from_xyz(pos.x, pos.y + 13.0, Z_FX).with_scale(Vec3::splat(0.2)),
        VillageRoot,
    ));
}

fn person(commands: &mut Commands, assets: &GameAssets, name: &str, pos: Vec2) -> Option<Entity> {
    let e = crate::anim::spawn_character(commands, assets, name, pos, Z_ENEMY, 1.0)?;
    commands.entity(e).insert(VillageRoot);
    Some(e)
}

pub fn spawn_village(
    mut commands: Commands,
    assets: Res<GameAssets>,
    server: Res<AssetServer>,
    save: Res<SaveData>,
    mut hub: ResMut<Hub>,
) {
    commands.spawn((
        Sprite::from_image(server.load("game/village.png")),
        Transform::from_xyz(0.0, 0.0, 0.0),
        VillageRoot,
    ));
    // lamp posts, house windows and the portal glow
    let lights = [
        (11.0, 7.0, 96.0, [1.0, 0.75, 0.35], 0.24, 0.12),
        (16.0, 7.0, 96.0, [1.0, 0.75, 0.35], 0.24, 0.12),
        (11.0, 10.0, 96.0, [1.0, 0.75, 0.35], 0.24, 0.12),
        (16.0, 10.0, 96.0, [1.0, 0.75, 0.35], 0.24, 0.12),
        (3.0, 4.0, 44.0, [1.0, 0.7, 0.3], 0.16, 0.05),
        (5.0, 4.0, 44.0, [1.0, 0.7, 0.3], 0.16, 0.05),
        (22.0, 4.0, 44.0, [0.6, 0.8, 1.0], 0.16, 0.05),
        (24.0, 4.0, 44.0, [0.6, 0.8, 1.0], 0.16, 0.05),
        (13.5, 2.5, 120.0, [0.7, 0.4, 1.0], 0.32, 0.2),
        (7.5, 5.5, 70.0, [1.0, 0.55, 0.3], 0.18, 0.1),
    ];
    for (x, y, size, rgb, alpha, flicker) in lights {
        let glow = crate::game::scenery::spawn_glow(
            &mut commands,
            &assets,
            at(x, y),
            size,
            rgb,
            alpha,
            flicker,
        );
        commands.entity(glow).insert(VillageRoot);
    }
    commands.spawn((
        ImageNode::new(assets.vignette.clone()),
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        GlobalZIndex(-1),
        VillageRoot,
    ));
    // animated portal
    for (name, x, y) in [
        ("portal_00", 13.0, 2.0),
        ("portal_01", 14.0, 2.0),
        ("portal_10", 13.0, 3.0),
        ("portal_11", 14.0, 3.0),
    ] {
        let p = at(x, y);
        let frames = vec![
            assets.dungeon.id(name),
            assets.dungeon.id(&format!("{name}_f1")),
            assets.dungeon.id(&format!("{name}_f2")),
        ];
        commands.spawn((
            Sprite {
                image: assets.dungeon.image.clone(),
                texture_atlas: Some(TextureAtlas {
                    layout: assets.dungeon.layout.clone(),
                    index: frames[0],
                }),
                ..default()
            },
            Transform::from_xyz(p.x, p.y, Z_DECAL),
            TileAnim {
                frames,
                fps: 7.0,
                t: 0.0,
            },
            VillageRoot,
        ));
    }
    let folk = [
        ("merchant", at(8.0, 7.4), "Торговец", Spot::Shop),
        ("elder", at(19.2, 7.4), "Старейшина", Spot::Quests),
        ("guard", at(11.8, 4.2), "Бестиарий", Spot::Bestiary),
    ];
    for (who, pos, tag, spot) in folk {
        if let Some(e) = person(&mut commands, &assets, who, pos) {
            commands.entity(e).insert(spot);
            name_tag(&mut commands, &assets, pos, tag);
        }
    }
    // silent spots: doors, signpost, portal and the mine
    let spots = [
        (at(4.0, 5.4), "Летопись", Spot::History),
        (at(13.5, 3.6), "Портал", Spot::Portal),
        (at(16.0, 5.4), "Забег дня", Spot::Daily),
        (at(3.0, 12.0), "Шахта", Spot::Mine),
    ];
    for (pos, tag, spot) in spots {
        commands.spawn((Transform::from_xyz(pos.x, pos.y, 0.0), spot, VillageRoot));
        name_tag(&mut commands, &assets, pos, tag);
    }
    // freed prisoners live here now
    let homes = [
        (10.0, 10.5),
        (17.0, 10.5),
        (7.0, 10.5),
        (20.0, 7.8),
        (11.0, 7.0),
        (16.0, 12.0),
    ];
    for (i, &(x, y)) in homes
        .iter()
        .take(save.meta.rescued.min(6) as usize)
        .enumerate()
    {
        let who = [
            "villager", "villager", "guard", "villager", "archer", "villager",
        ][i];
        person(&mut commands, &assets, who, at(x, y));
    }
    // the chosen hero: restore the saved spot when returning from a
    // sub-screen, otherwise use the village start position
    let hero = HEROES[save.meta.hero.min(HEROES.len() - 1)].char;
    let hero_pos = hub.village_pos.unwrap_or_else(|| at(13.5, 9.0));
    // this entry has consumed the remembered spot
    hub.from_village = false;
    hub.village_pos = None;
    if let Some(e) = person(&mut commands, &assets, hero, hero_pos) {
        let tint = SKINS[save.meta.skin.min(SKINS.len() - 1)].1;
        commands.entity(e).insert(VillageHero);
        commands
            .entity(e)
            .entry::<Sprite>()
            .and_modify(move |mut s| s.color = Color::srgb(tint[0], tint[1], tint[2]));
    }

    let ready = QUESTS
        .iter()
        .enumerate()
        .filter(|(i, q)| {
            !save.meta.quests_claimed.contains(i)
                && crate::quests::progress(*i, &save.meta) >= q.target
        })
        .count();
    let quests = if ready > 0 {
        format!(" · у старейшины наград: {ready}")
    } else {
        String::new()
    };
    let top = label(
        &mut commands,
        &assets,
        &format!("Банк: {}{quests}", save.meta.bank),
        16.0,
        TEXT_GOLD,
    );
    let hint = label(
        &mut commands,
        &assets,
        "WASD - ходить, E - действие, Esc - меню",
        16.0,
        TEXT_MAIN,
    );
    commands.entity(hint).insert(VillageHint);
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(14.0)),
                ..default()
            },
            VillageRoot,
        ))
        .add_children(&[top, hint]);
}

pub fn village_update(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut save: ResMut<SaveData>,
    mut hub: ResMut<Hub>,
    mut request: ResMut<RunRequest>,
    mut next: ResMut<NextState<GameState>>,
    mut hero: Query<(&mut Transform, &mut AnimState), With<VillageHero>>,
    spots: Query<(&Spot, &Transform), Without<VillageHero>>,
    mut hint: Query<&mut Text, With<VillageHint>>,
    mut sfx: EventWriter<SfxEvent>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        next.set(GameState::Menu);
        return;
    }
    let Ok((mut tf, mut st)) = hero.single_mut() else {
        return;
    };
    let mut dir = Vec2::ZERO;
    for (a, b, d) in [
        (KeyCode::KeyW, KeyCode::ArrowUp, Vec2::Y),
        (KeyCode::KeyS, KeyCode::ArrowDown, Vec2::NEG_Y),
        (KeyCode::KeyA, KeyCode::ArrowLeft, Vec2::NEG_X),
        (KeyCode::KeyD, KeyCode::ArrowRight, Vec2::X),
    ] {
        if keys.pressed(a) || keys.pressed(b) {
            dir += d;
        }
    }
    let dir = dir.normalize_or_zero();
    let pos = tf.translation.truncate();
    let step = dir * 85.0 * time.delta_secs().min(0.05);
    let mut new = pos;
    if !blocked(new + Vec2::new(step.x, -6.0)) {
        new.x += step.x;
    }
    if !blocked(new + Vec2::new(0.0, step.y - 6.0)) {
        new.y += step.y;
    }
    tf.translation.x = new.x;
    tf.translation.y = new.y;
    let hero_char = HEROES[save.meta.hero.min(HEROES.len() - 1)].char;
    let facing = if dir == Vec2::ZERO { Vec2::NEG_Y } else { dir };
    set_dir_anim(&mut st, hero_char, dir != Vec2::ZERO, facing);

    let near = spots
        .iter()
        .map(|(s, t)| (*s, (t.translation.truncate() - new).length()))
        .filter(|(_, d)| *d < 24.0)
        .min_by(|a, b| a.1.total_cmp(&b.1));
    let diff = (save.meta.difficulty as usize).min(2);
    let text = match near.map(|n| n.0) {
        Some(Spot::Shop) => "E - Лавка: герои, питомцы, оружие".to_string(),
        Some(Spot::Quests) => "E - задания и скины".to_string(),
        Some(Spot::Bestiary) => "E - бестиарий".to_string(),
        Some(Spot::History) => "E - история забегов".to_string(),
        Some(Spot::Portal) if save.meta.wins > 0 => {
            format!("E - в подземелье · Q - сложность: {}", DIFFICULTIES[diff])
        }
        Some(Spot::Portal) => "E - в подземелье".to_string(),
        Some(Spot::Daily) => "E - забег дня: одна карта на всех".to_string(),
        Some(Spot::Mine) => "E - прокатиться на вагонетке".to_string(),
        None => "WASD - ходить, E - действие, Esc - меню".to_string(),
    };
    for mut t in &mut hint {
        if **t != text {
            **t = text.clone();
        }
    }
    if near.map(|n| n.0) == Some(Spot::Portal)
        && save.meta.wins > 0
        && keys.just_pressed(KeyCode::KeyQ)
    {
        save.meta.difficulty = (save.meta.difficulty + 1) % 3;
        save::persist(&save);
        sfx.write(SfxEvent::new("click"));
    }
    if !keys.just_pressed(KeyCode::KeyE) {
        return;
    }
    let Some((spot, _)) = near else {
        return;
    };
    hub.from_village = true;
    // remember where the hero stood so every sub-screen returns him there
    hub.village_pos = Some(new);
    sfx.write(SfxEvent::new("click"));
    match spot {
        Spot::Shop => next.set(GameState::Shop),
        Spot::Quests => next.set(GameState::Quests),
        Spot::Bestiary => next.set(GameState::Bestiary),
        Spot::History => next.set(GameState::History),
        Spot::Portal => {
            request.pending = Some(RunMode::New(None));
            next.set(GameState::Playing);
        }
        Spot::Daily => {
            request.pending = Some(RunMode::Daily);
            next.set(GameState::Playing);
        }
        Spot::Mine => next.set(GameState::Minecart),
    }
}

/// fixed, centred camera for the village and the mine cart
pub fn hub_camera(
    windows: Query<&Window>,
    mut cams: Query<(&mut Transform, &mut Projection), With<Camera2d>>,
) {
    let Ok(w) = windows.single() else {
        return;
    };
    let zoom = (w.width() / 460.0).min(w.height() / 290.0).floor().max(1.0);
    for (mut tf, mut proj) in &mut cams {
        tf.translation.x = 0.0;
        tf.translation.y = 0.0;
        if let Projection::Orthographic(o) = &mut *proj {
            o.scale = 1.0 / zoom;
        }
    }
}
