Fantasy Creatures, version 2.0
12 creatures, 3,840 frames, 4 directions. Every frame is redrawn from scratch for this version.

CONTENTS
creatures/<name>/<animation>.png       one sheet per animation: down, left, right, up; transparent background
creatures/<name>/<name>.json           frame size, layout, fps, impact frames, attachment points
creatures/<name>/sounds/<animation>.ogg sounds for attacks, hits and deaths, timed to the frames
creatures/<name>/preview.gif           every animation, facing down and right
LICENSE.txt                              what you can and cannot do with the files

CREATURES
basilisk, dire_bat, giant_spider, griffin, hellhound, kitsune, owlbear, phoenix, slime, unicorn, wisp, wyrm

ANIMATIONS (each in 4 directions: down, left, right, up)
idle           12 frames,    10 fps, loops
walk           12 frames,    15 fps, loops
run            10 frames,    18 fps, loops
attack         16 frames,    17 fps, plays once: each creature strikes in its own way
hurt           10 frames,    15 fps, plays once, made for the body shape; white flash on the first frame
death          20 frames,    14 fps, plays once, made for the body shape; hold the last frame
             The hellhound, kitsune and wisp burn away, so their last frame is empty.

SHEET LAYOUT
Each animation is one image. Frames run left to right in "columns" per row, and each direction starts on its own row,
given by "first_row". Long animations of the biggest creatures wrap onto more rows. No image is over 4096 px.
Frame size differs per creature and is in its JSON file.
"pivot" is the point between the feet: place it on the ground position.
"impact_frames" are the frames where a hit lands, one for each blow; "shots" are the frames where a shot leaves the weapon.
"speed_px_per_frame" is how far to move the sprite per animation frame at 1x, so the feet do not slide.
"sockets" gives attachment points for every frame (head, body, mouth), in pixels from the
top left of the frame. Use them for breath, bites and effects.

Coming from an earlier version? The sprites and frames have new sizes, so use the frame size and pivot from
the JSON file.

SCALING
Scale by whole numbers (2x, 3x, 4x) with nearest-neighbour filtering.
In Godot set texture filter to Nearest; in Unity set Filter Mode to Point and
Compression to None; in GameMaker turn off texture interpolation.
