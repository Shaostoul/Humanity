//! Who is let into whose home, as the server keeps it (docs/design/who-may-come-in.md, section 4).
//!
//! A garden is everybody's to walk through, and the house on it is its household's (2026-12-31). A person's game has the door of a
//! house they were not let into stay shut, but a changed game would walk
//! straight through. So the server knows where each house stands (home_houses.rs), and keeps its own list, by the permits it has checked itself
//! (shared_build.rs `permit_check`), by what each home's person chose (home_guests.rs) and by whom they opened to
//! after a knock (home_knocks.rs), less whom they showed out (home_show_out.rs), and the speed check asks it
//! about every step (move_check.rs `judge`):
//! - a step INTO somebody else's house without leave is not taken: they stay where they stood, outside;
//! - whoever is in it when their leave ends has [`LEAVE_S`] to go by themselves, and is then stood on the
//!   street outside the home, also when their game sends no step at all (home_watch.rs);
//! - whoever was shown out of a home keeps off its garden too. And what lies in a garden is for whoever may come into the home
//!   (lying.rs): nobody takes anything that is not theirs.
//!
//! The list is only in memory, for as long as somebody is in the world, and is told to nobody: who is let in
//! where says who knows whom. A game asks about each permit and each friend's pass it holds after every welcome, so
//! nothing is lost with a restart. Homes are the plots that somebody can live on; the parks among them are everyone's.
//!
//! A home's rooms 18 m under the deck, its pod and the refuge beside it, are its house too (2027-01-01): the lowest floor's yard, which is
//! everybody's, lies before their doors.

use super::game_state::GameWorld;
use super::move_check::relay_now_s;
use crate::relay::crowd::ground::Ground;
use crate::relay::crowd::walker::{Now, Walker};
use crate::relay::storage::{plot_owner_id, Storage};
use glam::Vec3;
use humanity_core::build_permission::Permit;
use humanity_core::round_the_ring::{counted_both_ways, counted_near};
use humanity_ship::indoors::Indoors;
use humanity_ship::ship_structure::{PlotArrival, ShipPlots};
use humanity_ship::starts::{ANSWER_KNOCK_S, KNOCK_AGAIN_S, LET_IN_FOR_S, SHOWN_OUT_FOR_S};
use humanity_ship::zone_finder::Near;
use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

/// How far inside a house's edge a step counts as in it, and a plot's, metres: nobody who leans on a wall is in the room
/// behind it.
const EDGE_M: f32 = 0.5;

/// How often the server reads again whether a permit still works while its holder is at that home, seconds: it
/// may have been taken back, or the home may have changed hands.
const REREAD_S: f64 = 30.0;

/// How long whoever is inside has to leave once their permit stops, seconds.
pub const LEAVE_S: f64 = 60.0;

/// A knock may come so much sooner than a minute after the last, seconds: the game counts the minute, and the way here takes
/// one knock longer than another.
const KNOCK_EARLY_S: f64 = 5.0;

/// The most homes kept for one person, the newest first to stay: each needs a permit or a pass signed by its
/// holder, so nobody honest comes near it.
const MOST_LET_IN: usize = 64;

/// How far from the street's edge somebody is stood when their visit is over, metres.
const OFF_THE_EDGE_M: f32 = 1.0;

/// The longest side of a home's plot, metres, or a little more: how near the line half way round the ring its
/// numbers may be counted on the other side of it.
const HOME_LONG_M: f32 = 64.0;

/// What let somebody into a home.
#[derive(Debug, Clone, Copy, PartialEq)]
enum By {
    /// A household permit, until `expiry`, Unix seconds.
    Permit { expiry: u64 },
    /// A friendship pass, where the home is open to friends. It has no end date.
    Pass,
    /// Its person, after a knock, until `until_s`, relay seconds.
    Knock { until_s: f64 },
}

/// One home somebody was let into, by whom, and with which permit or pass (its number; after a knock none).
#[derive(Debug, Clone, PartialEq)]
struct LetIn {
    plot: String,
    issuer: String,
    serial: String,
    by: By,
    /// When the server last read that it works, relay seconds.
    read_s: f64,
    /// When it was found to work no more, relay seconds.
    ended_s: Option<f64>,
}

