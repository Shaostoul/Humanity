//! The desktop and phone app's half of the sign-in puzzle (2026-11-27, docs/design/flood-defense.md):
//! when a busy server's `identify_challenge` carries a puzzle, the app solves it on a thread of its
//! own (never the frame's), keeps the signed sign-in response until the answer is found, then sends
//! both together. The connection (ws_client.rs) holds the job and polls it each frame; the card that
//! says what is happening, with Cancel, is gui/puzzle_card.rs. The rule itself is
//! humanity_protocol::puzzle, the one the relay checks with.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use humanity_protocol::puzzle::{self, Puzzle};

/// The puzzle a challenge carries (its seed is the challenge's nonce), or None when it asks for
/// none or asks for one out of range (the app then sends no answer, and the relay says why).
pub fn puzzle_of(challenge: &serde_json::Value) -> Option<Puzzle> {
    let p = challenge.get("puzzle").filter(|p| p.is_object())?;
    let bits = u8::try_from(p.get("bits")?.as_u64()?).ok()?;
    let parts = u8::try_from(p.get("parts")?.as_u64()?).ok()?;
    Puzzle::from_hex_seed(challenge.get("nonce")?.as_str()?, bits, parts)
}

/// This device's solving speed, tries a second, measured once (about 20 ms) for "About N seconds".
pub fn tries_per_second() -> f64 {
    static RATE: OnceLock<f64> = OnceLock::new();
    *RATE.get_or_init(|| {
        let p = Puzzle { seed: [0; 32], bits: 64, parts: 1 };
        let start = Instant::now();
        let mut tries = 0u32;
        while start.elapsed().as_millis() < 20 {
            for _ in 0..2_000 {
                let _ = puzzle::part_good(std::hint::black_box(&p), 0, tries);
                tries = tries.wrapping_add(1);
            }
        }
        (f64::from(tries) / start.elapsed().as_secs_f64()).max(1.0)
    })
}

/// A puzzle being solved for one sign-in.
pub struct PuzzleJob {
    /// The signed `identify_response`, sent with the answer once it is found.
    response: serde_json::Value,
    done: mpsc::Receiver<Option<Vec<u32>>>,
    stop: Arc<AtomicBool>,
    parts_done: Arc<AtomicU8>,
    parts: u8,
    /// About how long it takes on this device, in seconds.
    pub seconds: f64,
    started: Instant,
    /// Past this it stops by itself, solved or not ([`SOLVE_TIME_LIMIT`]).
    limit: std::time::Duration,
}

/// The longest any puzzle runs, Cancel or not: the relay takes an answer for 60 seconds
/// (flood.rs ANSWER_WITHIN), so a solve still running then is wasted, and a background
/// connection, which has no Cancel, never keeps a processor (a phone's battery) busy past it.
pub const SOLVE_TIME_LIMIT: std::time::Duration = std::time::Duration::from_secs(60);

/// What a poll found.
#[derive(Debug, PartialEq)]
pub enum Polled {
    /// Still working.
    Working,
    /// Found: the response to send, the answer in it.
    Ready(String),
    /// Stopped (Cancel) or its thread ended without an answer.
    Stopped,
}

impl PuzzleJob {
    /// Start solving `p` on a thread of its own; `response` is the signed sign-in response.
    pub fn start(p: Puzzle, response: serde_json::Value) -> PuzzleJob {
        Self::start_with_limit(p, response, SOLVE_TIME_LIMIT)
    }

    /// [`Self::start`] with its own time limit (tests).
    pub fn start_with_limit(p: Puzzle, response: serde_json::Value, limit: std::time::Duration) -> PuzzleJob {
        let (tx, done) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let parts_done = Arc::new(AtomicU8::new(0));
        let seconds = p.expected_tries() / tries_per_second();
        let (stop_t, parts_t) = (stop.clone(), parts_done.clone());
        let spawned = std::thread::Builder::new().name("sign-in puzzle".into()).spawn(move || {
            let answer = puzzle::solve(&p, || stop_t.load(Ordering::Relaxed), |n| parts_t.store(n, Ordering::Relaxed));
            let _ = tx.send(answer);
            // A program that sleeps between events (the base service) polls the answer now.
            crate::net::ws_client::wake();
        });
        if spawned.is_err() {
            log::warn!("the sign-in puzzle's thread could not start");
        }
        PuzzleJob { response, done, stop, parts_done, parts: p.parts, seconds, started: Instant::now(), limit }
    }

    /// How far along it is, 0 to 1 (by parts done).
    pub fn progress(&self) -> f32 {
        f32::from(self.parts_done.load(Ordering::Relaxed)) / f32::from(self.parts.max(1))
    }

