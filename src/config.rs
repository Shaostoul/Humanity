//! Persistent configuration for the native desktop app.
//!
//! Saved as `config.json` next to the executable. Loaded on startup,
//! saved when onboarding completes or settings change.
//!
//! Private keys are encrypted with AES-256-GCM using a key derived from
//! a user passphrase via PBKDF2-SHA256. The plaintext `private_key_hex`
//! field is only kept temporarily for migration from older config files.

use crate::net::voice::{VoiceFilterMode, VoiceTransmitMode};
use serde::{Deserialize, Serialize};

/// Number of PBKDF2 iterations for NEW vaults (v0.277.0+).
///
/// Bumped from 100_000 → 600_000 to match the web client (`web/chat/crypto.js`).
/// The web vault is the easier target (browsers run in shared sandboxes), so
/// the native vault had been weaker than its sibling for no good reason.
///
/// Legacy vaults written before this bump are decrypted with their stored
/// iteration count (see `AppConfig.key_iterations`, defaults to 100_000 for
/// configs from before v0.277.0) and silently re-encrypted to 600_000 on the
/// next successful unlock — the user pays the migration cost exactly once.
pub const PBKDF2_ITERATIONS_NEW: u32 = 600_000;

/// Legacy iteration count for vaults written before v0.277.0. New code MUST
/// NOT call `pbkdf2_hmac` with this constant directly — always use the value
/// stored in `AppConfig.key_iterations` so a future bump only needs to update
/// `PBKDF2_ITERATIONS_NEW`, not chase every call site.
pub const PBKDF2_ITERATIONS_LEGACY: u32 = 100_000;

/// How the desktop window is presented (v0.454). The default is `WindowedFullscreen`: a
/// maximized window that KEEPS the title bar + the OS taskbar (operator's preferred default).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum WindowMode {
    /// Normal resizable window with a title bar, not maximized.
    Windowed,
    /// Maximized window WITH the title bar + taskbar still showing (the default).
    #[default]
    WindowedFullscreen,
    /// Borderless window (no title bar) at a normal size.
    BorderlessWindowed,
    /// Borderless window covering the whole screen (fake fullscreen; taskbar may peek).
    BorderlessFullscreen,
    /// Exclusive (true) fullscreen at the monitor's video mode.
    ExclusiveFullscreen,
}

impl WindowMode {
    /// Cycle order for a "next mode" button + display labels.
    pub const ALL: [WindowMode; 5] = [
        WindowMode::Windowed,
        WindowMode::WindowedFullscreen,
        WindowMode::BorderlessWindowed,
        WindowMode::BorderlessFullscreen,
        WindowMode::ExclusiveFullscreen,
    ];
    pub fn label(self) -> &'static str {
        match self {
            WindowMode::Windowed => "Windowed",
            WindowMode::WindowedFullscreen => "Windowed fullscreen",
            WindowMode::BorderlessWindowed => "Borderless windowed",
            WindowMode::BorderlessFullscreen => "Borderless fullscreen",
            WindowMode::ExclusiveFullscreen => "Exclusive fullscreen",
        }
    }
}

/// How much of the survival simulation the HUD shows (2026-09-25; the
/// playable assessment's Tier A item 2: "without it the five death causes
/// are invisible mechanics that only frustrate"). The two-modes rule: `Off`
/// is the simple health-bar-only HUD, `Always` the full one, and the
/// default `WhenLow` shows a need exactly when it starts to matter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum HudVitals {
    /// Every need, all the time.
    Always,
    /// A need appears once it falls below half; air and body temperature
    /// appear whenever they are out of the safe range.
    #[default]
    WhenLow,
    /// Health only.
    Off,
}

impl HudVitals {
    pub const ALL: [HudVitals; 3] = [HudVitals::Always, HudVitals::WhenLow, HudVitals::Off];
    /// The words on the Settings radio (a key in data/i18n/en.json).
    pub fn label_key(self) -> &'static str {
        match self {
            HudVitals::Always => "settings.gameplay.hud_vitals_always",
            HudVitals::WhenLow => "settings.gameplay.hud_vitals_when_low",
            HudVitals::Off => "settings.gameplay.hud_vitals_off",
        }
    }
}

/// Play mode (task #50, v0.799): the one ladder every cheat/scope gate hangs
/// off. Before this, each dev affordance had its own ad-hoc flag standing
/// alone (`GuiState.creative_mode`, `Theme.cheats_enabled`, nothing at all for
/// construction scope). The mode is now the master; the old flags all remain
/// (forever-dev norm: never delete dev tooling) but the mode SETS or gates
/// them:
///   - `GuiState.creative_mode` (free resources): Normal forces it off every
///     frame (lib.rs bridge); picking Creative/Dev presets it on, and inside
///     those modes the Avatar page's toggle stays a fine-tune (testing
///     real consumption while in Dev is legitimate).
///   - `Theme.cheats_enabled` (the cheats switch, on the Cheats page since
///     2026-12-11): still honored as a kill-switch, but every cheat ALSO
///     requires PlayMode::Dev now (see `GuiState::cheats_active`).
///   - Construction editor scope: Dev edits the whole ship (all zones, zone
///     add/remove, corridors); Normal/Creative are pinned to the HOME zone.
///     Dev does so only OFFLINE: in a shared world the ship is the server's,
///     so even Dev is pinned to the home there and builds only on its own plot
///     (`ship_editing_allowed`, ship homes increment 5, 2026-10-05).
///   - Where the build editor's edits are kept (2026-10-04,
///     `Capability::DefaultHomeAuthoring`): Dev writes the shared data files
///     (the default home every new player starts from) while that home stands
///     on the plot; Normal and Creative, and Dev with the character's own home
///     picked, keep theirs in their save (engine/own_home.rs).
///
/// Persisted in AppConfig (`#[serde(default)]`); edited as radios in Settings >
/// Gameplay; shown as a HUD tag when not Normal so screenshots are honest.
///
/// THE DEFAULT IS NORMAL (2026-10-04, the operator's decision): a fresh install
/// plays by the survival rules. Until then it was Dev, because the operator IS the
/// dev and builds the mothership in-game; his own config.json holds "Dev"
/// explicitly, so the flip did not touch him, and every test rig pins Dev in its
/// sandbox (scripts/lib/rig-gameplay.js). The test
/// `a_fresh_install_is_normal_with_progress_kept` pins the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PlayMode {
    /// Survival rules: resources consume, building stays within your own
    /// homestead zone, no dev tools, no free materials. The default.
    #[default]
    Normal,
    /// Free building + free materials, still scoped to your homestead.
    /// Vitals stay on the Gameplay "Vitals drain" slider (0 pauses needs) --
    /// the mode deliberately does NOT touch that slider. No Dev tools.
    Creative,
    /// Everything: whole-ship structural editing (offline only, see
    /// `ship_editing_allowed`), the Dev page (spawn + travel/FTL), the G
    /// creature editor, all "Dev:" provisioning buttons, and the build editor
    /// writing the shared data files. The operator's mode for building the
    /// mothership and the default home in-game.
    Dev,
}

/// The specific powers a play mode can grant. Gates ask the mode for ONE of
/// these (via `PlayMode::allows`) instead of comparing modes directly, so the
/// whole permission surface is enumerable and unit-tested as a truth table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capability {
    /// Build/edit within your own homestead zone (the construction editor's
    /// home scope). EVERY mode has this: building your home is the game,
    /// not a cheat.
    HomesteadEditing,
    /// Resource-consuming actions (plant / craft / deploy) skip inventory
    /// requirements + consumption -- the "creative_mode" DataStore slot the
    /// farming/crafting/vehicle systems read.
    FreeResources,
    /// Dev tooling: the Dev page's inspection tools (music, simulation, characters,
    /// image), the planet tuner and the drafts for developers. Looks inside the
    /// game without changing what it allows.
    DevTools,
    /// Cheats (2026-12-11, docs/design/cheats.md): the Cheats page (spawn and
    /// despawn, teleport and land, fly through walls, stock up) and the G walk-up
    /// creature editor. Every cheat ALSO needs the `Theme.cheats_enabled` switch
    /// (both must be on: `GuiState::cheats_active`).
    Cheats,
    /// Whole-ship structural editing: zone add/remove/relabel/move,
    /// corridors, and selecting non-home zones in the construction editor.
    /// The operator's multi-zone mothership is untouchable without this.
    /// Gates never ask for it alone: they ask `ship_editing_allowed` (or
    /// `ship_editing_for`), which also turns it off in a shared world.
    ShipStructureEditing,
    /// The build editor's edits to the home are written to the SHARED data
    /// files (data/homes/<kind>.ron, data/machines/*.ron): the default home
    /// every new player starts from, and what the operator authors in-game.
    /// Without it a character's edits are theirs alone: kept in their save,
    /// never in the data files (engine/own_home.rs, 2026-10-04), so a machine
    /// placed in Normal mode is neither handed to every other character on the
    /// install nor kept through a fresh start for free.
    DefaultHomeAuthoring,
}

/// Pure mode -> capability mapping: the single source of truth every gate
/// reaches through `PlayMode::allows`. A free function (not just a method)
/// so the test below reads as a plain truth table.
pub fn play_mode_allows(mode: PlayMode, capability: Capability) -> bool {
    match capability {
        // Building your own home is gameplay in every mode.
        Capability::HomesteadEditing => true,
        // Free resources = anything past survival (Creative and Dev).
        Capability::FreeResources => mode != PlayMode::Normal,
        // Dev tools, cheats + ship superstructure are Dev-only: Creative players get
        // free materials, NOT spawn/teleport or the ability to reshape the
        // shared mothership. Nor do they author the default home: their edits
        // are their own home's, kept in their save.
        Capability::DevTools | Capability::Cheats | Capability::ShipStructureEditing | Capability::DefaultHomeAuthoring => {
            mode == PlayMode::Dev
        }
    }
}

/// Whether the ship's own structure is this player's to change right now (ship homes increment
/// 5, 2026-10-05): the Dev mode's ShipStructureEditing, and only OUT of a shared world. Every gate
/// on the ship's structure asks this, never the mode alone: the build editor's ship scope (the
/// zone selector, corridors, plots and districts, the ship's machines; gui/pages/construction),
/// the ship file a Dev save writes (engine/own_home.rs), and a piece built outside your own plot
/// (engine/build_place.rs).
///
/// WHY JOINED TURNS IT OFF, EVEN IN DEV. In a shared world the ship is the server's. A ship
/// changed here no longer matches the server's, and the server refuses a join naming another
/// ship, so the edit would cost this game its next join; and a piece built outside your own plot
/// would stand in your copy of the ship alone, unseen by everyone else. What is built there goes
/// through the server instead, which keeps the ship's shared spaces for the players it gives its
/// `can_edit_ship` rank. Offline, Dev keeps everything.
pub fn ship_editing_allowed(mode: PlayMode, in_shared_world: bool) -> bool {
    mode.allows(Capability::ShipStructureEditing) && !in_shared_world
}

/// `ship_editing_allowed` for this session as it stands: its play mode, and whether it is in a
/// shared world (`GuiState.world_people.copresence_active`, set from the join until the session leaves).
pub fn ship_editing_for(gui: &crate::gui::GuiState) -> bool {
    ship_editing_allowed(gui.prefs.settings.play_mode, gui.world_people.copresence_active)
}

/// Whether the home everyone starts with is the one to stand on the plot, to be built on there: the
/// Dev mode, unless its own home was picked instead (`SettingsState::dev_own_home`), and never while a copy of a home is
/// looked round (engine/home_look.rs): what is built there is nobody's.
pub fn stands_the_default_home(gui: &crate::gui::GuiState) -> bool {
    let copy = matches!(gui.player.save_slot, humanity_systems::persistence::SaveSlot::Shown { .. });
    gui.prefs.settings.play_mode.allows(Capability::DefaultHomeAuthoring) && !gui.prefs.settings.dev_own_home && !copy
}

/// Whether build edits are written to the shared data files (the Dev mode) or kept in the character's
/// own save: Normal and Creative, and Dev too with their own home picked, or while the home standing
/// in the world is already the character's own (`own_home_live`: they built or moved house before the
/// mode was changed). What each does: engine/own_home.rs.
pub fn authors_data_files(gui: &crate::gui::GuiState) -> bool {
    stands_the_default_home(gui) && !gui.world.own_home_live
}

impl PlayMode {
    /// Display order for the Settings radio group.
    pub const ALL: [PlayMode; 3] = [PlayMode::Normal, PlayMode::Creative, PlayMode::Dev];

    /// See `play_mode_allows` (the tested truth table).
    pub fn allows(self, capability: Capability) -> bool {
        play_mode_allows(self, capability)
    }

    /// The words on the Settings radio (a key in data/i18n/en.json).
    pub fn label_key(self) -> &'static str {
        match self {
            PlayMode::Normal => "settings.gameplay.play_mode_normal",
            PlayMode::Creative => "settings.gameplay.play_mode_creative",
            PlayMode::Dev => "settings.gameplay.play_mode_dev",
        }
    }

    /// The honest one-line description shown under each Settings radio (a key in
    /// data/i18n/en.json).
    pub fn hint_key(self) -> &'static str {
        match self {
            PlayMode::Normal => "settings.gameplay.play_mode_normal_desc",
            PlayMode::Creative => "settings.gameplay.play_mode_creative_desc",
            PlayMode::Dev => "settings.gameplay.play_mode_dev_desc",
        }
    }
}

// The voice settings' two modes (`VoiceFilterMode`, `VoiceTransmitMode`) are `net::voice`'s, the
// code that runs them, since the crate split's rung 0; the settings file stores them as before.