/// Who is let in where (`GameWorld::home_doors`), by player entity id, and where the homes are. Never saved.
#[derive(Debug, Default)]
pub struct HomeDoors {
    near: Near,
    let_in: HashMap<u64, Vec<LetIn>>,
    /// The homes open to everybody.
    everybody: BTreeSet<String>,
    /// The same, as everybody was last told.
    told: BTreeSet<String>,
    /// Those that no longer are, and since when, relay seconds.
    shut_s: HashMap<String, f64>,
    /// Where each person knocked last, and when, relay seconds.
    knocked: HashMap<u64, (String, f64)>,
    /// Who was shown out, by their key, as they may leave the world and come back; and of which homes.
    shown_out: HashMap<String, Vec<ShownOut>>,
    /// Where the house stands on a plot whose person's app said so (home_houses.rs), by the plot, and whose it is (`plot_owner_id`).
    houses: HashMap<String, (String, Arc<Indoors>)>,
}

/// One home somebody was shown out of: whose it is (`plot_owner_id`), where it stands, and until when, relay seconds.
#[derive(Debug, Clone, PartialEq)]
struct ShownOut {
    owner: String,
    plot: String,
    until_s: f64,
    /// Whether they know that it stands there. When its person has moved house since they do not, until that home is
    /// open to everybody: nobody is sent the new address of somebody who showed them out.
    known: bool,
}

/// The doors, as the world and everybody who walks in it share them: a step asks them without the world
/// (crowd/ground.rs).
#[derive(Debug, Clone, Default)]
pub struct Doors(Arc<RwLock<HomeDoors>>);

impl Doors {
    pub fn of(ship: &ShipPlots) -> Self {
        let near = Near::of(ship.plots.iter().map(|p| [p.origin.0, p.origin.2, p.origin.0 + p.size.0, p.origin.2 + p.size.2]));
        Doors(Arc::new(RwLock::new(HomeDoors { near, ..Default::default() })))
    }

