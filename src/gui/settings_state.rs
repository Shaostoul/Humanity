//! The Settings page's state: which section is open (`SettingsCategory`) and every value the page
//! edits (`SettingsState`, with its defaults). Moved out of `gui/mod.rs` whole on 2026-12-08 so that
//! file stays under its size budget (tests/file_size_ratchet.rs); `gui` re-exports both types, so
//! `crate::gui::SettingsState` and `crate::gui::SettingsCategory` still name them.

use super::*;

// The three defaults `SettingsState::default()` below calls. They were serde `default = "..."`
// targets once, which is why they stayed in gui/mod.rs when the loaders moved out; config.rs keeps
// its own `_cfg` copies for that now, so these travel with the struct that uses them.
/// Default underwater clarity (v0.1054): mostly physical, but not so dark that
/// a first dive is a black screen. The operator can take it either way.
fn default_water_clarity() -> f32 { 0.35 }
fn default_precip_density() -> f32 { 1.0 }
fn default_fog_density() -> f32 { 1.0 }

#[cfg(feature = "native")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsCategory {
    Account,
    /// Text size, Reduce motion, hints, language, times and Developer mode (2026-12-23: how the app looks,
    /// which filled three sections here, is the Theme page's).
    Basics,
    Notifications,
    Audio,
    Music, // the live music, its genre and tuning, the ship's hum, the tones (2026-11-06)
    Graphics,
    Gameplay,
    Controls,
    Privacy,
    /// Who can reach me, People I choose, and contact requests (step B, 2026-10-09; 10c-ii).
    Safety,
    /// Video on in-world screens: where ffmpeg is for converting a chosen
    /// file (2026-09-18). Named in the screen's own error text ("set its
    /// path in Settings > Media"), so the section must exist by this name.
    Media,
    /// Optional AI (2026-11-09, docs/design/embeddable-ai.md rung 1): "No AI is installed", this
    /// computer's hardware in plain words, and what each later AI choice will need.
    Ai,
    Data,
    Updates,
    Credits,
}

/// How close, in metres, a machine must be before its label shows, kept in the settings. Short on
/// purpose, so a room stays quiet and Tab does the revealing (operator, 2026-12-23: "1m 3m 5m or
/// something like that"). They were 21, 13 and 8 m until then, and forgotten at every restart.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct LabelReach {
    /// Its dot.
    pub dot_m: f32,
    /// Its name beside the dot.
    pub name_m: f32,
    /// Its card, with what it is doing.
    pub card_m: f32,
}

impl Default for LabelReach {
    fn default() -> Self {
        Self { dot_m: 5.0, name_m: 3.0, card_m: 1.0 }
    }
}

impl LabelReach {
    /// How much further each reaches while Tab is held: 20, 12 and 4 m as they come.
    const REVEAL: f32 = 4.0;

    /// What the HUD uses this frame.
    pub fn now(self, revealing: bool) -> Self {
        let mul = if revealing { Self::REVEAL } else { 1.0 };
        let far = |m: f32| m.max(0.5) * mul;
        Self { dot_m: far(self.dot_m), name_m: far(self.name_m), card_m: far(self.card_m) }
    }
}

