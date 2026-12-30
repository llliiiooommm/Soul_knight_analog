//! Mine cart mini-game: switch rails, shoot bats, grab coins for 40 seconds.

use crate::anim::FxTtl;
use crate::assets::GameAssets;
use crate::audio::SfxEvent;
use crate::game::heroes::HEROES;
use crate::save::{self, SaveData};
use crate::states::{GameState, MineRoot};
use crate::ui::{label, TEXT_GOLD};
use bevy::prelude::*;
use rand::Rng;

const LANES: [f32; 3] = [36.0, 0.0, -36.0];
const CART_X: f32 = -150.0;
const DURATION: f32 = 40.0;

#[derive(Resource, Default)]
pub struct MineRun {
    pub t: f32,
    pub lives: i32,
    pub coins: u32,
    pub lane: usize,
    pub spawn_t: f32,
    pub shot_t: f32,
    pub done: bool,
}

#[derive(Component, Clone, Copy, PartialEq)]
pub enum Mover {
    Rail,
    Rock,
    Bat,
    Coin,
    Bolt,
}

#[derive(Component)]
pub struct Cart(pub f32);

#[derive(Component)]
pub struct MineText;

fn cave_tile(assets: &GameAssets, name: &str) -> Sprite {
    Sprite {
        image: assets.cave.image.clone(),
        texture_atlas: Some(TextureAtlas {
            layout: assets.cave.layout.clone(),
            index: assets.cave.id(name),
        }),
        ..default()
    }
}

pub fn spawn_mine(mut commands: Commands, assets: Res<GameAssets>, save: Res<SaveData>) {
    commands.insert_resource(MineRun {
        lives: 3,
        lane: 1,
        ..default()
    });
    // a cave tunnel wide enough for any screen; everything scrolls
    for i in 0..50 {
        let x = -392.0 + i as f32 * 16.0;
        for j in 0..30 {
            let y = -232.0 + j as f32 * 16.0;
            let far = (y.abs() - 72.0).max(0.0) / 160.0;
            let shade = (1.0 - far).clamp(0.25, 1.0);
            let name = if y.abs() > 72.0 {
                "cave_wall_15"
            } else if (i * 7 + j * 3) % 11 == 0 {
                "cave_floor_1"
            } else {
                "cave_floor_0"
            };
            let mut sprite = cave_tile(&assets, name);
            sprite.color = Color::srgb(shade, shade, shade);
            commands.spawn((
                sprite,
                Transform::from_xyz(x, y, 0.5),
                Mover::Rail,
                MineRoot,
            ));
        }
        if i % 7 == 3 {
            for (y, name) in [(72.0, "crystal_glow_0"), (-72.0, "cave_mushrooms_0")] {
                commands.spawn((
                    cave_tile(&assets, name),
                    Transform::from_xyz(x, y, 1.2),
                    Mover::Rail,
                    MineRoot,
                ));
                let glow = crate::game::scenery::spawn_glow(
                    &mut commands,
                    &assets,
                    Vec2::new(x, y),
                    80.0,
                    [0.35, 0.65, 1.0],
                    0.2,
                    0.1,
                );
                commands.entity(glow).insert((Mover::Rail, MineRoot));
            }
        }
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
        MineRoot,
    ));
    for y in LANES {
        for i in 0..50 {
            commands.spawn((
                cave_tile(&assets, "rail_h"),
                Transform::from_xyz(-392.0 + i as f32 * 16.0, y - 8.0, 1.0),
                Mover::Rail,
                MineRoot,
            ));
        }
    }
    let hero = HEROES[save.meta.hero.min(HEROES.len() - 1)].char;
    if let Some(e) = crate::anim::spawn_character(
        &mut commands,
        &assets,
        hero,
        Vec2::new(CART_X, 6.0),
        6.0,
        1.0,
    ) {
        commands.entity(e).insert((Cart(8.0), MineRoot));
    }
    commands.spawn((
        cave_tile(&assets, "minecart"),
        Transform::from_xyz(CART_X, -2.0, 7.0).with_scale(Vec3::splat(1.3)),
        Cart(-2.0),
        MineRoot,
    ));
    let text = label(&mut commands, &assets, "", 18.0, TEXT_GOLD);
    commands.entity(text).insert(MineText);
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                padding: UiRect::all(Val::Px(16.0)),
                ..default()
            },
            MineRoot,
        ))
        .add_children(&[text]);
}

