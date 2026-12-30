//! Gunpowder Crypt — a 2D top-down action roguelite dungeon shooter.

mod achievements;
mod anim;
mod assets;
mod audio;
mod config;
mod game;
mod quests;
mod run;
mod save;
mod states;
mod ui;

use bevy::prelude::*;
use bevy::render::view::window::screenshot::{save_to_disk, Screenshot};
use bevy::window::{MonitorSelection, WindowMode};
use bevy::winit::WinitSettings;

#[derive(Resource, Default)]
struct DevMode {
    quit_after: Option<f32>,
    auto: bool,
    elapsed: f32,
}

fn parse_args() -> (DevMode, run::RunRequest) {
    let args: Vec<String> = std::env::args().collect();
    parse_args_from(&args)
}

fn parse_args_from(args: &[String]) -> (DevMode, run::RunRequest) {
    let mut dev = DevMode::default();
    let mut req = run::RunRequest::default();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--auto" => dev.auto = true,
            "--quit-after" => {
                if let Some(v) = args.get(i + 1).and_then(|s| s.parse().ok()) {
                    dev.quit_after = Some(v);
                    i += 1;
                }
            }
            "--seed" => {
                if let Some(v) = args.get(i + 1).and_then(|s| s.parse().ok()) {
                    req.cli_seed = Some(v);
                    i += 1;
                }
            }
            "--floor" => match args.get(i + 1).map(|s| (s, s.parse::<u8>())) {
                Some((_, Ok(v))) if (1..=config::TOTAL_FLOORS).contains(&v) => {
                    req.cli_floor = v - 1;
                    i += 1;
                }
                Some((raw, _)) if raw.starts_with("--") => {
                    warn!("--floor: missing value before {raw}");
                }
                Some((raw, _)) => {
                    warn!(
                        "--floor {raw}: expected 1..={}, ignoring",
                        config::TOTAL_FLOORS
                    );
                    i += 1;
                }
                None => warn!("--floor: missing value"),
            },
            other => warn!("unknown argument: {other}"),
        }
        i += 1;
    }
    (dev, req)
}

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod cli_tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        std::iter::once("gunpowder_crypt")
            .chain(values.iter().copied())
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn floor_argument_accepts_first_and_last_campaign_floors() {
        let (_, first) = parse_args_from(&args(&["--floor", "1"]));
        let (_, last) = parse_args_from(&args(&["--floor", "15"]));
        assert_eq!(first.cli_floor, 0);
        assert_eq!(last.cli_floor, 14);
    }

    #[test]
    fn invalid_floor_argument_is_ignored() {
        for value in ["0", "16", "999999999999", "abc"] {
            let (_, request) = parse_args_from(&args(&["--floor", value]));
            assert_eq!(request.cli_floor, 0, "accepted invalid --floor {value}");
        }
        let (_, request) = parse_args_from(&args(&["--floor"]));
        assert_eq!(request.cli_floor, 0);
        let (dev, request) = parse_args_from(&args(&["--floor", "--auto"]));
        assert_eq!(request.cli_floor, 0);
        assert!(dev.auto, "invalid floor value swallowed the next option");
    }
}

