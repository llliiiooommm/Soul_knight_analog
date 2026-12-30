//! Asset library: loads sprite sheets, parses the frame/tile/icon indexes
//! shipped with the Larchrow packs, gun crops, fonts and synthesized audio.
//! Frame indices are always derived from the pack metadata, never guessed.

use bevy::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Anim {
    pub indices: Vec<usize>,
    pub fps: f32,
    pub looping: bool,
}

#[derive(Clone)]
pub struct CharSprite {
    pub image: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
    pub anims: HashMap<String, Anim>,
}

pub type EffectSprite = CharSprite;

#[derive(Clone)]
pub struct TileSheet {
    pub image: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
    pub index: HashMap<String, usize>,
}

impl TileSheet {
    pub fn id(&self, name: &str) -> usize {
        *self
            .index
            .get(name)
            .unwrap_or_else(|| panic!("tile '{name}' missing from index"))
    }
}

#[derive(Resource)]
pub struct GameAssets {
    pub font: Handle<Font>,
    pub font_bold: Handle<Font>,
    pub chars: HashMap<String, CharSprite>,
    pub effects: HashMap<String, EffectSprite>,
    pub dungeon: TileSheet,
    pub cave: TileSheet,
    pub nature: TileSheet,
    // generated lighting textures (tools/gen_art.py)
    pub glow: Handle<Image>,
    pub shadow_n: Handle<Image>,
    pub shadow_w: Handle<Image>,
    pub vignette: Handle<Image>,
    pub icons: TileSheet,
    pub guns: Vec<Handle<Image>>,
    pub sfx: HashMap<String, Handle<AudioSource>>,
    // Free RPG UI Kit derived textures / icons
    pub ui_panel: Handle<Image>,
    pub ui_panel_wood: Handle<Image>,
    pub ui_button: Handle<Image>,
    pub ui_button_pressed: Handle<Image>,
    pub ui_bar_frame: Handle<Image>,
    pub ui_icons: HashMap<String, Handle<Image>>,
    // GTORAVERSE achievement icons
    pub ach_icons: HashMap<String, Handle<Image>>,
}

impl GameAssets {
    pub fn gun(&self, i: usize) -> Handle<Image> {
        self.guns[i % self.guns.len()].clone()
    }
    pub fn icon_atlas(&self, name: &str) -> (Handle<Image>, TextureAtlas) {
        (
            self.icons.image.clone(),
            TextureAtlas {
                layout: self.icons.layout.clone(),
                index: self.icons.id(name),
            },
        )
    }
}

// --- serde structures matching the pack JSON ---
#[derive(Deserialize)]
struct AnimEntry {
    name: String,
    fps: f32,
    #[serde(rename = "loop")]
    looping: bool,
    frame_rects: Vec<[u32; 4]>,
}

#[derive(Deserialize)]
struct CharEntry {
    name: String,
    sheet: String,
    animations: Vec<AnimEntry>,
}

#[derive(Deserialize)]
struct CharIndex {
    columns_per_sheet: u32,
    characters: Vec<CharEntry>,
}

#[derive(Deserialize)]
struct EffectEntry {
    name: String,
    frame_size: [u32; 2],
    sheet: String,
    animations: Vec<AnimEntry>,
}

#[derive(Deserialize)]
struct EffectIndex {
    effects: Vec<EffectEntry>,
}

/// `assets/` next to the executable if present, otherwise the repository one.
pub fn asset_root() -> std::path::PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("assets")))
        .filter(|d| d.is_dir())
        .unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets"))
}

fn read_meta(rel: &str) -> String {
    let path = asset_root().join(rel);
    std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "cannot read asset metadata {}: {e}. Run the game from the repository root.",
            path.display()
        )
    })
}

fn rects_to_anim(e: &AnimEntry, cols: u32, frame: u32) -> Anim {
    Anim {
        indices: e
            .frame_rects
            .iter()
            .map(|r| ((r[1] / frame) * cols + r[0] / frame) as usize)
            .collect(),
        fps: e.fps.max(0.1),
        looping: e.looping,
    }
}

pub const SFX_NAMES: &[&str] = &[
    "shoot_pistol",
    "shoot_smg",
    "shoot_shotgun",
    "shoot_rifle",
    "shoot_launcher",
    "shoot_magic",
    "enemy_shoot",
    "hit",
    "explosion",
    "hurt",
    "enemy_die",
    "dash",
    "door_close",
    "door_open",
    "chest_open",
    "stairs",
    "coin",
    "heal",
    "upgrade",
    "click",
    "boss_roar",
    "victory",
    "defeat",
];

