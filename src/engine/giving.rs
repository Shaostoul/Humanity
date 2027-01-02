//! PUTTING A THING DOWN, PICKING ONE UP AND HOLDING ONE OUT TO SOMEBODY, IN THE GAME (2026-12-23; docs/design/game-modes.md, section
//! 7.6, rungs G1 and G2). The operator, that day: "let's make sure people can still give each other stuff freely." And: "We could also allow dropping the
//! weapon. In VR it's just handing over but, we need to appeal to controller and keyboard/mouse players."
//!
//! `humanity_systems::giving` has the rules and what lies about. Here a person meets it: the key that is held (`key`), the
//! prompt at a thing in reach and the Use key there (`frame`, `activate`), the Drop button of the backpack's page
//! (`GivingView::ask`), and how it is drawn (`push_render_objects`).
//!
//! IN A SERVER'S SHARED WORLD the server keeps it (src/relay/handlers/lying.rs) and a thing is in one place at a time, as with
//! a give to the fleet (engine/fleet.rs):
//!   1. HELD: it leaves the hand or the backpack and is kept in `Gifts::drops_held`, saved with them, until the
//!      server has answered. It is sent once to a connection, and again after the next welcome.
//!   2. ANSWERED: a yes forgets it, a no puts it into the backpack.
//!   3. PICKED UP: the server says who has it, and their game puts it into their backpack.
//! Each of these is a line of the server's list for this person (`game_moves`), which the game asks for after a welcome and
//! after a save was put back. A line the save does not know of is done then, once (`settle`).
//!
//! THE SAVE IS ALWAYS AHEAD OF THE SERVER, so that no cut line and no crash loses a thing or doubles it: whenever something
//! has left or come, the game is saved at the end of that frame (`wants_save`, about 3 ms), and until it is, the server is told
//! nothing. So it never knows of a thing that has gone from here while the save still has it; and it forgets a line that
//! brought one only after the game has said that it is saved (`game_moves_had`).
//!
//! HELD OUT TO SOMEBODY (G2) it is the same thing in the same row, but only that person hears of it and can take it. The Use key at
//! a person opens a card with what one carries (gui/pages/person_card.rs); the other reads what is held out to them on the HUD, takes it with
//! the Use key while they look at the giver, or taps the put-down key for no thanks. Not taken, it goes back into the backpack.
//!
//! On a planet, and in a world of one's own, the thing is this world's alone.

use glam::{DVec3, Quat, Vec3};
use humanity_core::ecs::components::{Outfit, Transform};
use humanity_core::hot_reload::data_store::DataStore;
use humanity_core::i18n;
use humanity_core::input::bindings::{pretty_key_name, GameAction};
use humanity_core::person::Person;
use humanity_systems::death_pack::{Landing, PackPlace};
use humanity_systems::giving::{self, Dropped, Goods, Lying, Rules, Way, HANDS};
use humanity_systems::inventory::placed::PlacedItem;
use humanity_systems::inventory::{DropHeld, Inventory, ItemRegistry, Gifts};
use serde_json::{json, Value};

use crate::engine::death_pack::BodyAt;
use crate::engine::fleet::{home_id, player, player_with_gifts};
use crate::engine::state::EngineState;
use crate::engine::stock_piles;
use crate::gui::areas::world::{PersonCard, PutDownAsk, Source, Stands};
use crate::gui::{GuiState, ToastKind};
use crate::net::sync::RemotePlayer;
use crate::renderer::RenderObject;

/// How far from a wall the middle of a thing is put down, metres.
const FROM_WALL_M: f32 = 0.2;
/// A floor further than this over or under one's own is another one, metres: then it goes at their feet.
const STEP_M: f32 = 0.5;
/// One is this far over its floor at the most, or it is in the air and nothing is put down there, metres.
const STANDS_M: f32 = 1.5;
/// A small thing is drawn as this share of a store's crate at the least, so that it is found again.
const SMALLEST: f32 = 0.3;
/// Food that has had more than this share of its time does not keep for long.
const NOT_LONG: f64 = 0.7;
/// Seconds between two things sent to a server: more than it asks for between two of one person's.
const SPACING_S: f64 = 0.3;
/// The most that is held out to one person at once and shown to them: more of it waits until its giver has it back.
const MOST_OFFERS: usize = 5;
/// The card of a person closes when they are further away than this, metres, and when they are blocked.
const CARD_M: f32 = 5.0;
/// Whoever is further up or down than this is on another floor, metres.
const STOREY_M: f32 = 2.2;
/// Seconds until a save that failed is tried again.
const SAVE_AGAIN_S: f64 = 10.0;
/// Seconds until a server that has not answered is asked for its list again.
const ASK_AGAIN_S: f64 = 5.0;

/// What the engine keeps for it (`EngineState::giving`).
#[derive(Default)]
pub(crate) struct Giving {
    /// Is the key down (engine/frame_keys.rs)?
    pub(crate) key_down: bool,
    press: Press,
    /// What this person put down last, and when (`FrameClock::elapsed_s`, as every time here).
    last: Option<(Last, f64)>,
    /// What others hold out to this person, the oldest first, and whether they have reached for it.
    offers: Vec<(Lying, bool)>,
    /// What this person holds out.
    out: Option<HeldOut>,
    /// Sent on this connection, by their ids, and when the last one was.
    sent: Vec<String>,
    sent_at: Option<f64>,
    /// The home whose list the server was asked for on this connection, when, and whether it has come (`Mine::knows`).
    asked_for: Option<(String, f64)>,
    listed: bool,
    /// Something has left or come since the game was last saved, and the server is told nothing until it is.
    unsaved: bool,
    /// It could not be saved: not again before then.
    save_after: f64,
    /// The lines that brought something here, for the server to hear once that is saved.
    had: Vec<String>,
    /// What this person has borrowed, by the server's ids (engine/lending.rs).
    pub(crate) loans: Vec<String>,
}

impl Giving {
    /// The window has lost the keyboard: whatever the key was about to do, it does not.
    pub(crate) fn lose_key(&mut self) {
        (self.key_down, self.press) = (false, Press::Up);
    }

    /// Is the game to be saved now, for the server to be told of what has left and come?
    pub(crate) fn wants_save(&self, now: f64) -> bool {
        self.unsaved && now >= self.save_after
    }

    /// The game has been saved, or could not be.
    pub(crate) fn on_saved(&mut self, saved: bool, now: f64) {
        self.unsaved &= !saved;
        self.save_after = if saved { 0.0 } else { now + SAVE_AGAIN_S };
    }

