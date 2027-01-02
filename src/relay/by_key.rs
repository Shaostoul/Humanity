//! Looking somebody up by their whole key. A key is 3,904 letters, and a table goes past every one of them each time it is asked: with 3,200
//! people aboard, the look once a second at who is still in the world took 25 ms, and nobody could join or build meanwhile (2027-01-01). So a
//! table of keys goes by the last 32 letters alone, which differ between any two people as the whole key does, and then compares
//! the whole key as always.

use std::collections::HashMap;
use std::hash::{BuildHasher, DefaultHasher, Hasher, RandomState};

/// Something for each of many people, by their whole key.
pub type ByKey<K, V> = HashMap<K, V, Ends>;

#[derive(Clone, Default)]
pub struct Ends(RandomState);

pub struct End(DefaultHasher);

impl BuildHasher for Ends {
    type Hasher = End;
    fn build_hasher(&self) -> End {
        End(self.0.build_hasher())
    }
}

impl Hasher for End {
    fn write(&mut self, bytes: &[u8]) {
        self.0.write(&bytes[bytes.len().saturating_sub(32)..]);
    }
    fn finish(&self) -> u64 {
        self.0.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two keys alike but for one letter, wherever it is, are two people; and a key is found by a copy of itself.
    #[test]
    fn two_keys_are_two_people() {
        let key = |at: usize| (0..3904).map(|i| if i == at { 'b' } else { 'a' }).collect::<String>();
        let mut all: ByKey<String, usize> = ByKey::default();
        for at in [0, 1000, 3903] {
            all.insert(key(at), at);
        }
        assert_eq!(all.len(), 3);
        for at in [0, 1000, 3903] {
            assert_eq!(all.get(key(at).as_str()), Some(&at));
        }
        assert_eq!(all.get(key(5).as_str()), None);
    }
}
