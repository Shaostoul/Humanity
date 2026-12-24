//! THE OTHER CORES (2026-12-23, docs/design/concurrency-roadmap.md): one pool of helpers for the whole
//! app, a way to hand them a piece of a frame's work, and the one switch that takes them all away.
//!
//! Operator, 2026-12-23: "I only have the hardware I have so we can just max it out software wise."
//!
//! THE POOL is rayon's own, made here so that it has the size below, whoever asks for it first
//! (`start`, at the app's start): as many threads as the processor runs at once, less two. One of the two
//! is the main thread, which works beside them; the other is his (operator, 2026-10-22: "1 CPU core and 1
//! GPU core to whatever I want to do on my PC").
//!
//! NOBODY WAITS FOR A BUSY POOL. `hand_out` gives a piece of work to whichever helper is free, and
//! `Job::take` asks for its result: finished, it is there; begun, the caller waits for the rest of it; not
//! begun by anyone, the caller does it itself. So with every helper busy (a bark bake), or on a computer
//! with one core, the frame is as quick as if nothing had been handed out.
//!
//! "USE ONE CORE ONLY" (Dev > Performance, `HUMANITY_ONE_CORE=1` for a rig): every piece is done in place,
//! in the order it was handed out. A bug that is still there with it on is not the threads' doing. Every
//! place that hands work out asks `one_core`, through `hand_out` or on its own.

use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, Once};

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
                log::info!("Cores: ONE for this run (HUMANITY_ONE_CORE=1): nothing is handed to another core");
            }
            STATE.store(if one { ONE } else { ALL }, Ordering::Relaxed);
            one
        }
    }
}

/// Use one core only, or all of them again, from the Dev page.
pub fn set_one_core(on: bool) {
    STATE.store(if on { ONE } else { ALL }, Ordering::Relaxed);
    log::info!("Cores: {} (Dev > Performance)", if on { "ONE: nothing is handed to another core" } else { "ALL: the helpers are used again" });
}

/// The same without a word in the log, for a check that turns it on and off many times a second
/// (src/engine/same_picture.rs).
pub fn hold(one: bool) {
    STATE.store(if one { ONE } else { ALL }, Ordering::Relaxed);
}

/// How many helpers a computer whose processor runs `threads` at once gets: all but two, and never none,
/// so a two-thread laptop still has one. A web page has no threads to give.
fn helpers_for(threads: usize) -> usize {
    if cfg!(target_arch = "wasm32") { 0 } else { threads.saturating_sub(2).max(1) }
}

/// How many helpers this computer has.
pub fn helpers() -> usize {
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *N.get_or_init(|| helpers_for(std::thread::available_parallelism().map_or(1, |n| n.get())))
}

/// Make the pool, once. Called at the app's start, before anything else asks rayon for one (which would
/// make it with every thread the processor has), and again by `hand_out`, for the tests and the tools.
pub fn start() {
    static MADE: Once = Once::new();
    MADE.call_once(|| {
        if helpers() == 0 {
            return;
        }
        let made = rayon::ThreadPoolBuilder::new().num_threads(helpers()).thread_name(|i| format!("helper {i}")).build_global();
        match made {
            Ok(()) => log::info!("Cores: {} helpers beside the main thread", helpers()),
            // Somebody asked rayon first: its pool then has a thread for each the processor runs.
            Err(e) => log::warn!("Cores: the helpers were already made, {} of them ({e})", rayon::current_num_threads()),
        }
    });
}

/// Where a piece of work stands.
enum State<T> {
    /// Nobody has begun it.
    Waiting(Box<dyn FnOnce() -> T + Send>),
    /// Somebody is doing it.
    Begun,
    /// Its result, or the panic it ended in.
    Done(std::thread::Result<T>),
}

struct Slot<T> {
    state: Mutex<State<T>>,
    done: Condvar,
}

impl<T> Slot<T> {
    /// No code of the work runs under the lock, so a panic cannot leave the slot half written.
    fn lock(&self) -> MutexGuard<'_, State<T>> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Do the work, unless somebody has begun it.
    fn run(&self) {
        let work = {
            let mut state = self.lock();
            match std::mem::replace(&mut *state, State::Begun) {
                State::Waiting(work) => work,
                begun => {
                    *state = begun;
                    return;
                }
            }
        };
        // A panic is kept for whoever takes the result: on a helper it would end the whole app at once,
        // past the crash log.
        let result = catch_unwind(AssertUnwindSafe(work));
        *self.lock() = State::Done(result);
        self.done.notify_all();
    }
}