    /// The next word to `server` about the home `home`, if it is time for one, and none while anything here is not saved: ask
    /// for its list, after a welcome or a save that was put back, until it comes; say what of it is saved; and put down what is held.
    fn next_word(&mut self, ts: &mut Gifts, home: &str, server: &str, now: f64) -> Option<Value> {
        if self.unsaved {
            return None;
        }
        let again = std::mem::take(&mut ts.drops_recheck);
        if again || self.asked_for.as_ref().is_none_or(|(of, at)| of != home || (!self.listed && now - at >= ASK_AGAIN_S)) {
            (self.asked_for, self.listed) = (Some((home.to_string(), now)), false);
            if again {
                self.sent.clear();
            }
            return Some(json!({ "type": "game_moves_request", "home": home }));
        }
        if self.sent_at.is_some_and(|t| now - t < SPACING_S) {
            return None;
        }
        let word = if self.had.is_empty() {
            let h = ts.drops_held.iter().find(|h| h.server == server && !self.sent.contains(&h.id))?;
            self.sent.push(h.id.clone());
            json!({ "type": "game_put_down", "id": h.id, "home": home, "goods": h.goods, "at": h.at, "to": h.to })
        } else {
            json!({ "type": "game_moves_had", "home": home, "ids": std::mem::take(&mut self.had) })
        };
        self.sent_at = Some(now);
        Some(word)
    }
}

/// The key that puts down what is in the hand.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Press {
    #[default]
    Up,
    Since(f64),
    /// Held for long enough, and it has done what it does.
    Done,
}

/// What the key does now.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Does {
    Nothing,
    /// It is held, and this far, 0 to 1.
    Fills(f32),
    PutDown,
    PickUpAgain,
}

impl Press {
    /// The key is `down` or not, now; `can` says whether there is anything it can do here.
    fn next(self, down: bool, can: bool, now: f64, hold_s: f32) -> (Press, Does) {
        match self {
            _ if !can => (if down { Press::Done } else { Press::Up }, Does::Nothing),
            Press::Since(_) if !down => (Press::Up, Does::PickUpAgain),
            _ if !down => (Press::Up, Does::Nothing),
            Press::Done => (Press::Done, Does::Nothing),
            Press::Up => (Press::Since(now), Does::Fills(0.0)),
            Press::Since(t) => match (now - t) as f32 {
                s if s >= hold_s => (Press::Done, Does::PutDown),
                s => (self, Does::Fills(s / hold_s)),
            },
        }
    }
}

/// Something this person holds out to somebody, until the server says that it is over.
#[derive(Debug, Clone, PartialEq)]
struct HeldOut {
    /// This game's id for it, and the server's once that has answered.
    held: String,
    id: Option<String>,
    what: String,
    /// Whoever it is held out to, and whether it has been called off because this person blocked them.
    to: Person,
    off: bool,
}

#[derive(Debug, Clone, PartialEq)]
enum Last {
    Own(hecs::Entity),
    Shared(String),
}

fn rules(state: &EngineState) -> Rules {
    state.data_store.get::<Rules>(giving::FILE).cloned().unwrap_or_default()
}

fn items_of(data: &DataStore) -> Option<&ItemRegistry> {
    data.get::<ItemRegistry>("item_registry")
}

fn items(state: &EngineState) -> Option<&ItemRegistry> {
    items_of(&state.data_store)
}

/// "3 Rope", in this game's own words for it.
fn words(items: Option<&ItemRegistry>, g: &Goods) -> String {
    let name = items.and_then(|r| r.items.get(&g.item)).map_or(g.item.as_str(), |d| d.name.as_str());
    humanity_core::amount::named(&g.item, g.qty, name)
}

fn toast(state: &mut EngineState, words: String, kind: ToastKind) {
    state.gui_state.shell.pending_toasts.push((words, kind));
}

/// The key that puts a thing down and the Use key, as this person has them.
fn key_name(state: &EngineState, a: GameAction) -> String {
    pretty_key_name(state.gui_state.prefs.keybinds.pair(a).0)
}

/// Do others see what is put down here: is this person aboard, in a server's shared world?
fn shared_here(state: &EngineState) -> bool {
    state.game_joined && state.game_welcomed && !state.gui_state.world_people.copresence_solo && state.aboard_station
}

/// Is this person about in the world, on their feet, with their hands their own?
fn about(state: &EngineState) -> bool {
    let g = &state.gui_state;
    state.world_loaded && state.camera.mode.walks_body() && !g.build.showroom_active && !g.build.construction_active && g.world.player_death_cause.is_none() && state.driving_vehicle.is_none()
}

/// Once a frame: the prompt at a thing in reach, the key, what the backpack's page asks for, and a server's part.
pub(crate) fn frame(state: &mut EngineState) {
    let now = state.clock.elapsed_s;
    with_server(state, now);
    for id in state.giving.over_by_a_block(|p| crate::engine::block::is_blocked_person(&state.gui_state, p)) {
        send(state, json!({ "type": "game_offer_off", "id": id }));
    }
    crate::engine::lending::frame(state);
    let at = target(state);
    let prompt = at.map(|(e, _)| prompt(state, e)).or_else(|| person(state).map(|p| person_prompt(state, &p))).unwrap_or_default();
    let offer = state.giving.offers.first().map(|(l, _)| offer_words(state, l)).unwrap_or_default();
    let eye = eye(state);
    let gone = |c: &PersonCard| !is_near(&state.game_world.world, &c.person, eye) || crate::engine::block::is_blocked_person(&state.gui_state, &c.person);
    let closes = state.gui_state.world.giving.person.as_ref().is_some_and(gone);
    let unplaced = state.gui_state.world.giving.person.as_ref().filter(|c| c.stands.is_none()).and_then(|c| stands(state, &c.person));
    let view = &mut state.gui_state.world.giving;
    (view.prompt, view.offer) = (prompt, offer);
    if closes {
        view.person = None;
    }
    if let (Some(card), Some(place)) = (view.person.as_mut(), unplaced) {
        card.stands = Some(place);
    }
    key(state, now);
    if let Some(ask) = state.gui_state.world.giving.ask.take() {
        let_go(state, Some(ask), now);
    }
}

/// Where this person looks from, in the metres in which other people stand.
fn eye(state: &EngineState) -> Vec3 {
    state.home_frame().to_home(state.camera.position)
}

/// Does somebody who stands at `at` stand within `most` metres of `eye`, on the same floor?
fn beside(eye: Vec3, at: Vec3, most: f32) -> bool {
    let d = at - eye;
    d.x.hypot(d.z) <= most && d.y.abs() <= STOREY_M
}

/// Is `who` here, near `eye`?
fn is_near(world: &hecs::World, who: &Person, eye: Vec3) -> bool {
    world.query::<(&Transform, &RemotePlayer)>().iter().any(|(t, p)| p.person.who == who.who && beside(eye, t.position, CARD_M))
}

/// Half of how wide a person is taken to be, arms and all, metres.
const HALF_WIDE_M: f32 = 0.4;

