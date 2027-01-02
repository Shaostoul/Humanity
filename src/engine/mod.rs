//! Satellites of the native app's main module, extracted from lib.rs
//! (v0.932, tiers A+B of docs/dev/code-structure-plan.md). Everything here is
//! self-contained: pure math and parsers, plus loaders that take only
//! `DataStore` / `hecs::World`, never `EngineState`. lib.rs glob-imports these
//! inside `mod native_app`, so call sites are unchanged. Later tiers (IPC
//! pollers, frame-lock math, the editor cluster) land beside them as they
//! extract.

pub mod color;
pub mod dm;
/// The server's answers to the `dm_put`s that change friendship state (10l, 2026-10-10): a pass
/// counts as given only once the server took it.
pub mod put_answer;
/// Household permits travel between devices (ship homes increment 5b, 2026-10-12): giving,
/// renewing and taking back a permit for my plot, a friend's permit arriving, and the server's
/// answers to those sends. The rules without a socket are src/net/household.rs.
pub mod household;
/// The household permits in the running world: the plots this game may walk into, opened on the
/// live ship each frame, and the dev IPC's report (split from household.rs in the crate split's
/// rung 0, part B: household.rs works on the GUI's state and is the GUI crate's, these on the
/// engine's).
pub mod household_world;
/// "Who can reach me" (step B of docs/design/blocking-and-safe-mode.md, 2026-10-09): the
/// relay's reach frames, contact requests sent and received, and the "People I choose" ticks.
pub mod reach;
/// Block (step C of docs/design/blocking-and-safe-mode.md, 2026-10-09): Block and Unblock, the
/// notes to oneself, and the rules that hide a blocked key on every path in.
pub mod block;
/// Key cards (2026-10-22, docs/design/key-cards.md): our own card signed and sent with each
/// sign-in, other people's asked for, checked and pinned, and the change notice. Every seal to a
/// person reads the keys kept here.
pub mod key_cards;
/// The choice for each friend syncs as its own note (10n of docs/design/blocking-and-safe-mode.md,
/// 2026-10-10): making it, the notes to oneself, and Unfollows that wait for a connection.
pub mod choice;
/// The mailbox of the server we are on, page by page and live (10o O1, 2026-10-10): only pages
/// carrying this connection's own ref count, and a live DM moves the read position only once its
/// own fetch is done.
pub mod mailbox;
/// Notifications (2026-10-30, docs/design/notifications.md): a live DM or mention made a candidate
/// and handed to the rule with what the page state knows (what is on screen, the burst guard). On the
/// page state alone (base service piece 1d), so the base service asks the same rule.
pub mod notify;
/// What the game does with a notice the rule let through: its focus, banner, mixer and taskbar flash,
/// the ring's repeats, the game events and Settings' test notice (split from notify, piece 1d).
pub mod notify_act;
/// The Calendar's reminders (organisations rung 3f, 2026-12-14, docs/design/organisations.md
/// section 8c.4): once a minute, my own events' and the organisations' events I answered Going or
/// Maybe to, rung through THE notification rule on this device only.
pub mod reminders;
/// The always-allow list: the people whose calls and messages come through quiet hours, and the
/// notes to myself that carry it between my devices (notifications rung 3).
pub mod quiet_allow;
/// Tasks of my own (docs/design/tasks.md, 2026-11-02): made, sent as notes to myself and taken
/// from them; the board's list never replaces them (BUG-217).
pub mod mine_tasks;
/// My own Calendar events between my own devices (organisations rung 3b, 2026-12-14,
/// docs/design/organisations.md section 8c.6): sent as notes to myself, the tasks' way, and taken
/// from them.
pub mod calendar_notes;
/// Synced folders (docs/design/synced-folders.md, 2026-12-10): folders kept the same on all my
/// devices, read on a worker thread, sent as notes to myself and taken from them.
pub mod synced_folders;
/// Organisations, rung 2 (docs/design/organisations.md, 2026-11-15): an organisation's changes sent
/// to its members as sealed DMs, and taken from them (gui/org_mail.rs holds the rules).
pub mod org_mail;
/// The organisation door, rung 0 (2026-12-09): passes, the gate on door mail, and this key's own
/// rows at the relay (gui/org_door.rs holds the rules, relay/handlers/door.rs the relay's half).
pub mod org_door;
/// An organisation's chat and news, rung 3g (2026-12-14): the notices its lines, announcements and
/// events raise, only for live arrivals (the lines are taken by org_mail.rs through the store).
pub mod org_chat;
/// Reports the admins can check (step D of docs/design/blocking-and-safe-mode.md, 2026-10-09):
/// the Report dialog's opening and sending, and the relay's `report_received` and `reports`.
pub mod report;
/// Hide and keep (2026-11-20, docs/design/hide-and-keep.md rung 5): the signed decision, the held
/// items list, and the owner's Export and Restore on a thread of their own.
pub mod held;
/// The server's owner (2026-11-20): Claim ownership, the handover and the successor, the re-seal
/// on a thread of its own (net/owner.rs holds the rules).
pub mod owner;
/// A report about a group reaches the group's creator (10j of docs/design/blocking-and-safe-mode.md,
/// 2026-10-10): the dialog's creator lookup and sending, the checks on arrival, and the creator's
/// Remove, Block and Dismiss.
pub mod group_report;
/// Calls through the server (step E of docs/design/blocking-and-safe-mode.md, 2026-10-09): asking
/// for a call or voice room's `call_credentials`, handing them to the WebRTC manager, and the line
/// the call UI shows when the server cannot carry the call.
pub mod call_relay;
/// A one-to-one call outlives a lost connection: engine/call_again.rs.
pub mod call_again;
/// The voice room follows the server's list of who is in it: engine/voice_roster.rs.
pub mod voice_roster;
/// Device-to-device big files (docs/design/files-showcase.md, answer 10, 2026-10-11): offering a
/// file, the offer notes as they arrive, Accept and Decline, each transfer's connection through
/// the server's call forwarder, Pause, Resume and Cancel.
pub mod file_transfer;
/// Warnings, and the recovery-phrase guard (step F of docs/design/blocking-and-safe-mode.md,
/// 2026-10-10): which messages get which warnings, "Got it", and the guard every send path calls.
pub mod warnings;
/// The protected setup (step G of docs/design/blocking-and-safe-mode.md, 2026-10-10): the PIN
/// gate every locked action asks, turning it on (one `reach_set`, nothing else), the review
/// step's Remove, and what the chat leaves out while it is on.
pub mod protected;
/// Friend codes (2026-10-10): making one (locked by the protected setup), showing the code the
/// server made, and following a redeemed code's owner through Follow's own gate.
pub mod friend_code;
pub mod editor;
pub mod frame_lock;
pub mod geom;
pub mod held_light;
pub(crate) mod showroom_stage;
pub(crate) mod tried_lamps;
pub mod marks;
pub(crate) mod tread;
pub mod path_art;
pub mod path_colors;
pub mod path_stones;
pub mod way_lines;
pub(crate) mod way_tracks;
/// What moves on them: small steam trains.
pub(crate) mod living_lines;
mod living_strings;
mod living_strips;
pub(crate) mod miniatures;
pub(crate) mod street_grass;
pub(crate) mod street_art;
pub(crate) mod wall_art;
pub(crate) mod street_ways;
pub(crate) mod street_names;
pub mod air;
pub mod lightning;
pub(crate) mod home_water;
pub(crate) mod drive_sound;
pub(crate) mod water_sound;
pub(crate) mod water_tools;
pub mod home_meshes;
/// The home's reuses and the reuse switch (2026-11-13): when the home, its garden and its stock
/// piles are built again with the switch off, as pure functions the tests run without a world.
pub mod home_reuse;
/// The pipes' marker bands in the 3D home: one merged mesh per band colour, and the
/// Settings / showcase mode switch (2026-10-04; the placement and colours are ship::pipe_marking).
pub mod pipe_markers;
/// Your home on the shared ship: applying the relay's plot from `game_welcome`
/// (increment 1b of docs/design/ship-homes-and-logistics.md).
pub mod home_plot;
/// Which save is live (your own home, or one server's, made fresh from the start you chose there)
/// and the home a save's start builds (ship homes increment 6).
pub mod save_slot;
/// The fleet ledger's engine half (2026-10-04): the server's answers into the fleet panel, a
/// give's items out of the backpack once, and the home's reactor power reported.
pub mod fleet;
/// A server's gameplay rules into the game (2026-11-21): from the welcome and a `game_rules`
/// while in its shared world, gone when the game leaves it (gui/server_rules.rs reads them).
pub mod server_rules;
/// What has failed in the shared world's air, into the game's own (2026-12-22): from the welcome and
/// a `game_ship_air`, gone when the game leaves that world.
pub mod ship_air_events;
/// The attack on the shared world's ship, into the game (2026-12-23): from the welcome and `game_attack`
/// messages, gone when the game leaves that world.
pub mod attack_events;
/// People's blows on each other in a server's shared world, into the game.
pub mod people_blows;
/// A person's own mesh, made off the frame: a quick one at once, then the whole one (the look editor's speed, 2027-01-01).
pub(crate) mod person_build;
pub mod giving;
// Whose whole key this app asks the server for in the shared world.
pub mod whose_key;
pub mod lending;
/// The server's attackers as creatures of this game's world (2026-12-23): where they are, from its pictures.
pub mod attackers;
/// The mess hall's serving counter (ship homes increment 6): a free crew meal, the server's in
/// the shared world and the ship's stores on this computer elsewhere, and drinking water.
pub mod mess_hall;
/// The live music and the ship's hum, wired into the frame (2026-11-06, crates/humanity-music).
pub mod music;
/// Characters on screen: every humanoid as one skinned, animated body (character animation rung
/// 1, 2026-11-08, crates/humanity-animation and renderer/skinning.rs).
pub mod animation;
pub(crate) mod eyes;
pub(crate) mod single_hairs;
/// The dev crowd walking somewhere on the navigation mesh, through doors, round furniture and each
/// other (crowd navigation rung 1, 2026-11-13, docs/design/crowd-navigation.md).
pub mod crowd_walk;
/// The people of a town square, where the timetable and the clock put them (crowd rung 3's first part,
/// 2026-12-24, crates/humanity-ship/src/town_life, docs/design/crowd-simulation.md).
pub mod town_life;
/// Where creatures may walk: the walls, the shut doors, the furniture and the floors, handed to
/// their behaviour each frame (alien invasions rung 1, 2026-12-22, docs/design/alien-invasions.md).
pub(crate) mod creature_ground;
/// An attack on the ship, aboard: its doors, sounds, lamps and what the HUD says of it (alien
/// invasions rung 2, 2026-12-22).
#[cfg(feature = "native")]
pub(crate) mod attacks;
/// What a person can do about one at the door without fighting (rung 3a, 2026-12-22).
#[cfg(feature = "native")]
pub(crate) mod attack_jobs;
/// The ship's guard guns, as they are seen and worked (alien invasions rung 4a, 2026-12-23).
#[cfg(feature = "native")]
pub(crate) mod attack_guns;
/// The plain picture while you come aboard a shared world, until the town round you stands (BUG-847, 2026-12-28).
#[cfg(feature = "native")]
pub(crate) mod arriving;
/// How a hit feels: the picture, the bodies, the ear and the edge of the screen (2026-12-23).
pub(crate) mod hit_feel;
/// The ground under a person's feet for humanity-animation's feet (character animation rung 2a,
/// 2026-11-09): the footing aboard, the drawn terrain on a planet.
pub mod feet_ground;
/// The foot probe: the drawn feet measured against the ground under them (rung 2a's proof).
pub mod foot_probe;
/// Interactions in the world (character animation rung 2b, 2026-11-10): where the anchors stand,
/// who is granted one (a seat, the bed, a ladder, a station, a door), the capsule moved only inside
/// the grant.
pub mod interact;
/// The interaction probe: the drawn body measured against what it touches (rung 2b's proof).
pub mod anchor_probe;
/// Guide me (Maps increment 4, rung 3): the way to what you chose, worked out as you move.
pub mod guide;
/// The talk card each frame (embeddable-ai.md rung 3, 2026-11-12): its AI box while it is open, and its
/// dev IPC for the ai-talk rig (debug/talk_request.json).
pub mod talk;
/// The garments' textures read off the frame and packed for the character materials (the look,
/// 2026-11-09).
pub mod look_textures;
pub mod shared_clothes;
/// The game's one-shot sounds on the volume slider each belongs to, and the volumes' push (BUG-265).
pub mod sfx;
pub mod home_spawn;
/// The F10 sidebar's key rules (F10 toggle, Escape-closes-first), the
/// cursor-free predicate and the flag-by-name lookup the dev IPC reports
/// (2026-09-18). Pure GuiState logic: the key, the tests and the IPC share it.
pub mod input;
/// What a changed data file rebuilds in the running game, once a frame (the gates of hot reload:
/// planets, plants, the hull, game.csv). The watcher is the core's `hot_reload`; the gates touch
/// the engine's state, so they are here (the crate split's rung 0, part B, 2026-10-31).
pub mod hot_reload_gates;
pub mod ipc;
/// Which games answer dev request FILES (2026-12-12, BUG-524): only a developer's sandbox, never a
/// person's own game on their real identity. The request funnel asks it once per read.
pub mod ipc_gate;
pub mod ipc_parse;
/// A screenshot request's `find`: where the captured frame itself drew a named text (2026-11-21,
/// the copresence meeting's picture race), answered from that frame's shapes.
pub mod capture_find;
/// One moment drawn several ways within one frame and the pictures held against each other byte for byte (2026-12-25,
/// scripts/same-picture.js).
pub mod same_picture;
/// The Settings > Controls key-capture step (rebindable keybinds, 2026-08-12).
pub mod keybind_capture;
pub mod launch_focus;
/// A developer's script boot hidden from the operator's screen (2026-11-14): DWM-cloaked and kept
/// off the taskbar and Alt+Tab while every frame is still drawn; HUMANITY_RIG_VISIBLE=1 opts out.
pub mod rig_window;
/// The machine-wide boot ledger (2026-11-14): a developer's boot the rigs' launcher did not record
/// (`just launch-bg`) appends its one line at exit (`%LOCALAPPDATA%\HumanityOS\dev\boots.jsonl`).
pub mod boot_ledger;
/// LOW IMPACT (HUMANITY_LOW_IMPACT, 2026-10-22): the game a behaviour rig boots while the operator
/// uses his PC: minimum graphics, a low frame cap and a small window, never saved, nothing the game
/// does changed. Which rigs ask for it, and when: scripts/lib/rig-needs.js.
pub mod low_impact;
/// Maps increment 1 (2026-10-21): the engine tells the Maps page where you are
/// (`MapSelf`), and renders the page's world layer (your ship from its meshes).
pub mod map_feed;
pub mod map_view;
mod choice_measure;
pub mod setting_preview;
/// The Maps page's dev verbs and the rig's report (Maps increments 1 and 2).
pub mod map_rig;
/// Maps increment 3 (2026-10-22): the level verbs and the ship block of the rig's report, the
/// cutaway of the level shown (the editor's cut-away rule), and the plan tiles.
pub mod map_rig_ship;
pub mod map_cut;
pub mod map_tiles;
/// The dev MCP endpoint (2026-10-22): the running game serves the Model Context Protocol on
/// 127.0.0.1 so an AI session drives it as tools, each a thin call into the dev IPC above. Off
/// unless HUMANITY_DEV_MCP=1 in a portable sandbox. docs/ai/mcp.md.
pub mod mcp;
/// The home's air, water and power as the HUD reads them, for the recorder and the dev MCP.
pub mod home_probe;
/// Movie mode: record the live view to video, frame-exact, for the clip
/// maker (scripts/make-clips.js, 2026-09-30).
pub mod movie;
pub mod flights;
pub(crate) mod moving_house;
pub(crate) mod shared_room;
pub(crate) mod photo_mode;
/// The picture of you on Avatar: the Characters screen's stage lent to the drawing behind the page (2027-01-02).
pub(crate) mod portrait;
/// Out of one's body as a ghost (2026-12-26, docs/design/astral-projection.md): the flight, what pulls it back, and its body.
pub(crate) mod astral;
pub(crate) mod astral_thread;
/// Moving house: the home goes to another address on the ship (2026-12-23).
pub(crate) mod home_address;
pub(crate) mod photo_people;
/// Your own see-through body, while you are outside yours (2026-12-26).
pub mod ghost;
pub mod ghost_skin;
pub mod ghost_smoke;
/// The pictures a person takes: their folder, their names, the screenshot key (2026-12-24).
pub(crate) mod pictures;
/// The play journal's frame half (2026-10-24): a mark's picture through the renderer, and what the
/// frame watcher sees each frame. The store is the core's crates/humanity-core/src/play_journal.rs.
pub mod play_journal_frame;
/// Leaving the app: the save every way out runs first (first-hour audit 2026-10-04, Blocker 5).
pub mod quit;
/// The character's own home (2026-10-04): the build editor's edits outside the Dev mode are kept
/// in the character's save, never in the shared data files; what a placement paid comes back.
pub mod own_home;
/// The Death setting's engine half (2026-10-04): a death surfaced, the pack left where the
/// player fell in Realistic, its prompt, E, drawing, marker and clock (systems::death_pack).
pub mod death_pack;
/// Every effect in the game on a stand along the first street, in Developer mode (2026-12-22,
/// docs/design/visual-effects.md section 3a).
pub mod effects;
/// The sliders of the cloud you are, on yourself.
pub mod cloud_panel;
pub mod effects_row;
pub mod floor_map;
mod floor_map_picture;
pub mod home_pillar;
pub mod flood_hall;
pub mod looks;
pub mod portals;
/// The medbay (2026-11-21, the operator's call on botulism): whether the player stands in one,
/// published each frame for its treatment (systems::medbay).
pub mod medbay;
/// Waking at a respawner (game-setting-and-intro.md 5.6, rung 2): where the dead player may wake,
/// the death screen's list, the respawn's spot, the relay join's `wake`, E at a pod.
pub mod wake;
/// Knocking at a home (docs/design/who-may-come-in.md, section 3): the gate before the player, the E press, the messages.
pub(crate) mod home_door;
pub(crate) mod room_doors;
/// The names over the doors of the town centre, the mall and the Commons.
pub(crate) mod door_signs;
pub(crate) mod home_sign;
/// The real rooms of the open home near you: its copy fetched, its furniture made ready and drawn.
pub(crate) mod shown_home;
pub(crate) mod set_out;
/// The papers on the notice boards, and the map of the streets round each.
pub(crate) mod board_papers;
/// What people leave on the paving round the benches, bins, taps and boards.
pub(crate) mod signs_of_use;
pub(crate) mod hall_sets;
pub(crate) mod goods;
/// Waiting for a place in a server's shared world (docs/design/flood-defense.md section 15).
pub(crate) mod world_line;
/// Looking round a copy of a home, and back (the home showcase; what the person sees: gui/home_look.rs).
pub(crate) mod home_look;
/// My real rooms go to the server while my home there is open to everybody (when and how: net/open_rooms.rs).
pub(crate) mod open_rooms;
/// The world's systems held still and quiet until the person enters a world (BUG-253): the frame's
/// one tick of the systems and its notices (the rule: gui/world_entry.rs).
pub(crate) mod world_hold;
/// The game's half of the relay's speed check: corrections, declared fast moves, the rig's walk
/// (ship homes increment 4).
pub mod move_check;
/// How a mushroom crop is drawn: its fruiting blocks or cased bed, and the
/// mushrooms on them by stage (2026-09-27).
pub mod fungus_mesh;
/// A grow tower's body and where its cups are, made from its file's numbers (2026-12-22).
pub(crate) mod grow_tower;
/// Where a garden plot's plants stand: plots of a machine, the crop's rows at
/// its real spacing, and the clump rule above the visual cap (2026-09-26).
pub mod plant_layout;
/// A mushroom rack's fruiting tent drawn as the fitted plastic cover it is: built from the
/// rack's frame, frosted film, welded seams, a zippered door that rolls up while the rack is
/// tended, its ports (2026-11-13).
pub mod fruiting_tent;
/// The garden's plant geometry, built on a worker thread and uploaded a few
/// milliseconds a frame (2026-09-27).
pub mod plant_pass;
/// Near-tree model cache + sprite-atlas bake (extracted from lib.rs, v0.1108).
pub mod near_tree_models;
/// One frame's relay WebSocket message pump: every `type` the relay can send,
/// plus the socket-died teardown (extracted from lib.rs, v0.1320).
pub mod frame_ws_poll;
/// The member list's rows across a full list: a second device's online row keeps its name (BUG-454).
pub mod member_rows;
/// The frame's whole network pump: dialling, reading, reconnecting, WebRTC, chat history and the
/// saved servers' links (extracted from lib.rs 2026-10-31, so the hidden window's tick runs the
/// same one, notifications rung 2 part 2).
pub mod frame_net;
/// Clicks on the game's own notices and the dev door to them (notifications rung 2 part 2; the tray
/// icon is the base service's since base service piece 1e, src/base/tray.rs).
pub mod notice_clicks;
/// The event loop: its wake-up and another program's close, and the phone's hidden window that draws
/// nothing and reads its sockets a few times a second (split from the tray's window code, piece 1e).
pub mod event_loop;
/// The game's line to its base service (docs/design/base-service.md, rung 1 pieces 1a and 1b):
/// connected as the game starts, it brings the game forward when a second launch asks for it, sends
/// the game's settings to the base service (the one writer of config.json) and takes the changes
/// other programs made.
#[cfg(not(target_os = "android"))]
pub(crate) mod base_line;
/// The app going to the background and coming back: Android's drawing surface dropped on
/// `suspended` and made again on the next `resumed` (Android rung A1, docs/design/platforms.md);
/// since 2026-12-04 also the activity going for good, which ends the process (BUG-463).
pub mod app_lifecycle;
/// The connection without a window: the engine booted with no GPU and the network pumped, after a
/// phone restart with Stay connected on, until the window takes over (BUG-462).
pub mod connection_only;
/// The renderer the engine holds: the pages' GPU always, the 3D world's renderer built when something
/// needs it, so a phone starts pages-only (Android rung A1, 2026-11-20, docs/design/platforms.md).
pub mod renderer_slot;
/// No graphics adapter could draw even the pages: the words on the screen without a GPU (Android's
/// own dialog on a phone), 2026-11-30, the village pilot's C9 (renderer/gpu_choice.rs).
pub mod no_gpu;
/// When the 3D world is prepared: the desktop starts pages-first and builds the world beside the
/// pages, gradually (2026-11-20; Settings > Graphics > Prepare the 3D world).
pub mod world_prep;
/// The splash: the theme's background and the HumanityOS mark, drawn into the window before it is
/// shown, so it never opens white while the start-up work runs (BUG-029, 2026-12-10).
pub mod splash;
/// Drawing a frame only when something changed, for the pages on a phone: input, egui's own
/// requests, the network, a dev request (Android rung A1, 2026-11-20).
pub mod redraw;
/// The planet's two water shells (coarse backstop + displaced wave surface),
/// built and pushed once per frame (extracted from lib.rs, v0.1320).
pub mod frame_water;
/// Near-field 3D trees: the gated harvest, the per-tree draw plan, and the
/// card-hide promise the far LOD depends on (extracted from lib.rs, v0.1320).
pub mod frame_near_trees;
/// The tree card stage in the frame loop: the depth floor the planet selection asks for, its
/// showcase switch, and the per-frame card counter the done file and the rig's gate read (BUG-301).
pub mod tree_card_stage;
/// What a tram looks like: its car, its doors and the way it runs on, hung under the deck, made from the line's own numbers.
pub mod tram_look;
/// Riding the tram: its clock, a rider carried, its doors, the card on the HUD, its lamps and drawing.
pub mod trams;
/// Whether anything of a planet can be seen: its clouds and its air are worked out only then.
pub(crate) mod planet_seen;
/// The carts that go round the homes' pods under the deck: waiting for people, carrying one, their shelves and crates.
pub mod carts;
/// What comes to your own shelf with the cart, and goes with it.
pub mod parcels;
/// The cargo hall under the town: its racks, its crane and its lifter, drawn by the clock.
pub mod cargo_hall;
pub mod ways_look;
/// What a closed room hides from the scene's drawing.
pub mod closed_rooms;
/// The rig's readout of the ground under the near trees and the eye, against
/// the ground actually drawn there (BUG-156, 2026-10-05).
pub mod tree_ground;
/// The rig's readout of the ground along a transect across a coast, against the coastline data
/// and the raw land layer (whole-Earth maps rung 1, 2026-11-09, the `shore_probe` gate).
pub mod shore_probe;
/// The rig's readout of a road's cross-section and a building's footing against the mesher's own
/// rules (whole-Earth maps, the rung between 2 and 3, 2026-11-09, the `bed_probe` gate).
pub mod bed_probe;
/// The rig's held movement keys: arriving somewhere on foot the way a player
/// does, instead of by teleport (BUG-156, 2026-10-05).
pub mod rig_walk;
/// What the dev IPC reports of the player's body: health, wounds and the landings the walk
/// handed to it, and the showcase `illness` verb's words (2026-10-20, scripts/verify-falls.js).
pub mod body_probe;
/// What the dev IPC reports of the walk between storeys: the floor stood on, the ceiling, the
/// room the HUD names, the ladder and the elevator cars, and the showcase `face` verb (ship homes
/// increment 7, 2026-10-21, scripts/verify-storeys.js).
pub mod storey_probe;
/// A planet's cloud deck and atmosphere dome, plus the view-dependent order
/// the two composite in (extracted from lib.rs, v0.1320).
pub mod frame_shells;
/// The frame stages (the file-size split, step 1, 2026-11-14): `window_event` in src/lib.rs cut
/// into one module per stage, in the order the frame runs them (docs/design/crate-split.md, "Step
/// 1's stage list"). `frame_prelude` holds the names they share, `frame_vars` the values one
/// stage hands a later one within a frame.
pub mod frame_prelude;
pub mod frame_vars;
pub mod frame_keys;
pub mod frame_mouse;
pub mod frame_clock;
/// Which plate of the ring's floor the camera's numbers are on (ship-generator.md section 11).
pub(crate) mod eye_plate;
pub mod frame_station;
pub mod frame_move_setup;
pub mod frame_walk_aboard;
pub mod frame_particles;
pub mod frame_probe_hold;
pub mod frame_step;
pub mod frame_house_power;
pub mod frame_planet_walk;
pub mod frame_collide_drive;
pub mod frame_look_env;
pub mod frame_bridges;
pub mod frame_bridges_npc;
pub mod frame_ecs;
/// One step of the world from the simulation's parts, no GPU (the headless sim runner's
/// increments 2 and 3, docs/design/headless-sim-runner.md): the bridges' slice and the systems'
/// slice, and the `FrameClock` both drivers advance; the windowed frame, the soak and the no-GPU
/// day tests all step them.
pub mod frame_sim;
/// The GUI's requests carried into the systems' channels (increment 3), run by the bridges' slice.
pub mod frame_sim_requests;
/// The doors' easing, a step of the sim every frame (increment 3; it ran inside the home's draw list).
pub mod doors;
/// What a person does that only the game can see, for the first tasks: looked round, sat and looked up (2027-01-02).
pub mod doings;
/// Somebody new in a world of their own begins on the town square, by day (2027-01-02).
pub mod newcomer;
/// The refuge at the foot of the home's lift: its door, its valve and its gauge (2026-12-22).
#[cfg(feature = "native")]
pub(crate) mod refuge;
pub mod frame_copresence;
pub mod frame_save_editor;
pub mod frame_lists_home;
/// The ship generator's zone view in the world (docs/design/ship-generator.md, rung 1).
pub mod zone_view;
/// The homes of the ring too far away to be drawn as themselves, seen from above on its floor
/// (ship generator rung 3b).
pub mod far_plots;
/// The homes that stand on the ship's far plots, over those pictures (ship generator rung 3c).
pub mod plot_copies;
/// The homes round you stand whole, wherever you walk (ship-generator.md section 11, rung F3).
pub(crate) mod surroundings;
/// The fence round the pasture belt (docs/design/ship-animals.md, rung 3).
pub mod pasture;
/// The house numbers by the gates (docs/design/ship-homes-and-logistics.md question 19).
pub mod house_signs;
pub mod frame_build_ghosts;
pub mod frame_build_gizmos;
pub mod frame_build_helpers;
pub mod frame_people;
pub mod frame_sky;
pub mod frame_sky_body;
pub mod frame_sky_orbits;
pub(crate) mod frame_ground_cover;
pub(crate) mod lasting_snow;
pub(crate) mod snow;
pub(crate) mod snow_field;
pub mod frame_sky_light;
/// The larger star catalogues and the sharper Milky Way glow: fetched, checked, taken away (2026-12-23).
pub(crate) mod sky_downloads;
pub mod frame_hud_voice;
pub mod frame_settles;
pub mod frame_mirrors;
/// Practice quality between the skills and the screen (skills rung 2).
pub(crate) mod practice_view;
/// The skill rows the Skills section and the Workshop page read, built only on a frame that draws
/// one of them and kept while nothing they are made from moved (2026-11-21).
pub(crate) mod skills_mirror;
/// The home's view for Your home and the Play hub's card, built on a frame that draws one of them,
/// at most once a second (companion play rung 1, 2026-11-28).
pub(crate) mod home_view;
/// The home's actions judged on this computer once a step: the walk-up card's, the Mining panel's and
/// Your home's, through the one judge (companion play rung 2, 2026-11-29).
pub(crate) mod home_acts;
pub mod frame_mirrors_world;
pub mod frame_lists_world;
pub mod frame_env_publish;
pub mod frame_cards;
pub mod frame_dev_ipc;
pub mod frame_floor;
pub mod frame_load_screens;
pub mod frame_world_passes;
pub mod frame_ui_run;
pub mod frame_audio;
pub mod frame_ui_paint;
pub mod frame_tail;
/// The whole-Earth map packs in the world (rung 2): the ground published into the one formula,
/// tile residency riding the patches, and the OSM districts standing on it (was region_meshes).
pub mod map_lakes;
pub mod map_meshes;
/// Room GI rung 1 (2026-09-27): the ship's rooms into probe boxes, and the
/// per-frame hook before the scene pass. The probes live in renderer::room_probes*.
pub mod room_gi;
pub mod sea;
/// Neighbours' rooms lit in your game (2026-11-14, Row Street's open green): the rooms and lamps of
/// the neighbours near the eye into the room GI as ambient-only rooms.
pub mod neighbour_rooms;
/// Neighbours' gardens drawn in your game (2026-11-14): each design's planted yard baked once at
/// two levels and drawn at every neighbour plot near the eye.
pub mod plot_gardens;
/// The ground round you where no home stands, laid with the gardens' (2027-01-01).
mod near_ground;
/// The hedges' leaves, laid round the eye.
pub mod hedges;
/// The dry-stone walls' stones, drawn one by one round the eye.
pub mod stones;
/// Clear tanks and pipes: how high the liquid stands in each and how it sways (slosh.rs), once a frame.
pub mod clear_vessels;
/// The ship's big leaves: in which position they stand, once a frame.
pub mod big_leaves;
mod big_leaves_fill;
mod ship_outside_fill;
mod clear_pipes;
mod slosh;
/// The grass and the flowers of the gardens' and shared places' grounds, round the eye.
pub mod lawns;
/// The butterflies and the bees at those flowers, by day.
mod small_life;
/// The pictures of every kind of leaf, from the numbers of its shape to the card.
mod leaf_kinds;
/// Which of them glow after dark, for the shader.
mod leaf_lights;
/// The petals under a tree in flower.
mod petals;
mod brushed;
/// Settings > Graphics > Furniture detail (2026-11-09), the engine's half: the per-frame rebuild of
/// the home's bodies when the level or the model packs change (the levels are gui::furniture_detail).
pub mod furniture_detail;
/// Background relay connections: dial + keep-alive + compact router for
/// every saved server that is not the active one (multi-connection).
pub mod bg_connections;
/// A server confirmed it erased our account: leave it, keep it undialed, and
/// take the game out of its shared world (BUG-135).
pub mod account_erase;
/// Built beds and chests in use: the crosshair prompt, the E press, and
/// built chests as containers in the places tree (2026-09-27).
pub mod built_uses;
/// The quests' per-frame glue (2026-10-04, the opening): views that came on
/// screen as quest events, and the player's own front door for Travel.
pub mod quest_hooks;
/// Placing a built piece: the ghost that follows the crosshair, R to turn
/// it, E to build it there, Esc to stop (2026-09-27).
pub mod build_place;
/// The pieces the server keeps, the game's side (ship homes increment 5): the gate before
/// anything is spent, sending builds and take-downs, and applying what the relay says.
pub mod shared_build;
/// Building on a planet's ground as well as aboard (2026-09-27, BUG-102):
/// the frame the player builds, shelters and looks in, the ground under the
/// crosshair, and drawing built pieces where they stand.
pub mod planet_build;
/// The survival environment context (the home's air or the weather) and the
/// body heat mode, published once a frame (moved out of lib.rs 2026-09-27).
pub mod survival_env;
/// The player's carried load: the walking speed and jump it allows, and the
/// Weight tile and HUD line it publishes (BUG-136, 2026-10-04).
pub mod carry_load;
/// How fast a person walks and runs, by Settings' walking pace (Realistic 1.4 and 4 m/s,
/// Simplified 5 and 9.5; data/game.csv), 2026-11-09.
pub mod walk_pace;
/// The floor under a body aboard: its room's, raised to the stair tread, deck or elevator car it
/// can step onto. Asked before the walk and between a long frame's substeps (BUG-207).
pub mod footing;
/// The mining drone's engine half (first-hour audit S5, 2026-10-12): its Settings mode,
/// the Mining panel's Repair and Cancel, and its battery, wear and service onto the panel.
pub mod drone;
/// The refinery's engine half (2026-12-22): the Machine speed level into its recipes and their rows.
pub mod machine_speed;
/// The home's model files, read several at a time for one build of its bodies (2026-12-22).
pub mod machine_models;
pub mod net_route;
pub mod registries;
/// The registries live (hot reload rung 1, 2026-12-11): a save to any file they are read from reads
/// them all again, or is refused with its words and the game keeps what it had.
pub mod registry_reload;
/// The home live (hot reload rung 3, 2026-12-12): a save to the home's design, the ship file or the
/// household's machines rebuilds the home around the player, or is refused with its words.
pub mod home_reload;
/// In-world screens: native pages on flat displays placed in the 3D world
/// (quads, look-ray hit tests, input routing, per-frame surface drawing).
pub mod screens;
/// Mirrors: which one reflects this frame, its glass quads and its reflection pass (2026-11-21,
/// docs/design/mirrors.md; the renderer's side is renderer/mirror.rs).
pub mod mirrors;
// The Garden data the Avatar page shows, built only on a frame that draws it (2026-10-30).
pub mod garden_mirror;
/// Settings > Gameplay's garden and ship levels (garden pests, pollination, soil pH, picking,
/// ship life support; data/gameplay/levels.json) into their systems, once a frame (2026-11-12).
pub mod garden_levels;
pub mod state;
/// Visible storage: crates in the storage zones and tank level bars.
pub mod stock_piles;
/// `EngineState::boot(opts, gpu)`: the engine built with the view's GPU (the windowed app) or
/// without it (a headless run), the headless sim runner's increment 4.
pub mod engine_boot;
/// The world's simulation built without the GPU (the headless sim runner's increment 1,
/// docs/design/headless-sim-runner.md): `sim_boot` at startup, `world_sim` at world entry.
/// `world_load` uploads and draws what they build.
pub mod sim_boot;
/// `--sim walk`: the homestead entered and walked through the engine with no GPU (increment 4).
pub mod sim_walk;
/// The rigs' verbs as one table, which the windowed file drop and the headless transport both
/// run (increment 5).
pub mod verbs;
/// `--sim verbs`: the verbs on JSON lines with no window and no GPU, the recorder answering in the
/// windowed recorder's shape (increment 5).
pub mod sim_verbs;
pub mod world_sim;
/// The homestead entered and stepped with no GPU, and what each system holds read by name
/// (increment 2): the soak and the no-GPU day tests drive it.
pub mod sim_home;
/// `HumanityOS --sim soak` and `--sim ladder`: game days of the homestead stepped in seconds, a
/// report of every system's state and the step's measured error (increment 2).
pub mod sim_soak;
/// A person's daily routine for the soak, as data (data/sim/routines/), turned into the requests
/// a player's clicks make (increment 3).
pub mod sim_routine;
pub mod world_load;

// Tests of the crates below that reach the engine to do it, moved up from beside their code (the crate
// split, 2026-10-31, docs/design/crate-split.md): src/engine/crossing_tests/mod.rs.
#[cfg(test)]
mod crossing_tests;
