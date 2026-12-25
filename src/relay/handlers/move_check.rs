//! The relay's speed check (increment 4 of docs/design/ship-homes-and-logistics.md, section
//! 5.10: "Replace the 100 m rule with a speed check ... A refused update sends the sender a
//! correction instead of freezing their stored position").
//!
//! THE RULE. Every player has an ALLOWANCE of distance, across the floor and up or down, that
//! builds up at the fastest a person can go (data/ship/shared_world.ron `moving`, with its margin
//! for uneven arrival) and is kept for at most `banked_s` seconds. A position update may move
//! them as far as the allowance holds, plus a fixed slack; it spends what it uses. One that moves
//! them farther is answered with a CORRECTION (`game_position_correction`): where the relay holds
//! them, which the game stands them back at. Nothing is relayed for it, and the player is never
//! left frozen, which is what the old rule did: it refused such an update without a word, kept
//! them where they were, and refused every later one too, so everyone else saw a statue while
//! the player walked on alone.
//!
//! THE CLOCK. The allowance builds on the RELAY's clock, not on the `timestamp` a game sends (the
//! design said "on the sender's own clock"): a game's own clock is whatever the game says it is,
//! and a modified one could claim ten seconds between two updates to move 250 m. The relay's clock
//! cannot be told anything; the margin and the banked seconds are what absorb updates that set
//! off evenly and arrive bunched.
//!
//! UPDATES ALREADY ON THEIR WAY. After a correction the game keeps sending from where it stood
//! until the correction reaches it. Each update carries the number of the last correction the
//! game applied (`correction`); one older than the newest correction sent is dropped quietly, and
//! the correction is sent again if the game has still not applied it after
//! `correction_resend_s`. A welcome forgives a pending correction (the game stands where the
//! welcome says).
//!
//! THE FAST MOVES THAT ARE REAL are told apart, each checked against what the relay knows:
//!   - spawning (a first join, Respawn, stepping out and back in) puts the player where the relay
//!     says, so their first update is near it: a fresh allowance (`MoveState::fresh`);
//!   - a reconnect that finds them still in the world (the 90 s grace) grants ONE move as far as
//!     they could have gone while away, at most `FAR_FROM_HELD_M` (`MoveState::rejoin`);
//!   - a transit link (`MoveDecl::Link`): in a shared zone it must be a link of the relay's own
//!     ship file, by its ids, and in the player's home both ends must be on their own plot; the
//!     walk to the entry pad and from the exit pad must fit the allowance;
//!   - shutting the build editor (`MoveDecl::Editor`): the build spot must be on their own plot,
//!     at most `FAR_FROM_HELD_M` from where the relay holds them;
//!   - driving (`MoveDecl::Vehicle`): that vehicle's own speed, from data/vehicles/kits.ron, when
//!     it is faster than on foot (no shipped vehicle is: the fastest is 12 m/s);
//!   - off a tram's track (`MoveDecl::OffTheTrack`): from where the relay holds them on a track of its own
//!     ship to the spot on the platform nearest there. Riding needs no word: the relay reads the same
//!     timetable, and a move along the track to where a car has just been is a ride (`Track::rode`).
//!
//! SOMEBODY ELSE'S HOME is no place to step into without a permit, however slowly (home_doors.rs): such a step is
//! corrected like one that is too fast, and whoever is in one when their permit stops is stood on the street.

use humanity_ship::moves::{floor_distance, MoveDecl, MovingRules, FAR_FROM_HELD_M};
use humanity_ship::ship_space::Aabb;
use humanity_ship::transit::TransitLink;
use glam::Vec3;

/// The relay's clock for the speed check, seconds since the first call: monotonic, and the same
/// clock for every player.
pub fn relay_now_s() -> f64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64()
}

/// The relay's wall clock, Unix seconds: what `game_time_sync` tells every game, so the trams stand in one
/// place on both sides.
pub fn relay_unix_s() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs_f64()
}

/// How late word of a rider may come and still be believed, seconds. A connection that stood still for this
/// long has nearly always been given up.
const RIDE_LATE_S: f64 = 30.0;

/// How far past half way round the ring, where its numbers start again, a game may still count on, metres: the plate that lies on
/// that line, and a little.
const PAST_HALF_WAY_M: f32 = 60.0;

/// One player's allowance and corrections (kept by entity id on `GameWorld::moves`, never
/// saved: a restart reaps every player, and their next join starts afresh).
#[derive(Debug, Clone, PartialEq)]
pub struct MoveState {
    /// When the allowance was last brought up to date, relay seconds.
    pub at_s: f64,
    /// Distance across the floor the player may still move, metres.
    pub bank_h: f32,
    /// Distance up or down, metres.
    pub bank_v: f32,
    /// A one-shot allowance a reconnect grants (`rejoin`), spent by the next accepted move.
    pub grant_m: f32,
    /// How many corrections have been sent (the newest one's number).
    pub seq: u64,
    /// The newest correction the game has said it stood at.
    pub acked: u64,
    /// When the newest correction was sent, relay seconds.
    pub last_correction_s: f64,
    /// Why (the reason a resend repeats).
    pub last_reason: &'static str,
    /// Declared jumps (a teleporter, shutting the build editor) the player may still make now:
    /// one comes back every `jump_every_s`, up to `jump_burst` (the review of increment 4, M5).
    pub jumps: f32,
    /// The plot their home has just moved off with them on it, and until when stepping off it is free, relay
    /// seconds ([`HOUSE_GONE_S`]).
    pub house_gone: Option<(Aabb, f64)>,
}

/// How long after their home moved away a player may be stood on the street by its old door
/// (home_plots.rs `move_house`; engine/home_plot.rs `move_here`), seconds: a slow connection's few.
const HOUSE_GONE_S: f64 = 10.0;

/// What to do with one position update.
#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    /// Take it: the relay holds the player there now, and relays it.
    Accept,
    /// Send a correction (the newest, `seq`), and take nothing.
    Correct { reason: &'static str },
    /// Send the pending correction again, and take nothing.
    Resend,
    /// Quietly ignore it: an update sent before the game stood where it was corrected to.
    Drop,
}

/// What the relay knows to judge one move.
pub struct MoveContext<'a> {
    pub rules: &'a MovingRules,
    /// Where the relay holds the player, ship metres.
    pub held: Vec3,
    /// Where the update puts them.
    pub to: Vec3,
    /// What the update says the move was (None: walking).
    pub declared: Option<&'a MoveDecl>,
    /// The update's `correction`: the newest correction the game applied (absent reads as 0).
    pub applied: u64,
    /// The player's own plot box (None for a guest).
    pub own_plot: Option<Aabb>,
    /// The ship's transit links in its shared zones (the relay's ship file).
    pub links: &'a [TransitLink],
    /// The declared vehicle's speed, metres a second, when data/vehicles/kits.ron has it.
    pub vehicle_mps: Option<f32>,
    /// How far it is right round the ring's floor, metres, whose numbers start again half way round.
    pub round_m: Option<f32>,
    /// The ship's tram tracks (the relay's ship file), and the moment by the clock their cars run by
    /// (`relay_unix_s`).
    pub tracks: &'a [humanity_ship::tram::KeptTrack],
    pub unix_s: f64,
}

/// How high over the plot's floor shutting the build editor stands a person: the eye height
/// (lib.rs, the editor's close: the zone's floor plus 1.7 m, surface_walk::EYE_HEIGHT_M).
const EDITOR_EYE_M: f32 = humanity_core::ecs::components::EYE_HEIGHT_M as f32;

/// How far from that height an editor close may be, metres: rounding, never a deck or a flight.
const EDITOR_FLOOR_TOLERANCE_M: f32 = 0.25;

/// True when an editor close at eye height `eye_y` stands a person on a floor of the plot box `b`
/// (ship homes increment 7): their feet anywhere from the plot's floor up to the highest floor a
/// home in that box can stand anyone on, its top less the room a person needs to stand
/// (`moves::STANDING_ROOM_M`, 2.0 m), give or take `EDITOR_FLOOR_TOLERANCE_M`. A 6 m homestead
/// plot: feet up to 4.0 m, so the upper floor at 3.0 and any other floor its owner draws; a 3 m
/// plot of one storey: up to 1.0 m.
///
/// It used to be the top less one 3.0 m storey (`STOREY_M`), which refused an honest close onto a
/// floor at 3.5 m (a 2.5 m storey under the roof of a 6 m home) though the editor draws slabs at
/// any height from 0.5 m to the home's height less 0.5 m. The game stands a person only where a
/// floor has `STANDING_ROOM_M` over it (ship/standing.rs, engine/home_plot.rs `editor_pick_at`),
/// and a home is never taller than its plot (`design_fits_plot`), so every close the game makes
/// passes this.
///
/// It cannot be tighter, and in particular it cannot refuse a close onto a GLASS LID, because the
/// relay holds no copy of anyone's home. It knows the plot's box (the entity's `home_plot`, from the
/// ship file) and the plot's kind, so it could read the SHIPPED design of that kind
/// (`HomeDesign::built_in_ref`); but in Normal and Creative a player's own home is edited and kept
/// in their save, never sent to the relay (`game_join` carries only `home_spawn` and `start`), so
/// the shipped slabs would refuse honest closes onto a floor the player drew and pass ones onto a
/// lid they made of glass. What the relay would need is in docs/design/ship-homes-increment-7-plan.md
/// ("The relay and the home's floors"). It gains no security from it either way: the relay judges
/// walking by speed alone, so a modified game could walk onto a lid without closing any editor.
/// The game's own rule is what keeps an honest player off one. The box bounds the jump: never under
/// the plot's floor, never over its highest floor, and the up-and-down allowance still applies (M5).
pub(crate) fn on_a_floor_of(b: &Aabb, eye_y: f32) -> bool {
    let feet = eye_y - EDITOR_EYE_M;
    let top_floor = (b.1.y - humanity_ship::moves::STANDING_ROOM_M).max(b.0.y);
    feet >= b.0.y - EDITOR_FLOOR_TOLERANCE_M && feet <= top_floor + EDITOR_FLOOR_TOLERANCE_M
}

