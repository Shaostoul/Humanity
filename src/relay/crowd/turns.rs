//! Whose turn it is with the workers: a beat's people are looked at a few at a time, and between two such pieces of one stretch
//! every other stretch that waits has a piece of its own done. So a square with a thousand people in it takes the workers no
//! longer from the street beside it than those few people take.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use tokio::sync::Semaphore;

use super::beat::{Beat, Scratch};
use super::{held, Crowd, Stretch};

/// One piece of work.
pub enum Turn {
    /// Begin a stretch's beat: copy where everybody near it is.
    Begin { stretch: Arc<Stretch>, nth: u64, asked: Option<Instant> },
    /// Look at the people in this piece of it.
    Piece(Arc<Beat>, usize),
}

pub struct Turns {
    waiting: Mutex<VecDeque<Turn>>,
    /// One for each piece of work that waits.
    pieces: Semaphore,
}

impl Default for Turns {
    fn default() -> Self {
        Turns { waiting: Default::default(), pieces: Semaphore::new(0) }
    }
}

impl Turns {
    pub fn begins(&self, stretch: Arc<Stretch>, nth: u64, asked: Option<Instant>) {
        held(&self.waiting).push_back(Turn::Begin { stretch, nth, asked });
        self.pieces.add_permits(1);
    }

    pub fn goes_on(&self, beat: Beat) {
        let pieces = beat.pieces();
        held(&self.waiting).push_back(Turn::Piece(Arc::new(beat), 0));
        self.pieces.add_permits(pieces);
    }

    /// The next piece of work, the stretches in turn.
    pub fn next(&self) -> Option<Turn> {
        let mut waiting = held(&self.waiting);
        let turn = waiting.pop_front()?;
        if let Turn::Piece(beat, nth) = &turn {
            if nth + 1 < beat.pieces() {
                waiting.push_back(Turn::Piece(beat.clone(), nth + 1));
            }
        }
        Some(turn)
    }
}

impl Crowd {
    /// Do the next piece of work. False when none waits.
    pub(super) fn takes_a_turn(&self, scratch: &mut Scratch) -> bool {
        match self.turns.next() {
            Some(Turn::Begin { stretch, nth, asked }) => {
                if let Some(beat) = Beat::of(self, stretch, nth, asked) {
                    self.turns.goes_on(beat);
                }
                true
            }
            Some(Turn::Piece(beat, nth)) => {
                beat.looks_at(self, nth, scratch);
                true
            }
            None => false,
        }
    }

    /// A beat of every stretch, done here and now (the tests').
    #[cfg(test)]
    pub fn beats_now(&self) {
        self.beat();
        let mut scratch = Scratch::default();
        while self.takes_a_turn(&mut scratch) {
            self.turns.pieces.try_acquire().expect("a piece of work is counted").forget();
        }
    }
}

/// One worker, for as long as the relay runs. A piece of work that fails ends neither it nor anybody's walking: the stretch
/// goes on with its next beat.
pub async fn works(crowd: Arc<Crowd>) {
    loop {
        let shift = crowd.clone();
        let done = tokio::spawn(async move {
            let mut scratch = Scratch::default();
            while let Ok(piece) = shift.turns.pieces.acquire().await {
                piece.forget();
                shift.takes_a_turn(&mut scratch);
                // Whatever else waits for this core has it now: a connection's words, a private message.
                tokio::task::yield_now().await;
            }
        });
        match done.await {
            Err(e) if e.is_panic() => tracing::error!("Game: a piece of a beat failed ({e}); the next one goes on"),
            _ => return,
        }
    }
}