/// One saved chat server: the identity that persists across relaunches.
/// Connection state and channel lists are runtime and rehydrate on connect.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SavedServer {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// The active server's address, saved as it is (BUG-160): empty is no server, which the
    /// person chose by clearing the Chat page's Server field. A config that never held one (the
    /// field absent, or a file that did not parse and loads as `AppConfig::default()`) reads as
    /// the official server, as a fresh install with no config file does.
    #[serde(default = "default_server_url")]
    pub server_url: String,
    #[serde(default)]
    pub user_name: String,
    // THE IDENTITY LIVES IN identity.json (config/identity_file.rs, 2026-12-01): read here only for
    // the one-time move out of an old config.json; never written by a settings save.
    #[serde(default, skip_serializing)]
    pub public_key_hex: String,
    /// LEGACY: kept for backwards-compatible deserialization of pre-v0.197
    /// configs that still have the field. The Real/Sim toggle was removed
    /// in v0.197.0; this field is read but ignored. New configs serialize
    /// it for compatibility with old binaries on the same machine.
    #[serde(default)]
    pub context_real: bool,
    #[serde(default)]
    pub completed_onboarding: bool,
    /// The age they said they have reached, by joining or before a shared world; 0: nothing said yet (gui/age.rs).
    #[serde(default)]
    pub said_old_enough: u8,
    /// v0.198.0: whether the user has seen the post-identity Onboarding
    /// concept tour. Defaults to `true` via serde so pre-v0.198 configs
    /// (where the user has been using the app for a while) don't get
    /// force-routed back through the tour. Fresh installs set this to
    /// false in GuiState, see Default impl, so they DO see the tour.
    #[serde(default = "default_true")]
    pub concept_tour_seen: bool,
    /// The first entry into the world showed the controls hint (first-hour audit 2026-10-04,
    /// Friction 1; gui/first_steps.rs), which is shown once ever. Absent = not yet shown, so an
    /// existing install sees it once too (a rig's autopilot marks it shown).
    #[serde(default)]
    pub controls_hint_shown: bool,
    /// Where the person is in the first-five-minutes tour (the ELI5 mandate, 2026-10-23;
    /// gui/first_minutes.rs): started, the step, hidden for now, finished or skipped, and
    /// whether the 24 words are on paper. Absent = not started.
    #[serde(default)]
    pub first_minutes: crate::gui::first_minutes::FirstMinutes,
    /// The unfinished-software warning muted for a day or a week (2026-11-02,
    /// gui/bottom_strip/mute.rs): `until` (seconds since 1970) and the `version` it was muted on,
    /// which a new version ends. A mute of this session is never written here. Absent = not muted.
    #[serde(default, deserialize_with = "crate::gui::bottom_strip::mute::read_kept", skip_serializing_if = "Option::is_none")]
    pub wip_mute: Option<crate::gui::bottom_strip::WipMute>,
    /// The chat box on the pages other than Chat (2026-12-18, gui/chat_box.rs): whether it is `open`
    /// and its `width` and `height` in points. Read leniently: a record this build cannot read is the
    /// default (closed, 440 by 480). Absent = the default.
    #[serde(default, deserialize_with = "crate::gui::chat_box::read_kept")]
    pub chat_box: crate::gui::chat_box::ChatBox,
    // Settings
    #[serde(default = "default_fov")]
    pub fov: f32,
    #[serde(default = "default_mouse_sensitivity")]
    pub mouse_sensitivity: f32,
    /// Invert vertical mouse look (v0.909 - persisted now that it's wired).
    #[serde(default)]
    pub invert_y: bool,
    /// Aim assist on in-world screens (Settings > Controls, 2026-11-06): the nearest clickable
    /// thing within the cone of the crosshair is outlined and takes the click. On by default, for
    /// accessibility.
    #[serde(default = "default_true")]
    pub screen_aim_assist: bool,
    /// The aim assist's cone in degrees; absent = data/gui/screens.json's default.
    #[serde(default = "default_screen_aim_cone_deg")]
    pub screen_aim_cone_deg: f32,
    #[serde(default = "default_master_volume")]
    pub master_volume: f32,
    #[serde(default = "default_music_volume")]
    pub music_volume: f32,
    #[serde(default = "default_sfx_volume")]
    pub sfx_volume: f32,
    /// Independent interface-sound volume (clicks and other UI feedback). These
    /// route through their own "ui" bus so a user can quiet or mute button
    /// clicks without also silencing footsteps and machines (which stay on the
    /// sfx bus). Default 1.0, so the (now-quiet) authored click volume is
    /// unchanged for existing users.
    #[serde(default = "default_ui_volume")]
    pub ui_volume: f32,
    /// The notifications volume (Settings > Sound, 2026-11-07, BUG-265): the chimes a
    /// notice plays ride their own "notifications" bus, so turning the interface clicks down never
    /// silences one (docs/design/loudness.md, rung 4). Default 1.0.
    #[serde(default = "default_ui_volume")]
    pub notifications_volume: f32,
    /// Whether interface sounds (button clicks, UI feedback) play at all.
    /// On by default; the toggle sits above the UI-volume slider in
    /// Settings > Sound so anyone bothered by the click can silence it outright.
    #[serde(default = "default_true")]
    pub ui_sounds_enabled: bool,
    /// "Even out loudness" (Settings > Sound, 2026-11-06; docs/design/loudness.md): every sound
    /// played at the loudness of its kind (data/audio/loudness.toml). On by default.
    #[serde(default = "default_true")]
    pub even_loudness: bool,
    /// Where a new video's volume comes from (Settings > Sound, 2026-11-06): "last", the volume the
    /// last video was left at, or "set", `video_start_volume` for every video. Held at run time by
    /// humanity_core::audio::start_volume, which this is read from at save and given to at load.
    #[serde(default = "default_video_start")]
    pub video_start: String,
    /// The volume every new video starts at when `video_start` is "set", 0 to 1.
    #[serde(default = "default_full_volume")]
    pub video_start_volume: f32,
    /// The volume the last video was left at, 0 to 1, kept across restarts.
    #[serde(default = "default_full_volume")]
    pub video_last_volume: f32,
    /// The person's own level for each sound, in dB by the sound's id in data/sounds.toml
    /// (Settings > Sound > Sound levels, 2026-11-06): -24 to +12, on top of "Even out loudness".
    /// Only what the person changed is kept (a sound not listed plays at 0 dB); data/sounds.toml
    /// is never written. Held at run time by humanity_core::audio::sound_levels, read from it at
    /// save and given to it at load.
    #[serde(default)]
    pub sound_levels: std::collections::BTreeMap<String, f32>,
    #[serde(default)]
    pub fullscreen: bool,
    /// How the window is presented (v0.454). Supersedes the legacy `fullscreen` bool.
    /// Absent in old configs => WindowedFullscreen (the operator's preferred default).
    #[serde(default)]
    pub window_mode: WindowMode,
    /// How the top-nav buttons present themselves: icon+text / icon-only /
    /// text-only (v0.1066). The web header has persisted this since v0.859;
    /// native was cycling it in-memory only, so the choice was lost on every
    /// restart. Absent in old configs => `Both`, the default.
    #[serde(default)]
    pub nav_display_mode: crate::gui::NavDisplayMode,
    /// The breadcrumb's separator (2026-11-30, pages/menu/prefs.rs), by its id in
    /// data/gui/navigation.json; empty (and absent) is the file's default, the middle dot.
    #[serde(default)]
    pub nav_separator: String,
    /// Which top bar (2026-11-30): the Menu and breadcrumb, or the two rows; absent is this
    /// device's own (the Menu bar on a phone, the rows on a computer).
    #[serde(default)]
    pub nav_top_bar: Option<crate::gui::pages::menu::prefs::TopBar>,
    /// The last room open on each server (its address normalised, to the room's id), so a restart
    /// opens Chat there (2026-11-30). Only rooms the server listed: never a conversation.
    #[serde(default)]
    pub chat_last_rooms: std::collections::BTreeMap<String, String>,
    // ── Settings that the UI exposed but never saved (fixed v0.1066) ──
    // Each of these had a working control that took effect immediately and
    // then silently reverted to its default on the next launch. The online
    // status flag was the sharp one: someone who turned themselves private
    // was public again next time they opened the app, with no indication it
    // had happened. (`profile_visible`, "Profile Visible to Others", stood
    // beside it until 2026-11-03: saved and loaded, read by nothing, so it
    // hid nothing (BUG-235). Removed; an old config's field is ignored.)
    /// Show when you are online. OFF until the person chooses (BUG-240, 2026-11-03): a server
    /// keeps a new member presence-hidden until a privacy level is chosen (relay
    /// storage/members.rs `join_server_on` writes `hide_presence = 1`), so a fresh install that
    /// drew this on told the person they were seen online when no server showed them. A choice
    /// already made is in the file and loads as it was.
    #[serde(default)]
    pub online_status_visible: bool,
    /// Chosen privacy tier id (empty = never chosen: as private as can be). 2026-08-23.
    #[serde(default)]
    pub privacy_tier: String,
    /// Settings > Safety, "Warnings on messages" (step F of blocking-and-safe-mode.md 10g,
    /// 2026-10-10). On by default, so a config written before it existed warns.
    #[serde(default = "default_true")]
    pub warnings_on_messages: bool,
    /// Settings > Safety, "See and hear visitors" (2027-01-01): off, people the server has not verified are not drawn.
    #[serde(default = "default_true")]
    pub see_visitors: bool,
    /// The DM list's message previews (2026-11-03, gui/pages/chat/dm_rows.rs): how many lines of
    /// each conversation's last message show under the name, 0 for names only. One line for a
    /// config written before the choice existed, the look the list had.
    #[serde(default = "default_dm_preview_lines")]
    pub dm_preview_lines: u8,
    /// The report dialog's "Help outside this server" country (blocking-and-safe-mode.md 10e-ii,
    /// 2026-10-10): the last one picked on this device, a code such as "GB" or "other" for
    /// Another country; empty until one is picked. The person's own choice, kept in this file
    /// only: never looked up from their location, never sent with a report or anywhere else.
    #[serde(default)]
    pub outside_help_country: String,
    /// Your place (2026-12-25, gui/widgets/place_picker.rs): where the person says they live, the id of a
    /// place in data/laws/laws.json, for the offices How-to names and the rules Laws shows. Empty until
    /// they choose: never guessed, never looked up, kept in this file only and never sent anywhere.
    #[serde(default)]
    pub place: String,
    /// Settings > Privacy, Files in messages, with the attach step's remembered switch and the
    /// kept files cap of Settings > Data (docs/design/files-showcase.md, the files section,
    /// 2026-10-11). A config written before it existed reads as the defaults (Friends, Friends,
    /// the attach button on, details removed, 1 GB kept).
    #[serde(default)]
    pub files_in_messages: crate::net::files_policy::FilesInMessages,
    /// Per-person controls (docs/design/per-person-controls.md, 2026-11-03): what each identity
    /// chose for one other person on their profile card (notifications from them, files from
    /// them), only what differs from the defaults. Never sent to any server.
    #[serde(default)]
    pub person_controls: crate::net::person_controls::PeopleControls,
    /// The Add to Media uploads that did not finish (docs/design/files-showcase.md, resumable
    /// uploads and round 3, 2026-10-11): for each, the server's id, the file's path, size and
    /// modification time, and what its form said, so the Media page can offer to carry it on after
    /// a restart (only on the same server, by the same person, from the same file unchanged).
    #[serde(default)]
    pub files_unfinished_uploads: Vec<crate::gui::pages::files::resumable::Unfinished>,
    /// The Media page's Your folders (2026-10-18, pages/files/your_folders.rs): the folders on this
    /// computer the person added there to look through and pick from. Paths only, kept in this
    /// file on this device and never sent anywhere. A config written before it existed has none.
    #[serde(default)]
    pub files_folders: Vec<std::path::PathBuf>,
    /// The Media page's view (the three panes, or the gallery) and the split of its panes, side by
    /// side and stacked (2026-10-19, pages/files/panes.rs). A config written before it existed
    /// shows the panes at their default split; a split that is not usable is the default too.
    #[serde(default)]
    pub files_layout: crate::gui::pages::files::panes::Layout,
    /// The Apps page's Added by you (2026-10-19, pages/apps/games.rs): each game or program the
    /// person added, its name and its program. Kept in this file on this device and never sent
    /// anywhere. A config without it has none.
    #[serde(default)]
    pub apps_added: Vec<crate::games::AddedApp>,
    /// The Apps page's view (2026-10-19, pages/apps.rs): Grid or List, the order, the part shown,
    /// only what is on this computer, and each catalog part's category. A config without it shows
    /// every part in a Grid by name.
    #[serde(default)]
    pub apps_view: crate::gui::pages::apps::View,
    /// The Apps page's "Get covers for Epic games from Epic's servers" (2026-10-19,
    /// pages/apps/covers.rs): off unless the person turns it on.
    #[serde(default)]
    pub apps_epic_covers: bool,
    /// Whether the Apps page's "How this page works" is open (2026-10-20, pages/apps.rs): its
    /// parts' explanations, folded until the person opens them. A config without it has it closed.
    #[serde(default)]
    pub apps_how_open: bool,
    /// Whether the Files page's "How this page works" is open (2026-10-20, pages/files/how.rs): what
    /// each place is, folded until the person opens it. A config without it has it closed.
    #[serde(default)]
    pub files_how_open: bool,
    /// The Roadmap as a plain list instead of a path of worlds (2026-12-25, pages/roadmap.rs). A config
    /// without it has the path.
    #[serde(default)]
    pub roadmap_list: bool,
    /// The How-to page's Short or Full (2026-10-23, pages/how_to.rs), remembered for the person,
    /// not per how-to. A config without it reads Full.
    #[serde(default)]
    pub how_to_view: crate::how_to::view::View,
    /// Whether the How-to page's "How this page works" is open. Closed until opened.
    #[serde(default)]
    pub how_to_how_open: bool,
    /// Each page whose guide the person opened (true) or folded (false), by page id (2026-12-24,
    /// widgets/page_guide.rs). A page not here starts as data/help/page_guides.json says.
    #[serde(default)]
    pub page_guides: std::collections::BTreeMap<String, bool>,
    /// The split of the How-to page's three panes; an unusable one is put back to the default.
    #[serde(default)]
    pub how_to_layout: Vec<f32>,
    /// Settings > Safety, the protected setup (step G of blocking-and-safe-mode.md 10h,
    /// 2026-10-10), carried here only on its way to ITS OWN FILE beside config.json
    /// (net/protected_store.rs): never serialized into config.json. Kept apart because an
    /// unreadable config.json loads as the defaults, and the default setup is off, so keeping it
    /// in this file let any damage to it turn the lock off (the 2026-10-10 review). `Some` only in
    /// a snapshot of the running app (`from_gui_state`): a config loaded from disk and saved again
    /// carries `None` and leaves the setup's file alone, so no other save path can write it off.
    /// Boot reads the file itself (`load_protected_setup`); there is no settings import that
    /// could turn it off or replace the PIN.
    #[serde(skip)]
    pub protected_setup: Option<crate::net::protected::ProtectedSetup>,
    /// The size of everything: how large the whole app is drawn, in percent of its designed size, 100 to
    /// 200 (egui's zoom, gui/font_size.rs; BUG-225). An accessibility setting, so losing it every
    /// launch is worse than losing a cosmetic one. Until 2026-11-03 it held a size in points (10
    /// to 24) that nothing read; such a value loads as 100%.
    #[serde(default = "default_font_size")]
    pub font_size: f32,
    /// The top menu's second row previews a category while the pointer rests on its button
    /// (navigation rung 2, pages/escape_menu.rs); on by default.
    #[serde(default = "default_true")]
    pub nav_preview: bool,
    /// How a setting's words are shown (v0.1116; 2027-01-01): Asked (behind the ? at the end of its
    /// line, what the app comes with) / Always / Off. Saved by the choice's name.
    /// See `crate::gui::HintDisplay`.
    #[serde(default, deserialize_with = "crate::gui::HintDisplay::read_kept")]
    pub hint_display: crate::gui::HintDisplay,
    /// The language the app's words are shown in (2026-10-22, the ELI5
    /// mandate): a `data/i18n/<code>.json` code. Any word that language has not
    /// translated shows in English (`gui/i18n.rs`). Absent => "en".
    #[serde(default = "default_language")]
    pub language: String,
    /// Saved chat servers (name + url). Until 2026-08-14 the saved-server
    /// list lived only in GuiState, so every server added in the Chat
    /// sidebar or Relays rail VANISHED on relaunch (the operator hit it the
    /// first evening two real servers existed). Channels/connection state
    /// are runtime-only and rehydrate on connect; only identity persists.
    #[serde(default)]
    pub saved_servers: Vec<SavedServer>,
    /// Start the locally hosted relay node automatically at app launch,
    /// reproducing the port/db/name it last ran with. Set when the node is
    /// started, cleared by Stop; without it a self-hosted server silently
    /// stays down after every app restart.
    #[serde(default)]
    pub host_node_autostart: bool,
    #[serde(default)]
    pub host_node_port: String,
    #[serde(default)]
    pub host_node_db: String,
    #[serde(default)]
    pub host_node_name: String,
    /// The hosted node's Public address field: the names people reach it by (comma-separated),
    /// handed to the relay as PUBLIC_HOSTS (relay/audience.rs; signed requests round 3, C10).
    #[serde(default)]
    pub host_node_public: String,
    /// The node accepts connections from this computer only (it listens on
    /// 127.0.0.1 instead of every interface). Off by default: hosting is
    /// usually for other people on the same network. On, nothing else can
    /// reach it and Windows never asks about the firewall.
    #[serde(default)]
    pub host_node_local_only: bool,
    /// The hosted node also answers on the local network beside its Public address (M1 of the
    /// signed requests' round 5 review, 2026-11-21: off by default, since a forwarder on the network
    /// that adds no header makes its visitors local). host_node.rs `node_public_hosts`.
    #[serde(default)]
    pub host_node_lan_too: bool,
    /// The hosted node's computer is on a Tailscale network (L3, 2026-11-21): ON_TAILNET.
    #[serde(default)]
    pub host_node_tailnet: bool,
    /// Whether each server's channel list in the chat sidebar is folded, as the person chose it
    /// (normalized URL -> folded; one never chosen is folded unless it is the current server).
    /// Order itself persists via saved_servers.
    #[serde(default)]
    pub server_folds: std::collections::BTreeMap<String, bool>,
    /// The rooms whose pinned text the person folded to one line, with the fingerprint of the words
    /// they folded (gui/areas/chat.rs `pinned_folded`).
    #[serde(default)]
    pub pinned_folded: std::collections::BTreeMap<String, String>,
    /// Servers whose account an identity erased, keyed "<public key> <normalized URL>"
    /// (gui/connections.rs `erased_entry`, BUG-135), with whether the erase finished. The app
    /// never dials one by itself, so a restart does not sign up again there; the Chat page's
    /// Connect does, and forgets it.
    #[serde(default)]
    pub account_erased_on: std::collections::BTreeMap<String, crate::gui::EraseOutcome>,
    /// Camera far plane in metres.
    #[serde(default = "default_render_distance")]
    pub render_distance: f32,
    /// Water near-field mesh depth cap.
    #[serde(default = "default_water_detail_depth")]
    pub water_detail_depth: f32,
    /// Tiled light lists (clustering L1b).
    #[serde(default)]
    pub lights_tiled: bool,
    /// Settings > Graphics > Bounced light detail (2026-10-20): a level id
    /// from data/gui/bounced_light_detail.json. An id the file does not list
    /// draws as "high", the design, and is kept (`kept_level`).
    #[serde(default = "default_bounced_light_detail")]
    pub bounced_light_detail: String,
    /// Settings > Graphics > Furniture detail (2026-11-09): a level id from
    /// data/gui/furniture_detail.json. An id the file does not list draws as "auto" and is kept.
    #[serde(default = "default_furniture_detail")]
    pub furniture_detail: String,
    /// Settings > Graphics > Garment textures (2026-11-10): a level id from
    /// data/gui/garment_textures.json. An id the file does not list draws as "1k" and is kept.
    #[serde(default = "default_garment_textures")]
    pub garment_textures: String,
    /// Settings > Data > Map packs, on the phone (2026-12-09, crate::map_packs; docs/design/platforms.md
    /// S8): "Download them by themselves on Wi-Fi when the Maps page needs them". Off by default, and in
    /// a config from before the setting: nothing downloads until the person taps Download.
    #[serde(default)]
    pub map_packs_on_wifi: bool,
    /// Learn-by-doing quest progress, "chain_id:step_id" -> done (v0.1066).
    /// GuiState has claimed since v0.415 that this was "persisted via
    /// AppConfig", but no such field existed: every tick a person made in the
    /// onboarding chains was thrown away on exit, while the web version has
    /// always kept its progress in localStorage.
    #[serde(default)]
    pub onboarding_quest_progress: std::collections::HashMap<String, bool>,
    #[serde(default = "default_true")]
    pub vsync: bool,
    /// Frame-rate caps (v0.1016, operator request: "add a setting to set
    /// background and foreground FPS"). Foreground applies while the window
    /// has focus; background while it does not (alt-tabbed to the website
    /// chat). The `_unlimited` / `_sync` flags are the checkbox switches;
    /// defaults preserve pre-v0.1016 behavior (foreground uncapped,
    /// background follows it).
    #[serde(default = "default_fps_foreground")]
    pub fps_foreground: u32,
    #[serde(default = "default_true")]
    pub fps_foreground_unlimited: bool,
    #[serde(default = "default_fps_background")]
    pub fps_background: u32,
    #[serde(default = "default_true")]
    pub fps_background_sync: bool,
    /// Procedural sky-planet surfaces master toggle (v0.763). Off = the old
    /// flat-colored spheres.
    #[serde(default = "default_true")]
    pub planet_detail: bool,
    /// Sky orbit-ring visibility (v0.786): "off" | "planets" | "planets_moons".
    #[serde(default = "default_sky_orbit_mode")]
    pub sky_orbit_mode: String,
    /// Show constellation figures in the FPS sky (v0.786).
    #[serde(default = "default_true")]
    pub sky_constellations: bool,
    /// Show the Milky Way glow layer (2026-07-10): the baked all-sky texture
    /// of real integrated catalog starlight behind the star points.
    #[serde(default = "default_true")]
    pub sky_milkyway_glow: bool,
    /// Milky Way glow intensity multiplier (0..2, default 1.0).
    #[serde(default = "default_sky_milkyway_intensity")]
    pub sky_milkyway_intensity: f32,
    /// Milky Way glow texture tier (2026-07-11): "standard" (the 8192x4096
    /// galaxy_glow.png that ships with the app) or "ultra" (the downloadable
    /// 16384x8192 galaxy_glow_ultra.png, ~99 MB on disk / ~512 MB VRAM).
    /// Unknown values sanitize to standard at apply time; the loader also
    /// falls back to standard when the ultra file is missing/corrupt or
    /// exceeds this GPU's max texture dimension. Applied at world entry
    /// (the glow layer is built with the star renderer).
    #[serde(default = "default_sky_glow_tier")]
    pub sky_glow_tier: String,
    /// Star halos (2026-07-11): soft photographic glow + faint diffraction
    /// cross on the brightest stars, drawn additively over the star points.
    #[serde(default = "default_true")]
    pub sky_star_halos: bool,
    /// How much of the stars is left in space beside something sunlit, 0 (what an eye sees) to 1 (a film's sky): renderer/sky_frame.rs.
    #[serde(default = "default_sky_stars_in_light")]
    pub sky_stars_in_light: f32,
    /// Star-catalog load CEILING (2026-07-12 dev tooling). "auto" (default,
    /// biggest installed wins -- players unchanged), "standard"/"minimal"
    /// (force the shipped 120k stars.bin for a fast boot), "extended" (cap at
    /// 2.5M), "ultra" (cap at 25M). Applied at world entry. The
    /// HUMANITY_STAR_TIER env var overrides this WITHOUT persisting -- the
    /// scripted/dev fast path (see stars::StarCatalogTier::resolve_cap).
    #[serde(default = "default_star_catalog_tier")]
    pub star_catalog_tier: String,
    /// When the 3D world is prepared (Settings > Graphics > Prepare the 3D world, 2026-11-20,
    /// engine/world_prep.rs): "on_play" (the default, the operator's that day), "background"
    /// (after the first page frame), "at_start" (before the pages). Read at the start, before the renderer.
    #[serde(default = "default_world_prep")]
    pub world_prep: String,
    /// Screen-size LOD base threshold in pixels for sky planets: one more
    /// icosphere subdivision each time the projected diameter doubles past
    /// this. See `terrain::planet::lod_level_for_pixels`.
    #[serde(default = "default_planet_lod_px")]
    pub planet_lod_px: f32,
    /// Max icosphere subdivision level for sky planets (0-9; clamped to
    /// `terrain::planet::MAX_SKY_SUBDIVISION` on load). Levels 8-9 are the
    /// planet-fills-the-screen FTL-approach tiers: heavy meshes (~142 MB /
    /// ~566 MB GPU) that the pixel-doubling LOD ladder only ever requests
    /// for one screen-dominating body at a time.
    #[serde(default = "default_planet_max_subdiv")]
    pub planet_max_subdiv: f32,
    /// Chunked-LOD split threshold in screen pixels (v0.873 Planet LOD
    /// settings): patches subdivide until their triangles subtend about this
    /// many pixels. LOWER = sharper terrain further away, more patches.
    #[serde(default = "default_terrain_split_px")]
    pub terrain_split_px: f32,
    /// Max surface patches drawn per planet per frame. Higher = more of the
    /// horizon holds full detail; bounded well under the renderer's shared
    /// object budget (MAX_OBJECTS 1024, shared with machines/walls/sky).
    #[serde(default = "default_terrain_patch_budget")]
    pub terrain_patch_budget: f32,
    /// Detail draw distance factor (v0.905): how far shader detail octaves
    /// survive (1.0 = classic, 3.0 = detail visible at 3x the range).
    #[serde(default = "default_terrain_detail_distance")]
    pub terrain_detail_distance: f32,
    /// Near-field real tree model distance in metres (v0.911; 0 = cards
    /// only, higher = photoscanned conifers further out, more GPU).
    #[serde(default = "default_tree_model_distance")]
    pub tree_model_distance: f32,
    /// How many near-field 3D tree models may be DRAWN at once, nearest
    /// first (v0.1109). Was the hardcoded NEAR_TREE_DRAW_BUDGET in lib.rs,
    /// which meant raising `tree_model_distance` just packed the same 256
    /// models into a tighter ring instead of covering more ground.
    #[serde(default = "default_near_tree_budget")]
    pub near_tree_budget: f32,
    /// Grass draw distance in metres (v0.1109): the surface distance at which
    /// the density ramp reaches zero. Was the hardcoded
    /// terrain::grass::GRASS_FAR_M.
    #[serde(default = "default_grass_far_m")]
    pub grass_far_m: f32,
    /// Ceiling on how many grass tillers ONE harvest may emit (v0.1109). Was
    /// the hardcoded GRASS_HARVEST_CAP in lib.rs. Exposed because hitting it
    /// truncates the field's far edge into a hard circle, and the only way to
    /// raise it used to be a code edit.
    #[serde(default = "default_grass_harvest_cap")]
    pub grass_harvest_cap: f32,
    /// Forest density: trees per vegetation cell, 0.0..=1.0. 0.6 default
    /// (v0.1083) -- the historical 1.0 forest measured 131-162 ms/frame at
    /// max settings once the perf counters were honest. ZERO IS NO TREES
    /// (2026-09-18; the floor was 0.1 and a typed 0 was rewritten at boot).
    #[serde(default = "default_tree_density")]
    pub tree_density: f32,
    /// Grass ground cover, 0.0..=3.0: 1.0 is a real turf, 3.0 deep meadow,
    /// ZERO IS NO GRASS (the harvest is skipped entirely).
    #[serde(default = "default_grass_density")]
    pub grass_density: f32,
    /// Grass blade detail, 0.0..=1.0: blades per tuft with width compensating
    /// so cover is unchanged. ZERO TURNS THE GRASS LAYER OFF (it is not a
    /// mesh rung; see `terrain::grass::grass_layer_on`).
    #[serde(default = "default_grass_detail")]
    pub grass_detail: f32,
    /// How strongly plants glow after dark (2026-12-24), 0.0..=2.0: 1.0 is as data/plants_visual.ron says, 0 not at all.
    #[serde(default = "default_plant_glow")]
    pub plant_glow: f32,
    /// Vegetation LOD (v0.923): tree silhouette-card far cutoff (m).
    #[serde(default = "default_veg_tree_card_m")]
    pub veg_tree_card_m: f32,
    /// Sun shadow map (v0.907): terrain/vegetation/structure shadows cast
    /// by the sun. Off = the pre-v0.899 unshadowed look (cheaper).
    #[serde(default = "default_true")]
    pub sun_shadows: bool,
    /// Room light shadows (2026-11-10, Settings > Graphics > Light and sky): a level id from
    /// data/gui/shadow_levels.json (Off, Simplified, Full). An id the file does not list draws as the
    /// design's level, Full (`renderer::local_shadows::DEFAULT_LEVEL`), and is kept.
    #[serde(default = "default_local_shadows")]
    pub local_shadows: String,
    /// Anti-aliasing (2026-11-13, Settings > Graphics > Image, renderer/taa.rs): "temporal" (the
    /// default, the operator's answer of 2026-11-12) or "off". An unknown id falls back to Temporal.
    #[serde(default = "default_anti_aliasing")]
    pub anti_aliasing: String,
    /// Shade under roofs and trees on a planet (2026-12-22, Settings > Graphics > Light and sky,
    /// renderer/open_sky.rs): true = each place is lit by the part of the sky it sees (the default),
    /// false = by the whole of it, indoors too.
    #[serde(default = "default_true")]
    pub open_sky: bool,
    /// Skin, cloth and paint (2026-12-23, Settings > Graphics > Light and sky, renderer/surface_finishes.rs): true =
    /// light soaks into skin, cloth shines at its edges, paint and eyes have a clear layer (the default),
    /// false = each is its colour and gloss alone.
    #[serde(default = "default_true")]
    pub surface_finishes: bool,
    /// Clear pipes and tanks (2026-12-24, renderer/clear_vessels.rs): true = you see the water in them (the default),
    /// false = they have solid walls.
    #[serde(default = "default_true")]
    pub clear_vessels: bool,
    /// Frosted plastic (2026-11-13, Settings > Graphics > Image, renderer/film_blur.rs): true =
    /// Blurred (what is behind a fruiting tent's cover reads as soft shapes, softer the farther
    /// behind it, the default), false = Simple (the cover a plain milky veil over a sharp view).
    #[serde(default = "default_true")]
    pub film_blur: bool,
    /// Light in the air (2026-12-23, Settings > Graphics > Light and sky, renderer/lit_air.rs): a level id
    /// from data/air/levels.ron. An id the file does not list is the default.
    #[serde(default = "default_lit_air")]
    pub lit_air: String,
    /// Surface marks (2026-12-23, Settings > Graphics > Light and sky, renderer/surface_marks.rs): a level
    /// id from data/marks/levels.ron. An id the file does not list is the default.
    #[serde(default = "default_surface_marks")]
    pub surface_marks: String,
    /// Far gardens (2026-12-21, Settings > Graphics > View distances, renderer/plant_impostors.rs):
    /// true = past the gardens' 3D models their trees and bushes go on as pictures (the default),
    /// false = a garden there is its soil and beds only.
    #[serde(default = "default_true")]
    pub far_gardens: bool,
    /// Surface reflections (2026-12-22, Settings > Graphics > Light and sky, renderer/reflect.rs): a
    /// level id from data/gui/reflection_levels.json. An id the file does not list falls back to High
    /// (`renderer::reflect::DEFAULT_LEVEL`).
    #[serde(default = "default_surface_reflections")]
    pub surface_reflections: String,
    /// How far the ship's detail is drawn (2026-12-23, Settings > Graphics > View distances,
    /// engine/zone_view.rs): times the distances of data/ship/drums.ron, 1 as they are, 0 none.
    #[serde(default = "default_ship_detail")]
    pub ship_detail: f32,
    /// Mirror reflections (2026-11-21, Settings > Graphics > Light and sky, renderer/mirror.rs): a
    /// level id from data/gui/mirror_levels.json (Off, Low, High). An id the file does not list draws
    /// as High (`renderer::mirror::DEFAULT_LEVEL`) and is kept.
    #[serde(default = "default_mirror_reflections")]
    pub mirror_reflections: String,
    /// Sharpening after the temporal blend, 0..1 (renderer/taa.rs `DEFAULT_SHARPENING`).
    #[serde(default = "default_sharpening")]
    pub sharpening: f32,
    /// Glow around bright lights (2026-12-22, Settings > Graphics > Image, renderer/bloom.rs), 0..2:
    /// 1 is a camera lens's own (data/lighting/bloom.ron), 0 is off.
    #[serde(default = "default_bloom_strength")]
    pub bloom_strength: f32,
    /// Eyes that adapt (2026-12-22, Settings > Graphics > Image, renderer/exposure.rs): true walks to
    /// a darker or brighter place's exposure over a moment, false takes it at once.
    #[serde(default = "default_true")]
    pub eyes_adapt_gradually: bool,
    /// Eyes get used to a light's colour (2026-12-23, the same place, renderer/eye_white.rs).
    #[serde(default = "default_true")]
    pub eyes_adapt_colour: bool,
    /// Colours fade in the dark (2026-12-23, the same place, renderer/eye_night.rs).
    #[serde(default = "default_true")]
    pub night_sight: bool,
    /// The whole picture brighter or darker, in stops (1 is twice the light), -2 to 2.
    #[serde(default)]
    pub brightness_stops: f32,
    #[serde(default = "default_shadow_strength")]
    pub shadow_strength: f32,
    /// The camera aperture the Sun's glare is the diffraction of, millimetres (Settings > Graphics
    /// > Light and sky, 2026-10-22; renderer/sun_disc.rs). Held between
    /// `sun_disc::APERTURE_MIN_MM` and `APERTURE_MAX_MM` on the way in.
    #[serde(default = "default_sun_aperture_mm")]
    pub sun_aperture_mm: f32,
    /// The one game clock (2026-09-27, systems::time): how fast the world
    /// runs (1 = real time), hours in a day, days in a year.
    #[serde(default = "default_time_speed")]
    pub time_speed: f32,
    #[serde(default = "default_hours_per_day")]
    pub hours_per_day: u32,
    #[serde(default = "default_days_per_year")]
    pub days_per_year: u32,
    /// How often the garden is worked out (2026-10-31, docs/design/farm-clock.md rung 2,
    /// farming::clock): game seconds between two advances of each grow area, 0 for every frame.
    /// A config written before it reads as every second, the default.
    #[serde(default = "default_garden_update_s")]
    pub garden_update_s: f32,
    /// Settings > Music (2026-11-06, docs/design/music.md section 15): music on or off, the genre
    /// and a blend, the tuning (A = 432 Hz by default), the ship's hum and its level, the tones. One
    /// object; every field has its default, so a config from before reads with the defaults.
    #[serde(default)]
    pub music: humanity_music::MusicSettings,
    // Garden pests, soil pH, pollination, picking and ship life support are levels of
    // data/gameplay/levels.json since 2026-11-12, saved in `gameplay` below; the switches this
    // file had for them (`pest_severity`, `soil_ph`, `pollination`, `picking_realistic`,
    // `life_support_realistic`) are gone, and a config.json that still holds them reads each as
    // its level's default (serde skips the old fields; no backwards compatibility before v1.0).
    /// Offline progression (2026-09-25): crops keep growing while the game is
    /// closed. On by default; see save_load::catch_up_world.
    #[serde(default = "default_true")]
    pub offline_progression: bool,
    /// Start every session from the default home (operator, 2026-09-25).
    /// Off by default since 2026-10-04 (progress is kept between launches);
    /// it was on while the starting home was being built. See GuiState's field.
    #[serde(default)]
    pub fresh_world_each_launch: bool,
    /// In the Dev mode, the character's own home stands on the plot (`SettingsState::dev_own_home`).
    #[serde(default)]
    pub dev_own_home: bool,
    /// God-ray shaft intensity (v0.907 slider; 0 disables the pass).
    #[serde(default = "default_godray_intensity")]
    pub godray_intensity: f32,
    /// Aerial perspective strength (v0.916; 0 = off, 1 = earthlike haze).
    #[serde(default = "default_aerial_strength")]
    pub aerial_strength: f32,
    /// The dark close to things (2026-12-23, Settings > Graphics > Light and sky, renderer/near_shade.rs): a level id
    /// of data/lighting/near_shade.ron.
    #[serde(default = "default_near_shade")]
    pub near_shade: String,
    /// Raised stones, bark, bricks and boards (2026-12-23, Settings > Graphics > Light and sky,
    /// renderer/surface_relief.rs): a level id of data/materials/surface_relief.ron.
    #[serde(default = "default_surface_relief")]
    pub surface_relief: String,
    /// Screens light the room (2026-12-23, Settings > Graphics > Light and sky, renderer/screen_light.rs).
    #[serde(default = "default_true")]
    pub screens_light: bool,
    /// HDR displays (2026-12-23, Settings > Graphics > Image, renderer/hdr_display.rs): used when the display is in HDR;
    /// its brightest and its white as Windows says them, or as the two numbers say, in nits.
    #[serde(default = "default_true")]
    pub hdr_display: bool,
    #[serde(default = "default_true")]
    pub hdr_from_display: bool,
    #[serde(default = "default_hdr_peak_nits")]
    pub hdr_peak_nits: f32,
    #[serde(default = "default_hdr_white_nits")]
    pub hdr_white_nits: f32,
    /// How large the world is drawn, under Temporal anti-aliasing (2026-12-23, Settings > Graphics > Image,
    /// renderer/render_scale.rs): a level id of data/lighting/render_scale.ron. "native" draws every pixel.
    #[serde(default = "default_render_scale")]
    pub render_scale: String,
    /// How the glass roof over the ship's rings is by day (2026-12-25, Settings > Graphics > Light and sky): the id of a row of
    /// `roofs` in data/ship/sunline.ron.
    #[serde(default = "default_ship_roof")]
    pub ship_roof: String,
    /// The look of the picture (2026-12-23, Settings > Graphics > Image, renderer/picture_look.rs): an id of
    /// data/lighting/picture_looks.ron, or "natural", and how much of it is laid on, 0 to 1.
    #[serde(default = "default_picture_look")]
    pub picture_look: String,
    #[serde(default = "default_picture_look_strength")]
    pub picture_look_strength: f32,
    /// What a camera blurs (2026-12-23, Settings > Graphics > Image, renderer/camera_blur.rs), both off until a person
    /// turns them on: when what is out of focus is blurred, and what motion is, by id.
    #[serde(default = "default_camera_blur")]
    pub depth_of_field: String,
    #[serde(default = "default_camera_blur")]
    pub motion_blur: String,
    /// How long the shutter stays open, 0 to 2: 1 is data/lighting/camera_blur.ron's.
    #[serde(default = "default_motion_blur_strength")]
    pub motion_blur_strength: f32,
    /// Pictures (2026-12-24, Settings > Graphics > Image, engine/pictures.rs): the folder they go to, empty for a
    /// HumanityOS folder in the person's Pictures, and whether the screenshot key leaves the game's interface out.
    #[serde(default)]
    pub picture_folder: String,
    #[serde(default)]
    pub picture_without_interface: bool,
    /// Leaves and grass in the light (2026-12-25, Settings > Graphics > Light and sky, renderer/leaves.rs): a level id of
    /// data/lighting/leaves.ron.
    #[serde(default = "default_leaf_light")]
    pub leaf_light: String,
    /// How finely the ship's big petals are drawn (2026-12-26, engine/big_leaves.rs): a level's id.
    #[serde(default = "default_outside_detail")]
    pub outside_detail: String,
    /// The sea near the eye (2026-12-23, Settings > Graphics > Light and sky, renderer/clear_water.rs): a level id
    /// of data/water/clear_water.ron.
    #[serde(default = "default_clear_water")]
    pub clear_water: String,
    /// Patch mesh builds per frame: how fast terrain streams in during a
    /// descent. Higher = faster refinement, a few ms more per frame while
    /// streaming.
    #[serde(default = "default_terrain_builds_per_frame")]
    pub terrain_builds_per_frame: f32,
    /// Chunked planetary LOD (2026-07-11): stream camera-following surface
    /// patches when a heightmap planet fills the screen, instead of the
    /// heavy uniform level 8-9 spheres. See terrain::planet_chunks.
    #[serde(default = "default_true")]
    pub planet_chunked: bool,
    /// Geomorph crossfades (v0.920): terrain LOD swaps dissolve over ~0.3 s
    /// instead of popping. Off = instant swaps.
    #[serde(default = "default_true")]
    pub terrain_lod_fade: bool,
    /// Analytic scattering atmosphere shells (v0.807). Off = the simple
    /// fresnel-tinted shell (the v0.763 look), kept as the fallback for
    /// GPUs that dislike the per-pixel scattering math.
    #[serde(default = "default_true")]
    pub planet_atmo_scatter: bool,
    /// Animated procedural cloud shells on planets that declare
    /// cloud_coverage (clouds increment 1). Off = no cloud deck at all.
    #[serde(default = "default_true")]
    pub planet_clouds: bool,
    /// Live Earth weather (v0.874): fetch NASA's real global cloud-cover
    /// map in the background and place the in-game cloud masses where real
    /// clouds are right now. Off = purely procedural coverage, no network.
    /// Default OFF since 2026-08-24 (operator): the MODIS map only owns FAR
    /// placement and hands off to the procedural field below ~120 km, which
    /// visibly REPLACED the deck mid-ascent; the procedural field is one
    /// coherent pattern at every altitude. Turn on to match real Earth.
    #[serde(default)]
    pub live_weather: bool,
    /// Lightning and thunder in storms (2026-12-23, engine/lightning.rs).
    #[serde(default = "default_true")]
    pub lightning: bool,
    /// Read websites inside HumanityOS (the readable web, 2026-09-16).
    /// Default OFF: a person who never turns this on never has the app
    /// fetch a web page. Independent of the privacy tier. On, Websites-page
    /// cards open in the in-app web view (one HTTPS GET for the page you
    /// chose, plus the images it declares; no cookies, no scripts).
    #[serde(default)]
    pub readable_web: bool,
    /// How calls and voice rooms connect (Settings > Privacy, 10p, 2026-10-22): "private" (the
    /// default: only the server's call relay is offered, nobody in a call sees this device's
    /// address), "direct" (this device's own addresses too) or "direct_public_stun" (and a public
    /// STUN server is asked as well). Kept as text so a mode an older app does not know reads as
    /// private (`CallConnection::from_id`) rather than failing the whole config; empty = private.
    #[serde(default)]
    pub call_connection: String,
    /// The public STUN server the third call mode asks, by its id in data/net/call_connection.json.
    /// Empty = the first listed.
    #[serde(default)]
    pub call_public_stun: String,
    /// This device's notification choices (Settings > Notifications, the chat's Mute menus; 2026-10-30,
    /// docs/design/notifications.md): desktop notices, what a notice shows, the sound, the mutes.
    /// Absent (a config from before them) = the safe defaults.
    #[serde(default)]
    pub notifications: crate::notifications::LocalSettings,
    /// The video file each in-world screen plays, keyed by the screen's
    /// placed instance id (`wall_screen_5`), chosen with the screen's Open
    /// button (2026-09-18). The data file's `video:` source is only the
    /// default; on boot a remembered file wins. A BTreeMap so the saved
    /// JSON is in a stable order.
    #[serde(default)]
    pub screen_media: std::collections::BTreeMap<String, std::path::PathBuf>,
    /// Where ffmpeg is, for converting a chosen video into the one format
    /// the player decodes (Settings > Media). Empty = find it automatically
    /// (PATH, then the well-known install spots in data/media/ingest.json).
    /// A file path or the folder holding the exe.
    #[serde(default)]
    pub ffmpeg_path: String,
    /// Cloud march resolution divisor (v0.1285): 1 = full, 2 = half,
    /// 4 = quarter. Was GuiState-only and reset to quarter every boot, so
    /// the operator's half-res play state and the rig's default differed by
    /// 4x in cloud cost. Persisted so play and rig agree.
    #[serde(default = "default_cloud_res_div")]
    pub cloud_res_div: u32,
    /// Track the orbital home station (in-world ring + label; Maps page
    /// toggle, v0.885/persisted v0.886).
    #[serde(default = "default_true")]
    pub track_station: bool,
    /// Maps opens where it was left rather than on you (Maps increment 1,
    /// 2026-10-21; off by default, so a config from before it opens on you).
    #[serde(default)]
    pub maps_open_where_left: bool,
    /// Talking characters: "written" or "conversational" (Settings > AI, embeddable-ai.md 10).
    #[serde(default = "default_ai_talk_mode")]
    pub ai_talk_mode: String,
    /// Which brain the characters use: "auto" or a choice id (Settings > AI).
    #[serde(default = "default_ai_brain")]
    pub ai_brain: String,
    /// The talk card's one-time AI offer was dismissed (5.2 item 4).
    #[serde(default)]
    pub ai_talk_offer_dismissed: bool,
    /// Settings > Updates, "Look for updates" (2026-11-27, src/updater.rs): look at start and once
    /// an hour (the default), or never by itself. Kept since the phone app began updating itself;
    /// before, it went back to looking at every start.
    #[serde(default)]
    pub update_channel: crate::updater::UpdateChannel,
    /// Settings > Updates on the phone, what to do with a new version (2026-11-28, src/updater.rs
    /// `InstallMode`): download it and install it by itself when the person leaves the app (the
    /// default, the operator's decision that day: "I feel like auto-update should be default on to
    /// protect users."; a config from before the setting gets it too), or ask first.
    #[serde(default)]
    pub update_install: crate::updater::InstallMode,
    /// Settings > Updates on the phone, "Also download on mobile data" (2026-11-28, src/updater.rs
    /// `on_mobile_data`): off by default, and in a config from before the setting, so an update
    /// downloads by itself only on Wi-Fi; each is the whole app again, about 170 MB. The operator that
    /// day: "for people with unlimited data they can have it auto-update on mobile data."
    #[serde(default)]
    pub update_mobile_data: bool,
    /// Settings > Updates, "Only while charging" (2026-11-29, src/updater/power.rs): a download or an
    /// install by itself waits for the charger. Off by default, and in a config from before the
    /// setting: updates reach people soon unless they choose to save battery.
    #[serde(default)]
    pub update_charging_only: bool,
    /// Settings > Updates, "How often" (2026-11-29, data/updater/check_every.json): the id of the
    /// choice, how often the app looks while it runs. The file's default (every hour) in a config
    /// from before the setting, and an id the file no longer lists falls back to it.
    #[serde(default = "default_update_check_every")]
    pub update_check_every: String,
    /// The phone has seen a release whose signed manifest lists the APK (2026-11-28, src/updater.rs
    /// `signed_seen`): after that, a release without such a record is suspect. False in a config from
    /// before the setting, and on a fresh install.
    #[serde(default)]
    pub update_signed_seen: bool,
    /// How the game's world comes after a small first download (2027-01-01, src/updater/world_files.rs
    /// `Choice`): "by_itself", "paused", or "any_line" (also on a connection paid by the amount).
    #[serde(default = "default_update_world_files")]
    pub update_world_files: String,
    /// The signed statements holding releases back that this app has read (2026-11-28, src/updater/hold.rs):
    /// kept so a later release list without the file un-holds nothing (only a newer signed statement
    /// lifts one). Empty in a config from before, and on a fresh install.
    #[serde(default)]
    pub update_holds: Vec<humanity_protocol::release_hold::ReleaseHold>,
    /// Planet close-range surface detail (v0.816): animated ocean waves +
    /// land micro-texture on imagery planets (Earth). Orbit view identical
    /// either way (anti-alias faded); applies live via the per-frame
    /// material flag. serde-defaulted true so old configs gain the effect.
    #[serde(default = "default_true")]
    pub planet_surface_detail: bool,
    /// Real waves (2026-12-23, engine/sea.rs): the sea a wind raises, in place of the simple one's few waves.
    #[serde(default)]
    pub real_waves: bool,
    /// Underwater clarity 0..1 (v0.1054): 0 = physical seawater extinction,
    /// 1 = the old unlimited visibility, kept on purpose for exploration.
    #[serde(default = "default_water_clarity_cfg")]
    pub water_clarity: f32,
    /// Precipitation density multiplier (v0.1060): scales spawn rate AND the
    /// emitter population cap.
    #[serde(default = "default_precip_density_cfg")]
    pub precip_density: f32,
    /// Weather fog/dust extinction multiplier (v0.1060).
    #[serde(default = "default_fog_density_cfg")]
    pub fog_density: f32,
    /// How much of every effect (fire, smoke, rain, magic) is drawn: a level's id
    /// (data/gui/effect_levels.json, renderer/effect_levels.rs). An id the file does not list draws as
    /// the design's level, Full.
    #[serde(default = "default_effects")]
    pub effects: String,
    /// How many people a town square holds: a level's id (data/crowd/town_day.ron, engine/town_life.rs).
    #[serde(default = "default_townspeople")]
    pub townspeople: String,
    /// Single hairs up close: a level's id (data/characters/hair.ron `single`, engine/single_hairs.rs).
    #[serde(default = "default_single_hairs")]
    pub single_hairs: String,
    /// How smooth bare skin is up close: times the points of data/characters/finer.ron, 0 to SKIN_SMOOTHNESS_MAX.
    #[serde(default = "default_skin_smoothness")]
    pub skin_smoothness: f32,
    /// The whole picture's look: a row of data/looks.ron, or empty for the picture as it is.
    #[serde(default)]
    pub look: String,
    /// A line round the thing the use key would work on.
    #[serde(default = "default_true")]
    pub outlines: bool,
    /// How close a machine must be before it shows its dot, its name and its card, in metres.
    #[serde(default)]
    pub label_reach: crate::gui::LabelReach,
    /// Far-tree canopy card sheet (v0.1022-v0.1027). Default OFF: the
    /// clump cards read as "black squares in a grid" at altitude (operator,
    /// twice) - proper far coverage arrives with the instancing/impostor
    /// arc. The code stays for A/B while that lands.
    #[serde(default)]
    pub far_tree_sheet: bool,
    /// Cloud quality (clouds increment 3): "low" = the increment-1 painted
    /// deck, "medium" = the increment-2 10-sample field march, "high" = the
    /// volumetric 3D-noise system (default). Unknown values fall to high at
    /// use time (renderer::clouds::quality_param).
    #[serde(default = "default_cloud_quality")]
    pub cloud_quality: String,
    /// Everything at its best (2026-12-23, gui/graphics_presets.rs): the graphics choice that is worked
    /// out again at every start, never saved as values. The fields here stay the person's own, and the
    /// ones named in `graphics_held` are the ones used.
    #[serde(default)]
    pub graphics_best: bool,
    #[serde(default)]
    pub graphics_held: Vec<String>,
    /// The person's own mix of graphics settings, put by while one of the ready-made choices is on
    /// (2027-01-01, gui/graphics_presets.rs `choose`).
    #[serde(default)]
    pub graphics_own: serde_json::Map<String, serde_json::Value>,
    /// Download new packs as they come (2026-12-23, src/gui/new_packs.rs), and what the person removed, which
    /// stays away until they download it themselves.
    #[serde(default)]
    pub new_packs: bool,
    #[serde(default)]
    pub new_packs_left_out: Vec<String>,
    /// What the choice laid over them, in a snapshot of a running program: taken out before it is saved.
    #[serde(skip)]
    pub best_laid: crate::gui::graphics_presets::Kept,
    /// The gameplay settings' levels (2026-11-11; src/gui/gameplay_levels.rs reads
    /// data/gameplay/levels.json): setting id to level id, for hostile wildlife, body heat, illness
    /// and injury, farm animals, carrying weight, the walking pace, animation, death and the mining
    /// drone. A setting missing here, or a level the file no longer lists, plays at the file's
    /// default (the softened one). Each was a true/false field before (`body_heat_realistic` and
    /// its kin); a config.json from then reads as the defaults: no backwards compatibility before
    /// v1.0. Held in GuiState as `settings.gameplay`.
    #[serde(default)]
    pub gameplay: std::collections::BTreeMap<String, String>,
    /// Survival-needs speed: scales hunger/thirst/energy decay (1.0 = normal,
    /// 0 = paused). Settings > Gameplay slider (v0.791).
    #[serde(default = "default_vitals_drain")]
    pub vitals_drain: f32,
    /// Show my body in first person (2026-11-10, character animation rung 2b): your own body drawn
    /// for the first-person eye, head and neck folded away (true, the default: the operator's
    /// question 4 of 2026-11-08, "yes, with a Settings switch"), or the old view with no body. An old
    /// settings file reads as shown. Held in GuiState as `settings.fp_body`.
    #[serde(default = "default_true")]
    pub fp_body: bool,
    /// Reduce motion (2026-11-10, rung 2b): the first-person eye stays where the walk puts it rather
    /// than riding the drawn head (a comfort option apart from the animation mode). Off by default.
    /// Held in GuiState as `settings.reduce_motion`.
    #[serde(default)]
    pub reduce_motion: bool,
    /// Soften flashes (2026-12-25): the bright flashes of effects and lightning swell gently instead, for
    /// anyone they trouble. Off by default. Held in GuiState as `settings.soft_flashes`.
    #[serde(default)]
    pub soft_flashes: bool,
    /// The line on the floor to where a task sends you (engine/quest_hooks.rs). On by default. Held in GuiState as `settings.quest_way`.
    #[serde(default = "default_true")]
    pub quest_way: bool,
    /// Press once instead of holding (2026-12-23): one press starts any control you would hold down, and
    /// another stops it. Off by default. Held in GuiState as `settings.press_once`.
    #[serde(default)]
    pub press_once: bool,
    /// Knocks at the door of my home are heard (2026-12-25, the Household card). On by default. Held in GuiState as
    /// `settings.hear_knocks`.
    #[serde(default = "default_true")]
    pub hear_knocks: bool,
    /// Camera shake (2026-12-23): how much of a hit's movement of the picture is drawn, 0 to 1
    /// (engine/hit_feel.rs). An old settings file reads as all of it. Held in GuiState as
    /// `settings.camera_shake`.
    #[serde(default = "default_camera_shake")]
    pub camera_shake: f32,
    /// Crouch (2026-11-09): false is Hold (the crouch key held), true is Toggle (pressed once to
    /// crouch, again to stand), so someone who cannot hold a key can crouch. Hold by default; an old
    /// settings file reads as Hold. Held in GuiState as `settings.crouch_toggle`.
    #[serde(default)]
    pub crouch_toggle: bool,
    /// Pipe markings (2026-10-04, engine::pipe_markers): false is Simplified (one band of the
    /// content's main colour per marker), true is Full (the scheme's whole marker: main,
    /// additional, main for ISO 14726). Simplified by default, the house rule for deep systems.
    /// Held in GuiState as `settings.pipe_marking_full`.
    #[serde(default)]
    pub pipe_marking_full: bool,
    /// Play mode (task #50): Normal | Creative | Dev -- the ladder every
    /// cheat/scope gate hangs off (see the `PlayMode` docs above). Absent =>
    /// Normal via `#[serde(default)]` (the default since 2026-10-04; it was
    /// Dev before). Applied live: the gates read it per frame.
    #[serde(default)]
    pub play_mode: PlayMode,
    /// The row of effects along the first street (engine/effects_row.rs), in Dev mode only: the Dev page's
    /// switch. Rigs start with it off (scripts/lib/rig-gameplay.js), so it is in no other check's picture.
    #[serde(default = "default_true")]
    pub effects_row: bool,
    /// Survival bars on the HUD (2026-09-25): Always | WhenLow | Off.
    #[serde(default)]
    pub hud_vitals: HudVitals,

    // ── v0.488: native voice input prefs ────────────────────────────────
    // The mic device + speaker device the user picked (empty => system
    // default), the input gain, the noise filter, the transmit mode, the
    // push key, and the voice-activation threshold. All persisted so the
    // user does not re-pick every launch. Defaults are safe for a fresh
    // install: system devices, unity gain, light clean-up, open mic.
    #[serde(default)]
    pub voice_input_device: String,
    #[serde(default)]
    pub voice_output_device: String,
    #[serde(default = "default_voice_gain")]
    pub voice_gain: f32,
    #[serde(default)]
    pub voice_filter_mode: VoiceFilterMode,
    /// Echo cancelling for calls (2026-12-02, sonora's AEC3, no AI): on by default, so the people
    /// you talk to do not hear themselves through your speakers and microphone.
    #[serde(default = "default_true")]
    pub voice_echo_cancel: bool,
    #[serde(default)]
    pub voice_transmit_mode: VoiceTransmitMode,
    /// Voice-activation RMS threshold (0.0..=1.0) for the voice-activated mode.
    #[serde(default = "default_voice_vad_threshold")]
    pub voice_vad_threshold: f32,

    // Key bindings, the push-to-talk key among them, are NOT here (2026-12-08): they live in the
    // person's own keybinds.toml beside this file, which Settings > Controls writes and Notepad can
    // edit (src/config/keybinds_file.rs). A config.json from before still loads; its old
    // "keybind_overrides" and "voice_ptt_key" are not read (no compatibility before v1.0).

    /// Chat timestamp display format (operator-configurable). One of
    /// TimestampFormat::as_str() — "hour_min" (default) … "full". Empty/unknown
    /// → hour_min. Applied app-wide via chat::set_timestamp_format on load.
    #[serde(default)]
    pub timestamp_format: String,

    /// The time zone times are shown in: "local" (this computer's time, the default; empty or
    /// unknown reads as it) or "utc". Applied app-wide via chat::set_timestamp_zone on load.
    #[serde(default)]
    pub timestamp_zone: String,

    /// Legacy plaintext private key (kept only for migration, removed after encryption).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub private_key_hex: String,

    /// AES-256-GCM encrypted Ed25519 private key: base64(iv_12 + ciphertext + tag_16).
    // THE IDENTITY LIVES IN identity.json (config/identity_file.rs, 2026-12-01): read here only for
    // the one-time move out of an old config.json; never written by a settings save.
    #[serde(default, skip_serializing)]
    pub encrypted_private_key: String,
    /// PBKDF2 salt: base64(random 16 bytes).
    #[serde(default, skip_serializing)]
    pub key_salt: String,
    /// PBKDF2 iteration count this vault was encrypted with. Defaults to
    /// `PBKDF2_ITERATIONS_LEGACY` (100_000) for pre-v0.277.0 configs that
    /// don't have the field. New encryptions write `PBKDF2_ITERATIONS_NEW`
    /// (600_000). The unlock path re-encrypts silently when it sees a value
    /// below `PBKDF2_ITERATIONS_NEW`, so the migration is one-time and
    /// transparent.
    #[serde(default = "default_legacy_iterations", skip_serializing)]
    pub key_iterations: u32,

    // ── v0.278.0: auto-unlock ───────────────────────────────────────────
    // Three opt-in unlock modes coexist alongside the passphrase vault:
    //   AlwaysPrompt  — original behavior (default for pre-v0.278 configs)
    //   Keychain      — OS keychain stores raw seed; silent startup
    //   KeychainPin   — keychain stores device key; PIN-encrypted seed
    //                   blob lives in `pin_encrypted_seed` / `pin_salt`
    //
    // The passphrase-encrypted vault (`encrypted_private_key` + `key_salt`)
    // is ALWAYS still present as the recovery path — auto-unlock modes
    // add an alternate unlock; they never replace the passphrase. Losing
    // the keychain entry falls back to the passphrase prompt without data
    // loss.

    /// How the seed should be unlocked at app launch. See `auto_unlock.rs`.
    /// `serde(default)` → `AlwaysPrompt` for pre-v0.278 configs.
    #[cfg(feature = "native")]
    #[serde(default, skip_serializing)]
    pub auto_unlock_mode: humanity_core::auto_unlock::AutoUnlockMode,

    /// PIN-encrypted seed blob (KeychainPin mode only). Encrypted with
    /// AES-256-GCM using a key derived from `PIN ‖ device_key` via
    /// PBKDF2-SHA256 (`PIN_PBKDF2_ITERS`). The `device_key` lives in the
    /// OS keychain — this blob without it is useless. Empty when not set.
    #[serde(default, skip_serializing)]
    pub pin_encrypted_seed: String,
    /// PBKDF2 salt for the PIN-encrypted seed (base64). Empty when unset.
    #[serde(default, skip_serializing)]
    pub pin_salt: String,
    /// The newest kept identity copy the start screen's Start fresh hid, ms since 1970 (a setting:
    /// gui/widgets/identity_restore.rs).
    #[serde(default)]
    pub identity_restore_dismissed_ms: u64,
    /// How long the base service keeps the identity unlocked once it is unlocked, in minutes; 0, the
    /// default, keeps it unlocked until the person signs out of the computer or restarts it
    /// (docs/design/base-service.md, rung 1 piece 1c; the operator's answer 4: "Default until
    /// sign-out"). Settings, Account; read by the base service (src/base/unlock.rs).
    #[serde(default)]
    pub lock_after_minutes: u32,

    // Full-PQ: no DM keypair is persisted. Dilithium3 (identity) and
    // Kyber768 (DM) both re-derive deterministically from the BIP39 seed
    // (`encrypted_private_key`). The legacy plaintext ECDH fields were
    // removed; old configs that still carry them are ignored by serde.

    // Chat panel collapse state
    #[serde(default = "default_true")]
    pub chat_connection_collapsed: bool,
    #[serde(default)]
    pub chat_dm_collapsed: bool,
    #[serde(default)]
    pub chat_groups_collapsed: bool,
    #[serde(default)]
    pub chat_servers_collapsed: bool,
    #[serde(default)]
    pub chat_connected_server_collapsed: bool,
    #[serde(default)]
    pub chat_friends_collapsed: bool,
    #[serde(default)]
    pub chat_members_collapsed: bool,
    /// The Library rail's order (2026-10-10, operator: "it's hard to search through while
    /// not alphabetical"). false = A to Z, the default; true = Suggested, the catalog's own
    /// reading order (the learning path). Set by the two chips at the top of the rail
    /// (src/gui/pages/library.rs); the web Library keeps the same choice in localStorage
    /// `hos_library_order`.
    #[serde(default)]
    pub library_suggested_order: bool,

    // In-world chat panel (unified-chat increment 1c): the passive
    // bottom-left feed toggle + the interactive panel's message-list height.
    // Both are set from the panel's Options tab (GUI-first configurability).
    #[serde(default = "default_true")]
    pub hud_chat_feed_visible: bool,
    #[serde(default = "default_ingame_chat_panel_height")]
    pub ingame_chat_panel_height: f32,

    // Chat panel resize/lock state
    #[serde(default)]
    pub chat_left_panel_locked: bool,
    #[serde(default)]
    pub chat_right_panel_locked: bool,
    #[serde(default = "default_panel_width")]
    pub chat_left_panel_width: f32,
    #[serde(default = "default_panel_width")]
    pub chat_right_panel_width: f32,

    /// Addresses for tips (admin-configurable), shown on the Donate page when the connected server
    /// publishes none. Two single-address fields, Solana and Bitcoin, stood beside this list until
    /// 2026-12-15; the list holds any network, so they went (CLAUDE.md's no-compatibility rule). A
    /// config.json that still carries them loads: serde skips fields AppConfig does not name.
    #[serde(default)]
    pub donate_addresses: Vec<DonateAddressConfig>,

    /// Which page to show after startup (v0.220.0), Settings > Account > Boot page: the page's
    /// id (`gui::dispatch::page_id`: "title", "chat", "tasks" ...), readable and editable in a
    /// text editor. "title", the title screen, by default (operator 2026-12-11, "Yes, open
    /// Title"); any page but the world may be written here by hand, and an id no page has opens
    /// the title screen with a warning in the log.
    #[serde(default = "default_boot_page")]
    pub default_page: String,
    /// The WHO of the last pairing you entered: the save name the character
    /// lives in ("" = a brand new character). Play replays this together with
    /// `last_world`. Kept under its original key so existing configs keep
    /// their value. See docs/design/play-characters.md.
    #[serde(default)]
    pub default_character: String,
    /// The WHERE of the last pairing you entered, encoded "home:<save name>"
    /// or "server:<id>" ("home:" alone = a fresh homestead). Empty means no
    /// pairing recorded yet, so Play opens the picker. serde-defaulted, so
    /// configs written before the WHO/WHERE restructure still load.
    #[serde(default)]
    pub last_world: String,
    /// What you wear and hold, kept under names, to be put on again with one press (Avatar, Equipment).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub saved_sets: Vec<humanity_systems::saved_sets::SavedSet>,
}

