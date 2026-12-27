//! THE HOUSES OPENSTREETMAP LACKS (2026-12-27; docs/design/whole-earth-maps.md, "A whole state"): Overture
//! Maps' buildings, which put OpenStreetMap's together with footprints that Microsoft found in aerial
//! pictures and that Esri's community drew. `scripts/fetch-overture.js` fetched the blocks around the
//! region; this reads them (`parquet`), and [`lacking`] keeps the ones that stand where our own
//! OpenStreetMap extract has no building: OpenStreetMap wins, and no house is there twice.
//!
//! Such a house has a shape, a height where one is known, and nothing else: its id is 0, and neither its
//! source nor anyone's home is marked on it. Both sources are under the ODbL, so they may share a layer.

use super::osm::{tidy_ring, Building};
use super::parquet::{column, Kind, Value};
use super::Box2;
use crate::map_pack::on_threads;
use crate::map_tiles::encode_e7;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The columns read here; the fetch keeps more of them.
const COLUMNS: [(&str, Kind); 5] =
    [("geometry", Kind::Bytes), ("height", Kind::Double), ("min_height", Kind::Double), ("num_floors", Kind::Int32), ("is_underground", Kind::Bool)];
/// The cell buildings are looked up by, in OSM integers: about 200 m.
const CELL_E7: i32 = 20_000;

/// The fetch's index.json: where each block's columns lie in its file here.
#[derive(serde::Deserialize)]
struct Index {
    release: String,
    licence: String,
    blocks: Vec<Block>,
}

#[derive(serde::Deserialize)]
struct Block {
    file: String,
    rows: usize,
    /// West, south, east, north.
    bbox: [f64; 4],
    columns: Vec<Column>,
}

#[derive(serde::Deserialize)]
struct Column {
    name: String,
    at: usize,
    bytes: usize,
}

/// A fetched part of an Overture release.
pub struct Overture {
    folder: PathBuf,
    index: Index,
}

impl Overture {
    /// The part in `folder`; none when nothing was fetched there.
    pub fn open(folder: &Path) -> Result<Option<Self>, String> {
        let file = folder.join("index.json");
        let Ok(text) = std::fs::read(&file) else { return Ok(None) };
        let index: Index = serde_json::from_slice(&text).map_err(|e| format!("{}: {e}", file.display()))?;
        // Joined into one layer with OpenStreetMap's, so it must be under the same licence.
        if index.licence != "ODbL-1.0" {
            return Err(format!("{}: buildings under {}, not ODbL-1.0", file.display(), index.licence));
        }
        Ok(Some(Overture { folder: folder.into(), index }))
    }

    /// The release's name, its date first.
    pub fn release(&self) -> &str {
        &self.index.release
    }

    /// Every building above the ground whose first corner lies in `bbox`, in the release's order.
    pub(super) fn buildings(&self, bbox: &Box2, threads: usize) -> Result<Vec<Building>, String> {
        let blocks: Vec<&Block> = self.index.blocks.iter().filter(|b| b.bbox[0] <= bbox.e && b.bbox[2] >= bbox.w && b.bbox[1] <= bbox.n && b.bbox[3] >= bbox.s).collect();
        let read = on_threads(blocks.len(), threads, || (), |_, i| self.block(blocks[i], bbox).map_err(|e| format!("{}: {e}", blocks[i].file)));
        Ok(read.into_iter().collect::<Result<Vec<_>, _>>()?.into_iter().flatten().collect())
    }

