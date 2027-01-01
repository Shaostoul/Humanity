//! Moving aboard the shared ship (increment 4 of docs/design/ship-homes-and-logistics.md,
//! "getting around at ship scale", and its section 5.10): how fast the relay lets a person go,
//! how a game says a fast move was a real one, and how far away another person still counts as
//! in view. Shared by the relay (src/relay/handlers/move_check.rs, game_interest.rs) and the game
//! (src/engine/move_check.rs), so the two read one set of rules: data/ship/shared_world.ron.
//!
//! Until this increment the relay refused any update more than 100 m from where it held a
//! player and kept them where they were, with no time in the rule at all: a modified game could
//! claim about 1.5 km/s by staying under 100 m per update at 15 updates a second, while an
//! honest one that jumped (shutting the build editor from the far end of First Street, a
//! teleporter) was left frozen on everyone else's screen, every later update refused too.

use glam::Vec3;
use serde::Deserialize;

/// How far the game may stand from where the relay holds the player before a welcome stands
/// them back there, metres, and the farthest a reconnect or shutting the build editor may move
/// them in one update. The relay used to refuse any update more than 100 m from where it held
/// them; 90 left a margin for one update's walk, and the welcome's rule and the editor's are
/// kept at it so a returning or building player is never moved farther than they could be
/// before (engine/home_plot.rs `stand_where_held`, `editor_close_spot`). One place for both
/// sides since increment 4: the relay's speed check grants a reconnect at most this.
pub const FAR_FROM_HELD_M: f32 = 90.0;

/// The rules for moving aboard and for who hears about it (data/ship/shared_world.ron, where
/// each number is explained).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SharedWorldRules {
    pub moving: MovingRules,
    pub delivery: DeliveryRules,
    pub homes: HomeRules,
}

/// How fast a person may go (data/ship/shared_world.ron `moving`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MovingRules {
    pub on_foot_mps: f32,
    pub vertical_mps: f32,
    pub jitter_margin: f32,
    pub banked_s: f32,
    pub slack_m: f32,
    pub correction_gap_s: f32,
    pub correction_resend_s: f32,
    /// Declared jumps (a teleporter, shutting the build editor) come at most one every this many
    /// seconds over time (the review of increment 4, M5).
    pub jump_every_s: f32,
    /// How many declared jumps a player keeps in reserve.
    pub jump_burst: f32,
}

/// Who hears about a move (data/ship/shared_world.ron `delivery`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DeliveryRules {
    pub in_view_m: f32,
    pub out_of_view_m: f32,
    /// The most other players somebody has in view, the nearest (src/relay/crowd/beat.rs).
    pub most_in_view: usize,
    /// The most players somebody is told of anew in one beat, the nearest first.
    pub meets_a_beat: usize,
    /// Seconds between two messages of movement to one person (src/relay/crowd/beat.rs).
    pub batch_every_s: f32,
    /// How long the stretches are that the ship is cut into along its length, each with a beat of its own, metres.
    pub stretch_m: f32,
    /// How often somebody is sent the players near them, the nearest first: a player belongs to the first of these
    /// that takes them.
    pub paces: Vec<Pace>,
    /// The least time between two rows about anyone else, seconds.
    pub others_every_s: f32,
    /// How often the place of somebody who does not move is said again, seconds.
    pub still_every_s: f32,
}

/// The players somebody is sent equally often: at most so many of the nearest, and none farther than so far.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Pace {
    pub nearest: usize,
    pub within_m: f32,
    /// The least time between two rows about one of them, seconds; 0: every move they make.
    pub every_s: f32,
}

/// Moving house, and who is told what of it (data/ship/shared_world.ron `homes`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct HomeRules {
    pub move_wait_s: f32,
    /// How often everyone is told anew which homes are lived in, seconds: all changes together, so nobody can
    /// tell who moved in where by watching for the moment.
    pub shown_every_s: f32,
}

