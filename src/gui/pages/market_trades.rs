//! Play's Market's trades: live trades against the connected relay, both people confirming (not escrow:
//! the relay holds nobody's items, TRADES MOVE ITEMS below says what guards them) (v0.756, closure ladder
//! rung 5; the Trade page, `pages/trade.rs`, until 2026-11-27, when it joined the Market page,
//! docs/design/page-audit-2026-11-24.md section 5 item 1; on Play's Market since 2026-12-20,
//! `game_market.rs`, when the game's trading left Life's Market). The relay stores the whole flow
//! (request, accept/reject, per-side item offers, dual confirm, cancel) and delivers state through
//! targeted `__trade_data__:` / `__trade_list__:` private wrappers that the relay pump routes into
//! GuiState.trades. Play's Market renders that live state ([`draw_band`] at its top, [`draw_open_trade`]
//! in place of its sell orders) and sends the typed WS
//! requests back - the round-trip is the truth, no local echo.
//!
//! TRADES MOVE ITEMS (2026-09-29). An offer line names an item you carry (typed
//! by name or id, resolved against your backpack, refused otherwise) and carries
//! its items.csv id, wear and grade. Confirm waits until you carry everything you
//! offered. When the relay completes the trade, each player's own game hands over
//! its side: what you offered leaves your backpack, what they offered arrives
//! (`settle_completed`). The relay holds no inventories yet, so it cannot keep the
//! items in escrow; the confirm check is the guard.
//!
//! NOBODY IS CHEATED BY A TRADE (2026-12-23; docs/design/game-modes.md, "No stealing"). The relay takes no line that
//! is not an item (handlers/trade_offers.rs). What the other person offers is shown with its wear, grade and state, as
//! it will arrive ([`state_words`]); one this game does not know cannot reach you, so such a trade cannot be confirmed.
//! A confirmation says which offers it is for and counts for no others, and Confirm waits a moment after theirs has
//! changed (`LOOK_AGAIN_S`), so nobody changes it under your finger.
//!
//! WITH THE PAGE CLOSED (2026-10-02). Everything that makes a trade actually
//! happen now runs from the relay pump every frame, not from this page:
//! `route_trade_frame` takes the trade wrappers (which arrive as `system` frames,
//! the relay's conversion of every targeted message; the client used to look for
//! them only under `private` and so never listed or settled a trade), and `tick`
//! fetches the trade list on every connect and withdraws a confirmation whose
//! offered items have since left the backpack. Which trades are settled is saved
//! with the backpack (`TradeSettlements`), so a trade that completed while this
//! game was closed settles at the next connect, once.
//!
//! AFTER A SAVE LOAD (2026-10-02, review blocker). The relay connects at the
//! title screen, so a trade can settle into the home loaded at startup before the
//! player clicks Play; Play then loads a save from disk (`launcher_pending_load`
//! in lib.rs, `save_load::apply_save_to_world`), which puts back the backpack
//! AND the settled set from before the trade. `tick` therefore settles, every
//! frame, any completed trade in hand that the loaded backpack has not settled,
//! so the trade lands once in the world that will actually be saved. Settling at
//! the menu is not held back: a player who never clicks Play keeps that world,
//! and the periodic save writes it.

use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::widgets::Hint;
use crate::gui::{GuiItemSlot, GuiState, GuiTrade, GuiTradeItem};
use humanity_core::i18n::{t, t_marked, tf, tn};
use humanity_systems::inventory::{Inventory, ItemRegistry, TradeSettlements, TransferOp};
use egui::{Color32, RichText, ScrollArea, Vec2};

/// Colour for a relay trade status string.
fn status_color(theme: &Theme, status: &str) -> Color32 {
    match status {
        "pending" => theme.warning(),
        "active" => Theme::c32(&theme.info),
        "completed" => theme.success(),
        _ => theme.danger(), // cancelled / rejected
    }
}

/// Short display for the other party's key.
fn key_label(key: &str) -> String {
    if key.len() > 10 {
        format!("{}...", humanity_core::text::prefix(&key, 10))
    } else {
        key.to_string()
    }
}

/// An offered item's name in this game's own words and language: its id's, when this game knows the
/// item, else what the offer calls it (2026-12-22: the name travels in the sender's language).
fn item_words<'a>(items: &'a ItemRegistry, item: &'a GuiTradeItem) -> &'a str {
    item.reference_id.as_ref().and_then(|id| items.items.get(id)).map_or(item.name.as_str(), |known| known.name.as_str())
}

/// What is to be known of an offered item before you take it.
fn state_words(state: &GuiState, item: &GuiTradeItem) -> Option<String> {
    how_it_is(state, item.reference_id.as_deref()?, item.wear, item.quality)
}

/// How an item is: a worn tool's uses, its grade, how a dish or a jar is. Read by whoever is about to have it, in a trade
/// or from the floor (engine/giving.rs).
pub(crate) fn how_it_is(state: &GuiState, id: &str, wear: u32, quality: u8) -> Option<String> {
    let known = state.prefs.item_registry.items.get(id)?;
    let grades = &state.world_dev.quality_levels;
    let full = grades.durability(known.durability, quality);
    let left = full.saturating_sub(wear);
    let uses = (full > 0).then(|| tf("market.trades.uses_left", &[("left", &left), ("full", &full)]));
    let grade = grades.name(humanity_systems::cooking::craft_grade(id, quality)).map(str::to_string);
    let dish = super::cooking_panel::dish_words(id, quality);
    let kept = super::preserving_panel::state_words(id, quality).map(|(words, _)| words);
    let all: Vec<String> = [uses, grade, dish, kept].into_iter().flatten().collect();
    (!all.is_empty()).then(|| all.join(t("common.list_separator")))
}

/// One line of an offer, as it will arrive.
fn offered_words(state: &GuiState, item: &GuiTradeItem) -> String {
    let id = item.reference_id.as_deref().unwrap_or_default();
    let line = tf("market.trades.item_line", &[("name", &item_words(&state.prefs.item_registry, item)), ("n", &humanity_core::amount::badge(id, item.quantity))]);
    match state_words(state, item) {
        Some(how) => tf("market.trades.item_line_state", &[("item", &line), ("state", &how)]),
        None => line,
    }
}

/// How long after their offer changed Confirm waits, seconds (a judgement: long enough to look, short enough to bear).
const LOOK_AGAIN_S: f64 = 3.0;

/// Why the trade cannot be confirmed yet for what THEY offer, or None: it changed `since_s` ago, or this game does not
/// know an item in it, so it could not arrive.
fn theirs_not_ready(state: &GuiState, theirs: &[GuiTradeItem], since_s: f64) -> Option<String> {
    let known = |i: &GuiTradeItem| i.reference_id.as_ref().is_some_and(|id| state.prefs.item_registry.items.contains_key(id));
    if let Some(i) = theirs.iter().find(|i| !known(i)) {
        return Some(tf("market.trades.item_unknown", &[("name", &i.name)]));
    }
    (since_s < LOOK_AGAIN_S).then(|| t("market.trades.offer_changed").to_string())
}

/// One line of my offer draft (2026-09-29): the carried item it names (its
/// items.csv id, display name, and the stack's wear and grade) and the quantity
/// text.
#[derive(Debug, Clone, Default, PartialEq)]
struct OfferLine {
    item_id: String,
    name: String,
    qty: String,
    wear: u32,
    quality: u8,
}

impl OfferLine {
    fn from_item(i: &GuiTradeItem) -> Self {
        Self {
            item_id: i.reference_id.clone().unwrap_or_default(),
            name: i.name.clone(),
            qty: humanity_core::amount::exact(i.reference_id.as_deref().unwrap_or_default(), i.quantity),
            wear: i.wear,
            quality: i.quality,
        }
    }

    /// The relay's TradeItem shape; the id, wear and grade ride along.
    fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "item_type": "item",
            "name": self.name.trim(),
            "quantity": humanity_core::amount::parse(&self.item_id, &self.qty).unwrap_or(1),
            "reference_id": self.item_id,
            "wear": self.wear,
            "quality": self.quality,
        })
    }
}

/// The carried stack a typed offer means: an item id or a name, ignoring case.
/// None when nothing in the backpack matches.
fn resolve_carried(inv: &[Option<GuiItemSlot>], typed: &str) -> Option<GuiItemSlot> {
    let t = typed.trim();
    if t.is_empty() {
        return None;
    }
    inv.iter().flatten().find(|s| s.item_id.eq_ignore_ascii_case(t) || s.name.eq_ignore_ascii_case(t)).cloned()
}

/// How many of an item the backpack holds, across all its stacks.
fn carried_count(inv: &[Option<GuiItemSlot>], item_id: &str) -> u32 {
    inv.iter().flatten().filter(|s| s.item_id == item_id).map(|s| s.quantity).sum()
}

/// Why this offer cannot be confirmed yet, or None when the backpack holds all
/// of it. Lines of the same item are added up before counting.
fn offer_shortfall(inv: &[Option<GuiItemSlot>], offer: &[GuiTradeItem]) -> Option<String> {
    let mut wanted: Vec<(&str, &str, u32)> = Vec::new();
    for i in offer {
        let Some(id) = i.reference_id.as_deref() else { continue };
        match wanted.iter_mut().find(|w| w.0 == id) {
            Some(w) => w.2 += i.quantity,
            None => wanted.push((id, &i.name, i.quantity)),
        }
    }
    wanted.into_iter().find_map(|(id, name, q)| {
        let have = carried_count(inv, id);
        (have < q).then(|| tf("market.trades.carry_short", &[("offer", &humanity_core::amount::named(id, q, name)), ("have", &humanity_core::amount::amount(id, have))]))
    })
}

