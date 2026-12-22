//! THE FLEET LEDGER in the game (2026-10-04): Avatar > The fleet, and Server Settings >
//! ADMIN > Fleet supply.
//!
//! The operator, verbatim: "For the sake of simplicity during early development we'll say the
//! fleet has unlimited of everything and just track what they player uses and contributes. That
//! way they can be in the red or black so they can gauge what they're actually
//! using/contributing."
//!
//! The ledger is kept by the server whose shared world the player joins
//! (relay/handlers/fleet_ledger.rs): what they used from the fleet (meals from the ship's
//! stores, power from the ship's reactor) and what they gave it (items handed in at a fleet
//! store, surplus power their home sends back), each line worth what data/ship/fleet_ledger.ron
//! says. This page shows a player THEIR OWN ledger: in the red or in the black, in plain words,
//! the totals used and given, each kind's totals and the newest lines; and lets them take a meal
//! or give items when they stand at a fleet store.
//!
//! A GIVE: `start_give` only asks (`FleetView.outbox`); the next frame engine/fleet.rs takes the
//! items out of the backpack and holds them with the give until the server answers (a yes keeps
//! them given, a refusal puts them back). Held gives are listed here, so the player can see
//! where those items are. Only one give at a time waits for the server.
//!
//! THE MESS HALL'S SERVING COUNTER (ship homes increment 6, engine/mess_hall.rs) asks for a meal
//! the same way this panel does (`take_meal_at_nearest`); away from a server it serves the
//! ship's stores on this computer, and this panel then says how many meals and litres of water
//! it has counted there (`meals_here_sentence`).
//!
//! THE WEB mirrors the player's ledger read-only (web/chat/chat-fleet.js, the chat's command
//! palette, "Your fleet ledger"): the ledger is the server's record, so a browser signed in as
//! the player can show it with no game world. Taking a meal and giving stay in the game,
//! because they happen at a store in the shared world. The admin's Fleet supply control and the
//! fleet's totals are mirrored in the chat's Game Admin window (web/chat/chat-game-admin.js).
//! (Until the review of 2026-10-04, finding 14, this said the web could show no ledger because
//! it has no game world: viewing never needed one.)

use egui::RichText;

use crate::gui::theme::Theme;
use crate::gui::{widgets, GuiState};
use humanity_systems::inventory::FleetHeld;

// How near a player stands to use a fleet store: the reach of every interaction, 5 m, and on
// their own floor (crates/humanity-ship/src/moves.rs `in_reach`, the relay's own rule, ship homes increment 7;
// the relay checks it, this only says so first).
use humanity_ship::moves::INTERACT_REACH_M;

/// One of the fleet's stores in the shared world (from the welcome's snapshot).
#[derive(Debug, Clone, PartialEq)]
pub struct FleetStore {
    pub entity_id: u64,
    pub name: String,
    pub position: [f32; 3],
}

/// One kind's totals in a ledger.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FleetKindLine {
    pub kind: String,
    pub label: String,
    pub unit: String,
    pub direction: String,
    pub quantity: f64,
    pub value: f64,
}

/// One line of a ledger.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FleetLine {
    pub label: String,
    pub unit: String,
    pub direction: String,
    pub item_id: String,
    pub item_name: Option<String>,
    pub quantity: f64,
    pub value: f64,
    pub game_time: f64,
    pub real_day: i64,
}

/// A player's ledger as the server last sent it (`game_fleet_ledger`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FleetLedger {
    /// "unlimited" or "stocked".
    pub supply: String,
    pub used: f64,
    pub contributed: f64,
    /// "black", "red" or "even".
    pub standing: String,
    pub kinds: Vec<FleetKindLine>,
    pub recent: Vec<FleetLine>,
}

impl FleetLedger {
    /// Read a `game_fleet_ledger` message; None for one that carries an error.
    pub fn from_json(v: &serde_json::Value) -> Option<FleetLedger> {
        if v.get("error").is_some() {
            return None;
        }
        let s = |o: &serde_json::Value, k: &str| o.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        let f = |o: &serde_json::Value, k: &str| o.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0);
        let arr = |k: &str| v.get(k).and_then(|x| x.as_array()).cloned().unwrap_or_default();
        Some(FleetLedger {
            supply: s(v, "supply"),
            used: f(v, "used_value"),
            contributed: f(v, "contributed_value"),
            standing: s(v, "standing"),
            kinds: arr("kinds")
                .iter()
                .map(|k| FleetKindLine { kind: s(k, "kind"), label: s(k, "label"), unit: s(k, "unit"), direction: s(k, "direction"), quantity: f(k, "quantity"), value: f(k, "value") })
                .collect(),
            recent: arr("recent")
                .iter()
                .map(|l| FleetLine {
                    label: s(l, "label"),
                    unit: s(l, "unit"),
                    direction: s(l, "direction"),
                    item_id: s(l, "item_id"),
                    item_name: l.get("item_name").and_then(|x| x.as_str()).map(str::to_string),
                    quantity: f(l, "quantity"),
                    value: f(l, "value"),
                    game_time: f(l, "game_time"),
                    real_day: l.get("real_day").and_then(|x| x.as_i64()).unwrap_or(0),
                })
                .collect(),
        })
    }

    /// What the reactor's power came to on each side (used, given), CR: the "power" kinds.
    pub fn power_values(&self) -> (f64, f64) {
        let mut out = (0.0, 0.0);
        for k in self.kinds.iter().filter(|k| k.kind.starts_with("power")) {
            if k.direction == "used" {
                out.0 += k.value;
            } else {
                out.1 += k.value;
            }
        }
        out
    }
}

