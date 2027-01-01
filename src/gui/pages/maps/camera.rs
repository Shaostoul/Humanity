//! The Maps page's camera (Maps increment 1, docs/design/maps-zoom-to-anything.md
//! section 5.1): an ANCHOR (you, a body, or a fixed point) and the camera's
//! offset from it, a zoom from 10 m to 1e14 m, and the frame its yaw and pitch
//! are measured in.
//!
//! Why an anchor and an f64 offset: the map goes from a 10 m view of your hull
//! to a 1e14 m view of the whole Sun's family in one zoom. A camera that kept
//! one absolute position would need sub-metre precision at a hundred AU, which
//! no float has once it is narrowed for drawing. So every position here is
//! f64, in metres, and the projection subtracts the eye from a point BEFORE it
//! does anything else (the dynamic reference frame of Axelsson et al., 2017):
//! the ship 10 m away projects to the same pixel whether it is 42,000 km or
//! 1 AU from the origin (`camera_tests.rs`, the f64-stability test).
//!
//! The frame is the ENGINE's world frame: metres, Earth's centre at the
//! origin, Y up, the ecliptic in XZ, which is how `humanity_core::cosmos` and the
//! frame loop place every body. The ship's pose, the Sun and Earth's spin come
//! from the engine through `MapSelf` (`engine/map_feed.rs`) and are never
//! recomputed here ("Two truths", section 8 of the design).
//!
//! Which way is up (decision 3, accepted 2026-10-20): at ship scale the
//! camera turns with the ship's own frame, so Earth stays below the ship the
//! way the residents see it from the deck; by near space it has blended to
//! the fixed stars (`ship_frame_weight`).
//!
//! The ship's own frame is the HULL's (2027-01-01), which hangs still round its
//! turning rings. In the rooms of your home, and on a level shown cut open, it
//! is the home's, whose floors then lie still (`axes`).
//!
//! Follow (decision 2): anchored on you, the camera keeps its offset from you
//! however the ship moves. Rotating keeps follow; panning or picking another
//! body ends it; "Back to me" (and the Home key) flies back and follows again.
//! Letting go keeps the view exactly where it was: the anchor becomes a fixed
//! point and the frame is held at the orientation it had (`MapFrame::Held`).
//!
//! Flights from one view to another: `flight.rs`.

use glam::{DQuat, DVec3};

use humanity_core::cosmos::M_PER_AU;
use crate::gui::state_types::MapSelf;

use super::flight::FlyTo;