/// One offer line in the relay's TradeItem shape, every field kept, so a
/// re-sent offer is the same offer (2026-10-02, the confirm guard).
fn item_json(i: &GuiTradeItem) -> serde_json::Value {
    let mut v = serde_json::json!({
        "item_type": i.item_type,
        "name": i.name,
        "quantity": i.quantity,
        "description": i.description,
    });
    if let Some(id) = &i.reference_id {
        v["reference_id"] = serde_json::json!(id);
        v["wear"] = serde_json::json!(i.wear);
        v["quality"] = serde_json::json!(i.quality);
    }
    v
}

/// My side of a trade: (what I offer, whether I confirmed). None when I am
/// not a party to it.
fn my_side<'a>(t: &'a GuiTrade, me: &str) -> Option<(&'a [GuiTradeItem], bool)> {
    if me.is_empty() {
        None
    } else if t.initiator_key == me {
        Some((&t.initiator_items, t.initiator_confirmed))
    } else if t.recipient_key == me {
        Some((&t.recipient_items, t.recipient_confirmed))
    } else {
        None
    }
}

/// How many of `item_id` I have promised in active trades I confirmed
/// (2026-10-04, the fleet ledger's review, finding 1): those are spoken for, so
/// they are not free to give to the fleet as well. Once both players confirm, the
/// other player's game hands them over whether or not they are still here.
pub(crate) fn promised_to_trades(gs: &GuiState, item_id: &str) -> u32 {
    gs.market.trades
        .iter()
        .filter(|t| t.status == "active")
        .filter_map(|t| my_side(t, &gs.profile.profile_public_key))
        .filter(|(_, confirmed)| *confirmed)
        .flat_map(|(mine, _)| mine.iter())
        .filter(|i| i.reference_id.as_deref() == Some(item_id))
        .map(|i| i.quantity)
        .sum()
}

/// Confirmations to withdraw (2026-10-02): every active trade I confirmed whose
/// offered items the backpack no longer covers, as (trade id, the
/// `trade_update_items` message re-sending the same offer, the line to show).
///
/// WHY re-send the offer: the relay clears BOTH confirmations on any item
/// update, so this is the one request that un-confirms. Before it, Confirm was
/// checked once, when clicked; afterwards the player could drop, use or store
/// the items, the trade still completed, and the other player received items
/// this player never lost. This only narrows the gap: two confirmations can
/// still land before this game notices, and true escrow needs the server to
/// hold the inventories (it holds none yet).
fn withdrawals(gs: &GuiState) -> Vec<(String, String, String)> {
    gs.market.trades
        .iter()
        .filter(|t| t.status == "active")
        .filter_map(|t| {
            let (mine, confirmed) = my_side(t, &gs.profile.profile_public_key)?;
            if !confirmed {
                return None;
            }
            let why = offer_shortfall(&gs.world.inventory_items, mine)?;
            let items: Vec<serde_json::Value> = mine.iter().map(item_json).collect();
            let msg = serde_json::json!({"type": "trade_update_items", "trade_id": t.id, "items": items});
            let line = humanity_core::i18n::sentences(&[&why, humanity_core::i18n::t("market.trades.confirm_withdrawn")]);
            Some((t.id.clone(), msg.to_string(), line))
        })
        .collect()
}

/// Withdraw my confirmation on every trade whose offered items have left the
/// backpack, once per confirmation: the id is remembered until the relay's
/// answer shows me unconfirmed, so the request is not re-sent every frame.
fn guard_confirmed_offers(gs: &mut GuiState) {
    let wanted = withdrawals(gs);
    let still_confirmed: Vec<String> = gs
        .market.trades
        .iter()
        .filter(|t| t.status == "active" && my_side(t, &gs.profile.profile_public_key).is_some_and(|(_, c)| c))
        .map(|t| t.id.clone())
        .collect();
    with_state(|ts| ts.withdrawn.retain(|id| still_confirmed.contains(id)));
    for (id, msg, line) in wanted {
        if with_state(|ts| ts.withdrawn.insert(id)) {
            if let Some(ws) = &gs.chat.ws_client {
                ws.send(&msg);
            }
            // As a notice too (2026-10-02): `trade_status` shows only on the
            // Market (the Trade page then), which is usually closed when the backpack changes.
            gs.shell.pending_notices.push(line.clone());
            gs.market.trade_status = line;
        }
    }
}

/// Whether to ask for my trade list now (2026-10-02): once per identified
/// connection, whether or not the Trade page is ever opened, so a trade that
/// completed while this game was closed or offline reaches it and settles.
/// `synced` re-arms whenever the link is not identified (a drop, a reconnect).
fn list_request_due(synced: &mut bool, identified: bool) -> bool {
    if !identified {
        *synced = false;
        return false;
    }
    !std::mem::replace(synced, true)
}

/// Whether to send the automatic list request now (`list_request_due`),
/// remembering while it is unanswered (2026-10-02) so that a server without
/// the game feature can have its refusal of it kept out of chat
/// (`refuses_auto_list`). Forgotten whenever the link is not identified.
fn auto_list_due(synced: &mut bool, identified: bool) -> bool {
    let due = list_request_due(synced, identified);
    with_state(|ts| ts.auto_list_pending = due || (identified && ts.auto_list_pending));
    due
}

/// The start of the relay's refusal when its owner switched the `game`
/// feature off (the capability gate in relay.rs: "This server has 'game'
/// disabled (...)"). Trades belong to `game` (relay::features).
fn game_off_prefix() -> String {
    format!("This server has '{}' disabled", crate::relay::features::Feature::Game.key())
}

/// True when `msg` is that refusal answering the automatic list request
/// (2026-10-02, review should-fix). `tick` asks on every connect, so on a
/// server without the game this refusal was printed into chat each time. Only
/// the one answer is taken: the relay answers a socket's requests in order, so
/// a later refusal (of something the player did) still reaches chat.
fn refuses_auto_list(msg: &str) -> bool {
    msg.starts_with(&game_off_prefix()) && with_state(|ts| std::mem::take(&mut ts.auto_list_pending))
}

/// Completed trades in hand that the player's backpack has not settled
/// (2026-10-02). Normally none: route_trade_frame settles each one as it
/// arrives. A save load is what makes one: it puts back the backpack and
/// the settled set of a save written before the trade settled.
fn unsettled(gs: &GuiState, world: &hecs::World) -> Vec<String> {
    let mut done = gs.market.trades.iter().filter(|t| t.status == "completed").peekable();
    if done.peek().is_none() {
        return Vec::new();
    }
    let Some(player) = player_entity(world) else {
        return Vec::new();
    };
    let ts = world.get::<&TradeSettlements>(player).ok();
    done.filter(|t| ts.as_ref().map_or(true, |ts| !ts.knows(&t.id))).map(|t| t.id.clone()).collect()
}

/// The trade work that must run with the Trade page closed, once a frame
/// from the relay pump (`engine::frame_ws_poll`): fetch the trade list on
/// every connect, withdraw confirmations the backpack no longer covers, and
/// settle into the loaded backpack any completed trade a save load undid.
pub(crate) fn tick(gs: &mut GuiState, world: &mut hecs::World, known: impl Fn(&str) -> bool) {
    // ws_identified, not just connected: the relay answers a trade list only
    // on a socket bound to my key (after the identify challenge).
    let identified = gs.chat.ws_identified && gs.chat.ws_client.as_ref().is_some_and(|c| c.is_connected());
    if auto_list_due(&mut gs.market.trades_synced, identified) {
        if let Some(ws) = &gs.chat.ws_client {
            ws.send(&serde_json::json!({"type": "trade_list_request"}).to_string());
        }
    }
    if identified {
        guard_confirmed_offers(gs);
    }
    // Not gated on the link: the records in hand are the relay's own, and a
    // save load can happen offline too.
    let ids = unsettled(gs, world);
    if !ids.is_empty() {
        settle_and_report(gs, world, &ids, &known, true);
    }
}

/// The backpack moves a completed trade makes for me: what I offered goes out,
/// what they offered comes in, with the offered wear and grade. A line with no
/// item id, or naming an item this game does not know (`known` says no), cannot
/// move and is counted instead.
fn trade_transfers(t: &GuiTrade, my_key: &str, known: impl Fn(&str) -> bool) -> (Vec<TransferOp>, usize) {
    let (give, get) = if t.initiator_key == my_key {
        (&t.initiator_items, &t.recipient_items)
    } else if t.recipient_key == my_key {
        (&t.recipient_items, &t.initiator_items)
    } else {
        return (Vec::new(), 0);
    };
    let mut ops = Vec::new();
    let mut unmovable = 0;
    for (items, add) in [(give, false), (get, true)] {
        for i in items {
            match i.reference_id.as_deref() {
                Some(id) if i.quantity > 0 && (!add || known(id)) => ops.push(TransferOp {
                    item_id: id.to_string(),
                    qty: i.quantity,
                    add,
                    wear: i.wear,
                    quality: i.quality,
                    // A trade carries no food's age (the relay's trade items have none), so
                    // food from a trade arrives fresh (2026-10-04, first-hour audit S6).
                    age_s: 0.0,
                }),
                _ => unmovable += 1,
            }
        }
    }
    (ops, unmovable)
}

/// The player a trade settles into: the first entity with a backpack and
/// player control, the one the InventorySystem applies transfers to.
fn player_entity(world: &hecs::World) -> Option<hecs::Entity> {
    world
        .query::<(hecs::Entity, (&Inventory, &humanity_core::ecs::components::Controllable))>()
        .iter()
        .next()
        .map(|(e, _)| e)
}

/// What settling one trade moved (2026-10-02): the counts behind the line the
/// player is shown, kept as numbers so several trades can share one line.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Moved {
    /// Items that leave my backpack.
    pub(crate) gave: u32,
    /// Items that arrive in it.
    pub(crate) got: u32,
    /// Items I offered that had already left the backpack (not taken).
    pub(crate) short: u32,
    /// Lines that cannot move: an item this game lacks.
    pub(crate) unmovable: usize,
}

impl Moved {
    /// Nothing moved and no missing item to own up to.
    fn is_empty(&self) -> bool {
        self.gave == 0 && self.got == 0 && self.short == 0
    }

