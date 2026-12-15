//! egui GUI system for the native desktop client.
//!
//! Theme loaded from data/gui/theme.ron (hot-reloadable).
//! Widgets are reusable components. Pages compose widgets into screens.

#[cfg(feature = "native")]
pub mod areas; // GuiState's parts, one per area (docs/design/base-service.md, prep B)
#[cfg(feature = "native")]
pub mod theme;
#[cfg(feature = "native")]
pub mod widgets;
// The 3D model viewer (2026-10-16, docs/design/model-viewer.md): .glb and .stl on the Media page.
pub mod model_view;
#[cfg(feature = "native")]
pub mod pages;
#[cfg(feature = "native")]
pub mod fonts;
#[cfg(feature = "native")]
pub mod glossary;
/// The first five minutes: the short guided tour a new person meets after the
/// first-run setup (the ELI5 mandate, 2026-10-23). See `gui/first_minutes.rs`.
#[cfg(feature = "native")]
pub mod first_minutes;
pub mod home_acts; // companion play rung 2: the home's actions on their way to the one judge, the shared controls
pub mod puzzle_card; // a busy server's sign-in puzzle, while this device solves it (docs/design/flood-defense.md)
/// The one page dispatch table (in-world screens, rung 1): every plain tool
/// page's draw call, shared by the main UI and the world screens.
#[cfg(feature = "native")]
pub mod dispatch;
/// The bottom of every app page (docs/design/app-bottom-strip.md): the unfinished-software
/// warning until version 1.0, and later the chat footer above it.
#[cfg(feature = "native")]
pub mod bottom_strip;
#[cfg(feature = "native")]
pub mod drafts;
/// Files dragged onto the window from the computer's file manager: where they go, and the
/// overlay that says so (2026-10-17).
#[cfg(feature = "native")]
pub mod drop_files;
/// The OpenStreetMap credit over the 3D view, on its own layer (whole-Earth maps rung 1).
#[cfg(feature = "native")]
pub mod map_credit;
/// An egui page rendered into its own texture for an in-world screen (in-world screens, rung 1).
#[cfg(feature = "native")]
pub mod screen_surface;
/// The in-world screens' aim assist and size numbers (data/gui/screens.json) and the size label,
/// read by the engine's screens, Settings, the saved config and the cog's panel (2026-11-06).
pub mod screen_tuning;
/// The header's notices (notifications rung 2, 2026-10-31): the bell with the count of notices not
/// opened yet, and the panel of the last 100, each opening its conversation.
#[cfg(feature = "native")]
pub mod notice_panel;
/// The Font Size setting as the whole app's zoom (BUG-225): set before every main pass.
#[cfg(feature = "native")]
pub mod font_size;
/// The window less a phone's bars and keyboard, given to egui before every pass (2026-11-22).
#[cfg(feature = "native")]
pub mod visible_area;
/// The phone's keyboard through a real text connection: composing, swipe words, whole emoji (BUG-461).
#[cfg(feature = "native")]
pub mod text_input;
/// Scan a code with the phone's camera: someone's My code, or the code that moves an account to a
/// new phone (2026-12-08, the village pilot's gaps C6 (b) and C11 (c)).
#[cfg(feature = "native")]
pub mod scan;
/// Settings > Graphics > Furniture detail's levels, memory and hardware notice (2026-11-09).
#[cfg(feature = "native")]
pub mod furniture_detail;
/// Settings > Graphics > Garment textures' levels, memory and hardware notice (2026-11-10).
#[cfg(feature = "native")]
pub mod garment_textures;
/// The top menu as data (docs/design/navigation.md, rung 1): data/gui/navigation.json, read at
/// start and when it is saved; the top row is drawn from it (pages/escape_menu.rs).
#[cfg(feature = "native")]
pub mod navigation;
/// Back and Forward (navigation rung 4): the one way between places, `GuiState::go`.
#[cfg(feature = "native")]
pub mod history;
/// What the splash looks like, the first picture in the window (engine/splash.rs shows it, BUG-029).
#[cfg(feature = "native")]
pub mod splash;
/// The gameplay settings' levels (2026-11-11): data/gameplay/levels.json, which Settings >
/// Gameplay draws and the systems read through `SettingsState::level`.
#[cfg(feature = "native")]
pub mod gameplay_levels;
/// A server's gameplay rules on the game's side: whose levels the systems read (2026-11-21).
#[cfg(feature = "native")]
pub mod server_rules;
/// When the 3D world is prepared (Settings > Graphics, 2026-11-20); the engine's half is engine/world_prep.rs.
pub mod world_prep_choice;
pub mod layers;
pub mod wake_view; // the death screen's list of where to wake (game-setting-and-intro.md 5.6)
/// The characters' bodies and animation as the pages see them (`GuiState::characters`).
pub mod characters;
/// The talk card: walk up to a crew member and press E (embeddable-ai.md rung 3, `GuiState::talk`).
#[cfg(feature = "native")]
pub mod talk;
#[cfg(feature = "native")]
pub use history::How;

/// Every font fallback chain on an egui context, the one way in (`fonts::install_fonts`).
#[cfg(feature = "native")]
pub use fonts::install_fonts;

/// Location-aware rules ("Laws") data loader (v0.496). See pages/laws.rs.
pub mod laws;
/// Server-owner action registry (data/admin/ops_registry.json): what every
/// admin action does and where it lives (app / command / config / VPS shell).
pub mod ops_registry;
/// Every `data/` file the GUI reads, and the shapes it reads them into.
/// Glob-re-exported so pages keep the `crate::gui::load_library` /
/// `crate::gui::Place` spellings they have always used. See `gui/loaders.rs`.
mod loaders;
pub use loaders::*;
mod organize;
pub use organize::*;
/// The active relay connection: park, unpark, Disconnect, an erased account. See `gui/connections.rs`.
mod connections;
/// A new player's first steps: where onboarding starts them, and the controls hint on their
/// first entry into the world (first-hour audit 2026-10-04). See `gui/first_steps.rs`.
#[cfg(feature = "native")]
pub(crate) mod first_steps;
/// Whether the person is in a world, and the world held still and quiet until they are (BUG-253).
/// See `gui/world_entry.rs`.
#[cfg(feature = "native")]
pub(crate) mod world_entry;
pub use connections::{connect_target, erased_entry, website_chat, EraseOutcome, ERASED_BY_ADMIN_NOTE, ERASED_CONNECT_NOTE, ERASE_UNFINISHED_NOTE, OFFICIAL_SERVER};

// Headless UI snapshot tests (v0.495): render egui pages to PNGs for review +
// regression. Test-only; pulls in egui_kittest (a dev-dependency).
/// The value types the GUI passes around: one struct or enum per thing a page
/// shows (item slot, task, listing, chat message, channel, studio scene, ...)
/// plus the `from_relay_json` mappers that build them. Glob-re-exported so the
/// whole crate keeps the `crate::gui::ChatMessage` spelling.
/// See `gui/state_types.rs`.
mod state_types;
/// The desktop Notes kept between sessions in personal.json (2026-10-24).
pub(crate) mod personal_store;
/// My own events on the Calendar (organisations rung 3a, 2026-12-10): kept on this device encrypted
/// per identity; the record and its rules are humanity_protocol::calendar.
pub mod calendar_mine;
/// The Calendar's month worked out once a frame, and organisations' events in it (rung 3d).
pub mod calendar_month;
pub mod calendar_orgs;
/// Tasks of my own (docs/design/tasks.md, 2026-11-02): kept on this device encrypted, carried to my
/// other devices by sealed notes to myself (engine/mine_tasks.rs), never readable by a server.
pub mod mine_tasks;
pub mod orgs_store; // the organisations an identity belongs to, encrypted on this device (docs/design/organisations.md)
pub mod private_profile; // the Profile's private sections, encrypted on this device, never sent (BUG-427)
pub mod stuff_store; // your stuff: what you own and where it is kept, encrypted on this device (docs/design/stuff.md)
pub mod org_mail; // rung 2: an organisation's changes as sealed DMs to its members (engine/org_mail.rs sends)
pub mod org_door; // rung 0: the organisation door, its passes, gate and rows (engine/org_door.rs talks to the relay)
pub use state_types::*;
/// The P2P trade types (`gui/trade_types.rs`, 2026-09-29).
mod trade_types;
pub use trade_types::*;
/// The Quests page's types (`gui/quest_types.rs`, 2026-10-30).
mod quest_types;
pub use quest_types::*;