    pub fn now(&self) -> RwLockReadGuard<'_, HomeDoors> {
        self.0.read().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn change(&self) -> RwLockWriteGuard<'_, HomeDoors> {
        self.0.write().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn is(&self, other: &Doors) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl HomeDoors {
    /// The house of `owner`, who holds `plot`, stands so there.
    pub fn house_stands(&mut self, plot: &str, owner: &str, house: Indoors) {
        self.houses.insert(plot.into(), (owner.into(), Arc::new(house)));
    }

    /// `held`: on which plots somebody's own house stands, and whose. Every other is forgotten; those not read yet come back.
    pub fn keep_houses(&mut self, mut held: HashMap<String, String>) -> HashMap<String, String> {
        self.houses.retain(|plot, (owner, _)| held.get(plot) == Some(owner));
        held.retain(|plot, _| !self.houses.contains_key(plot));
        held
    }

    /// Permit `p` of `player` works, the server has just read: it lets them into its home from now on.
    pub fn lets_in(&mut self, player: u64, p: &Permit, now_s: f64) {
        self.keep(player, LetIn { plot: p.plot.clone(), issuer: p.issuer.clone(), serial: p.serial.clone(), by: By::Permit { expiry: p.expiry }, read_s: now_s, ended_s: None });
    }

    /// `friend` lives at `plot`, lets friends in, and gave `player` pass `serial`, the server has just read.
    pub fn lets_friend_in(&mut self, player: u64, plot: &str, friend: &str, serial: &str, now_s: f64) {
        self.keep(player, LetIn { plot: plot.into(), issuer: friend.into(), serial: serial.into(), by: By::Pass, read_s: now_s, ended_s: None });
    }

    /// `player` knocks at the home on `plot`. False when it is too soon after their last knock, at whichever door.
    pub fn knock(&mut self, player: u64, plot: &str, now_s: f64) -> bool {
        if self.knocked.get(&player).is_some_and(|(_, t)| now_s - t < KNOCK_AGAIN_S - KNOCK_EARLY_S) {
            return false;
        }
        self.knocked.insert(player, (plot.to_string(), now_s));
        true
    }

    /// `person`, who lives at `plot`, opens to `player`, for [`LET_IN_FOR_S`]. False when that one has not knocked there
    /// just now: nobody is let in, or told of a door, who did not ask.
    pub fn opens_after_knock(&mut self, player: u64, plot: &str, person: &str, now_s: f64) -> bool {
        let asked = self.knocked.get(&player).is_some_and(|(at, t)| at == plot && now_s - t < ANSWER_KNOCK_S);
        if asked {
            let by = By::Knock { until_s: now_s + LET_IN_FOR_S };
            self.keep(player, LetIn { plot: plot.into(), issuer: person.into(), serial: String::new(), by, read_s: now_s, ended_s: None });
        }
        asked
    }

    /// `owner`, who lives at `plot`, shows `guest` out.
    pub fn show_out(&mut self, guest: &str, owner: &str, plot: &str, now_s: f64) {
        self.shown_out.retain(|_, homes| {
            homes.retain(|s| s.until_s > now_s);
            !homes.is_empty()
        });
        let homes = self.shown_out.entry(guest.to_string()).or_default();
        homes.retain(|s| s.owner != owner);
        homes.push(ShownOut { owner: owner.into(), plot: plot.into(), until_s: now_s + SHOWN_OUT_FOR_S, known: true });
    }

    /// `owner` lets `guest` come again. False when there is nothing to tell them: they were not shown out, or do not know
    /// where that home stands now.
    pub fn may_come_again(&mut self, guest: &str, owner: &str) -> bool {
        let Some(homes) = self.shown_out.get_mut(guest) else { return false };
        let known = homes.iter().any(|s| s.owner == owner && s.known);
        homes.retain(|s| s.owner != owner);
        known
    }

    /// Whom `owner` has shown out, by their keys.
    pub fn shown_out_by(&self, owner: &str) -> Vec<String> {
        self.shown_out.iter().filter(|(_, homes)| homes.iter().any(|s| s.owner == owner)).map(|(guest, _)| guest.clone()).collect()
    }

    /// `owner` lives at `plot` now, or here no more: whom they showed out stays out of their home, not of the plot. Who
    /// that is, by their key, and the plot that is no longer shut to them, as far as they knew it was.
    pub fn owner_lives_at(&mut self, owner: &str, plot: Option<&str>) -> Vec<(String, String)> {
        let mut free = Vec::new();
        for (guest, homes) in &mut self.shown_out {
            homes.retain_mut(|s| {
                if s.owner != owner || plot == Some(s.plot.as_str()) {
                    return true;
                }
                if std::mem::take(&mut s.known) {
                    free.push((guest.clone(), s.plot.clone()));
                }
                s.plot = plot.unwrap_or_default().to_string();
                plot.is_some()
            });
        }
        free
    }

    /// Whoever was shown out of a home that is open to everybody now and does not know yet that it is that one, by their
    /// key, and its plot. They do from now on.
    pub fn shown_out_of_open_homes(&mut self, now_s: f64) -> Vec<(String, String)> {
        let mut found = Vec::new();
        for (guest, homes) in &mut self.shown_out {
            for s in homes.iter_mut().filter(|s| !s.known && s.until_s > now_s && self.everybody.contains(&s.plot)) {
                s.known = true;
                found.push((guest.clone(), s.plot.clone()));
            }
        }
        found
    }

    /// The homes `guest` was shown out of and may not come into yet, by their plots.
    pub fn shown_out_of(&self, guest: &str, now_s: f64) -> Vec<&str> {
        self.still_out_of(guest, now_s).map(|s| s.plot.as_str()).collect()
    }

    /// Those of them whose place `guest` knows: all that their game is ever told.
    pub fn known_shown_out_of(&self, guest: &str, now_s: f64) -> Vec<&str> {
        self.still_out_of(guest, now_s).filter(|s| s.known).map(|s| s.plot.as_str()).collect()
    }

    fn still_out_of(&self, guest: &str, now_s: f64) -> impl Iterator<Item = &ShownOut> {
        self.shown_out.get(guest).into_iter().flatten().filter(move |s| s.until_s > now_s)
    }

    /// The newest of each kind for a home: a permit may end while a pass still lets them in.
    fn keep(&mut self, player: u64, new: LetIn) {
        let list = self.let_in.entry(player).or_default();
        list.retain(|l| l.plot != new.plot || std::mem::discriminant(&l.by) != std::mem::discriminant(&new.by));
        if list.len() >= MOST_LET_IN {
            list.remove(0);
        }
        list.push(new);
    }

    /// The home of `owner` (`plot_owner_id`) that lets friends in is at `plot` now, or nowhere: everybody a pass of
    /// theirs let into another is let into that one instead, and is named here with the pass's serial number. But not by a
    /// pass that `stands` no more (its giver, its number): whoever was blocked is not told where somebody went.
    pub fn friend_moved(&mut self, owner: &str, plot: Option<&str>, now_s: f64, stands: impl Fn(&str, &str) -> bool) -> Vec<(u64, String)> {
        let mut moved = Vec::new();
        for (player, list) in &mut self.let_in {
            let theirs = |l: &&mut LetIn| l.by == By::Pass && l.ended_s.is_none() && plot != Some(l.plot.as_str()) && plot_owner_id(&l.issuer) == owner;
            for l in list.iter_mut().filter(theirs) {
                l.ended_s = Some(now_s);
                if stands(&l.issuer, &l.serial) {
                    moved.push((*player, l.issuer.clone(), l.serial.clone()));
                }
            }
        }
        if let Some(plot) = plot {
            for (player, friend, serial) in &moved {
                self.lets_friend_in(*player, plot, friend, serial, now_s);
            }
        }
        moved.into_iter().map(|(player, _, serial)| (player, serial)).collect()
    }

    /// `open` are the homes open to everybody now.
    pub fn open_to_everybody(&mut self, open: BTreeSet<String>, now_s: f64) {
        self.shut_s.retain(|plot, t| now_s - *t < LEAVE_S && !open.contains(plot));
        self.shut_s.extend(self.everybody.difference(&open).map(|p| (p.clone(), now_s)));
        self.everybody = open;
    }

    /// What opened and what shut to everybody since this was last asked, or None when nothing did.
    pub fn opened_and_shut(&mut self) -> Option<(Vec<String>, Vec<String>)> {
        if self.told == self.everybody {
            return None;
        }
        let told = std::mem::replace(&mut self.told, self.everybody.clone());
        Some((self.everybody.difference(&told).cloned().collect(), told.difference(&self.everybody).cloned().collect()))
    }

    /// The homes open to everybody, by their plots.
    pub fn open_homes(&self) -> &BTreeSet<String> {
        &self.everybody
    }

    /// Permit `p` of `player` does not work. When it is the one that let them in, they have [`LEAVE_S`] to go;
    /// a newer one for the same home still counts.
    pub fn stopped(&mut self, player: u64, p: &Permit, now_s: f64) {
        for l in self.let_in.get_mut(&player).into_iter().flatten().filter(|l| l.plot == p.plot && l.issuer == p.issuer && l.serial == p.serial) {
            l.ended_s.get_or_insert(now_s);
        }
    }

    pub fn forget(&mut self, player: u64) {
        self.let_in.remove(&player);
        self.knocked.remove(&player);
    }

    /// Whether `player` may be in home `plot`: `inside`, they are already, and may take their time to leave.
    fn open_to(&self, player: u64, plot: &str, inside: bool, now_s: f64) -> bool {
        let leaving = |ended_s: f64| inside && now_s - ended_s < LEAVE_S;
        self.everybody.contains(plot)
            || self.shut_s.get(plot).is_some_and(|t| leaving(*t))
            || self.let_in.get(&player).into_iter().flatten().any(|l| l.plot == plot && l.ended_s.is_none_or(leaving))
    }
}

impl Ground {
    /// The home whose plot holds `p`, more than [`EDGE_M`] in from its edge, and whether `p` is in its house, as far in from the outside of
    /// that; `any_height`: over or under them too. Of a home whose house is not known the whole plot is the house. The rooms under a home
    /// (`in_pod`) are in its house.
    fn home_at(&self, p: Vec3, any_height: bool) -> Option<(&PlotArrival, bool)> {
        let holds = |h: &PlotArrival, q: Vec3| {
            let (origin, size, edge) = (Vec3::from(h.origin), Vec3::from(h.size), Vec3::new(EDGE_M, 0.0, EDGE_M));
            let q = if any_height { Vec3::new(q.x, origin.y, q.z) } else { q };
            humanity_ship::build_frames::box_holds(origin + edge, size - 2.0 * edge, q)
        };
        counted_both_ways(p, HOME_LONG_M, self.round_m).find_map(|q| {
            let homes = self.home_doors.now().near.around([q.x, q.z, q.x, q.z]).into_iter().filter_map(|i| Some((i, self.ship_plots.plots.get(i)?)));
            let below = |h: &PlotArrival| !any_height && self.in_pod(h, q);
            let (i, h) = homes.filter(|(_, h)| humanity_ship::ring_plots::shared_cell_plot(&h.id).is_none()).find(|(_, h)| holds(h, q) || below(h))?;
            if below(h) {
                return Some((h, true));
            }
            let said = self.home_doors.now().houses.get(&h.id).map(|(_, house)| house.clone());
            let house = said.as_deref().or_else(|| self.ship_plots.indoors(i));
            Some((h, house.is_none_or(|house| house.holds_well(q.x - h.origin.0, q.z - h.origin.2, EDGE_M))))
        })
    }