    fn plus(self, o: Moved) -> Moved {
        Moved {
            gave: self.gave + o.gave,
            got: self.got + o.got,
            short: self.short + o.short,
            unmovable: self.unmovable + o.unmovable,
        }
    }

    /// The line for the player, for `trades` trades completed at once.
    fn line(&self, trades: i64) -> String {
        let count = |n: u32| tn("market.trades.settled.items", n.into(), &[]);
        let mut said = tn("market.trades.settled.moved", trades, &[("gave", &count(self.gave)), ("got", &count(self.got))]);
        let mut add = |more: String| said = tf("common.two_sentences", &[("first", &said), ("second", &more)]);
        if self.short > 0 {
            add(tn("market.trades.settled.short", self.short.into(), &[]));
        }
        if self.unmovable > 0 {
            add(tn("market.trades.settled.unmovable", self.unmovable as i64, &[]));
        }
        said
    }
}

/// Settle a completed trade in this game, once per trade (2026-09-29): queue the
/// backpack moves on the player's `TradeSettlements` (the InventorySystem
/// applies them and marks the trade settled on its next tick; what does not fit
/// goes to Home storage and says so) and return what moves. None when there is
/// nothing to do yet: already settled or queued, the record is not here or not
/// completed, or I am not a party to it (an unset key must not mark a trade
/// settled with nothing moved). Each of those settles later, when the completed
/// record arrives again (every connect asks for the list) or `tick` finds it.
///
/// HONEST REPORT (2026-10-02): what I offered is checked against the backpack
/// as it is NOW, less what is already queued to leave it, and only that is
/// taken. The relay holds no inventories, so it cannot hold offered items in
/// escrow, and the other player receives the full offer in their own game
/// either way; the line says so instead of claiming items left that were not
/// there. The confirm guard (`guard_confirmed_offers`) makes this rare.
///
/// "NOW" is the player's own `Inventory` (2026-10-02, round 2), not the
/// GUI's copy of it: that copy is refreshed once a frame, so right after a
/// save load put back an older backpack it still showed the one before.
pub(crate) fn settle_completed(
    gs: &GuiState,
    world: &mut hecs::World,
    trade_id: &str,
    known: impl Fn(&str) -> bool,
) -> Option<Moved> {
    let t = gs.market.trades.iter().find(|t| t.id == trade_id && t.status == "completed")?;
    my_side(t, &gs.profile.profile_public_key)?;
    let player = player_entity(world)?;
    if world.get::<&TradeSettlements>(player).is_err() {
        world.insert_one(player, TradeSettlements::default()).ok()?;
    }
    let mut ts = world.get::<&mut TradeSettlements>(player).ok()?;
    if ts.knows(trade_id) {
        return None;
    }
    let inv = world.get::<&Inventory>(player).ok()?;
    let (mut ops, unmovable) = trade_transfers(t, &gs.profile.profile_public_key, known);
    // Removals already on their way out of the backpack (an earlier trade, a
    // move to storage this frame) are not there to give twice.
    let leaving = |id: &str| -> u32 {
        let queued = ts.pending.iter().flat_map(|(_, m)| m.iter());
        queued
            .chain(gs.acting.pending_inventory_transfers.iter())
            .filter(|o| !o.add && o.item_id == id)
            .map(|o| o.qty)
            .sum()
    };
    let mut short = 0;
    for i in 0..ops.len() {
        if ops[i].add {
            continue;
        }
        let claimed: u32 = ops[..i].iter().filter(|o| !o.add && o.item_id == ops[i].item_id).map(|o| o.qty).sum();
        let have = inv.count_item(&ops[i].item_id).saturating_sub(leaving(&ops[i].item_id) + claimed);
        let take = ops[i].qty.min(have);
        short += humanity_core::amount::things(&ops[i].item_id, ops[i].qty - take);
        ops[i].qty = take;
    }
    ops.retain(|o| o.qty > 0);
    let things = |o: &TransferOp| humanity_core::amount::things(&o.item_id, o.qty);
    let moved = Moved {
        gave: ops.iter().filter(|o| !o.add).map(things).sum(),
        got: ops.iter().filter(|o| o.add).map(things).sum(),
        short,
        unmovable,
    };
    ts.pending.push((trade_id.to_string(), ops));
    Some(moved)
}

/// Settle these trades if they are ready and tell the player, on the Trade
/// page and as a notice, since the page is usually closed when a trade
/// completes.
///
/// ONE NOTICE PER BATCH (2026-10-02, round 2). `catch_up` marks trades that
/// came in bulk (the list fetched on connect, or `tick` after a save load):
/// they share one line, and a trade that moved nothing is left out of it. One
/// notice per trade pushed everything else off the toast stack, which keeps
/// only a few. A trade settled AGAIN after a save load (the load put back a
/// backpack from before it) was reported the first time, so it settles
/// quietly; otherwise Play would announce every trade a second time.
fn settle_and_report(
    gs: &mut GuiState,
    world: &mut hecs::World,
    ids: &[String],
    known: &dyn Fn(&str) -> bool,
    catch_up: bool,
) {
    let (mut sum, mut trades) = (Moved::default(), 0);
    for id in ids {
        let Some(m) = settle_completed(gs, world, id, known) else { continue };
        if !with_state(|ts| ts.reported.insert(id.clone())) {
            log::info!("Trade {id} settled again: a save load put back a backpack from before it");
            continue;
        }
        if catch_up && m.is_empty() {
            continue;
        }
        sum = sum.plus(m);
        trades += 1;
    }
    if trades == 0 {
        return;
    }
    let msg = sum.line(trades);
    gs.market.trade_status = msg.clone();
    gs.shell.pending_notices.push(msg);
}

/// Route one relay frame that carries a trade wrapper; true when it was one
/// (handled: the pump must keep it out of chat). Both the `system` and the
/// `private` arm of the pump call this (`engine::frame_ws_poll`).
///
/// WHY `system` (2026-10-02): the relay converts every targeted Private
/// message into a `system` frame before sending it (the broadcast loop in
/// relay.rs), so `{"type":"system","message":"__trade_data__:..."}` is what
/// the client receives. These branches used to sit only under `private`, which
/// never arrives: the desktop Trade page never listed a trade, no completed
/// trade moved an item, and the raw wrappers were printed into chat.
///
/// A completed trade settles whichever wrapper brings its record: the trade's
/// own update, any element of the list (a trade that completed while this game
/// was closed or offline; the completion notice is sent only once), or the
/// completion notice. Settling is idempotent, so all three may arrive.
pub(crate) fn route_trade_frame(
    gs: &mut GuiState,
    world: &mut hecs::World,
    known: impl Fn(&str) -> bool,
    frame: &serde_json::Value,
) -> bool {
    if !matches!(frame.get("type").and_then(|t| t.as_str()), Some("system" | "private")) {
        return false;
    }
    let Some(msg) = frame.get("message").and_then(|m| m.as_str()) else {
        return false;
    };
    if refuses_auto_list(msg) {
        log::info!("Trades: this server does not host the game, so it keeps no trades");
        return true;
    }
    let parse = |p: &str| serde_json::from_str::<serde_json::Value>(p).ok();
    if let Some(payload) = msg.strip_prefix("__trade_data__:") {
        if let Some(t) = parse(payload).as_ref().and_then(|v| v.get("trade")) {
            let gt = GuiTrade::from_relay_json(t);
            // A request from someone we blocked is never listed and never answered (step C).
            if crate::engine::block::hides_trade(gs, &gt) {
                return true;
            }
            let id = gt.id.clone();
            match gs.market.trades.iter_mut().find(|x| x.id == gt.id) {
                Some(slot) => *slot = gt,
                None => gs.market.trades.insert(0, gt),
            }
            settle_and_report(gs, world, &[id], &known, false);
        }
        return true;
    }
    if let Some(payload) = msg.strip_prefix("__trade_list__:") {
        with_state(|ts| ts.auto_list_pending = false);
        if let Some(arr) = parse(payload).as_ref().and_then(|v| v.get("trades")).and_then(|x| x.as_array()) {
            let listed: Vec<GuiTrade> = arr.iter().map(GuiTrade::from_relay_json).filter(|t| !crate::engine::block::hides_trade(gs, t)).collect();
            gs.market.trades = listed;
            let done: Vec<String> = gs.market.trades.iter().filter(|t| t.status == "completed").map(|t| t.id.clone()).collect();
            settle_and_report(gs, world, &done, &known, true);
        }
        return true;
    }
    if let Some(payload) = msg.strip_prefix("__trade_complete__:") {
        let v = parse(payload);
        if let Some(tid) = v.as_ref().and_then(|v| v.get("trade_id")).and_then(|x| x.as_str()) {
            match gs.market.trades.iter_mut().find(|x| x.id == tid) {
                Some(t) => {
                    t.status = "completed".to_string();
                    settle_and_report(gs, world, &[tid.to_string()], &known, false);
                }
                // Its record is not here: fetch the list, and the completed
                // record settles when it lands (it used to say "nothing moved"
                // and mark the trade settled for good).
                None => {
                    if let Some(ws) = &gs.chat.ws_client {
                        ws.send(&serde_json::json!({"type": "trade_list_request"}).to_string());
                    }
                }
            }
        }
        return true;
    }
    false
}

