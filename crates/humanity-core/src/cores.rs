//! THE OTHER CORES (2026-12-25, docs/design/concurrency-roadmap.md): the app's one pool of helper threads, a way to share
//! a frame's work between them and the main thread, and the one switch that takes them all away.
//!
//! Operator, 2026-12-23: "I only have the hardware I have so we can just max it out software wise."
//!
//! HIS SHARE COMES FIRST (operator, 2026-10-22: "1 CPU core and 1 GPU core to whatever I want to do on my PC"): the pool has
//! a thread for each the processor runs at once, less the main thread's and less one whole core's. A frame uses at most
//! `MOST_HANDS` of them, the main thread among them. With two cores there is nothing left over to share with, and all is
//! done on the main thread, one thing after another.
//!
//! NOBODY WAITS FOR A BUSY POOL. `share` cuts nothing up itself: it is told how many pieces there are, and the main thread
//! takes pieces like every helper does. A piece nobody has begun is done by whoever comes next, which with every helper busy
//! (a bark bake) is the main thread. So the worst a frame can be is as slow as without helpers, and one piece.
//!
//! "USE ONE CORE ONLY" (Dev > Performance; `HUMANITY_ONE_CORE=1` for a rig): every piece is done in place, in order. A bug that
//! is still there with it on is not the threads' doing.

use std::any::Any;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};

/// The most threads one frame's work is shared between, the main one among them. More would gain little: what cannot be cut
/// up is by then the larger part.
const MOST_HANDS: usize = 5;

const UNREAD: u8 = 0;
const ALL: u8 = 1;
const ONE: u8 = 2;

/// Unread until the first question, when `HUMANITY_ONE_CORE` is read once.
static STATE: AtomicU8 = AtomicU8::new(UNREAD);

/// Whether everything is done on the thread that asks for it (the Dev page's switch, for this run only).
pub fn one_core() -> bool {
    match STATE.load(Ordering::Relaxed) {
        ALL => false,
        ONE => true,
        _ => {
            let one = std::env::var_os("HUMANITY_ONE_CORE").is_some_and(|v| v == "1");
            if one {
                log::info!("Cores: ONE for this run (HUMANITY_ONE_CORE=1): nothing is shared with another core");
            }
            hold(one);
            one
        }
    }
}

/// Use one core only, or all of them again, from the Dev page.
pub fn set_one_core(on: bool) {
    hold(on);
    log::info!("Cores: {} (Dev > Performance)", if on { "ONE: nothing is shared with another core" } else { "ALL: the helpers are used again" });
}

/// The same without a word in the log, for a check that turns it on and off many times a second (src/engine/same_picture.rs).
pub fn hold(one: bool) {
    STATE.store(if one { ONE } else { ALL }, Ordering::Relaxed);
}

/// What this computer gives: how many helpers there are, and between how many threads a frame's work is shared.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Given {
    helpers: usize,
    hands: usize,
}

/// For a processor that runs `threads` at once on `cores` cores. A web page has no threads to give.
fn given_for(threads: usize, cores: usize) -> Given {
    let cores = cores.clamp(1, threads.max(1));
    // One whole core stays free, and the main thread is one more.
    let helpers = if cfg!(target_arch = "wasm32") { 0 } else { threads.saturating_sub(threads.div_ceil(cores) + 1) };
    Given { helpers, hands: MOST_HANDS.min(cores - 1).min(helpers + 1).max(1) }
}

static GIVEN: OnceLock<Given> = OnceLock::new();

/// Make the pool, once: at the app's start, before anything else asks rayon for one (which would make it with every thread the
/// processor has). `cores`: how many the processor really has, where that is known; else each of its threads counts as one.
pub fn start(cores: Option<usize>) {
    GIVEN.get_or_init(|| {
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
        let given = given_for(threads, cores.unwrap_or(threads));
        if cfg!(target_arch = "wasm32") {
            return given;
        }
        // Rayon itself wants one at least; with no helpers to give, nothing here asks it for any.
        let made = rayon::ThreadPoolBuilder::new().num_threads(given.helpers.max(1)).thread_name(|i| format!("helper {i}")).build_global();
        match made {
            Ok(()) => log::info!("Cores: {} helpers beside the main thread, a frame's work shared between {}", given.helpers, given.hands),
            // Somebody asked rayon first: its pool then has a thread for each the processor runs.
            Err(e) => log::warn!("Cores: the helpers were already made, {} of them ({e})", rayon::current_num_threads()),
        }
        given
    });
}

/// Between how many threads a frame's work is shared now, the one that asks among them: 1 with one core only.
pub fn hands() -> usize {
    if one_core() {
        return 1;
    }
    start(None);
    GIVEN.get().map_or(1, |g| g.hands)
}

