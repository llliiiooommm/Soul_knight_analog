//! Sound events -> short synthesized WAV playback, volume from settings.

use crate::assets::GameAssets;
use crate::save::SaveData;
use bevy::audio::{AudioPlayer, AudioSource, PlaybackSettings, Volume};
use bevy::prelude::*;

#[derive(Event)]
pub struct SfxEvent {
    pub name: String,
    pub vol: f32,
}

impl SfxEvent {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            vol: 1.0,
        }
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
        let vol = (save.settings.volume * ev.vol).clamp(0.0, 1.0);
        if vol <= 0.001 {
            continue;
        }
        last.insert(ev.name.clone(), now);
        commands.spawn((
            AudioPlayer::<AudioSource>(handle.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(vol)),
        ));
    }
}
