//! Compile-time embedded data files for offline operation.
//!
//! All critical game data is embedded via `include_str!` so the app works
//! without any external files. The AssetManager tries disk first (for modding)
//! and falls back to these constants when the file is missing.

// ── Core game data (CSV) ────────────────────────────────────────────
pub const ITEMS_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/items.csv"));
pub const RECIPES_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/recipes.csv"));
pub const MATERIALS_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/materials.csv"));
pub const COMPONENTS_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/components.csv"));
pub const PLANTS_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/plants.csv"));
pub const GAME_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/game.csv"));

// ── Skills ──────────────────────────────────────────────────────────
pub const SKILLS_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/skills/skills.csv"));
/// Each skill's ladder of named stages, the family order and what each verb teaches (skills rung 1).
pub const SKILL_STAGES_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/skills/stages.json"));
pub const SKILL_FAMILIES_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/skills/families.json"));
pub const SKILL_PRACTICE_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/skills/practice.json"));
/// Practice quality (skills rung 2, 2026-11-15): variety and help per level of skill learning, and the
/// Library guide written for each stage of a skill.
pub const SKILL_PRACTICE_QUALITY_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/skills/practice_quality.json"));
pub const SKILL_GUIDES_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/skills/guides.json"));

// ── Chemistry ───────────────────────────────────────────────────────
pub const ELEMENTS_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/chemistry/elements.csv"));
pub const ALLOYS_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/chemistry/alloys.csv"));
pub const COMPOUNDS_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/chemistry/compounds.csv"));
pub const GASES_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/chemistry/gases.csv"));
pub const TOXINS_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/chemistry/toxins.csv"));

// ── Asteroids ───────────────────────────────────────────────────────
/// The home's 3D printers, and how every kind of thing is made (docs/design/ore-to-parts.md rung 3).
pub const PRINTERS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/printing/printers.ron"));
pub const MADE_HOW_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/printing/made_how.ron"));
pub const RECIPE_MASS_NOTES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/recipe_mass_notes.ron"));
pub const PUT_TOGETHER_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/printing/put_together.ron"));
pub const RECYCLER_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/printing/recycler.ron"));
pub const FEEDSTOCK_FORMS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/feedstock/forms.ron"));
pub const ASTEROID_ROCK_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/asteroids/rock.ron"));
/// The asteroids a new world starts with (ship homes increment 6: moved out of lib.rs's startup so
/// a server save made fresh starts with the same belt; src/save_load.rs `fresh_asteroids`).
pub const ASTEROID_BELT_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/asteroids/belt.ron"));
/// The fleet's stores and the meal time (increment 6 lane 1D: the mess hall counter reads them).
pub const SHIP_STORES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/food/ship_stores.ron"));
/// The fleet ledger's kinds; the counter reads which good is a meal.
pub const FLEET_LEDGER_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/fleet_ledger.ron"));

// ── JSON data ───────────────────────────────────────────────────────
pub const GLOSSARY_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/glossary.json"));
// The How-to page's own words (2026-10-23, pages/how_to/words.rs), so a bare exe's page never
// shows a bare key. The how-tos themselves are read from data/how_to/ (an index arrives with
// increment 4, which is when the Workshop page needs one without a data folder).
pub const HOW_TO_WORDS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/how_to/words.json"));
// v0.199.0: Sol moved to the multi-system shape under data/star_systems/.
// SOLAR_SYSTEM_JSON now points at the new file. See
// docs/design/cosmos-architecture.md for the schema.
// 2026-08-12 (artificial-planet increment 5): cosmos::sol_bodies() now loads
// this DISK FIRST via read_data_or_embedded, so editing a mass or adding a
// body is a data drop + restart, no rebuild. This embedded copy is the
// fallback that keeps a bare portable exe working.
pub const SOLAR_SYSTEM_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/star_systems/sol.json"));
pub const STAR_SYSTEMS_INDEX_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/star_systems/index.json"));
// ── The Maps page's overlays and belts (Maps increment 2; the native page only, so the
// relay build does not carry them) ──
#[cfg(feature = "native")]
pub const MAPS_LAYERS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/maps/layers.ron"));
#[cfg(feature = "native")]
pub const MAPS_REFERENCE_ORBITS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/maps/reference_orbits.ron"));
#[cfg(feature = "native")]
pub const MAPS_LAGRANGE_PAIRS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/maps/lagrange_pairs.ron"));
/// How often the app looks for a new version (Settings > Updates "How often", 2026-11-29,
/// src/updater/choices.rs).
#[cfg(feature = "native")]
pub const UPDATER_CHECK_EVERY_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/updater/check_every.json"));
/// The servers a release's big files may also come from (2026-11-29, src/updater/choices.rs).
#[cfg(feature = "native")]
pub const UPDATER_MIRRORS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/updater/mirrors.json"));
/// When a desktop update asks before fetching the files its install never had (2026-11-29,
/// src/updater/choices.rs).
#[cfg(feature = "native")]
pub const UPDATER_LARGE_DOWNLOAD_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/updater/large_download.json"));
/// What giving goes to, as the Donate page and the server ship it (src/relay/storage/giving.rs).
pub const DONATE_STEPS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/donate/steps.json"));
pub const DONATE_WISHLIST_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/donate/wishlist.json"));
pub const DONATE_PARTS_DREAM_PC_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/donate/parts/dream-pc.json"));
/// The votes that are ready to be opened (src/gui/pages/votes_open.rs).
pub const FIRST_VOTES_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/governance/first_votes.json"));
/// 20,000 real minor-planet orbits from the Minor Planet Center's MPCORB
/// (scripts/build-belts.js; its terms: docs/reference/findings/2026-10-21-mpc-orbit-data.md).
#[cfg(feature = "native")]
pub const MAPS_BELTS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/maps/belts.json"));
pub const SOLAR_SYSTEM_LEGACY_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/solar-system.json"));
pub const EXTERNAL_CATALOG_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/external/catalog.json"));
pub const START_MENU_LEFT_OUT_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/external/start_menu.json"));
pub const THIS_COMPUTER_LEFT_OUT_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/external/this_computer.json"));
pub const CITIES_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/cities.json"));
pub const COASTLINES_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/coastlines.json"));
pub const CONSTELLATIONS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/constellations.json"));
pub const MILKY_WAY_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/milky-way.json"));
pub const STARS_CATALOG_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/stars-catalog.json"));
pub const STARS_NAMED_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/stars-named.json"));

// ── TOML config ─────────────────────────────────────────────────────
pub const CONFIG_TOML: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/config.toml"));
pub const CALENDAR_TOML: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/calendar.toml"));
pub const PLAYER_TOML: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/player.toml"));
/// The default key of every action (2026-12-08, operator: "Can we not make all bindings rebindable in
/// a human readable format editable with a text editor like notepad++?"): read from the data folder
/// first, this copy when it is missing or does not read (input/bindings.rs says how it meets the
/// person's own keybinds.toml). Ungated like every file the data folder is written from (the relay writes one too).
pub const KEYBINDS_TOML: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/keybinds.toml"));

// ── GUI theme (RON) ─────────────────────────────────────────────────
pub const THEME_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/theme.ron"));
/// The ready-made themes: one starts from the light one of them when its page is light, so without it a light
/// theme would have the dark one's pale words (src/gui/theme/share.rs).
pub const THEME_THEMES_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/looks/themes.json"));
/// How small and how large each number of the theme may be: the Theme page's sliders' ends, and what a
/// theme from someone else is held to (src/gui/theme/ready.rs).
pub const THEME_RANGES_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/looks/ranges.json"));
/// The sets of colours for color-blind eyes: a person's own look keeps the one they chose, whichever theme it has
/// on (src/gui/theme/eyes.rs).
pub const THEME_CHARTS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/looks/charts.json"));
pub const SCENIC_VIEWS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/scenic_views.ron"));

// ── Planet definitions (RON) ────────────────────────────────────────
pub const PLANET_EARTH_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/planets/earth.ron"));
pub const PLANET_MARS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/planets/mars.ron"));
pub const PLANET_MOON_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/planets/moon.ron"));
pub const PLANET_PLUTO_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/planets/pluto.ron"));
/// Resources + status for the in-world planet-info tooltip (v0.856). Embedded so a
/// distributed exe without the data/ folder still shows the curated table.
pub const PLANET_TOOLTIPS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/planets/tooltips.json"));
/// Media ingest rules for the in-world video screens (the picker's video
/// extensions and where to look for ffmpeg, docs/design/media-player.md).
/// Embedded so an exe shipped without its data/ folder still finds ffmpeg
/// at the common install spots.
pub const MEDIA_INGEST_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/media/ingest.json"));
/// The kinds of notice, mute lengths and sounds (docs/design/notifications.md). Ungated though only
/// the desktop app reads it, because EMBEDDED_KEYS (which every build checks) lists it.
pub const NOTIFICATIONS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/notifications/notifications.json"));
/// The kinds of link the phone app opens (a server's join link; src/links/mod.rs, 2026-11-30).
/// Ungated though only the app reads it, as NOTIFICATIONS_JSON is.
pub const LINK_KINDS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/links/kinds.json"));
/// How long the unfinished-software warning can be muted for (docs/design/app-bottom-strip.md,
/// section 3.5). Ungated though only the desktop app reads it, as NOTIFICATIONS_JSON is.
pub const WIP_MUTE_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/wip_mute.json"));
/// The top menu (docs/design/navigation.md, rung 1; src/gui/navigation.rs), so a data folder
/// without the file still has a menu. Ungated though only the desktop app reads it, as WIP_MUTE_JSON is.
pub const NAVIGATION_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/navigation.json"));
/// Your home's dashboard layout (2026-12-18; src/gui/pages/your_home/layout.rs), so a data folder
/// without the file still lays the page out. Ungated though only the desktop app reads it, as
/// NAVIGATION_JSON is.
pub const YOUR_HOME_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/your_home.ron"));
/// Avatar's columns: which section stands in which column (src/gui/pages/avatar/layout.rs).
pub const AVATAR_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/avatar.ron"));
/// The sites the Profile page's Social links recognise (2026-11-29; src/gui/pages/profile_links.rs),
/// so a data folder without the file still names them. Ungated though only the desktop app reads
/// it, as NAVIGATION_JSON is.
pub const SOCIAL_SITES_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/social/sites.json"));
/// The gameplay settings' levels (2026-11-11; src/gui/gameplay_levels.rs), so a data folder without
/// the file still offers every level. Ungated though only the desktop app reads it, as NAVIGATION_JSON is.
pub const GAMEPLAY_LEVELS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gameplay/levels.json"));
/// How many people a server's shared world takes and how the rest wait (2026-12-23; src/relay/world_line.rs), so a
/// server without the file still has its limit.
pub const WORLD_LINE_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/server/world_line.ron"));
/// How much a server may send in a month and how it makes that last (2026-12-23; src/relay/traffic.rs).
pub const TRAFFIC_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/server/traffic.ron"));
/// How long a home on the ship is kept for somebody who stays away (2026-12-24; src/relay/handlers/homes_away.rs).
pub const HOMES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/server/homes.ron"));
/// Check a coin (humanity-protocol, coin_facts.rs): the launch sites and trading pools it
/// knows by name, who here earns from a coin, and the coin it opens on.
pub const COINS_KNOWN_PROGRAMS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/coins/known_programs.json"));
/// How much of a message the DM list can show (src/gui/pages/chat/dm_rows.rs), so a data folder
/// without the file still offers the choice. Ungated though only the desktop app reads it, as
/// NAVIGATION_JSON is.
pub const DM_PREVIEW_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/dm_preview.json"));
/// Which sections stand under which picture on the front of Settings (src/gui/pages/settings/groups.rs).
pub const SETTINGS_GROUPS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/settings_groups.json"));

/// The Calendar event form's choices (src/gui/pages/calendar.rs): the reminder choices and the colour
/// a new event starts with. Ungated though only the desktop app reads it, as DM_PREVIEW_JSON is.
pub const CALENDAR_EVENT_FORM_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/calendar/event_form.json"));

// ── Solar system body definitions (RON) ─────────────────────────────
pub const SOLAR_BODY_EARTH_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/solar_system/earth.ron"));
pub const SOLAR_BODY_MARS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/solar_system/mars.ron"));
pub const SOLAR_BODY_SUN_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/solar_system/sun.ron"));

// ── World data (RON) ───────────────────────────────────────────────
pub const WORLD_SOLAR_SYSTEM_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/world/solar_system.ron"));
pub const WORLD_SPAWN_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/world/spawn.ron"));
pub const WORLD_PLAYER_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/world/player.ron"));
/// What dying costs in each Death mode (2026-10-04, systems::death_pack).
pub const WORLD_GIVING_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/world/giving.ron"));
pub const WORLD_DEATH_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/world/death.ron"));

// ── Ship data (RON) ────────────────────────────────────────────────
pub const SHIP_BRIDGE_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ships/bridge.ron"));
pub const SHIP_LAYOUT_MEDIUM_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ships/layout_medium.ron"));
pub const SHIP_REACTOR_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ships/reactor.ron"));
pub const SHIP_STARTER_FLEET_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ships/starter_fleet.ron"));

// ── Quest data (RON) ───────────────────────────────────────────────
pub const QUEST_CONSTRUCTION_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/quests/construction.ron"));
pub const QUEST_EXPLORATION_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/quests/exploration.ron"));
pub const QUEST_FARMING_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/quests/farming.ron"));
pub const QUEST_TUTORIAL_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/quests/tutorial.ron"));
pub const QUEST_GETTING_STARTED_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/quests/getting_started.ron"));
/// The survival chains, rung 1 (2026-11-20, docs/design/quest-chains.md).
pub const QUEST_SURVIVAL_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/quests/survival.ron"));
// The Travel destinations (2026-10-04): the opening's last step walks to the
// player's own front door, one of these, so an exe shipped without data/ (a
// fresh install extracts only what is listed here) needs them or that step
// could never finish.
pub const ENTITIES_DESTINATIONS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/entities/destinations.ron"));

// ── Blueprint data (RON) ───────────────────────────────────────────
pub const BLUEPRINT_BASIC_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/basic.ron"));
pub const BLUEPRINT_CONSTRUCTION_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/construction.ron"));
pub const BLUEPRINT_HABITAT_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/habitat.ron"));
pub const BLUEPRINT_MATERIALS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/materials.ron"));
pub const BLUEPRINT_OBJECTS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/objects.ron"));

// ── Entity templates (RON) ─────────────────────────────────────────
pub const ENTITY_HUMAN_001_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/entities/human/human_001.ron"));
pub const ENTITY_PLANT_001_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/entities/plants/plant_001.ron"));
pub const ENTITY_TOMATO_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/entities/plants/tomato.ron"));
pub const ENTITY_SUBSTRATE_LOAM_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/entities/substrates/loam_basic.ron"));
pub const ENTITY_SUBSTRATE_001_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/entities/substrates/substrate_001.ron"));

