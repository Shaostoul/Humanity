# Audio asset licenses

All `.ogg` sound files in ui/ and sfx/ are from Kenney.nl audio packs
(Interface Sounds, UI Audio, Impact Sounds, RPG Audio), licensed
CC0 1.0 Universal (public domain). https://kenney.nl - donations at
https://kenney.nl/donate. Imported 2026-07-25 (operator-approved).

The `.wav` files in sfx/ (body_fall, body_hit, guard_gun, heavy_step, hen_cluck, hen_croon, punch, sword_hit, sword_swing) are our own:
`scripts/make-sounds.js` works them out from numbers, nobody recorded them. CC0 1.0 Universal
(public domain) as well. Made 2026-12-23.

Softened on 2026-12-29 (the operator: "They're very sharp"), from the same CC0 files, with ffmpeg: door_open and
door_close with everything over 900 Hz turned down and a soft start; footstep_stone and its takes _01 to _03 are the
wood step's thump under the grass step's scuff, both without their highs, at four pitches.

Renamed to the sound-catalog IDs in data/sounds.toml; see the catalog
for the id -> file mapping.
