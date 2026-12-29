//! WHICH OF TWO SETS OF NUMBERS AN EFFECT USES (2026-12-26). Every effect's file has two: `Real`, as it would be, and `Show`, bigger and
//! livelier than that, which is what everybody sees first.

use serde::Deserialize;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub enum Uses {
    Real,
    #[default]
    Show,
}