/// A give the player asked for, not yet out of the backpack (engine/fleet.rs holds it next).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FleetGive {
    pub give_id: String,
    pub store: u64,
    pub item_id: String,
    pub name: String,
    pub qty: u32,
    pub wear: u32,
    pub quality: u8,
}

/// The whole fleet's sums, for an admin (`game_fleet_totals`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FleetTotals {
    pub players: i64,
    pub used: f64,
    pub contributed: f64,
    /// Held back: too few players other than the admin have a ledger to hide any one of them
    /// in the sums (the review of 2026-10-04, finding 9).
    pub withheld: bool,
    /// How many other players the sums need before they are shown.
    pub others_needed: i64,
}

impl FleetTotals {
    pub fn from_json(v: &serde_json::Value) -> FleetTotals {
        let f = |k: &str| v.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0);
        FleetTotals {
            players: v.get("players").and_then(|x| x.as_i64()).unwrap_or(0),
            used: f("used_value"),
            contributed: f("contributed_value"),
            withheld: v.get("withheld").and_then(|x| x.as_bool()).unwrap_or(false),
            others_needed: v.get("others_needed").and_then(|x| x.as_i64()).unwrap_or(0),
        }
    }
}

/// Everything the fleet panel and the admin section hold (GuiState.homes.fleet).
#[derive(Debug, Clone, Default)]
pub struct FleetView {
    /// The player's ledger as last received from the server they are connected to.
    pub ledger: Option<FleetLedger>,
    /// The fleet's stores in the shared world (engine/fleet.rs, from the welcome).
    pub stores: Vec<FleetStore>,
    /// Where the player stands in the shared world (ship metres, as sent to the server),
    /// mirrored each frame while joined.
    pub my_position: Option<[f32; 3]>,
    /// Each item the fleet has a price for, from this game's data/trade_goods.ron:
    /// (item id, base value). The server's own copy is what counts; this picks the list.
    pub prices: std::collections::BTreeMap<String, f64>,
    /// The give form: the item picked, and how many.
    pub give_item: String,
    pub give_qty: u32,
    /// Gives asked for this frame; engine/fleet.rs takes their items out and holds them.
    pub outbox: Vec<FleetGive>,
    /// The gives whose items are held for a server's answer, as the backpack's record has them
    /// (engine/fleet.rs mirrors it): for every server, each tagged with its own.
    pub held: Vec<FleetHeld>,
    /// Give ids sent on this connection and not answered yet.
    pub sent: Vec<String>,
    /// Real seconds until the next give may be sent (spacing, and a retry after "too soon").
    pub next_send_in: f32,
    /// The home whose recorded gives were asked for on this connection.
    pub gives_asked_for: Option<String>,
    /// One plain sentence about the last action.
    pub status: String,
    /// The admin's unapplied choice of supply mode.
    pub admin_draft: Option<String>,
    /// The fleet's totals, when an admin asked.
    pub totals: Option<FleetTotals>,
    /// Power reporting (engine/fleet.rs): the reactor ledger's drawn and returned watt-hours
    /// already reported, and the real seconds since the last report.
    pub power_baseline: Option<(f64, f64)>,
    pub power_timer: f32,
    /// What the mess hall's serving counter's card asked for this frame (hud.rs sets it,
    /// engine/mess_hall.rs carries it out the same frame).
    pub counter_ask: Option<CounterAsk>,
    /// The counter's last result, in a sentence (its card shows it).
    pub counter_status: String,
    /// The meals and water the ship's stores have given this save on this computer (the
    /// offline meter, mirrored each frame by engine/mess_hall.rs; None until something counts).
    pub meals_here: Option<humanity_systems::persistence::ShipMeals>,
}

/// A button on the mess hall's serving counter's card (ship homes increment 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CounterAsk {
    /// Take a meal.
    Meal,
    /// Fill your bottles.
    Water,
}

impl FleetView {
    /// Forget what belongs to the server just left (gui/connections.rs, on a switch): its
    /// ledger, its stores, its totals and what was sent to it. Gives held for it stay held, tagged
    /// with that server, and are sent there again when the player goes back (finding 16).
    pub fn forget_server(&mut self) {
        self.ledger = None;
        self.stores.clear();
        self.totals = None;
        self.sent.clear();
        self.gives_asked_for = None;
        self.status.clear();
        self.admin_draft = None;
    }
}

/// Credits as people write them: whole numbers bare, else one decimal.
pub fn credits(v: f64) -> String {
    if (v - v.round()).abs() < 0.05 {
        format!("{} CR", v.round())
    } else {
        format!("{:.1} CR", v)
    }
}