/// Where `who` stands in the window, so that their card stands beside them (gui/pages/person_card.rs). None while they are not in view.
fn stands(state: &EngineState, who: &Person) -> Option<Stands> {
    let (at, top) = state
        .game_world
        .world
        .query::<(&Transform, &RemotePlayer)>()
        .iter()
        .find(|(_, p)| p.person.who == who.who)
        .map(|(t, p)| (t.position, crate::engine::net_route::remote_figure_top(t.position, p.look.as_ref())))?;
    let head = state.home_frame().to_render(Vec3::new(at.x, top, at.z));
    let (view, aside) = (state.camera.view_projection_matrix(), state.camera.right() * HALF_WIDE_M);
    let window = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::splat(1.0));
    let [left, mid, right] = [-aside, Vec3::ZERO, aside].map(|by| crate::gui::pages::hud::world_to_screen(head + by, view, window));
    Some(Stands { left: left?.x, right: right?.x, top: mid?.y })
}

/// Whoever this person faces, near enough for their card.
pub(crate) fn faced(state: &EngineState) -> Option<hecs::Entity> {
    let faced = state.targeted_person?;
    let at = state.game_world.world.get::<&Transform>(faced).ok()?.position;
    beside(eye(state), at, CARD_M).then_some(faced)
}

/// The person this one faces and could hold something out to. Nobody who is blocked, and nobody while the Use key belongs to
/// something else.
fn person(state: &EngineState) -> Option<Person> {
    if !shared_here(state) || !about(state) || crate::engine::death_pack::e_is_taken(state) || !state.gui_state.world.death_pack.prompt.is_empty() {
        return None;
    }
    let faced = state.targeted_person?;
    let at = state.game_world.world.get::<&Transform>(faced).ok()?.position;
    let p = state.game_world.world.get::<&RemotePlayer>(faced).ok()?;
    if !beside(eye(state), at, rules(state).reach_m as f32) {
        return None;
    }
    (!p.person.who.is_empty() && !crate::engine::block::hides_player(&state.gui_state, &p)).then(|| p.person.clone())
}

/// What the Use key does at a person: takes what they hold out, or opens their card.
fn person_prompt(state: &EngineState, p: &Person) -> String {
    let (use_key, name) = (key_name(state, GameAction::Interact), p.called());
    match state.giving.offers.iter().find(|(l, _)| l.by.who == p.who) {
        Some((l, _)) => i18n::tf("giving.take", &[("key", &use_key), ("items", &described(state, &l.goods)), ("name", &name)]),
        // A visitor can pick nothing up (relay: visitors.rs).
        None => i18n::tf(if p.visitor { "giving.with_visitor" } else { "giving.with" }, &[("key", &use_key), ("name", &name)]),
    }
}

/// What is held out to this person, by whom, and what they can do about it.
fn offer_words(state: &EngineState, l: &Lying) -> String {
    let (take, no) = (key_name(state, GameAction::Interact), key_name(state, GameAction::DropThing));
    i18n::tf("giving.offered", &[("name", &l.by.called()), ("items", &described(state, &l.goods)), ("key", &take), ("no", &no)])
}

/// Hold it, and what is in the hand is put down; tap it, and what was put down last is picked up again.
fn key(state: &mut EngineState, now: f64) {
    let hold = rules(state).hold_s;
    let can = about(state) && state.gui_state.shell.active_page == crate::gui::GuiPage::None && !state.gui_state.in_world_modal_open();
    let (press, does) = state.giving.press.next(state.giving.key_down, can, now, hold);
    state.giving.press = press;
    state.gui_state.world.giving.held = None;
    match does {
        Does::Nothing => {}
        Does::Fills(share) => state.gui_state.world.giving.held = Some(share),
        Does::PutDown => let_go(state, None, now),
        Does::PickUpAgain => tapped(state, now),
    }
}

/// What a tap of the key does.
#[derive(Debug, Clone, PartialEq)]
enum Tap {
    /// What is held out under this id goes back to whoever holds it out.
    Off(String),
    /// What this person holds out is still on its way there.
    Wait,
    /// What they put down last is picked up again.
    Again,
}

impl Giving {
    /// No thanks to what is held out to this person, or else what they hold out is back, or else what they put down last.
    fn tap(&self) -> Tap {
        match (self.offers.first(), &self.out) {
            (Some((l, _)), _) => Tap::Off(l.id.clone()),
            (None, Some(out)) => out.id.clone().map_or(Tap::Wait, Tap::Off),
            (None, None) => Tap::Again,
        }
    }

    /// What is over because this person has blocked somebody, on this device or another: what that one holds out to them, and what
    /// they hold out to that one. The server's ids, for each to be called off, once.
    fn over_by_a_block(&mut self, blocked: impl Fn(&Person) -> bool) -> Vec<String> {
        let mut over: Vec<String> = Vec::new();
        self.offers.retain(|(l, _)| {
            let stays = !blocked(&l.by);
            if !stays {
                over.push(l.id.clone());
            }
            stays
        });
        // One that the server has no id for yet waits until it has. Whether it was taken before that is still said.
        if let Some(HeldOut { id: Some(id), to, off, .. }) = &mut self.out {
            if !*off && blocked(to) {
                *off = true;
                over.push(id.clone());
            }
        }
        over
    }

    /// The server's word about something held out: to this person (`blocked`: by somebody they have blocked), by them, or that it
    /// is over.
    fn hear(&mut self, v: &Value, blocked: impl Fn(&Person) -> bool) -> Heard {
        if let Ok(l) = serde_json::from_value::<Lying>(v["thing"].clone()) {
            if blocked(&l.by) {
                return Heard::Off(l.id);
            }
            if self.offers.len() < MOST_OFFERS && self.offers.iter().all(|(o, _)| o.id != l.id) {
                self.offers.push((l, false));
                return Heard::Came;
            }
        }
        if let (Some(held), Some(out)) = (v["held"].as_str(), &mut self.out) {
            if out.held == held {
                out.id = v["id"].as_str().map(str::to_string);
            }
        }
        let Some(over) = v["over"].as_str() else { return Heard::Nothing };
        self.offers.retain(|(l, _)| l.id != over);
        let out = self.out.take_if(|o| o.id.as_deref() == Some(over));
        out.filter(|_| v["taken"] == true).map_or(Heard::Nothing, Heard::Taken)
    }
}

/// What the server's word about something held out comes to.
#[derive(Debug, Clone, PartialEq)]
enum Heard {
    Nothing,
    /// Something is held out to this person.
    Came,
    /// It is from somebody they have blocked: it is called off, and nothing is said of it.
    Off(String),
    /// What they held out was taken.
    Taken(HeldOut),
}

fn tapped(state: &mut EngineState, now: f64) {
    match state.giving.tap() {
        Tap::Off(id) => send(state, json!({ "type": "game_offer_off", "id": id })),
        Tap::Wait => {}
        Tap::Again => again(state, now),
    }
}