#[cfg(feature = "native")]
pub struct SettingsState {
    /// The front of Settings shows, its nine pictures (pages/settings/front.rs), and not the part `category` is in.
    pub front: bool,
    pub category: SettingsCategory,
    /// When set, the settings page scrolls to this section and clears the field.
    pub scroll_to_section: Option<SettingsCategory>,
    /// What is typed in "Find a setting", and what the page has to find (pages/settings/find.rs); never saved.
    pub find: crate::gui::pages::settings::find::Finder,
    // Graphics
    pub fullscreen: bool,
    /// How the desktop window is presented (v0.454). Default = WindowedFullscreen.
    pub window_mode: crate::config::WindowMode,
    pub vsync: bool,
    /// Frame-rate caps (v0.1016): foreground = focused window, background =
    /// unfocused (alt-tabbed). The bools are the "Unlimited" / "Sync to
    /// foreground" checkboxes; the pacing itself lives in the redraw loop.
    pub fps_foreground: u32,
    pub fps_foreground_unlimited: bool,
    pub fps_background: u32,
    pub fps_background_sync: bool,
    pub fov: f32,
    pub render_distance: f32,
    /// Master toggle for procedural sky-planet surfaces (v0.763). Off falls
    /// back to smooth flat-colored spheres (the pre-v0.763 look).
    pub planet_detail: bool,
    /// Sky orbit-ring visibility (v0.786): "off" | "planets" | "planets_moons".
    /// Future modes (owned vessels, collision-course asteroids, selected
    /// objects) land when their data exists -- see PRIORITIES.
    pub sky_orbit_mode: String,
    /// Show constellation figures in the FPS sky (v0.786).
    pub sky_constellations: bool,
    /// Show the Milky Way glow layer (2026-07-10): the baked all-sky
    /// texture of real integrated catalog starlight, drawn behind the
    /// star points. Off skips the pass entirely.
    pub sky_milkyway_glow: bool,
    /// Milky Way glow intensity multiplier (0..2, default 1.0). Applied
    /// live as a shader uniform - no rebuild needed.
    pub sky_milkyway_intensity: f32,
    /// Milky Way glow texture tier (2026-07-11): "standard" (8192x4096,
    /// ships with the app) or "ultra" (downloadable 16384x8192, ~512 MB
    /// VRAM). Applies next world entry - the glow layer is built with the
    /// star renderer, and the loader falls back to standard when the ultra
    /// file is missing/corrupt or exceeds the GPU's texture limit.
    pub sky_glow_tier: String,
    /// Star-catalog load CEILING (2026-07-12 dev tooling): "auto" (biggest
    /// installed wins - the player default), "standard"/"minimal" (force the
    /// shipped 120k catalog for a fast boot), "extended", "ultra". Applied next
    /// world entry; HUMANITY_STAR_TIER env overrides without persisting.
    pub star_catalog_tier: String,
    /// When the 3D world is prepared (engine/world_prep.rs `Choice::id`); applies at the next start.
    pub world_prep: String,
    /// Star halos (2026-07-11): soft photographic glow + faint diffraction
    /// cross on the brightest ~50 stars, drawn additively over the star
    /// points. A plain visibility flag - applies live, no GPU state.
    pub sky_star_halos: bool,
    /// How much of the stars is left in space beside something sunlit, 0 to 1.
    pub sky_stars_in_light: f32,
    /// Screen-size LOD base threshold in pixels: a sky body subdivides one
    /// icosphere level each time its projected diameter doubles past this.
    /// See terrain::planet::lod_level_for_pixels.
    pub planet_lod_px: f32,
    /// Chunk split threshold px (Planet LOD settings, v0.873).
    pub terrain_split_px: f32,
    /// Max surface patches per planet per frame.
    pub terrain_patch_budget: f32,
    /// Detail draw distance factor (v0.905, Settings > Planets).
    pub terrain_detail_distance: f32,
    /// Patch mesh builds per frame (stream speed).
    pub terrain_builds_per_frame: f32,
    /// Near-field real tree model distance in metres (v0.911; 0 = cards
    /// only). Grass/tree silhouette cards continue past this range.
    pub tree_model_distance: f32,
    /// How many near-field 3D tree MODELS may be drawn at once, nearest first
    /// (v0.1109; was the hardcoded NEAR_TREE_DRAW_BUDGET). This and
    /// `tree_model_distance` have to move together: the budget bounds the
    /// model stage no matter how far the distance reaches, so raising the
    /// distance alone just packs the same models into a tighter ring and lets
    /// silhouette cards carry the difference.
    pub near_tree_budget: f32,
    /// Grass draw distance in metres (v0.1109; was terrain::grass::GRASS_FAR_M):
    /// the surface distance at which the density ramp reaches zero. The near
    /// (6 m) and mid (12 m) anchors stay put, so raising this stretches the
    /// fade rather than sliding the whole field out, which also thickens the
    /// middle distance. Cost rises with the SQUARE of it.
    pub grass_far_m: f32,
    /// Ceiling on how many grass tillers one CPU harvest may emit (v0.1109;
    /// was the hardcoded GRASS_HARVEST_CAP). The harvest walks nearest-first
    /// and breaks at the cap, so hitting it cuts the field's FAR EDGE off in a
    /// hard circle. Exposed so the ceiling is a setting, not a code edit.
    pub grass_harvest_cap: f32,
    /// Vegetation spawn density multiplier (v0.1083, operator: fewer trees,
    /// free up GPU). Scales TREES_PER_CELL at patch build and GRASS_PEAK_PER_M2
    /// in the near-field strand harvest;
    /// 1.0 = the historical full density, default 0.6.
    /// TREES per cell, 0.1..1.0. Was one "vegetation" slider that also drove
    /// grass, which meant nobody could ask for thick grass under thin forest.
    pub tree_density: f32,
    /// GRASS COVERAGE, 0.1..3.0 as a multiplier on the authored leaf-area
    /// target. The artistic knob: how much grass is on the ground.
    pub grass_density: f32,
    /// GRASS DETAIL, 0.1..1.0. The performance knob: blades per tiller and
    /// segments per blade, with width compensating so cover never changes.
    pub grass_detail: f32,
    /// How strongly plants glow after dark: 1 is as their file says, 0 not at all (engine/street_grass.rs).
    pub plant_glow: f32,
    /// Vegetation LOD (v0.923): tree silhouette-card far cutoff in metres -
    /// the card stage's outer distance. More ladder stages follow.
    pub veg_tree_card_m: f32,
    /// Water near-field mesh depth cap (v0.965, per-type LOD section):
    /// 17 = ~4.8 m wave vertices at the eye, 20 = ~0.6 m. Selection stays
    /// pixel-driven, so this only shapes the closest tens of metres.
    pub water_detail_depth: f32,
    /// Sun shadow map on/off (v0.907), Room light shadows' level id (2026-11-10, data/gui/shadow_levels.json), anti-aliasing and its sharpening (renderer/taa.rs), the blur behind frosted plastic (2026-11-13, renderer/film_blur.rs), Mirror reflections' level id (2026-11-21, data/gui/mirror_levels.json).
    pub sun_shadows: bool,
    /// Shade under roofs and trees on a planet (2026-12-22, renderer/open_sky.rs).
    pub open_sky: bool,
    /// Skin, cloth and paint (2026-12-23, renderer/surface_finishes.rs).
    pub surface_finishes: bool,
    /// Clear pipes and tanks (2026-12-24, renderer/clear_vessels.rs).
    pub clear_vessels: bool,
    pub local_shadows: String,
    pub anti_aliasing: String, pub sharpening: f32, pub film_blur: bool, pub mirror_reflections: String,
    /// Glow around bright lights (2026-12-22, renderer/bloom.rs), 0 (off) to 2.
    pub bloom_strength: f32,
    /// Eyes that adapt over a moment, and to a light's colour, and the picture's own brightening in stops (2026-12-22, renderer/exposure.rs).
    pub eyes_adapt_gradually: bool, pub eyes_adapt_colour: bool, pub night_sight: bool, pub brightness_stops: f32,
    /// Far gardens (2026-12-21, renderer/plant_impostors.rs): the gardens' trees and bushes as pictures past their 3D models.
    pub far_gardens: bool,
    /// Surface reflections' level id (2026-12-22, data/gui/reflection_levels.json): what glossy surfaces mirror.
    pub surface_reflections: String,
    /// How far the ship's detail is drawn (2026-12-23, engine/zone_view.rs): times data/ship/drums.ron's distances.
    pub ship_detail: f32,
    /// Surface marks' level id (2026-12-23, data/marks/levels.ron).
    pub surface_marks: String,
    /// Light in the air's level id (2026-12-23, data/air/levels.ron).
    pub lit_air: String,
    /// How dark a full sun shadow gets, 0..1 (v0.1104). 1.0 = no direct sun
    /// reaches a shadowed surface and the sky-irradiance term fills it, which
    /// is what real shadows are. Lower values leak warm sunlight into shadow.
    pub shadow_strength: f32,
    /// The camera aperture the Sun's glare is the diffraction of, millimetres (Settings > Graphics
    /// > Light and sky, 2026-10-22; renderer/sun_disc.rs `aperture_from_setting_mm`): smaller
    /// spreads the glare wider, as a phone camera's. 30 is a 75 mm lens at f/2.5.
    pub sun_aperture_mm: f32,
    /// The one game clock (2026-09-27, systems::time; Settings > Gameplay >
    /// Time): the time speed (1 = real time, the only speed-up), hours in a
    /// day and days in a year.
    pub time_speed: f32,
    pub hours_per_day: u32,
    pub days_per_year: u32,
    /// How often the garden is worked out, game seconds, 0 for every frame (2026-10-31,
    /// docs/design/farm-clock.md rung 2; Settings > Gameplay > Garden updates;
    /// farming::clock). Every second by default.
    pub garden_update_s: f32,
    pub music: humanity_music::MusicSettings, // Settings > Music (docs/design/music.md 15), config's `music`
    /// Offline progression (operator, 2026-09-21; docs/design/offline-
    /// progression.md): while the game is closed your character keeps living,
    /// so crops grow by the time you were away. Read once when a save is
    /// loaded (save_load::resume_home), not every frame.
    pub offline_progression: bool,
    /// Start every session from the DEFAULT home, keeping only the character
    /// (name, look, outfit). Operator, 2026-09-25: "let's stay in the dev
    /// mode, I don't want to diverge again so that we can make sure I always
    /// see what you build and what our default is." A save that keeps
    /// progress drifts from what a new player sees (his had 1,575 of 1,976
    /// crops dead of thirst while a new player gets a fresh garden). The
    /// progress save on disk is left untouched while it is on.
    ///
    /// OFF BY DEFAULT since 2026-10-04 (the operator's decision: fresh installs
    /// play Normal with progress kept). It was on while the starting home was
    /// built; his own config.json holds it on explicitly, and every test rig
    /// pins it on in its sandbox (scripts/lib/rig-gameplay.js).
    pub fresh_world_each_launch: bool,
    /// Which home stands on your plot in the Dev mode, and so which one its build editor changes
    /// (2026-12-23, picked on the Home page's house card): false, the one everyone on this computer
    /// starts with; true, the character's own. Off by default: an own home kept in a save never
    /// takes the shared one's place unasked. Once a home of their own stands there it is remembered
    /// (engine/own_home.rs `follow_the_mode`), so the next start shows the home they left.
    pub dev_own_home: bool,
    /// Aerial perspective strength (v0.916): how strongly distant land and
    /// sea fade toward sky color. 0 = off, 1 = earthlike.
    pub aerial_strength: f32,
    /// Crepuscular god-ray shaft intensity (0 = off).
    pub godray_intensity: f32,
    /// The dark close to things: a level id of data/lighting/near_shade.ron (renderer/near_shade.rs).
    pub near_shade: String,
    /// How raised surfaces are drawn: a level id of data/materials/surface_relief.ron (renderer/surface_relief.rs).
    pub surface_relief: String,
    /// Screens light the room (renderer/screen_light.rs).
    pub screens_light: bool,
    /// HDR displays (renderer/hdr_display.rs): used when the display is in HDR; its brightest and white as Windows says
    /// them, or as the two numbers say, in nits.
    pub hdr_display: bool,
    pub hdr_from_display: bool,
    pub hdr_peak_nits: f32,
    pub hdr_white_nits: f32,
    /// How large the world is drawn: a level id of data/lighting/render_scale.ron (renderer/render_scale.rs).
    pub render_scale: String,
    /// How the glass roof over the ship's rings is by day: the id of a row of `roofs` in data/ship/sunline.ron.
    pub ship_roof: String,
    /// The look of the picture, by id, and how much of it (renderer/picture_look.rs).
    pub picture_look: String,
    pub picture_look_strength: f32,
    /// When what is out of focus is blurred, what motion is, by id, and how strongly (renderer/camera_blur.rs).
    pub depth_of_field: String,
    pub motion_blur: String,
    pub motion_blur_strength: f32,
    /// Where pictures a person takes go, empty for a HumanityOS folder in their Pictures, and whether the screenshot
    /// key leaves the game's interface out of them (engine/pictures.rs).
    pub picture_folder: String,
    pub picture_without_interface: bool,
    /// How leaves and grass take the light: a level id of data/lighting/leaves.ron (renderer/leaves.rs).
    pub leaf_light: String,
    /// How finely the ship's outside is drawn (2026-12-26, renderer/big_leaves.rs `OUTSIDE_LEVELS`).
    pub outside_detail: String,
    /// How the sea near the eye is drawn: a level id of data/water/clear_water.ron (renderer/clear_water.rs).
    pub clear_water: String,
    /// Max icosphere subdivision level for sky planets (0-9; level 6 is
    /// ~82k faces, levels 8-9 are the heavy close-approach tiers -- see
    /// terrain::planet::MAX_SKY_SUBDIVISION for the face/memory table).
    /// Stored as f32 for the slider; rounded at use.
    pub planet_max_subdiv: f32,
    /// Chunked planetary LOD (2026-07-11): when a heightmap-bearing planet
    /// (Earth) fills the screen, stream camera-following quadtree patches
    /// (~54 m triangles near the surface) instead of the heavy uniform
    /// close-approach spheres. Off keeps the pre-chunk behavior (uniform
    /// levels 8-9 near a planet). See terrain::planet_chunks.
    pub planet_chunked: bool,
    /// Geomorph crossfades (v0.920): terrain LOD splits/merges dissolve
    /// over ~0.3 s with a complementary screen-door dither instead of
    /// popping. Off = instant swaps (the pre-v0.920 behavior, kept as the
    /// A/B reference and safety hatch). See planet_chunks::FadePair.
    pub terrain_lod_fade: bool,
    /// Analytic scattering atmosphere shells (v0.807): per-pixel single
    /// scattering (blue limb, warm terminator, in-atmosphere sky gradient).
    /// Off = the old fresnel-tinted shell -- kept forever-dev style as the
    /// A/B reference and as a safety hatch for GPUs that dislike the math.
    /// See pbr_simple.wgsl type 14 + renderer::atmosphere.
    pub planet_atmo_scatter: bool,
    /// Animated procedural cloud shells (clouds increment 1): the drifting,
    /// sun-lit cloud deck on planets that declare cloud_coverage in their
    /// RON (Earth). Off skips the shell entirely (no material, no draw).
    /// See pbr_simple.wgsl type 15 + renderer::clouds.
    pub planet_clouds: bool,
    /// Live Earth weather (v0.874): real NASA cloud cover placed on the
    /// in-game sky; background fetch + disk cache; procedural fallback
    /// wherever the satellite map has no data.
    pub live_weather: bool,
    /// Lightning and thunder in storms (2026-12-23, engine/lightning.rs).
    pub lightning: bool,
    /// Track the orbital home station (in-world ring + label; the Maps page's Track toggle).
    pub track_station: bool,
    /// Maps opens where it was left instead of on you (Maps increment 1, decision 2).
    pub maps_open_where_left: bool,
    /// Talking characters, embeddable-ai.md 10: gui/talk/chat.rs `TALK_WRITTEN` or `TALK_CONVERSATIONAL`.
    pub ai_talk_mode: String,
    /// Which brain: "auto" (`ai::models::pick_brain`) or a choice id the person picked.
    pub ai_brain: String,
    /// The talk card's one-time offer of AI was dismissed (5.2 item 4): it stays dismissed.
    pub ai_talk_offer_dismissed: bool,
    /// Read websites inside HumanityOS (the readable web, 2026-09-16). OFF
    /// by default and independent of the privacy tier: a person who wants
    /// no website access from the app never has any. On, a Websites-page
    /// card fetches the page (one HTTPS GET for the URL, plus its images)
    /// and draws it in the in-app web view; off, cards open the OS browser.
    pub readable_web: bool,
    /// How calls and voice rooms connect (Settings > Privacy, 10p): Private (the default),
    /// Direct, or Direct also asking the public STUN server `call_public_stun` names.
    pub call_connection: crate::net::call_connection::CallConnection,
    /// The public STUN server the third call mode asks, by its id in data/net/call_connection.json
    /// (empty: the first listed).
    pub call_public_stun: String,
    /// This device's notification choices: desktop notices, what a notice shows, the sound, the
    /// mutes (src/notifications/settings.rs; docs/design/notifications.md).
    pub notifications: crate::notifications::LocalSettings,
    /// The video file each in-world screen plays, keyed by the placed
    /// instance id, chosen with the screen's Open button (2026-09-18).
    /// Persisted in AppConfig; the data file's `video:` source is only the
    /// default, a remembered file wins on boot.
    pub screen_media: std::collections::BTreeMap<String, std::path::PathBuf>,
    /// Settings > Media: where ffmpeg is (a file or the folder holding it),
    /// for converting a chosen video into WebM AV1 + Opus. Empty = auto.
    pub ffmpeg_path: String,
    /// Planet close-range surface detail (v0.816): animated ocean waves
    /// (moving sun sparkle, Fresnel sky mirror) + land micro-texture under
    /// the photo albedo, on planets with baked per-pixel imagery (Earth).
    /// Anti-alias faded so the orbit view is identical either way. Applies
    /// LIVE: the sky loop rewrites the material flag every frame. See
    /// pbr_simple.wgsl type 12 + renderer::water.
    pub planet_surface_detail: bool,
    /// Real waves (2026-12-23, engine/sea.rs): the sea a wind raises, in place of the simple one's few waves. Live.
    pub real_waves: bool,
    /// Underwater clarity (v0.1054, operator: "I can easily see the sea floor
    /// everywhere as if there's no actual depth darkening... we should
    /// introduce like a setting for it"). 0 = physical: real seawater
    /// extinction, so red dies within metres and the view goes blue then black
    /// with depth. 1 = the old unlimited visibility, which they explicitly want
    /// KEPT because it is how you go find places like Challenger Deep.
    pub water_clarity: f32,
    /// Precipitation density multiplier (v0.1060). Scales BOTH the spawn rate
    /// and the emitter population cap, so it can actually build a downpour
    /// rather than saturating against the RON ceiling. Deliberately allowed to
    /// go to 10x so the operator can find the limits.
    pub precip_density: f32,
    /// Weather fog/dust extinction multiplier (v0.1060). 0 = no weather fog.
    pub fog_density: f32,
    /// How much of every effect is drawn: a level's id (data/gui/effect_levels.json).
    pub effects: String,
    /// How many people a town square holds: a level's id (data/crowd/town_day.ron).
    pub townspeople: String,
    /// Single hairs up close: a level's id (data/characters/hair.ron `single`).
    pub single_hairs: String,
    /// How smooth bare skin is up close: times the points of data/characters/finer.ron, 0 the body as made.
    pub skin_smoothness: f32,
    /// The whole picture's look: a row of data/looks.ron, or empty for the picture as it is.
    pub look: String,
    /// A line round the thing the use key would work on.
    pub outlines: bool,
    /// How close a machine must be before it shows its dot, its name and its card.
    pub label_reach: LabelReach,
    /// Far-tree canopy card sheet (v0.1022). Default off: reads as grid
    /// squares at altitude; superseded by the impostor arc. Kept for A/B.
    pub far_tree_sheet: bool,
    /// Cloud quality (clouds increment 3): "low" = the painted deck,
    /// "medium" = the 10-sample field march, "high" = the volumetric
    /// 3D-noise system (default). Applies live: the cloud material is
    /// cached per (body, quality) and rebuilt on the next frame the deck
    /// draws. See pbr_simple.wgsl cloud_layer + renderer::clouds.
    pub cloud_quality: String,
    /// Everything at its best (2026-12-23, gui/graphics_presets.rs): the graphics choice that stays chosen.
    pub best: crate::gui::graphics_presets::Kept,
    /// The person's own mix, put by while a ready-made choice is on.
    pub graphics_own: serde_json::Map<String, serde_json::Value>,
    /// The folded groups standing open (widgets/fold.rs), by their ids, and which everyday setting the live picture is of.
    pub folds: std::collections::BTreeSet<&'static str>,
    pub looked_at: &'static str,
    /// What a page shows of a setting before it is chosen (gui/widgets/setting_preview.rs). Never saved.
    pub preview: crate::gui::widgets::setting_preview::Previews,
    /// Download new packs as they come (2026-12-23, src/gui/new_packs.rs): off until the person turns it on.
    pub new_packs: crate::gui::new_packs::Choice,
    // Audio
    /// Tiled light lists (clustering L1b): bounds per-pixel light cost by
    /// screen tile, lifting the light cap 256 -> 2048. Off = classic loop.
    pub lights_tiled: bool,
    /// Bounced light detail: a level id from data/gui/bounced_light_detail.json
    /// (the room light probes' spacing and cap, `renderer::room_probes_gpu`).
    /// Applies live through `engine::room_gi`.
    pub bounced_light_detail: String,
    /// Furniture detail: a level id from data/gui/furniture_detail.json (`gui::furniture_detail`).
    pub furniture_detail: String,
    /// Garment textures: a level id from data/gui/garment_textures.json (512, 1K, 2K; live).
    pub garment_textures: String,
    /// Settings > Data > Map packs, on the phone (2026-12-09, crate::map_packs): the Maps page starts
    /// the map pack download by itself while on Wi-Fi, and pauses it on mobile data. Off by default.
    pub map_packs_on_wifi: bool,
    pub master_volume: f32,
    pub music_volume: f32,
    pub sfx_volume: f32,
    /// Independent interface-sound volume (button clicks / UI feedback). Routed
    /// through the "ui" bus, so it is separate from `sfx_volume`. See AppConfig::ui_volume.
    pub ui_volume: f32,
    /// The notifications volume: every notice's chime, the "notifications" bus (BUG-265).
    pub notifications_volume: f32,
    /// Whether interface sounds play at all (the "Interface sounds" toggle).
    pub ui_sounds_enabled: bool,
    /// "Even out loudness" (Settings > Sound, 2026-11-06): every sound played at its kind's loudness
    /// (humanity_core::audio::levels; the engine hands it to the mixer every frame). See
    /// AppConfig::even_loudness.
    pub even_loudness: bool,
    // Controls
    pub mouse_sensitivity: f32,
    pub invert_y: bool,
    /// Aim assist on in-world screens (2026-11-06, docs/design/in-world-screens.md): the nearest
    /// clickable thing within the cone is outlined and takes the click. On by default.
    pub screen_aim_assist: bool,
    /// Its cone, in degrees (the range and the default are data/gui/screens.json's `aim`).
    pub screen_aim_cone_deg: f32,
    // Appearance
    /// The size of everything, in percent (100 to 200): the whole app's zoom (gui/font_size.rs).
    pub font_size: f32,
    /// The top menu's second row previews a category while the pointer rests on its button
    /// (navigation rung 2, pages/escape_menu.rs). On by default.
    pub nav_preview: bool,
    /// How per-setting descriptions are shown on THIS page (v0.1116): Full
    /// (inline, tightened) / Hover ("(?)" marker) / Off. See `HintDisplay`.
    pub hint_display: HintDisplay,
    /// The language the app's words are shown in, a `data/i18n/<code>.json`
    /// code (2026-10-22). See `gui/i18n.rs`; English fills any gap.
    pub language: String,
    //Notifications: no Settings fields - the live prefs are relay-synced
    // (GuiState::notif_*, edited by Settings > Notifications AND the chat DM
    // cog; v0.980 removed the dead notify_*/dnd_* placebos nothing read).
    // Gameplay
    /// The gameplay settings' levels (2026-11-11, gui/gameplay_levels.rs and
    /// data/gameplay/levels.json): setting id to level id, for body heat, illness and injury, farm
    /// animals, carrying weight, death, the mining drone, the walking pace, animation and hostile
    /// wildlife. Read through `gameplay_levels::level_of`, which gives the file's default for a
    /// setting never chosen. Saved as AppConfig::gameplay; published by engine::survival_env and
    /// each system's bridge. The person's OWN levels: in a server's shared world the systems read
    /// the server's instead (`level`, gui/server_rules.rs).
    pub gameplay: std::collections::BTreeMap<String, String>,
    /// Survival-needs speed: scales hunger/thirst/energy decay in the food
    /// system (1.0 = normal, 0 = paused). v0.791, with slowed base rates.
    pub vitals_drain: f32,
    /// Show my body in first person (rung 2b; default true, the old body-less view false). AppConfig::fp_body.
    pub fp_body: bool,
    /// Reduce motion (rung 2b): the first-person eye off the drawn head (default false). AppConfig::reduce_motion.
    pub reduce_motion: bool,
    /// Soften flashes (2026-12-25): the game's bright flashes swell gently instead (default false).
    /// AppConfig::soft_flashes. Ask [`SettingsState::soft_light`], which Reduce motion answers too.
    pub soft_flashes: bool,
    /// The line on the floor to where a task sends you, and the ring on the next turn (AppConfig::quest_way, on by default; its
    /// switch stands with the tasks, pages/quests.rs).
    pub quest_way: bool,
    /// Camera shake, 0 to 1 (default 1; 2026-12-23): how much a hit moves the picture. AppConfig::camera_shake.
    pub camera_shake: f32,
    /// Press once instead of holding (2026-12-23): one press starts a hold control and another stops it
    /// (default false). AppConfig::press_once.
    pub press_once: bool,
    /// Knocks at the door of my home are heard (default true). AppConfig::hear_knocks.
    pub hear_knocks: bool,
    /// Crouch (2026-11-09): false holds the key (default), true toggles it. AppConfig::crouch_toggle.
    pub crouch_toggle: bool,
    /// Pipe markings (2026-10-04, engine::pipe_markers): false is Simplified (one band of the
    /// content's main colour per marker, the default), true is Full (the scheme's whole marker,
    /// main-additional-main). Saved as AppConfig::pipe_marking_full.
    pub pipe_marking_full: bool,
    /// Which survival bars the HUD draws (2026-09-25). See HudVitals.
    pub hud_vitals: crate::config::HudVitals,
    /// Play mode (task #50): Normal | Creative | Dev -- one ladder for every
    /// cheat/scope gate (see `crate::config::PlayMode` + `Capability` for the
    /// tested truth table). Persisted in AppConfig; edited as radios in
    /// Settings > Gameplay; shown as a HUD tag when not Normal. Normal is the
    /// default (2026-10-04; Dev was, while the operator alone played); his
    /// own config.json and every test rig set Dev explicitly.
    pub play_mode: crate::config::PlayMode,
    /// The row of effects along the first street, in Dev mode (gui/effects_row.rs `draw_card`).
    pub effects_row: bool,
    // Privacy (the "Profile Visible to Others" `profile_visible` was removed 2026-11-03, BUG-235:
    // nothing read it)
    pub online_status_visible: bool,
    /// Chosen privacy tier id (data/gui/privacy_tiers.json). Empty =
    /// never chosen: as private as can be. (2026-08-23)
    pub privacy_tier: String,
    /// Settings > Safety, "Warnings on messages" (step F, 10g): On by default; Off hides them all.
    pub warnings_on_messages: bool,
    /// People the server has not verified are seen and heard in the shared world (engine/block.rs `hides`).
    pub see_visitors: bool,
    /// How many lines of each conversation's last message the DM list shows, 0 for names only
    /// (2026-11-03; Settings > Privacy and the DMs cog; pages/chat/dm_rows.rs).
    pub dm_preview_lines: u8,
    /// The report dialog's "Help outside this server" country, last picked on this device (10e-ii):
    /// a code, "other", or empty (never picked). Kept here only; never sent anywhere.
    pub outside_help_country: String,
    /// Your place (widgets/place_picker.rs): the id of a place in data/laws/laws.json, or empty until the
    /// person chooses one on How-to or Laws. Kept on this device only; never sent anywhere.
    pub place: String,
    /// Files in messages, the attach step's switch, the kept files cap (net/files_policy.rs).
    pub files_in_messages: crate::net::files_policy::FilesInMessages,
    /// Per-person controls, from each profile card (net/person_controls.rs). Never sent anywhere.
    pub person_controls: crate::net::person_controls::PeopleControls,
    /// The Media page's Your folders (pages/files/your_folders.rs): folders on this computer the
    /// person added to look through. Kept on this device only; never sent anywhere.
    pub files_folders: Vec<std::path::PathBuf>,
    /// The Media page's view and the split of its three panes (2026-10-19, pages/files/panes.rs).
    pub files_layout: crate::gui::pages::files::panes::Layout,
    /// The Apps page's Added by you (pages/apps/games.rs): each game or program's name and program. Kept on this device only.
    pub apps_added: Vec<crate::games::AddedApp>,
    /// The Apps page's view (2026-10-19): Grid or List, the order, the part and categories shown.
    pub apps_view: crate::gui::pages::apps::View,
    /// The Apps page's "Get covers for Epic games from Epic's servers" (2026-10-19, off unless turned on).
    pub apps_epic_covers: bool,
    /// Whether the Apps page's "How this page works" is open (2026-10-20, closed until opened).
    pub apps_how_open: bool,
    /// Whether the Files page's "How this page works" is open (2026-10-20, closed until opened).
    pub files_how_open: bool,
    /// The Roadmap as a plain list instead of a path of worlds (2026-12-25, pages/roadmap.rs).
    pub roadmap_list: bool,
    /// The How-to page (2026-10-23, pages/how_to.rs): Short or Full, whether its "How this page
    /// works" is open, and the split of its three panes.
    pub how_to_view: crate::how_to::view::View,
    pub how_to_how_open: bool,
    /// Each page whose guide the person opened or folded (2026-12-24, widgets/page_guide.rs), by page id.
    pub page_guides: std::collections::BTreeMap<String, bool>,
    pub how_to_layout: Vec<f32>,
    // Data
    pub seed_phrase_visible: bool,
    // Restoring from the recovery phrase
    pub seed_phrase_input: String,
    pub seed_phrase_recovery_status: String,
    pub seed_phrase_show_recover: bool,
    /// The server's gameplay rules while in its shared world, else None (2026-11-21; never saved): `level` reads them (gui/server_rules.rs).
    pub server_rules: Option<crate::relay::storage::GameplayRules>,
}

