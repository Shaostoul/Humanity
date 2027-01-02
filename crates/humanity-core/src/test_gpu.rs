//! May a test use the GPU right now? (2026-11-01.) Test builds only: the product cannot reach it
//! (another crate's tests reach it through the core's `test-support` feature, as they reach
//! test_temp: the crate split's rung 1).
//!
//! A few tests open a real GPU device (the present pass's round trips in
//! renderer/scene_target_tests.rs run in every full run; the rest are `#[ignore]`d and run
//! on purpose). While one of the operator's GPU-heavy games runs (scripts/lib/operator-apps.json,
//! or his own HumanityOS), such a test can hang the WHOLE test run, silently: on 2026-11-01 the
//! full lib tests froze at 3,852 of 5,584 for two hours beside helldivers2.exe, burning CPU, with
//! no "has been running for over 60 seconds" line, and passed in 232 s once the game closed. The
//! silence is libtest's: its main loop joins each finished test's thread BEFORE it prints that
//! test's result, and its 60-second warnings are printed from inside the same loop, so one test
//! thread that reports its result and then cannot exit stops every line after it. (2026-11-14: a
//! thread dump of the same freeze, without any game, proved a deadlock in NVIDIA's OpenGL and
//! Vulkan driver against Windows' loader lock, brought in by each GPU test making its own
//! all-backend instance; the engine's src/renderer/test_gpu.rs now opens every test's device on
//! the game's backend, one test at a time, and says so in full.)
//!
//! So scripts/lib-tests.js looks for those programs before it runs the tests and, when one runs,
//! sets `HUMANITY_TEST_GPU_BUSY` to their names. A test that would open a device asks `may_use()`
//! FIRST, before it creates a `wgpu::Instance` (creating the instance already loads the driver),
//! and returns early when the answer is no. Each test that stood down is written, one name a
//! line, to the file `HUMANITY_TEST_GPU_SKIPPED` names, and lib-tests.js reads it back and says
//! loudly which tests did nothing and why, and does not count the run as a full pass of them:
//! libtest itself counts a test that returned early as passed. The engine's tests ask through
//! src/renderer/test_gpu.rs `open`, which asks first; tests/gpu_test_gate_lint.rs fails on a test
//! that opens the GPU any other way.
//!
//! Run outside lib-tests.js (a bare test program, `cargo test`), neither variable is set and
//! every test may use the GPU, as before.
//!
//! A TEST THAT FINDS NO CARD (2027-01-01) tests nothing, and libtest counts it as passed. GitHub's
//! machines have no card, so for two months its check was green whatever the shaders did: five tests of
//! the ring's light were red on the operator's PC while main was green. So GitHub installs a software
//! card (Mesa's) and sets `HUMANITY_TEST_GPU_REQUIRED`, and there such a test fails ([`left_out`]).
//! Elsewhere it is written to the file `HUMANITY_TEST_GPU_LEFT_OUT` names, and lib-tests.js says how
//! many were left out, and why.

use std::io::Write;

/// The variable lib-tests.js sets to the names of the operator's GPU programs that are running.
pub const BUSY_VAR: &str = "HUMANITY_TEST_GPU_BUSY";
/// The variable naming the file each test that stood down appends its name to.
pub const SKIPPED_VAR: &str = "HUMANITY_TEST_GPU_SKIPPED";

/// Set where a test without a graphics card is to fail (GitHub's check, .github/workflows/verify.yml).
pub const REQUIRED_VAR: &str = "HUMANITY_TEST_GPU_REQUIRED";
/// The variable naming the file each test that found no card it can use adds itself to, its reason after a tab.
pub const LEFT_OUT_VAR: &str = "HUMANITY_TEST_GPU_LEFT_OUT";

/// This test has no graphics card it can run on: `why`. It fails where one is required, and is counted elsewhere.
pub fn left_out(why: &str) {
    let required = std::env::var(REQUIRED_VAR).is_ok_and(|v| !v.trim().is_empty());
    let log = std::env::var(LEFT_OUT_VAR).ok();
    let thread = std::thread::current();
    let test = thread.name().unwrap_or("(a test on an unnamed thread)");
    if let Err(failure) = count_left_out(required, log.as_deref().map(std::path::Path::new), test, why) {
        panic!("{failure}");
    }
}