/// Put down what `asked` says, or else what is in the hand, for anybody or for whoever it says, and say so.
fn let_go(state: &mut EngineState, asked: Option<PutDownAsk>, now: f64) {
    let seen = shared_here(state);
    let (from, to) = asked.map_or((Source::Hand(None), None), |a| (a.from, a.to));
    if !about(state) || (to.is_some() && !seen) {
        return toast(state, i18n::t("giving.not_here").to_string(), ToastKind::Info);
    }
    // What is borrowed is not theirs to put down or to give.
    if let Source::Hand(which) = &from {
        if crate::engine::lending::let_go_of_loan(state, *which) {
            return;
        }
    }
    if seen && !mine(state).knows() {
        return toast(state, i18n::t("giving.one_moment").to_string(), ToastKind::Info);
    }
    if let (Some(_), Some(out)) = (&to, &state.giving.out) {
        let said = i18n::tf("giving.hands_full", &[("items", &out.what), ("name", &out.to.called())]);
        return toast(state, said, ToastKind::Info);
    }
    let Some(place) = spot(state, &rules(state)) else { return toast(state, i18n::t("giving.no_floor").to_string(), ToastKind::Info) };
    let goods = match from {
        Source::Pack(g) => match out_of_pack(&mut state.game_world.world, &state.gui_state, g) {
            Some(g) => g,
            None => return toast(state, i18n::t("giving.not_free").to_string(), ToastKind::Info),
        },
        Source::Hand(which) => match out_of_hand(&mut state.game_world.world, items_of(&state.data_store), which) {
            Some((g, outfit)) => {
                state.gui_state.player.outfit = outfit;
                g
            }
            None => {
                let key = key_name(state, GameAction::Inventory);
                return toast(state, i18n::tf("giving.hand_empty", &[("key", &key)]), ToastKind::Info);
            }
        },
    };
    let what = words(items(state), &goods);
    let name = to.as_ref().map(|p| p.called().to_string());
    if let (true, PackPlace::Aboard { at }) = (seen, &place) {
        let server = this_server(state);
        mine(state).hold(goods, server, *at, to);
    } else {
        let rules = rules(state);
        let (e, over) = giving::put_down(&mut state.game_world.world, goods, place, &rules);
        for g in over {
            to_storage(&mut state.gui_state, items_of(&state.data_store), &g);
        }
        state.giving.last = Some((Last::Own(e), now));
    }
    state.pending_sfx.push(("sfx.inventory_drop", "audio/ui/inventory_drop.ogg"));
    let key = key_name(state, GameAction::DropThing);
    let said = match name {
        Some(name) => i18n::tf("giving.held_out", &[("items", &what), ("name", &name), ("key", &key)]),
        None => i18n::tf(if seen { "giving.down_shared" } else { "giving.down" }, &[("items", &what), ("key", &key)]),
    };
    toast(state, said, ToastKind::Info);
}

/// Take what is in the hand out of it, in `which` or the first that holds anything: that, and what the person wears then.
fn out_of_hand(world: &mut hecs::World, items: Option<&ItemRegistry>, which: Option<&str>) -> Option<(Goods, Outfit)> {
    let p = player(world)?;
    let known = items?;
    let mut outfit = world.get::<&mut Outfit>(p).ok()?;
    let slot = HANDS.into_iter().filter(|h| which.is_none_or(|w| w == *h)).find(|h| outfit.equipped.get(*h).is_some_and(|id| known.items.contains_key(id)))?;
    let (item, wear, quality) = outfit.take_off(slot)?;
    Some((Goods { item, qty: 1, wear, quality, age_s: 0.0 }, (*outfit).clone()))
}

/// Take `picked` out of the backpack, if all of it is there and none of it is on its way somewhere else.
fn out_of_pack(world: &mut hecs::World, gs: &GuiState, picked: Goods) -> Option<Goods> {
    let p = player_with_gifts(world)?;
    let leaving = |ops: &[humanity_systems::inventory::TransferOp]| ops.iter().filter(|o| !o.add && o.item_id == picked.item).map(|o| o.qty).sum::<u32>();
    let mut q = world.query_one::<(&mut Inventory, &Gifts)>(p);
    let (pack, ts) = q.get().ok()?;
    let queued: u32 = ts.pending.iter().map(|(_, m)| leaving(m)).sum::<u32>() + leaving(&gs.acting.pending_inventory_transfers);
    if picked.qty == 0 || pack.count_item(&picked.item).saturating_sub(queued) < picked.qty {
        return None;
    }
    let (_, age_s) = pack.remove_worn_aged(&picked.item, picked.qty, picked.wear, picked.quality);
    Some(Goods { age_s, ..picked })
}

/// Where a thing goes that this person puts down now.
pub(crate) fn place_ahead(state: &EngineState) -> Option<PackPlace> {
    spot(state, &rules(state))
}

/// Where a thing goes that is put down now: a little ahead, on this side of any wall, on the floor one stands on.
fn spot(state: &EngineState, rules: &Rules) -> Option<PackPlace> {
    let (eye, look) = (state.camera.position, state.camera.forward());
    if state.aboard_station {
        let ahead = Vec3::new(look.x, 0.0, look.z).normalize_or_zero() * rules.ahead_m;
        let there = humanity_ship::wall_collision::resolve(eye, eye + ahead, FROM_WALL_M, &state.wall_colliders, &state.shut_doors);
        let floor = |at| crate::engine::home_plot::floor_for_placement(state, at);
        let mine = floor(eye).filter(|y| (eye.y - state.controller.eye_height() - y).abs() <= STANDS_M)?;
        let (at, y) = floor(there).filter(|y| (y - mine).abs() <= STEP_M).map_or((eye, mine), |y| (there, y));
        return Some(PackPlace::Aboard { at: state.home_frame().to_home(Vec3::new(at.x, y, at.z)).to_array() });
    }
    // On a planet: the ground under a point that far ahead, as for a pack left where one fell.
    let body = state.frame_lock_body.as_deref()?;
    let up = state.frame_lock_anchor.normalize_or_zero();
    let to = render_rot(state).inverse() * look.as_dvec3();
    let ahead = (to - up * to.dot(up)).normalize_or_zero() * f64::from(rules.ahead_m);
    let site = crate::engine::death_pack::FallSite {
        lock_body: Some(body),
        lock_anchor: state.frame_lock_anchor + ahead,
        ground: Some(crate::engine::planet_build::GroundSources {
            defs: &state.planet_defs,
            heightmaps: &state.planet_heightmaps,
            tiles: &state.terrain_tiles,
            ocean: state.ocean_mask.as_ref(),
            chunk_states: &state.planet_chunk_states,
        }),
        feet: Vec3::ZERO,
        eye_height: state.controller.eye_height(),
        floor_under: 0.0,
    };
    crate::engine::death_pack::spot_for_death(&site, &state.gui_state).filter(|s| s.landing == Landing::WhereYouFell).map(|s| s.place)
}

/// The turn of the ground's frame as it is drawn.
fn render_rot(state: &EngineState) -> glam::DQuat {
    use crate::engine::planet_build as pb;
    pb::body_render_rot(state.station_ride, state.station_world_rot, pb::frame_body_rot(state))
}