impl SettingsState {
    /// Is every bright flash of the game shown as a gentle light instead: an effect's `still` version, lightning
    /// that only swells, and one flash a second at most? For Soften flashes, and for Reduce motion, whose calm it is part of.
    pub fn soft_light(&self) -> bool {
        self.reduce_motion || self.soft_flashes
    }
}

#[cfg(feature = "native")]
impl Default for SettingsState {
    fn default() -> Self {
        Self {
            front: true,
            category: SettingsCategory::Graphics,
            scroll_to_section: None,
            find: Default::default(),
            fullscreen: false,
            window_mode: crate::config::WindowMode::default(),
            vsync: true,
            fps_foreground: 120,
            fps_foreground_unlimited: true,
            fps_background: 30,
            fps_background_sync: true,
            fov: 90.0,
            render_distance: 500.0,
            planet_detail: true,
            sky_orbit_mode: "planets".to_string(),
            sky_constellations: true,
            sky_milkyway_glow: true,
            sky_milkyway_intensity: 1.0,
            sky_glow_tier: "standard".to_string(),
            star_catalog_tier: "auto".to_string(),
            world_prep: "on_play".to_string(),
            sky_star_halos: true,
            sky_stars_in_light: 0.25,
            planet_lod_px: 10.0,
            terrain_split_px: 4.0,
            terrain_patch_budget: 2048.0,
            terrain_detail_distance: 1.5,
            terrain_builds_per_frame: 64.0,
            tree_model_distance: humanity_core::lod_registry::category("tree").map(|c| c.model_m).unwrap_or(120.0),
            // v0.1109: defaults are the shipped engine constants, so exposing
            // these three changed nothing about how the world looks.
            near_tree_budget: crate::config::NEAR_TREE_BUDGET_DEFAULT,
            grass_far_m: humanity_terrain::grass::GRASS_FAR_M,
            grass_harvest_cap: crate::config::GRASS_HARVEST_CAP_DEFAULT,
            tree_density: 0.6,
            grass_density: 1.0,
            grass_detail: 0.6,
            plant_glow: 1.0,
            veg_tree_card_m: humanity_core::lod_registry::category("tree").map(|c| c.card_m).unwrap_or(1500.0),
            water_detail_depth: 20.0,
            surface_marks: crate::renderer::surface_marks::DEFAULT_LEVEL.to_string(),
            lit_air: crate::renderer::lit_air::DEFAULT_LEVEL.to_string(),
            sun_shadows: true, open_sky: true, surface_finishes: true, clear_vessels: true, surface_reflections: crate::renderer::reflect::DEFAULT_LEVEL.to_string(), local_shadows: crate::renderer::local_shadows::DEFAULT_LEVEL.to_string(), anti_aliasing: crate::renderer::taa::DEFAULT_MODE.to_string(), sharpening: crate::renderer::taa::DEFAULT_SHARPENING, film_blur: true, mirror_reflections: crate::renderer::mirror::DEFAULT_LEVEL.to_string(), far_gardens: true, ship_detail: 1.0,
            bloom_strength: crate::renderer::bloom::DEFAULT_STRENGTH, eyes_adapt_gradually: true, brightness_stops: 0.0,
            shadow_strength: 1.0,
            sun_aperture_mm: crate::renderer::sun_disc::DEFAULT_APERTURE_MM,
            eyes_adapt_colour: true, night_sight: true,
            time_speed: humanity_systems::time::DEFAULT_TIME_SPEED,
            hours_per_day: humanity_systems::time::DEFAULT_HOURS_PER_DAY,
            days_per_year: humanity_systems::time::DEFAULT_DAYS_PER_YEAR,
            garden_update_s: humanity_systems::farming::clock::DEFAULT_INTERVAL_S as f32,
            music: humanity_music::MusicSettings::default(),
            offline_progression: true,
            // Progress is kept between launches by default (2026-10-04).
            fresh_world_each_launch: false,
            dev_own_home: false,
            aerial_strength: 1.0,
            godray_intensity: 0.55,
            near_shade: crate::renderer::near_shade::DEFAULT_LEVEL.to_string(),
            surface_relief: crate::renderer::surface_relief::DEFAULT_LEVEL.to_string(),
            leaf_light: crate::renderer::leaves::DEFAULT_LEVEL.to_string(),
            outside_detail: crate::renderer::big_leaves::OUTSIDE_LEVEL.to_string(),
            clear_water: crate::renderer::clear_water::DEFAULT_LEVEL.to_string(),
            screens_light: true,
            hdr_display: true,
            hdr_from_display: true,
            hdr_peak_nits: crate::renderer::scene_target::hdr_display::limits().unknown_peak,
            hdr_white_nits: crate::renderer::scene_target::hdr_display::limits().unknown_white,
            render_scale: crate::renderer::taa::render_scale::NATIVE.to_string(),
            ship_roof: humanity_ship::sunline::CLEAR_ROOF.to_string(),
            picture_look: crate::renderer::picture_look::NATURAL.to_string(),
            picture_look_strength: crate::renderer::picture_look::DEFAULT_STRENGTH,
            depth_of_field: crate::renderer::camera_blur::DEFAULT_CHOICE.to_string(),
            motion_blur: crate::renderer::camera_blur::DEFAULT_CHOICE.to_string(),
            motion_blur_strength: crate::renderer::camera_blur::DEFAULT_STRENGTH,
            picture_folder: String::new(),
            picture_without_interface: false,
            planet_max_subdiv: 6.0,
            planet_chunked: true,
            terrain_lod_fade: true,
            planet_atmo_scatter: true,
            planet_clouds: true,
            // Default OFF (2026-08-24): the live map's far-placement handoff
            // visibly replaced the deck mid-ascent; procedural is coherent
            // at every altitude. The Settings toggle turns it back on.
            live_weather: false,
            lightning: true,
            readable_web: false,
            call_connection: crate::net::call_connection::CallConnection::Private,
            call_public_stun: String::new(),
            notifications: crate::notifications::LocalSettings::default(),
            screen_media: std::collections::BTreeMap::new(),
            ffmpeg_path: String::new(),
            track_station: true,
            maps_open_where_left: false,
            ai_talk_mode: "conversational".into(),
            ai_brain: "auto".into(),
            ai_talk_offer_dismissed: false,
            planet_surface_detail: true,
            real_waves: false,
            water_clarity: default_water_clarity(),
            precip_density: default_precip_density(),
            fog_density: default_fog_density(),
            effects: crate::renderer::effect_levels::DEFAULT_LEVEL.to_string(),
            townspeople: humanity_ship::town_life::DEFAULT_LEVEL.to_string(),
            single_hairs: humanity_core::hair_recipe::DEFAULT_SINGLE.to_string(),
            skin_smoothness: 1.0,
            look: String::new(),
            outlines: true,
            label_reach: LabelReach::default(),
            far_tree_sheet: false,
            cloud_quality: "high".to_string(),
            best: Default::default(),
            graphics_own: Default::default(),
            folds: Default::default(),
            looked_at: "",
            preview: Default::default(),
            new_packs: Default::default(),
            lights_tiled: false,
            bounced_light_detail: crate::renderer::bounced_light_detail::DEFAULT_DETAIL.to_string(),
            furniture_detail: crate::gui::furniture_detail::DEFAULT_LEVEL.to_string(),
            garment_textures: crate::gui::garment_textures::DEFAULT_LEVEL.to_string(),
            map_packs_on_wifi: false,
            master_volume: 0.8,
            music_volume: 0.33, // config.rs default_music_volume: a third
            sfx_volume: 0.7,
            ui_volume: 1.0,
            notifications_volume: 1.0,
            ui_sounds_enabled: true,
            even_loudness: true,
            mouse_sensitivity: 0.25,
            invert_y: false,
            screen_aim_assist: true,
            screen_aim_cone_deg: crate::gui::screen_tuning::tuning().aim.cone_deg_default,
            font_size: font_size::DEFAULT_PERCENT,
            nav_preview: true,
            hint_display: HintDisplay::default(),
            language: "en".to_string(),
            gameplay: Default::default(), server_rules: None,
            vitals_drain: 1.0,
            fp_body: true, reduce_motion: false, soft_flashes: false, quest_way: true, camera_shake: 1.0,
            press_once: false,
            hear_knocks: true,
            crouch_toggle: false,
            pipe_marking_full: false,
            hud_vitals: crate::config::HudVitals::default(),
            play_mode: crate::config::PlayMode::default(),
            effects_row: true,
            // Off until a choice, as every server keeps a new member (BUG-240; config.rs).
            online_status_visible: false,
            privacy_tier: String::new(),
            warnings_on_messages: true,
            see_visitors: true,
            dm_preview_lines: crate::gui::pages::chat::dm_rows::DEFAULT_LINES,
            outside_help_country: String::new(),
            place: String::new(),
            files_in_messages: Default::default(),
            person_controls: Default::default(),
            files_folders: Vec::new(),
            files_layout: Default::default(),
            apps_added: Vec::new(),
            apps_view: Default::default(),
            apps_epic_covers: false,
            apps_how_open: false,
            files_how_open: false,
            roadmap_list: false,
            how_to_view: Default::default(),
            how_to_how_open: false,
            page_guides: Default::default(),
            how_to_layout: crate::gui::pages::how_to::SHARES.to_vec(),
            seed_phrase_visible: false,
            seed_phrase_input: String::new(),
            seed_phrase_recovery_status: String::new(),
            seed_phrase_show_recover: false,
        }
    }
}