    /// Whether `p`, counted on `home`'s side of the ring, is in the rooms 18 m under it.
    fn in_pod(&self, home: &PlotArrival, p: Vec3) -> bool {
        self.ship_plots.pod.as_ref().is_some_and(|pod| pod.holds_well(home, p, EDGE_M))
    }

    /// Whether whoever has `key` was shown out of the home on `plot`.
    pub(super) fn shown_out(&self, key: &str, plot: &str, now_s: f64) -> bool {
        self.home_doors.now().shown_out_of(key, now_s).contains(&plot)
    }

    /// The home whose ground at `p` is shut to `who`, of whom `now` is so, by its id. None: nobody's home is there, or it is its garden,
    /// or their own, or they were let in, or it is the plot their own home has just left (`MoveState::left_home`). Whoever was shown out
    /// of a home keeps off its garden too. `inside`: they stand in it already.
    pub(crate) fn shut_home(&self, who: &Walker, now: &Now, p: Vec3, inside: bool, now_s: f64) -> Option<String> {
        let (home, in_it) = self.home_at(p, false)?;
        let shut = self.shown_out(&who.key, &home.id, now_s) || in_it && self.shut_to(who, home, inside, now_s);
        (shut && !self.own(now, home, p, now_s)).then(|| home.id.clone())
    }