/// The Market's trades state (2026-11-27; the Trade page's `TradePageState` until that page joined
/// the Market): which trade is open, who a request just went to, and the form drafts. The live
/// trade data itself lives in GuiState (bridged from the relay), never here.
struct TradesState {
    /// The open trade by ID (broadcasts reorder the vector). While one is open Play's Market draws
    /// it in place of the sell orders ([`draw_open_trade`]).
    selected: Option<String>,
    /// The person a request just went to (their key): the trade the relay sends back
    /// for it opens by itself ([`open_when_it_arrives`]), so the person sees where it went.
    open_next_with: Option<String>,
    show_new: bool,
    new_recipient: String,
    new_message: String,
    /// My-side offer draft rows, seeded from the selected trade's current
    /// items; `draft_for` says which trade.
    draft_items: Vec<OfferLine>,
    draft_for: String,
    /// What the other side of the open trade offers, and when it last changed under your eyes (egui's clock).
    theirs: (Vec<GuiTradeItem>, f64),
    new_item_name: String,
    new_item_qty: String,
    /// Trades whose confirmation `guard_confirmed_offers` has withdrawn and
    /// the relay has not yet answered (2026-10-02). Which trades are SETTLED
    /// no longer lives here: it is saved with the backpack (TradeSettlements).
    withdrawn: std::collections::HashSet<String>,
    /// The automatic list request is out and unanswered (`auto_list_due`).
    auto_list_pending: bool,
    /// Trades already announced this run (`settle_and_report`), so one settled
    /// again after a save load is not announced twice.
    reported: std::collections::HashSet<String>,
}

impl Default for TradesState {
    fn default() -> Self {
        Self {
            selected: None,
            open_next_with: None,
            show_new: false,
            new_recipient: String::new(),
            new_message: String::new(),
            draft_items: Vec::new(),
            draft_for: String::new(),
            theirs: (Vec::new(), f64::NEG_INFINITY),
            new_item_name: String::new(),
            new_item_qty: "1".to_string(),
            withdrawn: std::collections::HashSet::new(),
            auto_list_pending: false,
            reported: std::collections::HashSet::new(),
        }
    }
}

fn with_state<R>(f: impl FnOnce(&mut TradesState) -> R) -> R {
    use std::cell::RefCell;
    thread_local! {
        static STATE: RefCell<TradesState> = RefCell::new(TradesState::default());
    }
    STATE.with(|s| f(&mut s.borrow_mut()))
}

// ── Play's Market's trades (2026-11-27; Play's since 2026-12-20) ──────────────────────────────
//
// The Trade page joined the Market by the flow a person follows (operator, 2026-11-24: "Let's go
// with Market."; and, about another merge, 2026-11-27: "How do you propose combining it without
// just adding 3 tabs?"), and on 2026-12-20 the game's trading became Play's Market (the operator:
// "I feel like we should incorporate the market already. That way we can start testing trading
// between players."). Your trades in progress sit at its top, where you see them first
// ([`draw_band`]); a trade starts with a person from the one Trade with someone button; a finished
// trade drops into your trade history under the band; an open trade takes the place of the sell
// orders until Back ([`draw_open_trade`]). The offer on a listing went with the listings: a trade
// moves game items, and a real listing is not one.

/// A trade still under way: asked (pending) or being offered on (active). Every other status
/// (completed, cancelled, rejected) is finished and belongs in the history.
pub(crate) fn in_progress(tr: &GuiTrade) -> bool {
    tr.status == "pending" || tr.status == "active"
}

/// The other party to a trade, from `me`'s side.
fn partner<'a>(tr: &'a GuiTrade, me: &str) -> &'a str {
    if tr.initiator_key == me {
        &tr.recipient_key
    } else {
        &tr.initiator_key
    }
}

/// Where a trade stands, in words from my side.
fn status_words(tr: &GuiTrade, me: &str) -> &'static str {
    match tr.status.as_str() {
        "pending" if tr.initiator_key == me => t("market.trades.status_waiting_them"),
        "pending" => t("market.trades.status_asked_you"),
        "active" => t("market.trades.status_active"),
        "completed" => t("market.trades.status_completed"),
        "rejected" => t("market.trades.status_rejected"),
        _ => t("market.trades.status_cancelled"),
    }
}

/// What each side offers, counted from my side: (I give, I get).
fn counts(tr: &GuiTrade, me: &str) -> (usize, usize) {
    if tr.initiator_key == me {
        (tr.initiator_items.len(), tr.recipient_items.len())
    } else {
        (tr.recipient_items.len(), tr.initiator_items.len())
    }
}

/// Open a trade: Play's Market draws it in place of the sell orders until Back.
pub(crate) fn open(id: &str) {
    with_state(|ts| ts.selected = Some(id.to_string()));
}

/// Ask `target` to trade, with `note`. The target's friendship pass rides along when we hold one,
/// so a friend's request is not a stranger's knock and its note is kept whole (passes v2,
/// engine/dm.rs). False, with the reason in `trade_status`, when nothing was sent.
fn send_request(gs: &mut GuiState, target: &str, note: &str) -> bool {
    let target = target.trim().to_string();
    if target.is_empty() {
        return false;
    }
    if crate::engine::warnings::holds_own_phrase(gs, &[note]) {
        gs.market.trade_status = crate::net::warnings::guard_line().to_string(); // step F's guard
        return false;
    }
    let connected = gs.chat.ws_client.as_ref().is_some_and(|c| c.is_connected());
    if !connected {
        gs.market.trade_status = t("market.trades.needs_server").to_string();
        return false;
    }
    let mut req = serde_json::json!({
        "type": "trade_request",
        "target_key": target,
        "message": note.trim(),
    });
    if let Some(pass) = crate::engine::dm::pass_for(gs, &target) {
        req["friend_cert"] = serde_json::Value::String(pass);
    }
    if let Some(ws) = &gs.chat.ws_client {
        ws.send(&req.to_string());
    }
    with_state(|ts| ts.open_next_with = Some(target));
    true
}

/// Ask the person with `key` to trade, from outside this page: it opens on Play's Market, or says there why nothing was sent.
pub(crate) fn ask_person(gs: &mut GuiState, key: &str) {
    if send_request(gs, key, "") {
        gs.market.trade_status = t("market.trades.sent").to_string();
    }
    gs.go(crate::gui::GuiPage::GameMarket, crate::gui::How::From);
}

/// The trade an offer or a request just asked for opens as soon as the relay sends it back: the
/// first pending trade I started with that person.
fn open_when_it_arrives(gs: &GuiState) {
    let me = gs.profile.profile_public_key.as_str();
    with_state(|ts| {
        let Some(who) = ts.open_next_with.as_deref() else { return };
        if let Some(tr) = gs.market.trades.iter().find(|tr| tr.status == "pending" && tr.initiator_key == me && tr.recipient_key == who) {
            ts.selected = Some(tr.id.clone());
            ts.open_next_with = None;
        }
    });
}

fn send_frame(gs: &GuiState, frame: serde_json::Value) {
    if let Some(ws) = &gs.chat.ws_client {
        ws.send(&frame.to_string());
    }
}

/// THE TOP OF THE MARKET: your trades in progress, where you see them first; the one clear button
/// that starts a trade with a person; and your finished trades folded into a history beneath.
/// The trade list itself is fetched on every connect by `tick`, page open or not.
pub(crate) fn draw_band(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    open_when_it_arrives(state);
    let connected = state.chat.ws_client.as_ref().is_some_and(|c| c.is_connected());
    let me = state.profile.profile_public_key.clone();
    let (live, done): (Vec<GuiTrade>, Vec<GuiTrade>) = state.market.trades.iter().cloned().partition(in_progress);

    ui.horizontal(|ui| {
        ui.label(RichText::new(t("market.trades.title")).size(theme.font_size_heading).color(theme.text_primary()));
        if !live.is_empty() {
            widgets::badge_sm(ui, theme, &live.len().to_string(), theme.accent());
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::Button::primary(t("market.trades.start")).hint("market.trades.start_hint").show(ui, theme) {
                with_state(|ts| ts.show_new = !ts.show_new);
            }
            if connected && widgets::Button::secondary(t("common.refresh")).hint("market.trades.refresh_hint").show(ui, theme) {
                send_frame(state, serde_json::json!({"type": "trade_list_request"}));
            }
        });
    });
    if !connected {
        ui.label(RichText::new(t("market.trades.offline")).color(theme.warning()).size(theme.font_size_small));
    }
    if !state.market.trade_status.is_empty() {
        ui.label(RichText::new(&state.market.trade_status).color(theme.text_secondary()).size(theme.font_size_small));
    }
    draw_start_form(ui, theme, state);

    if live.is_empty() {
        // Offline, the line above already says how to see them (the first snapshot said it twice).
        if connected {
            ui.label(RichText::new(t("market.trades.none")).color(theme.text_muted()).size(theme.font_size_small));
        }
    } else {
        ScrollArea::vertical().id_salt("market_trades_live").max_height(230.0).show(ui, |ui| {
            // A wrapping row with the cards' tops in line (horizontal_wrapped centres them).
            ui.with_layout(egui::Layout::left_to_right(egui::Align::TOP).with_main_wrap(true), |ui| {
                for tr in &live {
                    trade_card(ui, theme, state, tr, &me);
                }
            });
        });
    }

    let header = tf("market.trades.history", &[("n", &done.len())]);
    egui::CollapsingHeader::new(RichText::new(header).color(theme.text_secondary()).size(theme.font_size_small))
        .id_salt("market_trade_history")
        .default_open(false)
        .show(ui, |ui| {
            if done.is_empty() {
                ui.label(RichText::new(t("market.trades.history_empty")).color(theme.text_muted()).size(theme.font_size_small));
            }
            for tr in &done {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tf("market.trades.with", &[("name", &key_label(partner(tr, &me)))])).color(theme.text_primary()));
                    widgets::badge_sm(ui, theme, status_words(tr, &me), status_color(theme, &tr.status));
                    let (give, get) = counts(tr, &me);
                    ui.label(RichText::new(tf("market.trades.counts", &[("give", &give), ("get", &get)])).color(theme.text_muted()).size(theme.font_size_small));
                    if widgets::Button::ghost(t("market.trades.open")).hint("market.trades.open_hint").show(ui, theme) {
                        open(&tr.id);
                    }
                });
            }
        })
        .header_response
        .hint("market.trades.history_hint");
}