// ── Plots (RON) ────────────────────────────────────────────────────
pub const PLOT_001_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/plots/plot_001.ron"));

// ── Resources (RON) ────────────────────────────────────────────────
pub const RESOURCE_FERTILIZER_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/resources/fertilizer_basic.ron"));
pub const RESOURCE_WATER_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/resources/water_clean.ron"));

// ── i18n / localization (JSON) ──────────────────────────────────────
pub const I18N_EN_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/i18n/en.json"));
pub const I18N_ES_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/i18n/es.json"));
pub const I18N_FR_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/i18n/fr.json"));
pub const I18N_JA_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/i18n/ja.json"));
pub const I18N_ZH_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/i18n/zh.json"));

// ── The chat's commands (JSON): both apps' help and the server's /help ──
pub const CHAT_COMMANDS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/chat_commands.json"));

// ── The first five minutes (JSON): the guided tour's steps, shared with the website ──
pub const ONBOARDING_TOUR_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/onboarding/tour.json"));

// ── Language data (JSON) ────────────────────────────────────────────
pub const LANGUAGE_ACRONYMS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/language/acronyms.json"));
pub const LANGUAGE_DICTIONARY_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/language/dictionary.json"));
pub const LANGUAGE_PARTS_OF_SPEECH_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/language/parts_of_speech.json"));

// ── Gameplay data with runtime loaders (v0.744, distributed-build
//    completeness): these were loaded from disk ONLY, so a zero-file fresh
//    install silently lost machines, containers, vitals, the garden, and the
//    vehicle kits. All small (the set totals ~155 KB). ─────────────────────
pub const STATUS_EFFECTS_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/status_effects.csv"));
pub const CONTAINER_TYPES_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/containers/types.csv"));
pub const CONTAINER_CONTENT_CLASSES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/containers/content_classes.ron"));
pub const CONTAINER_MATERIALS_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/containers/materials.csv"));
pub const CONTAINER_CONTENT_TRAITS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/containers/content_traits.ron"));
pub const CONTAINER_FLUIDS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/containers/fluids.ron"));
pub const CRAFTING_TOOLS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/crafting/tools.ron"));
pub const GARDEN_NUTRIENTS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/garden/nutrients.ron"));
pub const FOOD_SYSTEM_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/food_system.ron"));
pub const FOOD_ITEM_PROFILES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/food/item_profiles.ron"));
/// What an illness does to the body's water, and what each medical item's Use does
/// (BUG-162, 2026-10-05: systems::illness and systems::treatment).
pub const MEDICAL_ILLNESSES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/medical/illnesses.ron"));
pub const MEDICAL_TREATMENTS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/medical/treatments.ron"));
/// What a bite or a burn leaves and how a body heals (first-hour audit S8, 2026-10-12:
/// systems::wounds).
pub const MEDICAL_WOUNDS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/medical/wounds.ron"));
/// How hard a landing hurts (2026-10-20: systems::falls, read beside wounds.ron).
pub const MEDICAL_FALLS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/medical/falls.ron"));
/// What too much carbon dioxide or too little oxygen does to a person (2026-12-22: systems::bad_air).
pub const MEDICAL_BAD_AIR_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/medical/bad_air.ron"));
/// The one machine catalog (minimum-home rung 1, 2026-12-12): every machine and furniture type,
/// defined once; the machine files below place them by name.
pub const MACHINES_CATALOG_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/machines/catalog.ron"));
/// The homestead's one household (the ship generator's goal 3, 2026-12-18): one person's furniture
/// and growing beds round the lift. (The acre's home.ron and home_solo.ron, which no start names
/// now, are not built in.)
pub const MACHINES_HOME_CELL_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/machines/home_cell.ron"));
/// The ship's own machines (the Commons), merged into a home file that names them (increment 1a).
pub const MACHINES_SHIP_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/machines/ship.ron"));
/// The homestead's SHIPPED default (data/homes/shipped/, never written by the game): what a
/// neighbour's plot is drawn as (`shipped_home_design`), and the fallback for a game with no
/// data/homes/homestead.ron of its own (`get_embedded("homes/homestead.ron")`, the same design
/// under the own-home header: `own_home_text`), which is that player's own home and every editor
/// Save rewrites. Ship homes increment 2 review, finding 5:
/// the embedded copy was the editable file itself, so a Save in a repo checkout changed what
/// every neighbour looked like at the next build and made every rig refuse the exe as stale.
pub const HOME_HOMESTEAD_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/shipped/homestead.ron"));
/// The park cell's, the commons cell's and the bare cell's SHIPPED designs (2026-12-20 and 2027-01-01, docs/design/home-grid.md
/// sections 10.1, 11.1 and 17.6): every plot of kind "park", "commons" or "meadow" on the generated ring is drawn
/// as one, and nobody claims those cells, so none has an own-home copy.
pub const HOME_PARK_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/shipped/park.ron"));
pub const HOME_COMMONS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/shipped/commons.ron"));
pub const HOME_MEADOW_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/shipped/meadow.ron"));
/// The homestead's other designs (2026-12-22, home-grid.md section 13.3): the houses some neighbours
/// live in, dealt by data/homes/variety/homestead.ron's "design" choice.
pub const HOME_HOMESTEAD_BARN_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/shipped/homestead_barn.ron"));
pub const HOME_HOMESTEAD_COURTYARD_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/shipped/homestead_courtyard.ron"));
pub const HOME_HOMESTEAD_LONG_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/shipped/homestead_long.ron"));
pub const HOME_HOMESTEAD_TOWER_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/shipped/homestead_tower.ron"));
/// The starts (ship homes increment 6, crates/humanity-ship/src/starts.rs): the kinds of home a new player can
/// start in. Built in so a fresh install or a throwaway relay still offers them.
pub const STARTS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/starts.ron"));
/// The ship generator's files (docs/design/ship-generator.md): the world ship the home stands on is
/// made from them at every load (crates/humanity-ship/src/ring_plots.rs, goal 3 of 2026-12-18), so
/// an install that unpacks only these copies still has a ship and a home. A modder's own order file
/// in data/ship/orders/ joins the row from disk; these are the shipped five.
pub const SHIP_DRUMS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/drums.ron"));
pub const SHIP_GEN_RULES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/gen_rules.ron"));
pub const SHIP_ZONE_KINDS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/zone_kinds.ron"));
/// The ship's air: its plants, people and machines (2026-12-21, systems::ship_air).
pub const SHIP_AIR_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/air.ron"));
/// How each kind of life is kept in the gene vault (2026-12-22, systems::gene_vault).
pub const SHIP_GENE_VAULT_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/gene_vault.ron"));
/// The ship's parts under the homes, and what joins them (2026-12-22, systems::sealing).
pub const SHIP_PARTS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/parts.ron"));
/// The refuge's own air: its valve, canisters and oxygen (2026-12-22, systems::sealing::refuge).
pub const SHIP_REFUGE_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/refuge.ron"));
/// The barracks: bunks for good, and how many more in an emergency (humanity_ship::barracks).
pub const SHIP_BARRACKS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/barracks.ron"));
pub const SHIP_SPACE_PROGRAM_TOML: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/space_program.toml"));
pub const SHIP_SHARED_PLACES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/shared_places.ron"));
/// The ship's streets, roads, lanes and tram lines: their kinds, where they lie and where they meet (humanity_ship::ways, 2026-12-31).
pub const WAYS_KINDS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ways/kinds.ron"));
pub const WAYS_RING_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ways/ring.ron"));
pub const WAYS_MEETS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ways/meets.ron"));
/// What every tram stop is built from (tram.rs `TramStop`, 2026-12-23).
pub const SHIP_TRAM_STOP_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/tram_stop.ron"));
/// The names over the doors of the shared places (src/engine/door_signs.rs, 2027-01-01).
pub const SHIP_DOOR_SIGNS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/door_signs.ron"));
/// The folding board at the gate of an open house (src/engine/home_sign.rs, 2026-12-25).
pub const SHIP_OPEN_HOUSE_SIGN_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/open_house_sign.ron"));
/// The home pod the ship builds under every plot (ring_plots.rs `HomePod`, 2026-12-18).
pub const SHIP_HOME_POD_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/home_pod.ron"));

