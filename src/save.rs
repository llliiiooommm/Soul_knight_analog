//! Persistent save data (XDG data dir), versioned and corruption-safe.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const SAVE_VERSION: u32 = 1;
pub const UPGRADE_COUNT: usize = 10;
pub const PERM_COUNT: usize = 3;

#[derive(Resource, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Settings {
    pub volume: f32,
    pub window: [u32; 2],
    pub shake: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            volume: 0.8,
            window: [1280, 720],
            shake: true,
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
}

#[derive(Resource, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SaveData {
    pub version: u32,
    pub meta: Meta,
    pub settings: Settings,
    pub run: Option<RunSnapshot>,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            meta: Meta::default(),
            settings: Settings::default(),
            run: None,
        }
    }
}

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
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
        Ok(mut d) if d.version == SAVE_VERSION => {
            d.settings.volume = d.settings.volume.clamp(0.0, 1.0);
            if d.settings.window[0] < 320 || d.settings.window[1] < 200 {
                d.settings.window = Settings::default().window;
            }
            if let Some(r) = &mut d.run {
                if r.upgrades.len() != UPGRADE_COUNT {
                    r.upgrades = vec![0; UPGRADE_COUNT];
                }
                r.slot = r.slot.min(1);
                r.weapons = [r.weapons[0].min(5), r.weapons[1].min(5)];
            }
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
}
