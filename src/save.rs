//! Persistent save data (XDG data dir), versioned and corruption-safe.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const SAVE_VERSION: u32 = 2;
pub const UPGRADE_COUNT: usize = 14;
pub const PERM_COUNT: usize = 3;
pub const ACH_COUNT: usize = 16;
/// floor layout revision: unfinished runs from older layouts are discarded
pub const RUN_LAYOUT: u8 = 2;
/// finished runs kept for the history screen
pub const HISTORY_MAX: usize = 30;

/// how a finished run ended
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct RunRecord {
    pub hero: usize,
    pub pet: Option<usize>,
    pub weapons: [usize; 2],
    pub upgrades: Vec<u8>,
    /// floor index reached (0-based)
    pub floor: u8,
    pub kills: u32,
    pub coins: u32,
    pub time: f32,
    pub victory: bool,
}

#[derive(Resource, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Settings {
    /// Master output level retained from save version 1/2.
    pub volume: f32,
    #[serde(default = "default_music_volume")]
    pub music_volume: f32,
    #[serde(default = "default_sfx_volume")]
    pub sfx_volume: f32,
    #[serde(default = "default_ambient_volume")]
    pub ambient_volume: f32,
    #[serde(default = "default_ui_volume")]
    pub ui_volume: f32,
    pub window: [u32; 2],
    pub shake: bool,
    #[serde(default)]
    pub fullscreen: bool,
}

fn default_music_volume() -> f32 {
    0.55
}

fn default_sfx_volume() -> f32 {
    0.9
}

fn default_ambient_volume() -> f32 {
    0.3
}

fn default_ui_volume() -> f32 {
    0.8
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            volume: 0.8,
            music_volume: default_music_volume(),
            sfx_volume: default_sfx_volume(),
            ambient_volume: default_ambient_volume(),
            ui_volume: default_ui_volume(),
            window: [1280, 720],
            shake: true,
            fullscreen: false,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Meta {
    pub bank: u32,
    pub runs: u32,
    pub wins: u32,
    pub best_floor: u8,
    pub total_kills: u32,
    /// permanent upgrades: [extra hp, damage %, starting coins]
    pub perm: [u8; PERM_COUNT],
    // cumulative counters added in save v2 (default 0 for old saves)
    #[serde(default)]
    pub chests_opened: u32,
    #[serde(default)]
    pub bosses_killed: u32,
    #[serde(default)]
    pub coins_total: u32,
    #[serde(default)]
    pub dashes: u32,
    #[serde(default)]
    pub upgrades_taken: u32,
    #[serde(default)]
    pub weapons_picked: u32,
    // Lavka purchases (default for old saves)
    #[serde(default)]
    pub hero: usize,
    #[serde(default)]
    pub heroes_owned: Vec<usize>,
    #[serde(default)]
    pub pet: Option<usize>,
    #[serde(default)]
    pub pets_owned: Vec<usize>,
    #[serde(default)]
    pub next_weapon: Option<usize>,
    /// newest first
    #[serde(default)]
    pub history: Vec<RunRecord>,
}

/// Achievement persistence (save v2). `order` = unlock sequence (0 = locked).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AchSave {
    pub unlocked: Vec<bool>,
    pub order: Vec<u32>,
    pub recent: Vec<usize>,
    pub next_order: u32,
}

impl Default for AchSave {
    fn default() -> Self {
        Self {
            unlocked: vec![false; ACH_COUNT],
            order: vec![0; ACH_COUNT],
            recent: vec![],
            next_order: 1,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct RunSnapshot {
    pub seed: u64,
    pub floor: u8,
    pub hp: i32,
    pub max_hp: i32,
    pub coins: u32,
    pub kills: u32,
    pub weapons: [usize; 2],
    pub slot: usize,
    pub upgrades: Vec<u8>,
    pub elapsed: f32,
    pub cleared: Vec<usize>,
    pub opened_chests: Vec<usize>,
    pub boss_dead: bool,
    #[serde(default)]
    pub hero: usize,
    #[serde(default)]
    pub layout: u8,
}

#[derive(Resource, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SaveData {
    pub version: u32,
    pub meta: Meta,
    pub settings: Settings,
    pub run: Option<RunSnapshot>,
    #[serde(default)]
    pub ach: AchSave,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            meta: Meta::default(),
            settings: Settings::default(),
            run: None,
            ach: AchSave::default(),
        }
    }
}

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            // Windows has no HOME by default
            std::env::var_os("APPDATA")
                .filter(|_| cfg!(windows))
                .map(PathBuf::from)
        })
        .unwrap_or_else(|| {
            let home = std::env::var_os("HOME").unwrap_or_else(|| ".".into());
            PathBuf::from(home).join(".local").join("share")
        });
    base.join(crate::config::SAVE_DIR_NAME)
}