/// One trade in progress, as a card in the band: who with, where it stands, what each side
/// offers, its note, and what you can do now (Accept or Decline a request to you; Open).
fn trade_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, tr: &GuiTrade, me: &str) {
    ui.allocate_ui(Vec2::new(250.0, 0.0), |ui| {
        // A column inside the card: the band lays its cards out in a wrapping row, and a card's own
        // lines would otherwise flow along that row (the first snapshot, 2026-11-27).
        widgets::card(ui, theme, |ui| ui.vertical(|ui| {
            ui.set_width(230.0);
            ui.label(RichText::new(tf("market.trades.with", &[("name", &key_label(partner(tr, me)))])).color(theme.text_primary()));
            widgets::badge_sm(ui, theme, status_words(tr, me), status_color(theme, &tr.status));
            let (give, get) = counts(tr, me);
            ui.label(RichText::new(tf("market.trades.counts", &[("give", &give), ("get", &get)])).color(theme.text_muted()).size(theme.font_size_small));
            if !tr.message.is_empty() {
                let note: String = tr.message.chars().take(60).collect();
                let more = if tr.message.chars().count() > 60 { "..." } else { "" };
                ui.label(RichText::new(format!("\"{note}{more}\"")).color(theme.text_muted()).size(theme.font_size_small));
            }
            ui.horizontal(|ui| {
                if tr.status == "pending" && tr.initiator_key != me {
                    if widgets::Button::primary(t("market.trades.accept")).hint("market.trades.accept_hint").show(ui, theme) {
                        send_frame(state, serde_json::json!({"type": "trade_response", "trade_id": tr.id, "accepted": true}));
                    }
                    if widgets::Button::secondary(t("market.trades.decline")).hint("market.trades.decline_hint").show(ui, theme) {
                        send_frame(state, serde_json::json!({"type": "trade_response", "trade_id": tr.id, "accepted": false}));
                    }
                }
                if widgets::Button::secondary(t("market.trades.open")).hint("market.trades.open_hint").show(ui, theme) {
                    open(&tr.id);
                }
            });
        }).inner);
    });
}

/// Trade with someone: ask one person (by public key) to trade. The form opens under the band's
/// heading.
fn draw_start_form(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let (open_form, mut recipient, mut note) = with_state(|ts| (ts.show_new, ts.new_recipient.clone(), ts.new_message.clone()));
    if !open_form {
        return;
    }
    let mut send = false;
    let mut cancel = false;
    widgets::card_with_header(ui, theme, t("market.trades.start_title"), |ui| {
        widgets::form_row(ui, theme, t("market.trades.their_key_label"), |ui| {
            crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut recipient).hint_text(t("market.trades.their_key_placeholder")).desired_width(320.0))
                .hint("market.trades.their_key_hint");
        });
        widgets::form_row(ui, theme, t("market.trades.message_label"), |ui| {
            crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut note).hint_text(t("market.trades.message_placeholder")).desired_width(320.0).layouter(&mut widgets::emoji::text_box::one_line))
                .hint("market.trades.message_hint");
        });
        widgets::glossary_words(ui, theme, t_marked("market.trades.friends_note"), theme.font_size_small, theme.text_muted());
        ui.horizontal(|ui| {
            send = widgets::Button::primary(t("market.trades.send")).hint("market.trades.send_hint").show(ui, theme);
            cancel = widgets::Button::secondary(t("common.cancel")).hint("market.trades.cancel_form_hint").show(ui, theme);
        });
    });
    ui.add_space(theme.spacing_sm);
    with_state(|ts| {
        ts.new_recipient = recipient.clone();
        ts.new_message = note.clone();
    });
    if send && !recipient.trim().is_empty() && send_request(state, &recipient, &note) {
        state.market.trade_status = t("market.trades.sent").to_string();
        with_state(|ts| {
            ts.new_recipient.clear();
            ts.new_message.clear();
            ts.show_new = false;
        });
    }
    if cancel {
        with_state(|ts| ts.show_new = false);
    }
}

/// THE OPEN TRADE, in place of the listings: what they offer, your offer (editable while the trade
/// is active), and what is left to do. True when a trade is open and was drawn; false when none is
/// (the Market then draws its listings).
pub(crate) fn draw_open_trade(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) -> bool {
    let Some(sel_id) = with_state(|ts| ts.selected.clone()) else { return false };
    let Some(tr) = state.market.trades.iter().find(|x| x.id == sel_id).cloned() else {
        // It went from the list (a reconnect, a block): nothing to show.
        with_state(|ts| ts.selected = None);
        return false;
    };
    let my_key = state.profile.profile_public_key.clone();
    let i_am_initiator = tr.initiator_key == my_key;
    let (my_items, their_items) = if i_am_initiator {
        (&tr.initiator_items, &tr.recipient_items)
    } else {
        (&tr.recipient_items, &tr.initiator_items)
    };
    let (my_confirmed, their_confirmed) = if i_am_initiator {
        (tr.initiator_confirmed, tr.recipient_confirmed)
    } else {
        (tr.recipient_confirmed, tr.initiator_confirmed)
    };

    // Seed / reseed the offer draft when the selection changes; and note when theirs changes while you look.
    let now = ui.input(|i| i.time);
    let since_s = with_state(|ts| {
        if ts.draft_for != tr.id {
            ts.theirs = (their_items.clone(), f64::NEG_INFINITY);
            ts.draft_for = tr.id.clone();
            ts.draft_items = my_items.iter().map(OfferLine::from_item).collect();
            ts.new_item_name.clear();
            ts.new_item_qty = "1".to_string();
        } else if ts.theirs.0 != *their_items {
            ts.theirs = (their_items.clone(), now);
        }
        now - ts.theirs.1
    });

    ScrollArea::vertical().id_salt("market_open_trade").show(ui, |ui| {
        if widgets::Button::secondary(t("market.trades.back")).hint("market.trades.back_hint").show(ui, theme) {
            with_state(|ts| ts.selected = None);
        }
        ui.add_space(theme.spacing_sm);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(tf("market.trades.detail_title", &[("name", &key_label(partner(&tr, &my_key)))]))
                    .size(theme.font_size_title)
                    .color(theme.accent()),
            );
            widgets::badge_sm(ui, theme, status_words(&tr, &my_key), status_color(theme, &tr.status));
        });
        if !tr.message.is_empty() {
            ui.label(RichText::new(format!("\"{}\"", tr.message)).color(theme.text_muted()).size(theme.font_size_small));
        }
        ui.add_space(theme.spacing_sm);

        ui.columns(2, |cols| {
            // Their offer (read-only).
            widgets::card_with_header(&mut cols[0], theme, t("market.trades.their_offer"), |ui| {
                if their_items.is_empty() {
                    ui.label(RichText::new(t("market.trades.nothing_yet")).color(theme.text_muted()));
                }
                for item in their_items {
                    ui.label(RichText::new(offered_words(state, item)).color(theme.text_primary()));
                }
                if their_confirmed {
                    ui.label(RichText::new(t("market.trades.they_confirmed")).color(theme.success()).size(theme.font_size_small));
                }
            });
            // My offer: editable while the trade is active.
            widgets::card_with_header(&mut cols[1], theme, t("market.trades.your_offer"), |ui| {
                if tr.status == "active" {
                    draw_offer_editor(ui, theme, state, &tr.id);
                } else {
                    if my_items.is_empty() {
                        ui.label(RichText::new(t("market.trades.nothing_yet")).color(theme.text_muted()));
                    }
                    for item in my_items {
                        ui.label(RichText::new(offered_words(state, item)).color(theme.text_primary()));
                    }
                }
                if my_confirmed {
                    ui.label(RichText::new(t("market.trades.you_confirmed")).color(theme.success()).size(theme.font_size_small));
                }
            });
        });
        ui.add_space(theme.spacing_sm);

        // What is left to do, per status.
        match tr.status.as_str() {
            "pending" if i_am_initiator => {
                ui.label(RichText::new(t("market.trades.waiting_accept")).color(theme.text_muted()).size(theme.font_size_small));
                if widgets::Button::secondary(t("market.trades.cancel_request")).hint("market.trades.cancel_request_hint").show(ui, theme) {
                    send_frame(state, serde_json::json!({"type": "trade_cancel", "trade_id": tr.id}));
                }
            }
            "pending" => {
                ui.horizontal(|ui| {
                    if widgets::Button::primary(t("market.trades.accept")).hint("market.trades.accept_hint").show(ui, theme) {
                        send_frame(state, serde_json::json!({"type": "trade_response", "trade_id": tr.id, "accepted": true}));
                    }
                    if widgets::Button::secondary(t("market.trades.decline")).hint("market.trades.decline_hint").show(ui, theme) {
                        send_frame(state, serde_json::json!({"type": "trade_response", "trade_id": tr.id, "accepted": false}));
                    }
                });
            }
            "active" => {
                let not_yet = offer_shortfall(&state.world.inventory_items, my_items).or_else(|| theirs_not_ready(state, their_items, since_s));
                if since_s < LOOK_AGAIN_S {
                    ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(LOOK_AGAIN_S - since_s));
                }
                ui.horizontal(|ui| {
                    if !my_confirmed
                        && not_yet.is_none()
                        && widgets::Button::primary(t("market.trades.confirm")).hint("market.trades.confirm_hint").show(ui, theme)
                    {
                        send_frame(state, serde_json::json!({"type": "trade_confirm", "trade_id": tr.id, "seen": tr.offers}));
                    }
                    if widgets::Button::secondary(t("market.trades.cancel_trade")).hint("market.trades.cancel_trade_hint").show(ui, theme) {
                        send_frame(state, serde_json::json!({"type": "trade_cancel", "trade_id": tr.id}));
                    }
                });
                if let Some(why) = &not_yet {
                    ui.label(RichText::new(why).color(theme.warning()).size(theme.font_size_small));
                }
                if my_confirmed && !their_confirmed {
                    ui.label(RichText::new(t("market.trades.waiting_them_confirm")).color(theme.text_muted()).size(theme.font_size_small));
                }
            }
            _ => {
                ui.label(
                    RichText::new(tf("market.trades.finished", &[("status", &status_words(&tr, &my_key))]))
                        .color(theme.text_muted())
                        .size(theme.font_size_small),
                );
            }
        }
    });
    true
}

