//! Work on many points shared over some of the computer's cores (operator, 2027-01-01, in the look editor: "I click, wait, then it
//! updates. Can we speed that up?"). Half of them at the most, six at the very most: the game goes on drawing meanwhile, and what
//! else the person runs keeps its share.

use std::sync::atomic::{AtomicUsize, Ordering};

/// How many points go to a core at a time: few enough that all end together, enough that asking for more costs nothing.
const AT_A_TIME: usize = 64;

fn cores() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get() / 2).clamp(1, 6)
}

/// `work` done for each of `all`, in their order: the same list as `all.iter().map(work).collect()`, sooner.
pub fn each<T: Sync, R: Send>(all: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    shared(all, AT_A_TIME, work)
}

/// The same for a few long pieces of work, each of which a core takes alone.
pub fn few<T: Sync, R: Send>(all: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    shared(all, 1, work)
}

/// Two different things at once.
pub fn both<A: Send, B>(one: impl FnOnce() -> A + Send, other: impl FnOnce() -> B) -> (A, B) {
    std::thread::scope(|s| {
        let one = s.spawn(one);
        let other = other();
        (one.join().unwrap_or_else(|e| std::panic::resume_unwind(e)), other)
    })
}

fn shared<T: Sync, R: Send>(all: &[T], at_a_time: usize, work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let cores = cores().min(all.len().div_ceil(at_a_time));
    if cores < 2 {
        return all.iter().map(work).collect();
    }
    let next = AtomicUsize::new(0);
    let some = || {
        let mut done: Vec<(usize, Vec<R>)> = Vec::new();
        loop {
            let first = next.fetch_add(at_a_time, Ordering::Relaxed);
            let Some(mine) = all.get(first..(first + at_a_time).min(all.len())).filter(|m| !m.is_empty()) else { return done };
            done.push((first, mine.iter().map(&work).collect()));
        }
    };
    let mut done = std::thread::scope(|s| {
        // (This thread works too. One that cannot be started is done without: the others take its share.)
        let others: Vec<_> = (1..cores).filter_map(|_| std::thread::Builder::new().name("look-part".into()).spawn_scoped(s, some).ok()).collect();
        let mut done = some();
        for other in others {
            match other.join() {
                Ok(part) => done.extend(part),
                Err(e) => std::panic::resume_unwind(e),
            }
        }
        done
    });
    done.sort_unstable_by_key(|d| d.0);
    done.into_iter().flat_map(|d| d.1).collect()
}

#[cfg(test)]
mod tests {
    /// Every one once, in order, however many there are.
    #[test]
    fn two_things_at_once_both_come_back() {
        assert_eq!(super::both(|| 2 + 2, || "five"), (4, "five"));
    }

    #[test]
    fn work_shared_out_comes_back_in_order() {
        for n in [0usize, 1, 63, 64, 65, 1000, 5000] {
            let all: Vec<usize> = (0..n).collect();
            let all_done: Vec<usize> = all.iter().map(|k| k * 3).collect();
            assert_eq!(super::each(&all, |k| k * 3), all_done, "{n} of them");
            assert_eq!(super::few(&all, |k| k * 3), all_done, "{n} of them one by one");
        }
    }
}
