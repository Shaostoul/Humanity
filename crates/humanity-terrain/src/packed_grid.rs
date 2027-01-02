//! The planets' grids as the app ships them: packed without loss.
//!
//! Earth's heights and the four worlds' colours are 134 MB of plain numbers. Packed like this they are 57,
//! where a zip of the plain files is 97 (2027-01-01, for a smaller download,
//! docs/design/downloadable-packs.md section 7), and nothing is lost: [`read`] gives back the very bytes of the plain
//! `HOSHGT1` or `HOSALB1` file, which [`super::planet_heightmap`] and [`super::planet_albedo`] then read.
//! A plain file is given back as it is, so a modder's own grid needs no packing.
//!
//! The format ("HOSPAK1") and its writer are at the top of scripts/planet-grid.js: every number is what its
//! neighbours foretell (the "median" way of JPEG-LS) and a small rest, and the rests are zipped. Keep the
//! two in step; the tests below hold both to the same bytes.

use std::path::Path;

/// The first bytes of a packed grid.
const PACKED_MAGIC: &[u8; 7] = b"HOSPAK1";

/// The plain bytes of the grid in `path`, packed or not.
pub fn read(path: &Path) -> Result<Vec<u8>, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    unpack(bytes)
}

/// The plain grid out of a file's bytes; one that is not packed comes back as it is.
pub fn unpack(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    let Some(grid) = bytes.strip_prefix(PACKED_MAGIC) else { return Ok(bytes) };
    // How long the plain file's own header is, and how many bytes each of its numbers or colours takes.
    let (head, each) = match grid.get(..7) {
        Some(m) if m == super::planet_heightmap::HEIGHTMAP_MAGIC => (super::planet_heightmap::HEADER_LEN, 2),
        Some(m) if m == super::planet_albedo::ALBEDO_MAGIC => (super::planet_albedo::HEADER_LEN, 3),
        _ => return Err("a packed planet grid that holds neither heights nor colours".to_string()),
    };
    if grid.len() < head {
        return Err("a packed planet grid cut off in its header".to_string());
    }
    let (header, stream) = grid.split_at(head);
    let size = |o: usize| u32::from_le_bytes([header[o], header[o + 1], header[o + 2], header[o + 3]]) as usize;
    let (w, h) = (size(7), size(11));
    let n = w.checked_mul(h).filter(|n| *n > 0).ok_or_else(|| format!("a packed planet grid of {w}x{h}"))?;
    let want = n.checked_mul(each).ok_or_else(|| format!("a packed planet grid of {w}x{h}"))?;
    let rest = miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(stream, want)
        .map_err(|e| format!("a packed planet grid does not unpack: {e}"))?;
    if rest.len() != want {
        return Err(format!("a packed planet grid of {w}x{h} holds {} bytes, expected {want}", rest.len()));
    }

    let mut out = Vec::with_capacity(head + want);
    out.extend_from_slice(header);
    if each == 2 {
        let (low, high) = rest.split_at(n);
        for v in grown(w, n, 0xffff, |i| i32::from(low[i]) | i32::from(high[i]) << 8) {
            out.extend_from_slice(&v.to_le_bytes());
        }
    } else {
        // Red and blue are kept less green: most of a planet is near grey, so little is left of them.
        let [red, green, blue] = [0, 1, 2].map(|c| grown(w, n, 0xff, |i| i32::from(rest[c * n + i])));
        for i in 0..n {
            let g = green[i];
            out.extend_from_slice(&[red[i].wrapping_add(g) as u8, g as u8, blue[i].wrapping_add(g) as u8]);
        }
    }
    Ok(out)
}