/// My offer while the trade is active: the lines I offer (each an item I carry, its quantity
/// editable, removable), a box to add an item by name, and Update offer to send it.
fn draw_offer_editor(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, trade_id: &str) {
    with_state(|ts| {
        let mut remove: Option<usize> = None;
        for (i, line) in ts.draft_items.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.add_sized([160.0, 18.0], egui::Label::new(RichText::new(&line.name).color(theme.text_primary())));
                crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut line.qty).desired_width(64.0)).hint("market.trades.qty_hint");
                if widgets::Button::ghost(t("market.trades.remove")).hint("market.trades.remove_hint").show(ui, theme) {
                    remove = Some(i);
                }
            });
        }
        if let Some(i) = remove {
            ts.draft_items.remove(i);
        }
        ui.horizontal(|ui| {
            crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut ts.new_item_name).hint_text(t("market.trades.add_item_placeholder")).desired_width(160.0))
                .hint("market.trades.add_item_hint");
            crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut ts.new_item_qty).desired_width(64.0)).hint("market.trades.qty_hint");
            if widgets::Button::secondary(t("market.trades.add")).hint("market.trades.add_hint").show(ui, theme) && !ts.new_item_name.trim().is_empty() {
                match resolve_carried(&state.world.inventory_items, &ts.new_item_name) {
                    Some(slot) => {
                        ts.draft_items.push(OfferLine {
                            item_id: slot.item_id,
                            name: slot.name,
                            qty: ts.new_item_qty.trim().to_string(),
                            wear: slot.wear,
                            quality: slot.quality,
                        });
                        ts.new_item_name.clear();
                        ts.new_item_qty = "1".to_string();
                    }
                    None => {
                        state.market.trade_status = tf("market.trades.not_carrying", &[("name", &ts.new_item_name.trim())]);
                    }
                }
            }
        });
        if widgets::Button::secondary(t("market.trades.update_offer")).hint("market.trades.update_offer_hint").show(ui, theme) {
            let items: Vec<serde_json::Value> = ts.draft_items.iter().map(OfferLine::to_json).collect();
            if let Some(ws) = &state.chat.ws_client {
                ws.send(&serde_json::json!({"type": "trade_update_items", "trade_id": trade_id, "items": items}).to_string());
            }
            state.market.trade_status = t("market.trades.offer_updated").to_string();
        }
    });
}

/// TRADES MOVE ITEMS (2026-09-29). Red checks, run: settling twice moves the
/// items twice without the settled guard; an offer the backpack cannot cover
/// confirms without `offer_shortfall`. The 2026-10-02 tests below (wrappers
/// arriving as system frames, settling from the list, the confirm guard, the
/// honest settlement) each say how they were seen red.
#[cfg(all(test, feature = "native"))]
pub(crate) mod trade_moves_tests {
    use super::*;
    use crate::relay::relay::{RelayMessage, TradeDataPayload, TradeItem};

    fn slot(id: &str, name: &str, qty: u32) -> Option<GuiItemSlot> {
        Some(GuiItemSlot { item_id: id.into(), name: name.into(), quantity: qty, ..Default::default() })
    }
    fn offered(id: Option<&str>, name: &str, qty: u32) -> GuiTradeItem {
        GuiTradeItem { name: name.into(), quantity: qty, reference_id: id.map(str::to_string), ..Default::default() }
    }
    pub(crate) fn op(id: &str, qty: u32, add: bool) -> TransferOp {
        TransferOp { item_id: id.into(), qty, add, ..Default::default() }
    }
    /// A world holding the player (a backpack under player control).
    fn world_with_player() -> (hecs::World, hecs::Entity) {
        let mut world = hecs::World::new();
        let p = world.spawn((Inventory::new(16), humanity_core::ecs::components::Controllable));
        (world, p)
    }
    /// Put `qty` of `id` in the player's own backpack, the one settling
    /// reads (2026-10-02, round 2; it used to read the GUI's copy).
    pub(crate) fn carry(world: &mut hecs::World, p: hecs::Entity, id: &str, qty: u32) {
        world.get::<&mut Inventory>(p).unwrap().add_item(id, qty, 99);
    }
    /// What is queued to settle on the player, trade by trade.
    pub(crate) fn queued(world: &hecs::World, p: hecs::Entity) -> Vec<(String, Vec<TransferOp>)> {
        world.get::<&TradeSettlements>(p).map(|t| t.pending.clone()).unwrap_or_default()
    }
    fn relay_item(id: Option<&str>, name: &str, qty: u32) -> TradeItem {
        TradeItem {
            item_type: "item".into(),
            name: name.into(),
            quantity: qty,
            description: String::new(),
            reference_id: id.map(str::to_string),
            wear: id.map(|_| 0),
            quality: id.map(|_| 0),
        }
    }
    fn payload(id: &str, status: &str, init: Vec<TradeItem>, recv: Vec<TradeItem>) -> TradeDataPayload {
        TradeDataPayload {
            id: id.into(),
            initiator_key: "alice".into(),
            recipient_key: "bob".into(),
            status: status.into(),
            initiator_items: init,
            recipient_items: recv,
            offers: String::new(),
            initiator_confirmed: status != "pending",
            recipient_confirmed: status != "pending",
            created_at: 1_727_000_000_000,
            completed_at: None,
            message: None,
        }
    }
    /// The frame a client receives for a targeted relay message: the relay's
    /// broadcast loop turns every RelayMessage::Private into this System
    /// frame before sending it (relay.rs).
    fn delivered(message: String) -> serde_json::Value {
        let wire = serde_json::to_string(&RelayMessage::System { message }).unwrap();
        serde_json::from_str(&wire).unwrap()
    }
    /// The relay's wrappers, built the way msg_handlers.rs builds them.
    fn trade_data(p: TradeDataPayload) -> String {
        format!("__trade_data__:{}", serde_json::to_string(&RelayMessage::TradeData { trade: p }).unwrap())
    }
    fn trade_list(ps: Vec<TradeDataPayload>) -> String {
        format!("__trade_list__:{}", serde_json::json!({"type": "trade_list", "trades": ps}))
    }
    fn trade_complete(id: &str) -> String {
        format!("__trade_complete__:{{\"trade_id\":\"{}\"}}", id)
    }

    #[test]
    fn an_offer_names_a_carried_item_and_must_be_covered() {
        let inv = vec![slot("rope_0", "Rope", 2), None, slot("rope_0", "Rope", 1)];
        // By name or id, any case; something not carried is refused.
        assert_eq!(resolve_carried(&inv, " rope ").map(|s| s.item_id), Some("rope_0".into()));
        assert_eq!(resolve_carried(&inv, "ROPE_0").map(|s| s.name), Some("Rope".into()));
        assert!(resolve_carried(&inv, "Hammer").is_none());
        // Three ropes across two stacks cover two lines of 1 and 2, not 4.
        assert_eq!(offer_shortfall(&inv, &[offered(Some("rope_0"), "Rope", 1), offered(Some("rope_0"), "Rope", 2)]), None);
        let short = offer_shortfall(&inv, &[offered(Some("rope_0"), "Rope", 4)]).expect("4 ropes are not carried");
        assert!(short.contains("carry 3"), "{short}");
        // The line the relay stores keeps the id, wear and grade.
        let line = OfferLine { item_id: "hammer_0".into(), name: "Hammer".into(), qty: "1".into(), wear: 150, quality: 2 };
        let back = GuiTrade::from_relay_json(&serde_json::json!({"initiator_items": [line.to_json()]}));
        assert_eq!(OfferLine::from_item(&back.initiator_items[0]), line);
    }

    /// WHAT THEY OFFER IS SHOWN AS IT WILL ARRIVE (2026-12-23): a worn hammer says its uses left and its grade, a cooked
    /// dish whether it is safe to eat, a rope nothing more than itself. A line this game does not know is not to be
    /// confirmed, whatever name it wears; and one that changed a moment ago waits until it can have been read.
    ///
    /// RED 2026-12-23 with each of: wear is not shown; confirm does not wait; a thing nobody knows is fine.
    #[test]
    fn what_they_offer_is_shown_as_it_will_arrive() {
        let data = |f: &str| std::fs::read(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(f)).unwrap();
        let mut gs = GuiState::default();
        gs.prefs.item_registry = humanity_systems::inventory::ItemRegistry::from_csv(&data("items.csv")).unwrap();
        gs.world_dev.quality_levels = humanity_systems::crafting::quality::QualityLevels::from_ron(&data("manufacturing.ron")).unwrap();
        let grades = gs.world_dev.quality_levels.clone();
        let hammer = GuiTradeItem { wear: 150, quality: 2, ..offered(Some("hammer_0"), "Hammer", 1) };
        let full = grades.durability(200, 2);
        let says = offered_words(&gs, &hammer);
        assert!(says.contains(&format!("{} of {full}", full.saturating_sub(150))) && says.contains(grades.name(2).unwrap()), "{says}");
        assert_eq!(state_words(&gs, &offered(Some("rope_0"), "Rope", 2)), None);

        assert_eq!(theirs_not_ready(&gs, &[hammer.clone()], f64::INFINITY), None, "an old offer of a known thing");
        assert!(theirs_not_ready(&gs, &[hammer.clone()], 0.5).is_some(), "it has just changed");
        for i in [offered(None, "Hammer", 1), offered(Some("modded_thing"), "Hammer", 1)] {
            let why = theirs_not_ready(&gs, &[hammer.clone(), i], f64::INFINITY).expect("it could not arrive");
            assert!(why.contains("could not reach you"), "{why}");
        }
    }

