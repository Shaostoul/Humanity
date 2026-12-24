//! A STAND-IN FOR THE BIG PART, this crate as a library of a few hundred KB (`cargo rustc --lib --crate-type cdylib
//! --features stand-in`), for scripts/first-program-check.js: it starts, stops and crashes as it is told, so every way a
//! start can go is tried with the real small program and real files, in seconds. It writes its starts down by the
//! engine's own calls (src/program.rs).

use humanity_core::storage;
use crate::way_back::{Start, AT_START};

/// The version, which the script writes into a copy of the library.
#[used]
static VERSION: [u8; 40] = *b"stand-in version: 0.0.0                 ";

fn version() -> &'static str {
    // SAFETY: a plain read of a static, volatile because the bytes are not those the compiler saw.
    let bytes = unsafe { std::ptr::read_volatile(&VERSION) };
    let text = String::from_utf8_lossy(&bytes[18..]).trim().to_string();
    Box::leak(text.into_boxed_str())
}

/// One line for each start and each end, for the script to read.
fn say(line: &str) {
    use std::io::Write;
    let file = std::fs::OpenOptions::new().create(true).append(true).open(storage::settings_dir().join("ran.txt"));
    let _ = file.and_then(|mut f| writeln!(f, "{line}"));
}

#[no_mangle]
pub extern "C" fn hos_program() -> i32 {
    crate::place::loaded_by_the_small_program();
    let version = version();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == crate::RUNS_HERE) {
        println!("HumanityOS {version} runs here");
        return 0;
    }
    if !args.is_empty() {
        say(&format!("{version} {}", args.join(" ").replace(AT_START, "")));
        return 0;
    }
    let start = Start::begin(version);
    say(&format!("{version} started"));
    let told = std::fs::read_to_string(storage::settings_dir().join(format!("{version}.txt"))).unwrap_or_default();
    match told.trim() {
        "crash" => std::process::abort(),
        "stay" => std::thread::sleep(std::time::Duration::from_secs(120)),
        "restart" => {
            // As the engine's updater does (src/updater.rs `restart_into_update`), once.
            let _ = std::fs::write(storage::settings_dir().join(format!("{version}.txt")), "");
            let exe = std::env::current_exe().expect("the small program");
            if let Err(e) = std::process::Command::new(exe).env(crate::AFTER_ENV, std::process::id().to_string()).spawn() {
                say(&format!("{version} could not start another: {e}"));
            }
            std::thread::sleep(std::time::Duration::from_secs(3));
        }
        _ => {}
    }
    start.ended_well();
    say(&format!("{version} ended"));
    0
}
