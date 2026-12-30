#!/usr/bin/env python3
"""Build a minimal assets/ tree that is sufficient to run the game.

Usage: python3 tools/package_runtime_assets.py [release-directory]
The default output is release/assets next to the executable.
"""

from __future__ import annotations

import json
import shutil
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "assets"
OUTPUT = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else ROOT / "release"
DEST = OUTPUT / "assets"


def prepare_destination(destination: Path) -> None:
    """Replace only the generated runtime assets tree, preserving release files."""
    if destination.is_symlink() or destination.is_file():
        destination.unlink()
    elif destination.exists():
        shutil.rmtree(destination)
    destination.mkdir(parents=True, exist_ok=True)


def copy_file(relative: str) -> None:
    source = SOURCE / relative
    target = DEST / relative
    if not source.is_file():
        raise FileNotFoundError(f"required runtime asset is missing: {source}")
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(source, target)


def copy_json_sheets(index_path: str, collection: str) -> None:
    copy_file(index_path)
    index = json.loads((SOURCE / index_path).read_text(encoding="utf-8"))
    for entry in index[collection]:
        copy_file(str(Path(index_path).parent / entry["sheet"]))


def copy_runtime_directory(relative: str, suffixes: set[str] | None = None) -> None:
    source = SOURCE / relative
    if not source.is_dir():
        raise FileNotFoundError(f"required runtime directory is missing: {source}")
    for path in source.rglob("*"):
        if path.is_file() and (suffixes is None or path.suffix.lower() in suffixes):
            copy_file(path.relative_to(SOURCE).as_posix())


def main() -> None:
    OUTPUT.mkdir(parents=True, exist_ok=True)
    prepare_destination(DEST)
    copy_file("Public_Pixel_Font_1_24/PublicPixel.ttf")
    copy_file("Public_Pixel_Font_1_24/License.txt")
    copy_json_sheets(
        "larchrow-16x16-characters-monsters/animation_index.json", "characters"
    )
    copy_file("larchrow-16x16-characters-monsters/LICENSE.txt")
    copy_json_sheets(
        "larchrow-16x16-effects-projectiles/animation_index.json", "effects"
    )
    copy_file("larchrow-16x16-effects-projectiles/LICENSE.txt")

    for pack, sheet, index in [
        (
            "larchrow-16x16-dungeon-tileset",
            "Tilesheets/larchrow_dungeon_16x16.png",
            "tile_index.csv",
        ),
        (
            "larchrow-village-cave-tileset",
            "Tilesheets/larchrow_village_cave_16x16.png",
            "tile_index.csv",
        ),
        (
            "larchrow-pixel-tileset",
            "Tilesheets/larchrow_tileset_16x16.png",
            "tile_index.csv",
        ),
        (
            "larchrow-rpg-item-icons",
            "Spritesheet/larchrow_rpg_icons_16x16.png",
            "icon_index.csv",
        ),
    ]:
        copy_file(f"{pack}/{sheet}")
        copy_file(f"{pack}/{index}")
        copy_file(f"{pack}/LICENSE.txt")

    for relative in [
        "game/chars",
        "game/fx",
        "game/guns",
        "game/ui",
        "game/ach",
        "game/music",
        "game/sfx",
        "audio",
    ]:
        copy_runtime_directory(relative)
    copy_file("game/village.png")

    licenses = OUTPUT / "licenses"
    licenses.mkdir(parents=True, exist_ok=True)
    shutil.copy2(
        SOURCE / "free_rpg_ui_kit_base/LICENSE.txt", licenses / "free-rpg-ui-kit.txt"
    )
    shutil.copy2(
        SOURCE / "Lo-Fi Lo-Fantasy SFX Pack/README_[EN]_[BR].txt",
        licenses / "lo-fi-lo-fantasy-sfx-readme.txt",
    )

    (OUTPUT / "ASSET-LICENSE-STATUS.md").write_text(
        """# Runtime asset license status

This directory includes only files referenced by the game's runtime loader.
It is a packaging convenience, not a claim that every included asset is cleared
for redistribution.

- Larchrow packs and the pixel font have their supplied license files beside
  their runtime files. The UI kit license and Lo-Fi SFX pack README are in
  `licenses/`.
- The weapon crops in `assets/game/guns/` came from the Aystar Games gun pack;
  its license was not present in the project and has not been verified.
- The icons in `assets/game/ach/` came from the GTORAVERSE achievement icon
  pack; redistribution terms have not been verified.
- Generated game art, original synthesized audio and generated music are
  project resources. The runtime UI images are derived from the Free RPG UI
  Kit. The Lo-Fi SFX pack's supplied README states CC0 1.0.

Confirm or replace the two unverified third-party asset groups before public
redistribution. No license terms are inferred here.
""",
        encoding="utf-8",
    )
    print(f"Runtime assets packaged at {DEST}")


if __name__ == "__main__":
    main()