    fn block(&self, b: &Block, bbox: &Box2) -> Result<Vec<Building>, String> {
        if Path::new(&b.file).file_name() != Some(b.file.as_ref()) {
            return Err("not a file of this folder".into());
        }
        let bytes = std::fs::read(self.folder.join(&b.file)).map_err(|e| e.to_string())?;
        let mut columns = Vec::new();
        for (name, kind) in COLUMNS {
            let c = b.columns.iter().find(|c| c.name == name).ok_or_else(|| format!("no column {name}"))?;
            let chunk = c.at.checked_add(c.bytes).and_then(|end| bytes.get(c.at..end)).ok_or_else(|| format!("{name} is not whole"))?;
            columns.push(column(chunk, kind, b.rows).map_err(|e| format!("{name}: {e}"))?);
        }
        let num = |c: usize, row: usize| match &columns[c][row] {
            Some(Value::Num(v)) if *v > 0.0 && v.is_finite() => Some(*v as f32),
            _ => None,
        };
        let mut out = Vec::new();
        for (row, shape) in columns[0].iter().enumerate() {
            let Some(Value::Bytes(wkb)) = shape else { continue };
            if num(4, row).is_some() {
                continue; // under the ground
            }
            let levels = num(3, row).filter(|l| *l < 255.0);
            let height_m = super::osm::known_height(num(1, row), levels);
            for ring in outer_rings(wkb).ok_or("a shape that is no polygon")? {
                let ring = tidy_ring(ring.into_iter().map(|(lat, lon)| (encode_e7(lat), encode_e7(lon))).collect());
                let (lat, lon) = ring.first().map_or((f64::NAN, f64::NAN), |p| super::deg(*p));
                if ring.len() >= 3 && lat >= bbox.s && lat <= bbox.n && lon >= bbox.w && lon <= bbox.e {
                    let min_height_m = num(2, row).filter(|m| *m < height_m).unwrap_or(0.0);
                    out.push(Building { id: 0, height_m, min_height_m, levels: levels.map_or(0, |l| l as u8), ring });
                }
            }
        }
        Ok(out)
    }
}

/// The outer rings of a polygon, or of each part of a multipolygon, as (lat, lon): ISO WKB, little endian.
fn outer_rings(wkb: &[u8]) -> Option<Vec<Vec<(f64, f64)>>> {
    fn take<'a>(b: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
        let (a, rest) = b.split_at_checked(n)?;
        *b = rest;
        Some(a)
    }
    fn count(b: &mut &[u8]) -> Option<usize> {
        Some(u32::from_le_bytes(take(b, 4)?.try_into().ok()?) as usize)
    }
    /// The kind of the shape that starts here: 3 a polygon, 6 several.
    fn kind(b: &mut &[u8]) -> Option<usize> {
        (take(b, 1)? == [1]).then(|| count(b))?
    }
    fn polygon(b: &mut &[u8]) -> Option<Vec<(f64, f64)>> {
        let mut outer = Vec::new();
        for ring in 0..count(b)? {
            let n = count(b)?;
            let points = take(b, n.checked_mul(16)?)?;
            if ring == 0 {
                let at = |p: &[u8]| Some(f64::from_le_bytes(p.try_into().ok()?));
                outer = points.chunks_exact(16).map(|p| Some((at(&p[8..])?, at(&p[..8])?))).collect::<Option<_>>()?;
            }
        }
        Some(outer)
    }
    let b = &mut &wkb[..];
    match kind(b)? {
        3 => Some(vec![polygon(b)?]),
        6 => (0..count(b)?).map(|_| (kind(b)? == 3).then(|| polygon(b))?).collect(),
        _ => None,
    }
}

type Ring = [(i32, i32)];

/// The edges of a ring, its last point joined to its first.
fn edges(ring: &Ring) -> impl Iterator<Item = ((i32, i32), (i32, i32))> + '_ {
    (0..ring.len()).map(|i| (ring[i], ring[(i + 1) % ring.len()]))
}

/// Where the row at `lat` meets a ring's edges: the longitudes, ascending.
fn meets(ring: &Ring, lat: f64) -> Vec<f64> {
    let mut at: Vec<f64> = edges(ring)
        .map(|(a, b)| ((a.0 as f64, a.1 as f64), (b.0 as f64, b.1 as f64)))
        .filter(|(a, b)| (a.0 > lat) != (b.0 > lat))
        .map(|(a, b)| a.1 + (lat - a.0) / (b.0 - a.0) * (b.1 - a.1))
        .collect();
    at.sort_by(f64::total_cmp);
    at
}

/// A point inside a ring: the middle of its widest stretch along the row through the middle of its box.
/// None for a ring without an inside.
pub(super) fn inner_point(ring: &Ring) -> Option<(f64, f64)> {
    let (low, high) = (ring.iter().map(|p| p.0).min()?, ring.iter().map(|p| p.0).max()?);
    // Half way between two whole numbers: never through a corner.
    let lat = ((low as i64 + high as i64) / 2) as f64 + 0.5;
    let at = meets(ring, lat);
    let widest = at.chunks_exact(2).max_by(|a, b| (a[1] - a[0]).total_cmp(&(b[1] - b[0])))?;
    Some((lat, (widest[0] + widest[1]) * 0.5))
}