impl SharedWorldRules {
    /// Read the rules from `data_dir`/ship/shared_world.ron, else the copy built into the exe
    /// (named in the log, after the disk read: scripts/lib/compiled-in.js counts the file as
    /// disk-first by that). A file that does not parse or fails `validate` is never half-used.
    pub fn load(data_dir: &std::path::Path) -> Self {
        let path = data_dir.join("ship").join("shared_world.ron");
        let shown = path.display().to_string();
        let text = std::fs::read_to_string(&path);
        let from_disk = match &text {
            Ok(t) => Self::parse(t).map_err(|e| format!("{shown} does not load ({e})")),
            Err(e) => Err(format!("{shown} could not be read ({e})")),
        };
        match from_disk {
            Ok(rules) => rules,
            Err(why) => {
                humanity_core::embedded_data::note_unreadable("ship/shared_world.ron", why);
                Self::parse(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/shared_world.ron")))
                    .expect("the built-in data/ship/shared_world.ron parses (moves.rs tests)")
            }
        }
    }

    /// Parse and check the rules (`validate`).
    pub fn parse(text: &str) -> Result<Self, String> {
        let rules: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        rules.validate()?;
        Ok(rules)
    }

    /// Every number finite and of a size that means something: speeds and radii above zero,
    /// the margins and allowances not negative, and the out-of-view radius at least the in-view
    /// one (RON reads `NaN` and `inf`, and a negative speed would correct every move).
    pub fn validate(&self) -> Result<(), String> {
        let m = &self.moving;
        let d = &self.delivery;
        let positive = [
            ("on_foot_mps", m.on_foot_mps),
            ("vertical_mps", m.vertical_mps),
            ("banked_s", m.banked_s),
            ("jump_every_s", m.jump_every_s),
            ("in_view_m", d.in_view_m),
            ("out_of_view_m", d.out_of_view_m),
            ("batch_every_s", d.batch_every_s),
            ("stretch_m", d.stretch_m),
            ("others_every_s", d.others_every_s),
            ("still_every_s", d.still_every_s),
        ];
        for (name, v) in positive {
            if !(v.is_finite() && v > 0.0) {
                return Err(format!("{name} must be a number above 0, not {v}"));
            }
        }
        let not_negative = [
            ("jitter_margin", m.jitter_margin),
            ("slack_m", m.slack_m),
            ("correction_gap_s", m.correction_gap_s),
            ("correction_resend_s", m.correction_resend_s),
            ("move_wait_s", self.homes.move_wait_s),
            ("shown_every_s", self.homes.shown_every_s),
        ];
        for (name, v) in not_negative {
            if !(v.is_finite() && v >= 0.0) {
                return Err(format!("{name} must be a number of 0 or more, not {v}"));
            }
        }
        if d.out_of_view_m < d.in_view_m {
            return Err(format!("out_of_view_m ({}) must be at least in_view_m ({})", d.out_of_view_m, d.in_view_m));
        }
        // Whoever somebody sees is in their stretch or in one beside it.
        if d.stretch_m < d.out_of_view_m {
            return Err(format!("stretch_m ({}) must be at least out_of_view_m ({})", d.stretch_m, d.out_of_view_m));
        }
        // Past a quarter second the game stops walking a person on (net/sync.rs MAX_EXTRAPOLATION_S),
        // and it is told of no longer time until the next row than this (SLOWEST_PACE_S).
        if d.batch_every_s > 0.25 || d.others_every_s > 4.0 {
            return Err(format!("batch_every_s ({}) must be at most 0.25 and others_every_s ({}) at most 4", d.batch_every_s, d.others_every_s));
        }
        if d.most_in_view == 0 {
            return Err("most_in_view must be 1 or more".into());
        }
        if d.meets_a_beat == 0 {
            return Err("meets_a_beat must be 1 or more".into());
        }
        // What a row can say (humanity_core::move_row): a place comes round every kilometre.
        let most = humanity_core::move_row::MOST_AWAY_M;
        if d.out_of_view_m > most {
            return Err(format!("out_of_view_m ({}) must be at most {most}: a player's place is sent in few bytes, which cannot say more", d.out_of_view_m));
        }
        // Near to far, each group larger and slower than the one before, the others last.
        let all = d.paces.iter().map(|p| (p.nearest, p.within_m, p.every_s)).chain([(usize::MAX, f32::INFINITY, d.others_every_s)]);
        let mut before = (0, 0.0, 0.0);
        for p in all {
            // (Written so that a NaN is refused too.)
            if !(p.0 >= before.0 && p.1 >= before.1 && p.2 >= before.2) {
                return Err(format!("the paces must go from near to far, each with as many, as far and as slow as the one before or more: {p:?} after {before:?}"));
            }
            before = p;
        }
        // At least one in reserve, or no declared jump could ever pass.
        if !(m.jump_burst.is_finite() && m.jump_burst >= 1.0) {
            return Err(format!("jump_burst must be a number of 1 or more, not {}", m.jump_burst));
        }
        Ok(())
    }
}

/// How a move that is not walking happened, as a game declares it in its position update
/// (`"moved"`), so the relay can tell a real fast move from one nobody could make. The relay
/// checks each against what it knows (move_check.rs): it never takes the game's word alone.
#[derive(Debug, Clone, PartialEq)]
pub enum MoveDecl {
    /// Through a transit link (a teleporter, crates/humanity-ship/src/transit.rs): stepped into structure `from`
    /// of zone `zone` at `from_at` and came out at structure `to`, `to_at` (ship metres, floor
    /// height). A link in a shared zone is checked against the relay's own ship file by its ids;
    /// one in the player's own home (zone "home", which the relay has no copy of) must have both
    /// ends on the player's own plot.
    Link { zone: String, from: String, to: String, from_at: Vec3, to_at: Vec3 },
    /// Driving a vehicle (its item id, data/vehicles/kits.ron): its own speed applies.
    Vehicle { vehicle: String },
    /// Shutting the build editor stood the player at their build spot, which is on their own
    /// plot (engine/home_plot.rs `editor_close_spot`).
    Editor,
    /// Found on a tram's track with no car under them (a connection lost aboard a car that has since gone
    /// on), the player was stood on a platform of that line (engine/trams.rs, `tram::Track::off_the_track`).
    OffTheTrack,
}

impl MoveDecl {
    /// The wire form, the value of a position update's `"moved"`.
    pub fn to_json(&self) -> serde_json::Value {
        match self {
            MoveDecl::Link { zone, from, to, from_at, to_at } => serde_json::json!({
                "by": "link",
                "zone": zone,
                "from": from,
                "to": to,
                "from_at": [from_at.x, from_at.y, from_at.z],
                "to_at": [to_at.x, to_at.y, to_at.z],
            }),
            MoveDecl::Vehicle { vehicle } => serde_json::json!({ "by": "vehicle", "vehicle": vehicle }),
            MoveDecl::Editor => serde_json::json!({ "by": "editor" }),
            MoveDecl::OffTheTrack => serde_json::json!({ "by": "off_the_track" }),
        }
    }