/// Work being shared out.
struct Shared {
    /// The next piece nobody has begun.
    next: AtomicUsize,
    pieces: usize,
    /// What to do with a piece. It may borrow from the one who shares it out, who is still there while a piece is being done.
    work: *const (dyn Fn(usize) + Sync),
    /// How many pieces are done, and the first panic one of them ended in.
    done: Mutex<(usize, Option<Box<dyn Any + Send>>)>,
    all_done: Condvar,
}

// SAFETY: `work` points to something that may be called from any thread (`Sync`), and is only followed as `go` says.
unsafe impl Send for Shared {}
// SAFETY: as above; the rest is made for sharing.
unsafe impl Sync for Shared {}

impl Shared {
    /// Do pieces until none is left that nobody has begun.
    fn go(&self) {
        loop {
            let i = self.next.fetch_add(1, Ordering::Relaxed);
            if i >= self.pieces {
                return;
            }
            // SAFETY: piece `i` is not among the done ones yet, and `share`, which holds the work, does not come back before all
            // are. A helper that comes too late finds no piece and never gets here.
            let work = unsafe { &*self.work };
            // On a helper a panic would end the whole app at once, past the crash log: it is kept for the one who shares.
            let ended = catch_unwind(AssertUnwindSafe(|| work(i)));
            let mut done = self.done.lock().unwrap_or_else(|e| e.into_inner());
            done.0 += 1;
            if let Err(panic) = ended {
                done.1.get_or_insert(panic);
            }
            if done.0 == self.pieces {
                self.all_done.notify_all();
            }
        }
    }
}

/// Do `work` for every piece from 0 to `pieces`, each once, between `hands` threads (`hands()`; the one that calls this is one
/// of them), and come back when all are done. Which piece is done where and when is anybody's guess: each must stand alone and
/// leave its result in a place of its own. With one hand they are done here, in order. A panic in one goes on here.
pub fn share(pieces: usize, hands: usize, work: &(dyn Fn(usize) + Sync)) {
    let hands = hands.min(pieces);
    if hands <= 1 {
        (0..pieces).for_each(work);
        return;
    }
    // SAFETY: only the lifetime is dropped, which `Shared::go` answers for.
    let work = unsafe { std::mem::transmute::<*const (dyn Fn(usize) + Sync + '_), *const (dyn Fn(usize) + Sync + 'static)>(work) };
    let shared = Arc::new(Shared { next: AtomicUsize::new(0), pieces, work, done: Mutex::new((0, None)), all_done: Condvar::new() });
    for _ in 1..hands {
        let shared = shared.clone();
        rayon::spawn(move || shared.go());
    }
    shared.go();
    let mut done = shared.done.lock().unwrap_or_else(|e| e.into_inner());
    while done.0 < pieces {
        done = shared.all_done.wait(done).unwrap_or_else(|e| e.into_inner());
    }
    if let Some(panic) = done.1.take() {
        drop(done);
        resume_unwind(panic);
    }
}