pub(super) fn inside(ring: &Ring, (lat, lon): (f64, f64)) -> bool {
    meets(ring, lat).iter().filter(|x| **x < lon).count() % 2 == 1
}

/// Do two buildings cover any of the same ground? One lies in the other, or their walls cross.
fn overlap(a: &Ring, b: &Ring) -> bool {
    let turn = |p: (i32, i32), q: (i32, i32), r: (i32, i32)| ((q.0 as i64 - p.0 as i64) * (r.1 as i64 - p.1 as i64) - (q.1 as i64 - p.1 as i64) * (r.0 as i64 - p.0 as i64)).signum();
    inner_point(b).is_some_and(|p| inside(a, p))
        || inner_point(a).is_some_and(|p| inside(b, p))
        || edges(a).any(|(p, q)| edges(b).any(|(r, s)| turn(p, q, r) * turn(p, q, s) < 0 && turn(r, s, p) * turn(r, s, q) < 0))
}

/// Of `houses`, those that share no ground with a building of `known`, nor with a house taken before
/// them. Also how many fell to the first and how many to the second.
pub(super) fn lacking(houses: Vec<Building>, known: &[Building]) -> (Vec<Building>, usize, usize) {
    fn cells(ring: &Ring) -> impl Iterator<Item = (i32, i32)> {
        let span = |of: fn(&(i32, i32)) -> i32| (ring.iter().map(of).min().unwrap_or(0).div_euclid(CELL_E7), ring.iter().map(of).max().unwrap_or(0).div_euclid(CELL_E7));
        let (lat, lon) = (span(|p| p.0), span(|p| p.1));
        (lat.0..=lat.1).flat_map(move |y| (lon.0..=lon.1).map(move |x| (y, x)))
    }
    let mut standing: HashMap<(i32, i32), Vec<(bool, u32)>> = HashMap::new();
    for (i, b) in known.iter().enumerate() {
        for c in cells(&b.ring) {
            standing.entry(c).or_default().push((true, i as u32));
        }
    }
    let (mut out, mut on_known, mut on_new): (Vec<Building>, _, _) = (Vec::new(), 0, 0);
    for h in houses {
        let on = |old: bool| {
            let of = if old { known } else { &out[..] };
            cells(&h.ring).any(|c| standing.get(&c).into_iter().flatten().any(|(o, i)| *o == old && overlap(&h.ring, &of[*i as usize].ring)))
        };
        if on(true) {
            on_known += 1;
        } else if on(false) {
            on_new += 1;
        } else {
            for c in cells(&h.ring) {
                standing.entry(c).or_default().push((false, out.len() as u32));
            }
            out.push(h);
        }
    }
    (out, on_known, on_new)
}

#[cfg(test)]
mod tests {
    use super::super::parquet::write;
    use super::*;

    /// A house `size` wide with its south west corner at (lat, lon), in 1e-7 degrees from 47 N, 119 W.
    fn house(lat: i32, lon: i32, size: i32) -> Building {
        let (la, lo) = (470_000_000 + lat, -1_190_000_000 + lon);
        Building { id: 0, height_m: 0.0, min_height_m: 0.0, levels: 0, ring: vec![(la, lo), (la, lo + size), (la + size, lo + size), (la + size, lo)] }
    }

    fn wkb(rings: &[&Building]) -> Vec<u8> {
        let mut b = vec![1, 3, 0, 0, 0];
        b.extend((rings.len() as u32).to_le_bytes());
        for r in rings {
            b.extend((r.ring.len() as u32 + 1).to_le_bytes());
            for p in r.ring.iter().chain(r.ring.first()) {
                b.extend((p.1 as f64 * 1e-7).to_le_bytes());
                b.extend((p.0 as f64 * 1e-7).to_le_bytes());
            }
        }
        b
    }