/// A piece of work handed out, and the promise of its result.
pub struct Job<T>(Arc<Slot<T>>);

/// Hand a piece of work to the helpers. With one core only it is done here, before this returns.
pub fn hand_out<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Job<T> {
    let job = Job(Arc::new(Slot { state: Mutex::new(State::Waiting(Box::new(work))), done: Condvar::new() }));
    if one_core() || helpers() == 0 {
        job.0.run();
    } else {
        start();
        let slot = job.0.clone();
        rayon::spawn(move || slot.run());
    }
    job
}

impl<T> Job<T> {
    /// The result: done here if no helper has begun it, waited for if one has. A panic in the work goes on
    /// here.
    pub fn take(self) -> T {
        self.0.run();
        let mut state = self.0.lock();
        loop {
            match std::mem::replace(&mut *state, State::Begun) {
                State::Done(Ok(result)) => return result,
                State::Done(Err(panic)) => {
                    drop(state);
                    resume_unwind(panic)
                }
                waiting => {
                    *state = waiting;
                    state = self.0.done.wait(state).unwrap_or_else(|e| e.into_inner());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    use std::sync::mpsc::channel;

    /// Every piece is done once and gives its own result back, in whatever order they are taken.
    #[test]
    fn every_piece_is_done_once_and_gives_back_its_own_result() {
        static DONE: AtomicUsize = AtomicUsize::new(0);
        let mut jobs: Vec<(usize, Job<usize>)> = (0..500)
            .map(|i| {
                (i, hand_out(move || {
                    DONE.fetch_add(1, Ordering::Relaxed);
                    i * i
                }))
            })
            .collect();
        jobs.rotate_left(123);
        for (i, job) in jobs {
            assert_eq!(job.take(), i * i, "piece {i}");
        }
        assert_eq!(DONE.load(Ordering::Relaxed), 500, "each done once");
    }

    /// NOBODY WAITS FOR A BUSY POOL: with every helper held up, a piece handed out is done by the one who
    /// asks for it. A `take` that only waited would hang here, so the taking runs aside with a time limit.
    #[test]
    fn with_every_helper_busy_the_one_who_asks_does_the_work() {
        start();
        let (let_go, held) = channel::<()>();
        let held = Arc::new(Mutex::new(held));
        // More than there are helpers, so that none is free: each waits until the test lets go.
        let blocks: Vec<Job<()>> = (0..rayon::current_num_threads() * 2)
            .map(|_| {
                let held = held.clone();
                hand_out(move || {
                    let _ = held.lock().unwrap_or_else(|e| e.into_inner()).recv();
                })
            })
            .collect();
        let (tell, told) = channel();
        std::thread::spawn(move || {
            let me = std::thread::current().id();
            let by = hand_out(|| std::thread::current().id()).take();
            let _ = tell.send(by == me);
        });
        let by_asker = told.recv_timeout(std::time::Duration::from_secs(20));
        drop(let_go);
        for b in blocks {
            b.take();
        }
        assert_eq!(by_asker, Ok(true), "the asker did it itself, without waiting for a helper");
    }

    /// A panic in a piece of work reaches the one who takes its result, words and all, and the helpers go on.
    #[test]
    fn a_panic_in_the_work_reaches_the_one_who_takes_it() {
        let job: Job<u32> = hand_out(|| panic!("the work went wrong"));
        let caught = catch_unwind(AssertUnwindSafe(|| job.take())).expect_err("the panic goes on in take");
        assert_eq!(caught.downcast_ref::<&str>(), Some(&"the work went wrong"));
        assert_eq!(hand_out(|| 7).take(), 7, "and the next piece is done");
    }

    /// His share: a thread for the main one and one for him, never none, on any processor.
    #[test]
    fn two_threads_are_left_free_and_there_is_always_one_helper() {
        assert_eq!([1, 2, 3, 4, 12, 192].map(helpers_for), [1, 1, 1, 2, 10, 190]);
    }
}