/// How far from a transit pad's middle someone standing in it can be (a teleporter's footprint),
/// for a link in a home, which the relay has no copy of.
fn pad_reach_m() -> f32 {
    humanity_ship::structure::structure_type("teleporter").map_or(1.0, |t| (t.size.0 * 0.5 + 0.05).hypot(t.size.2 * 0.5 + 0.05))
}

/// True when `p` stands on the box across the floor (x and z, 10 cm of slack).
fn on_plot(b: &Aabb, p: Vec3) -> bool {
    p.x >= b.0.x - 0.1 && p.x <= b.1.x + 0.1 && p.z >= b.0.z - 0.1 && p.z <= b.1.z + 0.1
}

/// True when the floor point `p` (a transit pad's, `MoveDecl::Link`'s `from_at` / `to_at`) lies in
/// the plot box `b`: over it across the floor (`on_plot`) and from its floor up to its top, with the
/// same 10 cm (ship homes increment 7: a 6 m homestead plot holds pads on both of its floors, and a
/// pad over the top of the box is on nobody's plot).
fn pad_on_plot(b: &Aabb, p: Vec3) -> bool {
    on_plot(b, p) && p.y >= b.0.y - 0.1 && p.y <= b.1.y + 0.1
}

/// True when a person whose eyes are at `eye` stands on the storey of the transit pad whose floor
/// point is `pad` (ship homes increment 7): a link's ends are matched by height as well as across
/// the floor, so standing on the floor over a pad (or under it) is not standing in it. The shared
/// storey rule (`moves::on_my_storey`): the pad's floor is from half a metre under the feet to 2.5 m
/// over them.
fn at_pad_height(eye: Vec3, pad: Vec3) -> bool {
    humanity_ship::moves::on_my_storey(eye.y, pad.y)
}

impl MoveState {
    /// A player who has just been spawned where the relay put them: a full allowance.
    pub fn fresh(now_s: f64, rules: &MovingRules) -> Self {
        let (h, v) = Self::caps(rules, rules.on_foot_mps);
        MoveState { at_s: now_s, bank_h: h, bank_v: v, grant_m: 0.0, seq: 0, acked: 0, last_correction_s: f64::NEG_INFINITY, last_reason: "too_fast", jumps: rules.jump_burst, house_gone: None }
    }

    /// A reconnect that found the player still in the world: one move as far as they could have
    /// gone since their last accepted update (on foot, with the margin), at most
    /// `FAR_FROM_HELD_M`, the same distance a welcome lets a game keep standing where it is
    /// (engine/home_plot.rs `stand_where_held`). It takes the place of the allowance for that
    /// move, never adds to it (`check`). A pending correction is forgiven: the welcome tells the
    /// game where it is held. Only for a reconnect (`GameWorld::moves_on_join`, `JoinKind`).
    pub fn rejoin(&mut self, now_s: f64, rules: &MovingRules) {
        let away_s = (now_s - self.at_s).max(0.0) as f32;
        self.grant_m = (rules.on_foot_mps * (1.0 + rules.jitter_margin) * away_s).min(FAR_FROM_HELD_M);
        self.acked = self.seq;
    }

    /// The most a player can bank across the floor and up or down at `speed_h`.
    fn caps(rules: &MovingRules, speed_h: f32) -> (f32, f32) {
        let k = (1.0 + rules.jitter_margin) * rules.banked_s;
        (speed_h * k, rules.vertical_mps * k)
    }

    /// Judge one update (see the top of this file), and keep the books: the allowance spent, a
    /// correction counted. The caller holds the player at `ctx.to` on `Accept` and leaves them
    /// where they are otherwise.
    pub fn check(&mut self, now_s: f64, ctx: &MoveContext) -> Verdict {
        let r = ctx.rules;
        // An update the game sent before it stood where it was last corrected to.
        if self.acked < self.seq {
            if ctx.applied >= self.seq {
                self.acked = self.seq;
            } else if now_s - self.last_correction_s >= f64::from(r.correction_resend_s) {
                self.last_correction_s = now_s;
                return Verdict::Resend;
            } else {
                return Verdict::Drop;
            }
        }
        // Bring the allowance up to date: it builds at the speed this move may go at.
        let speed_h = match ctx.declared {
            Some(MoveDecl::Vehicle { .. }) => r.on_foot_mps.max(ctx.vehicle_mps.unwrap_or(0.0)),
            _ => r.on_foot_mps,
        };
        let (cap_h, cap_v) = Self::caps(r, speed_h);
        let dt = (now_s - self.at_s).max(0.0) as f32;
        self.at_s = now_s;
        self.bank_h = (self.bank_h + speed_h * (1.0 + r.jitter_margin) * dt).min(cap_h);
        self.bank_v = (self.bank_v + r.vertical_mps * (1.0 + r.jitter_margin) * dt).min(cap_v);
        self.jumps = (self.jumps + dt / r.jump_every_s).min(r.jump_burst);

        // No place on the ring has a number much past half way round. Counted the shorter way round, a huge one would be no
        // distance from anywhere, and whoever sent two of them could be at any home of the ring.
        if !ctx.to.is_finite() || ctx.round_m.is_some_and(|r| ctx.to.z.abs() > r / 2.0 + PAST_HALF_WAY_M) {
            return self.correct(now_s, r.correction_gap_s, "too_fast");
        }
        let up_down = (ctx.to.y - ctx.held.y).abs();
        // A declared jump (a teleporter, shutting the build editor) needs one in reserve: the relay
        // cannot see a teleporter in anyone's home or an editor being open, so it limits how often
        // anyone may say so to what a person can do (M5: 30 hops of 80 m in 2 s were taken).
        let declared_jump = matches!(ctx.declared, Some(MoveDecl::Link { .. } | MoveDecl::Editor | MoveDecl::OffTheTrack));
        if declared_jump && self.jumps < 1.0 {
            return self.correct(now_s, r.correction_gap_s, "jumps_too_often");
        }
        let feet = |eye: Vec3| Vec3::new(eye.x, humanity_ship::moves::feet_y(eye.y), eye.z);
        // How far across the floor the move WALKED (a link's or an editor close's jump itself is
        // free), or the reason it is not a move anyone could make.
        let walked = match ctx.declared {
            Some(MoveDecl::Link { zone, from, to, from_at, to_at }) => {
                let ends = if zone == humanity_ship::ship_structure::HOME_ZONE_ID {
                    // The player's own home: the relay has no copy of it, so both ends must be on
                    // their own plot, inside its box (a pad on either floor of a two-storey plot).
                    match &ctx.own_plot {
                        Some(b) if pad_on_plot(b, *from_at) && pad_on_plot(b, *to_at) => Some((*from_at, *to_at, pad_reach_m())),
                        _ => return self.correct(now_s, r.correction_gap_s, "link_off_plot"),
                    }
                } else {
                    // A shared zone: a link of this relay's own ship file, by its ids; its ends
                    // are the relay's, whatever the update said.
                    match ctx.links.iter().find(|l| &l.zone == zone && &l.from == from && &l.to == to) {
                        Some(l) => Some((l.from_at, l.to_at, l.reach_m)),
                        None => return self.correct(now_s, r.correction_gap_s, "link_unknown"),
                    }
                };
                let (a, b, reach) = ends.expect("set above");
                // The shorter of the walk through the link and the walk straight across: a
                // declaration never makes a move fail that would pass as plain walking (the
                // review of increment 4, M3: the game keeps one declaration for its next update,
                // so a player who bounced B to A to B while a page was open declared A to B with
                // the relay holding them at B, and was corrected though they never moved).
                //
                // The ends keep their height (ship homes increment 7): the way through the link is
                // there only when the relay holds the player on the entry pad's storey and the
                // update lands them on the exit pad's (`at_pad_height`). Standing on the floor over
                // a pad, 0 m from it across the floor, is not standing in it; such a move is judged
                // as the walk straight across. A teleport between storeys is a link whose pads are
                // on two floors, and passes as any link does (the up-and-down allowance covers the
                // 3 m between them).
                let through = if at_pad_height(ctx.held, a) && at_pad_height(ctx.to, b) {
                    (floor_distance(ctx.held, a, ctx.round_m) + floor_distance(b, ctx.to, ctx.round_m) - 2.0 * reach).max(0.0)
                } else {
                    f32::INFINITY
                };
                through.min(floor_distance(ctx.held, ctx.to, ctx.round_m))
            }
            Some(MoveDecl::Editor) => {
                // The build spot: on the player's own plot, at most `FAR_FROM_HELD_M` from where
                // the relay holds them, and at standing height on a floor of the plot, where the
                // editor's close stands a person (lib.rs: the storey's floor plus the eye height;
                // since increment 7 any floor inside the plot's box with room to stand over it,
                // `on_a_floor_of`). The jump
                // itself is free; the up-and-down check below still applies (M5: the editor's
                // declaration used to skip it, and a close 500 m up was taken).
                let far = floor_distance(ctx.held, ctx.to, ctx.round_m);
                match &ctx.own_plot {
                    Some(b) if !on_plot(b, ctx.to) => return self.correct(now_s, r.correction_gap_s, "editor_off_plot"),
                    None => return self.correct(now_s, r.correction_gap_s, "editor_off_plot"),
                    Some(_) if far > FAR_FROM_HELD_M + r.slack_m => return self.correct(now_s, r.correction_gap_s, "editor_too_far"),
                    Some(b) if !on_a_floor_of(b, ctx.to.y) => return self.correct(now_s, r.correction_gap_s, "editor_off_floor"),
                    Some(_) => 0.0,
                }
            }
            Some(MoveDecl::OffTheTrack) => {
                // Free from the track to the platform nearest there; anywhere else it is a walk.
                let spot = ctx.tracks.iter().find_map(|t| t.track().spot_for(feet(ctx.held)));
                if spot.is_some_and(|s| floor_distance(s, ctx.to, ctx.round_m) <= r.slack_m) { 0.0 } else { floor_distance(ctx.held, ctx.to, ctx.round_m) }
            }
            // A tram's rider walks none of the ride. Their updates come late or after a gap (a connection that
            // stood still for seconds) and the car has gone farther meanwhile than anyone may walk.
            _ if ctx.tracks.iter().any(|t| t.track().rode(feet(ctx.held), feet(ctx.to), ctx.unix_s, RIDE_LATE_S)) => 0.0,
            // Their home has just moved, and they stood in it: their game stands them on the street there.
            _ if self.left_home(ctx.held, now_s) && floor_distance(ctx.held, ctx.to, ctx.round_m) <= FAR_FROM_HELD_M => 0.0,
            _ => floor_distance(ctx.held, ctx.to, ctx.round_m),
        };
        // What this update may cover across the floor: the allowance, or a reconnect's grant when
        // that is more, never the two together (the review of increment 4, M4: after 3 s away a
        // 137.8 m first move was taken, the grant on top of the bank the same 3 s had refilled).
        let allow_h = self.bank_h.max(self.grant_m);
        let fits_h = walked <= allow_h + r.slack_m;
        let fits_v = up_down <= self.bank_v + r.slack_m;
        if !(fits_h && fits_v) {
            return self.correct(now_s, r.correction_gap_s, "too_fast");
        }
        // Spend what the move used of the allowance (or the grant, one-shot either way), which the
        // slack may take below zero but no further: the slack forgives one update's rounding, it
        // is not free distance on every update (at 15 a second, 1 m each would be 15 m/s more).
        // What a grant leaves over is kept only up to the usual allowance.
        self.grant_m = 0.0;
        self.bank_h = (allow_h - walked).max(-r.slack_m).min(cap_h);
        self.bank_v = (self.bank_v - up_down).max(-r.slack_m);
        if declared_jump {
            self.jumps -= 1.0;
        }
        Verdict::Accept
    }