/// Which cells of the ring people can live on, and how many homes stand as themselves
/// (humanity-ship `home_cells::Homes`). Loader: `Homes::load` (disk first).
pub const SHIP_HOMES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/homes.ron"));
pub const SHIP_SHELVES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/stores.ron"));
/// How much glow round bright things (renderer/bloom.rs) and how the eye gets used to the light
/// (renderer/exposure.rs), 2026-12-22.
pub const LIGHTING_BLOOM_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/lighting/bloom.ron"));
pub const LIGHTING_EXPOSURE_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/lighting/exposure.ron"));
/// The dark close to things (renderer/near_shade.rs, 2026-12-23).
pub const LIGHTING_NEAR_SHADE_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/lighting/near_shade.ron"));
/// What is in the air and how finely it is worked out (engine/air.rs, renderer/lit_air.rs, 2026-12-23).
pub const AIR_KINDS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/air/kinds.ron"));
pub const AIR_LEVELS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/air/levels.ron"));
/// Photo mode's leash, lenses and folder (engine/photo_mode.rs, 2026-12-23).
pub const GUI_PHOTO_MODE_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/photo_mode.ron"));
/// How a setting is tried out behind a page (engine/setting_preview.rs, 2027-01-01).
pub const GUI_SETTING_PREVIEWS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/setting_previews.ron"));
/// How a ghost flies out of its body and home again (engine/astral.rs, 2026-12-26).
pub const GUI_ASTRAL_PROJECTION_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/astral_projection.ron"));
/// The looks of the picture (renderer/picture_look.rs, 2026-12-23).
pub const LIGHTING_PICTURE_LOOKS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/lighting/picture_looks.ron"));
/// What stands in the rooms, in their bounced light (renderer/room_blocks.rs, 2026-12-23).
pub const LIGHTING_ROOM_THINGS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/lighting/room_things.ron"));
/// The light of screens (renderer/screen_light.rs, 2026-12-23).
pub const LIGHTING_SCREEN_LIGHT_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/lighting/screen_light.ron"));
/// The picture on an HDR display (renderer/hdr_display.rs, 2026-12-23).
pub const LIGHTING_HDR_DISPLAY_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/lighting/hdr_display.ron"));
/// How large the world is drawn (renderer/render_scale.rs, 2026-12-23).
pub const LIGHTING_RENDER_SCALE_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/lighting/render_scale.ron"));
/// The lens and the shutter (renderer/camera_blur.rs, 2026-12-23).
pub const LIGHTING_CAMERA_BLUR_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/lighting/camera_blur.ron"));
/// Leaves and grass in the light (renderer/leaves.rs, 2026-12-25).
pub const LIGHTING_LEAVES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/lighting/leaves.ron"));
/// Fountains and their pools (renderer/moving_water/, 2026-12-24).
pub const WATER_FOUNTAINS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/water/fountains.ron"));
/// The flood hall (renderer/moving_water/room.rs, 2026-12-24).
pub const WATER_FLOOD_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/water/flood.ron"));
/// How the sea near the eye is drawn (renderer/clear_water.rs, 2026-12-23).
pub const WATER_CLEAR_WATER_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/water/clear_water.ron"));
/// How clear each sea is (renderer/sea_clearness.rs, 2026-12-27).
pub const WATER_SEAS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/water/seas.ron"));
/// How clear lakes and rivers are (engine/map_lakes.rs, 2026-12-23).
pub const WATER_LAKES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/water/lakes.ron"));
/// How raised stones, bark, bricks and boards are (renderer/surface_relief.rs, 2026-12-23).
pub const MATERIALS_SURFACE_RELIEF_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/materials/surface_relief.ron"));
/// Skin, cloth, clear coats and eyes (renderer/surface_finishes.rs, 2026-12-23).
pub const MATERIALS_SURFACE_FINISHES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/materials/surface_finishes.ron"));
/// The marks on surfaces (engine/marks.rs, renderer/surface_marks.rs, 2026-12-23).
pub const MARKS_KINDS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/marks/kinds.ron"));
pub const MARKS_FEET_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/marks/feet.ron"));
pub const MARKS_PLACED_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/marks/placed.ron"));
pub const MARKS_USED_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/marks/used.ron"));
pub const MARKS_PATHS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/marks/paths.ron"));
/// The little railroad on the way to the tram (engine/living_lines.rs).
pub const MARKS_LIVING_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/marks/living.ron"));
pub const MARKS_LEVELS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/marks/levels.ron"));
/// What chalk draws on the streets, and the letters it writes with (crates/humanity-art, 2026-12-24).
pub const ART_DRAWINGS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/art/drawings.ron"));
pub const ART_MURALS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/art/murals.ron"));
pub const ART_PAPERS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/art/papers.ron"));
pub const ART_BOARDS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/art/boards.ron"));
pub const ART_LETTERS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/art/letters.ron"));
/// The lights a person can carry (engine/held_light.rs, 2026-12-23).
pub const LIGHTING_HELD_LIGHTS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/lighting/held_lights.ron"));
/// The floor map in the town square (humanity-ship `floor_map::FloorMapFile`, 2026-12-23).
pub const SHIP_FLOOR_MAP_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/floor_map.ron"));
// What the world ship wears outside (humanity_ship::leaves_and_armor): the big leaves, the armor, the still rings, colors, lamps.
pub const SHIP_FLOWER_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/flower.ron"));
pub const SHIP_ARMOR_LOTUS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/armor_lotus.ron"));
pub const SHIP_STILL_RING_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/still_ring.ron"));
pub const SHIP_OUTSIDE_LOOK_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/outside_look.ron"));
pub const SHIP_OUTSIDE_LAMPS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/outside_lamps.ron"));
pub const SHIP_LETTERS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/letters.ron"));
pub const PATTERN_BRUSH_STROKES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/patterns/brush_strokes.ron"));
pub const PATTERN_FLEET_KIT_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/patterns/fleet_kit.ron"));
pub const PATTERN_FLEET_KIT_AMBER_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/patterns/fleet_kit_amber.ron"));
pub const PATTERN_FLEET_KIT_CHEVRON_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/patterns/fleet_kit_chevron.ron"));
pub const PATTERN_LAGOON_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/patterns/lagoon.ron"));
pub const PATTERN_LEAVES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/patterns/leaves.ron"));
pub const PATTERN_PLAIN_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/patterns/plain.ron"));
pub const PATTERN_SCALES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/patterns/scales.ron"));
pub const PATTERN_STAR_CHART_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/patterns/star_chart.ron"));
pub const PATTERN_STRIPES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/patterns/stripes.ron"));
pub const PATTERN_TILES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/patterns/tiles.ron"));
pub const PATTERN_WAVES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/patterns/waves.ron"));
pub const ART_SEWN_LETTERS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/art/sewn_letters.ron"));
pub const ART_SIGNS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/art/signs.ron"));
pub const SHIP_LOOKS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/looks.ron"));
pub const SHIP_ORDER_SECTOR_CAR_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/orders/sector_car.ron"));
pub const SHIP_ORDER_DRUM1_TRAIN_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/orders/drum1_train.ron"));
pub const SHIP_ORDER_STEEL_SHIP_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/orders/steel_ship.ron"));
/// The files whose loaders came back empty when one did not read (BUG-673, 2026-12-22): the garden
/// plans of the ship's homes and shared places and the recipe that deals them, the rooms, the power
/// parts, what the home's beds grow and how well it feeds, the plants set round it, its trim and pipe
/// lanes, fire and smoke, the drives and what their thrust does to people, and the pages' own lists.
/// Built in, so a typo in one, or one newer than the exe, leaves the shipped copy and not nothing.
/// What grows in the example home of the home showcase (docs/design/home-showcase.md).
pub const HOMES_EXAMPLE_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/example.ron"));
pub const HOMES_FINISHES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/finishes.ron"));
pub const HOMES_STONES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/stones.ron"));
pub const HOMES_CLEAR_VESSELS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/clear_vessels.ron"));
pub const HOMES_JOINED_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/joined.ron"));
/// What is built of timber in parks and gardens (crates/humanity-ship/src/woodwork.rs).
pub const HOMES_WOODWORK_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/woodwork.ron"));
pub const SHIP_LAWNS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/lawns.ron"));
/// Where newcomers arrive in a shared world (crates/humanity-ship/src/arrivals.rs).
pub const SHIP_NEWCOMERS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/newcomers.ron"));
pub const GARDEN_COMMONS_COURT_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/commons_court.ron"));
pub const GARDEN_COMMONS_GREEN_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/commons_green.ron"));
pub const GARDEN_COURTYARD_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/courtyard.ron"));
pub const GARDEN_FORE_GREEN_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/fore_green.ron"));
pub const GARDEN_HENS_RUN_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/hens_run.ron"));
pub const GARDEN_HUB_GREEN_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/hub_green.ron"));
pub const GARDEN_KITCHEN_GARDEN_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/kitchen_garden.ron"));
pub const GARDEN_LAWN_AND_BEDS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/lawn_and_beds.ron"));
pub const GARDEN_MALL_ARCADE_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/mall_arcade.ron"));
pub const GARDEN_MARKET_GARDEN_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/market_garden.ron"));
pub const GARDEN_OPEN_GRASS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/open_grass.ron"));
pub const GARDEN_OPEN_MEADOW_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/open_meadow.ron"));
pub const GARDEN_ORCHARD_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/orchard.ron"));
pub const GARDEN_PARK_ORCHARD_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/park_orchard.ron"));
pub const GARDEN_SOUTH_ORCHARD_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/south_orchard.ron"));
pub const GARDEN_STREET_CHERRIES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/street_cherries.ron"));
pub const GARDEN_STREET_MAPLES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/street_maples.ron"));
pub const GARDEN_TOWN_BACK_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/town_back.ron"));
pub const GARDEN_TOWN_ROOF_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/town_roof.ron"));
pub const GARDEN_TOWN_SQUARE_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/town_square.ron"));
pub const GARDEN_UNDER_GLASS_COOL_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/under_glass_cool.ron"));
pub const GARDEN_UNDER_GLASS_TEMPERATE_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/under_glass_temperate.ron"));
pub const GARDEN_UNDER_GLASS_TROPICAL_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/under_glass_tropical.ron"));
pub const GARDEN_UNDER_GLASS_WARM_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/under_glass_warm.ron"));
pub const GARDEN_WILD_GARDEN_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/gardens/wild_garden.ron"));
pub const HOMES_GREENHOUSES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/greenhouses.ron"));
pub const HOMES_VARIETY_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/variety/homestead.ron"));
pub const ROOMS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/rooms.ron"));
pub const ROOM_ACTIONS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/rooms/room_actions.ron"));
pub const ELECTRICAL_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/electrical.ron"));
pub const WORLD_SHOWCASE_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/world/showcase.ron"));
pub const DECORATIONS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/entities/decorations.ron"));
pub const PARTICLES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/particles.ron"));
/// Where every effect's stand goes on the first street, in Developer mode (src/engine/effects_row.rs).
pub const EFFECTS_ROW_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/dev/effects_row.ron"));
pub const CREDITS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/credits.ron"));
pub const CONTRIBUTIONS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/contributions.json"));
pub const ONBOARDING_QUESTS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/onboarding/quests.json"));
pub const CANNOT_CLOSE_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/self_sufficiency/cannot_close.ron"));
pub const CROP_NUTRITION_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/food/crop_nutrition.ron"));
pub const TRIM_PROFILES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/trim_profiles.ron"));
pub const SHOWROOM_BACKDROPS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/showroom/backdrops.ron"));
pub const SHOWROOM_STAGE_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/showroom/stage.ron"));
pub const SHIP_FLIGHT_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/flight.ron"));
pub const ROUTING_RULES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/routing_rules.ron"));
pub const GROW_MEDIA_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/garden/grow_media.ron"));
pub const VEHICLE_KITS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/vehicles/kits.ron"));
/// The mining drone's running costs: its energy a trip, its dock's charger and its service
/// (first-hour audit S5, 2026-10-12: systems::mining::DroneSpec).
pub const MINING_DRONES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/mining/drones.ron"));
/// The yard that builds the ship's next ring (docs/design/ore-to-parts.md section 5).
pub const SHIP_YARD_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/yard.ron"));
/// The ship's hauler, and what one home's share of a load is (docs/design/ore-to-parts.md section 4.5).
pub const MINING_HAULER_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/mining/hauler.ron"));
pub const AEROPONIC_CONFIGS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/towers/aeroponic_configs.ron"));
pub const PLACES_SEED_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/places/seed.json"));
pub const PRODUCTS_MAKERS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/products/makers.json"));
pub const PRODUCTS_COOLER_MASTER_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/products/cooler_master.json"));
pub const PRODUCTS_CORSAIR_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/products/corsair.json"));
pub const PRODUCTS_FRACTAL_DESIGN_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/products/fractal_design.json"));
pub const PRODUCTS_FRAMEWORK_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/products/framework.json"));
pub const PRODUCTS_LIAN_LI_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/products/lian_li.json"));
pub const PRODUCTS_PHANTEKS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/products/phanteks.json"));
pub const EMPTY_PAGES_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/empty_pages.json"));
pub const HOMES_PLANS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/plans.json"));
pub const HOMES_FIGURES_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/homes/figures.json"));
pub const HOME_OUTLINE_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/home_outline.json"));
pub const FIBONACCI_HOMESTEAD_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/fibonacci_homestead.ron"));
pub const EQUIPMENT_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/equipment.csv"));
pub const CREATURES_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/creatures.csv"));
/// The Library's catalog of things (2026-12-08, docs/design/library-catalog.md): which lists it
/// shows and their columns, and the three lists it reads that nothing above builds in, so the page
/// still shows everything when the data folder is missing.
pub const THINGS_CATEGORIES_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/things/categories.csv"));
pub const THINGS_COLUMNS_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/things/columns.csv"));
pub const ATTACHMENTS_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/attachments.csv"));
pub const MOUNT_KINDS_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/mount_kinds.csv"));
pub const ENCHANTMENTS_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/enchantments.csv"));
pub const LIVESTOCK_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/entities/livestock.ron"));
/// The animals' models, bones and ways of walking (2027-01-01, humanity_animation::animals).
pub const LIVESTOCK_BODIES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/livestock/bodies.ron"));
/// What each kept animal eats and drinks (2026-10-12, systems::animal_care).
pub const LIVESTOCK_CARE_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/livestock/care.ron"));
/// Which farm animals can share ground (2026-12-22, systems::animal_sharing).
pub const LIVESTOCK_SHARING_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/livestock/sharing.ron"));
/// The ring's herds and the ground they walk (2026-12-22, systems::ship_herds).
pub const SHIP_ANIMAL_SECTIONS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/animal_sections.ron"));
/// How creatures walk when they are after somebody (alien invasions rung 1, 2026-12-22).
pub const CREATURE_WALK_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/crowd/creatures.ron"));
/// When the ship is attacked and by what, and the ways in (alien invasions rung 2, 2026-12-22).
pub const ATTACK_SCHEDULE_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/attacks/schedule.ron"));
pub const ATTACK_WAYS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/attacks/ways_in.ron"));
/// How a hit feels (2026-12-23).
pub const HIT_FEEL_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/combat/hit_feel.ron"));
pub const PEOPLE_BLOWS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/combat/people.ron"));
/// Where guns fire and a person may be hurt (combat-on-two-rings.md P1, 2027-01-01).
pub const COMBAT_PLACES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/combat/places.ron"));
/// How each gun behaves (combat-on-two-rings.md R1, 2027-01-01).
pub const COMBAT_SHOTS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/combat/shots.ron"));
/// Range targets: plates, paper and a rail (combat-on-two-rings.md R2, 2027-01-01).
pub const COMBAT_TARGETS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/combat/targets.ron"));
/// A round at the range: lanes, distances, shots (combat-on-two-rings.md R3, 2027-01-01).
pub const COMBAT_RANGE_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/combat/range.ron"));
/// Who holds a street and a town (combat-on-two-rings.md B2, 2027-01-01).
pub const COMBAT_HOLD_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/combat/hold.ron"));
/// Ways in of every street of the back ring (combat-on-two-rings.md B3, 2027-01-02).
pub const COMBAT_WAYS_IN_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/combat/ways_in.ron"));
/// What a person can do about one without fighting (rung 3a, 2026-12-22).
pub const ATTACK_JOBS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/attacks/jobs.ron"));
/// The ship's guard guns (rung 4a, 2026-12-23).
pub const ATTACK_GUNS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/attacks/guns.ron"));
pub const WILD_SPAWNS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/entities/wild_spawns.ron"));
/// The sea's waves by size (humanity-terrain sea_waves.rs).
pub const WATER_SEA_WAVES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/water/sea_waves.ron"));
pub const WEATHER_GROUND_COVER_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/weather/ground_cover.ron"));
pub const WEATHER_SNOW_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/weather/snow.ron"));
/// How often each kind of weather comes (humanity-systems weather_seasons.rs, 2026-12-26).
pub const WEATHER_SEASONS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/weather/seasons.ron"));
/// Where snow lies for weeks (humanity-systems lasting_snow.rs, 2026-12-26).
pub const WEATHER_LASTING_SNOW_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/weather/lasting_snow.ron"));
pub const WEATHER_EVENTS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/weather/events.ron"));
/// Lightning and thunder (engine/lightning.rs, 2026-12-23).
pub const WEATHER_LIGHTNING_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/weather/lightning.ron"));
/// Environment Layer 1, each world's climate (systems::env_layer1, 2026-09-27).
pub const CLIMATE_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/environment/climate.ron"));
/// The environment region kinds (renderer::env_regions) and the craft quality
/// grades (systems::crafting::quality): the last two registries
/// `engine::registries` loads that had no built-in copy, so an installed game
/// whose data folder predates them (the operator's, written 2026-07-11) ran with
/// no regions and every craft ungraded (BUG-163).
pub const REGION_KINDS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/environment/region_kinds.ron"));
pub const MANUFACTURING_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/manufacturing.ron"));
pub const ABILITIES_CSV: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/abilities.csv"));
pub const PROPOSAL_TYPES_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/governance/proposal_types.ron"));
/// The reasons a report may give (design blocking-and-safe-mode.md 10e). Built in so the
/// desktop app can still offer Report when the data folder lacks the file; the relay builds in
/// its own copy in src/relay/handlers/reports.rs.
pub const REPORT_REASONS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/safety/report_reasons.json"));
/// What kinds of files get a word of caution before they are opened (src/net/file_risk.rs).
pub const FILE_RISKS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/safety/file_risks.json"));
/// The warnings shown under received messages (design blocking-and-safe-mode.md 6.3 and 10g).
/// Built in so the desktop app still warns when the data folder lacks the file (net/warnings.rs
/// `load_warnings`); the web client reads the same file.
pub const WARNINGS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/safety/warnings.json"));
/// The help outside this server the report dialog shows for the two danger reasons (design
/// blocking-and-safe-mode.md 10e-ii): emergency numbers and child-report lines per country, dated.
/// Built in so the desktop app still shows them when the data folder lacks the file
/// (net/outside_help.rs `load`); the web client reads the same file.
pub const OUTSIDE_HELP_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/safety/outside_help.json"));
/// The safety presets (design blocking-and-safe-mode.md 10h): the protected setup's settings and every
/// word it shows. Built in so the desktop app still has them when the data folder lacks the file
/// (net/protected.rs `load_preset`); the web client reads the same file.
pub const SAFETY_PRESETS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/safety_presets.json"));
/// How long a household permit is given for (ship homes 5b): the lengths the Household card
/// offers, the one picked first, and how long an ended permit stays listed. Built in so the
/// desktop app still offers them when the data folder lacks the file (net/household.rs
/// `load_lengths`).
pub const SHIP_HOUSEHOLD_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/household.ron"));

// ── Lookup helper ───────────────────────────────────────────────────

/// The SHIPPED design of a home kind (ship homes increment 2): what a neighbour's plot of that
/// kind is drawn as (`HomeDesign::built_in`, crates/humanity-ship/src/neighbours.rs). Never a fallback: the disk
/// copy of a design is this player's own home, so this read never looks at the disk. The
/// shipped designs live in their own folder, data/homes/shipped/, which the game never writes
/// and build.rs FINGERPRINT_INPUTS stamps (BUG-133: a rig must not judge an exe whose built-in
/// designs differ from the tree's), while data/homes/<kind>.ron, the player's own, stays out of
/// the stamp. One row per shipped design kind in `SHIPPED_HOMES`, as each has its own include
/// above.
pub fn shipped_home_design(kind: &str) -> Option<&'static str> {
    SHIPPED_HOMES.iter().find(|(k, _)| *k == kind).map(|(_, text)| *text)
}

/// Every shipped home design: (its id, its RON), the id its file's name. A kind's default design is
/// named after the kind; its others after the kind and what sets them apart ("homestead_tower" is of
/// kind "homestead"). `HomeDesign::built_in_ref` parses each once.
pub const SHIPPED_HOMES: &[(&str, &str)] = &[
    ("homestead", HOME_HOMESTEAD_RON),
    ("homestead_barn", HOME_HOMESTEAD_BARN_RON),
    ("homestead_courtyard", HOME_HOMESTEAD_COURTYARD_RON),
    ("homestead_long", HOME_HOMESTEAD_LONG_RON),
    ("homestead_tower", HOME_HOMESTEAD_TOWER_RON),
    ("park", HOME_PARK_RON),
    ("commons", HOME_COMMONS_RON),
    ("meadow", HOME_MEADOW_RON),
];