fn main() {
    let (dev, request) = parse_args();
    let save_data = save::load();
    let (w, h) = (
        save_data.settings.window[0] as f32,
        save_data.settings.window[1] as f32,
    );
    let mode = if save_data.settings.fullscreen {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    };

    App::new()
        .insert_resource(ClearColor(Color::srgb(0.03, 0.02, 0.05)))
        .insert_resource(save_data)
        .insert_resource(dev)
        .insert_resource(request)
        .init_resource::<config::KeyMap>()
        .init_resource::<states::ResultsKind>()
        .init_resource::<game::camera::Shake>()
        .init_resource::<game::pickups::HudHint>()
        .init_resource::<ui::upgrade::UpgradeOffer>()
        .init_resource::<ui::hud::MinimapState>()
        .init_resource::<ui::SettingsReturn>()
        .init_resource::<ui::shop::ShopUi>()
        .init_resource::<ui::Hub>()
        .init_resource::<ui::codex::CodexDirty>()
        .init_resource::<audio::Music>()
        .init_resource::<ui::PauseConfirm>()
        .init_resource::<achievements::RunSignals>()
        .init_resource::<achievements::ToastQueue>()
        .add_plugins(
            DefaultPlugins
                .set(ImagePlugin::default_nearest())
                // `assets/` next to the executable (release) or in the repository.
                .set(AssetPlugin {
                    file_path: assets::asset_root().to_string_lossy().into_owned(),
                    ..default()
                })
                .set(WindowPlugin {
                    close_when_requested: false,
                    primary_window: Some(Window {
                        title: config::GAME_TITLE.to_string(),
                        resolution: (w, h).into(),
                        mode,
                        ..default()
                    }),
                    ..default()
                })
                .set(bevy::log::LogPlugin {
                    filter: "wgpu=error,naga=warn,symphonia=error".to_string(),
                    ..default()
                }),
        )
        .insert_resource(WinitSettings::game())
        .add_plugins(ui::menu_anim::MenuFxPlugin)
        .init_state::<states::GameState>()
        .add_event::<audio::SfxEvent>()
        .add_event::<ui::UiClickEvent>()
        .add_event::<game::DamagePlayerEvent>()
        .add_event::<game::EnemyDiedEvent>()
        .add_event::<game::BossDiedEvent>()
        .add_event::<game::ShakeEvent>()
        .add_event::<game::NextFloorEvent>()
        .add_event::<game::RunEndedEvent>()
        .add_event::<game::OfferUpgradeEvent>()
        .add_event::<game::projectiles::HitEnemyEvent>()
        .add_event::<game::projectiles::ExplosionEvent>()
        .init_resource::<game::elite_fx::EliteFx>()
        .add_systems(
            Startup,
            (
                assets::setup_assets,
                game::hazards::setup_hazards,
                game::camera::camera_setup,
                auto_start,
            )
                .chain(),
        )
        // --- state screens ---
        .add_systems(
            OnEnter(states::GameState::Menu),
            (
                ui::menu::spawn_menu,
                run::cleanup_run,
                run::cleanup_hud,
                unpause_time,
            ),
        )
        .add_systems(
            Update,
            ui::menu::relayout_menu.run_if(in_state(states::GameState::Menu)),
        )
        .add_systems(
            OnExit(states::GameState::Menu),
            states::despawn_with::<states::MenuRoot>,
        )
        .add_systems(
            OnEnter(states::GameState::Settings),
            ui::settings::spawn_settings,
        )
        .add_systems(
            OnExit(states::GameState::Settings),
            states::despawn_with::<states::SettingsRoot>,
        )
        .add_systems(OnEnter(states::GameState::Shop), ui::shop::spawn_shop)
        .add_systems(
            OnExit(states::GameState::Shop),
            states::despawn_with::<states::ShopRoot>,
        )
        .add_systems(
            OnEnter(states::GameState::Playing),
            (run::start_run, reset_hub),
        )
        .add_systems(
            OnEnter(states::GameState::Paused),
            (ui::pause::spawn_pause, pause_time),
        )
        .add_systems(
            OnExit(states::GameState::Paused),
            (
                states::despawn_with::<states::PauseRoot>,
                unpause_time,
                ui::pause::reset_pause_confirm,
            ),
        )
        .add_systems(
            OnEnter(states::GameState::Upgrade),
            (ui::upgrade::spawn_upgrade, pause_time),
        )
        .add_systems(
            OnExit(states::GameState::Upgrade),
            (states::despawn_with::<states::UpgradeRoot>, unpause_time),
        )
        .add_systems(
            OnEnter(states::GameState::Results),
            (
                ui::results::spawn_results,
                run::cleanup_run,
                run::cleanup_hud,
                unpause_time,
            ),
        )
        .add_systems(
            OnExit(states::GameState::Results),
            states::despawn_with::<states::ResultsRoot>,
        )
        .add_systems(
            OnEnter(states::GameState::Achievements),
            ui::achievements::spawn_achievements,
        )
        .add_systems(
            OnExit(states::GameState::Achievements),
            states::despawn_with::<states::AchievementsRoot>,
        )
        .add_systems(
            OnEnter(states::GameState::History),
            ui::history::spawn_history,
        )
        .add_systems(
            OnExit(states::GameState::History),
            states::despawn_with::<states::HistoryRoot>,
        )
        .add_systems(
            Update,
            ui::achievements::scroll_achievements.run_if(in_state(states::GameState::History)),
        )
        .add_systems(OnEnter(states::GameState::Menu), reset_hub)
        .add_systems(
            OnEnter(states::GameState::Village),
            (
                run::cleanup_run,
                run::cleanup_hud,
                unpause_time,
                game::village::spawn_village,
            )
                .chain(),
        )
        .add_systems(
            OnExit(states::GameState::Village),
            states::despawn_with::<states::VillageRoot>,
        )
        .add_systems(
            Update,
            (
                game::village::village_update,
                game::village::hub_camera,
                game::floor::tile_anims,
                game::scenery::flicker,
            )
                .run_if(in_state(states::GameState::Village)),
        )
        .add_systems(
            OnEnter(states::GameState::Minecart),
            game::minecart::spawn_mine,
        )
        .add_systems(
            OnExit(states::GameState::Minecart),
            states::despawn_with::<states::MineRoot>,
        )
        .add_systems(
            Update,
            (
                game::minecart::mine_update,
                game::village::hub_camera,
                game::scenery::flicker,
            )
                .run_if(in_state(states::GameState::Minecart)),
        )
        .add_systems(OnEnter(states::GameState::Quests), ui::codex::spawn_quests)
        .add_systems(
            OnExit(states::GameState::Quests),
            states::despawn_with::<states::CodexRoot>,
        )
        .add_systems(
            Update,
            (
                ui::codex::update_quests,
                ui::achievements::scroll_achievements,
            )
                .run_if(in_state(states::GameState::Quests)),
        )
        .add_systems(
            OnEnter(states::GameState::Bestiary),
            ui::codex::spawn_bestiary,
        )
        .add_systems(
            OnExit(states::GameState::Bestiary),
            states::despawn_with::<states::CodexRoot>,
        )
        .add_systems(
            Update,
            ui::achievements::scroll_achievements.run_if(in_state(states::GameState::Bestiary)),
        )
        .add_systems(OnExit(states::GameState::Playing), game::juice::reset_speed)
        .add_systems(
            Update,
            (
                game::scenery::flicker,
                game::scenery::follow_lantern,
                game::scenery::motes,
            )
                .run_if(in_state(states::GameState::Playing)),
        )
        .add_systems(OnEnter(states::GameState::Menu), reset_clear_color)
        .add_systems(OnEnter(states::GameState::Village), reset_clear_color)
        // --- global systems ---
        .add_systems(
            Update,
            (
                ui::button_visuals.before(game::player::player_control),
                ui::handle_actions,
                audio::play_sfx,
                anim::tick_animations,
                anim::despawn_finished,
                anim::fx_ttl,
                (
                    auto_pause,
                    audio::music,
                    ui::scale::auto_ui_scale,
                    ui::scale::animate_portraits,
                )
                    .chain(),
                esc_and_confirm,
                checkpoint_on_window_close,
                screenshot_key,
                dev_quit,
                (
                    run::check_achievements,
                    ui::toast::spawn_toasts,
                    ui::toast::update_toasts,
                )
                    .chain(),
            ),
        )
        // --- gameplay (virtual time is paused outside Playing) ---
        .add_systems(
            Update,
            (
                (
                    game::player::player_control,
                    game::player::gun_follow,
                    game::heroes::hero_ability,
                    game::enemies::enemy_ai,
                    game::enemies::healer_pulse,
                    game::bosses::boss_ai,
                    game::heroes::pet_ai,
                    game::heroes::melee_step,
                    game::heroes::reflect_shots,
                    game::extras::barrels,
                    game::hazards::hazard_step,
                )
                    .chain(),
                (
                    game::projectiles::projectile_step,
                    game::projectiles::apply_combat,
                    game::extras::bullet_effects,
                    game::extras::poison,
                    game::relics::skull_bonus,
                    game::juice::damage_numbers,
                    game::player::player_damage,
                    game::enemies::enemy_death,
                    game::enemies::dying_cleanup,
                    game::floor::room_logic,
                    game::floor::door_visuals,
                    game::floor::spike_traps,
                )
                    .chain(),
                (
                    (
                        game::floor::tile_anims,
                        game::pickups::coin_magnet,
                        game::pickups::heart_pickup,
                        game::pickups::weapon_bob,
                        game::pickups::interact,
                        game::extras::stall_interact,
                        game::extras::altar_interact,
                    )
                        .chain(),
                    (
                        game::camera::follow_camera,
                        game::camera::apply_shake,
                        run::on_enemy_died,
                        run::on_boss_died,
                        run::record_player_position,
                        run::offer_upgrade,
                        run::next_floor,
                        run::run_ended,
                        ui::hud::update_hud,
                        ui::hud::build_minimap,
                        ui::hud::update_minimap,
                        game::heroes::ability_hud,
                    )
                        .chain(),
                )
                    .chain(),
                (
                    game::relics::relic_pickup,
                    game::relics::relic_effects,
                    game::relics::fire_trail,
                    game::relics::break_cracked,
                    game::relics::interact_extras,
                    game::relics::spawn_obelisk,
                    game::relics::relic_hud,
                    game::juice::popups,
                    game::juice::footsteps,
                    game::juice::hit_stop,
                )
                    .chain(),
                (
                    game::elite_fx::elite_attach_visuals,
                    game::elite_fx::elite_regen,
                    game::elite_fx::elite_visuals,
                    game::elite_fx::elite_particles,
                    game::elite_fx::elite_particle_step,
                ),
            )
                .chain()
                .run_if(in_state(states::GameState::Playing)),
        )
        .add_systems(
            Update,
            ui::settings::update_settings.run_if(in_state(states::GameState::Settings)),
        )
        .add_systems(
            Update,
            ui::achievements::scroll_achievements.run_if(in_state(states::GameState::Achievements)),
        )
        .add_systems(
            Update,
            ui::shop::update_shop.run_if(in_state(states::GameState::Shop)),
        )
        .add_systems(
            Update,
            ui::pause::update_pause_confirm.run_if(in_state(states::GameState::Paused)),
        )
        .run();
}