    /// Whether what lies at `p`, in a home's garden as in its house, is not for `who` to take, whose eyes are at `eye`: for that they have to
    /// be let into that home, not only through its garden.
    pub(super) fn not_theirs_to_take(&self, who: &Walker, eye: Option<Vec3>, p: Vec3, now_s: f64) -> bool {
        let Some((home, _)) = self.home_at(p, false) else { return false };
        let inside = eye.and_then(|eye| self.home_at(eye, true)).is_some_and(|(at, _)| at.id == home.id);
        let now = who.now();
        !self.own(&now, home, p, now_s) && self.shut_to(who, home, inside, now_s)
    }

    /// Whether `home`, at `p`, is that of whoever `now` is so of.
    fn own(&self, now: &Now, home: &PlotArrival, p: Vec3, now_s: f64) -> bool {
        now.own_plot.as_ref().is_some_and(|(own, _)| *own == home.id) || now.moving.left_home(p, now_s)
    }

    /// Whether `who` was not let into `home`, or was shown out of it.
    fn shut_to(&self, who: &Walker, home: &PlotArrival, inside: bool, now_s: f64) -> bool {
        self.shown_out(&who.key, &home.id, now_s) || !self.home_doors.now().open_to(who.id, &home.id, inside, now_s)
    }

    /// Whether `who`, somebody in the shared world, may be shown the real rooms of the home on `plot` (home_copies.rs): a pass or a permit
    /// opens its gate to them now, read anew as before a step there. Not after a knock: whoever was only let in so is not told that there is
    /// something to show.
    pub(crate) fn may_see_rooms(&self, who: &Walker, plot: &str, db: &Storage) -> bool {
        let Some(home) = self.ship_plots.plot(plot) else { return false };
        self.reread(who.id, plot, db);
        let known = |l: &LetIn| l.plot == plot && l.ended_s.is_none() && !matches!(l.by, By::Knock { .. });
        let known = self.home_doors.now().let_in.get(&who.id).is_some_and(|list| list.iter().any(known));
        known && !self.shut_to(who, home, false, relay_now_s())
    }

