Pixel Magic Effects, version 2
30 animated pixel spell effects in 4 sizes. Everything is redrawn from scratch for version 2.

CONTENTS
effects/<name>/<name>_<colour>_<size>.png    one sheet per colour and size, transparent background
effects/<name>/<name>_<colour>_<size>.json   frame size, frame count, fps, loop, pivot, phases, frame rects
effects/<name>/palette.png                   one row per colour; the same column is the same shade in every row
effects/<name>/preview.gif                   every colour, animated
effects.json                                 list of all effects with sizes, colours and fps
LICENSE.txt                                  what you can and cannot do with the files

EFFECTS
Loop: fire_bolt, frost_shard, lightning_arc, magic_trail, arcane_orb, charge_up, shield_bubble, buff_aura, debuff, poison_cloud, summon_circle
Play once: fire_impact, frost_impact, elemental_hit, mana_burst, lightning_strike, heal_sparkle, teleport, holy_beam, shadow_tendril, wind_slash, earth_spike, slash_hit, cross_slash, pierce_hit, crush_hit, bullet_hit, critical_hit, block_spark, arcane_hit

SHEET LAYOUT
Each sheet is one row of square frames, left to right from frame 0. Sizes are 32, 48, 64 and 96 px.
Every size is drawn at that size, so a small effect is not a shrunk large one.
Frame counts run from 12 to 24. Read the exact count and fps from the JSON next to each sheet.
"pivot" is the point to place on your target: the centre, or the ground line for effects that stand on the floor.
One-shot effects list "phases": the frames before the peak, the peak, and the frames after it.
Sync damage, sound or screen shake to the peak.

PROJECTILES
fire_bolt, frost_shard, lightning_arc and magic_trail face right. Rotate them for other angles.
Play the matching impact when the projectile lands: fire_bolt with fire_impact, frost_shard with
frost_impact, anything else with elemental_hit.

RECOLOURING
All colours of one effect use the same pixels. To make your own colour, swap one row of palette.png
for your own colours in the same order.

SCALING
Scale by whole numbers (2x, 3x, 4x) with nearest-neighbour filtering.
In Godot set texture filter to Nearest; in Unity set Filter Mode to Point and
Compression to None; in GameMaker turn off texture interpolation.
