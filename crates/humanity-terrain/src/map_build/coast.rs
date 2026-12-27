//! The sea, closed tile by tile (whole-Earth maps rung 2; docs/design/whole-earth-maps.md 3.5).
//!
//! OSM maps the sea as open `natural=coastline` lines with land on the LEFT. Inside one tile, the
//! coastline clipped to it (`map_tiles::clip_polyline`) is a set of pieces, each entering and
//! leaving through the tile's border. The water polygon is closed by walking the border from
//! where one piece leaves to where the next one enters, keeping the water on the right: that is
//! the clockwise way round the tile (the tile's corners are counter-clockwise from outside the
//! planet). The ring is then reversed so the water is on its LEFT, the convention of every water
//! ring in a pack, and every edge the walk laid along the border is flagged as a clip edge: a
//! tile border, never a shoreline, so the shore band at run time never sees it. That flag is what
//! removes the old region-boundary water seam: a tile border through an inlet is invisible to
//! the water. The retired fetcher did the same walk round a rectangle; the tile is a spherical
//! triangle whose edges are great circles, so the walk is exact on the sphere.

use glam::DVec3;

use crate::map_tiles::{clip_polyline, clip_ring, ring_area_sr};
use crate::planet_chunks::{patch_corners, PatchId};

/// One clipped coastline piece (land on its left), unit directions.
#[derive(Clone, Debug)]
pub struct Piece {
    pub pts: Vec<DVec3>,
    pub start_clipped: bool,
    pub end_clipped: bool,
}

/// A closed ring with its clip-edge flags (`clip[i]`: the edge from point i to the next).
pub type FlaggedRing = (Vec<DVec3>, Vec<bool>);

/// Where `p`, a point on the tile's border, lies along it: edge k (corner k to corner k+1) holds
/// t in [k, k+1], counter-clockwise.
pub fn border_t(c: &[DVec3; 3], p: DVec3) -> f64 {
    let mut best = (f64::MAX, 0usize);
    for k in 0..3 {
        let n = c[k].cross(c[(k + 1) % 3]).normalize();
        let d = n.dot(p).abs();
        if d < best.0 {
            best = (d, k);
        }
    }
    let k = best.1;
    let (a, b) = (c[k], c[(k + 1) % 3]);
    let ang = |u: DVec3, v: DVec3| crate::det_math::atan2(u.cross(v).length(), u.dot(v));
    k as f64 + (ang(a, p) / ang(a, b)).clamp(0.0, 1.0)
}

/// The clockwise distance along the border from `a` down to `b`.
fn cw(a: f64, b: f64) -> f64 {
    (a - b).rem_euclid(3.0)
}

/// Reverse a flagged ring, keeping each flag on its edge.
pub fn reverse_ring(pts: Vec<DVec3>, clip: Vec<bool>) -> FlaggedRing {
    let n = pts.len();
    let rev: Vec<DVec3> = pts.into_iter().rev().collect();
    let flags = (0..n).map(|i| clip[(2 * n - 2 - i) % n]).collect();
    (rev, flags)
}