/// The headline: in the red or in the black, in plain words. A difference that prints as 0 CR
/// reads as even whatever the server's standing says (finding 17: "In the black: you have given
/// the fleet 0 CR more").
pub fn standing_sentence(l: &FleetLedger) -> String {
    let diff = (l.contributed - l.used).abs();
    if l.used == 0.0 && l.contributed == 0.0 {
        return "Nothing yet: you have not used anything from the fleet or given it anything.".to_string();
    }
    match l.standing.as_str() {
        _ if credits(diff) == "0 CR" => "Even: you have given the fleet as much as you have used from it.".to_string(),
        "black" => format!("In the black: you have given the fleet {} more than you have used from it.", credits(diff)),
        "red" => format!("In the red: you have used {} more from the fleet than you have given it.", credits(diff)),
        _ => "Even: you have given the fleet as much as you have used from it.".to_string(),
    }
}

/// What the server's supply mode means, in a sentence. (It no longer says "nobody goes without":
/// the ledger can say a meal was taken, but whether the player eats is the game's, finding 7.)
pub fn supply_sentence(supply: &str) -> &'static str {
    match supply {
        "stocked" => "This server's fleet is stocked: its stores hold only what is in them, and an empty store means a missed meal.",
        _ => "This server's fleet is unlimited: its stores never run out. This ledger is how you see what you take from it and what you give it.",
    }
}

/// The intro, and how power is counted (finding 18 of the 2026-10-04 review: power is most of a
/// ledger, and nothing said it is counted without the player doing anything).
pub const INTRO: &str = "The ship's fleet supplies everyone aboard: meals from the mess hall's stores and power from \
     the ship's reactor. Its ledger keeps what you used and what you gave back, so you can see whether \
     you are in the red or in the black.";
pub const POWER_NOTE: &str = "Power for your home is counted by itself every minute you are in the shared world, and \
     power your home's own panels send back to the ship counts as given.";

/// One kind of thing the fleet's ledger counts, as data/ship/fleet_ledger.ron lists it (the relay
/// reads the same file; serde passes over the fields this does not need): a row of the fleet's
/// stock table.
#[derive(Clone, Debug, serde::Deserialize, PartialEq)]
pub struct StockKind {
    pub id: String,
    pub direction: StockDirection,
    pub label: String,
    pub unit: String,
}

/// Which side of a player's ledger a kind is on.
#[derive(Clone, Copy, Debug, serde::Deserialize, PartialEq)]
pub enum StockDirection {
    /// Something the fleet gives a player (a meal, power, a new body).
    Used,
    /// Something a player gives the fleet (items, power sent back).
    Contributed,
}

#[derive(serde::Deserialize)]
struct StockFile {
    kinds: Vec<StockKind>,
}

/// The ledger file's kinds, from its words.
pub fn parse_stock_kinds(text: &str) -> Result<Vec<StockKind>, String> {
    ron::from_str::<StockFile>(text).map(|f| f.kinds).map_err(|e| e.to_string())
}

/// The file's modified time when it was last read, and its kinds.
// reuse: site: kept only while the file's modified time matches (`reuse::keeps`); with all reuse
// off, [`stock_kinds`] reads the file every frame.
static STOCK_KEPT: std::sync::Mutex<(Option<std::time::SystemTime>, Option<std::sync::Arc<Vec<StockKind>>>)> = std::sync::Mutex::new((None, None));

/// The kinds the fleet's ledger counts: the data folder's file (disk first, the copy built into the
/// exe when it is missing or does not read), read again whenever its modified time changes.
pub fn stock_kinds() -> std::sync::Arc<Vec<StockKind>> {
    let dir = humanity_core::storage::data_dir();
    let mtime = std::fs::metadata(dir.join(humanity_systems::ship_meals::LEDGER_FILE)).and_then(|m| m.modified()).ok();
    let mut k = STOCK_KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if let (Some(have), Some(m)) = (&k.1, mtime) {
        if humanity_core::reuse::keeps(k.0, m, humanity_core::reuse::enabled()) {
            return have.clone();
        }
    }
    let kinds = humanity_core::embedded_data::load_text_or_embedded(&dir, humanity_systems::ship_meals::LEDGER_FILE, parse_stock_kinds).unwrap_or_else(|e| {
        log::error!("{e}: the fleet's stock table is empty this run");
        Vec::new()
    });
    let kinds = std::sync::Arc::new(kinds);
    *k = (mtime, Some(kinds.clone()));
    kinds
}