/// Where to cut a row of groups of these sizes into at most `pieces` pieces of about the same size, never inside a group: the
/// group each piece starts with, and the row's end.
pub fn cuts(sizes: &[usize], pieces: usize) -> Vec<usize> {
    let all: usize = sizes.iter().sum();
    let pieces = pieces.max(1);
    let (mut out, mut before) = (vec![0], 0);
    for (g, size) in sizes.iter().enumerate() {
        // This group starts a piece where the ones before it have filled the last one.
        if before > 0 && before * pieces >= all * out.len() && out.len() < pieces {
            out.push(g);
        }
        before += size;
    }
    if !sizes.is_empty() {
        out.push(sizes.len());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;
    use std::time::Duration;

    /// Every piece is done once, whatever their number and however many hands there are, and may write to what the one who shares
    /// them out holds.
    #[test]
    fn every_piece_is_done_once() {
        start(None);
        for pieces in [0, 1, 2, 3, 7, 64, 1000] {
            for hands in [0, 1, 2, 5, 40] {
                let times: Vec<AtomicUsize> = (0..pieces).map(|_| AtomicUsize::new(0)).collect();
                share(pieces, hands, &|i| {
                    times[i].fetch_add(1, Ordering::Relaxed);
                });
                assert!(times.iter().all(|t| t.load(Ordering::Relaxed) == 1), "{pieces} pieces, {hands} hands: {times:?}");
            }
        }
    }

    /// With one hand all is done where it is asked for, first to last.
    #[test]
    fn one_hand_does_them_in_order_and_in_place() {
        let me = std::thread::current().id();
        let seen = Mutex::new(Vec::new());
        share(9, 1, &|i| {
            assert_eq!(std::thread::current().id(), me);
            seen.lock().expect("the list").push(i);
        });
        assert_eq!(*seen.lock().expect("the list"), (0..9).collect::<Vec<_>>());
    }

    /// NOBODY WAITS FOR A BUSY POOL: with every helper held up, the one who shares the work out does all of it. One that waited for
    /// a helper would hang here, so it runs aside with a time limit.
    #[test]
    fn with_every_helper_busy_the_one_who_shares_does_it_all() {
        start(None);
        let (let_go, held) = channel::<()>();
        let held = Arc::new(Mutex::new(held));
        // More than there are helpers, so that none is free: each waits until the test lets go.
        for _ in 0..rayon::current_num_threads() * 2 {
            let held = held.clone();
            rayon::spawn(move || {
                let _ = held.lock().unwrap_or_else(|e| e.into_inner()).recv();
            });
        }
        let (tell, told) = channel();
        std::thread::spawn(move || {
            let me = std::thread::current().id();
            let mine = AtomicUsize::new(0);
            share(20, 5, &|_| {
                mine.fetch_add((std::thread::current().id() == me) as usize, Ordering::Relaxed);
            });
            let _ = tell.send(mine.into_inner());
        });
        let mine = told.recv_timeout(Duration::from_secs(20));
        drop(let_go);
        assert_eq!(mine, Ok(20), "all twenty by the one who shared them out, without waiting");
    }

    /// A panic in a piece reaches the one who shares, words and all, after every other piece is done, and the helpers go on.
    #[test]
    fn a_panic_in_a_piece_reaches_the_one_who_shares() {
        start(None);
        let others = AtomicUsize::new(0);
        let caught = catch_unwind(AssertUnwindSafe(|| {
            share(30, 4, &|i| {
                assert!(i != 11, "piece eleven went wrong");
                others.fetch_add(1, Ordering::Relaxed);
            })
        }))
        .expect_err("the panic goes on in share");
        assert_eq!(caught.downcast_ref::<&str>(), Some(&"piece eleven went wrong"));
        assert_eq!(others.load(Ordering::Relaxed), 29, "the others were done all the same");
        share(8, 4, &|_| ());
    }

    /// The pieces hold every group once, in order, none is much larger than the others, and there are no more than were asked for.
    #[test]
    fn a_row_of_groups_is_cut_into_even_pieces() {
        assert_eq!(cuts(&[], 5), [0], "nothing to cut");
        assert_eq!(cuts(&[7], 5), [0, 1]);
        assert_eq!(cuts(&[1; 10], 5), [0, 2, 4, 6, 8, 10]);
        let mixed: Vec<usize> = (0..200).map(|i| (i * 37) % 90).collect();
        for sizes in [vec![0, 0, 0], vec![1000, 1, 1, 1], vec![1, 1, 1, 1000], mixed] {
            for pieces in [0, 1, 2, 5, 10] {
                let at = cuts(&sizes, pieces);
                assert!(at[0] == 0 && at[at.len() - 1] == sizes.len() && at.windows(2).all(|w| w[0] < w[1]), "{sizes:?} in {pieces}: {at:?}");
                assert!(at.len() <= pieces.max(1) + 1, "{sizes:?} in {pieces}: {at:?}");
                let most = sizes.iter().sum::<usize>() / pieces.max(1) + sizes.iter().max().expect("some");
                assert!(at.windows(2).all(|w| sizes[w[0]..w[1]].iter().sum::<usize>() <= most + 1), "{sizes:?} in {pieces}: {at:?}");
            }
        }
    }

    /// His share, on any processor: a whole core is left free, a frame uses five at the most, and with two cores there is
    /// nothing to share with. (threads at once, cores) to (helpers, hands).
    #[test]
    fn a_whole_core_is_always_left_free() {
        let given = |threads, cores| {
            let g = given_for(threads, cores);
            (g.helpers, g.hands)
        };
        assert_eq!(given(12, 6), (9, 5), "the operator's own: five of six");
        assert_eq!(given(8, 4), (5, 3), "four cores with two threads each: three of them");
        assert_eq!(given(4, 4), (2, 3), "four plain cores: three of them");
        assert_eq!(given(4, 2), (1, 1), "two cores: the main thread alone");
        assert_eq!(given(2, 2), (0, 1));
        assert_eq!(given(1, 1), (0, 1));
        assert_eq!(given(192, 96), (189, 5));
        assert_eq!(given(12, 40), (10, 5), "a count that cannot be right is held to the threads there are");
    }
}