fn pause_time(mut time: ResMut<Time<Virtual>>) {
    time.pause();
}

fn unpause_time(mut time: ResMut<Time<Virtual>>) {
    time.unpause();
}

/// pause when the player clicks outside the game window
fn auto_pause(
    dev: Res<DevMode>,
    mut focus: EventReader<bevy::window::WindowFocused>,
    state: Res<State<states::GameState>>,
    mut next: ResMut<NextState<states::GameState>>,
) {
    let lost = focus.read().filter(|f| !f.focused).count() > 0;
    // never override a transition that is already pending (upgrade, results)
    if lost
        && !dev.auto
        && *state.get() == states::GameState::Playing
        && matches!(*next, NextState::Unchanged)
    {
        next.set(states::GameState::Paused);
    }
}

/// floors tint the void; menus and the village use the default
fn reset_clear_color(mut clear: ResMut<ClearColor>) {
    clear.0 = Color::srgb(0.03, 0.02, 0.05);
}

fn reset_hub(mut hub: ResMut<ui::Hub>) {
    hub.from_village = false;
    hub.village_pos = None;
}

fn auto_start(
    dev: Res<DevMode>,
    mut request: ResMut<run::RunRequest>,
    mut next: ResMut<NextState<states::GameState>>,
) {
    if dev.auto {
        request.pending = Some(run::RunMode::New(None));
        next.set(states::GameState::Playing);
    } else {
        next.set(states::GameState::Menu);
    }
}

