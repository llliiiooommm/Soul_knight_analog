//! Game feel: damage numbers, hit-stop, combos, stun stars, footsteps,
//! splashes and the first-floor tutorial signs.

use crate::anim::FxTtl;
use crate::assets::GameAssets;
use crate::audio::SfxEvent;
use crate::config::*;
use crate::game::player::Player;
use crate::game::progression::RunStats;
use crate::game::projectiles::HitEnemyEvent;
use crate::game::{BossDiedEvent, EnemyDiedEvent};
use crate::states::{FloorEntity, RunEntity};
use crate::ui::TEXT_GOLD;
use bevy::prelude::*;

#[derive(Component)]
pub struct Popup {
    pub t: f32,
}

#[derive(Component)]
pub struct Water;

pub fn spawn_popup(
    commands: &mut Commands,
    assets: &GameAssets,
    pos: Vec2,
    text: &str,
    color: Color,
) {
    commands.spawn((
        Text2d::new(text.to_string()),
        TextFont {
            font: assets.font.clone(),
            font_size: 24.0,
            ..default()
        },
        TextColor(color),
        Transform::from_xyz(pos.x, pos.y, Z_FX + 0.5).with_scale(Vec3::splat(0.25)),
        Popup { t: 0.0 },
        FxTtl(0.9),
        RunEntity,
        FloorEntity,
    ));
}

pub fn popups(time: Res<Time>, mut q: Query<(&mut Popup, &mut Transform)>) {
    let dt = time.delta_secs();
    for (mut p, mut tf) in &mut q {
        p.t += dt;
        tf.translation.y += 22.0 * dt;
        // pop in big, then settle
        let s = if p.t < 0.1 { 0.34 } else { 0.25 };
        tf.scale = Vec3::splat(s);
    }
}

pub fn damage_numbers(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut hits: EventReader<HitEnemyEvent>,
    targets: Query<&Transform>,
    mut count: Local<u32>,
) {
    for h in hits.read() {
        let Ok(tf) = targets.get(h.target) else {
            continue;
        };
        *count = count.wrapping_add(1);
        let jitter = ((*count % 5) as f32 - 2.0) * 4.0;
        let pos = tf.translation.truncate() + Vec2::new(jitter, 9.0);
        let heavy = h.damage >= 16.0 || h.knockback >= 150.0;
        let color = if heavy { TEXT_GOLD } else { Color::WHITE };
        spawn_popup(
            &mut commands,
            &assets,
            pos,
            &format!("{:.0}", h.damage.max(1.0)),
            color,
        );
        if heavy {
            crate::anim::spawn_effect(
                &mut commands,
                &assets,
                "status_stun",
                "loop",
                pos,
                1.0,
                Color::WHITE,
            );
        }
    }
}

#[derive(Default)]
pub struct Combo {
    stop: f32,
    chain: u32,
    window: f32,
}

/// short freeze-frame on kills (long slow-motion on bosses) plus kill combos
pub fn hit_stop(
    real: Res<Time<Real>>,
    mut time: ResMut<Time<Virtual>>,
    mut died: EventReader<EnemyDiedEvent>,
    mut boss_died: EventReader<BossDiedEvent>,
    mut stats: ResMut<RunStats>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut combo: Local<Combo>,
) {
    let dt = real.delta_secs().min(0.05);
    combo.stop -= dt;
    combo.window -= dt;
    if combo.window <= 0.0 {
        combo.chain = 0;
    }
    for ev in died.read() {
        combo.stop = combo.stop.max(0.05);
        combo.chain += 1;
        combo.window = 2.5;
        crate::anim::spawn_effect(
            &mut commands,
            &assets,
            "coin_glint",
            "loop",
            ev.pos,
            1.4,
            Color::WHITE,
        );
        if combo.chain >= 3 {
            let text = format!("КОМБО x{}", combo.chain);
            spawn_popup(
                &mut commands,
                &assets,
                ev.pos + Vec2::new(0.0, 22.0),
                &text,
                Color::srgb(1.0, 0.55, 0.2),
            );
            if combo.chain.is_multiple_of(5) {
                stats.coins += 3;
            }
        }
    }
    for _ in boss_died.read() {
        combo.stop = 0.45;
    }
    time.set_relative_speed(if combo.stop > 0.0 { 0.15 } else { 1.0 });
}

pub fn reset_speed(mut time: ResMut<Time<Virtual>>) {
    time.set_relative_speed(1.0);
}

/// footstep sounds and dust; splashes when wading
pub fn footsteps(
    time: Res<Time>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    player_q: Query<&Transform, With<Player>>,
    water: Query<&Transform, With<Water>>,
    mut sfx: EventWriter<SfxEvent>,
    mut state: Local<(Vec2, f32)>,
) {
    let Ok(tf) = player_q.single() else {
        return;
    };
    let pos = tf.translation.truncate();
    let moved = (pos - state.0).length();
    state.0 = pos;
    state.1 -= time.delta_secs();
    if moved < 0.3 || state.1 > 0.0 {
        return;
    }
    state.1 = 0.28;
    let wet = water
        .iter()
        .any(|w| (w.translation.truncate() - pos).length() < 11.0);
    let (fx, anim) = if wet {
        ("water_splash", "splash")
    } else {
        ("dust_step", "puff")
    };
    crate::anim::spawn_effect(
        &mut commands,
        &assets,
        fx,
        anim,
        pos + Vec2::new(0.0, -6.0),
        1.0,
        Color::WHITE,
    );
    let mut step = SfxEvent::new("step");
    step.vol = 0.3;
    sfx.write(step);
}

/// signs around the hero on the very first floor
pub fn spawn_tutorial(commands: &mut Commands, assets: &GameAssets, center: Vec2) {
    let signs = [
        ("WASD - ходить\nSpace - рывок", -92.0, 42.0),
        ("ЛКМ - стрелять\nQ - сменить оружие", 92.0, 42.0),
        ("ПКМ - способность\nгероя", -92.0, -44.0),
        ("E - действие\nЗачищай комнаты!", 92.0, -44.0),
    ];
    for (text, dx, dy) in signs {
        commands.spawn((
            Text2d::new(text.to_string()),
            TextFont {
                font: assets.font.clone(),
                font_size: 24.0,
                ..default()
            },
            TextColor(Color::srgba(1.0, 0.95, 0.75, 0.85)),
            TextLayout::new_with_justify(JustifyText::Center),
            Transform::from_xyz(center.x + dx, center.y + dy, Z_FX).with_scale(Vec3::splat(0.22)),
            RunEntity,
            FloorEntity,
        ));
    }
}
