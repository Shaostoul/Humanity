//! THE CREW WHO STAND WATCH AT A DOOR (alien invasions rung 7b, 2026-12-23; docs/design/alien-invasions.md, section 10).
//! So many of the crew stand behind a way in, day and night: how many, where, and what they can do is data (`watch` of a way in,
//! data/attacks/ways_in.ron). When the alarm has gone they set the braces there is still time for, and whoever gets in has
//! them to deal with, whether a person comes or not. So an attack far from you is no longer lost before it begins.
//!
//! WHAT ALWAYS HOLDS
//!   - They are a number until somebody is near enough to see them, or there is an attack at their door. Then they are bodies in
//!     the world, with the same behaviour and blows as everybody else (`ai`).
//!   - They keep the room behind their door and do not go out after anybody. While one of them stands in it, it is not lost.
//!   - Each is one of the crew, by name. One who can fight no more walks out to where the hurt sit (`attack_jobs`) and nobody goes for
//!     them any more. They are back at the door once they are well. Where every
//!     seat is taken they are seen to elsewhere, for as long as `back_h` says. None is hurt for good.
//!   - A drill is for whoever plays it: the watch stand where they are, and nobody goes for them.
//!   - On a server it is the server that says where they are and who still stands. A game there puts them at their posts by itself
//!     while nothing is on, so nothing is sent for them then.

use glam::{Quat, Vec2, Vec3};
use humanity_core::ecs::components::{AIBehavior, Dead, Faction, Health, Name, Transform, Velocity};
use humanity_core::hot_reload::data_store::DataStore;
use serde::{Deserialize, Serialize};

use crate::ai::{self, Errand, Fights, Leaves, Strikes, SHIP_SIDE};
use crate::attack_jobs::{self, Hurts};
use crate::attacks::{points, Attack, AttackGround, Attacker, Attacks, Runs, Stage, Way, Ways, ME};
use crate::combat::damage::DamageEvent;
use crate::sim_seed;

/// How near somebody has to be for them to be there to be seen, metres.
const SEEN_M: f32 = 60.0;
/// How near their post is on it, metres; and how far from it they go where no section says how far the room goes, never past the door.
const ON_POST_M: f32 = 0.4;
const KEEPS_TO_M: f32 = 8.0;
/// Whoever is hurt walks out at this share of their speed, is there this near the seat, metres, and is helped there when it takes
/// them longer than this, seconds.
const HURT_SHARE: f32 = 0.6;
const AT_SEAT_M: f32 = 1.0;
const GOES_S: f32 = 40.0;
/// How fast they gather speed (m/s a second) and turn round (radians a second): as a person on their feet does.
const GATHERS: f32 = 8.0;
const TURNS: f32 = 6.0;

/// The watch at a way in; the file says what each line is.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Watch {
    pub posts: Vec<(f32, f32)>,
    pub health: f32,
    pub speed_mps: f32,
    pub blow: f32,
    pub every_s: f32,
    pub notice_m: f32,
    pub braces: u32,
    pub back_h: f64,
}

impl Watch {
    /// What is wrong with it, if anything is: a number that is not one, or nobody on it.
    pub(crate) fn wrong(&self) -> bool {
        let real = |v: f32| v.is_finite() && v > 0.0;
        self.posts.is_empty() || ![self.health, self.speed_mps, self.blow, self.every_s, self.notice_m].into_iter().all(real) || !(self.back_h.is_finite() && self.back_h > 0.0)
    }
}

/// Where one of them is who is not at the door.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Away {
    #[default]
    No,
    /// Hurt, and on their way out, for so many seconds more at most.
    Going(f32),
    /// Among the hurt, until they are well.
    Hurt,
    /// Seen to elsewhere, for so many seconds played.
    For(f64),
}

/// One of the watch. There is one for each post of the data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Guard {
    pub way: String,
    pub post: usize,
    /// Who of the crew it is.
    pub name: String,
    pub health: f32,
    #[serde(default)]
    pub away: Away,
    /// Their body, while it is in the world.
    #[serde(skip)]
    pub entity: Option<hecs::Entity>,
}