/// `left_out`, with what it reads from the environment handed in.
fn count_left_out(required: bool, log: Option<&std::path::Path>, test: &str, why: &str) -> Result<(), String> {
    if required {
        return Err(format!("{test}: {why}, and here every test needs a card ({REQUIRED_VAR} is set): a test that opened none has tested nothing"));
    }
    add_line(log, &format!("{test}\t{why}"));
    println!("{test}: {why}, not run on the GPU (crates/humanity-core/src/test_gpu.rs)");
    Ok(())
}

/// One write per line, so tests standing down at the same moment cannot interleave.
fn add_line(log: Option<&std::path::Path>, line: &str) {
    let Some(log) = log else { return };
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(log) {
        let _ = f.write_all(format!("{line}\n").as_bytes());
    }
}

/// May this test open a GPU device now? Call it before creating a `wgpu::Instance`; on `false`,
/// return without touching the GPU (the reason is already recorded and printed).
pub fn may_use() -> bool {
    let busy = std::env::var(BUSY_VAR).ok();
    let log = std::env::var(SKIPPED_VAR).ok();
    let thread = std::thread::current();
    // libtest names each test's thread after the test.
    let test = thread.name().unwrap_or("(a test on an unnamed thread)");
    decide(busy.as_deref(), log.as_deref().map(std::path::Path::new), test)
}

/// `may_use`, with what it reads from the environment handed in, so a test can try it without
/// setting a variable every test in the program would see.
fn decide(busy: Option<&str>, log: Option<&std::path::Path>, test: &str) -> bool {
    let Some(busy) = busy.map(str::trim).filter(|b| !b.is_empty()) else {
        return true;
    };
    add_line(log, test);
    println!("{test}: not run on the GPU, {busy} is using it (scripts/lib-tests.js, crates/humanity-core/src/test_gpu.rs)");
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_busy_program_means_the_gpu_may_be_used_and_nothing_is_written() {
        let dir = crate::test_temp::dir("test_gpu_free");
        let log = dir.path().join("skipped.txt");
        assert!(decide(None, Some(&log), "a::b"));
        assert!(decide(Some(""), Some(&log), "a::b"));
        assert!(decide(Some("  "), Some(&log), "a::b"));
        assert!(!log.exists(), "a test that ran must not be listed as skipped");
    }

    #[test]
    fn a_test_without_a_card_is_counted_and_fails_where_one_is_required() {
        let dir = crate::test_temp::dir("test_gpu_none");
        let log = dir.path().join("left_out.txt");
        assert_eq!(count_left_out(false, Some(&log), "renderer::x::one", "no graphics card"), Ok(()));
        assert_eq!(count_left_out(false, None, "renderer::x::two", "no graphics card"), Ok(()));
        let failure = count_left_out(true, Some(&log), "renderer::x::three", "no graphics card").unwrap_err();
        assert!(failure.contains("renderer::x::three: no graphics card") && failure.contains(REQUIRED_VAR), "{failure}");
        assert_eq!(std::fs::read_to_string(&log).unwrap(), "renderer::x::one\tno graphics card\n");
    }

    #[test]
    fn a_busy_program_stands_the_test_down_and_names_it_once_per_ask() {
        let dir = crate::test_temp::dir("test_gpu_busy");
        let log = dir.path().join("skipped.txt");
        assert!(!decide(Some("helldivers2.exe"), Some(&log), "renderer::x::tests::one"));
        assert!(!decide(Some("helldivers2.exe"), Some(&log), "renderer::x::tests::two"));
        let text = std::fs::read_to_string(&log).unwrap();
        assert_eq!(text, "renderer::x::tests::one\nrenderer::x::tests::two\n");
        // Without a file to write to it still stands down.
        assert!(!decide(Some("nms.exe"), None, "renderer::x::tests::three"));
    }
}