    #[test]
    fn a_completed_trade_moves_each_side_once() {
        let (mut world, p) = world_with_player();
        let mut gs = GuiState::default();
        gs.profile.profile_public_key = "bob".into();
        carry(&mut world, p, "wheat_0", 5);
        gs.market.trades.push(GuiTrade {
            id: "t-1".into(),
            initiator_key: "alice".into(),
            recipient_key: "bob".into(),
            status: "completed".into(),
            initiator_items: vec![
                GuiTradeItem { wear: 150, ..offered(Some("hammer_0"), "Hammer", 1) },
                offered(None, "A hug", 1),
                offered(Some("modded_thing"), "Modded", 1),
            ],
            recipient_items: vec![offered(Some("wheat_0"), "Wheat", 5)],
            ..Default::default()
        });
        let known = |id: &str| id != "modded_thing";
        let msg = settle_completed(&gs, &mut world, "t-1", known).expect("a completed trade settles").line(1);
        let q = queued(&world, p);
        let ops = &q[0].1;
        assert!(ops.contains(&op("wheat_0", 5, false)), "Bob gives his wheat: {ops:?}");
        assert!(ops.contains(&TransferOp { wear: 150, ..op("hammer_0", 1, true) }), "the hammer arrives worn: {ops:?}");
        assert_eq!(ops.len(), 2, "the hug and the unknown item do not move: {ops:?}");
        assert!(msg.contains("5 items left") && msg.contains("1 item arrived") && msg.contains("2 lines"), "{msg}");
        // A second notice for the same trade moves nothing more.
        assert!(settle_completed(&gs, &mut world, "t-1", known).is_none());
        assert_eq!(queued(&world, p).len(), 1);
        // Someone outside the trade moves nothing.
        assert_eq!(trade_transfers(&gs.market.trades[0], "carol", known).0.len(), 0);
    }

    /// FINDING 1 (2026-10-02): the relay converts every targeted Private into
    /// a `system` frame before sending it, so the trade wrappers reach the
    /// client as {"type":"system","message":"__trade_data__:..."}. They were
    /// handled only under `private`, which never arrives: the desktop never
    /// listed a trade or moved a traded item. Seen red, 2026-10-02: with
    /// `route_trade_frame` accepting only "private" (the old branches' one
    /// home), the first assert on the system frame failed (not handled).
    #[test]
    fn trade_wrappers_arrive_as_system_frames_and_settle() {
        let (mut world, p) = world_with_player();
        let mut gs = GuiState::default();
        gs.profile.profile_public_key = "bob".into();
        carry(&mut world, p, "wheat_0", 5);
        let known = |_: &str| true;
        let hammer = || vec![relay_item(Some("hammer_0"), "Hammer", 1)];
        let wheat = || vec![relay_item(Some("wheat_0"), "Wheat", 5)];

        let frame = delivered(trade_data(payload("t-7", "active", hammer(), wheat())));
        assert_eq!(frame["type"], "system", "what the client actually receives");
        assert!(route_trade_frame(&mut gs, &mut world, known, &frame), "a trade wrapper is taken, never shown in chat");
        assert_eq!((gs.market.trades.len(), gs.market.trades[0].status.as_str()), (1, "active"));
        assert!(queued(&world, p).is_empty(), "an active trade moves nothing yet");

        // The relay's completion notice settles it.
        assert!(route_trade_frame(&mut gs, &mut world, known, &delivered(trade_complete("t-7"))));
        assert_eq!(gs.market.trades[0].status, "completed");
        let q = queued(&world, p);
        assert_eq!(q.len(), 1, "{q:?}");
        assert_eq!(q[0].0, "t-7");
        assert_eq!(q[0].1, vec![op("wheat_0", 5, false), op("hammer_0", 1, true)]);
        assert!(gs.market.trade_status.starts_with("Trade completed: 5 items left"), "{}", gs.market.trade_status);
        assert_eq!(gs.shell.pending_notices.len(), 1, "shown with the Trade page closed");

        // The completed record the relay also sends moves nothing twice.
        let again = delivered(trade_data(payload("t-7", "completed", hammer(), wheat())));
        assert!(route_trade_frame(&mut gs, &mut world, known, &again));
        assert_eq!(queued(&world, p).len(), 1);
        assert_eq!(gs.shell.pending_notices.len(), 1);

        // Other relay text is not a trade and goes on to chat.
        assert!(!route_trade_frame(&mut gs, &mut world, known, &delivered("Trade target is not online.".into())));
    }

    /// FINDING 3 (2026-10-02): the completion notice is sent once, so a player
    /// offline when a trade completed only ever sees it in the trade list.
    /// Seen red: with the settle loop taken out of the `__trade_list__`
    /// branch, nothing was queued for t-8.
    #[test]
    fn a_trade_completed_while_away_settles_from_the_list_once() {
        let (mut world, p) = world_with_player();
        let mut gs = GuiState::default();
        gs.profile.profile_public_key = "bob".into();
        carry(&mut world, p, "wheat_0", 9);
        let known = |_: &str| true;
        let list = || {
            delivered(trade_list(vec![
                payload("t-8", "completed", vec![relay_item(Some("hammer_0"), "Hammer", 1)], vec![relay_item(Some("wheat_0"), "Wheat", 2)]),
                payload("t-9", "active", vec![], vec![relay_item(Some("wheat_0"), "Wheat", 1)]),
            ]))
        };
        assert!(route_trade_frame(&mut gs, &mut world, known, &list()));
        assert_eq!(gs.market.trades.len(), 2);
        let q = queued(&world, p);
        assert_eq!(q.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(), vec!["t-8"], "only the completed one settles");
        // The list again (a reconnect) before the moves applied: still once.
        assert!(route_trade_frame(&mut gs, &mut world, known, &list()));
        assert_eq!(queued(&world, p).len(), 1);
        // And after they applied (the InventorySystem marks it settled).
        {
            let mut ts = world.get::<&mut TradeSettlements>(p).unwrap();
            ts.pending.clear();
            ts.settled.insert("t-8".into());
        }
        assert!(route_trade_frame(&mut gs, &mut world, known, &list()));
        assert!(queued(&world, p).is_empty());
        // A completion for a trade whose record is not here moves nothing
        // and is not marked settled: the list fetched for it settles it.
        assert!(route_trade_frame(&mut gs, &mut world, known, &delivered(trade_complete("t-10"))));
        assert!(!world.get::<&TradeSettlements>(p).unwrap().knows("t-10"));
    }

