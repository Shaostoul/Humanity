//! How long each step of a person's build takes, for the log line (operator, 2027-01-01: "It seems to take a few seconds while in the
//! character editor to change thing"). Each build runs on one thread, so the watch is that thread's own.

use std::cell::RefCell;
use std::time::Instant;

thread_local! {
    static WATCH: RefCell<(Option<Instant>, Vec<(&'static str, f32)>)> = const { RefCell::new((None, Vec::new())) };
}

/// A build begins.
pub fn start() {
    WATCH.with_borrow_mut(|(at, took)| {
        *at = Some(Instant::now());
        took.clear();
    });
}

/// The step that ends here. (Nothing where no build began: a test that calls one step alone.)
pub fn done(step: &'static str) {
    WATCH.with_borrow_mut(|(at, took)| {
        if let Some(from) = at.replace(Instant::now()) {
            took.push((step, from.elapsed().as_secs_f32() * 1000.0));
        }
    });
}

/// Each step's milliseconds, in order; the watch stops.
pub fn taken() -> Vec<(&'static str, f32)> {
    WATCH.with_borrow_mut(|(at, took)| {
        *at = None;
        std::mem::take(took)
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn steps_are_told_in_order_and_once() {
        super::done("before");
        super::start();
        super::done("one");
        super::done("two");
        let told = super::taken();
        assert_eq!(told.iter().map(|t| t.0).collect::<Vec<_>>(), ["one", "two"]);
        assert!(told.iter().all(|t| t.1 >= 0.0) && super::taken().is_empty());
    }
}
