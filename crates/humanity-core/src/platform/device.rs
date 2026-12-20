//! What THIS device can do, for the screens that have to say so (Android rung A1, 2026-11-14).
//!
//! The operator, 2026-11-14: "It would be nice to have the native app on my one plus nine pro
//! instead of the PWA version." The app's pages run on a phone first; a few things a desktop does
//! are not built for a phone yet, or never can be, and CLAUDE.md's hardware-notice rule (operator,
//! 2026-11-08: "We should make sure that we clearly notice and inform users when they have a GPU or
//! whatever that can't run something we're incorporating") says each one is said in words on the
//! screen where a person meets it: what it needs, what this device has, what works instead. Never
//! silently missing.
//!
//! ONE list, here, so every screen asks the same question the same way: [`Capability`] names each
//! thing, [`has`] answers for this build, and [`notice_key`] gives the words (data/i18n/en.json,
//! `device.*`). The plan and the platform facts behind each answer: docs/design/platforms.md.
//!
//! THE PHONE PREVIEW. [`phone`] is true on an Android build, and on a desktop when a test asks
//! for it ([`set_phone_preview`]) or `HUMANITY_PHONE_PREVIEW=1` is set at start, so the phone's
//! layout and its notices can be seen and checked on the operator's PC (the snapshots render the
//! pages at the phone's size with it on). Nothing else changes: a desktop in preview still has
//! its tray and its key store; only what the pages SHOW follows the preview.
//!
//! The key store left this list on 2026-11-20: a phone remembers the key through Android's key
//! store now (`auto_unlock::KeyStoreKind`, `platform::key_wrap`).

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::OnceLock;

/// An Android build: the app pages on a phone (rung A1 of docs/design/platforms.md).
pub const ANDROID: bool = cfg!(target_os = "android");

/// A test's phone preview (see the module docs).
static PREVIEW: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// ONE THREAD's phone preview (2026-11-27, the chat page's phone layout): a test that lays a
    /// whole page out as a phone (the top menu, the page, the bottom strip) sets it for its own
    /// thread, so the tests running beside it, each on a thread of its own, keep the view they
    /// asked for. `Some(on)` answers [`phone`] on this thread (an Android build stays a phone);
    /// `None`, the default, leaves it to the process-wide preview and the environment.
    static HERE: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// Lay the pages out as a phone, and show the phone's notices: an Android build, or a desktop in
/// the phone preview (the module docs).
pub fn phone() -> bool {
    static ENV: OnceLock<bool> = OnceLock::new();
    if ANDROID {
        return true;
    }
    if let Some(on) = HERE.with(|h| h.get()) {
        return on;
    }
    PREVIEW.load(Ordering::Relaxed) || *ENV.get_or_init(|| std::env::var("HUMANITY_PHONE_PREVIEW").map(|v| v == "1").unwrap_or(false))
}

/// Turn the phone preview on or off (tests and snapshots; the module docs).
pub fn set_phone_preview(on: bool) {
    PREVIEW.store(on, Ordering::Relaxed);
}

/// Turn the phone preview on or off for THIS THREAD only, or back to the process's answer with
/// `None` (a test's own thread; see `HERE`).
pub fn set_phone_preview_here(on: Option<bool>) {
    HERE.with(|h| h.set(on));
}

/// Something a desktop does that a phone build may not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Capability {
    /// The 3D world: a later rung on a phone (A5), with its own lighter settings, ASTC textures
    /// and the renderer measured on the phone's GPU first.
    World3d,
    /// Starting other programs (the Tools page, the Games library, launchers): Android lets an
    /// app start only its own code.
    LaunchPrograms,
    /// Calls and voice rooms: they need the microphone (2026-11-30, the village pilot's gap C3). A
    /// phone asks Android for it when a call starts (gui/pages/chat/call_gate.rs); it is missing
    /// only once Android was told not to let the app use it and will not ask again, noted by the
    /// gate and taken back when the person allows it in Android's settings.
    VoiceCalls,
    /// Scanning a code with the camera (2026-12-08, the village pilot's gaps C6 (b) and C11 (c)):
    /// a person's My code, or the code that moves an account to a new phone. Only the phone app reads
    /// codes with a camera (gui/scan/: Android's Camera2 through android/java/.../Camera.java); a
    /// desktop has no camera reader, and the link a code holds works there instead. On a phone it is
    /// missing once Android was told not to let the app use the camera and will not ask again, noted
    /// by the scanner and taken back when the person allows it in Android's settings.
    ScanCodes,
}