fn default_water_clarity_cfg() -> f32 { 0.35 }
fn default_precip_density_cfg() -> f32 { 1.0 }
fn default_fog_density_cfg() -> f32 { 1.0 }
fn default_server_url() -> String { crate::gui::OFFICIAL_SERVER.to_string() }
fn default_boot_page() -> String { "title".to_string() }

/// The page a saved Boot page id names (`AppConfig::default_page`): any page but the world, and the
/// title screen for an id no page has, warned, so a typo in config.json does not pass unnoticed.
#[cfg(feature = "native")]
fn boot_page(id: &str) -> crate::gui::GuiPage {
    use crate::gui::GuiPage;
    match crate::gui::dispatch::page_from_id(id) {
        Some(page) if page != GuiPage::None => page,
        _ => {
            log::warn!("config: unknown default_page {id:?}, opening the title screen");
            GuiPage::Title
        }
    }
}

/// THE BOOT PAGE READS BACK, AND A WRONG ONE OPENS THE TITLE SCREEN (2026-12-11): a new config says
/// "title"; every choice in Settings saves as its id and reads back as itself; the world and an id
/// no page has open the title screen. Seen red with the old default, "onboarding", which no page has.
#[cfg(all(test, feature = "native"))]
mod boot_page_tests {
    use super::{boot_page, default_boot_page};
    use crate::gui::{dispatch, GuiPage};

    #[test]
    fn the_boot_page_reads_back_and_opens_the_title_screen_by_default() {
        assert_eq!(dispatch::page_from_id(&default_boot_page()), Some(GuiPage::Title), "a new config opens the title screen");
        for b in crate::gui::navigation::menu().boot_pages() {
            assert_eq!(boot_page(dispatch::page_id(b.page)), b.page, "{}: saved as {:?}, read back as itself", b.id, dispatch::page_id(b.page));
        }
        assert_eq!(boot_page("none"), GuiPage::Title, "the world is never a boot page");
        assert_eq!(boot_page("no-such-page"), GuiPage::Title, "an unknown id opens the title screen");
        assert_eq!(boot_page("chat"), GuiPage::Chat, "a saved Chat stays Chat");
    }
}

/// Serializable entry for one address for tips, for config persistence.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DonateAddressConfig {
    pub network: String,
    #[serde(default)]
    pub addr_type: String,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub label: String,
}

fn default_legacy_iterations() -> u32 { PBKDF2_ITERATIONS_LEGACY }
fn default_fov() -> f32 { 90.0 }
// 0.25 with the camera's `dx * sensitivity * 0.01` formula is a calm, precise default;
// the old 3.0 was ~12x too fast (it made every new player's view whip around).
fn default_mouse_sensitivity() -> f32 { 0.25 }
fn default_camera_shake() -> f32 { 1.0 }
fn default_master_volume() -> f32 { 0.8 }
/// A third (the operator, 2026-11-23): a new person cannot reach the Music page until sign-up and the
/// tour are done, so the music must not start loud.
fn default_music_volume() -> f32 { 0.33 }
fn default_sfx_volume() -> f32 { 0.7 }
fn default_ui_volume() -> f32 { 1.0 }
fn default_sky_orbit_mode() -> String { "planets".to_string() }
fn default_sky_milkyway_intensity() -> f32 { 1.0 }
fn default_sky_stars_in_light() -> f32 { 0.25 }
fn default_sky_glow_tier() -> String { "standard".to_string() }
fn default_star_catalog_tier() -> String { "auto".to_string() }
fn default_world_prep() -> String { "on_play".to_string() }
fn default_true() -> bool { true }
fn default_ai_talk_mode() -> String { "conversational".into() }
fn default_ai_brain() -> String { "auto".into() }
/// The aim assist's cone for a config written before it existed: the data file's default.
fn default_screen_aim_cone_deg() -> f32 {
    crate::gui::screen_tuning::tuning().aim.cone_deg_default
}
fn default_video_start() -> String { "last".to_string() }
fn default_full_volume() -> f32 { 1.0 }
fn default_dm_preview_lines() -> u8 { crate::gui::pages::chat::dm_rows::DEFAULT_LINES }
fn default_language() -> String { "en".to_string() }
// Settings that were reachable in the UI but never persisted until v0.1066.
// Defaults MUST match the `Settings::default()` values in src/gui/mod.rs, so
// an existing install sees no behaviour change on upgrade.
fn default_font_size() -> f32 { crate::gui::font_size::DEFAULT_PERCENT }
fn default_render_distance() -> f32 { 500.0 }
fn default_water_detail_depth() -> f32 { 20.0 }
fn default_fps_foreground() -> u32 { 120 }
fn default_fps_background() -> u32 { 30 }
fn default_cloud_quality() -> String { "high".to_string() }
/// A setting that names a level of a list file, as it was saved. An id its list does not hold draws as the
/// default level and stays the person's choice (BUG-725): the list may not have been read, or a newer
/// version may have saved it. Replaced here, the default was saved over a choice of 2K clothes on
/// 2026-12-23, because one start could not find the list. Nothing saved is the default.
fn kept_level(what: &str, saved: &str, listed: bool, default: fn() -> String) -> String {
    if saved.is_empty() {
        return default();
    }
    if !listed {
        log::warn!("config: {what} {saved:?} is not in the list of levels this run has: {} is used, and the choice is kept", default());
    }
    saved.to_string()
}

fn default_bounced_light_detail() -> String { crate::renderer::bounced_light_detail::DEFAULT_DETAIL.to_string() }
fn default_local_shadows() -> String { crate::renderer::local_shadows::DEFAULT_LEVEL.to_string() }
fn default_surface_reflections() -> String { crate::renderer::reflect::DEFAULT_LEVEL.to_string() }
fn default_lit_air() -> String { crate::renderer::lit_air::DEFAULT_LEVEL.to_string() }
fn default_surface_marks() -> String { crate::renderer::surface_marks::DEFAULT_LEVEL.to_string() }
fn default_mirror_reflections() -> String { crate::renderer::mirror::DEFAULT_LEVEL.to_string() }
fn default_anti_aliasing() -> String { crate::renderer::taa::DEFAULT_MODE.to_string() }
fn default_sharpening() -> f32 { crate::renderer::taa::DEFAULT_SHARPENING }
fn default_bloom_strength() -> f32 { crate::renderer::bloom::DEFAULT_STRENGTH }
fn default_furniture_detail() -> String { crate::gui::furniture_detail::DEFAULT_LEVEL.to_string() }
fn default_garment_textures() -> String { crate::gui::garment_textures::DEFAULT_LEVEL.to_string() }
fn default_vitals_drain() -> f32 { 1.0 }
fn default_planet_lod_px() -> f32 { 10.0 }
fn default_planet_max_subdiv() -> f32 { 6.0 }
fn default_terrain_split_px() -> f32 { 4.0 }
fn default_terrain_patch_budget() -> f32 { 3072.0 }
fn default_terrain_detail_distance() -> f32 { 1.5 }
fn default_godray_intensity() -> f32 { 0.55 }
/// 1.0 = a full shadow receives NO direct sun and is lit by the sky-irradiance
/// term alone, which is what a real shadow is. Was hardcoded at 0.6 until
/// v0.1104, which left 40% of full sunlight - in the sun's own warm colour -
/// inside every shadow, and no way to change it.
fn default_shadow_strength() -> f32 { 1.0 }
fn default_sun_aperture_mm() -> f32 { crate::renderer::sun_disc::DEFAULT_APERTURE_MM }
fn default_time_speed() -> f32 { humanity_systems::time::DEFAULT_TIME_SPEED }
fn default_hours_per_day() -> u32 { humanity_systems::time::DEFAULT_HOURS_PER_DAY }
fn default_days_per_year() -> u32 { humanity_systems::time::DEFAULT_DAYS_PER_YEAR }
fn default_update_check_every() -> String { crate::updater::choices::check_every().default.clone() }
fn default_update_world_files() -> String { "by_itself".to_string() }
fn default_garden_update_s() -> f32 { humanity_systems::farming::clock::DEFAULT_INTERVAL_S as f32 }
// ── Vegetation LOD ceilings (v0.1109) ──────────────────────────────────────
// The OUTER limit of each vegetation-LOD control, in ONE place, because the
// same number has to be known by three files: the Settings number box (so it
// will accept the value), `apply_to_state` (so a saved value survives a
// restart), and the engine's own clamp at the point of use. Before this they
// were three unrelated literals and they had already drifted: the Settings
// slider stopped at 300 m while both clamps allowed 400 m, so the top 100 m
// of the tree-model range was unreachable from the UI.
//
// These are CEILINGS, not recommendations. Everything above the slider band is
// deliberately reachable only by typing, and the Settings page prints what each
// one costs. Operator, 2026-08-03: "then I wouldn't have to ask you to increase
// the ceiling."
/// Ceiling for `tree_model_distance`. 2 km is far past playable (the draw
/// budget runs out first) and is here so the budget, not the UI, is the thing
/// the operator measures.
pub const TREE_MODEL_MAX_M: f32 = 2000.0;
/// Ceiling for `ship_detail`: three times data/ship/drums.ron's distances, where the homes stand on
/// the whole of a ring's floor you can see from one place on it.
pub const SHIP_DETAIL_MAX: f32 = 3.0;
/// Ceiling for `skin_smoothness`: past three times data/characters/finer.ron's points nobody has room for more.
pub const SKIN_SMOOTHNESS_MAX: f32 = 3.0;
/// Ceiling for `veg_tree_card_m`. Cards only exist on terrain patches built at
/// the 215 m detail level (terrain::planet_chunks::TREE_MIN_DEPTH), so pushing
/// this past where that level reaches does nothing on its own; the Settings
/// help text says so and names the two terrain sliders that move it.
pub const TREE_CARD_MAX_M: f32 = 8000.0;
/// Shipped near-field 3D tree draw budget (the pre-v0.1109 constant).
pub const NEAR_TREE_BUDGET_DEFAULT: f32 = 256.0;
/// Ceiling for `near_tree_budget`. Each model is 120-190k triangles, so this
/// is a triangle budget in disguise; 8192 exists to let the operator find the
/// knee, not because it will run.
pub const NEAR_TREE_BUDGET_MAX: f32 = 8192.0;
/// Ceiling for `grass_far_m`. The CPU harvest runs inline on the frame thread
/// and its cell walk grows with the square of this, so the useful experiment
/// range ends long before 250 m; the Settings page prints the estimate.
pub const GRASS_FAR_MAX_M: f32 = 250.0;
/// Shipped grass harvest instance cap (the pre-v0.1109 constant).
pub const GRASS_HARVEST_CAP_DEFAULT: f32 = 200_000.0;
/// Ceiling for `grass_harvest_cap`. At 90 triangles per tiller this is 180M
/// triangles; it is a ceiling on the ceiling, nothing more.
pub const GRASS_HARVEST_CAP_MAX: f32 = 2_000_000.0;

fn default_tree_model_distance() -> f32 { 120.0 }
fn default_ship_detail() -> f32 { 1.0 }
fn default_near_tree_budget() -> f32 { NEAR_TREE_BUDGET_DEFAULT }
/// The shipped ramp end, so the default is the shipped picture exactly.
fn default_grass_far_m() -> f32 { humanity_terrain::grass::GRASS_FAR_M }
fn default_grass_harvest_cap() -> f32 { GRASS_HARVEST_CAP_DEFAULT }
fn default_tree_density() -> f32 { 0.6 }
/// 1.0 = a real turf (LAI ~3.3). This is COVERAGE, not quality.
fn default_grass_density() -> f32 { 1.0 }
/// 0.6 = the shipped tiller mesh, 9 blades x 3 segments.
fn default_grass_detail() -> f32 { 0.6 }
fn default_plant_glow() -> f32 { 1.0 }
/// The most the glow of plants can be turned up.
pub const PLANT_GLOW_MAX: f32 = 2.0;
fn default_effects() -> String { crate::renderer::effect_levels::DEFAULT_LEVEL.to_string() }
fn default_single_hairs() -> String { humanity_core::hair_recipe::DEFAULT_SINGLE.to_string() }
fn default_skin_smoothness() -> f32 { 1.0 }
fn default_townspeople() -> String { humanity_ship::town_life::DEFAULT_LEVEL.to_string() }
fn default_veg_tree_card_m() -> f32 { 1500.0 }
fn default_aerial_strength() -> f32 { 1.0 }
fn default_near_shade() -> String { crate::renderer::near_shade::DEFAULT_LEVEL.to_string() }
fn default_surface_relief() -> String { crate::renderer::surface_relief::DEFAULT_LEVEL.to_string() }
fn default_hdr_peak_nits() -> f32 { crate::renderer::scene_target::hdr_display::limits().unknown_peak }
fn default_hdr_white_nits() -> f32 { crate::renderer::scene_target::hdr_display::limits().unknown_white }
fn default_render_scale() -> String { crate::renderer::taa::render_scale::NATIVE.to_string() }
fn default_ship_roof() -> String { humanity_ship::sunline::CLEAR_ROOF.to_string() }
fn default_picture_look() -> String { crate::renderer::picture_look::NATURAL.to_string() }
fn default_picture_look_strength() -> f32 { crate::renderer::picture_look::DEFAULT_STRENGTH }
fn default_camera_blur() -> String { crate::renderer::camera_blur::DEFAULT_CHOICE.to_string() }
fn default_motion_blur_strength() -> f32 { crate::renderer::camera_blur::DEFAULT_STRENGTH }
fn default_outside_detail() -> String { crate::renderer::big_leaves::OUTSIDE_LEVEL.to_string() }
fn default_leaf_light() -> String { crate::renderer::leaves::DEFAULT_LEVEL.to_string() }
fn default_clear_water() -> String { crate::renderer::clear_water::DEFAULT_LEVEL.to_string() }
fn default_terrain_builds_per_frame() -> f32 { 64.0 }
fn default_panel_width() -> f32 { 220.0 }
// In-world chat panel message-list height (unified-chat increment 1c).
// Matches the v0.772 hardcoded ScrollArea max_height so existing installs
// see no visual change until they move the Options-tab slider.
fn default_ingame_chat_panel_height() -> f32 { 160.0 }
// v0.488 voice input prefs: unity gain and a modest activation floor (the push key is a key
// binding, data/keybinds.toml's push_to_talk, since 2026-12-08).
fn default_cloud_res_div() -> u32 {
    4
}

