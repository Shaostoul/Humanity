//! A HOME TURNED HALF ROUND (2026-12-23, docs/design/ship-generator.md section 11, rung F5).
//!
//! WHY: the ring's rows stand in pairs, back to back, so an odd row's street runs past its other end
//! (home_cells.rs). The home there is the same home, turned half round about the middle of its box. It is
//! not a mirror image: no word, door or model comes out back to front.
//!
//! WHEN. What is written down is never turned: a design's file, a household's machines and a character's own
//! home are always as the home stands in an even row, so moving house between the rows rewrites none of them.
//! The design is turned as it goes on an odd row's plot (`ShipStructure::assemble`, [`HomeDesign::on`]) and back
//! as it is read out again (`ShipStructure::home_design`). A machine's row is not turned at all: the frame it is
//! measured from is (`machines::ZoneRect::half_turn`), and so is a garden's.
//!
//! EXACT BOTH WAYS. Every length is rounded to a tenth of a millimetre as it turns, so a design written in
//! such steps, its turns between 0 and 360 degrees, turned twice is the same file, digit for digit.

use crate::home_structure::{HomeStructure, Zone};
use crate::ship_structure::{HomeDesign, Plot};
use glam::Vec3;
use std::borrow::Cow;

/// `v` metres, to a tenth of a millimetre.
fn tenth_mm(v: f64) -> f32 {
    ((v * 1e4).round() / 1e4) as f32
}

/// A yaw of `deg` degrees after a half turn, 0 to 360.
pub fn yaw(deg: f32) -> f32 {
    (deg + 180.0).rem_euclid(360.0)
}

/// Where the point (x, z) of a box `size` (along x, along z) goes when the box is turned half round about its middle.
pub fn point(size: (f32, f32), (x, z): (f32, f32)) -> (f32, f32) {
    (tenth_mm(f64::from(size.0) - f64::from(x)), tenth_mm(f64::from(size.1) - f64::from(z)))
}

/// Whether what stands on the plot `id` is turned half round: a home of an odd row (home_cells.rs). A park or a
/// commons is made for the row it stands in and is never turned.
pub fn turns(id: &str) -> bool {
    crate::home_cells::PlotKey::of(id).is_some_and(|k| k.row % 2 == 1)
}

/// Metres from the corner of the plot `id` of `size` for the point `p` of the home on it, in the metres of the
/// home's own file; and the other way, a half turn undoing itself.
pub fn on_plot(id: &str, size: (f32, f32, f32), p: Vec3) -> Vec3 {
    if turns(id) { Vec3::new(size.0 - p.x, p.y, size.2 - p.z) } else { p }
}

/// The rooms of a body of `size` (along x, along z) turned half round, each still named by its low corner.
pub fn rooms(size: (f32, f32), zones: &[Zone]) -> Vec<Zone> {
    let mut zones = zones.to_vec();
    for z in &mut zones {
        (z.origin.0, z.origin.2) = point(size, (z.origin.0 + z.size.0, z.origin.2 + z.size.2));
    }
    zones
}

impl HomeStructure {
    /// This body turned half round about the middle of its box: everything in it that has a place or a side.
    pub fn half_turned(&self) -> HomeStructure {
        let size = (self.width, self.depth);
        let at = |p: &mut (f32, f32)| *p = point(size, *p);
        let up = |p: &mut (f32, f32, f32)| (p.0, p.2) = point(size, (p.0, p.2));
        let mut b = self.clone();
        // A wall's own sides and openings are measured along it from `a`, so they turn with it.
        for w in &mut b.walls {
            at(&mut w.a);
            at(&mut w.b);
        }
        for s in &mut b.floors {
            at(&mut s.a);
            at(&mut s.b);
            s.roof_eaves = s.roof_eaves.map(|(x0, z0, x1, z1)| (x1, z1, x0, z0));
            s.climbs = s.climbs.map(|up| 0.0 - up);
        }
        for s in &mut b.open_shell {
            at(&mut s.a);
            at(&mut s.b);
        }
        let f = &mut b.shell_finish;
        std::mem::swap(&mut f.north, &mut f.south);
        std::mem::swap(&mut f.east, &mut f.west);
        for l in &mut b.lights {
            up(&mut l.pos);
            l.path.iter_mut().for_each(up);
            // 0.0 - v: a level aim's 0 stays 0 and never becomes the file's -0.
            l.dir = (0.0 - l.dir.0, l.dir.1, 0.0 - l.dir.2);
        }
        b.spawn.iter_mut().for_each(at);
        for s in &mut b.structures {
            up(&mut s.pos);
            s.rot_deg = yaw(s.rot_deg);
        }
        b.road_nodes.iter_mut().for_each(|n| at(&mut n.pos));
        b.rail_nodes.iter_mut().for_each(|n| at(&mut n.pos));
        b.zones = rooms(size, &b.zones);
        b
    }
}

