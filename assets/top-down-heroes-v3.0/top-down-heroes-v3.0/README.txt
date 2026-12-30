Top-Down Heroes, version 3.0
12 characters, 3,980 frames, 4 directions. Every frame is redrawn from scratch for this version.

CONTENTS
characters/<name>/<animation>.png       one sheet per animation: down, left, right, up; transparent background
characters/<name>/<name>.json           frame size, layout, fps, impact frames, attachment points
characters/<name>/sounds/<animation>.ogg sounds for attacks, hits and deaths, timed to the frames
characters/<name>/preview.gif           every animation, facing down and right
characters/<name>/projectile.png        arrow, shot or bolt for characters that shoot, with projectile.json
LICENSE.txt                              what you can and cannot do with the files

CHARACTERS
archer         bow
berserker      axe
brawler        fists
gunner         long gun
gunslinger     two pistols
knight         sword and shield
mage           staff
mechanic       hammer
medic          staff
rogue          two swords
spearman       spear
warden         mace and shield

ANIMATIONS (each in 4 directions: down, left, right, up)
idle           12 frames,    10 fps, loops
walk           12 frames,    15 fps, loops
run            10 frames,    17 fps, loops
attack      15-20 frames, 16-18 fps, plays once, matches the weapon
hurt           12 frames,    15 fps, plays once, each has its own; white flash on the first frame
death       18-22 frames,    14 fps, plays once, each has its own; hold the last frame

SHEET LAYOUT
Each animation is one image. Frames run left to right in "columns" per row, and each direction starts on its own row,
given by "first_row". Long animations wrap onto more rows. No image is over 4096 px.
Every frame is 128x128 px, the same for all characters in all our hero packs.
"pivot" is the point between the feet: place it on the ground position.
"impact_frames" are the frames where a hit lands, one for each blow; "shots" are the frames where a shot leaves the weapon.
"speed_px_per_frame" is how far to move the sprite per animation frame at 1x, so the feet do not slide.
"sockets" gives attachment points for every frame (head, chest, hands, weapon tip), in pixels from the
top left of the frame. Use them for projectiles, held items and effects.

Coming from an earlier version? The characters have a new size, about 42 px tall, so use the new frame size and
pivot from the JSON file. Attack effects are part of the frames, which is why the frames are roomy.

SCALING
Scale by whole numbers (2x, 3x, 4x) with nearest-neighbour filtering.
In Godot set texture filter to Nearest; in Unity set Filter Mode to Point and
Compression to None; in GameMaker turn off texture interpolation.