fn default_voice_gain() -> f32 { 1.0 }
fn default_voice_vad_threshold() -> f32 { 0.05 }

// The vault key's derivation (`pbkdf2_sha256`) is the protocol's, `relay::core::kdf`, since the
// crate split's rung 0: the protected setup's PIN verifier (net/protected.rs) shares it, and the
// app's network side may not reach up into the GUI's settings for a key derivation.

/// Encrypt a private key with AES-256-GCM using a passphrase.
///
/// Always uses `PBKDF2_ITERATIONS_NEW` (600_000) — the bumped iteration
/// count rolled out in v0.277.0 to match the web client. Returns the
/// iteration count alongside the ciphertext+salt so the caller can stash
/// it in `AppConfig.key_iterations` (we don't infer it from the file:
/// makes vault metadata self-describing for any future bump).
///
/// Returns `(encrypted_base64, salt_base64, iterations)`.
#[cfg(feature = "native")]
pub fn encrypt_private_key(key_bytes: &[u8], passphrase: &str) -> Result<(String, String, u32), String> {
    use aes_gcm::{Aes256Gcm, KeyInit, aead::Aead};
    use base64::Engine;
    use base64::engine::general_purpose::STANDARD as B64;

    // Generate random 16-byte salt
    let mut salt = [0u8; 16];
    getrandom::fill(&mut salt).map_err(|e| format!("RNG failed: {}", e))?;

    // Derive 32-byte AES key via PBKDF2-SHA256
    let derived_key = humanity_protocol::kdf::pbkdf2_sha256(passphrase.as_bytes(), &salt, PBKDF2_ITERATIONS_NEW);

    // Generate random 12-byte IV
    let mut iv = [0u8; 12];
    getrandom::fill(&mut iv).map_err(|e| format!("RNG failed: {}", e))?;

    // AES-256-GCM encrypt
    let cipher = Aes256Gcm::new((&derived_key).into());
    let ciphertext = cipher.encrypt((&iv).into(), key_bytes)
        .map_err(|e| format!("Encryption failed: {}", e))?;

    // Combine: iv (12) + ciphertext_with_tag
    let mut combined = Vec::with_capacity(12 + ciphertext.len());
    combined.extend_from_slice(&iv);
    combined.extend_from_slice(&ciphertext);

    Ok((B64.encode(&combined), B64.encode(&salt), PBKDF2_ITERATIONS_NEW))
}

/// Decrypt a private key from its encrypted form using the iteration count
/// stored in the vault. Caller passes `AppConfig.key_iterations` directly so
/// a future bump only needs to change `PBKDF2_ITERATIONS_NEW`, not chase
/// hardcoded counts at every call site.
///
/// A wrong passphrase, a corrupted blob, OR a mismatched iteration count all
/// surface as the same "wrong passphrase" message — AES-GCM auth failure is
/// the only signal the decrypt path returns, and it's deliberately ambiguous
/// to avoid leaking which input was bad.
#[cfg(feature = "native")]
pub fn decrypt_private_key(encrypted: &str, salt: &str, passphrase: &str, iterations: u32) -> Result<Vec<u8>, String> {
    use aes_gcm::{Aes256Gcm, KeyInit, aead::{Aead, Nonce}};
    use base64::Engine;
    use base64::engine::general_purpose::STANDARD as B64;

    let combined = B64.decode(encrypted)
        .map_err(|e| format!("Base64 decode failed: {}", e))?;

    if combined.len() < 12 + 16 {
        return Err("Encrypted data too short".to_string());
    }

    let (iv, ciphertext) = combined.split_at(12);

    // Derive key from passphrase + salt
    let salt_bytes = B64.decode(salt)
        .map_err(|e| format!("Salt decode failed: {}", e))?;

    // Defensive: a corrupt config with iterations == 0 would silently
    // produce a deterministic-but-useless key. Treat anything below the
    // legacy floor as the legacy floor — keeps the migration path open
    // for vaults written by absurdly-old or fuzzed binaries.
    let iters = iterations.max(PBKDF2_ITERATIONS_LEGACY);

    let derived_key = humanity_protocol::kdf::pbkdf2_sha256(passphrase.as_bytes(), &salt_bytes, iters);

    // AES-256-GCM decrypt
    let cipher = Aes256Gcm::new((&derived_key).into());
    let nonce = Nonce::<Aes256Gcm>::try_from(iv).map_err(|_| "Encrypted data too short".to_string())?;
    let plaintext = cipher.decrypt(&nonce, ciphertext)
        .map_err(|_| humanity_core::i18n::t("passphrase.decrypt_failed").to_string())?;

    if plaintext.len() != 32 {
        return Err(format!("Expected 32-byte key, got {}", plaintext.len()));
    }

    Ok(plaintext)
}

/// A fresh copy whose person has not said yet where their files go (the box in the first window,
/// gui/pages/title_begin.rs) writes no settings: a file in the user folder would settle it for them. Joining,
/// or looking round without an account, settles it and saves everything there is.
fn files_have_no_place() -> bool {
    humanity_core::storage::mode() == humanity_core::storage::StorageMode::Undecided
}

impl AppConfig {
    pub fn config_path() -> std::path::PathBuf {
        // Explicit override: HUMANITY_DATA_DIR=<dir> puts config.json and
        // identity.json (the encrypted identity, config/identity_file.rs) in that dir instead of the OS default.
        // Lets you run a SECOND native instance with its own identity on the
        // same machine — e.g. for local native↔native P2P testing:
        //   HUMANITY_DATA_DIR=%TEMP%\hum2 v0.317.x_HumanityOS.exe
        // (also handy for portable / multi-profile setups).
        // The folder's one rule (a test build's stand-in and a portable exe's own folder too) is the core's,
        // which the small program that starts first reads as well. Every store deriving its folder from this
        // path follows.
        let dir = humanity_core::storage::settings_dir();
        let _ = std::fs::create_dir_all(&dir);
        dir.join("config.json")
    }

    /// Where config.json is when the install is NOT portable: what [`Self::config_path`] answers
    /// outside portable mode, and where Settings > Data's switch back to per-user storage carries
    /// the person's files to while the app is still portable (BUG-480, `storage::migrate_to_per_user`).
    pub fn per_user_config_path() -> std::path::PathBuf {
        let dir = humanity_core::storage::per_user_settings_dir();
        let _ = std::fs::create_dir_all(&dir);
        dir.join("config.json")
    }

    pub fn load() -> Self {
        Self::load_from(&Self::config_path()).unwrap_or_default()
    }

    /// The config at `path` with the identity laid in from identity.json beside it (or moved
    /// there once from an old config.json: config/identity_file.rs). None when neither file is
    /// there (a fresh install). A config.json that is missing while identity.json is there loads
    /// as the defaults WITH the identity: deleting config.json to reset the settings must never
    /// lose an identity.
    pub fn load_from(path: &std::path::Path) -> Option<Self> {
        let mut cfg = match std::fs::read_to_string(path) {
            Ok(json) => {
                log::info!("Loaded config from {}", path.display());
                Self::parse_file_text(&json)
            }
            Err(_) if identity_file::path_beside(path).exists() => {
                log::info!("No config file at {}, but an identity beside it: the default settings with that identity", path.display());
                Self::default()
            }
            Err(_) => return None,
        };
        identity_file::lay_over(&mut cfg, path);
        Some(cfg)
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        // The real field defaults live in the serde attributes (default_true,
        // default_fov, ...), and those only run during DESERIALIZATION. The
        // old `#[derive(Default)]` ignored them, so a fresh install (no
        // config.json) booted with every bool false and every float zero:
        // planet_detail off, vsync off, fov 0, silent audio. Parsing an empty
        // object routes "fresh install" through the exact same defaults as
        // "field missing from an old config.json".
        let mut c: Self = serde_json::from_str("{}")
            .expect("AppConfig: every field must carry a serde default (see Default impl)");
        // One deliberate divergence: the serde default for concept_tour_seen
        // is TRUE so long-time users whose config predates the field are not
        // force-routed back through the tour. A genuinely fresh install
        // SHOULD see the tour once, so the no-config path flips it back.
        c.concept_tour_seen = false;
        c
    }
}