fn esc_and_confirm(
    keys: Res<ButtonInput<KeyCode>>,
    keymap: Res<config::KeyMap>,
    state: Res<State<states::GameState>>,
    mut next: ResMut<NextState<states::GameState>>,
    mut request: ResMut<run::RunRequest>,
    save: Res<save::SaveData>,
    settings_return: Res<ui::SettingsReturn>,
    hub: Res<ui::Hub>,
) {
    use states::GameState::*;
    if keys.just_pressed(keymap.pause) {
        match state.get() {
            Playing => next.set(Paused),
            Paused => next.set(Playing),
            Settings => next.set(settings_return.0),
            Achievements => next.set(if hub.from_village { Village } else { Menu }),
            Shop | History | Quests | Bestiary => {
                next.set(if hub.from_village { Village } else { Menu })
            }
            _ => {}
        }
    }
    if keys.just_pressed(keymap.confirm) {
        match state.get() {
            Menu => {
                if save.run.is_some() {
                    request.pending = Some(run::RunMode::Continue);
                    next.set(Playing);
                } else {
                    next.set(Village);
                }
            }
            Paused => next.set(Playing),
            Results => {
                request.pending = Some(run::RunMode::Retry);
                next.set(Playing);
            }
            _ => {}
        }
    }
}

/// F12 screenshots go to a user-writable folder next to the save data.
fn screenshot_dir() -> std::path::PathBuf {
    save::data_dir().join("screenshots")
}

fn screenshot_key(
    keys: Res<ButtonInput<KeyCode>>,
    keymap: Res<config::KeyMap>,
    mut commands: Commands,
) {
    if keys.just_pressed(keymap.screenshot) {
        let dir = screenshot_dir();
        if let Err(e) = std::fs::create_dir_all(&dir) {
            warn!("screenshot: cannot create {}: {e}", dir.display());
            return;
        }
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let path = dir.join(format!("shot_{ts}.png"));
        let path = path.to_string_lossy().into_owned();
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path.clone()));
        info!("screenshot -> {path}");
    }
}

fn checkpoint_on_window_close(
    mut requested: EventReader<bevy::window::WindowCloseRequested>,
    mut save: ResMut<save::SaveData>,
    stats: Option<Res<game::progression::RunStats>>,
    floor: Option<Res<game::floor::FloorState>>,
    player: Query<&Transform, With<game::player::Player>>,
    mut exit: EventWriter<AppExit>,
) {
    if requested.read().next().is_none() {
        return;
    }
    let player_pos = player.single().ok().map(|tf| tf.translation.truncate());
    run::checkpoint_if_active(&mut save, stats.as_deref(), floor.as_deref(), player_pos);
    exit.write(AppExit::Success);
}

fn dev_quit(time: Res<Time<Real>>, mut dev: ResMut<DevMode>, mut exit: EventWriter<AppExit>) {
    if let Some(limit) = dev.quit_after {
        dev.elapsed += time.delta_secs();
        if dev.elapsed >= limit {
            info!("--quit-after reached, exiting cleanly");
            exit.write(AppExit::Success);
        }
    }
}