impl Guard {
    pub fn stands(&self) -> bool {
        self.away == Away::No
    }
}

/// The marker on the body of one of them. Their name is theirs as one of the crew, and what they look like goes by it.
/// `goes`: they are hurt, and on their way out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OnWatch {
    pub goes: bool,
}

/// How many of `way`'s watch stand there, and of how many.
pub fn standing(all: &[Guard], way: &str) -> (u32, u32) {
    let of_it = || all.iter().filter(|g| g.way == way);
    (of_it().filter(|g| g.stands()).count() as u32, of_it().count() as u32)
}

/// What they are worth in a fight, by the measure an attack is sized by (`attacks::points`).
pub(crate) fn worth(all: &[Guard], way: &Way) -> f32 {
    way.watch.as_ref().map_or(0.0, |w| standing(all, &way.id).0 as f32 * points(w.health, w.blow / w.every_s))
}

/// How many braces those who stand there have set by the time the attackers come out.
pub(crate) fn braces(all: &[Guard], way: &Way) -> u32 {
    way.watch.as_ref().map_or(0, |w| w.braces.min(standing(all, &way.id).0))
}

/// Where the feet of those are who are in the world.
pub(crate) fn feet(all: &[Guard], world: &hecs::World) -> Vec<Vec3> {
    all.iter().filter_map(|g| Some(world.get::<&Transform>(g.entity?).ok()?.position)).collect()
}

/// Where those are who are hurt and on their way out: doors open for them.
pub fn hurt_on_their_way(world: &hecs::World) -> Vec<Vec3> {
    world.query::<(&Transform, &OnWatch)>().iter().filter(|(_, on)| on.goes).map(|(t, _)| t.position).collect()
}

/// Where each of them is that is in the world, by their name.
pub fn seen(world: &hecs::World) -> std::collections::BTreeMap<String, Vec3> {
    world.query::<(&Transform, &Name, &OnWatch)>().iter().map(|(t, n, _)| (n.0.clone(), t.position)).collect()
}

/// `event` lands on one of the attackers: was it a person's blow, or one of the watch's? In your own world that is whose they are
/// when it comes to thanks.
pub(crate) fn struck(world: &hecs::World, data: &DataStore, e: hecs::Entity, event: &DamageEvent) {
    if world.get::<&Attacker>(e).is_err() {
        return;
    }
    let by_the_watch = event.by.and_then(hecs::Entity::from_bits).is_some_and(|by| world.get::<&OnWatch>(by).is_ok());
    let by_me = event.source_is_player && event.by.is_none();
    if by_the_watch || by_me {
        crate::attacks::with(data, |a| {
            let body = a.now.as_mut().and_then(|n| n.bodies.iter_mut().find(|b| b.entity == Some(e)));
            if let Some(b) = body {
                b.crew |= by_the_watch;
                if by_me {
                    b.struck_by(ME);
                }
            }
        });
    }
}