/// The fleet's stock table (2026-12-19, top-menu-and-game-pages.md section 8, the operator: "The
/// fleet inventory could show the infinite symbol for available stock and then have another value
/// next to it representing what the player has consumed or provided for the fleet."): each kind the
/// ledger counts, what the fleet has of it (\u{221e} while the server's supply is unlimited), and
/// what you used of it or gave, with its worth, red for used and green for given, from your ledger
/// on this server. A kind the server's ledger holds and this computer's file does not (a newer
/// server) still gets its row, by the server's own words.
pub fn draw_stock(ui: &mut egui::Ui, theme: &Theme, kinds: &[StockKind], ledger: Option<&FleetLedger>, supply: &str) {
    use crate::gui::widgets::Hint;
    use humanity_core::i18n::{t, tf};
    // The infinity sign is one of the glyphs the egui font draws (docs/ai/code-patterns.md, "Theme
    // and glyph lints"); it is en.json's like every word, with a hint that says it in words.
    let (has, has_hint) = if supply == "stocked" { (t("inventory.stock_limited"), "inventory.stock_limited_hint") } else { (t("inventory.stock_unlimited"), "inventory.stock_unlimited_hint") };
    // Each row: its words, its unit, whether it is used (else given), and your line of it.
    let lines = ledger.map(|l| l.kinds.as_slice()).unwrap_or(&[]);
    let mut rows: Vec<(&str, &str, bool, Option<&FleetKindLine>)> = kinds
        .iter()
        .map(|k| (k.label.as_str(), k.unit.as_str(), k.direction == StockDirection::Used, lines.iter().find(|x| x.kind == k.id)))
        .collect();
    rows.extend(lines.iter().filter(|x| !kinds.iter().any(|k| k.id == x.kind)).map(|x| (x.label.as_str(), x.unit.as_str(), x.direction == "used", Some(x))));
    egui::Grid::new("fleet_stock").num_columns(3).striped(true).spacing([theme.spacing_md, theme.spacing_xs]).show(ui, |ui| {
        for word in ["inventory.stock_what", "inventory.stock_fleet_has", "inventory.stock_yours"] {
            ui.label(RichText::new(t(word)).size(theme.font_size_small).strong().color(theme.text_secondary()));
        }
        ui.end_row();
        for (label, unit, used, line) in rows {
            ui.label(RichText::new(label).color(theme.text_primary()));
            ui.label(RichText::new(has).size(theme.font_size_heading).color(theme.text_primary())).hint(has_hint);
            match line.filter(|x| x.quantity > 0.0) {
                Some(x) => {
                    let amount = amount_text(x.quantity, unit, "", None);
                    let (key, color) = if used { ("inventory.stock_used", theme.danger()) } else { ("inventory.stock_gave", theme.success()) };
                    ui.label(RichText::new(tf(key, &[("amount", &amount), ("worth", &credits(x.value))])).color(color));
                }
                None => {
                    ui.label(RichText::new(t("inventory.stock_none")).color(theme.text_muted()));
                }
            }
            ui.end_row();
        }
    });
}

/// How much of a thing: "3 meals", "2.25 kWh", "2 Bread", "3 kg of Steel Beads".
pub fn amount_text(quantity: f64, unit: &str, item_id: &str, item_name: Option<&str>) -> String {
    if let (Some(name), true) = (item_name, humanity_core::amount::in_grams(item_id)) {
        return humanity_core::amount::named(item_id, quantity.round().max(0.0) as u64, name);
    }
    let n = if (quantity - quantity.round()).abs() < 1e-6 { format!("{}", quantity.round()) } else { format!("{:.2}", quantity) };
    match (item_name, unit) {
        (Some(name), _) => format!("{n} {name}"),
        (None, "meal") if (quantity - 1.0).abs() < 1e-6 => "1 meal".to_string(),
        (None, "meal") => format!("{n} meals"),
        // A kind counted in items (what was given): its total names no one item.
        (None, "") if (quantity - 1.0).abs() < 1e-6 => "1 item".to_string(),
        (None, "") => format!("{n} items"),
        (None, u) => format!("{n} {u}"),
    }
}

/// When a line was written: the shared world's day, and the real date. The server keeps no
/// finer time than the game day (finding 10), so neither does this.
pub fn when_text(game_time: f64, real_day: i64) -> String {
    let day = (game_time / 86_400.0).floor() as i64 + 1;
    let date = super::game_admin::format_ban_date(real_day * 86_400_000);
    format!("Day {day} ({})", humanity_core::text::prefix(&date, 10))
}

/// The fleet store nearest the player, and how far it is in a straight line: the nearest of the
/// stores on the player's own floor (crates/humanity-ship/src/moves.rs `on_my_storey`, ship homes increment 7), and
/// only when none is on it the nearest on any floor, so a store over the player's head never hides
/// the one across the room, and the panel can still say where the nearest is.
pub fn nearest_store(view: &FleetView) -> Option<(&FleetStore, f32)> {
    let me = glam::Vec3::from(view.my_position?);
    view.stores
        .iter()
        .map(|s| (s, me.distance(glam::Vec3::from(s.position)), humanity_ship::moves::on_my_storey(me.y, s.position[1])))
        .min_by(|a, b| b.2.cmp(&a.2).then(a.1.total_cmp(&b.1)))
        .map(|(s, d, _)| (s, d))
}

/// Why the player cannot use `store` (`dist` metres from them) for what `to_do` says ("to take a
/// meal", "to give"), as a sentence with what to do about it; None when it is in reach. The shared
/// reach rule (crates/humanity-ship/src/moves.rs `in_reach`): within 5 m AND on the player's floor, which is what
/// the relay checks too.
pub fn out_of_reach_sentence(view: &FleetView, store: &FleetStore, dist: f32, to_do: &str) -> Option<String> {
    let me = glam::Vec3::from(view.my_position?);
    let at = glam::Vec3::from(store.position);
    if humanity_ship::moves::in_reach(me, at, INTERACT_REACH_M) {
        return None;
    }
    if !humanity_ship::moves::on_my_storey(me.y, at.y) {
        let way = if at.y > me.y { "up" } else { "down" };
        return Some(format!("{} is on another floor: go {way} to it {to_do}.", store.name));
    }
    Some(format!("Walk within {} m of {} {to_do} (you are {:.0} m away).", INTERACT_REACH_M, store.name, dist))
}