/// Close the coastline pieces crossing a tile into water rings, water on the left. Pieces with an
/// end inside the tile (a coastline cut off by the extract's edge) cannot be closed and are
/// counted in the error's place: `Ok((rings, skipped))`.
pub fn close_sea(c: &[DVec3; 3], pieces: &[Piece]) -> Result<(Vec<FlaggedRing>, usize), String> {
    let crossing: Vec<&Piece> = pieces.iter().filter(|p| p.start_clipped && p.end_clipped && p.pts.len() >= 2).collect();
    let skipped = pieces.iter().filter(|p| !(p.start_clipped && p.end_clipped)).count();
    let ts: Vec<(f64, f64)> = crossing.iter().map(|p| (border_t(c, p.pts[0]), border_t(c, *p.pts.last().unwrap()))).collect();
    let mut used = vec![false; crossing.len()];
    let mut rings = Vec::new();
    for first in 0..crossing.len() {
        if used[first] {
            continue;
        }
        let (mut pts, mut clip) = (Vec::new(), Vec::new());
        let mut cur = first;
        for _ in 0..=crossing.len() {
            used[cur] = true;
            pts.extend_from_slice(&crossing[cur].pts);
            clip.extend(std::iter::repeat(false).take(crossing[cur].pts.len()));
            *clip.last_mut().unwrap() = true;
            let t_end = ts[cur].1;
            let next = (0..crossing.len())
                .min_by(|a, b| cw(t_end, ts[*a].0).total_cmp(&cw(t_end, ts[*b].0)))
                .ok_or("no piece to walk to")?;
            let reach = cw(t_end, ts[next].0);
            let mut corners: Vec<(f64, usize)> = (0..3).map(|k| (cw(t_end, k as f64), k)).filter(|(d, _)| *d > 0.0 && *d < reach).collect();
            corners.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, k) in corners {
                pts.push(c[k]);
                clip.push(true);
            }
            if next == first {
                rings.push(reverse_ring(pts, clip));
                break;
            }
            if used[next] {
                return Err("the coastline pieces do not pair up round the border (a broken coastline)".into());
            }
            cur = next;
        }
        if !used.iter().all(|u| *u) && rings.is_empty() {
            return Err("the border walk did not close".into());
        }
    }
    Ok((rings, skipped))
}

/// A line's pieces inside a tile. A closed line (`closed`, its first point repeated at its end) that
/// starts inside the tile and leaves it has one piece there, not two: the last runs on into the first.
pub fn pieces_in(tile: &PatchId, line: &[DVec3], closed: bool) -> Vec<Piece> {
    let mut got: Vec<Piece> = clip_polyline(tile, line).into_iter().map(|p| Piece { pts: p.points, start_clipped: p.start_clipped, end_clipped: p.end_clipped }).collect();
    if closed && got.len() > 1 && !got[0].start_clipped && !got[got.len() - 1].end_clipped {
        let first = got.remove(0);
        let last = got.last_mut().unwrap();
        last.pts.extend_from_slice(&first.pts[1..]);
        last.end_clipped = first.end_clipped;
    }
    got
}

/// Cut a water outline to a tile (its water on the left: a lake counter-clockwise, an island in one
/// clockwise): one ring for each part of it inside, the water still on the left, by the sea's own
/// walk along the border. `clip_ring` alone joins the parts into one ring by runs along the border
/// laid over each other, which cannot be filled with triangles: until 2026-12-27 a lake that left a
/// tile and came back had a hole there (97 km² of Washington's lakes).
pub fn cut_area(tile: &PatchId, ring: &[DVec3]) -> Vec<FlaggedRing> {
    let Some(joined) = clip_ring(tile, ring).map(|r| (r.points, r.clip_edge)) else { return Vec::new() };
    if !joined.1.contains(&true) {
        return vec![joined];
    }
    let c = patch_corners(tile);
    let lake = ring_area_sr(ring, (c[0] + c[1] + c[2]).normalize()) > 0.0;
    // The walk closes what lies on a line's right.
    let mut line = ring.to_vec();
    if lake {
        line.reverse();
    }
    line.push(line[0]);
    let mut pieces = pieces_in(tile, &line, true);
    // An outline that only touches the border has a piece there with no length.
    pieces.retain(|p| p.pts.iter().any(|q| *q != p.pts[0]));
    if pieces.is_empty() {
        // The tile lies inside the outline.
        return vec![joined];
    }
    match close_sea(&c, &pieces) {
        Ok((rings, _)) => rings.into_iter().map(|(p, f)| if lake { (p, f) } else { reverse_ring(p, f) }).collect(),
        Err(e) => {
            eprintln!("[map-build] tile {tile:?}: a lake's outline: {e}; its parts stay joined");
            vec![joined]
        }
    }
}

/// One coastline segment for [`water_side`]: its ends and the points before and after it on the
/// chain (for the pseudo-normal at a shared vertex).
#[derive(Clone, Copy, Debug)]
pub struct CoastSeg {
    pub a: DVec3,
    pub b: DVec3,
    pub prev: Option<DVec3>,
    pub next: Option<DVec3>,
}