/// Where a home kind's shipped design lives under data/, for the test that the game never
/// saves over it (crates/humanity-ship/src/ship_structure.rs). The same file `shipped_home_design` embeds.
pub const SHIPPED_HOMES_DIR: &str = "homes/shipped";

/// The first words of the paragraph that opens every shipped home design, saying it is the
/// shipped default. `own_home_text` leaves that paragraph out.
pub const SHIPPED_NOTE_START: &str = "// THE SHIPPED DEFAULT";

/// A shipped home design's text as a PLAYER'S OWN home starts (the final review of ship homes
/// increment 2): the same design without the opening paragraph that says it is the shipped
/// default, "never written by the game" (from SHIPPED_NOTE_START down to the first bare `//`
/// line). A first run extracts data/homes/<kind>.ron from this (crates/humanity-core/src/storage.rs), and
/// `HomeDesign::save` keeps a file's leading comment block, so with the paragraph in, every
/// installed player's own home claimed forever to be the default the game never writes. What is
/// left is the design's own header, the one data/homes/homestead.ron in the repo carries. A text
/// that does not open with the paragraph is returned whole. A slice of `shipped`, so 'static.
pub fn own_home_text(shipped: &'static str) -> &'static str {
    if !shipped.starts_with(SHIPPED_NOTE_START) {
        return shipped;
    }
    let mut at = 0;
    for line in shipped.split_inclusive('\n') {
        at += line.len();
        if line.trim_end() == "//" {
            return &shipped[at..];
        }
    }
    shipped
}

/// Look up an embedded data string by its relative path (as used by AssetManager).
/// Returns `None` if the path has no embedded fallback.
pub fn get_embedded(path: &str) -> Option<&'static str> {
    // Normalize path separators to forward slashes for matching
    let normalized = path.replace('\\', "/");
    let key = normalized.as_str();

    match key {
        // CSV
        "items.csv" => Some(ITEMS_CSV),
        "recipes.csv" => Some(RECIPES_CSV),
        "materials.csv" => Some(MATERIALS_CSV),
        "components.csv" => Some(COMPONENTS_CSV),
        "plants.csv" => Some(PLANTS_CSV),
        "game.csv" => Some(GAME_CSV),
        "skills/skills.csv" => Some(SKILLS_CSV),
        "skills/stages.json" => Some(SKILL_STAGES_JSON),
        "skills/families.json" => Some(SKILL_FAMILIES_JSON),
        "skills/practice.json" => Some(SKILL_PRACTICE_JSON),
        "skills/practice_quality.json" => Some(SKILL_PRACTICE_QUALITY_JSON),
        "skills/guides.json" => Some(SKILL_GUIDES_JSON),
        "chemistry/elements.csv" => Some(ELEMENTS_CSV),
        "chemistry/alloys.csv" => Some(ALLOYS_CSV),
        "chemistry/compounds.csv" => Some(COMPOUNDS_CSV),
        "chemistry/gases.csv" => Some(GASES_CSV),
        "chemistry/toxins.csv" => Some(TOXINS_CSV),
        "printing/printers.ron" => Some(PRINTERS_RON),
        "printing/made_how.ron" => Some(MADE_HOW_RON),
        "recipe_mass_notes.ron" => Some(RECIPE_MASS_NOTES_RON),
        "printing/put_together.ron" => Some(PUT_TOGETHER_RON),
        "printing/recycler.ron" => Some(RECYCLER_RON),
        "feedstock/forms.ron" => Some(FEEDSTOCK_FORMS_RON),
        "asteroids/rock.ron" => Some(ASTEROID_ROCK_RON),
        "asteroids/belt.ron" => Some(ASTEROID_BELT_RON),
        "food/ship_stores.ron" => Some(SHIP_STORES_RON),
        "ship/fleet_ledger.ron" => Some(FLEET_LEDGER_RON),
        "ship/air.ron" => Some(SHIP_AIR_RON),
        "ship/parts.ron" => Some(SHIP_PARTS_RON),
        "ship/refuge.ron" => Some(SHIP_REFUGE_RON),
        "ship/barracks.ron" => Some(SHIP_BARRACKS_RON),
        "ship/gene_vault.ron" => Some(SHIP_GENE_VAULT_RON),
        "creatures.csv" => Some(CREATURES_CSV),
        "entities/livestock.ron" => Some(LIVESTOCK_RON),
        "livestock/bodies.ron" => Some(LIVESTOCK_BODIES_RON),
        "livestock/care.ron" => Some(LIVESTOCK_CARE_RON),
        "livestock/sharing.ron" => Some(LIVESTOCK_SHARING_RON),
        "ship/animal_sections.ron" => Some(SHIP_ANIMAL_SECTIONS_RON),
        "crowd/creatures.ron" => Some(CREATURE_WALK_RON),
        "attacks/schedule.ron" => Some(ATTACK_SCHEDULE_RON),
        "attacks/ways_in.ron" => Some(ATTACK_WAYS_RON),
        "attacks/jobs.ron" => Some(ATTACK_JOBS_RON),
        "attacks/guns.ron" => Some(ATTACK_GUNS_RON),
        "combat/hit_feel.ron" => Some(HIT_FEEL_RON),
        "combat/people.ron" => Some(PEOPLE_BLOWS_RON),
        "combat/places.ron" => Some(COMBAT_PLACES_RON),
        "combat/shots.ron" => Some(COMBAT_SHOTS_RON),
        "combat/targets.ron" => Some(COMBAT_TARGETS_RON),
        "combat/range.ron" => Some(COMBAT_RANGE_RON),
        "combat/hold.ron" => Some(COMBAT_HOLD_RON),
        "combat/ways_in.ron" => Some(COMBAT_WAYS_IN_RON),
        "entities/wild_spawns.ron" => Some(WILD_SPAWNS_RON),
        "weather/events.ron" => Some(WEATHER_EVENTS_RON),
        "weather/seasons.ron" => Some(WEATHER_SEASONS_RON),
        "weather/lightning.ron" => Some(WEATHER_LIGHTNING_RON),
        "environment/climate.ron" => Some(CLIMATE_RON),
        "environment/region_kinds.ron" => Some(REGION_KINDS_RON),
        "manufacturing.ron" => Some(MANUFACTURING_RON),
        "abilities.csv" => Some(ABILITIES_CSV),
        "governance/proposal_types.ron" => Some(PROPOSAL_TYPES_RON),

        // JSON
        "glossary.json" => Some(GLOSSARY_JSON),
        // v0.199.0: bodies.json moved to star_systems/sol.json. The old
        // path key is kept for backwards-compat with any cached load
        // requests, but new code should use "star_systems/sol.json".
        "solar_system/bodies.json" => Some(SOLAR_SYSTEM_JSON),
        "star_systems/sol.json" => Some(SOLAR_SYSTEM_JSON),
        "star_systems/index.json" => Some(STAR_SYSTEMS_INDEX_JSON),
        #[cfg(feature = "native")]
        "updater/check_every.json" => Some(UPDATER_CHECK_EVERY_JSON),
        #[cfg(feature = "native")]
        "updater/mirrors.json" => Some(UPDATER_MIRRORS_JSON),
        #[cfg(feature = "native")]
        "updater/large_download.json" => Some(UPDATER_LARGE_DOWNLOAD_JSON),
        "donate/steps.json" => Some(DONATE_STEPS_JSON),
        "donate/wishlist.json" => Some(DONATE_WISHLIST_JSON),
        "donate/parts/dream-pc.json" => Some(DONATE_PARTS_DREAM_PC_JSON),
        "governance/first_votes.json" => Some(FIRST_VOTES_JSON),
        #[cfg(feature = "native")]
        "maps/layers.ron" => Some(MAPS_LAYERS_RON),
        #[cfg(feature = "native")]
        "maps/reference_orbits.ron" => Some(MAPS_REFERENCE_ORBITS_RON),
        #[cfg(feature = "native")]
        "maps/lagrange_pairs.ron" => Some(MAPS_LAGRANGE_PAIRS_RON),
        #[cfg(feature = "native")]
        "maps/belts.json" => Some(MAPS_BELTS_JSON),
        "solar-system.json" => Some(SOLAR_SYSTEM_LEGACY_JSON),
        "planets/tooltips.json" => Some(PLANET_TOOLTIPS_JSON),
        "media/ingest.json" => Some(MEDIA_INGEST_JSON),
        "notifications/notifications.json" => Some(NOTIFICATIONS_JSON),
        "links/kinds.json" => Some(LINK_KINDS_JSON),
        "gui/wip_mute.json" => Some(WIP_MUTE_JSON),
        "gui/navigation.json" => Some(NAVIGATION_JSON),
        "gui/your_home.ron" => Some(YOUR_HOME_RON),
        "gui/avatar.ron" => Some(AVATAR_RON),
        "social/sites.json" => Some(SOCIAL_SITES_JSON),
        "gameplay/levels.json" => Some(GAMEPLAY_LEVELS_JSON),
        "server/world_line.ron" => Some(WORLD_LINE_RON),
        "server/traffic.ron" => Some(TRAFFIC_RON),
        "server/homes.ron" => Some(HOMES_RON),
        "coins/known_programs.json" => Some(COINS_KNOWN_PROGRAMS_JSON),
        "gui/dm_preview.json" => Some(DM_PREVIEW_JSON),
        "gui/settings_groups.json" => Some(SETTINGS_GROUPS_JSON),
        "calendar/event_form.json" => Some(CALENDAR_EVENT_FORM_JSON),
        "external/catalog.json" => Some(EXTERNAL_CATALOG_JSON),
        "external/start_menu.json" => Some(START_MENU_LEFT_OUT_JSON),
        "external/this_computer.json" => Some(THIS_COMPUTER_LEFT_OUT_JSON),
        "cities.json" => Some(CITIES_JSON),
        "coastlines.json" => Some(COASTLINES_JSON),
        "constellations.json" => Some(CONSTELLATIONS_JSON),
        "milky-way.json" => Some(MILKY_WAY_JSON),
        "stars-catalog.json" => Some(STARS_CATALOG_JSON),
        "stars-named.json" => Some(STARS_NAMED_JSON),

        // TOML
        "config.toml" => Some(CONFIG_TOML),
        "calendar.toml" => Some(CALENDAR_TOML),
        "player.toml" => Some(PLAYER_TOML),
        "keybinds.toml" => Some(KEYBINDS_TOML),

        // RON — GUI
        "gui/theme.ron" => Some(THEME_RON),
        "gui/looks/charts.json" => Some(THEME_CHARTS_JSON),
        "gui/looks/ranges.json" => Some(THEME_RANGES_JSON),
        "gui/looks/themes.json" => Some(THEME_THEMES_JSON),
        "scenic_views.ron" => Some(SCENIC_VIEWS_RON),

        // RON — Planets
        "planets/earth.ron" => Some(PLANET_EARTH_RON),
        "planets/mars.ron" => Some(PLANET_MARS_RON),
        "planets/moon.ron" => Some(PLANET_MOON_RON),
        "planets/pluto.ron" => Some(PLANET_PLUTO_RON),

        // RON — Solar system bodies
        "solar_system/earth.ron" => Some(SOLAR_BODY_EARTH_RON),
        "solar_system/mars.ron" => Some(SOLAR_BODY_MARS_RON),
        "solar_system/sun.ron" => Some(SOLAR_BODY_SUN_RON),

        // RON — World
        "world/solar_system.ron" => Some(WORLD_SOLAR_SYSTEM_RON),
        "world/spawn.ron" => Some(WORLD_SPAWN_RON),
        "world/player.ron" => Some(WORLD_PLAYER_RON),
        "world/death.ron" => Some(WORLD_DEATH_RON),
        "world/giving.ron" => Some(WORLD_GIVING_RON),

        // RON — Ships
        "ships/bridge.ron" => Some(SHIP_BRIDGE_RON),
        "ships/layout_medium.ron" => Some(SHIP_LAYOUT_MEDIUM_RON),
        "ships/reactor.ron" => Some(SHIP_REACTOR_RON),
        "ships/starter_fleet.ron" => Some(SHIP_STARTER_FLEET_RON),

        // RON — Quests
        "quests/construction.ron" => Some(QUEST_CONSTRUCTION_RON),
        "quests/exploration.ron" => Some(QUEST_EXPLORATION_RON),
        "quests/farming.ron" => Some(QUEST_FARMING_RON),
        "quests/tutorial.ron" => Some(QUEST_TUTORIAL_RON),
        "quests/getting_started.ron" => Some(QUEST_GETTING_STARTED_RON),
        "quests/survival.ron" => Some(QUEST_SURVIVAL_RON),
        "entities/destinations.ron" => Some(ENTITIES_DESTINATIONS_RON),

        // RON — Blueprints
        "blueprints/basic.ron" => Some(BLUEPRINT_BASIC_RON),
        "blueprints/construction.ron" => Some(BLUEPRINT_CONSTRUCTION_RON),
        "blueprints/habitat.ron" => Some(BLUEPRINT_HABITAT_RON),
        "blueprints/materials.ron" => Some(BLUEPRINT_MATERIALS_RON),
        "blueprints/objects.ron" => Some(BLUEPRINT_OBJECTS_RON),

        // RON — Entities
        "entities/human/human_001.ron" => Some(ENTITY_HUMAN_001_RON),
        "entities/plants/plant_001.ron" => Some(ENTITY_PLANT_001_RON),
        "entities/plants/tomato.ron" => Some(ENTITY_TOMATO_RON),
        "entities/substrates/loam_basic.ron" => Some(ENTITY_SUBSTRATE_LOAM_RON),
        "entities/substrates/substrate_001.ron" => Some(ENTITY_SUBSTRATE_001_RON),

        // RON — Plots
        "plots/plot_001.ron" => Some(PLOT_001_RON),

        // RON — Resources
        "resources/fertilizer_basic.ron" => Some(RESOURCE_FERTILIZER_RON),
        "resources/water_clean.ron" => Some(RESOURCE_WATER_RON),

        // JSON — the How-to page's words
        "how_to/words.json" => Some(HOW_TO_WORDS_JSON),

        // JSON — i18n
        "i18n/en.json" => Some(I18N_EN_JSON),
        "i18n/es.json" => Some(I18N_ES_JSON),
        "i18n/fr.json" => Some(I18N_FR_JSON),
        "i18n/ja.json" => Some(I18N_JA_JSON),
        "i18n/zh.json" => Some(I18N_ZH_JSON),

        // JSON — the first five minutes
        "onboarding/tour.json" => Some(ONBOARDING_TOUR_JSON),

        // JSON — Language
        "language/acronyms.json" => Some(LANGUAGE_ACRONYMS_JSON),
        "language/dictionary.json" => Some(LANGUAGE_DICTIONARY_JSON),
        "language/parts_of_speech.json" => Some(LANGUAGE_PARTS_OF_SPEECH_JSON),

        // Gameplay data with runtime loaders (v0.744)
        "status_effects.csv" => Some(STATUS_EFFECTS_CSV),
        "containers/types.csv" => Some(CONTAINER_TYPES_CSV),
        "containers/content_classes.ron" => Some(CONTAINER_CONTENT_CLASSES_RON),
        "containers/materials.csv" => Some(CONTAINER_MATERIALS_CSV),
        "containers/content_traits.ron" => Some(CONTAINER_CONTENT_TRAITS_RON),
        "containers/fluids.ron" => Some(CONTAINER_FLUIDS_RON),
        "crafting/tools.ron" => Some(CRAFTING_TOOLS_RON),
        "garden/nutrients.ron" => Some(GARDEN_NUTRIENTS_RON),
        "food_system.ron" => Some(FOOD_SYSTEM_RON),
        "food/item_profiles.ron" => Some(FOOD_ITEM_PROFILES_RON),
        "medical/illnesses.ron" => Some(MEDICAL_ILLNESSES_RON),
        "medical/treatments.ron" => Some(MEDICAL_TREATMENTS_RON),
        "medical/wounds.ron" => Some(MEDICAL_WOUNDS_RON),
        "medical/falls.ron" => Some(MEDICAL_FALLS_RON),
        "medical/bad_air.ron" => Some(MEDICAL_BAD_AIR_RON),
        "machines/catalog.ron" => Some(MACHINES_CATALOG_RON),
        "machines/home_cell.ron" => Some(MACHINES_HOME_CELL_RON),
        "machines/ship.ron" => Some(MACHINES_SHIP_RON),
        // The player's OWN home, as a game with none on disk starts it: the shipped design under
        // the own-home header (`own_home_text`), never the shipped file's own header.
        "homes/homestead.ron" => Some(own_home_text(HOME_HOMESTEAD_RON)),
        "homes/starts.ron" => Some(STARTS_RON),
        "ship/drums.ron" => Some(SHIP_DRUMS_RON),
        "ship/flower.ron" => Some(SHIP_FLOWER_RON),
        "ship/armor_lotus.ron" => Some(SHIP_ARMOR_LOTUS_RON),
        "ship/still_ring.ron" => Some(SHIP_STILL_RING_RON),
        "ship/outside_look.ron" => Some(SHIP_OUTSIDE_LOOK_RON),
        "ship/outside_lamps.ron" => Some(SHIP_OUTSIDE_LAMPS_RON),
        "ship/letters.ron" => Some(SHIP_LETTERS_RON),
        "patterns/brush_strokes.ron" => Some(PATTERN_BRUSH_STROKES_RON),
        "patterns/fleet_kit.ron" => Some(PATTERN_FLEET_KIT_RON),
        "patterns/fleet_kit_amber.ron" => Some(PATTERN_FLEET_KIT_AMBER_RON),
        "patterns/fleet_kit_chevron.ron" => Some(PATTERN_FLEET_KIT_CHEVRON_RON),
        "patterns/lagoon.ron" => Some(PATTERN_LAGOON_RON),
        "patterns/leaves.ron" => Some(PATTERN_LEAVES_RON),
        "patterns/plain.ron" => Some(PATTERN_PLAIN_RON),
        "patterns/scales.ron" => Some(PATTERN_SCALES_RON),
        "patterns/star_chart.ron" => Some(PATTERN_STAR_CHART_RON),
        "patterns/stripes.ron" => Some(PATTERN_STRIPES_RON),
        "patterns/tiles.ron" => Some(PATTERN_TILES_RON),
        "patterns/waves.ron" => Some(PATTERN_WAVES_RON),
        "art/sewn_letters.ron" => Some(ART_SEWN_LETTERS_RON),
        "art/signs.ron" => Some(ART_SIGNS_RON),
        "ship/gen_rules.ron" => Some(SHIP_GEN_RULES_RON),
        "ship/zone_kinds.ron" => Some(SHIP_ZONE_KINDS_RON),
        "ship/space_program.toml" => Some(SHIP_SPACE_PROGRAM_TOML),
        "ship/shared_places.ron" => Some(SHIP_SHARED_PLACES_RON),
        "ship/tram_stop.ron" => Some(SHIP_TRAM_STOP_RON),
        "ways/kinds.ron" => Some(WAYS_KINDS_RON),
        "ways/ring.ron" => Some(WAYS_RING_RON),
        "ways/meets.ron" => Some(WAYS_MEETS_RON),
        "ship/home_pod.ron" => Some(SHIP_HOME_POD_RON),
        "ship/open_house_sign.ron" => Some(SHIP_OPEN_HOUSE_SIGN_RON),
        "ship/door_signs.ron" => Some(SHIP_DOOR_SIGNS_RON),
        "ship/homes.ron" => Some(SHIP_HOMES_RON),
        "ship/stores.ron" => Some(SHIP_SHELVES_RON),
        "lighting/bloom.ron" => Some(LIGHTING_BLOOM_RON),
        "lighting/exposure.ron" => Some(LIGHTING_EXPOSURE_RON),
        "lighting/held_lights.ron" => Some(LIGHTING_HELD_LIGHTS_RON),
        "air/kinds.ron" => Some(AIR_KINDS_RON),
        "air/levels.ron" => Some(AIR_LEVELS_RON),
        "materials/surface_finishes.ron" => Some(MATERIALS_SURFACE_FINISHES_RON),
        "materials/surface_relief.ron" => Some(MATERIALS_SURFACE_RELIEF_RON),
        "lighting/leaves.ron" => Some(LIGHTING_LEAVES_RON),
        "water/clear_water.ron" => Some(WATER_CLEAR_WATER_RON),
        "water/flood.ron" => Some(WATER_FLOOD_RON),
        "water/fountains.ron" => Some(WATER_FOUNTAINS_RON),
        "water/lakes.ron" => Some(WATER_LAKES_RON),
        "water/seas.ron" => Some(WATER_SEAS_RON),
        "lighting/hdr_display.ron" => Some(LIGHTING_HDR_DISPLAY_RON),
        "lighting/room_things.ron" => Some(LIGHTING_ROOM_THINGS_RON),
        "lighting/screen_light.ron" => Some(LIGHTING_SCREEN_LIGHT_RON),
        "lighting/render_scale.ron" => Some(LIGHTING_RENDER_SCALE_RON),
        "lighting/camera_blur.ron" => Some(LIGHTING_CAMERA_BLUR_RON),
        "lighting/picture_looks.ron" => Some(LIGHTING_PICTURE_LOOKS_RON),
        "gui/astral_projection.ron" => Some(GUI_ASTRAL_PROJECTION_RON),
        "gui/photo_mode.ron" => Some(GUI_PHOTO_MODE_RON),
        "gui/setting_previews.ron" => Some(GUI_SETTING_PREVIEWS_RON),
        "marks/kinds.ron" => Some(MARKS_KINDS_RON),
        "marks/feet.ron" => Some(MARKS_FEET_RON),
        "marks/placed.ron" => Some(MARKS_PLACED_RON),
        "marks/used.ron" => Some(MARKS_USED_RON),
        "marks/paths.ron" => Some(MARKS_PATHS_RON),
        "marks/living.ron" => Some(MARKS_LIVING_RON),
        "marks/levels.ron" => Some(MARKS_LEVELS_RON),
        "art/drawings.ron" => Some(ART_DRAWINGS_RON),
        "art/murals.ron" => Some(ART_MURALS_RON),
        "art/papers.ron" => Some(ART_PAPERS_RON),
        "art/boards.ron" => Some(ART_BOARDS_RON),
        "art/letters.ron" => Some(ART_LETTERS_RON),
        "lighting/near_shade.ron" => Some(LIGHTING_NEAR_SHADE_RON),
        "weather/ground_cover.ron" => Some(WEATHER_GROUND_COVER_RON),
        "weather/snow.ron" => Some(WEATHER_SNOW_RON),
        "weather/lasting_snow.ron" => Some(WEATHER_LASTING_SNOW_RON),
        "water/sea_waves.ron" => Some(WATER_SEA_WAVES_RON),
        "ship/floor_map.ron" => Some(SHIP_FLOOR_MAP_RON),
        "ship/looks.ron" => Some(SHIP_LOOKS_RON),
        "ship/orders/sector_car.ron" => Some(SHIP_ORDER_SECTOR_CAR_RON),
        "ship/orders/drum1_train.ron" => Some(SHIP_ORDER_DRUM1_TRAIN_RON),
        "ship/orders/steel_ship.ron" => Some(SHIP_ORDER_STEEL_SHIP_RON),
        "garden/grow_media.ron" => Some(GROW_MEDIA_RON),
        "vehicles/kits.ron" => Some(VEHICLE_KITS_RON),
        "mining/drones.ron" => Some(MINING_DRONES_RON),
        "mining/hauler.ron" => Some(MINING_HAULER_RON),
        "ship/yard.ron" => Some(SHIP_YARD_RON),
        "towers/aeroponic_configs.ron" => Some(AEROPONIC_CONFIGS_RON),
        "places/seed.json" => Some(PLACES_SEED_JSON),
        "home_outline.json" => Some(HOME_OUTLINE_JSON),
        "gui/empty_pages.json" => Some(EMPTY_PAGES_JSON),
        "products/makers.json" => Some(PRODUCTS_MAKERS_JSON),
        "products/cooler_master.json" => Some(PRODUCTS_COOLER_MASTER_JSON),
        "products/corsair.json" => Some(PRODUCTS_CORSAIR_JSON),
        "products/fractal_design.json" => Some(PRODUCTS_FRACTAL_DESIGN_JSON),
        "products/framework.json" => Some(PRODUCTS_FRAMEWORK_JSON),
        "products/lian_li.json" => Some(PRODUCTS_LIAN_LI_JSON),
        "products/phanteks.json" => Some(PRODUCTS_PHANTEKS_JSON),
        "homes/plans.json" => Some(HOMES_PLANS_JSON),
        "homes/figures.json" => Some(HOMES_FIGURES_JSON),
        "blueprints/fibonacci_homestead.ron" => Some(FIBONACCI_HOMESTEAD_RON),
        "equipment.csv" => Some(EQUIPMENT_CSV),
        "things/categories.csv" => Some(THINGS_CATEGORIES_CSV),
        "things/columns.csv" => Some(THINGS_COLUMNS_CSV),
        "attachments.csv" => Some(ATTACHMENTS_CSV),
        "mount_kinds.csv" => Some(MOUNT_KINDS_CSV),
        "enchantments.csv" => Some(ENCHANTMENTS_CSV),
        "safety/report_reasons.json" => Some(REPORT_REASONS_JSON),
        "safety/file_risks.json" => Some(FILE_RISKS_JSON),
        "safety/warnings.json" => Some(WARNINGS_JSON),
        "safety/outside_help.json" => Some(OUTSIDE_HELP_JSON),
        "gui/safety_presets.json" => Some(SAFETY_PRESETS_JSON),
        "ship/household.ron" => Some(SHIP_HOUSEHOLD_RON),
        "homes/example.ron" => Some(HOMES_EXAMPLE_RON),
        "homes/finishes.ron" => Some(HOMES_FINISHES_RON),
        "homes/stones.ron" => Some(HOMES_STONES_RON),
        "homes/woodwork.ron" => Some(HOMES_WOODWORK_RON),
        "homes/clear_vessels.ron" => Some(HOMES_CLEAR_VESSELS_RON),
        "homes/joined.ron" => Some(HOMES_JOINED_RON),
        "ship/lawns.ron" => Some(SHIP_LAWNS_RON),
        "ship/newcomers.ron" => Some(SHIP_NEWCOMERS_RON),
        "homes/gardens/commons_court.ron" => Some(GARDEN_COMMONS_COURT_RON),
        "homes/gardens/commons_green.ron" => Some(GARDEN_COMMONS_GREEN_RON),
        "homes/gardens/courtyard.ron" => Some(GARDEN_COURTYARD_RON),
        "homes/gardens/fore_green.ron" => Some(GARDEN_FORE_GREEN_RON),
        "homes/gardens/hens_run.ron" => Some(GARDEN_HENS_RUN_RON),
        "homes/gardens/hub_green.ron" => Some(GARDEN_HUB_GREEN_RON),
        "homes/gardens/kitchen_garden.ron" => Some(GARDEN_KITCHEN_GARDEN_RON),
        "homes/gardens/lawn_and_beds.ron" => Some(GARDEN_LAWN_AND_BEDS_RON),
        "homes/gardens/mall_arcade.ron" => Some(GARDEN_MALL_ARCADE_RON),
        "homes/gardens/market_garden.ron" => Some(GARDEN_MARKET_GARDEN_RON),
        "homes/gardens/open_grass.ron" => Some(GARDEN_OPEN_GRASS_RON),
        "homes/gardens/open_meadow.ron" => Some(GARDEN_OPEN_MEADOW_RON),
        "homes/gardens/orchard.ron" => Some(GARDEN_ORCHARD_RON),
        "homes/gardens/park_orchard.ron" => Some(GARDEN_PARK_ORCHARD_RON),
        "homes/gardens/south_orchard.ron" => Some(GARDEN_SOUTH_ORCHARD_RON),
        "homes/gardens/street_cherries.ron" => Some(GARDEN_STREET_CHERRIES_RON),
        "homes/gardens/street_maples.ron" => Some(GARDEN_STREET_MAPLES_RON),
        "homes/gardens/town_back.ron" => Some(GARDEN_TOWN_BACK_RON),
        "homes/gardens/town_roof.ron" => Some(GARDEN_TOWN_ROOF_RON),
        "homes/gardens/town_square.ron" => Some(GARDEN_TOWN_SQUARE_RON),
        "homes/gardens/under_glass_cool.ron" => Some(GARDEN_UNDER_GLASS_COOL_RON),
        "homes/gardens/under_glass_temperate.ron" => Some(GARDEN_UNDER_GLASS_TEMPERATE_RON),
        "homes/gardens/under_glass_tropical.ron" => Some(GARDEN_UNDER_GLASS_TROPICAL_RON),
        "homes/gardens/under_glass_warm.ron" => Some(GARDEN_UNDER_GLASS_WARM_RON),
        "homes/gardens/wild_garden.ron" => Some(GARDEN_WILD_GARDEN_RON),
        "homes/greenhouses.ron" => Some(HOMES_GREENHOUSES_RON),
        "homes/variety/homestead.ron" => Some(HOMES_VARIETY_RON),
        "rooms.ron" => Some(ROOMS_RON),
        "rooms/room_actions.ron" => Some(ROOM_ACTIONS_RON),
        "electrical.ron" => Some(ELECTRICAL_RON),
        "world/showcase.ron" => Some(WORLD_SHOWCASE_RON),
        "entities/decorations.ron" => Some(DECORATIONS_RON),
        "particles.ron" => Some(PARTICLES_RON),
        "dev/effects_row.ron" => Some(EFFECTS_ROW_RON),
        "credits.ron" => Some(CREDITS_RON),
        "contributions.json" => Some(CONTRIBUTIONS_JSON),
        "onboarding/quests.json" => Some(ONBOARDING_QUESTS_JSON),
        "self_sufficiency/cannot_close.ron" => Some(CANNOT_CLOSE_RON),
        "food/crop_nutrition.ron" => Some(CROP_NUTRITION_RON),
        "blueprints/trim_profiles.ron" => Some(TRIM_PROFILES_RON),
        "showroom/backdrops.ron" => Some(SHOWROOM_BACKDROPS_RON),
        "showroom/stage.ron" => Some(SHOWROOM_STAGE_RON),
        "ship/flight.ron" => Some(SHIP_FLIGHT_RON),
        "routing_rules.ron" => Some(ROUTING_RULES_RON),

        _ => None,
    }
}

