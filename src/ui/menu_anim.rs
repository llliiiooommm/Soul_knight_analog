//! Main menu animation systems: sprite frames, flickering light, embers, fog,
//! wandering creatures, logo glow and button hover effects.

use super::menu_fx::*;
use crate::states::GameState;
use bevy::prelude::*;
use rand::Rng;

pub struct MenuFxPlugin;

impl Plugin for MenuFxPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                animate_sprites,
                wander,
                shots,
                glows,
                embers,
                drift_fog,
                logo_pulse,
                animate_buttons,
            )
                .run_if(in_state(GameState::Menu)),
        );
    }
}

fn animate_sprites(time: Res<Time>, mut q: Query<(&mut MenuSprite, &mut ImageNode)>) {
    let dt = time.delta_secs();
    for (mut s, mut img) in &mut q {
        s.t += dt;
        if s.frames.is_empty() {
            continue;
        }
        let idx = s.frames[(s.t * s.fps) as usize % s.frames.len()];
        if let Some(atlas) = &mut img.texture_atlas {
            if atlas.index != idx {
                atlas.index = idx;
            }
        }
    }
}

fn wander(
    time: Res<Time>,
    mut q: Query<(&Wander, &mut Node, &Children)>,
    mut sprites: Query<&mut MenuSprite>,
) {
    let t = time.elapsed_secs();
    for (w, mut node, kids) in &mut q {
        let a = t * w.speed + w.phase;
        node.left = Val::Px(w.base.x + a.sin() * w.amp.x);
        node.top = Val::Px(w.base.y + (a * 2.0).sin() * w.amp.y);
        if w.left.is_empty() || w.right.is_empty() {
            continue;
        }
        let want = if a.cos() > 0.0 { &w.right } else { &w.left };
        for &k in kids {
            if let Ok(mut s) = sprites.get_mut(k) {
                if s.frames != *want {
                    s.frames = want.clone();
                }
            }
        }
    }
}

fn shots(time: Res<Time>, mut q: Query<(&Shot, &mut Node)>) {
    let t = time.elapsed_secs();
    for (s, mut n) in &mut q {
        let f = (t * s.speed + s.phase).fract();
        n.left = Val::Px(s.from.x + (s.to.x - s.from.x) * f);
        n.top = Val::Px(s.from.y + (s.to.y - s.from.y) * f);
    }
}

fn glows(time: Res<Time>, mut q: Query<(&Glow, &mut BackgroundColor, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (g, mut bg, mut tf) in &mut q {
        let n = noise(t, g.seed);
        bg.0 = Color::srgba(
            g.rgb[0],
            g.rgb[1],
            g.rgb[2],
            (g.alpha * (1.0 + g.amp * n)).clamp(0.0, 1.0),
        );
        tf.scale = Vec3::splat(1.0 + 0.03 * n);
    }
}

fn embers(time: Res<Time>, mut q: Query<(&mut Ember, &mut Node, &mut BackgroundColor)>) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    let mut rng = rand::thread_rng();
    for (mut e, mut n, mut bg) in &mut q {
        e.y -= e.vy * dt;
        if e.y < -0.04 {
            e.y = 1.04;
            e.x = rng.gen_range(0.0..1.0);
        }
        n.left = Val::Percent(e.x * 100.0 + (t * e.freq + e.phase).sin() * e.sway);
        n.top = Val::Percent(e.y * 100.0);
        let y = e.y.clamp(0.0, 1.0);
        let fade = (y * (1.0 - y) * 4.0).clamp(0.0, 1.0);
        let tw = 0.7 + 0.3 * (t * e.flick + e.phase).sin();
        bg.0 = Color::srgba(e.rgb[0], e.rgb[1], e.rgb[2], e.alpha * fade * tw);
    }
}

fn drift_fog(time: Res<Time>, mut q: Query<(&mut Drift, &mut Node)>) {
    let dt = time.delta_secs();
    for (mut d, mut n) in &mut q {
        d.x += d.speed * dt;
        if d.x > 100.0 {
            d.x = -70.0;
        }
        n.left = Val::Percent(d.x);
    }
}

fn logo_pulse(time: Res<Time>, mut q: Query<(&LogoPulse, &mut TextColor)>) {
    let t = time.elapsed_secs();
    for (l, mut c) in &mut q {
        let k = (0.5 + 0.5 * noise(t * 0.5, l.seed)).clamp(0.0, 1.0) * 0.6;
        c.0 = lerp3(l.base, l.hot, k);
    }
}

fn animate_buttons(
    time: Res<Time>,
    mut btns: Query<(&Interaction, &mut MenuBtn, &mut Node, &Children)>,
    mut markers: Query<&mut Visibility, With<BtnMarker>>,
    mut labels: Query<&mut TextColor, With<BtnLabel>>,
) {
    let dt = time.delta_secs();
    for (i, mut b, mut node, kids) in &mut btns {
        let target = if *i == Interaction::None { 0.0 } else { 1.0 };
        b.t += (target - b.t) * (1.0 - (-18.0 * dt).exp());
        node.left = Val::Px(b.t * b.slide);
        node.top = Val::Px(if *i == Interaction::Pressed { 2.0 } else { 0.0 });
        let color = lerp3(b.base, b.hot, b.t);
        let show = if b.t > 0.08 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        for &c in kids {
            if let Ok(mut v) = markers.get_mut(c) {
                *v = show;
            }
            if let Ok(mut tc) = labels.get_mut(c) {
                tc.0 = color;
            }
        }
    }
}