    /// OpenStreetMap wins: a house on a building it has is not added, wherever the two overlap; one that
    /// only stands beside it is. And no house is added twice.
    #[test]
    fn only_what_openstreetmap_lacks() {
        let osm = [house(0, 0, 1000), house(50_000, 0, 9000)];
        let u = Building { ring: [(0, 0), (0, 900), (900, 900), (900, 600), (300, 600), (300, 300), (900, 300), (900, 0)].map(|p| (470_100_000 + p.0, -1_190_000_000 + p.1)).to_vec(), ..house(0, 0, 1) };
        let cases = [
            ("the same shape", house(0, 0, 1000), false),
            ("a corner over it", house(900, 900, 1000), false),
            ("inside a bigger one", house(52_000, 2000, 500), false),
            ("around it", house(-500, -500, 3000), false),
            ("beside it", house(0, 1010, 1000), true),
            ("far away", house(900_000, 900_000, 1000), true),
            ("the last one again", house(900_100, 900_100, 1000), false),
            ("a U", u, true),
            ("in the U's mouth", house(100_400, 400, 100), true),
            ("across the U's arm", house(100_400, 500, 200), false),
        ];
        let (out, on_known, on_new) = lacking(cases.iter().map(|c| c.1.clone()).collect(), &osm);
        let want: Vec<_> = cases.iter().filter(|c| c.2).map(|c| c.0).collect();
        let got: Vec<_> = cases.iter().filter(|c| out.contains(&c.1)).map(|c| c.0).collect();
        assert_eq!(got, want);
        assert_eq!((on_known, on_new), (4, 2));
    }

    /// A fetched folder: the houses in the box, with their heights; none under the ground, a courtyard
    /// closed as for OpenStreetMap's, each part of a shape of several on its own.
    #[test]
    fn a_fetched_folder_is_read() {
        let (a, b, c, d) = (house(0, 0, 1000), house(5000, 0, 1000), house(9000, 0, 800), house(9000, 5000, 700));
        let yard = house(300, 300, 200);
        let mut several = vec![1, 6, 0, 0, 0, 2, 0, 0, 0];
        several.extend(wkb(&[&c]));
        several.extend(wkb(&[&d]));
        let far = house(9_000_000, 0, 1000);
        let bytes = |v: Vec<u8>| Some(Value::Bytes(v.into()));
        let num = |v: f64| Some(Value::Num(v));
        let columns = [
            ("geometry", Kind::Bytes, vec![bytes(wkb(&[&a, &yard])), bytes(wkb(&[&b])), bytes(several), bytes(wkb(&[&far])), bytes(wkb(&[&a]))]),
            ("height", Kind::Double, vec![num(4.5), None, None, None, num(3.0)]),
            ("min_height", Kind::Double, vec![num(9.0), None, None, None, None]),
            ("num_floors", Kind::Int32, vec![None, num(2.0), None, None, None]),
            ("is_underground", Kind::Bool, vec![None, num(0.0), None, None, num(1.0)]),
        ];
        let tmp = humanity_core::test_temp::dir("overture");
        let (mut data, mut list) = (Vec::new(), Vec::new());
        for (i, (name, kind, values)) in columns.iter().enumerate() {
            let chunk = write::column(values, *kind, i % 2 == 0 && *kind != Kind::Bool);
            list.push(format!(r#"{{"name":"{name}","start":0,"bytes":{},"at":{}}}"#, chunk.len(), data.len()));
            data.extend(chunk);
        }
        let index = |licence: &str| format!(r#"{{"release":"2026-12-16.0","licence":"{licence}","blocks":[{{"file":"one.bin","rows":5,"bbox":[-119,47,-118.9,48],"columns":[{}]}}]}}"#, list.join(","));
        assert!(Overture::open(tmp.path()).unwrap().is_none(), "nothing fetched yet");
        std::fs::write(tmp.path().join("one.bin"), &data).unwrap();
        std::fs::write(tmp.path().join("index.json"), index("ODbL-1.0")).unwrap();
        let o = Overture::open(tmp.path()).unwrap().unwrap();
        assert_eq!(o.release(), "2026-12-16.0");
        let near = Box2 { s: 46.9, n: 47.1, w: -119.1, e: -118.9 };
        let got = o.buildings(&near, 2).unwrap();
        let want = [Building { height_m: 4.5, ..a }, Building { height_m: 6.0, levels: 2, ..b }, c, d];
        assert_eq!(got, want);
        assert!(o.buildings(&Box2 { s: 10.0, n: 11.0, ..near }, 1).unwrap().is_empty(), "no block there");
        std::fs::write(tmp.path().join("one.bin"), &data[..data.len() - 1]).unwrap();
        assert!(o.buildings(&near, 1).unwrap_err().contains("is_underground is not whole"));
        std::fs::write(tmp.path().join("index.json"), index("CC-BY-NC-4.0")).unwrap();
        assert!(Overture::open(tmp.path()).err().is_some_and(|e| e.contains("not ODbL-1.0")), "another licence may not share the layer");
    }
}
