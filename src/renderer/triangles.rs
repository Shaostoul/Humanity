//! WHOSE THE TRIANGLES ARE (2026-12-26): a dev tool. The showcase's `triangles` "1" makes the next picture say in the log, once, how
//! many triangles the main scene and each kind of shadow map are sent, by the kind of thing and with the heaviest named. A cost on the
//! graphics card that no switch of the shading moves is most often this.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU8, Ordering};

/// Who still owes an answer: the main scene, the shadow maps.
static ASKED: AtomicU8 = AtomicU8::new(0);
pub(super) const SCENE: u8 = 1;
pub(super) const SHADOWS: u8 = 2;

#[cfg(feature = "native")]
pub(crate) fn ask() {
    ASKED.store(SCENE | SHADOWS, Ordering::Relaxed);
}

/// Whether `who` is asked, which it is once.
pub(super) fn asked(who: u8) -> bool {
    ASKED.load(Ordering::Relaxed) & who != 0 && ASKED.fetch_and(!who, Ordering::Relaxed) & who != 0
}

/// Triangles and draws, by kind and by thing.
#[derive(Default)]
pub(super) struct Tally {
    kinds: BTreeMap<String, (u64, u32)>,
    things: BTreeMap<String, (u64, u32)>,
}

impl Tally {
    /// `n` triangles more of `kind`, in one draw, from the thing called `thing`.
    pub(super) fn add(&mut self, kind: &str, thing: String, n: u64) {
        for (book, name) in [(&mut self.kinds, kind.to_string()), (&mut self.things, thing)] {
            let sum = book.entry(name).or_default();
            *sum = (sum.0 + n, sum.1 + 1);
        }
    }

    /// "31.4 M in 2462: ship 12.0 M in 800, ...; the heaviest: ..."
    pub(super) fn said(&self) -> String {
        let row = |book: &BTreeMap<String, (u64, u32)>, most: usize| {
            let mut of: Vec<_> = book.iter().collect();
            of.sort_by_key(|(name, (n, _))| (std::cmp::Reverse(*n), (*name).clone()));
            of.into_iter().take(most).map(|(name, (n, draws))| format!("{name} {:.2} M in {draws}", *n as f64 / 1.0e6)).collect::<Vec<_>>().join(", ")
        };
        let (n, draws) = self.kinds.values().fold((0, 0), |s, k| (s.0 + k.0, s.1 + k.1));
        format!("{:.2} M in {draws}: {}; the heaviest: {}", n as f64 / 1.0e6, row(&self.kinds, 40), row(&self.things, 24))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_heaviest_come_first() {
        let mut t = Tally::default();
        t.add("leaves", "mesh 3".into(), 1_000_000);
        t.add("ship", "mesh 1".into(), 1_500_000);
        t.add("leaves", "mesh 3".into(), 1_000_000);
        assert_eq!(t.said(), "3.50 M in 3: leaves 2.00 M in 2, ship 1.50 M in 1; the heaviest: mesh 3 2.00 M in 2, mesh 1 1.50 M in 1");
    }
}