pub fn setup_assets(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let font = server.load("Public_Pixel_Font_1_24/PublicPixel.ttf");
    let font_bold = server.load("Public_Pixel_Font_1_24/PublicPixel.ttf");

    // characters
    let ci: CharIndex = serde_json::from_str(&read_meta(
        "larchrow-16x16-characters-monsters/animation_index.json",
    ))
    .expect("characters animation_index.json is malformed");
    let mut chars = HashMap::new();
    for c in ci.characters {
        let layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(16),
            ci.columns_per_sheet,
            16,
            None,
            None,
        ));
        let anims = c
            .animations
            .iter()
            .map(|a| (a.name.clone(), rects_to_anim(a, ci.columns_per_sheet, 16)))
            .collect();
        chars.insert(
            c.name.clone(),
            CharSprite {
                image: server.load(format!("larchrow-16x16-characters-monsters/{}", c.sheet)),
                layout,
                anims,
            },
        );
    }

    // effects
    let ei: EffectIndex = serde_json::from_str(&read_meta(
        "larchrow-16x16-effects-projectiles/animation_index.json",
    ))
    .expect("effects animation_index.json is malformed");
    let mut effects = HashMap::new();
    for e in ei.effects {
        let fw = e.frame_size[0];
        let fh = e.frame_size[1];
        // per-effect sheets: 8 frame columns, one row per animation
        let layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(fw, fh),
            8,
            e.animations.len() as u32,
            None,
            None,
        ));
        let anims = e
            .animations
            .iter()
            .map(|a| (a.name.clone(), rects_to_anim(a, 8, fw)))
            .collect();
        effects.insert(
            e.name.clone(),
            EffectSprite {
                image: server.load(format!("larchrow-16x16-effects-projectiles/{}", e.sheet)),
                layout,
                anims,
            },
        );
    }

    // tile sheets (16 columns)
    let dungeon = load_tilesheet(
        &server,
        &mut layouts,
        "larchrow-16x16-dungeon-tileset/Tilesheets/larchrow_dungeon_16x16.png",
        "larchrow-16x16-dungeon-tileset/tile_index.csv",
        16,
        23,
    );
    let cave = load_tilesheet(
        &server,
        &mut layouts,
        "larchrow-village-cave-tileset/Tilesheets/larchrow_village_cave_16x16.png",
        "larchrow-village-cave-tileset/tile_index.csv",
        16,
        11,
    );
    let nature = load_tilesheet(
        &server,
        &mut layouts,
        "larchrow-pixel-tileset/Tilesheets/larchrow_tileset_16x16.png",
        "larchrow-pixel-tileset/tile_index.csv",
        16,
        10,
    );
    // recoloured enemy and boss sheets share the frames of their base sprite
    for (name, base) in [
        ("pyro", "mage"),
        ("assassin", "rogue"),
        ("necro", "elder"),
        ("sniper", "archer"),
        ("priest", "villager"),
        ("bomber", "rat"),
        ("dark_slime", "slime"),
        ("b_golem", "golem"),
        ("b_queen", "spider"),
        ("b_king", "skeleton"),
        ("b_wolf", "wolf"),
        ("b_arch", "mage"),
    ] {
        let mut sprite: CharSprite = chars[base].clone();
        sprite.image = server.load(format!("game/chars/{name}.png"));
        chars.insert(name.to_string(), sprite);
    }
    // the mimic is a chest tile that fights: register it like a character
    let frames = |names: &[&str], fps: f32, looping: bool| Anim {
        indices: names.iter().map(|n| dungeon.id(n)).collect(),
        fps,
        looping,
    };
    chars.insert(
        "mimic".to_string(),
        CharSprite {
            image: dungeon.image.clone(),
            layout: dungeon.layout.clone(),
            anims: HashMap::from([
                ("idle".to_string(), frames(&["mimic"], 1.0, true)),
                (
                    "move".to_string(),
                    frames(&["mimic", "mimic_f1"], 6.0, true),
                ),
                ("hit".to_string(), frames(&["mimic_f1"], 8.0, false)),
                ("death".to_string(), frames(&["mimic_f1"], 6.0, false)),
            ]),
        },
    );
    let icons = load_icon_sheet(
        &server,
        &mut layouts,
        "larchrow-rpg-item-icons/Spritesheet/larchrow_rpg_icons_16x16.png",
        "larchrow-rpg-item-icons/icon_index.csv",
    );

    let guns = (0..33)
        .map(|i| server.load(format!("game/guns/gun_{i:02}.png")))
        .collect();

    let mut sfx: HashMap<String, Handle<AudioSource>> = SFX_NAMES
        .iter()
        .map(|n| (n.to_string(), server.load(format!("audio/{n}.wav"))))
        .collect();
    // Lo-Fi Lo-Fantasy pack (converted WAV) overrides / extends procedural sfx
    for (stem, handle) in load_dir_audio(&server, "game/sfx") {
        sfx.insert(stem, handle);
    }
    let ui_icons = load_dir_images(&server, "game/ui");
    let ach_icons = load_dir_images(&server, "game/ach");
    let ui_panel = server.load("game/ui/panel_navy.png");
    let ui_panel_wood = server.load("game/ui/panel_wood.png");
    let ui_button = server.load("game/ui/button.png");
    let ui_button_pressed = server.load("game/ui/button_pressed.png");
    let ui_bar_frame = server.load("game/ui/bar_frame.png");

    commands.insert_resource(GameAssets {
        font,
        font_bold,
        chars,
        effects,
        dungeon,
        cave,
        nature,
        glow: server.load("game/fx/glow.png"),
        shadow_n: server.load("game/fx/shadow_n.png"),
        shadow_w: server.load("game/fx/shadow_w.png"),
        vignette: server.load("game/fx/vignette.png"),
        icons,
        guns,
        sfx,
        ui_panel,
        ui_panel_wood,
        ui_button,
        ui_button_pressed,
        ui_bar_frame,
        ui_icons,
        ach_icons,
    });
}