#[cfg(test)]
pub(crate) mod ui_snapshots;
/// Contexts that draw with no painter, for the tests (egui 0.36's unapplied-texture check).
#[cfg(all(test, feature = "native"))]
pub(crate) mod headless;

/// Current engine version (read from Cargo.toml at compile time).
#[cfg(feature = "native")]
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Whether the UI-click sound fires this frame (v0.1112): `gui/click_sound.rs`.
#[cfg(feature = "native")]
mod click_sound;
#[cfg(feature = "native")]
pub use click_sound::ui_click_should_sound;

/// An external entry loaded from `data/external/catalog.json` (software/catalog.rs since
/// 2026-10-19, where its detection, Steam and winget fields are read with it).
#[cfg(feature = "native")]
pub use crate::software::catalog::CatalogEntry;

/// A single donation address entry (for the dynamic addresses array).
#[cfg(feature = "native")]
#[derive(Debug, Clone, Default)]
pub struct DonateAddress {
    /// Network display name, e.g. "Solana (SOL)", "Bitcoin (BTC)"
    pub network: String,
    /// Type: "address" or "url"
    pub addr_type: String,
    /// The address or URL value
    pub value: String,
    /// Human-readable label, e.g. "Send SOL or SPL tokens"
    pub label: String,
}

#[cfg(feature = "native")]
impl DonateAddress {
    /// Parse the server's `/api/server-info` `funding` object into address entries.
    /// Entries with an empty `value` are skipped (the shipped server-config.json
    /// leaves placeholder rows blank until the operator fills them in), so an
    /// unconfigured network never renders as a dead button on the Donate page.
    pub fn from_funding_json(funding: &serde_json::Value) -> Vec<Self> {
        let Some(addrs) = funding.get("addresses").and_then(|v| v.as_array()) else {
            return Vec::new();
        };
        addrs
            .iter()
            .filter_map(|a| {
                let value = a.get("value").and_then(|v| v.as_str()).unwrap_or("");
                if value.is_empty() {
                    return None;
                }
                Some(Self {
                    network: a.get("network").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    addr_type: a.get("type").and_then(|v| v.as_str()).unwrap_or("address").to_string(),
                    value: value.to_string(),
                    label: a.get("label").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                })
            })
            .collect()
    }
}

#[cfg(feature = "native")]
impl GuiState {
    /// Land a finished connect-time /api/server-info fetch into the Donate page's
    /// server-funding fields. `from_url` is the trimmed server URL the fetch was
    /// sent to; a result from a server we are no longer connected to is DISCARDED
    /// (donation info is money-routing data -- showing server A's addresses while
    /// connected to server B sends a donor's money to the wrong operator). A
    /// matching result always REPLACES both fields, so a server whose funding is
    /// disabled/absent clears any previously-shown list instead of inheriting it.
    pub fn apply_server_funding(&mut self, from_url: &str, funding: Option<&serde_json::Value>) {
        if from_url != self.servers.server_url.trim_end_matches('/') {
            return;
        }
        self.governance.donate_funding_server = from_url.to_string();
        self.governance.donate_addresses_server = funding.map(DonateAddress::from_funding_json).unwrap_or_default();
        self.governance.donate_figures = funding.map(crate::relay::storage::FundingFigures::from_funding_json).unwrap_or_default();
        self.governance.donate_funding_goal = funding.and_then(|f| {
            f.get("goal_usd").and_then(|v| v.as_f64()).filter(|g| *g > 0.0).map(|goal| {
                let label = f.get("goal_label").and_then(|v| v.as_str()).unwrap_or("").to_string();
                (goal, label)
            })
        });
    }
}

/// The Donate page's funding tests, in their own file to keep this one under its line budget.
#[cfg(all(test, feature = "native"))]
mod donate_funding_tests;

/// Keyboard and screen-reader checks of the converted pages (the accessibility audit,
/// docs/design/wcag-audit-2026-10-23.md): Tab through each page, every stop named and hinted.
#[cfg(all(test, feature = "native"))]
mod a11y_tests;

/// What the passphrase / PIN prompt is for.
///
/// The first three (SetNew, Unlock, Change) gate the BIP39-derived passphrase
/// vault that has existed since the early native client. The PIN variants
/// (v0.278.0 auto-unlock) gate the short PIN that wraps a keychain-stored
/// device key. PIN and passphrase coexist: setting a PIN doesn't remove the
/// passphrase vault — it's an alternate, faster unlock that lives on top.
#[cfg(feature = "native")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassphraseMode {
    /// Setting a new passphrase (first time or migration from plaintext).
    SetNew,
    /// Unlocking an existing encrypted key.
    Unlock,
    /// Changing the passphrase (requires old + new).
    Change,
    /// Setting a new PIN — requires the seed already in memory (called
    /// either right after a successful passphrase unlock OR on a freshly
    /// generated identity). Encrypts seed with PIN+device_key.
    PinSetup,
    /// Unlocking with the PIN. Device key already loaded from keychain.
    PinUnlock,
    /// Changing PIN — requires old PIN + new PIN. Re-encrypts the seed
    /// blob; the device_key in the keychain stays the same.
    PinChange,
}

/// Which page/overlay is currently active.
/// Server metadata fetched from a relay's GET /api/server-info, shown in the
/// launcher's server-detail pane (v0.478). A subset of the relay's
/// ServerInfoResponse; serde ignores fields we don't render.
#[cfg(feature = "native")]
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct ServerInfo {
    #[serde(skip)] pub fetched_at: Option<std::time::Instant>, // when it arrived (showroom::server_info_kept)
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub users_online: u64,
    /// Players currently in the shared GAME world (v0.776, co-presence): the
    /// count of in-world avatars, distinct from users_online (chat/WS peers).
    #[serde(default)]
    pub game_players: u64,
    #[serde(default)]
    pub member_count: u64,
    #[serde(default)]
    pub accord_compliant: bool,
    #[serde(default)]
    pub channels: Vec<String>,
    #[serde(default)]
    pub owner_key: String,
    /// Donation config, present only when the server has `funding.enabled: true`
    /// in its `server-config.json` (the relay omits the field entirely otherwise).
    /// Shape: `{"enabled":true,"goal_usd":...,"addresses":[{"network","type","value","label"}]}`.
    #[serde(default)]
    pub funding: Option<serde_json::Value>,
}

/// The WHERE half of a Play pairing (docs/design/play-characters.md): which
/// kind of world the picker has selected. The WHO half is a character, held
/// separately in `launcher_who`, so the two axes can be composed independently.
#[cfg(feature = "native")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LauncherWhere {
    /// A local, self-custodial home save. Playing one is SOLO.
    Home,
    /// An Open Net server world: you bring your own character, the server
    /// trusts what you bring. Playing one is SHARED.
    Server,
    /// A Closed Net server world: the server holds the character so progress
    /// cannot be forged. Arrives with multiplayer; no rows yet.
    ClosedNet,
}

