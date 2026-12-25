//! All of HumanityOS as one library, for the small program that starts first on Windows (crates/humanity-first;
//! docs/design/updater.md, "Two parts on Windows").

/// What the small program calls, by this name. It never changes: a small program is on a person's computer for years, and
/// loads every later version.
#[cfg(feature = "native")]
#[no_mangle]
pub extern "C" fn hos_program() -> i32 {
    humanity_engine::program::in_two_parts()
}