impl HomeDesign {
    /// This design turned half round about the middle of its box: its body, its door, its trunk, its vehicles'
    /// places and its spots.
    pub fn half_turned(&self) -> HomeDesign {
        let size = (self.body.width, self.body.depth);
        let mut d = HomeDesign { body: self.body.half_turned(), ..self.clone() };
        d.door = point(size, self.door);
        d.trunk = point(size, self.trunk);
        if let Some(b) = &mut d.berth {
            (b.from, b.to) = (point(size, b.from), point(size, b.to));
        }
        for s in &mut d.spots {
            // Measured from the trunk, as a machine is.
            s.offset = (0.0 - s.offset.0, s.offset.1, 0.0 - s.offset.2);
            s.rotation = yaw(s.rotation);
        }
        d
    }

    /// This design, as its file has it, the way it stands on `plot`: turned half round in an odd row.
    pub fn on(&self, plot: &Plot) -> Cow<'_, HomeDesign> {
        if !plot.half_turn() {
            return Cow::Borrowed(self);
        }
        // A shipped design's turned copy is made once.
        match Self::shipped().find(|(_, d)| std::ptr::eq(*d, self)).and_then(|(id, _)| Self::built_in_turned(id)) {
            Some(turned) => Cow::Borrowed(turned),
            None => Cow::Owned(self.half_turned()),
        }
    }

    /// The shipped design `id` (`built_in_ref`) turned half round, made once per process.
    pub fn built_in_turned(id: &str) -> Option<&'static HomeDesign> {
        static TURNED: std::sync::OnceLock<std::collections::HashMap<&'static str, HomeDesign>> = std::sync::OnceLock::new();
        TURNED.get_or_init(|| Self::shipped().map(|(id, d)| (id, d.half_turned())).collect()).get(id)
    }

    /// The shipped design `id` the way it stands on `plot`.
    pub fn built_in_on(id: &str, plot: &Plot) -> Option<&'static HomeDesign> {
        if plot.half_turn() { Self::built_in_turned(id) } else { Self::built_in_ref(id) }
    }
}

impl Plot {
    /// Whether what stands here is turned half round (`turns`).
    pub fn half_turn(&self) -> bool {
        turns(&self.id)
    }

    /// Ship metres of the point `p` of the home here, its metres as its file has them.
    pub fn home_to_ship(&self, p: Vec3) -> Vec3 {
        Vec3::from(self.origin) + on_plot(&self.id, self.size, p)
    }

