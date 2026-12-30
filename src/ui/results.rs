//! Run results screen (defeat or victory).

use crate::assets::GameAssets;
use crate::game::progression::RunStats;
use crate::save::SaveData;
use crate::states::{ResultsKind, ResultsRoot};
use crate::ui::*;
use bevy::prelude::*;

pub fn spawn_results(
    mut commands: Commands,
    assets: Res<GameAssets>,
    kind: Res<ResultsKind>,
    stats: Option<Res<RunStats>>,
    save: Res<SaveData>,
) {
    let victory = *kind == ResultsKind::Victory;
    let root = fullscreen(&mut commands, Color::srgb(0.05, 0.04, 0.08));
    commands.entity(root).insert(ResultsRoot);
    let title = label(
        &mut commands,
        &assets,
        if victory {
            "КРИПТА ПРОЙДЕНА!"
        } else {
            "ЗАБЕГ ОКОНЧЕН"
        },
        48.0,
        if victory {
            TEXT_GOLD
        } else {
            Color::srgb(0.9, 0.4, 0.35)
        },
    );
    let mut children = vec![title];
    if let Some(s) = stats.as_ref() {
        let lines = [
            format!("Этаж: {} из {}", s.floor + 1, crate::config::TOTAL_FLOORS),
            format!("Убийств: {}", s.kills),
            format!(
                "Монет в банк: {} + {} за забег",
                s.coins,
                crate::run::run_bonus(s.floor, victory)
            ),
            format!("Время: {:.0} с   Seed: {}", s.elapsed, s.seed),
        ];
        for l in lines {
            children.push(label(&mut commands, &assets, &l, 20.0, TEXT_MAIN));
        }
        children.push(history::build_summary(
            &mut commands,
            &assets,
            s.hero,
            save.meta.pet,
            s.weapons,
            &s.upgrades,
        ));
    }
    let retry = button(&mut commands, &assets, "Ещё раз", UiAction::Retry, 240.0);
    let village = button(
        &mut commands,
        &assets,
        "В деревню",
        UiAction::OpenVillage,
        240.0,
    );
    let menu = button(&mut commands, &assets, "В меню", UiAction::BackMenu, 240.0);
    if let Some(r) = save.meta.history.first().filter(|r| r.daily > 0) {
        let text = format!("Забег дня: счёт {}", crate::run::score(r));
        children.push(label(&mut commands, &assets, &text, 20.0, TEXT_GOLD));
    }
    children.extend([retry, village, menu]);
    commands.entity(root).add_children(&children);
}
