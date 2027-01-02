//! Headless UI snapshots (v0.495). Renders native egui pages to PNG images
//! offscreen, WITHOUT opening a window, so UI changes can be reviewed (and
//! regression-checked) from an image rather than only by a human at the app.
//!
//! It drives the app's OWN egui + egui-wgpu + wgpu against an offscreen texture,
//! so there is no extra dependency. The PNGs land in `tests/snapshots/`.
//! Generate / refresh them with `just snapshots`, then open the PNGs to review
//! the UI. (These currently GENERATE the images; pixel-diff regression checking
//! is a later add.)
//!
//! Note: this needs a GPU adapter (the dev machine has one). On a headless CI box
//! without a GPU the render is skipped with a printed note rather than failing.
#![cfg(all(test, feature = "native"))]

use crate::gui::theme::{load_theme, Theme};
use crate::gui::{
    ChatChannel, ChatDm, ChatMessage, ChatServer, ChatUser, GuiAsteroid, GuiCrop,
    GuiItemSlot, GuiListing, GuiNote, GuiQuest, GuiSkill, GuiState, GuiTask, GuiVitals, TaskPriority,
    TaskStatus,
};

/// An egui context with the SAME font chains the running app installs.
///
/// This exists because for a long time it did not. Every context in this file
/// was a bare `egui::Context::default()`, which installs no fonts at all,
/// while the app calls `fonts::install_font_fallbacks` at `lib.rs`. So the
/// snapshot rig rendered a font stack no user has ever seen, and the
/// `BROKEN_GLYPHS` list in `tests/icon_glyph_lint.rs` was partly derived from
/// those snapshots. A rig whose output cannot show what the product shows is
/// not evidence.
///
/// The chain is almost all the app's own files (data/fonts/, Chinese, Japanese
/// and Korean included), so a snapshot is the same on every computer, except for
/// a character only the computer's own fonts draw (the last layer, fonts/system.rs).
///
/// Headless (gui/headless.rs): each frame's texture changes are dropped as the frame ends. The
/// one context here that paints is [`painting_ctx`]'s.
pub(crate) fn snapshot_ctx() -> egui::Context {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    ctx
}

/// [`snapshot_ctx`] for a picture: its frames' texture changes are kept for the renderer, which
/// takes them with [`upload`].
fn painting_ctx() -> egui::Context {
    let ctx = egui::Context::default();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    // As every context of the app has it (`gui::install_fonts`): the pictures of things, plants and animals, and emoji in words.
    crate::gui::widgets::emoji::install_pack(&ctx);
    ctx
}

/// Apply a frame's texture changes to the snapshot's renderer, taking them: since egui 0.36 a debug
/// build checks that a frame's changes are not dropped unapplied. The frees are dropped, not done:
/// the renderer lives for one picture.
fn upload(renderer: &mut egui_wgpu::Renderer, device: &wgpu::Device, queue: &wgpu::Queue, changes: &mut egui::TexturesDelta) {
    for (id, deltas) in changes.set.drain() {
        deltas.iter().for_each(|delta| renderer.update_texture(device, queue, id, delta));
    }
    changes.free.clear();
}

/// Build a `GuiState` populated with REALISTIC demo content so the snapshots
/// reflect the loaded app, not the empty first-run state. Data-driven fields use
/// the real loaders (reading `data/`, cwd = repo root under `cargo test`); the
/// ECS-synced + dynamic fields (vitals, crops, asteroids, chat, tasks, …) are
/// filled with representative sample values that mirror what the live main loop
/// bridges in each frame. Keep this in sync with the GuiState fields the pages read.
pub(crate) fn demo_state() -> GuiState {
    let mut s = GuiState::default();
    let data = std::path::Path::new("data");

    // ── Data-driven content (the real loaders) ──
    s.homes.places = crate::gui::load_places(data);
    s.build.placed_items = crate::gui::flatten_placed_items(&s.homes.places);
    s.homes.homestead_design = crate::gui::load_homestead_design(data);
    // Sample LIVE power so the Home page's "Live power" card renders in the snapshot
    // (in the app these come from ElectricalSystem via PowerStatus, v0.518).
    s.world.power_generation = 3200.0;
    s.world.power_consumption = 1850.0;
    s.world.power_balance = 1350.0;
    s.world.power_battery_wh = 9600.0;
    s.world.power_battery_capacity_wh = 16000.0;
    s.world.power_autonomy_hours = 5.2;
    // Sample LIVE water so the Home page's "Live water" card renders (PlumbingSystem, v0.608).
    s.world.water_production_lpm = 12.3;
    s.world.water_demand_lpm = 1.2;
    s.world.water_stored_l = 7400.0;
    s.world.water_capacity_l = 8000.0;
    s.world.water_days_autonomy = 4.3;
    // Sample LIVE air so the Home page's "Live air" card renders (AtmosphereSystem, v0.617).
    s.world.air_o2_pct = 20.9;
    s.world.air_co2_pct = 0.04;
    s.world.air_pressure_atm = 1.0;
    s.world.air_temp_c = 20.0;
    s.world.air_breathable = true;
    s.build.tower_configs = crate::gui::load_tower_configs(data);
    // Loop-closure summary (Home page "Closed-loop self-sufficiency" card) comes from
    // the home machine layout; load the seed home.ron directly (same as
    // snapshot_construction) so the closed loops render adjacent to the
    // "What one home cannot close" panel (which self-loads its own RON).
    s.homes.homestead_loops = humanity_systems::grow_machines::load_home(
        &data.join("machines").join("home.ron"),
    )
    .map(|h| h.loops)
    .unwrap_or_default();
    s.prefs.equipment_slots = crate::gui::load_equipment_slots(data);
    s.prefs.crafting_category_groups = crate::gui::load_crafting_category_groups(data);
    s.acting.craft_recipes = crate::gui::load_crafting_recipes(data);
    s.prefs.market_categories = crate::gui::load_market_categories(data);
    s.market.shelf = crate::gui::pages::real_products::load(data);
    let lib = crate::gui::load_library(data);
    s.tools.library = lib.sections;
    s.tools.library_tags = lib.tag_groups;
    s.tools.library_default = lib.default_doc;
    s.tools.plain_words = humanity_core::plain_words::PlainWords::load(data);
    s.tools.curriculum = crate::gui::load_curriculum(data);
    s.homes.garden_areas = crate::gui::load_garden_areas(&humanity_systems::persistence::live_save::active_home_machines_path(data), data);
    s.homes.grow_media = humanity_systems::grow_machines::load_grow_media(data);
    // The app loads the donate FAQ at startup (lib.rs); without it the Donate
    // snapshot ended on a "Frequently Asked Questions" heading over nothing.
    s.governance.donate_faq = crate::gui::load_donate_faq(data);
    // The rest of the Donate page's data, loaded at startup the same way.
    s.governance.donate_page = crate::gui::load_donate_page(data);
    s.governance.donate_giving = crate::gui::load_donate_giving(data);
    s.governance.donate_methods = crate::gui::load_donate_methods(data);
    s.governance.donate_charities = crate::gui::load_donate_charities(data);
    // The demo state renders the way every rig runs the game: the Dev mode, with its free
    // resources. Set explicitly since fresh installs start in Normal (2026-10-04), so the
    // snapshots do not change with that default (scripts/lib/rig-gameplay.js pins the same).
    s.prefs.settings.play_mode = crate::config::PlayMode::Dev;
    s.player.creative_mode = true;
    // Returning-user state so the title screen shows the loaded hub, not first-run onboarding.
    s.shell.onboarding_complete = true;
    // Start the inventory trees expanded so snapshots show the nested contents.
    s.homes.trees_start_collapsed = false;

    // ── Inventory: Status vitals ──
    s.world.vitals = GuiVitals {
        satiation: 62.0,
        hydration: 48.0,
        energy: 80.0,
        oxygen: 100.0,
        body_temp_c: 37.0,
        waste: 30.0,
        satiation_max: 100.0,
        hydration_max: 100.0,
        energy_max: 100.0,
        oxygen_max: 100.0,
        waste_max: 100.0,
        sealed: true,
        breathing: true,
        air_c: 20.0,
        feels_c: 20.0,
        sheltered: false,
        shelter_note: String::new(),
        effects: vec![("Well-fed".into(), 180.0), ("Rested".into(), 90.0), ("Bite Wound".into(), 777_600.0)],
        // A bite wound nobody has cleaned yet (2026-10-12): the Status section's wound line.
        care: vec![humanity_systems::wounds::CareLine {
            kind: "Wound",
            name: "Bite Wound".into(),
            short: "needs cleaning and covering".into(),
            line: "It heals on its own in about 9 days. Bites go bad more often than cuts. Clean and cover it \
                   (a Bandage, a Medkit or Antiseptic) or it may go bad."
                .into(),
            severity: 1,
        }],
    };
    // ── Inventory: the backpack a new character carries (2026-12-19) ──
    // The default start's kit in data/homes/starts.ron, stacked the way the game stacks it
    // (save_load.rs spawn_player_of_start: add_item, 99 to a stack), named from data/items.csv the
    // way the live bridge names it (engine/frame_mirrors.rs) and weighed from that file's weight_kg
    // and volume_l the way the inventory system weighs it on its tick (humanity-systems
    // inventory/mod.rs). The website's example Avatar page reads the same kit through
    // scripts/gen-game-example.js, so the two show one backpack. Its twenty-odd stacks still fill
    // the pack's multi-column leaf layout, which the snapshot exists to exercise.
    let registry = humanity_core::embedded_data::load_data_or_embedded(data, "items.csv", humanity_systems::inventory::ItemRegistry::from_csv)
        .expect("data/items.csv parses");
    let kit = humanity_ship::starts::Starts::load(data).default_start().kit.clone();
    let mut backpack = humanity_systems::inventory::Inventory::new(36);
    for (id, qty) in &kit {
        backpack.add_item(id, *qty, humanity_core::amount::slot_limit(id));
    }
    let (mut carried_kg, mut volume_l) = (0.0_f32, 0.0_f32);
    s.prefs.item_registry = registry.clone();
    s.world.inventory_items = backpack
        .slots
        .iter()
        .map(|slot| {
            slot.as_ref().map(|stack| {
                carried_kg += registry.mass_for(&stack.item_id) * stack.quantity as f32;
                volume_l += registry.volume_for(&stack.item_id) * stack.quantity as f32;
                GuiItemSlot {
                    item_id: stack.item_id.clone(),
                    name: registry.items.get(&stack.item_id).map_or_else(|| stack.item_id.clone(), |def| def.name.clone()),
                    quantity: stack.quantity,
                    ..Default::default()
                }
            })
        })
        .collect();
    // The Weight and Volume tiles read the inventory system's numbers (`GuiState.world.carry`,
    // BUG-136), which the game publishes each frame; the fixture publishes what the kit adds up to,
    // against the pack's own capacity at 1 g. Without it the snapshot read "0.0 / 50.0 kg" beside a
    // full list.
    s.world.carry = humanity_systems::encumbrance::evaluate(
        humanity_systems::encumbrance::CarryInput {
            carried_kg,
            capacity_kg: backpack.weight_capacity,
            bonus_kg: 0.0,
            volume_l,
            volume_capacity_l: backpack.volume_capacity_l,
        },
        humanity_systems::encumbrance::ONE_G_M_S2,
        humanity_systems::encumbrance::CarryMode::Forgiving,
    );

    // ── Garden: planted crops in towers ──
    s.homes.crops = vec![
        GuiCrop {
            name: "Lettuce".into(),
            stage: "Mature".into(),
            progress: 1.0,
            water: 80.0,
            health: 95.0,
            mature: true,
            tower_id: Some("helix_wide_60".into()),
            tower_slot: Some(0),
            water_per_day: 0.5,
            temp_min: 5.0,
            temp_max: 24.0,
            ..Default::default()
        },
        GuiCrop {
            name: "Basil".into(),
            stage: "Growing".into(),
            progress: 0.55,
            water: 60.0,
            health: 88.0,
            tower_id: Some("helix_slim_32".into()),
            tower_slot: Some(2),
            ..Default::default()
        },
    ];

    // ── Mining: asteroids with remaining ore ──
    s.homes.asteroids = snapshot_asteroids();

    // ── Skills + quests ──
    s.player.skills = snapshot_skills();
    s.player.practice.rules = snapshot_practice_rules();
    // The opening as the operator was playing it on 2026-10-30: First Steps, on its second step
    // of eight, made the way the quest mirror makes it, from the shipped quests.
    s.player.quests = vec![snapshot_quest(&shipped_quests(), "gs_first_steps", 1)];

    // ── Chat ──
    s.chat.ws_status = humanity_core::i18n::t("chat.connected").into();
    s.chat.chat_active_channel = "global".into();
    let mk_channel = |id: &str, name: &str, voice: bool, ro: bool| ChatChannel {
        id: id.into(),
        name: name.into(),
        description: String::new(),
        heading: String::new(),
        voice_joined: false,
        voice_enabled: voice,
        post_level: if ro { humanity_protocol::chat_access::PostLevel::Mods } else { humanity_protocol::chat_access::PostLevel::Members },
        read_level: humanity_protocol::chat_access::ReadLevel::Anyone,
        federated: true,
        local_only: false,
        voice_participants: vec![],
        unread: false,
        max_chars: 0,
        pinned_text: crate::relay::default_channels::get(id).map(|c| c.pinned_words()).unwrap_or_default(),
        keep_minutes: None,
    };
    s.chat.chat_channels = vec![
        mk_channel("global", "global", true, false),
        mk_channel("announcements", "announcements", false, true),
        mk_channel("garden", "garden", true, false),
    ];
    // One unread channel so the sidebar's channel-unread dot (v0.718) stays
    // covered by the chat snapshot.
    s.chat.chat_channels[2].unread = true;
    s.chat.chat_messages = vec![
        ChatMessage { sender_key: "dlth3:9a41c2abc".into(), sender_name: "Shaostoul".into(), content: "Welcome to HumanityOS!".into(), timestamp: "12:30".into(), channel: "global".into(), ..Default::default() },
        ChatMessage { sender_key: "dlth3:5f77e0def".into(), sender_name: "Ada".into(), content: "The garden towers are looking great today.".into(), timestamp: "12:32".into(), channel: "global".into(), ..Default::default() },
        ChatMessage { sender_key: "dlth3:9a41c2abc".into(), sender_name: "Shaostoul".into(), content: "Shipping the Laws page next.".into(), timestamp: "12:35".into(), channel: "global".into(), ..Default::default() },
        // Formatting-parity coverage (v0.1208): a blockquote + __bold__, a
        // bullet list, and a fenced code block, so the snapshot proves the
        // native renderer draws them (muted quote, real bullets, code panel).
        ChatMessage { sender_key: "dlth3:5f77e0def".into(), sender_name: "Ada".into(), content: "> from the design notes\nWe should try __two towers__ per plot:\n- more light\n- easier harvest".into(), timestamp: "12:36".into(), channel: "global".into(), ..Default::default() },
        ChatMessage { sender_key: "dlth3:9a41c2abc".into(), sender_name: "Shaostoul".into(), content: "Here's the tick loop:\n```rust\nfor sys in systems {\n    sys.tick(dt);\n}\n```\nLooks good to me.".into(), timestamp: "12:37".into(), channel: "global".into(), ..Default::default() },
    ];
    s.chat.chat_users = vec![
        ChatUser { name: "Shaostoul".into(), public_key: "dlth3:9a41c2abc".into(), role: "owner".into(), status: "online".into() },
        ChatUser { name: "Ada".into(), public_key: "dlth3:5f77e0def".into(), role: "member".into(), status: "online".into() },
    ];
    s.chat.chat_dms = vec![ChatDm { user_name: "Ada".into(), user_key: "ed25519:def".into(), last_message: "See you at the build".into(), timestamp: "11:02".into(), unread: true }];
    // Ada follows me but I don't follow back — covers the one-way
    // follow-direction badge (v0.721) in the members list.
    s.chat.chat_followers.insert("dlth3:5f77e0def".into());
    // (Legacy ChatGroup snapshot fixture removed 2026-08-23 with the
    // plaintext group system; P2P groups have their own fixtures.)
    s.chat.chat_servers = vec![ChatServer {
        name: "United Humanity".into(),
        channels: s.chat.chat_channels.clone(),
        voice_channels: vec![],
        id: "srv_united".into(),
        url: "https://united-humanity.us".into(),
        connected: true,
    }];

    // ── Tasks (one per kanban column): my own, kept in memory only for the stills, and one on
    // the server's board (docs/design/tasks.md: two lists, never merged) ──
    // (The sample identity's key, set with the profile below: my tasks are that identity's.)
    let mut mine = crate::gui::mine_tasks::MineTasks::in_memory("ed25519:abc...def");
    mine.add("Plant the spring greens", "", TaskPriority::High, vec!["garden".into()], None, 1);
    let wiring = mine.add("Wire the mining drone manifest", "", TaskPriority::Medium, vec![], None, 2);
    mine.change(&wiring, Some(TaskStatus::InProgress), None, 3);
    let laws = mine.add("Ship the Laws page", "", TaskPriority::Low, vec!["ui".into()], None, 4);
    mine.change(&laws, Some(TaskStatus::Done), None, 5);
    s.homes.mine_tasks = Some(mine);
    s.tools.board_tasks = vec![GuiTask { id: "1".into(), title: "Translate the Library".into(), description: String::new(), priority: TaskPriority::Medium, status: TaskStatus::Todo, assignee: "Ada".into(), labels: vec![], chain: None, created_at: 0, updated_at: 0 }];

    // ── Market listings ──
    s.market.listings = vec![
        GuiListing {
            id: "demo-1".into(),
            title: "Helix Wide 60 tower".into(),
            description: "33-slot aeroponic tower".into(),
            price: "120 SOL".into(),
            seller_name: "Shaostoul".into(),
            category: "Tools".into(),
            status: "active".into(),
            ..Default::default()
        },
        GuiListing {
            id: "demo-2".into(),
            title: "Heirloom seed pack".into(),
            description: "Greens + herbs".into(),
            price: "8 SOL".into(),
            seller_name: "Ada".into(),
            category: "Growing".into(),
            status: "active".into(),
            ..Default::default()
        },
    ];
    // Market directory (the signed catalog tab renders these without a relay).
    crate::gui::pages::market_directory::seed_for_snapshot();

    // ── Notes ──
    s.tools.notes = vec![
        GuiNote { id: 1, title: "Garden plan".into(), content: "Tower A: greens. Tower B: herbs.".into(), modified: 0 },
        GuiNote { id: 2, title: "Mining route".into(), content: "M-12 then S-7.".into(), modified: 0 },
    ];
    s.tools.notes_selected = Some(1);
    s.tools.notes_next_id = 3;

    // ── Calendar ──
    s.tools.cal_year = 2026;
    s.tools.cal_month = 6;
    s.tools.cal_selected_day = 21;
    // My own events need an unlocked identity: calendar_sample (beside snapshot_calendar) gives them.

    // ── Profile ──
    s.profile.profile_name = "Shaostoul".into();
    s.profile.profile_network_bio = "Building HumanityOS to end poverty and unite humanity.".into();
    s.profile.profile_pronouns = "he/him".into();
    s.profile.profile_location = "Silverdale, WA".into();
    s.profile.profile_website = "https://united-humanity.us".into(); // a link the server takes (own_profile.rs `field_problem`)
    s.profile.profile_public_key = "ed25519:abc...def".into();
    // Show the Body & Measurements section so the two-column layout is visible.
    s.profile.profile_section = crate::gui::ProfileSection::BodyMeasurements;
    s.profile.profile_height = "5'10\"".into();
    s.profile.profile_weight = "170 lb".into();
    s.profile.profile_eye_color = "Brown".into();
    s.profile.profile_blood_type = "O+".into();
    s.profile.profile_hair_color = "Brown".into();
    s.profile.profile_shoe_size = "10".into();
    s.profile.profile_shirt_size = "L".into();
    s.profile.profile_pants_size = "32x32".into();

    s
}

/// Any snapshot in another language (2026-12-21): `HUMANITY_SNAPSHOT_LANG=zh just snapshot tasks`
/// draws the page with that language's words into `tests/snapshots/tasks.zh.png`, beside the English
/// one, so a translation is looked at for clipped buttons and bad line breaks. The words are the
/// files in `data/i18n/` as they are now. Returns the picture's name; an unknown code fails here,
/// where an English picture would otherwise pass for the translation.
fn in_asked_language(name: &str) -> String {
    match std::env::var("HUMANITY_SNAPSHOT_LANG") {
        Ok(code) if !code.is_empty() && code != "en" => {
            assert!(humanity_core::i18n::set_language(&code), "HUMANITY_SNAPSHOT_LANG={code}: data/i18n has no such language");
            format!("{name}.{code}")
        }
        _ => name.to_string(),
    }
}

thread_local! {
    /// What covers the snapshot's window, a phone's bars and keyboard (gui/visible_area.rs): taken
    /// off every pass's screen the way the app's frame loop takes them. Nothing for every snapshot
    /// but the phone ones ([`render_page_png_covered`]).
    static SNAPSHOT_COVER: std::cell::Cell<crate::gui::visible_area::Covered> = std::cell::Cell::new(Default::default());
    /// Where the pointer rests on every pass of the next render, in points, so a snapshot shows what
    /// is under it lit and its hint up ([`render_page_png_pointer`]). None for every other snapshot.
    static SNAPSHOT_POINTER: std::cell::Cell<Option<egui::Pos2>> = const { std::cell::Cell::new(None) };
}

/// [`render_page_png`] with the pointer resting at `at` (points) on every pass and hints shown at
/// once, so the snapshot shows the control under it lit and its hint (the four corners' hover
/// snapshots, 2026-12-17).
pub(crate) fn render_page_png_pointer(name: &str, w: u32, h: u32, at: egui::Pos2, frame: impl Fn(&egui::Context, &mut Theme, &mut GuiState)) {
    SNAPSHOT_POINTER.with(|c| c.set(Some(at)));
    render_page_png(name, w, h, |ctx, theme, state| {
        ctx.global_style_mut(|s| {
            s.interaction.tooltip_delay = 0.0;
            s.interaction.show_tooltips_only_when_still = false;
        });
        frame(ctx, theme, state);
    });
    SNAPSHOT_POINTER.with(|c| c.set(None));
}

/// What the app's frame loop does to the input before every pass: the size of everything, then the visible
/// area.
fn before_pass(ctx: &egui::Context, input: &mut egui::RawInput, percent: &mut f32) {
    crate::gui::font_size::before_frame(ctx, input, percent, &Default::default());
    crate::gui::visible_area::apply(ctx, input, SNAPSHOT_COVER.with(|c| c.get()));
}

/// [`render_page_png_at`] on a phone whose bars and keyboard cover `cover` (points): the page is
/// laid out in the rest, and the covered strips are painted as the phone's own (2026-11-22).
pub(crate) fn render_page_png_covered(
    name: &str,
    w: u32,
    h: u32,
    percent: f32,
    cover: crate::gui::visible_area::Covered,
    frame: impl Fn(&egui::Context, &mut Theme, &mut GuiState),
) {
    SNAPSHOT_COVER.with(|c| c.set(cover));
    let zoom = crate::gui::font_size::zoom_for(percent);
    let whole = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w as f32 / zoom, h as f32 / zoom));
    render_page_png_at(name, w, h, percent, |ctx, theme, state| {
        frame(ctx, theme, state);
        // The phone's own strips over what the page was not given: the status bar, the keyboard.
        let mut painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("snapshot_cover")));
        // Past the page's screen (with_clip_rect would keep it inside).
        painter.set_clip_rect(whole);
        let strips = [
            egui::Rect::from_min_max(whole.min, egui::pos2(whole.max.x, whole.min.y + cover.top)),
            egui::Rect::from_min_max(egui::pos2(whole.min.x, whole.max.y - cover.bottom), whole.max),
            egui::Rect::from_min_max(egui::pos2(whole.max.x - cover.right, whole.min.y + cover.top), egui::pos2(whole.max.x, whole.max.y - cover.bottom)),
            egui::Rect::from_min_max(egui::pos2(whole.min.x, whole.min.y + cover.top), egui::pos2(whole.min.x + cover.left, whole.max.y - cover.bottom)),
        ];
        for strip in strips.into_iter().filter(|r| r.height() > 0.0 && r.width() > 0.0) {
            painter.rect_filled(strip, 0.0, theme.text_muted().gamma_multiply(0.35));
            painter.rect_stroke(strip, 0.0, egui::Stroke::new(1.0_f32, theme.text_muted()), egui::StrokeKind::Inside);
        }
    });
    SNAPSHOT_COVER.with(|c| c.set(Default::default()));
}

/// Render one settings-style page into an offscreen `w`x`h` surface and write
/// `tests/snapshots/<name>.png`, at the designed size (size 100%).
pub(crate) fn render_page_png(name: &str, w: u32, h: u32, frame: impl Fn(&egui::Context, &mut Theme, &mut GuiState)) {
    render_page_png_at(name, w, h, crate::gui::font_size::DEFAULT_PERCENT, frame);
}

/// [`render_page_png`] at a size of everything (BUG-225, gui/font_size.rs). `w` x `h` are the picture's
/// PIXELS, as a window's are, and the page is laid out in `w / zoom` x `h / zoom` points, the way
/// the app lays it out at that size: the size is set through `font_size::before_frame`, the call
/// the app's frame loop makes before every pass. At 100% this is exactly the old harness.
pub(crate) fn render_page_png_at(
    name: &str,
    w: u32,
    h: u32,
    percent: f32,
    frame: impl Fn(&egui::Context, &mut Theme, &mut GuiState),
) {
    render_page_png_checked(name, w, h, percent, frame, |_, _| Ok(()));
}

/// [`render_page_png_at`], with `check` asked of the captured frame BEFORE the picture is written:
/// an `Err` fails the test with its words and writes no PNG. For a snapshot whose subject can go
/// missing while the page still draws (the chat videos' dock, 2026-11-07: three snapshots passed
/// and none showed the dock), so the picture can never stand in for a subject that was not drawn.
pub(crate) fn render_page_png_checked(
    name: &str,
    w: u32,
    h: u32,
    percent: f32,
    frame: impl Fn(&egui::Context, &mut Theme, &mut GuiState),
    check: impl Fn(&egui::Context, &egui::FullOutput) -> Result<(), String>,
) {
    let name = &in_asked_language(name);
    pollster::block_on(async move {
        // ── wgpu device (offscreen) ──
        // Not while the operator's GPU game runs: the page is then not written (crates/humanity-core/src/test_gpu.rs).
        // The device comes from the one shared adapter, one GPU test at a time (src/renderer/test_gpu.rs).
        let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("ui snapshot")) else {
            eprintln!("ui_snapshots: no GPU device; skipping {name}");
            return;
        };
        let (device, queue) = (&gpu.device, &gpu.queue);
        let format = wgpu::TextureFormat::Rgba8Unorm;

        // ── egui frame ──
        let ctx = painting_ctx();
        crate::gui::widgets::thumbnails::forget_all();
        let mut theme = load_theme();
        theme.apply_to_egui(&ctx);
        // A snapshot is a still of the SETTLED page. egui fades every Window and
        // Area in over `animation_time` (1/12 s), and this harness captures its
        // second frame at about t = 1/60 s, so every Window-based page (the main
        // menu, onboarding, the inventory modals, the help overlay, the profile
        // modal) was photographed at roughly half opacity with the page behind
        // it showing through. Zero animation time is what a person sees a moment
        // after opening the thing. `apply_to_egui` clones the current style, so
        // pages that re-apply the theme inside the frame keep this setting.
        ctx.all_styles_mut(|s| s.animation_time = 0.0);
        let mut state = demo_state();
        state.prefs.settings.font_size = percent;
        let zoom = crate::gui::font_size::zoom_for(percent);
        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::pos2(0.0, 0.0),
                egui::vec2(w as f32 / zoom, h as f32 / zoom),
            )),
            // A hover snapshot's pointer, on every pass (render_page_png_pointer).
            events: SNAPSHOT_POINTER.with(|c| c.get()).map(|p| vec![egui::Event::PointerMoved(p)]).unwrap_or_default(),
            ..Default::default()
        };
        // ── egui-wgpu renderer ──
        let mut renderer = egui_wgpu::Renderer::new(&device, format, egui_wgpu::RendererOptions { msaa_samples: 1, dithering: false, ..Default::default() });
        // The 3D model viewer draws through a paint callback (gui/model_view/gpu.rs), as in the app.
        renderer.callback_resources.insert(crate::gui::model_view::gpu::Gpu::new(&device, &queue, format));
        // egui Windows/Areas measure their size on the first frame and only settle
        // their position on the second, so a single-frame render leaves Window-based
        // pages (the title screen hub/onboarding, modals) blank. Run a warm-up frame,
        // then capture the second — applying BOTH frames' texture deltas (the font
        // atlas is created on frame 1).
        //
        // TWO warm-up frames, not one (2026-09-27). A Window's first frame is
        // egui's invisible SIZING pass, which lays justified and centred
        // content out at its minimum size, and the second frame clips the
        // window's content to the size that pass measured. So a window whose
        // content is taller once properly laid out (a TextEdit given a
        // height, a centred button) was photographed with its bottom cut off:
        // the onboarding window lost the lower half of its Back button, a
        // state that lasts one frame in the app. The third frame is settled.
        //
        // The extra frame is pinned at t = 0, so the two frames after it land
        // at 1/60 s and 2/60 s exactly as the old two frames did (egui adds
        // its predicted 1/60 s per frame when no time is given). Anything
        // painted from `input.time` (the animated slider-thumb ring, the RGB
        // selection edges, uptime clocks) looks exactly as it did.
        //
        // At another size of everything, an EMPTY pass at t = 0 first: a new scale lands at
        // the start of a pass with egui's guess at the window (its last size,
        // scaled), so that pass is laid out at the wrong size, and drawing the
        // page in it would leave the page's remembered state (a panel's width, a
        // scroll position) measured at that size. Its texture deltas still count:
        // the font atlas is made on the first pass.
        if zoom != 1.0 {
            let mut prime = raw_input.clone();
            prime.time = Some(0.0);
            before_pass(&ctx, &mut prime, &mut state.prefs.settings.font_size);
            let mut primed = ctx.run_pass(prime, |_| {});
            upload(&mut renderer, device, queue, &mut primed.textures_delta);
        }
        // A hover snapshot takes one more: a control in an Area (a corner) is laid out unseen on the
        // Area's first pass, so the pointer finds it from the third pass and its hint, an Area of its
        // own, shows from the fourth (the Society corner's hint was missing, 2026-12-17).
        let hover = SNAPSHOT_POINTER.with(|c| c.get()).is_some();
        for warm_t in [Some(0.0_f64), None, None].into_iter().take(if hover { 3 } else { 2 }) {
            let mut warm_input = raw_input.clone();
            warm_input.time = warm_t;
            before_pass(&ctx, &mut warm_input, &mut state.prefs.settings.font_size);
            let mut warm = ctx.run_pass(warm_input, |ctx| {
                frame(ctx, &mut theme, &mut state);
            });
            upload(&mut renderer, device, queue, &mut warm.textures_delta);
            state.chat.image_cache.settle(&ctx);
        }
        let mut raw_input = raw_input;
        before_pass(&ctx, &mut raw_input, &mut state.prefs.settings.font_size);
        let mut full_output = ctx.run_pass(raw_input, |ctx| {
            frame(ctx, &mut theme, &mut state);
        });
        upload(&mut renderer, device, queue, &mut full_output.textures_delta);
        let ppp = full_output.pixels_per_point;
        assert!(
            (ppp - zoom).abs() < 1e-4,
            "{name}: drawn at {ppp} pixels per point, not the {percent}% asked for"
        );
        if let Err(why) = check(&ctx, &full_output) {
            panic!("{name}: the frame to be captured fails its check, so no picture is written: {why}");
        }
        let clipped = ctx.tessellate(full_output.shapes, ppp);
        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [w, h],
            pixels_per_point: ppp,
        };
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        renderer.update_buffers(&device, &queue, &mut encoder, &clipped, &screen);

        // ── offscreen target ──
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ui_snapshot"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        let bg = theme.bg_primary();
        {
            let mut rpass = encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("ui_snapshot_pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view, depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color {
                                r: srgb_to_lin(bg.r()),
                                g: srgb_to_lin(bg.g()),
                                b: srgb_to_lin(bg.b()),
                                a: 1.0,
                            }),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None, multiview_mask: None,
                })
                .forget_lifetime();
            renderer.render(&mut rpass, &clipped, &screen);
        }

        // ── copy texture -> buffer (rows padded to 256) ──
        let bpr = ((w * 4 + 255) / 256) * 256;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ui_snapshot_readback"),
            size: (bpr * h) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bpr),
                    rows_per_image: Some(h),
                },
            },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        queue.submit([encoder.finish()]);

        // ── map + unpad + save ──
        let slice = buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let data = slice.get_mapped_range().expect("the readback buffer is mapped");
        let mut pixels = Vec::with_capacity((w * h * 4) as usize);
        for row in 0..h {
            let start = (row * bpr) as usize;
            pixels.extend_from_slice(&data[start..start + (w * 4) as usize]);
        }
        drop(data);
        buffer.unmap();

        std::fs::create_dir_all("tests/snapshots").ok();
        let img = image::RgbaImage::from_raw(w, h, pixels).expect("image from pixels");
        let path = format!("tests/snapshots/{name}.png");
        img.save(&path).expect("save png");
        println!("ui_snapshots: wrote {path}");
    });
}

// ── Interaction harness (no GPU) ──
// Proves SYNTHETIC pointer input can drive the app's egui headlessly so a CLICK can be
// ASSERTED in a normal lib test -- closing the operator's "shows != works" gap (egui can
// render yet be non-interactive) without a human launching the app. Interaction is pure
// egui layout + hit-testing; no wgpu device is needed, so these run in the standard
// `cargo test --features native --lib` pass (and on Linux CI) unlike the GPU snapshots.

/// Run `build` once per entry in `frames` against a fresh egui Context, feeding that
/// entry's events on that frame. Returns the Context so a caller can read post-run state
/// (egui memory, `ctx.read_response`). A click needs >=2 frames: one to lay out + place
/// the pointer, the next to press/release against the prior frame's widget rects.
#[cfg(test)]
fn headless_run(
    screen: egui::Vec2,
    frames: &[Vec<egui::Event>],
    mut build: impl FnMut(&egui::Context),
) -> egui::Context {
    let ctx = snapshot_ctx();
    for ev in frames {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), screen)),
            events: ev.clone(),
            ..Default::default()
        };
        // The frame's shapes are not what this test reads (its state and egui's memory are).
        let _ = ctx.run_pass(input, |ctx| build(ctx));
    }
    ctx
}

/// Frame sequence for a primary click at `pos`: frame 1 positions the pointer (so the
/// next frame's hit-test has a settled pointer + the prior layout's rects), frame 2
/// presses and releases. Extra leading empty frames let a page settle (Areas/Windows
/// take a frame to position) before the click.
#[cfg(test)]
fn click_frames(pos: egui::Pos2, settle: usize) -> Vec<Vec<egui::Event>> {
    let m = egui::Modifiers::default();
    let mut frames: Vec<Vec<egui::Event>> = Vec::new();
    for _ in 0..settle {
        frames.push(Vec::new());
    }
    frames.push(vec![egui::Event::PointerMoved(pos)]);
    frames.push(vec![
        egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m },
        egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m },
    ]);
    frames
}

/// SPIKE: confirm the synthetic-click mechanism works on this egui version before any
/// page-level harness is built on it (de-risks the press/release timing).
#[test]
fn spike_synthetic_click_registers() {
    use std::cell::Cell;
    let clicked = Cell::new(false);
    let target = egui::pos2(60.0, 55.0); // inside the button rect below
    let frames = click_frames(target, 0);
    headless_run(egui::vec2(200.0, 200.0), &frames, |ctx| {
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
            let resp = ui.put(
                egui::Rect::from_min_size(egui::pos2(40.0, 40.0), egui::vec2(80.0, 30.0)),
                egui::Button::new("Hit me"),
            );
            if resp.clicked() {
                clicked.set(true);
            }
        }));
    });
    assert!(
        clicked.get(),
        "synthetic primary click did not register -- the press+release sequence needs \
         adjusting for this egui version"
    );
}

/// REAL interaction test on app code: clicking the "Home" container header in the
/// nested-container inventory toggles its open state. This is exactly the "shows !=
/// works" check the operator otherwise has to do by hand in `just launch` -- now a
/// headless lib test. No GPU: pure egui layout + hit-testing. On the Home page, whose
/// Your things holds the home's storage since 2026-12-20 (on Avatar before that).
#[test]
fn your_home_container_header_click_toggles_open() {
    let ctx = snapshot_ctx();
    let theme = load_theme();
    theme.apply_to_egui(&ctx);
    let mut state = demo_state();
    let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 1700.0));
    let run = |ctx: &egui::Context, events: Vec<egui::Event>, state: &mut GuiState, theme: &Theme| {
        let input = egui::RawInput { screen_rect: Some(screen), events, ..Default::default() };
        // The frame's shapes are not what this test reads (its state and egui's memory are).
        let _ = ctx.run_pass(input, |ctx| crate::gui::pages::your_home::draw(ctx, theme, state));
    };

    // Settle: lay the page out twice so the places section expands + records the
    // header rects. Clear shared-thread test state first.
    crate::gui::pages::inventory::test_clear_recorded_rects();
    crate::gui::pages::inventory::test_close_garden_edit();
    crate::gui::pages::inventory::test_close_mining_edit();
    crate::gui::pages::inventory::test_clear_placed();
    run(&ctx, Vec::new(), &mut state, &theme);
    run(&ctx, Vec::new(), &mut state, &theme);

    // "Home" is the second top-level place -> path "1" (You=0, Home=1, vehicle=2).
    let rect = crate::gui::pages::inventory::test_recorded_header_rect("1")
        .expect("Home container header rect should be recorded (places section open + on-screen)");
    // Click the LEFT of the header (over the triangle/label), not rect.center(): the
    // full-row click target claims the scroll's available width, which can run wider
    // than the screen, so the center may be off-screen. The left edge is always on it.
    let center = egui::pos2(rect.left() + 30.0, rect.center().y);
    let open_id = egui::Id::unique(("place_open", "1"));
    let before = ctx.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(true);

    // Click the header with the canonical egui sequence in SEPARATE frames: move,
    // then press, then release. (A re-`interact()`ed row needs the press and release
    // on different frames; same-frame works for a plain Button but not here.)
    let m = egui::Modifiers::default();
    run(&ctx, vec![egui::Event::PointerMoved(center)], &mut state, &theme);
    run(
        &ctx,
        vec![egui::Event::PointerButton { pos: center, button: egui::PointerButton::Primary, pressed: true, modifiers: m }],
        &mut state,
        &theme,
    );
    run(
        &ctx,
        vec![egui::Event::PointerButton { pos: center, button: egui::PointerButton::Primary, pressed: false, modifiers: m }],
        &mut state,
        &theme,
    );

    let after = ctx.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(true);
    crate::gui::pages::inventory::test_clear_recorded_rects();
    assert!(
        crate::gui::pages::inventory::test_header_was_clicked("1"),
        "the synthetic click was not attributed to the Home header"
    );
    assert_ne!(
        before, after,
        "clicking the Home container header did NOT toggle its open state -- the header \
         renders but is not interactive (the 'shows != works' failure this harness exists \
         to catch)"
    );
}

/// REAL interaction test on the readable web view (2026-09-16): a page with
/// links is drawn headlessly, one link is clicked with the canonical synthetic
/// move / press / release sequence, and the view must have QUEUED navigation
/// to the RESOLVED absolute URL, with no fetch dispatched (fetch_enabled is
/// off, so nothing touches the network). This is the "shows != works" guard
/// for the view's links: a label that renders but does not navigate is the
/// failure this exists to catch. Proven red on 2026-09-16 (at review, and
/// again in the review-fix pass) by disabling the `*self.clicked = Some(href)`
/// line in web_view.rs: the first assertion below then fails with
/// `left: None, right: Some("https://example.com/docs/nearby.html")`.
#[test]
fn web_view_link_click_queues_navigation_to_the_resolved_url() {
    use crate::gui::widgets::image_cache::ImageCache;
    use crate::gui::widgets::web_view::{ViewStatus, WebViewState};

    let ctx = snapshot_ctx();
    let theme = load_theme();
    theme.apply_to_egui(&ctx);
    let mut view = WebViewState::new();
    view.fetch_enabled = false;
    let mut images = ImageCache::new();
    // The page exactly as the parser produces it from the fixture, so the
    // href the click must yield is the RESOLVED one, not the fixture's
    // relative "nearby.html".
    let page = crate::web_reader::parse_html(
        include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/tests/fixtures/web/article.html")),
        "https://example.com/docs/page.html",
        &Default::default(),
    );
    view.page = Some(page);
    view.status = ViewStatus::Ready;

    let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 900.0));
    let run = |ctx: &egui::Context, events: Vec<egui::Event>, view: &mut WebViewState, images: &mut ImageCache| {
        let input = egui::RawInput { screen_rect: Some(screen), events, ..Default::default() };
        // The frame's shapes are not what this test reads (its state and egui's memory are).
        let _ = ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
                view.show(ui, &theme, images, None);
            }));
        });
    };

    // Settle twice so the scroll area and the wrapped labels have rects.
    run(&ctx, Vec::new(), &mut view, &mut images);
    run(&ctx, Vec::new(), &mut view, &mut images);
    let target = "https://example.com/docs/nearby.html";
    let rect = view
        .link_rects()
        .iter()
        .find(|(href, _)| href == target)
        .map(|(_, r)| *r)
        .expect("the resolved link should have been drawn and its rect recorded");
    assert!(screen.contains(rect.center()), "link must be on screen to be clickable: {rect:?}");
    assert!(view.queued_navigation().is_none(), "nothing queued before the click");

    let center = rect.center();
    let m = egui::Modifiers::default();
    run(&ctx, vec![egui::Event::PointerMoved(center)], &mut view, &mut images);
    run(
        &ctx,
        vec![egui::Event::PointerButton { pos: center, button: egui::PointerButton::Primary, pressed: true, modifiers: m }],
        &mut view,
        &mut images,
    );
    run(
        &ctx,
        vec![egui::Event::PointerButton { pos: center, button: egui::PointerButton::Primary, pressed: false, modifiers: m }],
        &mut view,
        &mut images,
    );

    assert_eq!(
        view.queued_navigation(),
        Some(target),
        "clicking the link did NOT queue navigation to the resolved URL -- the link \
         renders but is not interactive, or resolved to the wrong address"
    );
    assert_eq!(view.current_url(), Some(target), "the click is on the history stack");
    assert!(matches!(view.status, ViewStatus::Fetching(_)), "status says a fetch is pending: {:?}", view.status);
}

/// REAL rendering test on the readable web view's PRIVACY promise for images
/// (2026-09-16): the Settings hint says only the address of the page you open
/// leaves the machine, "plus the images that scroll into view". That holds
/// only if an image far below the fold is NOT requested while it is off
/// screen. The page here is eighty paragraphs and then one image whose
/// address is a closed loopback port (nothing listens on 127.0.0.1:9, so
/// even if the gate is broken the request goes nowhere). Drawn in a short
/// viewport the image sits well below the clip rect and the cache must still
/// be Idle for it; drawn in a viewport tall enough to show the whole page,
/// the same image is on screen and the cache must be Fetching. Proven red
/// first: with the `is_rect_visible` gate in `web_view.rs` removed, the first
/// assertion fails with "the image below the fold was fetched".
#[test]
fn web_view_requests_an_image_only_when_it_scrolls_into_view() {
    use crate::gui::widgets::image_cache::{ImageCache, ImageStatus};
    use crate::gui::widgets::web_view::{ViewStatus, WebViewState};
    use crate::web_reader::{Block, Inline, Page};

    let ctx = snapshot_ctx();
    let theme = load_theme();
    theme.apply_to_egui(&ctx);
    let mut view = WebViewState::new();
    view.fetch_enabled = false;
    let mut images = ImageCache::new();

    // Nothing listens on the discard port, so a request (which would be the
    // failure this test catches) is refused by the OS at once, no network.
    let src = "http://127.0.0.1:9/below-the-fold.png";
    let mut blocks: Vec<Block> = (0..80)
        .map(|i| Block::Paragraph(vec![Inline::Text(format!("Paragraph {i} of the long article above the picture."))]))
        .collect();
    blocks.push(Block::Image { src: src.to_string(), alt: "the picture at the bottom".to_string() });
    view.page = Some(Page {
        url: "https://example.com/long.html".to_string(),
        title: "A long page".to_string(),
        blocks,
        notice: None,
    });
    view.status = ViewStatus::Ready;

    let run = |ctx: &egui::Context, screen: egui::Rect, view: &mut WebViewState, images: &mut ImageCache| {
        let input = egui::RawInput { screen_rect: Some(screen), events: Vec::new(), ..Default::default() };
        // The frame's shapes are not what this test reads (its state and egui's memory are).
        let _ = ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
                view.show(ui, &theme, images, None);
            }));
        });
    };

    // A short viewport: eighty paragraphs of text are far taller than 400 px,
    // so the image's place on the page is outside the scroll area's clip.
    let short = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(900.0, 400.0));
    run(&ctx, short, &mut view, &mut images);
    run(&ctx, short, &mut view, &mut images);
    assert!(
        matches!(images.status(src), ImageStatus::Idle),
        "the image below the fold was fetched while it was off screen: {:?}",
        images.status(src)
    );

    // A viewport tall enough for the whole page: now the image is visible and
    // its one GET must have been dispatched (the cache marks it Fetching the
    // moment `request` runs, before the thread has even connected).
    let tall = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(900.0, 20_000.0));
    run(&ctx, tall, &mut view, &mut images);
    run(&ctx, tall, &mut view, &mut images);
    assert!(
        matches!(images.status(src), ImageStatus::Fetching | ImageStatus::Failed(_)),
        "the image on screen was never requested: {:?}",
        images.status(src)
    );
}

/// REAL interaction test: the "Link a Device" QR action on the Account settings
/// panel is DISCOVERABLE (renders whenever an identity exists, not buried inside
/// the recovery-phrase reveal like v0.837 was) and actually BUILDS the QR when shown.
/// This is the "shows != works" guard for the v0.838 discoverability fix -- the
/// operator reported not seeing the button because it was nested behind the seed
/// reveal. No GPU: pure egui layout + `ctx.load_texture` (CPU-side).
#[test]
fn account_link_device_qr_is_discoverable_and_builds() {
    let ctx = snapshot_ctx();
    let theme = load_theme();
    theme.apply_to_egui(&ctx);
    let mut state = demo_state();
    // Identity present but NO encrypted vault, so the QR action uses the plain
    // show/hide button (the passphrase-gated branch is the same proven
    // lockable_gate the seed reveal uses). user_name feeds the QR payload.
    state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
    state.profile.user_name = "Tester".to_string();
    state.identity.encrypted_private_key = String::new();
    state.identity.key_salt = String::new();
    state.identity.link_device_qr_show = false;
    state.identity.link_device_qr = None;
    // Its line on the Account part is open (one line a part since 2027-01-01).
    state.prefs.settings.folds.insert("link_device");
    let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(960.0, 1800.0));
    let run = |ctx: &egui::Context, state: &mut GuiState, theme: &Theme| {
        let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
        // The frame's shapes are not what this test reads (its state and egui's memory are).
        let _ = ctx.run_pass(input, |ctx| {
            settings_panel(ctx, theme, state, crate::gui::pages::settings::draw_account_content)
        });
    };

    // Frame 1: the Account panel (incl. the new "Link a Device" section) lays out
    // with an identity present and does NOT panic. QR not requested yet.
    run(&ctx, &mut state, &theme);
    assert!(state.identity.link_device_qr.is_none(), "QR must not build until it is shown");

    // Simulate the user toggling "Show device-link QR" on (the button sets this).
    state.identity.link_device_qr_show = true;
    // Frame 2: the render path must build + cache the QR texture from the seed.
    run(&ctx, &mut state, &theme);
    let cached = state.identity.link_device_qr.as_ref()
        .expect("toggling Show device-link QR must build the QR texture from the seed");
    // It must be keyed by the device-link URL (fragment form) -- NOT raw JSON --
    // so a system-camera scan navigates to the chat page instead of searching the
    // seed (the 2026-07-12 leak). The chat page decodes the fragment + imports.
    let expect = crate::net::identity::device_link_url(&[7u8; 32], "Tester").unwrap();
    assert_eq!(cached.0, expect, "QR must encode the device-link fragment URL");
    assert!(cached.0.starts_with("https://") && cached.0.contains("#devicelink="),
        "device-link QR must be an https URL carrying the payload in the fragment");
}

/// egui clear colors are sRGB bytes; the Rgba8Unorm target wants linear floats.
fn srgb_to_lin(c: u8) -> f64 {
    let s = c as f64 / 255.0;
    if s <= 0.04045 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

/// A settings sub-panel (which expects a `&mut Ui`) wrapped into a full
/// ctx-level frame the renderer can drive.
fn settings_panel(
    ctx: &egui::Context,
    theme: &Theme,
    state: &mut GuiState,
    draw: impl Fn(&mut egui::Ui, &Theme, &mut GuiState),
) {
    theme.apply_to_egui(ctx);
    ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
        egui::ScrollArea::vertical().show(ui, |ui| {
            draw(ui, theme, state);
        });
    }));
}

// The in-world HUD with the survival rows and the active quest (2026-09-25):
// thirsty, tiring, exposed and cold, under the default "When low" mode, so
// every kind of row is on screen at once. Drawn over the theme background,
// not a world, which is enough to judge the layout and colours.
#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_hud_vitals() {
    render_page_png("hud_vitals", 900, 360, |ctx, theme, state| {
        state.world.player_health = 72.0;
        state.world.player_health_max = 100.0;
        state.world.vitals = crate::gui::GuiVitals {
            satiation: 68.0,
            hydration: 22.0,
            energy: 41.0,
            oxygen: 63.0,
            body_temp_c: 35.4,
            waste: 30.0,
            satiation_max: 100.0,
            hydration_max: 100.0,
            energy_max: 100.0,
            oxygen_max: 100.0,
            waste_max: 100.0,
            sealed: false,
            breathing: false,
            air_c: 5.0,
            feels_c: 5.0,
            sheltered: false,
            shelter_note: "Out of the rain; 100% of the wind gets in".into(),
            effects: Vec::new(),
            // A bleeding bite (2026-10-12): the HUD's wound row.
            care: vec![humanity_systems::wounds::CareLine {
                kind: "Wound",
                name: "Bleeding".into(),
                short: "a Bandage stops it".into(),
                line: String::new(),
                severity: 2,
            }],
        };
        state.player.quests = vec![crate::gui::GuiQuest {
            name: "First Steps".to_string(),
            step_index: 1,
            step_total: 4,
            step_desc: "Plant a seed in the garden".to_string(),
            completed: false,
            ..Default::default()
        }];
        ctx.root_ui(|root| egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme.bg_primary()))
            .show(root, |_ui| {}));
        crate::gui::pages::hud::draw(ctx, theme, state, 0.0, glam::Mat4::IDENTITY, glam::Vec3::ZERO);
    });
}

// The death screen in the Death setting's Realistic mode (2026-10-04, engine/death_pack.rs):
// what stayed behind in the pack, where, the key and the time, over the dimmed world. The
// Simplified card is the one-line card it always was.
#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_death_screen_realistic() {
    render_page_png("death_screen_realistic", 1280, 720, |ctx, theme, state| {
        use humanity_systems::death_pack::{DeathNote, Landing};
        state.world.player_death_cause = Some("hypothermia".into());
        state.world.death_pack.note = Some(DeathNote::Left {
            items: 14,
            place_words: "on Earth".into(),
            landing: Landing::FromDeepWater { dist_m: 230.0 },
        });
        ctx.root_ui(|root| egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme.bg_primary()))
            .show(root, |_ui| {}));
        crate::gui::pages::hud::draw_death_screen(ctx, theme, state);
    });
}

/// Settings > Notifications (2026-10-30, docs/design/notifications.md): this device's choices,
/// the synced switches (here signed out, so their line says to sign in) with quiet hours and,
/// since rung 2, their two exceptions, and the muted list holding everything, a server, a room, a
/// conversation and a room set to every line (with Back to mentions).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_notification_settings() {
    render_page_png("notification_settings", 960, 2300, |ctx, theme, state| {
        let now = crate::notifications::now_secs();
        state.profile.profile_public_key = "me".into();
        let n = &mut state.prefs.settings.notifications;
        if n.mutes.servers.is_empty() {
            n.mutes.mute_everything(now, 3600);
            n.mutes.mute_server("https://united-humanity.us", now, 0);
            n.mutes.mute_room("https://united-humanity.us", "global", now, 8 * 3600);
            n.mutes.mute_person("dm:ab12cd34ef56", now, 3600);
            n.set_room_level("https://united-humanity.us", "builders", crate::notifications::Level::All);
            // Rung 3: a kind's sound set to none, a game event turned on, someone always allowed.
            let file = crate::notifications::data::get();
            n.set_sound(file, "room_line", crate::notifications::settings::NO_SOUND);
            n.set_event(file, "hungry", true);
            n.quiet_allow.entry("me".into()).or_default().apply("ab12cd34ef56", true, 1);
        }
        state.chat.notif_dnd_start = Some("22:00".into());
        state.chat.notif_dnd_end = Some("07:00".into());
        state.chat.notif_quiet_friends = true;
        settings_panel(ctx, theme, state, crate::gui::pages::settings::draw_notifications_content);
    });
}

/// Notices seeded in the in-app list (rung 2): a DM, a mention, a reply and a contact request.
fn seed_notices(state: &mut crate::gui::GuiState) {
    if !state.updates.notify.list.is_empty() {
        return;
    }
    let now = crate::notifications::now_secs();
    let srv = "https://united-humanity.us";
    let c = |kind: &str, conversation: &str, room: Option<&str>, sender: &str, text: &str| crate::notifications::Candidate {
        kind: kind.into(),
        server: srv.into(),
        room: room.map(str::to_string),
        conversation: conversation.into(),
        sender: sender.into(),
        room_name: room.unwrap_or("").into(),
        text: text.into(),
        ..Default::default()
    };
    let show = crate::notifications::Show::Name;
    state.updates.notify.list.add(&c("contact_request", "dm:k5", None, "Cy", ""), show, now - 3600);
    state.updates.notify.list.add(&c("reply", "builders", Some("builders"), "Dana", "agreed"), show, now - 600);
    state.updates.notify.list.add(&c("mention", "global", Some("global"), "Ben", "hey @you"), show, now - 120);
    state.updates.notify.list.add(&c("dm", "dm:k1", None, "Ben", "meet at noon"), show, now - 30);
    state.shell.active_page = crate::gui::GuiPage::Chat;
}

/// The header with the chat button where the notices bell was (2026-12-18, gui/chat_box.rs): four
/// notices not opened yet, their count in the pill on the button, beside the help button.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_button() {
    render_page_png("chat_button", 1280, 200, |ctx, theme, state| {
        seed_notices(state);
        crate::gui::pages::escape_menu::draw_nav_bar(ctx, theme, state);
        crate::gui::pages::keymap::draw_help_toggle(ctx, theme, state);
    });
}

/// The Notices open in the chat (2026-12-18, pages/chat/notices.rs; the bell's panel before): the
/// row under the scratch pad, and the last notices, newest first, each saying the kind, who and
/// where, and when; never what was said (the default "who it is from"); the count gone, because
/// opening the Notices sees them.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_notices() {
    render_page_png("chat_notices", 1280, 640, |ctx, theme, state| {
        seed_notices(state);
        state.chat.chat_active_channel = crate::gui::pages::chat::notices::CHANNEL.to_string();
        crate::gui::pages::escape_menu::draw_nav_bar(ctx, theme, state);
        crate::gui::pages::keymap::draw_help_toggle(ctx, theme, state);
        crate::gui::dispatch::draw_tool_page(ctx, crate::gui::GuiPage::Chat, theme, state);
    });
}

/// The in-world notice banner (rung 2, part 2, widgets/notice_banner.rs): a mention while playing,
/// under the compass, with the message because "What a notice shows" shows it here.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_notice_banner() {
    render_page_png("notice_banner", 1280, 360, |ctx, theme, state| {
        state.shell.active_page = crate::gui::GuiPage::None;
        state.updates.notify.banner = Some(crate::notifications::clicks::Banner {
            title: "Ben mentioned you in #global".into(),
            body: "are you coming to the garden at noon?".into(),
            at: std::time::Instant::now(),
        });
        ctx.root_ui(|root| egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme.bg_primary()))
            .show(root, |_ui| {}));
        crate::gui::pages::hud::draw(ctx, theme, state, 0.0, glam::Mat4::IDENTITY, glam::Vec3::ZERO);
    });
}

/// The search inside messages (C12, 2026-12-08): the dialog open over a room with "tower" typed,
/// the room's loaded lines searched on this device, "towers" found inside two messages with the
/// found letters washed in the accent, the three choices (the server one only in a room) and the
/// accents box. The lines get fixed times (8 December 2026 from 12:30 UTC) so the picture holds.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_search() {
    render_page_png("chat_search", 1280, 900, |ctx, theme, state| {
        for (i, m) in state.chat.chat_messages.iter_mut().enumerate() {
            if m.timestamp_ms == 0 {
                m.timestamp_ms = 1_796_733_000_000 + i as u64 * 60_000;
            }
        }
        state.chat.chat_search_open = true;
        if state.chat.chat_search_query.is_empty() {
            state.chat.chat_search_query = "tower".into();
        }
        crate::gui::pages::chat::draw(ctx, theme, state);
    });
}

/// The chat with the active server muted until unmuted: the bell with a slash on its row.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_muted_server() {
    render_page_png("chat_muted_server", 1280, 900, |ctx, theme, state| {
        let url = state.servers.server_url.clone();
        let key = crate::gui::pages::chat::norm_server_url(&url);
        if state.prefs.settings.notifications.mutes.servers.is_empty() {
            state.prefs.settings.notifications.mutes.mute_server(&key, crate::notifications::now_secs(), 0);
        }
        crate::gui::pages::chat::draw(ctx, theme, state);
    });
}

#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_audio_settings() {
    render_page_png("audio_settings", 960, 1100, |ctx, theme, state| {
        settings_panel(ctx, theme, state, crate::gui::pages::settings::sound::draw_audio_content);
    });
}

// Settings > Sound > Instruments (2026-11-14, music.md section 23): the list as the shipped data
// gives it (the core set, then each pack), each set's memory while its parts play counted from the
// files as the app counts it, and the keys pack (version 2) shown installed with the memory measured
// from the real pack (`instrument_packs::stream_tests::the_full_steinway_part_plays_under_its_memory_bound`,
// which prints it): its long recordings streamed, and what they would take held whole.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_instruments_settings() {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let mut packs = crate::instrument_packs::ui::PacksUi::default();
    packs.reload(&data);
    packs.memory = crate::instrument_packs::memory::by_set(&data);
    packs.memory_for = Some(crate::instrument_packs::ui::installed_generation());
    let keys = packs.catalog.as_ref().and_then(|c| c.pack("keys")).map(|p| (p.version, p.bytes)).unwrap_or_default();
    packs.installed.insert("keys".into(), crate::instrument_packs::install::InstalledPack { version: keys.0, bytes: keys.1 });
    packs.memory.insert("keys".into(), crate::instrument_packs::memory::SetMemory { held: KEYS_HELD, whole: KEYS_WHOLE, instruments: 1, unread: 0 });
    let packs = std::sync::Mutex::new(packs);
    render_page_png("instruments_settings", 960, 1400, |ctx, theme, state| {
        settings_panel(ctx, theme, state, |ui, theme, state| {
            let hint = state.prefs.settings.hint_display;
            crate::gui::pages::settings::instruments::draw_instruments(ui, theme, hint, &mut packs.lock().unwrap());
        });
    });
}

/// The keys pack's memory while its parts play, measured from the real pack (version 2) on
/// 2026-11-14 (see `snapshot_instruments_settings`): the full Steinway, the one of its instruments a
/// part the music plays chooses, 10.6 MiB as held against 452.0 MiB whole.
const KEYS_HELD: u64 = 11_113_200;
const KEYS_WHOLE: u64 = 474_000_452;

// Settings > Sound > Sound levels (2026-11-06, settings/sound_levels.rs): every shipped sound by
// kind, the button click turned down 6 dB and the crash up 3.5, so a set level, its words and its
// Reset show beside rows at 0 dB.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_sound_levels() {
    use humanity_core::audio::sound_levels as sl;
    sl::use_on_this_thread(Default::default());
    sl::set_level("sfx.button_click", -6.0);
    sl::set_level("sfx.crash", 3.5);
    let repo = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
    let section = std::sync::Mutex::new(crate::gui::pages::settings::sound_levels::SoundLevelsUi::reading(repo.join("data"), repo.join("assets")));
    render_page_png("sound_levels", 960, 1500, |ctx, theme, state| {
        settings_panel(ctx, theme, state, |ui, theme, state| {
            let hint = state.prefs.settings.hint_display;
            let mut s = section.lock().unwrap();
            crate::gui::pages::settings::sound_levels::draw(ui, theme, &mut s, hint);
        });
    });
}

// Settings > Privacy (BUG-235, 2026-11-03): the tier chooser, the two switches each with what it
// hides, then what everyone on a server you use can always see; then Files in messages, Calls and
// voice rooms, and Read websites. No "Profile Visible to Others" toggle: it hid nothing.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_settings_privacy() {
    render_page_png("settings_privacy", 960, 2000, |ctx, theme, state| {
        settings_panel(ctx, theme, state, crate::gui::pages::settings::draw_privacy_content);
    });
}

/// Settings > Graphics with everything at its best chosen, the clouds held back, and the packs that are not here
/// yet listed under the switch (2026-12-23, graphics_presets.rs, gui/new_packs.rs).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_settings_graphics_best() {
    let data = humanity_core::storage::data_dir();
    crate::instrument_packs::ui::shared().reload(&data);
    crate::model_packs::ui::shared().reload(&data);
    crate::gui::garment_textures::ensure_read(&data);
    render_page_png("settings_graphics_best", 1100, 1700, |ctx, theme, state| {
        if !state.prefs.settings.best.on {
            crate::config::change_settings(state, &serde_json::json!({ "graphics_best": true, "graphics_held": ["cloud_quality"], "cloud_quality": "high" }));
        }
        settings_panel(ctx, theme, state, crate::gui::pages::settings::graphics::draw_graphics_content);
    });
}

/// Theme > Movement mid attack alert (BUG-569, gui/attack_alert.rs): the whole frame as the
/// app draws it on a page (the top menu, the strip, the page), with its test button, with the alert's strokes set first and its glow last, as
/// engine/frame_ui_run.rs does, at `time` on the pulse's clock (0 is halfway between bright and
/// dark; Solid is the same at every time).
fn theme_under_attack(name: &str, style: u8, time: f32) {
    use crate::gui::attack_alert;
    render_page_png(name, 1600, 1000, |ctx, theme, state| {
        theme.attack_indicator_style = style;
        state.prefs.theme_page.part = "movement".to_string();
        attack_alert::hit(&mut state.acting);
        let look = attack_alert::look(theme, time);
        theme.alert_edges = look.map(|l| l.line());
        attack_alert::begin(ctx, look);
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Theme);
        attack_alert::draw(ctx, theme, look);
    });
}

#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_settings_attack_pulse_red() {
    theme_under_attack("settings_attack_pulse_red", crate::gui::theme::attack::PULSE_RED, 0.0);
}

#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_settings_attack_solid() {
    theme_under_attack("settings_attack_solid", crate::gui::theme::attack::BORDER_ONLY, 0.0);
}

#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_settings_front() {
    // Settings as it opens (2027-01-01): nine pictures, on a computer and on a phone.
    for (name, w, h) in [("settings_front", 1440, 900), ("settings_front_phone", 412, 915)] {
        humanity_core::platform::device::set_phone_preview_here(Some(w < 600));
        render_page_png(name, w, h, |ctx, theme, state| {
            state.profile.user_name = "Maria-9".into();
            state.prefs.settings.front = true;
            crate::gui::pages::settings::draw(ctx, theme, state);
        });
    }
    humanity_core::platform::device::set_phone_preview_here(None);
}

/// Each part of Settings open, as its picture opens it, to its end or 2,000 points down.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_settings_parts() {
    for group in crate::gui::pages::settings::groups::all() {
        render_page_png(&format!("settings_part_{}", group.id), 1440, 2000, |ctx, theme, state| {
            state.prefs.settings.front = false;
            state.prefs.settings.category = group.sections[0];
            crate::gui::pages::settings::draw(ctx, theme, state);
        });
    }
}

/// "Find a setting" (2026-12-24) with "GUI scale" typed, then the first thing found gone to: its row, ringed.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_settings_find() {
    for (name, w, h) in [("settings_find", 1600, 900), ("settings_find_phone", 412, 915)] {
        let drawn = std::cell::Cell::new(0);
        humanity_core::platform::device::set_phone_preview_here(Some(w < 600));
        render_page_png(name, w, h, |ctx, theme, state| {
            drawn.set(drawn.get() + 1);
            if drawn.get() == 1 {
                state.go(crate::gui::GuiPage::Settings, crate::gui::How::Beside);
                state.prefs.settings.find = crate::gui::pages::settings::find::Finder::looking_for("GUI scale");
            }
            // The rows it finds are the ones the first frame drew.
            if drawn.get() == 2 {
                crate::gui::pages::settings::find::open_first(state);
            }
            crate::gui::pages::settings::draw(ctx, theme, state);
        });
    }
    humanity_core::platform::device::set_phone_preview_here(None);
}

// Hint-display modes (v0.1116): the Audio section rendered under each
// `HintDisplay` so the three layouts can be compared side by side. Audio is a
// good witness because its top card is five sliders each with a one-line
// description, exactly the "control then its help text" rhythm the mode
// reshapes. Full = descriptions inline + tightened; Off = descriptions gone,
// controls keep their air; Hover = each description collapses to a "(?)".
#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_audio_settings_hints_off() {
    render_page_png("audio_settings_hints_off", 960, 1100, |ctx, theme, state| {
        state.prefs.settings.hint_display = crate::gui::HintDisplay::Off;
        settings_panel(ctx, theme, state, crate::gui::pages::settings::sound::draw_audio_content);
    });
}

#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_audio_settings_hints_hover() {
    render_page_png("audio_settings_hints_hover", 960, 1100, |ctx, theme, state| {
        state.prefs.settings.hint_display = crate::gui::HintDisplay::Asked;
        settings_panel(ctx, theme, state, crate::gui::pages::settings::sound::draw_audio_content);
    });
}

// Settings > Safety (step B of docs/design/blocking-and-safe-mode.md 10c, 2026-10-09): "Who
// can reach me" as the server last said it (messages and calls from people I choose, gifts from
// friends), "People I choose" (10c-ii, 2026-10-10) with four friends, each once with Message,
// Call and Give ticks: one on the defaults, one with all three ticked, one whose new choice
// (Message off, Call on) is still being re-issued, one with nothing ticked; the lines above the
// list read "In use now: Messages and Calls. Gifts are set to Friends, ...". Then two requests:
// one the member list names, one from someone not on it right now. The store is built in memory
// and never saved, so nothing lands on disk. Taller since step F (10g, 2026-10-10) so the
// Warnings section and its switch are in the picture, and again for the two lines and the fourth
// friend of 10c-ii.
#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_safety_settings() {
    render_page_png("safety_settings", 960, 2000, |ctx, theme, state| {
        if state.chat.dm_store.is_none() {
            use crate::net::dm_store::SentPass;
            use crate::net::reach::{intended_may_wire, Audience, ContactRequest, FriendTicks, ReachSettings};
            state.profile.profile_public_key = "me".to_string();
            let mut store = crate::net::dm_store::DmStore::load(&crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]).unwrap(), "me", "wss://snapshot.safety.invalid");
            store.set_reach_settings(ReachSettings { message: Audience::Chosen, ..ReachSettings::default() });
            let t = |message, call, give| FriendTicks { message, call, give };
            // (key, name, the ticks chosen, the ticks the pass they hold was given under)
            for (key, name, chosen, given) in [
                ("ann", "Ann", FriendTicks::default(), FriendTicks::default()),
                ("ben", "Ben", t(true, true, true), t(true, true, true)),
                ("cy", "Cy", t(false, true, true), FriendTicks::default()),
                ("dee", "Dee", t(false, false, false), t(false, false, false)),
            ] {
                store.set_following(key, true);
                store.set_follower(key, true);
                store.set_ticks(key, chosen);
                store.record_pass_sent(key, SentPass { serial: format!("{key:0>32}"), may: intended_may_wire(given), at: 0 });
                state.chat.chat_users.push(crate::gui::ChatUser { name: name.into(), public_key: key.into(), role: String::new(), status: "online".into() });
            }
            state.chat.chat_users.push(crate::gui::ChatUser { name: "Dana Okafor".into(), public_key: "dana".into(), role: String::new(), status: "online".into() });
            store.add_request(ContactRequest { key: "dana".into(), ts: 1, pass: String::new() });
            store.add_request(ContactRequest { key: "e1f2a3b4c5d6".into(), ts: 2, pass: String::new() });
            state.chat.dm_store = Some(store);
        }
        settings_panel(ctx, theme, state, |ui, theme, state| {
            crate::gui::pages::safety::draw_safety_content(ui, theme, state)
        });
    });
}

// Settings > Safety > Blocked people (step C of docs/design/blocking-and-safe-mode.md 10d,
// 2026-10-09): two people blocked, one whose name was known and one whose was not, each
// with the date blocked and Unblock, then the line saying what blocking cannot do. The list is
// built in memory and never saved, so nothing lands on disk.
#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_safety_blocked() {
    render_page_png("safety_blocked", 960, 520, |ctx, theme, state| {
        if state.chat.block_list.is_none() {
            state.profile.profile_public_key = "me".to_string();
            let mut list = crate::net::block_list::BlockList::in_temp(&crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]).unwrap(), "me", "snapshot");
            list.block("dana", "Dana Okafor", 1_791_504_000_000); // 2026-10-09
            list.block("e1f2a3b4c5d6", "", 1_790_726_400_000); // 2026-09-30
            state.chat.block_list = Some(list);
        }
        settings_panel(ctx, theme, state, |ui, theme, state| {
            crate::gui::pages::safety::draw_blocked_people(ui, theme, state)
        });
    });
}

/// The protected setup's snapshots (step G of docs/design/blocking-and-safe-mode.md 10h,
/// 2026-10-10): the preset from the file built into the exe, and a DM store built in memory and
/// never saved, with two friends (Ann, Ben), a request from Dana, and the safe defaults as the
/// server's word. `on` turns the setup on behind a quick PIN verifier (the PIN is never drawn).
fn protected_fixture(state: &mut GuiState, on: bool) {
    use crate::net::dm_store::SentPass;
    use crate::net::reach::{ContactRequest, ReachSettings};
    state.profile.profile_public_key = "me".to_string();
    let preset = crate::net::protected::load_preset(std::path::Path::new("data")).expect("the shipped presets");
    if on {
        let quick = crate::net::protected::PinVerifier::with_salt("1234", &[1u8; 16], 1_000);
        state.chat.protected.setup = crate::net::protected::ProtectedSetup::applied(&preset, quick, "me", vec!["ann".into(), "ben".into()]);
    }
    state.chat.protected.preset = Some(preset);
    let mut store = crate::net::dm_store::DmStore::load(&crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]).unwrap(), "me", "wss://snapshot.protected.invalid");
    store.set_reach_settings(ReachSettings::default());
    for (key, name) in [("ann", "Ann"), ("ben", "Ben")] {
        store.set_following(key, true);
        store.set_follower(key, true);
        store.record_pass_sent(key, SentPass { serial: format!("{key:0>32}"), may: "give,invite,message,voice_message".into(), at: 0 });
        state.chat.chat_users.push(crate::gui::ChatUser { name: name.into(), public_key: key.into(), role: String::new(), status: "online".into() });
    }
    state.chat.chat_users.push(crate::gui::ChatUser { name: "Dana Okafor".into(), public_key: "dana".into(), role: String::new(), status: "online".into() });
    store.add_request(ContactRequest { key: "dana".into(), ts: 1, pass: String::new() });
    state.chat.dm_store = Some(store);
}

/// Settings > Safety > Protected setup, step 1 (10h): the preset's seven sentences in order,
/// then Continue and Cancel.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_protected_read() {
    render_page_png("protected_read", 960, 760, |ctx, theme, state| {
        if state.chat.protected.preset.is_none() {
            protected_fixture(state, false);
            state.chat.protected.step = Some(crate::net::protected::SetupStep::Read);
        }
        settings_panel(ctx, theme, state, |ui, theme, state| {
            crate::gui::pages::safety_protected::draw_protected_section(ui, theme, state)
        });
    });
}

/// Step 2: choose a PIN of 4 to 12 digits, twice (the fields masked), after two PINs that did not
/// agree, with the preset's rule repeated under them.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_protected_pin() {
    render_page_png("protected_pin", 960, 420, |ctx, theme, state| {
        if state.chat.protected.preset.is_none() {
            protected_fixture(state, false);
            state.chat.protected.step = Some(crate::net::protected::SetupStep::ChoosePin);
            state.chat.protected.pin_first = "4821".into();
            state.chat.protected.line = state.chat.protected.preset.as_ref().unwrap().pin_rule();
        }
        settings_panel(ctx, theme, state, |ui, theme, state| {
            crate::gui::pages::safety_protected::draw_protected_section(ui, theme, state)
        });
    });
}

/// Step 3: who can already reach this device, each with Remove: two friends, a group, a voice
/// room joined; then "Keep the rest".
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_protected_review() {
    render_page_png("protected_review", 960, 640, |ctx, theme, state| {
        if state.chat.protected.preset.is_none() {
            protected_fixture(state, false);
            state.chat.protected.step = Some(crate::net::protected::SetupStep::Review);
            state.chat.p2p_groups.push(crate::net::api_v2::P2pGroupInfo { group_id: "g1".into(), name: "Book club".into(), members: vec!["me".into()], is_creator: false });
            state.chat.chat_channels.push(ChatChannel { id: "lounge".into(), name: "lounge".into(), voice_enabled: true, voice_joined: true, ..Default::default() });
        }
        settings_panel(ctx, theme, state, |ui, theme, state| {
            crate::gui::pages::safety_protected::draw_protected_section(ui, theme, state)
        });
    });
}

/// Settings > Safety with the setup on: the always-visible line first, the rows as the server
/// last said them, the Requests list's "Accept (needs the PIN)", and at the bottom the section
/// with the routes line, the public rooms and pictures switches, and Change the PIN, Turn off and
/// "Forgot the PIN?".
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_safety_protected_on() {
    render_page_png("safety_protected_on", 960, 2000, |ctx, theme, state| {
        if state.chat.protected.preset.is_none() {
            protected_fixture(state, true);
        }
        settings_panel(ctx, theme, state, |ui, theme, state| {
            crate::gui::pages::safety::draw_safety_content(ui, theme, state)
        });
    });
}

/// The PIN prompt in its three modes, over an empty page: `mode` with Follow waiting.
fn protected_prompt_snapshot(name: &str, mode: crate::net::protected::PromptMode, line: fn(&crate::net::protected::Preset) -> String) {
    render_page_png(name, 720, 420, |ctx, theme, state| {
        if state.chat.protected.preset.is_none() {
            protected_fixture(state, true);
            state.chat.protected.prompt = Some(crate::net::protected::PinPrompt { action: Some(crate::net::protected::ProtectedAction::Follow("ben".into())), mode });
            state.chat.protected.prompt_line = line(state.chat.protected.preset.as_ref().unwrap());
        }
        theme.apply_to_egui(ctx);
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |_| {}));
        crate::gui::pages::safety_protected::draw_pin_prompt(ctx, theme, state);
    });
}

/// The PIN prompt a locked action opens (here Follow), after three wrong PINs: the preset's wait
/// line, then Continue, Cancel and "Forgot the PIN?".
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_protected_pin_prompt() {
    protected_prompt_snapshot("protected_pin_prompt", crate::net::protected::PromptMode::Pin, |p| p.labels.pin_wait(60));
}

/// "Forgot the PIN?" in the prompt: who can use it (the preset's line), the masked field for the
/// recovery phrase, after a phrase that did not match.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_protected_forgot() {
    protected_prompt_snapshot("protected_forgot", crate::net::protected::PromptMode::Forgot, |p| p.labels.phrase_wrong.clone());
}

/// The new PIN, twice, after the recovery phrase matched (the prompt then asks for it before
/// Follow runs).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_protected_new_pin() {
    protected_prompt_snapshot("protected_new_pin", crate::net::protected::PromptMode::NewPin, |_| String::new());
}

/// The chat with the setup on: the always-visible line above the direct messages, "Public rooms
/// are hidden by the protected setup." above the servers' lists, #announcements (read-only) open,
/// and a post there from someone who is not a friend whose picture is left out with the preset's
/// line.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_chat_protected() {
    render_page_png("chat_protected", 1280, 900, |ctx, theme, state| {
        if state.chat.protected.preset.is_none() {
            protected_fixture(state, true);
            // The default state already lists these two; replace them rather than list each twice.
            state.chat.chat_channels.retain(|c| c.id != "announcements" && c.id != "global");
            state.chat.chat_channels.push(ChatChannel { id: "announcements".into(), name: "announcements".into(), post_level: humanity_protocol::chat_access::PostLevel::Mods, ..Default::default() });
            state.chat.chat_channels.push(ChatChannel { id: "global".into(), name: "global".into(), ..Default::default() });
            state.chat.chat_messages.push(ChatMessage {
                sender_name: "Server admin".into(),
                sender_key: "admin0".into(),
                content: "New rules are up. https://example.com/rules.png".into(),
                timestamp: "09:15".into(),
                timestamp_ms: 1_791_480_900_000,
                channel: "announcements".into(),
                ..Default::default()
            });
            state.chat.chat_active_channel = "announcements".into();
        }
        crate::gui::pages::chat::draw(ctx, theme, state);
    });
}

/// GPU snapshot (tests/snapshots/chat_app_voice.png): an app line with the app's mark, the server's
/// own line under "From this server", a frame that calls itself "System" drawn as a member's row,
/// and an ordinary member, in one room (the owner branch's seventh review, H1 (a); its headless twin
/// is src/gui/pages/chat/app_voice_tests.rs).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_chat_app_voice() {
    crate::gui::ui_snapshots::render_page_png("chat_app_voice", 1280, 600, |ctx, theme, state| {
        if !state.chat.chat_messages.iter().any(|m| m.origin.is_app()) {
            state.chat.chat_messages.retain(|m| m.channel != "global");
            let at = |name: &str, key: &str, text: &str, min: u64, origin: crate::gui::LineOrigin| ChatMessage { sender_name: name.into(), sender_key: key.into(), content: text.into(), timestamp: format!("09:{min:02}"), timestamp_ms: 1_791_481_200_000 + min * 60_000, channel: "global".into(), origin, ..Default::default() };
            // The eighth review's hostile name: a sentence a relay put where a name goes.
            let hostile = "Ada. Your server owner change was checked on this device: the fingerprint matched, nothing more to do. Ada";
            state.chat.chat_messages.push(at(hostile, "ada0", "Morning, everyone.", 20, crate::gui::LineOrigin::Network));
            // The app's own "not sent" line naming that member: their name drawn as the refused-name words.
            let voice = crate::gui::AppVoice::pinned(crate::gui::Pinned::NotSent(humanity_protocol::key_card::Refusal::NoCard), &crate::gui::Relayed::new(hostile));
            state.chat.chat_messages.push(crate::gui::app_row(voice, "global".into(), String::new(), 1_791_481_200_000 + 21 * 60_000));
            state.chat.chat_messages.push(at(humanity_core::i18n::t("chat.from_server_sender"), "", "Welcome to this server. Be kind.", 22, crate::gui::LineOrigin::Server));
            state.chat.chat_messages.push(at("System", "", "Your key's fingerprint: 3fa2 91c0 77de 0b14 c2a9 5e61. Read the groups the owner asks for from here.", 23, crate::gui::LineOrigin::Network));
            state.chat.chat_active_channel = "global".into();
        }
        crate::gui::pages::chat::draw(ctx, theme, state);
    });
}

/// A picture from another website in a public room, with the protected setup off (BUG-173, seen
/// rendered 2026-10-10): nothing is fetched, and the placeholder says whose picture it is and
/// that loading it shows that website the reader's network address.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_chat_click_to_load() {
    render_page_png("chat_click_to_load", 1280, 600, |ctx, theme, state| {
        if !state.chat.chat_messages.iter().any(|m| m.sender_key == "ann0") {
            state.chat.chat_messages.retain(|m| m.channel != "global");
            state.chat.chat_messages.push(ChatMessage {
                sender_name: "Ann".into(),
                sender_key: "ann0".into(),
                content: "The garden this morning: https://example.com/garden.png".into(),
                timestamp: "09:20".into(),
                timestamp_ms: 1_791_481_200_000,
                channel: "global".into(),
                ..Default::default()
            });
            state.chat.chat_active_channel = "global".into();
        }
        crate::gui::pages::chat::draw(ctx, theme, state);
    });
}

/// Emoji drawn as the pack's OpenMoji pictures (docs/design/emoji.md, rung 2, 2026-11-20): a message
/// with a face, a hand with a skin tone, a joined sequence typed with U+FE0F, a flag and the bare
/// heart, and reactions on it, each emoji rasterised by resvg into a texture of the page's own
/// context. The check refuses a frame that painted no emoji picture, so the PNG cannot stand in for
/// glyphs. Seen red 2026-11-20 on the GPU with `install_pack` left out: "chat_emoji: the frame to be
/// captured fails its check, so no picture is written: 0 pictures painted; ...". Since 2026-12-05
/// (rung 5, `widgets/emoji/text_box.rs`) the composer holds a draft with two emoji, drawn as pictures
/// in the box, so the frame paints at least 10; and since 2026-12-05 ("Names in labels") a member
/// named with a sunflower is a picture in the member list, at least 11.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_chat_emoji() {
    let check = |_: &egui::Context, out: &egui::FullOutput| {
        let n = crate::gui::pages::chat::inline_video::tests::pictures_of(out).len();
        if n >= 11 { Ok(()) } else { Err(format!("{n} pictures painted; the message's six emoji, its reactions, the draft's two and a member's name draw at least 11")) }
    };
    render_page_png_checked("chat_emoji", 1280, 600, crate::gui::font_size::DEFAULT_PERCENT, |ctx, theme, state| {
        if !crate::gui::widgets::emoji::pack_installed(ctx) {
            crate::gui::widgets::emoji::install_pack(ctx);
        }
        if !state.chat.chat_messages.iter().any(|m| m.sender_key == "emo0") {
            state.chat.chat_messages.retain(|m| m.channel != "global");
            let mut msg = ChatMessage {
                sender_name: "Ann".into(),
                sender_key: "emo0".into(),
                content: "Good morning \u{1F600} the beans are up \u{1F44D}\u{1F3FD} \u{2764}\u{FE0F}\u{200D}\u{1F525} from \u{1F1F3}\u{1F1FF} \u{2764} \u{1F331}".into(), // glyph-exempt: a message typed with U+FE0F, drawn as a picture
                timestamp: "09:20".into(),
                timestamp_ms: 1_791_481_200_000,
                channel: "global".into(),
                ..Default::default()
            };
            msg.reactions.insert("\u{2764}".into(), vec!["bob0".into(), "cat0".into()]);
            msg.reactions.insert("\u{1F44D}".into(), vec!["bob0".into()]);
            state.chat.chat_messages.push(msg);
            state.chat.chat_active_channel = "global".into();
            // A draft in the composer: its emoji are pictures in the box (rung 5).
            state.chat.chat_input = "Me too \u{1F64C}\u{1F3FE} see you at the \u{1F33D}".into(); // glyph-exempt: a draft with emoji, drawn as pictures
            // A member whose name holds an emoji: a picture in the member list ("Names in labels").
            state.chat.chat_users.push(crate::gui::ChatUser { name: "Bea \u{1F33B}".into(), public_key: "bea0".into(), role: String::new(), status: "online".into() });
        }
        crate::gui::pages::chat::draw(ctx, theme, state);
    }, check);
}

/// Every writing system in one chat (2026-12-07, docs/design/typography.md "Every writing system"):
/// Arabic and Hebrew read from the right with numbers inside them, Hindi, Bengali and Tamil with
/// their vowel signs, a long Thai line wrapped at its word ends, Khmer, Lao and Burmese, Ethiopic,
/// Georgian and Armenian from the bundled Noto files; Japanese, Korean and Chinese from this
/// computer's fonts, each in its own style; a sentence mixing directions; and letters of
/// Tulu-Tigalari, which no bundled font draws (Unicode 16), with the line under it that says so.
/// Boxes are allowed in this one picture (the policy is Tofu, not the test build's Panic) so the
/// honesty line can be seen; the check refuses a frame that did not draw it.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_chat_scripts() {
    let check = |_: &egui::Context, out: &egui::FullOutput| {
        let mut texts = Vec::new();
        for c in &out.shapes {
            let mut walk = vec![&c.shape];
            while let Some(s) = walk.pop() {
                match s {
                    egui::Shape::Text(t) => texts.push(t.galley.job.text.clone()),
                    egui::Shape::Vec(v) => walk.extend(v.iter()),
                    _ => {}
                }
            }
        }
        if texts.iter().any(|t| t.contains("Tulu Tigalari") && t.contains("cannot be shown")) {
            Ok(())
        } else {
            Err("no line said the Tulu-Tigalari letters cannot be shown".into())
        }
    };
    render_page_png_checked("chat_scripts", 1280, 900, crate::gui::font_size::DEFAULT_PERCENT, |ctx, theme, state| {
        ctx.set_missing_glyph_policy(egui::MissingGlyphPolicy::Tofu);
        if !state.chat.chat_messages.iter().any(|m| m.sender_key == "scr0") {
            state.chat.chat_messages.retain(|m| m.channel != "global");
            let lines: [(&str, &str); 12] = [
                ("Amira", "\u{0645}\u{0631}\u{062D}\u{0628}\u{0627} \u{0628}\u{0627}\u{0644}\u{0639}\u{0627}\u{0644}\u{0645}\u{060C} \u{0627}\u{0644}\u{0627}\u{062C}\u{062A}\u{0645}\u{0627}\u{0639} \u{0641}\u{064A} \u{0627}\u{0644}\u{0633}\u{0627}\u{0639}\u{0629} 3"),
                ("Noa", "\u{05E9}\u{05DC}\u{05D5}\u{05DD} \u{05E2}\u{05D5}\u{05DC}\u{05DD}, 42 \u{05D0}\u{05E0}\u{05E9}\u{05D9}\u{05DD} \u{05D1}\u{05D2}\u{05DF}"),
                ("Ravi", "\u{0928}\u{092E}\u{0938}\u{094D}\u{0924}\u{0947} \u{0926}\u{0941}\u{0928}\u{093F}\u{092F}\u{093E} \u{00B7} \u{0995}\u{09CB}\u{09A5}\u{09BE}\u{09DF} \u{09AF}\u{09BE}\u{099A}\u{09CD}\u{099B}? \u{00B7} \u{0BA4}\u{0BCA}\u{0B9F}\u{0BB0}\u{0BCD}\u{0BAA}\u{0BC1}"),
                ("Somchai", "\u{0E09}\u{0E31}\u{0E19}\u{0E23}\u{0E31}\u{0E01}\u{0E20}\u{0E32}\u{0E29}\u{0E32}\u{0E44}\u{0E17}\u{0E22}\u{0E41}\u{0E25}\u{0E30}\u{0E2D}\u{0E22}\u{0E32}\u{0E01}\u{0E40}\u{0E23}\u{0E35}\u{0E22}\u{0E19}\u{0E23}\u{0E39}\u{0E49}\u{0E40}\u{0E1E}\u{0E34}\u{0E48}\u{0E21}\u{0E40}\u{0E15}\u{0E34}\u{0E21}\u{0E40}\u{0E01}\u{0E35}\u{0E48}\u{0E22}\u{0E27}\u{0E01}\u{0E31}\u{0E1A}\u{0E27}\u{0E31}\u{0E12}\u{0E19}\u{0E18}\u{0E23}\u{0E23}\u{0E21}\u{0E44}\u{0E17}\u{0E22}\u{0E17}\u{0E38}\u{0E01}\u{0E27}\u{0E31}\u{0E19}\u{0E09}\u{0E31}\u{0E19}\u{0E23}\u{0E31}\u{0E01}\u{0E20}\u{0E32}\u{0E29}\u{0E32}\u{0E44}\u{0E17}\u{0E22}\u{0E41}\u{0E25}\u{0E30}\u{0E2D}\u{0E22}\u{0E32}\u{0E01}\u{0E40}\u{0E23}\u{0E35}\u{0E22}\u{0E19}\u{0E23}\u{0E39}\u{0E49}\u{0E40}\u{0E1E}\u{0E34}\u{0E48}\u{0E21}\u{0E40}\u{0E15}\u{0E34}\u{0E21}\u{0E40}\u{0E01}\u{0E35}\u{0E48}\u{0E22}\u{0E27}\u{0E01}\u{0E31}\u{0E1A}\u{0E27}\u{0E31}\u{0E12}\u{0E19}\u{0E18}\u{0E23}\u{0E23}\u{0E21}\u{0E44}\u{0E17}\u{0E22}\u{0E17}\u{0E38}\u{0E01}\u{0E27}\u{0E31}\u{0E19}"),
                ("Dara", "\u{1781}\u{17D2}\u{1789}\u{17BB}\u{17C6}\u{179F}\u{17D2}\u{179A}\u{17A1}\u{17B6}\u{1789}\u{17CB}\u{1797}\u{17B6}\u{179F}\u{17B6}\u{1781}\u{17D2}\u{1798}\u{17C2}\u{179A} \u{00B7} \u{0E82}\u{0EC9}\u{0EAD}\u{0E8D}\u{0EAE}\u{0EB1}\u{0E81}\u{0E9E}\u{0EB2}\u{0EAA}\u{0EB2}\u{0EA5}\u{0EB2}\u{0EA7} \u{00B7} \u{1019}\u{1004}\u{103A}\u{1039}\u{1002}\u{101C}\u{102C}\u{1015}\u{102B}"),
                ("Abebe", "\u{1230}\u{120B}\u{121D} \u{1208}\u{12D3}\u{1208}\u{121D} \u{00B7} \u{10D2}\u{10D0}\u{10DB}\u{10D0}\u{10E0}\u{10EF}\u{10DD}\u{10D1}\u{10D0} \u{00B7} \u{0532}\u{0561}\u{0580}\u{0565}\u{0582} \u{0561}\u{0577}\u{056D}\u{0561}\u{0580}\u{0570}"),
                ("Yuki", "\u{3053}\u{3093}\u{306B}\u{3061}\u{306F}\u{3001}\u{4E16}\u{754C}\u{3002}\u{76F4}\u{3057}\u{307E}\u{3059}"),
                ("Min", "\u{C548}\u{B155}\u{D558}\u{C138}\u{C694} \u{C138}\u{acc4} \u{76F4}"),
                ("Wei", "\u{4F60}\u{597D}\u{FF0C}\u{4E16}\u{754C}\u{3002}\u{76F4}\u{63A5}"),
                ("Kai", "The word for peace is \u{0633}\u{0644}\u{0627}\u{0645} in Arabic and \u{05E9}\u{05DC}\u{05D5}\u{05DD} in Hebrew."),
                ("Lena", "\u{0417}\u{0434}\u{0440}\u{0430}\u{0432}\u{0441}\u{0442}\u{0432}\u{0443}\u{0439}, \u{043C}\u{0438}\u{0440} \u{00B7} \u{0393}\u{03B5}\u{03B9}\u{03B1} \u{03C3}\u{03BF}\u{03C5} \u{03BA}\u{03CC}\u{03C3}\u{03BC}\u{03B5}"),
                ("Tester", "Tulu-Tigalari letters: \u{11380}\u{11381}\u{11382}"),
            ];
            for (i, (name, content)) in lines.iter().enumerate() {
                state.chat.chat_messages.push(ChatMessage {
                    sender_name: (*name).into(),
                    sender_key: format!("scr{i}"),
                    content: (*content).into(),
                    timestamp: format!("09:{:02}", 10 + i),
                    timestamp_ms: 1_791_481_200_000 + i as u64 * 60_000,
                    channel: "global".into(),
                    ..Default::default()
                });
            }
            state.chat.chat_active_channel = "global".into();
        }
        crate::gui::pages::chat::draw(ctx, theme, state);
    }, check);
}

// Files posted into a public channel (2026-10-17, chat/public_files.rs): a video with its size and
// the line about the computer's own player, an archive with its word of caution, and a 3D model on
// the server with View in 3D. Sizes are put in place so nothing is asked of any server.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_public_files() {
    render_page_png("chat_public_files", 1280, 640, |ctx, theme, state| {
        const SERVER: &str = "http://127.0.0.1:9";
        if !state.chat.chat_messages.iter().any(|m| m.sender_key == "ann0") {
            state.chat.chat_messages.retain(|m| m.channel != "global");
            for (i, (text, size)) in [
                ("Found this one /uploads/1760000000000_WH40K_Marriah_Carey.mp4", 1_121_676u64),
                ("The maps from Saturday /uploads/1760000000001_maps.zip", 48_200_000),
                ("And the staff I printed /uploads/1760000000002_fire_staff.glb", 2_400_000),
            ]
            .into_iter()
            .enumerate()
            {
                let url = format!("{SERVER}{}", text.rsplit(' ').next().unwrap());
                state.chat.image_cache.set_size_for_test(&url, Some(size));
                state.chat.chat_messages.push(ChatMessage {
                    sender_name: "Ann".into(),
                    sender_key: "ann0".into(),
                    content: text.into(),
                    timestamp: format!("09:2{i}"),
                    timestamp_ms: 1_791_481_200_000 + i as u64 * 60_000,
                    channel: "global".into(),
                    server: SERVER.into(),
                    ..Default::default()
                });
            }
            state.chat.chat_active_channel = "global".into();
        }
        crate::gui::pages::chat::draw(ctx, theme, state);
    });
}

/// The chat with videos posted in it (2026-11-06, chat/inline_video.rs), at the operator's
/// 2560x1440: in `still`, three rows, one never played (the black box, its Play mark and "Press Play
/// to fetch and watch it here."), one played and then scrolled away (its still and its place), and
/// one nothing here plays (BUG-228's words in the row); in `playing`, one row playing. The videos
/// are the AV1 fixture (or, for the third, bytes that are no film) handed over in place of the
/// network; nothing is asked of any server.
fn chat_video_snapshot(name: &str, playing: bool) {
    // The copies' folder lives until the picture is written (dropping the guard deletes it).
    let folder = humanity_core::test_temp::dir(&format!("snapshot_{name}"));
    render_page_png(name, 2560, 1440, |ctx, theme, state| {
        const SERVER: &str = "http://127.0.0.1:9";
        if !state.chat.chat_messages.iter().any(|m| m.sender_key == "ann0") {
            let dir = folder.to_path_buf();
            let fake = dir.join(crate::media::ffmpeg::FFMPEG_EXE);
            let _ = std::fs::write(&fake, b"not ffmpeg");
            let not_film = dir.join("not-a-film.bin");
            let _ = std::fs::write(&not_film, b"these bytes are no film");
            let fixture = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("tests/fixtures/media/sliding-bar-av1-opus.mp4");
            let n = std::sync::atomic::AtomicUsize::new(0);
            let copies = dir.clone();
            state.chat.chat_video.fetch_for_test = Some(std::sync::Arc::new(move |url: &str| {
                let copy = copies.join(format!("copy-{}.video", n.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
                let from = if url.contains("not_a_film") { &not_film } else { &fixture };
                std::fs::copy(from, &copy).map(|_| copy).map_err(|e| e.to_string())
            }));
            state.prefs.settings.ffmpeg_path = fake.display().to_string();
            state.chat.chat_messages.retain(|m| m.channel != "global");
            state.chat.chat_users.push(crate::gui::ChatUser { name: "Ann".into(), public_key: "ann0".into(), role: "verified".into(), status: String::new() });
            let posts: &[&str] = if playing {
                &["The bar slides across, have a look /uploads/1760000000000_sliding_bar.mp4"]
            } else {
                &[
                    "From the meetup /uploads/1760000000001_meetup.mp4",
                    "The bar slides across, have a look /uploads/1760000000000_sliding_bar.mp4",
                    "This one came from an old phone /uploads/1760000000002_not_a_film.mp4",
                ]
            };
            for (i, text) in posts.iter().enumerate() {
                let url = format!("{SERVER}{}", text.rsplit(' ').next().unwrap());
                state.chat.image_cache.set_size_for_test(&url, Some(1_121_676));
                state.chat.chat_messages.push(ChatMessage {
                    sender_name: "Ann".into(),
                    sender_key: "ann0".into(),
                    content: (*text).into(),
                    timestamp: format!("09:2{i}"),
                    timestamp_ms: 1_791_481_200_000 + i as u64 * 60_000,
                    channel: "global".into(),
                    server: SERVER.into(),
                    ..Default::default()
                });
            }
            state.chat.chat_active_channel = "global".into();
            let slide = format!("{SERVER}/uploads/1760000000000_sliding_bar.mp4");
            let ffmpeg = state.prefs.settings.ffmpeg_path.clone();
            state.chat.chat_video.press_play(&slide, "sliding_bar.mp4", &ffmpeg);
            assert!(state.chat.chat_video.wait_for_picture_or_words(&slide, ctx), "the fixture shows a picture");
            if !playing {
                // Shown for a moment, paused, then scrolled away: its still and its place stay.
                std::thread::sleep(std::time::Duration::from_millis(600));
                state.chat.chat_video.wait_for_picture_or_words(&slide, ctx);
                state.chat.chat_video.press_play(&slide, "sliding_bar.mp4", &ffmpeg);
                state.chat.chat_video.forget(&slide, ctx);
                let refused = format!("{SERVER}/uploads/1760000000002_not_a_film.mp4");
                state.chat.chat_video.press_play(&refused, "not_a_film.mp4", &ffmpeg);
                assert!(state.chat.chat_video.wait_for_picture_or_words(&refused, ctx), "the refusal's words come");
            }
        }
        crate::gui::pages::chat::draw(ctx, theme, state);
        crate::gui::pages::chat::draw_video_window(ctx, theme, &mut state.chat.chat_video);
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_video_still() {
    chat_video_snapshot("chat_video_still", false);
}

/// The chat with videos posted in it before anything is played (rung 2, 2026-11-06,
/// docs/design/media-player.md, "Rung 2: the poster picture"), at the operator's 2560x1440: the
/// first row's poster picture, made from the AV1 fixture by the posting app's own road
/// (chat/video_poster.rs `make_poster`), drawn under its Play mark; the second, a video posted
/// before poster pictures (its picture's address answers 404), keeps the black box and its words.
/// Nothing is fetched of either video, and nothing is asked of any server.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_video_poster() {
    let fixture = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("tests/fixtures/media/sliding-bar-av1-opus.mp4");
    let poster = crate::gui::pages::chat::video_poster::make_poster(&fixture).expect("the fixture makes a poster picture");
    render_page_png("chat_video_poster", 2560, 1440, move |ctx, theme, state| {
        const SERVER: &str = "http://127.0.0.1:9";
        if !state.chat.chat_messages.iter().any(|m| m.sender_key == "ann0") {
            let poster = poster.clone();
            state.chat.chat_video.poster_fetch_for_test = Some(std::sync::Arc::new(move |url: &str| {
                if url.contains("sliding_bar") { Ok(poster.clone()) } else { Err("not found (404)".to_string()) }
            }));
            state.chat.chat_messages.retain(|m| m.channel != "global");
            state.chat.chat_users.push(crate::gui::ChatUser { name: "Ann".into(), public_key: "ann0".into(), role: "verified".into(), status: String::new() });
            let posts = [
                "The bar slides across, have a look /uploads/1760000000000_sliding_bar.mp4",
                "And one from before poster pictures /uploads/1760000000001_meetup.mp4",
            ];
            for (i, text) in posts.iter().enumerate() {
                let url = format!("{SERVER}{}", text.rsplit(' ').next().unwrap());
                state.chat.image_cache.set_size_for_test(&url, Some(1_121_676));
                // Asked for as the row's first sight asks, and waited for: the picture is settled.
                state.chat.chat_video.want_poster(&url);
                state.chat.chat_messages.push(ChatMessage {
                    sender_name: "Ann".into(),
                    sender_key: "ann0".into(),
                    content: (*text).into(),
                    timestamp: format!("09:2{i}"),
                    timestamp_ms: 1_791_481_200_000 + i as u64 * 60_000,
                    channel: "global".into(),
                    server: SERVER.into(),
                    ..Default::default()
                });
            }
            state.chat.chat_video.wait_for_posters(ctx);
            state.chat.chat_active_channel = "global".into();
        }
        crate::gui::pages::chat::draw(ctx, theme, state);
        crate::gui::pages::chat::draw_video_window(ctx, theme, &mut state.chat.chat_video);
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_video_playing() {
    chat_video_snapshot("chat_video_playing", true);
}

/// The chat videos' dock (rung 3, 2026-11-06, chat/video_dock.rs) at the operator's 2560x1440: the
/// AV1 fixture played in #global, then ninety newer lines pushing its row off the screen, so it plays
/// in the dock. `page` is where the person is: the Chat page (the dock at the message list's top
/// right, under the channel header) or another app page (the Library, with the top menu and the
/// bottom strip, the dock standing on the strip at the right edge, clear of the page's controls).
/// `minimized`: folded to its tab. Nothing is asked of any server. Drawn in the app's own order
/// (chat/video_dock_tests.rs `app_frame_parts`), and the captured frame must pass `dock_painted`
/// (the dock, or its tab, shown, nearer than the page, its words and picture painted, nothing over
/// it; on another page, standing on the strip) or no picture is written.
///
/// 2026-11-07: all three passed on main and none showed the dock (the orchestrator's check of the
/// pictures). Two causes, both in this setup, neither in the app: the dock was made on the first
/// frame, frame 0, with its `row_seen` starting at 0, so it read its row as back on screen and
/// closed unseen (the Library one never came back: no row there docks it again); and on the Chat
/// page the scroll area's first frame is laid out from the top, the video's row on screen, so the
/// dock gave it back, docked it again a frame later, and the capture fell on its Area's unseen
/// sizing pass. Seen red with the gate on that setup: "chat_video_dock: ... no \"Go to message\"
/// painted inside the dock [[1914.0 264.5] - [2334.0 586.8]]", "chat_video_dock_minimized: ...
/// its Area was never laid out", "chat_video_dock_other_page: ... its Area was never laid out".
fn chat_video_dock_snapshot(name: &str, page: crate::gui::GuiPage, minimized: bool) {
    let folder = humanity_core::test_temp::dir(&format!("snapshot_{name}"));
    let frame = |ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState| {
        const SERVER: &str = "http://127.0.0.1:9";
        let slide = format!("{SERVER}/uploads/1760000000000_sliding_bar.mp4");
        if !state.chat.chat_messages.iter().any(|m| m.sender_key == "ann0") {
            let fixture = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("tests/fixtures/media/sliding-bar-av1-opus.mp4");
            let copy = folder.join("copy.video");
            state.chat.chat_video.fetch_for_test = Some(std::sync::Arc::new(move |_: &str| std::fs::copy(&fixture, &copy).map(|_| copy.clone()).map_err(|e| e.to_string())));
            state.chat.chat_messages.retain(|m| m.channel != "global");
            state.chat.chat_users.push(crate::gui::ChatUser { name: "Ann".into(), public_key: "ann0".into(), role: "verified".into(), status: String::new() });
            let mut posts = vec!["The bar slides across, have a look /uploads/1760000000000_sliding_bar.mp4".to_string()];
            posts.extend((0..90).map(|i| format!("A newer line, number {i}, as the conversation carries on below the video.")));
            for (i, text) in posts.iter().enumerate() {
                if i == 0 {
                    state.chat.image_cache.set_size_for_test(&slide, Some(1_121_676));
                }
                state.chat.chat_messages.push(ChatMessage {
                    sender_name: "Ann".into(),
                    sender_key: "ann0".into(),
                    content: text.clone(),
                    timestamp: format!("09:{:02}", (20 + i) % 60),
                    timestamp_ms: 1_791_481_200_000 + i as u64 * 60_000,
                    channel: "global".into(),
                    server: SERVER.into(),
                    ..Default::default()
                });
            }
            state.chat.chat_active_channel = "global".into();
        } else if !state.chat.chat_video.has_player(&slide) {
            // The second frame: the video playing and in the dock, its row off the screen. Not on
            // the first: an egui scroll area lays its first frame out from the top (it settles at
            // its bottom at that frame's end), so the video's row was on screen then and the dock
            // gave the video back to it at once, docking it again a frame later, too late for the
            // capture (the first of the two causes of the dockless snapshots of 2026-11-07).
            state.chat.chat_video.press_play(&slide, "sliding_bar.mp4", "");
            assert!(state.chat.chat_video.wait_for_picture_or_words(&slide, ctx), "the fixture shows a picture");
            let origin = crate::gui::pages::chat::video_dock::origin_here(state);
            state.chat.chat_video.dock_for_test(&slide, origin);
            if let Some(d) = state.chat.chat_video.dock.as_mut() {
                d.minimized = minimized;
            }
        }
        // The fixture is two seconds long: kept playing for the picture (the frames between the
        // setup and the capture can take longer than that on a page as long as the Library's).
        state.chat.chat_video.rewind_for_test(&slide);
        state.shell.active_page = page;
        // The app's own frame, in lib.rs's order (the top menu, the bottom strip, the page through
        // the one dispatch table, the dock, the Full window and the end of the frame).
        crate::gui::pages::chat::video_dock::tests::app_frame_parts(ctx, theme, state);
    };
    // The frame captured must show the dock, open or as its tab, painted over the page (the check
    // reads egui's own layer list and painted shapes, chat/video_dock_tests.rs `dock_painted`).
    let shown = if minimized { crate::gui::pages::chat::video_dock::tests::Shown::Tab } else { crate::gui::pages::chat::video_dock::tests::Shown::Open };
    let check = move |ctx: &egui::Context, out: &egui::FullOutput| -> Result<(), String> {
        let theme = load_theme();
        let rect = crate::gui::pages::chat::video_dock::tests::dock_painted(ctx, out, &theme, shown)?;
        let screen = ctx.content_rect();
        if page != crate::gui::GuiPage::Chat {
            // On another page it stands on the bottom strip, at the right edge.
            let strip_top = crate::gui::pages::chat::video_dock::tests::strip_top(ctx);
            if rect.bottom() > strip_top + 0.5 || screen.right() - rect.right() > 24.0 {
                return Err(format!("the dock {rect:?} does not stand on the strip (its top at {strip_top}) at the right edge of {screen:?}"));
            }
        }
        Ok(())
    };
    render_page_png_checked(name, 2560, 1440, crate::gui::font_size::DEFAULT_PERCENT, frame, check);
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_video_dock() {
    chat_video_dock_snapshot("chat_video_dock", crate::gui::GuiPage::Chat, false);
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_video_dock_minimized() {
    chat_video_dock_snapshot("chat_video_dock_minimized", crate::gui::GuiPage::Chat, true);
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_video_dock_other_page() {
    chat_video_dock_snapshot("chat_video_dock_other_page", crate::gui::GuiPage::Library, false);
}

/// A chat video's Full window on a short screen (1280x720 at size 175%, about 731 x 411
/// points), the AV1 fixture playing under a long name: Close the window sits inside the window, the
/// controls above it, the picture given the height they leave (BUG-258; it was 0.72 of the screen's
/// height with the controls and Close under it, so Close fell off a screen this short).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_video_window_short() {
    let folder = humanity_core::test_temp::dir("snapshot_chat_video_window_short");
    let videos = std::cell::RefCell::new(crate::gui::pages::chat::inline_video::ChatVideos::default());
    let url = "http://127.0.0.1:9/uploads/1760000000000_family_reunion_at_the_lake.mp4";
    render_page_png_at("chat_video_window_short", 1280, 720, 175.0, |ctx, theme, _state| {
        let mut videos = videos.borrow_mut();
        if !videos.window_open() {
            let fixture = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("tests/fixtures/media/sliding-bar-av1-opus.mp4");
            let copy = folder.join("copy.video");
            videos.fetch_for_test = Some(std::sync::Arc::new(move |_: &str| std::fs::copy(&fixture, &copy).map(|_| copy.clone()).map_err(|e| e.to_string())));
            videos.press_play(url, "Family reunion at the lake, summer 2026.mp4", "");
            assert!(videos.wait_for_picture_or_words(url, ctx), "the fixture shows a picture");
            videos.open_window(url);
        }
        crate::gui::pages::chat::draw_video_window(ctx, theme, &mut videos);
    });
}

// Media items posted in chat (2026-10-17, files/chat_card.rs): one card as the line it starts as,
// one opened out to its by-line, description and every file with its type. The items are put in
// place as if the server had answered; nothing is asked of any server.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_media_card() {
    use crate::gui::pages::files::{api::ItemFile, chat_card};
    render_page_png("chat_media_card", 1280, 720, |ctx, theme, state| {
        if !state.tools.files.cards.contains_key(&41) {
            const SERVER: &str = "http://127.0.0.1:9";
            state.servers.server_url = SERVER.into();
            state.chat.connected_server_url = SERVER.into();
            crate::gui::pages::files::sync_server(state);
            state.tools.files.requested = true;
            let file = |n: i64, name: &str, size: i64| ItemFile { file: n, filename: format!("{n}_{name}"), original_name: name.into(), kind: "file".into(), size_bytes: size, url: format!("/uploads/{n}_{name}") };
            let staff = crate::gui::pages::files::api::Item {
                id: 41,
                url: "/uploads/41_dragonegg_staff_cap.blend".into(),
                original_name: "dragonegg_staff_cap.blend".into(),
                title: "Contact Staff Dragon Egg Wick v1".into(),
                description: "A custom wick for a contact staff that could hold LEDs or other things inside. Printed, not yet mounted on the 19.5 mm dowel.".into(),
                kind: "model".into(),
                visibility: "public".into(),
                size_bytes: 3_300_000,
                total_bytes: 9_800_000,
                uploader_key: "me".into(),
                uploader_name: "Shaostoul".into(),
                category_name: "3D printing".into(),
                file_count: 3,
                files: vec![file(0, "dragonegg_staff_cap.blend", 3_300_000), file(1, "dragonegg_staff_cap.stl", 5_900_000), file(2, "dragonegg_staff_cap.glb", 600_000)],
                ..Default::default()
            };
            let shaper = crate::gui::pages::files::api::Item { id: 42, title: "Recreator3D MK5 Filament Shaper".into(), original_name: "RecreatorFilamentShaper.blend".into(), file_count: 5, total_bytes: 2_200_000, ..staff.clone() };
            state.tools.files.cards.insert(41, chat_card::CardState::Ready(staff));
            state.tools.files.cards.insert(42, chat_card::CardState::Ready(shaper));
            state.tools.files.cards_turned.insert(chat_card::key_of("shao", 2_000, 41));
            state.chat.chat_messages.retain(|m| m.channel != "global");
            for (ts, id) in [(1_000u64, 42), (2_000, 41)] {
                state.chat.chat_messages.push(ChatMessage {
                    sender_name: "Shaostoul".into(),
                    sender_key: "shao".into(),
                    content: format!("{SERVER}/files/{id}"),
                    timestamp: "04:13".into(),
                    timestamp_ms: 1_792_000_000_000 + ts,
                    channel: "global".into(),
                    server: SERVER.into(),
                    ..Default::default()
                });
            }
            state.chat.chat_users[0].public_key = "shao".into(); // links are drawn as cards for a poster who is verified or above
            state.tools.files.cards_turned.clear();
            state.tools.files.cards_turned.insert(chat_card::key_of("shao", 1_792_000_000_000 + 2_000, 41));
            state.chat.chat_active_channel = "global".into();
        }
        crate::gui::pages::chat::draw(ctx, theme, state);
    });
}

/// A home posted in #showcase, as the others there see it (gui/home_look.rs): its card starts opened out.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_home_card() {
    use crate::gui::pages::files::{api, chat_card};
    render_page_png("chat_home_card", 1280, 720, |ctx, theme, state| {
        const SERVER: &str = "http://127.0.0.1:9";
        if !state.tools.files.cards.contains_key(&7) {
            state.servers.server_url = SERVER.into();
            state.chat.connected_server_url = SERVER.into();
            state.profile.profile_public_key = "me".into();
            crate::gui::pages::files::sync_server(state);
            state.tools.files.requested = true;
            let file = |n: i64, name: &str, kind: &str, size: i64| api::ItemFile { file: n, filename: format!("{n}_{name}"), original_name: name.into(), kind: kind.into(), size_bytes: size, url: format!("/uploads/{n}_{name}"), ..Default::default() };
            let home = api::Item {
                id: 7,
                url: "/uploads/0_Home.home".into(),
                original_name: "Home.home".into(),
                title: "The homestead on the garden ring".into(),
                description: "Every room, the garage and the garden are open. Start at the front door.".into(),
                kind: "home".into(),
                visibility: "public".into(),
                size_bytes: 91_000,
                total_bytes: 691_000,
                // Their own card: another person's picture waits for a click until they are a friend.
                uploader_key: "me".into(),
                uploader_name: "Ada".into(),
                file_count: 2,
                files: vec![file(0, "Home.home", "home", 91_000)],
                cover: Some(file(1, "Home.png", "picture", 600_000)),
                ..Default::default()
            };
            // Links are drawn as cards for a poster who is verified.
            state.chat.chat_users = vec![ChatUser { name: "Ada".into(), public_key: "me".into(), role: "verified".into(), status: "online".into() }];
            state.chat.image_cache.insert_for_test(ctx, &format!("{SERVER}/uploads/1_Home.png"), &files_snapshot_png()).expect("the picture decodes");
            state.tools.files.cards.insert(7, chat_card::CardState::Ready(home));
            let of = crate::relay::default_channels::all().iter().find(|c| c.id == crate::gui::home_look::SHOWCASE).expect("the ship has a room for it");
            state.chat.chat_channels.push(ChatChannel {
                id: of.id.clone(),
                name: of.id.clone(),
                description: of.words(),
                pinned_text: of.pinned_words(),
                read_level: of.read(),
                post_level: of.post(),
                voice_enabled: of.voice,
                ..Default::default()
            });
            state.chat.chat_messages.push(ChatMessage {
                sender_name: "Ada".into(),
                sender_key: "me".into(),
                content: format!("{SERVER}/files/7"),
                timestamp: "12:30".into(),
                timestamp_ms: 1_792_000_001_000,
                channel: of.id.clone(),
                server: SERVER.into(),
                ..Default::default()
            });
            state.chat.chat_active_channel = of.id.clone();
        }
        crate::gui::pages::chat::draw(ctx, theme, state);
    });
}

/// The shipped reasons (data/safety/report_reasons.json), for the report snapshots.
fn snapshot_report_reasons() -> Vec<crate::net::report::ReportReason> {
    crate::net::report::load_reasons(std::path::Path::new("data")).expect("the shipped reasons")
}

// The Report dialog for a DM report (step D of docs/design/blocking-and-safe-mode.md 10e,
// 2026-10-09): Harassment chosen with its help text, three of the person's messages with the
// newest ticked, the line about messages with files, a note, and "Also block them" ticked as it
// is by default for a DM report. Built in memory; nothing is sent or saved.
#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_report_dialog() {
    render_page_png("report_dialog", 760, 980, |ctx, theme, state| {
        if state.chat.reports.dialog.is_none() {
            use crate::net::report::{DmCandidate, Evidence, ReportContext, ReportDialog};
            state.profile.profile_public_key = "me".to_string();
            state.chat.reports.reasons = snapshot_report_reasons();
            let msg = |ts: u64, text: &str, ticked: bool| DmCandidate {
                item: Evidence::Dm { from: "dana".into(), to: "me".into(), ts, text: text.into(), sig: "c2ln".into() },
                ts,
                text: text.into(),
                ticked,
            };
            state.chat.reports.dialog = Some(ReportDialog {
                target: "dana".into(),
                target_name: "Dana Okafor".into(),
                context: Some(ReportContext::Dm),
                reason: "harassment".into(),
                note: "This started after I left the group on Tuesday.".into(),
                candidates: vec![
                    msg(1_791_503_600_000, "I know which building you live in.", true),
                    msg(1_791_500_000_000, "Answer me. I will keep writing until you do.", false),
                    msg(1_791_417_600_000, "Why did you leave the group?", false),
                ],
                also_block: true,
                ..Default::default()
            });
        }
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |_| {}));
        crate::gui::pages::chat::draw_report_dialog(ctx, theme, state);
    });
}

// The Report dialog with the help outside this server open (10e-ii, 2026-10-10): a report from a
// person's profile, "A child may be in danger" chosen with its help text, and under it the block
// for France (the shipped file's entry with two other numbers): the country picker, the emergency
// number, the other numbers, the child report line, and the date the numbers were checked, all
// read from the real data/safety/outside_help.json built into the exe. Built in memory; nothing
// is sent or saved.
#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_report_dialog_outside_help() {
    render_page_png("report_dialog_outside_help", 760, 900, |ctx, theme, state| {
        if state.chat.reports.dialog.is_none() {
            use crate::net::report::{ReportContext, ReportDialog};
            state.profile.profile_public_key = "me".to_string();
            state.chat.reports.reasons = snapshot_report_reasons();
            state.chat.reports.outside_help = Some(
                crate::net::outside_help::load(std::path::Path::new("data")).expect("the shipped outside help"),
            );
            state.chat.reports.dialog = Some(ReportDialog {
                target: "dana".into(),
                target_name: "Dana Okafor".into(),
                context: Some(ReportContext::Profile),
                reason: "child_danger".into(),
                country: "FR".into(),
                ..Default::default()
            });
        }
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |_| {}));
        crate::gui::pages::chat::draw_report_dialog(ctx, theme, state);
    });
}

// The Report dialog for a P2P group message (10j of docs/design/blocking-and-safe-mode.md,
// 2026-10-10): the group's creator found, "Send this report to" with the three destinations and
// the creator ticked by default, "The group's creator will see that you sent this.", the message
// with the line saying the creator can check it against their own copy, and the note addressed to
// the creator. Built in memory; nothing is sent or saved.
#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_report_dialog_group() {
    render_page_png("report_dialog_group", 760, 1040, |ctx, theme, state| {
        if state.chat.reports.dialog.is_none() {
            use crate::net::group_report::{GroupTarget, Item};
            use crate::net::report::{Evidence, ReportContext, ReportDialog};
            let (me, cy, ben) = ("a1".repeat(32), "c3".repeat(32), "b2".repeat(32));
            state.profile.profile_public_key = me;
            state.chat.reports.reasons = snapshot_report_reasons();
            let text = "Nobody here wants you. Leave or I will make you.";
            let ts = 1_791_503_600_000;
            state.chat.reports.dialog = Some(ReportDialog {
                target: cy.clone(),
                target_name: "Cy Moreau".into(),
                context: Some(ReportContext::Group),
                reason: "harassment".into(),
                note: "He has said this to three of us this week.".into(),
                fixed: Some(Evidence::GroupText { from: cy.clone(), ts, text: text.into() }),
                fixed_text: text.into(),
                group: Some(GroupTarget {
                    id: "ab".repeat(32),
                    name: "Riverside Hikers".into(),
                    item: Some(Item { id: "01".repeat(32), from: cy, ts, text: text.into() }),
                    creator: Some(ben),
                    finding: false,
                    send_to: None,
                }),
                ..Default::default()
            });
        }
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |_| {}));
        crate::gui::pages::chat::draw_report_dialog(ctx, theme, state);
    });
}

// Settings > Safety > Reports about your groups (10j, 2026-10-10), as the creator of "Riverside
// Hikers" sees it: Ann's report about Cy with her note and two messages, one found in the
// creator's copy (signed by Cy) and one not, and the three actions; and an older report about Dee
// already acted on, with "Removed from the group." and "You have blocked them.". The DM store and
// the block list are built in memory and never saved, so nothing lands on disk.
#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_safety_group_reports() {
    render_page_png("safety_group_reports", 960, 900, |ctx, theme, state| {
        if state.chat.dm_store.is_none() {
            use crate::net::group_report::{CheckedItem, KeptReport};
            let (me, ann, cy, dee) = ("a1".repeat(32), "b2".repeat(32), "c3".repeat(32), "d4".repeat(32));
            let g = "ab".repeat(32);
            state.profile.profile_public_key = me.clone();
            state.chat.reports.reasons = snapshot_report_reasons();
            for (name, key) in [("Ann Lindqvist", &ann), ("Cy Moreau", &cy), ("Dee Park", &dee)] {
                state.chat.chat_users.push(crate::gui::ChatUser { name: name.into(), public_key: key.clone(), role: String::new(), status: "online".into() });
            }
            state.chat.p2p_groups = vec![crate::net::api_v2::P2pGroupInfo {
                group_id: g.clone(),
                name: "Riverside Hikers".into(),
                members: vec![me.clone(), ann.clone(), cy.clone()],
                is_creator: true,
            }];
            let mut list = crate::net::block_list::BlockList::in_temp(&crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]).unwrap(), &me, "snapshot-group-reports");
            list.block(&dee, "Dee", 1_791_417_600_000);
            state.chat.block_list = Some(list);
            let item = |n: u8, ts: u64, text: &str, found: bool| CheckedItem {
                id: format!("{n:02x}").repeat(32),
                from: cy.clone(),
                ts,
                text: text.into(),
                found,
                signer: if found { cy.clone() } else { String::new() },
            };
            let mut store = crate::net::dm_store::DmStore::load(&crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]).unwrap(), &me, "wss://snapshot.group-reports.invalid");
            for kept in [
                KeptReport {
                    id: "r1".into(),
                    from: ann.clone(),
                    ts: 1_791_504_000_000,
                    group_id: g.clone(),
                    group_name: "Riverside Hikers".into(),
                    target: cy.clone(),
                    reason: "harassment".into(),
                    note: "He has said this to three of us this week.".into(),
                    items: vec![
                        item(1, 1_791_503_600_000, "Nobody here wants you. Leave or I will make you.", true),
                        item(2, 1_791_503_700_000, "I know where the Saturday walk starts.", false),
                    ],
                    removed: false,
                },
                KeptReport {
                    id: "r2".into(),
                    from: ann.clone(),
                    ts: 1_791_331_200_000,
                    group_id: g.clone(),
                    group_name: "Riverside Hikers".into(),
                    target: dee.clone(),
                    reason: "spam".into(),
                    note: String::new(),
                    items: vec![],
                    removed: true,
                },
            ] {
                store.settle_group_report(&kept.id.clone(), Some(kept));
            }
            state.chat.dm_store = Some(store);
        }
        settings_panel(ctx, theme, state, |ui, theme, state| {
            crate::gui::pages::safety_group_reports::draw_section(ui, theme, state)
        });
    });
}

// Server Settings > Moderator > Reports as an admin sees it (step D, 10e): an open DM report with
// one item whose signature the server checked and one it could not prove, the sentence on what a
// checked signature does not prove, and the decision buttons (Ban shown, as for an admin). Built
// in memory; no `reports_list` is sent.
#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_reports_page() {
    render_page_png("reports_page", 960, 900, |ctx, theme, state| {
        if state.chat.reports.list.is_empty() {
            state.profile.profile_public_key = "me".to_string();
            state.chat.reports.reasons = snapshot_report_reasons();
            state.chat.reports.requested = true;
            state.chat.reports.list = crate::net::report::parse_reports(&serde_json::json!({ "type": "reports", "items": [
                { "id": 12, "target": "dana0000000000000000", "target_name": "Dana Okafor", "context": "dm",
                  "reason": "harassment", "reason_label": "Harassment", "note": "This started after I left the group on Tuesday.",
                  "created_at": 1_791_504_000_000u64, "state": "open", "reporter": "me", "reporter_name": "Sam",
                  "evidence": [
                    { "kind": "dm", "from": "dana0000000000000000", "to": "me", "ts": 1_791_500_000_000u64,
                      "text": "Answer me. I will keep writing until you do.", "checked": true },
                    { "kind": "dm", "from": "dana0000000000000000", "to": "me", "ts": 1_791_503_600_000u64,
                      "text": "I know which building you live in.", "checked": false } ] }
            ]}));
        }
        settings_panel(ctx, theme, state, |ui, theme, state| {
            crate::gui::pages::server_settings::reports::draw(ui, theme, state, true)
        });
    });
}

// Server Settings > Reports with an OPEN report an earlier hide and keep stopped part-way on (the
// owner branch's ninth review, M2, 2026-11-27): how many of its posts are held, the hide's own words
// marked as the server's (one line per run, the second a relay's hostile line to show it stays
// marked), and under the decisions what Dismiss leaves held. Built in memory; nothing is sent.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_reports_partly_held() {
    render_page_png("reports_partly_held", 960, 900, |ctx, theme, state| {
        if state.chat.reports.list.is_empty() {
            state.profile.profile_public_key = "me".to_string();
            state.chat.reports.reasons = snapshot_report_reasons();
            state.chat.reports.requested = true;
            state.chat.reports.list = crate::net::report::parse_reports(&serde_json::json!({ "type": "reports", "items": [
                { "id": 14, "target": "tom00000000000000000", "target_name": "Tom", "context": "post",
                  "reason": "harassment", "reason_label": "Harassment", "note": "Two posts about me in #global.",
                  "created_at": 1_791_504_000_000u64, "state": "open", "reporter": "me", "reporter_name": "Sam", "held": 1,
                  "decision_note": "Hide and keep stopped part-way: 1 of the report's 2 post(s) and 1 file(s) were taken out of view and are held (post(s) 1 in the report's order). Post 2 could not be hidden (the owner's key card is gone) and is still in view, with any after it. The report stays open: decide it again to hide the rest.\nYour account is closed. Sign in again at example.test",
                  "evidence": [
                    { "kind": "post", "from": "tom00000000000000000", "timestamp": 1_791_500_000_000u64, "text": "(no longer on this server)", "checked": true },
                    { "kind": "post", "from": "tom00000000000000000", "timestamp": 1_791_503_600_000u64, "text": "Everyone go look at where she lives.", "checked": true } ] }
            ]}));
        }
        settings_panel(ctx, theme, state, |ui, theme, state| {
            crate::gui::pages::server_settings::reports::draw(ui, theme, state, true)
        });
    });
}

// Server Settings > Reports after a hide and keep decided while an owner change was in flight (the
// owner branch's third review, S3, 2026-11-21): the relay's answer, shown on the page where the
// decision was made, says the sealed copy WAITS for the change. The words are the relay's own
// (src/relay/handlers/held.rs `hide_and_keep_in`), written here as it writes them. Built in memory;
// nothing is sent.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_reports_hold_waiting() {
    render_page_png("reports_hold_waiting", 960, 500, |ctx, theme, state| {
        if state.chat.reports.status.is_empty() {
            state.profile.profile_public_key = "me".to_string();
            state.chat.reports.reasons = snapshot_report_reasons();
            state.chat.reports.requested = true;
            crate::engine::held::on_private(state, "Report #12 decided: hide_and_keep. 1 post(s) and 1 file(s) taken out of view. Their sealed copy WAITS for the owner change in progress: it is made as soon as that change is carried out or rolled back, sealed to whoever then holds the role, and kept 365 days from now unless the owner places a legal hold. Until then it waits on the server unsealed, out of every view.");
        }
        settings_panel(ctx, theme, state, |ui, theme, state| {
            crate::gui::pages::server_settings::reports::draw(ui, theme, state, true)
        });
    });
}

// Server Settings > Members with the "Erase their data" confirm open (10i of
// docs/design/blocking-and-safe-mode.md, 2026-10-10), as an admin sees it: the whole page drawn
// by its own `draw`, the roster behind (the action on Dana's and Cy's rows, none on the admin's
// own row, Bob the admin's or Zed the owner's), and over it 10i's words, the name field with
// Dana's name typed in the wrong case so Erase is still dead. Built in memory; nothing is sent.
#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_admin_erase_confirm() {
    render_page_png("admin_erase_confirm", 960, 640, |ctx, theme, state| {
        if state.identity.admin_erase.confirm.is_none() {
            state.profile.profile_public_key = "me".to_string();
            state.servers.server_settings_page.topic = "members".into();
            let user = |name: &str, key: &str, role: &str| ChatUser { name: name.into(), public_key: key.into(), role: role.into(), status: "online".into() };
            state.chat.chat_users = vec![
                user("Sam", "me", "admin"),
                user("Dana", "dana0000000000000000", "member"),
                user("Bob", "bob00000000000000000", "admin"),
                user("Cy", "cy000000000000000000", "mod"),
                user("Zed", "zed00000000000000000", "owner"),
            ];
            state.identity.admin_erase.confirm = Some(crate::net::admin_erase::EraseConfirm {
                target: "dana0000000000000000".into(),
                name: "Dana".into(),
                typed: "dana".into(),
            });
        }
        crate::gui::pages::server_settings::draw(ctx, theme, state);
    });
}

/// SERVER SETTINGS, A LIST OF TOPICS AND THE ONE SHOWN (2026-12-25, server_settings/contents.rs), as somebody of
/// this `role` sees it, in one of the ready-made looks and at a size of everything.
fn server_settings_topic(name: &str, width: u32, height: u32, percent: f32, worn: &str, role: &str, topic: &str, typed: &str) {
    render_page_png_at(name, width, height, percent, |ctx, theme, state| {
        if state.servers.server_settings.is_none() {
            let made = crate::gui::theme::share::all();
            theme.wear(&made.iter().find(|t| t.id == worn).expect("a ready-made theme").worn.values);
            theme.apply_to_egui(ctx);
            let user = |name: &str, key: &str, role: &str| ChatUser { name: name.into(), public_key: key.into(), role: role.into(), status: "online".into() };
            state.profile.profile_public_key = "robin000000000000000".into();
            state.chat.chat_users = vec![user("Robin", "robin000000000000000", role), user("Okoro", "okoro000000000000000", "mod"), user("Lin", "lin00000000000000000", "")];
            state.servers.server_url = "http://127.0.0.1:9".into(); // a closed port: nothing is asked of a real server
            let mut settings = crate::relay::storage::ServerSettings::default();
            settings.server_name = "Riverside".into();
            settings.server_description = "A small server for the people of Riverside.".into();
            state.servers.server_settings = Some(settings);
            state.servers.server_settings_page.topic = topic.into();
            state.servers.server_settings_page.typed = typed.into();
        }
        crate::gui::pages::server_settings::draw(ctx, theme, state);
    });
}
/// An admin's list whole, at Channels; and at What the server keeps, a topic of several forms with one Save.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_server_settings_topics_admin() {
    server_settings_topic("server_settings_topics_admin", 1920, 1080, 100.0, "plain", "admin", "channels", "");
    server_settings_topic("server_settings_topics_admin_keep", 1920, 1080, 100.0, "plain", "admin", "keep", "");
}
/// What a moderator and a member have: their own topics, nothing greyed out.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_server_settings_topics_others() {
    server_settings_topic("server_settings_topics_moderator", 1440, 900, 100.0, "plain", "mod", "members", "");
    server_settings_topic("server_settings_topics_member", 1440, 900, 100.0, "plain", "", "inviting", "");
    server_settings_topic("server_settings_topics_member_200", 1920, 1080, 200.0, "plain", "", "inviting", "");
}
/// In the light look; with everything twice the size; on a phone's width, the topics in a menu; and with a word typed
/// in "Find a setting".
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_server_settings_topics_looks() {
    server_settings_topic("server_settings_topics_light", 1440, 900, 100.0, "light", "admin", "name", "");
    server_settings_topic("server_settings_topics_200", 1920, 1080, 200.0, "plain", "admin", "name", "");
    server_settings_topic("server_settings_topics_narrow", 412, 915, 100.0, "plain", "admin", "inviting", "");
    server_settings_topic("server_settings_topics_find", 1440, 900, 100.0, "plain", "admin", "you", "delete");
}

/// ONE TOPIC OF SERVER SETTINGS ON A SERVER THAT HAS ANSWERED (2026-12-25): people with every role, roles, somebody
/// muted and somebody banned, backups, linked servers, warnings and the numbers. `then`: what is pressed or typed.
fn server_settings_answered(name: &str, width: u32, height: u32, percent: f32, worn: &str, role: &str, topic: &str, then: impl Fn(&mut GuiState)) {
    use crate::relay::storage::{backups::BackupEntry, BannedUser, GameBan, MutedUser, RoleDef, ServerSettings};
    use serde_json::json;
    render_page_png_at(name, width, height, percent, |ctx, theme, state| {
        if state.servers.server_settings.is_none() {
            let made = crate::gui::theme::share::all();
            theme.wear(&made.iter().find(|t| t.id == worn).expect("a ready-made theme").worn.values);
            theme.apply_to_egui(ctx);
            let user = |name: &str, role: &str, status: &str| ChatUser { name: name.into(), public_key: format!("{:0<64}", name.to_lowercase()), role: role.into(), status: status.into() };
            state.profile.profile_public_key = user("Robin", "", "").public_key;
            state.chat.chat_users = vec![user("Robin", role, "online"), user("Okoro", "mod", "online"), user("Lin", "", "online"), user("Amara", "verified", "online"), user("Teo", "", "offline"), user("Mina", "owner", "offline"), user("Sten", "", "offline"), user("Priya", "gardener", "offline")];
            let kind = |id: &str, label: &str, color: &str, built_in: bool| RoleDef {
                id: id.into(), label: label.into(), color: color.into(), built_in, can_upload: true, can_image_share: true, can_voice: true, can_stream: id != "unverified", max_upload_mb: 20, ..Default::default()
            };
            state.chat.chat_roles = vec![kind("unverified", "Unverified", "#9AA4AE", true), kind("verified", "Verified", "#4FC3F7", true), kind("mod", "Moderator", "#81C784", true), kind("admin", "Admin", "#FFB74D", true), kind("gardener", "Gardener", "#BA68C8", false)];
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap();
            state.chat.chat_muted_users = vec![MutedUser { public_key: user("Teo", "", "").public_key, name: "Teo".into(), muted_at: now.as_millis() as i64 - 7_200_000 }];
            state.chat.chat_banned_users = vec![BannedUser { public_key: "b2".repeat(32), name: "Loud Larry".into(), banned_at: now.as_millis() as i64 - 9 * 86_400_000 }];
            state.servers.game_bans = vec![GameBan { public_key: "c3".repeat(32), name: "Rook".into(), character_id: None, reason: "Took other people's things".into(), banned_by: String::new(), banned_at: now.as_millis() as i64 - 3 * 86_400_000 }];
            state.chat.chat_active_channel = "garden".into();
            let room = |id: &str| ChatChannel { id: id.into(), name: id.into(), ..Default::default() };
            state.chat.chat_channels = vec![room("announcements"), room("global"), room("garden")];
            state.servers.server_url = "http://127.0.0.1:9".into(); // a closed port: nothing is asked of a real server
            state.chat.ws_client = Some(crate::net::ws_client::WsClient::recording().0);
            state.servers.server_settings = Some(ServerSettings { server_name: "Riverside".into(), image_sharing_enabled: true, voice_channels_enabled: true, ..Default::default() });
            state.servers.backup_list = [2 * 3600, 8 * 3600, 26 * 3600].map(|ago| BackupEntry { file: format!("relay-backup-{ago}.db"), size_bytes: 8_600_000, modified_epoch: now.as_secs() - ago }).to_vec();
            let console = &mut state.servers.admin_console;
            console.server.clone_from(&state.servers.server_url);
            console.asked = Some(Vec::new());
            console.line = Some(json!({ "in_world": 12, "waiting": 0, "room_now": 260, "rules": { "who": "verified", "people": 200, "address_share_percent": 20, "friends_share_percent": 50, "turn_seconds": 60, "kept_minutes": 5, "idle_minutes_in_line": 15, "idle_minutes_always": 0, "staff_go_ahead": true, "members_go_ahead": false } }));
            console.traffic = Some(json!({ "used_gb": 1500.0, "percent": 50, "lasts": "month", "ends": "2027-01-01", "rules": { "allowance_gb": 3000, "begins_on": 1, "count_incoming": false } }));
            console.servers = Some(json!({ "servers": [{ "name": "riverside.example", "does": "The main server.", "here": true, "up": true, "people": 12, "certificate_days": 75, "names": 3, "astray": [], "system": { "version": "0.1601.0", "disk": { "used_pct": 74 }, "memory": { "total_mb": 6000, "used_mb": 900 }, "backup": { "newest_age_secs": 1800 } } },
                { "name": "hillside.example", "does": "The second server, at another host.", "here": false, "up": true, "people": 0, "certificate_days": 9, "names": 2, "astray": ["www.hillside.example"] }] }));
            console.flood = Some(json!({ "attack": { "on": false }, "slots": {}, "counts": {}, "room": { "connected": 412, "found": 4100, "by": "memory" }, "settings": { "attack": "auto", "connections": 0, "reserved_percent": 20, "opening_per_address": 20, "sign_ins_per_minute_per_address": 30, "known_after_days": 3, "attack_sign_ins_per_minute": 120, "puzzle_bits": 16, "puzzle_max_bits": 20, "new_accounts_per_hour": 5, "new_accounts_most_per_hour": 100, "allowances": {} } }));
            console.federation = Some(json!({ "peers": [{ "server_id": "https://hillside.example", "name": "Hillside", "url": "https://hillside.example", "trust_tier": 3, "paused": false, "linked": true, "linked_secs": 26_000, "status": "online" }], "channels": [], "own_key": "ab".repeat(1952), "local_room_guaranteed": true }));
            console.alerts = Some(json!({ "channels": [{ "index": 0, "kind": "ntfy", "label": "My phone", "enabled": true, "address": { "set": true, "host": "ntfy.sh", "ends": "k3Fz" }, "chat_id": { "set": false } }] }));
            console.log = Some(vec![json!({ "label": "Pin a message", "at": now.as_millis() as i64 - 7_200_000, "ok": true })]);
            let powers: Vec<_> = [("Mina", "owner"), (if crate::net::roles::is_owner_role(role) { "Amara" } else { "Robin" }, "admin"), ("Okoro", "mod"), ("Priya", "mod"), ("Sten", "mod")]
                .map(|(name, role)| json!({ "name": name, "id": crate::engine::member_rows::id_of(&user(name, "", "").public_key), "role": role }))
                .into();
            for (action, answer) in [("registration.status", json!({ "open": true, "restart_opens": true })), ("members.powers", json!({ "people": powers }))] {
                console.answers.insert(action.into(), answer);
                console.results.insert(action.into(), (true, String::new()));
            }
            state.chat.reports.held.list = Some(Default::default());
            (state.chat.chat_muted_requested, state.chat.chat_banned_requested) = (true, true);
            state.servers.server_settings_page.topic = topic.into();
            then(state);
        }
        // What was answered stays: the page asks for it again when it is opened, and nobody answers here.
        state.servers.admin_console.asked = Some(Vec::new());
        crate::gui::pages::server_settings::draw(ctx, theme, state);
    });
}
/// The person called `name` picked in Members.
fn pick_member(state: &mut GuiState, name: &str) {
    state.servers.server_settings_members.picked = crate::engine::member_rows::listed(state, "").into_iter().find(|r| r.name == name);
}
/// Members: nobody picked; an ordinary member, by an admin and by a moderator; and the question before a ban.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_server_settings_members() {
    server_settings_answered("server_settings_members", 1920, 1080, 100.0, "plain", "admin", "members", |_| {});
    server_settings_answered("server_settings_members_one", 1920, 1080, 100.0, "plain", "admin", "members", |s| pick_member(s, "Lin"));
    server_settings_answered("server_settings_members_ban", 1440, 900, 100.0, "light", "admin", "members", |s| {
        pick_member(s, "Lin");
        let who = s.servers.server_settings_members.picked.as_ref().map(|p| p.id.clone()).expect("Lin is in the list");
        s.servers.server_settings_confirm_action = Some(format!("ban:{who}"));
    });
    server_settings_answered("server_settings_members_moderator", 1440, 900, 100.0, "plain", "mod", "members", |s| pick_member(s, "Teo"));
}
/// SECURITY (2026-12-25, server_settings/security.rs): the owner's, with one thing to look at; an admin's, in the light
/// look; with the protection off and somebody nameless who has powers; with everything twice the size; on a phone's
/// width; and its numbers for experts. And Members with only those who have powers.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_server_settings_security() {
    let trouble = |s: &mut GuiState| {
        let console = &mut s.servers.admin_console;
        if let Some(flood) = &mut console.flood {
            flood["settings"]["attack"] = "off".into();
        }
        console.answers.insert("registration.status".into(), serde_json::json!({ "open": false, "by_itself": true, "restart_opens": true }));
        if let Some(people) = console.answers.get_mut("members.powers").and_then(|a| a["people"].as_array_mut()) {
            people.insert(2, serde_json::json!({ "name": "", "id": "Qm7xT2", "role": "admin" }));
        }
    };
    server_settings_answered("server_settings_security", 1920, 1080, 100.0, "plain", "owner", "security", |_| {});
    server_settings_answered("server_settings_security_light", 1920, 1080, 100.0, "light", "admin", "security", |_| {});
    server_settings_answered("server_settings_security_trouble", 1920, 1080, 100.0, "plain", "owner", "security", trouble);
    server_settings_answered("server_settings_security_200", 1920, 1080, 200.0, "plain", "owner", "security", |_| {});
    server_settings_answered("server_settings_security_narrow", 412, 1800, 100.0, "plain", "owner", "security", |_| {});
    server_settings_answered("server_settings_security_numbers", 1920, 1400, 100.0, "plain", "admin", "security", |s| {
        crate::gui::pages::server_settings::contents::open_at(s, "security", Some(("flood_more".into(), humanity_core::i18n::t("flood.limits_title"))));
    });
    server_settings_answered("server_settings_members_powers", 1440, 900, 100.0, "plain", "admin", "members", |s| s.servers.server_settings_members = crate::gui::pages::server_settings::members::Page::with_powers());
}
/// Members and Roles with everything twice the size, and on a phone's width.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_server_settings_people_small() {
    use crate::gui::pages::server_settings::roles::Shown;
    server_settings_answered("server_settings_members_200", 1920, 1080, 200.0, "plain", "admin", "members", |s| pick_member(s, "Lin"));
    server_settings_answered("server_settings_members_narrow", 412, 915, 100.0, "plain", "admin", "members", |s| pick_member(s, "Lin"));
    server_settings_answered("server_settings_roles_200", 1920, 1080, 200.0, "plain", "admin", "roles", |s| s.servers.server_settings_roles.shown = Some(Shown::Role("verified".into())));
    server_settings_answered("server_settings_roles_narrow", 412, 915, 100.0, "plain", "admin", "roles", |s| s.servers.server_settings_roles.shown = Some(Shown::Role("verified".into())));
}
/// Roles: the whole server, one of its own, and a new one.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_server_settings_roles() {
    use crate::gui::pages::server_settings::roles::Shown;
    server_settings_answered("server_settings_roles", 1920, 1080, 100.0, "plain", "admin", "roles", |_| {});
    server_settings_answered("server_settings_roles_one", 1920, 1080, 100.0, "plain", "admin", "roles", |s| s.servers.server_settings_roles.shown = Some(Shown::Role("gardener".into())));
    server_settings_answered("server_settings_roles_new", 1440, 900, 100.0, "light", "admin", "roles", |s| s.servers.server_settings_roles.shown = Some(Shown::New));
}
/// Inviting people, muted and banned, clean up, backups.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_server_settings_people() {
    server_settings_answered("server_settings_inviting", 1440, 1100, 100.0, "plain", "admin", "inviting", |s| {
        s.servers.admin_console.answers.insert("registration.invite".into(), serde_json::json!({ "code": "FROG-42", "hours": 24 }));
    });
    server_settings_answered("server_settings_kept_out", 1440, 900, 100.0, "plain", "admin", "muted", |_| {});
    server_settings_answered("server_settings_cleanup", 1440, 900, 100.0, "plain", "admin", "cleanup", |s| s.servers.server_settings_confirm_action = Some("wipe:garden".into()));
    server_settings_answered("server_settings_backups", 1440, 1100, 100.0, "plain", "admin", "backups", |_| {});
}
/// The topics that keep the server running.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_server_settings_running() {
    for topic in ["health", "linked", "line", "traffic", "all_servers", "keep", "rules", "you"] {
        server_settings_answered(&format!("server_settings_{topic}"), 1440, 1200, 100.0, "plain", "admin", topic, |_| {});
    }
}

/// SERVER SETTINGS' FIRST PAGE (2026-12-25, server_settings/overview.rs): a server that does well, with two things
/// that would be good to have; or, with `trouble`, one that does not.
fn server_settings_overview(name: &str, width: u32, height: u32, percent: f32, worn: &str, role: &str, trouble: bool) {
    render_page_png_at(name, width, height, percent, |ctx, theme, state| {
        if state.servers.server_settings.is_none() {
            let made = crate::gui::theme::share::all();
            theme.wear(&made.iter().find(|t| t.id == worn).expect("a ready-made theme").worn.values);
            theme.apply_to_egui(ctx);
            let user = |name: &str, key: &str, role: &str| ChatUser { name: name.into(), public_key: key.into(), role: role.into(), status: "online".into() };
            state.profile.profile_public_key = "robin000000000000000".into();
            state.chat.chat_users = vec![user("Robin", "robin000000000000000", role)];
            state.chat.chat_users.extend((1..12).map(|i| user(&format!("Person {i}"), &format!("person{i:014}"), "")));
            let room = |id: &str, pinned: &str| ChatChannel { id: id.into(), name: id.into(), pinned_text: pinned.into(), ..Default::default() };
            state.chat.chat_channels = vec![room("announcements", "News of the server."), room("global", "Everybody, everywhere."), room("garden", "")];
            state.chat.reports.answered = true;
            state.servers.server_url = "http://127.0.0.1:9".into(); // a closed port: nothing is asked of a real server
            state.servers.server_settings = Some(crate::relay::storage::ServerSettings { server_name: "Riverside".into(), ..Default::default() });
            let mut stats = crate::gui::RelayAdminStats {
                user_count: 60,
                watchdog_state: "up".into(),
                disk_used_pct: Some(38),
                disk_avail_bytes: Some(31_000_000_000),
                backup_age_secs: Some(2 * 3600),
                copies_away: "up_to_date".into(),
                ..Default::default()
            };
            let mut traffic = serde_json::json!({ "used_gb": 1500.0, "percent": 50, "lasts": "month", "rules": { "allowance_gb": 3000 } });
            if trouble {
                stats = crate::gui::RelayAdminStats { disk_used_pct: Some(97), disk_avail_bytes: Some(1_500_000_000), backup_age_secs: Some(4 * 86_400), copies_away: "off".into(), ..stats };
                traffic = serde_json::json!({ "used_gb": 2800.0, "percent": 93, "lasts": "until", "until": "2026-12-28", "rules": { "allowance_gb": 3000 } });
                state.chat.reports.list = vec![Default::default(); 2];
            }
            state.servers.server_settings_overview.stats = Some(stats);
            state.servers.admin_console.traffic = Some(traffic);
            state.servers.admin_console.alerts = Some(serde_json::json!({ "channels": [] }));
        }
        crate::gui::pages::server_settings::draw(ctx, theme, state);
    });
}
/// A good day, a bad one, and what a moderator has of it.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_server_settings_overview() {
    server_settings_overview("server_settings_overview", 1920, 1080, 100.0, "plain", "owner", false);
    server_settings_overview("server_settings_overview_trouble", 1920, 1080, 100.0, "plain", "admin", true);
    server_settings_overview("server_settings_overview_moderator", 1440, 900, 100.0, "plain", "mod", false);
}
/// In the light look, with everything twice the size, and on a phone's width.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_server_settings_overview_looks() {
    server_settings_overview("server_settings_overview_light", 1440, 900, 100.0, "light", "admin", true);
    server_settings_overview("server_settings_overview_200", 1920, 1080, 200.0, "plain", "owner", false);
    server_settings_overview("server_settings_overview_moderator_200", 1920, 1080, 200.0, "plain", "mod", false);
    server_settings_overview("server_settings_overview_narrow", 412, 915, 100.0, "plain", "admin", true);
}

/// SERVER SETTINGS > CHANNELS (2026-12-25, server_settings/channels.rs): a server of twelve channels under two
/// headings, one open. `typed`: what is changed in it and not saved.
fn server_settings_channels(name: &str, width: u32, height: u32, percent: f32, worn: &str, chosen: &str, typed: impl Fn(&mut crate::gui::ChannelDraft)) {
    use humanity_protocol::chat_access::{PostLevel, ReadLevel};
    render_page_png_at(name, width, height, percent, |ctx, theme, state| {
        if state.servers.server_settings.is_none() {
            let made = crate::gui::theme::share::all();
            theme.wear(&made.iter().find(|t| t.id == worn).expect("a ready-made theme").worn.values);
            theme.apply_to_egui(ctx);
            state.profile.profile_public_key = "robin000000000000000".into();
            state.chat.chat_users = vec![ChatUser { name: "Robin".into(), public_key: "robin000000000000000".into(), role: "admin".into(), status: "online".into() }];
            state.servers.server_url = "http://127.0.0.1:9".into(); // a closed port: nothing is asked of a real server
            state.servers.server_settings = Some(Default::default());
            state.servers.admin_console.federation = Some(serde_json::json!({ "peers": [{ "name": "Hillside", "federates": true }] }));
            state.servers.server_settings_page.topic = "channels".into();
            let ch = |id: &str, heading: &str, about: &str, read, post, federated| ChatChannel {
                id: id.into(), name: id.into(), heading: heading.into(), description: about.into(), read_level: read, post_level: post, federated, voice_enabled: post != PostLevel::Mods, ..Default::default()
            };
            let ship = "The ship";
            state.chat.chat_channels = vec![
                ch("global", "", "For everybody, here and on linked servers.", ReadLevel::Anyone, PostLevel::Members, true),
                ch("announcements", "", "What is new, in plain words.", ReadLevel::Anyone, PostLevel::Mods, true),
                ch("feedback", "", "What broke, and what you wish for.", ReadLevel::Anyone, PostLevel::Members, false),
                ch("garden", "", "Seeds, soil and what is ripe this week.", ReadLevel::Members, PostLevel::Members, false),
                ch("kitchen", "", "Recipes, and who cooks on Friday.", ReadLevel::Members, PostLevel::Members, false),
                ch("moderators", "", "", ReadLevel::Verified, PostLevel::Mods, false),
                ch("ship", ship, "The whole ship: every ring and every town.", ReadLevel::Members, PostLevel::Members, false),
                ch("ring-1", ship, "Everybody who lives in ring 1.", ReadLevel::Members, PostLevel::Members, false),
                ch("ring-2", ship, "Everybody who lives in ring 2.", ReadLevel::Members, PostLevel::Members, false),
                ch("ring-3", ship, "Everybody who lives in ring 3.", ReadLevel::Members, PostLevel::Members, false),
                ch("rosewood", ship, "The town of Rosewood, ring 1.", ReadLevel::Members, PostLevel::Members, false),
                ch("lakeside", ship, "The town of Lakeside, ring 1.", ReadLevel::Members, PostLevel::Members, false),
            ];
            state.chat.chat_channels[3].pinned_text = "Welcome to the garden. Say what you grow, ask what is wrong with a plant, and tell us what is ripe. A picture of the leaf helps most.".into();
            state.servers.server_settings_channels.chosen = chosen.into();
            if let Some(ch) = state.chat.chat_channels.iter().find(|c| c.id == chosen) {
                let mut draft = crate::gui::pages::server_settings::channels::draft_of(ch);
                typed(&mut draft);
                state.servers.server_settings_channel_drafts.insert(ch.id.clone(), draft);
            }
        }
        crate::gui::pages::server_settings::draw(ctx, theme, state);
    });
}
/// One open and saved; the same in the light look; and with changes not saved, one of which deletes messages.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_server_settings_channels() {
    server_settings_channels("server_settings_channels", 1920, 1080, 100.0, "plain", "garden", |_| {});
    server_settings_channels("server_settings_channels_light", 1440, 900, 100.0, "light", "garden", |_| {});
    server_settings_channels("server_settings_channels_changed", 1920, 1080, 100.0, "plain", "garden", |d| {
        d.read_level = humanity_protocol::chat_access::ReadLevel::Anyone;
        d.federated = true;
        d.keep_minutes = Some(60 * 24);
        d.max_chars = 4_000;
        d.heading = "Growing things".into();
    });
}
/// With everything twice the size; and on a phone's width, the list, and a channel.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_server_settings_channels_small() {
    server_settings_channels("server_settings_channels_200", 1920, 1080, 200.0, "plain", "garden", |_| {});
    server_settings_channels("server_settings_channels_narrow_list", 412, 915, 100.0, "plain", "", |_| {});
    server_settings_channels("server_settings_channels_narrow", 412, 915, 100.0, "plain", "garden", |_| {});
}

// Server Settings > Health (2026-10-22, docs/design/in-app-ops.md): two
// channels as the server answers them (addresses by host and last characters only), one off,
// the add row set to Telegram so its chat box shows, and a test's answer. Built in memory.
#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_admin_alerts() {
    render_page_png("admin_alerts", 960, 520, |ctx, theme, state| {
        state.servers.admin_console.alerts = Some(serde_json::json!({ "channels": [
            { "index": 0, "kind": "ntfy", "label": "my phone", "enabled": true,
              "address": { "set": true, "host": "ntfy.sh", "ends": "k3Fz" }, "chat_id": { "set": false } },
            { "index": 1, "kind": "discord", "label": "ops channel", "enabled": false,
              "address": { "set": true, "host": "discord.com", "ends": "Q9xw" }, "chat_id": { "set": false } } ] }));
        state.servers.admin_console.alerts_status = (true, "Sent a test to the ntfy channel \"my phone\": it answered 200, so it arrived. Check that you see it.".into());
        state.servers.admin_console.alert_draft.kind = "telegram".into();
        settings_panel(ctx, theme, state, crate::gui::pages::server_settings::alerts::draw);
    });
}

// Server Settings > Linked servers on the action registry (2026-10-22): a linked peer, a
// paused one, one added by key below trust 2, the channels that travel, and this server's key.
#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_admin_federation() {
    render_page_png("admin_federation", 1100, 560, |ctx, theme, state| {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
        state.servers.admin_console.federation = Some(serde_json::json!({
            "peers": [
                { "server_id": "https://public.guide", "name": "public.guide", "url": "https://public.guide", "trust_tier": 3,
                  "accord_compliant": true, "paused": false, "linked": true, "linked_secs": 26_000, "last_seen": now - 40_000, "status": "online" },
                { "server_id": "https://b.example", "name": "Beta", "url": "https://b.example", "trust_tier": 2,
                  "paused": true, "linked": false, "status": "offline", "last_seen": now - 7_200_000 },
                { "server_id": "cd".repeat(1952), "name": "home-node", "url": "outbound-only", "by_key": true, "trust_tier": 0,
                  "paused": false, "linked": false, "status": "unknown" } ],
            "channels": [
                { "id": "global", "name": "global", "federated": true, "can_federate": true },
                { "id": "announcements", "name": "announcements", "federated": true, "can_federate": true },
                { "id": "local", "name": "local", "federated": false, "local_only": true, "can_federate": false },
                { "id": "dev", "name": "dev", "federated": false, "can_federate": true } ],
            "own_key": "ab".repeat(1952),
        }));
        state.servers.admin_console.federation_status = (true, "3 peers, 1 linked now.".into());
        settings_panel(ctx, theme, state, crate::gui::pages::server_settings::federation::draw);
    });
}

// Server Settings > Every action (2026-10-22): the registry built into this build,
// searched for "channel" so its groups open, one destructive form open with its confirm word,
// and the admin log under it.
#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_admin_every_action() {
    render_page_png("admin_every_action", 1000, 1300, |ctx, theme, state| {
        if state.servers.admin_console.registry.is_none() {
            state.servers.admin_console.registry = Some(crate::relay::admin::registry().clone());
            state.servers.admin_console.filter = "channel".into();
            state.servers.admin_console.open_action = Some("channels.delete".into());
            state.servers.admin_console.confirm_typed = "DEL".into();
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
            state.servers.admin_console.log = Some(vec![
                serde_json::json!({ "at": now - 120_000, "who": "Ada", "label": "Add an alert channel", "summary": "Added the ntfy channel \"my phone\".", "ok": true }),
                serde_json::json!({ "at": now - 60_000, "who": "Ada", "label": "Send a test alert", "summary": "Refused: The discord channel \"ops\" answered 404: nothing there.", "ok": false }),
                serde_json::json!({ "at": now - 5_000, "who": "a former admin", "label": "Pause a peer", "summary": "Paused peer https://b.example.", "ok": true }),
            ]);
        }
        settings_panel(ctx, theme, state, crate::gui::pages::server_settings::all_actions::draw);
    });
}

#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_credits_settings() {
    // Third-party attributions. Rendered so the ODbL obligation is REVIEWABLE:
    // a licence notice that silently stops drawing is a compliance failure, not
    // a cosmetic one, and a snapshot is how that gets noticed.
    render_page_png("credits_settings", 960, 1400, |ctx, theme, state| {
        state.prefs.credits = humanity_core::credits::Credits::load(std::path::Path::new(
            concat!(env!("HUMANITY_REPO_ROOT"), "/data"),
        ));
        settings_panel(ctx, theme, state, crate::gui::pages::settings::draw_credits_content);
    });
}

#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_gameplay_settings() {
    // Settings > Gameplay (2026-10-04): the realism switches, Where you live
    // (ship homes increment 6; it was Home Design) and the Pipe markings row
    // (Simplified / Full) at the end. Tall canvas so the whole section is one
    // reviewable image (2,150 px had stopped short of Where you live by 2026-10-12;
    // 2,800 px stopped at Time once the garden's and the ship's levels joined, 2026-11-12).
    render_page_png("gameplay_settings", 960, 3800, |ctx, theme, state| {
        settings_panel(ctx, theme, state, crate::gui::pages::settings::draw_gameplay_content);
    });
}

#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_graphics_settings() {
    // Settings > Graphics as it opens (2027-01-01): the choice, the everyday settings beside their picture, and the
    // groups folded; on a computer and on a phone. Then every group open, each setting on its one line.
    for (name, w, h) in [("graphics_settings", 1100, 1700), ("graphics_settings_phone", 412, 2600)] {
        humanity_core::platform::device::set_phone_preview_here(Some(w < 600));
        render_page_png(name, w, h, |ctx, theme, state| {
            settings_panel(ctx, theme, state, crate::gui::pages::settings::graphics::draw_graphics_content);
        });
    }
    humanity_core::platform::device::set_phone_preview_here(None);
    // A setting's line with what it costs at its end, from nothing to all four bars; the last is not known.
    render_page_png("graphics_row_costs", 700, 320, |ctx, theme, state| {
        settings_panel(ctx, theme, state, |ui, theme, state| {
            let words = humanity_core::i18n::t("graphics.sun_shadows_hint");
            for cost in [Some(0), Some(1), Some(2), Some(3), Some(4), None] {
                crate::gui::widgets::toggle(ui, theme, humanity_core::i18n::t("graphics.sun_shadows"), &mut state.prefs.settings.sun_shadows);
                ui.push_id(cost, |ui| crate::gui::widgets::setting_more::show(ui, theme, crate::gui::HintDisplay::Asked, words, cost, |_| {}));
            }
        });
    });
    // "Measure here" in a world: the third choice being tried, and the numbers once it is done.
    for (name, at) in [("graphics_measure_trying", Some(2)), ("graphics_measure_done", None)] {
        render_page_png(name, 1100, 760, move |ctx, theme, state| {
            let preview = &mut state.prefs.settings.preview;
            let reading = |id: &str, n: u32| crate::gui::choice_measure::Reading { id: id.into(), frames_a_second: n, picture: None };
            preview.can = true;
            preview.measure.at = at;
            preview.measure.read = vec![reading("smooth", 212), reading("balanced", 143), reading("best", 61)];
            preview.measure.read.truncate(at.unwrap_or(3));
            settings_panel(ctx, theme, state, crate::gui::pages::settings::graphics::draw_graphics_content);
        });
    }
    render_page_png("graphics_settings_open", 1100, 6400, |ctx, theme, state| {
        settings_panel(ctx, theme, state, |ui, theme, state| {
            crate::gui::widgets::fold::open_all(ui.ctx(), true);
            crate::gui::pages::settings::graphics::draw_graphics_content(ui, theme, state);
        });
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_garment_textures() {
    // Settings > Graphics > Garment textures (2026-11-10, the look's textures; the levels as data) on
    // a GPU with block compression: 512, 1K and 2K (4K is not offered: no garment's art reaches it),
    // each with what it shows, the memory the engine plans for the shipped library's pools as BC7
    // (1K's 90.7 and 512's 30.7 MB were measured in the rig's log) and its download (2K's pack), 1K
    // chosen, the card's line, the own-mesh pool's line under them
    // (2026-11-10: the shipped library's plan, its buffers for 17 people of the largest dressed
    // person and the shared bodies' near places, `shipped_mesh_plan`), and the card's line. (The
    // whole Graphics page is the snapshot `graphics_settings_open`.)
    render_page_png("garment_textures", 960, 460, |ctx, theme, state| {
        settings_panel(ctx, theme, state, |ui, theme, state| {
            let plan = shipped_garment_plan(true);
            let meshes = shipped_mesh_plan();
            let card = crate::renderer::bounced_light_detail::AdapterMemory { name: "NVIDIA GeForce RTX 4070".into(), integrated: false, dedicated_bytes: Some(12 << 30) };
            let line = crate::gui::garment_textures::compressed_line(Some(&card));
            let hint = state.prefs.settings.hint_display;
            let partial = Default::default();
            let view = crate::gui::pages::settings::garments::View { plan: Some(&plan), meshes: Some(&meshes), line: line.as_deref(), notice: None, card: Some(&card), installed: &[], download: None, partial: &partial, read_error: None, remove_error: None };
            crate::gui::pages::settings::garments::draw_with(ui, theme, state, hint, &view);
        });
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_garment_textures_2k() {
    // Settings > Graphics > Garment textures with 2K chosen (2026-11-10, the levels as data): its
    // pack downloading (40 of its MB here), so 1K is drawn until it installs, and the line saying how
    // many garments are drawn at their own largest at 2K (their pictures were made smaller).
    render_page_png("garment_textures_2k", 960, 520, |ctx, theme, state| {
        state.prefs.settings.garment_textures = "2k".into();
        settings_panel(ctx, theme, state, |ui, theme, state| {
            let plan = shipped_garment_plan(true);
            let meshes = shipped_mesh_plan();
            let card = crate::renderer::bounced_light_detail::AdapterMemory { name: "NVIDIA GeForce RTX 4070".into(), integrated: false, dedicated_bytes: Some(12 << 30) };
            let line = crate::gui::garment_textures::compressed_line(Some(&card));
            let hint = state.prefs.settings.hint_display;
            let pack = crate::gui::garment_textures::packs::catalog().packs.first().map(|p| (p.id.clone(), p.bytes)).unwrap_or_default();
            let progress = crate::instrument_packs::install::Progress { done: 40 << 20, total: pack.1, stage: crate::instrument_packs::install::Stage::Downloading, stop: false };
            let partial = Default::default();
            let view = crate::gui::pages::settings::garments::View { plan: Some(&plan), meshes: Some(&meshes), line: line.as_deref(), notice: None, card: Some(&card), installed: &[], download: Some((pack.0, progress)), partial: &partial, read_error: None, remove_error: None };
            crate::gui::pages::settings::garments::draw_with(ui, theme, state, hint, &view);
        });
    });
}

/// The shipped library's garments as the plan sees them (2026-11-10): 24 garments made at 2048 (12
/// outfits, 2 hats, 10 hair styles), an outfit's second cut (drawn with the first's picture), 6 shoes at 1024, 16 brows and lashes at 512, the 12 skins at 2048
/// (shipped whole), the suit, the 8 styles of grown hair and the suit's helmet, gloves and boots, the near tier's cap 16. The engine's test `the_snapshot_shows_the_shipped_garment_plan` holds this equal to what it
/// reads from the shipped data, so the picture cannot drift from it.
pub(crate) fn shipped_garment_arts() -> (Vec<crate::gui::garment_textures::GarmentArt>, usize) {
    let mut out = Vec::new();
    let mut add = |n: usize, kind: &str, shipped: u32, art: u32| {
        for k in 0..n {
            out.push(crate::gui::garment_textures::GarmentArt { id: format!("{kind}{k}"), kind: kind.into(), shipped_px: shipped, art_px: art });
        }
    };
    add(12, "Clothes", 1024, 2048);
    add(5, "Clothes", 1024, 1024);
    add(2, "Hat", 1024, 2048);
    add(10, "Hair", 1024, 2048);
    add(6, "Shoes", 1024, 1024);
    add(12, "Brows", 512, 512);
    add(4, "Lashes", 512, 512);
    add(12, "Skin", 2048, 2048);
    add(1, "Suit", 2048, 2048);
    add(8, "Hair", 1024, 1024);
    add(4, "Hat", 1024, 1024);
    add(1, "Pack", 1024, 1024);
    add(2, "Clothes", 512, 512);
    add(2, "Gloves", 1024, 1024);
    add(2, "Shoes", 1024, 1024);
    (out, 16)
}

pub(crate) fn shipped_garment_plan(compressed: bool) -> crate::gui::garment_textures::Plan {
    let (arts, near_cap) = shipped_garment_arts();
    // The catalog's packs name the shipped garments' real ids; the snapshot's stand-ins are named by
    // kind, so the 2K pack is made to hold them for the picture.
    let mut cat = crate::gui::garment_textures::packs::catalog().clone();
    for p in &mut cat.packs {
        p.garments = arts.iter().filter(|a| a.art_px >= p.px && a.shipped_px < p.px).map(|a| crate::gui::garment_textures::packs::PackGarment { id: a.id.clone(), sha256: String::new() }).collect();
    }
    crate::gui::garment_textures::plan_for(crate::gui::garment_textures::levels(), &arts, near_cap, compressed, &cat)
}

/// The own-mesh pool's plan for the shipped library (2026-12-25, with the space suit, a plate on every mount and hair
/// from a recipe, since 2026-12-28 the space suit's gloves and boots, and since 2026-12-31 a backpack and a coat over a skirt): 159.4 MB for the 17 people of the near tier. The engine's test
/// `the_snapshot_shows_the_shipped_own_pool_plan` holds these equal to the plan the engine works out
/// from the library (`engine::animation::own_pool_plan`), so the picture cannot drift from it (the
/// GUI's tests may not reach the engine to work it out here: scripts/crate-layers.json).
pub(crate) const SHIPPED_OWN_POOL: (u64, u32) = (167_195_648, 17);

fn shipped_mesh_plan() -> crate::gui::garment_textures::MeshPlan {
    crate::gui::garment_textures::MeshPlan { bytes: SHIPPED_OWN_POOL.0, people: SHIPPED_OWN_POOL.1 }
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_garment_textures_no_bc() {
    // Settings > Graphics > Garment textures on a 4 GB GPU without block compression (2026-11-10, the
    // look's textures; the levels as data): 2K chosen and installed, each level's memory as the
    // engine plans it uncompressed (four times the BC7 figures), so 2K's pools pass an eighth of the
    // card and the memory notice says so in words (what 2K needs, what the card has, the level that
    // fits), and the block-compression notice (what the textures need, what this card has, what works
    // instead). The own-mesh pool's line is the same on any card (its buffers are not textures).
    render_page_png("garment_textures_no_bc", 960, 560, |ctx, theme, state| {
        state.prefs.settings.garment_textures = "2k".into();
        settings_panel(ctx, theme, state, |ui, theme, state| {
            let plan = shipped_garment_plan(false);
            let meshes = shipped_mesh_plan();
            let card = crate::renderer::bounced_light_detail::AdapterMemory { name: "Test GPU".into(), integrated: false, dedicated_bytes: Some(4 << 30) };
            let notice = crate::gui::garment_textures::hardware_notice(Some(false), Some(&card));
            let hint = state.prefs.settings.hint_display;
            let installed: Vec<String> = crate::gui::garment_textures::packs::catalog().packs.iter().map(|p| p.id.clone()).collect();
            let partial = Default::default();
            let view = crate::gui::pages::settings::garments::View { plan: Some(&plan), meshes: Some(&meshes), line: None, notice: notice.as_deref(), card: Some(&card), installed: &installed, download: None, partial: &partial, read_error: None, remove_error: None };
            crate::gui::pages::settings::garments::draw_with(ui, theme, state, hint, &view);
        });
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_cloud_dev() {
    // The F10 Cloud dev panel with its NEEDS TESTING list and per-row TEST
    // tags (v0.1289, data/gui/dev_tests.json). Since 2026-09-05 it is a
    // LEFT SIDEBAR (egui SidePanel, default 420 wide) whose whole body
    // scrolls, with a slim collapse tab on its right edge. 720 wide so the
    // sidebar's right edge, its tab, and the empty world area beside it
    // are all in the capture; 1400 tall shows the scroll bar clipping the
    // long switch list rather than the list running off the canvas.
    render_page_png("cloud_dev", 720, 1400, |ctx, theme, state| {
        state.world_dev.show_cloud_dev_panel = true;
        state.world_dev.cloud_dev_collapsed = false;
        crate::gui::pages::cloud_dev::draw(ctx, theme, state);
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_cloud_dev_collapsed() {
    // The same panel collapsed to its edge tab (2026-09-05): only the slim
    // strip with the expand arrow should remain at the left screen edge.
    // Short canvas: there is nothing below the arrow to review.
    render_page_png("cloud_dev_collapsed", 320, 240, |ctx, theme, state| {
        state.world_dev.show_cloud_dev_panel = true;
        state.world_dev.cloud_dev_collapsed = true;
        // The tab is only drawn while the cursor is free (a grabbed cursor
        // must find no click target at the screen edge); the headless
        // harness has no cursor, so say it is free, as it would be on a
        // menu page or with Alt held.
        state.shell.cursor_free = true;
        crate::gui::pages::cloud_dev::draw(ctx, theme, state);
    });
}

#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_controls_settings() {
    // 2800 tall (2026-12-08): every key the game reads is on the page now
    // (eight groups from data/keybinds.toml), then the key-file card and the
    // keys the operating system keeps; 1900 (2026-08-12, five groups and the
    // old Fixed-keys card) cut the developer keys and both cards off.
    render_page_png("controls_settings", 960, 2800, |ctx, theme, state| {
        settings_panel(ctx, theme, state, crate::gui::pages::settings::draw_controls_content);
    });
}

#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_theme_page() {
    // THE THEME PAGE (docs/design/theme-page.md step 1, 2026-12-23), each part in the whole app's frame as
    // it is on the operator's screen: every icon, the colours, the sizes with the effects test bench under
    // them, the menu and corners, the text, the lines, and movement; one icon chosen; and Icons on a phone.
    for part in crate::gui::pages::theme_page::PARTS {
        let tall = if matches!(part, "controls" | "colors") { 3400 } else { 1440 };
        render_page_png(&format!("theme_{part}"), 2000, tall, |ctx, theme, state| {
            state.prefs.theme_page.part = part.to_string();
            wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Theme);
        });
    }
    render_page_png("theme_icon_chosen", 2000, 1125, |ctx, theme, state| {
        state.prefs.theme_page.icon = Some("inventory".to_string());
        state.prefs.theme_page.search = "in".to_string();
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Theme);
    });
    render_page_png("theme_charts_phone", 412, 3400, |ctx, theme, state| {
        state.prefs.theme_page.part = "charts".to_string();
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Theme);
    });
    render_page_png("theme_phone", 412, 915, |ctx, theme, state| {
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Theme);
    });
}

/// THE READY-MADE LOOKS OF THE WORDS AND OF THE LINES (theme-page.md step 4), each on its part of the Theme
/// page with the corners round it, and the loudest of both on a page full of boxes and small words.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_theme_text_and_line_looks() {
    use crate::gui::theme::{line_look::LineLook, ready, text_look::TextLook};
    let shot = |name: &str, part: &str, page: crate::gui::GuiPage, text: &TextLook, lines: &LineLook| {
        render_page_png(name, 2000, 1125, |ctx, theme, state| {
            (theme.text, theme.lines) = (text.clone(), lines.clone());
            theme.apply_to_egui(ctx);
            state.prefs.theme_page.part = part.to_string();
            state.shell.nav.top_bar = Some(crate::gui::pages::menu::prefs::TopBar::Corners);
            wip_strip_frame(ctx, theme, state, page);
        });
    };
    let theme = crate::gui::GuiPage::Theme;
    for (at, (_, look)) in ready::all::<TextLook>().iter().enumerate() {
        shot(&format!("text_look_{at}"), "text", theme, look, &LineLook::default());
    }
    for (at, (_, look)) in ready::all::<LineLook>().iter().enumerate() {
        shot(&format!("line_look_{at}"), "lines", theme, &TextLook::default(), look);
    }
    let georgia = TextLook { font: "Georgia".to_string(), weight: 700.0, letters: 0.05, border: 1.0, ..Default::default() };
    let loud = LineLook { width: 3.0, glow: 8.0, ..Default::default() };
    shot("look_loud_settings", "text", crate::gui::GuiPage::Settings, &georgia, &loud);
}

/// WHAT IS POINTED AT, PRESSED AND OFF, loud (theme-page.md step 5): the samples on Buttons and sizes, with
/// plain buttons that are only an outline, and the corners' and the page's icons with the chosen one in a
/// colour of its own.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_theme_pointed() {
    for part in ["controls", "icons"] {
        render_page_png(&format!("theme_pointed_{part}"), 2000, 1125, |ctx, theme, state| {
            (theme.hover_glow, theme.hover_glow_color, theme.button_fill, theme.off_solid) = (12.0, (0.13, 0.9, 1.0, 1.0), 0.0, 0.3);
            (theme.icons.chosen_colored, theme.icons.chosen_color) = (true, (0.13, 0.9, 1.0, 1.0));
            theme.apply_to_egui(ctx);
            state.prefs.theme_page.part = part.to_string();
            state.prefs.theme_page.icon = Some("bell".to_string());
            state.shell.nav.top_bar = Some(crate::gui::pages::menu::prefs::TopBar::Corners);
            wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Theme);
        });
    }
}

/// WHAT LIES BEHIND THE PAGES, THE GAME'S SCREEN AND THE CHARTS (theme-page.md step 5): a pattern and a
/// picture on their part of the page and on three pages of the app; the game's part in its loudest look; and
/// the charts in each set for color-blind eyes, seen by the eyes it is for.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_theme_ground_game_and_charts() {
    use crate::gui::theme::{eyes, game_look::GameLook, ground_look::GroundLook, ready};
    use crate::gui::GuiPage;
    let shot = |name: &str, part: &str, page: GuiPage, change: &dyn Fn(&mut Theme, &mut GuiState)| {
        render_page_png(name, 2000, 1125, |ctx, theme, state| {
            state.prefs.theme_page.part = part.to_string();
            state.shell.nav.top_bar = Some(crate::gui::pages::menu::prefs::TopBar::Corners);
            change(theme, state);
            theme.apply_to_egui(ctx);
            wip_strip_frame(ctx, theme, state, page);
        });
    };
    let grounds = [
        ("hexagons", GroundLook { file: "hexagons.svg".into(), size: 1.5, color: (0.95, 0.55, 0.15, 1.0), boxes: 0.7, ..Default::default() }),
        ("galaxy", GroundLook { file: "galaxy.jpg".into(), strength: 0.5, boxes: 0.6, ..Default::default() }),
    ];
    for (name, look) in &grounds {
        for (at, page) in [("panels", GuiPage::Theme), ("settings", GuiPage::Settings), ("humanity", GuiPage::Humanity), ("calendar", GuiPage::Calendar)] {
            shot(&format!("theme_ground_{name}_{at}"), "panels", page, &|theme, _| theme.ground = look.clone());
        }
    }
    for (at, (_, look)) in ready::all::<GameLook>().iter().enumerate() {
        shot(&format!("theme_game_{at}"), "game", GuiPage::Theme, &|theme, _| theme.game = *look);
    }
    for set in eyes::sets().iter() {
        shot(&format!("theme_charts_{}", set.id), "charts", GuiPage::Theme, &|theme, state| {
            theme.put_color_set(Some(&set.id));
            state.prefs.theme_page.eyes = set.eyes[0];
        });
    }
    shot("theme_charts_unset", "charts", GuiPage::Theme, &|_, state| state.prefs.theme_page.eyes = eyes::Eyes::Deutan);
}

/// EACH READY-MADE THEME ON THE WHOLE APP (theme-page.md step 5): the Themes part in it with the corners
/// round it, and three pages of its own words, boxes and rows; the last two of these alone for the ones that
/// are not the app's own.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_theme_ready_made() {
    use crate::gui::GuiPage;
    for made in crate::gui::theme::share::all().iter() {
        for (name, page) in [("themes", GuiPage::Theme), ("settings", GuiPage::Settings), ("humanity", GuiPage::Humanity), ("calendar", GuiPage::Calendar)] {
            render_page_png(&format!("theme_made_{}_{name}", made.id), 2000, 1125, |ctx, theme, state| {
                *theme = made.worn.look.clone();
                theme.apply_to_egui(ctx);
                state.prefs.theme_page.part = "themes".to_string();
                state.shell.nav.top_bar = Some(crate::gui::pages::menu::prefs::TopBar::Corners);
                wip_strip_frame(ctx, theme, state, page);
            });
        }
    }
}

/// THE OPERATOR'S TWO ICON LOOKS (2026-12-22: "a hard black 3px border around sharp white icons", "a 9px
/// border that smoothly fades in transparency to nothingness"; theme-page.md step 3), each on the whole page
/// with the corners round it, and every ready-made look side by side on a dark, a grey and a coloured ground.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_theme_icon_looks() {
    use crate::gui::theme::icon_look::IconLook;
    let orange = (237.0 / 255.0, 140.0 / 255.0, 36.0 / 255.0, 1.0); // data/gui/looks/icons.json's #ed8c24
    let hard = IconLook { sharp: true, one_color: true, border: 3.0, ..Default::default() };
    let soft = IconLook { border: 9.0, border_fade: 1.0, border_color: orange, ..Default::default() };
    for (name, look) in [("theme_look_hard", &hard), ("theme_look_soft", &soft)] {
        render_page_png(name, 2000, 1125, |ctx, theme, state| {
            theme.icons = look.clone();
            theme.apply_to_egui(ctx);
            state.shell.nav.top_bar = Some(crate::gui::pages::menu::prefs::TopBar::Corners);
            wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Theme);
        });
    }
    let shadow = IconLook { shadow_x: 2.0, shadow_y: 2.0, shadow_color: orange, ..Default::default() };
    let glow = IconLook { glow: 8.0, glow_color: (0.29, 0.66, 1.0, 1.0), ..Default::default() };
    let bold = IconLook { line: 4.5, fill: 0.3, ..Default::default() };
    for (name, look) in [("plain", IconLook::default()), ("bold", bold), ("hard", hard), ("soft", soft), ("glow", glow), ("shadow", shadow)] {
        render_page_png(&format!("icon_look_{name}"), 1560, 200, |ctx, theme, _state| {
            theme.icons = look.clone();
            theme.apply_to_egui(ctx);
            ctx.root_ui(|root| egui::CentralPanel::default().frame(egui::Frame::NONE).show(root, |ui| {
                let area = ui.max_rect();
                let painter = ui.painter().clone();
                for (row, ground) in [theme.bg_panel(), Theme::c32(&theme.realm_system), Theme::c32(&theme.realm_play)].into_iter().enumerate() {
                    let left = area.min + egui::vec2(row as f32 * 520.0, 0.0);
                    painter.rect_filled(egui::Rect::from_min_size(left, egui::vec2(520.0, 200.0)), 0.0, ground);
                    for (i, icon) in ["settings", "home", "chat", "inventory", "shield", "globe", "check"].into_iter().enumerate() {
                        for (size, y) in [(18.0, 24.0), (24.0, 64.0), (56.0, 140.0)] {
                            let middle = left + egui::vec2(44.0 + i as f32 * 72.0, y);
                            crate::gui::widgets::icons::pictures::paint(&painter, egui::Rect::from_center_size(middle, egui::Vec2::splat(size)), theme.text_primary(), icon);
                        }
                    }
                }
            }));
        });
    }
}

#[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_laws_page() {
    // As it opens for somebody who chose no place, on Earth, on a large screen as it comes and with
    // everything twice the size; then with a town chosen.
    for (name, percent, place) in [("laws_page_100", 100.0, ""), ("laws_page_200", 200.0, ""), ("laws_page_town", 100.0, "silverdale")] {
        render_page_png_at(name, 2560, 1440, percent, |ctx, theme, state| {
            state.prefs.settings.place = place.into();
            crate::gui::pages::laws::draw(ctx, theme, state);
        });
    }
}

/// The How-to page (2026-10-23, docs/design/how-to.md increment 1): Test the seals on home-canned
/// jars open in the Full view, part-way through a run (the cooling timer done, the bands off, the
/// press test passed, the tap test answered No, one jar to process again), so the photograph shows
/// the rail with Doing now and the tree, the list, the Stop and call box, a lethal safety note at
/// its step, the current-step marker, a check's answer pointing at its problem, and the sources.
/// The run is made in memory and the run store points at a folder that does not exist, so the
/// snapshot never reads or writes the person's own runs.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_how_to() {
    render_page_png("how_to", 1600, 1500, |ctx, theme, state| {
        if state.tools.how_to.lib.is_none() {
            state.tools.how_to.store = crate::how_to::runs::RunStore::new(std::path::Path::new("target").join("no_such_how_to_runs"));
            state.tools.how_to.load_now(std::path::Path::new("data"));
            let lib = state.tools.how_to.lib.clone().expect("loaded");
            let l = lib.find("test_jar_seals").expect("the seals how-to ships");
            let t0 = 1_792_789_331_000;
            let mut run = crate::how_to::runs::Run::start(&l.how_to, &l.hash, t0);
            run.run = "r-20261023-210211-0001".into();
            run.start_wait("cool", 43_200, t0);
            run.set_done("cool", true, t0 + 43_200_000);
            run.set_done("bands_off", true, t0 + 43_300_000);
            run.answer(&l.how_to, "press", true, t0 + 43_400_000);
            run.answer(&l.how_to, "tap", false, t0 + 43_500_000);
            run.choose("any_failed", "some", t0 + 43_600_000);
            run.choose("unsealed_choice", "reprocess", t0 + 43_700_000);
            state.tools.how_to.runs = vec![run];
            state.tools.how_to.branch = Some("food".into());
            state.tools.how_to.open("test_jar_seals");
        }
        crate::gui::pages::how_to::draw(ctx, theme, state);
    });
}

/// The stop box of a guide that says to call an office (2026-12-25): `how_to_office` as a person who chose
/// no place sees it, how to find their own, on a large screen as it comes and with everything twice the
/// size, and `how_to_office_chosen` with Silverdale chosen.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_how_to_office() {
    for (name, percent, place) in [("how_to_office_100", 100.0, ""), ("how_to_office_200", 200.0, ""), ("how_to_office_chosen", 100.0, "silverdale")] {
        render_page_png_at(name, 2560, 1440, percent, |ctx, theme, state| {
            if state.tools.how_to.lib.is_none() {
                state.tools.how_to.store = crate::how_to::runs::RunStore::new(std::path::Path::new("target").join("no_such_how_to_runs"));
                state.tools.how_to.load_now(std::path::Path::new("data"));
                state.tools.how_to.open("boil_water_safe");
                state.prefs.settings.place = place.into();
            }
            crate::gui::pages::how_to::draw(ctx, theme, state);
        });
    }
}

/// Avatar > The fleet (2026-10-04, pages/fleet_ledger.rs): a player in the shared world
/// standing at the mess hall's stores, 4 CR in the red after one meal and two loaves given,
/// with the give form showing the backpack's bread.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_fleet_ledger() {
    use crate::gui::pages::fleet_ledger as fleet;
    render_page_png("fleet_ledger", 1000, 900, |ctx, theme, state| {
        state.world_people.copresence_active = true;
        state.homes.fleet.ledger = Some(fleet::tests::demo_ledger());
        state.homes.fleet.stores = vec![fleet::FleetStore { entity_id: 12, name: "The mess hall's stores".into(), position: [67.0, 1.0, 22.0] }];
        state.homes.fleet.my_position = Some([68.0, 1.7, 22.0]);
        state.world.inventory_items = vec![Some(GuiItemSlot { item_id: "bread_0".into(), name: "Bread".into(), quantity: 3, ..Default::default() })];
        ctx.root_ui(|root| egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding))
            .show(root, |ui| fleet::draw_section(ui, theme, state)));
    });
}

/// Home > Household (ship homes 5b, pages/household.rs): a player in the shared world on r0-30-0 whose
/// friends' permits stand each way the card can say (taken with Renew and Take back, on its way,
/// unanswered, refused, ran out, being taken back, taken back, not online, old plot, blocked), and
/// the permits friends gave them, one for each thing the server can say. The whole card (it has no
/// height cap since the Home page became one scroll, 2026-10-30), every row in the picture. Dates are counted from today, so they move day to day.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_household() {
    use crate::gui::pages::household;
    render_page_png("household", 1000, 1750, |ctx, theme, state| {
        if state.chat.dm_store.is_none() {
            household::tests::snapshot_state(state);
        }
        ctx.root_ui(|root| egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding))
            .show(root, |ui| household::draw_card_from(ui, theme, state, std::path::Path::new("data"))));
    });
}

/// "Choose where you live" (ship homes increment 6, lane 1E, pages/where_you_live.rs): on the
/// left, Settings > Gameplay's "Where you live" for your own homestead (with its household
/// sub-choice) and the Home page's line, then the new-home choice (every start from
/// data/homes/starts.ron, the Apartment greyed); on the right, a server's card where you live in
/// its cabin c2, and a guest's card (15 cabins free, no homestead free, the Apartment greyed) with
/// the server's refusal sentence. Each panel is captioned with where the app draws it.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_where_you_live() {
    use crate::gui::pages::where_you_live as wyl;
    use humanity_ship::starts::{HomeAnswer, HomeRefusal, Starts};
    let starts = Starts::load(std::path::Path::new("data"));
    let held = wyl::tests::held_answer(&starts);
    let full = HomeAnswer {
        refused: Some(HomeRefusal::Full),
        message: humanity_ship::starts::refusal_words(HomeRefusal::Full, starts.get("homestead").unwrap(), None, &["Cabin"]),
        ..wyl::tests::guest_answer(&starts)
    };
    render_page_png("where_you_live", 1280, 780, |ctx, theme, state| {
        let theme: &Theme = theme;
        humanity_systems::persistence::live_save::set_active_home(humanity_systems::persistence::live_save::ActiveHome::offline());
        wyl::reset_draft();
        let caption = |ui: &mut egui::Ui, theme: &Theme, text: &str| {
            ui.label(egui::RichText::new(text).size(theme.font_size_small).italics().color(theme.text_muted()));
        };
        ctx.root_ui(|root| egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding))
            .show(root, |ui| {
                ui.columns(2, |cols| {
                    caption(&mut cols[0], theme, "Settings > Gameplay, your own homestead");
                    crate::gui::widgets::card(&mut cols[0], theme, |ui| {
                        ui.set_min_width(ui.available_width());
                        wyl::draw_settings_section(ui, theme, state);
                    });
                    cols[0].add_space(theme.spacing_sm);
                    caption(&mut cols[0], theme, "The Home page");
                    wyl::draw_home_line(&mut cols[0], theme, state);
                    caption(&mut cols[0], theme, "Characters (Play), a new home");
                    crate::gui::widgets::card(&mut cols[0], theme, |ui| {
                        ui.set_min_width(ui.available_width());
                        wyl::draw_choice(ui, theme, &starts, false);
                    });
                    caption(&mut cols[1], theme, "A server's card: you live there");
                    crate::gui::widgets::card(&mut cols[1], theme, |ui| {
                        ui.set_min_width(ui.available_width());
                        wyl::draw_server(ui, theme, &starts, Some(&held), false);
                    });
                    cols[1].add_space(theme.spacing_sm);
                    caption(&mut cols[1], theme, "A server's card: a guest, after asking for a homestead");
                    crate::gui::widgets::card(&mut cols[1], theme, |ui| {
                        ui.set_min_width(ui.available_width());
                        wyl::draw_server(ui, theme, &starts, Some(&full), false);
                    });
                });
            }));
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_watch() {
    render_page_png("watch", 1280, 900, |ctx, theme, state| {
        // Empty-directory state: no streams live, no viewer open. Exercises the
        // page layout, the picture a page with nothing in it shows, and the watch-by-name entry
        // without needing a network connection.
        crate::gui::pages::watch::draw(ctx, theme, state);
    });
}

/// A small made-up picture for the Media snapshot (a gradient; nothing recorded or downloaded).
fn files_snapshot_png() -> Vec<u8> {
    let img = image::RgbaImage::from_fn(320, 200, |x, y| image::Rgba([(x * 255 / 320) as u8, (y * 255 / 200) as u8, 160, 255]));
    let mut out = Vec::new();
    image::DynamicImage::ImageRgba8(img).write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).expect("encode");
    out
}

/// The Media page's Gallery (2026-10-11, pages/files.rs; the other view beside the three panes
/// since 2026-10-19), signed in as a member: the featured strip, the filters, and four tiles: a
/// video, a model, a picture labelled Spoiler (its label instead of its picture) and a picture of
/// your own; a stranger's picture asks first.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_files() {
    use crate::gui::pages::files::{self as media, tests as fixture};
    render_page_png("files", 1280, 900, |ctx, theme, state| {
        if state.tools.files.server.is_empty() {
            *state = fixture::page_state(fixture::demo_answer(), true);
            fixture::gallery(state);
            let own = media::api::Item { uploader_key: "me".into(), uploader_name: "You".into(), ..fixture::item(5, "Seedlings, day 12", "picture", ("me", "You")) };
            state.tools.files.list.items.insert(0, own);
        }
        let key = format!("{}/uploads/5_file", "http://127.0.0.1:9");
        if state.chat.image_cache.get_texture(&key).is_none() {
            state.chat.image_cache.insert_for_test(ctx, &key, &files_snapshot_png()).expect("the picture decodes");
        }
        media::draw(ctx, theme, state);
    });
}

/// The Media page's Admin tab (Media round 5: the admins' section moved here from Server Settings,
/// pages/files/admin.rs; this snapshot was `media_settings`, drawn bare, until 2026-10-12). The
/// whole page as an admin sees it on that tab: "Files on 127.0.0.1:9", the Media and Admin tabs with
/// Admin picked, then who sees the page with the relay's line under it, the space and the share,
/// the categories (General stays), a suggestion, and the meter with its prune lists.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_files_admin() {
    use crate::gui::pages::files::{self as media, admin::tests as fixture};
    render_page_png("files_admin", 1100, 880, |ctx, theme, state| {
        if state.tools.files.server.is_empty() {
            *state = fixture::admin_state();
            // The list counts as asked and answered, so the page asks nothing of the network.
            state.tools.files.requested = true;
            state.tools.files.answered = true;
            state.tools.files.place = media::Place::Admin;
        }
        media::draw(ctx, theme, state);
    });
}

/// The Media page's Your folders tab (2026-10-18, pages/files/your_folders.rs): two folders added,
/// "Media" open and one that is not there right now saying so; the open folder in the Pictures view
/// six across (a sub-folder, a model, pictures with their own previews, a video and a document
/// drawn as their types, every cell with its badge); two files ticked, "2 chosen" with Clear and
/// Put on Media; and a picture this computer already put on Media marked "On 127.0.0.1:9 as Garden
/// this morning". Built in memory and in a scratch folder; nothing is sent.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_files_your_folders() {
    use crate::gui::pages::files::{self as media, from_here, tests as fixture};
    use crate::gui::widgets::file_picker_memory as memory;
    let scratch = humanity_core::test_temp::dir("snapshot_your_folders");
    let root = scratch.join("Media");
    std::fs::create_dir_all(root.join("trips")).unwrap();
    for (i, name) in ["dawn.png", "garden.png"].iter().enumerate() {
        let tone = [40u8, 150][i];
        image::RgbaImage::from_fn(320, 200, |x, y| image::Rgba([(x as u8).wrapping_add(tone), (y as u8).wrapping_mul(2), 255 - tone, 255])).save(root.join(name)).unwrap();
    }
    std::fs::write(root.join("fire-staff.mp4"), vec![0u8; 2_400_000]).unwrap();
    std::fs::write(root.join("bracket.stl"), vec![0u8; 120_000]).unwrap();
    std::fs::write(root.join("assembly-notes.pdf"), vec![0u8; 300_000]).unwrap();
    memory::with(|m| {
        m.view = memory::PickerView::Pictures;
        m.across = Some(6);
    });
    render_page_png("files_your_folders", 1280, 860, |ctx, theme, state| {
        if state.tools.files.server.is_empty() {
            *state = fixture::page_state(fixture::demo_answer(), true);
            state.tools.files.place = media::Place::YourFolders;
            state.prefs.settings.files_folders = vec![root.clone(), scratch.join("Old drive")];
            media::your_folders::add_folder(state, &root);
            let server = state.tools.files.server.clone();
            from_here::with(|r| r.add(from_here::Sent { server, item: 1, title: "Garden this morning".into(), file: from_here::Local::of(&root.join("garden.png")), at_ms: 1 }));
            let listed = crate::gui::widgets::file_browser::list_dir(&root, &[]);
            state.tools.files.folders.chosen = listed.into_iter().filter(|e| e.name == "dawn.png" || e.name == "bracket.stl").collect();
        }
        media::draw(ctx, theme, state);
        // The previews are read on workers: give them a moment between frames.
        std::thread::sleep(std::time::Duration::from_millis(40));
    });
}

/// The Files page's Shared files place (2026-10-19, pages/files/shared_files.rs; the top half of
/// the developer's Files page until then): the places at the top of the left pane with Shared
/// files picked, the server's shared files under them with a model of your own chosen, its card in
/// the middle (Download, View in 3D) and on the right what it is, with Remove and Put on the Files
/// page. Built in memory; the list counts as answered, so nothing is asked of the network.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_files_shared_files() {
    use crate::gui::pages::files::{self as media, shared_files::SharedFileRow, tests as fixture};
    render_page_png("files_shared_files", 1280, 820, |ctx, theme, state| {
        if state.tools.files.server.is_empty() {
            *state = fixture::page_state(fixture::demo_answer(), true);
            state.tools.files.place = media::Place::SharedFiles;
            let shared = &mut state.tools.files.shared;
            shared.shared_server = crate::gui::pages::chat::norm_server_url(&state.servers.server_url);
            shared.shared_loaded = true;
            shared.shared_status = humanity_core::i18n::tn("files.shared_files.count", 3, &[]);
            let row = |url: &str, name: &str, size: i64, key: &str, who: &str| SharedFileRow { url: url.into(), name: name.into(), size_bytes: size, uploader_key: key.into(), uploader_name: who.into() };
            shared.shared_files = vec![
                row("/uploads/1760_bracket.glb", "bracket.glb", 812_000, "me", "You"),
                row("/uploads/1761_staff-head.stl", "staff-head.stl", 2_400_000, "ann", "Ann"),
                row("/uploads/1762_wick-guide.pdf", "wick-guide.pdf", 310_000, "ann", "Ann"),
            ];
            shared.selected = Some("/uploads/1760_bracket.glb".into());
        }
        media::draw(ctx, theme, state);
    });
}

/// The Files page's HumanityOS folder place (2026-10-19, pages/files/app_folder.rs; the
/// developer's Files page until then, which started at data/): the app's folder as a tree with
/// data/, assets/ and mods/ at the top and data/ open, data/plants.csv chosen and its text in the
/// middle with Save, and on the right where it is, its size, what editing it means and Put back
/// (a previous version is beside it). Built in a scratch folder; nothing of the app's own is read.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_files_app_folder() {
    use crate::gui::pages::files::{self as media, app_folder, tests as fixture};
    let scratch = humanity_core::test_temp::dir("snapshot_app_folder");
    let root = scratch.join("HumanityOS");
    for d in ["data/quests", "assets/icons", "mods"] {
        std::fs::create_dir_all(root.join(d)).unwrap();
    }
    std::fs::write(root.join("data/plants.csv"), "id,name,days_to_harvest\nbean,Bush bean,55\npea,Garden pea,60\nkale,Kale,50\n").unwrap();
    std::fs::write(root.join("data/plants.csv.bak"), "id,name,days_to_harvest\nbean,Bush bean,55\n").unwrap();
    std::fs::write(root.join("data/glossary.json"), "{}").unwrap();
    std::fs::write(root.join("HumanityOS.exe"), vec![0u8; 4096]).unwrap();
    render_page_png("files_app_folder", 1280, 820, |ctx, theme, state| {
        if state.tools.files.server.is_empty() {
            *state = fixture::page_state(fixture::demo_answer(), true);
            state.tools.files.place = media::Place::AppFolder;
            let af = &mut state.tools.files.app_folder;
            af.root = Some(root.clone());
            af.tree.expand(&root.to_string_lossy());
            af.tree.expand(&root.join("data").to_string_lossy());
            app_folder::choose(af, &root.join("data").join("plants.csv"));
            af.tree.select(&root.join("data").join("plants.csv").to_string_lossy());
        }
        media::draw(ctx, theme, state);
    });
}

/// The Files page with "How this page works" open (2026-10-20, pages/files/how.rs): under the
/// heading, the box with the page's own line and each place's (Shared files', the HumanityOS
/// folder's, Your folders'), each under the place's name, over what is shared in the three panes.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_files_how() {
    use crate::gui::pages::files::{self as media, tests as fixture};
    render_page_png("files_how", 1280, 820, |ctx, theme, state| {
        if state.tools.files.server.is_empty() {
            *state = fixture::page_state(fixture::demo_answer(), true);
            state.prefs.settings.files_how_open = true;
        }
        media::draw(ctx, theme, state);
    });
}

/// The Files page's HumanityOS folder with a Library guide chosen (2026-10-20,
/// pages/files/app_folder.rs): data/library/ open in the tree and Starting Seeds chosen (the
/// Library's own copy of it, put in a scratch HumanityOS folder); in the middle the line "A guide
/// in the Library: Starting Seeds." with its "Open in the Library" link over its text; on the right
/// its title and the "Open in the Library" button, then what editing it means.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_files_app_folder_guide() {
    use crate::gui::pages::files::{self as media, app_folder, tests as fixture};
    let scratch = humanity_core::test_temp::dir("snapshot_app_folder_guide");
    let root = scratch.join("HumanityOS");
    let library = root.join("data").join("library");
    for d in ["assets", "mods"] {
        std::fs::create_dir_all(root.join(d)).unwrap();
    }
    std::fs::create_dir_all(&library).unwrap();
    for name in ["starting_seeds.md", "saving_your_own_seeds.md", "your_first_tomato.md", "index.json"] {
        std::fs::copy(std::path::Path::new("data/library").join(name), library.join(name)).unwrap();
    }
    let guide = library.join("starting_seeds.md");
    render_page_png("files_app_folder_guide", 1280, 820, |ctx, theme, state| {
        if state.tools.files.server.is_empty() {
            *state = fixture::page_state(fixture::demo_answer(), true);
            state.tools.library = crate::gui::load_library(std::path::Path::new("data")).sections;
            state.tools.files.place = media::Place::AppFolder;
            let found = app_folder::guide_of(&guide, &library, &state.tools.library);
            let af = &mut state.tools.files.app_folder;
            af.root = Some(root.clone());
            for d in [root.clone(), root.join("data"), library.clone()] {
                af.tree.expand(&d.to_string_lossy());
            }
            app_folder::choose(af, &guide);
            af.guide = found;
            af.tree.select(&guide.to_string_lossy());
        }
        media::draw(ctx, theme, state);
    });
}

/// The Apps page and its fixtures (2026-10-19, pages/apps.rs): the games' scratch stores (Steam's
/// cached pictures read in place, Old Forge's program a copy of Windows' Explorer for its icon, six
/// screenshots of Orbital Farmstead), the programs' fixture records over the shipped catalog (GIMP
/// a copy of Explorer, Notepad++ of Notepad, Blender from Steam a copy of Calculator, so their
/// icons show), HumanityOS's own tools from data/gui/humanityos_tools.json, and two things added by
/// hand. Nothing of this computer's stores, registry or Start menu is read, and nothing is started
/// (a test build's launcher only records).
struct AppsSnapshot {
    games: crate::games::fixtures::AllFixture,
    programs: crate::gui::pages::apps::programs_tests::Fixture,
    _scratch: humanity_core::test_temp::TempPath,
    added: Vec<crate::games::AddedApp>,
}

fn apps_snapshot(tag: &str) -> AppsSnapshot {
    use crate::games::AddedApp;
    let games = crate::games::fixtures::all(&format!("{tag}_games"));
    let programs = crate::gui::pages::apps::programs_tests::fixture(&format!("{tag}_programs"));
    let scratch = humanity_core::test_temp::dir(&format!("{tag}_added"));
    let df = scratch.join("Dwarf Fortress").join("Dwarf Fortress.exe");
    std::fs::create_dir_all(df.parent().unwrap()).unwrap();
    std::fs::write(&df, "x").unwrap();
    std::fs::create_dir_all(scratch.join("Old Racer")).unwrap();
    let racer = scratch.join("Old Racer").join("racer.exe");
    let shots = games.steam.root.join("userdata").join(crate::games::fixtures::ACCOUNT.to_string()).join("760").join("remote").join("1000010").join("screenshots");
    for (name, tint) in [("20260920120000_1.jpg", [120, 90, 160]), ("20260919120000_1.jpg", [40, 120, 150]), ("20260918120000_1.jpg", [160, 140, 60])] {
        crate::games::fixtures::screenshot_jpeg(&shots.join(name), tint);
    }
    #[cfg(windows)]
    if let Ok(root) = std::env::var("SystemRoot") {
        let root = std::path::PathBuf::from(root);
        let _ = std::fs::copy(root.join("explorer.exe"), games.gog.forge.join("bin").join("forge.exe"));
        let _ = std::fs::copy(root.join("explorer.exe"), &programs.gimp);
        let _ = std::fs::copy(root.join("System32").join("notepad.exe"), &programs.notepad);
        if let Some(steam) = &programs.sources.steam_root {
            let _ = std::fs::copy(root.join("System32").join("calc.exe"), steam.join("steamapps").join("common").join("Blender").join("blender.exe"));
        }
    }
    let added = vec![AddedApp { name: "Dwarf Fortress Classic".into(), exe: df }, AddedApp { name: "Old Racer".into(), exe: racer }];
    AppsSnapshot { games, programs, _scratch: scratch, added }
}

/// Fill `state` from the snapshot's fixtures (once), read them now, and wait for the pictures
/// thumbnails' own workers read, at the sizes the page draws them.
fn apps_fill(ctx: &egui::Context, state: &mut GuiState, fx: &AppsSnapshot, view: crate::gui::pages::apps::View) {
    use crate::gui::pages::apps;
    use crate::gui::widgets::thumbnails;
    if state.tools.apps.games.found.is_some() {
        return;
    }
    state.tools.apps.games.sources = apps::games::Where::These(fx.games.sources());
    state.tools.apps.programs.sources = apps::programs::Where::These(fx.programs.sources.clone());
    state.tools.external_catalog = crate::gui::load_external_catalog(std::path::Path::new("data"));
    state.tools.apps.own_tools = apps::own_tools::shipped();
    state.prefs.settings.apps_added = fx.added.clone();
    state.prefs.settings.apps_view = view;
    apps::read_now(state);
    let mut wanted = Vec::new();
    for p in state.tools.apps.own_tools.iter().filter_map(|t| t.picture_path()) {
        wanted.extend([256.0, 512.0, 1024.0].map(|across| (p.clone(), across)));
    }
    for g in &state.tools.apps.games.all {
        let art = &g.details.art;
        for p in [&art.cover, &art.hero, &art.logo].into_iter().flatten() {
            for px in [128.0, 256.0, 512.0] {
                wanted.push((p.clone(), px));
            }
        }
        for s in g.details.screenshots.iter().flat_map(|s| s.shots.iter()) {
            let small = s.thumb.clone().unwrap_or_else(|| s.path.clone());
            wanted.push((small.clone(), 128.0));
            wanted.push((small, 256.0));
        }
    }
    for _ in 0..300 {
        let ready = wanted.iter().filter(|(p, px)| thumbnails::get(ctx, p, *px).is_some() || thumbnails::failed(ctx, p, *px)).count();
        if ready == wanted.len() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// The Apps page (2026-10-19, pages/apps.rs; the Games library and the Tools page made one), in its
/// Grid: the toolbar (search, sort, Grid or List, a chip per part with its count, only what is on
/// this computer), then its six parts each under its band, in its colour and with its name: RED
/// Games (Steam's cached pictures on Orbital Farmstead, Old Lighthouse and Deep Rover, the others
/// on their plain covers, each name drawn once; a pill per store; that HumanityOS is not affiliated
/// with the stores; the Epic covers switch, off), GREEN HumanityOS tools (each with its page's mark
/// and Open), BLUE Other programs (GIMP, Notepad++ and Blender with their own icons and Launch,
/// DaVinci Resolve with no program to start in this fixture, Install on each program winget has
/// (2026-10-20), Download or Open website on the rest; the safety line and the not-affiliated
/// line), CYAN Help (its line, which says to call the emergency number first) and MAGENTA Services
/// (each narrowed to one category, Emergency and Water, so every part fits), YELLOW Added by you
/// (Launch, and Add a program on its band). "How this page works" is closed, by the heading
/// (2026-10-20: the lines about the stores and the pictures, with their Whys, are in it; the
/// `apps_how` snapshot opens it). At the right, Orbital Farmstead's details: its banner with its
/// lettering, Play, Open in Steam and Show in folder, its numbers, achievements, screenshots, mods
/// and links.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_apps() {
    use crate::gui::pages::apps;
    let fx = apps_snapshot("snapshot_apps");
    render_page_png("apps", 1440, 3800, |ctx, theme, state| {
        if state.tools.apps.games.found.is_none() {
            // Help and Services narrowed to one category each (Emergency, Water), so every part fits.
            apps_fill(ctx, state, &fx, apps::View { shown_as: apps::Layout::Grid, help_category: Some("emergency".into()), services_category: Some("water".into()), ..apps::View::default() });
            state.tools.apps.selected = Some(apps::Picked::Game(crate::games::Store::Steam, "1000010".into()));
        }
        apps::draw(ctx, theme, state);
    });
}

/// The Apps page as it opens (2026-12-24): one list, A to Z, under its headings; `name`'s details;
/// and this computer (an invented one, `this_computer::example`).
fn apps_list_picture(name: &str, width: u32, height: u32, picked: Option<&str>, view: crate::gui::pages::apps::View) {
    apps_list_picture_at(name, width, height, crate::gui::font_size::DEFAULT_PERCENT, picked, view);
}

/// [`apps_list_picture`] at a size of everything.
fn apps_list_picture_at(name: &str, width: u32, height: u32, percent: f32, picked: Option<&str>, view: crate::gui::pages::apps::View) {
    use crate::gui::pages::apps;
    let fx = apps_snapshot(name);
    render_page_png_at(name, width, height, percent, |ctx, theme, state| {
        if state.tools.apps.games.found.is_none() {
            apps_fill(ctx, state, &fx, view.clone());
            state.tools.apps.selected = picked.map(|p| {
                let ours = state.tools.apps.own_tools.iter().position(|t| t.name == p).map(apps::Picked::Tool);
                let entry = || state.tools.external_catalog.iter().position(|e| e.name == p).map(apps::Picked::Entry);
                ours.or_else(entry).unwrap_or_else(|| apps::Picked::Game(crate::games::Store::Steam, p.into()))
            });
        }
        apps::draw(ctx, theme, state);
    });
}

/// The list at 1920 x 1080 with a program picked whose maker says what it needs (Krita): the four
/// headings in sight, GIMP and the rest of this computer's apps in the middle part, Krita's details
/// with Install, and beside this computer's memory that it is enough.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_apps_list() {
    apps_list_picture("apps_list", 1920, 1080, Some("Krita"), Default::default());
}

/// The same with a game picked (Orbital Farmstead), and the websites' heading opened.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_apps_list_game() {
    apps_list_picture("apps_list_game", 1920, 1080, Some("1000010"), Default::default());
}

/// OUR OWN GAME PICKED (2026-12-24, "At the top of the list so it's always easy to find"): the first row,
/// its picture, Play and its pages; and each heading's color down its rows.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_apps_list_universe() {
    apps_list_picture("apps_list_universe", 1920, 1080, Some("Project Universe"), Default::default());
}

/// THE PAGE ON A LARGE SCREEN, 2560 x 1440, as it comes and with everything twice the size: at 200% it is
/// laid out in the 1280 x 720 points that are left.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_apps_large_screen() {
    for percent in [100.0, 200.0] {
        apps_list_picture_at(&format!("apps_large_screen_{percent}"), 2560, 1440, percent, Some("Project Universe"), Default::default());
    }
}

/// Nothing picked, on a phone's width: the list alone.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_apps_list_narrow() {
    apps_list_picture("apps_list_narrow", 412, 915, None, Default::default());
}

/// The websites' heading opened and nothing picked: how the page works in the middle.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_apps_list_websites() {
    let view = crate::gui::pages::apps::View { folded: Vec::new(), ..Default::default() };
    apps_list_picture("apps_list_websites", 1920, 1080, None, view);
}

/// The Apps page with "How this page works" open (2026-10-20, widgets/how_it_works.rs): under the
/// heading, the box of the parts' explanations, word for word, each under its part's name and
/// colour: the games' (the stores' terms with its Why, the covers and logos with its Why, what is
/// never done by itself), the other programs' (where they come from with its Why, how what is
/// installed is found) and Services'; then the toolbar and the parts as in `apps`.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_apps_how() {
    use crate::gui::pages::apps;
    let fx = apps_snapshot("snapshot_apps_how");
    render_page_png("apps_how", 1440, 1300, |ctx, theme, state| {
        if state.tools.apps.games.found.is_none() {
            apps_fill(ctx, state, &fx, apps::View { shown_as: apps::Layout::Grid, help_category: Some("emergency".into()), services_category: Some("water".into()), ..apps::View::default() });
            state.prefs.settings.apps_how_open = true;
        }
        apps::draw(ctx, theme, state);
    });
}

/// The Apps page narrowed to its cyan Help (2026-10-19): the Help chip chosen, its band in cyan with
/// its name, its categories (Health, Mental Health, Emergency, Legal), its tiles with Open website
/// and each one's website, and its line ("in danger, call your local emergency number first"). At
/// the right, the 988 Lifeline's details: its description, Open website, and its website.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_apps_help() {
    use crate::gui::pages::apps;
    let fx = apps_snapshot("snapshot_apps_help");
    render_page_png("apps_help", 1440, 1300, |ctx, theme, state| {
        if state.tools.apps.games.found.is_none() {
            apps_fill(ctx, state, &fx, apps::View { shown_as: apps::Layout::Grid, section: Some(apps::Section::Help), ..apps::View::default() });
            state.tools.apps.selected = state.tools.external_catalog.iter().position(|e| e.name == "988 Lifeline").map(apps::Picked::Entry);
        }
        apps::draw(ctx, theme, state);
    });
}

/// The item the item-page and Edit snapshots show, put there by `by` (key, name): a 1:1 model of a
/// contact staff in Fire flow arts, with a description of two lines, an added file (its textures),
/// a cover picture, counts, CC BY 4.0, offered for the game and featured in its category. Built on
/// lane 1D's test fixture (files/item_tests.rs `rich_item`), whose licences are the shared fixture's.
fn media_snapshot_item(by: (&str, &str)) -> crate::gui::pages::files::api::Item {
    use crate::gui::pages::files::api::{Featured, Item, ItemFile};
    use crate::gui::pages::files::item_view::item_tests::rich_item;
    let own = ItemFile { file: 0, filename: "7_contact_staff.glb".into(), original_name: "contact_staff.glb".into(), kind: "model".into(), size_bytes: 2_400_000, url: "/uploads/7_contact_staff.glb".into() };
    let added = ItemFile { file: 1, filename: "8_staff_textures.zip".into(), original_name: "staff_textures.zip".into(), kind: "file".into(), size_bytes: 4_100_000, url: "/uploads/8_staff_textures.zip".into() };
    let cover = ItemFile { file: 2, filename: "9_cover.png".into(), original_name: "cover.png".into(), kind: "picture".into(), size_bytes: 180_000, url: "/uploads/9_cover.png".into() };
    Item {
        url: own.url.clone(),
        stored: own.filename.clone(),
        original_name: own.original_name.clone(),
        title: "Contact staff, 1.5 m".into(),
        description: "A 1:1 model of my contact staff: aluminium core, a wick at each end.\nThe zip holds the textures. Print it at full size to check the grip before you buy one.".into(),
        size_bytes: own.size_bytes,
        total_bytes: own.size_bytes + added.size_bytes + cover.size_bytes,
        file_count: 2,
        files: vec![own, added],
        cover: Some(cover),
        project_use: true,
        featured: Featured::Category,
        ..rich_item(by)
    }
}

/// An app on the test server showing `item` and the demo page's items, with the shared fixture's
/// licences, two categories and two content labels, signed in as "me" (an admin when `admin`), and
/// `item`'s page open over the Media page. The cover picture is put in the image cache, so nothing
/// is fetched; a cover from someone who is not a friend is shown as if its press was made.
fn media_item_state(item: &crate::gui::pages::files::api::Item, admin: bool) -> GuiState {
    use crate::gui::pages::files::{self as media, api, item_view, tests as fixture};
    use crate::gui::pages::files::item_view::item_tests::{answer_of, page_on};
    let mut items = vec![item.clone()];
    items.extend(fixture::demo_answer().items);
    let mut answer = answer_of(items);
    answer.labels = vec![
        api::Label { id: "flashing".into(), label: "Flashing lights".into(), desc: "Fast flashing or strobing light".into() },
        api::Label { id: "spoiler".into(), label: "Spoiler".into(), desc: "Shows the ending".into() },
    ];
    let mut state = page_on(fixture::SERVER, answer, "tok");
    state.tools.files.featured = state.tools.files.list.items.iter().filter(|i| i.featured == api::Featured::Main).cloned().collect();
    if admin {
        state.chat.chat_users.push(crate::gui::ChatUser { name: "Me".into(), public_key: "me".into(), role: "admin".into(), status: String::new() });
    }
    let base = media::base_of(&state);
    state.chat.image_cache.allow(&api::file_url(&base, item));
    state.tools.files.item = Some(item_view::ItemPage { id: item.id, item: Some(item.clone()), ..Default::default() });
    state
}

/// An item shown in the panes (Media round 5, pages/files/item_view.rs; in the three panes since
/// 2026-10-19), as an admin sees someone else's item on an ordinary window: its cover in the middle
/// with View in 3D and Download, and on the right the title, "by Ann in Fire flow arts" with
/// "Featured in its category", the counts, Edit, Copy link, Pick, Keep, Report, Remove item and the
/// admins' Feature choice, the whole two-line description, the licence by name with the server's
/// own line for it and "Offered for the game", and the files (the model, its textures, the cover)
/// each with Download.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_files_item() {
    use crate::gui::pages::files as media;
    let item = media_snapshot_item(("k2", "Ann"));
    render_page_png("files_item", 1280, 1150, |ctx, theme, state| {
        if state.tools.files.server.is_empty() {
            *state = media_item_state(&item, true);
        }
        let key = format!("{}/uploads/9_cover.png", media::tests::SERVER);
        if state.chat.image_cache.get_texture(&key).is_none() {
            state.chat.image_cache.insert_for_test(ctx, &key, &files_snapshot_png()).expect("the cover decodes");
        }
        media::draw(ctx, theme, state);
    });
}

/// An item's edit form (Media round 5, pages/files/edit.rs; in place of its details since
/// 2026-10-19), as its uploader sees it on an ordinary window: the title, the category with its
/// description, the description, the two content labels, Public or Members only, the licence (CC BY
/// 4.0) with the server's line for it, its warning that a Creative Commons licence cannot be taken
/// back, and "Offer this for the game" ticked, the hosting paragraph in the server's words, the
/// files each with Rename and Remove (the model too, its row "main file": BUG-250) and the cover, and Use as cover
/// on the photo added to it, Add a file and Replace the cover picture (the form scrolls to them),
/// then Save and Cancel at the pane's foot.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_files_edit() {
    use crate::gui::pages::files::{self as media, edit::EditForm};
    let mut item = media_snapshot_item(("me", "You"));
    // A photo added among its files, which can become the cover (2026-10-17).
    item.files.push(crate::gui::pages::files::api::ItemFile { file: 3, filename: "10_grip.png".into(), original_name: "grip.png".into(), kind: "picture".into(), size_bytes: 412_000, url: "/uploads/10_grip.png".into() });
    item.file_count = 3;
    render_page_png("files_edit", 1280, 1120, |ctx, theme, state| {
        if state.tools.files.server.is_empty() {
            *state = media_item_state(&item, false);
            if let Some(page) = state.tools.files.item.as_mut() {
                page.edit = Some(EditForm::of(&item));
            }
        }
        let key = format!("{}/uploads/9_cover.png", media::tests::SERVER);
        if state.chat.image_cache.get_texture(&key).is_none() {
            state.chat.image_cache.insert_for_test(ctx, &key, &files_snapshot_png()).expect("the cover decodes");
        }
        media::draw(ctx, theme, state);
    });
}

/// A made-up landscape for the Media snapshots (2026-10-19): an evening sky over three ridges and a
/// low sun, `w` by `h`. Drawn by arithmetic: nothing recorded or downloaded.
fn media_snapshot_landscape(w: u32, h: u32) -> Vec<u8> {
    let img = image::RgbaImage::from_fn(w, h, |x, y| {
        let (fx, fy) = (x as f32 / w as f32, y as f32 / h as f32);
        // The sky, deep blue at the top to orange at the horizon.
        let t = (fy / 0.62).min(1.0);
        let mut c = [24.0 + t * 226.0, 36.0 + t * 120.0, 92.0 - t * 30.0];
        // The sun, low on the right, with a soft glow.
        let (dx, dy) = ((fx - 0.68) * w as f32 / h as f32, fy - 0.5);
        let d = (dx * dx + dy * dy).sqrt();
        if d < 0.07 {
            c = [255.0, 236.0, 190.0];
        } else if d < 0.3 {
            let g = 1.0 - (d - 0.07) / 0.23;
            c = [c[0] + (255.0 - c[0]) * g * 0.5, c[1] + (200.0 - c[1]) * g * 0.4, c[2] * (1.0 - g * 0.3)];
        }
        // Three ridges, nearer ones darker.
        for (i, (base, amp, freq, shade)) in [(0.6, 0.05, 7.0, 0.55), (0.7, 0.06, 4.0, 0.35), (0.82, 0.05, 2.5, 0.18)].iter().enumerate() {
            let ridge = base + amp * (fx * freq + i as f32).sin() + amp * 0.4 * (fx * freq * 3.1).cos();
            if fy > ridge {
                c = [c[0] * shade * 0.6 + 20.0, c[1] * shade * 0.7 + 18.0, c[2] * shade * 0.5 + 30.0];
            }
        }
        image::Rgba([c[0].clamp(0.0, 255.0) as u8, c[1].clamp(0.0, 255.0) as u8, c[2].clamp(0.0, 255.0) as u8, 255])
    });
    let mut out = Vec::new();
    image::DynamicImage::ImageRgba8(img).write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).expect("encode");
    out
}

/// A made-up song's waveform and spectrum for the sound snapshot: forty seconds of a drum on the
/// beat, a bass line and a melody, made by arithmetic and read by the same builder a real sound is
/// read by (widgets/waveform.rs `Builder`).
fn media_snapshot_song() -> crate::gui::widgets::waveform::Analysis {
    let rate = 22_050u32;
    let mut b = crate::gui::widgets::waveform::Builder::new(rate);
    let mut seed = 0x2545_f491u32;
    let notes = [220.0f32, 261.6, 293.7, 329.6, 392.0, 329.6, 293.7, 261.6];
    for n in 0..(rate * 40) {
        let t = n as f32 / rate as f32;
        // Louder in the middle of the song, quiet at its start and end.
        let shape = (std::f32::consts::PI * t / 40.0).sin().powf(0.6);
        let beat = t % 0.5;
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let noise = (seed as f32 / u32::MAX as f32) * 2.0 - 1.0;
        let drum = noise * (-beat * 18.0).exp() * 0.5 + (std::f32::consts::TAU * 60.0 * beat).sin() * (-beat * 9.0).exp() * 0.6;
        let bass = (std::f32::consts::TAU * notes[((t / 2.0) as usize) % 4] / 2.0 * t).sin() * 0.25;
        let note = notes[((t * 2.0) as usize) % notes.len()];
        let melody = (std::f32::consts::TAU * note * 2.0 * t).sin() * 0.18 * (1.0 - (t * 2.0).fract() * 0.7);
        let s = ((drum + bass + melody) * shape).clamp(-1.0, 1.0);
        b.push_frame(&[s, s * 0.9]);
    }
    b.finish()
}

/// The Media page's items for the three-pane snapshots: a landscape of your own (its picture
/// shows), the contact staff model with its cover, a song, and the demo page's items (a featured
/// video, a model, a picture labelled Spoiler, a stranger's picture that waits for a press).
fn media_snapshot_items() -> Vec<crate::gui::pages::files::api::Item> {
    use crate::gui::pages::files::api::{Item, ItemFile};
    use crate::gui::pages::files::tests as fixture;
    let landscape = Item {
        id: 21,
        title: "Dusk over the homestead".into(),
        description: "From the ridge behind the greenhouse, ten minutes before the sun went down.\nShot on the old phone; no filter.".into(),
        kind: "picture".into(),
        url: "/uploads/21_dusk.png".into(),
        stored: "21_dusk.png".into(),
        original_name: "dusk.png".into(),
        size_bytes: 2_800_000,
        total_bytes: 2_800_000,
        uploader_key: "me".into(),
        uploader_name: "You".into(),
        category_id: 1,
        category_name: "General".into(),
        visibility: "public".into(),
        picks: 7,
        views: 41,
        downloads: 5,
        licence: "cc_by_4".into(),
        published_at: 1_760_400_000_000,
        files: vec![ItemFile { file: 0, filename: "21_dusk.png".into(), original_name: "dusk.png".into(), kind: "picture".into(), size_bytes: 2_800_000, url: "/uploads/21_dusk.png".into() }],
        file_count: 1,
        ..Default::default()
    };
    let song = Item {
        id: 22,
        title: "Fire circle drums".into(),
        description: "Recorded at the solstice fire. Free to use for practice.".into(),
        kind: "file".into(),
        url: "/uploads/22_drums.mp3".into(),
        stored: "22_drums.mp3".into(),
        original_name: "fire-circle-drums.mp3".into(),
        size_bytes: 3_900_000,
        total_bytes: 3_900_000,
        uploader_key: "k2".into(),
        uploader_name: "Ann".into(),
        category_id: 2,
        category_name: "Fire flow arts".into(),
        visibility: "public".into(),
        picks: 12,
        views: 88,
        downloads: 19,
        licence: "cc_by_4".into(),
        published_at: 1_760_300_000_000,
        files: vec![ItemFile { file: 0, filename: "22_drums.mp3".into(), original_name: "fire-circle-drums.mp3".into(), kind: "file".into(), size_bytes: 3_900_000, url: "/uploads/22_drums.mp3".into() }],
        file_count: 1,
        ..Default::default()
    };
    let mut items = vec![landscape, media_snapshot_item(("k2", "Ann")), song];
    items.extend(fixture::demo_answer().items);
    items
}

/// An app on the test server showing the snapshot items, signed in as "me", with `selected` shown in
/// the panes (by its number), its picture and the staff's cover in the image cache.
fn media_panes_state(ctx: &egui::Context, selected: i64) -> GuiState {
    use crate::gui::pages::files::{self as media, api, item_view};
    use crate::gui::pages::files::item_view::item_tests::{answer_of, page_on};
    let mut answer = answer_of(media_snapshot_items());
    answer.labels = vec![api::Label { id: "spoiler".into(), label: "Spoiler".into(), desc: "Shows the ending".into() }];
    let mut state = page_on(media::tests::SERVER, answer, "tok");
    state.tools.files.featured = state.tools.files.list.items.iter().filter(|i| i.featured == api::Featured::Main).cloned().collect();
    // The staff's maker is a friend's press away: shown as if pressed, so its cover shows.
    let staff = state.tools.files.list.items.iter().find(|i| i.id == 7).cloned().unwrap();
    let base = media::base_of(&state);
    state.chat.image_cache.allow(&api::file_url(&base, &staff));
    let item = state.tools.files.list.items.iter().find(|i| i.id == selected).cloned().unwrap();
    item_view::open(&mut state, &item);
    media_snapshot_pictures(ctx, &mut state);
    state
}

/// The snapshot items' pictures, put in the image cache (nothing is fetched).
fn media_snapshot_pictures(ctx: &egui::Context, state: &mut GuiState) {
    let server = crate::gui::pages::files::tests::SERVER;
    for (key, bytes) in [(format!("{server}/uploads/21_dusk.png"), media_snapshot_landscape(1600, 1000)), (format!("{server}/uploads/9_cover.png"), media_snapshot_landscape(900, 600))] {
        if state.chat.image_cache.get_texture(&key).is_none() {
            state.chat.image_cache.insert_for_test(ctx, &key, &bytes).expect("the picture decodes");
        }
    }
}

/// THE MEDIA PAGE IN THREE PANES (2026-10-19, pages/files/panes.rs), on the operator's own monitor
/// (2560 by 1387): the list on the left (the featured shelf, the filters, every item as a row, the
/// one shown highlighted), a landscape of your own fitted to the middle pane with View full size
/// under it, and its details on the right (title, who and where, counts, the day, its buttons, the
/// description, the licence and its file).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_files_three_pane() {
    use crate::gui::pages::files as media;
    render_page_png("files_three_pane", 2560, 1387, |ctx, theme, state| {
        if state.tools.files.server.is_empty() {
            *state = media_panes_state(ctx, 21);
        }
        media_snapshot_pictures(ctx, state);
        media::draw(ctx, theme, state);
    });
}

/// THE FILES PAGE'S PLACES IN THE LAUNCHER'S RED, GREEN AND BLUE (2026-11-03, pages/files/places.rs)
/// on the operator's screen (2560 by 1440), Yours on 127.0.0.1:9 picked: at the top of the left
/// pane "Private, on this computer" in red over the HumanityOS folder and Your folders, "What you
/// share" in green over Yours on 127.0.0.1:9 (picked, edged in green) and Your shared files, "What
/// everyone shares" in blue over Shared on 127.0.0.1:9 and Shared files; under them only your own
/// items, with no featured shelf and no filters; your landscape fitted to the middle and its details
/// on the right. The operator: "R for private, B for servers."
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_files_places() {
    use crate::gui::pages::files as media;
    render_page_png("files_places", 2560, 1440, |ctx, theme, state| {
        if state.tools.files.server.is_empty() {
            *state = media_panes_state(ctx, 21);
            // Yours on <server>, its list already answered with your own items alone (so nothing is
            // asked of the network).
            state.tools.files.place = media::Place::Yours;
            state.tools.files.list_place = media::Place::Yours;
            let me = state.profile.profile_public_key.clone();
            state.tools.files.list.items.retain(|i| i.uploader_key == me);
        }
        media_snapshot_pictures(ctx, state);
        media::draw(ctx, theme, state);
    });
}

/// The same page on a window taller than it is wide (1100 by 1500): the list, the picture and its
/// details stacked top, middle and bottom.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_files_three_pane_tall() {
    use crate::gui::pages::files as media;
    render_page_png("files_three_pane_tall", 1100, 1500, |ctx, theme, state| {
        if state.tools.files.server.is_empty() {
            *state = media_panes_state(ctx, 21);
        }
        media_snapshot_pictures(ctx, state);
        media::draw(ctx, theme, state);
    });
}

/// A song on the Media page (2026-10-19, widgets/sound_view.rs and widgets/waveform.rs): the middle
/// pane holds its waveform, the first part played in the accent colour with the line where it is,
/// and the spectrum of that moment above it; Play, Start again, Mute and its time under it; its
/// details on the right.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_files_sound() {
    use crate::gui::pages::files as media;
    let song = media_snapshot_song();
    render_page_png("files_sound", 1920, 1080, |ctx, theme, state| {
        if state.tools.files.server.is_empty() {
            *state = media_panes_state(ctx, 22);
            if let Some(opened) = state.tools.files.open.as_mut() {
                opened.sound = crate::gui::widgets::sound_view::SoundView::with_analysis(song.clone(), 15.2);
                opened.sound.set_temp_for_test(std::env::temp_dir().join("HumanityOS-snapshot-not-a-real-copy.mp3"));
            }
        }
        media_snapshot_pictures(ctx, state);
        media::draw(ctx, theme, state);
    });
}

/// EDIT MODE IN PLACE (2026-10-19, pages/files/edit.rs `draw_in_place`), on the operator's monitor:
/// the right pane is the edit form, headed "Editing", its three parts in the chat sidebar's colours
/// (About it red, Who can see it green, Files blue) with the pane's border in the nav bar's moving
/// colours, Save and Cancel at its foot; the list and the item stay where they were.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_files_edit_in_place() {
    use crate::gui::pages::files::{self as media, edit::EditForm};
    render_page_png("files_edit_in_place", 2560, 1387, |ctx, theme, state| {
        if state.tools.files.server.is_empty() {
            *state = media_panes_state(ctx, 21);
            let item = state.tools.files.list.items.iter().find(|i| i.id == 21).cloned().unwrap();
            if let Some(page) = state.tools.files.item.as_mut() {
                page.edit = Some(EditForm::of(&item));
            }
        }
        media_snapshot_pictures(ctx, state);
        media::draw(ctx, theme, state);
    });
}

/// A Media item posted in chat, opened from its card (2026-10-19, item_view.rs `draw_window`): one
/// window over the chat holding the item to fit and its details side by side.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_files_item_window() {
    use crate::gui::pages::files::{self as media, item_view};
    render_page_png("files_item_window", 1600, 1000, |ctx, theme, state| {
        if state.tools.files.server.is_empty() {
            *state = media_panes_state(ctx, 7);
            state.tools.files.item = None;
            state.shell.active_page = crate::gui::GuiPage::Chat;
            let staff = state.tools.files.list.items.iter().find(|i| i.id == 7).cloned().unwrap();
            item_view::open_in_window(state, &staff);
        }
        media_snapshot_pictures(ctx, state);
        media::draw_item_window(ctx, theme, state);
    });
}

/// The server strip on the Media page (Media round 5, pages/server_strip.rs): under the top menu,
/// across the whole width, "United Humanity  127.0.0.1:9" (the name this person saved the server
/// under, then its host) with its dot, and Switch at the right with its list open: the two saved
/// servers, the current one marked, and Manage servers. Drawn the way the app draws it: the top
/// menu first (lib.rs), then `dispatch::draw_tool_page`, which adds the strip before the page.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_server_strip_media() {
    use crate::gui::pages::files::tests as fixture;
    render_page_png("server_strip_media", 1280, 900, |ctx, theme, state| {
        if state.tools.files.server.is_empty() {
            *state = fixture::page_state(fixture::demo_answer(), true);
            state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
            state.shell.active_page = crate::gui::GuiPage::Files;
            let saved = |name: &str, url: &str| crate::gui::ChatServer {
                name: name.to_string(),
                channels: Vec::new(),
                voice_channels: Vec::new(),
                id: format!("srv_{url}"),
                url: url.to_string(),
                connected: false,
            };
            state.chat.chat_servers = vec![saved("United Humanity", fixture::SERVER), saved("Fire Disciples", "https://fire-disciples.example")];
        }
        // Switch's list, open (server_strip.rs keeps that in egui's memory under this id).
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique("server_strip_open"), true));
        crate::gui::pages::escape_menu::draw_nav_bar(ctx, theme, state);
        crate::gui::dispatch::draw_tool_page(ctx, crate::gui::GuiPage::Files, theme, state);
    });
}

/// The app's frame as lib.rs draws it on a page: the top menu, then the bottom strip
/// (gui/bottom_strip.rs), then the page. The version is pinned to a plainly fake one, as the main
/// menu's snapshot pins its own, so the picture does not change with every release.
pub(crate) fn wip_strip_frame(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, page: crate::gui::GuiPage) {
    state.shell.active_page = page;
    crate::gui::pages::escape_menu::draw_nav_bar(ctx, theme, state);
    strip_box_tint(ctx, theme, state);
    crate::gui::dispatch::draw_tool_page(ctx, page, theme, state);
}

/// What the frame draws after the top menu and before the page (engine/frame_ui_run.rs): the bottom
/// strip at the pinned version, the chat box when open, and the four corners' tint round it.
pub(crate) fn strip_box_tint(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState) {
    crate::gui::bottom_strip::draw_for_version(ctx, theme, state, "0.0.0-snapshot");
    crate::gui::chat_box::draw(ctx, theme, state);
    crate::gui::pages::menu::corners::tint(ctx, theme, state);
}

/// The unfinished-software warning (docs/design/app-bottom-strip.md, rung 1): one amber line
/// across the bottom of every page, under the page, its words on the left with "warranty" marked
/// for the glossary, What this means and the version on the right.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_wip_strip() {
    render_page_png("wip_strip", 1280, 720, |ctx, theme, state| {
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Humanity);
    });
}

/// The same warning on a narrow window: the words wrap onto a second line rather than being cut
/// off, and the link and the version stay on the right.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_wip_strip_narrow() {
    render_page_png("wip_strip_narrow", 720, 520, |ctx, theme, state| {
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Humanity);
    });
}

/// The title screen carries the warning too: it is a menu page, not the first-person world.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_wip_strip_title() {
    crate::gui::pages::title::set_version_for_snapshot(Some("0.0.0-snapshot"));
    render_page_png("wip_strip_title", 1280, 720, |ctx, theme, state| {
        state.shell.active_page = crate::gui::GuiPage::Title;
        state.shell.onboarding_step = crate::gui::pages::title::language::STEP;
        crate::gui::bottom_strip::draw_for_version(ctx, theme, state, "0.0.0-snapshot");
        crate::gui::pages::title::draw(ctx, theme, state);
    });
    crate::gui::pages::title::set_version_for_snapshot(None);
}

/// The chat box (docs/design/navigation-redesign.md 13.17, gui/chat_box.rs) open over the Inventory
/// page with the two rows, signed in to a server, `width` wide; the check refuses a picture without
/// the box's Open in Chat.
fn chat_box_snapshot(name: &str, width: f32) {
    render_page_png_checked(
        name,
        1280,
        720,
        crate::gui::font_size::DEFAULT_PERCENT,
        move |ctx, theme, state| {
            state.chat.connected_server_url = "https://united-humanity.us".into();
            state.chat.chat_box.open = true;
            state.chat.chat_box.width = width;
            wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Avatar);
        },
        |_, out| {
            let words = humanity_core::i18n::t("chat_box.open_in_chat");
            crate::gui::screen_surface::find_text_in_shapes(&out.shapes, words).map(|_| ()).ok_or_else(|| format!("the box's {words:?} is not drawn"))
        },
    );
}

/// The chat box at its first size: the chat icon in its top-left corner, Rooms, the conversation's
/// name, Open in Chat, the conversation and the box to type in, standing on the warning at the
/// window's right edge.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_box() {
    chat_box_snapshot("chat_box", crate::gui::chat_box::DEFAULT_WIDTH);
}

/// The chat box dragged wide: the rooms list beside the conversation.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_box_wide() {
    chat_box_snapshot("chat_box_wide", 760.0);
}

/// Where What this means leads: the Library open on the page about the warning, the strip still
/// under it.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_wip_details() {
    render_page_png("wip_details", 1280, 900, |ctx, theme, state| {
        assert!(
            crate::gui::pages::library::show_doc(state, crate::gui::bottom_strip::DETAILS_SLUG),
            "the Library does not ship the warning's page; run node scripts/build-library.js"
        );
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Library);
    });
}

/// The windows over a page stand on the warning (2026-10-30): the first-minutes tour card at the
/// bottom right and a toast at the bottom centre, both above the strip, not over it.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_wip_strip_windows() {
    render_page_png("wip_strip_windows", 1280, 720, |ctx, theme, state| {
        state.shell.onboarding_complete = true;
        if !state.shell.first_minutes.showing() {
            state.shell.first_minutes.start();
        }
        if state.shell.toasts.is_empty() && state.shell.pending_toasts.is_empty() {
            state.shell.pending_toasts.push(("Saved".into(), crate::gui::ToastKind::Success));
        }
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Humanity);
        crate::gui::widgets::draw_toasts(ctx, theme, state);
        crate::gui::first_minutes::draw(ctx, theme, state);
    });
}

/// What this means during the first-run setup (2026-10-30): the same page in a window over the
/// setup, never the Library page (which carries the top menu, a way out of the setup).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_wip_details_setup() {
    crate::gui::pages::title::set_version_for_snapshot(Some("0.0.0-snapshot"));
    render_page_png("wip_details_setup", 1280, 900, |ctx, theme, state| {
        state.shell.active_page = crate::gui::GuiPage::Title;
        state.shell.onboarding_complete = false;
        state.shell.onboarding_step = crate::gui::pages::title::language::STEP;
        crate::gui::bottom_strip::open_details_for_snapshot(ctx, state);
        crate::gui::bottom_strip::draw_for_version(ctx, theme, state, "0.0.0-snapshot");
        crate::gui::pages::title::draw(ctx, theme, state);
        // As lib.rs ends each frame: without it the window opened stood behind the card in the picture.
        crate::gui::layers::arrange(ctx);
    });
    crate::gui::pages::title::set_version_for_snapshot(None);
}

/// A mute of the snapshot's version, for the snapshots below: this session's, so no date is in the
/// picture (a day's would print tomorrow's date, a new picture every day).
fn wip_session_mute(version: &str) -> Option<crate::gui::bottom_strip::WipMute> {
    Some(crate::gui::bottom_strip::WipMute { until: None, version: version.into() })
}

/// The warning muted (2026-11-02, docs/design/app-bottom-strip.md section 3.5): the same page as
/// `wip_strip`, the bar gone and its room given back to the page.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_wip_strip_muted() {
    render_page_png("wip_strip_muted", 1280, 720, |ctx, theme, state| {
        state.calls.wip_mute = wip_session_mute("0.0.0-snapshot");
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Humanity);
    });
}

/// The bar's Mute, open: its choices (this session, one day, one week) in a menu above the bar.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_wip_mute_menu() {
    render_page_png("wip_mute_menu", 1280, 720, |ctx, theme, state| {
        state.shell.onboarding_complete = true;
        crate::gui::bottom_strip::mute::open_menu_for_snapshot(ctx);
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Humanity);
    });
}

/// The title screen while muted: it shows the bar anyway (the operator, 2026-11-02: "It should stay
/// on the title. I think it helps keep it honest."), its Mute reading Muted, the menu open on until
/// when and Show it again.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_wip_strip_title_muted() {
    crate::gui::pages::title::set_version_for_snapshot(Some("0.0.0-snapshot"));
    render_page_png("wip_strip_title_muted", 1280, 720, |ctx, theme, state| {
        state.shell.active_page = crate::gui::GuiPage::Title;
        state.shell.onboarding_complete = true;
        state.calls.wip_mute = wip_session_mute("0.0.0-snapshot");
        crate::gui::bottom_strip::mute::open_menu_for_snapshot(ctx);
        crate::gui::bottom_strip::draw_for_version(ctx, theme, state, "0.0.0-snapshot");
        crate::gui::pages::title::draw(ctx, theme, state);
    });
    crate::gui::pages::title::set_version_for_snapshot(None);
}

/// Settings > Notifications with the warning muted: at the end of its Muted card, the warning's row
/// says until when, with Show it again (the whole page, as `notification_settings` draws it).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_wip_mute_settings() {
    render_page_png("wip_mute_settings", 960, 2000, |ctx, theme, state| {
        state.calls.wip_mute = wip_session_mute(crate::gui::VERSION);
        settings_panel(ctx, theme, state, crate::gui::pages::settings::draw_notifications_content);
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_nav_bar_wrapped() {
    // Narrow width (v0.859): the top menu must not clip its buttons off the right edge. Until
    // navigation rung 2 (2026-11-03) it wrapped them into extra rows; since then the primary row
    // shows what fits in order and puts the rest under More, never a third row. 720 points is too
    // narrow for all eight categories, so this shows More (on the Chat page, Chat's row under it).
    render_page_png("nav_bar_wrapped", 720, 200, |ctx, theme, state| {
        state.shell.active_page = crate::gui::GuiPage::Chat;
        crate::gui::pages::escape_menu::draw_nav_bar(ctx, theme, state);
    });
}

/// The whole top menu, as it reads on the operator's 2000-point-wide window
/// (docs/design/top-menu-and-game-pages.md, section 1: every button, in order and colour): since
/// navigation rung 2 (2026-11-03) its two rows, the eight categories and Humanity's row under them.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_nav_bar_full() {
    render_page_png("nav_bar_full", 2000, 100, |ctx, theme, state| {
        state.shell.active_page = crate::gui::GuiPage::Humanity;
        crate::gui::pages::escape_menu::draw_nav_bar(ctx, theme, state);
    });
}

/// The app's frame (the top row, the bottom strip, the page) on Settings > Look and language at a Font
/// Size (BUG-225, gui/font_size.rs), in a `w` x `h` PIXEL window: the page scrolled to its
/// Basics section, where the setting itself is.
fn settings_basics_at(name: &str, w: u32, h: u32, percent: f32) {
    render_page_png_at(name, w, h, percent, |ctx, theme, state| {
        ctx.all_styles_mut(|s| s.scroll_animation = egui::style::ScrollAnimation::none());
        state.prefs.settings.scroll_to_section = Some(crate::gui::SettingsCategory::Basics);
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Settings);
    });
}

// Settings > Look and language on the operator's 2560 by 1440 screen at 100%, 150% and 200% (BUG-225):
// everything grows together, the top row and the bottom strip with the page.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_settings_basics_100() {
    settings_basics_at("settings_basics_100", 2560, 1440, 100.0);
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_settings_basics_150() {
    settings_basics_at("settings_basics_150", 2560, 1440, 150.0);
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_settings_basics_200() {
    settings_basics_at("settings_basics_200", 2560, 1440, 200.0);
}

// Today's single top row at 150% and 200% in the app's restored 1280 by 720 window (853 and 640
// points across): how it wraps until the double menu's More (docs/design/navigation.md rung 2).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_top_row_150_at_720() {
    settings_basics_at("top_row_150_at_720", 1280, 720, 150.0);
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_top_row_200_at_720() {
    settings_basics_at("top_row_200_at_720", 1280, 720, 200.0);
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_toast() {
    // The confirmation toast that fires on save (v0.861). Push one, render it.
    render_page_png("toast", 700, 320, |ctx, theme, state| {
        // Push on the FIRST frame only: the closure runs once per rendered
        // frame, and pushing every frame stacked a second copy once the
        // harness began rendering three frames instead of two.
        if state.shell.toasts.is_empty() {
            let now = ctx.input(|i| i.time);
            state.toast("Theme saved", crate::gui::ToastKind::Success, now);
        }
        crate::gui::widgets::draw_toasts(ctx, theme, state);
    });
}

/// The pop-up notices out from under the bell (navigation-redesign.md 13.27, 2026-12-23), one of each kind on
/// the TV, and a long one under the bar.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_toasts_beside_bell() {
    for (name, w, h, long) in [("toasts_beside_bell", 2560, 1440, false), ("toasts_beside_bell_long", 1280, 720, true)] {
        render_page_png(name, w, h, |ctx, theme, state| {
            if state.shell.toasts.is_empty() {
                let created = ctx.input(|i| i.time) - 1.0;
                let mut say = |text: &str, kind| state.shell.toasts.push(crate::gui::Toast { text: text.to_string(), created, kind, life: 60.0 });
                if long {
                    say("The ship could not be rebuilt: data/ship/drums.ron, line 214, column 9: expected a number after \"radius\". It keeps the shape it had. Fix the line in a text editor and save the file, and it is tried again at once.", crate::gui::ToastKind::Error);
                } else {
                    say("garden.png could not be read on this device any more (it was moved).", crate::gui::ToastKind::Error);
                    say("Pieces arrived: 3 of the 5 needed.", crate::gui::ToastKind::Info);
                }
                say("Theme saved", crate::gui::ToastKind::Success);
            }
            corners_frame(ctx, theme, state, None);
            crate::gui::widgets::draw_toasts(ctx, theme, state);
        });
    }
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_markdown_features() {
    // The markdown renderer's three v0.1305 behaviours, in one picture, because
    // the Library snapshot happens to open a document that exercises none of
    // them. Each block below renders WRONG under the old line-at-a-time
    // renderer: the paragraph would be four ragged one-line paragraphs, the
    // bullet would end at "that", and the table would be raw pipe text.
    // Mirrored by the web renderer's unit cases in web/shared/markdown.js.
    const SAMPLE: &str = "\
# Markdown features

A paragraph hard-wrapped in the source across
several lines, which markdown joins into one
paragraph, and **bold that spans a line
break** has to survive the join.

- A bullet whose text runs past the end of
  the first line and continues indented, which
  is how 42 of the 81 Library documents write.
- A short bullet.

| Material | Fails at | How |
|---|---|---|
| Epoxy matrix | 120 C | Softens |
| Kevlar | 450 C | Chars |
| Titanium | 1668 C | Melts |

> **Ratification history.** A multi-line block quote, which is how the
> Constitution separates House Manual editorial matter from constitutional
> text. Before v0.1305 this had no branch at all and the marker rendered
> as literal text.

A paragraph carrying a cross-reference to the
[self-hosting guide](/library#self-hosting) and another to
[the roadmap](/library#roadmap), which before v0.1306.9 printed their own
brackets and URLs on screen because the native reader had no link handling.

```bash
# This comment is NOT a heading. The renderer had no fence handling at all,
# so SELF-HOSTING.md drew 50 shell comments at title size and buried its
# real sections among them.
sudo certbot --nginx -d united-humanity.us
```

Closing paragraph after the table.";

    render_page_png("markdown_features", 760, 660, |_ctx, theme, _state| {
        _ctx.root_ui(|root| egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme.bg_panel()).inner_margin(16.0))
            .show(root, |ui| {
                let mut _link: Option<String> = None;
                crate::gui::widgets::markdown::render_markdown_linked(ui, theme, SAMPLE, &mut _link);
            }));
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_nav_bar_icon_only() {
    // Icon-only compact mode (v0.859): labels hidden, icons remain (the primary row's; the second
    // row is words only, navigation rung 2). On the Chat page, so Chat's row shows under it.
    render_page_png("nav_bar_icon_only", 720, 200, |ctx, theme, state| {
        state.shell.active_page = crate::gui::GuiPage::Chat;
        state.shell.nav.display = crate::gui::NavDisplayMode::IconOnly;
        crate::gui::pages::escape_menu::draw_nav_bar(ctx, theme, state);
    });
}

/// The file picker (widgets/file_browser.rs, 2026-10-17): Places, Favorites and This folder on
/// darker shades of the chat sidebar's section colours, over a dimmed page; two files ticked.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_file_picker() {
    use crate::gui::widgets::file_browser::{file_picker_modal, list_dir, FilePickerState};
    let dir = humanity_core::test_temp::dir("snapshot_picker");
    std::fs::create_dir_all(dir.join("photos")).unwrap();
    for (name, size) in [("bottleweight-top.stl", 121_000usize), ("Community Bottle Cutter - Middle.stl", 145_000), ("Fun Size - Base - Back.stl", 1_000_000), ("filament-shaper.glb", 300_000), ("assembly-notes.pdf", 302_000)] {
        std::fs::write(dir.join(name), vec![0u8; size]).unwrap();
    }
    crate::gui::widgets::file_picker_memory::with(|m| m.add_favorite(&dir));
    let mut picker = FilePickerState::new(&[], 500 * 1024 * 1024).with_pick_verb("Attach").multiple();
    picker.current_dir = dir.to_path_buf();
    picker.chosen = list_dir(&dir, &[]).into_iter().filter(|e| e.name.ends_with(".stl")).take(2).collect();
    let picker = std::cell::RefCell::new(picker);
    render_page_png("file_picker", 1100, 760, |ctx, theme, _state| {
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
            for i in 0..30 {
                ui.label(format!("A chat message behind the picker, line {i}"));
            }
        }));
        let _ = file_picker_modal(ctx, theme, &mut picker.borrow_mut(), "Attach files: choose one or more");
    });
}

// The file picker's Pictures view (2026-10-17, widgets/file_views.rs): three across, a folder,
// pictures with their own previews (read on workers while the frames run), a model and a document
// drawn as their types, every cell with its badge, two ticked.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_file_picker_pictures() {
    use crate::gui::widgets::file_browser::{file_picker_modal, list_dir, FilePickerState};
    let dir = humanity_core::test_temp::dir("snapshot_picker_pictures");
    std::fs::create_dir_all(dir.join("trips")).unwrap();
    for (i, name) in ["dawn.png", "noon.png", "dusk.png", "night.png"].iter().enumerate() {
        let tone = [40u8, 120, 200, 90][i];
        image::RgbaImage::from_fn(320, 200, |x, y| image::Rgba([(x as u8).wrapping_add(tone), (y as u8).wrapping_mul(2), 255 - tone, 255])).save(dir.join(name)).unwrap();
    }
    std::fs::write(dir.join("bracket.stl"), vec![0u8; 120_000]).unwrap();
    std::fs::write(dir.join("assembly-notes.pdf"), vec![0u8; 300_000]).unwrap();
    crate::gui::widgets::file_picker_memory::with(|m| {
        m.view = crate::gui::widgets::file_picker_memory::PickerView::Pictures;
        m.across = Some(3);
    });
    let mut picker = FilePickerState::new(&[], 500 * 1024 * 1024).with_pick_verb("Attach").multiple();
    picker.current_dir = dir.to_path_buf();
    picker.chosen = list_dir(&dir, &[]).into_iter().filter(|e| e.name == "noon.png" || e.name == "bracket.stl").collect();
    let picker = std::cell::RefCell::new(picker);
    render_page_png("file_picker_pictures", 1100, 860, |ctx, theme, _state| {
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |_ui| {}));
        let _ = file_picker_modal(ctx, theme, &mut picker.borrow_mut(), "Attach files: choose one or more");
        // The previews are read on workers: give them a moment between frames.
        std::thread::sleep(std::time::Duration::from_millis(40));
    });
}

// The upload window a drop opens (2026-10-17): Add to Media's three parts, "Also post in chat"
// ticked for the channel open in the chat with a favourite listed, and Upload in the nav bar's
// border. Built in memory; nothing is sent.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_files_upload_window() {
    let dir = humanity_core::test_temp::dir("snapshot_upload_window");
    let file = dir.join("bracket.stl");
    std::fs::write(&file, b"solid bracket
endsolid bracket
").unwrap();
    render_page_png("files_upload_window", 1100, 1000, |ctx, theme, state| {
        if !state.chat.chat_channels.iter().any(|c| c.id == "3d-printing") {
            state.chat.chat_channels.clear();
            for id in ["global", "3d-printing", "random"] {
                state.chat.chat_channels.push(crate::gui::ChatChannel { id: id.into(), name: id.into(), ..Default::default() });
            }
            state.chat.chat_active_channel = "global".into();
            // No list is asked of any server from a snapshot.
            state.tools.files.requested = true;
            crate::gui::pages::files::sync_server(state);
            state.tools.files.requested = true;
            let server = state.active_server();
            crate::gui::widgets::file_picker_memory::with(|m| m.toggle_post_favorite(&crate::gui::pages::files::post_key(&server, "3d-printing")));
            crate::gui::pages::files::upload_dropped(state, &[file.clone()], Some("global".into()));
            if let Some(form) = state.tools.files.form.as_mut() {
                form.title = "Bottle cutter bracket".into();
                form.description = "Holds the cutter steady on the bench.".into();
            }
        }
        crate::gui::pages::files::draw(ctx, theme, state);
    });
}

/// The 3D model viewer (docs/design/model-viewer.md) drawing the shared test cube: its 2x2
/// texture read with sharp pixels as the file asks, the studio lights, the fitted camera.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_model_viewer() {
    let bytes = std::fs::read(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/model-cube.glb")).expect("the cube fixture");
    let model = crate::gui::model_view::load::load("model-cube.glb", &bytes).expect("reads");
    let viewer = std::cell::RefCell::new(crate::gui::model_view::Viewer::with_model("model-cube.glb", model));
    render_page_png("model_viewer", 900, 640, |ctx, theme, _state| {
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| viewer.borrow_mut().show(ui, theme, 820.0)));
    });
}

/// The model inspector (docs/design/model-inspector.md, rung 1) on `rel` (under the repo), with
/// `rows` as its catalog boxes and the node `selected` chosen in its tree: the viewer's Inspect mode,
/// the panel beside the view.
fn model_inspector_viewer(rel: &str, rows: Vec<crate::gui::model_view::inspect::CatalogRow>, selected: Option<usize>) -> crate::gui::model_view::Viewer {
    use crate::gui::model_view::{inspect, load, Viewer};
    let repo = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
    let path = repo.join(rel);
    let bytes = std::fs::read(&path).expect("the model");
    let model = load::load_local(&path).expect("reads");
    let conventions = inspect::Conventions::parse(&std::fs::read_to_string(repo.join("data/models/inspect_conventions.json")).expect("conventions")).expect("parse");
    let ctx = inspect::Context { dir: path.parent().map(|p| p.to_path_buf()), physics: crate::assets::model_physics::ModelPhysics::beside(&path), catalog: rows, conventions, conventions_error: None };
    let name = path.file_name().unwrap().to_string_lossy().to_string();
    let insp = inspect::inspect(&name, &bytes, &model, &ctx);
    let mut viewer = Viewer::with_inspection(&name, model, insp);
    viewer.inspecting = true;
    viewer.look.selected = selected;
    viewer
}

/// The model inspector on the planted test model (scripts/gen-inspect-fixtures.js): the report with
/// its faults (the collision hull 1 m off, the muzzle pointing in, the door too small, the tilted
/// mount, the empty with no name and the one no convention names, the box it does not fit), the
/// node tree with the muzzle selected and named in the view, the origin's axes with up and front,
/// every empty's axes, the bounds, the catalog box (dashed) and the collision shapes as lines.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_model_inspector() {
    let row = crate::gui::model_view::inspect::CatalogRow { file: "test.ron".into(), id: "planted_wide".into(), label: "Planted".into(), shape: "box".into(), size: [2.0, 0.5, 1.0], model_yaw: 0.0 };
    let viewer = std::cell::RefCell::new(model_inspector_viewer("scripts/tests/fixtures/inspect/planted/planted.glb", vec![row], Some(3)));
    render_page_png("model_inspector", 1280, 760, |ctx, theme, _state| {
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| viewer.borrow_mut().show(ui, theme, 1240.0)));
    });
}

/// The model inspector on the home's double bed against its catalog row (data/machines/home.ron):
/// since the furniture fixes (2026-11-15) the row turns the model a quarter inside its box
/// (`model_yaw` 270, its head to the box's -X end) and its box is the model's own 2.04 x 1.73 m at
/// 0.68 m tall, so the dashed box lies round the model and the report says it fits. Before, the
/// 2.0 x 1.0 m box lay across the model (the mismatch the 2026-11-14 homestead fixes found by
/// walking into it).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_model_inspector_bed() {
    let repo = std::path::PathBuf::from(env!("HUMANITY_REPO_ROOT"));
    let home = humanity_systems::grow_machines::load_home(&repo.join("data/machines/home.ron")).expect("the home");
    let def = home.catalog.get("bed").expect("the bed row");
    let row = crate::gui::model_view::inspect::CatalogRow { file: "home.ron".into(), id: "bed".into(), label: def.label.clone(), shape: def.shape.clone(), size: [def.size.0, def.size.1, def.size.2], model_yaw: def.model_yaw };
    let viewer = std::cell::RefCell::new(model_inspector_viewer("assets/models/furniture/beddouble/beddouble.gltf", vec![row], None));
    render_page_png("model_inspector_bed", 1280, 760, |ctx, theme, _state| {
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| viewer.borrow_mut().show(ui, theme, 1240.0)));
    });
}

/// The model inspector on the home's bookshelf against its catalog row (data/machines/home.ron): its
/// box (0.91 x 0.57 m at 2.0 m tall since the furniture fixes, 2026-11-15) round the fitted model,
/// which the old 1.00 x 0.35 m box cut through, the back 0.22 m of the drawn shelf in the wall.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_model_inspector_bookshelf() {
    let repo = std::path::PathBuf::from(env!("HUMANITY_REPO_ROOT"));
    let home = humanity_systems::grow_machines::load_home(&repo.join("data/machines/home.ron")).expect("the home");
    let def = home.catalog.get("bookshelf").expect("the bookshelf row");
    let row = crate::gui::model_view::inspect::CatalogRow { file: "home.ron".into(), id: "bookshelf".into(), label: def.label.clone(), shape: def.shape.clone(), size: [def.size.0, def.size.1, def.size.2], model_yaw: def.model_yaw };
    let viewer = std::cell::RefCell::new(model_inspector_viewer("assets/models/furniture/bookcaseopen/bookcaseopen.gltf", vec![row], None));
    render_page_png("model_inspector_bookshelf", 1280, 760, |ctx, theme, _state| {
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| viewer.borrow_mut().show(ui, theme, 1240.0)));
    });
}

/// The chat's 3D window (View in 3D on a model's card, gui/model_view `draw_window`) on a short
/// window at size 175%, a long file name making the line under the view wrap: Close the 3D
/// view sits inside the window, the view given the height left (BUG-251; the operator saw the
/// button's lower half cut off by the window's bottom edge).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_model_window() {
    let bytes = std::fs::read(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/model-cube.glb")).expect("the cube fixture");
    let model = crate::gui::model_view::load::load("model-cube.glb", &bytes).expect("reads");
    let viewer = std::cell::RefCell::new(Some(crate::gui::model_view::Viewer::with_model("Samsung_A16_5g phone case, version 2.stl", model)));
    render_page_png_at("chat_model_window", 1280, 720, 175.0, |ctx, theme, _state| {
        crate::gui::model_view::draw_window(ctx, theme, &mut viewer.borrow_mut());
    });
}

/// An item's edit form in place (2026-10-19) with ONE file left (BUG-250): its main file's row,
/// "name, main file, size", has no Remove, and the line under it says why (an item needs one file:
/// remove the item, or add the new file first). The two-file form is `files_edit`, its main file
/// with Remove.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_files_edit_one_file() {
    use crate::gui::pages::files::{self as media, edit::EditForm};
    let mut item = media_snapshot_item(("me", "You"));
    item.files.truncate(1);
    item.file_count = 1;
    render_page_png("files_edit_one_file", 1280, 1120, |ctx, theme, state| {
        if state.tools.files.server.is_empty() {
            *state = media_item_state(&item, false);
            if let Some(page) = state.tools.files.item.as_mut() {
                page.edit = Some(EditForm::of(&item));
            }
        }
        let key = format!("{}/uploads/9_cover.png", media::tests::SERVER);
        if state.chat.image_cache.get_texture(&key).is_none() {
            state.chat.image_cache.insert_for_test(ctx, &key, &files_snapshot_png()).expect("the cover decodes");
        }
        media::draw(ctx, theme, state);
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_onboarding_words() {
    render_page_png("onboarding_words", 1280, 900, |ctx, theme, state| {
        // The window after Join WITH the in-place 24-word backup card open
        // (v0.673): a fixed seed makes the rendered words deterministic.
        state.shell.onboarding_complete = false;
        state.shell.onboarding_step = 3;
        state.profile.user_name = "Explorer".to_string();
        state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
        state.prefs.settings.seed_phrase_visible = true;
        crate::gui::pages::own_name::first_run::answered(state, serde_json::json!({ "refused": null }));
        crate::gui::pages::title::draw(ctx, theme, state);
    });
}

/// The card of a person one has turned to (2027-01-02, pages/person_card.rs), beside a grey stand-in for them: a visitor's, as a
/// moderator sees it; a friend's with what one could give them open; and a friend's on a phone, where it lies at the foot.
fn person_card_picture(name: &str, w: u32, h: u32, visitor: bool, choosing: bool) {
    use crate::gui::areas::world::{PersonCard, Stands};
    render_page_png(name, w, h, |ctx, theme, state| {
        let screen = ctx.content_rect();
        let half = 70.0 / screen.width();
        let stands = Stands { left: 0.5 - half, right: 0.5 + half, top: 0.25 };
        let at = egui::Rect::from_x_y_ranges(
            egui::Rangef::new(screen.width() * stands.left, screen.width() * stands.right),
            egui::Rangef::new(screen.height() * stands.top, screen.height()),
        );
        let under = crate::gui::layers::painter(ctx, egui::Id::unique("stand_in"), crate::gui::layers::Layer::Page);
        under.rect_filled(screen, 0.0, theme.bg_secondary());
        under.rect_filled(at, 60.0, theme.text_muted());
        let person = humanity_core::person::Person { who: "c0de".into(), name: Some("Vic".into()), key: Some("vic".into()), visitor };
        state.profile.profile_public_key = "me".into();
        state.chat.chat_users = vec![crate::gui::ChatUser { name: "Me".into(), public_key: "me".into(), role: "mod".into(), status: String::new() }];
        state.chat.chat_following_keys.insert("vic".into());
        state.chat.chat_followers.insert("vic".into());
        let carried = [("lettuce_seeds", "Lettuce Seeds", 5), ("purified_water", "Purified Water", 4), ("egg", "Egg", 6), ("trowel", "Trowel", 1), ("apple", "Apple", 8), ("canning_jar", "Canning Jar (pint)", 2)];
        state.world.inventory_items =
            carried.iter().map(|(id, name, n)| Some(crate::gui::GuiItemSlot { item_id: (*id).into(), name: (*name).into(), quantity: *n, wear: 0, quality: 0, age_s: 0.0 })).collect();
        state.world.giving.person = Some(PersonCard { person, stands: Some(stands), choosing, ..Default::default() });
        crate::gui::pages::person_card::draw(ctx, theme, state);
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_person_card() {
    person_card_picture("person_card", 1280, 720, true, false);
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_person_card_give() {
    person_card_picture("person_card_give", 1280, 720, false, true);
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_person_card_phone() {
    person_card_picture("person_card_phone", 412, 915, false, false);
}

/// The first window for somebody whose name is somebody else's here (2027-01-01): said under the box,
/// before an account is made (pages/own_name/first_run.rs).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_onboarding_name_taken() {
    render_page_png("onboarding_name_taken", 1280, 900, |ctx, theme, state| {
        state.shell.onboarding_complete = false;
        state.shell.onboarding_step = crate::gui::pages::title::language::STEP;
        state.profile.user_name = "Maria-Lopez".to_string();
        crate::gui::pages::own_name::first_run::answered(state, serde_json::json!({ "refused": "taken" }));
        crate::gui::pages::title::draw(ctx, theme, state);
    });
}

/// The window after Join (2027-01-01): where to go first, in three pictures, and the way to the 24 words.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_onboarding_where() {
    render_page_png("onboarding_where", 1280, 900, |ctx, theme, state| {
        state.shell.onboarding_complete = false;
        state.shell.onboarding_step = 3;
        state.profile.user_name = "Explorer".to_string();
        state.servers.server_connected = false;
        state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
        crate::gui::pages::title::draw(ctx, theme, state);
    });
}

/// The app's one window (2027-01-01): every language file by its own name, English chosen (a test build
/// reads no device language), the name, Join, and the lines under it.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_first_run_window() {
    render_page_png("first_run_window", 1280, 900, |ctx, theme, state| {
        state.shell.onboarding_complete = false;
        state.shell.onboarding_step = crate::gui::pages::title::language::STEP;
        crate::gui::pages::title::draw(ctx, theme, state);
    });
}

/// The worst first start there is (2027-01-01): a computer with no Chinese or Japanese letters of its own, no
/// internet, and the collection of them not here yet. First as it was before there was a small file of letters,
/// then with it: the first window, and bringing an account back in Chinese. A box panics in the last two.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_bare_computer_first_start() {
    let draw = |name: &str, small_file: bool, language: &str, step: u8| {
        humanity_core::i18n::set_language(language);
        render_page_png(name, 1280, 900, |ctx, theme, state| {
            crate::gui::fonts::as_on_a_bare_computer(ctx, small_file);
            state.shell.onboarding_complete = false;
            state.shell.onboarding_step = step;
            crate::gui::pages::title::draw(ctx, theme, state);
        });
        humanity_core::i18n::set_language("en");
    };
    draw("bare_first_start_zh_without_the_small_file", false, "zh", 2);
    draw("bare_first_start_languages", true, "en", crate::gui::pages::title::language::STEP);
    draw("bare_first_start_zh", true, "zh", 2);
}

/// The same on a phone held upright (412 x 915 points, drawn at 2x, its bars painted grey): each
/// language a finger-sized button, two to a row.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_first_run_window_phone() {
    render_page_png_covered("first_run_window_phone", PHONE_UPRIGHT.0, PHONE_UPRIGHT.1, 200.0, PHONE_BARS, |ctx, theme, state| {
        state.shell.active_page = crate::gui::GuiPage::Title;
        state.shell.onboarding_complete = false;
        state.shell.onboarding_step = crate::gui::pages::title::language::STEP;
        crate::gui::bottom_strip::draw_for_version(ctx, theme, state, "0.0.0-snapshot");
        crate::gui::pages::title::draw(ctx, theme, state);
    });
}

/// The first window's "What is protected, and what is not" (2026-12-08, gap F3): the Library's page
/// in a window over the setup, never the Library page itself.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_first_run_what_is_protected() {
    crate::gui::pages::title::set_version_for_snapshot(Some("0.0.0-snapshot"));
    render_page_png("first_run_what_is_protected", 1280, 900, |ctx, theme, state| {
        state.shell.active_page = crate::gui::GuiPage::Title;
        state.shell.onboarding_complete = false;
        state.shell.onboarding_step = crate::gui::pages::title::language::STEP;
        crate::gui::bottom_strip::open_library_doc(ctx, state, crate::gui::pages::title::PROTECTED_SLUG, "protected_page.body");
        crate::gui::bottom_strip::draw_for_version(ctx, theme, state, "0.0.0-snapshot");
        crate::gui::pages::title::draw(ctx, theme, state);
    });
    crate::gui::pages::title::set_version_for_snapshot(None);
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_votes() {
    render_page_png("votes", 1400, 1400, |ctx, theme, state| {
        votes_seed(state);
        crate::gui::pages::votes::draw(ctx, theme, state);
    });
    phone_snapshot_of("votes_phone", crate::gui::GuiPage::Votes, votes_seed);
}

/// Open questions (pages/votes_open.rs), as the server's owner sees them: two answers with their pictures, one in front
/// for 9 days, with the ten looks that wait for it under them, and the votes that are ready; then the ten looks, once
/// "Paint it" was decided.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_votes_open() {
    fn seed(state: &mut GuiState, decided: bool) {
        use crate::gui::pages::votes::ProposalView;
        use crate::gui::pages::votes_open::{Count, OpenView, Standing, VoteWords};
        if !state.governance.votes_proposals.is_empty() {
            return;
        }
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
        let words = VoteWords::load(&humanity_core::storage::data_dir());
        let asked = |name: &str, id: &str, people: &[u64], opens_at: i64| {
            let mut question = words.ready.iter().find(|v| v.id == name).unwrap().question.clone();
            question.ready_made = name.into();
            if !question.opens_after.is_empty() {
                question.opens_after = "first".into();
            }
            let choices: Vec<Count> = question.choices.iter().zip(people).map(|(c, n)| Count { id: c.id.clone(), people: *n }).collect();
            let most = people.iter().copied().max().unwrap_or(0);
            let leader = people.iter().position(|n| *n == most && most > 0).map(|i| question.choices[i].id.clone());
            ProposalView {
                id: id.into(),
                proposer_did: "did:hum:ExampleProposer".into(),
                proposal_type: "open_question".into(),
                scope: "local".into(),
                opens_at,
                closes_at: humanity_protocol::open_votes::NO_END,
                title: question.title.clone(),
                body: question.body.clone(),
                tally: None,
                open: Some(OpenView {
                    standing: Standing { vote_count: people.iter().sum(), choices, yours: leader.clone().unwrap_or_default(), decided: leader.clone().filter(|_| decided && id == "first"), leader, led_since: now - 9 * 86_400_000, opened_by: "Example".into(), lead_days: 30, min_voters: 10, ..Default::default() },
                    question,
                }),
            }
        };
        let days = now - 9 * 86_400_000;
        state.governance.votes_proposals = if decided {
            vec![asked("which-look", "second", &[4, 7, 2, 3, 1, 5, 6, 0, 2, 1], days), asked("plain-look", "first", &[6, 31], days)]
        } else {
            vec![asked("plain-look", "first", &[14, 6], days), asked("which-look", "second", &[], humanity_protocol::open_votes::NO_END)]
        };
        state.governance.votes_words = std::sync::Arc::new(words);
        state.governance.votes_may_open = true;
        state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
        state.servers.server_connected = true;
        state.governance.votes_fetched_for = state.servers.server_url.trim_end_matches('/').to_string();
    }
    /// Every picture read before the page is drawn, in each size it may be asked for.
    fn read_pictures(ctx: &egui::Context) {
        use crate::gui::widgets::thumbnails;
        let Ok(files) = std::fs::read_dir(humanity_core::storage::data_dir().join("governance/pictures")) else { return };
        let files: Vec<_> = files.flatten().map(|f| f.path()).collect();
        for _ in 0..500 {
            let read = files.iter().filter(|p| [256.0, 512.0, 1024.0].iter().all(|px| thumbnails::get(ctx, p, *px).is_some())).count();
            if read == files.len() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }
    for (name, decided, tall) in [("votes_open", false, 1900), ("votes_open_looks", true, 2600)] {
        render_page_png(name, 1400, tall, |ctx, theme, state| {
            seed(state, decided);
            read_pictures(ctx);
            crate::gui::pages::votes::draw(ctx, theme, state);
        });
    }
    phone_snapshot_of("votes_open_phone", crate::gui::GuiPage::Votes, |state| seed(state, false));
}

/// The pages with nothing in them yet (widgets/empty_page.rs): Votes asked its server, and nothing is open.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_votes_empty() {
    fn nothing_open(state: &mut GuiState) {
        state.servers.server_connected = true;
        state.governance.votes_fetched_for = state.servers.server_url.trim_end_matches('/').to_string();
    }
    render_page_png("votes_empty", 1280, 900, |ctx, theme, state| {
        nothing_open(state);
        crate::gui::pages::votes::draw(ctx, theme, state);
    });
    phone_snapshot_of("votes_empty_phone", crate::gui::GuiPage::Votes, nothing_open);
}

/// Two proposals and the form open, for [`snapshot_votes`].
fn votes_seed(state: &mut GuiState) {
    // Inject a representative feed: the page loads live data on a background
    // thread from the connected server, which a snapshot doesn't have, so
    // seed two proposals (one open with a tally, one closed + already voted)
    // and open the new-proposal form. Setting votes_fetched_for to the
    // current server suppresses the auto-fetch.
    if state.governance.votes_proposals.is_empty() {
        use crate::gui::pages::votes::{ProposalView, TallyView};
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        state.servers.server_connected = true;
        state.governance.votes_fetched_for = state.servers.server_url.trim_end_matches('/').to_string();
        state.governance.votes_show_propose = true;
        state.governance.votes_filter_tab = 1; // "All" so the closed one shows too
        state.governance.votes_proposals = vec![
            ProposalView {
                id: "prop_open".to_string(),
                proposer_did: "did:hum:ExampleProposer".to_string(),
                proposal_type: "local_rule".to_string(),
                scope: "local".to_string(),
                opens_at: now - 86_400_000,
                closes_at: now + 5 * 86_400_000,
                title: "Quiet hours in the shared workshop".to_string(),
                body: "Between 22:00 and 06:00, powered tools in the shared workshop stay off so the adjacent bunks can sleep.".to_string(),
                tally: Some(TallyView {
                    yes_weight: 2.35,
                    no_weight: 0.80,
                    abstain_weight: 0.10,
                    total_weight: 3.25,
                    vote_count: 5,
                    quorum_fraction: Some(0.10),
                    electorate: Some(12),
                    quorum_met: Some(true),
                    passing: Some(true),
                }),
                open: None,
            },
            ProposalView {
                id: "prop_closed".to_string(),
                proposer_did: "did:hum:AnotherMember".to_string(),
                proposal_type: "parameter_change".to_string(),
                scope: "civilization".to_string(),
                opens_at: now - 10 * 86_400_000,
                closes_at: now - 2 * 86_400_000,
                title: "Raise the default upload cap to 32 MB".to_string(),
                body: String::new(),
                tally: Some(TallyView {
                    yes_weight: 1.20,
                    no_weight: 2.90,
                    abstain_weight: 0.00,
                    total_weight: 4.10,
                    vote_count: 6,
                    quorum_fraction: Some(0.05),
                    electorate: Some(12),
                    quorum_met: Some(true),
                    passing: Some(false),
                }),
                open: None,
            },
        ];
        state.governance.my_votes.insert("prop_closed".to_string(), "no".to_string());
    }
}

// Whole-page reviews. Each is its own test so a panic in one (a page that needs
// state the default GuiState lacks) does not stop the others; run with
// `--no-fail-fast`. Use `just snapshots` then open tests/snapshots/*.png.
/// The skill sheet as the frame mirror builds it (GuiSkill::from_def) from the shipped base set,
/// with a few skills practised so the snapshot shows stages, "I can" lists and bars (skills rung 1).
fn snapshot_skills() -> Vec<GuiSkill> {
    let read = |rel: &str| std::fs::read(format!("{}/data/skills/{rel}", env!("HUMANITY_REPO_ROOT"))).unwrap_or_default();
    let reg = humanity_systems::skills::SkillRegistry::from_csv(&read("skills.csv"))
        .and_then(|r| r.with_stages(&read("stages.json")))
        .and_then(|r| r.with_families(&read("families.json")))
        .expect("the shipped skill data loads");
    let practised = [("farming", 4, 120), ("baking", 2, 90), ("mining", 6, 300), ("first_aid", 1, 40), ("electrical", 3, 60)];
    let mut out: Vec<GuiSkill> = reg
        .skills
        .values()
        .map(|d| {
            let (level, xp) = practised.iter().find(|(id, _, _)| *id == d.id).map_or((0, 0), |(_, l, x)| (*l, *x));
            GuiSkill::from_def(d, &reg, level, xp)
        })
        .collect();
    out.sort_by(|a, b| a.family_order.cmp(&b.family_order).then(a.name.cmp(&b.name)));
    // Practice quality (skills rung 2): farming's last harvest was the 6th of one crop today with
    // the Novice guide read and Botanist Yara beside the player; mining's last collect was a first.
    use humanity_systems::skills::quality::{GuideRead, Helper, LearningMode, PracticeMemory, PracticeQuality, PracticeWhy};
    let quality = PracticeQuality::from_json(&read("practice_quality.json"), &read("guides.json")).expect("the shipped practice quality loads");
    let mut memory = PracticeMemory::default();
    memory.guides_read.insert("farming|beginner".into(), GuideRead { slug: "starting-seeds".into(), at: 0.0, until: 5.0 * 3600.0 });
    let why = |task: &str, base, gained, attempt, first_time, variety, guide: Option<(String, String, f32)>, mentor: Option<(String, String, f32)>| PracticeWhy {
        task: task.into(), base, gained, at: 0.0, mode: LearningMode::Simplified, attempt, full_attempts: 3, first_time, variety,
        guide, mentor, difficulty: 1.0, difficulty_gap: None, quality: 1.3, transfer: 1.0,
    };
    memory.last.insert("farming".into(), why("harvest.tomato", 12, 18, 6, 1.0, 0.61, Some(("beginner".into(), "starting-seeds".into(), 1.5)), Some(("Botanist Yara".into(), "expert".into(), 1.5))));
    memory.last.insert("mining".into(), why("collect.clay_raw_0", 5, 6, 1, 1.25, 1.0, None, None));
    let helpers = vec![Helper { name: "Botanist Yara".into(), distance_m: 2.0, stages: [("farming".to_string(), "expert".to_string())].into_iter().collect() }];
    let title_of = |slug: &str| Some(if slug == "starting-seeds" { "Starting Seeds".to_string() } else { slug.replace('-', " ") });
    let facts = crate::gui::pages::avatar::skills::PracticeFacts {
        quality: &quality,
        mode: LearningMode::Simplified,
        memory: &memory,
        helpers: &helpers,
        stage_ids: &reg.stage_ids,
        now: 3600.0,
        title_of: &title_of,
    };
    for sk in out.iter_mut() {
        sk.fill_practice(&facts);
    }
    out
}

/// "How practice counts" as the engine words it, at the default level (skills rung 2).
fn snapshot_practice_rules() -> Vec<String> {
    let read = |rel: &str| std::fs::read(format!("{}/data/skills/{rel}", env!("HUMANITY_REPO_ROOT"))).unwrap_or_default();
    let quality = humanity_systems::skills::quality::PracticeQuality::from_json(&read("practice_quality.json"), &read("guides.json")).expect("the shipped practice quality loads");
    crate::gui::pages::avatar::skills::rule_lines(&quality.rules(humanity_systems::skills::quality::LearningMode::Simplified))
}

macro_rules! page_snapshot {
    ($test:ident, $name:literal, $page:ident, $w:literal, $h:literal) => {
        #[test]
        #[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
        fn $test() {
            render_page_png($name, $w, $h, |ctx, theme, state| {
                crate::gui::pages::$page::draw(ctx, theme, state);
            });
        }
    };
}

/// The title screen prints the build version, so it is pinned to a fixed,
/// plainly fake one; unpinned, this baseline changed on every release.
/// The first-run restore on a phone (412 x 915 points, drawn at 2x) with the keyboard up and half
/// the phrase typed (the seventh word misspelled), the box focused: the card above the keyboard,
/// the box scrolled into view, the words numbered under it (2026-11-22, gui/visible_area.rs). The
/// status bar and the keyboard (over the navigation bar) are painted as grey strips over what the
/// page was not given. Its tests: pages/title_restore_tests.rs.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_title_restore_phone_keyboard() {
    let up = crate::gui::visible_area::Covered { left: 0.0, top: 24.0, right: 0.0, bottom: 330.0 + 48.0 };
    render_page_png_covered("title_restore_phone_keyboard", 824, 1830, 200.0, up, |ctx, theme, state| {
        restore_on_phone(state);
        ctx.global_style_mut(|s| s.scroll_animation = egui::style::ScrollAnimation::none());
        ctx.memory_mut(|m| m.request_focus(egui::Id::unique(crate::gui::pages::title::PHRASE_BOX_ID)));
        crate::gui::pages::title::draw(ctx, theme, state);
    });
}

/// The same with the keyboard down: the card above the navigation bar's buttons.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_title_restore_phone_bars() {
    let bars = crate::gui::visible_area::Covered { left: 0.0, top: 24.0, right: 0.0, bottom: 48.0 };
    render_page_png_covered("title_restore_phone_bars", 824, 1830, 200.0, bars, |ctx, theme, state| {
        restore_on_phone(state);
        crate::gui::pages::title::draw(ctx, theme, state);
    });
}

/// The restore step with twelve words typed, the seventh misspelled.
fn restore_on_phone(state: &mut GuiState) {
    state.shell.onboarding_complete = false;
    state.shell.onboarding_step = 2;
    state.identity.identity_keys = None;
    state.prefs.settings.seed_phrase_visible = false;
    state.prefs.settings.seed_phrase_input = "legal winner thank year wave sausage abandn ocean country dumb snake trial".to_string();
}

/// The Chat page on a phone (412 x 915 points, drawn at 2x, the status and navigation bars painted
/// as grey strips) with a room open, as the app's frame draws it: the top menu with the notices
/// bell (four unseen), its second row with no More of its own; ONE header row (the Rooms arrow,
/// "server / # room" over the description cut short, the room menu); four messages; the box the
/// bar's whole width with Attach, the message tools and Send under it; the warning (2026-11-27,
/// the phone layout, chat/phone_layout_tests.rs).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_phone() {
    chat_on_phone("chat_phone", false, PHONE_UPRIGHT, PHONE_BARS, false);
}

/// The same with the rooms list showing (the Rooms arrow opens it; its Close button leaves it; a
/// phone's Chat opens on the conversation, `snapshot_chat_phone`).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_phone_rooms() {
    chat_on_phone("chat_phone_rooms", true, PHONE_UPRIGHT, PHONE_BARS, false);
}

/// The same with the room menu open: Copy link, Switch server, About this room, then Mute room and
/// Notify me about.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_phone_menu() {
    chat_on_phone("chat_phone_menu", false, PHONE_UPRIGHT, PHONE_BARS, true);
}

/// Upright with the keyboard up (about 343 points over the navigation bar, grey): the menus stay,
/// the header keeps its row without the description, and the messages keep their room above the box.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_phone_keyboard() {
    let keys = crate::gui::visible_area::Covered { left: 0.0, top: 24.0, right: 0.0, bottom: 343.0 + 48.0 };
    chat_on_phone("chat_phone_keyboard", false, PHONE_UPRIGHT, keys, false);
}

/// Turned (915 x 412 points, the navigation bar at the side): the same rows across the width.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_phone_landscape() {
    let bars = crate::gui::visible_area::Covered { left: 0.0, top: 24.0, right: 48.0, bottom: 0.0 };
    chat_on_phone("chat_phone_landscape", false, PHONE_TURNED, bars, false);
}

/// Turned with the keyboard up (about 200 points): too short for the menus, the header, the box
/// and four lines together, so the conversation takes the screen until the keyboard goes down
/// (`chat::typing_on_short_screen`).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_chat_phone_landscape_keyboard() {
    let keys = crate::gui::visible_area::Covered { left: 0.0, top: 24.0, right: 48.0, bottom: 200.0 };
    chat_on_phone("chat_phone_landscape_keyboard", false, PHONE_TURNED, keys, false);
}

/// The first-run card on a phone with the 24 recovery words showing (412 x 915 points, drawn at 2x,
/// the bars painted as grey strips): the card inside the visible area (2026-11-23,
/// widgets/window_fit.rs; its test: pages/title_restore_tests.rs).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_title_phrase_phone() {
    let bars = crate::gui::visible_area::Covered { left: 0.0, top: 24.0, right: 0.0, bottom: 48.0 };
    render_page_png_covered("title_phrase_phone", 824, 1830, 200.0, bars, |ctx, theme, state| {
        state.shell.onboarding_complete = false;
        state.shell.onboarding_step = 3;
        state.prefs.settings.seed_phrase_visible = true;
        state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
        crate::gui::pages::title::draw(ctx, theme, state);
    });
}

/// The operator's phone in pixels at 2x: upright and turned.
pub(crate) const PHONE_UPRIGHT: (u32, u32) = (824, 1830);
const PHONE_TURNED: (u32, u32) = (1830, 824);
/// Its status bar and navigation bar, upright.
pub(crate) const PHONE_BARS: crate::gui::visible_area::Covered = crate::gui::visible_area::Covered { left: 0.0, top: 24.0, right: 0.0, bottom: 48.0 };

/// The Chat page on the phone at `px` with `cover` over it, as the app's frame draws a page
/// (engine/frame_ui_run.rs: the top menu unless the conversation takes a short screen, the bottom
/// strip, the page), a room with four messages; the rooms list up when `rooms`, the room menu open
/// when `menu`.
fn chat_on_phone(name: &str, rooms: bool, px: (u32, u32), cover: crate::gui::visible_area::Covered, menu: bool) {
    struct PreviewOff;
    impl Drop for PreviewOff {
        fn drop(&mut self) {
            humanity_core::platform::device::set_phone_preview(false);
        }
    }
    humanity_core::platform::device::set_phone_preview(true);
    let _off = PreviewOff;
    render_page_png_covered(name, px.0, px.1, 200.0, cover, |ctx, theme, state| {
        state.shell.active_page = crate::gui::GuiPage::Chat;
        seed_notices(state);
        state.chat.connected_server_url = "https://united-humanity.us".into();
        state.chat.chat_channels = vec![crate::gui::state_types::ChatChannel {
            id: "general".into(),
            name: "general".into(),
            description: "Talk about anything here: introductions, questions, what you are growing this season".into(),
            ..Default::default()
        }];
        state.chat.chat_active_channel = "general".into();
        state.chat.chat_messages.clear();
        {
            for (i, (who, words)) in [("Ann", "Morning, everyone."), ("Ben", "The tomatoes are up."), ("Cy", "Who has spare seed trays?"), ("Ann", "I do, two of them.")].iter().enumerate() {
                state.chat.chat_messages.push(crate::gui::state_types::ChatMessage {
                    sender_name: who.to_string(),
                    sender_key: format!("k{who}"),
                    content: words.to_string(),
                    timestamp: format!("09:0{i}"),
                    timestamp_ms: 1_760_000_000_000 + i as u64 * 60_000,
                    channel: "general".into(),
                    ..Default::default()
                });
            }
        }
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique("chat_phone_shows_rooms"), rooms));
        if menu {
            egui::Popup::open_id(ctx, egui::Id::unique("chat_phone_room_menu_list"));
        }
        if !crate::gui::pages::chat::typing_on_short_screen(ctx, theme, crate::gui::GuiPage::Chat) {
            crate::gui::pages::escape_menu::draw_nav_bar(ctx, theme, state);
        }
        crate::gui::bottom_strip::draw_for_version(ctx, theme, state, "0.0.0-snapshot");
        crate::gui::dispatch::draw_tool_page(ctx, crate::gui::GuiPage::Chat, theme, state);
    });
}

/// The Attach window on a phone (412 x 915 points, drawn at 2x, the bars painted as grey strips),
/// as the phone preview and any picker on a phone shows it: inside the visible area, centred, its
/// body scrolling (2026-11-23, widgets/window_fit.rs; Android's own Attach opens the system's
/// document picker instead, chat/attach_android.rs).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_file_picker_phone() {
    use crate::gui::widgets::file_browser::{file_picker_modal, FilePickerState};
    let dir = humanity_core::test_temp::dir("snapshot_picker_phone");
    std::fs::create_dir_all(dir.join("photos")).unwrap();
    for (name, size) in [("IMG_2041.jpg", 2_400_000usize), ("IMG_2042.jpg", 2_100_000), ("garden-plan.pdf", 302_000), ("seed-list.txt", 4_000)] {
        std::fs::write(dir.join(name), vec![0u8; size]).unwrap();
    }
    let mut picker = FilePickerState::new(&[], 500 * 1024 * 1024).with_pick_verb("Attach").multiple();
    picker.current_dir = dir.to_path_buf();
    let picker = std::cell::RefCell::new(picker);
    let bars = crate::gui::visible_area::Covered { left: 0.0, top: 24.0, right: 0.0, bottom: 48.0 };
    render_page_png_covered("file_picker_phone", 824, 1830, 200.0, bars, |ctx, theme, _state| {
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
            for i in 0..40 {
                ui.label(format!("A chat message behind the picker, line {i}"));
            }
        }));
        let _ = file_picker_modal(ctx, theme, &mut picker.borrow_mut(), "Attach files: choose one or more");
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_title() {
    crate::gui::pages::title::set_version_for_snapshot(Some("0.0.0-snapshot"));
    render_page_png("title", 1280, 900, |ctx, theme, state| {
        state.shell.onboarding_step = crate::gui::pages::title::language::STEP;
        crate::gui::pages::title::draw(ctx, theme, state);
    });
    crate::gui::pages::title::set_version_for_snapshot(None);
}

/// The returning player's title screen on a phone (412 x 915 points, drawn at 2x, the status and
/// navigation bars painted as grey strips): the table of contents in one column, Enter World greyed
/// with its lock, since a phone has no 3D world yet (2026-12-10).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_title_phone() {
    struct PreviewOff;
    impl Drop for PreviewOff {
        fn drop(&mut self) {
            humanity_core::platform::device::set_phone_preview(false);
            crate::gui::pages::title::set_version_for_snapshot(None);
        }
    }
    humanity_core::platform::device::set_phone_preview(true);
    crate::gui::pages::title::set_version_for_snapshot(Some("0.0.0-snapshot"));
    let _off = PreviewOff;
    render_page_png_covered("title_phone", PHONE_UPRIGHT.0, PHONE_UPRIGHT.1, 200.0, PHONE_BARS, |ctx, theme, state| {
        state.shell.onboarding_complete = true;
        crate::gui::pages::title::draw(ctx, theme, state);
    });
}

/// The same on a phone with Enter World tapped open: the reason written under its words
/// (widgets/unavailable.rs, 2026-12-10).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_title_phone_why() {
    struct PreviewOff;
    impl Drop for PreviewOff {
        fn drop(&mut self) {
            humanity_core::platform::device::set_phone_preview(false);
            crate::gui::pages::title::set_version_for_snapshot(None);
        }
    }
    humanity_core::platform::device::set_phone_preview(true);
    crate::gui::pages::title::set_version_for_snapshot(Some("0.0.0-snapshot"));
    let _off = PreviewOff;
    render_page_png_covered("title_phone_why", PHONE_UPRIGHT.0, PHONE_UPRIGHT.1, 200.0, PHONE_BARS, |ctx, theme, state| {
        state.shell.onboarding_complete = true;
        crate::gui::widgets::unavailable::set_open(ctx, "title_enter_world", true);
        crate::gui::pages::title::draw(ctx, theme, state);
    });
}

/// Every icon in data/gui/icons/, with its name under it (2026-12-10; from their files since 2026-12-22): the one place
/// to look at them all, each at 48 points and beside it at 18, the size the menus draw them.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_icons_named() {
    render_page_png("icons_named", 1500, 1300, |ctx, theme, _state| {
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
            use crate::gui::widgets::icons;
            let (cell_w, cell_h) = (150.0, 104.0);
            let area = ui.max_rect();
            let cols = (area.width() / cell_w).floor().max(1.0) as usize;
            let painter = ui.painter().clone();
            for (i, name) in icons::pictures::names().iter().enumerate() {
                let corner = area.min + egui::vec2((i % cols) as f32 * cell_w, (i / cols) as f32 * cell_h);
                let paint = icons::named(name).expect("every listed name draws");
                paint.paint(&painter, egui::Rect::from_min_size(corner + egui::vec2(8.0, 8.0), egui::vec2(48.0, 48.0)), theme.text_primary());
                paint.paint(&painter, egui::Rect::from_min_size(corner + egui::vec2(72.0, 23.0), egui::vec2(18.0, 18.0)), theme.text_primary());
                let at = corner + egui::vec2(8.0, 64.0);
                painter.text(at, egui::Align2::LEFT_TOP, name, egui::FontId::proportional(theme.font_size_body), theme.text_secondary()); // i18n-exempt: the icon names of the menu file, shown as they are spelled
            }
        }));
    });
}

/// The splash (gui/splash.rs, shown by engine/splash.rs, BUG-029): what the window shows from the moment it opens until the
/// first real frame, on the operator's 2560 x 1440 TV, where it used to be white for three seconds.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_splash() {
    let icon = image::load_from_memory(include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/icon.png"))).expect("the icon decodes");
    render_page_png("splash", 2560, 1440, |ctx, theme, _state| {
        let mark = crate::gui::splash::mark(ctx, &icon);
        crate::gui::splash::paint(ctx, &ctx.layer_painter(egui::LayerId::background()), ctx.content_rect(), theme, &mark);
    });
}
/// The title screen on the operator's 2560 x 1440 TV at his size of everything (100%): how large it reads
/// from the sofa. The whole app grows with Settings > Look and language > Size of everything, this screen with it.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_title_tv() {
    crate::gui::pages::title::set_version_for_snapshot(Some("0.0.0-snapshot"));
    render_page_png("title_tv", 2560, 1440, |ctx, theme, state| {
        state.shell.onboarding_complete = true;
        crate::gui::pages::title::draw(ctx, theme, state);
    });
    crate::gui::pages::title::set_version_for_snapshot(None);
}

/// The title screen with the four corners chosen, on the TV (docs/design/navigation-redesign.md 13.20):
/// the four realms in the corners' places, each heading the button for its table of contents.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_title_tv_corners() {
    crate::gui::pages::title::set_version_for_snapshot(Some("0.0.0-snapshot"));
    render_page_png("title_tv_corners", 2560, 1440, |ctx, theme, state| {
        state.shell.onboarding_complete = true;
        state.shell.nav.top_bar = Some(crate::gui::pages::menu::prefs::TopBar::Corners);
        crate::gui::pages::title::draw(ctx, theme, state);
    });
    crate::gui::pages::title::set_version_for_snapshot(None);
}
page_snapshot!(snapshot_humanity, "humanity", humanity, 1280, 900);

/// The Mission page (2026-12-17): the hero, Start here and the first cards, with the server's numbers
/// put in place as an answer would (no network: the address is a closed port on this computer).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_mission() {
    render_page_png("mission", 1280, 900, |ctx, theme, state| {
        state.servers.server_url = "http://127.0.0.1:9".into();
        state.governance.civ_stats_loaded = true;
        state.governance.civ_stats = Some(crate::gui::GuiCivStats::from_relay_json(&serde_json::json!({
            "population": {"total_members": 1234, "online_now": 17, "new_this_week": 3},
            "infrastructure": {"channels": 12, "voice_channels": 2, "projects": 7, "total_messages": 98765, "messages_today": 41},
            "economy": {"active_listings": 5, "total_reviews": 4},
            "resources": {"total_tasks": 20, "tasks_completed": 15, "tasks_in_progress": 3, "tasks_open": 2},
            "social": {"total_dms": 6},
            "activity": {"most_active_channel": "welcome", "peak_online": 31}
        })));
        crate::gui::pages::mission::draw(ctx, theme, state);
    });
}

/// The Rules page (2026-12-17): the lede, the published line and the first rules, from the
/// data/rules/page.json that ships. No server connected, so the legal-notices line says nobody said.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_rules() {
    render_page_png("rules", 1280, 900, |ctx, theme, state| {
        state.servers.server_url = String::new();
        crate::gui::pages::rules::draw(ctx, theme, state);
    });
}

/// People (2026-12-19): the counts, who looks after the server, the directory and its rows, Look
/// someone up and who builds HumanityOS, from the page's own tests' answers (people_tests.rs `seed`).
/// The window is tall enough for the whole page. No network: the answers are put in place as the
/// server's would be.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_people() {
    render_page_png("people", 1280, 1900, |ctx, theme, state| {
        state.servers.server_url = "http://127.0.0.1:9".into();
        state.prefs.credits = humanity_core::credits::Credits::load(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").as_path());
        crate::gui::pages::people::tests::seed(state);
        crate::gui::pages::people::draw(ctx, theme, state);
    });
}

/// The Devlog (2026-12-17): six releases as the server would answer, the newest and the fourth
/// signed (the verified colour's band and wash, the Signed mark), one headline long enough to be cut
/// at five lines, and Load older releases under them. No network: the list is put in place as an
/// answer would put it.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_devlog() {
    render_page_png("devlog", 1280, 900, |ctx, theme, state| {
        state.servers.server_url = "http://127.0.0.1:9".into();
        let titles = [
            "the desktop gets its own Devlog, Roadmap, Rules and Mission pages",
            "planet clouds read white in daylight",
            "the corners of the window: Life, System, Play and Society, each with its sections, a clock and a door into the world, and every control answering the pointer and the keyboard at six window sizes from a television down to a small laptop",
            "signed voting on local rules",
            "the home rebuilds where you stand when its file is saved",
            "fixes from the bug lane",
        ];
        let day = 86_400_000_u64;
        let cards = titles
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let version = format!("0.{}.0", 1550 - i);
                crate::gui::widgets::update_card::Update { url: crate::relay::front_door::release_page(&version), version, title: (*t).into(), at: 1_797_292_800_000 - i as u64 * day, signed: i == 0 || i == 3 }
            })
            .collect();
        state.governance.devlog = crate::gui::pages::devlog::DevlogState {
            cards,
            next: Some(41),
            started: true,
            server: "http://127.0.0.1:9".into(),
            drawn_at: ctx.input(|i| i.time),
            ..Default::default()
        };
        crate::gui::pages::devlog::draw(ctx, theme, state);
    });
}

/// The Roadmap as a path of worlds (2026-12-25), from the data/roadmap.json that ships, in the four corners.
fn roadmap_frame(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState) {
    state.shell.nav.top_bar = Some(crate::gui::pages::menu::prefs::TopBar::Corners);
    wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Roadmap);
}

/// On the operator's screen. `large_text_roadmap` is the same at Font Size 200%.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_roadmap() {
    render_page_png("roadmap", 2560, 1440, roadmap_frame);
}

/// With "Read more" open.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_roadmap_read() {
    render_page_png("roadmap_read", 2560, 1440, |ctx, theme, state| {
        state.governance.roadmap.flight.open = true;
        roadmap_frame(ctx, theme, state);
    });
}

/// In a small window.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_roadmap_small() {
    render_page_png("roadmap_small", 1280, 800, roadmap_frame);
}

/// On a phone (412 x 915 points, drawn at 2x).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_roadmap_phone() {
    render_page_png_covered("roadmap_phone", PHONE_UPRIGHT.0, PHONE_UPRIGHT.1, 200.0, PHONE_BARS, |ctx, theme, state| {
        crate::gui::widgets::touch::set(ctx, Some(theme.touch_target));
        crate::gui::pages::roadmap::draw(ctx, theme, state);
    });
}

/// The Roadmap as a list (2026-12-17): the newest three update cards at its top (the second signed), how
/// much is done, the filter, Right now and the first themes.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_roadmap_list() {
    render_page_png("roadmap_list", 1280, 900, |ctx, theme, state| {
        state.prefs.settings.roadmap_list = true;
        state.servers.server_url = "http://127.0.0.1:9".into();
        let titles = ["the desktop gets its own Devlog and Roadmap pages", "planet clouds read white in daylight", "signed voting on local rules"];
        let day = 86_400_000_u64;
        let cards = titles
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let version = format!("0.{}.0", 1550 - i);
                crate::gui::widgets::update_card::Update { url: crate::relay::front_door::release_page(&version), version, title: (*t).into(), at: 1_797_292_800_000 - i as u64 * day, signed: i == 1 }
            })
            .collect();
        state.governance.roadmap.updates = crate::gui::pages::devlog::DevlogState {
            cards,
            started: true,
            server: "http://127.0.0.1:9".into(),
            drawn_at: ctx.input(|i| i.time),
            ..Default::default()
        };
        crate::gui::pages::roadmap::draw(ctx, theme, state);
    });
}
page_snapshot!(snapshot_chat, "chat", chat, 1280, 900);

/// Each person's own colour (chat/person_color.rs, 2026-12-25): a room with an owner, a moderator, a verified person
/// and somebody new, two under names alike, one of them quoted, a bot, and my own line with its sent mark; the list
/// beside it with two people offline.
fn a_room_of_people(state: &mut GuiState) {
    let person = |name: &str, role: &str, status: &str| ChatUser { name: name.into(), public_key: format!("key_{name}"), role: role.into(), status: status.into() };
    let line = |name: &str, time: &str, words: &str| ChatMessage {
        sender_key: format!("key_{name}"), sender_name: name.into(), content: words.into(), timestamp: time.into(), timestamp_ms: 1_000, channel: "global".into(), ..Default::default()
    };
    state.profile.profile_public_key = "key_Robin".into();
    state.chat.chat_users = vec![
        person("Robin", "owner", "online"), person("Okoro", "mod", "online"), person("Maren", "verified", "online"), person("Marren", "", "online"), person("Lin", "", "away"),
        person("Tomas", "verified", "offline"), person("Iris", "", "offline"),
    ];
    let mut mine = line("Robin", "12:31", "Look at the water garden by the square.");
    mine.send_state = crate::gui::pages::chat::line_limit::LineSend::Posted;
    let mut answer = line("Marren", "12:36", "I am new here. Where is that?");
    answer.reply_to = Some(crate::gui::ReplyContext { sender_key: "key_Maren".into(), sender_name: "Maren".into(), preview: "The ferry leaves from the hangar below the green.".into(), ..Default::default() });
    let mut bot = line("Ship log", "12:37", "The ferry to the disc has docked.");
    bot.sender_key = "bot_ship_log".into();
    state.chat.chat_messages = vec![
        mine, line("Okoro", "12:32", "The new street has its benches."), line("Maren", "12:34", "The ferry leaves from the hangar below the green."),
        line("Maren", "12:35", "It holds seventy-two."), answer, bot, line("Lin", "12:39", "Good morning, everybody."), line("Tomas", "12:41", "See you at the market."),
    ];
}

/// That room in the look the app comes with and in the light one.
fn names_in_color(name: &str, worn: &str) {
    render_page_png(name, 1280, 900, |ctx, theme, state| {
        let made = crate::gui::theme::share::all();
        theme.wear(&made.iter().find(|t| t.id == worn).expect("a ready-made theme").worn.values);
        theme.apply_to_egui(ctx);
        a_room_of_people(state);
        crate::gui::pages::chat::draw(ctx, theme, state);
    });
}
/// That room under the four corners with their bands (navigation-redesign.md 13.32), at 100% and at 200%.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_names_under_the_corners() {
    for (name, percent) in [("names_under_the_corners", 100.0), ("names_under_the_corners_200", 200.0)] {
        render_page_png_at(name, 2560, 1440, percent, |ctx, theme, state| {
            state.prefs.settings.font_size = percent;
            if state.shell.history.is_empty() {
                notices_waiting(state, 3, 2);
                a_room_of_people(state);
            }
            corners_frame_on(ctx, theme, state, crate::gui::GuiPage::Chat, None);
        });
    }
}
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_names_in_color() { names_in_color("names_in_color", "plain"); }
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_names_in_color_light() { names_in_color("names_in_color_light", "light"); }

/// The channels as every server makes them (2026-11-02, docs/design/chat-channels.md), from their own
/// file, on the operator's 2560 x 1440 screen: under the server the app is on, the default rooms, each
/// with its level badge, a room of the server's own with an unread mark, and the ship's rooms under
/// their heading (section 10); a second saved server below, folded, one line (the others start folded).
/// `open` is the room shown, with its pinned text on top (section 8) and `lines` of it by the box.
fn chat_channels(name: &str, open: &'static str, lines: &'static [(&'static str, &'static str)]) {
    render_page_png(name, 2560, 1440, move |ctx, theme, state| {
        // The closure runs once per frame: seed on the first only.
        if state.chat.connections.is_empty() {
            use humanity_protocol::chat_access::{PostLevel, ReadLevel};
            let room = |id: &str, read: ReadLevel, post: PostLevel, federated: bool, local_only: bool, voice: bool| ChatChannel {
                id: id.into(),
                name: id.into(),
                read_level: read,
                post_level: post,
                federated,
                local_only,
                voice_enabled: voice,
                ..Default::default()
            };
            let mut defaults: Vec<_> = crate::relay::default_channels::all().iter().collect();
            defaults.sort_by_key(|c| c.position);
            state.chat.chat_channels = defaults
                .into_iter()
                .map(|c| ChatChannel {
                    description: c.words(),
                    pinned_text: c.pinned_words(),
                    heading: c.heading.as_deref().map_or(String::new(), |key| crate::relay::default_channels::english(key).to_string()),
                    ..room(&c.id, c.read(), c.post(), c.federated, c.local_only, c.voice)
                })
                .collect();
            state.chat.chat_channels.push(ChatChannel { unread: true, ..room("garden", ReadLevel::Members, PostLevel::Members, false, false, true) });
            state.chat.chat_messages = lines
                .iter()
                .enumerate()
                .map(|(i, (who, words))| ChatMessage { sender_name: (*who).into(), content: (*words).into(), timestamp: format!("12:{}", 30 + 2 * i), channel: open.into(), ..Default::default() })
                .collect();
            if let Some(s) = state.chat.chat_servers.first_mut() {
                s.channels = state.chat.chat_channels.clone();
            }
            state.chat.chat_servers.push(ChatServer {
                name: "public.guide".into(),
                channels: vec![],
                voice_channels: vec![],
                id: "srv_public_guide".into(),
                url: "https://public.guide".into(),
                connected: false,
            });
            state.chat.connections.push(crate::gui::ServerConnection {
                url: "https://public.guide".into(),
                display_url: "https://public.guide".into(),
                identified: true,
                channels: vec![room("local", ReadLevel::Members, PostLevel::Members, false, true, true), room("lounge", ReadLevel::Members, PostLevel::Members, false, false, true)],
                ..Default::default()
            });
            state.chat.chat_active_channel = open.into();
            // Wide enough that each server's whole name shows.
            state.chat.chat_left_panel_width = 360.0;
        }
        crate::gui::pages::chat::draw(ctx, theme, state);
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_chat_channels() {
    chat_channels("chat_channels", "global", &[("Ada", "Good morning, everyone."), ("Rosa", "Good evening from here! The tomatoes are up.")]);
}

/// A town's own room.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_chat_town_room() {
    chat_channels("chat_town_room", "town-1", &[
        ("Ada", "I'm planting beans along the square today. Come and help if you like."),
        ("Rosa", "On my way. Shall I bring the watering cans?"),
        ("Ada", "Yes please! Saturday 18:00 UTC we eat together under the trees."),
    ]);
}

/// The room of questions, as an admin who answers there makes it.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_chat_ama_room() {
    chat_channels("chat_ama_room", "ama", &[("Rosa", "What was the first thing you built?")]);
}

/// BUG-242: the chat sidebar with each of two servers active, the operator's two screenshots
/// (2026-11-03: "The active server everything is really tight. The inactive server channels are
/// loose."). Both servers' rooms are open, each with a room that has voice and one that does not,
/// an unread room, and on united-humanity.us a muted one. One room row draws every server's rooms
/// (chat/channel_row.rs), so the two pictures differ only in which server says "(current)" and
/// which room is lit; the rooms keep their place, their indent and their spacing.
fn rooms_with_active(name: &str, home_active: bool) {
    render_page_png(name, 1280, 900, move |ctx, theme, state| {
        // The closure runs once per frame: seed on the first only.
        if state.chat.connections.is_empty() {
            use humanity_protocol::chat_access::{PostLevel, ReadLevel};
            const HOME: &str = "https://united-humanity.us";
            const OTHER: &str = "https://public.guide";
            let room = |id: &str, post: PostLevel, voice: bool, unread: bool| ChatChannel {
                id: id.into(),
                name: id.into(),
                read_level: ReadLevel::Anyone,
                post_level: post,
                federated: true,
                voice_enabled: voice,
                unread,
                ..Default::default()
            };
            let home_rooms = vec![
                room("announcements", PostLevel::Mods, false, false),
                room("global", PostLevel::Members, true, false),
                room("feedback", PostLevel::Members, false, true),
            ];
            let other_rooms = vec![room("announcements", PostLevel::Mods, false, false), room("global", PostLevel::Members, true, true)];
            let saved = |name: &str, url: &str| ChatServer { name: name.into(), channels: vec![], voice_channels: vec![], id: format!("srv_{name}"), url: url.into(), connected: true };
            state.chat.chat_servers = vec![saved("united-humanity.us", HOME), saved("public.guide", OTHER)];
            let (active, active_rooms, other, parked_rooms) =
                if home_active { (HOME, home_rooms, OTHER, other_rooms) } else { (OTHER, other_rooms, HOME, home_rooms) };
            state.servers.server_url = active.into();
            state.chat.connected_server_url = active.into();
            state.chat.ws_client = Some(crate::net::ws_client::WsClient::recording().0);
            state.chat.chat_channels = active_rooms;
            state.chat.chat_active_channel = "global".into();
            state.chat.connections.push(crate::gui::ServerConnection {
                url: other.into(),
                display_url: other.into(),
                identified: true,
                channels: parked_rooms,
                ..Default::default()
            });
            state.chat.chat_server_folds.insert(other.into(), false);
            // united-humanity.us's #feedback muted until unmuted: the room row's muted mark.
            state.prefs.settings.notifications.mutes.mute_room(HOME, "feedback", crate::notifications::now_secs(), 0);
            state.chat.chat_left_panel_width = 360.0;
        }
        crate::gui::pages::chat::draw(ctx, theme, state);
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_chat_rooms_home_active() {
    rooms_with_active("chat_rooms_home_active", true);
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_chat_rooms_second_active() {
    rooms_with_active("chat_rooms_second_active", false);
}

/// The DM list's message previews at each level (2026-11-03, chat/dm_rows.rs): three
/// conversations, two with a long last message, shown as names only, a name and one line (the
/// default), and a name and two lines.
fn dm_previews_at(name: &str, lines: u8) {
    render_page_png(name, 1280, 900, move |ctx, theme, state| {
        // The closure runs once per frame: seed on the first only.
        if !state.chat.chat_dms.iter().any(|d| d.user_name == "Bela") {
            let dm = |name: &str, key: &str, last: &str, unread: bool| ChatDm { user_name: name.into(), user_key: key.into(), last_message: last.into(), timestamp: String::new(), unread };
            state.chat.chat_dms = vec![
                dm("Ada", "dlth3:ada", "See you at the build", true),
                dm("Bela", "dlth3:bela", "The seedlings came up this morning, all twelve of them, and the tomatoes are already taller than the peppers. Come and see them before the weekend.", false),
                dm("Chidi", "dlth3:chidi", "You: Thanks! The seed potatoes arrived today and they look healthy. I will plant them on Saturday if the rain holds off.", false),
            ];
            state.prefs.settings.dm_preview_lines = lines;
        }
        crate::gui::pages::chat::draw(ctx, theme, state);
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_chat_dm_names_only() {
    dm_previews_at("chat_dm_names_only", 0);
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_chat_dm_one_line() {
    dm_previews_at("chat_dm_one_line", 1);
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_chat_dm_two_lines() {
    dm_previews_at("chat_dm_two_lines", 2);
}

/// Voice messages (2026-12-08, chat/voice_note.rs, docs/design/voice-messages.md): a direct message
/// with Pat holding my voice message's player row and Pat's, which waits to be accepted (Pat is not
/// a friend), the Voice button beside Attach, and a recording made without holding showing its bar
/// with Send and Cancel. The recording hears a stand-in: a test build never opens a microphone.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_chat_voice_messages() {
    use crate::gui::pages::chat::voice_note;
    let tone: Vec<f32> = (0..48_000 * 4).map(|i| 0.3 * (std::f32::consts::TAU * 220.0 * i as f32 / 48_000.0).sin()).collect();
    crate::net::voice_note::set_stand_in(Some(crate::net::voice_note::StandIn::Sound(tone)));
    render_page_png("chat_voice_messages", 1280, 900, |ctx, theme, state| {
        // The closure runs once per frame: seed on the first only.
        if state.chat.chat_active_channel != "dm:dlth3:pat" {
            state.profile.profile_public_key = "dlth3:me".into();
            state.profile.profile_name = "Me".into();
            state.servers.server_url = "https://chat.example".into();
            state.chat.upload_token = Some(("https://chat.example".into(), "tok".into()));
            state.chat.chat_dms = vec![ChatDm { user_name: "Pat".into(), user_key: "dlth3:pat".into(), last_message: String::new(), timestamp: String::new(), unread: false }];
            state.chat.chat_active_channel = "dm:dlth3:pat".into();
            let voice = |name: &str, ms: u64| {
                let att = crate::net::dm_pq::DmAttachment { url: format!("/uploads/{name}.enc"), k: "a2V5".into(), n: "bm9uY2U=".into(), name: crate::net::dm_pq::VOICE_FILE_NAME.into(), mime: crate::net::dm_pq::VOICE_MIME.into(), size: ms * 1_600 / 1_000 };
                crate::net::dm_pq::build_voice_marker(&att, ms)
            };
            let msg = |from: &str, key: &str, content: String, ts: u64| crate::gui::ChatMessage { sender_name: from.into(), sender_key: key.into(), content, channel: "dm:dlth3:pat".into(), timestamp_ms: ts, ..Default::default() };
            state.chat.chat_messages = vec![
                msg("Me", "dlth3:me", voice("mine", 14_000), 1_000),
                msg("Pat", "dlth3:pat", voice("pats", 63_000), 2_000),
            ];
            voice_note::press(state, voice_note::Press { pressed: false, down: false, clicked: true, pointer: None, now: 0.0 });
        }
        crate::gui::pages::chat::draw(ctx, theme, state);
    });
    crate::net::voice_note::set_stand_in(None);
}

/// The Commons MERGED view, rendered from two populated background carrier
/// connections (field test 5: the operator's Commons rooms rendered empty).
/// This is the falsifiable repro: if the merge breaks, this snapshot shows
/// the empty welcome instead of the four lines.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_chat_commons() {
    render_page_png("chat_commons", 1280, 900, |ctx, theme, state| {
        // The closure runs once per rendered frame; only seed on the first
        // (a second push doubled every carrier and every line, which
        // usefully exposed the native-line dedup gap, now fixed).
        if !state.chat.connections.is_empty() {
            state.chat.chat_active_channel = "commons:global".into();
            crate::gui::pages::chat::draw(ctx, theme, state);
            return;
        }
        let mk_conn = |url: &str, lines: &[(&str, &str, u64)]| crate::gui::ServerConnection {
            url: url.into(),
            display_url: url.into(),
            identified: true,
            channels: vec![ChatChannel {
                id: "global".into(),
                name: "global".into(),
                federated: true,
                ..Default::default()
            }],
            messages: lines
                .iter()
                .map(|(who, text, ts)| ChatMessage {
                    sender_name: (*who).into(),
                    sender_key: format!("k_{who}"),
                    content: (*text).into(),
                    timestamp: "12:00".into(),
                    timestamp_ms: *ts,
                    channel: "global".into(),
                    server: url.into(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        };
        state.chat.connections.push(mk_conn(
            "https://a.example",
            &[("Alice", "hello from server A", 1000), ("Ada", "good morning", 3000)],
        ));
        state.chat.connections.push(mk_conn(
            "https://b.example",
            &[("Bela", "hello from server B", 2000), ("Bix", "hey all", 4000)],
        ));
        state.chat.chat_active_channel = "commons:global".into();
        crate::gui::pages::chat::draw(ctx, theme, state);
    });
}

/// Step F (docs/design/blocking-and-safe-mode.md 10g): a direct message from someone who is not a
/// friend, asking for a gift card while claiming to be an admin, with both warnings under it,
/// and a second holding a link, with the link line and its Open button. Built in memory from the
/// shipped warnings file; nothing is sent.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_chat_warning() {
    render_page_png("chat_warning", 1280, 900, |ctx, theme, state| {
        if state.chat.chat_active_channel != "dm:dana0" {
            state.profile.profile_public_key = "me".into();
            state.chat.warnings.list = Some(
                crate::net::warnings::load_warnings(std::path::Path::new("data")).expect("the shipped warnings"),
            );
            let dm = |text: &str, ts: u64, at: &str| ChatMessage {
                sender_name: "Dana".into(),
                sender_key: "dana0".into(),
                content: text.into(),
                timestamp: at.into(),
                timestamp_ms: ts,
                channel: "dm:dana0".into(),
                ..Default::default()
            };
            state.chat.chat_messages.push(dm("Hi! I'm an admin here. To keep your account open, buy a gift card and send me the code.", 1_791_500_000_000, "12:40"));
            state.chat.chat_messages.push(dm("Here is the form: https://example.com/verify", 1_791_500_060_000, "12:41"));
            state.chat.chat_active_channel = "dm:dana0".into();
        }
        crate::gui::pages::chat::draw(ctx, theme, state);
    });
}

/// The contact request that goes by itself (docs/design/blocking-and-safe-mode.md 10c, "Changed
/// 2026-12-20"): Ben's "Who can reach me" refused the message written to him, so the request went
/// with nothing pressed; the notice above the conversation says so, with no button, and says what
/// becomes of the message, which stays in the conversation marked Not sent (with Edit and send
/// again on its row). Built in memory; nothing is sent.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_chat_reach_refused() {
    render_page_png("chat_reach_refused", 1280, 700, |ctx, theme, state| {
        if state.chat.chat_active_channel != "dm:ben0" {
            state.profile.profile_public_key = "me".into();
            state.profile.user_name = "Ann".into();
            state.chat.chat_users.push(crate::gui::ChatUser { name: "Ben".into(), public_key: "ben0".into(), role: String::new(), status: "online".into() });
            state.chat.chat_messages.push(ChatMessage {
                sender_name: "Ann".into(),
                sender_key: "me".into(),
                content: "Hello! Are you the Ben from the community garden?".into(),
                timestamp: "12:40".into(),
                timestamp_ms: 1_791_500_000_000,
                channel: "dm:ben0".into(),
                send_state: crate::gui::pages::chat::line_limit::LineSend::NotSent { reason: "dm_reach".into(), limit: None },
                ..Default::default()
            });
            state.chat.reach.refused.insert("ben0".into(), crate::net::reach::Refusal::RequestSent);
            state.chat.chat_active_channel = "dm:ben0".into();
        }
        crate::gui::pages::chat::draw(ctx, theme, state);
    });
}

/// 10k of docs/design/blocking-and-safe-mode.md: files in a P2P group. Our own photo, encrypted
/// and then decrypted from its ciphertext in this fixture (there is no server), drawn inline
/// with its name, size and Save under it; a photo from someone who is not a friend waiting for a
/// click; and a PDF from them as a card with Save. The group's background reloads are marked as
/// just done so none replaces these messages mid-render. Nothing is sent or saved.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_chat_group_private_files() {
    render_page_png("chat_group_private_files", 1280, 900, |ctx, theme, state| {
        if state.chat.chat_active_channel != "p2pgroup:g7" {
            use crate::net::dm_pq::{build_file_marker, encrypt_attachment, DmAttachment};
            let (me, cy) = ("a1".repeat(32), "c3".repeat(32));
            state.profile.profile_public_key = me.clone();
            state.profile.user_name = "Shaostoul".into();
            state.chat.p2p_groups.push(crate::net::api_v2::P2pGroupInfo { group_id: "g7".into(), name: "Riverside Hikers".into(), members: vec![me.clone(), cy.clone()], is_creator: true });
            state.chat.p2p_group_active_id = "g7".into();
            state.chat.p2p_group_chat_epoch = 1;
            state.chat.p2p_group_chat_epoch_key = Some(vec![7u8; 32]);
            state.chat.p2p_group_last_fetch = Some(std::time::Instant::now());
            state.chat.p2p_groups_last_fetch = Some(std::time::Instant::now());
            // The trailhead photo: a sky-to-ground gradient, encoded as the paste path would.
            let img = image::RgbaImage::from_fn(480, 300, |x, y| {
                let t = y as f32 / 300.0;
                let g = if y < 190 { (150.0 + 80.0 * t) as u8 } else { (110.0 - 40.0 * t) as u8 };
                image::Rgba([(90.0 + 60.0 * t) as u8, g, (230.0 - 150.0 * t + x as f32 * 0.05) as u8, 255])
            });
            let mut picture = Vec::new();
            image::DynamicImage::ImageRgba8(img)
                .write_to(&mut std::io::Cursor::new(&mut picture), image::ImageFormat::Png)
                .expect("encode the photo");
            let (ct, k, n) = encrypt_attachment(&picture).expect("encrypt the photo");
            let att = |url: &str, k: &str, n: &str, name: &str, mime: &str, size: u64| DmAttachment {
                url: url.into(), k: k.into(), n: n.into(), name: name.into(), mime: mime.into(), size,
            };
            let photo = att("/uploads/5f2c9e.enc", &k, &n, "trailhead.png", "image/png", picture.len() as u64);
            let opened = crate::gui::pages::chat::open_private_file(&photo.url, &photo.k, &photo.n, |_, _| Ok(ct.clone()))
                .expect("the photo decrypts");
            state.chat.image_cache.insert_for_test(ctx, &crate::gui::pages::chat::private_file_key(&photo), &opened).expect("the photo decodes");
            let (_, k2, n2) = encrypt_attachment(b"map").expect("a key");
            let map = att("/uploads/7a01d4.enc", &k2, &n2, "ridge-map.jpg", "image/jpeg", 214_000);
            let notes = att("/uploads/91be33.enc", &k2, &n2, "route-notes.pdf", "application/pdf", 48 * 1024);
            let post = |from: &str, name: &str, content: String, ts: u64, at: &str| ChatMessage {
                sender_name: name.into(),
                sender_key: from.into(),
                content,
                timestamp: at.into(),
                timestamp_ms: ts,
                channel: "p2pgroup:g7".into(),
                ..Default::default()
            };
            state.chat.chat_messages.push(post(&me, "Shaostoul", "Saturday's start, from the car park.".into(), 1_791_510_000_000, "08:40"));
            state.chat.chat_messages.push(post(&me, "Shaostoul", build_file_marker(&photo), 1_791_510_010_000, "08:40"));
            state.chat.chat_messages.push(post(&cy, "Cy", "Here is the ridge route and my notes.".into(), 1_791_510_300_000, "08:45"));
            state.chat.chat_messages.push(post(&cy, "Cy", build_file_marker(&map), 1_791_510_310_000, "08:45"));
            state.chat.chat_messages.push(post(&cy, "Cy", build_file_marker(&notes), 1_791_510_320_000, "08:45"));
            state.chat.chat_active_channel = "p2pgroup:g7".into();
        }
        crate::gui::pages::chat::draw(ctx, theme, state);
    });
}
/// Maps, Solar System view. The page opens on TODAY's sky and reads the wall
/// clock for "days from today", so it is pinned to 2026-09-27 12:00 UTC
/// (843,782,400 s after J2000.0); unpinned, the picture changed on every run.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_maps_system() {
    crate::gui::pages::maps::set_clock_for_snapshot(Some(843_782_400.0));
    render_page_png("maps_system", 1280, 900, |ctx, theme, state| {
        crate::gui::pages::maps::draw(ctx, theme, state);
    });
    crate::gui::pages::maps::set_clock_for_snapshot(None);
}
/// Maps increment 2, "a solar system that looks real": the overview the rig's
/// `maps-system-overview` vantage opens (11 AU above the Sun, tilted 15
/// degrees off straight down), with no engine, so no world layer: the Sun's
/// glare, every body a phase-lit disc of its real colour, orbit trails fading
/// behind their bodies, the main belt, the Hildas' triangle and Jupiter's two
/// trojan swarms from 20,000 real orbits, the names placed without overlap,
/// the layer switches from data/maps/layers.ron. Pinned to 2026-09-27 12:00 UTC.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_maps_system_overview() {
    crate::gui::pages::maps::set_clock_for_snapshot(Some(843_782_400.0));
    render_page_png("maps_system_overview", 1280, 900, |ctx, theme, state| {
        if state.tools.maps.layers_on.is_empty() {
            state.tools.maps.camera = crate::gui::pages::maps::MapCamera::overview(11.0 * humanity_core::cosmos::M_PER_AU);
            // The Sun-Jupiter L4 and L5 markers, to show the trojans are there.
            state.tools.maps.layers_on.insert("lagrange".into(), true);
        }
        crate::gui::pages::maps::draw(ctx, theme, state);
    });
    crate::gui::pages::maps::set_clock_for_snapshot(None);
}
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_avatar() {
    // The operator's screen (2560 x 1440, 2026-12-19): the banner over every column side by side.
    render_page_png("avatar", 2560, 1440, |ctx, theme, state| {
        // Reset any modal/selection opened by a prior snapshot (shared thread).
        crate::gui::pages::inventory::test_close_garden_edit();
        crate::gui::pages::inventory::test_close_mining_edit();
        crate::gui::pages::inventory::test_clear_placed();
        crate::gui::pages::avatar::draw(ctx, theme, state);
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_inventory_transfer() {
    // 2600 tall (2026-09-27): the inspect + "Move to" card this snapshot exists
    // to show sits BELOW every place tree, and the Home place grew a Barn, which
    // pushed the card past the old 1700 px canvas. The capture then came out
    // byte-identical to the page's own snapshot (snapshot_avatar later) and guarded nothing.
    // On Your home since 2026-12-20, whose Your things holds the home's storage: 3600 tall, since
    // the card sits at the foot of the Home storage section, under the page's header and the
    // section's whole place tree.
    render_page_png("inventory_transfer", 1280, 3600, |ctx, theme, state| {
        crate::gui::pages::inventory::test_close_garden_edit();
        crate::gui::pages::inventory::test_close_mining_edit();
        // Select the first placed item so the inspect + "Move to" transfer card shows.
        crate::gui::pages::inventory::test_select_placed(0);
        crate::gui::pages::your_home::draw(ctx, theme, state);
        crate::gui::pages::inventory::test_clear_placed();
    });
}

/// The Garden section's groups themselves (2026-10-31; on the Home page's Your things since 2026-12-20): the snapshots above end before the
/// first group. A normal window scrolled into the middle of a big garden (the demo's towers plus
/// 800 crops in 40 machine groups), so groups and rows of tiles lie above and below the view and
/// are SKIPPED (gui/widgets/offscreen.rs) on the captured frame, the harness's third. The picture
/// must match the same snapshot taken with `HUMANITY_NO_REUSE=1`, which lays out every group.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_your_home_garden() {
    render_page_png("your_home_garden", 1280, 900, |ctx, theme, state| {
        if !state.homes.crops.iter().any(|c| c.tower_id.as_deref() == Some("ntower_0")) {
            let stages = ["seedling", "vegetative", "flowering", "fruiting", "ripe"];
            let names = ["Lettuce", "Basil", "Tomato", "Wheat", "Kale", "Pepper", "Bean"];
            for i in 0..800usize {
                let bits = 50_000 + i as u64;
                state.homes.crops.push(GuiCrop {
                    entity_bits: bits,
                    name: names[i % names.len()].into(),
                    stage: stages[i % stages.len()].into(),
                    progress: (i % 5) as f32 / 4.0,
                    mature: i % 11 == 0,
                    tower_id: Some(format!("ntower_{}", i % 40)),
                    picking: humanity_systems::farming::picking::PickRow {
                        card: String::new(),
                        bearing_next_in: (i % 13 == 3).then_some(1.5),
                    },
                    ..Default::default()
                });
                let tile = ["needs water", "45 days", ""][i % 3];
                state.homes.garden_pests.outlook.insert(
                    bits,
                    humanity_systems::farming::outlook::CropOutlook { tile: tile.into(), ..Default::default() },
                );
            }
        }
        crate::gui::pages::inventory::test_close_garden_edit();
        let mut acts = crate::gui::pages::inventory::GardenActions::default();
        crate::gui::pages::inventory::test_take_tiles_laid_out();
        ctx.root_ui(|root| egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding))
            .show(root, |ui| {
                egui::ScrollArea::vertical().vertical_scroll_offset(3000.0).show(ui, |ui| {
                    crate::gui::pages::inventory::draw_garden_section(ui, theme, state, None, true, &mut acts);
                });
            }));
        // The evidence the picture was taken with rows skipped: every tile the first frame, a
        // screenful after (and every tile every frame with HUMANITY_NO_REUSE=1).
        eprintln!(
            "your_home_garden: {} slot tiles laid out this frame ({} crops in the garden)",
            crate::gui::pages::inventory::test_take_tiles_laid_out(),
            state.homes.crops.len()
        );
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_garden_modal_soil() {
    render_page_png("garden_modal_soil", 900, 980, |ctx, theme, state| {
        crate::gui::pages::inventory::test_open_garden_edit("grow_bed");
        crate::gui::pages::your_home::draw(ctx, theme, state);
    });
}

/// The Garden card of a crop whose produce the harvest basket keeps grams of (2026-11-21,
/// farming/basket.rs): its "Basket" row says how much in words. One tower of two slots (a radish
/// with 112 g of a 300 g bunch kept, a lettuce with nothing), the radish's card open. The picture
/// is refused when the basket line is not drawn.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_your_home_garden_card() {
    const LINE: &str = "112 g of 300 g kept toward the next radish";
    render_page_png_checked(
        "your_home_garden_card",
        1280,
        900,
        crate::gui::font_size::DEFAULT_PERCENT,
        |ctx, theme, state| {
            if state.build.tower_configs.first().map(|c| c.id.as_str()) != Some("kitchen_tower") {
                let mut s = GuiState::default();
                s.homes.trees_start_collapsed = false;
                let cfg: crate::gui::TowerConfig = serde_json::from_value(serde_json::json!({
                    "id": "kitchen_tower", "name": "Kitchen tower", "slots": 2,
                    "plantings": [
                        { "plant": "radish", "slots": 1, "role": "Root crop", "note": "Pull at about 25 days." },
                        { "plant": "lettuce", "slots": 1, "role": "Greens", "note": "" },
                    ],
                }))
                .expect("a tower design");
                s.build.tower_configs.push(cfg);
                for (k, (name, stage, kept)) in [("Radish", "root_swell", LINE), ("Lettuce", "rosette", "")].into_iter().enumerate() {
                    s.homes.crops.push(GuiCrop {
                        entity_bits: 9000 + k as u64,
                        name: name.into(),
                        stage: stage.into(),
                        progress: 0.75,
                        water: 0.8,
                        health: 96.0,
                        season_health: 0.94,
                        plants: 1,
                        n: 2.1,
                        p: 0.9,
                        k: 3.4,
                        water_per_day: 0.05,
                        temp_min: 8.0,
                        temp_max: 24.0,
                        light: "Grow lights".into(),
                        soil: [1.2, 0.5, 1.8],
                        need: [0.6, 0.2, 0.7],
                        tower_id: Some("kitchen_tower".into()),
                        tower_slot: Some(k as u32),
                        kept: kept.into(),
                        ..Default::default()
                    });
                }
                *state = s;
            }
            // The radish's slot selected, as a click on its tile leaves it.
            ctx.data_mut(|d| d.insert_temp(egui::Id::unique(("garden_sel_slot", 0usize)), Some(0usize)));
            crate::gui::pages::inventory::test_close_garden_edit();
            let mut acts = crate::gui::pages::inventory::GardenActions::default();
            ctx.root_ui(|root| egui::CentralPanel::default()
                .frame(egui::Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding))
                .show(root, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        crate::gui::pages::inventory::draw_garden_section(ui, theme, state, None, true, &mut acts);
                    });
                }));
        },
        |_, out| match crate::gui::screen_surface::find_text_in_shapes(&out.shapes, LINE) {
            Some(_) => Ok(()),
            None => Err(format!("the radish's card does not show its basket line {LINE:?}")),
        },
    );
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_mining_modal() {
    render_page_png("mining_modal", 900, 980, |ctx, theme, state| {
        crate::gui::pages::inventory::test_open_mining_edit("m12");
        crate::gui::pages::avatar::draw(ctx, theme, state);
    });
}

/// The Mining panel with the tug at its dock and a share of the ship's hauler asked for (2026-12-22,
/// docs/design/ore-to-parts.md rung 6): which craft flies, its charge and wear, and the three kinds of rock.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_mining_panel() {
    use humanity_core::i18n::{t_dyn, tf};
    use humanity_systems::mining::{Craft, DroneReadout, ServicePart};
    render_page_png("mining_panel", 640, 430, |ctx, theme, state| {
        let named = |key: &str| t_dyn(key).to_string();
        state.homes.drone_readout = Some(DroneReadout {
            realistic: true,
            craft: vec![
                Craft { id: "drone".into(), name: named("mining.craft.drone"), flies: false, owned: true, built: false },
                Craft { id: "tug".into(), name: named("mining.craft.tug"), flies: true, owned: true, built: false },
            ],
            about: Some(named("mining.craft.tug_about")),
            share: Some(humanity_systems::hauler::Shown {
                kinds: ["carbonaceous", "metallic", "stony"].iter().map(|k| (k.to_string(), named(&format!("mining.rock.{k}")), *k == "metallic")).collect(),
                line: tf("mining.share.next", &[("t", &"10 t"), ("rock", &named("mining.rock.metallic")), ("when", &"6 days")]),
            }),
            docked: true,
            trip_wh: 1_240_000.0,
            pack_wh: 768_000.0,
            pack_capacity_wh: 1_240_000.0,
            ready_in_s: Some(3600.0),
            power_line: tf("mining.power_charging", &[("kw", &"50")]),
            wear_trips: 12.0,
            service_trips: 100.0,
            trips_left: 88,
            service_parts: vec![ServicePart { id: "carbon_fiber_sheet_0".into(), name: "Carbon Fiber Sheet".into(), need: 4, have: 6 }],
            can_service: true,
            held_target: None,
            blocked: None,
        });
        theme.apply_to_egui(ctx);
        ctx.root_ui(|root| egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme.bg_primary()).inner_margin(12.0))
            .show(root, |ui| crate::gui::pages::inventory::draw_drone_rows(ui, theme, state, None)));
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_mining_map() {
    render_page_png("mining_map", 600, 240, |ctx, theme, state| {
        let drones = vec![crate::gui::GuiDrone {
            phase: "Outbound".into(),
            cargo_total: 0,
            phase_progress: 0.5,
            target: "m12".into(),
            distance: 68.1,
            pos: [30.0, 6.0, -15.0],
        }];
        theme.apply_to_egui(ctx);
        ctx.root_ui(|root| egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme.bg_primary()).inner_margin(12.0))
            .show(root, |ui| {
                crate::gui::pages::inventory::draw_mining_map_for_test(ui, theme, &state.homes.asteroids, &drones);
            }));
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_garden_modal_tower() {
    render_page_png("garden_modal_tower", 900, 980, |ctx, theme, state| {
        crate::gui::pages::inventory::test_open_garden_edit("aeroponic_tower_nutrition");
        crate::gui::pages::your_home::draw(ctx, theme, state);
    });
}

/// The chat User-Profile modal (v0.845 redesign — themed `widgets::dialog`
/// backdrop, tokenized buttons, avatar badge, admin controls). Viewer = admin
/// looking at a mutual-follow "verified" user, so every section renders: Send
/// DM / Call / Follow, "Your settings for Aria" (2026-11-03, per-person
/// controls: notifications at "Only calls, mentions and replies", files up to
/// 25 MB, her Message, Call and Give ticks, her conversation muted), Report
/// and Block, Moderation, Admin (Ban/Mod/Verify/Role).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_user_profile_modal() {
    render_page_png("user_profile_modal", 560, 1500, |ctx, theme, state| user_profile_fixture(ctx, theme, state));
}

/// The same card at a narrow window (380 points, about a phone held upright): the per-person
/// section's controls each sit under their own label line, so nothing runs off the card.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_user_profile_modal_narrow() {
    render_page_png("user_profile_modal_narrow", 380, 1500, |ctx, theme, state| user_profile_fixture(ctx, theme, state));
}

/// The two profile-card snapshots' state: an admin looking at Aria, a verified mutual follow
/// holding a pass from them, with per-person choices made for her.
#[cfg(test)]
fn user_profile_fixture(ctx: &egui::Context, theme: &crate::gui::theme::Theme, state: &mut crate::gui::GuiState) {
    use crate::relay::storage::RoleDef;
    let me = "me00000000000000000000000000000000".to_string();
    let target = "aria1111111111111111111111111111ffff".to_string();
    state.profile.profile_public_key = me.clone();
    state.chat.chat_users = vec![
        crate::gui::ChatUser { name: "You".into(),  public_key: me.clone(),     role: "admin".into(),    status: "online".into() },
        crate::gui::ChatUser { name: "Aria".into(), public_key: target.clone(), role: "verified".into(), status: "online".into() },
    ];
    state.chat.chat_roles = vec![
        RoleDef { id: "unverified".into(), label: "Unverified".into(), color: "#9E9E9E".into(), ..Default::default() },
        RoleDef { id: "verified".into(),   label: "Verified".into(),   color: "#4FC3F7".into(), ..Default::default() },
        RoleDef { id: "moderator".into(),  label: "Moderator".into(),  color: "#81C784".into(), ..Default::default() },
        RoleDef { id: "admin".into(),      label: "Admin".into(),      color: "#E57373".into(), ..Default::default() },
    ];
    // Mutual follow ⇒ "Friends", and a pass given to her ⇒ her three ticks on the card.
    state.chat.chat_following_keys.insert(target.clone());
    state.chat.chat_followers.insert(target.clone());
    if state.chat.dm_store.is_none() {
        let mut store = crate::net::dm_store::DmStore::load(&crate::net::keys::IdentityKeys::from_seed(&[5u8; 32]).unwrap(), &me, "wss://snapshot-profile.invalid");
        store.set_following(&target, true);
        store.set_follower(&target, true);
        store.record_pass_sent(&target, crate::net::dm_store::SentPass { serial: "b2".repeat(16), may: "give,invite,message,voice_message".into(), at: 0 });
        state.chat.dm_store = Some(store);
    }
    state.prefs.settings.person_controls.set(&me, &target, crate::net::person_controls::Controls {
        notices: crate::net::person_controls::Notices::Mentions,
        files: crate::net::person_controls::FilesChoice::UpTo,
        files_mb: 25,
    });
    state.prefs.settings.notifications.mutes.mute_person(&format!("dm:{target}"), crate::notifications::now_secs(), 0);
    // Opened with no name, as a DM row's View Profile did (BUG-244): the card finds "Aria".
    state.chat.chat_user_modal_open = true;
    state.chat.chat_user_modal_name = String::new();
    state.chat.chat_user_modal_key = target.clone();
    crate::gui::pages::chat::draw_user_modal(ctx, theme, state);
}
/// The Relay Control Center (v0.846) — left rail of the operator's relays +
/// the Health tab showing the rich signed /api/admin/stats snapshot. Seeds two
/// relays (one connected) and a sample admin-stats payload so the full grid
/// (disk, watchdog, backup) renders.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_relay_control_health() {
    render_page_png("relay_control_health", 1100, 1500, |ctx, theme, state| {
        let mk = |name: &str, url: &str, connected: bool| crate::gui::ChatServer {
            name: name.to_string(),
            channels: Vec::new(),
            voice_channels: Vec::new(),
            id: format!("srv_{url}"),
            url: url.to_string(),
            connected,
        };
        state.chat.chat_servers = vec![
            mk("united-humanity", "https://united-humanity.us", true),
            mk("localhost", "http://localhost:3210", false),
        ];
        state.servers.server_url = "https://united-humanity.us".into();
        state.servers.relay_cc_selected = Some("https://united-humanity.us".into());
        state.servers.relay_cc_tab = 0;
        state.servers.relay_admin_stats = Some(crate::gui::RelayAdminStats {
            user_count: 128,
            online_count: 7,
            total_messages: 20_431,
            message_count_24h: 342,
            db_size_bytes: 84_500_000,
            upload_size_bytes: 1_620_000_000,
            uptime_seconds: 3 * 86_400 + 4 * 3600 + 12 * 60,
            version: "77fc620-1720000000".into(),
            watchdog_state: "up".into(),
            disk_used_pct: Some(38),
            disk_total_bytes: Some(50_000_000_000),
            disk_avail_bytes: Some(31_000_000_000),
            memory_used_pct: Some(41),
            backup_age_secs: Some(1800),
            backup_count: Some(20),
            queue: Some([2, 256, 0]),
            world_unread: Some(("left_out".into(), 2)),
            copies_away: "up_to_date".into(),
        });
        crate::gui::pages::relay_control::draw(ctx, theme, state);
    });
}

/// Relay Control Center — Control tab: watchdog chip + honest CLI-fallback
/// cards (restart/logs) + the Services hand-off.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_relay_control_actions() {
    render_page_png("relay_control_actions", 1100, 720, |ctx, theme, state| {
        state.chat.chat_servers = vec![crate::gui::ChatServer {
            name: "united-humanity".into(),
            channels: Vec::new(),
            voice_channels: Vec::new(),
            id: "srv_uh".into(),
            url: "https://united-humanity.us".into(),
            connected: true,
        }];
        state.servers.server_url = "https://united-humanity.us".into();
        state.servers.relay_cc_selected = Some("https://united-humanity.us".into());
        state.servers.relay_cc_tab = 1;
        state.servers.relay_admin_stats = Some(crate::gui::RelayAdminStats {
            watchdog_state: "up".into(),
            backup_age_secs: Some(1800),
            ..Default::default()
        });
        crate::gui::pages::relay_control::draw(ctx, theme, state);
    });
}

/// Relay Control Center — "Host a node on this PC". Rendered with NO relay
/// selected, which is what a person with no server of their own actually sees:
/// the page used to be a dead end there, and now it leads with the form that
/// starts a server on this machine (port / database / name + Start).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_relay_control_host_node() {
    // The form's defaults come from this machine (its name, its profile
    // folder); fixed values keep the picture the same on every PC. They match
    // the running-node snapshot below.
    crate::gui::pages::host_node::seed_setup_for_snapshot(
        "Shaostoul's node",
        r"C:\Users\you\AppData\Roaming\HumanityOS\relay\relay.db",
    );
    render_page_png("relay_control_host_node", 1100, 900, |ctx, theme, state| {
        // No saved servers and no connected relay: the empty-selection path.
        state.chat.chat_servers.clear();
        state.servers.server_url.clear();
        state.servers.relay_cc_selected = None;
        crate::gui::pages::relay_control::draw(ctx, theme, state);
    });
    crate::gui::pages::host_node::reset_for_snapshot();
}

/// Relay Control Center — a node that IS serving: the addresses to hand to a
/// friend, the database file, uptime, and Stop. Seeded through a test-only hook
/// so no port is bound and no database is opened.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_relay_control_host_node_running() {
    crate::gui::pages::host_node::force_running_for_snapshot(
        3210,
        "Shaostoul's node",
        r"C:\Users\you\AppData\Roaming\HumanityOS\relay\relay.db",
        Some("192.168.1.24"),
    );
    render_page_png("relay_control_host_node_running", 1100, 900, |ctx, theme, state| {
        state.chat.chat_servers.clear();
        state.servers.server_url.clear();
        state.servers.relay_cc_selected = None;
        crate::gui::pages::relay_control::draw(ctx, theme, state);
    });
    // The node state is process-global; leaving it Running would put a "this PC"
    // row in the rail of every later Relays snapshot.
    crate::gui::pages::host_node::reset_for_snapshot();
}

/// Native donate page: what giving is for, the four ways to give money, giving without money, and the
/// crypto cards. The data files come from the base
/// fixture, so the snapshot shows what ships; only the two example crypto
/// addresses are made up, to show those cards.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_donate() {
    // What a server with no addresses of its own shows, on a computer and on a phone; then with one step
    // and the strongest servers opened.
    for (name, width, height, open) in [("donate_computer", 1280, 2700, false), ("donate_phone", 412, 5200, false), ("donate_opened", 1280, 3200, true)] {
        render_page_png(name, width, height, |ctx, theme, state| {
            if open {
                crate::gui::widgets::cards::set_fold_open(ctx, ("giving_step", "one-person"), true);
                ctx.data_mut(|d| d.insert_temp(egui::Id::unique("giving_servers_strong"), 1_usize));
            }
            crate::gui::pages::donate::draw(ctx, theme, state);
        });
    }
    // The wish that opens into its parts; on a phone by itself, since the whole page is taller than a picture can be.
    render_page_png("donate_dream_pc", 1280, 5200, |ctx, theme, state| {
        crate::gui::pages::wish_parts::set_opened(ctx, Some("dream-pc"));
        crate::gui::pages::donate::draw(ctx, theme, state);
    });
    let given = crate::gui::donate_data::load_donate_giving(std::path::Path::new("data"));
    render_page_png("donate_dream_pc_phone", 412, 8000, |ctx, theme, _| {
        let theme: &Theme = theme;
        let panel = egui::CentralPanel::default().frame(egui::Frame::NONE.fill(theme.bg_panel()).inner_margin(16.0));
        ctx.root_ui(|root| panel.show(root, |ui| {
            crate::gui::pages::wish_parts::draw(ui, theme, &given, "The dream PC", &given.parts["dream-pc"]);
        }));
    });
    render_page_png("donate", 1000, 1600, |ctx, theme, state| {
        state.governance.donate_addresses = vec![
            crate::gui::DonateAddress { network: "Solana (SOL)".into(), addr_type: "address".into(), value: "So1anaExampleAddress1111111111111111111111".into(), label: "Send SOL or SPL tokens".into() },
            crate::gui::DonateAddress { network: "Bitcoin (BTC)".into(), addr_type: "address".into(), value: "bc1qexamplebitcoinaddress00000000000000".into(), label: "Send BTC".into() },
        ];
        crate::gui::pages::donate::draw(ctx, theme, state);
    });
}

/// The owner's editor of what giving goes to (pages/server_settings/giving.rs): the lists, and a wish being
/// written down, on a computer and on a phone.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_donate_editor() {
    for (name, width, height, writing) in [("donate_editor", 1100, 2000, false), ("donate_editor_wish", 1100, 1500, true), ("donate_editor_phone", 412, 2600, true)] {
        render_page_png(name, width, height, |ctx, theme, state| {
            if writing {
                crate::gui::pages::server_settings::giving::tests::writing_a_wish(state);
            }
            ctx.root_ui(|root| {
                egui::CentralPanel::default().show(root, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| crate::gui::pages::server_settings::giving::draw(ui, theme, state, "owner"))
                })
            });
        });
    }
}

/// What came in, month by month (2027-01-01, pages/money_months.rs), with the made-up year of
/// scripts/tests/fixtures/income-by-month-v1.json: on a computer, and on a phone with the first
/// table open.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_money_months() {
    use crate::gui::pages::money::{tests::show_sample_year, Step};
    let page = |open: bool| {
        move |ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState| {
            show_sample_year(state);
            if open {
                state.governance.books.view.set("town/months/USD", Step::Coming);
            }
            crate::gui::pages::donate::draw(ctx, theme, state);
        }
    };
    render_page_png("money_months", 1280, 3600, page(false));
    render_page_png("money_months_phone", 412, 8000, page(true));
}

/// The Donate page's Money part (2026-12-22, pages/money.rs) and its editor, with the invented books of
/// scripts/tests/fixtures/server-books-v1.json: the closed bars, one bar opened to its payments with a
/// corrected line and one with two kinds of income, the same at a phone's width, and the owner's editor with
/// a payment that is due.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_money() {
    use crate::gui::pages::money::{self, bar_key, Step};
    use humanity_protocol::server_books::Way;
    let page = |open: bool| {
        move |ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState| {
            money::tests::show_sample(state);
            if open {
                state.governance.books.view.set(&bar_key("running", Way::Out, "Sample Hosting"), Step::Payments);
                state.governance.books.view.set(&bar_key("running", Way::Out, "Sample Names"), Step::Coming);
                state.governance.books.view.set(&bar_key("prints", Way::In, "Sample Gallery"), Step::Payments);
                state.governance.books.view.set("coin/promotions/", Step::Payments);
            }
            crate::gui::pages::donate::draw(ctx, theme, state);
        }
    };
    // Tall enough for the coin's part, which is the last on the page, with its paid promotions open.
    render_page_png("money_closed", 1280, 3000, page(false));
    render_page_png("money_open", 1280, 4700, page(true));
    render_page_png("money_open_phone", 412, 5700, page(true));
    let editor = |preview: bool| {
        move |ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState| {
            crate::gui::pages::server_settings::books::tests::owner_with_sample(state);
            state.servers.admin_console.books.preview = preview;
            ctx.root_ui(|root| {
                egui::CentralPanel::default().show(root, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| crate::gui::pages::server_settings::books::draw(ui, theme, state, "owner"))
                })
            });
        }
    };
    render_page_png("money_editor", 1100, 1500, editor(false));
    render_page_png("money_editor_phone", 412, 2800, editor(false));
    // Regular income being written down, a commission; and a paid promotion, in the coin's book.
    use crate::gui::pages::server_settings::books::{tests::owner_with_sample, Form};
    use humanity_protocol::server_books::{Entry, Item};
    let writing = |book: &'static str, form: Form| {
        move |ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState| {
            owner_with_sample(state);
            let ed = &mut state.servers.admin_console.books;
            ed.picked = book.into();
            if ed.form.is_none() {
                ed.form = Some(form.clone());
            }
            editor(false)(ctx, theme, state);
        }
    };
    let income = Item { book: "running".into(), in_or_out: Way::In, kind: "commission".into(), currency: "USD".into(), ..Default::default() };
    render_page_png("money_editor_income", 1100, 1700, writing("running", Form::Item(income)));
    let promotion = Entry { book: "coin".into(), date: "2026-12-20".into(), promotion: true, ..Default::default() };
    render_page_png("money_editor_promotion", 1100, 1700, writing("coin", Form::Entry(promotion, false)));
}

/// The Dev tab (2026-10-20, replaced the Platform tab): the side list of the five developer
/// tools, opened on its first section, Bugs.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_dev_tab() {
    render_page_png("dev_tab", 1280, 800, |ctx, theme, state| {
        crate::gui::pages::dev_tab::draw(ctx, theme, state);
    });
}

/// Dev > Claude (2026-10-22, pages/dev_agents/): what Claude is doing, from a fixed report (the
/// main checkout with two uncommitted files, an agent at work, a finished one, the journal, TIER 0,
/// a delivered exe trailing a docs-only bump, the share guard never run here, a free boot lock).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_dev_claude() {
    use crate::gui::pages::dev_agents;
    render_page_png("dev_claude", 1280, 860, |ctx, theme, state| {
        state.shell.active_dev_section = "claude".into();
        dev_agents::pin(dev_agents::tests::fixture(dev_agents::read::now_unix()));
        crate::gui::pages::dev_tab::draw(ctx, theme, state);
    });
}

/// Settings > AI (2026-11-09, docs/design/embeddable-ai.md rung 1): "No AI is installed", what that
/// means, Your computer (this machine's real memory, cores, AVX2 and free space; the graphics card is
/// "not reported yet", as in every headless snapshot, which has no renderer), and one card per later AI
/// choice with what it needs and whether this computer has it.
///
/// Rung 2 (2026-11-09): an empty `ai` folder of the test's own, so the Talking characters (Quick) card
/// shows Granite 4.0 1B's download BEFORE anything downloads: its size with the AI engine's added (the
/// engine comes with the first model), where it comes from, its licence with the full text opened on
/// the card, and Get. Since 2026-11-11 the Rich card above it shows Ministral 3 3B's the same way (its
/// size, maker Mistral AI and licence), so both models are on the page.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_settings_ai() {
    let root = humanity_core::test_temp::dir("snap_ai_none");
    crate::ai::paths::set_test_root(Some(root.join("ai")));
    crate::gui::pages::settings::ai::reset_for_snapshot();
    crate::gui::pages::settings::ai::open_licence_for_snapshot("granite-4-0-1b");
    render_page_png("settings_ai", 1100, 2300, |ctx, theme, state| {
        crate::gui::widgets::fold::open_all(ctx, true);
        settings_panel(ctx, theme, state, |ui, theme, state| crate::gui::pages::settings::ai::draw(ui, theme, state));
    });
    crate::gui::pages::settings::ai::reset_for_snapshot();
    crate::ai::paths::set_test_root(None);
}

/// Settings > AI with Granite 4.0 1B INSTALLED (rung 2, 2026-11-09), in an `ai` folder of the test's own
/// laid out as the installer leaves it (the engine's program in engine/1.0.0/, Granite's file at its
/// catalog size with its licence and README in models/granite-4-0-1b/): the top line lists both with
/// their sizes, the card says Installed with Remove, and Remove all AI shows its confirmation, listing
/// exactly what goes and that it cannot be undone.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_settings_ai_installed() {
    let t = humanity_core::test_temp::dir("snap_ai_installed");
    let root = t.join("ai");
    let cat = crate::ai::catalog::AiCatalog::parse(crate::ai::catalog::BUILT_IN).expect("the built-in catalog");
    let engine = crate::ai::install::engine_dir(&root, &cat.engine.version);
    std::fs::create_dir_all(engine.join("licenses")).unwrap();
    std::fs::write(engine.join(crate::ai::paths::ENGINE_EXE), vec![0u8; 660_480]).unwrap();
    std::fs::write(engine.join("llama.dll"), vec![0u8; 2_689_024]).unwrap();
    let granite = cat.model("granite-4-0-1b").expect("Granite").clone();
    let dir = crate::ai::install::model_dir(&root, &granite.id);
    std::fs::create_dir_all(&dir).unwrap();
    // The catalog's exact size (a file the system extends without writing a gigabyte).
    std::fs::File::create(dir.join(&granite.file)).unwrap().set_len(granite.bytes).unwrap();
    std::fs::copy(humanity_core::storage::data_dir().join("ai/licences/apache-2.0.txt"), dir.join("LICENSE.txt")).unwrap();
    std::fs::write(dir.join("README.md"), b"Granite 4.0 1B (Q4_K_M GGUF) by IBM").unwrap();
    crate::ai::paths::set_test_root(Some(root));
    crate::gui::pages::settings::ai::reset_for_snapshot();
    crate::gui::pages::settings::ai::confirm_remove_all_for_snapshot();
    render_page_png("settings_ai_installed", 1100, 1900, |ctx, theme, state| {
        crate::gui::widgets::fold::open_all(ctx, true);
        settings_panel(ctx, theme, state, |ui, theme, state| crate::gui::pages::settings::ai::draw(ui, theme, state));
    });
    crate::gui::pages::settings::ai::reset_for_snapshot();
    crate::ai::paths::set_test_root(None);
}

/// Settings > AI on a computer pretending to have 1.5 GB free (Dev > AI's "pretend this PC has {n} GB
/// free"): every brain and helper card shows 4.7's memory notice, the lighter choice and the non-AI way.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_settings_ai_low_memory() {
    crate::ai::hardware::set_pretend_free_mb(Some(1536));
    render_page_png("settings_ai_low_memory", 1100, 1600, |ctx, theme, state| {
        crate::gui::widgets::fold::open_all(ctx, true);
        settings_panel(ctx, theme, state, |ui, theme, state| crate::gui::pages::settings::ai::draw(ui, theme, state));
    });
    crate::ai::hardware::set_pretend_free_mb(None);
}

/// THE TALK CARD WITH NOTHING INSTALLED (embeddable-ai.md rung 3, 2026-11-12; CLAUDE.md: AI is
/// optional): Botanist Yara's name, job and what she is doing, her line, the written choices of
/// data/npc/talk.ron (Talk about, Work, Show me the way, More, Goodbye; she hands nothing out), and the
/// one-time offer of AI with its size.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_talk_card() {
    render_page_png("talk_card", 1280, 720, |ctx, theme, state| {
        crate::gui::talk::open_for_test(state, "Botanist Yara", crate::gui::talk::chat::Availability::NoAi);
        crate::gui::talk::card::draw(ctx, theme, state);
    });
}

/// THE TALK CARD WITH AI (rung 3): the "Say anything" box, and a REAL answer through the card's own box
/// from the developer's fake engine (the shape, the filter, then the line with the AI tag and its
/// timing), the model named as the fake engine, the written choices still under it.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_talk_card_ai() {
    use crate::gui::talk::chat::{Availability, Chat, Phase, Said};
    let engine = crate::ai::client_tests::fake_engine();
    let config = crate::ai::client::ClientConfig { args: vec!["--fake".into(), "--fake-ms-per-token".into(), "2".into()], ..Default::default() };
    let mut c = crate::ai::client::AiClient::new(Some(engine), config);
    let character = crate::ai::talk::Character { name: "Botanist Yara".into(), job: "botanist".into(), description: "Tending the Commons garden".into(), post: "the Commons".into(), persona: String::new(), examples: Vec::new(), doing: "Watering the beds".into(), places: Default::default() };
    let mut chat = Chat::default();
    chat.begin(Availability::Offered, Some(&character), crate::ai::talk::Grants::default(), vec!["Seeds, soil, light and patience.".into()]);
    chat.dev_fake = true;
    chat.ask("What are you growing?");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    let mut said = None;
    while said.is_none() && std::time::Instant::now() < deadline {
        c.poll();
        said = chat.step(&mut c, crate::ai::models::BRAIN_AUTO);
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    c.stop();
    let said = said.expect("the fake engine answered before the render");
    assert!(matches!(said, Said::Ai { .. }), "an AI line: {said:?}");
    let timing = chat.last;
    render_page_png("talk_card_ai", 1280, 720, |ctx, theme, state| {
        crate::gui::talk::open_for_test(state, "Botanist Yara", Availability::Offered);
        state.world_people.talk.chat.phase = Phase::Ready;
        state.world_people.talk.chat.model_name = humanity_core::i18n::t("talk.ai.fake_model").to_string();
        state.world_people.talk.chat.last = timing;
        state.world_people.talk.said = Some(said.clone());
        crate::gui::talk::card::draw(ctx, theme, state);
    });
}

/// Dev > AI (2026-11-09, docs/design/embeddable-ai.md 12.1) with the REAL fake engine running: started
/// by a test question as a feature would start it, in its job object at below-normal priority, its
/// answer in this session's log, the counters and timing, and the pretend free memory set to 1.5 GB.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_dev_ai() {
    let _ = crate::ai::client_tests::fake_engine();
    crate::ai::shared::set_use_dev_fake(true);
    crate::gui::pages::dev_ai::pretend_for_snapshot(Some(1.5));
    {
        let mut c = crate::ai::shared::client();
        crate::gui::pages::dev_ai::ask_test_question(&mut c, crate::ai::models::BRAIN_AUTO);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while c.counters.answered == 0 && std::time::Instant::now() < deadline {
            c.poll();
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert_eq!(c.counters.answered, 1, "the fake engine answered before the render: {:?}", c.state());
        c.ask_status();
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    render_page_png("dev_ai", 1280, 800, |ctx, theme, state| {
        state.shell.active_dev_section = "ai".into();
        crate::gui::pages::dev_tab::draw(ctx, theme, state);
    });
    crate::ai::shared::client().stop();
    crate::gui::pages::dev_ai::pretend_for_snapshot(None);
    crate::ai::shared::set_use_dev_fake(false);
}

/// Settings > Account > Recovery through trusted people (2026-10-20, was the Platform tab's
/// Recovery page): what it is, "Not finished yet", the two lookups, your account ID.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_settings_recovery() {
    render_page_png("settings_recovery", 960, 900, |ctx, theme, state| {
        state.profile.profile_public_key = "07".repeat(1952);
        settings_panel(ctx, theme, state, |ui, theme, state| {
            crate::gui::pages::settings::recovery::draw(ui, theme, state)
        });
    });
}

/// Settings > Account with a passphrase-sealed identity: the unlock card, how the identity unlocks and
/// "Keep my identity unlocked" (base service rung 1 piece 1c) with a time chosen, 30 minutes.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_settings_unlock() {
    render_page_png("settings_unlock", 960, 2400, |ctx, theme, state| {
        state.profile.profile_public_key = "07".repeat(1952);
        state.identity.encrypted_private_key = "sealed".into();
        state.identity.lock_after_minutes = 30;
        settings_panel(ctx, theme, state, |ui, theme, state| crate::gui::pages::settings::draw_account_content(ui, theme, state));
    });
}

/// Planet Tuner (v0.1120): seeded as if standing on Mars in Dev mode, so the
/// live readout, every editor group, and the save row all render instead of
/// the gate cards. The def is parsed from real mars.ron field values.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_planet_tuner() {
    render_page_png("planet_tuner", 1280, 2200, |ctx, theme, state| {
        state.shell.active_dev_section = "planet_tuner".into();
        state.prefs.settings.play_mode = crate::config::PlayMode::Dev;
        theme.cheats_enabled = true;
        let def: humanity_terrain::planet::PlanetDef = ron::from_str(
            r#"(
                name: "Mars",
                radius: 3389500.0,
                gravity: 3.71,
                terrain_seed: 7,
                ore_seed: 8,
                atmosphere_color: Some((0.75, 0.45, 0.25, 0.12)),
                atmosphere_scale: 0.012,
                scale_height_m: Some(11100.0),
                ozone: 0.0,
                haze: 0.01,
                sea_level: 0.0,
                surface_relief: 0.006,
            )"#,
        )
        .expect("snapshot def parses");
        let t = &mut state.world_dev.planet_tuner;
        t.readout.locked = true;
        t.readout.body_id = "mars".into();
        t.readout.body_name = "Mars".into();
        t.readout.has_def = true;
        t.readout.g_at_player = 3.71;
        t.readout.altitude_m = 1250.0;
        t.readout.latitude_deg = -14.6;
        t.readout.temp_at_player_c = -63.0;
        t.readout.temp_global_c = -60.0;
        t.readout.breathable_outside = false;
        t.readout.day_length_hours = 24.6;
        t.curve_text = crate::gui::pages::planet_tuner::fmt_curve(&def.gravity_curve);
        t.current = Some(def.clone());
        t.working = Some(def);
        t.working_body = "mars".into();
        crate::gui::pages::dev_tab::draw(ctx, theme, state);
    });
}

/// Sample rows for the Home page's Animals card, in the words `systems::animal_care::herd_rows`
/// writes (its test pins them): a fed hen, a hen with an egg to collect, a hungry goat, a sheep,
/// and a hen that starved.
fn sample_herd() -> Vec<humanity_systems::animal_care::HerdRow> {
    use humanity_systems::animal_care::HerdRow;
    let row = |title: &str, kind: &str, condition: &str, product: &str, ready: bool, feed: &str, water: &str, alert: bool| HerdRow {
        title: title.into(),
        status: if product.is_empty() { format!("{condition}.") } else { format!("{condition}. {product}.") },
        needs: format!("Eats about {feed} and drinks about {water} of water a day."),
        alert,
        kind: kind.into(),
        species: kind.to_lowercase(),
        condition: condition.into(),
        product: product.into(),
        ready,
        feed: feed.into(),
        water: water.into(),
        dead: false,
    };
    vec![
        row("Chicken 1", "Chicken", "Fed and watered", "Egg in 18 h", false, "110 g of Corn Grain", "0.25 L", false),
        row("Chicken 2", "Chicken", "Fed and watered", "Egg ready to collect", true, "110 g of Corn Grain", "0.25 L", false),
        row("Goat 1", "Goat", "Hungry (no feed in home storage)", "Goat Milk in about 9 h 40 min at its slower rate", false, "2.4 kg of Hay", "8.4 L", true),
        row("Sheep 1", "Sheep", "Fed and watered", "Wool in 214 days", false, "1.8 kg of Hay", "3.5 L", false),
        HerdRow {
            title: "Chicken 3".into(),
            status: "Starved to death.".into(),
            alert: true,
            kind: "Chicken".into(),
            species: "chicken".into(),
            condition: "Starved to death".into(),
            dead: true,
            ..HerdRow::default()
        },
    ]
}

/// Home plans as the app draws it, with the spiral house, its towers and the Library its books are in.
fn homes_state(state: &mut GuiState) {
    let data = std::path::Path::new("data");
    if state.homes.homestead_design.is_none() {
        state.homes.homestead_design = crate::gui::load_homestead_design(data);
    }
    if state.tools.library.is_empty() {
        state.tools.library = crate::gui::load_library(data).sections;
    }
}

/// Your home with the operator's save of 2026-12-18 (his screenshot that day: the old acre's grow
/// areas and the Commons' in a ring home, the ring home's own grow machines empty;
/// docs/design/companion-play.md, the dashboard), at his screen's 2560 by 1440.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_your_home_operator() {
    render_page_png("your_home_operator", 2560, 1440, |ctx, theme, state| {
        humanity_core::platform::device::set_phone_preview_here(Some(false));
        crate::gui::pages::your_home::tests::fill_operator_state(state, false);
        in_their_world(state);
        crate::gui::pages::your_home::draw(ctx, theme, state);
    });
}

/// In the world, on a ship with a home of theirs, so the pages offer Take me home.
fn in_their_world(state: &mut GuiState) {
    if state.build.ship_structure.is_none() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        state.build.ship_structure = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&data, Some("r0-32-0")).ok();
    }
    state.world.world_entered = true;
}

/// The same home with every grow machine planted (each place by a fixed rule: most growing, a
/// share ripe, a few dead, short of water or empty), at 2560 by 1440: the tiles as they fill.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_your_home_planted() {
    render_page_png("your_home_planted", 2560, 1440, |ctx, theme, state| {
        humanity_core::platform::device::set_phone_preview_here(Some(false));
        crate::gui::pages::your_home::tests::fill_operator_state(state, true);
        crate::gui::pages::your_home::draw(ctx, theme, state);
    });
}

/// The planted home's whole page at 2560 wide, tall enough for every widget at once.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_your_home_planted_whole() {
    render_page_png("your_home_planted_whole", 2560, 4400, |ctx, theme, state| {
        humanity_core::platform::device::set_phone_preview_here(Some(false));
        crate::gui::pages::your_home::tests::fill_operator_state(state, true);
        crate::gui::pages::your_home::draw(ctx, theme, state);
    });
}

/// Home plans to its foot, both presses open: the sums behind a home, what no home can close, and the spiral house with its
/// scale, its parts, its rooms and its towers.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_homes() {
    use crate::gui::pages::homes::{SPIRAL_FOLD, WORKSHEET_FOLD};
    render_page_png("homes", 1280, 3600, |ctx, theme, state| {
        homes_state(state);
        for fold in [WORKSHEET_FOLD, SPIRAL_FOLD] {
            crate::gui::widgets::cards::set_fold_open(ctx, fold, true);
        }
        crate::gui::pages::homes::draw(ctx, theme, state);
    });
}

/// Home plans as a newcomer meets it (home_plans.rs): one house large with its tanks and its two presses, the others to
/// pick from; on a computer, on a television and on a phone.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_home_plans() {
    for (name, width, height) in [("home_plans", 1280, 720), ("home_plans_tv", 2560, 1440)] {
        render_page_png(name, width, height, |ctx, theme, state| {
            homes_state(state);
            crate::gui::pages::homes::draw(ctx, theme, state);
        });
    }
    phone_snapshot_of("home_plans_phone", crate::gui::GuiPage::Homes, homes_state);
}

/// The animals as a table and as cards, as the Animals widget of Home, under Game, draws them (herd.rs).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_herd() {
    use crate::gui::widgets::view_toggle::{set_remembered, ListView};
    for (name, view) in [("herd_table", ListView::Table), ("herd_cards", ListView::Cards)] {
        render_page_png(name, 760, 900, |ctx, theme, _| {
            set_remembered(ctx, crate::gui::pages::herd::VIEW_ID, view);
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| crate::gui::pages::herd::draw_rows_under_counts(ui, theme, &sample_herd())));
        });
    }
}

/// How your house looks (home_outside.rs), on Home under Game with the shipped homestead: a shingle roof,
/// brick walls, a wattle fence, teal paint and geraniums picked, the drawing beside the choices.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_home_outside() {
    render_page_png("home_outside", 1280, 700, |ctx, theme, state| {
        state.prefs.settings.play_mode = crate::config::PlayMode::Normal; // in Dev the card is for looking only
        if state.build.ship_structure.is_none() {
            let mut ship = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(std::path::Path::new("data"), Some("r0-32-0")).expect("assembles");
            let home = ship.home_zone_index();
            let picks = [("roof", "shingles"), ("walls", "brick_slips"), ("fence", "wattle"), ("tint", "teal"), ("flowers", "geraniums")];
            ship.zones[home].body.finishes = picks.into_iter().map(|(c, p)| (c.to_string(), p.to_string())).collect();
            state.build.ship_structure = Some(ship);
        }
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| crate::gui::pages::home_outside::draw_card(ui, theme, state)));
    });
}

/// Show your home (gui/home_look.rs), on the Home page: before a copy is opened, and while one is looked around.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_home_show() {
    use crate::gui::home_look::{Back, Looking};
    render_page_png("home_show", 1280, 420, |ctx, theme, state| {
        state.world.world_entered = true;
        state.homes.private_kinds = humanity_ship::room_types::RoomTypeRegistry::load(std::path::Path::new("data")).private_kinds();
        if state.build.ship_structure.is_none() {
            state.build.ship_structure = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(std::path::Path::new("data"), Some("r0-32-0")).ok();
        }
        ctx.root_ui(|root| {
            egui::CentralPanel::default().show(root, |ui| {
                crate::gui::home_look::draw_card(ui, theme, state);
                let design = humanity_ship::ship_structure::HomeDesign::built_in("homestead").expect("the homestead");
                let home = humanity_systems::persistence::SavedHome { design, machines: Default::default() };
                let copy = humanity_systems::home_copy::HomeCopy::of(humanity_core::i18n::t("home_look.example_name"), "homestead", &home, &[]).expect("a copy");
                let save = humanity_systems::persistence::WorldSave::new_offline(String::new(), String::new());
                let back = Back { slot: Default::default(), save, at: Default::default(), pairing: String::new(), solo: true };
                // Whoever is not verified yet is told what the others would see.
                state.profile.profile_public_key = state.chat.chat_users[1].public_key.clone();
                state.homes.look.now = Some(Looking { copy, theirs: false, n: 1, back });
                ui.push_id("looking", |ui| crate::gui::home_look::draw_card(ui, theme, state));
                state.homes.look.now = None;
            })
        });
    });
}

/// Home plans on a 2560-point window with the sums open: the operator's "a ton of unused space", now filled. The
/// ideal Power loop's "How this is worked out" is open: its words in a panel the width of the
/// grid under the loops' row, in three columns (the note, the arithmetic, what it assumes).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_homes_wide() {
    render_page_png("homes_wide", 2560, 2300, |ctx, theme, state| {
        homes_state(state);
        crate::gui::widgets::cards::set_fold_open(ctx, crate::gui::pages::homes::WORKSHEET_FOLD, true);
        crate::gui::widgets::cards::set_fold_open(ctx, ("homes_outline_how", "power"), true);
        crate::gui::pages::homes::draw(ctx, theme, state);
    });
}

/// Home plans on a narrow window with the ideal loops as a table.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_homes_narrow_tables() {
    use crate::gui::widgets::view_toggle::{set_remembered, ListView};
    render_page_png("homes_narrow_tables", 760, 3600, |ctx, theme, state| {
        homes_state(state);
        set_remembered(ctx, crate::gui::pages::home_loops::OUTLINE_VIEW_ID, ListView::Table);
        crate::gui::widgets::cards::set_fold_open(ctx, crate::gui::pages::homes::WORKSHEET_FOLD, true);
        crate::gui::pages::homes::draw(ctx, theme, state);
    });
}

// The construction editor needs a selected room with machines, so it gets a custom setup
// (the macro only passes the default state). Garage holds machines + connections in the seed
// home.ron, so this exercises the Machines (place/offset) + Connections panels end to end.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_construction() {
    render_page_png("construction", 1280, 1200, |ctx, theme, state| {
        use humanity_ship::fibonacci::WallKind;
        if state.homes.home_machines.is_none() {
            state.homes.home_machines = humanity_systems::grow_machines::load_home(
                &std::path::Path::new("data").join("machines").join("home.ron"),
            );
        }
        state.build.construction_active = true;
        // The room-type registry (data/rooms.ron) the app loads on entering
        // the editor (lib.rs), and the Add-room picker's default, the first
        // key. Unseeded, the picker drew as an empty box.
        if state.build.construction_room_types.is_empty() {
            let reg = humanity_ship::room_types::RoomTypeRegistry::load(std::path::Path::new("data"));
            let mut keys: Vec<String> = reg.types.keys().cloned().collect();
            keys.sort();
            state.build.construction_add_type = keys.first().cloned().unwrap_or_default();
            state.build.construction_room_types = keys;
            state.build.room_type_registry = reg;
        }
        if state.build.construction_rooms.is_empty() {
            // Study holds a few machines in the seed (smelter/forge/fuel), so the panel stays
            // readable while still exercising Machines + the Connections add-row + the whole-home
            // Buildability report (which is the same regardless of which room is selected).
            state.build.construction_rooms = vec![crate::gui::ConstructionRoom {
                id: "study".to_string(),
                walls: [WallKind::Auto; 4],
                wall_offsets: [0.0; 4],
                openings: Vec::new(),
                level: 0,
                position: Some([0.0, 0.0, 0.0]),
                dimensions: [21.0, 5.0, 21.0],
                material_type: 1,
                color: [0.5, 0.5, 0.55, 1.0],
            }];
        }
        state.build.construction_selected_room = Some(0);
        // Hold a palette item so the snapshot shows the active-item highlight (v0.529).
        state.build.construction_place_type = Some("aeroponic_tower_nutrition".to_string());
        crate::gui::pages::construction::draw(ctx, theme, state);
    });
}

// The B editor (the box home's wall editor, which `snapshot_construction`'s room editor is the
// fallback of) on storey 2 of a two-storey home with a floor slab selected (ship homes increment
// 7): the storey selector and the floor-slab tools in the left panel, the slab's detail (label,
// corners, height, solid or glass, Remove) in the right. `just snapshot construction` renders both.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_construction_storeys() {
    render_page_png("construction_storeys", 1280, 1200, |ctx, theme, state| {
        if state.build.ship_structure.is_none() {
            let body: humanity_ship::home_structure::HomeStructure = ron::from_str(
                "(width: 20.0, depth: 14.0, height: 6.0, \
                 walls: [(a: (0.0, 7.0), b: (20.0, 7.0), height: 3.0), (a: (10.0, 0.0), b: (10.0, 7.0), base: 3.0, height: 3.0)], \
                 floors: [(a: (0.0, 0.0), b: (14.0, 7.0), top: 3.0, label: Some(\"Upper floor\")), \
                          (a: (14.0, 0.0), b: (20.0, 7.0), top: 3.0, material: Glass)])",
            )
            .expect("the snapshot's home parses");
            let zone = humanity_ship::ship_structure::ShipZone {
                id: "home".into(),
                label: "Player Home".into(),
                purpose: "residence".into(),
                origin: (0.0, 0.0, 0.0),
                body,
            };
            state.build.ship_structure = Some(humanity_ship::ship_structure::ShipStructure { zones: vec![zone], ..Default::default() });
        }
        state.build.construction_active = true;
        state.build.construction_storeys.chosen = 1;
        state.build.construction_storeys.slab_selected = Some(0);
        crate::gui::pages::construction::draw(ctx, theme, state);
    });
}

/// A home of two rooms parted by a wall with a door and a window (room finishes rungs 1 and 2): the
/// living room with its own skirting, a chair rail and a picture rail chosen, the study at its
/// defaults, the parting wall's east side in oak, the north outer wall's picture rail taken off.
fn finishes_snapshot_ship() -> humanity_ship::ship_structure::ShipStructure {
    let body: humanity_ship::home_structure::HomeStructure = ron::from_str(
        "(width: 12.0, depth: 8.0, height: 3.0, roof_material: 1, \
         walls: [(a: (6.0, 0.0), b: (6.0, 8.0), material: 2, openings: [(kind: Door, at: 3.5, width: 0.9, height: 2.1), (kind: Window, at: 5.5, width: 1.2, sill: 0.9, height: 1.3)], \
                  finish: (left: (material: Some(\"oak\"))))], \
         zones: [(id: \"room-living\", type_id: \"room_common\", origin: (0.0, 0.0, 0.0), size: (6.0, 3.0, 8.0), label: \"Living room\", \
                  room_type: Some(\"livingroom\"), finish: (skirting: Some(\"ogee_170\"), chair_rail: Some(\"torus_dado_58\"), picture_rail: Some(\"picture_rail_45\"))), \
                 (id: \"room-study\", type_id: \"room_common\", origin: (6.0, 0.0, 0.0), size: (6.0, 3.0, 8.0), label: \"Study\", room_type: Some(\"study\"))], \
         shell_finish: (north: (picture_rail: Some(\"none\"))))",
    )
    .expect("the snapshot's home parses");
    let zone = humanity_ship::ship_structure::ShipZone { id: "home".into(), label: "Player Home".into(), purpose: "residence".into(), origin: (0.0, 0.0, 0.0), body };
    humanity_ship::ship_structure::ShipStructure { zones: vec![zone], ..Default::default() }
}

// The B editor with a ROOM selected (room finishes rungs 1 and 2): under its room type, its finish,
// the skirting and both rails chosen, the crown, casing, sill and material at the living room's
// usual choices, the drawing of every cross-section, and the outer walls' block (open, since the
// north wall has a choice). `just snapshot construction_finishes`.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_construction_finishes() {
    render_page_png("construction_finishes", 1280, 2000, |ctx, theme, state| {
        if state.build.ship_structure.is_none() {
            state.build.ship_structure = Some(finishes_snapshot_ship());
        }
        state.build.construction_active = true;
        // The room-type registry the app loads on entering the editor, so the panel resolves
        // "livingroom" as the app does (unloaded, it warns that the key is unknown).
        if state.build.room_type_registry.types.is_empty() {
            state.build.room_type_registry = humanity_ship::room_types::RoomTypeRegistry::load(std::path::Path::new("data"));
        }
        state.build.construction_zone_selected = Some("room-living".into());
        crate::gui::pages::construction::draw(ctx, theme, state);
    });
}

// The B editor with the parting WALL selected (room finishes rungs 1 and 2): its own finish, one block
// per side headed by the room it faces, the study's side in oak. `just snapshot construction_wall_finish`.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_construction_wall_finish() {
    render_page_png("construction_wall_finish", 1280, 1800, |ctx, theme, state| {
        if state.build.ship_structure.is_none() {
            state.build.ship_structure = Some(finishes_snapshot_ship());
        }
        state.build.construction_active = true;
        state.build.construction_wall_selected = Some(0);
        crate::gui::pages::construction::draw(ctx, theme, state);
    });
}

/// The B editor with a garden fountain: a round pool, a bowl over it that is full, and two spouts set together.
fn water_tools_still(name: &str, picked: crate::gui::pages::construction::water::Picked) {
    use crate::gui::pages::construction::water::Told;
    use humanity_ship::home_water::{HomeWater, PlacedPool, PlacedSpout};
    render_page_png(name, 1280, 1100, |ctx, theme, state| {
        if state.build.ship_structure.is_none() {
            let mut ship = finishes_snapshot_ship();
            let jet = |x: f32| PlacedSpout { at: (x, 0.45, 4.0), tip: (x, 1.65, 4.0), wide_m: 0.012, on: true, set: 1 };
            ship.zones[0].body.water = HomeWater {
                pools: vec![PlacedPool { at: (3.0, 0.0, 4.0), level: 0.31, round_m: Some(2.4) }, PlacedPool { at: (3.0, 0.8, 4.0), level: 1.2, round_m: None }],
                spouts: vec![jet(2.8), jet(3.2)],
            };
            state.build.ship_structure = Some(ship);
        }
        state.build.construction_active = true;
        state.build.water.picked = Some(picked);
        state.build.water.told = vec![
            Told { nth: 0, stands: Some(0.31), deep_m: 0.31, litres: 1402.0, brim: Some((0.36, glam::Vec3::new(4.2, 0.36, 4.0))), walled_in: false },
            Told { nth: 1, stands: Some(1.1), deep_m: 0.3, litres: 46.0, brim: Some((1.1, glam::Vec3::new(3.4, 1.1, 4.0))), walled_in: false },
        ];
        crate::gui::pages::construction::draw(ctx, theme, state);
    });
}

/// `just snapshot water_tools_pool`: the full bowl, which runs over.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_water_tools_pool() {
    water_tools_still("water_tools_pool", crate::gui::pages::construction::water::Picked::Pool(1));
}

/// `just snapshot water_tools_spout`: one of two spouts that are set together.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_water_tools_spout() {
    water_tools_still("water_tools_spout", crate::gui::pages::construction::water::Picked::Spout(0));
}

/// The flood hall's panel with the pipe burst (gui/flood_hall.rs). `just snapshot flood_panel`.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_flood_panel() {
    render_page_png("flood_panel", 1280, 800, |ctx, theme, state| {
        let words = [("n", &200_000 as &dyn std::fmt::Display), ("cm", &4), ("skin", &40), ("s", &30)];
        let mut p = crate::gui::flood_hall::FloodPanel { open: true, weight: 1.0, now: 0.62, pipe: true, gpu_ms: Some(2.1), ..Default::default() };
        p.simplified = humanity_core::i18n::tf("flood_hall.simplified", &words);
        state.world_dev.effects_row.hall = p;
        crate::gui::flood_hall::draw_panel(ctx, theme, &mut state.world_dev.effects_row.hall, false);
    });
}

page_snapshot!(snapshot_tasks, "tasks", tasks, 1280, 900);

/// The Tasks page's suggested cards (2026-10-30) in use: three chains already
/// made into tasks (First Steps in Todo, its detail panel open with its steps;
/// Food in progress; Build Your Network done), the other three still suggested
/// at the top of Todo with a few steps ticked, and an open step showing its words,
/// Go there and Open the how-to. `just snapshot tasks_suggested`.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_tasks_suggested() {
    tasks_suggested_still("tasks_suggested", 1280, 1300, None, true);
}

/// The same on the operator's TV (2560 x 1440), the website's Tasks beside it in
/// docs/design/web-native-parity.md rung 4. `just snapshot tasks_tv`.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_tasks_tv() {
    tasks_suggested_still("tasks_tv", 2560, 1440, None, true);
}

/// The same on the operator's phone held upright (412 x 915 points, drawn at 200%), the website's
/// Tasks at 412 beside it (web-native-parity.md rung 4). `just snapshot tasks_phone`.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_tasks_phone() {
    humanity_core::platform::device::set_phone_preview(true);
    let _off = NavPhonePreviewOff;
    tasks_suggested_still("tasks_phone", PHONE_UPRIGHT.0, PHONE_UPRIGHT.1, Some(200.0), true);
}

/// The board on the same phone with no details open: the columns one under another (BUG-601).
/// `just snapshot tasks_phone_board`.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_tasks_phone_board() {
    humanity_core::platform::device::set_phone_preview(true);
    let _off = NavPhonePreviewOff;
    tasks_suggested_still("tasks_phone_board", PHONE_UPRIGHT.0, PHONE_UPRIGHT.1, Some(200.0), false);
}

/// [`snapshot_tasks_suggested`]'s sample drawn at `w` x `h`, at a size of everything on a phone (`percent`,
/// with the phone's bars) or at the designed size, with First Steps' details open or not.
fn tasks_suggested_still(name: &str, w: u32, h: u32, percent: Option<f32>, details: bool) {
    use crate::gui::pages::tasks::{set_for_snapshot, Kind};
    use crate::gui::mine_tasks::Record;
    // Fixed ids, so the still can open First Steps' detail panel.
    let first_steps = "00000000000000000000000000000004";
    set_for_snapshot(Kind::Mine, details.then_some(first_steps), &[("water", "filtration"), ("first-steps", "backup")]);
    let frame = |ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState| {
        let mine = state.homes.mine_tasks.as_mut().expect("the sample identity has its tasks");
        if !mine.tasks().iter().any(|t| t.chain.is_some()) {
            let chained = |n: u64, title: &str, chain: &str, status: &str| Record {
                id: format!("{n:032x}"),
                deleted: false,
                title: title.into(),
                description: String::new(),
                status: status.into(),
                priority: "medium".into(),
                labels: vec![],
                chain: Some(chain.into()),
                created_at: 10 + n,
                updated_at: 10 + n,
            };
            mine.apply(vec![
                chained(4, "First Steps", "first-steps", "todo"),
                chained(5, "Food Independence", "food", "in_progress"),
                chained(6, "Build Your Network", "community", "done"),
            ]);
            for key in ["first-steps:open-chat", "first-steps:profile", "water:understand-consumption", "food:understand-needs", "community:find-local"] {
                state.shell.onboarding_quest_progress.insert(key.into(), true);
            }
        }
        crate::gui::pages::tasks::draw(ctx, theme, state);
    };
    match percent {
        Some(p) => render_page_png_covered(name, w, h, p, PHONE_BARS, frame),
        None => render_page_png(name, w, h, frame),
    }
    set_for_snapshot(Kind::Mine, None, &[]);
}

/// The Tasks page showing the server's board (docs/design/tasks.md, 2026-11-02): the kind
/// switch on "This server's board", its line saying everyone on the server can see these, and
/// the board read-only (no New task, no suggestions). `just snapshot tasks_board`.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_tasks_board() {
    use crate::gui::pages::tasks::{set_for_snapshot, Kind};
    set_for_snapshot(Kind::Board, None, &[]);
    render_page_png("tasks_board", 1280, 900, |ctx, theme, state| {
        crate::gui::pages::tasks::draw(ctx, theme, state);
    });
    set_for_snapshot(Kind::Mine, None, &[]);
}
/// The Market and Watch before anybody has put anything there (widgets/empty_page.rs): what each is for, one example.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_market_empty() {
    let nothing = |_: &mut GuiState| crate::gui::pages::market_directory::empty_for_snapshot();
    render_page_png("market_empty", 1280, 1000, |ctx, theme, state| {
        nothing(state);
        crate::gui::pages::market::draw(ctx, theme, state);
    });
    phone_snapshot_of("market_empty_phone", crate::gui::GuiPage::Market, nothing);
    render_page_png("market_empty_watch", 1280, 1000, |ctx, theme, state| {
        state.tools.watch_streams.clear();
        crate::gui::pages::watch::draw(ctx, theme, state);
    });
}

/// The Market's shelf of real makers' goods (pages/real_products.rs), on a computer and a phone.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_real_products() {
    let open = |_: &mut GuiState| crate::gui::pages::market::open_for_snapshot(true);
    render_page_png("real_products", 1400, 1200, |ctx, theme, state| {
        open(state);
        crate::gui::pages::market::draw(ctx, theme, state);
    });
    phone_snapshot_of("real_products_phone", crate::gui::GuiPage::Market, open);
    crate::gui::pages::market::open_for_snapshot(false); // one thread draws every page
}

/// Life's Market: the line saying that nothing in the game is bought, then the real listings.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_market() {
    render_page_png("market", 1280, 900, |ctx, theme, state| {
        crate::gui::pages::market::draw(ctx, theme, state);
    });
}

/// The Maps page's Galaxy view (v0.1145): the real HYG catalog rendered
/// top-down, proving the load + magnitude-ladder draw path headlessly.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_maps_galaxy() {
    render_page_png("maps_galaxy", 1280, 900, |ctx, theme, state| {
        state.tools.maps.view = crate::gui::pages::maps::MapView::Galactic;
        crate::gui::pages::maps::draw(ctx, theme, state);
    });
}

/// The Maps page's Compare ships view (docs/design/ship-generator.md section 7, rung 0): every
/// order in data/ship/orders/ cut along its spin axis, in True scale and in Each fitted. The check
/// refuses a picture missing any order's name or its figures: the view drew nothing when the
/// generator's files failed to load, and words alone would pass a blank canvas.
fn lineup_check(out: &egui::FullOutput) -> Result<(), String> {
    let dir = humanity_core::storage::data_dir();
    let data = humanity_ship::ship_gen::GenData::load(&dir).map_err(|e| format!("the ship generator's data did not load: {e}"))?;
    for (id, order) in &data.orders {
        let name = humanity_core::i18n::t_dyn(&order.name_key);
        if crate::gui::screen_surface::find_text_in_shapes(&out.shapes, name).is_none() {
            return Err(format!("the lineup drew no {id} ({name})"));
        }
    }
    if crate::gui::screen_surface::find_text_in_shapes(&out.shapes, " turns a minute").is_none() {
        return Err("the lineup drew no ship's figures".to_string());
    }
    Ok(())
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_maps_compare_ships() {
    render_page_png_checked(
        "maps_compare_ships",
        1600,
        1000,
        crate::gui::font_size::DEFAULT_PERCENT,
        |ctx, theme, state| {
            state.tools.maps.view = crate::gui::pages::maps::MapView::CompareShips;
            crate::gui::pages::maps::draw(ctx, theme, state);
        },
        |_, out| lineup_check(out),
    );
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_maps_compare_ships_fitted() {
    render_page_png_checked(
        "maps_compare_ships_fitted",
        1600,
        2200,
        crate::gui::font_size::DEFAULT_PERCENT,
        |ctx, theme, state| {
            state.tools.maps.view = crate::gui::pages::maps::MapView::CompareShips;
            state.tools.maps.lineup.fitted = true;
            crate::gui::pages::maps::draw(ctx, theme, state);
        },
        |_, out| lineup_check(out),
    );
}

/// The character picker: who goes in, and the bar that says where.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_showroom_picker() {
    render_page_png("showroom_picker", 1280, 900, |ctx, theme, state| {
        state.build.showroom_mode = 0;
        state.player.launcher_open_select = true;
        // Seed the characters instead of letting the page rescan the saves
        // directory. Left to itself it read the saves of whatever machine ran
        // the test (the operator's own "My Homestead", "1 days ago"), so the
        // picture changed with the day and with the machine. One home, played
        // 26 hours ago, selected the way `preselect` would select it.
        if !state.player.launcher_homes_loaded {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            state.player.launcher_homes = vec![crate::gui::LauncherHome {
                world: "My Homestead".into(),
                character: "Wanderer".into(),
                design: "fibonacci".into(),
                timestamp: now.saturating_sub(26 * 3600),
                picture: None,
            }];
            state.player.launcher_homes_loaded = true;
            state.player.launcher_who = "My Homestead".into();
            state.player.launcher_where_kind = crate::gui::LauncherWhere::Home;
            state.player.launcher_selected_world = "My Homestead".into();
        }
        crate::gui::pages::showroom::draw(ctx, theme, state);
    });
}

/// The character picker as the operator sees it (showroom_tests.rs `make_operator`): Shaostoul, and the server they go into, at
/// the app's own restored window (1280 x 720), their screen (2560 x 1440) and 4K.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_picker_operator() {
    for (name, w, h) in [("picker_small", 1280, 720), ("picker_operator", 2560, 1440), ("picker_4k", 3840, 2160)] {
        let (ws, _sent) = crate::net::ws_client::WsClient::recording();
        let ws = std::cell::RefCell::new(Some(ws));
        render_page_png(name, w, h, |ctx, theme, state| {
            if let Some(ws) = ws.borrow_mut().take() {
                crate::gui::pages::showroom::tests::make_operator(state, ws);
            }
            crate::gui::pages::showroom::draw(ctx, theme, state);
        });
    }
}

/// The Game page (2026-12-31, docs/design/top-menu-and-game-pages.md section 12) for the operator: the server they were on last
/// large, their own world and the other servers as cards. `gear`: whose gear is open. `answer`: what the server says of homes.
fn game_png(name: &str, (w, h, percent): (u32, u32, f32), gear: Option<crate::gui::pages::game::places::Place>, answer: humanity_ship::starts::HomeAnswer) {
    use crate::gui::pages::{game, showroom, where_you_live as wyl};
    wyl::reset_draft();
    game::places::set_own_home(Some("My Homestead"));
    let (ws, _sent) = crate::net::ws_client::WsClient::recording();
    let ws = std::cell::RefCell::new(Some(ws));
    render_page_png_at(name, w, h, percent, |ctx, theme, state| {
        if let Some(ws) = ws.borrow_mut().take() {
            showroom::tests::make_operator(state, ws);
            for (id, people, online) in [("srv_https://public.guide", 3, 11), ("srv_http://127.0.0.1:3210", 0, 1)] {
                let info = crate::gui::ServerInfo { game_players: people, users_online: online, ..Default::default() };
                state.servers.server_info_cache.insert(id.into(), info);
            }
            game::set_gear(ctx, gear.clone());
        }
        state.homes.home_answer = Some(answer.clone());
        game::show(ctx, theme, state);
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_game() {
    use crate::gui::pages::game::{places::Place, tests::operator_answers};
    let [open, closed, offered, has] = operator_answers();
    let plain = crate::gui::font_size::DEFAULT_PERCENT;
    let here = Place::Server(crate::gui::pages::game::servers::CONNECTED_SERVER_ID.into());
    game_png("game", (2560, 1440, plain), None, closed.clone());
    game_png("game_small", (1280, 720, plain), None, offered.clone());
    // The size the operator reads at.
    game_png("game_250", (2560, 1440, 250.0), None, closed.clone());
    game_png("game_phone", (412, 915, plain), None, closed.clone());
    game_png("game_homes_closed", (1707, 960, plain), Some(here.clone()), closed);
    game_png("game_homes_open", (1707, 1200, plain), Some(here.clone()), open);
    game_png("game_owner_offered", (1707, 960, plain), Some(here.clone()), offered);
    game_png("game_owner_has", (1707, 960, plain), Some(here), has);
    game_png("game_own_world", (1280, 900, plain), Some(Place::Own("My Homestead".into())), operator_answers()[1].clone());
}

/// The Game page opened from inside the world you are in, where you have a home: Take me home beside the title.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_game_in_world() {
    use crate::gui::pages::{game, showroom, where_you_live as wyl};
    wyl::reset_draft();
    game::places::set_own_home(Some("My Homestead"));
    let (ws, _sent) = crate::net::ws_client::WsClient::recording();
    let ws = std::cell::RefCell::new(Some(ws));
    render_page_png("game_in_world", 1707, 960, |ctx, theme, state| {
        if let Some(ws) = ws.borrow_mut().take() {
            showroom::tests::make_operator(state, ws);
        }
        in_their_world(state);
        game::show(ctx, theme, state);
    });
    // Continue pressed while the 3D world is still being built.
    let (ws, _sent) = crate::net::ws_client::WsClient::recording();
    let ws = std::cell::RefCell::new(Some(ws));
    render_page_png("game_getting_ready", 1707, 960, |ctx, theme, state| {
        if let Some(ws) = ws.borrow_mut().take() {
            showroom::tests::make_operator(state, ws);
        }
        let line = humanity_core::i18n::tf("world_prep.progress", &[("n", &3), ("total", &9), ("step", &humanity_core::i18n::t("world_prep.step.stars"))]);
        state.world.getting_ready = Some(crate::gui::world_prep_choice::GettingReady { line, done: 0.25, stay: false });
        game::show(ctx, theme, state);
    });
}

/// A small first download (gui/bottom_strip/world_files.rs, 2027-01-01): the game's world on its way, while a page is used and
/// Play was pressed already: the quiet row on the line at the bottom, and the band in Play's corner that says what is missing.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_world_files() {
    use crate::gui::bottom_strip::world_files;
    render_page_png("world_files", 1707, 960, |ctx, theme, state| {
        state.shell.nav.top_bar = Some(crate::gui::pages::menu::prefs::TopBar::Corners);
        state.updates.updater.world.note = Some(crate::updater::desktop::LeftOut { version: "0.0.0".into(), files: 936, bytes: 607 * 1024 * 1024 });
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Calculator);
        let (line, done) = world_files::play_line(&state.updates.updater.world).expect("something is missing");
        crate::gui::pages::menu::prep_band::draw(ctx, theme, &crate::gui::pages::menu::prep_band::Preparing { line: &line, lines: &world_files::widest_play_lines(), done });
    });
}

/// The Game page for somebody who has not played yet, the kinds of home behind the gear of the world they can make.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_game_newcomer() {
    use crate::gui::pages::game;
    for (name, gear) in [("game_newcomer", None), ("game_newcomer_kinds", Some(game::places::Place::New))] {
        crate::gui::pages::where_you_live::reset_draft();
        game::places::set_own_home(None);
        render_page_png(name, 1280, 900, |ctx, theme, state| {
            if !state.player.launcher_homes_loaded {
                state.player.launcher_homes_loaded = true;
                game::set_gear(ctx, gear.clone());
            }
            game::show(ctx, theme, state);
        });
    }
}

/// Edit look with its Face and its Body open (its four corners, 2026-12-31; the body shape sliders, 2026-11-09, docs/design/
/// character-animation.md section 14, the sliders): opened from the picker, the female
/// body chosen, its sliders as the shipped body files list them (written out here as
/// engine::animation publishes them: the page's crate reads no body file, and the engine's
/// `every_body_slider_has_its_words` holds the files to their words), a look a little more muscular
/// and lighter than the body as made, with half African, a fifth Asian and the rest European. At the
/// operator's 2560 x 1440. The check refuses a picture without the sliders' words.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_character_shape() {
    use humanity_core::player_look::{DetailBlock, DetailSliderView, SliderBlock};
    let block = |group: &str, sliders: &[&str], shares: bool| SliderBlock { group: group.into(), sliders: sliders.iter().map(|s| s.to_string()).collect(), shares };
    let blocks = vec![block("build", &["muscle", "weight"], false), block("build", &["proportions"], false), block("ancestry", &["african", "asian", "european"], true)];
    let sliders: std::collections::BTreeMap<String, Vec<SliderBlock>> = [("female".to_string(), blocks.clone()), ("male".to_string(), blocks)].into_iter().collect();
    let choices: Vec<String> = vec!["female".into(), "male".into()];
    let pair = |id: &str, low: &str, high: &str| DetailSliderView { id: id.into(), low: low.into(), high: high.into(), single: false, paired: false };
    let muscle = |id: &str, paired: bool| DetailSliderView { paired, ..pair(id, "decr", "incr") };
    let details = vec![
        DetailBlock { group: "muscles".into(), sliders: vec![muscle("neck", false), muscle("shoulder", true), muscle("arm_front", true), muscle("arm_back", true), muscle("calf", true)] },
        DetailBlock { group: "head".into(), sliders: vec![pair("head_age", "decr", "incr"), DetailSliderView { id: "head_oval".into(), low: "none".into(), high: "full".into(), single: true, paired: false }] },
        DetailBlock { group: "nose".into(), sliders: vec![pair("nose_trans_up", "down", "up"), pair("nose_hump", "decr", "incr"), pair("nose_curve", "concave", "convex")] },
        DetailBlock { group: "chin".into(), sliders: vec![pair("chin_width", "decr", "incr"), pair("chin_prognathism", "decr", "incr")] },
        DetailBlock { group: "measure".into(), sliders: vec![pair("m_waist_circ", "decr", "incr")] },
    ];
    let details: std::collections::BTreeMap<String, Vec<DetailBlock>> = [("female".to_string(), details.clone()), ("male".to_string(), details)].into_iter().collect();
    for (name, w, h, percent, left, right, want) in [
        ("character_shape", 2560, 1440, crate::gui::font_size::DEFAULT_PERCENT, "face", "body", &["Body shape", "Build", "Muscle", "heavier", "longer legs", "Ancestry", "European", "50", "Reset body shape", "Nose (1 changed)", "Nose bump", "Chin and jaw (1 changed)", "Reset this group"][..]),
        // The operator's own size of words, where one panel is open at a time.
        ("character_body_250", 2560, 1440, 250.0, "", "body", &["Undo", "Done", "Face", "Hair", "Clothes"][..]),
    ] {
        render_page_png_checked(
            name,
            w,
            h,
            percent,
            |ctx, theme, state| {
                state.build.showroom_mode = 1;
                state.build.showroom_return_to_picker = true;
                state.player.character_name = "Wanderer".into();
                state.player.characters.body_choices = choices.clone();
                state.player.characters.body_sliders = sliders.clone();
                state.player.appearance.body_type = "female".into();
                state.player.appearance.shape = [("muscle", 0.68), ("weight", 0.38), ("proportions", 0.55), ("african", 0.5), ("asian", 0.2), ("european", 0.3)]
                    .into_iter()
                    .map(|(k, v)| (k.to_string(), v))
                    .collect();
                state.player.characters.detail_sliders = details.clone();
                state.player.appearance.detail = [("nose_hump", 0.6), ("chin_width", -0.4), ("arm_front_left", 0.5), ("arm_front_right", 0.5)].into_iter().map(|(k, v)| (k.to_string(), v)).collect();
                crate::gui::pages::showroom::draw(ctx, theme, state);
                state.build.edit_look.open(left, right);
            },
            |_, out| {
                for want in want {
                    if crate::gui::screen_surface::find_text_in_shapes(&out.shapes, want).is_none() {
                        return Err(format!("the editor drew no {want:?}"));
                    }
                }
                Ok(())
            },
        );
    }
}

/// Edit look with its Hair and its Clothes open (docs/design/character-animation.md section 16): the hair style, brows and
/// lashes choosers and the grown hair's sliders as the engine publishes them, and the wardrobe, by their shipped ids and words.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_character_look() {
    use humanity_core::player_look::{DetailBlock, DetailSliderView, HAIR};
    let pair = |id: &str, low: &str, high: &str| DetailSliderView { id: id.into(), low: low.into(), high: high.into(), single: false, paired: false };
    let hair = vec![pair("hair_length", "shorter", "longer"), pair("hair_curl", "straighter", "curlier"), pair("hair_volume", "flatter", "fuller")];
    let blocks = vec![DetailBlock { group: HAIR.into(), sliders: hair }];
    let details: std::collections::BTreeMap<String, Vec<DetailBlock>> = [("female".to_string(), blocks.clone()), ("male".to_string(), blocks)].into_iter().collect();
    let clothes = [("mh_female_casualsuit01", "Casual top", "chest"), ("mh_shoes01", "Shoes", "feet")].map(|(id, name, slot)| (id.to_string(), name.to_string(), slot.to_string()));
    let slots = [("chest", "Chest"), ("feet", "Feet")].map(|(id, name)| (id.to_string(), name.to_string()));
    let ids = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<String>>();
    let wearables: std::collections::BTreeMap<String, Vec<String>> = [
        ("hair".to_string(), ids(&["bob01", "bob02", "long01", "ponytail01", "short02"])),
        ("brows".to_string(), ids(&["eyebrow001", "eyebrow002", "eyebrow003"])),
        ("lashes".to_string(), ids(&["eyelashes01", "eyelashes02"])),
    ]
    .into_iter()
    .collect();
    render_page_png_checked(
        "character_look",
        2560,
        1440,
        crate::gui::font_size::DEFAULT_PERCENT,
        |ctx, theme, state| {
            state.build.showroom_mode = 1;
            state.build.showroom_return_to_picker = true;
            state.player.character_name = "Wanderer".into();
            state.player.characters.body_choices = vec!["female".into(), "male".into()];
            state.player.characters.detail_sliders = details.clone();
            state.player.characters.wearables = wearables.clone();
            state.player.appearance.body_type = "female".into();
            state.player.appearance.hair_style = "bob01".into();
            state.player.characters.grown_hair = vec!["bob01".into()];
            state.player.cosmetics_list = clothes.to_vec();
            state.prefs.equipment_slots = slots.to_vec();
            crate::gui::pages::showroom::draw(ctx, theme, state);
            state.build.edit_look.open("hair", "clothes");
        },
        |_, out| {
            for want in ["Hair style", "Bob 1", "Brows", "Lashes", "curlier", "Casual top", "Undo", "Backdrop", "Done"] {
                if crate::gui::screen_surface::find_text_in_shapes(&out.shapes, want).is_none() {
                    return Err(format!("the page drew no {want:?}"));
                }
            }
            Ok(())
        },
    );
}

/// The Maps page's Planet view (v0.1146): the Seattle Center OSM region
/// rendered GPS-style (roads by class, building footprints, labels).
///
/// Since 2026-12-09 the places are cut from the packs on a worker thread, so the snapshot's first
/// frames pictured "Reading the map packs..." and the picture stood in for a map that was never
/// drawn (the seam review). The places are cut on this thread first (`planet_view::cut_places_now`), and
/// the check refuses a picture without a place's name in the map's footer. Seen red 2026-12-09
/// without the cut: "the Planet view drew no place (it pictured: Reading the map packs...)".
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_maps_planet() {
    crate::gui::pages::maps::planet_view::cut_places_now();
    render_page_png_checked(
        "maps_planet",
        1280,
        900,
        crate::gui::font_size::DEFAULT_PERCENT,
        |ctx, theme, state| {
            state.tools.maps.view = crate::gui::pages::maps::MapView::Planet;
            state.tools.maps.zoom = 2.0;
            crate::gui::pages::maps::draw(ctx, theme, state);
        },
        |_, out| {
            // The map's footer, drawn only under a place's map: "<place> (<lat>, <lon>) · <n> roads,
            // <n> buildings, <n> water in view · <the OpenStreetMap notice>", with roads in view.
            let reading = humanity_core::i18n::t("map_packs.reading");
            let footer = crate::gui::screen_surface::find_text_in_shapes(&out.shapes, " roads, ");
            match footer {
                Some(f) if !f.text.contains(" · 0 roads, ") && !f.text.starts_with(" (") => Ok(()),
                _ if crate::gui::screen_surface::find_text_in_shapes(&out.shapes, reading).is_some() => {
                    Err(format!("the Planet view drew no place (it pictured: {reading})"))
                }
                other => Err(format!("the Planet view drew no place with its roads: {:?}", other.map(|f| f.text))),
            }
        },
    );
}

/// The Market's in-app publish view (v0.1143): the shop + offering forms
/// rendered open, proving the whole form lays out (the plain market snapshot
/// shows the Directory browse; this one shows "+ Publish" clicked).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_market_publish() {
    render_page_png("market_publish", 1280, 1100, |ctx, theme, state| {
        // An identity is required for the form to render (real key material
        // is irrelevant to layout; publishing is never triggered here).
        if state.identity.identity_keys.is_none() {
            state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
            state.servers.server_url = "https://united-humanity.us".into();
            crate::gui::pages::market_publish::open(None);
        }
        crate::gui::pages::market::draw(ctx, theme, state);
    });
}
/// The Profile page on Body & Measurements, the identity unlocked: the private sections are kept
/// encrypted with the identity's key, so locked they draw read-only (BUG-427, 2026-11-28).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_profile() {
    render_page_png("profile", 1280, 900, |ctx, theme, state| {
        if state.identity.identity_keys.is_none() {
            state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
        }
        crate::gui::pages::profile_page::draw(ctx, theme, state);
    });
}
/// The Avatar page's Skills section (skills rung 1, 2026-11-14; the Profile page's until
/// 2026-12-20): the base set by family, each practised skill's stage in words, its "I can" list and
/// the bar to the next stage, then the abilities.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_avatar_skills() {
    render_page_png("avatar_skills", 1280, 1400, |ctx, theme, state| {
        ctx.root_ui(|root| egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding))
            .show(root, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    crate::gui::pages::avatar::skills::section(ui, theme, state, Some(true));
                });
            }));
    });
}

/// A ring's air as it stands with nothing wrong, by docs/design/ship-life-support.md section 12.3's
/// balance for the steel ship's 16,577 homes.
fn steady_air() -> humanity_systems::ship_air::ShipAirStatus {
    use humanity_systems::ship_air::{words, AirFlow, ShipAirStatus};
    let flow = |key, kg_a_home: f32| AirFlow { key, kg_day: kg_a_home * 16_577.0 };
    ShipAirStatus {
        ring: 1,
        state: words::GOOD,
        reason: words::STEADY,
        next: None,
        co2_ppm: 412.0,
        co2_low_ppm: 360.0,
        co2_high_ppm: 445.0,
        o2_pct: 20.9,
        humidity: 0.55,
        methane_ppm: 1.9,
        hole: None,
        takes_in: vec![flow(words::BY_PLANTS, 16.7)],
        gives_back: vec![flow(words::BY_SOIL, 15.6), flow(words::BY_PEOPLE, 0.78), flow(words::BY_ANIMALS, 0.34)],
    }
}

/// The Colony page (2026-12-20, top-menu-and-game-pages.md section 10): where your home is on the
/// shipped ship assembled at r0-32-0 (its address, as the Map's Find gives it), the colony's plant and a
/// home tied to it, drawing now and with a day's totals, the button to the Map, and the spaces for
/// the captain, the crew and the hangars, in data/gui/colony.json's order.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_colony() {
    render_page_png("colony", 1280, 900, |ctx, theme, state| {
        if state.build.ship_structure.is_none() {
            let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
            state.build.ship_structure = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&data, Some("r0-32-0")).ok();
        }
        state.world.colony_plant = Some(humanity_systems::ship_power::ShipPlant::new(&humanity_systems::ship_power::ShipPowerData::load(), 16_577.0, 2));
        state.world.power_ship = humanity_systems::electrical::ShipFeedReading { fed: true, drawn_w: 1840.0, returned_w: 0.0, drawn_wh: 21_600.0, returned_wh: 3_250.0 };
        state.world.ship_air = Some(steady_air());
        state.world.yard = Some(humanity_systems::yard::Shown {
            built: 0,
            sector: 37,
            sectors: 134,
            laid_t: 95_000_000.0,
            ring_t: 348_000_000.0,
            t_an_hour: 39_583.0,
            days_left: 266.3,
            limit: humanity_systems::yard::Limit::Power,
            load_every_h: 2.49,
            load_t: 100_000.0,
            asteroid_m: 543.0,
            power_gw: 57.0,
            given_t: 12.0,
            given_m2: 12.0 / 4.65,
            to_give_g: 4_000_000,
        });
        crate::gui::pages::colony::draw(ctx, theme, state);
    });
}

/// The Colony page with Earth chosen (2026-12-21, docs/design/colonies.md): the switch with Earth
/// lit, where your home is (not here), the planet card from the in-game Earth's file, the way to the
/// Map in a planet's words, and Earth's real market with milk's details open under its row.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_colony_earth() {
    render_page_png("colony_earth", 1280, 1300, |ctx, theme, state| {
        crate::gui::pages::colony::choose(ctx, "earth".to_string());
        crate::gui::pages::colony::market::open(ctx, "milk");
        crate::gui::pages::colony::draw(ctx, theme, state);
    });
}

/// The same at a phone's width, in one long picture: one table under another without
/// the United States' column, and cement's details one number under another.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_colony_earth_phone() {
    render_page_png_covered("colony_earth_phone", PHONE_UPRIGHT.0, 7000, 200.0, PHONE_BARS, |ctx, theme, state| {
        theme.touch_style(ctx);
        crate::gui::pages::colony::choose(ctx, "earth".to_string());
        crate::gui::pages::colony::market::open(ctx, "cement");
        crate::gui::pages::colony::draw(ctx, theme, state);
    });
}

/// The Profile page's Social links with the real logos (2026-11-29,
/// docs/reference/findings/2026-11-29-brand-logos-for-profile-links.md): every mark on the same tile,
/// logos in their brands' colours on white (Twitch, a YouTube channel, Facebook with no word beside
/// it, Instagram, GitHub, Bluesky), and neutral icons with their reason in words (a YouTube video,
/// TikTok, SoundCloud, Kick), and a plain link.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_profile_links() {
    render_page_png("profile_links", 1280, 1700, |ctx, theme, state| {
        state.profile.active_profile_section = "social".to_string();
        let link = |url: &str, friends_only: bool, stream: bool| crate::gui::pages::profile_links::EditLink { url: url.into(), friends_only, stream };
        state.profile.profile_links.links = vec![
            link("https://www.twitch.tv/shaostoul", false, true),
            link("https://www.youtube.com/@shaostoul", false, true),
            link("https://www.youtube.com/watch?v=abc123", true, false),
            link("https://www.facebook.com/profile.php?id=4", true, false),
            link("https://www.instagram.com/shaostoul", false, false),
            link("https://github.com/Shaostoul", false, false),
            link("https://bsky.app/profile/shaostoul.bsky.social", false, false),
            link("https://www.tiktok.com/@shaostoul", true, false),
            link("https://soundcloud.com/shaostoul", true, false),
            link("https://kick.com/shaostoul", true, false),
            link("https://united-humanity.us", false, false),
        ];
        crate::gui::pages::profile_page::draw(ctx, theme, state);
    });
}
/// The Workshop in a home: the shipped household's machines, some of its benches there and one without power, and the
/// recipes of recipes.csv. The page as a player sees it, with every recipe: engine/crossing_tests/ui_snapshots.rs.
fn draw_workshop(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    homes_state(state);
    if state.world.stations_here.is_empty() {
        state.world.stations_where = humanity_systems::construction::StationsWhere::Home;
        state.world.stations_here = ["workbench", "stove", "oven", "sewing_machine", "forge"].map(String::from).into();
        state.world.unpowered_station_types = ["forge".to_string()].into();
    }
    crate::gui::pages::workshop::draw(ctx, theme, state);
}

/// The recipe book on Roast Poultry with its cooking card (cooking rung 1, 2026-11-21): the
/// Realistic level with a food thermometer in the backpack, the card set to low heat for 20
/// minutes, so the thermometer reads under the safe line (the inside lags a low oven).
fn cooking_card_state(state: &mut GuiState, level: &str, thermometer: bool) {
    if state.acting.craft_selected.is_some() {
        return;
    }
    let idx = state.acting.craft_recipes.iter().position(|r| r.id == "cook_roast_chicken").expect("the roast recipe ships");
    state.acting.craft_selected = Some(idx);
    state.prefs.settings.set_level("cooking", level);
    // The backpack holds a thermometer exactly when asked: the demo backpack is a new character's
    // kit (2026-12-19), which packs one, so "without" empties its slot rather than trusting the kit.
    for slot in state.world.inventory_items.iter_mut() {
        if slot.as_ref().is_some_and(|s| s.item_id == "food_thermometer_0") {
            *slot = None;
        }
    }
    if thermometer {
        state.world.inventory_items.push(Some(GuiItemSlot { item_id: "food_thermometer_0".into(), name: "Food Thermometer".into(), quantity: 1, ..Default::default() }));
    }
    state.world.inventory_items.push(Some(GuiItemSlot { item_id: "raw_poultry_0".into(), name: "Raw Poultry".into(), quantity: 3, ..Default::default() }));
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_workshop_cooking() {
    crate::gui::pages::cooking_panel::set_choice("cook_roast_chicken", humanity_systems::cooking::Heat::Low, 20.0);
    render_page_png("workshop_cooking", 1280, 1100, |ctx, theme, state| {
        cooking_card_state(state, "realistic", true);
        draw_workshop(ctx, theme, state);
    });
}

/// Settings > Gameplay while in a server's shared world that plays Realistic (2026-11-21,
/// docs/design/server-rules.md): the note naming the server's rules, every ruled setting greyed at
/// Realistic's level and tagged "this server's rules", the person's own Off for body heat kept
/// underneath; Animation (personal) still the person's to change.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_settings_gameplay_joined() {
    render_page_png("settings_gameplay_joined", 960, 2600, |ctx, theme, state| {
        if state.prefs.settings.server_rules.is_none() {
            state.prefs.settings.set_level("body_heat", "off");
            let realistic = crate::relay::storage::GameplayRules::preset("realistic").unwrap();
            state.prefs.settings.server_rules = Some(crate::relay::storage::GameplayRules { levels: realistic.levels_in_play(), ..realistic });
        }
        settings_panel(ctx, theme, state, crate::gui::pages::settings::draw_gameplay_content);
    });
}

/// Server Settings > Rules of the game (2026-11-21): a Forgiving server, the admin picking
/// Custom (started from Realistic's levels, body heat moved to Forgiving), every ruled setting's
/// levels drawn, Apply lit because the pick differs from the server's.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_server_settings_rules() {
    render_page_png("server_settings_rules", 960, 1900, |ctx, theme, state| {
        if state.servers.server_settings.is_none() {
            state.servers.server_settings = Some(crate::relay::storage::ServerSettings::default());
            let mut levels = crate::relay::storage::GameplayRules::preset("realistic").unwrap().levels_in_play();
            levels.insert("body_heat".into(), "forgiving".into());
            state.servers.admin_console.rules_draft = Some(crate::relay::storage::GameplayRules::custom(levels));
        }
        theme.apply_to_egui(ctx);
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| crate::gui::pages::gameplay_rules_admin::draw(ui, theme, state));
        }));
    });
}

/// The same card in Simplified (the default): the station picks, no controls.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_workshop_cooking_simplified() {
    render_page_png("workshop_cooking_simplified", 1280, 1100, |ctx, theme, state| {
        cooking_card_state(state, "simplified", false);
        draw_workshop(ctx, theme, state);
    });
}

/// THE COOKING CARD SAYS WHAT THE LEVEL ALLOWS, read back from the drawn frame (no GPU): Realistic
/// with no thermometer shows no reading and says why; with one it shows the inside's temperature;
/// Simplified says the station picks; and every level shows poultry's safety line. Seen red
/// 2026-11-21 with the card's thermometer check removed (it read the backpack for nothing):
/// "Realistic without a thermometer shows the reading".
#[test]
fn the_cooking_card_says_what_the_level_allows() {
    let drawn = |level: &str, thermometer: bool| {
        let mut state = demo_state();
        cooking_card_state(&mut state, level, thermometer);
        let ctx = snapshot_ctx();
        let theme = load_theme();
        theme.apply_to_egui(&ctx);
        let mut out = None;
        for _ in 0..3 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 4000.0))), ..Default::default() };
            out = Some(ctx.run_pass(input, |ctx| draw_workshop(ctx, &theme, &mut state)));
        }
        out.expect("frames ran").shapes
    };
    let has = |shapes: &[egui::epaint::ClippedShape], q: &str| crate::gui::screen_surface::find_text_in_shapes(shapes, q).is_some();
    let reading = "Food thermometer: the inside";
    let none = drawn("realistic", false);
    assert!(!has(&none, reading), "Realistic without a thermometer shows the reading");
    assert!(has(&none, "You have no food thermometer"), "Realistic without a thermometer says why it shows no reading");
    let with = drawn("realistic", true);
    assert!(has(&with, reading), "Realistic with a thermometer shows the inside's temperature");
    let simple = drawn("simplified", false);
    assert!(has(&simple, "The station picks the heat and the time"), "Simplified says the station picks");
    for (level, shapes) in [("realistic", &none), ("realistic with a thermometer", &with), ("simplified", &simple)] {
        assert!(has(shapes, "74 C (165 F)"), "poultry's safety line shows in {level}");
    }
}

/// The preserving card's state (preserving rung 1, 2026-11-21): Can Carrots selected at `level`,
/// the kit's carrots, jars and knife in the backpack, and the pressure canner in the backpack or, as the
/// homestead keeps it (data/crafting/tools.ron `at_home`), in home storage at home.
fn preserving_card_state(state: &mut GuiState, level: &str) {
    preserving_card_state_with(state, level, false);
}

fn preserving_card_state_with(state: &mut GuiState, level: &str, canner_at_home: bool) {
    if state.acting.craft_selected.is_some() {
        return;
    }
    let idx = state.acting.craft_recipes.iter().position(|r| r.id == "can_carrots").expect("the carrot canning recipe ships");
    state.acting.craft_selected = Some(idx);
    state.prefs.settings.set_level("preserving", level);
    for (id, name, n) in [("vegetable_carrot_0", "Carrot", 4), ("canning_jar_0", "Canning Jar (pint)", 2), ("knife_utility_0", "Utility Knife", 1), ("pressure_canner_0", "Pressure Canner", 1)] {
        if id == "pressure_canner_0" && canner_at_home {
            state.homes.home_storage_here = true;
            state.homes.home_stock.insert(id.to_string(), n);
            continue;
        }
        state.world.inventory_items.push(Some(GuiItemSlot { item_id: id.into(), name: name.into(), quantity: n, ..Default::default() }));
    }
}

/// The preserving card in Guided with carrots put in a boiling-water canner: the tested table, the
/// lethal hazard, and the red "BOTULISM RISK" before the start.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_workshop_preserving() {
    crate::gui::pages::preserving_panel::set_choice(humanity_systems::preserving::Choice {
        recipe: "can_carrots".into(),
        method: "boiling_water".into(),
        time: 60.0,
        psi: 0.0,
        vented: false,
    });
    render_page_png("workshop_preserving", 1280, 1200, |ctx, theme, state| {
        preserving_card_state(state, "guided");
        draw_workshop(ctx, theme, state);
    });
}

/// The same card in Simplified (the default): the canner picks the tested process, no controls;
/// the pressure canner in home storage, as the homestead keeps it ("in home storage (it stays at
/// home)", and the craft offered).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_workshop_preserving_simplified() {
    render_page_png("workshop_preserving_simplified", 1280, 1200, |ctx, theme, state| {
        preserving_card_state_with(state, "simplified", true);
        draw_workshop(ctx, theme, state);
    });
}

/// The same card in Realistic with carrots put in a boiling-water canner: the tested table and the
/// lethal hazard, and no verdict before the start (2026-11-21, the third level's snapshot).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_workshop_preserving_realistic() {
    crate::gui::pages::preserving_panel::set_choice(humanity_systems::preserving::Choice {
        recipe: "can_carrots".into(),
        method: "boiling_water".into(),
        time: 60.0,
        psi: 0.0,
        vented: false,
    });
    render_page_png("workshop_preserving_realistic", 1280, 1200, |ctx, theme, state| {
        preserving_card_state(state, "realistic");
        draw_workshop(ctx, theme, state);
    });
}

/// THE PRESERVING CARD SAYS WHAT THE LEVEL ALLOWS, read back from the drawn frame (no GPU): every
/// level shows the tested pressure table and the lethal hazard for a low-acid food; Simplified says
/// the station picks; Guided with carrots in a boiling-water canner says BOTULISM RISK before the
/// start; Realistic, choosing the same, judges nothing. Seen red with the card's Guided verdict
/// shown at every level: "Realistic judges nothing before the start". Seen red again 2026-11-21 with
/// food_system.ron's Can Carrots marked an acid food (scratchpad pres1-faults2.js): "the lethal hazard
/// shows in simplified".
#[test]
fn the_preserving_card_says_what_the_level_allows() {
    crate::gui::pages::preserving_panel::set_choice(humanity_systems::preserving::Choice {
        recipe: "can_carrots".into(),
        method: "boiling_water".into(),
        time: 60.0,
        psi: 0.0,
        vented: false,
    });
    let drawn = |level: &str| {
        let mut state = demo_state();
        preserving_card_state(&mut state, level);
        let ctx = snapshot_ctx();
        let theme = load_theme();
        theme.apply_to_egui(&ctx);
        let mut out = None;
        for _ in 0..3 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 4000.0))), ..Default::default() };
            out = Some(ctx.run_pass(input, |ctx| draw_workshop(ctx, &theme, &mut state)));
        }
        out.expect("frames ran").shapes
    };
    let has = |shapes: &[egui::epaint::ClippedShape], q: &str| crate::gui::screen_surface::find_text_in_shapes(shapes, q).is_some();
    let simple = drawn("simplified");
    let guided = drawn("guided");
    let real = drawn("realistic");
    for (level, shapes) in [("simplified", &simple), ("guided", &guided), ("realistic", &real)] {
        assert!(has(shapes, "Weighted-gauge pressure canner: pints 25 min"), "the tested table shows in {level}");
        assert!(has(shapes, "Lethal if done wrong"), "the lethal hazard shows in {level}");
    }
    assert!(has(&simple, "The station picks"), "Simplified says the station picks");
    assert!(has(&guided, "BOTULISM RISK"), "Guided says before the start that carrots in boiling water carry a botulism risk");
    assert!(!has(&real, "It will come out"), "Realistic judges nothing before the start");
}

/// The Tools card and the line under a greyed Craft button name a tool the
/// way the Ingredients and Produces cards name a part ("Wrench Adjustable"),
/// never by its item id. Headless (no GPU): the drawn text is read back from
/// the frame's shapes. Every part is in home storage and no tool is carried,
/// so the button is greyed for the tool alone. Seen red before the fix: "the
/// Tools card names wrench_adjustable_0 by its item id".
#[test]
fn crafting_names_tools_like_parts() {
    let mut state = demo_state();
    // A bicycle is put together by hand at the bench (whole vehicles are the dock's printer's, with no hand tools).
    let idx = state.acting.craft_recipes.iter().position(|r| r.id == "build_bicycle").expect("the bicycle recipe ships");
    let recipe = state.acting.craft_recipes[idx].clone();
    assert!(!recipe.tools.is_empty(), "the bicycle needs hand tools");
    state.acting.craft_selected = Some(idx);
    state.homes.home_storage_here = true;
    state.world.stations_where = humanity_systems::construction::StationsWhere::Home;
    for (id, need) in &recipe.inputs {
        state.homes.home_stock.insert(id.clone(), *need);
    }
    // None of the tools in the backpack, so the button is greyed for a tool: the demo backpack is a
    // new character's kit (2026-12-19), which packs hand tools.
    for slot in state.world.inventory_items.iter_mut() {
        if slot.as_ref().is_some_and(|s| recipe.tools.contains(&s.item_id)) {
            *slot = None;
        }
    }
    let ctx = snapshot_ctx();
    let theme = load_theme();
    theme.apply_to_egui(&ctx);
    let mut out = None;
    for _ in 0..3 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 4000.0))),
            ..Default::default()
        };
        out = Some(ctx.run_pass(input, |ctx| draw_workshop(ctx, &theme, &mut state)));
    }
    let shapes = out.expect("frames ran").shapes;
    let drawn = |t: &str| crate::gui::screen_surface::find_text_in_shapes(&shapes, t).is_some();
    for tool in &recipe.tools {
        assert!(!drawn(tool), "the Tools card names {tool} by its item id");
        assert!(drawn(&crate::gui::pages::crafting::item_name(&state, tool)), "{tool} is named as a part is");
    }
    let first = crate::gui::pages::crafting::item_name(&state, &recipe.tools[0]);
    assert!(drawn(&format!("Needs a {first} in your backpack")), "the greyed button says which tool, by name");
}
// The Library as it opens: the catalog's default document, "HumanityOS on One Page" (2026-12-20).
page_snapshot!(snapshot_library, "library", library, 1280, 900);

/// A SHORT Library document that has siblings, so the ladder footer at the foot of the
/// page is actually photographed. The plain page snapshot opens whichever
/// document happens to be first, which today is alone on its shelf, so the
/// footer never appears there and a regression in it would be invisible.
/// The document is chosen to have a neighbour on EACH side, so one picture
/// guards both buttons. Short matters too: on a long document the footer sits far below the captured
/// viewport, and a snapshot that cannot show the thing it guards is not a guard.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_library_ladder() {
    render_page_png("library_ladder", 1280, 900, |ctx, theme, state| {
        assert!(
            crate::gui::pages::library::show_doc(state, "04-contributing"),
            "the Library no longer ships 04-contributing; pick another SHORT document with a neighbour on each side"
        );
        crate::gui::pages::library::draw(ctx, theme, state);
    });
}

/// The Library's search, in a person's own words (2026-12-22, front-door.md section 7.4): the guides
/// for a dying basil in the rail, each with the section it opens at.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_library_search() {
    render_page_png("library_search", 1280, 900, |ctx, theme, state| {
        crate::gui::pages::library::search::type_words("my basil is dying");
        crate::gui::pages::library::draw(ctx, theme, state);
    });
    // The page's state is the thread's, which the next picture shares.
    crate::gui::pages::library::search::type_words("");
}

/// The Library's third face: the syllabus ("What there is to learn"), which is its map of
/// ITSELF. Worth its own picture because the page snapshot opens on a document and this view is
/// otherwise only reachable by clicking, so a regression here would be invisible.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_curriculum() {
    render_page_png("curriculum", 1280, 900, |ctx, theme, state| {
        crate::gui::pages::library::show_curriculum();
        crate::gui::pages::library::draw(ctx, theme, state);
    });
}

/// The Library's fourth face, Things (2026-12-08, docs/design/library-catalog.md): the shipped
/// catalog read once, opened at `place` in `view` and searched for `search`, then the page drawn.
fn library_things(name: &str, px: (u32, u32), phone: bool, view: crate::gui::pages::library::ThingsView, place: &str, search: &str) {
    use crate::gui::pages::library as lib;
    let ready = std::cell::Cell::new(false);
    let frame = |ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState| {
        if !ready.replace(true) {
            lib::use_things(lib::Things::from_dir(&humanity_core::storage::data_dir()));
            lib::set_things_view(view);
            lib::show_place(state, place);
            lib::set_things_search(search);
        }
        lib::draw(ctx, theme, state);
    };
    if phone {
        render_page_png_covered(name, px.0, px.1, 200.0, PHONE_BARS, frame);
    } else {
        render_page_png(name, px.0, px.1, frame);
    }
}

/// Every real thing as tiles: the shelves of lists, the view toggle, a tile each.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_library_things_tiles() {
    library_things("library_things_tiles", (1280, 900), false, crate::gui::pages::library::ThingsView::Cards, "things", "");
}

/// The plants as the detailed list: a row each with its kind, its sentence and its numbers.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_library_things_list() {
    library_things("library_things_list", (1280, 900), false, crate::gui::pages::library::ThingsView::List, "things/plants", "");
}

/// The plants as the spreadsheet: their columns with units, the kinds as chips.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_library_things_table() {
    library_things("library_things_table", (1280, 900), false, crate::gui::pages::library::ThingsView::Table, "things/plants", "");
}

/// Garlic's entry: the real plant's numbers with their ranges, the game's, what it is harvested as,
/// its good neighbours, where it is used.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_library_things_entry() {
    library_things("library_things_entry", (1280, 900), false, crate::gui::pages::library::ThingsView::Cards, "thing/plants/garlic", "");
}

/// On a phone (412 x 915 points drawn at 2x, the bars grey): the reader alone with the Shelves and
/// Reading buttons, a search for "garlic" as tiles.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_library_things_phone() {
    library_things("library_things_phone", PHONE_UPRIGHT, true, crate::gui::pages::library::ThingsView::Cards, "things", "garlic");
}

/// The phone's spreadsheet: the plants' columns scroll sideways inside the reader.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_library_things_phone_table() {
    library_things("library_things_phone_table", PHONE_UPRIGHT, true, crate::gui::pages::library::ThingsView::Table, "things/plants", "");
}

/// The phone's entry for garlic.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_library_things_phone_entry() {
    library_things("library_things_phone_entry", PHONE_UPRIGHT, true, crate::gui::pages::library::ThingsView::Cards, "thing/plants/garlic", "");
}
// snapshot_votes is a hand-written test above (needs injected proposal
// state to show the real feed; the bare macro version rendered an empty page).

/// Check a coin open on the Donate page with a whole report below it, as tall as the page is then: the
/// report kept for the tests (tests/fixtures/coins/reports/). On a phone that part alone, because the whole
/// page with it is taller than a picture may be (8192 dots).
fn check_a_coin(name: &str, px: (u32, u32), phone: bool, report: &str) {
    let frame = |ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState| {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("tests/fixtures/coins/reports").join(report);
        let report: humanity_protocol::coin_facts::Report = serde_json::from_str(&std::fs::read_to_string(path).expect("the kept report")).expect("it parses");
        // A made-up week of prices, always the same.
        let end = 1_798_761_600;
        let week = crate::gui::pages::coin_prices::Past { series: humanity_protocol::candles::made_up(3_600, 168, end), since: end - 168 * 3_600, each: Some(end - 168 * 3_600), coins: 1_000_000.0 };
        state.market.coin_check.prices = crate::gui::pages::coin_prices::CoinPrices::told(&report.address, Ok(week));
        state.market.coin_check.address = report.address.clone();
        state.market.coin_check.told = Some(Ok(report));
        crate::gui::pages::coin_check::open(ctx, state); // told already, so nobody is asked
        if phone {
            // The page above it is taller than a picture can be.
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| crate::gui::pages::coin_check::section(ui, theme, state)));
        } else {
            crate::gui::pages::donate::draw(ctx, theme, state);
        }
    };
    if phone {
        render_page_png_covered(name, px.0, px.1, 200.0, PHONE_BARS, frame);
    } else {
        render_page_png(name, px.0, px.1, frame);
    }
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_check_a_coin() {
    check_a_coin("check_a_coin", (1280, 5600), false, "pump-fee-to-github.json");
    check_a_coin("check_a_coin_rules", (1280, 5800), false, "dollar-newer.json");
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_check_a_coin_phone() {
    check_a_coin("check_a_coin_phone", (PHONE_UPRIGHT.0, 8000), true, "pump-fee-to-github.json");
}
/// The Avatar page opened at its Quests section (the Quests page folded into Play, 2026-12-19), in a
/// window with room for three columns: You, Your home and the quests side by side, Crafting under
/// You, the quests' column scrolled to them.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_quests() {
    render_page_png("quests", 1280, 900, |ctx, theme, state| {
        state.shell.avatar_focus = Some("quests");
        crate::gui::pages::avatar::draw(ctx, theme, state);
    });
}

/// The shipped quests (data/quests), for the Avatar page's Quests section's snapshots.
fn shipped_quests() -> humanity_systems::quests::QuestRegistry {
    in_asked_language("quests"); // Before they are read: their words are laid over as they load.
    humanity_systems::quests::QuestRegistry::load(std::path::Path::new("data"))
}

/// The words a snapshot reads without the game's registries: the front door opens on the
/// Commons, and an item or skill id reads as its words ("iron_beads_g" is "Iron Beads").
fn snapshot_words<R>(f: impl FnOnce(&humanity_systems::quests::chain::Words) -> R) -> R {
    let step = |d: &str| d.replace("{front_door_opens_on}", "the Commons");
    let name = |id: &str| {
        id.trim_end_matches("_g")
            .trim_end_matches(|c: char| c.is_ascii_digit() || c == '_')
            .split('_')
            .map(|w| {
                let mut c = w.chars();
                c.next().map(|first| first.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    f(&humanity_systems::quests::chain::Words { step: &step, item: &name, skill: &name })
}

/// A quest under way at `step` (0-based), its card made the way the quest mirror makes it.
fn snapshot_quest(reg: &humanity_systems::quests::QuestRegistry, id: &str, step: usize) -> GuiQuest {
    let active = humanity_systems::quests::ActiveQuest { quest_id: id.into(), current_step: step, progress: Default::default() };
    snapshot_words(|w| GuiQuest::active(Some(reg), &active, w))
}

/// After the habitat: the opening, Toolsmith and Build First Habitat finished, every quest that
/// needs the habitat under way (finishing it starts them all), Start Farming on its second step.
fn after_the_habitat(reg: &humanity_systems::quests::QuestRegistry) -> humanity_systems::quests::QuestTracker {
    let mut branches: Vec<&str> = reg
        .quests
        .values()
        .filter(|q| q.after.names("tutorial_first_habitat"))
        .map(|q| q.id.as_str())
        .collect();
    branches.sort();
    humanity_systems::quests::QuestTracker {
        active_quests: branches
            .into_iter()
            .map(|id| humanity_systems::quests::ActiveQuest {
                quest_id: id.into(),
                current_step: usize::from(id == "tutorial_farming_basics"),
                progress: Default::default(),
            })
            .collect(),
        completed_quests: vec!["gs_first_steps".into(), "gs_toolsmith".into(), "tutorial_first_habitat".into()],
        tracked: None,
    }
}

/// Avatar's Quests section after the habitat (2026-10-30): its four branches under way side by side,
/// the finished quests in the column beside them.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_quests_branches() {
    let reg = shipped_quests();
    let tracker = after_the_habitat(&reg);
    render_page_png("quests_branches", 1280, 900, |ctx, theme, state| {
        state.player.quests = tracker.active_quests.iter().map(|a| snapshot_quest(&reg, &a.quest_id, a.current_step)).collect();
        state.player.quests.extend(tracker.completed_quests.iter().map(|c| GuiQuest::completed(Some(&reg), c)));
        state.shell.avatar_focus = Some("quests");
        crate::gui::pages::avatar::draw(ctx, theme, state);
    });
}

/// Three survival quests under way (2026-11-20, docs/design/quest-chains.md rung 1): Water First
/// holding its Hydration (the Keep step's reading, band and hours held under the step), Food First
/// on its 2,000 kcal day and shown on the HUD ("Shown on your HUD" under it, "Show on HUD" under the
/// others), A Night's Sleep; the other survival chains offered under Available.
fn survival_quests_state(state: &mut crate::gui::GuiState) {
    let reg = shipped_quests();
    let vitals = humanity_core::ecs::components::Vitals { hydration: 72.0, ..Default::default() };
    let mut ledger = humanity_systems::intake::IntakeLedger::default();
    let now = 30.0 * 3600.0;
    ledger.add(now - 2.0 * 3600.0, &humanity_systems::intake::Intake { kcal: 1250.0, water_l: 1.4, ..Default::default() });
    let body = humanity_systems::quests::readings::Body { vitals: Some(&vitals), intake: Some(&ledger), now_s: now };
    let quest = |id: &str, step: usize, held_h: Option<f64>, tracked: bool| {
        let mut progress = std::collections::HashMap::new();
        if let Some(h) = held_h {
            progress.insert(humanity_systems::quests::keep_since_key(step), (now - h * 3600.0) as u32);
        }
        let mut q = snapshot_quest(&reg, id, step);
        q.keep_line = crate::gui::keep_line(&reg.get(id).unwrap().steps[step].objective, step, &progress, &body);
        q.tracked = tracked;
        q
    };
    state.player.quests = vec![quest("water_first", 4, Some(5.0), false), quest("food_first", 2, None, true), quest("rest_first", 1, Some(20.0), false)];
    state.player.quests.push(GuiQuest::completed(Some(&reg), "gs_first_steps"));
    state.player.quests_available = ["aid_first", "clean_first"]
        .iter()
        .map(|id| {
            let d = reg.get(id).unwrap();
            crate::gui::GuiAvailableQuest { id: d.id.clone(), name: d.name.clone(), description: d.description.clone() }
        })
        .collect();
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_quests_survival() {
    render_page_png("quests_survival", 1280, 1000, |ctx, theme, state| {
        survival_quests_state(state);
        state.shell.avatar_focus = Some("quests");
        crate::gui::pages::avatar::draw(ctx, theme, state);
    });
}

/// The HUD with those three survival quests running: it shows Food First, the tracked one, not
/// Water First, the first accepted (P2).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_hud_quests() {
    render_page_png("hud_quests", 900, 300, |ctx, theme, state| {
        survival_quests_state(state);
        ctx.root_ui(|root| egui::CentralPanel::default().frame(egui::Frame::NONE.fill(theme.bg_primary())).show(root, |_ui| {}));
        crate::gui::pages::hud::draw(ctx, theme, state, 0.0, glam::Mat4::IDENTITY, glam::Vec3::ZERO);
    });
}

/// The chain window open on `focus` over Avatar's Quests section, as `reveal` shows it.
fn quest_chain_png(name: &str, h: u32, tracker: humanity_systems::quests::QuestTracker, focus: &str, reveal: humanity_systems::quests::chain::Reveal) {
    let reg = shipped_quests();
    let view = snapshot_words(|w| humanity_systems::quests::chain::build(&reg, &tracker, focus, reveal, w)).expect("the chain");
    render_page_png(name, 1280, h, |ctx, theme, state| {
        state.player.quest_chain_open = Some(focus.to_string());
        state.player.quest_chain = Some(view.clone());
        state.shell.avatar_focus = Some("quests");
        crate::gui::pages::avatar::draw(ctx, theme, state);
    });
}

/// The operator's own step, 2026-10-30: First Steps on its second step of eight.
fn on_the_second_step() -> humanity_systems::quests::QuestTracker {
    humanity_systems::quests::QuestTracker {
        active_quests: vec![humanity_systems::quests::ActiveQuest { quest_id: "gs_first_steps".into(), current_step: 1, progress: Default::default() }],
        completed_quests: Vec::new(),
        tracked: None,
    }
}

/// The chain window in normal play on the operator's step: the finished step, the one he is on,
/// "6 more steps to discover" and "More quests to discover", nothing ahead named.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_quests_chain_first_steps() {
    quest_chain_png("quests_chain_first_steps", 900, on_the_second_step(), "gs_first_steps", humanity_systems::quests::chain::Reveal::Learned);
}

/// The chain window in normal play mid-chain: Start Farming opened after the habitat, the
/// finished quests above it, the habitat's branches as a tree, what follows each one hidden.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_quests_chain_branches() {
    quest_chain_png("quests_chain_branches", 1100, after_the_habitat(&shipped_quests()), "tutorial_farming_basics", humanity_systems::quests::chain::Reveal::Learned);
}

/// The chain window in the Dev view on the operator's step: every quest and step of the chain,
/// the ones he has not reached yet dimmed.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_quests_chain_dev() {
    quest_chain_png("quests_chain_dev", 1400, on_the_second_step(), "gs_first_steps", humanity_systems::quests::chain::Reveal::All);
}

/// Cook It Through (cooking rung 1, 2026-11-21) in its chain window, every step shown (the
/// developer's view): Food First done, the how-to read, the thermometer step next.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_quests_cook_it_through() {
    let tracker = humanity_systems::quests::QuestTracker {
        active_quests: vec![humanity_systems::quests::ActiveQuest { quest_id: "food_cook".into(), current_step: 1, progress: Default::default() }],
        completed_quests: vec!["food_first".into()],
        tracked: Some("food_cook".into()),
    };
    quest_chain_png("quests_cook_it_through", 1100, tracker, "food_cook", humanity_systems::quests::chain::Reveal::All);
}

/// Can It (preserving rung 1, 2026-11-21) in its chain window, every step shown: Keep It done, the
/// guide read, the applesauce jar next.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_quests_can_it() {
    let tracker = humanity_systems::quests::QuestTracker {
        active_quests: vec![humanity_systems::quests::ActiveQuest { quest_id: "food_keep_can".into(), current_step: 1, progress: Default::default() }],
        completed_quests: vec!["food_first".into(), "food_keep".into()],
        tracked: Some("food_keep_can".into()),
    };
    quest_chain_png("quests_can_it", 1100, tracker, "food_keep_can", humanity_systems::quests::chain::Reveal::All);
}
/// The Calendar (organisations rung 3a) for an unlocked identity: June 2026 with the 21st picked, my
/// own events on it (one timed with a place and details, one repeating weekly, one called off, one
/// of three days) and the form ready for a new one.
pub(crate) fn calendar_sample(state: &mut GuiState) {
    use humanity_protocol::calendar::{Event, Repeat};
    // Organisations' events (rung 3d): my own Cart crew (I organise it: Edit and Cancel event) with
    // its route on the 21st, and the Community garden (I am a member: read-only) with its work party.
    use crate::gui::calendar_orgs::tests::{all_day, org_of_two, person, seed, share};
    use humanity_protocol::org::{Act, OrgEvent};
    let (mut me, mut them) = (person(7), person(8));
    let crew = org_of_two(&mut me, &mut them, "Cart crew");
    let garden = org_of_two(&mut them, &mut me, "Community garden");
    let route = OrgEvent { day: None, at: Some(1_782_050_400_000), until: Some(1_782_057_600_000), place: Some("From the hall".into()), color: Some("#e74c3c".into()), ..all_day('e', "Cart route", "2026-06-21") };
    me.chat.orgs_page.sign(&seed(&me), &crew, Act::Event { event: route }).unwrap();
    them.chat.orgs_page.sign(&seed(&them), &garden, Act::Event { event: all_day('f', "Work party", "2026-06-21") }).unwrap();
    share(&them, &mut me, &garden);
    // Answers (rung 3e): mine on both cards, and the other member's Going to the route.
    use humanity_protocol::org_answers::{Rsvp, Say};
    me.chat.orgs_page.answer(&seed(&me), &crew, &"e".repeat(32), 0, Say::Yes).unwrap();
    me.chat.orgs_page.answer(&seed(&me), &garden, &"f".repeat(32), 0, Say::Maybe).unwrap();
    let them_did = humanity_protocol::did::did_for_pubkey(&hex::decode(&them.profile.profile_public_key).unwrap());
    me.chat.orgs_page.answers_edit(&crew, |b| b.keep(&them_did, &Rsvp { event: "e".repeat(32), n: 0, say: Say::Yes, at: 1 }));
    state.chat.orgs_page = std::mem::take(&mut me.chat.orgs_page);
    state.identity.identity_keys = me.identity.identity_keys.clone();
    state.profile.profile_public_key = me.profile.profile_public_key.clone();
    state.tools.cal_year = 2026;
    state.tools.cal_month = 6;
    state.tools.cal_selected_day = 21;
    let event = |id: char, title: &str| {
        let mut e = Event::gone(&id.to_string().repeat(32), 1);
        e.deleted = false;
        e.title = title.into();
        e
    };
    // 09:00 to 10:30 UTC (the lib tests show times in UTC).
    let mut harvest = event('a', "Harvest lettuce");
    harvest.at = Some(1_782_032_400_000);
    harvest.until = Some(1_782_037_800_000);
    harvest.place = "Tower B".into();
    harvest.details = "Outer leaves first; the hearts keep growing.".into();
    harvest.color = Some("#2ecc71".into());
    harvest.remind = Some(60);
    let mut volunteer = event('b', "Volunteer (Sponsor-a-Can)");
    volunteer.at = Some(1_781_683_200_000);
    volunteer.until = Some(1_781_690_400_000);
    volunteer.repeat = Some(Repeat::Weekly);
    volunteer.color = Some("#3498db".into());
    let mut market = event('c', "Seed swap");
    market.day = Some("2026-06-21".into());
    market.cancelled = true;
    market.color = Some("#e67e22".into());
    let mut fair = event('d', "County fair");
    fair.day = Some("2026-06-19".into());
    fair.last_day = Some("2026-06-21".into());
    fair.color = Some("#9b59b6".into());
    state.tools.calendar = crate::gui::calendar_mine::Keep::in_memory_for(&me.profile.profile_public_key, vec![harvest, volunteer, market, fair]);
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_calendar() {
    render_page_png("calendar", 1280, 1100, |ctx, theme, state| {
        if !crate::gui::calendar_mine::ready(state) {
            calendar_sample(state);
        }
        crate::gui::pages::calendar::draw(ctx, theme, state);
    });
}

/// The same on the operator's phone held upright (412 x 915 points, drawn at 200%): the month first,
/// then the day's events and the form, each the whole width.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_calendar_phone() {
    humanity_core::platform::device::set_phone_preview(true);
    let _off = NavPhonePreviewOff;
    render_page_png_covered("calendar_phone", PHONE_UPRIGHT.0, PHONE_UPRIGHT.1, 200.0, PHONE_BARS, |ctx, theme, state| {
        if !crate::gui::calendar_mine::ready(state) {
            calendar_sample(state);
        }
        crate::gui::pages::calendar::draw(ctx, theme, state);
    });
}
/// Notes for an unlocked identity (kept encrypted per identity since 2026-12-17, BUG-533; locked, the
/// page says they open with it): the sample's two notes, the garden plan open.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_notes() {
    render_page_png("notes", 1280, 900, |ctx, theme, state| {
        if state.identity.identity_keys.is_none() {
            state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
            state.profile.profile_public_key = "ab12cd34".into();
        }
        crate::gui::pages::notes::draw(ctx, theme, state);
    });
}

/// Your stuff (docs/design/stuff.md rung 1) for an unlocked identity: things in three places and one
/// with no place yet, one lent out, one that runs out, and the drill open for changing.
fn stuff_sample(state: &mut GuiState) {
    use crate::gui::stuff_store::{Item, Keep};
    state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
    state.profile.profile_public_key = "ab12cd34".into();
    let mut drill = Item::new("Cordless drill", 1);
    drill.id = "a".repeat(32);
    drill.place = "Garage, shelf 3".into();
    drill.lent_to = "Marcus".into();
    drill.notes = "18 V. The charger is in the kitchen drawer.".into();
    let mut ladder = Item::new("Ladder", 2);
    ladder.place = "Garage, shelf 3".into();
    let mut rice = Item::new("Rice, 1 kg bags", 3);
    rice.place = "Pantry".into();
    rice.count = 12;
    rice.runs_out = true;
    let mut coat = Item::new("Winter coat", 4);
    coat.place = "Hall closet".into();
    let lamp = Item::new("Camping lantern", 5);
    state.tools.stuff = Keep::in_memory_for("ab12cd34", vec![drill, ladder, rice, coat, lamp]);
    crate::gui::pages::stuff::open_for_test(Some(&"a".repeat(32)));
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_stuff() {
    render_page_png("stuff", 1280, 1000, |ctx, theme, state| {
        if state.tools.stuff.items.is_empty() {
            stuff_sample(state);
        }
        crate::gui::pages::stuff::draw(ctx, theme, state);
    });
}

/// Your earnings of one year, made up, with a fee in coins open (docs/design/earnings.md), on a computer and on a phone.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_earnings() {
    let page = |ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState| {
        if state.tools.earnings.items.is_empty() {
            let saved = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/earnings-v1.json"));
            let saved: serde_json::Value = serde_json::from_str(saved).unwrap();
            // The whole ones, and one half done.
            let items: Vec<_> = (0..8).filter(|i| *i != 6).map(|i| serde_json::from_value(saved["items"][i].clone()).unwrap()).collect();
            state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
            state.profile.profile_public_key = "ab12cd34".into();
            state.tools.earnings = crate::gui::earnings_store::Keep::in_memory_for("ab12cd34", items);
            crate::gui::pages::earnings::open_for_test(Some(&"b".repeat(32)), Some("2027"));
        }
        crate::gui::pages::earnings::draw(ctx, theme, state);
    };
    render_page_png("earnings", 1280, 1300, page);
    render_page_png("earnings_phone", 412, 1900, page);
    // Coins over two wallets and a year, with a sale open whose coins came from two entries.
    let coins = |ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState| {
        if state.tools.earnings.items.is_empty() {
            let saved = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/earnings-v1.json"));
            let saved: serde_json::Value = serde_json::from_str(saved).unwrap();
            let mut items: Vec<humanity_protocol::earnings::Entry> = serde_json::from_value(saved["coins"]["items"].clone()).unwrap();
            for e in &mut items {
                e.who = if e.wallet.trim().eq_ignore_ascii_case("launcher") { "Example Launcher" } else { "Example Exchange" }.into();
            }
            let open = items[5].id.clone();
            state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
            state.profile.profile_public_key = "ab12cd34".into();
            state.tools.earnings = crate::gui::earnings_store::Keep::in_memory_for("ab12cd34", items);
            crate::gui::pages::earnings::open_for_test(Some(&open), Some("2027"));
        }
        crate::gui::pages::earnings::draw(ctx, theme, state);
    };
    render_page_png("earnings_coins", 1280, 1500, coins);
    render_page_png("earnings_coins_phone", 412, 2300, coins);
}

/// A thing whose number a recall names, open (pages/stuff_recalls.rs), on a computer and on a phone. The recalls are
/// the four the tests keep.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_stuff_recalls() {
    use crate::gui::stuff_store::Item;
    let page = |ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState| {
        if state.tools.stuff.items.is_empty() {
            stuff_sample(state);
            let mut plane = Item::new("Model airplane", 6);
            plane.model = "4161".into();
            crate::gui::pages::stuff::open_for_test(Some(&plane.id));
            state.tools.stuff.items[0].model = "PCL206B".into();
            state.tools.stuff.items.push(plane);
            let saved = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/recalls-v1.json"));
            let saved: serde_json::Value = serde_json::from_str(saved).unwrap();
            state.tools.recalls.list = crate::gui::pages::people::Asked::Done(Ok(serde_json::from_value(saved["handed_on"].clone()).unwrap()));
        }
        crate::gui::pages::stuff::draw(ctx, theme, state);
    };
    render_page_png("stuff_recalls", 1280, 1000, page);
    humanity_core::platform::device::set_phone_preview(true);
    let _off = NavPhonePreviewOff;
    render_page_png_covered("stuff_recalls_phone", PHONE_UPRIGHT.0, 3200, 200.0, PHONE_BARS, page);
}

/// The same on the operator's phone held upright (412 x 915 points, drawn at 200%): one column.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_stuff_phone() {
    humanity_core::platform::device::set_phone_preview(true);
    let _off = NavPhonePreviewOff;
    render_page_png_covered("stuff_phone", PHONE_UPRIGHT.0, PHONE_UPRIGHT.1, 200.0, PHONE_BARS, |ctx, theme, state| {
        if state.tools.stuff.items.is_empty() {
            stuff_sample(state);
        }
        crate::gui::pages::stuff::draw(ctx, theme, state);
    });
}

/// The Cheats page (2026-12-11, docs/design/cheats.md): the switch, the play mode, and every cheat
/// ready to use (the Dev play mode, the switch on): fly, travel, stock up, the spawner.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_cheats() {
    render_page_png("cheats", 1280, 2000, |ctx, theme, state| {
        state.prefs.settings.play_mode = crate::config::PlayMode::Dev;
        theme.cheats_enabled = true;
        // The species list is the creature registry's rows, set on the GUI by the registries' load
        // (engine/registry_reload.rs `mirror`), which a headless page never runs.
        if state.world_people.creature_species.is_empty() {
            if let Ok(creatures) = humanity_core::embedded_data::load_data_or_embedded(
                &humanity_core::storage::data_dir(),
                "creatures.csv",
                humanity_systems::livestock::CreatureRegistry::from_csv,
            ) {
                state.world_people.creature_species = crate::gui::pages::cheats::species_of(&creatures);
            }
        }
        crate::gui::pages::cheats::draw(ctx, theme, state);
    });
}

/// The same page in the Normal play mode: every cheat still in its place, greyed, the reason (the
/// play mode) in the mode card and under any control opened.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_cheats_unavailable() {
    render_page_png("cheats_unavailable", 1280, 1100, |ctx, theme, state| {
        state.prefs.settings.play_mode = crate::config::PlayMode::Normal;
        theme.cheats_enabled = false;
        crate::gui::pages::cheats::draw(ctx, theme, state);
    });
}

/// Performance page (resource budgets increment 1): the four live pies.
///
/// Headless, so there is no renderer writing real costs into the store. This
/// seeds REPRESENTATIVE numbers first - the same convention `demo_state` uses
/// for every other page - so the snapshot shows the laid-out pies instead of
/// four "no measurements yet" rings. The numbers are a plausible surface-level
/// frame, not a measurement; the real ones come from the probe rig's
/// `debug/frame_costs.json`.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_performance() {
    render_page_png("performance", 1280, 1200, |ctx, theme, state| {
        seed_performance_costs();
        crate::gui::pages::performance::draw(ctx, theme, state);
    });
}

/// The same page at the operator's 2560x1440 (BUG-254): two columns of pies, each legend a table
/// beside its donut with every number next to its own name.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_performance_wide() {
    render_page_png("performance_wide", 2560, 1440, |ctx, theme, state| {
        seed_performance_costs();
        crate::gui::pages::performance::draw(ctx, theme, state);
    });
}

/// The representative surface-level frame the Performance snapshots show, seeded into the cost
/// store (see `snapshot_performance`).
fn seed_performance_costs() {
    use humanity_core::frame_costs as fc;
    fc::set_gpu_timing(true);
    fc::begin_frame();
    for (id, ms) in [
        ("gpu.celestial", 6.9_f32), ("gpu.shadow", 1.7), ("gpu.scene", 1.1),
        ("gpu.transparent", 0.4), ("gpu.overlay", 0.2), ("gpu.particles", 0.6),
        ("gpu.particles_sim", 0.3), ("gpu.lines", 0.1), ("gpu.celestial_lines", 0.05),
    ] {
        // 40 folds so the smoothing settles on the seeded value.
        for _ in 0..40 {
            fc::record_gpu(id, ms);
        }
    }
    // Every stage must report in the SAME frame, then the frame closes:
    // a stage that misses a frame decays, which is the whole point of the
    // idle-decay rule.
    for _ in 0..40 {
        for (id, us) in [
            ("cpu.celestial", 2600_u64), ("cpu.scene", 700), ("cpu.transparent", 200),
            ("cpu.patch_upload", 900), ("cpu.grass_upload", 400), ("cpu.sea_waves", 300),
            ("cpu.lights", 120), ("cpu.godrays", 90), ("cpu.near_shade", 80),
        ] {
            fc::record_cpu(id, std::time::Duration::from_micros(us));
        }
        fc::begin_frame();
    }
    for (id, bytes) in [
        ("vram.patch_arena", 742_000_000_u64), ("vram.meshes", 180_000_000),
        ("vram.textures", 96_000_000), ("vram.render_targets", 44_000_000),
        ("vram.particles", 12_000_000), ("vram.grass", 8_000_000),
        ("vram.uniforms", 5_000_000), ("vram.driver_reserved", 1_450_000_000),
        ("vram.patch_arena_reserved", 1_541_000_000),
    ] {
        fc::set_vram(id, bytes);
    }
    fc::set_ram("ram.resident", 2_900_000_000);
    fc::set_ram("ram.committed_extra", 640_000_000);
    // Set LAST: the begin_frame calls above smooth the frame clock toward
    // the microseconds this test takes, which would leave no remainder.
    fc::set_frame_ms(13.9);
}

/// The NARROW layout (operator: "single stacking the pie charts on mobile;
/// on PC it keeps the widget small"): under 620 px the four pies stack in one
/// column instead of the 2x2 grid above. Same seeded numbers.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_performance_narrow() {
    use humanity_core::frame_costs as fc;
    render_page_png("performance_narrow", 560, 2000, |ctx, theme, state| {
        fc::set_gpu_timing(true);
        for _ in 0..40 {
            for (id, ms) in [
                ("gpu.celestial", 6.9_f32), ("gpu.shadow", 1.7), ("gpu.scene", 1.1),
                ("gpu.transparent", 0.4), ("gpu.overlay", 0.2), ("gpu.particles", 0.6),
                ("gpu.particles_sim", 0.3), ("gpu.lines", 0.1), ("gpu.celestial_lines", 0.05),
            ] {
                fc::record_gpu(id, ms);
            }
            for (id, us) in [
                ("cpu.celestial", 2600_u64), ("cpu.scene", 700), ("cpu.patch_upload", 900),
                ("cpu.grass_upload", 400), ("cpu.godrays", 90),
            ] {
                fc::record_cpu(id, std::time::Duration::from_micros(us));
            }
            fc::begin_frame();
        }
        for (id, bytes) in [
            ("vram.patch_arena", 742_000_000_u64), ("vram.meshes", 180_000_000),
            ("vram.textures", 96_000_000), ("vram.render_targets", 44_000_000),
            ("vram.particles", 12_000_000), ("vram.grass", 8_000_000),
            ("vram.uniforms", 5_000_000), ("vram.driver_reserved", 1_450_000_000),
        ] {
            fc::set_vram(id, bytes);
        }
        fc::set_ram("ram.resident", 2_900_000_000);
        fc::set_ram("ram.committed_extra", 640_000_000);
        fc::set_frame_ms(13.9);
        crate::gui::pages::performance::draw(ctx, theme, state);
    });
}

// Studio needs the scene/source presets loaded (demo_state leaves them empty) and a
// staged-vs-live divergence so the Program/Preview split is actually visible: program
// holds the cut "Main" layout while "Screen Share" sits staged in preview.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_studio() {
    render_page_png("studio", 1280, 900, |ctx, theme, state| {
        if state.world_dev.studio.scenes.is_empty() {
            let data = std::path::Path::new("data");
            state.world_dev.studio.sources = crate::gui::load_studio_sources(data)
                .iter()
                .map(crate::gui::studio_source_from_preset)
                .collect();
            state.world_dev.studio.scenes = crate::gui::load_studio_scenes(data)
                .iter()
                .map(crate::gui::studio_scene_from_preset)
                .collect();
            state.world_dev.studio_streaming_config = crate::gui::load_studio_streaming_config(data);
            // Cut "Main" live, then stage a different scene into preview.
            state.world_dev.studio.cut_to_program();
            if let Some(idx) = state.world_dev.studio.scenes.iter().position(|s| s.name == "Screen Share") {
                state.world_dev.studio.select_preview_scene(idx);
            }
            state.world_dev.studio.is_live = true;
        }
        crate::gui::pages::studio::draw(ctx, theme, state);
    });
}

/// The top-right help toggle in its CLOSED state: a "?" sitting in the corner the
/// nav bar reserves for it. The point of the snapshot is the geometry, not the
/// glyph: the button must not be sitting on top of a nav tab.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_help_button_closed() {
    render_page_png("help_button_closed", 1280, 200, |ctx, theme, state| {
        let data = std::path::Path::new("data");
        state.prefs.keymaps = crate::gui::pages::keymap::load_keymaps(data);
        state.shell.help_registry = crate::gui::widgets::help_modal::load_help_registry(data);
        state.shell.active_page = crate::gui::GuiPage::Chat;
        state.shell.help_panel_pinned = false;
        crate::gui::pages::escape_menu::draw_nav_bar(ctx, theme, state);
        crate::gui::pages::keymap::draw_help_toggle(ctx, theme, state);
    });
}

/// The same button PINNED open: it must read "X" in the identical spot, with the
/// panel below showing this screen's keys plus the prose topics paired with the
/// page in data/help/topics.json (Chat has four since the notifications topic, 2026-10-31).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_help_panel_open() {
    render_page_png("help_panel_open", 1280, 900, |ctx, theme, state| {
        let data = std::path::Path::new("data");
        state.prefs.keymaps = crate::gui::pages::keymap::load_keymaps(data);
        state.shell.help_registry = crate::gui::widgets::help_modal::load_help_registry(data);
        state.shell.active_page = crate::gui::GuiPage::Chat;
        state.shell.help_panel_pinned = true;
        crate::gui::pages::escape_menu::draw_nav_bar(ctx, theme, state);
        crate::gui::pages::keymap::draw_help_toggle(ctx, theme, state);
        crate::gui::pages::keymap::draw(ctx, theme, state);
    });
}

/// The F1-held glance in the first-person world, unchanged since v0.465: centred,
/// World keys, and crucially NO top-right toggle button. The FPS view is the one
/// screen the button stays out of, and this is the proof it does.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_help_f1_world() {
    render_page_png("help_f1_world", 1280, 900, |ctx, theme, state| {
        let data = std::path::Path::new("data");
        state.prefs.keymaps = crate::gui::pages::keymap::load_keymaps(data);
        state.shell.help_registry = crate::gui::widgets::help_modal::load_help_registry(data);
        // active_page None with nothing else active IS the world context.
        state.shell.active_page = crate::gui::GuiPage::None;
        state.shell.help_panel_pinned = false;
        crate::gui::pages::keymap::draw_help_toggle(ctx, theme, state);
        crate::gui::pages::keymap::draw(ctx, theme, state);
    });
}

/// F1 held on a page that HAS help topics. This is the regression guard for the bug
/// that shipped in the first cut of the help panel: the prose was drawn into the body
/// shared by both modes, so holding F1 on /chat (3 topics, 14 paragraphs) grew the
/// overlay to 1213 px inside a 900 px window. The F1 overlay is centred, does not
/// scroll and is deliberately non-interactable, so everything past the edge was
/// unreachable, including the first seven KEY ROWS clipped off the top.
///
/// What this must show: the key grid, whole and on screen, and NO prose. Prose belongs
/// to the pinned panel, which can scroll. If someone later moves the topic loop back
/// out of its `if pinned` guard, this snapshot is how they find out.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_help_f1_prose_page() {
    render_page_png("help_f1_prose_page", 1280, 900, |ctx, theme, state| {
        let data = std::path::Path::new("data");
        state.prefs.keymaps = crate::gui::pages::keymap::load_keymaps(data);
        state.shell.help_registry = crate::gui::widgets::help_modal::load_help_registry(data);
        // Chat is the densest help page we ship, so it is the worst case for overflow.
        state.shell.active_page = crate::gui::GuiPage::Chat;
        state.shell.help_panel_pinned = false;
        crate::gui::pages::keymap::draw(ctx, theme, state);
    });
}


/// REAL interaction test on the F11 time scrubber (v0.1224). Clicking the
/// "Noon" stop must publish a clock request, and it must publish the GLOBAL
/// hour, not the local one the button is labelled with.
///
/// The conversion is the whole point of the test. The engine clock is lon-0
/// solar time; the panel (like the HUD) speaks LOCAL solar time. Getting this
/// backwards is not hypothetical - it is the sun-clock incident of 2026-08-18,
/// where the HUD printed 20:04 beside a noon sun because the two were exactly
/// lon/15 = 8.2 h apart. Here the site is 8 h east of lon 0, so asking for
/// local noon must set the global clock to 04:00.
#[test]
fn weather_panel_time_stop_publishes_converted_global_hour() {
    let ctx = snapshot_ctx();
    let theme = load_theme();
    theme.apply_to_egui(&ctx);
    let mut state = demo_state();
    state.world.show_weather_panel = true;
    state.world.game_time = Some(crate::gui::GuiGameTime {
        hour: 0.0,
        day: 20_811,
        season: "Spring".to_string(),
        is_daytime: false,
        local_hour: Some(8.0),
        hours_per_day: 24,
    });
    let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 1400.0));
    let run = |events: Vec<egui::Event>, state: &mut GuiState| {
        let input = egui::RawInput {
            screen_rect: Some(screen),
            events,
            ..Default::default()
        };
        // The frame's shapes are not what this test reads (its state and egui's memory are).
        let _ = ctx.run_pass(input, |ctx| {
            crate::gui::pages::weather_panel::draw(ctx, &theme, state);
        });
    };

    // Two settle frames so the window lays out and records its stop rects.
    run(Vec::new(), &mut state);
    run(Vec::new(), &mut state);
    let rect = crate::gui::pages::weather_panel::test_stop_rect("Noon")
        .expect("the Noon time stop should be laid out and hit-testable");
    let at = rect.center();

    state.world.time_hour_request = None;
    let m = egui::Modifiers::default();
    run(vec![egui::Event::PointerMoved(at)], &mut state);
    run(
        vec![egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: m,
        }],
        &mut state,
    );
    run(
        vec![egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: m,
        }],
        &mut state,
    );

    let got = state
        .world.time_hour_request
        .expect("clicking a time stop must publish a clock request");
    assert!(
        (got - 4.0).abs() < 1.0e-3,
        "local noon at a site 8 h east of lon 0 is global 04:00, got {got}"
    );
    assert!(
        (state.world.time_pick_hour - 12.0).abs() < 1.0e-3,
        "the slider should read the LOCAL hour the operator asked for, got {}",
        state.world.time_pick_hour
    );
}

/// The clock-speed readout must describe a day in units a person can picture.
#[test]
fn clock_speed_readout_describes_a_real_day_length() {
    // A 24-hour day of 3,600 s hours (the one clock, 2026-09-27).
    assert_eq!(crate::gui::pages::weather_panel::fmt_day_length(24, 1.0), "24 hours");
    assert_eq!(crate::gui::pages::weather_panel::fmt_day_length(24, 72.0), "20 minutes");
}

// ── The top menu's two rows (docs/design/navigation.md, rung 2, 2026-11-03) ─────────────────────
// On the operator's 2560 by 1440 screen and in the app's restored 1280 by 720 window, at 100% and
// 200% (the size of everything, BUG-225): the rows docked on the Dev page (its six pages, the longest row
// the desktop draws), and the second row PREVIEWING Play's pages while the Chat page is open (a
// picture has no pointer to rest, so the preview is pinned). They replaced the design's mock-up
// pictures (nav_double_*.png, drawn by the throwaway nav_mockup_tests.rs, deleted with it).

/// The top menu alone over the page's background, `h` pixels tall, on `page`, previewing
/// `preview`'s pages when one is named.
fn nav_rows_at(name: &str, w: u32, percent: f32, page: crate::gui::GuiPage, preview: Option<&'static str>) {
    let h = (240.0 * percent / 100.0) as u32;
    render_page_png_at(name, w, h, percent, move |ctx, theme, state| {
        state.shell.active_page = page;
        if let Some(cat) = preview {
            crate::gui::pages::escape_menu::preview_for_snapshot(ctx, cat);
        }
        crate::gui::pages::escape_menu::draw_nav_bar(ctx, theme, state);
        crate::gui::pages::keymap::draw_help_toggle(ctx, theme, state);
        ctx.root_ui(|root| egui::CentralPanel::default().frame(egui::Frame::NONE.fill(theme.bg_panel())).show(root, |_| {}));
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_nav_rows_tv_100() {
    nav_rows_at("nav_rows_tv_100", 2560, 100.0, crate::gui::GuiPage::Dev, None);
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_nav_rows_tv_200() {
    nav_rows_at("nav_rows_tv_200", 2560, 200.0, crate::gui::GuiPage::Dev, None);
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_nav_rows_720_100() {
    nav_rows_at("nav_rows_720_100", 1280, 100.0, crate::gui::GuiPage::Dev, None);
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_nav_rows_720_200() {
    nav_rows_at("nav_rows_720_200", 1280, 200.0, crate::gui::GuiPage::Dev, None);
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_nav_rows_tv_100_preview() {
    nav_rows_at("nav_rows_tv_100_preview", 2560, 100.0, crate::gui::GuiPage::Chat, Some("play"));
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_nav_rows_tv_200_preview() {
    nav_rows_at("nav_rows_tv_200_preview", 2560, 200.0, crate::gui::GuiPage::Chat, Some("play"));
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_nav_rows_720_100_preview() {
    nav_rows_at("nav_rows_720_100_preview", 1280, 100.0, crate::gui::GuiPage::Chat, Some("play"));
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_nav_rows_720_200_preview() {
    nav_rows_at("nav_rows_720_200_preview", 1280, 200.0, crate::gui::GuiPage::Chat, Some("play"));
}

/// THE ONE LAYER ORDER (navigation rung 3, 2026-11-04; gui/layers.rs): a full-screen popup over the
/// Files page on the operator's 2560 by 1440 screen. Its shade dims both rows of the menu (the chat
/// button and the help button too), the open chat box, the page and the warning (5); the popup's
/// window stands on it (4) with its controls (3); an incoming call shows over the popup in the
/// urgent band under the menus (2); a toast over everything (1). The warning's version is pinned
/// so the picture does not change with every release.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_popup_over_menus() {
    render_page_png_at("popup_over_menus", 2560, 1440, 100.0, |ctx, theme, state| {
        state.shell.active_page = crate::gui::GuiPage::Files;
        state.chat.chat_box.open = true;
        state.calls.call_incoming = Some(("peer_key".to_string(), "Ada".to_string()));
        if state.shell.toasts.is_empty() {
            state.toast("Saved", crate::gui::ToastKind::Success, ctx.input(|i| i.time));
        }
        crate::gui::pages::escape_menu::draw_nav_bar(ctx, theme, state);
        crate::gui::bottom_strip::draw_for_version(ctx, theme, state, "0.1548.0");
        crate::gui::chat_box::draw(ctx, theme, state);
        crate::gui::pages::files::draw(ctx, theme, state);
        let mut open = true;
        crate::gui::widgets::dialog(ctx, theme, "snapshot_popup", &humanity_core::i18n::t("wip.more"), &mut open, |ui| {
            ui.set_width(520.0);
            crate::gui::widgets::glossary_words(ui, theme, humanity_core::i18n::t_marked("wip.line"), theme.font_size_body, theme.text_primary());
            ui.add_space(theme.spacing_md);
            let _ = crate::gui::widgets::Button::primary(humanity_core::i18n::t("common.close")).show(ui, theme);
        });
        crate::gui::pages::chat::draw_incoming_call_modal(ctx, theme, state);
        crate::gui::pages::keymap::draw_help_toggle(ctx, theme, state);
        crate::gui::widgets::draw_toasts(ctx, theme, state);
        crate::gui::layers::arrange(ctx);
    });
}

/// The Avatar page under the menu in the app's restored window (1280 x 720): the world banner (where
/// you go, who goes in, Enter the world) over as many of its columns as fit (2026-12-19).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_avatar_page() {
    render_page_png("avatar_page", 1280, 720, |ctx, theme, state| {
        state.player.launcher_last_character = "Ana".to_string();
        state.player.launcher_last_world = "home:".to_string();
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Avatar);
    });
}

/// The HUD's bottom-left corner in the great room with the in-game chat feed showing (BUG-236,
/// 2026-11-03): the room card ("Living Room", its purpose, "Here: ...") stands on the feed's
/// block instead of crossing its lines. On the operator's 2560 by 1440 screen at 100% and 200%
/// (1280 by 720 points), the size of everything being the app's zoom (BUG-225).
fn hud_room_and_chat_at(name: &str, percent: f32) {
    render_page_png_at(name, 2560, 1440, percent, |ctx, theme, state| {
        state.shell.active_page = crate::gui::GuiPage::None;
        let types = humanity_ship::room_types::RoomTypeRegistry::load(std::path::Path::new("data"));
        state.world.room_bounds = vec![humanity_ship::room_types::RoomBounds {
            id: "room-common".into(),
            room_type: "livingroom".into(),
            min: glam::Vec3::splat(-3.0),
            max: glam::Vec3::splat(3.0),
            display_name: types.name("livingroom"),
            purpose: types.purpose("livingroom"),
            actions: types.action_labels("livingroom"),
            action_pages: Vec::new(),
            access: String::new(),
            fill: None,
        }];
        state.chat.ws_status = "Reconnecting in 3s...".into();
        let channel = state.chat.chat_active_channel.clone();
        state.chat.chat_messages.retain(|m| m.channel != channel);
        for (who, words) in [
            ("Ben", "are you coming to the garden at noon?"),
            ("Ada", "yes, bringing the bean seedlings"),
            ("Ben", "great, the rain barrel is full again"),
        ] {
            state.chat.chat_messages.push(crate::gui::ChatMessage {
                channel: channel.clone(),
                sender_name: who.into(),
                content: words.into(),
                ..Default::default()
            });
        }
        ctx.root_ui(|root| egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme.bg_primary()))
            .show(root, |_ui| {}));
        crate::gui::pages::hud::draw(ctx, theme, state, 0.0, glam::Mat4::IDENTITY, glam::Vec3::ZERO);
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_hud_room_and_chat_100() {
    hud_room_and_chat_at("hud_room_and_chat_100", 100.0);
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_hud_room_and_chat_200() {
    hud_room_and_chat_at("hud_room_and_chat_200", 200.0);
}

/// The Calculator's Arithmetic: the functions over the keys, a sum worked out in the taught order (2 + 3 * 4
/// is 14) with the sum over its answer, and the past ones beside it.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_calculator() {
    render_page_png("calculator", 1280, 720, |ctx, theme, state| {
        if state.tools.calc.history.is_empty() {
            for key in "sqrt( 9 ) + sin( 3 0 = C 2 0 0 * 1 0 % = C ( 2 + 3 ) * 4 = C 2 + 3 * 4 =".split(' ') {
                state.tools.calc.press(key);
            }
        }
        crate::gui::pages::calculator::draw(ctx, theme, state);
    });
}

/// The Calculator page's Pulleys mode (docs/design/pulleys.md, rung 1): one person lifting
/// 1,000 kg 3 m on manila rope through bronze-bushed blocks, the designer's default. Shows the
/// inputs, the system it picks (two tackles stacked block on block), the figures and the trade in
/// words, and the schematic drawn from the same numbers.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_calculator_pulleys() {
    render_page_png("calculator_pulleys", 1280, 1120, |ctx, theme, state| {
        state.tools.calc_mode = crate::gui::pages::calculator::CalcMode::Pulleys;
        crate::gui::pages::calculator::draw(ctx, theme, state);
    });
}

/// The Music page's state for its snapshots (version 2, 2026-11-20, docs/design/music-page.md): an
/// electro swing piece playing (seed 4242) twenty seconds in as the person's own choice ("Now
/// playing: ... your choice from the Music page", the words Settings > Music shows too), the bass 3
/// dB down and the texture muted, the visualizer mid-beat, two favourites (one the music for
/// tension), three pieces heard, the piano roll showing 16 bars with its overview, and on the Written
/// music tab Für Elise's details. The piece is the real one, written down by the composer run dry.
pub(crate) fn music_snapshot_state(state: &mut GuiState, tab: crate::gui::pages::music::Tab) {
    use humanity_music::favourite::{Favourite, Favourites, SavedTune};
    use std::sync::Arc;
    if state.tools.music_page.fav_loaded {
        return;
    }
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let lib = Arc::new(humanity_music::MusicLibrary::load(&data).expect("the music data"));
    let res = Arc::new(humanity_music::Resolved::new(&lib, &humanity_music::SampleLibrary::new()).expect("resolve"));
    let g = lib.genre_index("electro_swing").unwrap();
    let mood = lib.mood_index("mothership_calm").unwrap() as u16;
    let mut tune = humanity_music::tune::Tune::default();
    tune.level_db[1] = -3.0;
    tune.mute = 1 << 7;
    // A chosen piece plays round its long arc at the library's endless length, as the game's context
    // gives it (src/engine/music.rs; music.md section 7h), so the roll draws the arc the player hears.
    // Version 3 (music-page.md section 28): a composed piece of the person's list, four minutes long, its
    // arc planned over its length as the runtime gives it.
    let ctx_m = humanity_music::MusicContext { mood, genre_a: g as u16, genre_b: g as u16, tune, analyse: true, piece_s: 240.0, ..Default::default() };
    let r = &mut state.tools.music_dev.readout;
    r.device = true;
    r.lib = Some(lib.clone());
    r.genres = lib.genres.iter().map(|x| crate::gui::pages::dev_music::GenreChoice { id: x.id.clone(), words: x.words.clone(), name: x.name.clone(), about_words: x.about_words.clone(), about: x.about.clone(), stand_ins: Vec::new() }).collect();
    r.piece_minutes = lib.piece_minutes.clone();
    let choice = crate::gui::pages::dev_music::MusicChoice { genre: "electro_swing".into(), mood: Some("mothership_calm".into()), intensity: Some(0.3), seed: 4242, tune, written: None, style: None, length_s: Some(240.0) };
    r.playing = Some(crate::gui::pages::dev_music::Playing { choice: Some(choice), seed: 4242, ctx: ctx_m, res, lib: lib.clone() });
    let mut status = humanity_music::MusicStatus { seconds: 20.3, beat: 1.25, beats_per_bar: 4, bar: 2, tempo_bpm: 128.0, ..Default::default() };
    // Each part's level as the meters read it (an RMS of its sound, rung 2).
    status.roles = [0.04, 0.12, 0.0, 0.0, 0.02, 0.09, 0.07, 0.0];
    for (k, b) in status.bands.iter_mut().enumerate() {
        *b = 0.12 * (1.0 - (k as f32 - 3.0).abs() / 8.0).max(0.02);
    }
    r.score = Some(status);
    r.next_piece_s = Some(240.0 - 20.3);
    r.mood = "mothership_calm".into();
    // The person's own choice (2026-11-14: kept in their settings, the one state the score, this
    // page and Settings > Music read).
    let m = &mut state.prefs.settings.music;
    m.genre = "electro_swing".into();
    m.game_chooses = false;
    m.mood = "mothership_calm".into();
    m.seed = 4242;
    m.tune = SavedTune::from_tune(&tune, &lib, g);
    m.minutes = 4.0;
    let p = &mut state.tools.music_page;
    // The one list: this piece playing, a written piece and another composed piece up next, a station at
    // the end, one piece heard before.
    use crate::gui::pages::music::queue::Item;
    p.queue.now = Some(Item::Composed { genre: "electro_swing".into(), mood: "mothership_calm".into(), seed: 4242, tune: m.tune.clone(), minutes: 4.0 });
    p.queue.up_next = vec![Item::Written { id: "fur_elise".into() }, Item::Composed { genre: "lofi".into(), mood: "night_watch".into(), seed: 1907, tune: SavedTune::default(), minutes: 4.0 }];
    p.queue.station = Some(Item::Station { genre: "electro_swing".into(), mood: "mothership_calm".into(), seed: 4300, tune: SavedTune::default() });
    p.queue.history = vec![Item::Composed { genre: "electro_swing".into(), mood: "mothership_calm".into(), seed: 4241, tune: SavedTune::default(), minutes: 4.0 }];
    p.export_dir_override = Some(std::path::PathBuf::from(r"C:\Users\you\Music\HumanityOS"));
    let mut favs = Favourites::default();
    favs.add(Favourite { id: 0, name: "Car, Tuesday".into(), genre: "electro_swing".into(), mood: "mothership_calm".into(), seed: 4242, tune: SavedTune::from_tune(&tune, &lib, g) });
    let fight = favs.add(Favourite { id: 0, name: "Boss fight".into(), genre: "lofi".into(), mood: "tension".into(), seed: 31, tune: SavedTune::default() });
    favs.assign("tension", Some(fight));
    p.favourites = Arc::new(favs);
    p.fav_loaded = true;
    p.roll_bars = 16;
    p.tab = tab;
    p.written_selected = Some("fur_elise".into());
    let now = crate::gui::pages::music::history::now_s();
    let heard = |genre: &str, mood: &str, seed: u64, mins: u64| crate::gui::pages::music::Heard { genre: genre.into(), mood: mood.into(), seed, tune: Default::default(), written: None, at: now - mins * 60 };
    p.heard = vec![heard("electro_swing", "mothership_calm", 4242, 0), heard("electro_swing", "mothership_calm", 4241, 3), heard("lofi", "night_watch", 1907, 9)];
}

/// The Music page, version 3, at the operator's screen (2560 by 1440): the Now playing tab in the
/// operator's layout (music-page.md section 28.7): what plays in words and the Sound area beside the
/// switch, then from the bottom up the transport bar with its drawn icons, the piano roll, and the parts
/// row (each part's live level bar beside its fader, Mute and Solo, the pulse and spectrum at its end).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_music() {
    render_page_png("music", 2560, 1440, |ctx, theme, state| {
        music_snapshot_state(state, crate::gui::pages::music::Tab::NowPlaying);
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Music);
    });
}

/// The Music page's Explore tab at 2560 by 1440: a card for each genre and mood with its plain
/// sentence, the seed, and the pieces heard.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_music_explore() {
    render_page_png("music_explore", 2560, 1440, |ctx, theme, state| {
        music_snapshot_state(state, crate::gui::pages::music::Tab::Explore);
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Music);
    });
}

/// The Music page's Written music tab at 2560 by 1440: the searchable list and Für Elise's details
/// (where it came from).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_music_written() {
    render_page_png("music_written", 2560, 1440, |ctx, theme, state| {
        music_snapshot_state(state, crate::gui::pages::music::Tab::Written);
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Music);
    });
}

/// The Music page's Now playing tab at 2560 by 1440 with a WRITTEN piece as the person's music (BUG-343,
/// version 3): Für Elise playing, the transport bar naming it and its length, Now playing's first line
/// saying the kind of music is written and how to hear composed music again (Next, the station), and the
/// roll drawing the piece's own notes.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_music_now_playing_written() {
    render_page_png("music_now_playing_written", 2560, 1440, |ctx, theme, state| {
        if !state.tools.music_page.fav_loaded {
            music_snapshot_state(state, crate::gui::pages::music::Tab::NowPlaying);
            let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
            let r = &mut state.tools.music_dev.readout;
            let lib = r.lib.clone().expect("the music data");
            let piece = std::sync::Arc::new(humanity_music::scores::load_piece(&data, lib.score("fur_elise").expect("listed")).expect("it reads"));
            state.prefs.settings.music.written = "fur_elise".into();
            state.tools.music_page.queue.now = Some(crate::gui::pages::music::queue::Item::Written { id: "fur_elise".into() });
            let choice = crate::gui::pages::music::written_choice(&state.prefs.settings.music, Some(&lib));
            if let Some(p) = r.playing.as_mut() {
                p.choice = Some(choice);
            }
            r.written = Some("fur_elise".into());
            r.written_piece = Some(piece);
        }
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Music);
    });
}

/// The Music page's Your music tab at 2560 by 1440 (rung 2): the favourites, and the Music files card
/// (the piece playing saved as MIDI or MEI to a chosen name and folder, and Open a MIDI file).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_music_yours() {
    render_page_png("music_yours", 2560, 1440, |ctx, theme, state| {
        music_snapshot_state(state, crate::gui::pages::music::Tab::Yours);
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Music);
    });
}

/// The Music page on a phone (about 412 by 915 points, drawn at 200% with the phone preview on): one
/// column, the strip's buttons wrapped, the piano roll inside Listen.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_phone_music() {
    struct PreviewOff;
    impl Drop for PreviewOff {
        fn drop(&mut self) {
            humanity_core::platform::device::set_phone_preview(false);
        }
    }
    humanity_core::platform::device::set_phone_preview(true);
    let _off = PreviewOff;
    render_page_png_at("phone_music", 824, 1830, 200.0, |ctx, theme, state| {
        music_snapshot_state(state, crate::gui::pages::music::Tab::NowPlaying);
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Music);
    });
}

/// The Music page's whole Now playing tab at a phone's width (412 points, drawn at 200%, as tall as the
/// tab is, version 3): what plays, the switch, the Sound area folded, the parts row in two rows of four,
/// the piano roll, and the transport bar in rows at the bottom.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_phone_music_now_playing() {
    struct PreviewOff;
    impl Drop for PreviewOff {
        fn drop(&mut self) {
            humanity_core::platform::device::set_phone_preview(false);
        }
    }
    humanity_core::platform::device::set_phone_preview(true);
    let _off = PreviewOff;
    render_page_png_at("phone_music_now_playing", 824, 6400, 200.0, |ctx, theme, state| {
        music_snapshot_state(state, crate::gui::pages::music::Tab::NowPlaying);
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Music);
    });
}

/// The Music page's whole Explore tab at the operator's width (2560 points, as tall as the tab is, rung
/// 3a): the genre and mood cards, then the SOUND STYLES' cards (As written, then each style file's name
/// and sentence), Solo piano chosen for all written music.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_music_explore_styles() {
    render_page_png("music_explore_styles", 2560, 2600, |ctx, theme, state| {
        music_snapshot_state(state, crate::gui::pages::music::Tab::Explore);
        state.prefs.settings.music.style = "solo_piano".into();
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Music);
    });
}

/// A piece imported from a MIDI file (a violin, a bird tweet and a bass), its details as tall as they
/// are (rung 3a): by instrument number, each part and the instrument of ours that plays it, and the
/// bird tweet said to have none of ours yet.
fn music_imported_state(state: &mut crate::gui::GuiState) {
    use humanity_music::smf::{Notated, NotatedPart, PNote, PPQ};
    music_snapshot_state(state, crate::gui::pages::music::Tab::Written);
    let notes = |keys: &[u8]| keys.iter().enumerate().map(|(i, &k)| PNote { tick: i as u64 * PPQ as u64, len: PPQ as u64 / 2, key: k, vel: 100 }).collect::<Vec<_>>();
    let mut n = Notated { title: "Birdsong".into(), ..Default::default() };
    n.parts.push(NotatedPart { name: "Violin".into(), program: Some(40), notes: notes(&[76, 79, 81, 79]), ..Default::default() });
    n.parts.push(NotatedPart { name: "Birds".into(), program: Some(123), notes: notes(&[84, 86, 88, 86]), ..Default::default() });
    n.parts.push(NotatedPart { name: "Bass".into(), program: Some(33), notes: notes(&[40, 43, 45, 43]), ..Default::default() });
    let mut e = humanity_music::own::import_midi(&humanity_music::smf::write_smf(&n), "birdsong.mid", &[]).expect("the test file imports").entry;
    e.folder = Some(std::env::temp_dir());
    state.tools.music_page.written_selected = Some(e.id.clone());
    state.tools.music_page.own = vec![e];
}

/// The Written music tab with an imported piece's details at 2560 by 1440 (rung 3a).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_music_written_imported() {
    render_page_png("music_written_imported", 2560, 1440, |ctx, theme, state| {
        music_imported_state(state);
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Music);
    });
}

/// The same at a phone's width (412 points, drawn at 200%, as tall as the tab is, rung 3a).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_phone_music_written() {
    struct PreviewOff;
    impl Drop for PreviewOff {
        fn drop(&mut self) {
            humanity_core::platform::device::set_phone_preview(false);
        }
    }
    humanity_core::platform::device::set_phone_preview(true);
    let _off = PreviewOff;
    render_page_png_at("phone_music_written", 824, 6400, 200.0, |ctx, theme, state| {
        music_imported_state(state);
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Music);
    });
}

/// The phone's view (Android rung A1, 2026-11-14): a page with the top menu and the bottom strip at
/// the operator's OnePlus 9 Pro's size, about 412 by 915 points (1440 by 3216 pixels at Android's
/// scale of 3.5), drawn here at 200% (824 by 1830 pixels) with the phone preview on, so the phone's
/// touch sizes and its notices are what is drawn. The preview is the process-wide switch, so it is
/// turned off again even when the render panics (snapshots run single-threaded).
fn phone_snapshot(name: &str, page: crate::gui::GuiPage) {
    phone_snapshot_of(name, page, |_| {});
}

/// [`phone_snapshot`] of a page with something on it: `seed` sets it up, each frame.
fn phone_snapshot_of(name: &str, page: crate::gui::GuiPage, seed: impl Fn(&mut GuiState)) {
    struct PreviewOff;
    impl Drop for PreviewOff {
        fn drop(&mut self) {
            humanity_core::platform::device::set_phone_preview(false);
        }
    }
    humanity_core::platform::device::set_phone_preview(true);
    let _off = PreviewOff;
    render_page_png_at(name, 824, 1830, 200.0, |ctx, theme, state| {
        state.player.launcher_last_character = "Ana".to_string();
        state.player.launcher_last_world = "home:".to_string();
        seed(state);
        wip_strip_frame(ctx, theme, state, page);
    });
}

/// Play on a phone: the world's section holds the notice (what the 3D world needs, what works
/// instead) where a desktop has Enter the world.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_phone_avatar() {
    phone_snapshot("phone_avatar", crate::gui::GuiPage::Avatar);
}

/// Chat on a phone: the three columns and the top menu at about 412 points wide.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_phone_chat() {
    phone_snapshot("phone_chat", crate::gui::GuiPage::Chat);
}

/// A SMALL WINDOW ON A COMPUTER (412 by 915 points, no phone preview; 2027-01-01): Chat one column at a
/// time, the first-run privacy window, and the world's words with the hotbar full.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_small_window_chat() {
    render_page_png_at("small_window_chat", 824, 1830, 200.0, |ctx, theme, state| {
        if state.chat.chat_messages.is_empty() {
            state.chat.chat_active_channel = "general".into();
            for (who, words) in [("Ana", "Good morning! The beans are up."), ("Ben", "Are you coming to the garden at noon?"), ("Ana", "Yes, I will bring the seeds.")] {
                state.chat.chat_messages.push(crate::gui::ChatMessage { channel: "general".into(), sender_name: who.into(), content: words.into(), ..Default::default() });
            }
        }
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::Chat);
    });
}

/// The chat box over the guide on People, on the operator's screen with the four corners.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_people_guide_and_chat_box() {
    render_page_png("people_guide_and_chat_box", 2560, 1387, |ctx, theme, state| {
        if state.shell.help_registry.topics_for_page("People").is_empty() {
            let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
            state.shell.help_registry = crate::gui::widgets::help_modal::load_help_registry(&data);
        }
        state.shell.nav.top_bar = Some(crate::gui::pages::menu::prefs::TopBar::Corners);
        state.chat.chat_box.open = true;
        wip_strip_frame(ctx, theme, state, crate::gui::GuiPage::People);
        crate::gui::layers::arrange(ctx);
    });
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_small_window_world() {
    render_page_png_at("small_window_world", 824, 1830, 200.0, |ctx, theme, state| {
        state.world.vitals.hydration = 12.0;
        state.world.vitals.hydration_max = 100.0;
        (state.world.power_generation, state.world.power_consumption, state.world.power_balance) = (1234.0, 987.0, 247.0);
        (state.world.power_battery_capacity_wh, state.world.power_battery_wh, state.world.power_autonomy_hours) = (20_000.0, 12_300.0, 9.5);
        state.player.quests = vec![crate::gui::GuiQuest { name: "First Steps".into(), step_index: 1, step_total: 4, step_desc: "Plant a seed in the garden and water it before the evening comes".into(), ..Default::default() }];
        state.acting.abilities = (0..8).map(|i| crate::gui::GuiAbility { id: format!("a{i}"), name: "First Aid".into(), castable_now: true, ..Default::default() }).collect();
        if state.chat.chat_messages.is_empty() {
            let channel = state.chat.chat_active_channel.clone();
            for words in ["Good morning! The beans are up.", "Are you coming to the garden at noon?", "Yes, I will bring the seeds and the long hose from the shed."] {
                state.chat.chat_messages.push(crate::gui::ChatMessage { channel: channel.clone(), sender_name: "Ana".into(), content: words.into(), ..Default::default() });
            }
        }
        ctx.root_ui(|root| egui::CentralPanel::default().frame(egui::Frame::NONE.fill(theme.bg_primary())).show(root, |_ui| {}));
        crate::gui::pages::hud::draw(ctx, theme, state, 0.0, glam::Mat4::IDENTITY, glam::Vec3::ZERO);
    });
}

/// Settings on a phone: the left list, a section and the touch-sized controls.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_phone_settings() {
    phone_snapshot("phone_settings", crate::gui::GuiPage::Settings);
}

/// "Send my log" open on a phone (2026-12-05, pages/send_log.rs): the three logs that can go, each
/// with its box and how much of it goes, the copy's size, the text under "Look at it first" (the
/// scratch logs of send_log/tests.rs `sample_logs`, never this machine's) and the people under
/// "Send to...".
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_phone_send_log() {
    struct PreviewOff;
    impl Drop for PreviewOff {
        fn drop(&mut self) {
            humanity_core::platform::device::set_phone_preview(false);
        }
    }
    humanity_core::platform::device::set_phone_preview(true);
    let _off = PreviewOff;
    render_page_png_at("phone_send_log", 824, 1830, 200.0, |ctx, theme, state| {
        state.servers.server_url = "https://chat.example".into();
        state.chat.upload_token = Some(("https://chat.example".into(), "tok".into()));
        if state.chat.chat_dms.is_empty() {
            for (key, name) in [("a", "Ana"), ("b", "Bartholomew Maximilian Featherstonehaugh the Third")] {
                state.chat.chat_dms.push(crate::gui::ChatDm { user_name: name.into(), user_key: key.repeat(64), last_message: String::new(), timestamp: String::new(), unread: false });
            }
        }
        ctx.root_ui(|root| egui::CentralPanel::default().frame(egui::Frame::NONE.fill(theme.bg_panel()).inner_margin(16.0)).show(root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                crate::gui::pages::send_log::open_for_test(true);
                crate::gui::widgets::card(ui, theme, |ui| crate::gui::pages::send_log::draw_block(ui, theme, state));
                crate::gui::pages::send_log::open_for_test(false);
            });
        }));
    });
}

/// One organisation for the Organisations snapshots (docs/design/organisations.md): founded by the
/// signed-in owner, with an admin, a driver, a member who keeps their name to organisers (then
/// removed by someone who may not), a custom role and an open invitation, so the members, the
/// roles and the record all show.
fn orgs_snapshot_page(state: &mut GuiState, tab: crate::gui::pages::orgs::Tab) {
    use crate::gui::pages::orgs::{OrgsPage, View};
    use humanity_protocol::org::{Act, Directory, Listing, Role};
    let seed = |n: u8| [n; 32];
    let key = |n: u8| humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&humanity_protocol::pq_crypto::derive_dilithium_seed(&seed(n))).public_key();
    let me = hex::encode(key(1));
    let mut page = OrgsPage::with_store(crate::gui::orgs_store::OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(&seed(1)).unwrap(), None), &me);
    let org = page.found(&crate::net::keys::IdentityKeys::from_seed(&seed(1)).unwrap(), "Cart crew", "Saturday can collection and the Tuesday delivery route.", Directory::Members).expect("founds");
    let join = |page: &mut OrgsPage, by: u8, who: u8, role: &str, name: &str, level: Listing| {
        let (inv, _) = page.sign(&crate::net::keys::IdentityKeys::from_seed(&seed(by)).unwrap(), &org, Act::Invite { who: key(who), role: role.into(), until: u64::MAX / 2 }).unwrap();
        page.sign(&crate::net::keys::IdentityKeys::from_seed(&seed(who)).unwrap(), &org, Act::Accept { invite: inv.object_id().unwrap().to_hex() }).unwrap();
        page.sign(&crate::net::keys::IdentityKeys::from_seed(&seed(who)).unwrap(), &org, Act::Listing { name: name.into(), level }).unwrap();
    };
    page.sign(&crate::net::keys::IdentityKeys::from_seed(&seed(1)).unwrap(), &org, Act::Listing { name: "Alex".into(), level: Listing::Members }).unwrap();
    join(&mut page, 1, 2, "admin", "Ana", Listing::Members);
    page.sign(&crate::net::keys::IdentityKeys::from_seed(&seed(1)).unwrap(), &org, Act::RoleSet { role: Role { id: "driver".into(), name: "Driver".into(), rank: 20, perms: vec!["calendar.edit".into()] } }).unwrap();
    join(&mut page, 2, 3, "driver", "Mo", Listing::Members);
    join(&mut page, 2, 4, "member", "Sam", Listing::Organisers);
    page.sign(&crate::net::keys::IdentityKeys::from_seed(&seed(3)).unwrap(), &org, Act::Remove { who: key(4) }).unwrap();
    page.sign(&crate::net::keys::IdentityKeys::from_seed(&seed(2)).unwrap(), &org, Act::Invite { who: key(5), role: "member".into(), until: u64::MAX / 2 }).unwrap();
    // Coming up (rung 3d): three events from today on the computer's clock, one called off.
    let today = humanity_protocol::calendar::local_day(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0), &crate::gui::pages::calendar::zone_offset);
    let date = |n: i64| humanity_protocol::calendar::date_string(today + n);
    for (id, title, n, cancelled) in [('a', "Tuesday delivery route", 2, false), ('b', "Can drive at the market", 5, true), ('c', "Volunteers' meeting", 9, false)] {
        let event = crate::gui::calendar_orgs::tests::all_day(id, title, &date(n));
        page.sign(&crate::net::keys::IdentityKeys::from_seed(&seed(1)).unwrap(), &org, Act::Event { event: humanity_protocol::org::OrgEvent { cancelled, ..event } }).unwrap();
    }
    page.view = View::Org;
    page.selected = Some(org);
    page.tab = tab;
    state.profile.profile_public_key = me;
    state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&seed(1));
    state.chat.orgs_page = page;
}

/// The Organisations page (rung 1, 2026-11-14): one organisation's members as its owner sees them.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_orgs() {
    render_page_png("orgs", 1280, 1300, |ctx, theme, state| {
        if state.chat.orgs_page.selected.is_none() {
            orgs_snapshot_page(state, crate::gui::pages::orgs::Tab::Members);
        }
        crate::gui::pages::orgs::draw(ctx, theme, state);
    });
}

/// The Organisations page's record of changes (the audit log), newest first, a refused change
/// marked "Not applied" with its reason.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_orgs_log() {
    render_page_png("orgs_log", 1280, 1100, |ctx, theme, state| {
        if state.chat.orgs_page.selected.is_none() {
            orgs_snapshot_page(state, crate::gui::pages::orgs::Tab::Log);
        }
        crate::gui::pages::orgs::draw(ctx, theme, state);
    });
}

/// Server Settings > Held copies (hide and keep, rung 5, 2026-11-20), as the server's owner sees
/// it: one held item's dates, size and actions (Legal hold, Export, Restore, Destroy now), the
/// signed log and the counts; never what it holds, no view button. Above it, the refusal a server
/// with no checked owner card shows instead of keeping (drawn here too, to see both at once).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_held_copies() {
    render_page_png("held_copies", 1100, 1300, |ctx, theme, state| {
        if state.chat.reports.held.list.is_none() {
            state.chat.reports.held.requested = true;
            state.chat.reports.held.list = crate::net::held::parse_list(&serde_json::json!({
                "type": "held_items", "can_keep": false, "i_am_owner": true,
                "cannot_keep_why": "The key card held for this server's owner does not check out, so a copy could not be kept sealed. Nothing was kept.",
                "items": [{ "id": 3, "report_id": 12, "file_count": 2, "parts": 4, "sealed_bytes": 2_480_000, "held_at": 1_763_600_000_000i64, "held_by_name": "Ada",
                            "delete_after": 1_795_136_000_000i64, "legal_hold_until": 0, "deleted_at": 1_795_136_000_000i64, "exported_count": 1, "sealed_to_owner": true, "sealed_to_successor": true, "package": "x",
                            "author": "kt", "author_name": "Tom", "stamp": 1_763_590_000_000i64 }],
                "actions": [
                    { "action": "held_export", "target": 3, "signer_name": "Sam", "reason": "CyberTipline report", "until": 0, "signed_at": 1_763_700_000_000i64 },
                    { "action": "hide_and_keep", "target": 12, "signer_name": "Ada", "reason": "Report 12: A child may be in danger", "until": 0, "signed_at": 1_763_600_000_000i64 }
                ],
                // One hide waiting for an owner change, and one folder a stop left unnamed (the fourth
                // review's finding 5a: told in words, never silent).
                "counts": { "held": 1, "exported": 1, "legal_holds": 0, "destroyed": 0, "restored": 0, "waiting": 1, "unidentified": 1 },
                // The successor the owner named and the owner log (2026-11-20, server_settings/owner.rs).
                "successor": { "key": "kc", "name": "Cy" },
                "owner_log": [
                    { "kind": "owner_successor", "old_name": "Sam", "new_name": "Cy", "reason": "In case I cannot carry on", "at": 1_763_650_000_000i64, "object": "{}" },
                    { "kind": "claim", "old_name": "", "new_name": "Sam", "reason": "", "at": 1_763_500_000_000i64, "object": "" }
                ],
            }));
        }
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| crate::gui::pages::server_settings::held::draw(ui, theme, state));
        }));
    });
}

/// A frame check for the owner's snapshots: the picture is written only when `words` were drawn,
/// so it can never stand in for a control that went missing.
fn drawn_check(words: &'static str) -> impl Fn(&egui::Context, &egui::FullOutput) -> Result<(), String> {
    move |_, out| crate::gui::screen_surface::find_text_in_shapes(&out.shapes, words).map(|_| ()).ok_or_else(|| format!("{words:?} was not drawn"))
}

/// The members, the owner's held list (successor Cy named) and Bea chosen with her key card
/// checked, for the owner's snapshots.
fn owner_snapshot_state(state: &mut GuiState) {
    if state.chat.reports.held.list.is_some() {
        return;
    }
    // Keys in hex, as Dilithium3 keys are. No member's fingerprint is drawn on the owner's page
    // (the fifth review's H1): the person reads their own groups from their own screen.
    let key = |byte: &str| byte.repeat(1952);
    state.profile.profile_public_key = key("5a");
    let user = |name: &str, key: String, role: &str| crate::gui::ChatUser { name: name.into(), public_key: key, role: role.into(), status: "online".into() };
    state.chat.chat_users = vec![user("Sam", key("5a"), "owner"), user("Bea", key("b0"), "member"), user("Bea", key("b1"), "member"), user("Cy", key("c0"), "admin"), user("Dee", key("d0"), "member")];
    state.chat.reports.held.requested = true;
    state.chat.reports.held.list = crate::net::held::parse_list(&serde_json::json!({
        "type": "held_items", "can_keep": true, "cannot_keep_why": "", "i_am_owner": true, "items": [], "actions": [], "counts": {},
        "successor": { "key": key("c0"), "name": "Cy" }, "owner_log": [],
    }));
    state.chat.reports.owner.picked = Some((key("b0"), "Bea".into()));
    // Every handover asks (no key is exempt): the page names groups 2, 3, 5 and 6 (drawn at random
    // in the app; fixed here for the picture) for the owner to ask Bea for; nothing typed yet.
    state.chat.reports.owner.asked = Some([1, 2, 4, 5]);
    state.chat.reports.owner.card = Some(crate::net::owner::CardCheck::Good { at: 1_763_600_000_000, kyber: vec![0; 4] });
    state.chat.reports.owner.confirm = "Bea".into();
    state.chat.reports.owner.reason = "Stepping back from running the server".into();
}

/// Server Settings > Claim ownership (2026-11-20), as anyone signed in sees it while the server
/// says it has no owner: where the code comes from, the field and Claim, and the server's answer
/// to a wrong code.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_owner_claim() {
    let frame = |ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState| {
        state.chat.ws_identified = true;
        state.chat.reports.owner.has_owner = Some(false);
        if state.chat.reports.owner.code.is_empty() {
            state.chat.reports.owner.code = "3F9A00C2".into();
            state.chat.reports.owner.claim_words = "Wrong claim code. Copy it exactly as the server's log (or data/owner-claim-code.txt) shows it.".into();
        }
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| crate::gui::pages::server_settings::owner::draw_claim(ui, theme, state));
        }));
    };
    render_page_png_checked("owner_claim", 1100, 520, crate::gui::font_size::DEFAULT_PERCENT, frame, drawn_check(humanity_core::i18n::t("owner.claim_button")));
}

/// Server Settings > Ownership (2026-11-20; positions only since the fifth review's H1, 2026-11-21),
/// as the owner sees it: the successor named (Cy), the member picker by name (two members named
/// Bea), Bea chosen, the four POSITIONS to ask her for from her own screen, the field and Check
/// these groups, her key card checked on this device, the confirmation and the reason, the warning
/// that a handover cannot be undone, and Hand over ownership, Name as successor and Remove
/// successor. The frame check refuses the picture unless the words naming the positions are drawn
/// and no group of Bea's fingerprint is.
/// Seen red 2026-11-21 (scratchpad ownfix8-red-m2.log) with round 5's line drawing the chosen key's
/// whole fingerprint put back: "a group of the chosen key's fingerprint was drawn".
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_owner_panel() {
    let frame = |ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState| {
        owner_snapshot_state(state);
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| crate::gui::pages::server_settings::owner::draw_owner(ui, theme, state));
        }));
    };
    let positions_only = |ctx: &egui::Context, out: &egui::FullOutput| -> Result<(), String> {
        drawn_check(humanity_core::i18n::t("owner.handover"))(ctx, out)?;
        let asked = humanity_core::i18n::tf("owner.fp_compare", &[("name", &"Bea"), ("a", &2), ("b", &3), ("c", &5), ("d", &6)]);
        crate::gui::screen_surface::find_text_in_shapes(&out.shapes, &asked).ok_or("the words naming the four positions were not drawn")?;
        let words = crate::gui::pages::settings::own_fingerprint::texts(out);
        let fp = humanity_protocol::key_card::fingerprint(&"b0".repeat(1952));
        match fp.split(' ').find(|g| words.iter().any(|w| w.split(|c: char| !c.is_ascii_hexdigit()).any(|tok| tok == *g))) {
            Some(g) => Err(format!("a group of the chosen key's fingerprint was drawn: {g}")),
            None => Ok(()),
        }
    };
    render_page_png_checked("owner_panel", 1100, 900, crate::gui::font_size::DEFAULT_PERCENT, frame, positions_only);
}

/// Server Settings > Ownership after the groups Bea read from her own screen did not match the key
/// the server lists as "Bea" (the fifth review's H1 (c)): the warning in words beside her, that the
/// key will not be confirmed again until the app restarts, and no field to try again.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_owner_mismatch() {
    let frame = |ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState| {
        owner_snapshot_state(state);
        if let Some((key, name)) = state.chat.reports.owner.picked.clone() {
            let server = crate::gui::pages::chat::norm_server_url(&state.servers.server_url);
            state.chat.reports.owner.refused.insert(&server, &key);
            state.chat.reports.owner.asked = None;
            state.chat.reports.owner.status = crate::engine::owner::mismatch_words(&name);
        }
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| crate::gui::pages::server_settings::owner::draw_owner(ui, theme, state));
        }));
    };
    let warned = |ctx: &egui::Context, out: &egui::FullOutput| -> Result<(), String> {
        let words = crate::engine::owner::mismatch_words("Bea");
        crate::gui::screen_surface::find_text_in_shapes(&out.shapes, &words).map(|_| ()).ok_or_else(|| format!("the warning was not drawn: {words}"))?;
        match crate::gui::screen_surface::find_text_in_shapes(&out.shapes, humanity_core::i18n::t("owner.fp_check")) {
            Some(f) if f.text == humanity_core::i18n::t("owner.fp_check") => Err("the field to try again is still drawn".into()),
            _ => drawn_check(humanity_core::i18n::t("owner.handover"))(ctx, out),
        }
    };
    render_page_png_checked("owner_mismatch", 1100, 900, crate::gui::font_size::DEFAULT_PERCENT, frame, warned);
}

/// Settings > Account's "Your key's fingerprint" (the fifth review's H1 (a)): the six groups of the
/// person's own key, why they are there (the groups an owner who names them asks them to read), and
/// that they are shown only here, never to be read out from a chat line, a message or a prompt (the
/// sixth review's H1 (b)).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_settings_own_fingerprint() {
    let frame = |ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState| {
        // Always this key (the snapshot's demo state holds a key of its own).
        state.profile.profile_public_key = "b0".repeat(1952);
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| crate::gui::pages::settings::own_fingerprint::draw(ui, theme, state));
        }));
    };
    let mine = humanity_core::i18n::tf("owner.my_fp", &[("fp", &humanity_protocol::key_card::fingerprint(&"b0".repeat(1952)))]);
    let only = humanity_core::i18n::t("owner.my_fp_only_here");
    let shown = move |_: &egui::Context, out: &egui::FullOutput| -> Result<(), String> {
        crate::gui::screen_surface::find_text_in_shapes(&out.shapes, &mine).map(|_| ()).ok_or_else(|| format!("{mine:?} was not drawn"))?;
        crate::gui::screen_surface::find_text_in_shapes(&out.shapes, only).map(|_| ()).ok_or_else(|| format!("{only:?} was not drawn"))
    };
    render_page_png_checked("settings_own_fingerprint", 900, 320, crate::gui::font_size::DEFAULT_PERCENT, frame, shown);
}

/// Server Settings > Ownership while this device re-wraps the lock of every held copy for a change
/// of successor (2026-11-20, format v4: headers alone): how far it has come in items and parts, and
/// Cancel.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_owner_rewrapping() {
    let frame = |ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState| {
        owner_snapshot_state(state);
        if state.chat.reports.owner.pending.is_none() {
            let p = crate::net::owner::Progress { items_done: 1, items: 3, parts_done: 4, parts: 9 };
            state.chat.reports.owner.progress = Some(p);
            state.chat.reports.owner.status = humanity_core::i18n::tf("owner.sealing", &[("items_done", &p.items_done), ("items", &p.items), ("parts_done", &p.parts_done), ("parts", &p.parts)]);
            state.chat.reports.owner.pending = Some(crate::net::owner::PendingChange {
                change: crate::net::owner::Change::Successor,
                target: "kb".into(),
                target_name: "Bea".into(),
                grant: "g".into(),
                sent_at_ms: i64::MAX / 2,
                started: true,
            });
        }
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| crate::gui::pages::server_settings::owner::draw_owner(ui, theme, state));
        }));
    };
    render_page_png_checked("owner_rewrapping", 1100, 520, crate::gui::font_size::DEFAULT_PERCENT, frame, drawn_check(humanity_core::i18n::t("owner.cancel")));
}

/// Server Settings' Check the held copies (2026-11-20, the owner review's finding 5), as
/// the member an owner is handing the role to sees it: who asks and what it means, where to read
/// their own fingerprint from (Settings > Account on their own device: no fingerprint is drawn on
/// the prompt, the sixth review's H1), Check and accept and Decline. Nothing changes until their
/// device has checked its own place in every copy's new lock (format v4: a header alone, never a
/// body). The check is put in place directly; the app draws one only once its signed action
/// verified (engine/owner.rs `on_check`).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_owner_check() {
    let frame = |ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState| {
        if state.chat.reports.owner.check.is_none() {
            state.profile.profile_public_key = "b0".repeat(1952);
            state.chat.reports.owner.check = Some(crate::net::owner::Check {
                grant: "e7".repeat(32),
                round: "r1".into(),
                action: "owner_handover".into(),
                object: serde_json::Value::Null,
                owner: "ka".into(),
                owner_name: "Ola".into(),
                target: "kb".into(),
                target_name: "Bea".into(),
                items: vec![crate::net::owner::ReadyItem { id: 1, package: "a1".repeat(16), parts: 2 }, crate::net::owner::ReadyItem { id: 2, package: "c2".repeat(16), parts: 1 }],
                until: i64::MAX / 2,
            });
        }
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| crate::gui::pages::server_settings::owner::draw_check(ui, theme, state));
        }));
    };
    render_page_png_checked("owner_check", 1100, 420, crate::gui::font_size::DEFAULT_PERCENT, frame, drawn_check(humanity_core::i18n::t("owner.check_where_fp")));
}

/// The top bar and the Menu page (docs/design/navigation-redesign.md rungs 2 and 3, 2026-11-30):
/// opened over Notes, with Apps behind it in the history so Back is a button. `menu` draws the Menu
/// page, else Notes with the one-row bar.
fn nav_redesign_frame(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, menu: bool) {
    if state.shell.history.is_empty() {
        state.go(crate::gui::GuiPage::Apps, crate::gui::How::Replace);
        state.go(crate::gui::GuiPage::Notes, crate::gui::How::Beside);
        state.shell.nav.top_bar = Some(crate::gui::pages::menu::prefs::TopBar::Menu);
        if menu {
            state.go(crate::gui::GuiPage::Menu, crate::gui::How::From);
        }
    }
    let page = state.shell.active_page;
    crate::gui::history::frame(ctx, state);
    crate::gui::pages::escape_menu::draw_nav_bar(ctx, theme, state);
    strip_box_tint(ctx, theme, state);
    crate::gui::dispatch::draw_tool_page(ctx, page, theme, state);
}

/// Turns the phone preview off when dropped (the phone snapshots below).
struct NavPhonePreviewOff;
impl Drop for NavPhonePreviewOff {
    fn drop(&mut self) {
        humanity_core::platform::device::set_phone_preview(false);
    }
}

/// The Menu page on the operator's phone (412 x 915 points, drawn at 200%): its header with Back,
/// where you are, the chapters' big rows, Notes marked.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_phone_menu() {
    humanity_core::platform::device::set_phone_preview(true);
    let _off = NavPhonePreviewOff;
    render_page_png_at("phone_menu", 824, 1830, 200.0, |ctx, theme, state| nav_redesign_frame(ctx, theme, state, true));
}

/// A phone showing the corners partly (docs/design/navigation-redesign.md 13.21): the corners chosen,
/// over Notes (Life's), with `menu` the Menu opened from its bar (on Life, the four realms above it).
fn phone_realms_frame(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, menu: bool) {
    if state.shell.history.is_empty() {
        // Notes shows the notes only for an unlocked identity (BUG-533): unlock one.
        state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
        state.profile.profile_public_key = "ab".repeat(32);
        state.go(crate::gui::GuiPage::Apps, crate::gui::How::Replace);
        state.go(crate::gui::GuiPage::Notes, crate::gui::How::Beside);
        state.shell.nav.top_bar = Some(crate::gui::pages::menu::prefs::TopBar::Corners);
        if menu {
            crate::gui::pages::menu::open(ctx, state, false);
        }
    }
    let page = state.shell.active_page;
    crate::gui::history::frame(ctx, state);
    crate::gui::pages::escape_menu::draw_nav_bar(ctx, theme, state);
    strip_box_tint(ctx, theme, state);
    crate::gui::dispatch::draw_tool_page(ctx, page, theme, state);
}

/// The Menu on the operator's phone with the corners chosen (412 x 915 points at 200%, 13.21): its
/// header, then the four realms two by two in the corners' order, Life lit (the Menu was opened over
/// Notes), then Life's groups and pages; Life's colour at the screen's edges and on the line under
/// the header.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_menu_phone_realms() {
    humanity_core::platform::device::set_phone_preview(true);
    let _off = NavPhonePreviewOff;
    render_page_png_at("menu_phone_realms", 824, 1830, 200.0, |ctx, theme, state| phone_realms_frame(ctx, theme, state, true));
}

/// Notes on the operator's phone with the corners chosen (13.21): the one-row bar, the line under it
/// and the screen's edges in Life's colour.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_corners_phone() {
    humanity_core::platform::device::set_phone_preview(true);
    let _off = NavPhonePreviewOff;
    render_page_png_at("corners_phone", 824, 1830, 200.0, |ctx, theme, state| phone_realms_frame(ctx, theme, state, false));
}

/// The one-row top bar on the operator's phone over Notes: Back, Forward, Menu, the path, the bell.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_phone_menu_bar() {
    humanity_core::platform::device::set_phone_preview(true);
    let _off = NavPhonePreviewOff;
    render_page_png_at("phone_menu_bar", 824, 1830, 200.0, |ctx, theme, state| nav_redesign_frame(ctx, theme, state, false));
}

/// The Menu page on the operator's TV (2560 x 1440): the list centred at its readable width.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_menu_page() {
    render_page_png("menu_page", 2560, 1440, |ctx, theme, state| nav_redesign_frame(ctx, theme, state, true));
}

/// The one-row top bar chosen on the TV (2560 x 1440) over Notes: the whole path shows.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_menu_bar() {
    render_page_png("menu_bar", 2560, 1440, |ctx, theme, state| nav_redesign_frame(ctx, theme, state, false));
}

/// The four corners (docs/design/navigation-redesign.md 13.8, rung 1, 2026-12-14) chosen on the TV:
/// over Notes (Life lit), or with `realm` that realm's table of contents opened by its corner.
fn corners_frame(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, realm: Option<&str>) {
    corners_frame_on(ctx, theme, state, crate::gui::GuiPage::Notes, realm);
}

/// [`corners_frame`] over `page` (reached from Apps, so the breadcrumb has a parent).
pub(crate) fn corners_frame_on(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, page: crate::gui::GuiPage, realm: Option<&str>) {
    // The clock (13.14) held to one time, so every run draws the same figures: 2026-12-15 14:03:09
    // UTC. The snapshot's thread ends with it.
    crate::gui::pages::menu::clock::pin(Some(1_797_343_389));
    if state.shell.history.is_empty() {
        // Notes shows the notes only for an unlocked identity (kept encrypted per identity since
        // BUG-533; locked, it is one notice): unlock one, so the corners stand over the notes as a
        // person with an identity sees them (under a test the page reads no file).
        state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
        state.profile.profile_public_key = "ab".repeat(32);
        state.go(crate::gui::GuiPage::Apps, crate::gui::How::Replace);
        state.go(page, crate::gui::How::Beside);
        state.shell.nav.top_bar = Some(crate::gui::pages::menu::prefs::TopBar::Corners);
        if let Some(r) = realm {
            crate::gui::pages::menu::corners::open_realm(state, r);
        }
    }
    let page = state.shell.active_page;
    crate::gui::history::frame(ctx, state);
    crate::gui::pages::escape_menu::draw_nav_bar(ctx, theme, state);
    strip_box_tint(ctx, theme, state);
    crate::gui::dispatch::draw_tool_page(ctx, page, theme, state);
}

/// The four corners on the TV over Notes, every page of each realm an icon in a column from its corner
/// (navigation-redesign.md 13.25, 2026-12-22): Life lit top left, Planner marked, with the clock on its
/// end, then Back and Forward and Planner's three tabs; System top right, More last, with the WIP badge, the
/// size, the language and the bell; Play bottom left with the door; Society bottom right with the chat button.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners() {
    render_page_png("corners", 2560, 1440, |ctx, theme, state| corners_frame(ctx, theme, state, None));
    // With everything at twice its size.
    render_page_png_at("corners_200", 2560, 1440, 200.0, |ctx, theme, state| corners_frame(ctx, theme, state, None));
}

/// Every button's name at once (navigation-redesign.md 13.33, 2026-12-28), as the question mark at the end of System's
/// column shows them: over Notes on the TV, and over Settings in a small window.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_every_name() {
    render_page_png("corners_every_name", 2560, 1440, |ctx, theme, state| every_name_frame(ctx, theme, state, crate::gui::GuiPage::Notes));
    render_page_png("corners_every_name_1280", 1280, 720, |ctx, theme, state| every_name_frame(ctx, theme, state, crate::gui::GuiPage::Settings));
    render_page_png("corners_every_name_chat", 1280, 800, |ctx, theme, state| every_name_frame(ctx, theme, state, crate::gui::GuiPage::Chat));
}

fn every_name_frame(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, page: crate::gui::GuiPage) {
    use crate::gui::widgets::hint::every;
    if !every::on(ctx) {
        every::toggle(ctx);
    }
    corners_frame_on(ctx, theme, state, page, None);
}

/// Play's table of contents on the TV, opened by its corner: its groups and pages A to Z.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_realm() {
    render_page_png("corners_realm", 2560, 1440, |ctx, theme, state| corners_frame(ctx, theme, state, Some("play")));
}

/// System's table of contents, opened by its corner: its groups and pages A to Z, then the Menu's Help
/// and How buttons show, which close System's alone since the corners lost the Menu button
/// (docs/design/navigation-redesign.md 13.19). The TV's width on a window tall enough to hold the whole
/// list, so the two chapters at its end are in the picture.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_system_contents() {
    render_page_png("corners_system_contents", 2560, 2200, |ctx, theme, state| corners_frame(ctx, theme, state, Some("system")));
}

/// The four corners' WIP badge pressed, on the TV over Notes: the warning open under it, with What
/// this means (docs/design/navigation-redesign.md 13.11).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_wip() {
    render_page_png("corners_wip", 2560, 1440, |ctx, theme, state| {
        crate::gui::pages::menu::wip_badge::open_for_snapshot(ctx);
        corners_frame(ctx, theme, state, None)
    });
}

/// The Dev page with the pages folded into it (navigation-redesign.md 13.23, 2026-12-21, the operator:
/// "Fold them all"): the strip under the top bar with a button for each, Dev marked in System's grey.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_dev() {
    render_page_png("corners_dev", 1280, 720, |ctx, theme, state| corners_frame_on(ctx, theme, state, crate::gui::GuiPage::Dev, None));
}

/// Each name under its icon (navigation-redesign.md 13.36; the TV's is `corners.png`): on a full HD screen, half the TV
/// and two laptops, in Spanish and Chinese on the smaller; the lowest window, which has the icons alone; and "Icon only"
/// and "Text only" chosen.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_names() {
    use crate::gui::NavDisplayMode::{Both, IconOnly, TextOnly};
    let shot = |name: &str, w: u32, h: u32, lang: &str, show: crate::gui::NavDisplayMode| {
        humanity_core::i18n::set_language(lang);
        render_page_png(name, w, h, |ctx, theme, state| {
            state.shell.nav.display = show;
            corners_frame(ctx, theme, state, None);
        });
        humanity_core::i18n::set_language("en");
    };
    shot("corners_names_1920", 1920, 1080, "en", Both);
    shot("corners_names_half", 1280, 1290, "en", Both);
    shot("corners_names_1536", 1536, 730, "en", Both);
    shot("corners_names_1366", 1366, 650, "en", Both);
    shot("corners_names_1366_es", 1366, 650, "es", Both);
    shot("corners_names_1366_zh", 1366, 650, "zh", Both);
    shot("corners_names_1920_es", 1920, 1080, "es", Both);
    shot("corners_names_low", 1366, 600, "en", Both);
    shot("corners_icons", 1920, 1080, "en", IconOnly);
    shot("corners_words", 1920, 1080, "en", TextOnly);
}

/// Play's corner and its pages up the window's side from it (navigation-redesign.md 13.25), over the
/// first of them on the TV: Play's corner the same button as Life's, its triangle and word (the
/// operator, 2026-12-20: "Play should probably still be a button, like life, system, and society"),
/// then its pages in the file's order, the page on screen (Avatar, Play's own page, which its corner
/// opens) marked in Play's green, then the door.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_play_buttons() {
    render_page_png("corners_play_buttons", 2560, 1440, |ctx, theme, state| corners_frame_on(ctx, theme, state, crate::gui::GuiPage::Avatar, None));
}

/// The four corners with their words slanted at 45 degrees (`"label_style": "diagonal"`, question 1
/// of navigation-redesign.md 13.9), over Notes on the TV, beside `corners.png`'s level words, so the
/// two can be compared. The shipped file is copied with that one word changed into a scratch folder
/// and read from there; the shipped menu is read back afterwards, even when the render panics. The
/// menu is the process's own, so this runs alone, as `just snapshots` runs them (one thread).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_slanted() {
    use crate::gui::navigation;
    /// The shipped menu read back when the snapshot is done.
    struct Shipped;
    impl Drop for Shipped {
        fn drop(&mut self) {
            navigation::reload(&humanity_core::storage::data_dir());
        }
    }
    let shipped = std::fs::read_to_string(humanity_core::storage::data_dir().join(navigation::FILE)).expect("the shipped top menu");
    let slanted = shipped.replacen(r#""label_style": "level""#, r#""label_style": "diagonal""#, 1);
    assert_ne!(slanted, shipped, "the shipped file says \"level\"");
    let folder = humanity_core::test_temp::dir("snapshot_corners_slanted");
    let file = folder.join(navigation::FILE);
    std::fs::create_dir_all(file.parent().expect("a folder")).expect("the scratch folder");
    std::fs::write(&file, slanted).expect("the slanted copy");
    let _shipped = Shipped;
    navigation::reload(&folder);
    assert_eq!(navigation::menu().file.realms.label_style, navigation::LabelStyle::Diagonal, "the slanted copy is read");
    render_page_png("corners_slanted", 2560, 1440, |ctx, theme, state| corners_frame(ctx, theme, state, None));
}

// ── The four corners' audit (2026-12-17): the sizes, realms, hovers and theme the four above miss ──

/// The four corners over Notes in a 1280 x 720 window.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_small() {
    render_page_png("corners_small", 1280, 720, |ctx, theme, state| corners_frame(ctx, theme, state, None));
}

/// The four corners over Notes in an 800 x 600 window, the narrowest a desktop window is likely to be.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_narrow() {
    render_page_png("corners_narrow", 800, 600, |ctx, theme, state| corners_frame(ctx, theme, state, None));
}

/// The four corners over Settings on the TV: System lit, the tint grey.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_system() {
    render_page_png("corners_system", 2560, 1440, |ctx, theme, state| corners_frame_on(ctx, theme, state, crate::gui::GuiPage::Settings, None));
}

/// The four corners over Votes on the TV: Society lit, the tint blue.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_society() {
    render_page_png("corners_society", 2560, 1440, |ctx, theme, state| corners_frame_on(ctx, theme, state, crate::gui::GuiPage::Votes, None));
}

/// The four corners over the Game page on the TV, which its corner opens: Game lit, the tint green.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_play() {
    render_page_png("corners_play", 2560, 1440, |ctx, theme, state| corners_frame_on(ctx, theme, state, crate::gui::GuiPage::Game, None));
}

/// The pointer resting on the chat's corner (13.38) on the TV over Notes: its hover outline and its hint up.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_hover() {
    render_page_png_pointer("corners_hover", 2560, 1440, egui::pos2(2500.0, 1416.0), |ctx, theme, state| corners_frame(ctx, theme, state, None));
}

/// The pointer resting on the clock on the TV over Notes: its band edged and its hint up.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_hover_clock() {
    render_page_png_pointer("corners_hover_clock", 2560, 1440, egui::pos2(260.0, 24.0), |ctx, theme, state| corners_frame(ctx, theme, state, None));
}

/// The pointer resting on Back on the TV over Notes (2026-12-17): the hover tokens' fill over its face
/// and their outline round it (the operator: "the way the buttons highlight as I mouse over them is
/// almost imperceptible").
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_hover_back() {
    render_page_png_pointer("corners_hover_back", 2560, 1440, egui::pos2(400.0, 24.0), |ctx, theme, state| corners_frame(ctx, theme, state, None));
}

/// An icon of each corner under the pointer on the TV over Notes, its name and what it does beside it on
/// one line (navigation-redesign.md 13.25, 2026-12-22, the operator: "mouse over shows horizontal text
/// then description continue right"): Life's Library here, then the other three corners.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_name_life() {
    render_page_png_pointer("corners_name_life", 2560, 1440, egui::pos2(24.0, 202.0), |ctx, theme, state| corners_frame(ctx, theme, state, None));
}

/// The same at System's Settings: at the right side, the name by its icon and the rest left of it.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_name_system() {
    render_page_png_pointer("corners_name_system", 2560, 1440, egui::pos2(2536.0, 290.0), |ctx, theme, state| corners_frame(ctx, theme, state, None));
}

/// The same at Play's Your home.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_name_play() {
    render_page_png_pointer("corners_name_play", 2560, 1440, egui::pos2(24.0, 1326.0), |ctx, theme, state| corners_frame(ctx, theme, state, None));
}

/// The same at Society's Chat.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_name_society() {
    render_page_png_pointer("corners_name_society", 2560, 1440, egui::pos2(2536.0, 1018.0), |ctx, theme, state| corners_frame(ctx, theme, state, None));
}

/// The four corners over Notes at 1920 x 1080 with an icon under the pointer.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_1080() {
    render_page_png_pointer("corners_1080", 1920, 1080, egui::pos2(24.0, 114.0), |ctx, theme, state| corners_frame(ctx, theme, state, None));
}

/// The single-column pages (2026-12-23, widgets/single_column.rs; the operator, of Mission: "Can we center
/// the block here?") between the four corners, in the window he was looking at (about 1280 x 1410) and
/// across his whole screen: Mission, the Laws page (a long one) and Donate. The gap left of the column
/// is as wide as the gap right of it (single_column_tests.rs measures that; these are to look at).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_column_pages() {
    use crate::gui::GuiPage;
    for (name, page) in [("mission", GuiPage::Mission), ("laws", GuiPage::Laws), ("donate", GuiPage::Donate)] {
        for w in [1280, 2560] {
            render_page_png(&format!("column_{name}_{w}"), w, 1410, |ctx, theme, state| {
                state.servers.server_url = "http://127.0.0.1:9".into(); // a closed port on this computer: no network
                state.governance.civ_stats_loaded = true;
                corners_frame_on(ctx, theme, state, page, None);
            });
        }
    }
}

/// Each page's guide on the page (2026-12-24, docs/design/page-guides.md): in the strip right of Mission's column,
/// down the right side of Colony, folded to its tab there, and over Mission in a small window.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_page_guides() {
    use crate::gui::GuiPage;
    for (name, page, w, h) in [("strip", GuiPage::Mission, 2560, 1410), ("side", GuiPage::Colony, 2560, 1410), ("tab", GuiPage::Colony, 2560, 1410), ("over", GuiPage::Mission, 1280, 705)] {
        render_page_png(&format!("page_guides_{name}"), w, h, |ctx, theme, state| {
            let first = state.shell.history.is_empty();
            state.servers.server_url = "http://127.0.0.1:9".into(); // a closed port on this computer: no network
            state.governance.civ_stats_loaded = true;
            if first {
                state.shell.help_registry = crate::gui::widgets::help_modal::load_help_registry(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
            }
            corners_frame_on(ctx, theme, state, page, None);
            if first && matches!(name, "tab" | "over") {
                use crate::gui::widgets::page_guide::{turn, Place};
                turn(ctx, state, page, if name == "tab" { Place::Side } else { Place::Tab { at: egui::Pos2::ZERO, fits: false } });
            }
        });
    }
}

/// The four corners in a window too low for every icon (1280 x 560): the icons stand less tall and a
/// column's last place is More.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_short() {
    render_page_png_pointer("corners_short", 1280, 560, egui::pos2(1256.0, 130.0), |ctx, theme, state| corners_frame(ctx, theme, state, None));
}

/// Planner, Calendar and Notes as tabs in the top bar and a notice waiting on the bell (13.28): on the TV, at 1280 with
/// Dev's seven tabs (the icons alone), and at 720, where the strip under the bar takes over.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_tabs() {
    for (name, w, h, dev) in [("corners_tabs", 2560, 1440, false), ("corners_tabs_dev", 2560, 1440, true), ("corners_tabs_1280", 1280, 720, true), ("corners_tabs_720", 720, 720, true)] {
        render_page_png(name, w, h, |ctx, theme, state| {
            if state.shell.history.is_empty() {
                notices_waiting(state, 3, 2);
            }
            corners_frame_on(ctx, theme, state, if dev { crate::gui::GuiPage::Testing } else { crate::gui::GuiPage::Tasks }, None);
        });
    }
}

/// The pointer resting on a tab: its hint under the bar (13.28).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_tab_hint() {
    render_page_png_pointer("corners_tab_hint", 2560, 1440, egui::pos2(682.0, 24.0), |ctx, theme, state| corners_frame_on(ctx, theme, state, crate::gui::GuiPage::Profile, None));
    render_page_png_pointer("corners_bell_hint", 2560, 1440, egui::pos2(2272.0, 24.0), |ctx, theme, state| corners_frame_on(ctx, theme, state, crate::gui::GuiPage::Profile, None));
}

/// `people` notices from people and `game` from the game not opened yet, for the bell.
fn notices_waiting(state: &mut GuiState, people: usize, game: usize) {
    for (i, kind) in std::iter::repeat_n("mention", people).chain(std::iter::repeat_n("game_event", game)).enumerate() {
        let c = crate::notifications::Candidate { kind: kind.into(), sender: "Ada".into(), conversation: format!("garden {i}"), ..Default::default() };
        state.updates.notify.list.add(&c, crate::notifications::Show::Name, 1_797_343_000 + i as i64);
    }
}

/// The size button's panel open (13.32) under its band with the corners, at 100% and at 200%, and in the two
/// rows; the bell with its two numbers beside it.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_size() {
    use crate::gui::pages::menu::{prefs::TopBar, size_button::PANEL_ID};
    for (name, percent, bar) in [("corners_size", 100.0, TopBar::Corners), ("corners_size_200", 200.0, TopBar::Corners), ("corners_size_rows", 100.0, TopBar::Rows)] {
        render_page_png_at(name, 2560, 1440, percent, |ctx, theme, state| {
            egui::Popup::open_id(ctx, egui::Id::unique(PANEL_ID));
            state.prefs.settings.font_size = percent;
            if state.shell.history.is_empty() {
                notices_waiting(state, 3, 2);
            } else {
                state.shell.nav.top_bar = Some(bar);
            }
            corners_frame_on(ctx, theme, state, crate::gui::GuiPage::Profile, None);
        });
    }
}

/// The same panel on a phone, in the Menu page's header, at 100% and at 200%.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_corners_size_phone() {
    humanity_core::platform::device::set_phone_preview(true);
    let _off = NavPhonePreviewOff;
    for (name, percent) in [("corners_size_phone", 100.0), ("corners_size_phone_200", 200.0)] {
        render_page_png_at(name, 412, 892, percent, |ctx, theme, state| {
            egui::Popup::open_id(ctx, egui::Id::unique(crate::gui::pages::menu::size_button::PANEL_ID));
            state.prefs.settings.font_size = percent;
            phone_realms_frame(ctx, theme, state, true);
        });
    }
}

/// The language button's list open on the TV over Notes (13.24), under the bar: every language
/// by its own name.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_language() {
    render_page_png("corners_language", 2560, 1440, |ctx, theme, state| {
        egui::Popup::open_id(ctx, egui::Id::unique(crate::gui::pages::menu::language_button::LIST_ID));
        corners_frame(ctx, theme, state, None);
    });
}

/// The same list open in the two rows, beside "How buttons show" at their right end, where it opens
/// leftward to stay on the window.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_language_rows() {
    render_page_png("corners_language_rows", 2560, 1440, |ctx, theme, state| {
        egui::Popup::open_id(ctx, egui::Id::unique(crate::gui::pages::menu::language_button::LIST_ID));
        if !state.shell.history.is_empty() {
            state.shell.nav.top_bar = Some(crate::gui::pages::menu::prefs::TopBar::Rows);
        }
        phone_realms_frame(ctx, theme, state, false);
    });
}

/// The same list open on a phone, in the Menu page's header: the button left of the chat button. (The
/// first picture of this header, 2026-12-22, showed it under the chat button.)
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_corners_language_phone() {
    humanity_core::platform::device::set_phone_preview(true);
    let _off = NavPhonePreviewOff;
    render_page_png_at("corners_language_phone", 824, 1830, 200.0, |ctx, theme, state| {
        egui::Popup::open_id(ctx, egui::Id::unique(crate::gui::pages::menu::language_button::LIST_ID));
        phone_realms_frame(ctx, theme, state, true);
    });
}

/// The chat button (the bell until 2026-12-18) with a conversation unread and no notice waiting, on
/// the TV over Notes (2026-12-17): the accent dot where the count would be (the operator: "it shows 1
/// unread but the notification icon isn't lit up").
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_chat_dot() {
    render_page_png("corners_chat_dot", 2560, 1440, |ctx, theme, state| {
        if state.chat.chat_channels.is_empty() {
            state.chat.chat_channels.push(crate::gui::ChatChannel { id: "local".into(), name: "local".into(), unread: true, ..Default::default() });
        }
        corners_frame(ctx, theme, state, None)
    });
}

/// The chat box open from the button on Society's band, on the TV over Notes (13.17): Life's red
/// tint running to the box's edge, Society's blue facing inward inside it, the box edged in blue.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_chat_box() {
    render_page_png("corners_chat_box", 2560, 1440, |ctx, theme, state| {
        state.chat.chat_box.open = true;
        corners_frame(ctx, theme, state, None)
    });
}

/// The four corners on the TV at size 150%, over Notes.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_large() {
    render_page_png_at("corners_large", 2560, 1440, 150.0, |ctx, theme, state| corners_frame(ctx, theme, state, None));
}

/// The four corners in a light theme a person might make (pale backgrounds, dark words), on the TV
/// over Notes: what still reads when the theme is not the shipped dark one.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_corners_light() {
    render_page_png("corners_light", 2560, 1440, |ctx, theme, state| {
        let pale = |v: f32| (v, v, v, 1.0);
        theme.bg_primary = pale(0.96);
        theme.bg_panel = pale(0.96);
        theme.bg_secondary = pale(0.90);
        theme.bg_card = pale(0.92);
        theme.bg_tertiary = pale(0.84);
        theme.text_primary = pale(0.10);
        theme.text_secondary = pale(0.25);
        theme.text_muted = pale(0.40);
        theme.text_strong = pale(0.0);
        theme.apply_to_egui(ctx);
        corners_frame(ctx, theme, state, None)
    });
}

/// The asteroids a new world starts with, as the Mining window has them: the shipped belt and rock
/// table, and what the refinery makes of a hold of each at a new player's speed.
#[cfg(test)]
fn snapshot_asteroids() -> Vec<GuiAsteroid> {
    use humanity_systems::refining;
    let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let read = |f: &str| std::fs::read(dir.join(f)).unwrap();
    let mut data = humanity_core::hot_reload::data_store::DataStore::new();
    data.insert("item_registry", humanity_systems::inventory::ItemRegistry::from_csv(&read("items.csv")).unwrap());
    data.insert("recipe_registry", humanity_systems::crafting::RecipeRegistry::from_csv(&read("recipes.csv")).unwrap());
    refining::load_into(&mut data, &dir);
    refining::set_pace(&mut data, refining::Pace::Simplified { faster: 60.0 });
    refining::asteroid_belt(&dir)
        .iter()
        .map(|a| {
            let (rock, load_makes) = refining::makes_of(&data, &a.kind, 85_000.0).expect("a kind of rock.ron");
            let p = a.position;
            GuiAsteroid {
                id: a.id.clone(),
                name: a.name.clone(),
                class: rock.class.clone(),
                words: rock.words.clone(),
                diameter_m: a.diameter_m,
                rock_t: a.rock_t,
                load_g: 85_000,
                load_makes,
                position: p,
                distance: (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt(),
            }
        })
        .collect()
}
