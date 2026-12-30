# Audio asset inventory

Audit date: 2026-12-30. Durations, codecs, channel counts, sample rates, bit
depths and file sizes below were read from the local files with `ffprobe`.
Original pack files were not edited. Runtime OGG files are converted copies.

## Runtime music and ambience

The installed audio system chooses one track from game state: menu screens use
the menu theme, the shop uses the town theme, exploration uses the dungeon
theme, enemy encounters use the battle theme, and bosses use the boss theme.
Track changes crossfade over 0.8 seconds. The dungeon ambience loops during
gameplay and pauses with the game. Combat SFX pause with gameplay; UI sounds
remain available in pause and upgrade screens.

| Runtime file | Source | Duration | Runtime format | Runtime size |
|---|---|---:|---|---:|
| `game/music/menu.ogg` | `Peace of a Journey` | 131.61 s | Vorbis, 44.1 kHz, stereo | 2,496,933 B |
| `game/music/town.ogg` | `Streets of the Common` | 97.26 s | Vorbis, 44.1 kHz, stereo | 1,766,363 B |
| `game/music/dungeon.ogg` | `Unknown Echoes` | 105.00 s | Vorbis, 44.1 kHz, stereo | 1,556,079 B |
| `game/music/battle.ogg` | `Familiar Obstacles` | 176.25 s | Vorbis, 44.1 kHz, stereo | 3,476,547 B |
| `game/music/boss.ogg` | `Great Conquerors` | 172.39 s | Vorbis, 44.1 kHz, stereo | 3,173,080 B |
| `game/music/dungeon_ambience.ogg` | CC0 `dungeon_loop` (source s08, JaggedStone) | 94.31 s | Vorbis, 48 kHz, stereo | 1,300,174 B |

The five full music tracks are from **A Heroic Journey** by cattus. Their
original WAV masters are stereo PCM, 44.1 kHz / 24-bit. The runtime OGGs were
encoded with FFmpeg libvorbis quality 5. Original WAV sizes range from 25.7 MB
to 46.6 MB; the selected OGGs total about 12 MB. The ambience source is stereo
PCM, 48 kHz / 16-bit, 18,107,516 B; its OGG is 1,300,174 B.

All sizes above are exact `ffprobe` output. The town track is Vorbis at 44.1 kHz
stereo and was encoded with the same command/quality as the other cattus tracks.

## Supplied full music packs

### A Heroic Journey — cattus

The folder contains 20 WAV files and one license document (620.40 MiB total).
All WAVs are stereo PCM, 44.1 kHz / 24-bit. The page and supplied terms allow
use in free and commercial games; credit is optional. Standalone redistribution
and Content ID registration are disallowed. Only the five listed runtime tracks
are included in the game bundle.

| Source file | Duration | WAV size | Runtime use |
|---|---:|---:|---|
| 1. Main theme (Peace of a Journey) | 131.61 s | 34,826,908 B | Menu |
| 2. Town theme (Streets of the Common) | 97.26 s | 25,736,620 B | Shop |
| 3. Exploration Theme (Off the Horizon) | 71.61 s | 18,950,910 B | Not used; no outdoor/forest state exists in the current state machine |
| 4. Dungeon Theme (Unknown Echoes) | 105.00 s | 27,785,130 B | Dungeon |
| 5. Normal Battle Theme (Familiar Obstacles) | 176.25 s | 46,637,882 B | Regular combat |
| 6. Boss Battle Theme (Great Conquerors) | 172.39 s | 45,617,688 B | Boss combat |
| 7. Emotional Theme (Sentimental Wishes) | 150.00 s | 39,692,132 B | Not used; no story/cutscene state exists |
| Short cue: Death Sounds - Failed Steps | 5.62 s | 1,490,510 B | Not used; current defeat cue is a project-generated SFX |
| Short cue: Level Up & Quest Completed - Succesful Tromebone | 7.50 s | 1,986,638 B | Not used; current victory/upgrade feedback is a project-generated SFX |
| 11 separated stems | 71.61–176.25 s | 18,950,910–46,645,636 B each | Not used; retained as source material |

### Loops wav — AlkaKrab

Nine stereo PCM WAV files, 44.1 kHz / 16-bit, plus a local license PDF (144.03
MiB total). Track WAV sizes range from 2.46 MB to 28.22 MB. They are not loaded
or placed in the Linux package because the supplied license text asks users of
open-source games to contact the author for permission.

| Source file | Duration | WAV size |
|---|---:|---:|
| Whispers of the Abyss (Loop) | 160.00 s | 28,224,734 B |
| Shadowforge Convergence (Intro) | 13.95 s | 2,462,126 B |
| Shadowforge Convergence (After Intro) | 89.30 s | 15,753,666 B |
| Shadowforge Convergence (Loop) | 89.30 s | 15,753,666 B |
| Eclipsed Desolation (Loop) | 132.00 s | 23,285,530 B |
| Cursed Citadel (Intro) | 33.60 s | 5,927,770 B |
| Cursed Citadel (After Intro & Loop) | 92.80 s | 16,370,654 B |
| Dread March (Loop) | 116.57 s | 20,563,930 B |
| Veil of Eternal Nightfall (Loop) | 106.67 s | 18,816,730 B |