/// One local save as the picker sees it: the WHO (character) and the WHERE
/// (home world) halves of the SAME file. `WorldSave` fuses them today
/// (crates/humanity-systems/src/persistence.rs), so the picker presents both axes from one row and
/// greys the pairings the fused file cannot honour yet.
#[cfg(feature = "native")]
#[derive(Debug, Clone, Default)]
pub struct LauncherHome {
    /// The save/world display name (`WorldSave.name`). The WHERE id today.
    pub world: String,
    /// The character living in that save (`WorldSave.character_name`).
    pub character: String,
    /// The save's start (data/homes/starts.ron: "homestead", "cabin") for the inline summary.
    pub design: String,
    /// Save timestamp (unix seconds), shown as "last played".
    pub timestamp: u64,
}

#[cfg(feature = "native")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuiPage {
    /// In-game, no menu overlay (HUD still visible).
    None,
    /// Title screen: Play, Settings, Quit.
    Title,
    // ── Tool pages ──
    Settings,
    Inventory,
    Tasks,
    Maps,
    /// The Market (one page since 2026-11-27, when the Trade page and its `Trade` variant joined it,
    /// page audit 2026-11-24): the listings, your trades in progress at the top, a trade started from
    /// a listing or with a person, the finished ones in your history. pages/market.rs, its trades part
    /// pages/market_trades.rs.
    Market,
    /// Profile, your own page (called `Real` in code until 2026-11-27, renamed to what people see):
    /// one page with a section_nav sidebar folding in the profile's sections (body, identity,
    /// notes, network, interests, skills, social links, streaming) plus Wallet, Market and
    /// Organisations. pages/profile.rs.
    Profile,
    // v0.1147: GuiPage::Civilization removed (its Mission Dashboard lives in the Humanity tab; docs/PAGES.md).
    Chat,
    Calculator,
    Music, // explore, tune, keep, export and see the game's music (docs/design/music-page.md)
    Notes,
    Calendar,
    Crafting,
    Wallet,
    /// Stuff (2026-12-10, docs/design/stuff.md): the things you own in real life, how many and where
    /// each is kept, encrypted on this device; the page the Stuff category opens. pages/stuff.rs.
    Stuff,
    BugReport,
    // Guilds retired into Orgs on 2026-11-15 (docs/design/organisations.md, "Decided"): a guild's member list sat in the clear on one server.
    Orgs, // organisations: members, roles, invitations, the directory, the audit log (docs/design/organisations.md)
    // v0.415.0 removed Resources (into the Library) and Onboarding (into Humanity and Quests).
    Library,
    Donate,
    Studio,
    /// Watch live streams inside the app (v0.857). The viewer half of Studio:
    /// lists what is live from /api/live and plays a selected MJPEG stream.
    /// Mirrors the web `/watch` page.
    Watch,
    /// The Files page (called the Media page until 2026-10-19, when the developer's Files page joined
    /// it as its places; docs/design/files-showcase.md): what people chose to show, the server's
    /// shared files, the app's own folder and Your folders; pages/files.rs.
    Files,
    /// Apps (2026-10-19): games, HumanityOS's own tools, other programs, help, services and what you added, one page; pages/apps.rs (was Games and Tools).
    Apps,
    Quests,
    /// Server / group administration settings page. Opened from the cog
    /// menu on the server or group row in the chat sidebar.
    ServerSettings,
    // v0.479: GuiPage::GameAdmin removed. Game-world bans folded into a
    // subsection of Server Settings > ADMIN (game_admin::draw_section), so the
    // nav has one fewer button. The two ban systems stay structurally separate
    // (disjoint tables + a distinct subsection with the free-speech disclaimer).
    /// Identity hub: DID, Verifiable Credentials, trust score, AI status.
    /// Mirrors the web `/identity` page.
    Identity,
    /// Local + civilization-scope governance: proposals, votes, tally.
    /// Mirrors the web `/governance` page.
    Governance,
    /// Location-aware rules + rights, nested Humanity -> locality (v0.496).
    Laws,
    /// How-to (2026-10-23, docs/design/how-to.md): step-by-step procedures for real life and for
    /// this app, from data/how_to/, with runs kept on this device. Beside the Library in the nav.
    HowTo,
    // 2026-10-20: the Recovery variant went with the Platform tab. Recovery
    // through trusted people is a subsection of Settings > Account now
    // (pages/settings/recovery.rs); the website keeps /recovery.
    // v0.197.0: removed Agents and AiUsage GuiPage variants. Operator
    // 2026-05-08: "That AI Agents page also seems useless. As well as
    // the AI usage." Multi-AI orchestration is handled via
    // data/coordination/* + the relay agent_sessions table — the UI
    // pages weren't pulling their weight. The page modules + state
    // fields were removed in the same release.
    // v0.1145: GuiPage::Cosmos DELETED (merged into Maps). Both variants
    // rendered the identical cosmos::draw page since v0.203.2, so nav
    // highlight and back-stack behaved differently by entry path. "Maps"
    // is the one name (nav map open item 1, operator call 2026-08-16);
    // The "cosmos" config string that still parsed to Maps went in Maps
    // increment 0 (2026-10-20): nobody uses the app yet, so no alias.
    /// QA testing tasks — operator-facing checklist of features to manually verify.
    /// Each task has Mark Passed / Report Issue buttons that post results to chat.
    Testing,
    /// The Websites page (named Browser until 2026-12-11, when one name for both apps was
    /// agreed: docs/design/navigation.md section 16.1): the websites database (`data/web/sites.json`) as
    /// site cards, and, when the readable-web opt-in is on, the in-app web
    /// view that reads a site's pages without a browser engine or
    /// JavaScript (docs/design/readable-web.md). Opt-in off = cards open
    /// the OS browser.
    Websites,
    /// Play's own page, the game's hub (navigation rung 2, 2026-11-03; the hub, 2026-11-11): the
    /// world you will enter with its Enter the world button, and a card for each page of the Play
    /// row (Characters, Quests, Inventory, Crafting) with what is in it now. A press on Play opens
    /// it and never goes into the world. pages/play.rs. (A Play variant of v0.360, a tab folding Crafting and Studio, went
    /// in v0.415.0: an unrelated page of the same name.)
    Play,
    /// Ship status (in-world screens rung 3, the control room, 2026-11-27): the home's power, water
    /// and air live, and its tie to the ship's reactor, the numbers the HUD's line and the dev
    /// MCP's game_home_state read. pages/ship_status.rs. Desktop only (no game on the web).
    ShipStatus,
    YourHome, // Your home (companion play rung 1, 2026-11-28): the whole home, read only, under Play. pages/your_home.rs.
    Menu, // The Menu page, every page in one list (docs/design/navigation-redesign.md section 4, 2026-11-30): pages/menu/.
    /// Dev, the developer tools tab (2026-10-20): a section_nav over Bugs,
    /// Testing, Performance, Dev and Planet Tuner (pages/dev_tab.rs). It
    /// replaced the Platform tab (v0.360), whose Calculator, Notes, Calendar
    /// and Websites are on the Apps page and whose Recovery is in Settings.
    Dev,
    /// Cheats (2026-12-11, the category between Dev and Settings; docs/design/cheats.md): every
    /// cheat in one place, its switch and the play mode they need. pages/cheats.rs. Desktop only.
    Cheats,
    /// Humanity — the collective / mission tab (v0.360): section_nav folds the
    /// Community/Mission Dashboard (Civilization) + Governance, Directory
    /// (Identity), Donate. What the H button opens, and the first-boot landing.
    Humanity,
    /// Home — your offline homestead (v0.379): the Fibonacci homestead Design
    /// browsed as rooms + bill-of-materials + power/water demand + a self-
    /// sufficiency summary. The "homes as save profiles" surface, offline-first
    /// (server/real homes come later). See pages/homes.rs + homes-as-profiles.md.
    Homes,
    /// Relays — the Relay Control Center (v0.846): one main-menu entry to manage
    /// every relay the operator owns from one PC. Left rail lists the operator's
    /// relays; the detail has Health / Control / Config tabs. Elevates the
    /// Server Settings ops panels into a top-level, multi-relay surface. See
    /// docs/design/in-app-ops.md "Relay Control Center".
    RelayControl,
    // v0.699.0: removed the two-tier-nav-era category-browse subsystem --
    // the 5 Overview* category landing pages (OverviewReality/Sim/Tools/
    // Settings/Dev) and the 12 Settings* sub-page variants (SettingsAccount
    // .. SettingsUpdates). All 17 were dead since the v0.196 single-row nav
    // rewrite: nothing navigated to an Overview page, and the Settings*
    // variants were only reachable as cards on the (unreachable)
    // OverviewSettings. Settings content lives in `settings.rs` (its own
    // internal SettingsCategory router, still fully reachable via the
    // top-level Settings tab); the stranded working pages Calculator/Files
    // (then in Platform; on Apps since the Platform tab went, 2026-10-20) and Trade/Guilds (Trade now in Real; Guilds retired into Orgs, 2026-11-15) were rehomed in the
    // same release. See the 2026-07-04 page-access audit.
}