/// Whether this build has `c`, and this device did not turn out to lack it while running
/// ([`note_missing`]). Answers for what the pages SHOW, so the phone preview counts.
pub fn has(c: Capability) -> bool {
    let built = match c {
        Capability::World3d | Capability::LaunchPrograms => !phone(),
        Capability::VoiceCalls => true,
        Capability::ScanCodes => ANDROID,
    };
    built && !learned_missing(c)
}

/// What this device turned out to lack while running, one bit per capability (2026-11-30): a
/// desktop whose graphics opened the pages only on the light limits or a software renderer cannot
/// draw the 3D world (renderer/gpu_choice.rs); a phone whose Android will not let the app use the
/// microphone cannot carry a call (gui/pages/chat/call_gate.rs). Set by the code that found out;
/// process-wide.
static MISSING: AtomicU8 = AtomicU8::new(0);

thread_local! {
    /// ONE THREAD's answer instead of [`MISSING`], for a test that lays a page out as a device that
    /// lacks something, beside tests that must not see it (as `HERE` does for the phone preview).
    static MISSING_HERE: std::cell::Cell<Option<u8>> = const { std::cell::Cell::new(None) };
}

fn bit(c: Capability) -> u8 {
    1 << (c as u8)
}

fn learned_missing(c: Capability) -> bool {
    let bits = MISSING_HERE.with(|h| h.get()).unwrap_or_else(|| MISSING.load(Ordering::Relaxed));
    bits & bit(c) != 0
}

/// This device turned out to lack `c` while running (`missing`), or has it again: [`has`] answers
/// with it from now on, and [`notice_key`] gives the words for why.
pub fn note_missing(c: Capability, missing: bool) {
    if missing {
        MISSING.fetch_or(bit(c), Ordering::Relaxed);
    } else {
        MISSING.fetch_and(!bit(c), Ordering::Relaxed);
    }
}

/// [`note_missing`] for THIS THREAD only, or back to the process's answer with `None` (a test).
pub fn set_missing_here(missing: Option<&[Capability]>) {
    MISSING_HERE.with(|h| h.set(missing.map(|cs| cs.iter().fold(0, |b, c| b | bit(*c)))));
}

/// The i18n key of the words that say why `c` is missing here: what it needs, what this device
/// has, what works instead (data/i18n/en.json, `device.*`).
pub fn notice_key(c: Capability) -> &'static str {
    match c {
        // A desktop whose graphics draw only the pages (the light limits, a software renderer).
        Capability::World3d if !phone() && learned_missing(c) => "device.world_3d_graphics",
        Capability::World3d => "device.world_3d",
        Capability::LaunchPrograms => "device.launch_programs",
        // Words with the website chat's address: {{website}} (chat/call_gate.rs fills it).
        Capability::VoiceCalls => "device.voice_calls",
        // A phone that refused the camera for good; a desktop, which has no camera reader at all.
        Capability::ScanCodes if ANDROID => "device.scan_codes",
        Capability::ScanCodes => "device.scan_codes_desktop",
    }
}

/// Every capability, for the test that each has its words.
pub const ALL: [Capability; 4] = [Capability::World3d, Capability::LaunchPrograms, Capability::VoiceCalls, Capability::ScanCodes];

#[cfg(test)]
mod tests {
    use super::*;