/// Read a data file from `data_dir`, falling back to the embedded copy when
/// the disk file is absent/unreadable (v0.744): disk-first keeps modding
/// working, the fallback keeps a zero-file fresh install complete.
///
/// For a file the caller then PARSES, use `load_data_or_embedded` instead.
/// This hands back the disk text whatever is in it, so a file this version
/// cannot read is not caught here (BUG-163).
pub fn read_data_or_embedded(data_dir: &std::path::Path, rel: &str) -> Option<String> {
    note_read(rel);
    match std::fs::read_to_string(data_dir.join(rel)) {
        Ok(s) => Some(s),
        Err(e) => {
            let built_in = get_embedded(rel)?;
            note_builtin_copy(rel, format_args!("{} could not be read ({e})", data_dir.join(rel).display()));
            Some(built_in.to_string())
        }
    }
}

/// Build data/<rel> with `build`: the data folder's copy when THIS VERSION CAN
/// READ ALL OF IT, otherwise the copy built into this exe (BUG-163). THE loader
/// for a data file that is parsed; every registry goes through it.
///
/// Why: the data folder can hold files older than the game reading them
/// (docs/design/data-folder-updates.md). Until 2026-10-12 an update replaced only
/// the exe and nothing rewrote the folder; since then a start brings every file
/// nobody edited up to date (storage/refresh.rs), but an edited file is kept as
/// it is, and may be one this version cannot read. A folder written
/// before 2026-10-05 still had status_effects.csv's `dispel_type` column; the
/// status effect rows now refuse a column they do not declare, the CSV parser
/// skipped each refused row and went on, and the registry loaded EMPTY (no
/// slowdowns, no Well Fed healing, no illness, no medicine), with a warning per
/// row and nothing else.
///
/// The rule:
/// - The disk copy is built inside `data_parse::refusing_rows`, so a single
///   CSV row this version cannot read refuses the file. When it builds, it is
///   used: a modded file wins, whatever it changes, adds or leaves out.
/// - Otherwise (missing, unreadable, a row refused, does not parse) the built-in
///   copy is used, and `note_builtin_copy` says which file and why in ONE line
///   (a rig refuses that run, BUG-133).
/// - With no built-in copy, what this version can read of the disk copy is used
///   (a CSV's readable rows, each skipped row logged), as before.
///
/// Err only when there is nothing to use: it names the file and why. The log has it by then, so a
/// caller that reads the file again and again need not say it again.
///
/// A file that cannot be used is said ONCE, in the log and on the screen, until what is wrong with
/// it changes or it reads again (BUG-673): one read by the gardens on every frame wrote the same
/// warning 22,446 times in two and a half minutes.
pub fn load_data_or_embedded<T>(
    data_dir: &std::path::Path,
    rel: &str,
    build: impl Fn(&[u8]) -> Result<T, String>,
) -> Result<T, String> {
    load_file_or_embedded(&data_dir.join(rel), rel, build)
}