/// load every .wav in an assets subdir, keyed by file stem
fn load_dir_audio(server: &AssetServer, dir: &str) -> HashMap<String, Handle<AudioSource>> {
    let mut out = HashMap::new();
    if let Ok(rd) = std::fs::read_dir(asset_root().join(dir)) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()) == Some("wav") {
                if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                    out.insert(stem.to_string(), server.load(format!("{dir}/{stem}.wav")));
                }
            }
        }
    }
    out
}

/// load every .png in an assets subdir, keyed by file stem
fn load_dir_images(server: &AssetServer, dir: &str) -> HashMap<String, Handle<Image>> {
    let mut out = HashMap::new();
    if let Ok(rd) = std::fs::read_dir(asset_root().join(dir)) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()) == Some("png") {
                if let Some(name) = p.file_name().and_then(|s| s.to_str()) {
                    out.insert(name.to_string(), server.load(format!("{dir}/{name}")));
                }
            }
        }
    }
    out
}

fn load_tilesheet(
    server: &AssetServer,
    layouts: &mut Assets<TextureAtlasLayout>,
    image: &str,
    csv: &str,
    cols: u32,
    rows: u32,
) -> TileSheet {
    let layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(16),
        cols,
        rows,
        None,
        None,
    ));
    let mut index = HashMap::new();
    for line in read_meta(csv).lines().skip(1) {
        let p: Vec<&str> = line.split(',').collect();
        if p.len() >= 4 {
            if let (Ok(c), Ok(r)) = (p[2].parse::<u32>(), p[3].parse::<u32>()) {
                index.insert(p[1].to_string(), (r * cols + c) as usize);
            }
        }
    }
    TileSheet {
        image: server.load(image),
        layout,
        index,
    }
}

fn load_icon_sheet(
    server: &AssetServer,
    layouts: &mut Assets<TextureAtlasLayout>,
    image: &str,
    csv: &str,
) -> TileSheet {
    let layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(16),
        16,
        20,
        None,
        None,
    ));
    let mut index = HashMap::new();
    for line in read_meta(csv).lines().skip(1) {
        let p: Vec<&str> = line.split(',').collect();
        if p.len() >= 5 {
            if let (Ok(x), Ok(y)) = (p[3].parse::<u32>(), p[4].parse::<u32>()) {
                index.insert(p[1].to_string(), ((y / 16) * 16 + x / 16) as usize);
            }
        }
    }
    TileSheet {
        image: server.load(image),
        layout,
        index,
    }
}