    /// Stop it (the person's Cancel).
    pub fn cancel(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    /// See whether it is done, without waiting.
    pub fn poll(&mut self) -> Polled {
        if self.started.elapsed() > self.limit {
            self.cancel();
            return Polled::Stopped;
        }
        match self.done.try_recv() {
            Ok(Some(nonces)) => {
                let mut resp = self.response.clone();
                resp["puzzle"] = serde_json::json!(nonces);
                Polled::Ready(resp.to_string())
            }
            Ok(None) | Err(mpsc::TryRecvError::Disconnected) => Polled::Stopped,
            Err(mpsc::TryRecvError::Empty) => Polled::Working,
        }
    }
}

impl Drop for PuzzleJob {
    /// A connection let go stops its puzzle's thread.
    fn drop(&mut self) {
        self.cancel();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn challenge(bits: u8) -> serde_json::Value {
        serde_json::json!({ "type": "identify_challenge", "nonce": "ef".repeat(32), "puzzle": { "bits": bits, "parts": 8, "seconds": 60 } })
    }

    /// The app answers a challenge on its own thread, with an answer the relay's rule accepts, sent
    /// inside the signed response. Seen red 2026-11-27 with `poll` sending the response without the
    /// answer: "the answer rides in the response".
    #[test]
    fn the_app_solves_a_challenge_on_its_own_thread() {
        let ch = challenge(10);
        let p = puzzle_of(&ch).expect("a puzzle in range");
        let mut job = PuzzleJob::start(p, serde_json::json!({ "type": "identify_response", "sig_b64": "x" }));
        let started = Instant::now();
        let sent = loop {
            match job.poll() {
                Polled::Working => std::thread::sleep(std::time::Duration::from_millis(2)),
                Polled::Ready(s) => break s,
                Polled::Stopped => panic!("stopped by itself"),
            }
            assert!(started.elapsed().as_secs() < 30, "never finished");
        };
        let v: serde_json::Value = serde_json::from_str(&sent).unwrap();
        let nonces: Vec<u32> = v["puzzle"].as_array().expect("the answer rides in the response").iter().map(|n| n.as_u64().unwrap() as u32).collect();
        assert!(puzzle::check(&p, &nonces), "the relay's rule accepts it");
        assert_eq!(v["sig_b64"], "x", "the signed response is kept as it was");
        assert!((job.progress() - 1.0).abs() < f32::EPSILON);
    }

    /// Cancel stops the thread; nothing is sent.
    #[test]
    fn cancel_stops_it() {
        // Past the cap on purpose, built directly: a puzzle that would run for minutes.
        let p = Puzzle { seed: [3; 32], bits: 30, parts: 8 };
        let mut job = PuzzleJob::start(p, serde_json::json!({}));
        job.cancel();
        let started = Instant::now();
        loop {
            match job.poll() {
                Polled::Stopped => break,
                Polled::Ready(_) => panic!("a 30-bit puzzle was not solved in a moment"),
                Polled::Working => std::thread::sleep(std::time::Duration::from_millis(2)),
            }
            assert!(started.elapsed().as_secs() < 10, "Cancel did not stop it");
        }
    }

    /// A solve past its time limit stops by itself, Cancel or not (review of 2026-11-28, finding 4:
    /// a background connection solved quietly with no Cancel and no end). Seen red 2026-11-28 with
    /// the limit check removed from `poll`: "a solve past its time limit stops by itself".
    #[test]
    fn a_solve_past_its_time_limit_stops() {
        let p = Puzzle { seed: [4; 32], bits: 30, parts: 8 };
        let mut job = PuzzleJob::start_with_limit(p, serde_json::json!({}), std::time::Duration::from_millis(50));
        std::thread::sleep(std::time::Duration::from_millis(80));
        assert_eq!(job.poll(), Polled::Stopped, "a solve past its time limit stops by itself");
        assert!(SOLVE_TIME_LIMIT.as_secs() <= 60);
    }

    #[test]
    fn a_challenge_without_a_puzzle_asks_for_none() {
        assert!(puzzle_of(&serde_json::json!({ "nonce": "ab".repeat(32) })).is_none());
        assert!(puzzle_of(&serde_json::json!({ "nonce": "ab".repeat(32), "puzzle": null })).is_none());
        assert!(puzzle_of(&serde_json::json!({ "nonce": "ab".repeat(32), "puzzle": { "bits": 99, "parts": 8 } })).is_none(), "out of range");
        // The relay's own cap, one constant (review of 2026-11-28, finding 4): 16 bits in 8 parts.
        assert!(puzzle_of(&challenge(humanity_protocol::puzzle::CAP_BITS)).is_some());
        assert!(puzzle_of(&challenge(humanity_protocol::puzzle::CAP_BITS + 1)).is_none(), "17 bits is refused");
        assert!(puzzle_of(&serde_json::json!({ "nonce": "ab".repeat(32), "puzzle": { "bits": 12, "parts": 9 } })).is_none(), "9 parts is refused");
        assert!(tries_per_second() > 1_000.0, "the app measures its own speed");
    }
}