#[cfg(test)]
thread_local! {
    /// Test-only: `AppConfig::save` on this thread writes nothing (`keep_saves_off_disk`).
    static SAVES_OFF_DISK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Test-only: from now on `AppConfig::save` on the calling thread writes nothing, so a test can
/// press a button that saves (the Chat page's Connect) without writing even the test program's
/// stand-in config.json (`config_path` in a test build, BUG-443), which other tests share. Each
/// test runs on a thread of its own, so no other test is touched (one that wants the file written
/// points HUMANITY_DATA_DIR at a scratch folder, engine/screens/video.rs).
#[cfg(test)]
pub(crate) fn keep_saves_off_disk() {
    SAVES_OFF_DISK.with(|off| off.set(true));
}

/// Test-only: has this thread asked [`keep_saves_off_disk`]? Every save of the person's own files
/// beside config.json asks it too (the key file, src/config/keybinds_file.rs).
#[cfg(test)]
pub(crate) fn saves_kept_off_disk() -> bool {
    SAVES_OFF_DISK.with(|off| off.get())
}

impl AppConfig {
    /// Like `load()`, but returns None when no config file exists yet, so a
    /// FRESH install keeps GuiState's designed defaults rather than having
    /// a config applied over them at all. Two layers of the same 2026-07-11
    /// fresh-install fix (found independently by two agents' boot-verifies):
    /// this guard skips the apply entirely on first boot, and the manual
    /// `Default` impl below makes every other default-constructed AppConfig
    /// (corrupt-file `unwrap_or_default`, tests) carry the real serde
    /// defaults instead of derive's all-false/zero fields. Existing configs
    /// behave exactly as before (missing fields get their serde defaults).
    pub fn load_if_exists() -> Option<Self> {
        let path = Self::config_path();
        let cfg = Self::load_from(&path);
        if cfg.is_none() {
            log::info!("No config file at {} (fresh install): keeping built-in defaults", path.display());
        }
        cfg
    }

    /// config.json's text as the running game reads it: with a rig's low impact laid over it when
    /// HUMANITY_LOW_IMPACT asks (engine::low_impact; `save_at` takes it back out, so it is never
    /// written), else exactly as the file says. A file that does not parse reads as the defaults.
    fn parse_file_text(json: &str) -> Self {
        match crate::engine::low_impact::lay_over_text(json) {
            Some(v) => serde_json::from_value(v).unwrap_or_default(),
            None => serde_json::from_str(json).unwrap_or_default(),
        }
    }

    pub fn save(&self) {
        #[cfg(test)]
        if SAVES_OFF_DISK.with(|off| off.get()) {
            return;
        }
        if files_have_no_place() {
            return;
        }
        self.save_at(&Self::config_path());
    }

    /// Save to `path` (config.json) and, when this is a snapshot of the running app, the
    /// protected setup to its own file beside it. Each is written whole or not at all (a temp
    /// file, then a rename: `atomic_write::write_atomic`), so a crash mid-save leaves the old
    /// file rather than a torn one that would load as the defaults.
    pub fn save_at(&self, path: &std::path::Path) {
        save_order::write(save_order::next_number(), path, &self.prepare_save());
    }

    /// The snapshot a save writes: the file's text and the protected setup, taken now.
    fn prepare_save(&self) -> save_order::Prepared {
        // A rig's low impact (engine::low_impact) is never written: the sandbox keeps its own
        // settings for the next run, which may be a picture rig at full graphics.
        // Nor is what everything at its best laid over (gui/graphics_presets.rs).
        let text = match self.stripped() {
            Some(v) => serde_json::to_string_pretty(&v),
            None => serde_json::to_string_pretty(self),
        };
        save_order::Prepared { json: text.ok(), setup: self.protected_setup.clone() }
    }

    /// Save to config.json on the save writer's thread, never waiting for the disk (the frame's
    /// settings changes, engine/frame_tail.rs; `save_order` says why). In order with every other
    /// save: one taken before a save already written is dropped. The exit waits for it
    /// ([`flush_saves`]).
    pub fn save_soon(&self) {
        #[cfg(test)]
        if SAVES_OFF_DISK.with(|off| off.get()) {
            return;
        }
        if files_have_no_place() {
            return;
        }
        save_order::soon(save_order::next_number(), Self::config_path(), self.prepare_save());
    }

    /// The protected setup as this device keeps it, from its own file beside config.json:
    /// missing = off, unreadable = on with no PIN that matches. Read at boot whether or not
    /// config.json exists or reads, so neither a fresh config nor a damaged one can turn it off.
    pub fn load_protected_setup() -> crate::net::protected::ProtectedSetup {
        crate::net::protected_store::load(&crate::net::protected_store::path_beside(&Self::config_path()))
    }

    /// Returns true if this config has a legacy plaintext key that needs migration.
    #[cfg(feature = "native")]
    pub fn needs_key_migration(&self) -> bool {
        !self.private_key_hex.is_empty() && self.encrypted_private_key.is_empty()
    }

    /// Whether these settings hold an account to open at the start: sealed with its passphrase, or,
    /// since 2027-01-01, kept by the computer's own key store alone (a new account that was never
    /// given a passphrase; widgets/passphrase_modal.rs `keep_new`).
    #[cfg(feature = "native")]
    pub fn holds_account(&self) -> bool {
        !self.encrypted_private_key.is_empty() || self.kept_by_device_alone()
    }

    /// An account with no passphrase, kept by the computer's own key store.
    #[cfg(feature = "native")]
    pub fn kept_by_device_alone(&self) -> bool {
        self.encrypted_private_key.is_empty()
            && !self.public_key_hex.is_empty()
            && self.auto_unlock_mode == humanity_core::auto_unlock::AutoUnlockMode::Keychain
    }

    /// Build an AppConfig snapshot from the current GuiState.
    pub fn from_gui_state(state: &crate::gui::GuiState) -> Self {
        Self {
            server_url: state.servers.server_url.clone(),
            user_name: state.profile.user_name.clone(),
            public_key_hex: state.profile.profile_public_key.clone(),
            // v0.197.0: context_real removed from GuiState. Always
            // serialize true so old binaries on the same machine still
            // see "real mode" if they read the config.
            context_real: true,
            completed_onboarding: state.shell.onboarding_complete,
            said_old_enough: state.shell.said_old_enough,
            concept_tour_seen: state.shell.concept_tour_seen,
            controls_hint_shown: state.shell.controls_hint_shown,
            first_minutes: state.shell.first_minutes.clone(),
            wip_mute: crate::gui::bottom_strip::mute::kept(state.calls.wip_mute.as_ref()),
            chat_box: state.chat.chat_box.clone(),
            fov: state.prefs.settings.fov,
            mouse_sensitivity: state.prefs.settings.mouse_sensitivity,
            invert_y: state.prefs.settings.invert_y,
            screen_aim_assist: state.prefs.settings.screen_aim_assist,
            screen_aim_cone_deg: state.prefs.settings.screen_aim_cone_deg,
            master_volume: state.prefs.settings.master_volume,
            music_volume: state.prefs.settings.music_volume,
            sfx_volume: state.prefs.settings.sfx_volume,
            ui_volume: state.prefs.settings.ui_volume,
            notifications_volume: state.prefs.settings.notifications_volume,
            ui_sounds_enabled: state.prefs.settings.ui_sounds_enabled,
            even_loudness: state.prefs.settings.even_loudness,
            video_start: humanity_core::audio::start_volume::choice().0.as_str().to_string(),
            video_start_volume: humanity_core::audio::start_volume::choice().1,
            video_last_volume: humanity_core::audio::start_volume::last_volume(),
            sound_levels: humanity_core::audio::sound_levels::all(),
            fullscreen: state.prefs.settings.fullscreen,
            window_mode: state.prefs.settings.window_mode,
            nav_display_mode: state.shell.nav.display,
            nav_separator: state.shell.nav.separator.clone(),
            nav_top_bar: state.shell.nav.top_bar,
            chat_last_rooms: state.shell.nav.last_rooms.clone(),
            online_status_visible: state.prefs.settings.online_status_visible,
            privacy_tier: state.prefs.settings.privacy_tier.clone(),
            warnings_on_messages: state.prefs.settings.warnings_on_messages,
            see_visitors: state.prefs.settings.see_visitors,
            dm_preview_lines: state.prefs.settings.dm_preview_lines,
            outside_help_country: state.prefs.settings.outside_help_country.clone(),
            place: state.prefs.settings.place.clone(),
            files_in_messages: state.prefs.settings.files_in_messages.clone(),
            person_controls: state.prefs.settings.person_controls.clone(),
            files_unfinished_uploads: state.tools.files.unfinished.clone(),
            files_folders: state.prefs.settings.files_folders.clone(),
            files_layout: state.prefs.settings.files_layout.clone(),
            apps_added: state.prefs.settings.apps_added.clone(),
            apps_view: state.prefs.settings.apps_view.clone(),
            apps_epic_covers: state.prefs.settings.apps_epic_covers,
            apps_how_open: state.prefs.settings.apps_how_open,
            files_how_open: state.prefs.settings.files_how_open,
            roadmap_list: state.prefs.settings.roadmap_list,
            how_to_view: state.prefs.settings.how_to_view,
            how_to_how_open: state.prefs.settings.how_to_how_open,
            page_guides: state.prefs.settings.page_guides.clone(),
            how_to_layout: state.prefs.settings.how_to_layout.clone(),
            protected_setup: Some(state.chat.protected.setup.clone()),
            font_size: state.prefs.settings.font_size,
            nav_preview: state.prefs.settings.nav_preview,
            hint_display: state.prefs.settings.hint_display,
            language: state.prefs.settings.language.clone(),
            saved_servers: state
                .chat.chat_servers
                .iter()
                .map(|s| SavedServer { name: s.name.clone(), url: s.url.clone() })
                .collect(),
            host_node_autostart: state.servers.host_node.autostart,
            host_node_port: state.servers.host_node.port.clone(),
            host_node_db: state.servers.host_node.db.clone(),
            host_node_name: state.servers.host_node.name.clone(),
            host_node_public: state.servers.host_node.public.clone(),
            host_node_local_only: state.servers.host_node.local_only,
            host_node_lan_too: state.servers.host_node.lan_too,
            host_node_tailnet: state.servers.host_node.tailnet,
            server_folds: state.chat.chat_server_folds.iter().map(|(k, v)| (k.clone(), *v)).collect(),
            pinned_folded: state.chat.pinned_folded.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
            account_erased_on: state.identity.account_erased_on.clone(),
            render_distance: state.prefs.settings.render_distance,
            water_detail_depth: state.prefs.settings.water_detail_depth,
            lights_tiled: state.prefs.settings.lights_tiled,
            bounced_light_detail: state.prefs.settings.bounced_light_detail.clone(),
            furniture_detail: state.prefs.settings.furniture_detail.clone(),
            garment_textures: state.prefs.settings.garment_textures.clone(),
            map_packs_on_wifi: state.prefs.settings.map_packs_on_wifi,
            onboarding_quest_progress: state.shell.onboarding_quest_progress.clone(),
            vsync: state.prefs.settings.vsync,
            fps_foreground: state.prefs.settings.fps_foreground,
            fps_foreground_unlimited: state.prefs.settings.fps_foreground_unlimited,
            fps_background: state.prefs.settings.fps_background,
            fps_background_sync: state.prefs.settings.fps_background_sync,
            planet_detail: state.prefs.settings.planet_detail,
            sky_orbit_mode: state.prefs.settings.sky_orbit_mode.clone(),
            sky_constellations: state.prefs.settings.sky_constellations,
            sky_milkyway_glow: state.prefs.settings.sky_milkyway_glow,
            sky_milkyway_intensity: state.prefs.settings.sky_milkyway_intensity,
            sky_glow_tier: state.prefs.settings.sky_glow_tier.clone(),
            sky_star_halos: state.prefs.settings.sky_star_halos,
            sky_stars_in_light: state.prefs.settings.sky_stars_in_light,
            star_catalog_tier: state.prefs.settings.star_catalog_tier.clone(),
            world_prep: state.prefs.settings.world_prep.clone(),
            planet_lod_px: state.prefs.settings.planet_lod_px,
            terrain_split_px: state.prefs.settings.terrain_split_px,
            terrain_patch_budget: state.prefs.settings.terrain_patch_budget,
            terrain_detail_distance: state.prefs.settings.terrain_detail_distance,
            tree_model_distance: state.prefs.settings.tree_model_distance,
            near_tree_budget: state.prefs.settings.near_tree_budget,
            grass_far_m: state.prefs.settings.grass_far_m,
            grass_harvest_cap: state.prefs.settings.grass_harvest_cap,
            tree_density: state.prefs.settings.tree_density,
            grass_density: state.prefs.settings.grass_density,
            grass_detail: state.prefs.settings.grass_detail,
            plant_glow: state.prefs.settings.plant_glow,
            veg_tree_card_m: state.prefs.settings.veg_tree_card_m,
            sun_shadows: state.prefs.settings.sun_shadows,
            open_sky: state.prefs.settings.open_sky,
            surface_finishes: state.prefs.settings.surface_finishes,
            clear_vessels: state.prefs.settings.clear_vessels,
            local_shadows: state.prefs.settings.local_shadows.clone(),
            anti_aliasing: state.prefs.settings.anti_aliasing.clone(),
            film_blur: state.prefs.settings.film_blur,
            far_gardens: state.prefs.settings.far_gardens,
            surface_reflections: state.prefs.settings.surface_reflections.clone(),
            ship_detail: state.prefs.settings.ship_detail,
            surface_marks: state.prefs.settings.surface_marks.clone(),
            lit_air: state.prefs.settings.lit_air.clone(),
            mirror_reflections: state.prefs.settings.mirror_reflections.clone(),
            sharpening: state.prefs.settings.sharpening,
            bloom_strength: state.prefs.settings.bloom_strength,
            eyes_adapt_gradually: state.prefs.settings.eyes_adapt_gradually,
            eyes_adapt_colour: state.prefs.settings.eyes_adapt_colour,
            night_sight: state.prefs.settings.night_sight,
            brightness_stops: state.prefs.settings.brightness_stops,
            shadow_strength: state.prefs.settings.shadow_strength,
            sun_aperture_mm: state.prefs.settings.sun_aperture_mm,
            time_speed: state.prefs.settings.time_speed,
            hours_per_day: state.prefs.settings.hours_per_day,
            days_per_year: state.prefs.settings.days_per_year,
            garden_update_s: state.prefs.settings.garden_update_s,
            music: state.prefs.settings.music.clone(),
            offline_progression: state.prefs.settings.offline_progression,
            fresh_world_each_launch: state.prefs.settings.fresh_world_each_launch,
            dev_own_home: state.prefs.settings.dev_own_home,
            godray_intensity: state.prefs.settings.godray_intensity,
            aerial_strength: state.prefs.settings.aerial_strength,
            near_shade: state.prefs.settings.near_shade.clone(),
            surface_relief: state.prefs.settings.surface_relief.clone(),
            leaf_light: state.prefs.settings.leaf_light.clone(),
            outside_detail: state.prefs.settings.outside_detail.clone(),
            clear_water: state.prefs.settings.clear_water.clone(),
            screens_light: state.prefs.settings.screens_light,
            hdr_display: state.prefs.settings.hdr_display,
            hdr_from_display: state.prefs.settings.hdr_from_display,
            hdr_peak_nits: state.prefs.settings.hdr_peak_nits,
            hdr_white_nits: state.prefs.settings.hdr_white_nits,
            render_scale: state.prefs.settings.render_scale.clone(),
            ship_roof: state.prefs.settings.ship_roof.clone(),
            picture_look: state.prefs.settings.picture_look.clone(),
            picture_look_strength: state.prefs.settings.picture_look_strength,
            depth_of_field: state.prefs.settings.depth_of_field.clone(),
            motion_blur: state.prefs.settings.motion_blur.clone(),
            motion_blur_strength: state.prefs.settings.motion_blur_strength,
            picture_folder: state.prefs.settings.picture_folder.clone(),
            picture_without_interface: state.prefs.settings.picture_without_interface,
            terrain_builds_per_frame: state.prefs.settings.terrain_builds_per_frame,
            planet_max_subdiv: state.prefs.settings.planet_max_subdiv,
            planet_chunked: state.prefs.settings.planet_chunked,
            terrain_lod_fade: state.prefs.settings.terrain_lod_fade,
            planet_atmo_scatter: state.prefs.settings.planet_atmo_scatter,
            planet_clouds: state.prefs.settings.planet_clouds,
            live_weather: state.prefs.settings.live_weather,
            lightning: state.prefs.settings.lightning,
            readable_web: state.prefs.settings.readable_web,
            call_connection: state.prefs.settings.call_connection.id().to_string(),
            call_public_stun: state.prefs.settings.call_public_stun.clone(),
            notifications: state.prefs.settings.notifications.clone(),
            screen_media: state.prefs.settings.screen_media.clone(),
            ffmpeg_path: state.prefs.settings.ffmpeg_path.clone(),
            cloud_res_div: state.world_dev.cloud_dev_res_div.clamp(1, 4),
            track_station: state.prefs.settings.track_station,
            maps_open_where_left: state.prefs.settings.maps_open_where_left,
            ai_talk_mode: state.prefs.settings.ai_talk_mode.clone(),
            ai_brain: state.prefs.settings.ai_brain.clone(),
            ai_talk_offer_dismissed: state.prefs.settings.ai_talk_offer_dismissed,
            update_channel: state.updates.updater.channel,
            update_install: state.updates.updater.install_mode,
            update_mobile_data: state.updates.updater.on_mobile_data,
            update_charging_only: state.updates.updater.charging_only,
            update_check_every: state.updates.updater.check_every.clone(),
            update_signed_seen: state.updates.updater.signed_seen,
            update_world_files: state.updates.updater.world.choice.key().to_string(),
            update_holds: state.updates.updater.holds.clone(),
            planet_surface_detail: state.prefs.settings.planet_surface_detail,
            real_waves: state.prefs.settings.real_waves,
            water_clarity: state.prefs.settings.water_clarity,
            precip_density: state.prefs.settings.precip_density,
            fog_density: state.prefs.settings.fog_density,
            effects: state.prefs.settings.effects.clone(),
            townspeople: state.prefs.settings.townspeople.clone(),
            single_hairs: state.prefs.settings.single_hairs.clone(),
            skin_smoothness: state.prefs.settings.skin_smoothness,
            look: state.prefs.settings.look.clone(),
            outlines: state.prefs.settings.outlines,
            label_reach: state.prefs.settings.label_reach,
            far_tree_sheet: state.prefs.settings.far_tree_sheet,
            cloud_quality: state.prefs.settings.cloud_quality.clone(),
            graphics_best: state.prefs.settings.best.on,
            graphics_held: state.prefs.settings.best.held.iter().cloned().collect(),
            graphics_own: state.prefs.settings.graphics_own.clone(),
            best_laid: state.prefs.settings.best.clone(),
            new_packs: state.prefs.settings.new_packs.on,
            new_packs_left_out: state.prefs.settings.new_packs.left_out.iter().cloned().collect(),
            gameplay: state.prefs.settings.gameplay.clone(),
            vitals_drain: state.prefs.settings.vitals_drain,
            fp_body: state.prefs.settings.fp_body,
            reduce_motion: state.prefs.settings.reduce_motion,
            soft_flashes: state.prefs.settings.soft_flashes,
            quest_way: state.prefs.settings.quest_way,
            press_once: state.prefs.settings.press_once,
            hear_knocks: state.prefs.settings.hear_knocks,
            camera_shake: state.prefs.settings.camera_shake,
            crouch_toggle: state.prefs.settings.crouch_toggle,
            pipe_marking_full: state.prefs.settings.pipe_marking_full,
            play_mode: state.prefs.settings.play_mode,
            effects_row: state.prefs.settings.effects_row,
            hud_vitals: state.prefs.settings.hud_vitals,
            // v0.488 voice input prefs (top-level GuiState, not SettingsState).
            voice_input_device: state.prefs.audio_input_device.clone(),
            voice_output_device: state.prefs.audio_output_device.clone(),
            voice_gain: state.calls.voice_gain,
            voice_filter_mode: state.calls.voice_filter_mode,
            voice_echo_cancel: state.calls.voice_echo_cancel,
            voice_transmit_mode: state.calls.voice_transmit_mode,
            voice_vad_threshold: state.calls.voice_vad_threshold,
            timestamp_format: crate::gui::pages::chat::timestamp_format().as_str().to_string(),
            timestamp_zone: crate::gui::pages::chat::timestamp_zone().as_str().to_string(),
            // Never write plaintext key back; use encrypted fields from state
            private_key_hex: String::new(),
            encrypted_private_key: state.identity.encrypted_private_key.clone(),
            key_salt: state.identity.key_salt.clone(),
            key_iterations: state.identity.key_iterations,
            // v0.278.0 auto-unlock
            #[cfg(feature = "native")]
            auto_unlock_mode: state.identity.auto_unlock_mode,
            pin_encrypted_seed: state.identity.pin_encrypted_seed.clone(),
            pin_salt: state.identity.pin_salt.clone(),
            identity_restore_dismissed_ms: state.identity.identity_restore_dismissed_ms,
            lock_after_minutes: state.identity.lock_after_minutes,
            chat_connection_collapsed: state.chat.chat_connection_collapsed,
            chat_dm_collapsed: state.chat.chat_dm_collapsed,
            chat_groups_collapsed: state.chat.chat_groups_collapsed,
            chat_servers_collapsed: state.chat.chat_servers_collapsed,
            chat_connected_server_collapsed: state.chat.chat_connected_server_collapsed,
            chat_friends_collapsed: state.chat.chat_friends_collapsed,
            chat_members_collapsed: state.chat.chat_members_collapsed,
            library_suggested_order: state.tools.library_suggested_order,
            hud_chat_feed_visible: state.shell.hud_chat_feed_visible,
            ingame_chat_panel_height: state.shell.ingame_chat_panel_height,
            chat_left_panel_locked: state.chat.chat_left_panel_locked,
            chat_right_panel_locked: state.chat.chat_right_panel_locked,
            chat_left_panel_width: state.chat.chat_left_panel_width,
            chat_right_panel_width: state.chat.chat_right_panel_width,
            donate_addresses: state.governance.donate_addresses.iter().map(|a| DonateAddressConfig {
                network: a.network.clone(),
                addr_type: a.addr_type.clone(),
                value: a.value.clone(),
                label: a.label.clone(),
            }).collect(),
            default_page: crate::gui::dispatch::page_id(state.shell.default_page).to_string(),
            default_character: state.player.launcher_last_character.clone(),
            last_world: state.player.launcher_last_world.clone(),
            saved_sets: state.player.saved_sets.clone(),
        }
    }

    /// Apply loaded config values into a GuiState: the settings, then what only a program's start
    /// does with them (the presets taken from them, the identity, the room Chat opens on). Remembers
    /// them as what config.json holds, so a later save sends only what changed (piece 1b).
    #[cfg(feature = "native")]
    pub fn apply_to_gui_state(&self, state: &mut crate::gui::GuiState) {
        self.start_in(&mut humanity_core::auto_unlock::ThisDevice, state);
    }

    /// [`Self::apply_to_gui_state`] with the key store named, so the tests can stand one in.
    #[cfg(feature = "native")]
    pub(crate) fn start_in(&self, store: &mut impl humanity_core::auto_unlock::SecretStore, state: &mut crate::gui::GuiState) {
        self.apply_settings(state);
        self.apply_start_up(state);
        self.open_identity(store, state);
        // Chat opens on the room kept for the server the app will dial (2026-11-30,
        // pages/menu/prefs.rs), once the address and the rest above are in place.
        crate::gui::pages::menu::prefs::restore_room(state);
        state.prefs.settings_known.set(self);
    }

    /// As [`Self::apply_to_gui_state`], for a base service tool window (rung 1 piece 1c): the identity
    /// is the one the base service holds, given here (`None` while it is locked), and never opened
    /// again from the key store, so the unlocked key has one holder whose lock reaches every copy.
    #[cfg(feature = "native")]
    pub fn apply_held(&self, state: &mut crate::gui::GuiState, keys: Option<crate::net::keys::IdentityKeys>) {
        self.apply_settings(state);
        self.apply_start_up(state);
        state.identity.identity_keys = keys;
        state.apply_pq_identity(); // nothing while locked
        crate::gui::pages::menu::prefs::restore_room(state);
        state.prefs.settings_known.set(self);
    }

    /// The settings alone, into a running program's GuiState: what a change made by another program
    /// runs through ([`take_settings`], piece 1b) as well as the start. Each line puts one saved value
    /// where the program reads it, checked as the Settings page checks it, and does nothing else, so
    /// running it again with the values the program already holds changes nothing (but for the two
    /// things a round trip through the file loses, which [`take_settings`] keeps). A preset taken
    /// FROM a setting at the start (the play mode's free resources, a home pairing's solo start) is
    /// [`Self::apply_start_up`]'s: run again mid-session it would undo the person's own toggle.
    /// Everything at its best is laid over them here, when that is chosen (gui/graphics_presets.rs).
    #[cfg(feature = "native")]
    pub fn apply_settings(&self, state: &mut crate::gui::GuiState) {
        let (kept, over) = crate::gui::graphics_presets::over(self);
        over.as_ref().unwrap_or(self).put_settings(state);
        state.prefs.settings.best = kept;
        state.prefs.settings.graphics_own = self.graphics_own.clone();
        crate::gui::graphics_presets::read_back(state);
    }

    #[cfg(feature = "native")]
    fn put_settings(&self, state: &mut crate::gui::GuiState) {
        // The saved address is the address (BUG-160): an empty one is no server, which the
        // person chose by clearing the Chat page's Server field, and a restart keeps it (a
        // config that never held one reads as the official server, `default_server_url`).
        state.servers.server_url = self.server_url.clone();
        // Only overwrite if config has non-empty values (preserve defaults)
        if !self.user_name.is_empty() {
            state.profile.user_name = self.user_name.clone();
        }
        if !self.public_key_hex.is_empty() {
            state.profile.profile_public_key = self.public_key_hex.clone();
        }
        // v0.197.0: context_real removed from GuiState — apply step skipped.
        state.shell.onboarding_complete = self.completed_onboarding;
        state.shell.said_old_enough = self.said_old_enough;
        state.shell.concept_tour_seen = self.concept_tour_seen;
        state.shell.controls_hint_shown = self.controls_hint_shown;
        state.shell.first_minutes = self.first_minutes.clone();
        state.calls.wip_mute = crate::gui::bottom_strip::mute::kept(self.wip_mute.as_ref());
        state.chat.chat_box = self.chat_box.clone();
        state.prefs.settings.fov = self.fov;
        // Guard against a non-positive saved value (a 0.0 would freeze the camera look).
        state.prefs.settings.mouse_sensitivity = if self.mouse_sensitivity > 0.0 {
            self.mouse_sensitivity
        } else {
            default_mouse_sensitivity()
        };
        state.prefs.settings.invert_y = self.invert_y;
        state.prefs.settings.screen_aim_assist = self.screen_aim_assist;
        let aim = &crate::gui::screen_tuning::tuning().aim;
        state.prefs.settings.screen_aim_cone_deg = self.screen_aim_cone_deg.clamp(aim.cone_deg_min, aim.cone_deg_max);
        state.prefs.settings.master_volume = self.master_volume;
        state.prefs.settings.music_volume = self.music_volume;
        state.prefs.settings.sfx_volume = self.sfx_volume;
        state.prefs.settings.ui_volume = self.ui_volume;
        state.prefs.settings.notifications_volume = self.notifications_volume.clamp(0.0, 1.0);
        state.prefs.settings.ui_sounds_enabled = self.ui_sounds_enabled;
        state.prefs.settings.even_loudness = self.even_loudness;
        // The video start volume is held process-wide (every player asks it when a video starts).
        humanity_core::audio::start_volume::set_choice(humanity_core::audio::start_volume::StartAt::from_config_str(&self.video_start), self.video_start_volume);
        humanity_core::audio::start_volume::restore_last_volume(self.video_last_volume);
        // The person's sound levels too: the mixer asks for a sound's level as it starts.
        humanity_core::audio::sound_levels::restore(&self.sound_levels);
        state.prefs.settings.fullscreen = self.fullscreen;
        state.prefs.settings.window_mode = self.window_mode;
        state.shell.nav.display = self.nav_display_mode;
        state.shell.nav.separator = self.nav_separator.clone();
        state.shell.nav.top_bar = self.nav_top_bar;
        state.shell.nav.last_rooms = self.chat_last_rooms.clone();
        state.prefs.settings.online_status_visible = self.online_status_visible;
        state.prefs.settings.privacy_tier = self.privacy_tier.clone();
        state.prefs.settings.warnings_on_messages = self.warnings_on_messages;
        state.prefs.settings.see_visitors = self.see_visitors;
        state.prefs.settings.dm_preview_lines = self.dm_preview_lines;
        state.prefs.settings.outside_help_country = self.outside_help_country.clone();
        state.prefs.settings.place = self.place.clone();
        state.prefs.settings.files_in_messages = self.files_in_messages.clone();
        state.prefs.settings.person_controls = self.person_controls.clone();
        state.tools.files.unfinished = self.files_unfinished_uploads.clone();
        state.prefs.settings.files_folders = self.files_folders.clone();
        state.prefs.settings.files_layout = self.files_layout.checked();
        state.prefs.settings.apps_added = self.apps_added.clone();
        state.prefs.settings.apps_view = self.apps_view.clone();
        state.prefs.settings.apps_epic_covers = self.apps_epic_covers;
        state.prefs.settings.apps_how_open = self.apps_how_open;
        state.prefs.settings.files_how_open = self.files_how_open;
        state.prefs.settings.roadmap_list = self.roadmap_list;
        state.prefs.settings.how_to_view = self.how_to_view;
        state.prefs.settings.how_to_how_open = self.how_to_how_open;
        state.prefs.settings.page_guides = self.page_guides.clone();
        state.prefs.settings.how_to_layout = crate::gui::widgets::panes::checked(&self.how_to_layout, &crate::gui::pages::how_to::SHARES);
        // The protected setup is NOT applied from here: it lives in its own file, which boot reads
        // whether or not config.json exists or reads (`load_protected_setup`, lib.rs).
        // Clamp the ranges the UI enforces, so a hand-edited config cannot
        // produce an unusable window (a 0 font size or a 0 m far plane).
        state.prefs.settings.font_size = crate::gui::font_size::checked(self.font_size);
        state.prefs.settings.nav_preview = self.nav_preview;
        state.prefs.settings.hint_display = self.hint_display;
        // The language: a code no file provides (a translation removed since)
        // falls back to English rather than leaving the choice pointing nowhere.
        state.prefs.settings.language = if humanity_core::i18n::set_language(&self.language) {
            self.language.clone()
        } else {
            humanity_core::i18n::set_language("en");
            "en".to_string()
        };
        // The connection's first line was made before the language was known: made again in it.
        if state.chat.ws_client.is_none() {
            state.chat.ws_status = humanity_core::i18n::t("chat.left_panel.not_connected").to_string();
        }
        // Rehydrate the saved-server list (identity only; channels and
        // connection state fill in when each server is actually connected).
        for s in &self.saved_servers {
            if !s.url.is_empty() && !state.chat.chat_servers.iter().any(|cs| cs.url == s.url) {
                state.chat.chat_servers.push(crate::gui::ChatServer {
                    id: format!("srv_{}", s.url),
                    name: s.name.clone(),
                    url: s.url.clone(),
                    connected: false,
                    channels: Vec::new(),
                    voice_channels: Vec::new(),
                });
            }
        }
        state.servers.host_node.autostart = self.host_node_autostart;
        state.servers.host_node.port = self.host_node_port.clone();
        state.servers.host_node.db = self.host_node_db.clone();
        state.servers.host_node.name = self.host_node_name.clone();
        state.servers.host_node.public = self.host_node_public.clone();
        state.servers.host_node.local_only = self.host_node_local_only;
        state.servers.host_node.lan_too = self.host_node_lan_too;
        state.servers.host_node.tailnet = self.host_node_tailnet;
        state.chat.chat_server_folds = self.server_folds.iter().map(|(k, v)| (k.clone(), *v)).collect();
        state.chat.pinned_folded = self.pinned_folded.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        state.identity.account_erased_on = self.account_erased_on.clone();
        state.prefs.settings.render_distance = self.render_distance.clamp(50.0, 2000.0);
        state.prefs.settings.water_detail_depth = self.water_detail_depth.clamp(14.0, 20.0);
        state.prefs.settings.lights_tiled = self.lights_tiled;
        // Levels from the files the Settings choosers draw: each is kept as the person chose it, in
        // its file's list or not (`kept_level`).
        state.prefs.settings.bounced_light_detail =
            kept_level("bounced_light_detail", &self.bounced_light_detail, crate::renderer::bounced_light_detail::is_detail_level(&self.bounced_light_detail), default_bounced_light_detail);
        state.prefs.settings.furniture_detail = kept_level("furniture_detail", &self.furniture_detail, crate::gui::furniture_detail::is_level(&self.furniture_detail), default_furniture_detail);
        state.prefs.settings.map_packs_on_wifi = self.map_packs_on_wifi;
        state.prefs.settings.new_packs = crate::gui::new_packs::Choice { on: self.new_packs, left_out: self.new_packs_left_out.iter().cloned().collect() };
        state.prefs.settings.garment_textures = kept_level("garment_textures", &self.garment_textures, crate::gui::garment_textures::is_level(&self.garment_textures), default_garment_textures);
        state.shell.onboarding_quest_progress = self.onboarding_quest_progress.clone();
        state.prefs.settings.vsync = self.vsync;
        // Clamp hand-edited values to the UI's range (a 1 FPS cap would
        // make the app look hung; 1000 covers any real display).
        state.prefs.settings.fps_foreground = self.fps_foreground.clamp(10, 1000);
        state.prefs.settings.fps_foreground_unlimited = self.fps_foreground_unlimited;
        state.prefs.settings.fps_background = self.fps_background.clamp(5, 1000);
        state.prefs.settings.fps_background_sync = self.fps_background_sync;
        state.prefs.settings.planet_detail = self.planet_detail;
        state.prefs.settings.sky_orbit_mode = self.sky_orbit_mode.clone();
        state.prefs.settings.sky_constellations = self.sky_constellations;
        state.prefs.settings.sky_milkyway_glow = self.sky_milkyway_glow;
        // Clamp a hand-edited/corrupt saved value to the slider's range (a
        // huge multiplier would white out the whole sky).
        state.prefs.settings.sky_milkyway_intensity = self.sky_milkyway_intensity.clamp(0.0, 2.0);
        // Sanitize the glow tier: anything but the known ultra value (a
        // hand-edited config, a future removed tier) means standard.
        state.prefs.settings.sky_glow_tier = if self.sky_glow_tier == "ultra" {
            "ultra".to_string()
        } else {
            "standard".to_string()
        };
        state.prefs.settings.sky_star_halos = self.sky_star_halos;
        state.prefs.settings.sky_stars_in_light = self.sky_stars_in_light.clamp(0.0, 1.0);
        // Sanitize the star-catalog tier ceiling: known values pass through,
        // anything else (hand-edited/empty/old config) means "auto" so a player
        // who downloaded a bigger catalog is never silently downgraded.
        state.prefs.settings.world_prep = crate::gui::world_prep_choice::Choice::from_id(&self.world_prep).id().to_string();
        state.prefs.settings.star_catalog_tier = match self.star_catalog_tier.trim().to_ascii_lowercase().as_str() {
            "standard" | "minimal" => "standard".to_string(),
            "extended" => "extended".to_string(),
            "ultra" => "ultra".to_string(),
            _ => "auto".to_string(),
        };
        // Guard a corrupted saved value (a 0/negative threshold would pin
        // every body at max subdivision).
        state.prefs.settings.planet_lod_px = if self.planet_lod_px >= 1.0 {
            self.planet_lod_px
        } else {
            default_planet_lod_px()
        };
        state.prefs.settings.planet_max_subdiv = self
            .planet_max_subdiv
            .clamp(0.0, humanity_terrain::planet::MAX_SKY_SUBDIVISION as f32);
        // Planet LOD knobs (v0.887 fix, operator: "my settings changes for
        // some of the graphics aren't actually saving"): these three SAVED
        // since v0.873 but were never applied at load, so every boot reset
        // them to defaults. Clamps mirror the Settings sliders.
        state.prefs.settings.terrain_split_px = self.terrain_split_px.clamp(2.0, 24.0);
        state.prefs.settings.terrain_patch_budget = self.terrain_patch_budget.clamp(256.0, 12288.0);
        state.prefs.settings.terrain_detail_distance =
            self.terrain_detail_distance.clamp(0.5, 3.0);
        // Vegetation LOD (v0.1109): clamp to the shared ceilings, not to a
        // local literal. The old 400 m / 3000 m literals here were the reason
        // a typed value could never outlive a restart.
        state.prefs.settings.tree_model_distance =
            self.tree_model_distance.clamp(0.0, TREE_MODEL_MAX_M);
        state.prefs.settings.near_tree_budget =
            self.near_tree_budget.clamp(1.0, NEAR_TREE_BUDGET_MAX);
        // Floor is the ramp's mid anchor plus a metre: a far edge at or inside
        // the mid anchor would invert the last leg of the ramp.
        state.prefs.settings.grass_far_m = self
            .grass_far_m
            .clamp(humanity_terrain::grass::GRASS_MID_M + 1.0, GRASS_FAR_MAX_M);
        state.prefs.settings.grass_harvest_cap =
            self.grass_harvest_cap.clamp(1000.0, GRASS_HARVEST_CAP_MAX);
        // ZERO MEANS OFF for all three vegetation knobs (2026-09-18). These
        // floors were 0.1, which silently rewrote a typed 0 at the next boot
        // and made "no trees" / "no grass" unreachable from Settings (the
        // frame-cost rig's bisect, and any player on a weak machine). The
        // clamps still bite at the ceilings and at 0; the shared range
        // constants are the ones the terrain code counts with, so the config
        // cannot admit a value the streams would refuse.
        state.prefs.settings.tree_density = self.tree_density.clamp(
            humanity_terrain::planet_chunks::TREE_DENSITY_MIN,
            humanity_terrain::planet_chunks::TREE_DENSITY_MAX,
        );
        state.prefs.settings.grass_density = self.grass_density.clamp(
            humanity_terrain::grass::GRASS_COVER_MIN,
            humanity_terrain::grass::GRASS_COVER_MAX,
        );
        state.prefs.settings.grass_detail = self.grass_detail.clamp(0.0, 1.0);
        state.prefs.settings.plant_glow = self.plant_glow.clamp(0.0, PLANT_GLOW_MAX);
        state.prefs.settings.veg_tree_card_m = self.veg_tree_card_m.clamp(100.0, TREE_CARD_MAX_M);
        state.prefs.settings.sun_shadows = self.sun_shadows;
        state.prefs.settings.open_sky = self.open_sky;
        state.prefs.settings.surface_finishes = self.surface_finishes;
        state.prefs.settings.clear_vessels = self.clear_vessels;
        state.prefs.settings.film_blur = self.film_blur;
        state.prefs.settings.far_gardens = self.far_gardens;
        state.prefs.settings.ship_detail = self.ship_detail.clamp(0.0, SHIP_DETAIL_MAX);
        state.prefs.settings.mirror_reflections = kept_level("mirror_reflections", &self.mirror_reflections, crate::renderer::mirror::is_level(&self.mirror_reflections), default_mirror_reflections);
        state.prefs.settings.local_shadows = kept_level("local_shadows", &self.local_shadows, crate::renderer::local_shadows::is_level(&self.local_shadows), default_local_shadows);
        // The marks on surfaces and the light in the air: levels from their own files, kept the same way.
        let listed = crate::renderer::surface_marks::levels().iter().any(|l| l.id == self.surface_marks);
        state.prefs.settings.surface_marks = kept_level("surface_marks", &self.surface_marks, listed, default_surface_marks);
        let listed = crate::renderer::lit_air::levels().iter().any(|l| l.id == self.lit_air);
        state.prefs.settings.lit_air = kept_level("lit_air", &self.lit_air, listed, default_lit_air);
        state.prefs.settings.surface_reflections = kept_level("surface_reflections", &self.surface_reflections, crate::renderer::reflect::is_level(&self.surface_reflections), default_surface_reflections);
        state.prefs.settings.anti_aliasing = if crate::renderer::taa::is_mode(&self.anti_aliasing) {
            self.anti_aliasing.clone()
        } else {
            log::warn!("config: unknown anti_aliasing {:?}, falling back to {}", self.anti_aliasing, default_anti_aliasing());
            default_anti_aliasing()
        };
        state.prefs.settings.sharpening = self.sharpening.clamp(0.0, 1.0);
        state.prefs.settings.bloom_strength = self.bloom_strength.clamp(0.0, crate::renderer::bloom::MAX_STRENGTH);
        state.prefs.settings.eyes_adapt_gradually = self.eyes_adapt_gradually;
        state.prefs.settings.eyes_adapt_colour = self.eyes_adapt_colour;
        state.prefs.settings.night_sight = self.night_sight;
        state.prefs.settings.brightness_stops = self.brightness_stops.clamp(-crate::renderer::exposure::MAX_STOPS, crate::renderer::exposure::MAX_STOPS);
        state.prefs.settings.shadow_strength = self.shadow_strength;
        // Held to what the glare takes; a hand-edited config's nonsense back to the default.
        state.prefs.settings.sun_aperture_mm = if self.sun_aperture_mm.is_finite() {
            self.sun_aperture_mm.clamp(crate::renderer::sun_disc::APERTURE_MIN_MM, crate::renderer::sun_disc::APERTURE_MAX_MM)
        } else {
            default_sun_aperture_mm()
        };
        // Clamped on the way IN, not only in the UI: a hand-edited config with 0
        // would freeze the world, and a huge value would ripen the whole garden
        // the instant the save loaded.
        state.prefs.settings.time_speed = humanity_systems::time::clamp_time_speed(self.time_speed);
        state.prefs.settings.hours_per_day = humanity_systems::time::clamp_hours_per_day(self.hours_per_day);
        state.prefs.settings.days_per_year = humanity_systems::time::clamp_days_per_year(self.days_per_year);
        // Clamped on the way in like the clock: a hand-edited config past an hour (the longest
        // choice), or not a number, is taken as the nearest choice allows.
        state.prefs.settings.garden_update_s = humanity_systems::farming::clock::clamp_choice(f64::from(self.garden_update_s)) as f32;
        state.prefs.settings.music = self.music.clone();
        state.prefs.settings.offline_progression = self.offline_progression;
        state.prefs.settings.fresh_world_each_launch = self.fresh_world_each_launch;
        state.prefs.settings.dev_own_home = self.dev_own_home;
        state.prefs.settings.godray_intensity = self.godray_intensity.clamp(0.0, 1.5);
        state.prefs.settings.aerial_strength = self.aerial_strength.clamp(0.0, 2.0);
        state.prefs.settings.near_shade = self.near_shade.clone();
        state.prefs.settings.surface_relief = self.surface_relief.clone();
        state.prefs.settings.leaf_light = self.leaf_light.clone();
        let listed = crate::renderer::big_leaves::OUTSIDE_LEVELS.contains(&self.outside_detail.as_str());
        state.prefs.settings.outside_detail = kept_level("outside_detail", &self.outside_detail, listed, default_outside_detail);
        state.prefs.settings.clear_water = self.clear_water.clone();
        let nits = crate::renderer::scene_target::hdr_display::limits();
        state.prefs.settings.screens_light = self.screens_light;
        state.prefs.settings.hdr_display = self.hdr_display;
        state.prefs.settings.hdr_from_display = self.hdr_from_display;
        state.prefs.settings.hdr_peak_nits = self.hdr_peak_nits.clamp(nits.peak_range.0, nits.peak_range.1);
        state.prefs.settings.hdr_white_nits = self.hdr_white_nits.clamp(nits.white_range.0, nits.white_range.1);
        state.prefs.settings.render_scale = self.render_scale.clone();
        state.prefs.settings.ship_roof = self.ship_roof.clone();
        state.prefs.settings.picture_look = self.picture_look.clone();
        state.prefs.settings.picture_look_strength = self.picture_look_strength.clamp(0.0, 1.0);
        state.prefs.settings.depth_of_field = self.depth_of_field.clone();
        state.prefs.settings.motion_blur = self.motion_blur.clone();
        state.prefs.settings.motion_blur_strength = self.motion_blur_strength.clamp(0.0, crate::renderer::camera_blur::MAX_STRENGTH);
        state.prefs.settings.picture_folder = self.picture_folder.clone();
        state.prefs.settings.picture_without_interface = self.picture_without_interface;
        state.prefs.settings.terrain_builds_per_frame =
            self.terrain_builds_per_frame.clamp(6.0, 64.0);
        state.prefs.settings.planet_chunked = self.planet_chunked;
        state.prefs.settings.terrain_lod_fade = self.terrain_lod_fade;
        state.prefs.settings.planet_atmo_scatter = self.planet_atmo_scatter;
        state.prefs.settings.planet_clouds = self.planet_clouds;
        state.prefs.settings.live_weather = self.live_weather;
        state.prefs.settings.lightning = self.lightning;
        state.prefs.settings.readable_web = self.readable_web;
        state.prefs.settings.call_connection = crate::net::call_connection::CallConnection::from_id(&self.call_connection);
        state.prefs.settings.call_public_stun = self.call_public_stun.clone();
        state.prefs.settings.notifications = self.notifications.clone();
        state.prefs.settings.screen_media = self.screen_media.clone();
        state.prefs.settings.ffmpeg_path = self.ffmpeg_path.clone();
        // The cloud resolution rides GuiState directly (the F10 page and the
        // renderer read cloud_dev_res_div); the config is its persistence.
        state.world_dev.cloud_dev_res_div = self.cloud_res_div.clamp(1, 4);
        state.prefs.settings.track_station = self.track_station;
        state.prefs.settings.maps_open_where_left = self.maps_open_where_left;
        state.prefs.settings.ai_talk_mode = self.ai_talk_mode.clone();
        state.prefs.settings.ai_brain = self.ai_brain.clone();
        state.prefs.settings.ai_talk_offer_dismissed = self.ai_talk_offer_dismissed;
        state.updates.updater.channel = self.update_channel;
        state.updates.updater.install_mode = self.update_install;
        state.updates.updater.on_mobile_data = self.update_mobile_data;
        state.updates.updater.charging_only = self.update_charging_only;
        state.updates.updater.set_check_every(&self.update_check_every);
        state.updates.updater.signed_seen = self.update_signed_seen;
        state.updates.updater.world.choice = crate::updater::world_files::Choice::of(&self.update_world_files);
        state.updates.updater.holds = self.update_holds.clone();
        state.prefs.settings.planet_surface_detail = self.planet_surface_detail;
        state.prefs.settings.real_waves = self.real_waves;
        state.prefs.settings.water_clarity = self.water_clarity;
        state.prefs.settings.precip_density = self.precip_density;
        state.prefs.settings.fog_density = self.fog_density;
        state.prefs.settings.effects = self.effects.clone();
        state.prefs.settings.townspeople = self.townspeople.clone();
        state.prefs.settings.single_hairs = self.single_hairs.clone();
        state.prefs.settings.skin_smoothness = self.skin_smoothness.clamp(0.0, SKIN_SMOOTHNESS_MAX);
        state.prefs.settings.look = self.look.clone();
        state.prefs.settings.outlines = self.outlines;
        state.prefs.settings.label_reach = self.label_reach;
        state.prefs.settings.far_tree_sheet = self.far_tree_sheet;
        // Guard a corrupted saved value: only known tiers pass through;
        // anything else falls back to the high default.
        //
        // "ultra" was missing from this list from the day the tier shipped, and
        // the failure was silent and total: the Settings page offered Ultra, the
        // save wrote "ultra", and this line turned it back into "high" on every
        // single boot. Ultra is the ONLY tier that reaches the constructed cloud
        // bodies, so the operator could never keep the renderer they picked -
        // while the probe rig pins the tier through a different path with no
        // whitelist and therefore verified everything happily. Weeks of cloud
        // work were reviewed against a renderer their game silently reverted.
        //
        // `every_offered_cloud_quality_survives_a_round_trip` now drives this
        // from the same tier list the chooser uses, so the two cannot drift again.
        state.prefs.settings.cloud_quality =
            if crate::renderer::clouds::QUALITIES.contains(&self.cloud_quality.as_str()) {
                self.cloud_quality.clone()
            } else {
                log::warn!(
                    "config: unknown cloud_quality {:?}, falling back to {}",
                    self.cloud_quality,
                    default_cloud_quality()
                );
                default_cloud_quality()
            };
        // Say out loud which cloud renderer is actually active. The whole point
        // of the bug above was that it was silent: the tier the operator chose,
        // the tier on disk and the tier the shader ran could all disagree with
        // nothing anywhere saying so, and the next save then overwrote the
        // choice, erasing the evidence it had ever been made.
        log::info!(
            "config: cloud renderer tier = {}",
            state.prefs.settings.cloud_quality
        );
        state.prefs.settings.gameplay = self.gameplay.clone();
        state.prefs.settings.vitals_drain = self.vitals_drain.clamp(0.0, 5.0);
        state.prefs.settings.fp_body = self.fp_body;
        state.prefs.settings.reduce_motion = self.reduce_motion;
        state.prefs.settings.soft_flashes = self.soft_flashes;
        state.prefs.settings.quest_way = self.quest_way;
        state.prefs.settings.press_once = self.press_once;
        state.prefs.settings.hear_knocks = self.hear_knocks;
        state.prefs.settings.camera_shake = self.camera_shake.clamp(0.0, 1.0);
        state.prefs.settings.crouch_toggle = self.crouch_toggle;
        state.prefs.settings.pipe_marking_full = self.pipe_marking_full;
        // Play mode (task #50): the persisted mode; the creative flag preset from it is the start's
        // (`apply_start_up`).
        state.prefs.settings.play_mode = self.play_mode;
        state.prefs.settings.effects_row = self.effects_row;
        state.prefs.settings.hud_vitals = self.hud_vitals;
        // v0.488 voice input prefs.
        state.prefs.audio_input_device = self.voice_input_device.clone();
        state.prefs.audio_output_device = self.voice_output_device.clone();
        state.calls.voice_gain = self.voice_gain;
        state.calls.voice_filter_mode = self.voice_filter_mode;
        state.calls.voice_echo_cancel = self.voice_echo_cancel;
        state.calls.voice_transmit_mode = self.voice_transmit_mode;
        state.calls.voice_vad_threshold = self.voice_vad_threshold;
        // Timestamp display format → the app-wide formatter (process global).
        crate::gui::pages::chat::set_timestamp_format(
            crate::gui::pages::chat::TimestampFormat::from_config_str(&self.timestamp_format),
        );
        crate::gui::pages::chat::set_timestamp_zone(crate::gui::pages::chat::TimestampZone::from_config_str(&self.timestamp_zone));
        // Chat panel state
        state.chat.chat_connection_collapsed = self.chat_connection_collapsed;
        state.chat.chat_dm_collapsed = self.chat_dm_collapsed;
        state.chat.chat_groups_collapsed = self.chat_groups_collapsed;
        state.chat.chat_servers_collapsed = self.chat_servers_collapsed;
        state.chat.chat_connected_server_collapsed = self.chat_connected_server_collapsed;
        state.chat.chat_friends_collapsed = self.chat_friends_collapsed;
        state.chat.chat_members_collapsed = self.chat_members_collapsed;
        state.tools.library_suggested_order = self.library_suggested_order;
        state.shell.hud_chat_feed_visible = self.hud_chat_feed_visible;
        // Guard a corrupted saved value: a tiny/zero height would collapse the
        // in-world panel's message list into an unusable sliver.
        state.shell.ingame_chat_panel_height = if self.ingame_chat_panel_height >= 80.0 {
            self.ingame_chat_panel_height.min(400.0)
        } else {
            default_ingame_chat_panel_height()
        };
        state.chat.chat_left_panel_locked = self.chat_left_panel_locked;
        state.chat.chat_right_panel_locked = self.chat_right_panel_locked;
        state.chat.chat_left_panel_width = self.chat_left_panel_width;
        state.chat.chat_right_panel_width = self.chat_right_panel_width;
        if !self.default_page.is_empty() {
            state.shell.default_page = boot_page(&self.default_page);
        }
        // The last pairing Play repeats. An empty `last_world` (every config
        // written before the WHO/WHERE restructure) means "no pairing yet", so
        // Play opens the picker and the next Enter records one.
        state.player.launcher_last_character = self.default_character.clone();
        state.player.launcher_last_world = self.last_world.clone();
        state.player.saved_sets = self.saved_sets.clone();
        state.governance.donate_addresses = self.donate_addresses.iter().map(|a| crate::gui::DonateAddress {
            network: a.network.clone(),
            addr_type: a.addr_type.clone(),
            value: a.value.clone(),
            label: a.label.clone(),
        }).collect();
        state.identity.lock_after_minutes = self.lock_after_minutes;
    }

    /// What only a program's start does with the loaded config: the presets taken from the settings
    /// and the identity's saved fields (the key opens in [`Self::open_identity`]). Never run for a
    /// change made elsewhere mid-session.
    #[cfg(feature = "native")]
    fn apply_start_up(&self, state: &mut crate::gui::GuiState) {
        // The play mode's preset (task #50): the creative (free resources) flag from the mode --
        // GuiState defaults that flag to true (early-dev posture), so a Normal-mode player must get
        // survival from frame 0, not from the first bridge tick. Inside Creative/Dev the Inventory
        // page's Creative toggle stays a live fine-tune on top of this preset.
        state.player.creative_mode = self.play_mode.allows(Capability::FreeResources);
        // The solo start a relaunch keeps (first-hour audit 2026-10-04, Blocker 1 and Friction
        // 10). A home pairing plays SOLO, so whatever takes the player into the world after a
        // relaunch (Esc, the hub's Enter World, Play) keeps them in their own home and the join
        // gate out of the shared world, as Play's replay of the pairing always did
        // (`GuiState::apply_last_pairing`). `copresence_solo` itself is never saved: the step-outs
        // for Dev travel set it for a moment, and the pairing is the player's own choice. A
        // server pairing is shared, and no pairing at all (a config from before pairings, a rig's
        // fresh folder) keeps the shared default the copresence rigs rely on.
        state.world_people.copresence_solo = self.last_world.starts_with("home:");

        // Store encrypted key fields so they persist through save cycles
        state.identity.encrypted_private_key = self.encrypted_private_key.clone();
        state.identity.key_salt = self.key_salt.clone();
        state.identity.key_iterations = self.key_iterations;
        // v0.278.0 auto-unlock — pull mode + PIN-encrypted seed in.
        // Startup logic (see lib.rs) inspects state.auto_unlock_mode to
        // decide between silent keychain load / PIN modal / passphrase modal.
        state.identity.auto_unlock_mode = self.auto_unlock_mode;
        state.identity.pin_encrypted_seed = self.pin_encrypted_seed.clone();
        state.identity.pin_salt = self.pin_salt.clone();
        state.identity.identity_restore_dismissed_ms = self.identity_restore_dismissed_ms;
        // Full-PQ: Kyber/Dilithium re-derive from the seed — nothing to load.
    }

    /// Open the identity at a program's start, the way the person chose it unlocks: a key from
    /// before passphrases, or one remembered on this device, opens without asking; Quick PIN and
    /// Always ask stay locked until the person types theirs. The base service opens it this way too
    /// (src/base/unlock.rs), and its tool windows take the key it holds instead ([`Self::apply_held`]).
    /// `store` is this device's key store ([`Self::apply_to_gui_state`]); the tests stand one in.
    #[cfg(feature = "native")]
    fn open_identity(&self, store: &mut impl humanity_core::auto_unlock::SecretStore, state: &mut crate::gui::GuiState) {
        // Key handling: default to limited mode (no passphrase prompt on startup).
        // Users can unlock their key later from Settings > Account.
        // This ensures zero-friction startup for new and returning users.
        if self.needs_key_migration() {
            // Parse the legacy hex key into bytes silently (available in memory)
            // hex::decode refuses odd lengths and anything not hex; cutting the text two bytes at a
            // time could fall inside a character, or past the end, and panic at start-up (BUG-340).
            if let Ok(bytes) = hex::decode(&self.private_key_hex) {
                if bytes.len() == 32 {
                    state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&bytes);
                    log::info!("Legacy plaintext key loaded into memory (encrypt via Settings)");
                    // Full-PQ: derive Dilithium identity + Kyber DM key from
                    // the seed so a legacy-key launch is DM-capable from the
                    // first auto-connect (advertises kyber_public).
                    state.apply_pq_identity();
                }
            }
        } else if self.holds_account() {
            // v0.278.0 auto-unlock: honor the user's mode choice on startup.
            // Default (AlwaysPrompt) preserves the pre-v0.278 behavior — no
            // modal, user clicks Unlock when they need signing.
            use humanity_core::auto_unlock::{self as au, AutoUnlockMode, StartUp};
            // The `profile_public_key` is the Dilithium hex identity; public_key_hex holds it in
            // the config.
            let identity = self.public_key_hex.as_str();
            if self.auto_unlock_mode.wants_startup_unlock() && identity.is_empty() {
                log::warn!("Auto-unlock ({:?}): no public_key_hex in config; skipping silent unlock", self.auto_unlock_mode);
            } else {
                // Ask the key store what it holds for the saved mode. A mode whose secret is gone
                // (the entry cleared, a new device, OS reinstall, or on a phone a remembered file
                // whose key this phone's key store lacks) is not remembered any more: the app
                // treats it as Always ask, so Settings shows that and Remember or Quick PIN works
                // again in one click, instead of claiming a remembered key it cannot use (the
                // review's finding 3, 2026-11-20). A store that could not be asked leaves the
                // mode alone; the passphrase unlocks either way.
                let report = au::start_up(store, self.auto_unlock_mode, identity);
                // Start-up also forgets what the other modes still keep (a forget that failed
                // before, a switch cut short), so a failure does not end with the app; one it
                // still cannot forget is said in Settings, with Try again (the second review).
                if let Err(e) = &report.leftovers {
                    log::warn!("unlock on launch: another mode's secret could not be forgotten at start-up: {}", e.details());
                    state.identity.unlock_alert = Some(e.words_key());
                }
                match (self.auto_unlock_mode, report.found) {
                    (_, StartUp::Nothing) => {
                        log::info!("Encrypted key found; running in limited mode (unlock via Settings)");
                    }
                    (AutoUnlockMode::Keychain, StartUp::Loaded(mut seed)) => {
                        state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&seed);
                        humanity_core::platform::key_wrap::wipe(&mut seed);
                        state.apply_pq_identity();
                        log::info!("Auto-unlock (Keychain): seed loaded from OS keychain — silent unlock OK");
                    }
                    (_, StartUp::Loaded(mut device_key)) => {
                        // Quick PIN: the device key is there. Don't unlock automatically: the
                        // PIN modal is queued by the UI layer (chat unlock button + Settings) so
                        // no modal pops over the splash. The seed stays locked until the PIN.
                        humanity_core::platform::key_wrap::wipe(&mut device_key);
                        log::info!("Auto-unlock (KeychainPin): waiting for user PIN entry");
                    }
                    // No passphrase was ever set, so nothing else opens it: the mode stays (the
                    // account is not gone from the settings, and a key store that answers again
                    // opens it), and the screens say what brings it back: its 24 words.
                    (_, StartUp::Forgotten) if self.kept_by_device_alone() => {
                        log::warn!("Auto-unlock (Keychain): this computer's key store no longer holds the account's key, and it has no passphrase");
                        state.identity.unlock_alert = Some("unlock.key_gone");
                    }
                    (_, StartUp::Failed(e)) if self.kept_by_device_alone() => {
                        log::warn!("Auto-unlock (Keychain): the key store could not be asked: {e}. The account has no passphrase to fall back to");
                        state.identity.unlock_alert = Some("unlock.store_closed");
                    }
                    (mode, StartUp::Forgotten) => {
                        log::warn!("Auto-unlock ({mode:?}): the key store holds nothing for it; treating it as Always ask");
                        state.identity.auto_unlock_mode = AutoUnlockMode::AlwaysPrompt;
                        state.identity.pin_encrypted_seed.clear();
                        state.identity.pin_salt.clear();
                    }
                    (mode, StartUp::Failed(e)) => {
                        // Platform-level failure (no keychain backend, permissions denied, a
                        // locked keyring). Graceful degrade: unlock via Settings.
                        log::warn!("Auto-unlock ({mode:?}): keychain load failed: {e}. Falling back to passphrase mode.");
                    }
                }
            }
        }
        // passphrase_needed stays false — no modal on startup
    }
}

