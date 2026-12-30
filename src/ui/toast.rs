//! Achievement toast notifications: icon + name + desc, slide/fade, auto-despawn.

use crate::achievements::{ToastQueue, ACH_DEFS};
use crate::assets::GameAssets;
use crate::ui::*;
use bevy::prelude::*;

#[derive(Component)]
pub struct Toast {
    pub t: f32,
    pub slot: usize,
}

const TOAST_LIFE: f32 = 3.5;
const TOAST_SLOTS: usize = 3;
const TOAST_TOP: f32 = 156.0;
const TOAST_STEP: f32 = 68.0;

fn next_free_slot(occupied: &[bool; TOAST_SLOTS]) -> Option<usize> {
    occupied.iter().position(|used| !used)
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
    let mut occupied = [false; TOAST_SLOTS];
    for toast in &existing {
        if toast.slot < TOAST_SLOTS {
            occupied[toast.slot] = true;
        }
    }
    while let Some(slot) = next_free_slot(&occupied) {
        let Some(id) = queue.0.first().copied() else {
            break;
        };
        occupied[slot] = true;
        queue.0.remove(0);
        let def = &ACH_DEFS[id];
        let panel = ui_panel(
            &mut commands,
            &assets,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(TOAST_TOP + slot as f32 * TOAST_STEP),
                right: Val::Px(10.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(10.0)),
                ..default()
            },
            false,
        );
        commands.entity(panel).insert(Toast { t: 0.0, slot });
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
    mut q: Query<(Entity, &mut Toast, &mut Node, &mut ImageNode)>,
) {
    let dt = time.delta_secs();
    for (e, mut toast, mut node, mut img) in &mut q {
        toast.t += dt;
        // slide in from right then fade out near the end
        let slide = (toast.t * 6.0).min(1.0);
        node.right = Val::Px(10.0 + (1.0 - slide) * 200.0);
        let fade = if toast.t > TOAST_LIFE - 0.6 {
            ((TOAST_LIFE - toast.t) / 0.6).clamp(0.0, 1.0)
        } else {
            1.0
        };
        img.color = Color::srgba(1.0, 1.0, 1.0, fade);
        if toast.t >= TOAST_LIFE {
            commands.entity(e).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::next_free_slot;

    #[test]
    fn toast_slots_are_filled_without_reusing_occupied_rows() {
        let mut occupied = [true, false, true];
        assert_eq!(next_free_slot(&occupied), Some(1));
        occupied[1] = true;
        assert_eq!(next_free_slot(&occupied), None);
    }
}
