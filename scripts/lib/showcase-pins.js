// The showcase pins a rig must release between vantages (2026-10-04).
//
// Showcase pins are STICKY: the engine keeps a pin (a frozen wind, an fov, the
// pipe marking mode) until it is set to "auto" (or its default), so a vantage
// that does not pin one would inherit the previous vantage's. probe-sweep.js and
// probe-hot-ab.js send these defaults before every vantage, overridden by the
// keys the vantage pins itself. One list, so the two rigs cannot drift apart:
// they had (probe-hot-ab released neither room_gi nor fov), and neither released
// the pipe marking pin when it was added.

"use strict";

// Every sticky pin and the value that releases it.
const STICKY_PIN_RESETS = Object.freeze({
  wind: "auto",
  anim_clock: "auto",
  // The sky's date (2026-12-22, engine/ipc.rs): a day holds the Sun, the Moon and the planets as they
  // stand at its midnight UTC; "auto" is the world's own date, which for a rig's new world is today. A
  // view that names no day is taken on an equinox (2026-12-24, when Earth got its tilt): the Sun over the
  // equator, the Moon two days old, the season spring. So a view looks the same whenever it is taken, and
  // as it did in the pictures from before Earth leaned.
  sky_date: "2026-03-21",
  aurora: "1",
  room_gi: "1",
  present_dither: "1",
  sun_shadows: "auto",
  near_levels: "auto",
  // Room light shadows (2026-11-10, renderer/local_shadows.rs): "0" off, a level id pins it, "auto"
  // hands it back to Settings > Graphics.
  local_shadows: "auto",
  fp_shadow_twin: "1",
  // The shadow atlas's instanced caster path (2026-11-11): "0" draws every caster the classic way.
  shadow_fast: "1",
  // The GPU-driven shadow casters (2026-11-13, renderer/shadow_gpu.rs): "0" sends every plain caster's
  // draw from the processor, as before (the red twin).
  shadow_gpu: "1",
  // The partial casters (2026-11-13, renderer/shadow_transmit.rs): "0" leaves glass and frosted film
  // out of the shadows, as before (the red twin).
  partial_shadows: "1",
  // The blur behind a frosted film (2026-11-13, renderer/film_blur.rs): "0" draws the films whole over
  // a sharp view (the red twin), "1" blurs whatever Settings says; "auto" hands it back to Settings.
  film_blur: "auto",
  // The shade under roofs and trees on a planet (2026-12-22, renderer/open_sky.rs): "0" is the red twin, every
  // place lit by the whole sky. And the ground's wet and snow (engine/frame_ground_cover.rs): "0" is dry.
  open_sky: "auto",
  ground: "auto",
  // Made-up people in the picture (2026-12-24, engine/photo_people.rs): "" is nobody. And how many go about
  // their day on the town square, a level of data/crowd/town_day.ron.
  people: "",
  townspeople: "busy",
  // The animals (2027-01-02, engine/animals.rs): "0" is none worked out, drawn or heard, to tell what they cost.
  animals: "1",
  // The clouds' shade on what is under them (2026-12-22, renderer/cloud_shade.rs): "0" is none, the red
  // twin.
  cloud_shade: "1",
  // The clouds' quality, how small a picture they are worked out in, their far picture, how many there
  // are, of which kind, and their clock (2026-12-23). A view of a cloud from orbit holds Ultra at the full
  // size; let go by nobody, every view after it in that sweep ran on it, and rain clouds read 300 ms a
  // frame. The quality and the size are settings: what a sweep that copies the operator's own goes back
  // to is `stickyResets`.
  cloud_quality: "high",
  cloud_res: "4",
  cloud_cover: "auto",
  cloud_type: "auto",
  cloud_clock: "-1",
  // The glow round bright lights (2026-12-22, renderer/bloom.rs): "0" is no glow (the red twin), a
  // number to 2 holds that strength; "auto" hands it back to Settings.
  bloom: "auto",
  // Eyes that adapt (2026-12-22, renderer/exposure.rs): a number holds every view's exposure there (1
  // is a noon scene as it is, the red twin); "auto" lets the view decide.
  exposure: "auto",
  // How much light each of the "lights" pin's test lamps gives, in lumens (engine/ipc.rs).
  lights_lumens: "800",
  // What eyes take for white (2026-12-23, renderer/eye_white.rs): "0" leaves every light its full colour
  // (the red twin), "1" holds it on; "auto" hands it back to Settings.
  eye_white: "auto",
  // Colours fade in the dark (2026-12-23, renderer/eye_night.rs): "0" keeps them all (the red twin), "1"
  // holds it on; "auto" hands it back to Settings.
  night_sight: "auto",
  eye_own: "auto",
  // Daylight through windows and doorways (2026-12-23, renderer/room_openings.rs): "0" is its red twin.
  windows_light: "1",
  // Lamps to try at places of the ship (2026-12-25, engine/tried_lamps.rs): "0" none.
  try_lamps: "0",
  // The light you carry (2026-12-23, engine/held_light.rs): "1" is on.
  held_light: "0",
  // Light in the air, and a fire's smoke to see it by (2026-12-23, engine/air.rs): "off" is the red twin.
  air: "auto",
  smoke: "0",
  // The marks on surfaces (2026-12-23, engine/marks.rs): "off" is the red twin.
  marks: "auto",
  // Furniture and people in the bounced light (2026-12-23, renderer/room_blocks.rs): "0" is the red twin.
  room_things: "auto",
  // The light of screens (2026-12-23, renderer/screen_light.rs): "0" is the red twin.
  screen_light: "auto",
  // The near shade (2026-12-23, renderer/near_shade.rs): "off" is the red twin.
  near_shade: "auto",
  // How the ship lies (2027-01-01, F11's choice): "floor_at_planet" is how it flew until its disc faced the Sun.
  ship_points: "auto",
  // Single hairs for whoever stands close (2026-12-25, engine/single_hairs.rs): "off" is the red twin.
  single_hairs: "auto",
  // How smooth bare skin is up close (2026-12-31, humanity_animation::finer): "0" is the body as made.
  skin_smoothness: "auto",
  // Everybody so far into a whole smile, 0 to 1 (2026-12-28, humanity_animation::face): "auto" is as they feel.
  smile: "auto",
  // The order see-through things are drawn in (2026-12-23, renderer/see_through.rs): "listed" is the red twin.
  see_through: "auto",
  // The display the picture is made for (2026-12-23, renderer/hdr_display.rs): "1000:200" in nits, "auto" is Windows' word.
  hdr_display: "auto",
  // How large the world is drawn (2026-12-23, renderer/render_scale.rs): a level's id, "auto" is Settings.
  render_scale: "auto",
  // The look of the picture (2026-12-23, renderer/picture_look.rs): a look's id, "auto" is Settings.
  picture_look: "auto",
  // The ship's glass roof by day (2026-12-25, data/ship/sunline.ron `roofs`): a row's id, "auto" is Settings.
  ship_roof: "auto",
  // The lens and the shutter (2026-12-23, renderer/camera_blur.rs): a choice's id, "auto" is Settings.
  depth_of_field: "auto",
  motion_blur: "auto",
  // The calm layer under the waves in magenta, so that any gap in the sea shows (2026-12-23, renderer/sea_borders.rs).
  sea_gaps: "0",
  // The sea near the eye (2026-12-23, renderer/clear_water.rs): "off" is the sea as it is drawn from afar.
  clear_water: "auto",
  // Leaves and grass in the light (2026-12-25, renderer/leaves.rs): "none" is the red twin, and "through", "shade",
  // "sheen" and "veins" each part alone ("shade+sheen" two of them).
  leaf_light: "auto",
  // Raised stones, bark, bricks and boards (2026-12-23, renderer/surface_relief.rs): "off" is the red twin.
  surface_relief: "auto",
  // Its two parts up close (2026-12-24, renderer/soft_edges.rs): "0" is the red twin of each.
  soft_edges: "auto",
  fine_detail: "auto",
  lived_in: "auto",
  // The sea a wind raises (2026-12-23, src/engine/sea.rs): "0" is the simple sea.
  real_waves: "auto",
  // The water in clear tanks (2026-12-24, src/engine/clear_vessels.rs): "0" is solid walls.
  clear_vessels: "auto",
  // The ship's big leaves (2026-12-26, src/engine/big_leaves.rs): how far open, 0 to 1, or "back", "out", "cup"; "off" none.
  big_leaves: "auto",
  // How finely the ship's outside is drawn: "simplified", "detailed", "full".
  outside_detail: "auto",
  // Lightning (2026-12-23, src/engine/lightning.rs): "hold bolt 1500 20" holds one, "off" is the red twin.
  lightning: "auto",
  // Skin, cloth, clear coats and eyes (2026-12-23, renderer/surface_finishes.rs): "0" is the red twin.
  surface_finishes: "auto",
  // The far gardens' impostors (2026-12-21, renderer/plant_impostors.rs): "0" draws no pictures past
  // the far mesh level (the red twin), "1" draws them whatever Settings says; "auto" hands it back to
  // Settings > Graphics > Far gardens.
  impostors: "auto",
  // Mirrors (2026-11-21, engine/mirrors.rs): "0" draws no reflection (every mirror plain silver),
  // a level id pins it, "auto" hands it back to Settings; mirror_me "0" leaves the player's own body
  // out of the reflection (the mirror rig's hidden picture).
  mirror: "auto",
  mirror_me: "1",
  // Shadows rung 1b (2026-11-12): "0" draws every caster inside a shadow face whether or not its
  // shadow can reach the view (no shadow-caster cull), and atlas_code "1" keeps the atlas lookups
  // compiled into the shading at Off: the two red twins.
  shadow_cull: "1",
  // Shadows that soften with distance (2026-12-23, local_shadows.rs): "0" is as sharp everywhere, the red twin.
  soft_shadows: "auto",
  // The Sun's shadows of people and furniture past 16 m (2026-12-23, renderer/sun_steps.rs): "0" is the red twin.
  sun_steps: "auto",
  // A view of the Sun's shadows for each head close by (2026-12-26, renderer/head_shade.rs): "0" is the red twin.
  face_shade: "auto",
  // The shade the ship's outside throws on itself (2026-12-26, renderer/ship_shade.rs): "0" is the red twin.
  ship_shade: "auto",
  // The small shadow map kept for every near lamp (2026-12-23, renderer/kept_lamps.rs): "0" is the red twin,
  // lamps that shine through walls; "turn" draws them again in turn, changed or not.
  kept_lamps: "1",
  // The light in the shade on a ring's deck (2026-12-22, renderer/ring_shade.rs): "0" is the old fixed
  // floor (the red twin), "flat" the light with no wide view; "1" is whole.
  ring_env: "1",
  // The homes that stand on the ship's far plots (2026-12-22, engine/plot_copies.rs): "0" leaves the
  // flat pictures alone (the red twin).
  standing_homes: "1",
  // Earth's clouds behind the ship's deck (engine/zone_view.rs `ring_hides`): "1" works them out too.
  behind_deck: "0",
  // How far the homes on the ship's far plots stand (engine/zone_view.rs `detail`), times the ship's own
  // distances; "auto" is Settings > Graphics' ship detail.
  ship_detail: "auto",
  // The hull and its bars as if seen from so many times nearer (`px_per_rad`): the place where the roof
  // hands its real bars to painted ones, moved.
  hull_detail: "auto",
  // Where the ship stands (docs/design/ship-lamps.md rung 1): "between_the_stars" has no sun, planet or moon.
  ship_stands: "by_a_star",
  // The ship's streets lit by their lamps (assets/shaders/pbr/87-street-lamps.wgsl): "0" leaves them dark.
  street_lamps: "1",
  atlas_code: "0",
  // Temporal anti-aliasing (2026-11-13, renderer/taa.rs): {"taa":"off"} is its red twin (the
  // picture must equal the pre-TAA one), {"taa":"edges"} is Edges only, "auto" hands it back to Settings > Graphics; taa_view "0"
  // shows the picture again after a Dev view (1 motion, 2 history weight, 3 responsive mask).
  taa: "auto",
  taa_view: "0",
  // Hashed alpha under Temporal (rung 1b, 2026-11-13, renderer/hashed_alpha.rs): "0" keeps the hair's
  // two passes, the far cards' hard cut and the Bayer crossfade (the red twin); "1" puts it back.
  taa_hashed: "1",
  // The tree card stage's depth floor (BUG-301, engine/tree_card_stage.rs): "0" draws the ground to
  // the planet's own cap, so without the tile tier there is no card stage (the red twin).
  card_floor: "1",
  // The neighbours' glass (2026-11-14, crates/humanity-ship/src/neighbours.rs): "0" bakes their homes
  // all opaque, glass roofs drawn solid and the hull shut over them, so the near sun view shades their
  // yards (the red twin).
  neighbour_glass: "1",
  // The room trim (2026-11-14, ship/room_trim.rs): "0" bakes the homes without skirting and crown.
  room_trim: "1",
  // The tree card cull (2026-11-14, renderer/tree_card_cull.rs): "0" draws every card in its terrain
  // patch, outside the kept window and the view included (the red twin, and the cost A/B's other arm).
  card_cull: "1",
  // The far tree cards' outlines (rung 2, humanity_terrain::card_hull): "0" draws every card as the
  // full square of its atlas tile (the red twin), "4"/"6"/"8" a fitted polygon; "auto" the default.
  // A change rebuilds the card patches in place (the done file's tree_cards.hull_pending).
  card_hull: "auto",
  // "0" lets the cards inside the near 3D trees' hide radius cast sun shadows again (the red twin of
  // rung 2's sun-hide rule in renderer/tree_card_cull.rs).
  card_sun_hide: "1",
  fov: "auto",
  // Settings > Gameplay > Pipe markings: "auto" hands the mode back to the setting.
  pipe_marking: "auto",
  // The ship generator's zone view (2026-12-18, engine/zone_view.rs): "ship" draws the world ship
  // alone again, and "auto" hands the ship drawn back to data/ship/drums.ron's world ship.
  zone_view: "ship",
  zone_view_ship: "auto",
  // The zone view's look (goal 2, 2026-12-18): "materials" is the default, as a fresh start has it.
  zone_look: "materials",
  // The trams (engine/trams.rs): a stop's name holds a car there with its doors open, a number that many
  // seconds into its round; "auto" lets them run.
  tram: "auto",
  // The closed rooms (engine/closed_rooms.rs): "0" draws the ring behind their walls too (the red twin).
  closed_rooms: "1",
  // Plants cast with their plainer shape into a coarse shadow map (2026-12-26, renderer/plainer_shapes.rs): "0" is the twin.
  plainer_shapes: "auto",
  // A garden casts patch by patch (2027-01-02, humanity_terrain::patches): "0" casts it whole into every map (the twin).
  shadow_patches: "1",
  // The lamps' shadows of what stands still are kept (2027-01-01, renderer/still_faces.rs) and end where the eye no longer sees them
  // (renderer/least_light.rs): "0" are the twins.
  still_faces: "1",
  lamp_least: "1",
  // A frame's work is shared between the cores (2026-12-25, humanity_core::cores): "1" does all of it on the main thread (the twin).
  one_core: "0",
  // The solid things' depth before anything is lit (2026-12-25, renderer/scene_share.rs): "1" all of them, "2" the large ones,
  // "3" none, but what is solid is lit by the pipeline that leaves no dot out, as in the other two; "0" none of it. "auto": "1".
  depth_first: "auto",
  nearest: "0",
  by_kind: "0",
  // "1" sends every thing of the scene as a draw of its own (the twin; 2027-01-01, renderer/scene_share.rs).
  one_by_one: "0",
  // "1" makes the next picture say in the log whose the triangles are, once (renderer/triangles.rs).
  triangles: "0",
  cores_off: "0",
  people_seldom: "1",
  people_simpler: "1",
  // Only what is in view is drawn (2026-12-25, renderer/in_view.rs): "1" sends everything (the twin).
  draw_unseen: "0",
  // The HUD (2026-10-21): a sky vantage hides it ({"hud":"0"}) so the crosshair dot in the middle
  // of the screen does not sit on the body it aims at. "1" shows it again.
  hud: "1",
  // The fruiting tents' doors (2026-11-13, engine/fruiting_tent.rs): "up" or "down" holds every
  // door; "auto" hands each back to its rack's tending.
  tent_door: "auto",
  // Settings > Graphics > Bounced light detail (2026-10-20): the pin sets the setting itself, so
  // the release is the default level. A change relays the probes out, so allow the light a few
  // seconds to settle after it.
  bounced_light_detail: "high",
  // Settings > Graphics > Furniture detail (2026-12-22): "boxes", "simple" or "full"; "auto" is the
  // default. The home's bodies are rebuilt at a change (a tenth of a second or so).
  furniture_detail: "auto",
  // Floors between storeys (increment 7 lane L, 2026-10-21): "0" off, "sun" or "lamps" runs one
  // half alone; "1" is both, as released.
  slab_occlusion: "1",
  // The Sun (2026-10-21, renderer/sun_disc.rs): {"sun_glare":"0"} takes its glare out of the
  // present pass, {"sun_aperture_mm":"8"} sets the glare's aperture, {"godrays":"0"} stops the
  // god-ray pass. "1" and "auto" are the defaults.
  sun_glare: "1",
  sun_aperture_mm: "auto",
  godrays: "auto",
  // The characters (2026-11-08, engine/animation.rs): the dev crowd ({"crowd":"0"} clears it and
  // every `figure_path` stand-in), the box-figure A/B and the third-person camera.
  crowd: "0",
  figures: "bodies",
  // The crew left out of the picture (2026-11-21, verify-copresence's crew look): shown again.
  crew_figures: "shown",
  camera_mode: "first",
  // The player's look and walking pace (2026-11-09): the body a vantage shows in third person, the
  // look's height, and Settings' walking pace; each released to the default a fresh character has.
  body: "default",
  look_height: "1",
  walk_pace: "simplified",
  // The body sliders (2026-11-09): the look's shape ({"shape":"default"}: every slider in its
  // middle, the body as made), the skeleton overlay, and whether people with no look of their own
  // (the crew, the dev crowd) take varied shapes. A `lineup` lives in the crowd, cleared above.
  shape: "default",
  skeletons: "0",
  varied_shapes: "1",
  // Feet on the world (2026-11-09, character animation rung 2a): the Dev page's switch (the A/B
  // against rung 1's pose as the clips made it) and Settings' animation mode, each released to the
  // default. A `crowd_crouch` lives in the crowd, cleared above.
  feet: "1",
  animation_mode: "realistic",
  // The look (2026-11-09, docs/design/character-animation.md section 16): each near person's own
  // mesh, garments hiding the body under them, soles measured with the shoes on, the garments'
  // textures, the shared clothes past the near tier (each a same-boot A/B), and the player's detail sliders and what they wear ("-": none;
  // the look_wear default puts back the wearer kind's defaults).
  own_mesh: "1",
  covers: "1",
  soles: "1",
  garment_textures: "1",
  shared_clothes: "1",
  look_detail: "-",
  look_wear: "hair=,brows=,lashes=,wear:chest=,wear:feet=,wear:head=",
  // Interactions (2026-11-10, character animation rung 2b, engine/interact.rs): the player's grant
  // ({"act":"none"} lets go at once), motion warping, the hands on their contacts and the hidden
  // first-person head and the seated feet planted (each a red twin's switch), and Settings'
  // first-person body and Reduce motion.
  // A `crowd_act` stand-in lives in the crowd, cleared above.
  act: "none",
  warp: "1",
  hand_ik: "1",
  fp_head: "1",
  seat_plant: "0",
  fp_body: "1",
  reduce_motion: "0",
  // Soften flashes (2026-12-25): "1" plays the calm version of every effect and of lightning.
  soft_flashes: "0",
  // How deep, and how near the camera, the terrain refines inside an installed map pack (2026-11-09,
  // whole-Earth maps, the rung between 2 and 3): a vantage pins {"pack_depth":"13"} to see a pack at
  // the planet's depth, or {"pack_within_m":"100"} to bound its reach.
  pack_depth: "auto",
  pack_within_m: "auto",
});