/// Tracks all GUI state for the native app.
#[cfg(feature = "native")]
pub struct GuiState {
    /// The page on screen (`None`: the 3D world). Written only by the history (gui/history.rs:
    /// `go`, `go_to`, Back, Forward, the world's entry and exit), which `tests/page_change_lint.rs`
    /// holds.
    pub active_page: GuiPage,
    /// Back and Forward (navigation rung 4, docs/design/navigation.md section 10): the steps this
    /// session went through and where it is among them, in memory only. Each step remembers
    /// whether its page was opened FROM inside another, so Escape backs out of it to that page;
    /// operator 2026-05-08: "if I'm in nested pages like that esc needs to reliably take people
    /// back to the previous menu/page". The page Escape in the world brings back is its current
    /// step's.
    pub history: crate::gui::history::History,
    /// Chat, messages, groups and organisations (src/gui/areas/chat.rs; docs/design/base-service.md, prep B).
    pub chat: crate::gui::areas::chat::ChatArea,
    /// Which view the in-world chat panel shows (increment 1c): Channels /
    /// Dms / Groups / Options. Session-persistent -- Esc-close keeps it, so
    /// the panel reopens where you left off; see `IngameChatMode`.
    pub ingame_chat_mode: IngameChatMode,
    /// Show the passive bottom-left chat feed while playing (hud.rs). Toggled
    /// from the in-world panel's Options tab; persisted in AppConfig so the
    /// preference survives restarts (GUI-first configurability).
    pub hud_chat_feed_visible: bool,
    /// Max height (px) of the in-world chat panel's message list. Adjustable
    /// from the Options tab (slider); persisted in AppConfig.
    pub ingame_chat_panel_height: f32,
    /// People, creatures and talk in the world (src/gui/areas/world_people.rs; docs/design/base-service.md, prep B).
    pub world_people: crate::gui::areas::world_people::WorldPeopleArea,
    /// Characters, the Play picker, saves, skills and quests (src/gui/areas/player.rs; docs/design/base-service.md, prep B).
    pub player: crate::gui::areas::player::PlayerArea,
    /// Homes, gardens, farming, mining and vehicles (src/gui/areas/homes.rs; docs/design/base-service.md, prep B).
    pub homes: crate::gui::areas::homes::HomesArea,
    /// Acting in the world: the requests the frame takes (src/gui/areas/acting.rs; docs/design/base-service.md, prep B).
    pub acting: crate::gui::areas::acting::ActingArea,
    /// Dev tools and cheats for the world (src/gui/areas/world_dev.rs; docs/design/base-service.md, prep B).
    pub world_dev: crate::gui::areas::world_dev::WorldDevArea,
    /// Tool pages: tasks, calendar, notes, calculator, files, websites, library, maps, Watch, music and Testing (src/gui/areas/tools.rs; docs/design/base-service.md, prep B).
    pub tools: crate::gui::areas::tools::ToolsArea,
    /// The world's state mirrored each frame (src/gui/areas/world.rs; docs/design/base-service.md, prep B).
    pub world: crate::gui::areas::world::WorldArea,
    /// Identity, unlocking and keys (src/gui/areas/identity.rs; docs/design/base-service.md, prep B).
    pub identity: crate::gui::areas::identity::IdentityArea,
    pub settings: SettingsState,
    /// Calls and voice (src/gui/areas/calls.rs; docs/design/base-service.md, prep B).
    pub calls: crate::gui::areas::calls::CallsArea,
    /// Updates and notices (src/gui/areas/updates.rs; docs/design/base-service.md, prep B).
    pub updates: crate::gui::areas::updates::UpdatesArea,

    // ── Onboarding state ──

    /// Whether the user has completed first-run onboarding.
    pub onboarding_complete: bool,
    /// Current onboarding step (0 = welcome, 1 = server connect, 2 = identity, 3 = done; the
    /// language step, first of all, is `pages::title::language::STEP`, where a new state starts).
    pub onboarding_step: u8,
    /// Whether the first run's language step has preselected the device's language this run (it
    /// does so once, the first time it is drawn: `pages::title::language::preselect`).
    pub language_step_preselected: bool,
    /// Servers: settings, admin, relay control, host node and backups (src/gui/areas/servers.rs; docs/design/base-service.md, prep B).
    pub servers: crate::gui::areas::servers::ServersArea,
    /// Profile and people (src/gui/areas/profile.rs; docs/design/base-service.md, prep B).
    pub profile: crate::gui::areas::profile::ProfileArea,
    // v0.197.0: removed `context_real`. Real/Sim toggle deleted —
    // pages commit to Real, game-mode equivalents live inside the
    // game loop (FPS) rather than as toggleable views.
    /// Whether the first-run concept tour (Onboarding page) has been completed (v0.198.0): new users
    /// land on it after identity setup, and once they open the Chat from it (or skip it) this flips
    /// true; installs from before it default to true through the AppConfig migration.
    pub concept_tour_seen: bool,
    /// The controls hint (I, E, hold Alt, hold F1) was shown on the first entry into the world;
    /// it is shown once ever (AppConfig `controls_hint_shown`, gui/first_steps.rs).
    pub controls_hint_shown: bool,
    /// Where the person is in the first-five-minutes tour (AppConfig `first_minutes`).
    pub first_minutes: first_minutes::FirstMinutes,
    /// Default page to load after onboarding (Chat by default).
    pub default_page: GuiPage,

    // ── Tasks page state (docs/design/tasks.md: two lists, never merged) ──

    // ── Profile state ──
    // Body & Measurements: kept on this device, encrypted (`private_profile`, with the notes below).
    // The Network Profile's pronouns, location and website, saved with the profile (own_profile.rs).
    /// Building and the construction editor (src/gui/areas/build.rs; docs/design/base-service.md, prep B).
    pub build: crate::gui::areas::build::BuildArea,
    /// Market, listings, trades and wallet (src/gui/areas/market.rs; docs/design/base-service.md, prep B).
    pub market: crate::gui::areas::market::MarketArea,

    // ── NPC walk-up talk (v0.797, operator: "I can't interact with NPCs at all") ──
    // Interests
    // Skills

    // ── Map state ──
    /// The Dev page's open part, an id from `pages::dev_tab::SECTIONS` (the Dev row's items open
    /// them since navigation rung 2; the Humanity page has no parts since then).
    pub active_dev_section: String,

    // ── Market state ──


    // ── Calculator state ──

    // ── Calendar state ──

    // ── Notes state ──

    // ── Civilization state (live from GET /api/civilization, v0.757) ──
    /// Governance, laws, civilization and donations (src/gui/areas/governance.rs; docs/design/base-service.md, prep B).
    pub governance: crate::gui::areas::governance::GovernanceArea,

    // ── Watch page state (in-app stream viewer, v0.857) ──