/// `load_data_or_embedded` for a caller that holds the file's own path (a machine file's, a garden
/// plan's); `rel` is still its path under data/, which names it and finds the built-in copy.
pub fn load_file_or_embedded<T>(
    path: &std::path::Path,
    rel: &str,
    build: impl Fn(&[u8]) -> Result<T, String>,
) -> Result<T, String> {
    // Its words in the person's language where the file is translated (2026-12-22), so whatever
    // parses it has them. The server keeps the English, and each app shows its person their own.
    #[cfg(feature = "native")]
    let build = |bytes: &[u8]| build(&crate::i18n_texts::data(rel, bytes));
    load_kept_file_or_embedded(path, rel, build)
}

/// `load_file_or_embedded` for a file the app writes back (a home's machines): in the English it is
/// written in, never a translation laid over it, which a save would write into the file.
pub fn load_kept_file_or_embedded<T>(
    path: &std::path::Path,
    rel: &str,
    build: impl Fn(&[u8]) -> Result<T, String>,
) -> Result<T, String> {
    note_read(rel);
    let (why, refused) = match std::fs::read(path) {
        Ok(bytes) => match crate::data_parse::refusing_rows(|| build(&bytes)) {
            Ok(value) => {
                note_reads_again(rel);
                return Ok(value);
            }
            Err(e) => (format!("this version cannot read {}: {e}", path.display()), Some(bytes)),
        },
        Err(e) => (format!("{} could not be read ({e})", path.display()), None),
    };
    if let Some(built_in) = get_embedded(rel) {
        note_unreadable(rel, &why);
        return build(built_in.as_bytes())
            .map_err(|e| format!("data/{rel}: {why}, and the copy built into the exe does not load either ({e})"));
    }
    // Nothing built in to fall back to: what can be read of it beats nothing.
    let first = first_said(rel, &why);
    note_refused(rel, &why);
    match refused.map(|bytes| build(&bytes)) {
        Some(Ok(value)) => {
            if first {
                log::warn!("data/{rel}: {why}; the exe has no copy of its own, so what can be read of it is used");
            }
            Ok(value)
        }
        _ => {
            let e = format!("data/{rel}: {why}, and the exe has no copy of its own");
            if first {
                log::warn!("{e}");
            }
            Err(e)
        }
    }
}

/// `load_data_or_embedded` for a parser that takes text.
pub fn load_text_or_embedded<T>(
    data_dir: &std::path::Path,
    rel: &str,
    build: impl Fn(&str) -> Result<T, String>,
) -> Result<T, String> {
    load_data_or_embedded(data_dir, rel, |bytes| build(utf8(bytes)?))
}

/// `load_file_or_embedded` for a parser that takes text.
pub fn load_text_file_or_embedded<T>(
    path: &std::path::Path,
    rel: &str,
    build: impl Fn(&str) -> Result<T, String>,
) -> Result<T, String> {
    load_file_or_embedded(path, rel, |bytes| build(utf8(bytes)?))
}

fn utf8(bytes: &[u8]) -> Result<&str, String> {
    std::str::from_utf8(bytes).map_err(|e| format!("it is not UTF-8 text ({e})"))
}

/// What every loader writes to the log when it serves the copy of a data file
/// built into this exe INSTEAD of the file on disk (BUG-133).
///
/// Why it exists: the game reads data/ from disk first and keeps a built-in copy
/// for an exe shipped without data/. The rigs run the game against the tree's
/// own data/ (a junction) and judge it current by its source stamp, which does
/// not cover data/ (a data edit needs no rebuild). So when a data file on disk
/// is missing or fails to parse, the loader quietly serves the copy from the
/// last build, the rig reports green, and the next build, which embeds the
/// broken file, behaves differently (`ground/materials.ron` would panic at its
/// `expect`). This line is how that run is caught: every rig refuses a run
/// whose game.log carries it (`scripts/lib/game-launch.js` builtinDataLines,
/// which matches BUILTIN_COPY_MARKER; a test pins the two together).
///
/// `scripts/lib/compiled-in.js` only counts a fallback as "disk first" when its
/// fn calls this with the file's path (relative to data/, as a literal), so a
/// new loader cannot serve a built-in copy silently without failing
/// `scripts/tests/compiled-in.test.js`.
pub const BUILTIN_COPY_MARKER: &str = "[built-in data copy]";

/// Log that `rel` (a path under data/) was served from the copy built into
/// this exe, and why. See BUILTIN_COPY_MARKER.
///
/// Each file is also remembered for this run (`unused_files`), so
/// Settings > Data can list the files of the data folder this run did not use
/// and why, and a player never needs the log to learn why their edit did
/// nothing (BUG-163 part 2). `*` (the whole folder written out or refreshed) is
/// not a file and is not listed.
///
/// For a file that is there and does not read, call `note_unreadable`, which also has the screen
/// say so. This one is for a file that is absent, or whose built-in copy is used for another reason.
///
/// Inside a load report (`reporting`, 2026-12-11) the file goes into the report instead, and onto
/// the run's list only when the load is used (`settle_builtin_copies`): a registry reload that is
/// refused uses nothing it built, so it must not list a file as served from the built-in copy.
pub fn note_builtin_copy(rel: &str, why: impl std::fmt::Display) {
    note_built_in(rel, why.to_string(), false);
}

/// `note_builtin_copy` for a file that is in the data folder and that this version cannot read: a
/// typo in Notepad, or a file newer than this copy of the game (BUG-673). It is also put before the
/// person, once (`take_untold`, src/gui/unread_files.rs): on 2026-12-22 a machine catalog one release
/// newer than the exe emptied a home of every bed, crop and machine, and nothing on the screen said so.
pub fn note_unreadable(rel: &str, why: impl std::fmt::Display) {
    note_built_in(rel, why.to_string(), true);
}

fn note_built_in(rel: &str, why: String, unreadable: bool) {
    if first_said(rel, &why) {
        log::warn!(
            "{BUILTIN_COPY_MARKER} data/{rel}: {why}; this run uses the copy compiled into the exe, not the file on disk"
        );
    }
    if rel == "*" {
        return;
    }
    let in_a_report = REPORT.with(|r| match r.borrow_mut().as_mut() {
        Some(report) => {
            report.note_refused(rel_key(rel), &why);
            report.note_builtin(rel_key(rel), &why);
            true
        }
        None => false,
    });
    if !in_a_report {
        note_on_the_runs_list(UnusedFile { rel: rel_key(rel), why, built_in: true, unreadable });
    }
}

/// A file of the data folder this run does not use, or uses only what could be read of.
#[derive(Debug, Clone, PartialEq)]
pub struct UnusedFile {
    /// Its path under data/, `/` between folders.
    pub rel: String,
    pub why: String,
    /// The copy built into the exe is used instead. False: the exe has none, so what the file holds
    /// is missing from the game.
    pub built_in: bool,
    /// It was read and refused, as far as its loader knows (a load report does not tell an absent
    /// file from a refused one, so the screen checks that the file is there).
    pub unreadable: bool,
}

/// Onto the run's list, once a file, with the newest reason.
fn note_on_the_runs_list(file: UnusedFile) {
    if let Ok(mut noted) = NOTED.lock() {
        match noted.iter().position(|n| n.file.rel == file.rel) {
            Some(i) => noted[i].file = file,
            None if noted.len() < NOTED_MAX => noted.push(Noted { file, told: Vec::new() }),
            None => {}
        }
    }
}

/// data/`rel` was read whole from the data folder: it comes off the run's list, and a fault it
/// gets later is said again.
pub fn note_reads_again(rel: &str) {
    let rel = rel_key(rel);
    if let Ok(mut said) = SAID.lock() {
        said.retain(|s| s.rel != rel || s.reader != reader());
    }
    // Inside a report nothing is settled yet: the load may still be refused.
    if REPORT.with(|r| r.borrow().is_none()) {
        if let Ok(mut noted) = NOTED.lock() {
            noted.retain(|n| n.file.rel != rel);
        }
    }
}

/// A load whose report is `report` is now the game's: every file it could not use goes onto the
/// run's list (Settings > Data), and every file it read from the data folder comes off it, so a file
/// a reload read once it was fixed is no longer listed as unused (2026-12-11).
pub fn settle_builtin_copies(report: &LoadReport) {
    let refused = |rel: &str| report.refused.iter().any(|(r, _)| r == rel);
    if let Ok(mut noted) = NOTED.lock() {
        noted.retain(|n| !report.files.contains(&n.file.rel) || refused(&n.file.rel));
    }
    for (rel, why) in &report.refused {
        let built_in = report.builtin.iter().any(|(b, _)| b == rel);
        note_on_the_runs_list(UnusedFile { rel: rel.clone(), why: why.clone(), built_in, unreadable: true });
    }
}

// ── What a load read, and what it could not read (hot reload rung 1, 2026-12-11) ──
//
// The registry reload (src/engine/registry_reload.rs; docs/design/hot-reload.md, "The registries
// live") needs two things from a load: every data file it read, so a save to any of them reloads
// (no list kept by hand that a new registry could miss), and every file whose copy in the data
// folder did not read in full, so a reload whose saved file does not read is refused instead of
// quietly falling back to the built-in copy. Every loader already goes through the functions in
// this file, so they report here, inside a scope, like `data_parse::refusing_rows`.

/// What one load read, collected by [`reporting`].
#[derive(Debug, Default, Clone, PartialEq)]
pub struct LoadReport {
    /// Every data file asked for (a path under data/, `/` between folders), first-asked order,
    /// each once.
    pub files: Vec<String>,
    /// Every folder read whole (a mod's own quest files), so a new file in it counts as a change.
    pub folders: Vec<String>,
    /// Each file whose copy in the data folder this version could not read in full, and why (the
    /// first reason for each).
    pub refused: Vec<(String, String)>,
    /// Of those, each the load served from the copy built into the exe instead (`note_builtin_copy`).
    pub builtin: Vec<(String, String)>,
}

impl LoadReport {
    fn note_file(&mut self, rel: String) {
        if !self.files.contains(&rel) {
            self.files.push(rel);
        }
    }

    fn note_folder(&mut self, rel: String) {
        if !self.folders.contains(&rel) {
            self.folders.push(rel);
        }
    }

    fn note_refused(&mut self, rel: String, why: &str) {
        if !self.refused.iter().any(|(r, _)| *r == rel) {
            self.refused.push((rel, why.to_string()));
        }
    }

    fn note_builtin(&mut self, rel: String, why: &str) {
        if !self.builtin.iter().any(|(r, _)| *r == rel) {
            self.builtin.push((rel, why.to_string()));
        }
    }