/// How many of `item_id` the backpack has free to give: less what a give asked this frame
/// takes, what is moving to storage, and what is promised to a trade the player confirmed
/// (finding 1). Items held for a give are already out of the backpack.
pub fn free_to_give(state: &GuiState, item_id: &str) -> u32 {
    let carried: u32 = state.world.inventory_items.iter().flatten().filter(|s| s.item_id == item_id).map(|s| s.quantity).sum();
    let asked: u32 = state.homes.fleet.outbox.iter().filter(|g| g.item_id == item_id).map(|g| g.qty).sum();
    let leaving: u32 = state.acting.pending_inventory_transfers.iter().filter(|o| !o.add && o.item_id == item_id).map(|o| o.qty).sum();
    let promised = super::market_trades::promised_to_trades(state, item_id);
    carried.saturating_sub(asked + leaving + promised)
}

/// The give this server still has to answer, if any: one give waits at a time (findings 4 and
/// 13: a double click sent two gives within the relay's 200 ms).
pub fn waiting_give(state: &GuiState) -> Option<String> {
    if let Some(g) = state.homes.fleet.outbox.first() {
        return Some(humanity_core::amount::named(&g.item_id, g.qty, &g.name));
    }
    let server = &state.chat.connected_server_url;
    state.homes.fleet.held.iter().find(|h| &h.server == server).map(|h| humanity_core::amount::named(&h.item_id, h.qty, &h.name))
}

/// Send a message on the open connection; false when there is none.
fn send(state: &GuiState, v: &serde_json::Value) -> bool {
    match state.chat.ws_client.as_ref() {
        Some(c) if c.is_connected() => {
            c.send(&v.to_string());
            true
        }
        _ => false,
    }
}

/// Ask the server for this player's ledger.
pub fn request_ledger(state: &GuiState) -> bool {
    send(state, &serde_json::json!({ "type": "game_fleet_ledger_request" }))
}

/// Ask the nearest fleet store in reach for a meal (`game_interact take_meal`): this panel's
/// Take a meal and the mess hall's serving counter share it (engine/mess_hall.rs). The server's
/// answer is eaten by engine/fleet.rs `on_meal`. Ok is the message sent; Err says, in a
/// sentence, why nothing was asked.
pub fn take_meal_at_nearest(state: &GuiState) -> Result<serde_json::Value, String> {
    let Some((store, dist)) = nearest_store(&state.homes.fleet) else {
        return Err("No fleet store is known in this world yet.".into());
    };
    if let Some(why) = out_of_reach_sentence(&state.homes.fleet, store, dist, "to take a meal") {
        return Err(why);
    }
    let msg = serde_json::json!({ "type": "game_interact", "entity_id": store.entity_id, "action": "take_meal" });
    if send(state, &msg) {
        Ok(msg)
    } else {
        Err("Not connected to the server.".into())
    }
}

/// "On this computer the ship's stores have fed you 3 meals and 1.5 L of water." (Avatar >
/// The fleet out of a server's world: the mess hall's counter counts here then.)
pub fn meals_here_sentence(m: &humanity_systems::persistence::ShipMeals) -> String {
    let meals = if m.taken == 1 { "1 meal".to_string() } else { format!("{} meals", m.taken) };
    format!("On this computer the ship's stores have fed you {meals} and {} of water.", humanity_systems::ship_meals::litres_text(m.water_l))
}

/// Give `qty` of `item_id` from the backpack to the fleet at the nearest store: checked here
/// first (in the world, at a store, connected, no other give waiting, carried and free), then
/// ASKED: engine/fleet.rs takes the items out and holds them on the next frame. Returns the
/// sentence to show.
pub fn start_give(state: &mut GuiState, item_id: &str, qty: u32) -> String {
    if !state.world_people.copresence_active {
        return "Join a server's shared world to give to its fleet.".into();
    }
    let Some((store, dist)) = nearest_store(&state.homes.fleet).map(|(s, d)| (s.clone(), d)) else {
        return "No fleet store is known in this world.".into();
    };
    if let Some(why) = out_of_reach_sentence(&state.homes.fleet, &store, dist, "to give") {
        return why;
    }
    if qty == 0 {
        return "Choose how many to give.".into();
    }
    if let Some(w) = waiting_give(state) {
        return format!("Waiting for the server to record {w}; one give at a time.");
    }
    let free = free_to_give(state, item_id);
    if qty > free {
        return format!("You carry only {free} of that free to give.");
    }
    let Some(slot) = state.world.inventory_items.iter().flatten().find(|s| s.item_id == item_id).cloned() else {
        return "That is no longer in your backpack.".into();
    };
    if !state.chat.ws_client.as_ref().is_some_and(|c| c.is_connected()) {
        return "Not connected to the server.".into();
    }
    state.homes.fleet.outbox.push(FleetGive {
        give_id: format!("give-{:016x}", rand::random::<u64>()),
        store: store.entity_id,
        item_id: item_id.to_string(),
        name: slot.name.clone(),
        qty,
        wear: slot.wear,
        quality: slot.quality,
    });
    format!("Giving {} to the fleet...", humanity_core::amount::named(item_id, qty, &slot.name))
}