    /// Read a position update's `"moved"`. None for anything that is not one of the forms above
    /// (the move is then judged as walking).
    pub fn from_json(v: &serde_json::Value) -> Option<Self> {
        let s = |k: &str| v.get(k).and_then(|x| x.as_str()).map(str::to_string);
        let p = |k: &str| -> Option<Vec3> {
            let a = v.get(k)?.as_array()?;
            if a.len() != 3 {
                return None;
            }
            let p = Vec3::new(a[0].as_f64()? as f32, a[1].as_f64()? as f32, a[2].as_f64()? as f32);
            p.is_finite().then_some(p)
        };
        match v.get("by").and_then(|b| b.as_str())? {
            "link" => Some(MoveDecl::Link { zone: s("zone")?, from: s("from")?, to: s("to")?, from_at: p("from_at")?, to_at: p("to_at")? }),
            "vehicle" => Some(MoveDecl::Vehicle { vehicle: s("vehicle")? }),
            "editor" => Some(MoveDecl::Editor),
            "off_the_track" => Some(MoveDecl::OffTheTrack),
            _ => None,
        }
    }
}

/// Distance across the floor (x and z), metres. `round_m`: how far it is right round the ring's floor, whose
/// numbers start again half way round (humanity_core::round_the_ring); the distance is the shorter way then.
pub fn floor_distance(a: Vec3, b: Vec3, round_m: Option<f32>) -> f32 {
    let d = humanity_core::round_the_ring::apart(a, b, round_m);
    (crate::det_math::powi(d.x, 2) + crate::det_math::powi(d.z, 2)).sqrt()
}

// ── Reach by storey (ship homes increment 7) ──────────────────────────────────────────────────
//
// A home can have more than one storey now (docs/design/ship-homes-increment-7-plan.md), so "within
// 5 m" is no longer enough to say a person can reach something: a store on the floor above, 2.3 m
// over their head through a 0.25 m slab, is inside a 5 m sphere. What follows is the one rule both
// sides use for it (the relay's stores, fleet gives, interactions and entity details; the game's
// serving counter and Avatar > The fleet), so the game never offers what the relay refuses.

/// The reach of every interaction with the world, metres: 5, the walk-up card's own reach. A
/// store, a serving counter and anything the relay lets a player interact with are in reach within
/// this, in a straight line, AND on the person's storey (`in_reach`). One number for the relay and
/// the game since increment 7 (each kept its own copy before).
pub const INTERACT_REACH_M: f32 = 5.0;

/// One STOREY aboard, floor to floor, metres: 3.0 (docs/design/ship-homes-increment-7-plan.md,
/// decision 2: a 3.0 m storey under a 0.25 m slab leaves 2.75 m of room). The relay holds no copy
/// of anyone's home, so it has no list of a home's storeys; the reach bands below take this.
/// (Shutting the build editor no longer does: a home's storeys need not be 3.0 m, see
/// `STANDING_ROOM_M`.)
pub const STOREY_M: f32 = 3.0;

/// The least room a person needs over a floor to stand on it, metres: 2.0, the height a person
/// stands up in (the same 2.0 m the B editor leaves over a floor it draws above,
/// `home_structure::ROOM_DIVIDER_MIN_M`, and the headroom England asks over a stair). Shutting the
/// build editor stands a person only where a floor has this much over it (engine/home_plot.rs
/// `editor_pick_at`, ship/standing.rs), so the highest floor a home in a plot of height h can stand
/// anyone on is h less this, and that is the bound the relay holds an editor close to
/// (src/relay/handlers/move_check.rs `on_a_floor_of`): a home's slabs may sit at any height the
/// editor allows (0.5 m to its height less 0.5 m), not only every 3.0 m.
pub const STANDING_ROOM_M: f32 = crate::home_structure::ROOM_DIVIDER_MIN_M;

/// How far below the floor a person stands on a thing still counts as on their storey, metres:
/// half a metre (what a step off a low stage or a crouch puts between them).
pub const STOREY_BAND_BELOW_M: f32 = 0.5;

/// How far above the floor a person stands on a thing still counts as on their storey, metres:
/// 2.5, half a metre short of the next floor (`STOREY_M`), so nothing standing on the storey above
/// is ever on theirs.
pub const STOREY_BAND_ABOVE_M: f32 = STOREY_M - STOREY_BAND_BELOW_M;

/// Where a person's feet are, from where their eyes are (metres, y). Every position a game sends
/// and the relay holds for a player is the eye, the camera: the floor plus
/// `ecs::components::EYE_HEIGHT_M` (1.7 m).
pub fn feet_y(eye_y: f32) -> f32 {
    eye_y - humanity_core::ecs::components::EYE_HEIGHT_M as f32
}

/// THE STOREY RULE: true when a thing whose point is at height `thing_y` stands on the storey of a
/// person whose eyes are at `eye_y`. The point may be anywhere from the thing's own floor up to 2.5
/// m over it (the relay stands every figure and store a metre up, `ship_world::STANDING_Y_M`; a
/// player's point is their eye, 1.7 m up), so it is measured from the person's FEET: from half a
/// metre under them (`STOREY_BAND_BELOW_M`) to 2.5 m over them (`STOREY_BAND_ABOVE_M`). The game's
/// walk-up does not use this band where a home says which storey is which: it reads the machine's
/// FOOT on the home's own storeys (`ship::sight::walk_up_target`), and asks this band, at the foot,
/// only of a point in no zone. On the person's own storey such a point rises 0 to 2.5
/// m; on the storey above (3.0 m up) at least 3.0; on the one below at most 2.5 - 3.0 = -0.5, and
/// never more than that. Comparing the two points directly does NOT work: a store on the floor
/// above stands 4.0 m up, only 2.3 m over a 1.7 m eye.
pub fn on_my_storey(eye_y: f32, thing_y: f32) -> bool {
    let rise = thing_y - feet_y(eye_y);
    (-STOREY_BAND_BELOW_M..=STOREY_BAND_ABOVE_M).contains(&rise)
}

/// True when a person whose eyes are at `eye` can reach the thing at `thing` (both ship metres):
/// within `reach_m` in a straight line AND on their storey (`on_my_storey`). The one reach rule of
/// the relay and the game (see above).
pub fn in_reach(eye: Vec3, thing: Vec3, reach_m: f32) -> bool {
    eye.distance(thing) <= reach_m && on_my_storey(eye.y, thing.y)
}

/// THE STOREY OF A PLACE: true when someone whose feet are at `feet_y` stands in the place whose
/// floor is at `floor_y` and which is `height` tall (a labelled volume of the ship, the doorstep of
/// a front door): from half a metre under its floor to half a metre under its top, or under the
/// top of one storey (`STOREY_M`) when it is lower than that. So a person on the floor above a 3 m
/// place (feet 3.0 m up) is not in it, nor one on the floor below, and a place two storeys tall
/// holds both. The quests' places use it (crates/humanity-systems/src/quests).
pub fn stands_in_storey_of(feet_y: f32, floor_y: f32, height: f32) -> bool {
    let rise = feet_y - floor_y;
    rise >= -STOREY_BAND_BELOW_M && rise <= height.max(STOREY_M) - STOREY_BAND_BELOW_M
}

#[cfg(any(test, feature = "test-support"))]
pub mod fixtures {
    //! The shipped shared-world rules, which the GUI's tests read too: apart from the tests so that
    //! the crate split can put them behind its `test-support` feature (rung 2).
    use super::*;

