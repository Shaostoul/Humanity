//! Our own shaders, made without the checks meant for strangers' ones (2027-01-02).
//!
//! WHY. wgpu is made for web pages too, whose shaders nobody knows. So it writes checks of its own into every shader: a counter into each
//! loop, so that none runs for ever, a test at each index into a list, and one at each division of whole numbers. The big shader has
//! thousands of these places. The compiler works through all of them at every start, and the card at every point of every picture.
//!
//! HOW. `make` takes a shader of ours with only the checks that `CHECKS` names. A picture that needs them anywhere is a fault of
//! that shader, to be mended there.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

/// The counter in each loop.
pub const LOOPS: u8 = 1;
/// The test at each index.
pub const INDICES: u8 = 2;
/// The one at each division of whole numbers.
pub const DIVISIONS: u8 = 4;
/// Everything, as wgpu does by itself.
pub const ALL: u8 = LOOPS | INDICES | DIVISIONS;

/// Which checks our shaders get.
pub const CHECKS: u8 = ALL;

/// MEASURING ONLY: which ones the next shaders made get; 255 is `CHECKS`.
static ASKED: AtomicU8 = AtomicU8::new(u8::MAX);

/// MEASURING ONLY: other checks for every shader made from now on (showcase `shader_checks`), so for the big one at its next reload.
pub fn ask(checks: Option<u8>) {
    ASKED.store(checks.map_or(u8::MAX, |c| c & ALL), Ordering::Relaxed);
}

/// The checks a shader made now gets. `HUMANITY_SHADER_CHECKS=<0 to 7>` is for a rig that measures a start.
pub fn checks() -> u8 {
    static START: OnceLock<u8> = OnceLock::new();
    match ASKED.load(Ordering::Relaxed) {
        u8::MAX => *START.get_or_init(|| std::env::var("HUMANITY_SHADER_CHECKS").ok().and_then(|v| v.parse().ok()).map_or(CHECKS, |c: u8| c & ALL)),
        c => c,
    }
}

fn of(checks: u8) -> wgpu::ShaderRuntimeChecks {
    wgpu::ShaderRuntimeChecks {
        bounds_checks: checks & INDICES != 0,
        force_loop_bounding: checks & LOOPS != 0,
        int_div_checks: checks & DIVISIONS != 0,
        // We have no ray queries and no mesh shaders.
        ..wgpu::ShaderRuntimeChecks::checked()
    }
}

/// A shader of ours, its switches asked first and alone (switches_first.rs).
pub fn make(device: &wgpu::Device, mut what: wgpu::ShaderModuleDescriptor) -> wgpu::ShaderModule {
    if let wgpu::ShaderSource::Wgsl(text) = &what.source {
        what.source = wgpu::ShaderSource::Wgsl(super::switches_first::switches_first(text).into_owned().into());
    }
    // SAFETY: the text is one of the game's own shaders, or what the person whose computer this is made of it. wgpu reads and checks it
    // as a whole as it does any other; what is left out are the checks while it runs.
    unsafe { device.create_shader_module_trusted(what, of(checks())) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each of the three is its own, and with all of them a shader of ours gets what wgpu gives a stranger's.
    #[test]
    fn a_shader_gets_the_checks_it_is_asked_for() {
        let told = |c: u8| {
            let c = of(c);
            (c.force_loop_bounding, c.bounds_checks, c.int_div_checks)
        };
        assert_eq!(told(LOOPS), (true, false, false));
        assert_eq!(told(INDICES), (false, true, false));
        assert_eq!(told(DIVISIONS), (false, false, true));
        assert_eq!(format!("{:?}", of(ALL)), format!("{:?}", wgpu::ShaderRuntimeChecks::checked()));
    }
}