    /// Whether both places are in one house, `from` anywhere over or under it; and of one home when `to` is in its garden. Of the rooms under a
    /// home only what is straight over them is so: the yard before their door is no more in them than a street is in a house.
    pub(crate) fn at_home_of(&self, from: Vec3, to: Vec3) -> bool {
        let Some((h, in_it)) = self.home_at(to, false) else { return false };
        let middle = Vec3::from(h.origin) + Vec3::from(h.size) * 0.5;
        if self.in_pod(h, counted_near(to, middle, self.round_m)) {
            return self.in_pod(h, counted_near(Vec3::new(from.x, to.y, from.z), middle, self.round_m));
        }
        let Some((f, over_it)) = self.home_at(from, true) else { return false };
        f.id == h.id && (over_it || !in_it)
    }

    /// Whether `p` is at the home on `plot`, or no more than `off_m` from its ground.
    pub(super) fn beside_home(&self, p: Vec3, plot: &str, off_m: f32) -> bool {
        let Some(h) = self.ship_plots.plot(plot) else { return false };
        let off = Vec3::new(off_m, 0.0, off_m);
        counted_both_ways(p, HOME_LONG_M, self.round_m).any(|q| humanity_ship::build_frames::box_holds(Vec3::from(h.origin) - off, Vec3::from(h.size) + 2.0 * off, q))
    }

    /// On the street outside home `plot`, as near to `from` as it gets, at eye height; from the rooms under it, in the yard before their
    /// door. With no such street (a ship made by hand) where a guest arrives.
    pub(crate) fn outside_of(&self, plot: &str, from: Vec3) -> [f32; 3] {
        if let Some((home, pod)) = self.ship_plots.plot(plot).zip(self.ship_plots.pod.as_ref()) {
            let middle = Vec3::from(home.origin) + Vec3::from(home.size) * 0.5;
            if self.in_pod(home, counted_near(from, middle, self.round_m)) {
                return (pod.yard(home) + Vec3::Y * humanity_core::ecs::components::EYE_HEIGHT_M as f32).to_array();
            }
        }
        let street = self.ship_plots.door_zones.iter().find(|(p, _)| p == plot).and_then(|(_, zone)| self.room_finder.room(&self.rooms, zone));
        let Some(r) = street else { return self.default_spawn_position() };
        let on = |v: f32, k: usize| {
            let off = OFF_THE_EDGE_M.min(r.size[k] * 0.5);
            v.clamp(r.position[k] + off, r.position[k] + r.size[k] - off)
        };
        let from = counted_near(from, Vec3::from(r.position) + Vec3::from(r.size) * 0.5, self.round_m);
        [on(from.x, 0), r.position[1] + humanity_core::ecs::components::EYE_HEIGHT_M as f32, on(from.z, 2)]
    }

    /// Before a step of `player` to `to` is judged: when that is at a home they were let into, whether the permit or
    /// the pass still does, each of them that they hold for it, read again every [`REREAD_S`]: the list of those taken back, and a
    /// permit's end date and who holds the home now, or whether the pass's giver still lets friends in there. Its signature does not
    /// change. Whoever was let in after a knock has their time, as long as the one who opened lives there.
    pub fn reread_let_in(&self, player: u64, to: [f32; 3], db: &Storage) {
        if !self.home_doors.now().let_in.contains_key(&player) {
            return;
        }
        if let Some((home, _)) = self.home_at(Vec3::from(to), false) {
            self.reread(player, &home.id, db);
        }
    }