/// The `game_fleet_give` message for a held give, from the home `home` (sent again with the
/// same id after a reconnect; `creative` when it was given in Creative mode).
pub fn give_message(h: &FleetHeld, home: &str) -> serde_json::Value {
    serde_json::json!({
        "type": "game_fleet_give", "give_id": h.give_id, "home": home, "entity_id": h.store,
        "item_id": h.item_id, "quantity": h.qty, "creative": h.creative,
    })
}

/// Avatar > The fleet: the player's own ledger, and taking a meal or giving at a store.
pub fn draw_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::body_hint(ui, theme, INTRO);
    widgets::body_hint(ui, theme, POWER_NOTE);
    ui.add_space(theme.spacing_xs);
    let joined = state.world_people.copresence_active;
    // What the fleet has and your part in it, first (the stock table); the ledger's words under it.
    let ledger = state.homes.fleet.ledger.clone();
    let supply = state.servers.server_settings.as_ref().map(|s| s.fleet_supply_mode.clone()).or_else(|| ledger.as_ref().map(|l| l.supply.clone())).unwrap_or_default();
    draw_stock(ui, theme, &stock_kinds(), ledger.as_ref(), &supply);
    ui.add_space(theme.spacing_sm);
    if let Some(l) = state.homes.fleet.ledger.clone() {
        if !joined {
            // Kept from the last visit to this server's shared world (a switch to another
            // server forgets it, finding 16): say so, so old numbers never read as current.
            widgets::body_hint(ui, theme, "Your ledger on this server, as of your last visit to its shared world.");
        }
        // The server's settings, when this game has them, say the mode as it is NOW (an admin's
        // change reaches every connected app as `server_settings_state`); the ledger says it as
        // it was when the ledger was sent.
        let supply = state.servers.server_settings.as_ref().map_or_else(|| l.supply.clone(), |s| s.fleet_supply_mode.clone());
        draw_ledger(ui, theme, &l, &supply);
    } else if joined {
        widgets::body_hint(ui, theme, "Asking the server for your ledger...");
    } else {
        widgets::body_hint(ui, theme, "The ledger is kept by the server whose shared world you play in. Join one to see yours.");
    }
    if !joined {
        // Away from a server the mess hall's counter counts on this computer (increment 6).
        if let Some(m) = &state.homes.fleet.meals_here {
            widgets::body_hint(ui, theme, &meals_here_sentence(m));
        }
    }
    draw_held(ui, theme, state);
    if !joined {
        return;
    }
    ui.add_space(theme.spacing_sm);
    draw_actions(ui, theme, state);
    if !state.homes.fleet.status.is_empty() {
        ui.add_space(theme.spacing_xs);
        ui.label(RichText::new(state.homes.fleet.status.clone()).size(theme.font_size_small).color(theme.accent()));
    }
}

/// The ledger itself: the headline, the totals, power's share, the supply mode, each kind, the
/// newest lines.
fn draw_ledger(ui: &mut egui::Ui, theme: &Theme, l: &FleetLedger, supply: &str) {
    let color = match l.standing.as_str() {
        _ if standing_sentence(l).starts_with("Even") => theme.text_primary(),
        "black" => theme.success(),
        "red" => theme.danger(),
        _ => theme.text_primary(),
    };
    ui.label(RichText::new(standing_sentence(l)).size(theme.font_size_heading).strong().color(color));
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(format!("Used from the fleet: {}", credits(l.used))).color(theme.text_primary()));
        ui.add_space(theme.spacing_md);
        ui.label(RichText::new(format!("Given to the fleet: {}", credits(l.contributed))).color(theme.text_primary()));
    });
    let (power_used, power_given) = l.power_values();
    if power_used > 0.0 || power_given > 0.0 {
        ui.label(
            RichText::new(format!("Of which power: {} used, {} given back.", credits(power_used), credits(power_given)))
                .size(theme.font_size_small)
                .color(theme.text_secondary()),
        );
    }
    widgets::body_hint(ui, theme, supply_sentence(supply));
    // Each kind's amount and worth is the stock table's, above (draw_stock; a "By kind" table here
    // until 2026-12-19).
    if !l.recent.is_empty() {
        ui.add_space(theme.spacing_sm);
        widgets::subsection_label(ui, theme, "Newest lines");
        egui::Grid::new("fleet_recent").num_columns(4).spacing([theme.spacing_md, theme.spacing_xs]).show(ui, |ui| {
            for line in &l.recent {
                let used = line.direction == "used";
                ui.label(RichText::new(when_text(line.game_time, line.real_day)).size(theme.font_size_small).color(theme.text_muted()));
                ui.label(RichText::new(&line.label).size(theme.font_size_small).color(theme.text_primary()));
                ui.label(RichText::new(amount_text(line.quantity, &line.unit, &line.item_id, line.item_name.as_deref())).size(theme.font_size_small).color(theme.text_secondary()));
                let v = if used { format!("-{}", credits(line.value)) } else { format!("+{}", credits(line.value)) };
                ui.label(RichText::new(v).size(theme.font_size_small).color(if used { theme.danger() } else { theme.success() }));
                ui.end_row();
            }
        });
    }
}