    /// The other way: a point of the ship in the metres of the home here, as its file has them.
    pub fn ship_to_home(&self, p: Vec3) -> Vec3 {
        on_plot(&self.id, self.size, p - Vec3::from(self.origin))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ring_plots::HomePod;

    fn ron_of<T: serde::Serialize>(t: &T) -> String {
        ron::ser::to_string_pretty(t, ron::ser::PrettyConfig::default()).expect("serialises")
    }

    fn data() -> std::path::PathBuf {
        std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    /// The first lines two files differ in.
    fn differ(a: &str, b: &str) -> Vec<(usize, String, String)> {
        a.lines().zip(b.lines()).enumerate().filter(|(_, (a, b))| a != b).take(3).map(|(n, (a, b))| (n + 1, a.trim().into(), b.trim().into())).collect()
    }

    /// Every shipped home and the pod, turned twice, is the same file, digit for digit; turned once it is not.
    #[test]
    fn a_home_turned_twice_is_the_same_file() {
        for (id, d) in HomeDesign::shipped() {
            assert_eq!(differ(&ron_of(&d.half_turned().half_turned()), &ron_of(d)), [], "{id}: line, turned twice, as written");
            assert_ne!(ron_of(&d.half_turned()), ron_of(d), "{id} turned once");
        }
        let pod = HomePod::load(&data()).expect("home_pod.ron").body;
        assert_eq!(differ(&ron_of(&pod.half_turned().half_turned()), &ron_of(&pod)), [], "the pod: line, turned twice, as written");
    }

    /// A turned home's walls, roof, fence and glass, as they are drawn, are the home's, turned: every corner of
    /// one is a corner of the other. This is what would catch a part of a home with a place or a side that
    /// `half_turned` forgets.
    #[test]
    fn a_turned_home_s_shell_is_the_home_s_turned() {
        use crate::home_structure::{ShellCut, ShellGroup};
        // Each drawn corner to a millimetre, as many times as it is drawn.
        let corners = |b: &HomeStructure, cuts: &[ShellCut], turn: bool| {
            let shell = b.bake_shell(cuts, true);
            let place = |p: [f32; 3]| if turn { [b.width - p[0], p[1], b.depth - p[2]] } else { p };
            let group = |g: &ShellGroup| (g.colour, g.vertices.clone());
            let mut out: std::collections::BTreeMap<([i64; 3], [u32; 3]), usize> = std::collections::BTreeMap::new();
            let mut add = |colour: [f32; 3], v: &[humanity_core::vertex::Vertex]| {
                for v in v {
                    *out.entry((place(v.position).map(|c| (c * 1000.0).round() as i64), colour.map(f32::to_bits))).or_default() += 1;
                }
            };
            shell.opaque.iter().map(group).for_each(|(c, v)| add(c, &v));
            shell.glass_walls.iter().for_each(|(v, _, _)| add([1.0; 3], v));
            add([2.0; 3], &shell.glass_roof.0);
            add([3.0; 3], &shell.glass_slabs.0);
            add([4.0; 3], &shell.glass_roof_frame.0);
            out
        };
        for (id, d) in HomeDesign::shipped() {
            let (home, turned) = (corners(&d.body, &[], true), corners(&d.body.half_turned(), &[], false));
            // A corner on a millimetre's edge may round either way, so the counts are compared a cell at a time
            // with its neighbours'.
            let near = |in_: &std::collections::BTreeMap<([i64; 3], [u32; 3]), usize>, (p, c): &([i64; 3], [u32; 3])| {
                (-1..=1).any(|x| (-1..=1).any(|y| (-1..=1).any(|z| in_.contains_key(&([p[0] + x, p[1] + y, p[2] + z], *c)))))
            };
            assert_eq!(home.values().sum::<usize>(), turned.values().sum::<usize>(), "{id}: as many corners");
            // A greenhouse's downpipes stand at the same end of its gutters whichever way the home is turned.
            let houses: Vec<_> = d.body.half_turned().floors.iter().filter(|s| s.greenhouse.is_some()).map(|s| s.rect()).collect();
            let pipe = |(p, _): &([i64; 3], [u32; 3])| {
                let (x, z) = (p[0] as f32 / 1000.0, p[2] as f32 / 1000.0);
                houses.iter().any(|(x0, z0, x1, z1)| [x0, x1].iter().any(|c| (x - *c).abs() < 0.4) && [z0, z1].iter().any(|c| (z - *c).abs() < 0.3))
            };
            let lost: Vec<_> = home.keys().filter(|k| !near(&turned, k) && !pipe(k)).take(5).collect();
            let new: Vec<_> = turned.keys().filter(|k| !near(&home, k) && !pipe(k)).take(5).collect();
            assert!(lost.is_empty() && new.is_empty(), "{id}: of the home's corners {lost:?} are gone and {new:?} are new (millimetres)");
        }
    }

    /// Two homes back to back both have a fence on the line between them. No board of one lies in the place of a
    /// board of the other: they would flicker where their colours differ.
    #[test]
    fn homes_back_to_back_never_draw_two_fences_in_one_place() {
        use crate::home_structure::ShellPart;
        let fences = |b: &HomeStructure| {
            let shell = b.bake_shell(&[], true);
            let own = shell.opaque.iter().filter(|g| g.part == ShellPart::Fence);
            own.flat_map(|g| g.vertices.iter().map(|v| v.position[0])).fold((f32::MAX, f32::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)))
        };
        let mut seen = 0;
        for (id, d) in HomeDesign::shipped().filter(|(_, d)| d.kind == crate::ring_plots::PLOT_KIND) {
            let ((_, back), (front, _)) = (fences(&d.body), fences(&d.body.half_turned()));
            assert!(back <= d.body.width + 1e-4 && front >= -1e-4, "{id}: its fence reaches {back} m of {} and the one behind it {front} m", d.body.width);
            seen += 1;
        }
        assert!(seen > 3, "only {seen} homes looked at");
    }

    /// The home across the street is the same home: every machine of the household and of its pod, on an odd row's
    /// plot, stands at the same place of the home as on an even row's, facing the other way; its spawn, its door and
    /// its parked cars are the home's; and read out again it is the file it went in as.
    #[test]
    fn a_household_stands_the_same_in_both_rows() {
        use crate::ship_structure::{ShipStructure, HOME_POD_ZONE_ID, HOME_ZONE_ID};
        let ship = |plot: &str| ShipStructure::load_and_assemble_shipped(&data(), Some(plot)).unwrap_or_else(|e| panic!("the home stands on {plot}: {e}"));
        let (even, odd) = (ship("r0-32-0"), ship("r0-31-0"));
        let (pe, po) = (even.home_plot().unwrap().clone(), odd.home_plot().unwrap().clone());
        assert!(po.half_turn() && !pe.half_turn());
        assert_eq!(po.door.zone, pe.door.zone, "both open onto the one street");
        let rows = crate::machines::MachineHome::load_file(&data().join("machines/home_cell.ron")).expect("the household's machines");
        let placed = |s: &ShipStructure| rows.placements(&Default::default(), Some(&s.zone_rects()));
        let (a, b) = (placed(&even), placed(&odd));
        let of: std::collections::HashMap<_, _> = b.iter().map(|m| (m.id.as_str(), m)).collect();
        let zones: std::collections::HashMap<String, String> = rows.all_instances().into_iter().map(|i| (i.id, i.zone)).collect();
        let mut seen = 0;
        for m in a.iter().filter(|m| zones.get(&m.id).is_some_and(|z| z == HOME_ZONE_ID || z == HOME_POD_ZONE_ID)) {
            let n = of.get(m.id.as_str()).unwrap_or_else(|| panic!("{} is not in the home across the street", m.id));
            let (at, there) = (pe.ship_to_home(m.pos.into()), po.ship_to_home(n.pos.into()));
            assert!((at - there).length() < 2e-3, "{} stands at {at} in one and {there} in the other", m.id);
            assert!(((n.rotation - m.rotation).rem_euclid(360.0) - 180.0).abs() < 0.01, "{} is turned {} and {}", m.id, m.rotation, n.rotation);
            seen += 1;
        }
        assert!(seen > 20, "only {seen} machines looked at");
        let spawn = |s: &ShipStructure, p: &Plot| p.ship_to_home(ShipStructure::plot_spawn(p, &s.home_design().unwrap()));
        assert!((spawn(&even, &pe) - spawn(&odd, &po)).length() < 2e-3, "you arrive at the same spot of the home");
        assert_eq!(ron_of(&even.home_design().unwrap()), ron_of(&odd.home_design().unwrap()), "read out again, it is the same file");
        let cars = [(4.85, 1.83), (4.85, 1.83)];
        for ((c, y), (d, z)) in even.home_berth_spots(&cars).into_iter().zip(odd.home_berth_spots(&cars)) {
            assert!((pe.ship_to_home(c) - po.ship_to_home(d)).length() < 2e-3 && ((z - y).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI).abs() < 1e-3, "a car parks at {c} and at {d}");
        }
    }

    /// An odd row's plot turns what stands on it, an even row's and a park's do not, and a point goes there and back.
    #[test]
    fn a_plot_of_an_odd_row_turns_its_home() {
        let plot = |id: &str| Plot {
            id: id.into(),
            parent: None,
            kind: "homestead".into(),
            origin: (100.0, 0.0, -63.0),
            size: (34.0, 6.0, 55.0),
            door: serde::Deserialize::deserialize(&mut ron::Deserializer::from_str("(zone: \"street-1\", lat: 0.0)").unwrap()).unwrap(),
            neighbourhood: String::new(),
        };
        assert!(plot("r0-33-0").half_turn() && !plot("r0-32-0").half_turn() && !plot("park-r23").half_turn());
        let p = Vec3::new(1.0, 2.0, 3.0);
        assert_eq!(plot("r0-32-0").home_to_ship(p), Vec3::new(101.0, 2.0, -60.0));
        assert_eq!(plot("r0-33-0").home_to_ship(p), Vec3::new(133.0, 2.0, -11.0));
        assert_eq!(plot("r0-33-0").ship_to_home(Vec3::new(133.0, 2.0, -11.0)), p);
        let d = HomeDesign::built_in_ref("homestead").expect("the shipped homestead");
        assert!(std::ptr::eq(&*d.on(&plot("r0-32-0")), d), "an even row's is the home itself");
        assert!(std::ptr::eq(&*d.on(&plot("r0-33-0")), HomeDesign::built_in_turned("homestead").unwrap()), "a shipped home's turned copy is made once");
        assert_eq!(ron_of(&*d.clone().on(&plot("r0-33-0"))), ron_of(&d.half_turned()), "any other's is made as it is asked for");
    }
}