    pub fn shipped() -> SharedWorldRules {
        SharedWorldRules::parse(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/shared_world.ron"))).expect("the shipped rules parse")
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::*;
    use super::*;

    /// The rules are read from DISK first: a data folder whose file says something else is what
    /// loads (an admin's edit takes effect without a rebuild), and a data folder without the file,
    /// or with one that does not parse, gets the copy built into the exe. Seen red 2026-10-04 with
    /// `load` always taking the built-in copy: "the disk copy is read first: 250".
    #[test]
    fn the_rules_are_read_from_disk_first() {
        let r = shipped();
        assert!(r.delivery.out_of_view_m > r.delivery.in_view_m);
        let dir = humanity_core::test_temp::dir("moves_rules");
        std::fs::create_dir_all(dir.join("ship")).expect("a temp data folder");
        let edited = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/shared_world.ron")).replace("in_view_m: 250.0", "in_view_m: 123.0");
        std::fs::write(dir.join("ship").join("shared_world.ron"), edited).expect("write it");
        let got = SharedWorldRules::load(&dir).delivery.in_view_m;
        assert_eq!(got, 123.0, "the disk copy is read first: {got}");
        std::fs::write(dir.join("ship").join("shared_world.ron"), "( moving: nonsense )").expect("write it");
        assert_eq!(SharedWorldRules::load(&dir), r, "a file that does not parse: the built-in copy");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(SharedWorldRules::load(&dir), r, "no file: the built-in copy");
    }

    /// Nonsense is refused, never half-used: a negative speed, NaN, and radii the wrong way
    /// round. Seen red 2026-10-04 with `validate` returning Ok(()) at once: "a NaN speed loaded".
    #[test]
    fn rules_that_mean_nothing_are_refused() {
        let text = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/shared_world.ron"));
        assert!(SharedWorldRules::parse(&text.replace("on_foot_mps: 25.0", "on_foot_mps: NaN")).is_err(), "a NaN speed loaded");
        assert!(SharedWorldRules::parse(&text.replace("on_foot_mps: 25.0", "on_foot_mps: -1.0")).is_err());
        assert!(SharedWorldRules::parse(&text.replace("slack_m: 1.0", "slack_m: inf")).is_err());
        assert!(SharedWorldRules::parse(&text.replace("out_of_view_m: 300.0", "out_of_view_m: 100.0")).is_err());
        assert!(SharedWorldRules::parse(&text.replace("stretch_m: 300.0", "stretch_m: 299.0")).is_err(), "somebody in view two stretches off");
        // What a row of movement cannot say, and paces that are not from near to far.
        assert!(SharedWorldRules::parse(&text.replace("out_of_view_m: 300.0", "out_of_view_m: 900.0")).is_err(), "farther than a row can say");
        assert!(SharedWorldRules::parse(&text.replace("nearest: 24, within_m: 80.0", "nearest: 24, within_m: 8.0")).is_err());
        assert!(SharedWorldRules::parse(&text.replace("every_s: 0.133", "every_s: 0.7")).is_err(), "slower than the others");
        assert!(SharedWorldRules::parse(&text.replace("others_every_s: 2.4", "others_every_s: 4.1")).is_err(), "longer than an app believes");
        assert!(SharedWorldRules::parse(&text.replace("others_every_s: 2.4", "others_every_s: 1.1")).is_err(), "quicker than those nearer");
    }

    /// The declarations survive the wire both ways, and anything else reads as walking. Seen red
    /// 2026-10-04 with "editor" not read: "assertion `left == right` failed (left: None, right:
    /// Some(Editor))".
    #[test]
    fn a_declared_move_survives_the_wire() {
        let all = [
            MoveDecl::Link {
                zone: "home".into(),
                from: "teleporter-west".into(),
                to: "teleporter-east".into(),
                from_at: Vec3::new(22.5, 0.0, 119.0),
                to_at: Vec3::new(31.0, 0.0, 179.0),
            },
            MoveDecl::Vehicle { vehicle: "rover_0".into() },
            MoveDecl::Editor,
        ];
        for d in all {
            assert_eq!(MoveDecl::from_json(&d.to_json()).as_ref(), Some(&d));
        }
        assert_eq!(MoveDecl::from_json(&serde_json::json!({"by": "warp"})), None);
        assert_eq!(MoveDecl::from_json(&serde_json::json!({"by": "link", "zone": "home"})), None, "a link without its ends");
        assert_eq!(MoveDecl::from_json(&serde_json::json!(null)), None);
    }

    /// REACH STOPS AT THE STOREY (ship homes increment 7): a store the relay stands a metre over
    /// its floor and a serving counter's label (0.9 m counter, 0.4 m over it) are in reach from
    /// the person's own floor, 1.7 m eyes beside them; the same things one storey up (3.0 m), right
    /// over the person's head and well inside 5 m, are not, nor the ones one storey down for a
    /// person upstairs; and a jump or a crouch beside a counter keeps it in reach. A place's storey
    /// (`stands_in_storey_of`) holds a person on its floor and not one on the floor above or below
    /// it; a place two storeys tall holds both.
    ///
    /// Seen red 2026-10-20 with `on_my_storey` answering true (the 5 m sphere alone, today's rule):
    /// "a store one storey up, 2.3 m over the eye, was in reach".
    #[test]
    fn reach_stops_at_the_storey() {
        let eye = Vec3::new(10.0, 1.7, 10.0);
        let store = Vec3::new(10.5, 1.0, 10.0);
        let label = Vec3::new(11.0, 1.3, 10.0);
        assert!(in_reach(eye, store, INTERACT_REACH_M), "a store on your floor");
        assert!(in_reach(eye, label, INTERACT_REACH_M), "a counter on your floor");
        let up = Vec3::new(0.0, STOREY_M, 0.0);
        assert!(!in_reach(eye, store + up, INTERACT_REACH_M), "a store one storey up, {:.1} m over the eye, was in reach", store.y + STOREY_M - eye.y);
        assert!(!in_reach(eye, label + up, INTERACT_REACH_M), "a counter one storey up was in reach");
        assert!(!in_reach(eye + up, store, INTERACT_REACH_M), "a store one storey down was in reach from upstairs");
        assert!(in_reach(eye + up, store + up, INTERACT_REACH_M), "upstairs, a store on that floor");
        assert!(in_reach(eye + Vec3::new(0.0, 1.2, 0.0), store, INTERACT_REACH_M), "jumping beside it");
        assert!(in_reach(Vec3::new(10.0, 1.0, 10.0), store, INTERACT_REACH_M), "crouching beside it");
        assert!(!in_reach(eye, Vec3::new(16.0, 1.0, 10.0), INTERACT_REACH_M), "6 m away on your floor");
        // A place's storey, from the feet.
        assert!(stands_in_storey_of(0.0, 0.0, 3.0), "on a 3 m place's floor");
        assert!(stands_in_storey_of(1.2, 0.0, 3.0), "jumping in it");
        assert!(!stands_in_storey_of(3.0, 0.0, 3.0), "on the floor above it");
        assert!(!stands_in_storey_of(-3.0, 0.0, 3.0), "on the floor below it");
        assert!(stands_in_storey_of(3.0, 0.0, 6.0), "a mezzanine inside a 6 m place");
        assert!(stands_in_storey_of(0.0, 0.0, 2.2), "a place lower than a storey still holds its floor");
    }

}
