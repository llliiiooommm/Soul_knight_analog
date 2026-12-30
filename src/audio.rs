//! State-aware music, dungeon ambience and category-scaled sound effects.

use crate::assets::GameAssets;
use crate::game::bosses::Boss;
use crate::game::enemies::Enemy;
use crate::save::{SaveData, Settings};
use crate::states::GameState;
use bevy::audio::{
    AudioPlayer, AudioSink, AudioSinkPlayback, AudioSource, PlaybackSettings, Volume,
};
use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioBus {
    Master,
    Music,
    Sfx,
    Ambient,
    Ui,
}

impl AudioBus {
    pub fn volume(self, settings: &Settings) -> f32 {
        match self {
            Self::Master => settings.volume,
            Self::Music => settings.music_volume,
            Self::Sfx => settings.sfx_volume,
            Self::Ambient => settings.ambient_volume,
            Self::Ui => settings.ui_volume,
        }
    }
}

#[derive(Event)]
pub struct SfxEvent {
    pub name: String,
    pub vol: f32,
    pub bus: AudioBus,
}

impl SfxEvent {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            vol: 1.0,
            bus: AudioBus::Sfx,
        }
    }

    pub fn ui(name: &str) -> Self {
        Self {
            name: name.to_string(),
            vol: 1.0,
            bus: AudioBus::Ui,
        }
    }
}

#[derive(Component)]
pub(crate) struct ManagedAudio {
    bus: AudioBus,
    pause_with_game: bool,
}

#[derive(Component)]
pub(crate) struct AudioFade {
    elapsed: f32,
    duration: f32,
    fade_in: bool,
}

const TRACK_FADE_SECONDS: f32 = 0.8;

fn fade_gain(elapsed: f32, duration: f32, fade_in: bool) -> f32 {
    let progress = (elapsed / duration.max(f32::EPSILON)).clamp(0.0, 1.0);
    if fade_in {
        progress
    } else {
        1.0 - progress
    }
}

fn audio_paused(state: GameState, settings_return: GameState) -> bool {
    matches!(state, GameState::Paused | GameState::Upgrade)
        || (state == GameState::Settings && settings_return == GameState::Paused)
}

#[derive(Resource, Default)]
pub struct ActiveTracks {
    music: Option<String>,
    ambience: Option<String>,
}

fn music_for_state(state: GameState, has_enemies: bool, has_boss: bool) -> Option<&'static str> {
    match state {
        GameState::Boot => None,
        GameState::Playing if has_boss => Some("boss"),
        GameState::Playing if has_enemies => Some("battle"),
        GameState::Playing => Some("dungeon"),
        GameState::Paused | GameState::Upgrade => None,
        GameState::Shop => Some("town"),
        GameState::Menu
        | GameState::Settings
        | GameState::Results
        | GameState::Achievements
        | GameState::History => Some("menu"),
    }
}