    /// `reread_let_in` for the home on `plot`.
    fn reread(&self, player: u64, plot: &str, db: &Storage) {
        let now_s = relay_now_s();
        let due = |l: &&mut LetIn| l.plot == plot && l.ended_s.is_none() && now_s - l.read_s >= REREAD_S;
        // Read from the database with the doors let go: nobody else's step waits for it.
        let read: Vec<LetIn> = {
            let mut doors = self.home_doors.change();
            let due = doors.let_in.get_mut(&player).into_iter().flatten().filter(due);
            due.map(|l| {
                l.read_s = now_s;
                l.clone()
            })
            .collect()
        };
        for l in read {
            if !self.over(&l, plot, now_s, db) {
                continue;
            }
            // That one, when it still is what lets them in.
            for l in self.home_doors.change().let_in.get_mut(&player).into_iter().flatten().filter(|now| **now == l) {
                l.ended_s = Some(now_s);
            }
        }
    }

    /// Whether `l` lets nobody into the home on `plot` any more, by the database.
    fn over(&self, l: &LetIn, plot: &str, now_s: f64, db: &Storage) -> bool {
        let (ship, giver) = (&self.ship_plots.ship_id, plot_owner_id(&l.issuer));
        // A home that cannot be read just now says nothing: it is read again.
        let gone = || db.plot_holder(ship, plot).is_ok_and(|h| h.as_deref() != Some(giver.as_str()));
        let taken_back = || db.friend_cert_withdrawn(&l.issuer, &l.serial);
        match l.by {
            By::Permit { expiry } => {
                let out = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).is_ok_and(|t| t.as_secs() >= expiry);
                out || gone() || taken_back()
            }
            By::Pass => db.open_home_of(ship, &giver).is_ok_and(|home| home.is_none_or(|(at, _)| at != plot)) || taken_back(),
            By::Knock { until_s } => now_s >= until_s || gone(),
        }
    }
}

impl GameWorld {
    /// [`Ground::shut_home`] for `player`.
    #[cfg(test)]
    pub(crate) fn shut_home(&self, player: u64, p: Vec3, inside: bool, now_s: f64) -> Option<String> {
        let who = self.walkers.get(&player)?;
        self.ground().shut_home(who, &who.now(), p, inside, now_s)
    }

    /// [`Ground::not_theirs_to_take`] for `player`.
    pub(super) fn not_theirs_to_take(&self, player: u64, eye: Option<Vec3>, p: Vec3, now_s: f64) -> bool {
        self.walkers.get(&player).is_some_and(|who| self.ground().not_theirs_to_take(who, eye, p, now_s))
    }
}

/// Spots at the home everybody sees on `plot`, at eye height, for the tests.
#[cfg(test)]
pub(crate) struct Spots {
    /// Well inside its house.
    pub room: Vec3,
    /// In its garden, as far from the house as it goes.
    pub garden: Vec3,
    /// A metre before the house in the garden, and a metre in it from there.
    pub before: Vec3,
    pub behind: Vec3,
}

#[cfg(test)]
impl GameWorld {
    pub(crate) fn spots(&self, plot: &str) -> Spots {
        let i = self.ship_plots.plots.iter().position(|p| p.id == plot).unwrap_or_else(|| panic!("the ship has {plot}"));
        let (p, house) = (&self.ship_plots.plots[i], self.ship_plots.indoors(i).expect("its house is known"));
        let on_it: Vec<(f32, f32)> = (4..(p.size.0 * 2.0) as i32 - 3).flat_map(|x| (4..(p.size.2 * 2.0) as i32 - 3).map(move |z| (x as f32 * 0.5, z as f32 * 0.5))).collect();
        let at = |(x, z): (f32, f32)| Vec3::from(p.origin) + Vec3::new(x, 1.7, z);
        let room = on_it.iter().copied().find(|s| house.holds_well(s.0, s.1, 2.0)).expect("a large room");
        let garden = on_it.iter().copied().max_by(|a, b| house.off(a.0, a.1).total_cmp(&house.off(b.0, b.1))).expect("a plot");
        let ways = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)];
        let steps = on_it.iter().filter(|s| (0.9..1.4).contains(&house.off(s.0, s.1))).flat_map(|s| ways.map(|w| (*s, (s.0 + w.0 * 2.5, s.1 + w.1 * 2.5))));
        let (before, behind) = steps.into_iter().find(|(_, b)| house.holds_well(b.0, b.1, 1.0)).expect("a wall with the garden before it");
        Spots { room: at(room), garden: at(garden), before: at(before), behind: at(behind) }
    }
}

#[cfg(test)]
#[path = "home_doors_tests.rs"]
mod tests;