    /// Whether `p` is on the plot their home has just moved off, and stepping off it is still free.
    pub(super) fn left_home(&self, p: Vec3, now_s: f64) -> bool {
        self.house_gone.as_ref().is_some_and(|(plot, until)| now_s <= *until && on_plot(plot, p))
    }

    /// The relay has stood them somewhere else itself: told at once, however short a while ago the last correction was.
    fn stood_elsewhere(&mut self, now_s: f64, reason: &'static str) -> Verdict {
        self.last_correction_s = f64::NEG_INFINITY;
        self.correct(now_s, 0.0, reason)
    }

    /// A move nobody could make: a new correction, unless one went out less than
    /// `correction_gap_s` ago (then the update is dropped, and the next one judged afresh).
    fn correct(&mut self, now_s: f64, gap_s: f32, reason: &'static str) -> Verdict {
        if now_s - self.last_correction_s < f64::from(gap_s) {
            return Verdict::Drop;
        }
        self.seq += 1;
        self.last_correction_s = now_s;
        self.last_reason = reason;
        Verdict::Correct { reason }
    }
}

/// The reason of a step into a home its sender was not let into.
pub const NOT_LET_IN: &str = "not_let_in";
/// The reason somebody is stood on the street outside a home: what let them in ended a while ago (home_doors.rs).
pub const VISIT_OVER: &str = "visit_over";
/// The reason somebody is stood there because the person who lives in that home showed them out (home_show_out.rs).
pub const SHOWN_OUT: &str = "shown_out";

/// The plain sentence a game shows with a correction, by its reason.
pub fn correction_sentence(reason: &str) -> &'static str {
    match reason {
        "link_unknown" => "The server put you back where it last saw you: that teleporter is not on this server's ship.",
        "link_off_plot" => "The server put you back where it last saw you: a teleporter in your home has to stand on your own plot.",
        "editor_off_plot" => "The server put you back where it last saw you: your build spot is not on your own plot, so walk there.",
        "editor_too_far" => "The server put you back where it last saw you: your build spot is more than 90 m away, so walk there.",
        "editor_off_floor" => "The server put you back where it last saw you: shutting the build editor stands you on a floor of your plot.",
        NOT_LET_IN => "That home is not open to you: its owner has not let you in.",
        VISIT_OVER => "You are outside again: your visit to that home has ended.",
        SHOWN_OUT => "You were shown out. That home is shut to you for a day.",
        "jumps_too_often" => "The server put you back where it last saw you: nobody can take teleporters or shut the build editor that often.",
        _ => "The server put you back where it last saw you: that move was faster than anyone can go aboard.",
    }
}

/// The box of the plot the relay holds for a player, from their entity (`home_plot`, set on every
/// join by ship_world.rs `set_home_plot`). None for a guest.
pub fn own_plot_of(e: &super::game_state::GameEntity) -> Option<Aabb> {
    let hp = e.components.get("home_plot")?;
    let v3 = |k: &str| -> Option<Vec3> {
        let a = hp.get(k)?.as_array()?;
        Some(Vec3::new(a.first()?.as_f64()? as f32, a.get(1)?.as_f64()? as f32, a.get(2)?.as_f64()? as f32))
    };
    let o = v3("origin")?;
    Some((o, o + v3("size")?))
}

/// How a `game_join` found the player (handle_game_join), for the speed check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinKind {
    /// Spawned afresh (a first join, after a `game_leave`, after the grace ran out, after a relay
    /// restart): a fresh allowance at the relay's own spawn point.
    Fresh,
    /// Back after their socket dropped: the relay held them for the grace, or a new socket took
    /// their game seat over. One move as far as the time away allows (`MoveState::rejoin`).
    Reconnect,
    /// Joined again on the socket that already holds their seat: welcomed again, and nothing
    /// about how fast they may move changes. The review of increment 4, M4: every join that
    /// found the player counted as a reconnect, so a modified game could repeat it on its live
    /// socket to jump about 138 m every few seconds, or to shrug off a correction.
    Resync,
}

impl JoinKind {
    /// `found`: the relay still had the player in the world; `held_for_grace`: their socket had
    /// dropped and the relay was holding them for the grace; `seat_was`: the socket that held
    /// their game seat before this join (None: none); `conn`: this join's socket.
    pub fn of(found: bool, held_for_grace: bool, seat_was: Option<u64>, conn: u64) -> Self {
        match (found, held_for_grace || seat_was != Some(conn)) {
            (false, _) => JoinKind::Fresh,
            (true, true) => JoinKind::Reconnect,
            (true, false) => JoinKind::Resync,
        }
    }
}

impl super::game_state::GameWorld {
    /// A player was just spawned (a first join, Respawn, stepping back in) where the relay put
    /// them: a fresh allowance. Or they reconnected and the relay still held them: one move as
    /// far as they could have gone while away. Or they joined again on the socket already
    /// holding their seat: nothing changes. handle_game_join calls it on every join.
    pub fn moves_on_join(&mut self, player_id: u64, join: JoinKind) {
        let now = relay_now_s();
        let rules = self.rules.moving.clone();
        match (self.moves.get_mut(&player_id), join) {
            (Some(m), JoinKind::Reconnect) => m.rejoin(now, &rules),
            (Some(_), JoinKind::Resync) => {}
            _ => {
                self.moves.insert(player_id, MoveState::fresh(now, &rules));
            }
        }
    }

    /// The home of `player_id` is about to move to another plot (home_plots.rs `move_house`, before their
    /// figure is told of the new one): when they stand on the old one, stepping off it is free for a moment.
    pub fn moves_on_house_gone(&mut self, player_id: u64) {
        let Some(e) = self.entities.get(&player_id) else { return };
        let Some(plot) = own_plot_of(e).filter(|b| on_plot(b, Vec3::from(e.position))) else { return };
        if let Some(m) = self.moves.get_mut(&player_id) {
            m.house_gone = Some((plot, relay_now_s() + HOUSE_GONE_S));
        }
    }

    /// Judge one `game_position_update` of `player_id` to `to` (`raw` is the whole message, for
    /// its `moved` and `correction`). Returns what to do, and for a correction (or its resend) the
    /// message to send the player. The player's position is NOT changed here, but for one stood outside a home
    /// (home_doors.rs): whoever sees them has to be told.
    pub fn judge_move(&mut self, player_id: u64, to: [f32; 3], raw: &serde_json::Value) -> (Verdict, Option<serde_json::Value>) {
        let Some(e) = self.entities.get(&player_id) else { return (Verdict::Drop, None) };
        let mut held = Vec3::from(e.position);
        let own_plot = own_plot_of(e);
        let declared = raw.get("moved").and_then(MoveDecl::from_json);
        let applied = raw.get("correction").and_then(|v| v.as_u64()).unwrap_or(0);
        let vehicle_mps = match &declared {
            Some(MoveDecl::Vehicle { vehicle }) => self.vehicle_speeds.get(vehicle).copied(),
            _ => None,
        };
        let now = relay_now_s();
        let rules = self.rules.moving.clone();
        let links = std::mem::take(&mut self.transit);
        let ctx = MoveContext { tracks: &self.tracks, unix_s: relay_unix_s(), rules: &rules, held, to: Vec3::from(to), declared: declared.as_ref(), applied, own_plot, links: &links, vehicle_mps, round_m: self.round_m };
        let state = self.moves.entry(player_id).or_insert_with(|| MoveState::fresh(now, &rules));
        let mut verdict = state.check(now, &ctx);
        self.transit = links;
        // Whose home it is: where they stand first, so nobody is put back into one.
        let over = self.shut_home(player_id, held, true, now).map(|home| {
            let shown_out = self.entities.get(&player_id).is_some_and(|e| self.shown_out(e, &home, now));
            (home, if shown_out { SHOWN_OUT } else { VISIT_OVER })
        });
        let to = Vec3::from(to);
        let into = if over.is_none() && verdict == Verdict::Accept { self.shut_home(player_id, to, self.at_home_of(held, to), now) } else { None };
        // Down into it from over its roof: held up there they would only fall in again.
        let outside = over.or_else(|| into.clone().filter(|_| self.at_home_of(held, to)).map(|home| (home, NOT_LET_IN)));
        let stood = outside.map(|(home, reason)| (self.outside_of(&home, held), reason));
        if let (Some((at, _)), Some(e)) = (stood, self.entities.get_mut(&player_id)) {
            e.position = at;
            held = Vec3::from(at);
        }
        let state = self.moves.entry(player_id).or_insert_with(|| MoveState::fresh(now, &rules));
        if let Some((_, reason)) = stood {
            verdict = state.stood_elsewhere(now, reason);
        } else if into.is_some() {
            verdict = state.correct(now, rules.correction_gap_s, NOT_LET_IN);
        }
        let (seq, last_reason) = (state.seq, state.last_reason);
        let reason = match &verdict {
            Verdict::Correct { reason } => *reason,
            Verdict::Resend => last_reason,
            _ => return (verdict, None),
        };
        let msg = serde_json::json!({
            "type": "game_position_correction",
            "player_id": player_id,
            "position": [held.x, held.y, held.z],
            "seq": seq,
            "reason": reason,
            "message": correction_sentence(reason),
        });
        (verdict, Some(msg))
    }
}