/// How one is drawn: which of the stores' boxes, and how large, by what it holds.
fn look_of(items: Option<&ItemRegistry>, g: &Goods) -> (usize, Vec3) {
    let kind = stock_piles::kind_for_class(items.map_or("", |r| r.class_for(&g.item)));
    let whole = [stock_piles::CRATE_SIZE, stock_piles::SACK_SIZE, stock_piles::BARREL_SIZE][kind];
    let litres = items.map_or(0.0, |r| r.volume_for(&g.item)) * g.qty as f32;
    (kind, whole * (litres / stock_piles::UNIT_VOLUME_L[kind]).cbrt().clamp(SMALLEST, 1.0))
}

/// Is it from somebody this person has blocked? Then it is not here for them, as whoever put it down is not: it is not drawn, and
/// they can't pick it up. Everybody else can.
fn from_blocked(gui: &GuiState, d: &Dropped) -> bool {
    d.shared.as_ref().is_some_and(|s| crate::engine::block::is_blocked_person(gui, &s.by))
}

/// The thing in reach that is faced, and how far it is. None while the Use key belongs to something else, as for a pack left
/// behind, which comes before it.
fn target(state: &EngineState) -> Option<(hecs::Entity, f64)> {
    if crate::engine::death_pack::e_is_taken(state) || !state.gui_state.world.death_pack.prompt.is_empty() {
        return None;
    }
    let rules = rules(state);
    let eye = crate::engine::ipc::camera_home_position(state.camera.position, state.home_frame());
    let walls = crate::engine::built_uses::reach_blockers(state, true);
    let mut best: Option<(hecs::Entity, f64)> = None;
    for (e, d) in state.game_world.world.query::<(hecs::Entity, &Dropped)>().iter().filter(|(_, d)| !from_blocked(&state.gui_state, d)) {
        let half = look_of(items(state), &d.goods).1.y * 0.5;
        let Some(m) = crate::engine::death_pack::in_reach(state, &d.place, f64::from(half), rules.reach_m, rules.facing_cos) else { continue };
        let behind = matches!(&d.place, PackPlace::Aboard { at } if walls.blocked(eye, Vec3::from_array(*at) + Vec3::Y * half));
        if !behind && best.is_none_or(|b| m < b.1) {
            best = Some((e, m));
        }
    }
    best
}

/// The words for food that is no longer fresh.
fn how_old(g: &Goods) -> Option<&'static str> {
    let share = g.age_s / humanity_systems::food::keeps_s(&g.item)?;
    (share > NOT_LONG).then_some(if share >= 1.0 { "giving.gone_bad" } else { "giving.not_long" })
}

/// What it is, and how it is: how worn, how good, and whether food is still fresh.
fn described(state: &EngineState, g: &Goods) -> String {
    let what = words(items(state), g);
    let how = crate::gui::pages::hud::giving::how_it_is(&state.gui_state, &g.item, g.wear, g.quality);
    let how: Vec<&str> = how.as_deref().into_iter().chain(how_old(g).map(|k| i18n::t(k))).collect();
    if how.is_empty() {
        return what;
    }
    i18n::tf("giving.how_it_is", &[("items", &what), ("state", &how.join(i18n::t("common.list_separator")))])
}

/// What the Use key does at `e`, what it is, how it is, and whose it was.
fn prompt(state: &EngineState, e: hecs::Entity) -> String {
    let Ok(d) = state.game_world.world.get::<&Dropped>(e) else { return String::new() };
    let what = described(state, &d.goods);
    let by = d.shared.as_ref().filter(|s| !s.mine);
    let key = key_name(state, GameAction::Interact);
    if d.shared.as_ref().is_some_and(|s| s.lent) {
        return match by {
            Some(s) => i18n::tf("giving.loan.borrow_from", &[("key", &key), ("items", &what), ("name", &s.by.called())]),
            None => i18n::tf("giving.loan.borrow", &[("key", &key), ("items", &what)]),
        };
    }
    match by {
        Some(s) => i18n::tf("giving.pick_up_from", &[("key", &key), ("items", &what), ("name", &s.by.called())]),
        None => i18n::tf("giving.pick_up", &[("key", &key), ("items", &what)]),
    }
}

/// The Use key at a thing in reach, or at a person. False when there is neither, so that the key goes on to the next.
pub(crate) fn activate(state: &mut EngineState) -> bool {
    if state.gui_state.world.giving.prompt.is_empty() {
        return false;
    }
    if let Some((e, _)) = target(state) {
        pick_up(state, e);
        return true;
    }
    let Some(person) = person(state) else { return false };
    if state.giving.offers.iter().any(|(l, _)| l.by.who == person.who) {
        let r = mine(state).takes(&person.who);
        reached(state, r);
    } else {
        state.gui_state.world.giving.person = Some(PersonCard { person, ..Default::default() });
        // As for any card in the world: nobody walks on while the keys are the card's.
        state.controller.stop_movement();
        state.data_store.insert("input_state", humanity_core::input::InputState::default());
    }
    true
}

/// Pick up again what was put down last, if that was a moment ago, nobody has it and it is still in reach.
fn again(state: &mut EngineState, now: f64) {
    let rules = rules(state);
    let Some((last, _)) = state.giving.last.clone().filter(|(_, t)| now - *t <= rules.again_s) else { return };
    let found = {
        let world = &state.game_world.world;
        let is_it = |e: hecs::Entity, d: &Dropped| match &last {
            Last::Own(o) => *o == e && d.shared.is_none(),
            Last::Shared(id) => d.shared.as_ref().is_some_and(|s| s.id == *id),
        };
        let found = world.query::<(hecs::Entity, &Dropped)>().iter().find(|(e, d)| is_it(*e, d)).map(|(e, d)| (e, d.place.clone()));
        // Whichever way they look.
        found.filter(|(_, at)| crate::engine::death_pack::in_reach(state, at, 0.0, rules.reach_m, -1.0).is_some()).map(|(e, _)| e)
    };
    if let Some(e) = found {
        pick_up(state, e);
    }
}

/// What came of reaching for a thing.
#[derive(Debug, PartialEq)]
enum Reached {
    /// It is in the backpack.
    Got(Goods),
    NoRoom(Goods),
    /// A server keeps it: ask that for `id`, for the home `home`.
    Ask { id: String, home: String },
    /// It is not there, or has been asked for.
    Nothing,
}

