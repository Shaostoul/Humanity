//! A map whose keys are a few whole numbers: the cells of a grid, the two ends of a side. The standard library's guards against keys
//! that somebody chose to make it slow, and pays for that at every look-up; nobody chooses these, and a person's mesh asks a few
//! million times (2027-01-01: a click in the look editor waited for it).

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

pub(crate) type Map<K, V> = HashMap<K, V, BuildHasherDefault<Mix>>;

#[derive(Default)]
pub(crate) struct Mix(u64);

impl Mix {
    fn take(&mut self, n: u64) {
        self.0 = (self.0.rotate_left(5) ^ n).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

impl Hasher for Mix {
    fn write(&mut self, bytes: &[u8]) {
        for part in bytes.chunks(8) {
            let mut n = [0; 8];
            n[..part.len()].copy_from_slice(part);
            self.take(u64::from_le_bytes(n));
        }
    }

    fn write_u32(&mut self, n: u32) {
        self.take(n.into());
    }

    fn write_i32(&mut self, n: i32) {
        self.take(u64::from(n as u32));
    }

    fn write_u64(&mut self, n: u64) {
        self.take(n);
    }

    fn write_usize(&mut self, n: usize) {
        self.take(n as u64);
    }

    /// (The map goes by the low bits, and a product's are its poorest.)
    fn finish(&self) -> u64 {
        self.0.rotate_left(26)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::{BuildHasher, Hash};

    /// Cells side by side, and the sides of a mesh, fall into places of their own: hardly more of them together than by chance.
    #[test]
    fn neighbours_do_not_fall_on_one_place() {
        fn worst<K: Hash>(keys: impl Iterator<Item = K>) -> usize {
            let mut places = vec![0usize; 1 << 15];
            let by = BuildHasherDefault::<Mix>::default();
            keys.for_each(|k| places[by.hash_one(k) as usize & ((1 << 15) - 1)] += 1);
            places.into_iter().max().unwrap_or(0)
        }
        let cells = (-15..15).flat_map(|x| (-15..15).flat_map(move |y| (-15..15).map(move |z| (x, y, z))));
        assert!(worst(cells) < 12, "27,000 cells in 32,768 places");
        assert!(worst((0..9000u32).flat_map(|a| [(a, a + 1), (a, a + 90), (a, a + 91)])) < 12, "27,000 sides in 32,768 places");
    }
}
