#!/usr/bin/env python3
"""Build a small, license-documented Linux folder with runtime assets only."""

from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import tempfile
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
DEFAULT_OUTPUT = ROOT / "dist" / "linux-x86_64" / "GunpowderCrypt"


def copy_file(source: Path, destination: Path, stage: Path) -> None:
    if not source.is_file():
        raise FileNotFoundError(f"required runtime asset is missing: {source}")
    target = stage / destination
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(source, target)


def copy_directory_files(source: Path, destination: Path, suffix: str, stage: Path) -> None:
    files = sorted(source.glob(f"*{suffix}"))
    if not files:
        raise FileNotFoundError(f"no {suffix} files found in {source}")
    for path in files:
        copy_file(path, destination / path.name, stage)


def stage_assets(stage: Path) -> None:
    assets = ROOT / "assets"

    copy_file(
        assets / "Public_Pixel_Font_1_24" / "PublicPixel.ttf",
        Path("assets/Public_Pixel_Font_1_24/PublicPixel.ttf"),
        stage,
    )

    char_root = assets / "larchrow-16x16-characters-monsters"
    char_index_path = char_root / "animation_index.json"
    copy_file(
        char_index_path,
        Path("assets/larchrow-16x16-characters-monsters/animation_index.json"),
        stage,
    )
    char_index = json.loads(char_index_path.read_text(encoding="utf-8"))
    for character in char_index["characters"]:
        relative = Path(character["sheet"])
        copy_file(
            char_root / relative,
            Path("assets/larchrow-16x16-characters-monsters") / relative,
            stage,
        )

    effect_root = assets / "larchrow-16x16-effects-projectiles"
    effect_index_path = effect_root / "animation_index.json"
    copy_file(
        effect_index_path,
        Path("assets/larchrow-16x16-effects-projectiles/animation_index.json"),
        stage,
    )
    effect_index = json.loads(effect_index_path.read_text(encoding="utf-8"))
    for effect in effect_index["effects"]:
        relative = Path(effect["sheet"])
        copy_file(
            effect_root / relative,
            Path("assets/larchrow-16x16-effects-projectiles") / relative,
            stage,
        )

    fixed_assets = [
        "larchrow-16x16-dungeon-tileset/Tilesheets/larchrow_dungeon_16x16.png",
        "larchrow-16x16-dungeon-tileset/tile_index.csv",
        "larchrow-village-cave-tileset/Tilesheets/larchrow_village_cave_16x16.png",
        "larchrow-village-cave-tileset/tile_index.csv",
        "larchrow-rpg-item-icons/Spritesheet/larchrow_rpg_icons_16x16.png",
        "larchrow-rpg-item-icons/icon_index.csv",
    ]
    for relative in fixed_assets:
        copy_file(assets / relative, Path("assets") / relative, stage)

    copy_directory_files(
        assets / "game/guns", Path("assets/game/guns"), ".png", stage
    )
    copy_directory_files(
        assets / "game/sfx", Path("assets/game/sfx"), ".wav", stage
    )
    copy_directory_files(assets / "game/ui", Path("assets/game/ui"), ".png", stage)
    copy_directory_files(
        assets / "game/ach", Path("assets/game/ach"), ".png", stage
    )
    copy_directory_files(assets / "audio", Path("assets/audio"), ".wav", stage)
    copy_directory_files(
        assets / "game/music", Path("assets/game/music"), ".ogg", stage
    )


def stage_notices(stage: Path) -> None:
    licenses = {
        "larchrow-characters.txt": "larchrow-16x16-characters-monsters/LICENSE.txt",
        "larchrow-dungeon.txt": "larchrow-16x16-dungeon-tileset/LICENSE.txt",
        "larchrow-effects.txt": "larchrow-16x16-effects-projectiles/LICENSE.txt",
        "larchrow-village-cave.txt": "larchrow-village-cave-tileset/LICENSE.txt",
        "larchrow-item-icons.txt": "larchrow-rpg-item-icons/LICENSE.txt",
        "chunkcraft-ui.txt": "free_rpg_ui_kit_base/LICENSE.txt",
        "public-pixel-font.txt": "Public_Pixel_Font_1_24/License.txt",
        "lo-fi-fantasy-sfx.txt": "Lo-Fi Lo-Fantasy SFX Pack/README_[EN]_[BR].txt",
        "cattus-music.txt": "A Heroic Journey - Free Orchestral RPG Music Pack (+ Stems)/README_LICENSE.txt",
        "800-game-sfx-cc0.txt": "800-game-sound-effects/LICENSES.txt",
    }
    notice_dir = stage / "licenses"
    notice_dir.mkdir(parents=True, exist_ok=True)
    for destination, relative in licenses.items():
        copy_file(ROOT / "assets" / relative, Path("licenses") / destination, stage)

    copy_file(ROOT / "LICENSE", Path("LICENSE"), stage)
    copy_file(
        ROOT / "docs/THIRD_PARTY_ASSETS.md",
        Path("THIRD_PARTY_ASSETS.md"),
        stage,
    )


def write_launcher(stage: Path) -> None:
    launcher = stage / "run.sh"
    launcher.write_text(
        "#!/usr/bin/env bash\n"
        "set -euo pipefail\n"
        'ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"\n'
        'exec "$ROOT/gunpowder_crypt" "$@"\n',
        encoding="utf-8",
    )
    launcher.chmod(0o755)
    (stage / "README.txt").write_text(
        "Gunpowder Crypt — Linux x86_64\n\n"
        "Run ./run.sh. The folder must stay intact so the game can read ./assets.\n"
        "Saves are stored under $XDG_DATA_HOME/gunpowder_crypt/ (or ~/.local/share).\n"
        "Controls: WASD, mouse/left click, F or right click, Space, E, Q/wheel, Esc, M.\n"
        "Third-party terms and credits: THIRD_PARTY_ASSETS.md and licenses/.\n",
        encoding="utf-8",
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--output",
        type=Path,
        default=DEFAULT_OUTPUT,
        help=f"new output folder (default: {DEFAULT_OUTPUT})",
    )
    args = parser.parse_args()
    output = args.output.expanduser().resolve()
    if output.exists():
        raise SystemExit(f"refusing to overwrite existing release folder: {output}")

    subprocess.run(["cargo", "build", "--release"], cwd=ROOT, check=True)
    binary = ROOT / "target/release/gunpowder_crypt"
    if not binary.is_file():
        raise FileNotFoundError(f"release executable was not produced: {binary}")

    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=".gunpowder-crypt-", dir=output.parent) as tmp:
        stage = Path(tmp) / output.name
        stage.mkdir()
        shutil.copy2(binary, stage / "gunpowder_crypt")
        stage_assets(stage)
        stage_notices(stage)
        write_launcher(stage)
        os.replace(stage, output)

    total = sum(path.stat().st_size for path in output.rglob("*") if path.is_file())
    print(f"Created {output} ({total / 1024 / 1024:.1f} MiB)")
    print(f"Launch with: {output / 'run.sh'}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