    /// How the top menu shows (2026-11-30, pages/menu/prefs.rs): button style, the breadcrumb's
    /// separator, which top bar, and the last room on each server. Saved in config.json.
    pub nav: crate::gui::pages::menu::prefs::NavPrefs,


    pub toasts: Vec<Toast>,
    /// Toasts queued from engine code that has no egui clock (v0.890, e.g.
    /// the F6 bookmark save in the raw input path). Drained by draw_toasts,
    /// which stamps them with the real egui time.
    pub pending_toasts: Vec<(String, ToastKind)>,
    /// Same queue for NOTICES: longer-lived Info toasts carrying something
    /// the player needs to read rather than a confirmation (the offline
    /// progression "while you were away" line). See `GuiState::notice`.
    pub pending_notices: Vec<String>,
    /// Whether a popup asking for a decision (the privacy choice, the passphrase at start, the
    /// death screen) was open on the last frame: set after each UI pass by engine/frame_ui_run.rs
    /// from gui/layers.rs `deciding`. The world's notices wait while one asks (BUG-316).
    pub decision_open: bool,

    // ── Wallet state ──

    // ── Crafting state ──

    // ── Survival / nutrition state ──


    // ── Gardening state ──

    // ── Mining / drones state ──

    // ── Skills / progression state ──

    // ── Bridged game state (written by lib.rs each frame) ──

    /// The item registry (data/items.csv) the Inventory card reads names, categories and
    /// descriptions from. Set by every load and reload of the registries (engine/registry_reload.rs
    /// `mirror`, 2026-12-11; the card parsed items.csv itself until then).
    pub item_registry: humanity_systems::inventory::ItemRegistry,
    /// Keymap reference (v0.465): true while F1 is held; shows the bindings for the current
    /// screen/mode. Loaded once from data/keymaps.ron.
    pub keymap_visible: bool,
    pub keymaps: Vec<crate::gui::pages::keymap::KeymapContext>,
    /// Help panel pinned OPEN by the top-right "?" button (v0.1212). F1 is a
    /// hold-to-glance; this is the sticky twin, so the panel renders when either
    /// `keymap_visible` (F1 down) or this is true. The button flips to "X" while
    /// set, and Esc clears it. Never persisted: help starts closed each run.
    pub help_panel_pinned: bool,
    /// Mirror of the OS cursor state (`EngineState::cursor_free`), written by
    /// lib.rs `reconcile_cursor` every time it derives the cursor from the
    /// flags, so GUI code can ask "can the operator actually click right
    /// now?" without touching winit. Added 2026-09-05 for the F10 sidebar's
    /// collapse tab (critic finding): under CursorGrabMode::Confined the
    /// INVISIBLE cursor still slides to the window edge on a sustained turn,
    /// so a click-sensing strip at x 0..22 would swallow the operator's next
    /// fire/interact click and pop the sidebar open mid-flight. The tab is
    /// therefore only drawn while this is true (F10 still expands it). Not
    /// authoritative: read-only for GUI code, only lib.rs writes it.
    pub cursor_free: bool,
    /// Third-party attributions from data/credits.ron, loaded once at startup.
    /// Several are licence obligations - see crates/humanity-core/src/credits.rs.
    pub credits: humanity_core::credits::Credits,
    pub audio_input_device: String,
    pub audio_output_device: String,
    pub audio_input_devices: Vec<String>,
    pub audio_output_devices: Vec<String>,
    pub audio_devices_loaded: bool,
    // ── v0.488 voice input prefs (persisted via AppConfig) ──────────────
    /// The keymap (Settings > Controls): data/keybinds.toml's defaults with the person's own
    /// keybinds.toml over them (2026-12-08, src/config/keybinds_file.rs); the key handler resolves
    /// every key event through it.
    pub keybinds: humanity_core::input::bindings::Keybinds,
    /// reuse: a request: a change to `keybinds` the person's own key file has not had yet. The frame's tail
    /// writes the file (`config::keybinds_file::save_if_changed`); config.json is never touched for a key.
    pub keybinds_dirty: bool,
    /// Runtime: what is wrong with a key file the game refused (its name and each problem's words),
    /// shown on Settings > Controls until the file reads. Empty when both files read.
    pub keybind_file_problems: Vec<(String, Vec<String>)>,
    /// Runtime: where the person's key file was kept whole (`keybinds.kept-<n>.toml`) when the
    /// Controls page wrote over it while it did not read (BUG-479, `keybinds_file::save_if_changed`).
    /// Settings > Controls says so, with the path, for the rest of the session.
    pub keybind_file_kept: Option<std::path::PathBuf>,
    /// Runtime: Some((action, secondary_slot)) while the Controls page (or Settings > Audio's push
    /// key) waits for the next key press to become that bind. The Back key cancels, Delete clears
    /// the slot. Not persisted.
    pub keybind_capture: Option<(humanity_core::input::bindings::GameAction, bool)>,
    /// Runtime: while a capture is armed, the modifier key pressed on its own (Left Ctrl, ...): a
    /// key pressed while it is held makes a chord, letting it go binds the modifier itself.
    pub keybind_capture_modifier: Option<String>,
    /// Runtime: a bind attempt hit a key another action already holds. The
    /// Controls page shows a confirm (move the key or keep it). Fields:
    /// (action being bound, secondary slot, key name, current holder).
    /// Not persisted.
    pub keybind_conflict:
        Option<(humanity_core::input::bindings::GameAction, bool, String, humanity_core::input::bindings::GameAction)>,
    /// Runtime: one-line status under the bind grid (a key the operating system keeps, and why).
    /// Empty = nothing to say. Not persisted.
    pub keybind_status: String,
    /// reuse: a request: settings were changed this frame (signals lib.rs to apply them).
    pub settings_dirty: bool,
    /// The theme file (data/gui/theme.ron) is to be written at the frame's end: the Cheats page's
    /// switch (`Theme::cheats_enabled`, 2026-12-11) saves itself, never from inside a page.
    pub pending_theme_save: bool,
    /// Request to quit the application.
    pub quit_requested: bool,

    // ── Passphrase / key encryption state ──


    // ── v0.278.0 auto-unlock state ──

    // ── Donation address config ──


    // ── Chat user profile modal ──



    // ── Create group modal (P2P signed-object groups, v0.295+) ──

    // ── Join group modal ──


    // ── Active P2P-group conversation (inline, channel-style) ──
    // A P2P group opens like a channel: clicking it sets
    // `chat_active_channel = "p2pgroup:<id>"` and its decrypted messages render
    // in the SAME center panel as channels/DMs (no modal). All network/crypto
    // for a group runs on a BACKGROUND THREAD (v0.303.0) so switching is
    // instant and the periodic refresh never freezes the UI — the worker sends
    // a `GroupLoad` back over a channel and the GUI applies it on the main
    // thread. These fields cache the applied result.

    // ── Sidebar section settings popups (v0.195.0) ──
    // Rendered as floating Areas anchored below the section's cog
    // button. Using GuiState fields instead of egui's popup machinery
    // because the previous `popup_below_widget(... CloseOnClick ...)`
    // pattern self-closed on the trigger click — the popup flickered
    // on for one frame then disappeared (operator bug 2026-05-08).






    // ── Game admin: game-world bans, STRUCTURALLY SEPARATE from chat bans
    //    (v0.474). Free speech is a right (chat is never affected); playing on
    //    the shared MMO world is a privilege. These read the relay's
    //    `game_banned_keys` table, never `banned_keys`. See pages/game_admin.rs
    //    + docs/design/characters-and-servers.md.

    // ── The Play picker (docs/design/play-characters.md). The screen composes
    //    ONE pairing: a WHO (character) entering a WHERE (a local home world or
    //    a server world). Play repeats the last pairing, Characters always
    //    opens the picker. See pages/showroom.rs (mode 0).

    // ── Channel edit modal ──
    /// Whether the slash commands help modal is visible.
    pub show_help_modal: bool,