pub fn mine_update(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut run: ResMut<MineRun>,
    mut save: ResMut<SaveData>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut movers: Query<(Entity, &Mover, &mut Transform), Without<Cart>>,
    mut carts: Query<(&Cart, &mut Transform), Without<Mover>>,
    mut text: Query<&mut Text, With<MineText>>,
    mut next: ResMut<NextState<GameState>>,
    mut sfx: EventWriter<SfxEvent>,
) {
    if keys.just_pressed(KeyCode::Escape) || (run.done && keys.just_pressed(KeyCode::KeyE)) {
        next.set(GameState::Village);
        return;
    }
    let dt = time.delta_secs().min(0.05);
    if run.done {
        return;
    }
    run.t += dt;
    if (keys.just_pressed(KeyCode::KeyW) || keys.just_pressed(KeyCode::ArrowUp)) && run.lane > 0 {
        run.lane -= 1;
    }
    if (keys.just_pressed(KeyCode::KeyS) || keys.just_pressed(KeyCode::ArrowDown)) && run.lane < 2 {
        run.lane += 1;
    }
    let y = LANES[run.lane];
    for (cart, mut tf) in &mut carts {
        let target = y + cart.0;
        tf.translation.y += (target - tf.translation.y) * (18.0 * dt).min(1.0);
        // rattle
        tf.translation.x = CART_X + (run.t * 30.0).sin() * 0.6;
    }
    run.shot_t -= dt;
    if (mouse.pressed(MouseButton::Left) || keys.pressed(KeyCode::Space)) && run.shot_t <= 0.0 {
        run.shot_t = 0.3;
        if let Some(e) = crate::anim::spawn_effect(
            &mut commands,
            &assets,
            "arrow",
            "fly_right",
            Vec2::new(CART_X + 14.0, y),
            1.0,
            Color::WHITE,
        ) {
            commands
                .entity(e)
                .insert((Mover::Bolt, FxTtl(1.5), MineRoot));
        }
        sfx.write(SfxEvent::new("shoot_rifle"));
    }
    // things coming down the tracks, faster over time
    let speed = 130.0 + run.t * 2.5;
    run.spawn_t -= dt;
    if run.spawn_t <= 0.0 && run.t < DURATION - 2.0 {
        let mut rng = rand::thread_rng();
        run.spawn_t = rng.gen_range(0.35..0.75);
        let lane = LANES[rng.gen_range(0..3)];
        let pos = Vec2::new(410.0, lane);
        match rng.gen_range(0..10) {
            0..=3 => {
                let name = if rng.gen_bool(0.5) {
                    "stalagmite_0"
                } else {
                    "ore_iron"
                };
                commands.spawn((
                    cave_tile(&assets, name),
                    Transform::from_xyz(pos.x, pos.y, 5.0),
                    Mover::Rock,
                    MineRoot,
                ));
            }
            4..=6 => {
                if let Some(e) =
                    crate::anim::spawn_character(&mut commands, &assets, "bat", pos, 6.0, 1.0)
                {
                    commands.entity(e).insert((Mover::Bat, MineRoot));
                }
            }
            _ => {
                let (image, atlas) = assets.icon_atlas("coin_gold");
                commands.spawn((
                    Sprite {
                        image,
                        texture_atlas: Some(atlas),
                        ..default()
                    },
                    Transform::from_xyz(pos.x, pos.y, 5.0).with_scale(Vec3::splat(0.8)),
                    Mover::Coin,
                    MineRoot,
                ));
            }
        }
    }
    let mut bolts = vec![];
    let mut gone = vec![];
    for (e, m, mut tf) in &mut movers {
        match m {
            Mover::Rail => {
                tf.translation.x -= speed * dt;
                if tf.translation.x < -400.0 {
                    tf.translation.x += 800.0;
                }
                continue;
            }
            Mover::Bolt => {
                tf.translation.x += 420.0 * dt;
                bolts.push((e, tf.translation.truncate()));
                continue;
            }
            _ => tf.translation.x -= speed * dt,
        }
        let p = tf.translation.truncate();
        if (p - Vec2::new(CART_X, y)).length() < 13.0 {
            if *m == Mover::Coin {
                run.coins += 1;
                sfx.write(SfxEvent::new("coin"));
            } else {
                run.lives -= 1;
                sfx.write(SfxEvent::new("hurt"));
                crate::anim::spawn_effect(
                    &mut commands,
                    &assets,
                    "explosion_small",
                    "explode",
                    p,
                    1.2,
                    Color::WHITE,
                );
            }
            gone.push(e);
            commands.entity(e).despawn();
        } else if p.x < -420.0 {
            gone.push(e);
            commands.entity(e).despawn();
        }
    }
    for (e, m, tf) in &movers {
        if *m != Mover::Bat || gone.contains(&e) {
            continue;
        }
        let p = tf.translation.truncate();
        if let Some(i) = bolts.iter().position(|(_, b)| (*b - p).length() < 12.0) {
            let (bolt, _) = bolts.swap_remove(i);
            commands.entity(e).despawn();
            commands.entity(bolt).despawn();
            run.coins += 1;
            sfx.write(SfxEvent::new("enemy_die"));
            crate::anim::spawn_effect(
                &mut commands,
                &assets,
                "smoke_puff",
                "puff",
                p,
                1.0,
                Color::WHITE,
            );
        }
    }
    if run.lives <= 0 || run.t >= DURATION {
        run.done = true;
        save.meta.bank += run.coins;
        save.meta.minecart_coins += run.coins;
        save::persist(&save);
        sfx.write(SfxEvent::new("achievement"));
    }
    for mut t in &mut text {
        **t = if run.done {
            format!("Приехали! +{} монет в банк. E - в деревню", run.coins)
        } else {
            format!(
                "W/S - рельсы, ЛКМ - огонь · Жизни {} · Монеты {} · {:.0} с",
                run.lives,
                run.coins,
                (DURATION - run.t).max(0.0)
            )
        };
    }
}