/// `n` numbers in rows of `w`, each what its neighbours foretell and its rest, wrapped to `mask`.
fn grown(w: usize, n: usize, mask: i32, rest: impl Fn(usize) -> i32) -> Vec<u16> {
    let mut v = vec![0u16; n];
    for i in 0..n {
        let (first_row, first_column) = (i < w, i % w == 0);
        // The first row knows only what is to its left, the first column only what is above it.
        let foretold = match (first_row, first_column) {
            (true, true) => 0,
            (true, false) => i32::from(v[i - 1]),
            (false, true) => i32::from(v[i - w]),
            (false, false) => {
                let (left, above, corner) = (i32::from(v[i - 1]), i32::from(v[i - w]), i32::from(v[i - w - 1]));
                // The one the slope says, held between the two.
                (left + above - corner).clamp(left.min(above), left.max(above))
            }
        };
        let z = rest(i);
        // 0, 1, 2, 3, 4 stand for 0, -1, 1, -2, 2.
        v[i] = ((foretold + ((z >> 1) ^ -(z & 1))) & mask) as u16;
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two small grids with the widest jumps there are, packed by scripts/planet-grid.js (its own test
    /// holds the same bytes): heights 0, 65535, 300 / 7, 7, 40000, and six colours.
    const HEIGHTS: [u8; 35] = [
        72, 79, 83, 72, 71, 84, 49, 3, 0, 0, 0, 2, 0, 0, 0, 0, 0, 200, 194, 0, 0, 97, 68, 0, 0, 255, 255, 44, 1, 7, 0, 7, 0, 64, 156,
    ];
    const HEIGHTS_PACKED: [u8; 50] = [
        72, 79, 83, 80, 65, 75, 49, 72, 79, 83, 72, 71, 84, 49, 3, 0, 0, 0, 2, 0, 0, 0, 0, 0, 200, 194, 0, 0, 97, 68, 120, 218, 99, 96,
        140, 226, 19, 232, 101, 96, 96, 98, 96, 56, 14, 0, 9, 67, 1, 208,
    ];
    const COLOURS: [u8; 33] = [
        72, 79, 83, 65, 76, 66, 49, 3, 0, 0, 0, 2, 0, 0, 0, 10, 20, 30, 255, 0, 128, 0, 255, 1, 10, 20, 30, 200, 201, 202, 0, 0, 0,
    ];
    const COLOURS_PACKED: [u8; 48] = [
        72, 79, 83, 80, 65, 75, 49, 72, 79, 83, 65, 76, 66, 49, 3, 0, 0, 0, 2, 0, 0, 0, 120, 218, 19, 22, 98, 97, 96, 96, 212, 80, 103,
        100, 200, 101, 18, 121, 243, 155, 225, 47, 35, 0, 20, 239, 3, 227,
    ];

    #[test]
    fn a_packed_grid_comes_back_byte_for_byte() {
        assert_eq!(unpack(HEIGHTS_PACKED.to_vec()).unwrap(), HEIGHTS);
        assert_eq!(unpack(COLOURS_PACKED.to_vec()).unwrap(), COLOURS);
        // A plain grid, a modder's own, is left as it is.
        assert_eq!(unpack(HEIGHTS.to_vec()).unwrap(), HEIGHTS);
    }

    /// A file cut off or changed anywhere is an error or other numbers, never a panic.
    #[test]
    fn a_damaged_packed_grid_never_panics() {
        for good in [&HEIGHTS_PACKED[..], &COLOURS_PACKED[..]] {
            for cut in PACKED_MAGIC.len()..good.len() {
                assert!(unpack(good[..cut].to_vec()).is_err(), "cut at {cut}");
            }
            for at in PACKED_MAGIC.len()..good.len() {
                for with in [0u8, 1, 127, 255] {
                    let mut bad = good.to_vec();
                    bad[at] = with;
                    let _ = unpack(bad);
                }
            }
        }
    }

    /// The five grids the app ships are the ones that were packed on 2027-01-01, byte for byte: how long
    /// each plain file was, and its FNV-1a sum. A grid built anew gets its new line here
    /// (`node scripts/planet-grid.js unpack <file> <plain>` gives the plain bytes).
    #[test]
    fn the_shipped_grids_are_what_was_packed() {
        let planets = Path::new(env!("HUMANITY_REPO_ROOT")).join("data/planets");
        for (file, len, sum) in [
            ("earth_heightmap.bin", 51_840_023, 0x449c_c75f_u32),
            ("earth_albedo.bin", 25_165_839, 0x3067_b46b),
            ("mars_albedo.bin", 25_165_839, 0x92f7_3f40),
            ("moon_albedo.bin", 25_165_839, 0xf506_8788),
            ("pluto_albedo.bin", 6_291_471, 0x25e8_691e),
        ] {
            let path = planets.join(file);
            let on_disk = std::fs::metadata(&path).expect("the grid ships").len();
            let plain = read(&path).expect("it unpacks");
            assert!(on_disk * 17 < plain.len() as u64 * 10, "{file} ships packed: node scripts/planet-grid.js pack data/planets/{file}");
            assert_eq!(plain.len(), len, "{file}");
            let now = plain.iter().fold(0x811c_9dc5_u32, |h, b| (h ^ u32::from(*b)).wrapping_mul(16_777_619));
            assert_eq!(now, sum, "{file} holds other numbers");
        }
    }
}