    // ── Server settings page (mod / admin actions) ──
    // ── Relay Control Center (v0.846) ──

    // ── In-app VPS console (v0.858): run server commands over SSH from the app ──


    // ── Debug console state ──

    /// Whether the F12 debug console overlay is visible.
    pub debug_console_visible: bool,
    /// Ring buffer of timestamped debug log lines for the overlay.
    pub debug_log: Vec<String>,

    // ── External catalog (loaded from data/external/catalog.json): free
    //    software plus real-world help services, rendered by the Apps page ──

    // ── Page taxonomies (Infinite-of-X migrations, v0.123.0) ──
    /// Equipment slots for the inventory page (`data/inventory/equipment_slots.json`).
    pub equipment_slots: Vec<(String, String)>,
    /// Bug-report severity labels (`data/bugs/taxonomy.json`).
    pub bug_severities: Vec<String>,
    /// Bug-report category labels (`data/bugs/taxonomy.json`).
    pub bug_categories: Vec<String>,
    /// Crafting category filters (`data/crafting/categories.json`).
    pub crafting_category_groups: Vec<CraftCategoryGroup>,
    /// Marketplace category vocabulary (`data/market/categories.json`).
    pub market_categories: Vec<MarketCategory>,
    /// Preview opt-in: render the new two-tier nav (Reality / Sim / Tools /
    /// Settings + sub-pages) instead of the legacy single-row nav. Toggled
    /// from the [≡] / [▤] button in the nav itself. Not persisted yet so
    /// each launch starts on the legacy nav until operator picks a winner.
    pub nav_two_tier: bool,
    /// Active top-tier category id when nav_two_tier is on.
    /// One of: "reality", "sim", "tools", "settings".
    pub nav_top_category: String,
    // v0.197.0: ai_usage_filters removed (AI Usage page deleted).
    // v0.415.0: onboarding_concepts + onboarding_core_pages removed with the
    // standalone onboarding page. NOTE (audit 2026-07-30): the claim that "the
    // web /onboarding page still reads the JSON files" is NOT true, and may
    // never have been. web/pages/onboarding.html fetches quests.json only, so
    // data/onboarding/core_pages.json and core_concepts.json are read by
    // nothing on either client. They are good plain-language content and are
    // kept as the source for the in-app documentation item in PRIORITIES,
    // rather than deleted, but nothing renders them today.

    // ── Universal help modal (loaded from data/help/topics.json) ──
    /// Registry of help topics. Populated at startup from data/help/topics.json.
    pub help_registry: crate::gui::widgets::help_modal::HelpRegistry,
    /// ID of the currently-open help topic, if any. Setting this opens the help modal.
    pub active_help_topic: Option<String>,

    // ── The learn-by-doing chains (data/onboarding/quests.json, which the Tasks page reads
    //    itself since 2026-10-30) ──
    /// Map of "chain_id:step_id" -> done?. Persisted via
    /// `AppConfig::onboarding_quest_progress`, written the moment a step is
    /// ticked. (This comment claimed persistence from v0.415 until v0.1066
    /// while no such config field existed and every tick was discarded on
    /// exit; the field is real now.)
    pub onboarding_quest_progress: std::collections::HashMap<String, bool>,

    // ── Inline image cache (for chat attachments) ──

    // ── Studio state ──

    // ── Chat panel collapse state (persisted in config) ──

    // ── Chat panel resize/lock state ──

    // ── Identity / Governance page state (v0.115.0), and Settings' Recovery lookups ──
    // ── Governance live data (v0.660) ──
    // ── Laws page (v0.496) ──

    // v0.197.0: AI Usage page form state removed (page deleted).
}

#[cfg(feature = "native")]
impl GuiState {
    /// Remember the pairing that was just entered, so Play can repeat it
    /// (docs/design/play-characters.md, open question 1: automatic last
    /// pairing, no manual default toggle). The caller persists the config.
    pub fn record_pairing(&mut self) {
        self.player.launcher_last_character = self.player.launcher_who.clone();
        self.player.launcher_last_world = match self.player.launcher_where_kind {
            // "home:" with an empty name is the fresh homestead, which is a
            // real pairing: the empty STRING is what means "nothing recorded".
            LauncherWhere::Home => format!("home:{}", self.player.launcher_selected_world),
            LauncherWhere::Server => match &self.player.launcher_selected_server {
                Some(id) => format!("server:{id}"),
                None => String::new(),
            },
            // Closed Net holds its own characters; nothing local to replay.
            LauncherWhere::ClosedNet => String::new(),
        };
    }

    /// Restore the last pairing into the picker's selection and ask lib.rs to
    /// load its character. Returns false when there is nothing to repeat (first
    /// run, or a pairing shape this build no longer understands), which is the
    /// caller's signal to open the picker instead.
    pub fn apply_last_pairing(&mut self) -> bool {
        let last = self.player.launcher_last_world.clone();
        if let Some(id) = last.strip_prefix("server:") {
            if id.is_empty() {
                return false;
            }
            self.player.launcher_where_kind = LauncherWhere::Server;
            self.player.launcher_selected_server = Some(id.to_string());
            // Shared: the co-presence gate joins the server world.
            self.world_people.copresence_solo = false;
        } else if let Some(world) = last.strip_prefix("home:") {
            self.player.launcher_where_kind = LauncherWhere::Home;
            self.player.launcher_selected_world = world.to_string();
            // Solo: no game_join, no avatar in the shared world.
            self.world_people.copresence_solo = true;
        } else {
            return false;
        }
        self.player.launcher_who = self.player.launcher_last_character.clone();
        // A home pairing loads its character's save by name. A server pairing loads none: the
        // server's own save (made fresh, ship homes increment 6) is taken up by
        // engine/save_slot.rs `follow`, and loading your own home's save there would carry your
        // own home's things into the server's world.
        if !self.player.launcher_who.is_empty() && self.player.launcher_where_kind == LauncherWhere::Home {
            self.player.launcher_pending_load = Some(self.player.launcher_who.clone());
        }
        true
    }

    /// Full-PQ: derive the Dilithium3 identity + Kyber768 DM key from
    /// the unlocked identity (`identity_keys`), sign our key card,
    /// load this identity's pinned key cards, and force a clean reconnect
    /// so `identify` sends the card. Idempotent; a no-op if the seed isn't
    /// unlocked. MUST be called from every path that puts the seed into
    /// memory (passphrase unlock, seed recovery, legacy plaintext load) —
    /// otherwise the client has its persisted Dilithium identity but NO
    /// key card, so nobody can send it encrypted DMs.
    pub fn apply_pq_identity(&mut self) {
        let keys = match self.identity.identity_keys.as_ref() {
            Some(s) => s.clone(),
            None => return,
        };
        // The wallet's address, from its own key under its own label (src/net/identity.rs).
        self.market.wallet_address = keys.wallet_address();
        match keys.pq_identity() {
            Ok(pq) => {
                self.profile.profile_public_key = pq.dilithium_hex;
                // Our key card, and the pins of THIS identity (another identity's pinned keys
                // must never seal anything for this one).
                crate::engine::key_cards::on_identity(self);
                // Force a clean reconnect: drop the socket and clear the
                // reconnect guards so the auto-connect path re-runs and
                // sends the key card at identify. Without this the relay
                // never learns our card and no peer can seal a DM to us.
                self.chat.ws_client = None;
                self.chat.ws_manually_disconnected = false;
                self.chat.ws_reconnect_timer = 0.0;
                self.chat.ws_reconnect_attempts = 0;
                // Parked connections were identified under the PREVIOUS
                // identity; their sockets are stale the moment the key
                // changes. Drop them all (closing the sockets) -- they
                // reconnect fresh when visited or, later, by the
                // connect-to-all pass.
                self.chat.connections.clear();
                self.profile.own_profile = Default::default(); // the old identity's copies never go under the new key
                // Governance vote tracking is PER IDENTITY (adversarial review
                // 2026-07-01): a different seed is a different voter DID, so the
                // previous identity's session votes must not label rows or
                // suppress vote buttons for this one.
                self.governance.governance_my_votes.clear();
                self.governance.governance_vote_rx = None;
                self.governance.governance_vote_status.clear();
                let kp = humanity_core::text::prefix(&self.profile.profile_public_key, 16);
                log::info!("PQ identity applied (Dilithium {kp}…); reconnecting to send its key card");
            }
            Err(e) => log::error!("apply_pq_identity: PQ derivation failed: {e}"),
        }
    }

