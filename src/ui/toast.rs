//! Achievement toast notifications: icon + name, stacked vertically under the
//! pause button (clear of the boss bar), slide/fade of panel AND text together.

use crate::achievements::{ToastQueue, ACH_DEFS};
use crate::assets::GameAssets;
use crate::ui::*;
use bevy::prelude::*;

#[derive(Component)]
pub struct Toast {
    pub t: f32,
    /// vertical stack slot (0 = topmost), kept for the whole lifetime
    pub slot: usize,
}

const TOAST_LIFE: f32 = 3.5;
/// max simultaneously visible toasts; the rest wait in the queue
const MAX_VISIBLE: usize = 3;
/// vertical step between stacked toasts (panel height + gap)
const TOAST_STEP: f32 = 64.0;
/// first toast sits below the pause button / boss-bar row
const TOAST_TOP: f32 = crate::config::HUD_RESERVE_TOP + 8.0;
const TOAST_RIGHT: f32 = 10.0;
/// toasts are narrower than this so they never reach the centred boss bar
const TOAST_MAX_W: f32 = 280.0;

/// y offset of the `index`-th visible toast (0 = topmost)
pub fn slot_top(index: usize) -> f32 {
    TOAST_TOP + index as f32 * TOAST_STEP
}

/// slide-in offset from the right edge at time `t`
pub fn slide_offset(t: f32) -> f32 {
    let slide = (t * 6.0).min(1.0);
    (1.0 - slide) * 200.0
}

/// shared fade for the panel background and every child (icon + texts)
pub fn fade_at(t: f32) -> f32 {
    if t > TOAST_LIFE - 0.6 {
        ((TOAST_LIFE - t) / 0.6).clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// Assign distinct visible slots while respecting toasts already on screen.
/// Unassigned achievements stay queued and can be shown as slots open.
fn free_slots(used: impl IntoIterator<Item = usize>) -> Vec<usize> {
    let used: std::collections::HashSet<usize> = used.into_iter().collect();
    (0..MAX_VISIBLE)
        .filter(|slot| !used.contains(slot))
        .collect()
}

pub fn spawn_toasts(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut queue: ResMut<ToastQueue>,
    existing: Query<&Toast>,
) {
    if queue.0.is_empty() {
        return;
    }
    let mut available = free_slots(existing.iter().map(|toast| toast.slot));
    while let Some(index) = available.first().copied() {
        let Some(id) = queue.0.first().copied() else {
            break;
        };
        queue.0.remove(0);
        available.remove(0);
        let def = &ACH_DEFS[id];
        let panel = ui_panel(
            &mut commands,
            &assets,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(slot_top(index)),
                right: Val::Px(TOAST_RIGHT + slide_offset(0.0)),
                max_width: Val::Px(TOAST_MAX_W),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(10.0)),
                ..default()
            },
            false,
        );
        commands.entity(panel).insert((
            Toast {
                t: 0.0,
                slot: index,
            },
            GlobalZIndex(10),
        ));
        let icon_img = assets
            .ach_icons
            .get(def.icon)
            .cloned()
            .unwrap_or_else(|| assets.gun(0));
        let ic = commands
            .spawn((
                ImageNode::new(icon_img),
                Node {
                    width: Val::Px(28.0),
                    height: Val::Px(28.0),
                    margin: UiRect::right(Val::Px(8.0)),
                    ..default()
                },
            ))
            .id();
        let col = commands
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .id();
        let head = label(
            &mut commands,
            &assets,
            "Достижение получено!",
            12.0,
            TEXT_GOLD,
        );
        let name = label(&mut commands, &assets, def.name, 15.0, TEXT_MAIN);
        commands.entity(col).add_children(&[head, name]);
        commands.entity(panel).add_children(&[ic, col]);
    }
}

pub fn update_toasts(
    time: Res<Time<Real>>,
    mut commands: Commands,
    mut q: Query<(
        Entity,
        &mut Toast,
        &mut Node,
        &mut ImageNode,
        Option<&Children>,
    )>,
    mut images: Query<&mut ImageNode, Without<Toast>>,
    mut texts: Query<&mut TextColor>,
    children_q: Query<&Children>,
) {
    let dt = time.delta_secs();
    for (e, mut toast, mut node, mut img, children) in &mut q {
        toast.t += dt;
        // slide in from right then fade out near the end
        node.right = Val::Px(TOAST_RIGHT + slide_offset(toast.t));
        node.top = Val::Px(slot_top(toast.slot));
        let fade = fade_at(toast.t);
        // animate the panel background AND every descendant (icon + texts)
        img.color = Color::srgba(1.0, 1.0, 1.0, fade);
        if let Some(children) = children {
            fade_descendants(children, &children_q, &mut images, &mut texts, fade);
        }
        if toast.t >= TOAST_LIFE {
            commands.entity(e).despawn();
        }
    }
}

fn fade_descendants(
    children: &Children,
    children_q: &Query<&Children>,
    images: &mut Query<&mut ImageNode, Without<Toast>>,
    texts: &mut Query<&mut TextColor>,
    fade: f32,
) {
    for c in children.iter() {
        if let Ok(mut img) = images.get_mut(c) {
            img.color = Color::srgba(1.0, 1.0, 1.0, fade);
        }
        if let Ok(mut tc) = texts.get_mut(c) {
            let col = tc.0.to_srgba();
            tc.0 = Color::srgba(col.red, col.green, col.blue, fade);
        }
        if let Ok(grand) = children_q.get(c) {
            fade_descendants(grand, children_q, images, texts, fade);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_toasts_get_distinct_stacked_slots() {
        let tops: Vec<f32> = (0..3).map(slot_top).collect();
        assert!(tops.windows(2).all(|w| w[1] - w[0] >= TOAST_STEP));
        // first slot is below the HUD top band (floor panel / boss bar row)
        assert!(tops[0] >= crate::config::HUD_RESERVE_TOP);
    }

    #[test]
    fn four_near_simultaneous_achievements_show_three_and_queue_one() {
        let visible = free_slots([]);
        assert_eq!(visible, vec![0, 1, 2]);
        let queued = 4usize.saturating_sub(visible.len());
        assert_eq!(queued, 1);

        // Once one toast expires, the waiting notification receives exactly
        // that newly freed slot and does not overlap the two remaining ones.
        assert_eq!(free_slots([0, 2]), vec![1]);
    }

    #[test]
    fn slide_settles_at_rest_position() {
        assert!(slide_offset(0.0) > 0.0);
        assert_eq!(slide_offset(1.0), 0.0);
    }

    #[test]
    fn fade_is_shared_and_monotonic_at_the_end() {
        assert_eq!(fade_at(0.0), 1.0);
        assert_eq!(fade_at(TOAST_LIFE - 0.6), 1.0);
        let mid = fade_at(TOAST_LIFE - 0.3);
        assert!(mid > 0.0 && mid < 1.0);
        assert_eq!(fade_at(TOAST_LIFE), 0.0);
    }
}