/// `dt` seconds more of every watch, before the attack's own step. `roll` draws a number below the one it is given.
pub(crate) fn step(a: &mut Attacks, ways: &Ways, ground: &AttackGround, world: &mut hecs::World, data: &DataStore, dt: f32, mut roll: impl FnMut(usize) -> usize) {
    let told = ground.runs == Runs::Told;
    let mut all = std::mem::take(&mut a.watch);
    if !told {
        keep_to_the_data(&mut all, ways, data.get::<Vec<String>>(attack_jobs::CREW_KEY).map_or(&[][..], |c| c));
    }
    for g in &mut all {
        let Some((way, w)) = ways.get(&g.way).and_then(|way| Some((way, way.watch.as_ref()?))) else { continue };
        let (Some(post), Some(door)) = (w.posts.get(g.post).and_then(|p| ground.at(way, *p)), ground.at(way, way.door)) else {
            g.entity = None;
            continue;
        };
        g.entity = g.entity.filter(|e| world.contains(*e));
        let seat = way.seats.first().and_then(|s| ground.at(way, *s)).unwrap_or(post);
        let here = a.now.as_ref().filter(|n| n.way == g.way && !n.nobody());
        let real = here.is_some_and(|n| !n.drill);
        let stage = here.map(|n| n.stage);
        let hurts = here.and_then(|n| n.kind.as_ref()).map(|k| k.hurts.clone()).unwrap_or_default();
        let at = g.entity.and_then(|e| Some(world.get::<&Transform>(e).ok()?.position));
        if !told {
            match &mut g.away {
                Away::No => {
                    let left = g.entity.map(|e| if world.get::<&Dead>(e).is_ok() { 0.0 } else { world.get::<&Health>(e).map_or(0.0, |h| h.current) });
                    if left.is_some_and(|l| l <= 0.0) {
                        log::info!("Attack: one of the watch at {} is out of the fight", g.way);
                        (g.away, g.health) = (Away::Going(GOES_S), 0.0);
                    } else if real {
                        g.health = left.unwrap_or(g.health);
                    } else if g.health < w.health {
                        // It is over: whoever is still on their feet is seen to.
                        g.health = w.health;
                        if let Some(e) = g.entity {
                            let _ = world.insert_one(e, Health { current: w.health, max: w.health });
                        }
                    }
                }
                Away::Going(left_s) => {
                    *left_s -= dt;
                    // With no body yet, as after a game is opened again, they get one below and walk.
                    if *left_s <= 0.0 || at.is_some_and(|at| at.distance(seat) < AT_SEAT_M) {
                        let seated = attack_jobs::hurt_some(a, way, Hurts::One(&g.name), &hurts, false, data, &mut roll);
                        g.away = if seated { Away::Hurt } else { Away::For(w.back_h * 3600.0) };
                    }
                }
                Away::Hurt if !a.hurt.iter().any(|h| h.name == g.name) => (g.away, g.health) = (Away::No, w.health),
                Away::Hurt => {}
                Away::For(left_s) => {
                    *left_s -= f64::from(dt);
                    if *left_s <= 0.0 {
                        (g.away, g.health) = (Away::No, w.health);
                    }
                }
            }
        }
        let goes = matches!(g.away, Away::Going(_));
        let near = || ground.people.iter().any(|(_, feet)| feet.distance(post) < SEEN_M);
        // A server's own, while nothing is on, are put there by each game that is near enough.
        let wanted = goes || g.stands() && !a.is_lost(&g.way) && (stage.is_some() || ground.runs != Runs::ForAll && near());
        match g.entity {
            Some(e) if !wanted => {
                let _ = world.despawn(e);
                g.entity = None;
            }
            None if wanted => g.entity = Some(enter(world, w, g, post, door)),
            _ => {}
        }
        let Some(e) = g.entity else { continue };
        // By the server's word of where they are, while there is one (engine/attackers.rs).
        let moved = told && real && stage.is_some_and(|s| s != Stage::Warning);
        let on_post = world.get::<&Transform>(e).is_ok_and(|t| {
            let (off, to) = (t.position - post, door - t.position);
            let faces = (t.rotation * Vec3::Z).dot(Vec3::new(to.x, 0.0, to.z).normalize_or_zero());
            Vec2::new(off.x, off.z).length() <= ON_POST_M && faces > 0.98
        });
        if goes {
            let _ = world.remove_one::<Dead>(e);
            let _ = world.insert(e, (OnWatch { goes }, Health { current: 1.0, max: w.health }));
            if let Ok(mut f) = world.get::<&mut Fights>(e) {
                f.speed_mps = w.speed_mps * HURT_SHARE;
            }
        }
        if moved || !goes && (!real || told) && on_post {
            let _ = world.remove_one::<AIBehavior>(e);
            let _ = world.remove_one::<Errand>(e);
            let _ = world.remove_one::<Faction>(e);
            if let Ok(mut v) = world.get::<&mut Velocity>(e) {
                v.linear = Vec3::ZERO;
            }
            continue;
        }
        let notice_m = if real && !goes && !told && stage != Some(Stage::Warning) { w.notice_m } else { 0.0 };
        let within = way.section.as_ref().and_then(|s| Some(s.kept_to(*ground.places.get(&way.zone)?))).unwrap_or_else(|| {
            let (p, d) = (Vec2::new(post.x, post.z), Vec2::new(door.x, door.z));
            let (mut lo, mut hi) = (p - KEEPS_TO_M, p + KEEPS_TO_M);
            let i = usize::from((d - p).y.abs() > (d - p).x.abs());
            if d[i] < p[i] {
                lo[i] = lo[i].max(d[i]);
            } else {
                hi[i] = hi[i].min(d[i]);
            }
            (lo, hi)
        });
        let (to, facing, near_m) = if goes { (seat, seat, AT_SEAT_M * 0.8) } else { (post, door, ON_POST_M) };
        let errand = Errand { to, facing, near_m, notice_m, past_walls: false, deafened: false, leaves: false, within: Some(within) };
        let _ = world.insert_one(e, errand);
        // Nobody goes for them in a drill, or once they are hurt.
        if real && !goes {
            let _ = world.insert_one(e, Faction { id: SHIP_SIDE.to_string() });
        } else {
            let _ = world.remove_one::<Faction>(e);
        }
        if world.get::<&AIBehavior>(e).is_err() {
            let _ = world.insert_one(e, AIBehavior { behavior_type: "aggressive".to_string(), state: "idle".to_string(), target: None });
        }
    }
    a.watch = all;
}

