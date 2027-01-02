//! THE PIECES THAT STAND ON THE SHIP, as the relay holds them (shared_build.rs `PieceBook`): by frame and then by number, as they are
//! sent, and found at once by their number or by who built them. Until 2027-01-01 both were looked for among every piece on the ship, at
//! each build and each take-down, which was nothing with the 4,096 pieces a ship could hold, and would keep the whole world waiting with the
//! hundreds of thousands it has room for now.

use crate::relay::storage::StoredPiece;
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Default)]
pub struct StandingPieces {
    by_frame: BTreeMap<String, BTreeMap<u64, StoredPiece>>,
    /// The frame each stands in.
    frame_of: HashMap<u64, String>,
    /// The numbers of what each builder keeps, by their id as plots are held under it.
    of_builder: HashMap<String, BTreeSet<u64>>,
}

impl StandingPieces {
    /// `piece` stands from now on, in the place of the one with its number.
    pub fn stand(&mut self, piece: StoredPiece) {
        self.take(piece.piece_id);
        self.frame_of.insert(piece.piece_id, piece.frame.clone());
        self.of_builder.entry(piece.owner_did.clone()).or_default().insert(piece.piece_id);
        self.by_frame.entry(piece.frame.clone()).or_default().insert(piece.piece_id, piece);
    }

    /// The piece with this number stands no more.
    pub fn take(&mut self, piece_id: u64) -> Option<StoredPiece> {
        let frame = self.frame_of.remove(&piece_id)?;
        let there = self.by_frame.get_mut(&frame)?;
        let piece = there.remove(&piece_id)?;
        if there.is_empty() {
            self.by_frame.remove(&frame);
        }
        let theirs = self.of_builder.get_mut(&piece.owner_did)?;
        theirs.remove(&piece_id);
        if theirs.is_empty() {
            self.of_builder.remove(&piece.owner_did);
        }
        Some(piece)
    }

    pub fn get(&self, piece_id: u64) -> Option<&StoredPiece> {
        self.by_frame.get(self.frame_of.get(&piece_id)?)?.get(&piece_id)
    }

    /// Those in `frame`, by number.
    pub fn in_frame(&self, frame: &str) -> impl Iterator<Item = &StoredPiece> {
        self.by_frame.get(frame).into_iter().flat_map(|f| f.values())
    }

    pub fn how_many_in(&self, frame: &str) -> usize {
        self.by_frame.get(frame).map_or(0, |f| f.len())
    }

    /// The numbers of the pieces `did` built, wherever they stand.
    pub fn of(&self, did: &str) -> Vec<u64> {
        self.of_builder.get(did).into_iter().flatten().copied().collect()
    }

    pub fn how_many_of(&self, did: &str) -> usize {
        self.of_builder.get(did).map_or(0, |p| p.len())
    }

    pub fn len(&self) -> usize {
        self.frame_of.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(piece_id: u64, frame: &str, by: &str) -> StoredPiece {
        StoredPiece {
            piece_id,
            world_id: "ship".into(),
            frame: frame.into(),
            blueprint_id: "wood_wall".into(),
            position: [piece_id as f32, 0.0, 0.0],
            rotation: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0; 3],
            owner_did: by.into(),
            placed_at_ms: 0,
        }
    }

    /// Whatever is built, moved and taken down, a piece is found by its frame, by its number and by its builder alike, and nothing is left
    /// behind of one that is gone.
    #[test]
    fn a_piece_is_found_all_three_ways_until_it_is_taken_down() {
        let mut all = StandingPieces::default();
        let numbers = |all: &StandingPieces, frame: &str| all.in_frame(frame).map(|p| p.piece_id).collect::<Vec<_>>();
        [piece(3, "a", "ann"), piece(1, "a", "bo"), piece(2, "b", "ann")].into_iter().for_each(|p| all.stand(p));
        assert_eq!((numbers(&all, "a"), numbers(&all, "b"), all.len()), (vec![1, 3], vec![2], 3));
        assert_eq!((all.of("ann"), all.how_many_of("bo"), all.how_many_in("a")), (vec![2, 3], 1, 2));
        // Ann's home moves: the same number stands in another frame.
        all.stand(piece(3, "c", "ann"));
        assert_eq!((numbers(&all, "a"), numbers(&all, "c"), all.len()), (vec![1], vec![3], 3));
        assert_eq!(all.get(3).map(|p| p.frame.as_str()), Some("c"));
        for id in all.of("ann") {
            assert_eq!(all.take(id).map(|p| p.piece_id), Some(id));
        }
        assert_eq!(all.take(2), None);
        assert_eq!((all.len(), all.how_many_of("ann"), all.get(2)), (1, 0, None));
        assert!(all.take(1).is_some());
        assert!(all.by_frame.is_empty() && all.frame_of.is_empty() && all.of_builder.is_empty(), "nothing is left behind");
    }
}