/// The closest the camera comes to its anchor, metres.
pub const MIN_DISTANCE_M: f64 = 10.0;
/// The farthest, metres (about 670 AU: the whole Sun's family and its belts).
pub const MAX_DISTANCE_M: f64 = 1.0e14;
/// The map's vertical field of view, radians (the 60 degrees it has always had).
pub const FOV_Y_RAD: f64 = std::f64::consts::FRAC_PI_3;
/// How far up or down the camera may look, radians: just inside straight down
/// or up, where yaw stops meaning anything.
pub const PITCH_LIMIT_RAD: f64 = 89.0 * std::f64::consts::PI / 180.0;
/// Up to this distance the camera turns with the ship's own frame entirely.
pub const SHIP_FRAME_FULL_M: f64 = 60_000.0;
/// From this distance on the camera holds the fixed stars entirely.
pub const STARS_FRAME_FULL_M: f64 = 2_000_000.0;
/// The "Ship" band of the design's table (10 m to ~60 km). The ship is drawn
/// from its real meshes at least that far off, a wide one farther
/// (`MapSelf::drawn_within_m`); beyond, it is an icon on its orbit line.
pub const WORLD_LAYER_MAX_M: f64 = 60_000.0;
/// The opening view: this many ship lengths from the ship's centre, or this many times as far as its leaves stand out from
/// there, whichever is more.
pub const OPEN_SHIP_LENGTHS: f64 = 1.5;
const OPEN_LEAF_LENGTHS: f64 = 2.1;
/// The opening view's yaw from the Sun's side, and its pitch in the ship's frame: looking down past the hull at
/// Earth (a pitch below about -60 degrees keeps Earth's disc, straight below the ship, inside the 60 degree view).
pub const OPEN_YAW_RAD: f64 = 20.0 * std::f64::consts::PI / 180.0;
pub const OPEN_PITCH_RAD: f64 = -68.0 * std::f64::consts::PI / 180.0;
/// Nearer than this to you, or to a place aboard, the view turns with the ring you are on; from farther the ring turns in it.
pub const INSIDE_MAX_M: f64 = 1_000.0;
/// How long the view takes to go over from the one to the other, seconds.
const TURN_OVER_S: f64 = 1.0;
/// The far edge of near space (the design's table, section 4): Earth and the
/// Moon as globes, the ship an icon on its orbit. Beyond it the solar system.
pub const NEAR_SPACE_MAX_M: f64 = 2.0e9;
/// The overview the page opens on when nothing says where you are.
pub const OVERVIEW_DISTANCE_M: f64 = 60.0 * M_PER_AU;
/// The Diagram's overview: its whole family, Neptune at about 3 AU.
pub const DIAGRAM_OVERVIEW_M: f64 = 9.0 * M_PER_AU;
pub const OVERVIEW_PITCH_RAD: f64 = -70.0 * std::f64::consts::PI / 180.0;
/// What the camera is anchored to.
#[derive(Debug, Clone, PartialEq)]
pub enum MapAnchor {
    /// You: your ship while you are aboard it (its centre), else wherever you are.
    Me,
    /// You yourself, where you stand aboard (your eye), followed as you walk: the level view's
    /// anchor (Maps increment 3), turning with the ship like `Me`.
    You,
    /// A point aboard your ship, in its own frame (metres), turning with it: what Find flies to
    /// (Maps increment 4, gui/pages/maps/search.rs).
    Aboard(DVec3),
    /// A point by your ship, metres from its middle along the hull's own axes: what a pan near it leaves the camera on, so that
    /// the ship, at three kilometers a second, is still there.
    Beside(DVec3),
    /// A body of the Sun's family, by its `sol.json` id.
    Body(String),
    /// A fixed point: `offset_m` from a body's centre, in world axes. What a
    /// pan, a stop-following or a grabbed flight leaves the camera on.
    Point { body: String, offset_m: DVec3 },
}

/// How the camera's yaw and pitch are measured, in the axes of its anchor (`axes`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MapFrame {
    /// In those axes as they are.
    Auto,
    /// Turned so far in them: what the view had when it was let go, so letting
    /// go never turns it.
    Held(DQuat),
}

/// The Maps page's camera.
#[derive(Debug, Clone, PartialEq)]
pub struct MapCamera {
    pub anchor: MapAnchor,
    /// ln(distance from the anchor, metres): zoom is multiplicative, so the
    /// distance is kept as its logarithm.
    pub log_distance: f64,
    /// Look direction in the camera's frame: yaw about the frame's up (0
    /// looks along -Z, positive turns toward +X) and pitch above (+) or
    /// below (-) the frame's horizontal. The game camera's own convention.
    pub yaw: f64,
    pub pitch: f64,
    pub frame: MapFrame,
    pub fly: Option<FlyTo>,
    /// How far the view has gone over from the hull's axes (0) to your home's (1); `tick` takes it there.
    pub inside: f64,
    /// A level of the ship is shown cut open: its floors lie still from any distance.
    pub level_shown: bool,
}

impl Default for MapCamera {
    /// The whole Sun's family from above, the view the page opens on when
    /// nothing says where you are.
    fn default() -> Self {
        Self {
            anchor: MapAnchor::Body("sun".to_string()),
            log_distance: OVERVIEW_DISTANCE_M.ln(),
            yaw: 0.0,
            pitch: OVERVIEW_PITCH_RAD,
            frame: MapFrame::Auto,
            fly: None,
            inside: 0.0,
            level_shown: false,
        }
    }
}

/// How far from its centre the page opens on the ship, metres: with all of it in the picture.
pub fn opens_at_m(me: &MapSelf) -> f64 {
    (me.ship_length_m() * OPEN_SHIP_LENGTHS).max(me.hull.map_or(0.0, |h| h.out_m) * OPEN_LEAF_LENGTHS)
}

