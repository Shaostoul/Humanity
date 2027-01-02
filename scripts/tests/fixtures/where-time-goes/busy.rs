//! A program whose main thread spends three quarters of its time in `heavy` and one quarter in `light`, and its thread "helper 0" all
//! of it in `light`, for twenty seconds
//! (scripts/tests/where-time-goes.test.js).
use std::hint::black_box;

#[inline(never)]
fn heavy(n: u64) -> u64 {
    (0..n).fold(0, |a: u64, b| black_box(a.wrapping_mul(31).wrapping_add(b)))
}

#[inline(never)]
fn light(n: u64) -> u64 {
    (0..n).fold(0, |a: u64, b| black_box(a.wrapping_mul(31).wrapping_add(b)))
}

#[inline(never)]
fn picture() -> u64 {
    heavy(3_000_000).wrapping_add(black_box(light(1_000_000)))
}

fn main() {
    let start = std::time::Instant::now();
    let helps = move || {
        while start.elapsed().as_secs() < 20 {
            black_box(light(1_000_000));
        }
    };
    std::thread::Builder::new().name("helper 0".into()).spawn(helps).expect("a second thread");
    while start.elapsed().as_secs() < 20 {
        black_box(picture());
    }
}
