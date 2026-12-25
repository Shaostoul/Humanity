//! HumanityOS.exe's own few lines (src/first.rs has the rest). The release joins the big part behind this program
//! (scripts/join-program.js), and that one file is what a person downloads.
#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    #[cfg(windows)]
    std::process::exit(humanity_first::first::main());
    #[cfg(not(windows))]
    eprintln!("The small program that starts first is for Windows; here HumanityOS is one program.");
}