/// The opening view aboard, yaw and pitch in the hull's axes: a little to one side of where the Sun stands, looking
/// down past the hull at Earth while the Sun is over the ship. By the ship's night the hull and Earth are both black from
/// above, so the camera comes down as far as the Sun is below, and the lit side is what you see (2027-01-01).
fn opening_view(me: &MapSelf) -> (f64, f64) {
    let sun = (me.hull_rot().inverse() * (me.sun_pos_m - me.ship_centre_m())).normalize_or_zero();
    let round = if sun.x.hypot(sun.z) > 1e-6 { (-sun.x).atan2(sun.z) } else { 0.0 };
    (round + OPEN_YAW_RAD, OPEN_PITCH_RAD - sun.y.clamp(-1.0, 0.0).asin())
}

/// Where everything is for one draw now lives in `scene.rs`.
pub use super::scene::MapScene;

/// How much of the ship's own frame the camera turns with at `distance`
/// metres: 1 up to `SHIP_FRAME_FULL_M`, 0 from `STARS_FRAME_FULL_M`, a
/// smoothstep in log distance between, so zooming out turns the view to the
/// stars gradually instead of with a jump.
pub fn ship_frame_weight(distance: f64) -> f64 {
    let (a, b) = (SHIP_FRAME_FULL_M.ln(), STARS_FRAME_FULL_M.ln());
    let t = ((b - distance.max(1.0).ln()) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The axes a view is turned in on `anchor` from `distance`, in the world. Round your ship they are the hull's, which hangs
/// still with Earth below it while its rings turn; with `inside` 1, in the rooms of your home, they are the home's, which turn
/// with its ring; far out (`ship_frame_weight`), and on anything else, the stars'.
pub(super) fn axes(anchor: &MapAnchor, distance: f64, inside: f64, scene: &MapScene) -> DQuat {
    let Some(me) = scene.me.filter(|m| m.aboard) else { return DQuat::IDENTITY };
    let ship = match anchor {
        MapAnchor::Me | MapAnchor::Beside(_) => me.hull_rot(),
        MapAnchor::You | MapAnchor::Aboard(_) => me.hull_rot().slerp(me.ship_rot, inside * inside * (3.0 - 2.0 * inside)),
        MapAnchor::Body(_) | MapAnchor::Point { .. } => return DQuat::IDENTITY,
    };
    DQuat::IDENTITY.slerp(ship, ship_frame_weight(distance)).normalize()
}

/// 1 where a view settled on `anchor` from `distance` turns with your home, else 0.
pub(super) fn inside_of(anchor: &MapAnchor, distance: f64, level_shown: bool) -> f64 {
    let aboard = matches!(anchor, MapAnchor::You | MapAnchor::Aboard(_));
    f64::from(aboard && (level_shown || distance < INSIDE_MAX_M))
}

/// The rotation for a look direction of (`yaw`, `pitch`) in a frame: camera
/// space (looking along -Z, up +Y) to the frame's axes. `forward` is
/// `(sin yaw cos pitch, sin pitch, -cos yaw cos pitch)`, the game camera's.
pub fn yaw_pitch_rot(yaw: f64, pitch: f64) -> DQuat {
    DQuat::from_rotation_y(-yaw) * DQuat::from_rotation_x(pitch)
}

/// The camera's pose for one draw: where it looks from and how it is turned,
/// in the world frame, f64 throughout.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapPose {
    pub look_at: DVec3,
    pub eye: DVec3,
    pub forward: DVec3,
    pub right: DVec3,
    pub up: DVec3,
    pub distance: f64,
    pub fov_y: f64,
}

impl MapPose {
    pub(super) fn from_rot(look_at: DVec3, rot: DQuat, distance: f64) -> Self {
        let forward = (rot * DVec3::NEG_Z).normalize();
        let up = (rot * DVec3::Y).normalize();
        let right = forward.cross(up).normalize();
        Self { look_at, eye: look_at - forward * distance, forward, right, up, distance, fov_y: FOV_Y_RAD }
    }
}

impl MapCamera {
    /// The Sun's family from ecliptic north at `distance` metres, tilted 15
    /// degrees off straight down so the orbits read as a 3D system (the
    /// rig's overview vantage, Maps increment 2).
    pub fn overview(distance: f64) -> Self {
        Self {
            anchor: MapAnchor::Body("sun".to_string()),
            log_distance: distance.clamp(MIN_DISTANCE_M, MAX_DISTANCE_M).ln(),
            yaw: 0.0,
            pitch: -75.0_f64.to_radians(),
            ..Self::default()
        }
    }

    /// Distance from the anchor, metres.
    pub fn distance(&self) -> f64 {
        self.log_distance.exp()
    }

    pub fn set_distance(&mut self, metres: f64) {
        self.log_distance = metres.clamp(MIN_DISTANCE_M, MAX_DISTANCE_M).ln();
    }

    /// Whether it follows YOU.
    pub fn follows_me(&self) -> bool {
        matches!(self.anchor, MapAnchor::Me | MapAnchor::You) && self.fly.is_none()
    }

    /// Whether it is on something it goes along with (you, your ship, a body), not on a point it was left at, which your ship
    /// flies away from.
    pub fn goes_along(&self) -> bool {
        !matches!(self.anchor, MapAnchor::Point { .. })
    }

    /// The pose for this draw. An anchor that cannot be found (you, with no
    /// feed) is read as the Sun, so the map never loses itself.
    pub fn pose(&self, scene: &MapScene) -> MapPose {
        if let Some(fly) = &self.fly {
            return fly.pose(self.level_shown, scene);
        }
        let look = scene.anchor_m(&self.anchor).or_else(|| scene.body_m("sun")).unwrap_or(DVec3::ZERO);
        let held = match self.frame {
            MapFrame::Auto => DQuat::IDENTITY,
            MapFrame::Held(q) => q,
        };
        let rot = axes(&self.anchor, self.distance(), self.inside, scene) * held * yaw_pitch_rot(self.yaw, self.pitch);
        MapPose::from_rot(look, rot.normalize(), self.distance())
    }

    // ── What the person does ──

    /// Open on you, following, framing the whole hull with Earth behind it
    /// (decision 2), from the side the Sun lights (`opening_view`): what opening
    /// the page from the game does. With no feed, or before you have gone into the
    /// world, the overview: nobody stands anywhere yet, and the page opened on a
    /// grey nothing 50 m across (2027-01-01).
    pub fn open_on_me(&mut self, me: Option<&MapSelf>) {
        match me.filter(|m| m.world_loaded) {
            Some(me) => {
                let d = if me.aboard { opens_at_m(me) } else { 50.0 };
                let (yaw, pitch) = if me.aboard { opening_view(me) } else { (OPEN_YAW_RAD, OPEN_PITCH_RAD) };
                *self = Self {
                    anchor: MapAnchor::Me,
                    log_distance: d.clamp(MIN_DISTANCE_M, MAX_DISTANCE_M).ln(),
                    yaw,
                    pitch,
                    ..Self::default()
                };
            }
            None => *self = Self::default(),
        }
    }

    /// "Back to me" and the Home key: fly back to you, following, at the
    /// opening framing.
    pub fn back_to_me(&mut self, scene: &MapScene) {
        let Some(me) = scene.me.filter(|m| m.world_loaded) else {
            *self = Self::default();
            return;
        };
        let mut target = self.clone();
        target.open_on_me(Some(me));
        self.fly_to(MapAnchor::Me, target.distance(), target.yaw, target.pitch, scene);
    }

    /// Fly to a body and stay with it.
    pub fn focus_body(&mut self, id: &str, distance: f64, scene: &MapScene) {
        self.fly_to(MapAnchor::Body(id.to_string()), distance, self.yaw, self.pitch.min(-0.35), scene);
    }

    /// Stop following: the anchor becomes the point the camera looks at, by
    /// Earth or the Sun, and the view keeps its turn, so nothing on screen
    /// moves, and your ship goes on without the camera.
    pub fn unfollow(&mut self, scene: &MapScene) {
        let pose = self.pose(scene);
        let rot = self.current_rot(scene);
        self.fly = None;
        self.anchor = point_anchor(pose.look_at, scene);
        self.frame = MapFrame::Held((rot * yaw_pitch_rot(self.yaw, self.pitch).inverse()).normalize());
        self.log_distance = pose.distance.clamp(MIN_DISTANCE_M, MAX_DISTANCE_M).ln();
    }

    /// Zoom by `factor` (under 1 comes closer), toward the anchor.
    pub fn zoom_by(&mut self, factor: f64, scene: &MapScene) {
        self.grab(scene);
        self.log_distance = (self.log_distance + factor.max(1e-9).ln())
            .clamp(MIN_DISTANCE_M.ln(), MAX_DISTANCE_M.ln());
    }

    /// Turn around the anchor (a drag): keeps following.
    pub fn rotate_by(&mut self, d_yaw: f64, d_pitch: f64, scene: &MapScene) {
        self.grab(scene);
        self.yaw = (self.yaw + d_yaw).rem_euclid(std::f64::consts::TAU);
        self.pitch = (self.pitch + d_pitch).clamp(-PITCH_LIMIT_RAD, PITCH_LIMIT_RAD);
    }

    /// Slide the look point across the view by (`dx`, `dy`) pixels of a view
    /// `view_h_px` tall (a shift or middle drag, and any drag on the plan):
    /// ends following.
    pub fn pan_by(&mut self, dx: f64, dy: f64, view_h_px: f64, scene: &MapScene) {
        self.let_go(scene);
        let pose = self.pose(scene);
        let m_per_px = 2.0 * pose.distance * (pose.fov_y * 0.5).tan() / view_h_px.max(1.0);
        let shift = (-pose.right * dx + pose.up * dy) * m_per_px;
        match (&mut self.anchor, scene.me) {
            (MapAnchor::Point { offset_m, .. }, _) => *offset_m += shift,
            (MapAnchor::Beside(p), Some(me)) => *p += me.hull_rot().inverse() * shift,
            (MapAnchor::Aboard(p), Some(me)) => *p = me.world_to_place(me.place_to_world(*p) + shift),
            _ => {}
        }
    }

    /// Advance a flight by `dt` seconds, landing it when it is done, and take
    /// the view over between the hull's axes and your home's.
    pub fn tick(&mut self, dt: f64) {
        let Some(fly) = self.fly.as_mut() else {
            let (to, step) = (inside_of(&self.anchor, self.distance(), self.level_shown), dt.max(0.0) / TURN_OVER_S);
            self.inside += (to - self.inside).clamp(-step, step);
            return;
        };
        fly.elapsed += dt.max(0.0);
        if fly.elapsed >= fly.duration {
            let fly = self.fly.take().expect("checked above");
            self.anchor = fly.to;
            self.log_distance = fly.to_distance.clamp(MIN_DISTANCE_M, MAX_DISTANCE_M).ln();
            self.yaw = fly.to_yaw;
            self.pitch = fly.to_pitch;
            self.frame = MapFrame::Auto;
            self.inside = inside_of(&self.anchor, self.distance(), self.level_shown);
        }
    }

    /// The person took hold of the camera mid-flight: stop exactly where it
    /// is (Reach and North's interruptible path), on a place that stays.
    pub fn grab(&mut self, scene: &MapScene) {
        if self.fly.is_some() {
            self.let_go(scene);
        }
    }

    /// Let go of what the camera follows or flies to, without moving anything on screen (`kept_to`).
    fn let_go(&mut self, scene: &MapScene) {
        if self.fly.is_none() && !matches!(self.anchor, MapAnchor::Me | MapAnchor::You | MapAnchor::Body(_)) {
            return;
        }
        let (pose, rot) = (self.pose(scene), self.current_rot(scene));
        self.anchor = self.kept_to(&pose, scene);
        if self.fly.take().is_some() {
            self.log_distance = pose.distance.clamp(MIN_DISTANCE_M, MAX_DISTANCE_M).ln();
            (self.yaw, self.pitch) = (0.0, 0.0);
        }
        self.inside = inside_of(&self.anchor, self.distance(), self.level_shown);
        let held = axes(&self.anchor, self.distance(), self.inside, scene).inverse() * rot * yaw_pitch_rot(self.yaw, self.pitch).inverse();
        self.frame = MapFrame::Held(held.normalize());
    }

    /// Where a camera that is let go stays: near your ship on a place of the ship's, in the rooms of your home one that turns
    /// with them; elsewhere on a point by Earth or the Sun.
    fn kept_to(&self, pose: &MapPose, scene: &MapScene) -> MapAnchor {
        let near = |m: &&MapSelf| !scene.diagram && pose.distance.max(pose.look_at.distance(m.ship_centre_m())) <= m.drawn_within_m();
        let Some(me) = scene.me.filter(near) else { return point_anchor(pose.look_at, scene) };
        let about = self.fly.as_ref().map_or([&self.anchor; 2], |f| [&f.from, &f.to]);
        if me.aboard && about.iter().any(|a| inside_of(a, pose.distance, self.level_shown) > 0.0) {
            MapAnchor::Aboard(me.world_to_place(pose.look_at))
        } else {
            MapAnchor::Beside(me.hull_rot().inverse() * (pose.look_at - me.ship_centre_m()))
        }
    }

    /// The camera's current orientation, camera space to world.
    fn current_rot(&self, scene: &MapScene) -> DQuat {
        let pose = self.pose(scene);
        DQuat::from_mat3(&glam::DMat3::from_cols(pose.right, pose.up, -pose.forward)).normalize()
    }

    /// Start a flight to `to`, ending `distance` from it at this yaw and pitch.
    pub fn fly_to(&mut self, to: MapAnchor, distance: f64, yaw: f64, pitch: f64, scene: &MapScene) {
        let (pose, rot) = (self.pose(scene), self.current_rot(scene));
        let from = if self.fly.is_some() { self.kept_to(&pose, scene) } else { self.anchor.clone() };
        let to_look = scene.anchor_m(&to).unwrap_or(pose.look_at);
        let to_distance = distance.clamp(MIN_DISTANCE_M, MAX_DISTANCE_M);
        let was = axes(&from, pose.distance, inside_of(&from, pose.distance, self.level_shown), scene);
        self.fly = Some(FlyTo {
            to,
            to_distance,
            to_yaw: yaw,
            to_pitch: pitch.clamp(-PITCH_LIMIT_RAD, PITCH_LIMIT_RAD),
            from,
            from_distance: pose.distance,
            from_turn: (was.inverse() * rot).normalize(),
            elapsed: 0.0,
            duration: FlyTo::lasts(pose.distance, to_distance, (to_look - pose.look_at).length()),
        });
        // A flight lands in its anchor's axes as they are.
        self.frame = MapFrame::Auto;
    }
}

/// A fixed point at `p`, kept against the body it is nearest in the sense
/// that matters for a map: Earth inside Earth's sphere of influence (about
/// 925,000 km), else the Sun. A point near the ship then stays put relative
/// to Earth while Earth goes round the Sun.
fn point_anchor(p: DVec3, scene: &MapScene) -> MapAnchor {
    const EARTH_SOI_M: f64 = 9.25e8;
    let body = if p.length() < EARTH_SOI_M { "earth" } else { "sun" };
    let base = scene.body_m(body).unwrap_or(DVec3::ZERO);
    MapAnchor::Point { body: body.to_string(), offset_m: p - base }
}

/// Projects world points onto the canvas for one draw. The world layer's
/// renderer camera is built from the same pose (`engine/map_view.rs`
/// `render_camera`), so a symbol lands on the thing it names.
#[derive(Debug, Clone, Copy)]
pub struct MapProjector {
    pub pose: MapPose,
    pub rect: egui::Rect,
    /// Pixels per unit of tan(angle) off the view axis.
    px_per_tan: f64,
}

impl MapProjector {
    pub fn new(pose: MapPose, rect: egui::Rect) -> Self {
        let px_per_tan = (rect.height() as f64 * 0.5) / (pose.fov_y * 0.5).tan();
        Self { pose, rect, px_per_tan }
    }

    /// The canvas point for a world point, and its depth along the view, or
    /// None behind (or at) the eye. The eye is subtracted in f64 first.
    pub fn project(&self, p: DVec3) -> Option<(egui::Pos2, f64)> {
        let v = p - self.pose.eye;
        let z = v.dot(self.pose.forward);
        if z <= self.pose.distance * 1e-9 {
            return None;
        }
        let x = v.dot(self.pose.right) / z * self.px_per_tan;
        let y = v.dot(self.pose.up) / z * self.px_per_tan;
        let c = self.rect.center();
        Some((egui::Pos2::new((c.x as f64 + x) as f32, (c.y as f64 - y) as f32), z))
    }

    /// A sphere of radius `r` metres at depth `depth`, in pixels.
    pub fn radius_px(&self, r: f64, depth: f64) -> f32 {
        if depth <= 0.0 {
            return 0.0;
        }
        let s = (r / depth).min(1e6);
        (s * self.px_per_tan) as f32
    }

    /// Metres per pixel at the anchor's distance.
    pub fn metres_per_px(&self) -> f64 {
        self.pose.distance / self.px_per_tan
    }
}

#[cfg(test)]
#[path = "camera_tests.rs"]
pub(crate) mod tests;