    /// Everything `other` read and refused, added to this report.
    fn absorb(&mut self, other: LoadReport) {
        for f in other.files {
            self.note_file(f);
        }
        for f in other.folders {
            self.note_folder(f);
        }
        for (rel, why) in other.refused {
            self.note_refused(rel, &why);
        }
        for (rel, why) in other.builtin {
            self.note_builtin(rel, &why);
        }
    }
}

thread_local! {
    /// The report the current scope on this thread collects into, if any.
    static REPORT: std::cell::RefCell<Option<LoadReport>> = const { std::cell::RefCell::new(None) };
}

/// A path under data/ as the watcher names it: `/` between folders.
fn rel_key(rel: &str) -> String {
    rel.replace('\\', "/")
}

/// Run `f` and return what every loader it called read and could not read in full. Scoped to this
/// thread and to `f`; a scope inside another reports to both.
pub fn reporting<R>(f: impl FnOnce() -> R) -> (R, LoadReport) {
    struct PutBack(Option<Option<LoadReport>>);
    impl Drop for PutBack {
        fn drop(&mut self) {
            if let Some(outer) = self.0.take() {
                REPORT.with(|r| *r.borrow_mut() = outer);
            }
        }
    }
    let outer = REPORT.with(|r| r.borrow_mut().replace(LoadReport::default()));
    let mut put_back = PutBack(Some(outer));
    let value = f();
    let report = REPORT.with(|r| r.borrow_mut().take()).unwrap_or_default();
    if let Some(Some(mut outer)) = put_back.0.take() {
        outer.absorb(report.clone());
        REPORT.with(|r| *r.borrow_mut() = Some(outer));
    }
    (value, report)
}

/// Note that a loader read data/`rel` (the functions in this file note their own reads; a loader
/// that reads a file another way calls this).
pub fn note_read(rel: &str) {
    REPORT.with(|r| {
        if let Some(report) = r.borrow_mut().as_mut() {
            report.note_file(rel_key(rel));
        }
    });
}

/// Note that a loader read every file in the folder data/`rel`, so a file added to it later counts.
pub fn note_read_folder(rel: &str) {
    REPORT.with(|r| {
        if let Some(report) = r.borrow_mut().as_mut() {
            report.note_folder(rel_key(rel).trim_end_matches('/').to_string());
        }
    });
}

/// Note that data/`rel` in the data folder did not read in full, and why, and that the exe has no
/// copy of its own to use instead: `load_data_or_embedded` calls it, and so does a loader that skips a
/// file of its own (a mod's quest file). The caller still logs it; this tells a reload, or outside
/// one puts the file on the run's list and before the person, as `note_unreadable` does.
pub fn note_refused(rel: &str, why: &str) {
    let in_a_report = REPORT.with(|r| match r.borrow_mut().as_mut() {
        Some(report) => {
            report.note_refused(rel_key(rel), why);
            true
        }
        None => false,
    });
    if !in_a_report {
        note_on_the_runs_list(UnusedFile { rel: rel_key(rel), why: why.to_string(), built_in: false, unreadable: true });
    }
}

/// One line of the run's list, and each reason the screen has said for it (two loaders of one file
/// can word its fault differently, and taking turns must not say it again).
struct Noted {
    file: UnusedFile,
    told: Vec<String>,
}

/// The files of the data folder this run does not use, newest reason each.
static NOTED: std::sync::Mutex<Vec<Noted>> = std::sync::Mutex::new(Vec::new());

/// What the log has said of a file, by whom it was read.
struct Said {
    rel: String,
    why: String,
    reader: Reader,
}

/// Tests share one process and read the same files from folders of their own, each on a thread of its
/// own, so there a line is said once a thread. The game reads from one folder: once is once.
#[cfg(any(test, feature = "test-support"))]
type Reader = std::thread::ThreadId;
#[cfg(not(any(test, feature = "test-support")))]
type Reader = ();

fn reader() -> Reader {
    #[cfg(any(test, feature = "test-support"))]
    return std::thread::current().id();
    #[cfg(not(any(test, feature = "test-support")))]
    ()
}

/// What the log has said of each file, so a loader that reads a broken one again and again says it
/// once: until what is wrong changes, or the file reads (`note_reads_again`).
static SAID: std::sync::Mutex<Vec<Said>> = std::sync::Mutex::new(Vec::new());

/// Is `why` new for data/`rel`? It is remembered as said.
fn first_said(rel: &str, why: &str) -> bool {
    let (rel, reader) = (rel_key(rel), reader());
    let Ok(mut said) = SAID.lock() else { return true };
    if said.iter().any(|s| s.rel == rel && s.why == why && s.reader == reader) {
        return false;
    }
    said.push(Said { rel, why: why.to_string(), reader });
    true
}

/// More files than the game ships cannot be noted; the cap only bounds a loader gone wrong.
const NOTED_MAX: usize = 256;

/// Every file of the data folder this run does not use, with the newest reason given. For
/// Settings > Data.
pub fn unused_files() -> Vec<UnusedFile> {
    NOTED.lock().map(|n| n.iter().map(|n| n.file.clone()).collect()).unwrap_or_default()
}

/// The unreadable files among them that the screen has not said yet, each handed out once. A file
/// comes again when what is wrong with it changes, or when it broke anew after reading.
pub fn take_untold() -> Vec<UnusedFile> {
    let Ok(mut noted) = NOTED.lock() else { return Vec::new() };
    let mut out = Vec::new();
    for n in noted.iter_mut().filter(|n| n.file.unreadable && !n.told.contains(&n.file.why)) {
        n.told.push(n.file.why.clone());
        out.push(n.file.clone());
    }
    out
}

/// Every embedded key, for ENUMERATION (first-run data extraction in
/// `storage::extract_data_if_needed`, completeness tests). Kept in the same
/// file as the match above so the two lists are edited together; the unit
/// test below fails the build if they drift.
///
/// `solar_system/bodies.json` is deliberately ABSENT: it is a backwards-compat
/// ALIAS for `star_systems/sol.json` (same content), so enumerating it would
/// extract the same bytes twice under a stale name.
pub const EMBEDDED_KEYS: &[&str] = &[
    // CSV
    "items.csv",
    "recipes.csv",
    "materials.csv",
    "components.csv",
    "plants.csv",
    "game.csv",
    "skills/skills.csv",
    "skills/stages.json",
    "skills/families.json",
    "skills/practice.json",
    "skills/practice_quality.json",
    "skills/guides.json",
    "chemistry/elements.csv",
    "chemistry/alloys.csv",
    "chemistry/compounds.csv",
    "chemistry/gases.csv",
    "chemistry/toxins.csv",
    "printing/printers.ron",
    "printing/made_how.ron",
    "recipe_mass_notes.ron",
    "printing/put_together.ron",
    "printing/recycler.ron",
    "feedstock/forms.ron",
    "asteroids/rock.ron",
    "asteroids/belt.ron",
    "food/ship_stores.ron",
    "ship/fleet_ledger.ron",
    // JSON
    "glossary.json",
    "star_systems/sol.json",
    "star_systems/index.json",
    "solar-system.json",
    "external/catalog.json",
    "external/start_menu.json",
    "external/this_computer.json",
    "cities.json",
    "coastlines.json",
    "constellations.json",
    "milky-way.json",
    "stars-catalog.json",
    "stars-named.json",
    // The safety lists (2026-10-17): read from the data folder first, so each ships into it like
    // the rest. Until then they were never extracted, so every installed app served the built-in
    // copy and logged that it had, the first time a report dialog, the warnings or a file card
    // asked for one.
    "safety/report_reasons.json",
    "safety/warnings.json",
    "safety/outside_help.json",
    "safety/file_risks.json",
    // TOML
    "config.toml",
    "calendar.toml",
    "player.toml",
    "keybinds.toml",
    // RON
    "gui/theme.ron",
    "gui/looks/charts.json",
    "gui/looks/ranges.json",
    "gui/looks/themes.json",
    "scenic_views.ron",
    "planets/earth.ron",
    "planets/mars.ron",
    "planets/moon.ron",
    "planets/pluto.ron",
    "solar_system/earth.ron",
    "solar_system/mars.ron",
    "solar_system/sun.ron",
    "world/solar_system.ron",
    "world/spawn.ron",
    "world/player.ron",
    "world/death.ron",
    "world/giving.ron",
    "ships/bridge.ron",
    "ships/layout_medium.ron",
    "ships/reactor.ron",
    "ships/starter_fleet.ron",
    "quests/construction.ron",
    "quests/exploration.ron",
    "quests/farming.ron",
    "quests/tutorial.ron",
    "quests/getting_started.ron",
    "quests/survival.ron",
    "entities/destinations.ron",
    "blueprints/basic.ron",
    "blueprints/construction.ron",
    "blueprints/habitat.ron",
    "blueprints/materials.ron",
    "blueprints/objects.ron",
    "entities/human/human_001.ron",
    "entities/plants/plant_001.ron",
    "entities/plants/tomato.ron",
    "entities/substrates/loam_basic.ron",
    "entities/substrates/substrate_001.ron",
    "plots/plot_001.ron",
    "resources/fertilizer_basic.ron",
    "resources/water_clean.ron",
    // i18n + language
    "i18n/en.json",
    "i18n/es.json",
    "i18n/fr.json",
    "i18n/ja.json",
    "i18n/zh.json",
    "language/acronyms.json",
    "language/dictionary.json",
    "language/parts_of_speech.json",
    // Gameplay data with runtime loaders (v0.744)
    "status_effects.csv",
    "containers/types.csv",
    "containers/content_classes.ron",
    "containers/materials.csv",
    "containers/content_traits.ron",
    "containers/fluids.ron",
    "crafting/tools.ron",
    "garden/nutrients.ron",
    "food_system.ron",
    "food/item_profiles.ron",
    "medical/illnesses.ron",
    "medical/treatments.ron",
    "medical/wounds.ron",
    "medical/falls.ron",
    "medical/bad_air.ron",
    "machines/catalog.ron",
    "machines/home_cell.ron",
    "machines/ship.ron",
    "homes/homestead.ron",
    "homes/starts.ron",
    "ship/drums.ron",
    "ship/flower.ron",
    "ship/armor_lotus.ron",
    "ship/still_ring.ron",
    "ship/outside_look.ron",
    "ship/outside_lamps.ron",
    "ship/letters.ron",
    "patterns/brush_strokes.ron",
    "patterns/fleet_kit.ron",
    "patterns/fleet_kit_amber.ron",
    "patterns/fleet_kit_chevron.ron",
    "patterns/lagoon.ron",
    "patterns/leaves.ron",
    "patterns/plain.ron",
    "patterns/scales.ron",
    "patterns/star_chart.ron",
    "patterns/stripes.ron",
    "patterns/tiles.ron",
    "patterns/waves.ron",
    "art/sewn_letters.ron",
    "art/signs.ron",
    "ship/gen_rules.ron",
    "ship/zone_kinds.ron",
    "ship/space_program.toml",
    "ship/shared_places.ron",
    "ship/homes.ron",
    "ship/stores.ron",
    "ship/tram_stop.ron",
    "ways/kinds.ron",
    "ways/ring.ron",
    "ways/meets.ron",
    "ship/open_house_sign.ron",
    "ship/door_signs.ron",
    "lighting/near_shade.ron",
    "weather/ground_cover.ron",
    "weather/snow.ron",
    "weather/lasting_snow.ron",
    "water/sea_waves.ron",
    "lighting/bloom.ron",
    "lighting/exposure.ron",
    "ship/looks.ron",
    "ship/orders/sector_car.ron",
    "ship/orders/drum1_train.ron",
    "ship/orders/steel_ship.ron",
    "garden/grow_media.ron",
    "vehicles/kits.ron",
    "mining/drones.ron",
    "mining/hauler.ron",
    "ship/yard.ron",
    "towers/aeroponic_configs.ron",
    "places/seed.json",
    "home_outline.json",
    "gui/empty_pages.json",
    "products/makers.json",
    "products/cooler_master.json",
    "products/corsair.json",
    "products/fractal_design.json",
    "products/framework.json",
    "products/lian_li.json",
    "products/phanteks.json",
    "homes/plans.json",
    "homes/figures.json",
    "blueprints/fibonacci_homestead.ron",
    "equipment.csv",
    "creatures.csv",
    "things/categories.csv",
    "things/columns.csv",
    "attachments.csv",
    "mount_kinds.csv",
    "enchantments.csv",
    "entities/livestock.ron",
    "livestock/bodies.ron",
    "livestock/care.ron",
    "livestock/sharing.ron",
    "ship/animal_sections.ron",
    "ship/air.ron",
    "ship/parts.ron",
    "ship/refuge.ron",
    "ship/barracks.ron",
    "ship/gene_vault.ron",
    "crowd/creatures.ron",
    "attacks/schedule.ron",
    "attacks/ways_in.ron",
    "attacks/jobs.ron",
    "attacks/guns.ron",
    "combat/hit_feel.ron",
    "combat/people.ron",
    "combat/places.ron",
    "combat/shots.ron",
    "combat/targets.ron",
    "combat/range.ron",
    "combat/hold.ron",
    "combat/ways_in.ron",
    "entities/wild_spawns.ron",
    "weather/events.ron",
    "weather/seasons.ron",
    "weather/lightning.ron",
    "environment/climate.ron",
    "environment/region_kinds.ron",
    "manufacturing.ron",
    "abilities.csv",
    "governance/proposal_types.ron",
    "ship/household.ron",
    "homes/example.ron",
    "homes/finishes.ron",
    "homes/stones.ron",
    "homes/clear_vessels.ron",
    "homes/joined.ron",
    "homes/woodwork.ron",
    "ship/lawns.ron",
    "ship/newcomers.ron",
    "homes/gardens/commons_court.ron",
    "homes/gardens/commons_green.ron",
    "homes/gardens/courtyard.ron",
    "homes/gardens/fore_green.ron",
    "homes/gardens/hens_run.ron",
    "homes/gardens/hub_green.ron",
    "homes/gardens/kitchen_garden.ron",
    "homes/gardens/lawn_and_beds.ron",
    "homes/gardens/mall_arcade.ron",
    "homes/gardens/market_garden.ron",
    "homes/gardens/open_grass.ron",
    "homes/gardens/open_meadow.ron",
    "homes/gardens/orchard.ron",
    "homes/gardens/park_orchard.ron",
    "homes/gardens/south_orchard.ron",
    "homes/gardens/street_cherries.ron",
    "homes/gardens/street_maples.ron",
    "homes/gardens/town_back.ron",
    "homes/gardens/town_roof.ron",
    "homes/gardens/town_square.ron",
    "homes/gardens/under_glass_cool.ron",
    "homes/gardens/under_glass_temperate.ron",
    "homes/gardens/under_glass_tropical.ron",
    "homes/gardens/under_glass_warm.ron",
    "homes/gardens/wild_garden.ron",
    "homes/greenhouses.ron",
    "homes/variety/homestead.ron",
    "rooms.ron",
    "rooms/room_actions.ron",
    "electrical.ron",
    "world/showcase.ron",
    "entities/decorations.ron",
    "particles.ron",
    "dev/effects_row.ron",
    "credits.ron",
    "contributions.json",
    "onboarding/quests.json",
    "self_sufficiency/cannot_close.ron",
    "food/crop_nutrition.ron",
    "blueprints/trim_profiles.ron",
    "showroom/backdrops.ron",
    "showroom/stage.ron",
    "ship/flight.ron",
    "routing_rules.ron",
    "notifications/notifications.json",
    "links/kinds.json",
    "gui/wip_mute.json",
    "gui/navigation.json",
    "gui/your_home.ron",
    "gui/avatar.ron",
    "social/sites.json",
    "gui/dm_preview.json",
    "gui/settings_groups.json",
    "calendar/event_form.json",
    "gameplay/levels.json",
    "coins/known_programs.json",
    "server/world_line.ron",
    "server/traffic.ron",
    "server/homes.ron",
];