/// The settings store (2026-12-14; docs/design/base-service.md, section 8, prep A, seam 2): the ONE
/// way the app writes its settings to config.json. Every settings change saves through these two.
/// `tests/settings_persistence_lint.rs` keeps every other writer out.
///
/// ONE WRITER (rung 1 piece 1b, 2026-12-15). When the base service runs, it alone writes config.json:
/// two programs each writing the whole file would undo each other's changes. So a program with a
/// writer routed to it ([`route_settings_saves`]: the game started by the base service, and the base
/// service's own tool windows) sends only what changed since it last knew the file, as a merge patch
/// (RFC 7396, [`humanity_core::merge_patch`]); the base service applies it to the file as it is on disk
/// ([`write_settings_patch`]) and passes it on to its other programs, which take it ([`take_settings`]).
/// A program with no writer (a rig's game, `--play` on its own, the phone) writes the file itself, as
/// it always did.
impl crate::gui::GuiState {
    /// Save the settings now, waiting for the disk: for a choice that must be on disk before the
    /// next step (the account erased, a server joined, the identity stored).
    pub fn save_settings(&self) {
        self.save_settings_how(true);
    }

    /// Save the settings on the save writer's thread, never waiting for the disk, in order with every
    /// other save ([`AppConfig::save_soon`]): the frame's settings changes (engine/frame_tail.rs).
    pub fn save_settings_soon(&self) {
        self.save_settings_how(false);
    }

    fn save_settings_how(&self, now: bool) {
        let cfg = self.prefs.settings.preview.own_kept(AppConfig::from_gui_state(self));
        // What changed since this program last knew the file, remembered as known whichever way it
        // is written (a writer routed later is then sent only what changes after).
        let change = self.prefs.settings_known.change_to(&cfg);
        if let Some(writer) = settings_writer() {
            // The protected setup has its own file beside config.json and no patch carries it: the
            // game, which loaded it at its start and holds the Settings page that changes it, still
            // writes it itself when it changed, a gap rung 2 closes. No other program does: a tool
            // window could hold a setup older than one the game has just saved, and the base
            // service's own unlock never loaded it at all (it would write the lock as off).
            if self.prefs.settings_known.holds_protected_setup {
                if let Some(setup) = cfg.protected_setup.as_ref().filter(|s| **s != AppConfig::load_protected_setup()) {
                    save_order::write(save_order::next_number(), &AppConfig::config_path(), &save_order::Prepared { json: None, setup: Some(setup.clone()) });
                }
            }
            let Some(patch) = change else {
                return; // nothing changed: nothing to send
            };
            match writer.write(SettingsPatch { patch, origin: self.prefs.settings_known.origin }, now) {
                Ok(()) => return,
                Err(e) => {
                    // The base service went away: this program is now the only one left to write.
                    log::warn!("settings: the base service did not take a change ({e}); this program writes config.json itself from now on");
                    route_settings_saves(None, "the base service went away");
                }
            }
        }
        if now {
            cfg.save();
        } else {
            cfg.save_soon();
        }
    }
}

/// One settings change handed to the one writer (piece 1b).
#[derive(Debug, Clone, PartialEq)]
pub struct SettingsPatch {
    /// What changed: a merge patch (RFC 7396) against the settings the program last knew.
    pub patch: serde_json::Value,
    /// Which of the base service's windows made it ([`SettingsKnown::origin`]; 0 for the game), so
    /// the change is passed on to every other program and window, not back to its own.
    pub origin: u64,
}

/// The one writer of config.json when the base service runs (piece 1b): in the game, the base service
/// over the pipe (src/engine/base_line.rs); in the base service, its own writer thread (src/base/).
pub trait SettingsWriter: Send + Sync {
    /// Hand over a change. `wait`: return once config.json holds it (`save_settings`); otherwise in
    /// order with every other change, without waiting (`save_settings_soon`). An Err means it never
    /// reached the writer, and the store writes the file itself.
    fn write(&self, change: SettingsPatch, wait: bool) -> Result<(), String>;
    /// Wait until every change handed over is written (the exit, [`flush_saves`]).
    fn flush(&self);
}

/// The writer this program's settings go to, if another holds config.json ([`route_settings_saves`]).
static SETTINGS_WRITER: std::sync::RwLock<Option<std::sync::Arc<dyn SettingsWriter>>> = std::sync::RwLock::new(None);

/// Send this program's settings saves to `writer` (None: write config.json itself again), for the rest
/// of the process or until routed again; `why` goes in the log.
pub fn route_settings_saves(writer: Option<std::sync::Arc<dyn SettingsWriter>>, why: &str) {
    let to = if writer.is_some() { "sent to the one writer" } else { "written by this program" };
    *SETTINGS_WRITER.write().unwrap_or_else(|e| e.into_inner()) = writer;
    log::info!("settings: saves are {to} ({why})");
}

fn settings_writer() -> Option<std::sync::Arc<dyn SettingsWriter>> {
    SETTINGS_WRITER.read().unwrap_or_else(|e| e.into_inner()).clone()
}

/// What config.json held, as this program last knew it (piece 1b): set when the program loads its
/// settings, moved on by every save and by every change taken from another program. A save sends the
/// difference between this and the settings now, so it carries this program's changes alone.
#[derive(Default)]
pub struct SettingsKnown {
    /// The file's settings as JSON, in the form a save writes (a rig's low impact left out); None
    /// until loaded.
    known: std::sync::Mutex<Option<serde_json::Value>>,
    /// Which of the base service's windows this program's settings are (set as the window opens), so
    /// a change it makes is not passed back to it; 0 for the game and every program with one window.
    pub origin: u64,
    /// This program loaded the protected setup at its start and owns its file: the game alone
    /// (engine_boot.rs sets it). A save routed to the one writer writes that file only then.
    pub holds_protected_setup: bool,
}

impl SettingsKnown {
    /// Remember `cfg` as what config.json holds (the program loaded it).
    pub fn set(&self, cfg: &AppConfig) {
        *self.known.lock().unwrap_or_else(|e| e.into_inner()) = cfg.saved_value();
    }

    /// The change from what was known to `cfg` as a merge patch, remembering `cfg` as known; None
    /// when nothing changed. Never loaded: the whole of `cfg` (every key, as a whole-file save writes).
    fn change_to(&self, cfg: &AppConfig) -> Option<serde_json::Value> {
        let now = cfg.saved_value()?;
        let mut known = self.known.lock().unwrap_or_else(|e| e.into_inner());
        let patch = match known.as_ref() {
            Some(was) => humanity_core::merge_patch::diff(was, &now),
            None => Some(now.clone()),
        };
        *known = Some(now);
        patch
    }

    /// Forget what config.json held, so the next save sends every key: the game reached a base service
    /// it had not sent its settings to (base service piece 1f step 1: one started again after the last
    /// went away, perhaps with changes it never wrote).
    pub fn forget(&self) {
        *self.known.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    /// A change made elsewhere, taken: what is known follows it, so the next save does not send it back
    /// (nor undo it).
    fn took(&self, patch: &serde_json::Value) {
        if let Some(known) = self.known.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            humanity_core::merge_patch::apply(known, patch);
        }
    }
}

impl AppConfig {
    /// The settings as a save writes them, as JSON: what this run laid over them taken back out
    /// ([`Self::stripped`]), the fields no settings save writes left out (`skip_serializing`).
    pub(crate) fn saved_value(&self) -> Option<serde_json::Value> {
        self.stripped().or_else(|| serde_json::to_value(self).ok())
    }

    /// The settings without a rig's low impact (engine::low_impact) and without everything at its best
    /// (gui/graphics_presets.rs). None: neither is on, and they are saved as they are.
    fn stripped(&self) -> Option<serde_json::Value> {
        let light = crate::engine::low_impact::strip_for_save(self);
        if !self.best_laid.on {
            return light;
        }
        let now = serde_json::to_value(self).ok()?;
        let mut out = light.unwrap_or_else(|| now.clone());
        self.best_laid.take_out(&now, &mut out);
        Some(out)
    }
}

/// Take a change another program made to the settings (piece 1b: a tool window's, the tray's, passed
/// on by the base service): the patched settings go into the running program as its start puts them
/// ([`AppConfig::apply_settings`]), every setting the patch does not name stays as this program holds
/// it (its own changes not yet saved included), and the frame applies them as it applies the
/// Settings page's (`settings_dirty`), whose save then finds nothing to send.
#[cfg(feature = "native")]
pub fn take_settings(state: &mut crate::gui::GuiState, patch: &serde_json::Value) {
    if change_settings(state, patch) {
        state.prefs.settings_known.took(patch);
        let keys: Vec<&str> = patch.as_object().map(|o| o.keys().map(String::as_str).collect()).unwrap_or_default();
        log::info!("settings: took a change another program made ({})", keys.join(", "));
    }
}

/// The settings as this program holds them, by config.json's names, to look at: never to save (what a run
/// laid over them is still in it).
#[cfg(feature = "native")]
pub fn settings_now(state: &crate::gui::GuiState) -> Option<serde_json::Value> {
    serde_json::to_value(AppConfig::from_gui_state(state)).ok()
}

/// The same with what everything at its best laid over them taken out again: the person's own settings.
#[cfg(feature = "native")]
pub fn settings_own(state: &crate::gui::GuiState) -> Option<serde_json::Value> {
    let cfg = AppConfig::from_gui_state(state);
    let now = serde_json::to_value(&cfg).ok()?;
    let mut own = now.clone();
    cfg.best_laid.take_out(&now, &mut own);
    Some(own)
}

/// Put `patch` over a running program's settings, as its start puts them. False: it does not read as
/// settings, and nothing changed. The next save sends it on.
#[cfg(feature = "native")]
pub fn change_settings(state: &mut crate::gui::GuiState, patch: &serde_json::Value) -> bool {
    // The settings as this program holds them now, a rig's low impact kept and what everything at its
    // best laid over them taken out (it is laid over again as they are applied), with the change over them.
    let cfg = AppConfig::from_gui_state(state);
    let Ok(held) = serde_json::to_value(&cfg) else {
        return false;
    };
    let mut now = held.clone();
    cfg.best_laid.take_out(&held, &mut now);
    humanity_core::merge_patch::apply(&mut now, patch);
    match serde_json::from_value::<AppConfig>(now) {
        Ok(cfg) => {
            let names = |key: &str| patch.get(key).is_some();
            // What the round trip through the file would lose, kept unless the change names it: a mute
            // of this session alone is never saved (gui/bottom_strip/mute.rs, `kept`).
            let session_mute = state.calls.wip_mute.clone().filter(|m| m.until.is_none());
            cfg.apply_settings(state);
            if !names("wip_mute") && session_mute.is_some() {
                state.calls.wip_mute = session_mute;
            }
            // The start only adds saved servers (to an empty list); a server removed elsewhere goes
            // here too, or this program's next save would put it back.
            if names("saved_servers") {
                state.chat.chat_servers.retain(|cs| cfg.saved_servers.iter().any(|s| s.url == cs.url));
            }
            state.prefs.settings_dirty = true;
            true
        }
        Err(e) => {
            log::warn!("settings: a change was not taken (it does not read as settings: {e})");
            false
        }
    }
}

/// The base service's half of the one writer (piece 1b): apply `patch` to config.json as it is on disk
/// now, so a change made since (a person's Notepad edit, another program's patch) stays, and write it
/// whole or not at all. Called only from the base service's one writer thread, which keeps the changes
/// in order (and from the game once the base service has gone away, when it is the only writer left).
pub fn write_settings_patch(patch: &serde_json::Value) -> Result<(), String> {
    write_settings_patch_at(&AppConfig::config_path(), patch)
}