/// Reach for `e`: all of it or none. One that a server keeps is asked for once.
fn reach_for(world: &mut hecs::World, items: Option<&ItemRegistry>, e: hecs::Entity) -> Reached {
    let Some((p, d)) = player(world).zip(world.get::<&Dropped>(e).ok().map(|d| (*d).clone())) else { return Reached::Nothing };
    // What is borrowed goes into the hand (`pick_up` has looked whether there is one for it).
    let lent = d.shared.as_ref().is_some_and(|s| s.lent);
    if !lent && !world.get::<&Inventory>(p).is_ok_and(|pack| d.goods.fit(&pack, items)) {
        return Reached::NoRoom(d.goods);
    }
    match (d.shared, home_id(world)) {
        (None, _) => {
            giving::take(world, e);
            if let Ok(mut pack) = world.get::<&mut Inventory>(p) {
                d.goods.put_in(&mut pack, items);
            }
            Reached::Got(d.goods)
        }
        (Some(s), Some(home)) if !s.asked => {
            if let Some(s) = world.get::<&mut Dropped>(e).ok().as_mut().and_then(|d| d.shared.as_mut()) {
                s.asked = true;
            }
            Reached::Ask { id: s.id, home }
        }
        _ => Reached::Nothing,
    }
}

/// Pick up all of `e`, or say that there is no room.
fn pick_up(state: &mut EngineState, e: hecs::Entity) {
    let lent = state.game_world.world.get::<&Dropped>(e).ok().filter(|d| d.shared.as_ref().is_some_and(|s| s.lent)).map(|d| d.goods.item.clone());
    if let Some(Err(why)) = lent.map(|item| crate::engine::lending::could_take(state, &item)) {
        return toast(state, i18n::t(why).to_string(), ToastKind::Info);
    }
    let r = reach_for(&mut state.game_world.world, items_of(&state.data_store), e);
    reached(state, r);
}

/// Say what came of it, or ask the server.
fn reached(state: &mut EngineState, r: Reached) {
    match r {
        Reached::Got(g) => {
            state.giving.last = None;
            let what = words(items(state), &g);
            got(state, &what);
        }
        Reached::NoRoom(g) => {
            let what = words(items(state), &g);
            toast(state, i18n::tf("giving.no_room", &[("items", &what)]), ToastKind::Info);
        }
        Reached::Ask { id, home } => send(state, json!({ "type": "game_pick_up", "id": id, "home": home })),
        Reached::Nothing => {}
    }
}

fn got(state: &mut EngineState, what: &str) {
    state.pending_sfx.push(("sfx.inventory_pickup", "audio/ui/inventory_pickup.ogg"));
    toast(state, i18n::tf("giving.got", &[("items", &what)]), ToastKind::Info);
}

fn send(state: &EngineState, msg: Value) {
    if let Some(ws) = state.gui_state.chat.ws_client.as_ref() {
        ws.send(&msg.to_string());
    }
}

/// File `g` in home storage.
fn to_storage(gui: &mut GuiState, items: Option<&ItemRegistry>, g: &Goods) {
    let name = items.and_then(|r| r.items.get(&g.item)).map_or_else(|| g.item.clone(), |d| d.name.clone());
    let from = PlacedItem { key: g.item.clone(), name: name.clone(), qty: g.qty, container: stock_piles::home_store(gui), wear: g.wear, quality: g.quality, age_s: g.age_s };
    crate::gui::return_to_storage(&mut gui.build.placed_items, &g.item, g.qty, Some(&from), &name);
}

/// Take `n` of `item` out of home storage; how many were not there.
fn out_of_storage(gui: &mut GuiState, item: &str, mut n: u32) -> u32 {
    let placed = &mut gui.build.placed_items;
    for p in placed.iter_mut().filter(|p| p.key == item) {
        let takes = p.qty.min(n);
        (p.qty, n) = (p.qty - takes, n - takes);
    }
    placed.retain(|p| p.qty > 0 || p.key != item);
    n
}

/// `g` goes into `pack`, and what has no room there into home storage, as it is, with a word about it.
fn receive(pack: &mut Inventory, gui: &mut GuiState, items: Option<&ItemRegistry>, g: &Goods) {
    let qty = g.put_in(pack, items);
    if qty > 0 {
        let over = Goods { qty, ..g.clone() };
        to_storage(gui, items, &over);
        gui.world_notice(i18n::tf("giving.over", &[("items", &words(items, &over))]));
    }
}

/// After the systems' tick, in the world and alive: what has lain about too long in a world of one's own is brought home.
pub(crate) fn after_tick(world: &mut hecs::World, data: &DataStore, gui: &mut GuiState, world_loaded: bool, dt: f32) {
    if !world_loaded || gui.world.player_death_cause.is_some() {
        return;
    }
    let shipped = Rules::default();
    let late = giving::too_long(world, f64::from(dt), data.get::<Rules>(giving::FILE).unwrap_or(&shipped));
    for g in late {
        brought_home(gui, items_of(data), &g);
    }
}

/// It is in home storage now, with a word about it.
fn brought_home(gui: &mut GuiState, items: Option<&ItemRegistry>, g: &Goods) {
    to_storage(gui, items, g);
    gui.world_notice(i18n::tf("giving.brought_home", &[("items", &words(items, g))]));
}

// ── In a server's shared world ───────────────────────────────────────────────────────────────────

/// A line of the server's list for this person.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub(crate) struct Line {
    pub id: String,
    pub way: Way,
    pub goods: Goods,
    /// The server knows that what it brought is saved here.
    #[serde(default)]
    pub had: bool,
}

/// The server this game talks to, as it is written beside what is held for it.
fn this_server(state: &EngineState) -> String {
    crate::gui::pages::chat::norm_server_url(&state.gui_state.chat.connected_server_url)
}

/// The id a line is settled under, beside the backpack.
fn settled_as(l: &Line) -> String {
    let what = match l.way {
        Way::Down => "put-down",
        Way::Up => "picked-up",
        Way::Home => "brought-home",
        Way::Back => "given-back",
    };
    format!("{what}:{}", l.id)
}

/// What a word of the server's comes to, for whoever plays to be told or to answer.
#[derive(Debug, Clone, PartialEq)]
enum Says {
    /// In the backpack: picked up, or taken from somebody's hand.
    Got(Goods),
    /// In the backpack again: nobody took it.
    Back(Goods),
    /// The server said no, and `why`: to what was to be put down (`held`), for `to` if it was held out, or to what was reached for.
    No { goods: Goods, held: bool, to: String, why: String },
    /// What was reached for: somebody else was quicker.
    Gone,
    Offer(Heard),
}

/// All of one person's that giving changes. The tests of two games and a server have nothing else (giving_together_tests.rs).
struct Mine<'a> {
    world: &'a mut hecs::World,
    gui: &'a mut GuiState,
    items: Option<&'a ItemRegistry>,
    giving: &'a mut Giving,
}

fn mine(state: &mut EngineState) -> Mine<'_> {
    Mine { world: &mut state.game_world.world, gui: &mut state.gui_state, items: items_of(&state.data_store), giving: &mut state.giving }
}