## Sound-effect packs

| Pack | Files and technical details | Runtime selection |
|---|---|---|
| 800 Game Sound Effects | 800 WAV files, 48 kHz / 16-bit / stereo, 19 categories. The collection license says every included WAV and collection edit is CC0 1.0. Filenames include duration and source ID. | One short magic projectile for `enemy_shoot.wav` and a 94.31-second dungeon ambience converted to OGG. Other files stay outside runtime. |
| Lo-Fi Lo-Fantasy SFX Pack | 55 WAV + 55 OGG, 48 kHz / 24-bit per supplied README; CC0 1.0. | 19 selected effects converted by `tools/build_ui_sfx.py` to mono 44.1 kHz / 16-bit WAV. |
| Project-generated SFX | 23 WAV files, mono PCM 22.05 kHz / 16-bit. | Fallback shots, doors, pickups, victory/defeat and other short events. |

### Current runtime SFX files

`assets/game/sfx/` is loaded by file stem and overrides same-named fallback WAVs.
The runtime overrides comprise nineteen Lo-Fi conversions and one CC0 magic-shot
effect. Their measured output metadata is:

| File | Duration | Size |
|---|---:|---:|
| `achievement.wav` | 5.70 s | 502,438 B |
| `boss_roar.wav` | 6.86 s | 604,792 B |
| `cancel.wav` | 1.00 s | 88,278 B |
| `chest_open.wav` | 0.40 s | 35,658 B |
| `click.wav` | 2.00 s | 176,478 B |
| `coin.wav` | 1.22 s | 107,682 B |
| `dash.wav` | 0.51 s | 44,964 B |
| `door_close.wav` | 1.35 s | 118,916 B |
| `door_open.wav` | 1.70 s | 150,082 B |
| `enemy_die.wav` | 1.26 s | 110,804 B |
| `enemy_shoot.wav` | 0.70 s | 61,494 B |
| `explosion.wav` | 4.00 s | 352,878 B |
| `heal.wav` | 1.68 s | 148,218 B |
| `hit.wav` | 0.39 s | 34,786 B |
| `hurt.wav` | 0.51 s | 45,000 B |
| `hover.wav` | 0.50 s | 44,178 B |
| `shoot_magic.wav` | 2.05 s | 180,500 B |
| `stairs.wav` | 1.44 s | 126,994 B |
| `summon.wav` | 4.00 s | 352,878 B |
| `upgrade.wav` | 2.87 s | 253,012 B |

All are mono PCM 44.1 kHz / 16-bit. `enemy_shoot.wav` is a CC0 short magic
projectile sound from the 800 Game Sound Effects pack. It replaces a previous
sword-slash mapping that did not match a ranged attack. The generation procedure for this file is recorded in
`tools/build_ui_sfx.py`.

The generated fallback directory contains: `boss_roar.wav` (0.60 s),
`chest_open.wav` (0.26 s), `click.wav` (0.04 s), `coin.wav` (0.14 s),
`dash.wav` (0.16 s), `defeat.wav` (0.71 s), `door_close.wav` (0.18 s),
`door_open.wav` (0.15 s), `enemy_die.wav` (0.25 s), `enemy_shoot.wav` (0.08 s),
`explosion.wav` (0.50 s), `heal.wav` (0.20 s), `hit.wav` (0.06 s),
`hurt.wav` (0.20 s), `shoot_launcher.wav` (0.25 s), `shoot_magic.wav` (0.18 s),
`shoot_pistol.wav` (0.09 s), `shoot_rifle.wav` (0.12 s),
`shoot_shotgun.wav` (0.22 s), `shoot_smg.wav` (0.06 s), `stairs.wav` (0.36 s),
`upgrade.wav` (0.32 s) and `victory.wav` (0.66 s). These 23 files are all mono
PCM 22.05 kHz / 16-bit.

## Playback and verification limits

Bevy 0.16.1 is configured with its WAV and Vorbis decoders. `ffprobe` confirmed
that the converted runtime OGG files are Vorbis and that WAV runtime files are
PCM with the metadata listed above. Music is selected from the current
`GameState` and whether enemies or a boss are present; music, ambience, and
gameplay SFX pause in the pause/upgrade screens. Track transitions crossfade,
and the volume mixer applies Master × category.

No audio listening or playback tool was exposed in this environment, so the
tracks were not audibly reviewed here. The state assignments use the pack
composer’s descriptions and the game’s actual menu/shop/dungeon/combat states;
subjective mix, loop seams and final loudness still need a human listening pass.