/// Each vehicle's own speed by its item id, from data/vehicles/kits.ron on disk (no copy is built
/// in: no shipped vehicle is faster than on foot, so a relay without the file loses nothing).
pub fn vehicle_speeds(data_dir: &std::path::Path) -> std::collections::HashMap<String, f32> {
    let path = data_dir.join("vehicles").join("kits.ron");
    let kits = std::fs::read_to_string(&path)
        .map_err(|e| e.to_string())
        .and_then(|t| ron::from_str::<Vec<humanity_systems::vehicles::VehicleKitDef>>(&t).map_err(|e| e.to_string()));
    match kits {
        Ok(kits) => kits.into_iter().filter(|k| k.speed_mps.is_finite() && k.speed_mps > 0.0).map(|k| (k.vehicle_item, k.speed_mps)).collect(),
        Err(e) => {
            tracing::warn!("Game: {} did not load ({e}); a move declared as driving goes at walking speed", path.display());
            Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relay::handlers::game_state::GameWorld;
    use humanity_ship::moves::SharedWorldRules;

    /// The shipped rules: 25 m/s on foot with a quarter's margin (the allowance builds at
    /// 31.25 m/s and keeps at most 1.5 s of it, 46.9 m), 20 m/s up or down, 1 m of slack.
    fn rules() -> MovingRules {
        SharedWorldRules::parse(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/shared_world.ron"))).expect("the shipped rules").moving
    }

    fn ctx<'a>(r: &'a MovingRules, held: Vec3, to: Vec3) -> MoveContext<'a> {
        MoveContext { tracks: &[], unix_s: 0.0, rules: r, held, to, declared: None, applied: 0, round_m: None, own_plot: None, links: &[], vehicle_mps: None }
    }

    fn trams() -> Vec<humanity_ship::tram::KeptTrack> {
        let ship = humanity_ship::ring_plots::world_ship(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the world ship");
        let tracks: Vec<_> = ship.tram_tracks().iter().map(|t| t.kept()).collect();
        assert!(!tracks.is_empty(), "the ship has a tram");
        tracks
    }

    /// A RIDER IS NEVER THROWN OFF, whatever their connection does: 15 updates a second walking the car's
    /// length to and fro as it goes; the same with the relay's clock a second out; not a word for seconds
    /// and then one from where the car has come to; and those seconds' updates all arriving at once. What no
    /// ride does is still refused: a leap along the track to where no car has been.
    #[test]
    fn a_rider_is_never_thrown_off() {
        let r = rules();
        let tracks = trams();
        let t = tracks[0].track();
        let round = t.round_s();
        // Where a rider is at `now`, and the relay's word on their going from `held` to `to` then.
        let rider = |now: f64| t.car_pos(0, now).0 + Vec3::new(8.0 * (now * 0.3).sin() as f32, 1.7, -0.4);
        let judge = |s: &mut MoveState, at: f64, unix_s: f64, held: Vec3, to: Vec3| s.check(at, &MoveContext { tracks: &tracks, unix_s, ..ctx(&r, held, to) });
        for clock in [0.0, -1.0, 1.0] {
            let mut s = MoveState::fresh(0.0, &r);
            for k in 1..(15.0 * round) as u32 {
                let (was, now) = (f64::from(k - 1) / 15.0, f64::from(k) / 15.0);
                assert_eq!(judge(&mut s, now, now + clock, rider(was), rider(now)), Verdict::Accept, "at {now:.1} s, the relay's clock {clock} s out");
            }
        }
        for gap in [3.0, 8.0, 25.0] {
            let mut from = 0.0;
            while from < round {
                let now = from + gap;
                let mut s = MoveState::fresh(from, &r);
                assert_eq!(judge(&mut s, now, now, rider(from), rider(now)), Verdict::Accept, "{gap} s without a word from {from:.0} s on");
                let mut s = MoveState::fresh(from, &r);
                for k in 1..=(gap * 15.0) as u32 {
                    let (was, then) = (from + f64::from(k - 1) / 15.0, from + f64::from(k) / 15.0);
                    assert_eq!(judge(&mut s, now, now, rider(was), rider(then)), Verdict::Accept, "{gap} s of updates at once from {from:.0} s on, the one of {then:.1} s");
                }
                from += 7.0;
            }
        }
        let open = t.stands_open("town").expect("the line calls at the town");
        let leap = |to: Vec3| judge(&mut MoveState::fresh(open, &r), open, open, rider(open), to);
        for along in [-400.0, 200.0, 900.0] {
            assert!(matches!(leap(rider(open) + Vec3::X * along), Verdict::Correct { .. }), "{along} m along the track from a standing car");
        }
    }

    /// A player the relay holds on the track (their connection dropped in a car that has gone on) may be
    /// stood on the platform nearest there, however far; from anywhere else, or to anywhere else, another
    /// platform of the line too, the same words are a walk of that length.
    #[test]
    fn off_the_track_is_only_from_a_track_to_its_platforms() {
        let r = rules();
        let tracks = trams();
        let judge = |held: Vec3, to: Vec3| {
            let c = MoveContext { declared: Some(&MoveDecl::OffTheTrack), tracks: &tracks, ..ctx(&r, held, to) };
            MoveState::fresh(0.0, &r).check(0.0, &c)
        };
        let t = tracks[0].track();
        let eye = Vec3::Y * 1.7;
        let on = t.from + Vec3::X * 700.0 + eye;
        let spot = t.spot_for(on - eye).expect("that is on the track") + eye;
        assert!(floor_distance(on, spot, None) > 200.0, "a long way: {:.0} m", floor_distance(on, spot, None));
        assert_eq!(judge(on, spot), Verdict::Accept);
        assert!(matches!(judge(on, spot + Vec3::X * 60.0), Verdict::Correct { .. }), "to somewhere that is no platform");
        for s in t.stops_m.iter().map(|s| t.from.x + *s as f32).filter(|x| (x - spot.x).abs() > 1.0) {
            assert!(matches!(judge(on, Vec3::new(s, spot.y, spot.z)), Verdict::Correct { .. }), "to the platform at {s:.0}, not the nearest");
        }
        assert!(matches!(judge(on + Vec3::Y * 18.0, spot), Verdict::Correct { .. }), "from the street over the track");
    }

    /// Walk `n` updates `dt` apart (relay seconds, from `t0`), each `step` further on, judging
    /// each and holding the player where an accepted one put them (as the handler does). Returns
    /// the verdicts and where the relay holds them at the end.
    fn walk(s: &mut MoveState, r: &MovingRules, from: Vec3, step: Vec3, n: usize, t0: f64, dt: f64) -> (Vec<Verdict>, Vec3) {
        let mut held = from;
        let mut out = Vec::new();
        for i in 1..=n {
            let to = held + step;
            let v = s.check(t0 + dt * i as f64, &ctx(r, held, to));
            if v == Verdict::Accept {
                held = to;
            }
            out.push(v);
        }
        (out, held)
    }

    /// The box of r0-32-0, a homestead plot of 55 x 6 x 89 at the ship's origin (two storeys since ship
    /// homes increment 7). These tests were written on the seed ship's r0-32-0 (data/blueprints/
    /// ship_structure.ron), and its points (the door at (53.5, 40.5), the Commons east of it at x 65
    /// to 99, First Street down to z 195) stand in that frame; since the seed ship was deleted on
    /// 2026-12-18 the box is the frozen two-storey ship's (`humanity_ship::test_homes`), the same
    /// plot. The rules here judge any box; the generated world ship's plots are 21 x 6 x 34.
    fn p1() -> Aabb {
        let ship = humanity_ship::test_homes::two_storey_ship_unassembled();
        ship.plots.iter().find(|p| p.id == "r0-32-0").expect("the two-storey ship's r0-32-0").aabb()
    }

    /// A one-storey plot 3 m tall (the seed ship's cabin plots, c1 to c16, until 2026-12-18), off
    /// to one side of r0-32-0.
    fn low_plot() -> Aabb {
        (Vec3::new(200.0, 0.0, 0.0), Vec3::new(206.0, 3.0, 4.0))
    }

    /// EVERY HONEST WALK IS TAKEN: a sprint at 15 updates a second for 20 s, the fastest walk the
    /// data allows (24.1 m/s) for 10 s, a second of updates held up by the network and then
    /// delivered all at once, a ladder climbed at 3 m/s and a fall from 8 m. Seen red 2026-10-04
    /// with the allowance kept for no time at all (`caps` times 0, so each update had only the
    /// slack): "the fastest legitimate walk was corrected".
    #[test]
    fn every_honest_walk_is_taken() {
        let r = rules();
        let start = Vec3::new(53.5, 1.7, 40.5);
        let mut s = MoveState::fresh(0.0, &r);
        let (v, at) = walk(&mut s, &r, start, Vec3::new(0.0, 0.0, 9.5 / 15.0), 300, 0.0, 1.0 / 15.0);
        assert!(v.iter().all(|v| *v == Verdict::Accept), "a sprint was corrected: {:?}", v.iter().position(|v| *v != Verdict::Accept));
        let (v, at) = walk(&mut s, &r, at, Vec3::new(24.1 / 15.0, 0.0, 0.0), 150, 20.0, 1.0 / 15.0);
        assert!(v.iter().all(|v| *v == Verdict::Accept), "the fastest legitimate walk was corrected");
        // A second with nothing arriving, then the second's fifteen updates at the same instant.
        let (v, at) = walk(&mut s, &r, at, Vec3::new(0.0, 0.0, 24.1 / 15.0), 15, 31.0, 0.0);
        assert!(v.iter().all(|v| *v == Verdict::Accept), "updates bunched by the network were corrected: {v:?}");
        let (v, at) = walk(&mut s, &r, at, Vec3::new(0.0, 3.0 / 15.0, 0.0), 30, 32.0, 1.0 / 15.0);
        assert!(v.iter().all(|v| *v == Verdict::Accept), "a ladder climb was corrected");
        let fall = s.check(35.0, &ctx(&r, at, at - Vec3::new(0.0, 8.0, 0.0)));
        assert_eq!(fall, Verdict::Accept, "a fall from 8 m in one update after a pause");
    }

    /// WALKING RIGHT ROUND THE SHIP IS WALKING (F2, 2026-12-23): half way round, the numbers go on from the
    /// other side, 14 km from the last ones, and it is one step. A jump of 60 m over the same place is still too far.
    #[test]
    fn a_step_over_the_far_side_is_a_step() {
        let r = rules();
        let step = |from: f32, to: f32| {
            let c = MoveContext { round_m: Some(14_364.0), ..ctx(&r, Vec3::new(3.0, 1.7, from), Vec3::new(3.0, 1.7, to)) };
            MoveState::fresh(0.0, &r).check(0.0, &c)
        };
        assert_eq!((step(7_181.5, -7_181.5), step(-7_181.9, 7_181.9)), (Verdict::Accept, Verdict::Accept), "a metre on, either way");
        assert_ne!(step(7_150.0, -7_150.0), Verdict::Accept, "64 m across it");
        assert_ne!(step(0.0, 7_000.0), Verdict::Accept);
        // On the plate that lies on the line, counted on past it.
        assert_eq!((step(7_181.0, 7_190.0), step(-7_181.0, -7_190.0)), (Verdict::Accept, Verdict::Accept));
    }

    /// NO NUMBER IS NOWHERE (2026-12-24, found by reading): a place whose number is huge is no distance from anywhere when it is counted
    /// the shorter way round, so somebody could go there, and from there to any home of the ring, in two messages; an
    /// infinite one passed as a step through a teleporter of one's own. Both are answered as any jump is.
    #[test]
    fn a_place_past_every_number_of_the_ring_is_refused() {
        let r = rules();
        let home = p1();
        let pad = home.0 + Vec3::new(3.0, 0.0, 3.0);
        let link = MoveDecl::Link { zone: humanity_ship::ship_structure::HOME_ZONE_ID.into(), from: "a".into(), to: "b".into(), from_at: pad, to_at: pad + Vec3::X * 2.0 };
        let held = pad + Vec3::Y * 1.7;
        for z in [14_364.0 + held.z, 1e15, -1e20, 1e30, 3e33, f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
            for declared in [None, Some(&link)] {
                let c = MoveContext { round_m: Some(14_364.0), own_plot: Some(home), declared, ..ctx(&r, held, Vec3::new(held.x, held.y, z)) };
                let v = MoveState::fresh(0.0, &r).check(0.0, &c);
                assert!(matches!(v, Verdict::Correct { .. }), "to z {z}, by a teleporter {}: {v:?}", declared.is_some());
            }
        }
    }

    /// AN OVERSIZED JUMP IS CORRECTED, NEVER LEFT FROZEN: 60 m in one update (past the 46.9 m a
    /// player can bank) is answered with a correction; the updates already on their way from
    /// there are dropped quietly; the correction is sent again when the game has still not
    /// applied it 2 s later; and once the game says it stands where it was corrected to, its
    /// next step is taken. Seen red 2026-10-04 with `correct` answering `Drop` (the old rule's
    /// silent refusal): "an oversized jump was answered with Drop".
    #[test]
    fn an_oversized_jump_is_corrected_never_frozen() {
        let r = rules();
        let held = Vec3::new(76.0, 1.7, 64.0);
        let far = held + Vec3::new(0.0, 0.0, 60.0);
        let mut s = MoveState::fresh(0.0, &r);
        let v = s.check(3.0, &ctx(&r, held, far));
        assert_eq!(v, Verdict::Correct { reason: "too_fast" }, "an oversized jump was answered with {v:?}");
        assert_eq!(s.seq, 1);
        for i in 1..10 {
            let stale = s.check(3.0 + 0.066 * f64::from(i), &ctx(&r, held, far + Vec3::new(0.0, 0.0, 0.1 * i as f32)));
            assert_eq!(stale, Verdict::Drop, "an update sent before the correction landed");
        }
        assert_eq!(s.check(5.1, &ctx(&r, held, far)), Verdict::Resend, "still not applied after 2 s: sent again");
        let mut back = ctx(&r, held, held + Vec3::new(0.0, 0.0, 0.6));
        back.applied = 1;
        assert_eq!(s.check(5.2, &back), Verdict::Accept, "the next step after the correction was taken");
        // Another oversized jump straight away waits out the gap, then is corrected too.
        let mut again = ctx(&r, held, far);
        again.applied = 1;
        assert_eq!(s.check(5.25, &again), Verdict::Drop, "inside the 0.5 s gap");
        assert_eq!(s.check(5.8, &again), Verdict::Correct { reason: "too_fast" });
        assert_eq!(s.seq, 2);
        // Straight up is checked too: 40 m at once.
        let mut t = MoveState::fresh(0.0, &r);
        assert_eq!(t.check(3.0, &ctx(&r, held, held + Vec3::new(0.0, 40.0, 0.0))), Verdict::Correct { reason: "too_fast" });
    }

    /// A TELEPORTER IS TAKEN BY ITS IDS: in a shared zone, a jump declared through a link of the
    /// relay's own ship, by its ids, from its entry pad, lands however far the pads are apart; a
    /// link the ship does not have, or a jump from nowhere near the pad, is corrected. In the
    /// player's own home (which the relay has no copy of), both ends must stand on their own
    /// plot. Seen red 2026-10-04 with every declared move judged as walking: "a 44.6 m jump
    /// through the Commons' teleporter was corrected: Correct { reason: \"too_fast\" }".
    #[test]
    fn a_teleporter_is_taken_by_its_ids() {
        let r = rules();
        let link = TransitLink {
            zone: "commons".into(),
            from: "teleporter-1".into(),
            to: "teleporter-2".into(),
            from_at: Vec3::new(70.0, 0.0, 30.0),
            to_at: Vec3::new(90.0, 0.0, 70.0),
            from_yaw: 0.0,
            reach_m: 0.75,
        };
        let links = [link.clone()];
        let held = Vec3::new(70.2, 1.7, 30.1);
        let landed = Vec3::new(90.1, 1.7, 70.0);
        let decl = link.declaration();
        let judge = |held: Vec3, to: Vec3, d: &MoveDecl, plot: Option<Aabb>, bank: f32| {
            let mut s = MoveState::fresh(0.0, &r);
            s.bank_h = bank;
            s.check(0.0, &MoveContext { tracks: &[], unix_s: 0.0, rules: &r, held, to, declared: Some(d), applied: 0, round_m: None, own_plot: plot, links: &links, vehicle_mps: None })
        };
        let v = judge(held, landed, &decl, None, 0.0);
        assert_eq!(v, Verdict::Accept, "a {:.1} m jump through the Commons' teleporter was corrected: {v:?}", held.distance(landed));
        let unknown = MoveDecl::Link { zone: "commons".into(), from: "teleporter-1".into(), to: "teleporter-9".into(), from_at: link.from_at, to_at: link.to_at };
        assert_eq!(judge(held, landed, &unknown, None, 46.0), Verdict::Correct { reason: "link_unknown" });
        let far_from_pad = Vec3::new(20.0, 1.7, 30.0);
        assert_eq!(judge(far_from_pad, landed, &decl, None, 46.0), Verdict::Correct { reason: "too_fast" }, "a jump from 50 m off the pad");
        // The player's own home: the ends must be on their own plot.
        let home = MoveDecl::Link { zone: "home".into(), from: "teleporter-1".into(), to: "teleporter-2".into(), from_at: Vec3::new(22.5, 0.0, 20.0), to_at: Vec3::new(31.0, 0.0, 80.0) };
        assert_eq!(judge(Vec3::new(22.5, 1.7, 20.2), Vec3::new(31.0, 1.7, 80.0), &home, Some(p1()), 0.0), Verdict::Accept);
        let off_plot = MoveDecl::Link { zone: "home".into(), from: "teleporter-1".into(), to: "teleporter-2".into(), from_at: Vec3::new(22.5, 0.0, 20.0), to_at: Vec3::new(80.0, 0.0, 60.0) };
        assert_eq!(judge(Vec3::new(22.5, 1.7, 20.2), Vec3::new(80.0, 1.7, 60.0), &off_plot, Some(p1()), 46.0), Verdict::Correct { reason: "link_off_plot" });
        assert_eq!(judge(Vec3::new(22.5, 1.7, 20.2), Vec3::new(31.0, 1.7, 80.0), &home, None, 46.0), Verdict::Correct { reason: "link_off_plot" }, "a guest has no home to jump in");
    }

    /// SHUTTING THE BUILD EDITOR LANDS ONLY ON YOUR OWN PLOT, at most 90 m from where the relay
    /// holds you, however little allowance is left. Seen red 2026-10-04 with every declared move
    /// judged as walking: "shutting the editor 25.0 m from the corridor was corrected".
    #[test]
    fn shutting_the_editor_lands_only_on_your_own_plot() {
        let r = rules();
        let judge = |held: Vec3, to: Vec3| {
            let mut s = MoveState::fresh(0.0, &r);
            s.bank_h = 0.0;
            s.check(0.0, &MoveContext { tracks: &[], unix_s: 0.0, rules: &r, held, to, declared: Some(&MoveDecl::Editor), applied: 0, round_m: None, own_plot: Some(p1()), links: &[], vehicle_mps: None })
        };
        let corridor = Vec3::new(60.0, 1.7, 45.0);
        let door = Vec3::new(53.5, 1.7, 40.5);
        let deep = Vec3::new(40.0, 1.7, 30.0);
        let v = judge(corridor, deep);
        assert_eq!(v, Verdict::Accept, "shutting the editor {:.1} m from the corridor was corrected", corridor.distance(deep));
        assert_eq!(judge(corridor, door), Verdict::Accept);
        assert_eq!(judge(corridor, Vec3::new(80.0, 1.7, 60.0)), Verdict::Correct { reason: "editor_off_plot" }, "a build spot in the Commons");
        assert_eq!(judge(Vec3::new(70.0, 1.7, 190.0), door), Verdict::Correct { reason: "editor_too_far" }, "from the far end of First Street");
    }

    /// A VEHICLE GOES AT ITS OWN SPEED when that is faster than on foot (a 40 m/s one here; no
    /// shipped vehicle is), only while declared, and only a vehicle the relay knows. Ten seconds:
    /// on foot the banked allowance covers 40 m/s for about five. Seen red 2026-10-04 with the
    /// declared vehicle's speed ignored: "ten seconds at the car's 40 m/s".
    #[test]
    fn a_vehicle_goes_at_its_own_speed() {
        let r = rules();
        let car = MoveDecl::Vehicle { vehicle: "fast_car".into() };
        let drive = |declared: Option<&MoveDecl>, mps: Option<f32>| {
            let mut s = MoveState::fresh(0.0, &r);
            let mut held = Vec3::new(70.0, 1.7, 90.0);
            let mut verdicts = Vec::new();
            for i in 1..=150 {
                let to = held + Vec3::new(0.0, 0.0, 40.0 / 15.0);
                let v = s.check(f64::from(i) / 15.0, &MoveContext { tracks: &[], unix_s: 0.0, rules: &r, held, to, declared, applied: 0, round_m: None, own_plot: None, links: &[], vehicle_mps: mps });
                if v == Verdict::Accept {
                    held = to;
                }
                verdicts.push(v);
            }
            verdicts
        };
        assert!(drive(Some(&car), Some(40.0)).iter().all(|v| *v == Verdict::Accept), "ten seconds at the car's 40 m/s");
        assert!(drive(None, None).iter().any(|v| *v != Verdict::Accept), "40 m/s on foot is corrected");
        assert!(drive(Some(&car), None).iter().any(|v| *v != Verdict::Accept), "an unknown vehicle goes at walking speed");
    }

    /// A RECONNECT MAY MOVE AS FAR AS THE TIME AWAY ALLOWS (at most 90 m), once; and it forgives a
    /// correction the game never got. Seen red 2026-10-04 with `rejoin` granting nothing: "after
    /// 5 s away, an 80 m first move was corrected".
    #[test]
    fn a_reconnect_may_move_as_far_as_the_time_away_allows() {
        let r = rules();
        let held = Vec3::new(70.0, 1.7, 100.0);
        let there = held + Vec3::new(0.0, 0.0, 80.0);
        let mut quick = MoveState::fresh(0.0, &r);
        quick.rejoin(1.0, &r);
        assert_eq!(quick.check(1.0, &ctx(&r, held, there)), Verdict::Correct { reason: "too_fast" }, "1 s away is not 80 m");
        let mut away = MoveState::fresh(0.0, &r);
        away.rejoin(5.0, &r);
        assert_eq!(away.check(5.0, &ctx(&r, held, there)), Verdict::Accept, "after 5 s away, an 80 m first move was corrected");
        assert_eq!(away.check(5.1, &ctx(&r, there, there + Vec3::new(0.0, 0.0, 80.0))), Verdict::Correct { reason: "too_fast" }, "the grant is spent");
        let mut pending = MoveState::fresh(0.0, &r);
        assert!(matches!(pending.check(1.0, &ctx(&r, held, there)), Verdict::Correct { .. }));
        pending.rejoin(30.0, &r);
        assert_eq!(pending.check(30.0, &ctx(&r, held, held + Vec3::new(0.5, 0.0, 0.0))), Verdict::Accept, "the welcome forgave the correction");
    }

    /// MOVING HOUSE FROM INSIDE IT (docs/design/ship-homes-and-logistics.md 10.3): a player down in the pod when their home moves
    /// is stood on the street by its old door, 56 m off and 18 m up, though an update of theirs came between;
    /// only off that plot, and only for a moment.
    #[test]
    fn stepping_off_the_plot_your_home_left_is_free_for_a_moment() {
        let r = rules();
        let plot = (Vec3::ZERO, Vec3::new(34.0, 6.0, 55.0));
        let (bed, street) = (Vec3::new(17.0, -16.0, 2.0), Vec3::new(30.0, 1.7, 57.0));
        let gone = || MoveState { house_gone: Some((plot, 10.0)), ..MoveState::fresh(0.0, &r) };
        let mut s = gone();
        assert_eq!(s.check(0.1, &ctx(&r, bed, bed + Vec3::X)), Verdict::Accept, "an update on its way when the home moved");
        assert_eq!(s.check(0.2, &ctx(&r, bed, street)), Verdict::Accept, "out onto the street");
        assert!(matches!(s.check(0.3, &ctx(&r, street, street + Vec3::new(80.0, 0.0, 0.0))), Verdict::Correct { .. }), "and no farther");
        assert!(matches!(gone().check(10.1, &ctx(&r, bed, street)), Verdict::Correct { .. }), "ten seconds later it is a walk");
        assert!(matches!(MoveState::fresh(0.0, &r).check(0.2, &ctx(&r, bed, street)), Verdict::Correct { .. }), "with no home moved it is a walk");
    }

    /// A DECLARED LINK NEVER MAKES A MOVE FAIL THAT WOULD PASS AS WALKING (the review of
    /// increment 4, M3). The game keeps one declaration for its next update, and a later one
    /// overwrites it: a player who landed on pad B and opened a page while standing there bounced
    /// B to A to B, sent nothing while the page was open, and the update after it said A to B
    /// while the relay held them at B. Judged through the link, that is the walk from B to A's
    /// pad, 44.6 m here: corrected, though the player never moved. A link's walk is now the
    /// shorter of the walk through it and the walk straight across.
    ///
    /// Seen red 2026-10-04 on the code before the fix: "a 0.14 m step on pad B declared as the A to
    /// B jump it followed was corrected: Correct { reason: \"too_fast\" }".
    #[test]
    fn a_declared_link_never_makes_a_walk_fail() {
        let r = rules();
        let link = TransitLink { zone: "commons".into(), from: "teleporter-1".into(), to: "teleporter-2".into(), from_at: Vec3::new(70.0, 0.0, 30.0), to_at: Vec3::new(90.0, 0.0, 70.0), from_yaw: 0.0, reach_m: 0.75 };
        let links = [link.clone()];
        let at_b = Vec3::new(90.1, 1.7, 70.0);
        let step = Vec3::new(90.2, 1.7, 70.1);
        let mut s = MoveState::fresh(0.0, &r);
        s.bank_h = 0.0;
        let v = s.check(0.0, &MoveContext { tracks: &[], unix_s: 0.0, rules: &r, held: at_b, to: step, declared: Some(&link.declaration()), applied: 0, round_m: None, own_plot: None, links: &links, vehicle_mps: None });
        assert_eq!(v, Verdict::Accept, "a {:.2} m step on pad B declared as the A to B jump it followed was corrected: {v:?}", at_b.distance(step));
        // The same in the player's own home.
        let home = MoveDecl::Link { zone: "home".into(), from: "teleporter-1".into(), to: "teleporter-2".into(), from_at: Vec3::new(22.5, 0.0, 20.0), to_at: Vec3::new(31.0, 0.0, 80.0) };
        let at_east = Vec3::new(31.0, 1.7, 80.0);
        let mut s = MoveState::fresh(0.0, &r);
        s.bank_h = 0.0;
        let v = s.check(0.0, &MoveContext { tracks: &[], unix_s: 0.0, rules: &r, held: at_east, to: at_east + Vec3::new(0.1, 0.0, 0.0), declared: Some(&home), applied: 0, round_m: None, own_plot: Some(p1()), links: &[], vehicle_mps: None });
        assert_eq!(v, Verdict::Accept, "a step on the home's east pad declared as the jump it followed was corrected: {v:?}");
    }

    /// A RECONNECT GETS THE TIME AWAY OR THE BANK, NEVER BOTH (the review of increment 4, M4). The
    /// grant a reconnect earns was added on top of the allowance the time away had refilled: after
    /// 3 s away a 137.8 m first move was taken (the most anyone could have walked is 72 m, and the
    /// design says a reconnect moves at most 90 m); and a grant spent in full left the whole bank
    /// for the very next update, 90 m and then 47 m at once.
    ///
    /// Seen red 2026-10-04 on the code before the fix: "after 3 s away a 137 m first move was
    /// taken" (left: Accept, right: Correct { reason: "too_fast" }).
    #[test]
    fn a_reconnect_gets_the_time_away_or_the_bank_never_both() {
        let r = rules();
        let held = Vec3::new(70.0, 1.7, 100.0);
        let mut s = MoveState::fresh(0.0, &r);
        s.rejoin(3.0, &r);
        let v = s.check(3.0, &ctx(&r, held, held + Vec3::new(0.0, 0.0, 137.0)));
        assert_eq!(v, Verdict::Correct { reason: "too_fast" }, "after 3 s away a 137 m first move was taken");
        let mut t = MoveState::fresh(0.0, &r);
        t.rejoin(5.0, &r);
        let there = held + Vec3::new(0.0, 0.0, 89.0);
        assert_eq!(t.check(5.0, &ctx(&r, held, there)), Verdict::Accept, "89 m after 5 s away");
        let v = t.check(5.0, &ctx(&r, there, there + Vec3::new(0.0, 0.0, 40.0)));
        assert_eq!(v, Verdict::Correct { reason: "too_fast" }, "the grant spent in full left the bank for the next update: 40 m more at once was {v:?}");
    }

    /// SHUTTING THE EDITOR STANDS YOU ON YOUR PLOT'S FLOOR, AND ONLY AS OFTEN AS A PERSON CAN (the
    /// review of increment 4, M5). The editor's declaration skipped the up-and-down check and
    /// needed no sign of an editor at all: standing still with the update's height at 500 m on
    /// your own plot was taken, and so were 30 hops of 80 m in 2 s, each declared as the editor's.
    /// So were 30 forged teleporter jumps of 103 m in your own home, whose ends the relay can only
    /// check are on your plot. Now an editor close lands at standing height on the plot's floor,
    /// and declared jumps of either kind come no more often than a person can make them.
    ///
    /// Seen red 2026-10-04 on the code before the fix: "an editor close 500 m up on the plot was
    /// Accept".
    #[test]
    fn declared_jumps_land_on_the_floor_no_faster_than_a_person() {
        let r = rules();
        let door = Vec3::new(53.5, 1.7, 40.5);
        let judge = |s: &mut MoveState, now: f64, held: Vec3, to: Vec3, d: &MoveDecl| s.check(now, &MoveContext { tracks: &[], unix_s: 0.0, rules: &r, held, to, declared: Some(d), applied: 0, round_m: None, own_plot: Some(p1()), links: &[], vehicle_mps: None });
        let mut s = MoveState::fresh(0.0, &r);
        let v = judge(&mut s, 0.0, door, Vec3::new(door.x, 500.0, door.z), &MoveDecl::Editor);
        assert!(matches!(v, Verdict::Correct { .. }), "an editor close 500 m up on the plot was {v:?}");
        let mut s = MoveState::fresh(0.0, &r);
        assert_eq!(judge(&mut s, 0.0, Vec3::new(60.0, 1.7, 45.0), Vec3::new(40.0, 1.7, 30.0), &MoveDecl::Editor), Verdict::Accept, "an honest editor close");
        // 30 hops of 80 m in 2 s, between two corners of the plot.
        let (a, b) = (Vec3::new(2.0, 1.7, 2.0), Vec3::new(2.0, 1.7, 82.0));
        let hops = |d: &dyn Fn(Vec3, Vec3) -> MoveDecl| {
            let mut s = MoveState::fresh(0.0, &r);
            let mut held = a;
            let mut taken = 0;
            for i in 0..30 {
                let to = if held == a { b } else { a };
                if judge(&mut s, f64::from(i) * 2.0 / 30.0, held, to, &d(held, to)) == Verdict::Accept {
                    held = to;
                    taken += 1;
                }
            }
            taken
        };
        let editor = hops(&|_, _| MoveDecl::Editor);
        assert!(editor <= 4, "{editor} of 30 editor hops of 80 m in 2 s were taken");
        let forged = hops(&|from, to| MoveDecl::Link { zone: "home".into(), from: "teleporter-1".into(), to: "teleporter-2".into(), from_at: Vec3::new(from.x, 0.0, from.z), to_at: Vec3::new(to.x, 0.0, to.z) });
        assert!(forged <= 4, "{forged} of 30 forged teleporter jumps of 80 m in 2 s were taken");
    }

    /// THE RELAY'S HALF ON A WORLD: a player spawned at their door is held there; a 60 m jump is
    /// answered with a correction to the door; the update that says it applied it is taken. Seen
    /// red 2026-10-04 with `judge_move` sending no message for a correction: "a correction
    /// message".
    #[test]
    fn a_world_answers_a_jump_with_where_it_holds_the_player() {
        let mut world = GameWorld::new();
        let door = world.default_spawn_position(); // a guest's place: a homestead's garden is shut to them
        let id = world.spawn_player("e11e0004", door);
        world.moves_on_join(id, JoinKind::Fresh);
        let (v, msg) = world.judge_move(id, [door[0], door[1], door[2] + 60.0], &serde_json::json!({}));
        assert_eq!(v, Verdict::Correct { reason: "too_fast" });
        let msg = msg.expect("a correction message");
        assert_eq!(msg["type"], "game_position_correction");
        assert_eq!(msg["position"], serde_json::json!(door), "it says where the relay holds them");
        assert_eq!(msg["seq"], 1);
        assert!(msg["message"].as_str().is_some_and(|m| !m.is_empty()));
        let (v, msg) = world.judge_move(id, [door[0], door[1], door[2] + 0.5], &serde_json::json!({ "correction": 1 }));
        assert_eq!((v, msg), (Verdict::Accept, None));
    }

    /// THE RELAY'S SHIP HAS ITS LINKS BY ID: today's ship has no teleporter aboard, so no jump in
    /// a shared zone is a link; a ship file with a teleporter pair in the Commons, named by ids,
    /// gives the relay both ways through it, in ship metres (the Commons stood at (65, 0, 20) on the
    /// seed ship; since 2026-12-18 wherever the generated ship puts it). Seen red 2026-10-04 with `transit_link` matching the
    /// zone and the entry pad only: "assertion failed: ship.transit_link(\"commons\",
    /// \"tp-west\", \"tp-north\").is_none()".
    #[test]
    fn the_relays_links_resolve_by_id() {
        assert!(GameWorld::new().transit.is_empty(), "the shipped ship has no teleporter in a shared zone");
        let mut ship = humanity_ship::ship_structure::ShipStructure::load_ship_file(std::path::Path::new("data")).expect("the ship file");
        let commons = ship.zones.iter_mut().find(|z| z.id == "commons").expect("the Commons");
        let corner = Vec3::from(commons.origin);
        let pad = |id: &str, pair: &str, x: f32, z: f32| humanity_ship::home_structure::PlacedStructure { id: id.into(), type_id: "teleporter".into(), pos: (x, 0.0, z), rot_deg: 0.0, pair: Some(pair.into()) };
        commons.body.structures = vec![pad("tp-west", "tp-east", 3.0, 30.0), pad("tp-east", "tp-west", 30.0, 30.0)];
        let links = ship.transit_links();
        assert_eq!(links.len(), 2);
        let l = ship.transit_link("commons", "tp-west", "tp-east").expect("the link by its ids");
        assert_eq!(l.from_at, corner + Vec3::new(3.0, 0.0, 30.0), "in ship metres: the Commons stands at {corner}");
        assert!(ship.transit_link("commons", "tp-west", "tp-north").is_none());
    }

    /// AN OLD STORED WORLD LOADS UNDER THE SPEED CHECK: a database holding the world the previous
    /// code stored (increment 3's `game_world_snapshot_v10`) opens, its world restores with its
    /// players reaped as ghosts as always (their progress kept), and a player who joins afterwards
    /// starts with a fresh allowance at their door: a step is taken and an oversized jump is
    /// corrected. tests/fixtures/relay/ship_world_v10.json is EXACTLY what the previous code
    /// wrote, unedited: produced 2026-10-04 on 67a47bc65 (v0.1456.0) by `GameWorld::new()`, a
    /// player "e11e0002" spawned at r0-30-0's door with r0-30-0 set as their plot and moved to
    /// (70, 1.7, 120), 30 s of ticks, then `save_to_db`, and the stored blob copied out. Seen red
    /// 2026-10-04 with `restore_from_db` wanting a field the old world never stored (the speed
    /// check's books, as if they had been added to the snapshot): "the stored world restores".
    #[test]
    fn an_old_stored_world_loads_under_the_speed_check() {
        let db = crate::relay::storage::Storage::open_temp("movecheck_v10");
        let blob = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/tests/fixtures/relay/ship_world_v10.json"));
        let old: serde_json::Value = serde_json::from_str(blob).expect("the fixture parses");
        db.save_game_world(GameWorld::PERSIST_KEY, blob, old["game_time"].as_f64().unwrap(), old["next_entity_id"].as_u64().unwrap()).expect("store it");
        let mut world = GameWorld::new();
        assert!(world.restore_from_db(&db), "the stored world restores");
        assert_eq!(world.player_count(), 0, "its player was reaped as a ghost");
        assert!(db.load_player_progress("e11e0002").expect("query").is_some(), "and kept their progress");
        assert!(world.moves.is_empty(), "nothing of the speed check is stored");
        let door = world.default_spawn_position();
        let step = [door[0], door[1], door[2] + 0.5];
        let id = world.spawn_player("e11e0002", door);
        world.moves_on_join(id, JoinKind::Fresh);
        assert_eq!(world.judge_move(id, step, &serde_json::json!({})).0, Verdict::Accept);
        world.update_position(id, step, [0.0, 0.0, 0.0, 1.0]);
        assert!(matches!(world.judge_move(id, [door[0], door[1], door[2] - 100.0], &serde_json::json!({})).0, Verdict::Correct { .. }));
    }

    /// SHUTTING THE EDITOR ON THE UPPER FLOOR IS TAKEN (ship homes increment 7): on r0-32-0, a 6 m
    /// homestead plot, an editor close standing a person on the upper floor (feet 3.0 m, eyes 4.7)
    /// is accepted like one on the ground floor; one over the plot's top (feet 6.0) is refused, and
    /// so is one over the highest floor a 6 m home can stand anyone on (feet 4.3: the top less the
    /// 2.0 m a person stands in, past the 0.25 m of rounding); on a 3 m plot of one storey (the seed
    /// ship's cabin plot c1 until 2026-12-18, a box made by hand since), nothing higher than 1.0 m.
    /// The relay has no copy of the home, so it cannot tell the upper floor from
    /// mid-air: any height from the floor to that highest floor is taken (`on_a_floor_of`).
    ///
    /// Seen red 2026-10-20 on the rule before storeys (the plot's floor only): "an editor close on
    /// the upper floor of p1 was Correct { reason: \"editor_off_floor\" }". Its 3.3 m case ("past
    /// the top storey's floor", refused) became 4.3 m on 2026-10-21, when the rule stopped assuming
    /// 3.0 m storeys (`a_floor_at_any_height_the_editor_draws_is_taken`).
    #[test]
    fn shutting_the_editor_on_the_upper_floor_is_taken() {
        let r = rules();
        let judge = |plot: Aabb, to: Vec3| {
            let mut s = MoveState::fresh(0.0, &r);
            s.check(0.0, &MoveContext { tracks: &[], unix_s: 0.0, rules: &r, held: Vec3::new(plot.1.x - 1.5, 1.7, plot.0.z + 40.5), to, declared: Some(&MoveDecl::Editor), applied: 0, round_m: None, own_plot: Some(plot), links: &[], vehicle_mps: None })
        };
        let p1 = p1();
        assert_eq!(p1.1.y - p1.0.y, 6.0, "r0-32-0 is a two-storey plot");
        // The shipped plots are as tall, so this is their rule too.
        let shipped = humanity_ship::ship_structure::ShipStructure::load_ship_file(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").as_path()).expect("the ship file");
        assert!(shipped.plots.iter().all(|p| p.size.1 == 6.0), "a shipped plot is not 6 m tall");
        let at = |feet: f32| Vec3::new(40.0, feet + 1.7, 30.0);
        let v = judge(p1, at(3.0));
        assert_eq!(v, Verdict::Accept, "an editor close on the upper floor of r0-32-0 was {v:?}");
        assert_eq!(judge(p1, at(0.0)), Verdict::Accept, "on the ground floor");
        assert_eq!(judge(p1, at(3.2)), Verdict::Accept, "within the 0.25 m of rounding of the upper floor");
        assert_eq!(judge(p1, at(6.0)), Verdict::Correct { reason: "editor_off_floor" }, "over the plot's top");
        assert_eq!(judge(p1, at(4.3)), Verdict::Correct { reason: "editor_off_floor" }, "past the highest floor a 6 m home can stand anyone on");
        assert_eq!(judge(p1, at(-0.5)), Verdict::Correct { reason: "editor_off_floor" }, "under the plot's floor");
        let low = low_plot();
        let on_low = |feet: f32| Vec3::new(low.0.x + 1.5, feet + 1.7, low.0.z + 1.2);
        assert_eq!(judge(low, on_low(0.0)), Verdict::Accept, "a 3 m plot's floor");
        assert_eq!(judge(low, on_low(3.0)), Verdict::Correct { reason: "editor_off_floor" }, "a 3 m plot has no upper floor");
        assert_eq!(judge(low, on_low(1.5)), Verdict::Correct { reason: "editor_off_floor" }, "nor a floor with less than 2.0 m under its roof");
    }

    /// A FLOOR AT ANY HEIGHT THE EDITOR DRAWS IS TAKEN, NOT ONLY EVERY 3.0 M (ship homes increment
    /// 7, the review of 2026-10-21). The B editor puts a slab's top anywhere from 0.5 m to the
    /// home's height less 0.5 m, so a home's storeys need not be 3.0 m: in a 5.0 m home of two
    /// 2.5 m storeys, a close onto the upper floor (feet 2.5 m) is taken; so is one on r0-32-0 onto a
    /// floor at 3.5 m (the 2.5 m top storey of a 6 m home whose owner raised the slab), and one onto
    /// the glass lids' height over the homestead's ground rooms, 3.0 m, which the relay cannot tell
    /// from the upper floor beside them (the game is what refuses a close onto a lid:
    /// engine/home_plot.rs `no_editor_close_lands_on_a_glass_lid_and_the_relay_takes_every_one`).
    /// Still refused: a 5.0 m home's 1.0 m under its roof (feet 3.5, more than its top less 2.0 m).
    ///
    /// Seen red first (2026-10-21) on the rule that took the top less one 3.0 m storey (`STOREY_M`)
    /// as the highest floor: "a close onto the upper floor of a home of two 2.5 m storeys / left:
    /// Correct { reason: \"editor_off_floor\" } / right: Accept".
    #[test]
    fn a_floor_at_any_height_the_editor_draws_is_taken() {
        let r = rules();
        let judge = |plot: Aabb, to: Vec3| {
            let mut s = MoveState::fresh(0.0, &r);
            s.check(0.0, &MoveContext { tracks: &[], unix_s: 0.0, rules: &r, held: Vec3::new(plot.0.x + 5.0, plot.0.y + 1.7, plot.0.z + 5.0), to, declared: Some(&MoveDecl::Editor), applied: 0, round_m: None, own_plot: Some(plot), links: &[], vehicle_mps: None })
        };
        // A plot 5.0 m tall: a home of two storeys of 2.5 m.
        let short: Aabb = (Vec3::new(100.0, 0.0, 0.0), Vec3::new(120.0, 5.0, 20.0));
        let on = |plot: Aabb, feet: f32| Vec3::new(plot.0.x + 6.0, plot.0.y + feet + 1.7, plot.0.z + 6.0);
        assert_eq!(judge(short, on(short, 2.5)), Verdict::Accept, "a close onto the upper floor of a home of two 2.5 m storeys");
        assert_eq!(judge(short, on(short, 0.0)), Verdict::Accept, "its ground floor");
        assert_eq!(judge(short, on(short, 3.5)), Verdict::Correct { reason: "editor_off_floor" }, "1.5 m under its roof");
        let p1 = p1();
        assert_eq!(judge(p1, Vec3::new(40.0, 3.5 + 1.7, 30.0)), Verdict::Accept, "a floor at 3.5 m on r0-32-0, a 2.5 m top storey");
        assert_eq!(judge(p1, Vec3::new(45.0, 3.0 + 1.7, 45.0)), Verdict::Accept, "the height of the glass lid over the kitchen");
    }

    /// A TELEPORT BETWEEN STOREYS PASSES, AND A LINK'S ENDS ARE MATCHED BY HEIGHT (ship homes
    /// increment 7). A teleporter pair in the player's home, one pad on the ground floor of r0-32-0 and
    /// one on its upper floor 60 m away, jumps them with no allowance left: the 3 m up is within the
    /// up-and-down allowance, as it was before storeys. But standing on the upper floor RIGHT OVER
    /// the ground pad is not standing in it: a declared jump from there is judged as the 60 m walk
    /// it would be, and so is one that lands a storey over the exit pad. A pad over the plot's top
    /// is on nobody's plot. The same for a link in a shared zone, by the relay's own pads.
    ///
    /// Seen red 2026-10-20 on the link check before storeys (both ends across the floor only): "a
    /// jump declared from the floor over the ground pad was Accept".
    #[test]
    fn a_teleport_between_storeys_passes_and_link_ends_match_by_height() {
        let r = rules();
        let judge = |held: Vec3, to: Vec3, d: &MoveDecl, links: &[TransitLink]| {
            let mut s = MoveState::fresh(0.0, &r);
            s.bank_h = 0.0;
            s.check(0.0, &MoveContext { tracks: &[], unix_s: 0.0, rules: &r, held, to, declared: Some(d), applied: 0, round_m: None, own_plot: Some(p1()), links, vehicle_mps: None })
        };
        let link = |from_at: Vec3, to_at: Vec3| MoveDecl::Link { zone: "home".into(), from: "teleporter-1".into(), to: "teleporter-2".into(), from_at, to_at };
        let (ground, upper) = (Vec3::new(22.5, 0.0, 20.0), Vec3::new(31.0, 3.0, 80.0));
        let eye = |pad: Vec3| pad + Vec3::new(0.0, 1.7, 0.1);
        assert_eq!(judge(eye(ground), eye(upper), &link(ground, upper), &[]), Verdict::Accept, "up a storey through the link");
        assert_eq!(judge(eye(upper), eye(ground), &link(upper, ground), &[]), Verdict::Accept, "and down");
        let over_ground = eye(ground) + Vec3::new(0.0, 3.0, 0.0);
        let flat = link(ground, Vec3::new(31.0, 0.0, 80.0));
        let v = judge(over_ground, eye(Vec3::new(31.0, 0.0, 80.0)), &flat, &[]);
        assert_eq!(v, Verdict::Correct { reason: "too_fast" }, "a jump declared from the floor over the ground pad was {v:?}");
        assert_eq!(judge(eye(ground), eye(Vec3::new(31.0, 3.0, 80.0)), &flat, &[]), Verdict::Correct { reason: "too_fast" }, "landing a storey over the exit pad");
        assert_eq!(judge(eye(ground), eye(Vec3::new(31.0, 6.5, 80.0)), &link(ground, Vec3::new(31.0, 6.5, 80.0)), &[]), Verdict::Correct { reason: "link_off_plot" }, "a pad over the plot's top");
        // A shared zone's link, by its ids: the relay's own pads, their height too.
        let commons = TransitLink { zone: "commons".into(), from: "teleporter-1".into(), to: "teleporter-2".into(), from_at: Vec3::new(70.0, 0.0, 30.0), to_at: Vec3::new(90.0, 0.0, 70.0), from_yaw: 0.0, reach_m: 0.75 };
        let links = [commons.clone()];
        assert_eq!(judge(eye(commons.from_at), eye(commons.to_at), &commons.declaration(), &links), Verdict::Accept, "the Commons' pair");
        assert_eq!(judge(eye(commons.from_at) + Vec3::new(0.0, 3.0, 0.0), eye(commons.to_at), &commons.declaration(), &links), Verdict::Correct { reason: "too_fast" }, "from over the Commons' pad");
    }
}
