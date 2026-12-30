//! Persistent save data (XDG data dir), versioned and corruption-safe.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const SAVE_VERSION: u32 = 2;
pub const UPGRADE_COUNT: usize = 15;
pub const PERM_COUNT: usize = 3;
pub const ACH_COUNT: usize = 28;
/// enemy kinds followed by the five bosses
pub const BESTIARY_SIZE: usize = 24;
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
    /// day number of a daily run, 0 for a normal one
    #[serde(default)]
    pub daily: u32,
}

#[derive(Resource, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Settings {
    pub volume: f32,
    pub window: [u32; 2],
    pub shake: bool,
    #[serde(default)]
    pub fullscreen: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            volume: 0.8,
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
    #[serde(default)]
    pub difficulty: u8,
    #[serde(default)]
    pub rescued: u32,
    #[serde(default)]
    pub mimics: u32,
    #[serde(default)]
    pub relics_found: u32,
    /// floors cleared without damage
    #[serde(default)]
    pub flawless: u32,
    #[serde(default)]
    pub minecart_coins: u32,
    #[serde(default)]
    pub secrets: u32,
    #[serde(default)]
    pub deals: u32,
    #[serde(default)]
    pub daily_runs: u32,
    #[serde(default)]
    pub hard_wins: u32,
    #[serde(default)]
    pub quests_claimed: Vec<usize>,
    #[serde(default)]
    pub skin: usize,
    #[serde(default)]
    pub skins_owned: Vec<usize>,
    #[serde(default)]
    pub bestiary: Vec<u32>,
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
    #[serde(default)]
    pub relics: Vec<u8>,
    #[serde(default)]
    pub daily: u32,
    #[serde(default)]
    pub difficulty: u8,
    #[serde(default)]
    pub cursed: bool,
    #[serde(default)]
    pub deal: bool,
    #[serde(default)]
    pub revived: bool,
    /// player world position on the floor (floor checkpoint restore);
    /// None for older saves -> start room centre
    #[serde(default)]
    pub pos: Option<[f32; 2]>,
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

/// Copy an unreadable/corrupt save aside before falling back to defaults, so
/// progress is never silently lost. Returns the backup path on success.
fn backup_corrupt(path: &Path) -> Option<PathBuf> {
    let mut bak = path.as_os_str().to_owned();
    bak.push(".bak");
    let bak = PathBuf::from(bak);
    match std::fs::copy(path, &bak) {
        Ok(_) => {
            warn!(
                "save: original file kept as {} for manual recovery",
                bak.display()
            );
            Some(bak)
        }
        Err(e) => {
            warn!("save: cannot back up {}: {e}", path.display());
            None
        }
    }
}

pub fn load_from(path: &Path) -> SaveData {
    let raw = match std::fs::read_to_string(path) {
        Ok(r) => r,
        Err(e) => {
            if e.kind() != std::io::ErrorKind::NotFound {
                warn!("save: cannot read {}: {e}; using defaults", path.display());
                backup_corrupt(path);
            }
            return SaveData::default();
        }
    };
    match serde_json::from_str::<SaveData>(&raw) {
        Ok(mut d) if d.version == SAVE_VERSION || d.version == 1 => {
            // migrate v1 -> v2: new fields already defaulted by serde
            d.version = SAVE_VERSION;
            d.settings.volume = d.settings.volume.clamp(0.0, 1.0);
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
            d.meta.difficulty = d.meta.difficulty.min(2);
            d.meta.skin = d.meta.skin.min(crate::quests::SKINS.len() - 1);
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
            backup_corrupt(path);
            SaveData::default()
        }
        Err(e) => {
            warn!("save: corrupted file ({}), using defaults", e);
            backup_corrupt(path);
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
            relics: vec![],
            daily: 0,
            difficulty: 0,
            cursed: false,
            deal: false,
            revived: false,
            pos: None,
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
        let _ = std::fs::remove_file(
            p.with_file_name(format!("{}.bak", p.file_name().unwrap().to_string_lossy())),
        );
    }

    fn bak_of(p: &Path) -> PathBuf {
        let mut s = p.as_os_str().to_owned();
        s.push(".bak");
        PathBuf::from(s)
    }

    #[test]
    fn corrupted_file_is_backed_up_and_recoverable() {
        let p = tmp_path("corrupt_backup");
        let broken = "{ not json !!!";
        std::fs::write(&p, broken).unwrap();
        let d = load_from(&p);
        assert_eq!(d, SaveData::default());
        // the original bytes survive next to the save for manual recovery
        let bak = bak_of(&p);
        assert_eq!(std::fs::read_to_string(&bak).unwrap(), broken);
        // restoring the backup over the save works once it is repaired
        let mut good = SaveData::default();
        good.meta.bank = 123;
        save_to(&bak, &good).unwrap();
        std::fs::copy(&bak, &p).unwrap();
        assert_eq!(load_from(&p).meta.bank, 123);
        let _ = std::fs::remove_file(&p);
        let _ = std::fs::remove_file(&bak);
    }

    #[test]
    fn unreadable_utf8_save_is_backed_up_before_defaults() {
        let p = tmp_path("invalid_utf8_backup");
        let bytes = [0xff, 0xfe, 0x00, 0x7b];
        std::fs::write(&p, bytes).unwrap();
        assert_eq!(load_from(&p), SaveData::default());
        assert_eq!(std::fs::read(bak_of(&p)).unwrap(), bytes);
        let _ = std::fs::remove_file(&p);
        let _ = std::fs::remove_file(bak_of(&p));
    }

    #[test]
    fn unknown_version_is_backed_up() {
        let p = tmp_path("version_backup");
        let raw = r#"{"version":99,"meta":{},"settings":{},"run":null}"#;
        std::fs::write(&p, raw).unwrap();
        let d = load_from(&p);
        assert_eq!(d, SaveData::default());
        assert_eq!(std::fs::read_to_string(bak_of(&p)).unwrap(), raw);
        let _ = std::fs::remove_file(&p);
        let _ = std::fs::remove_file(bak_of(&p));
    }

    #[test]
    fn wrong_version_defaults() {
        let p = tmp_path("version");
        std::fs::write(&p, r#"{"version":99,"meta":{},"settings":{},"run":null}"#).unwrap();
        let d = load_from(&p);
        assert_eq!(d, SaveData::default());
        let _ = std::fs::remove_file(&p);
        let _ = std::fs::remove_file(bak_of(&p));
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
