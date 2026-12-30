# Asset inventory

Audit date: 2026-12-30. This inventory covers the files present under `assets/`.
Runtime entries are listed separately in [`../assets/ASSET_CATALOG.md`](../assets/ASSET_CATALOG.md).

## Runtime-ready packs

| Pack | Local contents | Technical notes | Use in Gunpowder Crypt |
|---|---:|---|---|
| Larchrow 16x16 Characters & Monsters | 235 files, 2.05 MiB | 18 characters, 122 animations / 356 frames. Indexed JSON gives frame rectangles, FPS and loop flags. Character sheets use 16×16 frames; binary alpha. | Player, NPC and enemy sprite sheets. The game reads the supplied JSON index rather than guessing frame positions. |
| Larchrow 16x16 Dungeon Tileset | 327 files, 0.73 MiB | 16×16 grid; runtime atlas is 256×368 (16 columns × 23 rows), binary alpha. CSV and JSON indexes, animated tiles, Tiled and Godot data included. | Catacomb and crypt floor/wall/prop tiles, doors, loot and traps. |
| Larchrow 16x16 Effects & Projectiles | 243 files, 1.48 MiB | 31 effects, 63 animations / 270 frames. Most frames are 16×16; large explosion and level-up effects are 32×32. Binary alpha and indexed frame rectangles. | Projectile, hit, explosion, slash, healing, status and pickup effects. |
| Larchrow Village & Cave Expansion | 16 files, 0.33 MiB | 16×16 tiles; runtime atlas is 256×176 (16×11). CSV/JSON indexes and example map metadata. | Cave and village/cave biome tile atlas. |
| Larchrow RPG Item Icons | 499 files, 0.71 MiB | 16×16 icons; runtime atlas is 256×320 (16×20), with 239 indexed entries. | Weapon, item and pickup icons. |
| AystarGames 16x16 Pixel Art Guns & Weapons | 1 source sheet plus 33 derived crops | Source sheet is 108×108 RGBA with binary alpha. Crops range from 6×5 to 16×16 and are listed in `assets/game/guns/gun_manifest.csv`. | Held/ground gun sprites. The official page identifies the pack as CC0. |
| GTORAVERSE Achievement Icon Pack | 277 files, 1.68 MiB | 273 PNGs plus TexturePacker metadata and PSD; source pack contains 8×8, 16×16 and 32×32 variants. Runtime copies are individual transparent PNG icons. | Achievement badges, chests, medals, crowns, hearts, coins and trophies. |
| Free RPG UI Kit by chunkcraft | 107 files, 0.06 MiB | 105 PNGs plus local README and license; panels/buttons use pixel-art textures. | Derived panels, buttons, bars and inventory/UI icons under `assets/game/ui/`. |
| Public Pixel Font by GGBot | 7 files, 0.70 MiB | TTF/OTF/WOFF/WOFF2 and glyph reference. | UI uses `PublicPixel.ttf`; local license is CC0 1.0 and includes Cyrillic glyphs. |
| Lo-Fi Lo-Fantasy SFX Pack by Chris Lucas (oGnomo) | 112 files, 25.63 MiB | 55 WAV + 55 OGG, plus preview and license text; WAV/OGG are 48 kHz, 24-bit. | Selected normalized WAV effects are present as runtime copies under `assets/game/sfx/`. The supplied README states CC0 1.0. |
| A Heroic Journey by cattus | 21 files, 620.40 MiB | 20 WAV files: seven full tracks, short cues and separated stems; 44.1 kHz / 24-bit per supplied terms. | Five selected full tracks are converted to runtime OGGs: menu, town/shop, dungeon, normal battle and boss. Other originals/stems stay outside the runtime subset. |
| 800 Game Sound Effects | 802 files, 400.16 MiB | 800 WAV + README + license list, organized into 19 categories. Files are 48 kHz / 16-bit stereo; filenames document duration and source IDs. | One 94-second CC0 dungeon ambience is converted to `assets/game/music/dungeon_ambience.ogg`. Other recordings are not loaded. |

## Present but not currently loaded by the game

| Pack | Local contents | Notes |
|---|---:|---|
| Larchrow Pixel Dungeon & Overworld Tileset | 16 files, 0.33 MiB | 16×16 overworld and dungeon atlas with names, palette and example map. Reserve pack; current code loads the dedicated dungeon and village/cave atlases. |
| Loops wav (AlkaKrab) | 10 files, 144.03 MiB | Nine WAV tracks plus a local license PDF. The license text says open-source games need direct permission, so none of these tracks are part of runtime or the Linux package. |
| `assets/audio/` | 23 WAV files, 0.24 MiB | Small game/UI sounds produced by the project’s `tools/gen_audio.py` script; loaded as fallback effects. |
| `assets/fonts/` | 2 TTF files, 1.20 MiB | Noto Sans regular/bold reserve fonts; not used by the current UI. |

The 800-game SFX pack and the original music folders are retained as source assets. The release procedure copies only selected, used runtime files and license notices, rather than bundling the whole downloaded pack folders.

## Repository-wide format scan

The recursive scan found PNG/GIF image material, WAV/OGG audio, JSON/CSV/Tiled metadata, Godot resources, font files, PDFs, source scripts, palettes and pack documentation. Pixel-art runtime atlases inspected directly are 16-pixel grid assets with binary transparency; the UI kit panels are opaque. The game configures Bevy’s image plugin for nearest-neighbor sampling.

The brief’s example names `Pixelwright Top-Down Heroes`, `Pixelwright Fantasy Creatures`, `Pixelwright Pixel Magic Effects`, `Tiny Dungeon Tileset LITE`, `Pixelwright Overworld Tileset Starter`, and a separate “dark fantasy tracks” folder were not present in the scanned asset tree. The installed Larchrow packs above provide the corresponding characters, monsters, effects and environments.

## Licensing notes

Verified local terms and official author pages are summarized in [`THIRD_PARTY_ASSETS.md`](THIRD_PARTY_ASSETS.md). The runtime music files are encoded copies of the supplied tracks, not new compositions. Asset sources remain unchanged.
