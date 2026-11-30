//! The microphone's permission, as the call gate asks it (2026-11-30, the village pilot's gap C3;
//! chat/call_gate.rs). The Rust boundary of android/java/.../Microphone.java, behind a trait so the
//! gate's rules are host tests with a stand-in.
//!
//! THE RULE this file exists to keep: Android's question about the microphone is asked ONLY when
//! the person starts or answers a call or joins a voice room, after the gate's card said why,
//! never at install (the manifest's RECORD_AUDIO asks nothing then) and never at start. Nothing
//! but [`MicAccess::ask`] here reaches `android_jni::mic_ask`, and only the gate calls it;
//! `call_gate_tests.rs` holds both.

/// What the gate needs to know about, and do with, the microphone's permission.
pub(crate) trait MicAccess {
    /// This device asks the person before an app may use the microphone: Android. A desktop does
    /// not (its microphone settings are the system's own), and the gate lets a call through.
    fn needs_asking(&self) -> bool;
    /// The person lets the app use the microphone.
    fn allowed(&self) -> bool;
    /// Show Android's question.
    fn ask(&mut self);
    /// Asking again shows Android's question (false before the first ask, and once Android stopped
    /// asking).
    fn can_ask_again(&self) -> bool;
    /// Open Android's settings page for this app.
    fn open_settings(&mut self);
    /// Android will not ask again (`true`), or the person allowed it after all (`false`): what
    /// the device can do changes with it (`device::note_missing(VoiceCalls)`).
    fn remember_refused(&mut self, for_good: bool);
}

/// This device's own answers.
pub(crate) struct Platform;

impl MicAccess for Platform {
    fn needs_asking(&self) -> bool {
        cfg!(target_os = "android")
    }

    fn allowed(&self) -> bool {
        #[cfg(target_os = "android")]
        {
            humanity_core::platform::android_jni::mic_allowed().unwrap_or_else(|e| {
                log::warn!("calls: could not ask Android whether the microphone is allowed: {e}");
                false
            })
        }
        #[cfg(not(target_os = "android"))]
        {
            true
        }
    }

    fn ask(&mut self) {
        #[cfg(target_os = "android")]
        if let Err(e) = humanity_core::platform::android_jni::mic_ask() {
            log::warn!("calls: could not ask Android for the microphone: {e}");
        }
    }

    fn can_ask_again(&self) -> bool {
        #[cfg(target_os = "android")]
        {
            humanity_core::platform::android_jni::mic_can_ask_again().unwrap_or(false)
        }
        #[cfg(not(target_os = "android"))]
        {
            true
        }
    }

    fn open_settings(&mut self) {
        #[cfg(target_os = "android")]
        if let Err(e) = humanity_core::platform::android_jni::mic_open_settings() {
            log::warn!("calls: could not open Android's settings for the app: {e}");
        }
    }

    fn remember_refused(&mut self, for_good: bool) {
        humanity_core::platform::device::note_missing(humanity_core::platform::device::Capability::VoiceCalls, for_good);
    }
}

#[cfg(test)]
thread_local! {
    /// A test's stand-in for THIS THREAD's microphone (`with_access` uses it instead of [`Platform`]).
    static STAND_IN: std::cell::RefCell<Option<Box<dyn MicAccess>>> = const { std::cell::RefCell::new(None) };
}

/// Run `f` with this device's microphone (a test's stand-in on its own thread).
pub(crate) fn with_access<R>(f: impl FnOnce(&mut dyn MicAccess) -> R) -> R {
    #[cfg(test)]
    {
        let taken = STAND_IN.with(|s| s.borrow_mut().take());
        if let Some(mut access) = taken {
            let r = f(access.as_mut());
            STAND_IN.with(|s| *s.borrow_mut() = Some(access));
            return r;
        }
    }
    f(&mut Platform)
}

/// Put a stand-in in place for this thread's microphone, or take it away with `None` (tests).
#[cfg(test)]
pub(crate) fn set_stand_in(access: Option<Box<dyn MicAccess>>) {
    STAND_IN.with(|s| *s.borrow_mut() = access);
}
