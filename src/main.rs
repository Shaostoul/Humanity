//! HumanityOS — One binary to rule them all. What it does at a start is src/program.rs, in the library, so the same code
//! is this program and the library the Windows release's small program loads (crates/humanity-first).

// Hide the console window on Windows release builds (only for GUI mode)
#![cfg_attr(all(not(debug_assertions), feature = "native"), windows_subsystem = "windows")]

fn main() {
    humanity_engine::program::main();
}