impl Mine<'_> {
    /// Has the server told this game what has left and come, since it was loaded and since it joined? Until then something here may be
    /// somebody else's by now, in a save that is older than that, and nothing is put down.
    fn knows(&self) -> bool {
        self.giving.listed && player(self.world).and_then(|p| self.world.get::<&Gifts>(p).ok()).is_some_and(|ts| !ts.drops_recheck)
    }

    /// `goods` have left the hand or the backpack: they are kept until `server` has them, to lie at `at`, or for `to` to take.
    fn hold(&mut self, goods: Goods, server: String, at: [f32; 3], to: Option<Person>) {
        let id = format!("{:016x}", rand::random::<u64>());
        let to = to.map(|to| {
            let who = to.who.clone();
            self.giving.out = Some(HeldOut { held: id.clone(), id: None, what: words(self.items, &goods), to, off: false });
            who
        });
        self.giving.unsaved = true;
        let Some(p) = player_with_gifts(self.world) else { return };
        if let Ok(mut ts) = self.world.get::<&mut Gifts>(p) {
            ts.drops_held.push(DropHeld { id, server, goods, at, to });
        }
    }

    /// Take what `who`, the server's code for somebody, holds out: all of it or none, and it is asked for once.
    fn takes(&mut self, who: &str) -> Reached {
        let Some((l, asked)) = self.giving.offers.iter_mut().find(|(l, _)| l.by.who == who) else { return Reached::Nothing };
        let world = &*self.world;
        if !player(world).and_then(|p| world.get::<&Inventory>(p).ok()).is_some_and(|pack| l.goods.fit(&pack, self.items)) {
            return Reached::NoRoom(l.goods.clone());
        }
        match home_id(self.world) {
            Some(home) if !std::mem::replace(asked, true) => Reached::Ask { id: l.id.clone(), home },
            _ => Reached::Nothing,
        }
    }

    /// A word of the server's: what it comes to, or None when it is about something else.
    fn hears(&mut self, v: &Value, in_shared_world: bool, now: f64) -> Option<Vec<Says>> {
        match v["type"].as_str()? {
            "game_moves" => match serde_json::from_value::<Vec<Line>>(v["moves"].clone()) {
                Ok(moves) => {
                    let came = settle(self.world, self.gui, self.items, v["home"].as_str().unwrap_or(""), moves);
                    self.giving.unsaved |= came.changed;
                    self.giving.had.extend(came.had);
                    self.giving.listed |= v["all"] == true;
                    return Some(came.up.into_iter().map(Says::Got).chain(came.back.into_iter().map(Says::Back)).collect());
                }
                Err(e) => log::warn!("Things put down: the server's list could not be read: {e}"),
            },
            "game_lying" if in_shared_world => {
                let gone: Vec<String> = serde_json::from_value(v["gone"].clone()).unwrap_or_default();
                giving::hide(self.world, &gone);
                let things: Vec<Lying> = serde_json::from_value(v["things"].clone()).unwrap_or_default();
                if let Some(mine) = things.iter().find(|t| !t.lent && t.mine) {
                    self.giving.last = Some((Last::Shared(mine.id.clone()), now));
                }
                giving::show(self.world, things, false);
            }
            "game_offer" if in_shared_world => {
                let gui = &*self.gui;
                return Some(vec![Says::Offer(self.giving.hear(v, |p| crate::engine::block::is_blocked_person(gui, p)))]);
            }
            "game_lying" | "game_offer" => {}
            "game_giving_refused" => {
                let (id, why) = (v["id"].as_str().unwrap_or(""), v["why"].as_str().unwrap_or(""));
                let to = self.giving.out.take_if(|o| o.held == id && why != "too_soon").map(|o| o.to.called().to_string()).unwrap_or_default();
                if let Some((_, asked)) = self.giving.offers.iter_mut().find(|(l, _)| l.id == id) {
                    *asked = false;
                }
                // Of one that is gone, everybody there has heard before.
                return Some(match refused(self.world, self.gui, self.items, &mut self.giving.sent, id, why) {
                    Some((goods, held)) => vec![Says::No { goods, held, to, why: why.to_string() }],
                    None if why == "gone" => vec![Says::Gone],
                    None => Vec::new(),
                });
            }
            _ => return None,
        }
        Some(Vec::new())
    }

    /// A welcome to a shared world: all that lies there, and everything held for this server is sent again.
    fn welcomed(&mut self, v: &Value) {
        giving::show(self.world, serde_json::from_value(v["lying"].clone()).unwrap_or_default(), true);
        let g = &mut *self.giving;
        g.sent.clear();
        g.had.clear();
        g.offers.clear();
        (g.out, g.asked_for, g.listed) = (None, None, false);
    }

    /// What there is to tell `server` now, if anything (`Giving::next_word`).
    fn word(&mut self, server: &str, now: f64) -> Option<Value> {
        let p = player_with_gifts(self.world)?;
        // The home's own id is made here for a new home, and the server's list goes by it.
        self.giving.unsaved |= self.world.get::<&Gifts>(p).is_ok_and(|ts| ts.home_id.is_empty());
        let home = home_id(self.world)?;
        let mut ts = self.world.get::<&mut Gifts>(p).ok()?;
        self.giving.next_word(&mut ts, &home, server, now)
    }
}

/// A server's `game_*` message about it; true when it was one (net_route.rs).
pub(crate) fn on_game_message(state: &mut EngineState, v: &Value, in_shared_world: bool) -> bool {
    let now = state.clock.elapsed_s;
    let Some(said) = mine(state).hears(v, in_shared_world, now) else { return false };
    for s in said {
        says(state, s);
    }
    true
}

/// Tell this person, or the server.
fn says(state: &mut EngineState, s: Says) {
    match s {
        Says::Got(g) => {
            let what = words(items(state), &g);
            got(state, &what);
        }
        Says::Back(g) => {
            let what = words(items(state), &g);
            toast(state, i18n::tf("giving.back", &[("items", &what)]), ToastKind::Info);
        }
        Says::No { goods, held, to, why } => {
            let what = words(items(state), &goods);
            let why: &str = match why.as_str() {
                "gone" => i18n::t("giving.why_gone"),
                "too_far" => i18n::t("giving.why_too_far"),
                "shut" => i18n::t("giving.why_shut"),
                "too_many" => i18n::t("giving.why_too_many"),
                "visitor" => i18n::t("giving.why_visitor"),
                "not_from_you" => &i18n::tf("giving.why_not_from_you", &[("name", &to), ("key", &key_name(state, GameAction::DropThing))]),
                "hands_full" => i18n::t("giving.why_hands_full"),
                _ => i18n::t("giving.why_not_kept"),
            };
            let said = i18n::tf(if held { "giving.not_down" } else { "giving.not_up" }, &[("items", &what), ("why", &why)]);
            toast(state, said, ToastKind::Info);
        }
        Says::Gone => toast(state, i18n::t("giving.too_late").to_string(), ToastKind::Info),
        Says::Offer(Heard::Nothing) => {}
        Says::Offer(Heard::Came) => state.pending_sfx.push(("sfx.inventory_pickup", "audio/ui/inventory_pickup.ogg")),
        Says::Offer(Heard::Off(id)) => send(state, json!({ "type": "game_offer_off", "id": id })),
        Says::Offer(Heard::Taken(o)) => toast(state, i18n::tf("giving.taken", &[("items", &o.what), ("name", &o.to.called())]), ToastKind::Info),
    }
}