/// The gives whose items are held for a server's answer: where those items are now.
fn draw_held(ui: &mut egui::Ui, theme: &Theme, state: &GuiState) {
    if state.homes.fleet.held.is_empty() {
        return;
    }
    ui.add_space(theme.spacing_xs);
    let here = &state.chat.connected_server_url;
    for h in &state.homes.fleet.held {
        let text = if &h.server == here {
            format!("Waiting for the server to record {}. They are out of your backpack; if the fleet refuses them, they come back.", humanity_core::amount::named(&h.item_id, h.qty, &h.name))
        } else {
            format!(
                "{} are held for the fleet of the server at {}. They are sent there when you next join its shared world, and come back to your backpack if it refuses them.",
                humanity_core::amount::named(&h.item_id, h.qty, &h.name),
                h.server
            )
        };
        ui.label(RichText::new(text).size(theme.font_size_small).color(theme.text_muted()));
    }
}

/// Taking a meal and giving, at the nearest fleet store.
fn draw_actions(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, "At a fleet store");
    let near = nearest_store(&state.homes.fleet).map(|(s, d)| (s.clone(), d));
    let in_reach = match &near {
        Some((s, d)) if out_of_reach_sentence(&state.homes.fleet, s, *d, "").is_none() => {
            widgets::body_hint(ui, theme, &format!("You are at {} ({:.1} m away).", s.name, d));
            Some(s.clone())
        }
        Some((s, _)) if state.homes.fleet.my_position.is_some_and(|me| !humanity_ship::moves::on_my_storey(me[1], s.position[1])) => {
            widgets::body_hint(ui, theme, &format!("The nearest fleet store is {}, on another floor. Go to its floor to take a meal or give.", s.name));
            None
        }
        Some((s, d)) => {
            widgets::body_hint(ui, theme, &format!("The nearest fleet store is {}, {:.0} m away. Walk within {} m of it to take a meal or give.", s.name, d, INTERACT_REACH_M));
            None
        }
        None => {
            widgets::body_hint(ui, theme, "No fleet store is known in this world yet.");
            None
        }
    };
    ui.horizontal_wrapped(|ui| {
        if widgets::Button::primary("Take a meal").disabled(in_reach.is_none()).tooltip("Eat one crew meal from the ship's stores, one a meal time. It is a line in your ledger.").show(ui, theme) {
            state.homes.fleet.status = match take_meal_at_nearest(state) {
                Ok(_) => "Asking for a meal...".into(),
                Err(why) => why,
            };
        }
        if widgets::Button::secondary("Refresh").tooltip("Ask the server for your ledger again.").show(ui, theme) {
            state.homes.fleet.status = if request_ledger(state) { String::new() } else { "Not connected to the server.".into() };
        }
    });

    // The give form: only what the backpack holds and the fleet has a price for.
    ui.add_space(theme.spacing_sm);
    let mut givable: Vec<(String, String, f64)> = Vec::new();
    for s in state.world.inventory_items.iter().flatten() {
        if let Some(p) = state.homes.fleet.prices.get(&s.item_id) {
            if !givable.iter().any(|(id, _, _)| *id == s.item_id) {
                givable.push((s.item_id.clone(), s.name.clone(), *p));
            }
        }
    }
    if givable.is_empty() {
        widgets::body_hint(ui, theme, "Nothing in your backpack has a price the fleet knows, so there is nothing to give yet.");
        return;
    }
    if !givable.iter().any(|(id, _, _)| *id == state.homes.fleet.give_item) {
        state.homes.fleet.give_item = givable[0].0.clone();
    }
    let free = free_to_give(state, &state.homes.fleet.give_item.clone());
    let picked = givable.iter().find(|(id, _, _)| *id == state.homes.fleet.give_item).cloned().unwrap_or_default();
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Give").color(theme.text_primary()));
        egui::ComboBox::from_id_salt("fleet_give_item").selected_text(picked.1.clone()).show_ui(ui, |ui| {
            for (id, name, _) in &givable {
                ui.selectable_value(&mut state.homes.fleet.give_item, id.clone(), name);
            }
        });
        let picked_id = state.homes.fleet.give_item.clone();
        widgets::amount_field(ui, &picked_id, &mut state.homes.fleet.give_qty, free);
        ui.label(RichText::new(tf("inventory.fleet_give_of", &[("amount", &humanity_core::amount::amount(&picked_id, free))])).color(theme.text_secondary()));
    });
    widgets::body_hint(ui, theme, &{
        // A material is valued by the kilogram, everything else each.
        let unit = humanity_core::amount::price_unit(&picked.0);
        tf(
            if unit == 1 { "inventory.fleet_values_each" } else { "inventory.fleet_values_kg" },
            &[
                ("item", &picked.1),
                ("price", &credits(picked.2 * f64::from(unit))),
                ("total", &credits(picked.2 * f64::from(state.homes.fleet.give_qty))),
                ("amount", &humanity_core::amount::amount(&picked.0, state.homes.fleet.give_qty)),
            ],
        )
    });
    if state.player.creative_mode {
        widgets::body_hint(
            ui,
            theme,
            "Creative mode is on: the fleet records what you give but does not count it, because Creative mode makes things \
             from nothing. Turn it off at the top of this page for your gifts to count.",
        );
    }
    let waiting = waiting_give(state);
    if widgets::Button::primary("Give to the fleet")
        .disabled(in_reach.is_none() || free == 0 || waiting.is_some())
        .tooltip("Hand these to the fleet's store. They leave your backpack at once and are given when the server records them; if it refuses, they come back.")
        .show(ui, theme)
    {
        let (item, qty) = (state.homes.fleet.give_item.clone(), state.homes.fleet.give_qty);
        state.homes.fleet.status = start_give(state, &item, qty);
    }
}