    /// Push a confirmation toast (v0.861, lives `TOAST_LIFE`). `now` is the current egui time
    /// (`ui.ctx().input(|i| i.time)`). Use this after any save/apply so the action
    /// is never silent -- e.g. `state.toast("Theme saved", ToastKind::Success, now)`.
    pub fn toast(&mut self, text: impl Into<String>, kind: ToastKind, now: f64) {
        self.push_toast(Toast { text: text.into(), created: now, kind, life: TOAST_LIFE });
    }

    /// A toast the player has to READ, not just notice: an Info toast that
    /// stays up for `NOTICE_LIFE` seconds instead of the 2.6 s confirmation.
    pub fn notice(&mut self, text: impl Into<String>, now: f64) {
        self.push_toast(Toast { text: text.into(), created: now, kind: ToastKind::Info, life: NOTICE_LIFE });
    }

    /// One toast onto the stack. THE SAME WORDS ARE NEVER STACKED TWICE (BUG-316, 2026-11-15): a
    /// brand-new identity entering the world was told each flowering bed twice within a second
    /// (the home's world, then the server's), eight four-line notices piled up the middle of the
    /// screen over the first-run privacy window. A toast already showing with these words is
    /// brought to the top of the stack with a fresh life instead. The stack is capped so a
    /// rapid-fire loop can't grow it unbounded.
    fn push_toast(&mut self, toast: Toast) {
        self.toasts.retain(|t| t.text != toast.text);
        if self.toasts.len() > 6 {
            self.toasts.remove(0);
        }
        self.toasts.push(toast);
    }

    /// True while an in-world MODAL PANEL is open (the interactive chat panel,
    /// the walk-up creature editor, or the NPC dialogue card). THE single
    /// predicate for the modal input plumbing in lib.rs -- reconcile_cursor's
    /// want_free, the mouse-look gate, the keyboard guard, the mouse-button
    /// guard, and the wheel gate all call this, so a future in-world modal is
    /// a one-line addition HERE instead of a five-site scavenger hunt (missing
    /// one site re-introduces the "typing 'i' opens the inventory" class of
    /// bug). (v0.779; NPC talk card joined v0.797)
    pub fn in_world_modal_open(&self) -> bool {
        self.chat.chat_input_active || self.world_dev.cheat_edit_target.is_some() || self.world_people.npc_talk_target.is_some()
    }

    /// True while an in-world PANEL with buttons is open that is not a modal
    /// (2026-10-04, the first-hour audit's F2): the trading post's vendor
    /// window, the first-connect "Choose your privacy" window, or a pinned
    /// machine card (E opened it; its Fill, Take and Trade buttons sit under
    /// it). They needed Alt held, which nothing on screen says. Now the cursor
    /// is free and mouse-look stops while one is open, as for a page
    /// (`engine::input::cursor_free_for` and `mouse_look_allowed`). Unlike
    /// `in_world_modal_open` it does not take the keyboard: WASD still walks
    /// and E still closes the card. A pin whose card is not drawn (its index
    /// past the labels, which is how the HUD decides) does not count.
    pub fn in_world_panel_open(&self) -> bool {
        self.acting.vendor_open
            || self.profile.privacy_tier_prompt_open
            || self.build.selected_machine.is_some_and(|i| i < self.build.machine_labels.len())
    }

    /// A page shows `view` this frame (2026-10-04): a quest step that asks
    /// for it ("check your vitals") sees it (`views_on_screen`).
    pub fn on_screen(&mut self, view: &'static str) {
        if !self.world.views_on_screen.contains(&view) {
            self.world.views_on_screen.push(view);
        }
    }

    /// The F10 Cloud dev sidebar is open AND expanded (2026-09-05). This is
    /// the "hold Alt" condition made sticky: lib.rs frees the OS cursor and
    /// suppresses mouse-look while it is true (reconcile_cursor + the
    /// DeviceEvent::MouseMotion gate, the same two sites `alt_held` uses),
    /// so the operator can scroll and click the panel without holding Alt.
    /// It is deliberately NOT part of in_world_modal_open: that gate also
    /// swallows key presses (F10 itself, movement keys, F9 flight), and the
    /// operator flies around while flipping these switches. Collapsed or
    /// closed = false = the cursor state the game would have anyway.
    pub fn cloud_dev_sidebar_expanded(&self) -> bool {
        self.world_dev.show_cloud_dev_panel && !self.world_dev.cloud_dev_collapsed
    }

    /// THE cheats gate (task #50; named for the Cheats page since 2026-12-11): the play mode
    /// must grant Cheats (mode == Dev) AND the cheats switch (on the Cheats page) must be on.
    /// Every cheat funnels through this one predicate -- the Cheats page (spawn, travel, fly,
    /// stock up), the G walk-up creature editor, the F9 fly key and the fly/FTL per-frame sync --
    /// so the surfaces can't drift apart. Both flags stay independently togglable (forever-dev
    /// norm: the mode is the master, cheats_enabled the extra kill-switch for demos).
    pub fn cheats_active(&self, theme: &theme::Theme) -> bool {
        self.settings.play_mode.allows(crate::config::Capability::Cheats)
            && theme.cheats_enabled
    }

    /// Close every in-world modal panel (Esc, death, or a mode change). One
    /// list so a close path can't drift out of sync with a panel added later.
    pub fn close_in_world_modals(&mut self) {
        self.chat.chat_input_active = false;
        self.chat.chat_input_focus_pending = false;
        self.world_dev.cheat_edit_target = None;
        self.world_dev.cheat_edit_snapshot_pending = false;
        self.world_people.npc_talk_target = None;
    }

    /// Advance the open NPC dialogue card to its next line (v0.797). Shared by
    /// the card's More button and the repeat-E press so the two paths can never
    /// cycle differently. Cycles dialog[]; an NPC that shipped only greetings
    /// cycles those instead, so More always does SOMETHING when lines exist.
    pub fn npc_talk_advance(&mut self) {
        // The talk card (rung 3) takes E first: a letter while typing, the chosen topic's next line.
        if self.world_people.talk.on_e() {
            return;
        }
        let lines = if self.world_people.npc_talk_dialog.is_empty() {
            &self.world_people.npc_talk_greetings
        } else {
            &self.world_people.npc_talk_dialog
        };
        let Some((i, line)) = crate::net::sync::next_dialog_line(lines, self.world_people.npc_talk_index)
        else {
            return; // nothing to say: keep whatever the card shows
        };
        let line = line.to_string();
        self.world_people.npc_talk_index = Some(i);
        self.world_people.npc_talk_line = line;
    }
}

