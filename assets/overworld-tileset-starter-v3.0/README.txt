Overworld Tileset Starter v3.0
16-bit style landscapes for top-down games, at 16 px and 32 px, with RPG Maker ground
autotiles at 48 px.

CONTENTS
meadow/           the meadow landscape
  Each has a 16px/ and a 32px/ folder with:
  sample.tmx      a finished map for Tiled, using everything below
  terrain.png     the ground atlas (16 tiles across), animated water included
  terrain.tsx     Tiled tileset: a corner Wang set named "Overworld" plus water animations
  terrain.tres    Godot 4 TileSet: terrain set in Match Corners mode plus animations
  terrain.json    every tile's row, column, corner terrains and animation frames
  cliffs.png      rock walls two tiles tall: a plateau, a hollow, stairs and a ramp
  cliffs.tsx, cliffs.tres   the same for Tiled and Godot 4
  props/          each prop as its own PNG, strips/ for the animated ones, frames/ for Tiled
  props/props.json          sizes, the ground point of every prop, frames and timing
  props.tsx       Tiled image-collection tileset of the props, with animations
weather/          chimney smoke and butterflies
rpgmaker-48px/    A2 ground autotiles for RPG Maker MV and MZ, with a list of what is where
preview/          pictures of the sample maps
LICENSE.txt       what you can and cannot do with the files

TERRAINS
water, stone, dirt, grass

HOW THE GROUND WORKS
Tiles are corner tiles: each corner of a tile is one terrain. Paint with the Terrain brush in
Tiled (Wang set "Overworld") or Godot 4 (terrain set 0) and the edges join by themselves.
Still water and shores loop in 16 frames.

HOW THE CLIFFS WORK
Draw them on a layer above the ground. The rock pattern repeats every two tiles, so make walls
an even number of tiles wide, or add tiles in pairs. The middle of a plateau is open: the
ground layer shows through.

PROPS
Props are drawn for characters about 42 px tall at 32 px tiles. Stand each one on the ground
point given in props.json, and sort props and characters by that line. Trees and plants sway
in 8 frames.
barrel, birch, bush, campfire, cottage, crate, daisies, flowers_red, flowers_yellow, pebbles,
pine, poppies, rock, sign, stump, tall_grass, tree, tuft, young_tree, fence_0 to fence_15
(every way a fence can join)

USING THE FILES
Tiled: open sample.tmx, or add the .tsx files to your map. Godot 4: copy a size folder into
your project and load terrain.tres and cliffs.tres in TileMapLayers. RPG Maker: copy the A2
PNG to img/tilesets.

COMING FROM VERSION 2
The look, the tile order and the prop sizes are new, so maps made with version 2 won't line up.
Keep using the version 2 download for those.