pub fn save_path() -> PathBuf {
    data_dir().join("save.json")
}

pub fn load_from(path: &Path) -> SaveData {
    let raw = match std::fs::read_to_string(path) {
        Ok(r) => r,
        Err(e) => {
            if e.kind() != std::io::ErrorKind::NotFound {
                warn!("save: cannot read {}: {e}; using defaults", path.display());
            }
            return SaveData::default();
        }
    };
    match serde_json::from_str::<SaveData>(&raw) {
        Ok(mut d) if d.version == SAVE_VERSION || d.version == 1 => {
            // migrate v1 -> v2: new fields already defaulted by serde
            d.version = SAVE_VERSION;
            d.settings.volume = d.settings.volume.clamp(0.0, 1.0);
            d.settings.music_volume = d.settings.music_volume.clamp(0.0, 1.0);
            d.settings.sfx_volume = d.settings.sfx_volume.clamp(0.0, 1.0);
            d.settings.ambient_volume = d.settings.ambient_volume.clamp(0.0, 1.0);
            d.settings.ui_volume = d.settings.ui_volume.clamp(0.0, 1.0);
            // only the two menu presets are offered; map anything else to the
            // closest one so old saves keep working
            d.settings.window = crate::ui::clamp_window_preset(d.settings.window);
            // an unfinished run from an older map layout cannot be restored
            if d.run.as_ref().is_some_and(|r| r.layout != RUN_LAYOUT) {
                d.run = None;
            }
            if let Some(r) = &mut d.run {
                r.upgrades.resize(UPGRADE_COUNT, 0);
                r.slot = r.slot.min(1);
                let last = crate::game::weapons::WEAPONS.len() - 1;
                r.weapons = [r.weapons[0].min(last), r.weapons[1].min(last)];
                r.floor = r.floor.min(crate::config::TOTAL_FLOORS - 1);
            }
            d.meta.hero = d.meta.hero.min(crate::game::heroes::HEROES.len() - 1);
            d.meta.pet = d.meta.pet.filter(|&p| p < crate::game::heroes::PETS.len());
            d.meta.next_weapon = d
                .meta
                .next_weapon
                .filter(|&w| w < crate::game::weapons::WEAPONS.len());
            let last = crate::game::weapons::WEAPONS.len() - 1;
            d.meta.history.truncate(HISTORY_MAX);
            for rec in &mut d.meta.history {
                rec.hero = rec.hero.min(crate::game::heroes::HEROES.len() - 1);
                rec.pet = rec.pet.filter(|&p| p < crate::game::heroes::PETS.len());
                rec.weapons = [rec.weapons[0].min(last), rec.weapons[1].min(last)];
                rec.upgrades.resize(UPGRADE_COUNT, 0);
            }
            d.ach.unlocked.resize(ACH_COUNT, false);
            d.ach.order.resize(ACH_COUNT, 0);
            d.ach.recent.retain(|&i| i < ACH_COUNT);
            d
        }
        Ok(d) => {
            warn!("save: unknown version {}, using defaults", d.version);
            SaveData::default()
        }
        Err(e) => {
            warn!("save: corrupted file ({}), using defaults", e);
            SaveData::default()
        }
    }
}

pub fn save_to(path: &Path, data: &SaveData) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let json = serde_json::to_string_pretty(data).map_err(std::io::Error::other)?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

pub fn load() -> SaveData {
    load_from(&save_path())
}