#[cfg(feature = "native")]
impl Default for GuiState {
    fn default() -> Self {
        Self {
            active_page: GuiPage::Title,
            history: Default::default(),
            chat: Default::default(),
            ingame_chat_mode: IngameChatMode::Channels,
            hud_chat_feed_visible: true,
            ingame_chat_panel_height: 160.0,
            world_people: Default::default(),
            player: Default::default(),
            homes: Default::default(),
            acting: Default::default(),
            world_dev: Default::default(),
            tools: Default::default(),
            world: Default::default(),
            identity: Default::default(),
            settings: SettingsState::default(),
            calls: Default::default(),
            updates: Default::default(),

            onboarding_complete: false,
            onboarding_step: crate::gui::pages::title::language::STEP,
            language_step_preselected: false,
            servers: Default::default(),
            profile: Default::default(),
            concept_tour_seen: false,
            controls_hint_shown: false,
            first_minutes: first_minutes::FirstMinutes::default(),
            // The title screen, the Boot page's default (operator 2026-12-11, "Yes, open Title").
            default_page: GuiPage::Title,

            // Task board defaults

            // Profile defaults
            build: Default::default(),
            market: Default::default(),
            // Populated from data/skills/default_profile.json at startup
            // (see lib.rs `load_default_player_skills`). Empty at construction.

            // Free resources only in a mode that gives them: none in the default (Normal).
            // Must be an id that EXISTS in profile_page.rs's section_nav list, or the
            // Profile page opens with no sidebar item highlighted (the old
            // "inventory" default was removed from the list long ago).
            active_dev_section: crate::gui::pages::dev_tab::FIRST_SECTION.to_string(),

            // Market defaults

            // Calculator defaults

            // Calendar defaults: today, read above.

            // Notes defaults

            // Civilization defaults
            nav: Default::default(),
            toasts: Vec::new(),
            pending_toasts: Vec::new(),
            pending_notices: Vec::new(),
            decision_open: false,
            governance: Default::default(),

            // Wallet defaults

            // Crafting defaults

            item_registry: Default::default(),
            keymap_visible: false,
            help_panel_pinned: false,
            // Matches EngineState::cursor_free's boot value; reconcile_cursor
            // overwrites it on the first frame it runs.
            cursor_free: false,
            // ── MULTIPLE SCATTERING, ON BY DEFAULT (v0.1331.8) ──
            //
            // Built v0.1288 behind this bit and left OFF with the note "stays
            // off until the interior gate is met by physics": at a close
            // camera the in-cloud mean reached 58 against a physical target
            // of 135 or more, so it was judged insufficient FOR THE INTERIOR.
            //
            // Nobody then asked what it does from ORBIT, and the answer is
            // that its absence was a physics violation on the DEFAULT tier.
            // Measured at approach-2000km-high, noon over the Sahara, with
            // the terrain in the same frame as the control:
            //
            //   off  cloud 120.1  terrain 174.9  ratio 0.69
            //   on   cloud 187.4  terrain 175.3  ratio 1.07
            //   Low tier, for reference             ratio 1.08
            //
            // Cloud albedo is 0.7 to 0.9 and Sahara sand about 0.35, so a
            // daylit deck MUST read brighter than the desert under it. It did
            // not. A single-scattering Beer-Lambert march is dark by
            // construction, because what makes a real cloud bright is photons
            // bouncing inside it many times, which is precisely this term.
            //
            // It also cut the orbital speckle 1.76 to 1.00 percent with NO
            // change to any filter, which is what identified that grain as
            // largely a SYMPTOM of the missing energy rather than a defect of
            // its own (docs/PRIORITIES.md item 2).
            //
            // Cost, from armed GPU timestamps rather than the present-capped
            // frame time: gpu.cloud_screen 5.78 ms off against 5.76 ms on. It
            // is free because it is an analytic Eddington two-stream source,
            // not extra marching.
            //
            // The interior gate it was parked for is still NOT met: the close
            // camera moves 49.9 to 108.3 against that 135+ target. That is a
            // real improvement and an unfinished one, and its own commit says
            // why - the modelled deck is optically thinner than a real cumulus
            // (tau 13 against 27), so the rest is field density work.
            // Off until the far-rung gates G0..G6 pass (contract default).
            // D3 dev bit: off until its gate passes (the A/B default).
            // 1.8 (was 1.0), operator 2026-09-25: clouds "still kind of gray
            // while in high orbit". The unit gain was chosen because it matched
            // the Low tier's cloud-to-terrain ratio (1.07 against 1.08), but the
            // Low tier is only another path, not a physical reference, so
            // matching it proved consistency and nothing about brightness. The
            // physical reference is reflectance: a thick sunlit cloud about 0.8,
            // desert sand 0.35-0.4, so thick cloud should be roughly twice the
            // sand in linear light, which in this tonemap is about 215-225
            // against sand near 180 (the 2026-09-25 fidelity review's estimate).
            // Measured on approach-2000-ms* (Sahara, 2000 km, noon, High), thick
            // cloud p50 / p90 against sand 181: gain 1.0 199 / 219, 1.6 213 /
            // 226, 1.8 223 / 232, 2.2 221 / 232 (the ms arms leave the cloud
            // clock free, so sweeps differ slightly). 1.8 sits in the target;
            // at 2.2 the surface texture starts to wash out, and at 55 km
            // (deck-55-oblique-ms18) 1.8 keeps the cauliflower texture intact.
            credits: humanity_core::credits::Credits::default(),
            audio_input_device: String::new(),
            audio_output_device: String::new(),
            audio_input_devices: Vec::new(),
            audio_output_devices: Vec::new(),
            audio_devices_loaded: false,
            keybinds: humanity_core::input::bindings::Keybinds::default(),
            keybinds_dirty: false,
            keybind_file_problems: Vec::new(),
            keybind_file_kept: None,
            keybind_capture: None,
            keybind_capture_modifier: None,
            keybind_conflict: None,
            keybind_status: String::new(),
            keymaps: Vec::new(),
            // Defaults mirror the 4K quick button so the custom row starts sane.
            settings_dirty: false,
            pending_theme_save: false,
            quit_requested: false,
            // Fresh GuiState has no vault yet; the new-encrypt path stamps
            // `PBKDF2_ITERATIONS_NEW` when the user first picks a passphrase.
            // A loaded legacy config overwrites this with its stored value
            // (defaults to 100_000 via serde for pre-v0.277.0 configs).
            // v0.278.0 auto-unlock — default is opt-out (always prompt).
            // A loaded config overwrites this with the user's stored choice.
            // Game admin (game-world bans, separate from chat bans)
            // The Play picker (WHO/WHERE pairing)
            show_help_modal: false,
            debug_console_visible: false,
            debug_log: Vec::new(),
            equipment_slots: Vec::new(),
            bug_severities: Vec::new(),
            bug_categories: Vec::new(),
            crafting_category_groups: Vec::new(),
            market_categories: Vec::new(),
            // v0.174.0: default to two-tier nav for fresh installs. Existing
            // users with `nav_two_tier=false` saved in config keep their
            // legacy layout until they flip via [▤]; new sessions land on
            // the two-tier layout immediately.
            nav_two_tier: true,
            nav_top_category: "reality".to_string(),
            // v0.197.0: ai_usage_filters removed (page deleted).
            help_registry: crate::gui::widgets::help_modal::HelpRegistry::new(),
            active_help_topic: None,
            onboarding_quest_progress: std::collections::HashMap::new(),

            // Chat panel collapse state (all expanded by default except connection)

            // Chat panel resize/lock state

            // Identity / Governance page state (v0.115.0), and Settings' Recovery lookups

            // v0.197.0: AI Usage page form state removed (page deleted).
        }
    }
}

// The Settings page's state (`SettingsCategory`, `SettingsState` and its defaults) lives in
// gui/settings_state.rs, moved out whole on 2026-12-08 (the file-size ratchet).
mod settings_state;
pub use settings_state::{SettingsCategory, SettingsState};

/// The Profile page's sidebar sections: owned by pages/profile.rs (moved 2026-11-06), named here too.
#[cfg(feature = "native")]
pub use pages::profile::ProfileSection;

// Tests of the crates below that reach the GUI to do it, moved up from beside their code (the crate
// split, 2026-10-31, docs/design/crate-split.md): src/gui/crossing_tests/mod.rs.
#[cfg(test)]
mod crossing_tests;