/// One for each post there is, and none for one there is no more. Who of the crew stands at it goes by the post, so they are the
/// same in every world.
fn keep_to_the_data(all: &mut Vec<Guard>, ways: &Ways, crew: &[String]) {
    all.retain(|g| ways.get(&g.way).and_then(|w| w.watch.as_ref()).is_some_and(|w| g.post < w.posts.len()));
    for way in &ways.ways {
        let Some(w) = &way.watch else { continue };
        for post in 0..w.posts.len() {
            if !all.iter().any(|g| g.way == way.id && g.post == post) {
                let n = way.id.bytes().fold(sim_seed::mix(post as u64 + 1), |n, b| sim_seed::mix(n ^ u64::from(b)));
                let from = (n % crew.len().max(1) as u64) as usize;
                let mut names = crew.iter().cycle().skip(from).take(crew.len());
                let name = names.find(|n| !all.iter().any(|g| g.name == **n)).cloned().unwrap_or_default();
                all.push(Guard { way: way.id.clone(), post, name, health: w.health, away: Away::No, entity: None });
            }
        }
    }
}

/// One of them comes into the world, at their post and facing their door.
fn enter(world: &mut hecs::World, w: &Watch, g: &Guard, post: Vec3, door: Vec3) -> hecs::Entity {
    let to = door - post;
    let turned = Quat::from_rotation_y(crate::det_math::atan2(to.x, to.z));
    let strikes = Strikes { blow: w.blow, door: 0.0, every_s: w.every_s, leaves: Leaves::Nothing };
    world.spawn((
        OnWatch::default(),
        Transform { position: post, rotation: turned, ..Default::default() },
        Velocity::default(),
        Health { current: g.health, max: w.health },
        Name(g.name.clone()),
        Fights { speed_mps: w.speed_mps, gathers: GATHERS, turns: TURNS, strikes, sense: ai::Sense::default() },
    ))
}

/// Take away every body of a watch that is none of these any more.
pub(crate) fn take_away_strays(world: &mut hecs::World, all: &[Guard]) {
    let strays: Vec<hecs::Entity> = world.query::<(hecs::Entity, &OnWatch)>().iter().map(|(e, _)| e).filter(|e| !all.iter().any(|g| g.entity == Some(*e))).collect();
    for e in strays {
        let _ = world.despawn(e);
    }
}

/// Is `now` one they would have to deal with?
pub(crate) fn minds(all: &[Guard], now: &Attack) -> bool {
    !now.drill && standing(all, &now.way).0 > 0
}
