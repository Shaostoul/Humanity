//! GUI pages composing widgets into full screens.

pub mod title;
pub mod escape_menu;
/// The Menu page and the one-row top bar that opens it (docs/design/navigation-redesign.md, 2026-11-30).
pub mod menu;
pub mod settings;
/// How the whole app looks, in one place (docs/design/theme-page.md).
pub mod theme_page;
pub mod settings_time;
pub mod settings_garden;
/// Settings > Gameplay's settings with levels, drawn from data/gameplay/levels.json (2026-11-11).
pub mod settings_gameplay;
/// Settings > Controls' keys: the grid, the key files and the keys the system keeps (2026-12-08).
pub mod settings_controls;
/// Settings > Music: the live music, its genre, the tuning, the ship's hum, the tones (2026-11-06).
pub mod settings_music;
// The Music page (docs/design/music-page.md): explore, tune, keep, export and see the game's music.
pub mod music;
pub mod inventory;
pub mod chat;
pub mod chat_text;
pub mod hud;
pub mod ship_stores;
pub mod showroom;
pub mod construction;
/// A placed in-world screen's settings panel, opened by its cog in the build editor (2026-11-06).
pub mod screen_settings;
pub mod keymap;
pub mod diagnostics;
pub mod weather_panel;
pub mod photo;
pub mod astral;
pub mod cloud_dev;
pub mod tasks;
pub mod privacy;
/// This person's own profile on their server: which copy is theirs, and the whole profile every
/// save sends (2026-10-11, BUG-193 and BUG-194).
pub mod own_name;
pub mod own_profile;
/// Settings > Safety: who can reach me, People I choose, contact requests (step B, 2026-10-09).
pub mod safety;
/// Settings > Safety > Protected setup, and the PIN prompt its locked actions open (step G,
/// 2026-10-10).
pub mod safety_protected;
/// Settings > Safety > Reports about your groups, and the count on a group in the chat (10j,
/// 2026-10-10).
pub mod safety_group_reports;
/// Settings > Safety > What is not allowed, and how to report it: the content policy one press
/// away (2026-11-20).
pub mod safety_content_policy;
/// Settings > Safety > What is protected, and what is not: the short page in plain words one press
/// away (2026-12-08, gap F3 of docs/design/mobile-pilot.md).
pub mod safety_what_is_protected;
pub mod profile;
/// The Profile page itself (`GuiPage::Profile`; `real.rs` until 2026-11-27): the section_nav over
/// the profile's sections (`profile`) and the pages it folds in.
pub mod profile_card; // your profile as others see it
pub mod profile_links;
pub mod profile_page;
pub mod profile_picture; // "Choose a picture", from a file
/// Play's own page (navigation rung 2, 2026-11-03): who and where you played last, and Enter the
/// world. (An older play module, the v0.360 Crafting/Studio fold, went in v0.415.0.)
pub mod avatar;
// The Platform tab (v0.360) was retired on 2026-10-20: its developer tools are
// the Dev tab (dev_tab.rs), its Calculator, Notes, Calendar and Websites are on
// Apps, its Recovery is in Settings > Account.
pub mod humanity;
pub mod library;
pub mod quests;
/// Your home: the whole home read only, under Play (companion play rung 1, 2026-11-28).
pub mod your_home;
pub mod colony;
pub mod homes;
// The Home page's loops as cards (2026-10-30): the home's own, the ideal outline's, and what one
// home cannot close.
pub mod home_loops;
/// Home plans opens with the houses themselves, as pictures (2027-01-01).
pub mod home_plans;
/// Home > How your house looks: the roof, walls, fence and paint of the person's own home (2026-12-22).
pub mod home_outside;
/// Whose machines the Home page's and the Construction page's figures count: the household's own,
/// the ship's apart (2026-11-21).
pub mod home_whose;
/// Home > Household: giving, renewing and taking back household permits (ship homes 5b, 2026-10-12).
pub mod household;
/// Choose where you live: the start and household of the live save, in Settings > Gameplay, on
/// the Home page and in Characters (ship homes increment 6, 2026-10-12).
pub mod where_you_live;
/// The map of the ship's homes on the Home page, where a person picks theirs (2026-12-23).
pub mod home_map;
/// Home > Animals: each farm animal, how it is and what it needs (2026-10-12, first-hour audit S6).
pub mod herd;
pub mod market;
#[cfg(test)]
mod large_text_tests;
pub mod market_directory;
pub mod real_products;
pub mod market_publish;
/// The card of another person in the world: hold something out to them.
pub mod person_card;
pub mod calculator;
pub mod calendar;
pub mod notes;
pub mod earnings; // your earnings: what you earned, paid and sold, by year (docs/design/earnings.md)
pub mod earnings_save; // a year of them as one file for a tax adviser
pub mod stuff; // your stuff: what you own and where it is kept (docs/design/stuff.md)
pub mod stuff_recalls; // was one of your things recalled, by the number on its label (docs/design/real-products.md)
/// What a coin traded for, in the report of Check a coin (2027-01-01, docs/design/price-chart.md).
pub mod coin_prices;
/// Check a coin, on the Donate page: what the blockchain says about any coin (2026-12-22).
pub mod coin_check;
#[cfg(test)]
mod coin_check_tests;
pub mod crafting;
/// The Game page (2026-12-31): the places you can play in, and the way into each.
pub mod game;
/// The Workshop (2026-12-24): your home's benches and the colony's laboratory, one place to make things.
pub mod workshop;
/// The cooking card on the Workshop page: heat, time and doneness (cooking rung 1, 2026-11-21).
pub mod cooking_panel;
/// The preserving card on the Workshop page: drying and canning procedures (preserving rung 1, 2026-11-21).
pub mod preserving_panel;
/// The medbay's "Get treated" in the Avatar page's Status section (2026-11-21, botulism).
pub mod medbay;
// Guilds retired into Organisations (orgs) on 2026-11-15: docs/design/organisations.md, "Decided".
pub mod orgs;
pub mod bugs;
// Why the game stopped, with a report to send or copy: the base service's window, and over the next start's first page.
#[cfg(feature = "native")]
pub(crate) mod crash;
/// "Send my log": a scrubbed copy of the app's log, sent to someone helping (2026-12-03).
pub mod send_log;
/// "Give something you made": a file or folder given to HumanityOS from the Donate page, with its
/// promise, to the people data/contributions.json names (2026-12-11; rebuilt 2026-12-12).
pub mod give_made;
// v0.415.0: resources module removed (retired into the Library, v0.374-375).
pub mod donate;
/// What giving goes to, on the Donate page: the monthly steps, the wishlist, a server near you (2027-01-01).
pub mod giving;
/// A wish that opens into its parts, with prices and a cheaper choice for each (2027-01-01).
pub mod wish_parts;
pub mod studio;
pub mod studio_live;
pub mod watch;
/// The Files page (docs/design/files-showcase.md, increment 2, 2026-10-11; the Media page until
/// 2026-10-19, when the developer's Files page joined it).
pub mod files;
/// Apps (2026-10-19): the Games library and the Tools page as one page, in six coloured parts.
pub mod apps;
/// The server strip under the top menu on Media, Watch and Server Settings, with Switch.
pub mod server_strip;
// passphrase_modal moved to widgets/ in v0.115.0 (it's a modal, not a page).
// Re-export from its new location to keep callers compiling.
pub use crate::gui::widgets::passphrase_modal;
pub mod server_settings;
pub mod relay_control;
// "Host a node": start/stop a relay on THIS machine from inside the app
// (rendered as a section of relay_control). GUI-first rule, CLAUDE.md.
pub mod host_node;
pub mod game_admin;
// Server Settings > Rules of the game > Shared world clock (2026-10-04), drawn by game_admin.
pub mod world_clock_admin;
// Server Settings > Rules of the game (2026-11-21), drawn by game_admin.
pub mod gameplay_rules_admin;
// The Donate page's Money part (2026-12-22); its editor is server_settings/books.rs.
pub mod money;
// The fleet ledger (2026-10-04): Avatar > The fleet, and Server Settings > Rules of the game > Fleet supply.
pub mod fleet_ledger;
/// People (2026-12-19, docs/design/navigation.md section 8, "Who"): the counts on this server, who looks
/// after it, its member directory, Look someone up and who builds HumanityOS. Took in the Identity page.
pub mod people;
/// The People page's Look someone up asks the server through this (BUG-435).
pub(crate) mod identity_lookup;
pub mod votes;
/// Open questions: votes with answers of their own and no last day (docs/design/votes-with-choices.md).
pub mod votes_open;
pub mod laws;
/// The Devlog (2026-12-17, docs/design/navigation.md section 8): every release, one update card each.
pub mod devlog;
/// The Roadmap (2026-12-17, navigation.md section 8): where HumanityOS is going, by theme.
pub mod roadmap;
/// Rules (2026-12-17, navigation.md section 9): this server's rules, takedowns and appeals.
pub mod rules;
/// Mission (2026-12-17, navigation.md section 8): why HumanityOS exists, and the live numbers.
pub mod mission;
/// Test-only: a page drawn headlessly and clicked (the Humanity row pages' tests share it).
#[cfg(test)]
pub(crate) mod test_clicks;
/// How-to (docs/design/how-to.md, increment 1, 2026-10-23): step-by-step procedures, with runs.
pub mod how_to;
// Recovery through trusted people moved into Settings > Account with the
// Platform tab's retirement (2026-10-20): pages/settings/recovery.rs.
// The Maps page (was cosmos.rs until Maps increment 0, 2026-10-20): a folder,
// one file per view. `humanity_core::cosmos` is the Sol model, not this page.
pub mod maps;
// v0.197.0: agents and ai_usage page modules removed. The multi-AI
// orchestration infrastructure (data/coordination/* + relay
// agent_sessions table) is unaffected — only the UI surface is gone.
pub mod testing;
pub mod websites;
/// The Cheats page (2026-12-11, docs/design/cheats.md): every cheat in one place, under the Dev
/// play mode and the cheats switch it carries.
pub mod cheats;
pub mod dev;
/// The Dev page's Music card: the danger knob and what the music is doing (2026-11-06).
pub mod dev_music;
/// The Dev page's Simulation card: a week of the homestead stepped with no window or GPU, the
/// in-app twin of `HumanityOS --sim soak` (2026-11-15).
pub mod dev_sim;
pub mod planet_tuner;
// Resource budgets increment 1: the live GPU/CPU/VRAM/RAM pies, shown as a
// section of the Dev tab (the page-sized sibling of the F2 overlay).
pub mod performance;
// Dev, the developer tools tab (2026-10-20, replaced the Platform tab): Bugs,
// Testing, Performance, Dev, Planet Tuner and Claude in one side list.
pub mod dev_tab;
// Dev > Claude (2026-10-22): what the agents are doing, read-only, from this
// computer's files (worktrees, journal, TIER 0, delivery, the guards, the boot lock).
pub mod dev_agents;
// Dev > Journal: the play journal in the app (2026-10-24, docs/design/play-journal.md rung 2).
pub mod dev_journal;
// Dev > AI: the AI engine's state, started and stopped against the fake engine, and the pretend free
// memory for Settings > AI's notices (2026-11-09, docs/design/embeddable-ai.md 12.1, rung 1).
pub mod dev_ai;
// v0.699.0: category_overview + settings_pages modules removed with the dead
// two-tier-nav category-browse subsystem (5 Overview* + 12 Settings* pages).