/// Server Settings > ADMIN > Fleet supply: the server setting `fleet_supply_mode`, and the
/// whole fleet's totals (called from `game_admin::draw_section`, inside the admin-gated
/// section; the relay checks the role again).
pub fn draw_admin(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::section_header(ui, theme, "Fleet supply");
    widgets::body_hint(
        ui,
        theme,
        "Whether the fleet's stores can run out in this server's shared world. Unlimited (the \
         default during early development): they never run out, no meal is ever refused, and each \
         player's ledger shows what they used and gave. Stocked (the realistic mode): the stores \
         hold only what the ship's farms put in, and an empty store means a missed meal, crew \
         included. A change applies at once and never touches anyone's ledger.",
    );
    ui.add_space(theme.spacing_sm);
    let current = state.servers.server_settings.as_ref().map(|s| s.fleet_supply_mode.clone());
    if let (Some(d), Some(c)) = (state.homes.fleet.admin_draft.as_ref(), current.as_ref()) {
        if d == c {
            state.homes.fleet.admin_draft = None;
        }
    }
    match &current {
        Some(c) => ui.label(RichText::new(format!("Now: {}", mode_name(c))).size(theme.font_size_small).color(theme.text_primary())),
        None => ui.label(RichText::new("Connect to a server to see its fleet's supply.").size(theme.font_size_small).color(theme.text_secondary())),
    };
    let chosen = state.homes.fleet.admin_draft.clone().or(current.clone()).unwrap_or_else(|| crate::relay::storage::DEFAULT_FLEET_SUPPLY_MODE.to_string());
    ui.horizontal_wrapped(|ui| {
        for mode in ["unlimited", "stocked"] {
            if ui.radio(chosen == mode, RichText::new(mode_name(mode)).color(theme.text_primary())).clicked() && chosen != mode {
                state.homes.fleet.admin_draft = Some(mode.to_string());
            }
        }
    });
    let differs = current.as_deref() != Some(chosen.as_str());
    ui.add_enabled_ui(differs, |ui| {
        if widgets::Button::primary("Apply to the fleet").tooltip("Run the fleet's stores this way, for every player, from now on.").show(ui, theme) {
            state.servers.game_admin_status = if send(state, &serde_json::json!({ "type": "server_settings_update", "fleet_supply_mode": chosen })) {
                format!("Asked the server to make the fleet {}.", chosen)
            } else {
                "Not connected to the server.".into()
            };
        }
    });
    ui.add_space(theme.spacing_sm);
    widgets::body_hint(ui, theme, TOTALS_NOTE);
    ui.horizontal_wrapped(|ui| {
        if widgets::Button::secondary("Show the fleet's totals").tooltip("Everything every player has used from the fleet and given it, summed. Names no one.").show(ui, theme) {
            if !send(state, &serde_json::json!({ "type": "game_fleet_totals_request" })) {
                state.servers.game_admin_status = "Not connected to the server.".into();
            }
        }
        if let Some(t) = state.homes.fleet.totals {
            ui.label(RichText::new(totals_sentence(&t)).size(theme.font_size_small).color(theme.text_primary()));
        }
    });
}

/// What the admin's totals do and do not hide (finding 9 of the 2026-10-04 review).
pub const TOTALS_NOTE: &str = "The fleet's totals are sums over every player with a ledger. They are shown only once at \
     least three players other than you have one, because with fewer, the totals minus your own lines would \
     be someone's own ledger. Even then, watching them change while you know who is online can hint at who did \
     what.";

/// "Unlimited" / "Stocked", as the control names them.
pub fn mode_name(mode: &str) -> &'static str {
    match mode {
        "stocked" => "Stocked (realistic: stores can run empty)",
        _ => "Unlimited (never runs out)",
    }
}

/// The fleet's totals in a sentence (or why they are held back).
pub fn totals_sentence(t: &FleetTotals) -> String {
    let who = if t.players == 1 { "1 player has".to_string() } else { format!("{} players have", t.players) };
    if t.withheld {
        return format!("{who} a ledger. The totals are shown once at least {} players other than you have one.", t.others_needed);
    }
    format!("{who} a ledger: {} used from the fleet, {} given to it.", credits(t.used), credits(t.contributed))
}

#[cfg(test)]
#[path = "fleet_ledger_tests.rs"]
pub(crate) mod tests;