/// The nearest-segment side test: is `p` on the water side (the right) of the coastline? Over a
/// set of segments (consecutive coastline points, land on the left); at a shared vertex the two
/// segments' normals are summed (the pseudo-normal), which decides both convex and reflex corners
/// and gives the same answer from either segment. None when `segs` is empty.
pub fn water_side(p: DVec3, segs: &[CoastSeg]) -> Option<bool> {
    let mut best: Option<(f64, f64)> = None;
    for s in segs {
        let (a, b) = (s.a, s.b);
        let n = a.cross(b);
        let len = n.length();
        if len < 1e-18 {
            continue;
        }
        let n = n / len;
        // The nearest point of the arc: the projection onto its great circle, clamped to the ends.
        let proj = (p - n * n.dot(p)).normalize_or_zero();
        let inside = a.cross(proj).dot(n) >= 0.0 && proj.cross(b).dot(n) >= 0.0;
        let (q, side) = if inside {
            (proj, n.dot(p))
        } else if (p - a).length_squared() < (p - b).length_squared() {
            (a, s.prev.map_or(n.dot(p), |pp| (n + pp.cross(a).normalize_or_zero()).dot(p)))
        } else {
            (b, s.next.map_or(n.dot(p), |nn| (n + b.cross(nn).normalize_or_zero()).dot(p)))
        };
        let d = (p - q).length();
        if best.is_none_or(|(bd, _)| d < bd) {
            best = Some((d, side));
        }
    }
    // Left of the coastline (positive) is land.
    best.map(|(_, side)| side < 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map_tiles::tile_containing;
    use crate::osm_region::{latlon_to_dir_f64, triangulate_ring};

    /// A straight coastline running north through a level-12 tile, land to its west: the walk
    /// closes the eastern part into one water ring, counter-clockwise (positive area), whose border
    /// edges are flagged and whose coastline edges are not, and a point east of the line is water.
    /// Seen red 2026-11-09 with the walk going counter-clockwise (`(b - a).rem_euclid(3.0)` for
    /// `cw`): "the water ring is counter-clockwise; left: -2.36e-8" (it enclosed the land).
    #[test]
    fn a_coastline_through_a_tile_closes_to_the_water_side() {
        let tile = tile_containing(47.64, -122.69, 12);
        let c = patch_corners(&tile);
        let centre = (c[0] + c[1] + c[2]).normalize();
        let (lat, lon) = crate::osm_region::dir_to_latlon_f64(centre);
        let line: Vec<DVec3> = [(-0.02, 0.0), (0.0, 0.0001), (0.02, 0.0)].iter().map(|(dlat, dlon)| latlon_to_dir_f64(lat + dlat, lon + dlon)).collect();
        let pieces = pieces_in(&tile, &line, false);
        assert_eq!(pieces.len(), 1);
        let (rings, skipped) = close_sea(&c, &pieces).expect("closes");
        assert_eq!((rings.len(), skipped), (1, 0));
        let (pts, clip) = &rings[0];
        let area = ring_area_sr(pts, centre);
        assert!(area > 0.0, "the water ring is counter-clockwise; left: {area:e}");
        let tile_area = ring_area_sr(&c, centre);
        assert!(area < tile_area * 0.7 && area > tile_area * 0.3, "about half the tile: {:.2}", area / tile_area);
        assert!(clip.iter().filter(|f| **f).count() >= 2, "the border edges are flagged");
        assert!(clip.iter().filter(|f| !**f).count() >= 2, "the coastline edges are not");
        let segs: Vec<CoastSeg> = line.windows(2).enumerate().map(|(i, w)| CoastSeg { a: w[0], b: w[1], prev: i.checked_sub(1).map(|j| line[j]), next: line.get(i + 2).copied() }).collect();
        assert_eq!(water_side(latlon_to_dir_f64(lat, lon + 0.005), &segs), Some(true), "east of the coast is water");
        assert_eq!(water_side(latlon_to_dir_f64(lat, lon - 0.005), &segs), Some(false), "west is land");
        assert_eq!(water_side(latlon_to_dir_f64(lat + 0.03, lon + 0.001), &segs), Some(true), "past the end, by the end segment");
    }

    /// A lake that lies outside a tile and reaches into it with two bays gives two rings, each of
    /// which can be filled with triangles, and an island of the same shape two islands. SEEN RED
    /// 2026-12-27 with the parts joined along the border, as they were: "a lake with two bays in the tile has two
    /// parts there; left: 1".
    #[test]
    fn a_lake_that_leaves_a_tile_and_comes_back_is_cut_into_its_parts() {
        let tile = tile_containing(47.1, -119.3, 12);
        let c = patch_corners(&tile);
        let o = (c[0] + c[1] + c[2]).normalize();
        // Along the first edge (0 to 1) and inward from it; below 0 is outside the tile.
        let at = |(u, v): (f64, f64)| (c[0] + (c[1] - c[0]) * u + (c[2] - c[0]) * v).normalize();
        let ring = |p: &[(f64, f64)]| -> Vec<DVec3> { p.iter().copied().map(at).collect() };
        let bays = [(0.2, -0.2), (0.6, -0.2), (0.6, 0.2), (0.5, 0.2), (0.5, -0.1), (0.3, -0.1), (0.3, 0.2), (0.2, 0.2)];
        let whole = ring_area_sr(&c, o);
        let filled = |pts: &[DVec3]| {
            let (e, n) = (DVec3::Y.cross(o).normalize(), o.cross(DVec3::Y.cross(o).normalize()));
            triangulate_ring(&pts.iter().map(|p| ((e.dot(*p) * 6.371e6) as f32, (n.dot(*p) * 6.371e6) as f32)).collect::<Vec<_>>()).is_some()
        };
        let island: Vec<DVec3> = ring(&bays).into_iter().rev().collect();
        // A corner of the tile gives 0.1 x 0.2 of the parallelogram, twice the tile, to each bay.
        for (outline, sign, what) in [(ring(&bays), 1.0, "lake"), (island, -1.0, "island")] {
            let got = cut_area(&tile, &outline);
            assert_eq!(got.len(), 2, "a {what} with two bays in the tile has two parts there");
            for (pts, clip) in &got {
                assert_eq!((pts.len(), clip.iter().filter(|f| **f).count()), (4, 1), "a bay has three shores and one side on the border");
                let part = ring_area_sr(pts, o) / whole;
                assert!((part - sign * 0.04).abs() < 1e-3, "the {what}'s bay is {part:.4} of the tile, {:.4} asked", sign * 0.04);
                assert!(filled(pts), "the bay fills with triangles");
            }
        }
        // Whole inside, all round the tile, and elsewhere.
        let pond = ring(&[(0.2, 0.2), (0.4, 0.2), (0.3, 0.4)]);
        assert_eq!(cut_area(&tile, &pond), vec![(pond.clone(), vec![false; 3])]);
        let round = cut_area(&tile, &ring(&[(-1.0, -1.0), (4.0, -1.0), (-1.0, 4.0)]));
        assert!(round.len() == 1 && round[0].1 == [true; 3] && (ring_area_sr(&round[0].0, o) / whole - 1.0).abs() < 1e-9, "a tile in the middle of a lake is all water");
        assert!(cut_area(&tile, &ring(&[(2.0, 2.0), (2.2, 2.0), (2.1, 2.2)])).is_empty());
        // A lake with its first point in the tile is no other than one that starts outside.
        let mut turned = ring(&bays);
        turned.rotate_left(3);
        assert_eq!(cut_area(&tile, &turned).len(), 2);
    }

    /// Reversing a ring keeps every flag on its own edge. Seen red 2026-11-09 with
    /// `clip[n - 1 - i]`: "the flagged edge is still b to c".
    #[test]
    fn reversing_keeps_flags_on_their_edges() {
        let p = [DVec3::X, DVec3::Y, DVec3::Z, DVec3::NEG_X];
        // Edge 1 (Y to Z) is the clip edge.
        let (rev, flags) = reverse_ring(p.to_vec(), vec![false, true, false, false]);
        let i = flags.iter().position(|f| *f).unwrap();
        assert_eq!((rev[i], rev[(i + 1) % 4]), (DVec3::Z, DVec3::Y), "the flagged edge is still b to c");
        assert_eq!(flags.iter().filter(|f| **f).count(), 1);
    }
}