    /// Block (step C, 2026-10-09): a trade request from someone we blocked is never listed and
    /// never answered, alone or in the list; a finished trade with them stays and still settles.
    /// Seen red 2026-10-09 with the `hides_trade` check taken out of the `__trade_data__` branch:
    /// "a blocked person's request is not listed" failed (t-20 listed).
    #[test]
    fn a_trade_request_from_someone_blocked_is_not_listed() {
        let (mut world, p) = world_with_player();
        let mut gs = GuiState::default();
        gs.profile.profile_public_key = "bob".into();
        let mut list = crate::net::block_list::BlockList::in_temp(&crate::net::keys::IdentityKeys::from_seed(&[72u8; 32]).unwrap(), "bob", "trade");
        list.block("alice", 1);
        gs.chat.block_list = Some(list);
        carry(&mut world, p, "wheat_0", 5);
        let known = |_: &str| true;
        let request = delivered(trade_data(payload("t-20", "pending", vec![], vec![])));
        assert!(route_trade_frame(&mut gs, &mut world, known, &request), "taken, so never shown in chat");
        assert!(gs.market.trades.is_empty(), "a blocked person's request is not listed");
        let listing = delivered(trade_list(vec![
            payload("t-20", "pending", vec![], vec![]),
            payload("t-21", "completed", vec![relay_item(Some("hammer_0"), "Hammer", 1)], vec![relay_item(Some("wheat_0"), "Wheat", 2)]),
        ]));
        assert!(route_trade_frame(&mut gs, &mut world, known, &listing));
        assert_eq!(gs.market.trades.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), ["t-21"], "nor in the list, where a finished trade stays");
        assert_eq!(queued(&world, p).len(), 1, "and still settles");
    }

    /// FINDING 2a (2026-10-02): a confirmation is withdrawn when the offered
    /// items leave the backpack afterwards. Seen red: with `withdrawals`
    /// returning nothing (the old behaviour, the check ran only on the Confirm
    /// click), the 2-rope offer against 1 carried rope stood.
    #[test]
    fn a_confirmation_the_backpack_no_longer_covers_is_withdrawn() {
        let mut gs = GuiState::default();
        gs.profile.profile_public_key = "alice".into();
        let rope = GuiTradeItem { wear: 3, quality: 1, ..offered(Some("rope_0"), "Rope", 2) };
        gs.market.trades.push(GuiTrade {
            id: "t-1".into(),
            initiator_key: "alice".into(),
            recipient_key: "bob".into(),
            status: "active".into(),
            initiator_items: vec![rope, offered(None, "A hug", 1)],
            initiator_confirmed: true,
            recipient_confirmed: true,
            ..Default::default()
        });
        gs.world.inventory_items = vec![slot("rope_0", "Rope", 2)];
        assert!(withdrawals(&gs).is_empty(), "both ropes still carried");

        gs.world.inventory_items = vec![slot("rope_0", "Rope", 1)];
        let w = withdrawals(&gs);
        assert_eq!(w.len(), 1);
        let (id, msg, line) = &w[0];
        assert_eq!(id, "t-1");
        assert!(line.contains("carry 1") && line.contains("withdrawn"), "{line}");
        // The same offer, re-sent: the relay clears both confirmations on it.
        let v: serde_json::Value = serde_json::from_str(msg).unwrap();
        assert_eq!((v["type"].as_str(), v["trade_id"].as_str()), (Some("trade_update_items"), Some("t-1")));
        let back = GuiTrade::from_relay_json(&serde_json::json!({"initiator_items": v["items"]}));
        let lines: Vec<_> =
            back.initiator_items.iter().map(|i| (i.name.as_str(), i.quantity, i.reference_id.as_deref(), i.wear, i.quality)).collect();
        assert_eq!(lines, vec![("Rope", 2, Some("rope_0"), 3, 1), ("A hug", 1, None, 0, 0)]);

        // Sent once per confirmation, not every frame, and said as a notice
        // too, since the Trade page (the only place trade_status shows) is
        // usually closed. Seen red, 2026-10-02 round 2: with the
        // pending_notices push removed, the notice assert failed.
        guard_confirmed_offers(&mut gs);
        assert!(gs.market.trade_status.contains("withdrawn"));
        assert_eq!(gs.shell.pending_notices.len(), 1);
        assert!(gs.shell.pending_notices[0].contains("withdrawn"), "{:?}", gs.shell.pending_notices);
        gs.market.trade_status.clear();
        guard_confirmed_offers(&mut gs);
        assert!(gs.market.trade_status.is_empty(), "still waiting on the relay's answer");
        // Answered (unconfirmed), then confirmed again while still short.
        gs.market.trades[0].initiator_confirmed = false;
        guard_confirmed_offers(&mut gs);
        gs.market.trades[0].initiator_confirmed = true;
        guard_confirmed_offers(&mut gs);
        assert!(gs.market.trade_status.contains("withdrawn"));

        // Not confirmed, or a text-only offer (confirmed on the web page):
        // nothing in this backpack backs it, so nothing to withdraw.
        gs.market.trades[0].initiator_confirmed = false;
        assert!(withdrawals(&gs).is_empty());
        gs.market.trades[0].initiator_confirmed = true;
        gs.market.trades[0].initiator_items = vec![offered(None, "A hug", 1)];
        assert!(withdrawals(&gs).is_empty());
    }

    /// FINDING 2b (2026-10-02): settling takes only what the backpack holds
    /// now, less what is already leaving it, and says what it could not take.
    /// Seen red: without the clamp, the queue took 3 ropes from a backpack with
    /// 1 to spare and the line claimed "3 items left your backpack".
    #[test]
    fn settling_takes_only_what_the_backpack_still_holds() {
        let (mut world, p) = world_with_player();
        let mut gs = GuiState::default();
        gs.profile.profile_public_key = "alice".into();
        carry(&mut world, p, "rope_0", 2);
        // One of the two is on its way to storage this frame.
        gs.acting.pending_inventory_transfers.push(op("rope_0", 1, false));
        gs.market.trades.push(GuiTrade {
            id: "t-2".into(),
            initiator_key: "alice".into(),
            recipient_key: "bob".into(),
            status: "completed".into(),
            initiator_items: vec![offered(Some("rope_0"), "Rope", 3)],
            recipient_items: vec![offered(Some("wheat_0"), "Wheat", 1)],
            ..Default::default()
        });
        let msg = settle_completed(&gs, &mut world, "t-2", |_: &str| true).unwrap().line(1);
        assert_eq!(queued(&world, p)[0].1, vec![op("rope_0", 1, false), op("wheat_0", 1, true)]);
        assert!(msg.contains("1 item left your backpack"), "{msg}");
        assert!(msg.contains("2 items you offered had already left") && msg.contains("still receives them"), "{msg}");
    }

    /// FINDING 3 (2026-10-02): the list is asked for on every identified
    /// connection with the Trade page closed, and again after a server switch.
    /// Seen red: with the reset on a link that is not identified removed, a
    /// reconnect never asked again; with the two trade lines in
    /// `reset_per_server_transients` removed, the switch kept the old list.
    #[test]
    fn the_trade_list_is_requested_once_per_connection() {
        let mut synced = false;
        assert!(!list_request_due(&mut synced, false), "not before identify");
        assert!(list_request_due(&mut synced, true));
        assert!(!list_request_due(&mut synced, true), "once per connection");
        assert!(!list_request_due(&mut synced, false), "the link dropped");
        assert!(list_request_due(&mut synced, true), "asked again after the reconnect");

        let mut gs = GuiState::default();
        gs.servers.server_url = "https://a.example".into();
        gs.market.trades.push(GuiTrade { id: "t-1".into(), ..Default::default() });
        gs.market.trades_synced = true;
        gs.park_active_connection();
        assert!(gs.market.trades.is_empty() && !gs.market.trades_synced, "another server's trades are its own");
    }

    /// The player as the game spawns it: everything a save is read from and
    /// applied to (save_load::extract_world_save / apply_save_to_world).
    pub(crate) fn full_player() -> (hecs::World, hecs::Entity) {
        let mut world = hecs::World::new();
        let p = world.spawn((
            humanity_core::ecs::components::Controllable,
            Inventory::new(16),
            humanity_systems::skills::PlayerSkills::new(),
            humanity_core::ecs::components::Name("Bob".to_string()),
            humanity_core::ecs::components::Appearance::default(),
            humanity_core::ecs::components::Outfit::default(),
        ));
        (world, p)
    }
    /// (wheat, hammers) in the player's backpack.
    pub(crate) fn held(world: &hecs::World, p: hecs::Entity) -> (u32, u32) {
        let inv = world.get::<&Inventory>(p).unwrap();
        (inv.count_item("wheat_0"), inv.count_item("hammer_0"))
    }
    /// The relay's list holding one completed trade: Alice's hammer for
    /// Bob's 5 wheat.
    pub(crate) fn hammer_for_wheat() -> serde_json::Value {
        let hammer = vec![relay_item(Some("hammer_0"), "Hammer", 1)];
        delivered(trade_list(vec![payload("t-1", "completed", hammer, vec![relay_item(Some("wheat_0"), "Wheat", 5)])]))
    }
    /// Frames of the main loop, in its order: the systems tick (the
    /// InventorySystem applies queued trade moves), then the relay pump ends
    /// with `tick`.
    pub(crate) fn frames(n: usize, gs: &mut GuiState, world: &mut hecs::World, inv: &mut humanity_systems::inventory::InventorySystem) {
        use humanity_core::ecs::systems::System;
        let data = humanity_core::hot_reload::data_store::DataStore::new();
        for _ in 0..n {
            inv.tick(world, 0.016, &data);
            tick(gs, world, |_: &str| true);
        }
    }

    /// NIT (2026-10-02 review): the list fetched on connect settled each
    /// completed trade with a notice of its own, and the toast stack keeps
    /// only a few. One notice now covers the batch, and a trade that moved
    /// nothing (text lines only) is settled but left out of it. Seen red,
    /// 2026-10-02: with the list branch settling one trade at a time with a
    /// notice each (the old behaviour), three notices were pushed.
    #[test]
    fn a_list_catch_up_makes_one_notice() {
        let (mut world, p) = world_with_player();
        carry(&mut world, p, "wheat_0", 9);
        carry(&mut world, p, "rope_0", 1);
        let mut gs = GuiState::default();
        gs.profile.profile_public_key = "bob".into();
        let list = delivered(trade_list(vec![
            payload("t-1", "completed", vec![relay_item(Some("hammer_0"), "Hammer", 1)], vec![relay_item(Some("wheat_0"), "Wheat", 2)]),
            payload("t-2", "completed", vec![relay_item(Some("nail_0"), "Nail", 3)], vec![relay_item(Some("rope_0"), "Rope", 1)]),
            payload("t-3", "completed", vec![relay_item(None, "A hug", 1)], vec![]),
            payload("t-4", "active", vec![], vec![relay_item(Some("wheat_0"), "Wheat", 1)]),
        ]));
        assert!(route_trade_frame(&mut gs, &mut world, |_: &str| true, &list));
        assert_eq!(gs.shell.pending_notices, vec!["2 trades completed: 3 items left your backpack and 4 items arrived.".to_string()]);
        assert_eq!(gs.market.trade_status, gs.shell.pending_notices[0]);
        let ids: Vec<String> = queued(&world, p).into_iter().map(|(id, _)| id).collect();
        assert_eq!(ids, vec!["t-1", "t-2", "t-3"], "the quiet one is settled all the same");
    }

    /// SHOULD-FIX (2026-10-02 review): `tick` asks for the trade list on every
    /// connect, and a server whose owner switched the game off answers with a
    /// refusal that was printed into chat each time. The refusal answering
    /// THAT request is taken; a later one (something the player did) still
    /// reaches chat. Seen red, 2026-10-02: with the `refuses_auto_list` check
    /// taken out of `route_trade_frame`, the first refusal was not taken and
    /// would have gone to chat.
    #[test]
    fn a_server_without_the_game_refuses_the_automatic_list_quietly() {
        use crate::relay::features::Feature;
        // Worded as relay.rs's capability gate words it.
        let refusal = || {
            delivered(format!(
                "This server has '{}' disabled ({}). The server owner chose not to host it.",
                Feature::Game.key(),
                Feature::Game.summary()
            ))
        };
        let (mut world, _) = world_with_player();
        let mut gs = GuiState::default();
        let known = |_: &str| true;
        let mut synced = false;

        // Identified: tick sends the automatic request.
        assert!(auto_list_due(&mut synced, true));
        assert!(route_trade_frame(&mut gs, &mut world, known, &refusal()), "its refusal is taken");
        assert!(!route_trade_frame(&mut gs, &mut world, known, &refusal()), "a second refusal goes to chat");
        // Once per connection: no request, so nothing to take.
        assert!(!auto_list_due(&mut synced, true));
        assert!(!route_trade_frame(&mut gs, &mut world, known, &refusal()));
        // A link that drops before the answer forgets the request.
        auto_list_due(&mut synced, false);
        assert!(auto_list_due(&mut synced, true));
        auto_list_due(&mut synced, false);
        assert!(!route_trade_frame(&mut gs, &mut world, known, &refusal()));
        // So does the list arriving: that request was answered.
        assert!(auto_list_due(&mut synced, true));
        assert!(route_trade_frame(&mut gs, &mut world, known, &delivered(trade_list(vec![]))));
        assert!(!route_trade_frame(&mut gs, &mut world, known, &refusal()));
    }
}