/// The server said no to `id`: what that was, and whether it was to be put down, if there is something to say of it. One that
/// was to be put down goes into the backpack, and one that was reached for can be reached for again.
pub(crate) fn refused(world: &mut hecs::World, gui: &mut GuiState, items: Option<&ItemRegistry>, sent: &mut Vec<String>, id: &str, why: &str) -> Option<(Goods, bool)> {
    let soon = why == "too_soon";
    let p = player_with_gifts(world)?;
    if let Ok((pack, ts)) = world.query_one_mut::<(&mut Inventory, &mut Gifts)>(p) {
        if let Some(i) = ts.drops_held.iter().position(|h| h.id == id) {
            if soon {
                sent.retain(|s| s != id);
                return None;
            }
            let h = ts.drops_held.remove(i);
            receive(pack, gui, items, &h.goods);
            return Some((h.goods, true));
        }
    }
    let mut reached = world.query::<&mut Dropped>();
    let d = reached.iter().find(|d| d.shared.as_ref().is_some_and(|s| s.id == id))?;
    d.shared.as_mut()?.asked = false;
    (!soon).then(|| (d.goods.clone(), false))
}

/// What a list brought.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Came {
    /// What was picked up, or taken from somebody's hand.
    pub up: Vec<Goods>,
    /// What was held out and not taken.
    pub back: Vec<Goods>,
    /// Did anything here change?
    pub changed: bool,
    /// The lines that brought something, of which the server does not know yet that it is here.
    pub had: Vec<String>,
}

/// Do what `moves` say and this save does not know of yet, each once and in their order: what was picked up goes into the
/// backpack, what was brought home into home storage. Nothing when they are another home's.
pub(crate) fn settle(world: &mut hecs::World, gui: &mut GuiState, items: Option<&ItemRegistry>, home: &str, moves: Vec<Line>) -> Came {
    let mut came = Came::default();
    let Some(p) = player_with_gifts(world) else { return came };
    let Ok((pack, ts, mut outfit)) = world.query_one_mut::<(&mut Inventory, &mut Gifts, Option<&mut Outfit>)>(p) else { return came };
    if home.is_empty() || ts.home_id != home {
        return came;
    }
    for l in moves {
        if l.way != Way::Down && !l.had {
            came.had.push(l.id.clone());
        }
        if !ts.settled.insert(settled_as(&l)) {
            continue;
        }
        came.changed = true;
        let g = l.goods;
        match l.way {
            Way::Up => {
                receive(pack, gui, items, &g);
                came.up.push(g);
            }
            Way::Back => {
                receive(pack, gui, items, &g);
                came.back.push(g);
            }
            Way::Home => brought_home(gui, items, &g),
            Way::Down => match ts.drops_held.iter().position(|h| h.id == l.id) {
                Some(i) => {
                    ts.drops_held.remove(i);
                }
                // An older save was put back, from before it was put down.
                None => gone_from_here(pack, outfit.as_deref_mut(), gui, &g),
            },
        }
    }
    came
}

/// `g` is somebody else's by now and this save still has it: in the hand, the backpack or home storage.
fn gone_from_here(pack: &mut Inventory, outfit: Option<&mut Outfit>, gui: &mut GuiState, g: &Goods) {
    let mut left = g.qty;
    if let Some(o) = outfit {
        let held = |o: &Outfit, h: &str| o.equipped.get(h) == Some(&g.item) && !o.borrowed.contains_key(h);
        let the_one = HANDS.into_iter().find(|h| held(o, h) && o.worn.get(*h).copied().unwrap_or_default() == (g.wear, g.quality));
        let hand = the_one.or_else(|| HANDS.into_iter().find(|h| held(o, h) && pack.count_item(&g.item) < left));
        if let Some(hand) = hand {
            o.take_off(hand);
            left -= 1;
            gui.player.outfit = o.clone();
        }
    }
    let (left, _) = pack.remove_worn_aged(&g.item, left, g.wear, g.quality);
    let left = out_of_storage(gui, &g.item, left);
    if left > 0 {
        log::warn!("Things put down: {left} x {} of an older save were not found here", g.item);
    }
}

pub(crate) fn on_welcome(state: &mut EngineState, v: &Value) {
    mine(state).welcomed(v);
}

/// While in the shared world: tell the server what there is to tell it.
fn with_server(state: &mut EngineState, now: f64) {
    if !state.game_welcomed {
        return;
    }
    let server = this_server(state);
    if let Some(mut word) = mine(state).word(&server, now) {
        // Their pass for this person goes along, for whoever takes things from friends alone.
        if let Some(pass) = word["to"].as_str().and_then(|to| crate::engine::dm::pass_for(&state.gui_state, to)) {
            word["friend_cert"] = pass.into();
        }
        send(state, word);
    }
}

// ── Drawn ────────────────────────────────────────────────────────────────────────────────────────

/// Does something lie on `body`? Its frame is then kept for drawing it (`death_pack::note_body`).
pub(crate) fn lies_on(world: &hecs::World, body: &str) -> bool {
    world.query::<&Dropped>().iter().any(|d| matches!(&d.place, PackPlace::Ground { body: b, .. } if b == body))
}

/// Draw them, as the stores draw what they hold (engine/stock_piles.rs), each as large as what is in it: aboard into the
/// home's list, on a planet into the celestial one at this frame's `frames`.
pub(crate) fn push_render_objects(state: &mut EngineState, frames: &[BodyAt], home: &mut Vec<RenderObject>, celestial: &mut Vec<RenderObject>) {
    if state.game_world.world.query::<&Dropped>().iter().next().is_none() {
        return;
    }
    let ([unit_box, unit_barrel], [wood, _, _, burlap, cask, _]) = stock_piles::kit(state);
    let known = items(state);
    for d in state.game_world.world.query::<&Dropped>().iter().filter(|d| !from_blocked(&state.gui_state, d)) {
        let (kind, scale) = look_of(known, &d.goods);
        let (position, rotation, list) = match &d.place {
            PackPlace::Aboard { at } => (Vec3::from_array(*at), Quat::IDENTITY, &mut *home),
            PackPlace::Ground { body, at } => {
                let Some((_, off, rot)) = frames.iter().find(|f| f.0 == *body) else { continue };
                let at = DVec3::from_array(*at);
                let up = (*rot * at.normalize_or_zero()).as_vec3().normalize_or_zero();
                ((*off + *rot * at).as_vec3(), Quat::from_rotation_arc(Vec3::Y, up), &mut *celestial)
            }
        };
        let (mesh, material) = [(unit_box, wood), (unit_box, burlap), (unit_barrel, cask)][kind];
        list.push(RenderObject { fade: 0.0, position, rotation, scale, mesh, material });
    }
}

#[cfg(test)]
#[path = "giving_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "giving_together_tests.rs"]
mod together_tests;