pub fn persist(data: &SaveData) {
    if let Err(e) = save_to(&save_path(), data) {
        warn!("save: write failed: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_path(tag: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("gc_test_{tag}_{}.json", std::process::id()));
        let _ = std::fs::remove_file(&p);
        p
    }

    #[test]
    fn roundtrip() {
        let p = tmp_path("roundtrip");
        let mut d = SaveData::default();
        d.meta.bank = 42;
        d.meta.perm = [1, 2, 0];
        d.run = Some(RunSnapshot {
            seed: 7,
            floor: 1,
            hp: 8,
            max_hp: 14,
            coins: 12,
            kills: 9,
            weapons: [0, 3],
            slot: 1,
            upgrades: vec![0; UPGRADE_COUNT],
            elapsed: 33.5,
            cleared: vec![1, 2],
            opened_chests: vec![4],
            boss_dead: false,
            hero: 0,
            layout: RUN_LAYOUT,
        });
        save_to(&p, &d).unwrap();
        let loaded = load_from(&p);
        assert_eq!(d, loaded);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn missing_file_defaults() {
        let p = tmp_path("missing");
        let d = load_from(&p);
        assert_eq!(d, SaveData::default());
    }

    #[test]
    fn corrupted_file_defaults() {
        let p = tmp_path("corrupt");
        std::fs::write(&p, "{ not json !!!").unwrap();
        let d = load_from(&p);
        assert_eq!(d, SaveData::default());
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn wrong_version_defaults() {
        let p = tmp_path("version");
        std::fs::write(&p, r#"{"version":99,"meta":{},"settings":{},"run":null}"#).unwrap();
        let d = load_from(&p);
        assert_eq!(d, SaveData::default());
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn legacy_window_preset_maps_to_supported_one() {
        let p = tmp_path("window_preset");
        // 1920x1080 is no longer offered in the settings menu
        std::fs::write(
            &p,
            r#"{"version":2,"meta":{"bank":5,"runs":1,"wins":0,"best_floor":1,"total_kills":3,"perm":[0,0,0]},"settings":{"volume":0.5,"window":[1920,1080],"shake":true,"fullscreen":true},"run":null}"#,
        )
        .unwrap();
        let d = load_from(&p);
        assert_eq!(d.settings.window, [1920, 1200]);
        assert!(d.settings.fullscreen);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn settings_without_fullscreen_default_to_windowed() {
        let p = tmp_path("fullscreen_default");
        std::fs::write(
            &p,
            r#"{"version":2,"meta":{"bank":5,"runs":1,"wins":0,"best_floor":1,"total_kills":3,"perm":[0,0,0]},"settings":{"volume":0.8,"window":[1280,720],"shake":true},"run":null}"#,
        )
        .unwrap();
        let d = load_from(&p);
        assert_eq!(d.meta.bank, 5);
        assert_eq!(d.settings.window, [1280, 720]);
        assert!(!d.settings.fullscreen);
        assert_eq!(d.settings.music_volume, default_music_volume());
        assert_eq!(d.settings.sfx_volume, default_sfx_volume());
        assert_eq!(d.settings.ambient_volume, default_ambient_volume());
        assert_eq!(d.settings.ui_volume, default_ui_volume());
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn new_audio_volumes_are_clamped_when_loaded() {
        let p = tmp_path("audio_volume_clamp");
        std::fs::write(
            &p,
            r#"{"version":2,"meta":{"bank":0,"runs":0,"wins":0,"best_floor":0,"total_kills":0,"perm":[0,0,0]},"settings":{"volume":0.5,"music_volume":1.4,"sfx_volume":-0.2,"ambient_volume":0.35,"ui_volume":0.7,"window":[1280,720],"shake":true},"run":null}"#,
        )
        .unwrap();
        let d = load_from(&p);
        assert_eq!(d.settings.music_volume, 1.0);
        assert_eq!(d.settings.sfx_volume, 0.0);
        assert_eq!(d.settings.ambient_volume, 0.35);
        assert_eq!(d.settings.ui_volume, 0.7);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn v1_save_migrates_to_v2_preserving_progress() {
        let p = tmp_path("migrate");
        // old v1 format: no ach block, no new meta counters
        std::fs::write(
            &p,
            r#"{"version":1,"meta":{"bank":77,"runs":3,"wins":1,"best_floor":2,"total_kills":40,"perm":[1,0,0]},"settings":{"volume":0.5,"window":[1280,720],"shake":true},"run":null}"#,
        )
        .unwrap();
        let d = load_from(&p);
        assert_eq!(d.version, SAVE_VERSION);
        assert_eq!(d.meta.bank, 77);
        assert_eq!(d.meta.runs, 3);
        assert_eq!(d.meta.total_kills, 40);
        assert_eq!(d.meta.perm, [1, 0, 0]);
        assert_eq!(d.meta.coins_total, 0);
        assert_eq!(d.ach.unlocked.len(), ACH_COUNT);
        assert!(d.ach.unlocked.iter().all(|&u| !u));
        let _ = std::fs::remove_file(&p);
    }
}