// The pins that are settings, and the setting each one writes.
const SETTING_PINS = Object.freeze({ cloud_quality: "cloud_quality", cloud_res: "cloud_res_div", bounced_light_detail: "bounced_light_detail", townspeople: "townspeople" });

// What a sweep lets go to: the list above, or, where the rig runs on settings copied from the operator's
// (`own`), those settings rather than the game's defaults.
function stickyResets(own) {
  const out = { ...STICKY_PIN_RESETS };
  for (const [pin, key] of Object.entries(SETTING_PINS)) {
    if (own && own[key] !== undefined && own[key] !== null) out[pin] = String(own[key]);
  }
  return Object.freeze(out);
}

// Diagnostic channels, also sticky, reset at the start of every vantage.
const DIAG_RESETS = Object.freeze({
  map_diag: "0",
  cloud_uniform_step: "0",
  cloud_step_m: "0",
});

// Does this vantage's showcase block hold a sticky pin at a non-default value,
// so the NEXT vantage (if it has no showcase block) must be sent the resets?
function holdsStickyPin(showcase) {
  if (!showcase) return false;
  return Object.keys(STICKY_PIN_RESETS).some((k) => k in showcase && String(showcase[k]) !== STICKY_PIN_RESETS[k]);
}

module.exports = { STICKY_PIN_RESETS, DIAG_RESETS, holdsStickyPin, stickyResets };