/// Selects one looping music track and the dungeon ambience for the current state.
/// Boss music wins over regular combat; audio is held while a screen pauses time.
pub fn sync_audio(
    mut commands: Commands,
    assets: Res<GameAssets>,
    save: Res<SaveData>,
    state: Res<State<GameState>>,
    enemies: Query<(), With<Enemy>>,
    bosses: Query<(), With<Boss>>,
    all_audio: Query<(Entity, &ManagedAudio)>,
    mut sinks: Query<(
        Entity,
        &mut AudioSink,
        &ManagedAudio,
        Option<&mut AudioFade>,
    )>,
    mut active: ResMut<ActiveTracks>,
    time: Res<Time<Real>>,
    settings_return: Res<crate::ui::SettingsReturn>,
) {
    let paused = audio_paused(*state.get(), settings_return.0);
    let desired_music = if paused {
        active.music.clone()
    } else {
        music_for_state(*state.get(), !enemies.is_empty(), !bosses.is_empty()).map(str::to_string)
    };
    let desired_ambience = match state.get() {
        GameState::Playing => Some("dungeon_ambience".to_string()),
        GameState::Paused | GameState::Upgrade => active.ambience.clone(),
        GameState::Settings if settings_return.0 == GameState::Paused => active.ambience.clone(),
        _ => None,
    };

    if active.music != desired_music {
        for (entity, managed) in &all_audio {
            if managed.bus == AudioBus::Music {
                commands.entity(entity).insert(AudioFade {
                    elapsed: 0.0,
                    duration: TRACK_FADE_SECONDS,
                    fade_in: false,
                });
            }
        }
        active.music = desired_music.clone();
        if let Some(key) = desired_music.as_deref() {
            if let Some(handle) = assets.music.get(key) {
                commands.spawn((
                    AudioPlayer::<AudioSource>(handle.clone()),
                    PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
                    ManagedAudio {
                        bus: AudioBus::Music,
                        pause_with_game: true,
                    },
                    AudioFade {
                        elapsed: 0.0,
                        duration: TRACK_FADE_SECONDS,
                        fade_in: true,
                    },
                ));
            } else {
                warn!("music track '{key}' is not loaded");
            }
        }
    }

    if active.ambience != desired_ambience {
        for (entity, managed) in &all_audio {
            if managed.bus == AudioBus::Ambient {
                commands.entity(entity).insert(AudioFade {
                    elapsed: 0.0,
                    duration: TRACK_FADE_SECONDS,
                    fade_in: false,
                });
            }
        }
        active.ambience = desired_ambience.clone();
        if let Some(key) = desired_ambience.as_deref() {
            if let Some(handle) = assets.music.get(key) {
                commands.spawn((
                    AudioPlayer::<AudioSource>(handle.clone()),
                    PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
                    ManagedAudio {
                        bus: AudioBus::Ambient,
                        pause_with_game: true,
                    },
                    AudioFade {
                        elapsed: 0.0,
                        duration: TRACK_FADE_SECONDS,
                        fade_in: true,
                    },
                ));
            } else {
                warn!("ambience track '{key}' is not loaded");
            }
        }
    }

    let dt = time.delta_secs();
    for (entity, mut sink, managed, fade) in &mut sinks {
        if paused && managed.pause_with_game {
            sink.pause();
            continue;
        }
        let category = managed.bus.volume(&save.settings);
        let master = save.settings.volume;
        let mut gain = (master * category).clamp(0.0, 1.0);
        if let Some(mut fade) = fade {
            fade.elapsed += dt;
            gain *= fade_gain(fade.elapsed, fade.duration, fade.fade_in);
            if fade.elapsed >= fade.duration {
                if fade.fade_in {
                    commands.entity(entity).remove::<AudioFade>();
                } else {
                    commands.entity(entity).despawn();
                    continue;
                }
            }
        }
        sink.set_volume(Volume::Linear(gain));
        sink.play();
    }
}

pub fn play_sfx(
    mut commands: Commands,
    mut events: EventReader<SfxEvent>,
    assets: Res<GameAssets>,
    save: Res<SaveData>,
    time: Res<Time<Real>>,
    mut last: Local<std::collections::HashMap<String, f32>>,
) {
    let now = time.elapsed_secs();
    for ev in events.read() {
        // rate-limit identical events so rapid fire / mass hits don't spam audio
        if let Some(&t) = last.get(&ev.name) {
            if now - t < 0.06 {
                continue;
            }
        }
        let Some(handle) = assets.sfx.get(&ev.name) else {
            warn!("sfx '{}' not found", ev.name);
            continue;
        };
        let category = ev.bus.volume(&save.settings);
        let vol = (save.settings.volume * category * ev.vol).clamp(0.0, 1.0);
        if vol <= 0.001 {
            continue;
        }
        last.insert(ev.name.clone(), now);
        commands.spawn((
            AudioPlayer::<AudioSource>(handle.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(vol)),
            ManagedAudio {
                bus: ev.bus,
                pause_with_game: ev.bus != AudioBus::Ui,
            },
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn music_selection_prioritizes_boss_then_combat() {
        assert_eq!(
            music_for_state(GameState::Playing, true, true),
            Some("boss")
        );
        assert_eq!(
            music_for_state(GameState::Playing, true, false),
            Some("battle")
        );
        assert_eq!(
            music_for_state(GameState::Playing, false, false),
            Some("dungeon")
        );
    }

    #[test]
    fn menu_screens_share_menu_music_and_paused_screens_hold_track() {
        assert_eq!(music_for_state(GameState::Menu, false, false), Some("menu"));
        assert_eq!(music_for_state(GameState::Shop, false, false), Some("town"));
        assert_eq!(
            music_for_state(GameState::Settings, false, false),
            Some("menu")
        );
        assert_eq!(music_for_state(GameState::Paused, true, false), None);
        assert_eq!(music_for_state(GameState::Upgrade, true, false), None);
    }

    #[test]
    fn track_fades_rise_and_fall_over_the_transition() {
        assert_eq!(fade_gain(0.0, 1.0, true), 0.0);
        assert_eq!(fade_gain(0.5, 1.0, true), 0.5);
        assert_eq!(fade_gain(1.0, 1.0, true), 1.0);
        assert_eq!(fade_gain(0.0, 1.0, false), 1.0);
        assert_eq!(fade_gain(0.5, 1.0, false), 0.5);
        assert_eq!(fade_gain(1.0, 1.0, false), 0.0);
    }

    #[test]
    fn settings_from_pause_keep_game_audio_paused() {
        assert!(audio_paused(GameState::Settings, GameState::Paused));
        assert!(!audio_paused(GameState::Settings, GameState::Menu));
    }
}