#[cfg(test)]
mod tests {
    // ── The load report (hot reload rung 1, 2026-12-11) ──

    /// A load reports each file it asked for once, the folders it read whole, and each file that did
    /// not read in full with why; outside a scope nothing is kept.
    ///
    /// Seen red 2026-12-12 with `load_data_or_embedded` not noting its read: "the read is reported,
    /// once each" (nothing reported).
    #[test]
    fn a_load_reports_what_it_read_and_what_did_not_read() {
        let dir = crate::test_temp::dir("load_report");
        std::fs::write(dir.join("good.ron"), "5").unwrap();
        std::fs::write(dir.join("bad.ron"), "not a number").unwrap();
        let parse = |b: &[u8]| std::str::from_utf8(b).map_err(|e| e.to_string())?.trim().parse::<i32>().map_err(|e| e.to_string());
        let ((), report) = reporting(|| {
            assert_eq!(load_data_or_embedded(&dir, "good.ron", parse), Ok(5));
            assert_eq!(load_data_or_embedded(&dir, "good.ron", parse), Ok(5));
            assert!(load_data_or_embedded(&dir, "bad.ron", parse).is_err(), "no built-in copy and nothing readable");
            note_read_folder("quests\\");
        });
        assert_eq!(report.files, vec!["good.ron".to_string(), "bad.ron".to_string()], "the read is reported, once each");
        assert_eq!(report.folders, vec!["quests".to_string()], "the folder, with forward slashes and no trailing one");
        assert_eq!(report.refused.len(), 1, "only the file that did not read: {:?}", report.refused);
        assert_eq!(report.refused[0].0, "bad.ron");
        assert!(report.refused[0].1.contains("bad.ron"), "the reason names the file: {}", report.refused[0].1);
        // Outside a scope a read is not kept anywhere.
        let _ = load_data_or_embedded(&dir, "good.ron", parse);
        let ((), empty) = reporting(|| {});
        assert_eq!(empty, LoadReport::default(), "a read outside the scope is not carried into the next one");
    }

    /// A built-in copy served instead of the disk copy is a refusal of that file, and a scope inside
    /// another reports to both.
    ///
    /// Seen red 2026-12-12 with `note_builtin_copy` not noting the refusal: "the built-in copy is a
    /// refusal: []".
    #[test]
    fn a_built_in_copy_is_a_refusal_and_scopes_nest() {
        let dir = crate::test_temp::dir("load_report_builtin");
        std::fs::write(dir.join("status_effects.csv"), "id,unknown_column
x,1
").unwrap();
        let (((), inner), outer) = reporting(|| {
            reporting(|| {
                let _ = read_data_or_embedded(&dir, "missing_everywhere.csv");
                note_builtin_copy("status_effects.csv", "a column it does not know");
            })
        });
        let _ = inner;
        assert!(outer.files.contains(&"missing_everywhere.csv".to_string()), "the outer scope sees the inner read");
        assert!(outer.refused.iter().any(|(r, _)| r == "status_effects.csv"), "the built-in copy is a refusal: {:?}", outer.refused);
        assert!(outer.builtin.iter().any(|(r, _)| r == "status_effects.csv"), "and a built-in copy");
    }

    /// A built-in copy noted inside a report reaches the run's list (Settings > Data) only when the
    /// load is settled, and a settled load that read a file from the data folder takes it off.
    /// The run's list is the whole process's, so this uses a file name no other test writes.
    ///
    /// Seen red 2026-12-12 with `settle_builtin_copies` not removing the files read: "a file the
    /// settled load read comes off the list".
    #[test]
    fn a_reports_built_in_copies_reach_the_runs_list_only_when_settled() {
        let rel = "load_report_settle_only/never_shipped.ron";
        let listed = || unused_files().iter().any(|f| f.rel == rel);
        let ((), report) = reporting(|| {
            note_read(rel);
            note_builtin_copy(rel, "a field this version does not know");
        });
        assert!(!listed(), "a report's built-in copy is not listed before the load is used");
        settle_builtin_copies(&report);
        assert!(listed(), "and is once it is settled");
        let ((), fixed) = reporting(|| note_read(rel));
        settle_builtin_copies(&fixed);
        assert!(!listed(), "a file the settled load read comes off the list");
    }

    use super::*;

    // ── load_data_or_embedded (BUG-163) ──

    /// A data folder holding `files` (path under it, text). The guard deletes it.
    fn folder(files: &[(&str, &str)]) -> crate::test_temp::TempPath {
        let dir = crate::test_temp::dir("load_data");
        for (rel, text) in files {
            let path = dir.join(rel);
            std::fs::create_dir_all(path.parent().expect("a parent")).expect("make the folder");
            std::fs::write(path, text).expect("write the file");
        }
        dir
    }

    /// A parse that asks only whether the text is RON.
    fn any_ron(bytes: &[u8]) -> Result<ron::Value, String> {
        crate::data_parse::parse_ron(bytes)
    }

    /// One row of a test CSV that has no built-in copy.
    #[derive(Debug, serde::Deserialize)]
    struct Row {
        id: String,
        n: f32,
    }

    #[test]
    fn a_disk_copy_this_version_reads_wins_over_the_built_in_one() {
        let dir = folder(&[("vehicles/kits.ron", "[]")]);
        let (kits, lines) = crate::test_log::capture(|| load_data_or_embedded(&dir, "vehicles/kits.ron", any_ron));
        assert_eq!(kits.expect("loads"), ron::Value::Seq(Vec::new()), "the disk copy, not the built-in one");
        assert!(lines.is_empty(), "nothing to say: {lines:#?}");
    }

    #[test]
    fn a_disk_copy_that_does_not_parse_gives_the_built_in_one_and_says_so_once() {
        let dir = folder(&[("vehicles/kits.ron", "[ (kit_item: ")]);
        let (kits, lines) = crate::test_log::capture(|| load_data_or_embedded(&dir, "vehicles/kits.ron", any_ron));
        assert_eq!(kits.expect("loads"), any_ron(VEHICLE_KITS_RON.as_bytes()).expect("the built-in copy parses"));
        assert_eq!(lines.len(), 1, "{lines:#?}");
        assert!(lines[0].contains(BUILTIN_COPY_MARKER), "{}", lines[0]);
        assert!(lines[0].contains("data/vehicles/kits.ron: this version cannot read"), "{}", lines[0]);
    }

    #[test]
    fn a_missing_disk_copy_gives_the_built_in_one() {
        let dir = folder(&[]);
        let (kits, lines) = crate::test_log::capture(|| load_data_or_embedded(&dir, "vehicles/kits.ron", any_ron));
        assert_eq!(kits.expect("loads"), any_ron(VEHICLE_KITS_RON.as_bytes()).expect("the built-in copy parses"));
        assert!(lines.len() == 1 && lines[0].contains("could not be read"), "{lines:#?}");
    }

    /// A file the exe has no copy of keeps the old leniency: the rows that can be read.
    #[test]
    fn with_no_built_in_copy_a_csv_keeps_the_rows_it_can_read() {
        let dir = folder(&[("mine.csv", "id,n\na,1\nb,two\n")]);
        let (rows, lines) =
            crate::test_log::capture(|| load_data_or_embedded(&dir, "mine.csv", crate::data_parse::parse_csv::<Row>));
        let rows = rows.expect("the rows that can be read");
        assert_eq!(rows.len(), 1);
        assert_eq!((rows[0].id.as_str(), rows[0].n), ("a", 1.0));
        assert!(lines.iter().any(|l| l.contains("data/mine.csv") && l.contains("line 3 (b)")), "{lines:#?}");
    }

    #[test]
    fn with_no_built_in_copy_a_missing_file_is_an_error_naming_it() {
        let dir = folder(&[]);
        let e = load_data_or_embedded(&dir, "mine.ron", any_ron).expect_err("nothing to use");
        assert!(e.starts_with("data/mine.ron: ") && e.ends_with("no copy of its own"), "{e}");
    }

    #[test]
    fn a_text_parser_gets_the_same_rule() {
        let dir = folder(&[("vehicles/kits.ron", "not ron")]);
        let kits = load_text_or_embedded(&dir, "vehicles/kits.ron", |t| ron::from_str::<ron::Value>(t).map_err(|e| e.to_string()));
        assert_eq!(kits.expect("loads"), any_ron(VEHICLE_KITS_RON.as_bytes()).expect("the built-in copy parses"));
    }

    /// Settings > Data lists each data file a run did not use, once, with the newest reason (what is
    /// wrong with it now, once someone has edited it again), and never the `*` a first run or a refresh notes for the whole folder (BUG-163 part 2). The
    /// list is the whole test binary's, so this test reads only its own paths.
    ///
    /// Seen red 2026-10-12 with every note listed as it came: "one line per file, the first
    /// reason, and no `*`: left: [(\"*\", \"the whole folder\"), (\"zz_noted_test/one.ron\",
    /// \"first reason\"), (\"zz_noted_test/one.ron\", \"second reason\")]".
    #[test]
    fn a_file_served_from_the_built_in_copy_is_listed_once_for_settings() {
        note_builtin_copy("*", "the whole folder");
        note_builtin_copy("zz_noted_test/one.ron", "first reason");
        note_builtin_copy("zz_noted_test/one.ron", "second reason");
        let listed: Vec<(String, String)> =
            unused_files().into_iter().filter(|f| f.rel.starts_with("zz_noted_test/") || f.rel == "*").map(|f| (f.rel, f.why)).collect();
        assert_eq!(
            listed,
            vec![("zz_noted_test/one.ron".to_string(), "second reason".to_string())],
            "one line per file, the newest reason, and no `*`"
        );
    }

    /// A FILE THAT DOES NOT READ IS SAID ONCE, IN THE LOG AND TO THE SCREEN, HOWEVER OFTEN IT IS READ
    /// (BUG-673): again only when what is wrong with it changes, or when it broke anew after reading;
    /// and once it reads it is off Settings' list.
    ///
    /// Seen red 2026-12-22, a part at a time: with `first_said` always yes, "two faults, two lines:
    /// 40"; with `take_untold` not keeping what it told, "each fault is told once"; with
    /// `note_reads_again` doing nothing, "a file that reads is off the list".
    #[test]
    fn a_file_that_does_not_read_is_said_once_until_it_changes() {
        let dir = crate::test_temp::dir("unread_once");
        // A shipped file, so the built-in copy stands in; one no other test breaks.
        let rel = "blueprints/trim_profiles.ron";
        std::fs::create_dir_all(dir.join("blueprints")).unwrap();
        let shipped = get_embedded(rel).unwrap();
        let load = || load_data_or_embedded(&dir, rel, crate::data_parse::parse_ron::<ron::Value>).expect("the built-in copy or the file");
        let mine = |files: Vec<UnusedFile>| files.into_iter().filter(|f| f.rel == rel).collect::<Vec<_>>();
        let ((), lines) = crate::test_log::capture(|| {
            std::fs::write(dir.join(rel), format!("{shipped}\n@")).unwrap();
            (0..20).for_each(|_| drop(load()));
            std::fs::write(dir.join(rel), "(").unwrap();
            (0..20).for_each(|_| drop(load()));
        });
        assert_eq!(lines.len(), 2, "two faults, two lines: {}", lines.len());
        let told = mine(take_untold());
        assert_eq!(told.len(), 1, "the screen is told what is wrong now: {told:?}");
        assert!(told[0].built_in && told[0].unreadable, "{told:?}");
        load();
        assert!(mine(take_untold()).is_empty(), "each fault is told once");
        assert_eq!(mine(unused_files()).len(), 1, "and Settings lists it while it is unread");
        std::fs::write(dir.join(rel), shipped).unwrap();
        load();
        assert!(mine(unused_files()).is_empty(), "a file that reads is off the list");
        std::fs::write(dir.join(rel), "(").unwrap();
        let ((), lines) = crate::test_log::capture(|| drop(load()));
        assert_eq!((lines.len(), mine(take_untold()).len()), (1, 1), "broken anew, it is said and told anew");
    }

    /// A file the exe has no copy of its own for (a mod's, a character's) is on the list as such, and
    /// is told: what it holds is missing from the game.
    ///
    /// Seen red 2026-12-22 with `note_refused` telling only a load report: "listed: []".
    #[test]
    fn a_file_with_no_built_in_copy_is_listed_as_missing() {
        let dir = crate::test_temp::dir("unread_no_copy");
        let rel = "zz_unread_test/mine.ron";
        std::fs::create_dir_all(dir.join("zz_unread_test")).unwrap();
        std::fs::write(dir.join(rel), "(oops").unwrap();
        let (read, lines) = crate::test_log::capture(|| (0..5).map(|_| load_data_or_embedded(&dir, rel, crate::data_parse::parse_ron::<ron::Value>)).next_back().unwrap());
        assert!(read.is_err() && lines.len() == 1, "said once: {lines:?}");
        let listed: Vec<UnusedFile> = unused_files().into_iter().filter(|f| f.rel == rel).collect();
        assert!(listed.len() == 1 && !listed[0].built_in && listed[0].unreadable, "listed: {listed:?}");
    }

    /// EMBEDDED_KEYS and the get_embedded match must never drift: every
    /// enumerated key resolves, and every key resolves to non-empty content.
    #[test]
    fn every_enumerated_key_resolves_to_embedded_content() {
        for key in EMBEDDED_KEYS {
            let content = get_embedded(key);
            assert!(content.is_some(), "EMBEDDED_KEYS lists '{key}' but get_embedded returns None");
            assert!(
                !content.unwrap().is_empty(),
                "embedded content for '{key}' is empty"
            );
        }
    }
}
