//! The stored pieces of moving water (`data/water/pieces/*.water`): splashes and stretches of a jet that were
//! worked out once in full by scripts/bake-water.js. scripts/water/store.js says what a file holds; its bits go to the
//! graphics card as they are (assets/shaders/moving_water/20-fly.wgsl).

use std::collections::BTreeMap;
use std::path::Path;

/// The folder, under the data folder.
pub const DIR: &str = "water/pieces";
/// A file's first bytes, its head and one bit, in bytes.
const MARK: &[u8; 4] = b"HWP2";
const HEAD: usize = 28;
pub const BIT: usize = 28;

/// One piece, as the list of all of them knows it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Piece {
    /// Its first bit among all the pieces', and how many it has.
    pub first: u32,
    pub count: u32,
    /// How long it lasts, seconds.
    pub lasts_s: f32,
    /// How wide the water that made it was, metres, and how fast.
    pub size_m: f32,
    pub speed_m_s: f32,
    /// How long until the next part of the same landing begins; 0 when it stands alone.
    pub every_s: f32,
    /// How big one of its bits is as a ball, metres: the middle one.
    pub ball_m: f32,
    /// How long a stretch of a jet is, metres; 0 for a splash.
    pub tall_m: f32,
}

/// Every piece there is, their bits one after the other.
#[derive(Clone, Debug, Default)]
pub struct Pieces {
    pub named: BTreeMap<String, Piece>,
    pub bits: Vec<u8>,
}

/// A half-precision number (IEEE 754 binary16).
fn half(b: &[u8]) -> f32 {
    let h = u16::from_le_bytes([b[0], b[1]]);
    let (sign, e, m) = (if h & 0x8000 == 0 { 1.0 } else { -1.0 }, i32::from(h >> 10 & 31), f32::from(h & 1023));
    sign * if e == 0 { m * 2f32.powi(-24) } else { (1.0 + m / 1024.0) * 2f32.powi(e - 15) }
}

impl Pieces {
    /// Add one file's bytes under `name`.
    fn add(&mut self, name: &str, file: &[u8]) -> Result<(), String> {
        if file.len() < HEAD || &file[..4] != MARK {
            return Err("it is not a piece of water".into());
        }
        let whole = |at: usize| u32::from_le_bytes(file[at..at + 4].try_into().unwrap_or_default());
        let count = whole(4);
        let bits = &file[HEAD..];
        if bits.len() != count as usize * BIT || count == 0 {
            return Err(format!("it says {count} bits and holds {}", bits.len() as f32 / BIT as f32));
        }
        let mut balls: Vec<f32> = bits.chunks_exact(BIT).step_by(1 + count as usize / 500).map(|b| half(&b[22..24])).collect();
        balls.sort_by(f32::total_cmp);
        let lags = bits.chunks_exact(BIT).map(|b| half(&b[26..28])).fold((0.0f32, 0.0f32), |(lo, hi), v| (lo.min(v), hi.max(v)));
        let piece = Piece {
            first: (self.bits.len() / BIT) as u32,
            count,
            lasts_s: f32::from_bits(whole(12)),
            size_m: f32::from_bits(whole(16)),
            speed_m_s: f32::from_bits(whole(20)),
            every_s: f32::from_bits(whole(24)),
            ball_m: balls[balls.len() / 2],
            tall_m: lags.1 - lags.0,
        };
        if ![piece.lasts_s, piece.size_m, piece.ball_m].iter().all(|v| v.is_finite() && *v > 0.0) {
            return Err("its head holds no numbers".into());
        }
        self.bits.extend_from_slice(bits);
        self.named.insert(name.to_string(), piece);
        Ok(())
    }

    /// All of the folder's, in the order of their names. What does not read is left out and the log says why.
    pub fn read(data_dir: &Path) -> Self {
        let mut out = Self::default();
        let dir = data_dir.join(DIR);
        let mut files: Vec<_> = std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "water")).collect();
        files.sort();
        for f in &files {
            let name = f.file_stem().unwrap_or_default().to_string_lossy();
            if let Err(e) = std::fs::read(f).map_err(|e| e.to_string()).and_then(|b| out.add(&name, &b)) {
                log::error!("{} is not used: {e}", f.display());
            }
        }
        if files.is_empty() {
            log::error!("there are no pieces of moving water in {}: fountains have no splashes (scripts/bake-water.js makes them)", dir.display());
        }
        out
    }

    /// The pieces a list of names means: a name, or the front of several ("stream" is stream_1, stream_2 and on).
    pub fn meant(&self, names: &[String]) -> Vec<String> {
        let of = |n: &String| self.named.keys().filter(|k| *k == n || k.strip_prefix(n.as_str()).is_some_and(|r| r.starts_with('_'))).cloned().collect::<Vec<_>>();
        names.iter().flat_map(of).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> Pieces {
        Pieces::read(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data"))
    }

    #[test]
    fn every_stored_piece_reads_and_holds_flights_that_can_be() {
        let all = shipped();
        for kind in ["jet", "crown", "drop"] {
            assert!(all.meant(&[kind.into()]).len() >= 2, "there is no choice of {kind}s");
        }
        for (name, p) in &all.named {
            for b in all.bits[p.first as usize * BIT..][..p.count as usize * BIT].chunks_exact(BIT) {
                let v: Vec<f32> = b.chunks_exact(2).map(half).collect();
                assert!(v[0] >= -0.001, "{name}: a bit begins {} s in", v[0]);
                assert!(v[1] > 0.0 && v[0] + v[1] <= p.lasts_s + 0.01, "{name}: a bit lasts {} s", v[1]);
                assert!(v[2..5].iter().all(|x| x.abs() < 1.0), "{name}: a bit starts at {:?}", &v[2..5]);
                assert!(v[5..8].iter().all(|x| x.abs() < 30.0), "{name}: a bit goes {:?}", &v[5..8]);
                // (`MOST_BALL_M` in scripts/water/store.js, as a half-precision number.)
                assert!((1.0e-4..=0.01201).contains(&v[11]), "{name}: a ball of {} m", v[11]);
                // Water that has run together into one drop is nought apart.
                assert!((0.0..=0.0161).contains(&v[12]) && v[13].abs() < 0.4, "{name}: near {}, lag {}", v[12], v[13]);
            }
            assert!((5.0e-4..0.012).contains(&p.ball_m), "{name}: its balls are {} m", p.ball_m);
            assert!(if name.starts_with("jet") { (0.3..0.5).contains(&p.tall_m) } else { p.tall_m == 0.0 }, "{name} is {} m long", p.tall_m);
        }
    }

    #[test]
    fn a_name_may_stand_for_all_its_parts() {
        let all = shipped();
        let jets = all.meant(&["jet".into()]);
        assert!(jets.len() >= 4 && jets.iter().all(|j| j.starts_with("jet_")), "{jets:?}");
        assert_eq!(all.meant(&["jet_1".into(), "no such".into()]), ["jet_1"]);
    }

    #[test]
    fn a_file_that_is_no_piece_says_so() {
        let mut all = Pieces::default();
        assert!(all.add("a", b"something else, and long enough").unwrap_err().contains("not a piece"));
        let mut cut = [&MARK[..], &3u32.to_le_bytes(), &[0; 20], &[0; 60]].concat();
        assert!(all.add("b", &cut).unwrap_err().contains("3 bits"));
        cut.resize(HEAD + 3 * BIT, 0);
        assert!(all.add("c", &cut).unwrap_err().contains("no numbers"));
        assert!(all.named.is_empty() && all.bits.is_empty());
    }
}