    /// A desktop build has everything until the preview asks for the phone's view, and the
    /// preview takes each away. Seen red 2026-11-14 with `has` answering `true` always:
    /// "World3d in the phone preview".
    #[test]
    fn the_preview_shows_the_phone_view_and_a_desktop_keeps_everything() {
        if ANDROID {
            return;
        }
        set_phone_preview(false);
        if phone() {
            return; // HUMANITY_PHONE_PREVIEW set for this run: nothing to compare against
        }
        // A desktop has no camera reader (gui/scan/): the one thing it lacks by build.
        for c in ALL.into_iter().filter(|c| *c != Capability::ScanCodes) {
            assert!(has(c), "{c:?} on a desktop");
        }
        assert_eq!(has(Capability::ScanCodes), ANDROID, "scanning with a camera is the phone app's");
        set_phone_preview(true);
        for c in [Capability::World3d, Capability::LaunchPrograms] {
            assert!(!has(c), "{c:?} in the phone preview");
        }
        // Calls stay: a phone asks for the microphone when a call starts (chat/call_gate.rs).
        assert!(has(Capability::VoiceCalls), "calls in the phone preview");
        set_phone_preview(false);
    }

    /// One thread's preview answers for that thread and no other, and `None` hands the answer back.
    /// Seen red 2026-11-27 with `set_phone_preview_here` storing nothing: "this thread asked for
    /// the phone's view".
    ///
    /// It never reads the PROCESS-WIDE preview (BUG-560, 2026-12-19): the test above turns that on
    /// and off on a thread of its own, so this one, which once compared two reads of it taken
    /// moments apart, failed now and then in a full run ("another thread's answer moved with this
    /// thread's preview", the flaky-test log, 2026-12-18). Each thread here sets and reads only its
    /// own preview, which is the whole of what this test is about.
    #[test]
    fn a_thread_preview_answers_for_its_own_thread_only() {
        if ANDROID {
            return;
        }
        set_phone_preview_here(Some(true));
        assert!(phone(), "this thread asked for the phone's view");
        // Another thread starts with no preview of its own, and the one it sets stays with it.
        let (started_unset, its_own) = std::thread::spawn(|| {
            let started_unset = HERE.with(|h| h.get()).is_none();
            set_phone_preview_here(Some(false));
            (started_unset, phone())
        })
        .join()
        .expect("the other thread ran");
        assert!(started_unset, "another thread started with this thread's preview");
        assert!(!its_own, "another thread asked for the desktop's view");
        assert!(phone(), "this thread's answer moved with another thread's preview");
        set_phone_preview_here(Some(false));
        assert!(!phone(), "this thread asked for the desktop's view");
        set_phone_preview_here(None);
        assert_eq!(HERE.with(|h| h.get()), None, "None hands the answer back");
    }

    /// Every capability's notice names a key under `device.`, distinct from the others.
    #[test]
    fn each_capability_has_its_own_notice_key() {
        let keys: Vec<&str> = ALL.iter().map(|c| notice_key(*c)).collect();
        for k in &keys {
            assert!(k.starts_with("device."), "{k}");
        }
        let mut sorted = keys.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), keys.len(), "two capabilities share a notice");
    }

    /// A desktop whose graphics opened the pages only (the light limits or a software renderer)
    /// lacks the 3D world, with its own words, and only on the thread that asked; a phone keeps the
    /// phone's words. Seen red 2026-11-30 with `has` ignoring the learned bit: "a desktop that
    /// learned it lacks the 3D world".
    #[test]
    fn a_device_that_learns_it_lacks_something_says_so_with_its_own_words() {
        if ANDROID {
            return;
        }
        set_phone_preview_here(Some(false));
        set_missing_here(Some(&[Capability::World3d]));
        assert!(!has(Capability::World3d), "a desktop that learned it lacks the 3D world");
        assert_eq!(notice_key(Capability::World3d), "device.world_3d_graphics");
        assert!(has(Capability::LaunchPrograms), "only what it learned it lacks");
        let other = std::thread::spawn(|| has(Capability::World3d) || phone()).join().expect("the other thread ran");
        assert!(other, "another thread's answer moved with this thread's");
        set_phone_preview_here(Some(true));
        assert_eq!(notice_key(Capability::World3d), "device.world_3d", "a phone keeps the phone's words");
        set_missing_here(None);
        set_phone_preview_here(None);
    }
}