/// [`write_settings_patch`] at `path`. A file that is not there, or does not read as JSON settings,
/// is patched from the defaults, as a program starting with it would have read it; one that cannot be
/// read at all is left alone.
pub fn write_settings_patch_at(path: &std::path::Path, patch: &serde_json::Value) -> Result<(), String> {
    let defaults = || serde_json::from_str::<AppConfig>("{}").ok().and_then(|c| c.saved_value()).unwrap_or_else(|| serde_json::json!({}));
    let mut doc = match std::fs::read_to_string(path) {
        Ok(text) => match serde_json::from_str::<serde_json::Value>(&text) {
            Ok(v) if v.is_object() => v,
            _ => {
                log::warn!("settings: {} does not read as settings; the change is written over the defaults", path.display());
                defaults()
            }
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => defaults(),
        Err(e) => return Err(format!("{} could not be read: {e}", path.display())),
    };
    humanity_core::merge_patch::apply(&mut doc, patch);
    let json = serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?;
    // A save that empties the desktop identity keeps the file it replaces (BUG-443).
    identity_kept::keep_if_dropped(path, &json);
    humanity_core::atomic_write::write_atomic(path, json.as_bytes()).map_err(|e| format!("{} could not be written: {e}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod play_mode_tests {
    //! Guard the play-mode permission surface (task #50). The truth table IS
    //! the spec: if a gate ever needs a different answer, change the table
    //! here deliberately, in the same commit as the gate.
    use super::*;

    #[test]
    fn mode_capability_truth_table() {
        use Capability::*;
        use PlayMode::*;
        // (mode, capability, allowed) -- the WHOLE permission surface,
        // exhaustively: 3 modes x 5 capabilities.
        let table = [
            // Normal: survival. Only building your own home.
            (Normal, HomesteadEditing, true),
            (Normal, FreeResources, false),
            (Normal, DevTools, false),
            (Normal, Cheats, false),
            (Normal, ShipStructureEditing, false),
            // Creative: free materials, still homestead-scoped, no dev tools.
            (Creative, HomesteadEditing, true),
            (Creative, FreeResources, true),
            (Creative, DevTools, false),
            (Creative, Cheats, false),
            (Creative, ShipStructureEditing, false),
            // Dev: everything (the operator building the mothership).
            (Dev, HomesteadEditing, true),
            (Dev, FreeResources, true),
            (Dev, DevTools, true),
            (Dev, Cheats, true),
            (Dev, ShipStructureEditing, true),
            // Only Dev writes the build editor's edits to the shared data files
            // (2026-10-04); Normal and Creative keep them in the character's save.
            (Normal, DefaultHomeAuthoring, false),
            (Creative, DefaultHomeAuthoring, false),
            (Dev, DefaultHomeAuthoring, true),
        ];
        for (mode, cap, want) in table {
            assert_eq!(
                play_mode_allows(mode, cap),
                want,
                "play_mode_allows({mode:?}, {cap:?}) should be {want}"
            );
            // The method must never drift from the free function.
            assert_eq!(mode.allows(cap), want);
        }
    }

    /// THE SHIP'S STRUCTURE IS THE DEV MODE'S ONLY OFFLINE (ship homes increment 5, 2026-10-05):
    /// in a shared world the ship is the server's, so `ship_editing_allowed` turns whole-ship
    /// editing (and building outside your own plot) off there even in Dev; offline, Dev keeps it.
    /// Normal and Creative never had it, in a shared world or out of one. `ship_editing_for` asks
    /// the same of a session: its play mode and `copresence_active`.
    ///
    /// Seen red 2026-10-05 with today's mode-only gate (`ship_editing_allowed` returning
    /// `mode.allows(ShipStructureEditing)`): "ship_editing_allowed(Dev, in a shared world: true)
    /// should be false".
    #[test]
    fn ship_editing_in_and_out_of_a_shared_world() {
        use PlayMode::*;
        // (mode, in a shared world, allowed)
        let table = [
            (Dev, false, true),
            (Dev, true, false),
            (Normal, false, false),
            (Normal, true, false),
            (Creative, false, false),
            (Creative, true, false),
        ];
        for (mode, joined, want) in table {
            assert_eq!(
                ship_editing_allowed(mode, joined),
                want,
                "ship_editing_allowed({mode:?}, in a shared world: {joined}) should be {want}"
            );
            let mut gui = crate::gui::GuiState::default();
            gui.prefs.settings.play_mode = mode;
            gui.world_people.copresence_active = joined;
            assert_eq!(ship_editing_for(&gui), want, "ship_editing_for({mode:?}, copresence_active {joined}) should be {want}");
        }
    }

    /// A FRESH INSTALL STARTS IN NORMAL MODE, AND KEEPS ITS PROGRESS BETWEEN LAUNCHES (the
    /// operator's decision of 2026-10-04, the first-hour audit's recommendation he accepted:
    /// "switch fresh installs to Normal mode with progress kept, and pin Dev in the test rigs.
    /// Your own saved settings keep Dev, so your dev workflow doesn't change."). This was the
    /// tripwire written for the flip (`default_is_dev_pre_launch`); it now pins the default in
    /// every place a fresh install takes its settings from: the enum, a config read from an empty
    /// file or from one written before either field existed, and GuiState's defaults, which a
    /// fresh install keeps as they are because there is no config.json to apply
    /// (`AppConfig::load_if_exists`). The rigs pin their own (scripts/lib/rig-gameplay.js).
    ///
    /// Seen red 2026-10-05 on the defaults before the flip: "left: Dev, right: Normal" (the enum),
    /// and with only the enum flipped, "a fresh install keeps its progress between launches".
    #[test]
    fn a_fresh_install_is_normal_with_progress_kept() {
        assert_eq!(PlayMode::default(), PlayMode::Normal);
        let empty = AppConfig::default();
        assert_eq!(empty.play_mode, PlayMode::Normal);
        assert!(!empty.fresh_world_each_launch, "a fresh install keeps its progress between launches");
        // A config written before play_mode (v0.799) or the fresh-home switch existed reads the
        // same: no compatibility default is kept for the old one (nobody plays yet, CLAUDE.md).
        let minimal = r#"{"server_url":"","user_name":"","public_key_hex":"","completed_onboarding":false}"#;
        let old: AppConfig = serde_json::from_str(minimal).unwrap();
        assert_eq!(old.play_mode, PlayMode::Normal);
        assert!(!old.fresh_world_each_launch);
        // No config.json at all: GuiState's own defaults are what the game runs with.
        let gui = crate::gui::GuiState::default();
        assert_eq!(gui.prefs.settings.play_mode, PlayMode::Normal);
        assert!(!gui.prefs.settings.fresh_world_each_launch, "GuiState keeps progress between launches by default");
        assert!(!gui.player.creative_mode, "Normal mode starts with no free resources");
    }

    /// THE OPERATOR'S OWN SETUP KEEPS DEV: his config.json holds "play_mode": "Dev" and
    /// "fresh_world_each_launch": true explicitly (read, never written, 2026-10-04), so the flip of
    /// the defaults must leave both alone through a load (apply) and a save (from GuiState back to
    /// the file), with the free resources Dev gives.
    ///
    /// Seen red 2026-10-05 by breaking the apply on purpose (apply_to_gui_state setting
    /// `fresh_world_each_launch = false` instead of the file's value): "the fresh-home switch
    /// comes through a load".
    ///
    /// The server is the official one, as in his file (read 2026-10-05). It was `""` here, a
    /// stand-in the load used to replace with the official server; since BUG-160's second fix
    /// an empty saved address is no server and stays so, which is not what this test is about.
    ///
    /// Seen red 2026-12-23 with the pick not read back: "which home the Dev mode stands on the plot comes
    /// through a load".
    #[test]
    fn a_config_holding_dev_and_the_default_home_keeps_them_through_a_load_and_a_save() {
        let json = r#"{"server_url":"https://united-humanity.us","user_name":"","public_key_hex":"","completed_onboarding":true,"play_mode":"Dev","fresh_world_each_launch":true,"dev_own_home":true}"#;
        let cfg: AppConfig = serde_json::from_str(json).unwrap();
        assert_eq!(cfg.play_mode, PlayMode::Dev);
        assert!(cfg.fresh_world_each_launch);
        let mut gui = crate::gui::GuiState::default();
        cfg.apply_to_gui_state(&mut gui);
        assert_eq!(gui.prefs.settings.play_mode, PlayMode::Dev, "the Dev mode comes through a load");
        assert!(gui.prefs.settings.fresh_world_each_launch, "the fresh-home switch comes through a load");
        assert!(gui.prefs.settings.dev_own_home, "which home the Dev mode stands on the plot comes through a load");
        assert!(gui.player.creative_mode, "the Dev mode gives free resources");
        assert_eq!(gui.servers.server_url, crate::gui::OFFICIAL_SERVER, "the server comes through a load");
        let saved = serde_json::to_string_pretty(&AppConfig::from_gui_state(&gui)).unwrap();
        assert!(saved.contains("\"play_mode\": \"Dev\""), "the save writes the Dev mode");
        assert!(saved.contains("\"fresh_world_each_launch\": true"), "the save writes the fresh-home switch");
        assert!(saved.contains("\"dev_own_home\": true"), "the save writes which home stands in the Dev mode");
        assert!(saved.contains("\"server_url\": \"https://united-humanity.us\""), "the save writes the server");
        let back: AppConfig = serde_json::from_str(&saved).unwrap();
        assert_eq!(back.play_mode, PlayMode::Dev);
        assert!(back.fresh_world_each_launch);
    }

    #[test]
    fn play_mode_serde_round_trips_and_defaults() {
        for m in PlayMode::ALL {
            let json = serde_json::to_string(&m).unwrap();
            let back: PlayMode = serde_json::from_str(&json).unwrap();
            assert_eq!(m, back, "PlayMode must survive a config round-trip");
        }
        // The serialized form is the variant NAME (the operator's file says "Dev").
        assert_eq!(serde_json::to_string(&PlayMode::Dev).unwrap(), "\"Dev\"");
    }

    #[test]
    fn nav_display_mode_survives_a_config_round_trip() {
        use crate::gui::NavDisplayMode;
        // The whole point of v0.1066: the choice must come back after a
        // restart. Web has persisted it since v0.859; native did not.
        for m in [NavDisplayMode::Both, NavDisplayMode::IconOnly, NavDisplayMode::TextOnly] {
            let json = serde_json::to_string(&m).unwrap();
            let back: NavDisplayMode = serde_json::from_str(&json).unwrap();
            assert_eq!(m, back, "NavDisplayMode must survive a config round-trip");
        }
        // A pre-v0.1066 config has no nav_display_mode field: serde(default)
        // must fill in Both (icon + text), which is what those users see today
        // and what the operator wants for the screenshots he shares.
        let minimal = r#"{"server_url":"","user_name":"","public_key_hex":"","completed_onboarding":false}"#;
        let cfg: AppConfig = serde_json::from_str(minimal).unwrap();
        assert_eq!(cfg.nav_display_mode, NavDisplayMode::Both);
        // A choice is kept, for every bar and the four corners' columns at once (13.36).
        use crate::gui::GuiState;
        let mut state = GuiState::default();
        for mode in [NavDisplayMode::Both, NavDisplayMode::IconOnly, NavDisplayMode::TextOnly] {
            state.shell.nav.display = mode;
            let json = serde_json::to_string(&AppConfig::from_gui_state(&state)).unwrap();
            let back: AppConfig = serde_json::from_str(&json).unwrap();
            let mut fresh = GuiState::default();
            back.apply_to_gui_state(&mut fresh);
            assert_eq!(fresh.shell.nav.display, mode);
        }
    }

    #[test]
    fn hint_display_survives_a_config_round_trip() {
        use crate::gui::HintDisplay;
        // v0.1116: the Settings hint-display choice must come back after a
        // restart. Serialized by variant NAME, so it stays valid even if the
        // enum's variants are reordered later.
        for m in HintDisplay::ALL {
            let json = serde_json::to_string(&m).unwrap();
            let back: HintDisplay = serde_json::from_str(&json).unwrap();
            assert_eq!(m, back, "HintDisplay must survive a config round-trip");
        }
        // The serialized form is the stable variant name, not a discriminant.
        assert_eq!(serde_json::to_string(&HintDisplay::Asked).unwrap(), "\"Asked\"");
        assert_eq!(serde_json::to_string(&HintDisplay::Always).unwrap(), "\"Always\"");
        assert_eq!(serde_json::to_string(&HintDisplay::Off).unwrap(), "\"Off\"");
        // No word for it, and a word for none of the choices (the old "Full"): what the app comes with,
        // and the rest of the file is read.
        for kept in ["", r#","hint_display":"Full""#] {
            let text = format!(r#"{{"server_url":"https://a.example","user_name":"","public_key_hex":"","completed_onboarding":false{kept}}}"#);
            let cfg: AppConfig = serde_json::from_str(&text).unwrap();
            assert_eq!((cfg.hint_display, cfg.server_url.as_str()), (HintDisplay::Asked, "https://a.example"));
        }
    }

    #[test]
    fn settings_that_used_to_vanish_now_round_trip() {
        // These seven had working controls that took effect immediately and
        // then silently reverted on the next launch (audit 2026-07-30). The
        // online status flag is the sharp one: someone who made themselves
        // private came back public with no indication it had happened. (The
        // profile_visible flag this test also held was removed 2026-11-03,
        // BUG-235: it round-tripped faithfully and nothing ever read it, so
        // "a private profile must STAY private" passed while no profile was
        // ever private. tests/settings_used_lint.rs now catches that shape.)
        let minimal = r#"{"server_url":"","user_name":"","public_key_hex":"","completed_onboarding":false}"#;
        let old: AppConfig = serde_json::from_str(minimal).unwrap();
        // Defaults must match Settings::default() in src/gui/mod.rs so an
        // existing install sees no behaviour change on upgrade.
        // Online status is the one exception (BUG-240, 2026-11-03): hidden until a choice, as
        // every server keeps a new member. A choice made is in the file (below, and
        // privacy::tests::a_choice_already_made_loads_as_it_was).
        assert!(!old.online_status_visible, "online status is hidden until the person chooses");
        assert_eq!(old.font_size, 100.0, "the size of everything starts at the designed size (percent)");
        assert_eq!(old.render_distance, 500.0);
        assert_eq!(old.water_detail_depth, 20.0);
        assert!(!old.lights_tiled);
        assert!(old.onboarding_quest_progress.is_empty());

        // And a non-default choice must survive a write/read cycle.
        let mut c = old.clone();
        c.online_status_visible = false;
        c.font_size = 150.0;
        c.onboarding_quest_progress.insert("water:collect-rain".into(), true);
        let json = serde_json::to_string(&c).unwrap();
        let back: AppConfig = serde_json::from_str(&json).unwrap();
        assert!(!back.online_status_visible, "hidden online status must STAY hidden");
        // Both ways, now that hidden is also the default (BUG-240): a choice to be seen survives.
        c.online_status_visible = true;
        let seen: AppConfig = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert!(seen.online_status_visible, "a choice to be seen online must STAY seen");
        assert_eq!(back.font_size, 150.0);
        assert_eq!(back.onboarding_quest_progress.get("water:collect-rain"), Some(&true));

        // A config written before a field's removal still carries it (BUG-235's profile_visible;
        // the two single address fields for tips, 2026-12-15): it loads, the field is ignored (no
        // compatibility code, CLAUDE.md), and the next save drops it.
        let with_old_field = r#"{"server_url":"","user_name":"","public_key_hex":"","completed_onboarding":false,"profile_visible":false,"online_status_visible":false,"donate_solana_address":"So1anaExample","donate_btc_address":"bc1qexample"}"#;
        let loaded: AppConfig = serde_json::from_str(with_old_field).expect("an old config with removed fields still loads");
        assert!(!loaded.online_status_visible, "the settings beside it still load");
        let saved = serde_json::to_string(&loaded).unwrap();
        for gone in ["profile_visible", "donate_solana_address", "donate_btc_address"] {
            assert!(!saved.contains(gone), "the next save drops {gone}");
        }
    }

    /// THE VIDEO VOLUME CHOICES SURVIVE A RESTART (2026-11-06): the last volume a video was left
    /// at, the choice of where a new video starts and its set volume, and "Even out loudness" off,
    /// written by `from_gui_state` and given back by `apply_to_gui_state`, through the JSON a
    /// restart reads; and a config that predates them starts at the defaults (my last volume, full,
    /// levelling on). On this thread's own choice (`use_on_this_thread`), so no other test sees it.
    /// RED first: with `video_last_volume` written as the default 1.0 instead of the last volume,
    /// "the remembered volume survives a restart" failed (left: 1.0, right: 0.3).
    #[test]
    fn the_video_volume_choices_survive_a_restart() {
        use humanity_core::audio::start_volume::{self as sv, StartAt};
        sv::use_on_this_thread(StartAt::Last, 1.0, 1.0);
        sv::note_volume(0.3);
        sv::set_choice(StartAt::Set, 0.05);
        let mut gui = crate::gui::GuiState::default();
        gui.prefs.settings.even_loudness = false;
        let saved = serde_json::to_string_pretty(&AppConfig::from_gui_state(&gui)).unwrap();
        // The restart: the app's own choice back at its defaults, then the config read.
        sv::use_on_this_thread(StartAt::Last, 1.0, 1.0);
        let mut after = crate::gui::GuiState::default();
        serde_json::from_str::<AppConfig>(&saved).expect("the config loads").apply_to_gui_state(&mut after);
        assert_eq!(sv::last_volume(), 0.3, "the remembered volume survives a restart");
        assert_eq!(sv::choice(), (StartAt::Set, 0.05), "and the choice with its set volume");
        assert!(!after.prefs.settings.even_loudness, "Even out loudness off stays off");
        let old: AppConfig = serde_json::from_str(r#"{"server_url":"","user_name":"","public_key_hex":"","completed_onboarding":false}"#).unwrap();
        assert_eq!((old.video_start.as_str(), old.video_start_volume, old.video_last_volume, old.even_loudness), ("last", 1.0, 1.0, true), "an older config starts at the defaults");
    }

    /// A SOUND'S LEVEL SURVIVES A RESTART (Settings > Sound > Sound levels, 2026-11-06): the click
    /// turned down 6 dB and the crash up 3.5, written by `from_gui_state` and given back by
    /// `apply_to_gui_state` through the JSON a restart reads, come back as they were, and the click
    /// then plays at exactly 10^(-6/20) of its default; a sound never set is not in the file and
    /// plays at its default; a config that predates the setting starts with no levels. On this
    /// thread's own levels (`use_on_this_thread`), so no other test sees them. RED first
    /// (2026-11-06): with `sound_levels` written as an empty map instead of the held levels, "the
    /// level is in the config file" failed (no sound's level in it at all).
    #[test]
    fn a_sound_level_survives_a_restart() {
        use humanity_core::audio::sound_levels as sl;
        sl::use_on_this_thread(Default::default());
        sl::set_level("sfx.button_click", -6.0);
        sl::set_level("sfx.crash", 3.5);
        let saved = serde_json::to_string_pretty(&AppConfig::from_gui_state(&crate::gui::GuiState::default())).unwrap();
        assert!(saved.contains("\"sfx.button_click\": -6.0"), "the level is in the config file: {}", saved.lines().filter(|l| l.contains("sfx.")).collect::<Vec<_>>().join(" "));
        assert!(!saved.contains("sfx.door_open"), "a sound never set is not in the file");
        // The restart: no levels held, then the config read.
        sl::use_on_this_thread(Default::default());
        let mut after = crate::gui::GuiState::default();
        serde_json::from_str::<AppConfig>(&saved).expect("the config loads").apply_to_gui_state(&mut after);
        assert_eq!(sl::level_db("sfx.button_click"), -6.0, "the click's level survives a restart");
        assert_eq!(sl::level_db("sfx.crash"), 3.5, "and the crash's");
        assert!((20.0 * sl::gain("sfx.button_click").log10() + 6.0).abs() < 1e-9, "and moves the click by exactly -6 dB");
        assert_eq!(sl::gain("sfx.door_open"), 1.0, "a sound never set plays at its default");
        let old: AppConfig = serde_json::from_str(r#"{"server_url":"","user_name":"","public_key_hex":"","completed_onboarding":false}"#).unwrap();
        assert!(old.sound_levels.is_empty(), "an older config starts with no levels");
    }

    /// The readable-web opt-in (2026-09-16) must default OFF for a config
    /// that predates it, and a deliberate ON must survive save + load.
    /// Off-by-default is the privacy promise: nobody gets the app fetching
    /// web pages without having turned it on themselves.
    #[test]
    fn readable_web_defaults_off_and_round_trips() {
        let minimal = r#"{"server_url":"","user_name":"","public_key_hex":"","completed_onboarding":false}"#;
        let old: AppConfig = serde_json::from_str(minimal).unwrap();
        assert!(!old.readable_web, "an existing config must not gain in-app web fetching");
        assert!(!AppConfig::default().readable_web, "a fresh install starts with it off");

        let mut c = old.clone();
        c.readable_web = true;
        let json = serde_json::to_string(&c).unwrap();
        assert!(json.contains("\"readable_web\":true"), "the field is written: {json}");
        let back: AppConfig = serde_json::from_str(&json).unwrap();
        assert!(back.readable_web, "an opt-in must STAY on across a restart");

        // And the GUI legs agree: save from state, load into state.
        let mut state = crate::gui::GuiState::default();
        state.prefs.settings.readable_web = true;
        let saved = AppConfig::from_gui_state(&state);
        assert!(saved.readable_web);
        let mut fresh = crate::gui::GuiState::default();
        assert!(!fresh.prefs.settings.readable_web);
        saved.apply_to_gui_state(&mut fresh);
        assert!(fresh.prefs.settings.readable_web, "apply_to_gui_state must carry the opt-in");
    }

    /// How calls connect (10p): Private for a config written before the setting existed and for a
    /// fresh install; a chosen Direct mode and its public service survive a save and a load; a mode
    /// this app does not know reads as Private and does not spoil the rest of the config. Seen red
    /// 2026-10-22 with the load leg's `call_connection` line removed: "the chosen mode survives a
    /// restart".
    #[test]
    fn the_call_connection_starts_private_and_a_choice_survives_a_restart() {
        use crate::net::call_connection::CallConnection;
        let old: AppConfig = serde_json::from_str(r#"{"server_url":""}"#).unwrap();
        let mut fresh = crate::gui::GuiState::default();
        old.apply_to_gui_state(&mut fresh);
        assert_eq!(fresh.prefs.settings.call_connection, CallConnection::Private, "an old config is Private");
        let mut new_install = crate::gui::GuiState::default();
        AppConfig::default().apply_to_gui_state(&mut new_install);
        assert_eq!(new_install.prefs.settings.call_connection, CallConnection::Private, "a fresh install is Private");

        let mut state = crate::gui::GuiState::default();
        state.prefs.settings.call_connection = CallConnection::DirectPublicStun;
        state.prefs.settings.call_public_stun = "two".into();
        let json = serde_json::to_string(&AppConfig::from_gui_state(&state)).unwrap();
        assert!(json.contains("\"call_connection\":\"direct_public_stun\""), "the mode is written: {json}");
        let back: AppConfig = serde_json::from_str(&json).unwrap();
        let mut after = crate::gui::GuiState::default();
        back.apply_to_gui_state(&mut after);
        assert_eq!(after.prefs.settings.call_connection, CallConnection::DirectPublicStun, "the chosen mode survives a restart");
        assert_eq!(after.prefs.settings.call_public_stun, "two", "and the service chosen");

        let unknown: AppConfig = serde_json::from_str(r#"{"server_url":"x","call_connection":"by_carrier_pigeon"}"#).unwrap();
        assert_eq!(unknown.server_url, "x", "the rest of the config still loads");
        let mut s = crate::gui::GuiState::default();
        unknown.apply_to_gui_state(&mut s);
        assert_eq!(s.prefs.settings.call_connection, CallConnection::Private, "an unknown mode is Private");
    }

    /// "See and hear visitors" (Settings > Safety, 2027-01-01).
    #[test]
    fn see_visitors_starts_on_and_off_survives_a_restart() {
        let old: AppConfig = serde_json::from_str(r#"{"server_url":""}"#).unwrap();
        let mut state = crate::gui::GuiState::default();
        assert!(old.see_visitors && state.prefs.settings.see_visitors, "on until somebody switches it off");
        state.prefs.settings.see_visitors = false;
        let back: AppConfig = serde_json::from_str(&serde_json::to_string(&AppConfig::from_gui_state(&state)).unwrap()).unwrap();
        let mut fresh = crate::gui::GuiState::default();
        back.apply_to_gui_state(&mut fresh);
        assert!(!fresh.prefs.settings.see_visitors, "and then it stays off");
    }

    /// "Warnings on messages" (step F of blocking-and-safe-mode.md 10g): On for a config written
    /// before it existed, and a chosen Off survives a save and a load (the GUI state, the JSON and
    /// back). Seen red 2026-10-10 with `from_gui_state` writing `warnings_on_messages: true`: "the
    /// switch is written".
    #[test]
    fn warnings_on_messages_starts_on_and_off_survives_a_restart() {
        let old: AppConfig = serde_json::from_str(r#"{"server_url":""}"#).unwrap();
        assert!(old.warnings_on_messages, "on by default, old configs included");
        let mut state = crate::gui::GuiState::default();
        assert!(state.prefs.settings.warnings_on_messages, "on in a fresh app");
        state.prefs.settings.warnings_on_messages = false;
        let json = serde_json::to_string(&AppConfig::from_gui_state(&state)).unwrap();
        assert!(json.contains("\"warnings_on_messages\":false"), "the switch is written: {json}");
        let back: AppConfig = serde_json::from_str(&json).unwrap();
        let mut fresh = crate::gui::GuiState::default();
        back.apply_to_gui_state(&mut fresh);
        assert!(!fresh.prefs.settings.warnings_on_messages, "Off must STAY off across a restart");
    }

    /// The report dialog's outside help country (blocking-and-safe-mode.md 10e-ii): none for a
    /// config written before it existed, and a pick (a code, or "other" for Another country)
    /// survives a save and a load. Seen red 2026-10-10 with `apply_to_gui_state` not reading it:
    /// "the pick survives a restart" (the app opened on Another country again).
    #[test]
    fn the_outside_help_country_survives_a_restart() {
        let old: AppConfig = serde_json::from_str(r#"{"server_url":""}"#).unwrap();
        assert_eq!(old.outside_help_country, "", "nothing picked in an old config");
        for pick in ["GB", "other"] {
            let mut state = crate::gui::GuiState::default();
            state.prefs.settings.outside_help_country = pick.to_string();
            let json = serde_json::to_string(&AppConfig::from_gui_state(&state)).unwrap();
            let back: AppConfig = serde_json::from_str(&json).unwrap();
            let mut fresh = crate::gui::GuiState::default();
            back.apply_to_gui_state(&mut fresh);
            assert_eq!(fresh.prefs.settings.outside_help_country, pick, "the pick survives a restart");
        }
    }

    /// Files in messages (docs/design/files-showcase.md, the files section): the defaults for a
    /// config written before it existed, and every choice survives a save and a load. Seen red
    /// 2026-10-11 with `apply_to_gui_state` not reading it: "the choices survive a restart".
    #[test]
    fn files_in_messages_survives_a_restart() {
        use crate::net::files_policy::{AcceptFrom, FilesInMessages, ShowPictures};
        let old: AppConfig = serde_json::from_str(r#"{"server_url":""}"#).unwrap();
        assert_eq!(old.files_in_messages, FilesInMessages::default(), "the defaults in an old config");
        let mut state = crate::gui::GuiState::default();
        assert_eq!(state.prefs.settings.files_in_messages, FilesInMessages::default(), "the defaults in a fresh app");
        let chosen = FilesInMessages { accept_from: AcceptFrom::Nobody, show_pictures_from: ShowPictures::Nobody, attach_button: false, remove_details: false, kept_cap_mb: 7, accept_unsent: true, accept_chosen: true, accept_seen: [("https://one.example".to_string(), "nobody".to_string())].into(), pictures_on_mobile_data: crate::net::files_policy::MobileDataPictures::Load, voice_level: "clearer".to_string() };
        state.prefs.settings.files_in_messages = chosen.clone();
        let json = serde_json::to_string(&AppConfig::from_gui_state(&state)).unwrap();
        let back: AppConfig = serde_json::from_str(&json).unwrap();
        let mut fresh = crate::gui::GuiState::default();
        back.apply_to_gui_state(&mut fresh);
        assert_eq!(fresh.prefs.settings.files_in_messages, chosen, "the choices survive a restart");
    }

    /// Per-person controls (docs/design/per-person-controls.md): nothing chosen in a config written
    /// before them, and what the profile card chose for each person survives a save and a load,
    /// by identity. Seen red 2026-11-03 with `apply_to_gui_state` not reading it: "the choices for
    /// each person survive a restart".
    #[test]
    fn person_controls_survive_a_restart() {
        use crate::net::person_controls::{Controls, FilesChoice, Notices, PeopleControls};
        let old: AppConfig = serde_json::from_str(r#"{"server_url":""}"#).unwrap();
        assert_eq!(old.person_controls, PeopleControls::default(), "nothing chosen in an old config");
        let mut state = crate::gui::GuiState::default();
        state.prefs.settings.person_controls.set("me", "ann", Controls { notices: Notices::Nothing, files: FilesChoice::UpTo, files_mb: 25 });
        state.prefs.settings.person_controls.set("me", "ben", Controls { files: FilesChoice::Never, ..Default::default() });
        let chosen = state.prefs.settings.person_controls.clone();
        let json = serde_json::to_string(&AppConfig::from_gui_state(&state)).unwrap();
        let back: AppConfig = serde_json::from_str(&json).unwrap();
        let mut fresh = crate::gui::GuiState::default();
        back.apply_to_gui_state(&mut fresh);
        assert_eq!(fresh.prefs.settings.person_controls, chosen, "the choices for each person survive a restart");
        assert_eq!(fresh.prefs.settings.person_controls.get("me", "ann").mb(), 25);
    }

    /// THE GAMEPLAY LEVELS SURVIVE A SAVE AND A LOAD, AND AN OLD FILE READS AS THE DEFAULTS
    /// (2026-11-11, data/gameplay/levels.json): every level chosen in Settings > Gameplay is
    /// written to the config and read back after a restart; a config.json from before the levels
    /// (its old true/false switches, `body_heat_realistic` and its kin) loads, and every setting
    /// plays at its default. It replaced one round-trip test per switch.
    ///
    /// Seen red 2026-11-11 with `from_gui_state` writing an empty map: "the levels are written"
    /// (the JSON held `"gameplay":{}`).
    #[test]
    fn the_gameplay_levels_survive_a_save_and_a_load_and_an_old_file_reads_as_the_defaults() {
        let mut state = crate::gui::GuiState::default();
        assert_eq!(state.prefs.settings.level("body_heat"), "forgiving", "body heat starts Forgiving");
        assert_eq!(state.prefs.settings.level("death"), "simplified", "death starts Simplified");
        assert_eq!(state.prefs.settings.level("hostile_wildlife"), "off", "hostile wildlife starts off");
        // The garden's and the ship's levels too (2026-11-12): seen red 2026-11-12 before
        // data/gameplay/levels.json listed them: "garden_pests stays at realistic after a restart".
        let chosen = [
            ("body_heat", "off"),
            ("illness", "realistic"),
            ("animal_care", "off"),
            ("carry", "realistic"),
            ("walk_pace", "brisk"),
            ("animation", "simplified"),
            ("death", "off"),
            ("mining_drone", "off"),
            ("making", "realistic"),
            ("hostile_wildlife", "few"),
            ("garden_pests", "realistic"),
            ("pollination", "off"),
            ("soil_ph", "realistic"),
            ("picking", "off"),
            ("life_support", "realistic"),
        ];
        for (id, level) in chosen {
            state.prefs.settings.set_level(id, level);
        }
        let json = serde_json::to_string(&AppConfig::from_gui_state(&state)).unwrap();
        assert!(json.contains("\"body_heat\":\"off\"") && json.contains("\"walk_pace\":\"brisk\""), "the levels are written: {json}");
        let mut fresh = crate::gui::GuiState::default();
        serde_json::from_str::<AppConfig>(&json).unwrap().apply_to_gui_state(&mut fresh);
        for (id, level) in chosen {
            assert_eq!(fresh.prefs.settings.level(id), level, "{id} stays at {level} after a restart");
        }
        // A config.json written before the levels: its switches are not read, nothing fails.
        let mut old = serde_json::to_value(AppConfig::default()).unwrap();
        let o = old.as_object_mut().unwrap();
        o.remove("gameplay");
        for key in ["body_heat_realistic", "illness_realistic", "carry_realistic", "death_realistic", "drone_realistic", "walk_realistic", "anim_simplified", "hostile_wildlife"] {
            o.insert(key.to_string(), serde_json::Value::Bool(true));
        }
        // And the garden's and the ship's switches from before 2026-11-12.
        o.insert("pest_severity".to_string(), serde_json::json!(1.0));
        for (key, v) in [("soil_ph", false), ("pollination", false), ("picking_realistic", true), ("life_support_realistic", true)] {
            o.insert(key.to_string(), serde_json::Value::Bool(v));
        }
        let read: AppConfig = serde_json::from_value(old).expect("an old config.json still loads");
        let mut after = crate::gui::GuiState::default();
        read.apply_to_gui_state(&mut after);
        assert_eq!(after.prefs.settings.level("body_heat"), "forgiving", "and plays at the defaults");
        assert_eq!(after.prefs.settings.level("hostile_wildlife"), "off");
        let garden = [("garden_pests", "gentle"), ("pollination", "gentle"), ("soil_ph", "gentle"), ("picking", "forgiving"), ("life_support", "station_supplied")];
        for (id, level) in garden {
            assert_eq!(after.prefs.settings.level(id), level, "an old {id} switch reads as the default");
        }
    }

    /// The first-person body and Reduce motion (character animation rung 2b, 2026-11-10): the body
    /// starts shown and Reduce motion off; a hidden body and Reduce motion on survive a save and a
    /// load; a settings file from before them reads as shown and off.
    /// Seen red 2026-11-10 with `fp_body` read with a plain `#[serde(default)]`: "a settings file
    /// from before the switch shows the body".
    #[test]
    fn the_first_person_body_and_reduce_motion_survive_a_save_and_an_old_file_reads() {
        let mut state = crate::gui::GuiState::default();
        assert!(state.prefs.settings.fp_body && !state.prefs.settings.reduce_motion, "the body starts shown, Reduce motion off");
        state.prefs.settings.fp_body = false;
        state.prefs.settings.reduce_motion = true;
        assert!(!state.prefs.settings.soft_flashes, "Soften flashes starts off");
        state.prefs.settings.soft_flashes = true;
        state.prefs.settings.camera_shake = 0.25;
        assert!(state.prefs.settings.hear_knocks, "and knocks are heard");
        state.prefs.settings.hear_knocks = false;
        let json = serde_json::to_string(&AppConfig::from_gui_state(&state)).unwrap();
        let back: AppConfig = serde_json::from_str(&json).unwrap();
        let mut fresh = crate::gui::GuiState::default();
        back.apply_to_gui_state(&mut fresh);
        assert!(!fresh.prefs.settings.fp_body && fresh.prefs.settings.reduce_motion, "both stay chosen after a restart");
        assert!(fresh.prefs.settings.soft_flashes, "so does Soften flashes");
        assert_eq!(fresh.prefs.settings.camera_shake, 0.25, "so does Camera shake");
        assert!(!fresh.prefs.settings.hear_knocks, "and knocks stay switched off");
        let mut old: serde_json::Value = serde_json::from_str(&json).unwrap();
        old.as_object_mut().unwrap().remove("fp_body");
        old.as_object_mut().unwrap().remove("reduce_motion");
        old.as_object_mut().unwrap().remove("soft_flashes");
        old.as_object_mut().unwrap().remove("camera_shake");
        old.as_object_mut().unwrap().remove("hear_knocks");
        let read: AppConfig = serde_json::from_value(old).expect("a settings file from before the switches reads");
        assert!(read.fp_body, "a settings file from before the switch shows the body");
        assert!(!read.reduce_motion && !read.soft_flashes);
        assert_eq!(read.camera_shake, 1.0, "and shakes the picture as a new one does");
        assert!(read.hear_knocks, "and hears knocks");
    }

    /// The pipe-marking mode (2026-10-04) starts Simplified and a chosen Full survives a save
    /// and a load, through the GUI state, the JSON and back.
    /// Seen red with `from_gui_state` writing `pipe_marking_full: false`: "the pipe marking
    /// mode is written" (the JSON held `"pipe_marking_full":false`).
    #[test]
    fn the_pipe_marking_mode_survives_a_save_and_a_load() {
        let mut state = crate::gui::GuiState::default();
        assert!(!state.prefs.settings.pipe_marking_full, "pipe markings start Simplified");
        state.prefs.settings.pipe_marking_full = true;
        let json = serde_json::to_string(&AppConfig::from_gui_state(&state)).unwrap();
        assert!(json.contains("\"pipe_marking_full\":true"), "the pipe marking mode is written");
        let back: AppConfig = serde_json::from_str(&json).unwrap();
        let mut fresh = crate::gui::GuiState::default();
        back.apply_to_gui_state(&mut fresh);
        assert!(fresh.prefs.settings.pipe_marking_full, "Full pipe markings stay chosen after a restart");
    }

    /// The Garden updates choice (2026-10-31, farm-clock.md rung 2) starts at every second,
    /// survives a save and a load, and a config written before it existed loads as every second.
    #[test]
    fn the_garden_updates_choice_survives_a_save_and_a_load_and_an_old_config_reads_every_second() {
        // 2026-10-31, docs/design/farm-clock.md rung 2: Settings > Gameplay > Garden updates.
        let mut state = crate::gui::GuiState::default();
        assert_eq!(state.prefs.settings.garden_update_s, 1.0, "the garden starts at every second");
        assert_eq!(AppConfig::default().garden_update_s, 1.0, "a fresh install too");
        // A config written before the setting existed (every config before 2026-10-31): the
        // field is missing, and it loads as every second.
        let mut old = serde_json::to_value(AppConfig::default()).unwrap();
        old.as_object_mut().unwrap().remove("garden_update_s");
        let back: AppConfig = serde_json::from_value(old).expect("an old config without the field loads");
        assert_eq!(back.garden_update_s, 1.0);
        // A choice round-trips, through JSON and both GuiState legs.
        state.prefs.settings.garden_update_s = 60.0;
        let json = serde_json::to_string(&AppConfig::from_gui_state(&state)).unwrap();
        assert!(json.contains("\"garden_update_s\":60.0"), "the choice is written");
        let back: AppConfig = serde_json::from_str(&json).unwrap();
        let mut fresh = crate::gui::GuiState::default();
        back.apply_to_gui_state(&mut fresh);
        assert_eq!(fresh.prefs.settings.garden_update_s, 60.0, "every minute stays chosen after a restart");
        // A hand-edited value past an hour (the longest offered) is held at an hour; one that is
        // not a number, every frame.
        let mut wild = AppConfig::default();
        wild.garden_update_s = 1.0e9;
        wild.apply_to_gui_state(&mut fresh);
        assert_eq!(fresh.prefs.settings.garden_update_s, 3_600.0);
        wild.garden_update_s = f32::NAN;
        wild.apply_to_gui_state(&mut fresh);
        assert_eq!(fresh.prefs.settings.garden_update_s, 0.0);
    }

    /// The per-screen video choice and the ffmpeg path survive a save and a
    /// load, through JSON and through both GuiState legs; a config without
    /// them (every config before 2026-09-18) reads as "no choices, auto".
    #[test]
    fn screen_media_and_ffmpeg_path_round_trip() {
        let minimal = r#"{"server_url":"","user_name":"","public_key_hex":"","completed_onboarding":false}"#;
        let old: AppConfig = serde_json::from_str(minimal).unwrap();
        assert!(old.screen_media.is_empty());
        assert!(old.ffmpeg_path.is_empty());
        assert!(AppConfig::default().screen_media.is_empty());

        let mut c = old.clone();
        c.screen_media.insert("wall_screen_5".into(), std::path::PathBuf::from("C:/Users/me/Videos/holiday.mp4"));
        c.screen_media.insert("desk_monitor_1".into(), std::path::PathBuf::from("/home/me/talk.mkv"));
        c.ffmpeg_path = "C:/Apps/ffmpeg/bin".into();
        let json = serde_json::to_string(&c).unwrap();
        assert!(json.contains("\"screen_media\""), "{json}");
        assert!(json.contains("wall_screen_5"), "{json}");
        let back: AppConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(back.screen_media, c.screen_media, "every screen's choice comes back");
        assert_eq!(back.ffmpeg_path, "C:/Apps/ffmpeg/bin");

        let mut state = crate::gui::GuiState::default();
        state.prefs.settings.screen_media = c.screen_media.clone();
        state.prefs.settings.ffmpeg_path = c.ffmpeg_path.clone();
        let saved = AppConfig::from_gui_state(&state);
        assert_eq!(saved.screen_media, c.screen_media, "from_gui_state carries the choices");
        assert_eq!(saved.ffmpeg_path, c.ffmpeg_path);
        let mut fresh = crate::gui::GuiState::default();
        saved.apply_to_gui_state(&mut fresh);
        assert_eq!(fresh.prefs.settings.screen_media, c.screen_media, "apply_to_gui_state carries them back");
        assert_eq!(fresh.prefs.settings.ffmpeg_path, c.ffmpeg_path);
    }
}

#[cfg(all(test, feature = "native"))]
mod pbkdf2_migration_tests {
    //! Guard the 100k → 600k PBKDF2 migration (v0.277.0). Pre-v0.277.0
    //! vaults must still decrypt with their stored legacy iter count, and
    //! a new encrypt must stamp 600_000 — otherwise the silent-upgrade
    //! path in `passphrase_modal::draw_unlock` runs forever on every unlock
    //! (correct, but wastes CPU and never persists the bump).
    use super::*;

    /// Helper: encrypt a 32-byte test key at an explicit iter count.
    /// Mirrors `encrypt_private_key` minus the iter-count constant so
    /// the test can simulate a pre-v0.277.0 100k-iter vault.
    fn encrypt_at(key_bytes: &[u8], passphrase: &str, iters: u32) -> (String, String, u32) {
        use aes_gcm::{Aes256Gcm, KeyInit, aead::Aead};
        use base64::Engine;
        use base64::engine::general_purpose::STANDARD as B64;
        let mut salt = [0u8; 16];
        getrandom::fill(&mut salt).unwrap();
        let mut derived = [0u8; 32];
        pbkdf2::pbkdf2_hmac::<sha2::Sha256>(passphrase.as_bytes(), &salt, iters, &mut derived);
        let mut iv = [0u8; 12];
        getrandom::fill(&mut iv).unwrap();
        let cipher = Aes256Gcm::new((&derived).into());
        let ct = cipher.encrypt((&iv).into(), key_bytes).unwrap();
        let mut combined = Vec::with_capacity(12 + ct.len());
        combined.extend_from_slice(&iv);
        combined.extend_from_slice(&ct);
        (B64.encode(&combined), B64.encode(&salt), iters)
    }

    #[test]
    fn new_encrypts_use_600k_iters() {
        let key = [42u8; 32];
        let (_enc, _salt, iters) = encrypt_private_key(&key, "hunter2").unwrap();
        assert_eq!(iters, PBKDF2_ITERATIONS_NEW);
        assert_eq!(iters, 600_000);
    }

    #[test]
    fn legacy_vault_decrypts_with_stored_iters() {
        let key = [7u8; 32];
        let (enc, salt, iters) = encrypt_at(&key, "legacy", PBKDF2_ITERATIONS_LEGACY);
        assert_eq!(iters, 100_000);
        let decrypted = decrypt_private_key(&enc, &salt, "legacy", iters).unwrap();
        assert_eq!(decrypted, key);
    }

    #[test]
    fn new_vault_decrypts_at_new_iters() {
        let key = [9u8; 32];
        let (enc, salt, iters) = encrypt_private_key(&key, "passw0rd").unwrap();
        let decrypted = decrypt_private_key(&enc, &salt, "passw0rd", iters).unwrap();
        assert_eq!(decrypted, key);
    }

    #[test]
    fn wrong_iter_count_fails_decrypt() {
        // Vault written at 100k; trying to unlock at 600k must fail —
        // the derived key bytes are different, so AES-GCM auth rejects.
        // This is what enforces the "iter count is metadata, not a guess"
        // contract.
        let key = [1u8; 32];
        let (enc, salt, _) = encrypt_at(&key, "pw", PBKDF2_ITERATIONS_LEGACY);
        let result = decrypt_private_key(&enc, &salt, "pw", PBKDF2_ITERATIONS_NEW);
        assert!(result.is_err(), "decrypt with wrong iter count must fail");
    }

    #[test]
    fn migration_round_trip() {
        // Simulate the silent-upgrade path: encrypt at 100k, decrypt at 100k,
        // re-encrypt (which now stamps 600k), decrypt at 600k.
        let key = [123u8; 32];
        let pass = "migrate-me";

        let (enc_old, salt_old, iters_old) = encrypt_at(&key, pass, PBKDF2_ITERATIONS_LEGACY);
        let decrypted_old = decrypt_private_key(&enc_old, &salt_old, pass, iters_old).unwrap();
        assert_eq!(decrypted_old, key);

        let (enc_new, salt_new, iters_new) = encrypt_private_key(&decrypted_old, pass).unwrap();
        assert_eq!(iters_new, PBKDF2_ITERATIONS_NEW);
        // Salt MUST be fresh — re-encrypt picks a new salt; reusing the
        // old one would be a regression (same passphrase + same salt at
        // a different iter count is fine cryptographically, but the new
        // encrypt path is supposed to roll the salt every time).
        assert_ne!(salt_new, salt_old);

        let decrypted_new = decrypt_private_key(&enc_new, &salt_new, pass, iters_new).unwrap();
        assert_eq!(decrypted_new, key);
    }

    #[test]
    fn corrupt_zero_iter_count_is_clamped() {
        // Defensive path: a fuzzed/corrupt config with iters=0 must NOT
        // silently derive a deterministic zero-iter key. The decrypt
        // function clamps to the legacy floor, so a 100k-iter vault still
        // unlocks even if iters arrives as 0.
        let key = [5u8; 32];
        let (enc, salt, _) = encrypt_at(&key, "pw", PBKDF2_ITERATIONS_LEGACY);
        let decrypted = decrypt_private_key(&enc, &salt, "pw", 0).unwrap();
        assert_eq!(decrypted, key);
    }

    /// A VAULT WRITTEN BEFORE A LIBRARY UPGRADE STILL OPENS AFTER IT (2026-12-06, before the
    /// aes-gcm 0.10 / pbkdf2 0.12 generation moved to aes-gcm 0.11 / pbkdf2 0.13): two frozen vaults,
    /// the frozen identity's 32 bytes ([7;32]) locked with the passphrase "correct horse battery
    /// staple", salt a0..af, nonce b0..bb, one at today's 600,000 rounds and one at the 100,000 the
    /// active migration still opens, each base64(nonce || AES-256-GCM ciphertext and tag) the way
    /// `encrypt_private_key` writes them. Both made independently with Node's crypto (OpenSSL's
    /// PBKDF2 and AES-256-GCM), never with the Rust crates, so they also say the vault is the
    /// standard construction. A wrong passphrase or the other round count opens neither.
    ///
    /// Seen green on aes-gcm 0.10.3 and pbkdf2 0.12.2 before the upgrade.
    #[test]
    fn frozen_vaults_open_at_both_round_counts() {
        const SALT: &str = "oKGio6SlpqeoqaqrrK2urw==";
        const AT_600K: &str = "sLGys7S1tre4ubq7+A624WUMegxLpcs/Joip+zzcz5ZzdElTGbN8flYAAkZN7rauoxu61x4pFBy3lO54";
        const AT_100K: &str = "sLGys7S1tre4ubq7pp/F97ygLSEfuLfcxFJAKOLT4C5R25afwemAwKDsRyZJlAtOSDZheFBRF+FrCFyf";
        let pass = "correct horse battery staple";
        assert_eq!(decrypt_private_key(AT_600K, SALT, pass, PBKDF2_ITERATIONS_NEW), Ok(vec![7u8; 32]), "the 600,000-round vault");
        assert_eq!(decrypt_private_key(AT_100K, SALT, pass, PBKDF2_ITERATIONS_LEGACY), Ok(vec![7u8; 32]), "the 100,000-round vault");
        assert!(decrypt_private_key(AT_600K, SALT, "correct horse battery stapler", PBKDF2_ITERATIONS_NEW).is_err(), "a wrong passphrase");
        assert!(decrypt_private_key(AT_600K, SALT, pass, PBKDF2_ITERATIONS_LEGACY).is_err(), "the other round count");
    }

    #[test]
    fn fresh_install_defaults_apply_serde_field_defaults() {
        // Guards the manual Default impl (found 2026-07-11 by the planet
        // aesthetics boot test): the derived Default ignored every serde
        // field default, so fresh installs booted with planet_detail=false,
        // vsync=false, fov=0, all volumes 0. If a future field is added
        // without a serde default, `from_str("{}")` fails and this test
        // catches it before a fresh install panics.
        let c = AppConfig::default();
        assert!(c.vsync);
        assert!(c.planet_detail);
        assert!(c.planet_chunked);
        assert!(c.terrain_lod_fade);
        // v0.923 vegetation LOD: trees VISIBLE by default (the 0.0 default
        // was why "the plants aren't rendering close to me" kept recurring
        // whenever a config regenerated).
        assert_eq!(c.tree_model_distance, 120.0);
        assert_eq!(c.veg_tree_card_m, 1500.0);
        // v0.1109 vegetation LOD ranges: the DEFAULTS must be the shipped
        // engine constants exactly, so exposing them changed no picture.
        assert_eq!(c.near_tree_budget, NEAR_TREE_BUDGET_DEFAULT);
        assert_eq!(c.grass_far_m, humanity_terrain::grass::GRASS_FAR_M);
        assert_eq!(c.grass_harvest_cap, GRASS_HARVEST_CAP_DEFAULT);
        assert!(c.planet_atmo_scatter);
        assert!(c.planet_surface_detail);
        assert_eq!(c.cloud_quality, "high");
        assert!(c.sky_constellations);
        assert!(c.sky_milkyway_glow);
        assert_eq!(c.sky_glow_tier, "standard");
        assert!(c.sky_star_halos);
        assert_eq!(c.fov, 90.0);
        assert_eq!(c.master_volume, 0.8);
        // The music starts at a third (the operator, 2026-11-23: "the music volume starts at like 33%
        // instead of 100% since users can't immediately access the music page due to sign up and the
        // tour"). Seen red 2026-11-23 against the old default: left 0.5, right 0.33.
        assert_eq!(c.music_volume, 0.33, "a fresh install's music starts at a third");
        // Interface-sound control (v0.1112): default full volume, enabled, so
        // the quiet click is unchanged for a fresh install.
        assert_eq!(c.ui_volume, 1.0);
        assert_eq!(c.notifications_volume, 1.0, "the notifications volume starts full (BUG-265)");
        assert!(c.ui_sounds_enabled);
        assert_eq!(c.vitals_drain, 1.0);
        // No gameplay level chosen: each plays at data/gameplay/levels.json's default (2026-11-11).
        assert!(c.gameplay.is_empty());
        // Pipe markings start Simplified (2026-10-04).
        assert!(!c.pipe_marking_full);
        assert_eq!(c.planet_max_subdiv, 6.0);
        // Fresh installs see the concept tour exactly once: the serde
        // default is true (pre-v0.198 configs skip it) but the no-config
        // path deliberately flips it back to false.
        assert!(!c.concept_tour_seen);
        // And an EMPTY EXISTING config (old file, field absent) keeps the
        // veteran behavior: tour marked seen.
        let old: AppConfig = serde_json::from_str("{}").unwrap();
        assert!(old.concept_tour_seen);
    }
}

#[cfg(all(test, feature = "native"))]
mod saved_servers_tests {
    use super::*;

    /// The relaunch-wipe bug (2026-08-14): servers added in the Chat sidebar
    /// lived only in GuiState and vanished on restart, the first evening two
    /// real servers existed to add. Identity must round-trip through the
    /// config file; runtime state (connected, channels) must not.
    #[test]
    fn saved_servers_survive_a_config_round_trip() {
        let mut state = crate::gui::GuiState::default();
        state.chat.chat_servers.push(crate::gui::ChatServer {
            id: "srv_https://public.guide".into(),
            name: "public.guide".into(),
            url: "https://public.guide".into(),
            connected: true, // runtime-only; must NOT come back as connected
            channels: Vec::new(),
            voice_channels: Vec::new(),
        });
        let cfg = AppConfig::from_gui_state(&state);
        let json = serde_json::to_string(&cfg).expect("serialize");
        let reloaded: AppConfig = serde_json::from_str(&json).expect("deserialize");
        let mut fresh = crate::gui::GuiState::default();
        reloaded.apply_to_gui_state(&mut fresh);
        let s = fresh
            .chat.chat_servers
            .iter()
            .find(|s| s.url == "https://public.guide")
            .expect("saved server survives relaunch");
        assert_eq!(s.name, "public.guide");
        assert!(!s.connected, "connection state is runtime-only");
        // A config from before the field existed applies cleanly (serde
        // default: empty list), so old installs upgrade without ceremony.
        let old: AppConfig = serde_json::from_str("{}").expect("old config parses");
        assert!(old.saved_servers.is_empty());
    }

    /// Every tier the Settings page OFFERS must survive a save/load round trip.
    ///
    /// This failed for "ultra" from the moment that tier was added: the loader
    /// whitelisted only low/medium/high, so choosing Ultra wrote "ultra" to disk
    /// and silently became "high" on the next boot. Ultra is the ONLY tier that
    /// reaches the constructed-cloud-body renderer (`quality_param` maps it to
    /// 3.0 and the shader gates on `>= 2.5`), so the operator could never keep
    /// the renderer they had selected - while the probe rig pins the tier
    /// through a different code path with no whitelist, so it verified happily
    /// on a tier their game could not hold. Weeks of cloud work were reviewed
    /// against a renderer that reverted on every restart.
    ///
    /// Driven from the same tier list the Settings chooser is built from, so
    /// adding a tier to the page without teaching the loader about it fails here
    /// rather than silently downgrading the player.
    #[test]
    fn every_offered_cloud_quality_survives_a_round_trip() {
        for tier in ["low", "medium", "high", "ultra"] {
            let json = format!("{{\"cloud_quality\":\"{tier}\"}}");
            let cfg: AppConfig = serde_json::from_str(&json).expect("config parses");
            let mut st = crate::gui::GuiState::default();
            cfg.apply_to_gui_state(&mut st);
            assert_eq!(
                st.prefs.settings.cloud_quality, tier,
                "cloud quality '{tier}' did not survive load: the loader whitelist \
                 and the Settings chooser have drifted apart"
            );
        }
    }

    /// Settings > Graphics > Bounced light detail through a restart: every
    /// level the chooser offers (the levels file, the list the chooser draws)
    /// goes out through `from_gui_state`, to JSON, and back in as itself; an
    /// id the file does not list is kept and draws as High, and a config that
    /// never held the field loads as High.
    ///
    /// Seen red 2026-10-20 with the save leg writing the default instead of
    /// the setting: "bounced light detail 'low' did not survive a restart".
    #[test]
    fn every_offered_bounced_light_detail_survives_a_restart() {
        let levels = crate::renderer::bounced_light_detail::detail_levels();
        assert!(levels.len() >= 4, "the shipped file offers Low to Ultra");
        for level in levels {
            let mut before = crate::gui::GuiState::default();
            before.prefs.settings.bounced_light_detail = level.id.clone();
            let json = serde_json::to_string(&AppConfig::from_gui_state(&before)).expect("config serializes");
            let cfg: AppConfig = serde_json::from_str(&json).expect("config parses");
            let mut after = crate::gui::GuiState::default();
            cfg.apply_to_gui_state(&mut after);
            assert_eq!(
                after.prefs.settings.bounced_light_detail, level.id,
                "bounced light detail '{}' did not survive a restart",
                level.id
            );
        }
        let cfg: AppConfig = serde_json::from_str(r#"{"bounced_light_detail":"retina"}"#).expect("config parses");
        let mut st = crate::gui::GuiState::default();
        cfg.apply_to_gui_state(&mut st);
        assert_eq!(st.prefs.settings.bounced_light_detail, "retina", "an unknown level is kept");
        assert_eq!(crate::renderer::bounced_light_detail::detail_level("retina").id, "high", "an unknown level draws as High");
        assert_eq!(AppConfig::default().bounced_light_detail, "high", "a fresh install is on High");
    }

    /// Settings > Graphics > Furniture detail through a restart (2026-11-09): every level the file
    /// offers comes back as itself; an id the file does not list is kept and draws as Auto, and a
    /// config that never held it loads as Auto. Seen red 2026-11-09 with the save leg writing the default instead of the
    /// setting: "furniture detail 'full' did not survive a restart".
    #[test]
    fn every_offered_furniture_detail_survives_a_restart() {
        let levels = crate::gui::furniture_detail::levels();
        assert!(levels.len() >= 4, "the shipped file offers Auto, Full, Simple and Boxes");
        for level in levels {
            let mut before = crate::gui::GuiState::default();
            before.prefs.settings.furniture_detail = level.id.clone();
            let json = serde_json::to_string(&AppConfig::from_gui_state(&before)).expect("config serializes");
            let cfg: AppConfig = serde_json::from_str(&json).expect("config parses");
            let mut after = crate::gui::GuiState::default();
            cfg.apply_to_gui_state(&mut after);
            assert_eq!(after.prefs.settings.furniture_detail, level.id, "furniture detail '{}' did not survive a restart", level.id);
        }
        for (raw, kept) in [(r#"{"furniture_detail":"retina"}"#, "retina"), ("{}", "auto")] {
            let cfg: AppConfig = serde_json::from_str(raw).expect("config parses");
            let mut st = crate::gui::GuiState::default();
            cfg.apply_to_gui_state(&mut st);
            assert_eq!(st.prefs.settings.furniture_detail, kept, "{raw}");
            assert_eq!(crate::gui::furniture_detail::level(kept).id, "auto", "{raw} draws as Auto");
        }
    }

    /// Settings > Graphics > Garment textures through a restart (2026-11-10): every level the file
    /// lists (512, 1K, 2K, 4K) comes back as itself; an id the file does not list (the retired
    /// "full") is kept and draws as 1K, and a config that never held it loads as 1K. Seen red 2026-11-10 with the save leg writing the default instead of the
    /// setting: "garment textures 'low' did not survive a restart".
    #[test]
    fn every_offered_garment_texture_level_survives_a_restart() {
        let levels = crate::gui::garment_textures::levels();
        assert!(levels.len() >= 2, "the shipped file offers several levels");
        for level in levels {
            let mut before = crate::gui::GuiState::default();
            before.prefs.settings.garment_textures = level.id.clone();
            let json = serde_json::to_string(&AppConfig::from_gui_state(&before)).expect("config serializes");
            let cfg: AppConfig = serde_json::from_str(&json).expect("config parses");
            let mut after = crate::gui::GuiState::default();
            cfg.apply_to_gui_state(&mut after);
            assert_eq!(after.prefs.settings.garment_textures, level.id, "garment textures '{}' did not survive a restart", level.id);
        }
        for (raw, kept) in [(r#"{"garment_textures":"full"}"#, "full"), ("{}", "1k"), (r#"{"garment_textures":""}"#, "1k")] {
            let cfg: AppConfig = serde_json::from_str(raw).expect("config parses");
            let mut st = crate::gui::GuiState::default();
            cfg.apply_to_gui_state(&mut st);
            assert_eq!(st.prefs.settings.garment_textures, kept, "{raw}");
            assert_eq!(crate::gui::garment_textures::level(kept).id, "1k", "{raw} draws as 1K");
        }
    }

    /// Settings > Graphics > Light and sky > the Sun glare's camera opening through a restart
    /// (2026-10-22): a value set goes out through `from_gui_state`, to JSON, and back in as itself;
    /// one past the ends loads held to them; a fresh install and a config that never held it load
    /// 30 mm. Its red was the persistence lint's (tests/settings_persistence_lint.rs), seen first
    /// with the control added and no config legs: "sun_aperture_mm: not a field on AppConfig,
    /// never written by from_gui_state, never read by apply_to_state".
    #[test]
    fn the_sun_aperture_survives_a_restart() {
        let round_trip = |mm: f32| {
            let mut before = crate::gui::GuiState::default();
            before.prefs.settings.sun_aperture_mm = mm;
            let json = serde_json::to_string(&AppConfig::from_gui_state(&before)).expect("config serializes");
            let cfg: AppConfig = serde_json::from_str(&json).expect("config parses");
            let mut after = crate::gui::GuiState::default();
            cfg.apply_to_gui_state(&mut after);
            after.prefs.settings.sun_aperture_mm
        };
        assert_eq!(round_trip(3.0), 3.0, "a 3 mm opening did not survive a restart");
        assert_eq!(round_trip(0.0), crate::renderer::sun_disc::APERTURE_MIN_MM, "held at the narrowest");
        assert_eq!(round_trip(9000.0), crate::renderer::sun_disc::APERTURE_MAX_MM, "held at the widest");
        assert_eq!(AppConfig::default().sun_aperture_mm, 30.0, "a fresh install is on 30 mm");
        assert_eq!(crate::gui::GuiState::default().prefs.settings.sun_aperture_mm, 30.0, "the settings start on 30 mm");
    }
}

/// BUG-160: the server address through a restart. An empty address is no server, which the
/// person chose by clearing the field, and a restart keeps it; a config that never held an
/// address (the field absent) is the official server, as a fresh install is.
#[cfg(all(test, feature = "native"))]
mod server_address_tests {
    use super::*;
    use crate::gui::{GuiState, OFFICIAL_SERVER};

    /// A player whose onboarding is done, with a name, on `address`: nothing but the address
    /// can keep the auto-connect from dialling after a restart.
    fn player(address: &str) -> GuiState {
        let mut s = GuiState::default();
        s.shell.onboarding_complete = true;
        s.profile.user_name = "Ada".to_string();
        s.servers.server_url = address.to_string();
        s
    }

    /// A restart: the save (as every save writes it), the load into a fresh state (lib.rs at
    /// boot) and the unlock of the identity (`apply_pq_identity`, which every unlock runs).
    fn restart(before: &GuiState) -> GuiState {
        let saved = serde_json::to_string(&AppConfig::from_gui_state(before)).expect("the config serializes");
        let mut after = GuiState::default();
        serde_json::from_str::<AppConfig>(&saved).expect("the config loads").apply_to_gui_state(&mut after);
        after.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
        after.apply_pq_identity();
        after
    }

    /// The review of BUG-160's first fix, finding B1: the load skipped an empty saved address,
    /// so GuiState's default, the official server, came back after a restart and the boot
    /// auto-connect dialled it with nobody pressing Connect.
    ///
    /// Seen red 2026-10-05 on efe55abad: "a restart put a server in the cleared address" (left:
    /// "https://united-humanity.us", right: "").
    #[test]
    fn a_cleared_server_address_survives_a_restart() {
        let after = restart(&player(""));
        assert_eq!(after.servers.server_url, "", "a restart put a server in the cleared address");
        assert!(!after.may_auto_connect(), "a restart with no server dialled one by itself");
        // The same restart with an address dials it: nothing else here holds the auto-connect.
        let on = restart(&player("https://a.example"));
        assert_eq!(on.servers.server_url, "https://a.example");
        assert!(on.may_auto_connect(), "the setup itself must allow a connect");
    }

    /// A fresh install still starts on the official server: with no config file nothing is
    /// applied (`AppConfig::load_if_exists`, lib.rs) and GuiState's default stands, and a
    /// config that never held an address (the field absent, or a file that did not parse,
    /// which loads as `AppConfig::default()`) reads as the official server, not as no server.
    ///
    /// It passes on efe55abad (the load skipped every empty address). Seen red 2026-10-05 with
    /// B1's change and no default for the field: "a config that never held an address came back
    /// with no server" (left: "", right: "https://united-humanity.us").
    #[test]
    fn a_fresh_install_starts_on_the_official_server() {
        assert_eq!(GuiState::default().servers.server_url, OFFICIAL_SERVER, "with no config file");
        for cfg in [serde_json::from_str::<AppConfig>("{}").expect("an empty config loads"), AppConfig::default()] {
            let mut state = GuiState::default();
            cfg.apply_to_gui_state(&mut state);
            assert_eq!(state.servers.server_url, OFFICIAL_SERVER, "a config that never held an address came back with no server");
        }
    }

    /// The saved servers are dialled in the background at boot (engine/bg_connections.rs), the
    /// official server among them once it has been connected (lib.rs keeps every server it
    /// connects to in the list). After a restart with no server none of them is dialled by
    /// itself: the person who cleared the address would otherwise be back on the live server
    /// with nobody pressing Connect, only in the background. A restart with an address, and a
    /// server dialled this session (Connect), dial them as before.
    ///
    /// Seen red 2026-10-05 with the background pump as on efe55abad, which asked nothing: "a
    /// restart with no server dialled the saved servers in the background".
    #[test]
    fn a_restart_with_no_server_dials_no_saved_server() {
        let with_saved = |address: &str| {
            let mut s = player(address);
            s.chat.chat_servers.push(crate::gui::ChatServer {
                id: format!("srv_{OFFICIAL_SERVER}"),
                name: "united-humanity".into(),
                url: OFFICIAL_SERVER.into(),
                connected: false,
                channels: Vec::new(),
                voice_channels: Vec::new(),
            });
            s
        };
        let mut after = restart(&with_saved(""));
        assert_eq!(after.chat.chat_servers.len(), 1, "the saved server came through the restart");
        assert!(!after.may_dial_saved_servers(), "a restart with no server dialled the saved servers in the background");
        // Connect leaves the dialled server here and lifts the hold (pages/chat/left_panel.rs).
        after.chat.connected_server_url = OFFICIAL_SERVER.to_string();
        after.chat.ws_manually_disconnected = false;
        assert!(after.may_dial_saved_servers(), "after Connect the saved servers are not dialled");
        assert!(restart(&with_saved("https://a.example")).may_dial_saved_servers(), "a restart with an address does not dial the saved servers");
    }
}

/// Wait until every save asked for with [`AppConfig::save_soon`], and every change handed to the one
/// writer ([`route_settings_saves`]), is on disk (the exit, before the process ends).
pub fn flush_saves() {
    if let Some(writer) = settings_writer() {
        writer.flush();
    }
    save_order::flush();
}

/// A save that empties the desktop identity first keeps the file it replaces (BUG-443).
mod identity_kept;

/// The identity in its own file, identity.json, written only by identity actions (2026-12-01).
pub mod identity_file;

/// The key files (2026-12-08): data/keybinds.toml's defaults and the person's own keybinds.toml
/// beside this file, both plain text a person edits in Notepad and the running game reads again.
pub mod keybinds_file;

/// A test build never reaches the person's own folders (BUG-443).
#[cfg(test)]
mod stand_in_tests;

/// A storage switch carries every store's file beside config.json (BUG-480).
#[cfg(test)]
mod person_files_tests;

/// The settings store's half of the one writer (rung 1 piece 1b).
#[cfg(test)]
mod settings_patch_tests;

/// SAVES IN ORDER, AND THE FRAME'S SAVES OFF THE FRAME (2026-11-21). A save writes the file whole
/// and flushes it to the disk before the rename (`atomic_write`), and the flush waits for the disk:
/// beside other agents' compiles the boot frame's save held the window 394 ms (the long-gap lines
/// of `just verify-phone-start`, engine/world_prep.rs), and every settings change saved on the frame
/// the same way. So the frame's saves go to one writer thread ([`AppConfig::save_soon`]), a waiting
/// save replaced by a newer one, and every save, on the frame or off it, takes a number when it is
/// asked for: one that reaches the disk after a later one was written is dropped, so older settings
/// never land over newer ones.
mod save_order {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::{Condvar, Mutex, OnceLock};

    /// What one save writes.
    pub(super) struct Prepared {
        pub(super) json: Option<String>,
        pub(super) setup: Option<crate::net::protected::ProtectedSetup>,
    }

    static NUMBER: AtomicU64 = AtomicU64::new(0);
    /// The newest save written; held while a save writes, so two never write at once.
    static WRITTEN: Mutex<u64> = Mutex::new(0);

    /// The next save's number.
    pub(super) fn next_number() -> u64 {
        NUMBER.fetch_add(1, Ordering::SeqCst) + 1
    }

    /// Write save `number` unless a later one is on disk already.
    pub(super) fn write(number: u64, path: &Path, p: &Prepared) {
        let mut written = WRITTEN.lock().unwrap_or_else(|e| e.into_inner());
        if number <= *written {
            return;
        }
        if let Some(json) = &p.json {
            // A save that empties the desktop identity keeps the file it replaces (BUG-443).
            super::identity_kept::keep_if_dropped(path, json);
            match humanity_core::atomic_write::write_atomic(path, json.as_bytes()) {
                Ok(_) => log::info!("Saved config to {}", path.display()),
                Err(e) => log::warn!("Failed to save config to {}: {}", path.display(), e),
            }
        }
        if let Some(setup) = p.setup.as_ref() {
            let beside = crate::net::protected_store::path_beside(path);
            if let Err(e) = crate::net::protected_store::save(&beside, setup) {
                log::warn!("Failed to save the protected setup to {}: {e}", beside.display());
            }
        }
        *written = number;
    }

    /// The writer: the save waiting (the newest asked for) and whether one is being written.
    struct Writer {
        slot: Mutex<(Option<(u64, PathBuf, Prepared)>, bool)>,
        changed: Condvar,
    }

    static WRITER: OnceLock<Option<&'static Writer>> = OnceLock::new();

    /// The writer thread, started by the first save that asks for it (None if it could not start).
    fn writer() -> Option<&'static Writer> {
        *WRITER.get_or_init(|| {
            let w: &'static Writer = Box::leak(Box::new(Writer { slot: Mutex::new((None, false)), changed: Condvar::new() }));
            let started = std::thread::Builder::new().name("config-save".into()).spawn(move || loop {
                let job = {
                    let mut s = w.slot.lock().unwrap_or_else(|e| e.into_inner());
                    while s.0.is_none() {
                        s = w.changed.wait(s).unwrap_or_else(|e| e.into_inner());
                    }
                    s.1 = true;
                    s.0.take()
                };
                if let Some((number, path, p)) = job {
                    write(number, &path, &p);
                }
                w.slot.lock().unwrap_or_else(|e| e.into_inner()).1 = false;
                w.changed.notify_all();
            });
            started.ok().map(|_| w)
        })
    }

    /// Hand save `number` to the writer, replacing a waiting older one; written here if the writer
    /// could not start.
    pub(super) fn soon(number: u64, path: PathBuf, p: Prepared) {
        match writer() {
            Some(w) => {
                w.slot.lock().unwrap_or_else(|e| e.into_inner()).0 = Some((number, path, p));
                w.changed.notify_all();
            }
            None => write(number, &path, &p),
        }
    }

    /// Wait until the writer has nothing waiting and nothing being written.
    pub(super) fn flush() {
        let Some(Some(w)) = WRITER.get() else {
            return;
        };
        let mut s = w.slot.lock().unwrap_or_else(|e| e.into_inner());
        while s.0.is_some() || s.1 {
            s = w.changed.wait(s).unwrap_or_else(|e| e.into_inner());
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// THE ORDER HOLDS (2026-11-21): a save handed to the writer and a later save written at
        /// once leave the later one on disk, whichever reaches the disk first, and the flush waits
        /// for the writer. Seen RED 2026-11-21 with the order check broken (`if number <= *written
        /// && false {` in `write`): "the older save landed over the newer one: {"v":1}" (left
        /// "{\"v\":1}", right "{\"v\":2}"), the same again run alone.
        #[test]
        fn an_older_save_never_lands_over_a_newer_one() {
            let dir = std::env::temp_dir().join(format!("hos-save-order-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let path = dir.join("config.json");
            let p = |v: u32| Prepared { json: Some(format!("{{\"v\":{v}}}")), setup: None };
            let (older, newer) = (next_number(), next_number());
            write(newer, &path, &p(2));
            soon(older, path.clone(), p(1));
            flush();
            let text = std::fs::read_to_string(&path).unwrap();
            assert_eq!(text, "{\"v\":2}", "the older save landed over the newer one: {text}");
            // A save asked for after both goes through the writer and lands.
            soon(next_number(), path.clone(), p(3));
            flush();
            assert_eq!(std::fs::read_to_string(&path).unwrap(), "{\"v\":3}");
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}
