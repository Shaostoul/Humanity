//! The camera, as the scanner asks for it (2026-12-08; gui/scan/mod.rs). The Rust boundary of
//! android/java/.../Camera.java, behind a trait so the scanner's rules are host tests with a
//! stand-in, the way chat/mic_access.rs stands between the call gate and Microphone.java.
//!
//! THE RULE this file exists to keep: Android's question about the camera is asked ONLY when the
//! person tapped Scan and the scanner's card said why, never at install (the manifest's CAMERA asks
//! nothing then) and never at start. Nothing but [`CameraAccess::ask`] here reaches
//! `android_jni::camera_ask`, and only the scanner calls it; gui/scan/tests.rs holds both. The
//! camera runs only while the scanner is open: closing it calls [`CameraAccess::stop`].

use super::read::Frame;

/// Why the camera could not run, as `Camera.java` words it (`failed:<why>`). Only a phone's camera
/// reports one (a desktop has none), hence the allowance there.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Why {
    /// The person has not allowed it (Android may have taken back an "Only this time").
    Permission,
    /// This phone has no camera HumanityOS can open.
    NoCamera,
    /// Another app is using the camera.
    InUse,
    /// A policy on the phone (a work profile, a privacy switch) turned the camera off.
    Disabled,
    /// Android took the camera away, as it does when the app leaves the screen.
    Disconnected,
    /// Anything else the camera reported.
    Error,
}

impl Why {
    #[cfg(any(target_os = "android", test))]
    fn parse(word: &str) -> Why {
        match word {
            "permission" => Why::Permission,
            "no_camera" => Why::NoCamera,
            "in_use" => Why::InUse,
            "disabled" => Why::Disabled,
            "disconnected" => Why::Disconnected,
            _ => Why::Error,
        }
    }

    /// The words the scanner shows (data/i18n/en.json, `scan.cam_*`).
    pub(crate) fn words_key(self) -> &'static str {
        match self {
            Why::Permission => "scan.cam_permission",
            Why::NoCamera => "scan.cam_no_camera",
            Why::InUse => "scan.cam_in_use",
            Why::Disabled => "scan.cam_disabled",
            Why::Disconnected => "scan.cam_disconnected",
            Why::Error => "scan.cam_error",
        }
    }
}

/// Where the camera stands.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum CamState {
    #[default]
    Off,
    Opening,
    On,
    Failed(Why),
}

impl CamState {
    /// `Camera.state`'s words: "off", "opening", "on", or "failed:" and why. Anything else is off.
    #[cfg(any(target_os = "android", test))]
    pub(crate) fn parse(text: &str) -> CamState {
        match text {
            "opening" => CamState::Opening,
            "on" => CamState::On,
            _ => match text.strip_prefix("failed:") {
                Some(why) => CamState::Failed(Why::parse(why)),
                None => CamState::Off,
            },
        }
    }
}

/// What the scanner needs to know about, and do with, the camera.
pub(crate) trait CameraAccess {
    /// This device has a camera the app can read codes with: Android. A desktop has no camera
    /// reader (docs/reference/research/2026-12-08-qr-scanning/: a webcam library was not cheap
    /// enough for an optional path), and the scanner says so.
    fn present(&self) -> bool;
    /// The person lets the app use the camera.
    fn allowed(&self) -> bool;
    /// Show Android's question.
    fn ask(&mut self);
    /// Asking again shows Android's question (false before the first ask, and once Android stopped
    /// asking).
    fn can_ask_again(&self) -> bool;
    /// Open Android's settings page for this app.
    fn open_settings(&mut self);
    /// Android will not ask again (`true`), or the person allowed it after all (`false`): what the
    /// device can do changes with it (`device::note_missing(ScanCodes)`).
    fn remember_refused(&mut self, for_good: bool);
    /// Open the camera and start its frames.
    fn start(&mut self);
    /// Stop the camera and forget its last frame.
    fn stop(&mut self);
    fn state(&self) -> CamState;
    /// The newest frame not taken yet.
    fn take(&mut self) -> Option<Frame>;
    /// The camera has a light that can stay on (known once it started).
    fn has_light(&self) -> bool;
    /// Turn the light on or off: false when it cannot.
    fn set_light(&mut self, on: bool) -> bool;
}

/// This device's own camera.
pub(crate) struct Platform;

#[cfg(target_os = "android")]
mod jni {
    pub(super) use humanity_core::platform::android_jni::*;
}

impl CameraAccess for Platform {
    fn present(&self) -> bool {
        cfg!(target_os = "android")
    }

    fn allowed(&self) -> bool {
        #[cfg(target_os = "android")]
        {
            jni::camera_allowed().unwrap_or_else(|e| {
                log::warn!("scan: could not ask Android whether the camera is allowed: {e}");
                false
            })
        }
        #[cfg(not(target_os = "android"))]
        {
            false
        }
    }

    fn ask(&mut self) {
        #[cfg(target_os = "android")]
        if let Err(e) = jni::camera_ask() {
            log::warn!("scan: could not ask Android for the camera: {e}");
        }
    }

    fn can_ask_again(&self) -> bool {
        #[cfg(target_os = "android")]
        {
            jni::camera_can_ask_again().unwrap_or(false)
        }
        #[cfg(not(target_os = "android"))]
        {
            false
        }
    }

    fn open_settings(&mut self) {
        #[cfg(target_os = "android")]
        if let Err(e) = jni::camera_open_settings() {
            log::warn!("scan: could not open Android's settings for the app: {e}");
        }
    }

    fn remember_refused(&mut self, for_good: bool) {
        humanity_core::platform::device::note_missing(humanity_core::platform::device::Capability::ScanCodes, for_good);
    }

    fn start(&mut self) {
        #[cfg(target_os = "android")]
        match jni::camera_start() {
            Ok(why) if why.is_empty() => log::info!("scan: the camera is starting"),
            Ok(why) => log::info!("scan: the camera did not start ({why})"),
            Err(e) => log::warn!("scan: could not start the camera: {e}"),
        }
    }

    fn stop(&mut self) {
        #[cfg(target_os = "android")]
        if let Err(e) = jni::camera_stop() {
            log::warn!("scan: could not stop the camera: {e}");
        }
    }

    fn state(&self) -> CamState {
        #[cfg(target_os = "android")]
        {
            jni::camera_state().map(|s| CamState::parse(&s)).unwrap_or(CamState::Failed(Why::Error))
        }
        #[cfg(not(target_os = "android"))]
        {
            CamState::Off
        }
    }

    fn take(&mut self) -> Option<Frame> {
        #[cfg(target_os = "android")]
        {
            match jni::camera_take() {
                Ok(Some(bytes)) => Frame::from_java(bytes),
                Ok(None) => None,
                Err(e) => {
                    log::warn!("scan: could not take a frame: {e}");
                    None
                }
            }
        }
        #[cfg(not(target_os = "android"))]
        {
            None
        }
    }

    fn has_light(&self) -> bool {
        #[cfg(target_os = "android")]
        {
            jni::camera_has_light().unwrap_or(false)
        }
        #[cfg(not(target_os = "android"))]
        {
            false
        }
    }

    fn set_light(&mut self, on: bool) -> bool {
        #[cfg(target_os = "android")]
        {
            jni::camera_light(on).unwrap_or(false)
        }
        #[cfg(not(target_os = "android"))]
        {
            let _ = on;
            false
        }
    }
}

#[cfg(test)]
thread_local! {
    /// A test's stand-in for THIS THREAD's camera (`with_access` uses it instead of [`Platform`]).
    static STAND_IN: std::cell::RefCell<Option<Box<dyn CameraAccess>>> = const { std::cell::RefCell::new(None) };
}

/// Run `f` with this device's camera (a test's stand-in on its own thread).
pub(crate) fn with_access<R>(f: impl FnOnce(&mut dyn CameraAccess) -> R) -> R {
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

/// Put a stand-in in place for this thread's camera, or take it away with `None` (tests).
#[cfg(test)]
pub(crate) fn set_stand_in(access: Option<Box<dyn CameraAccess>>) {
    STAND_IN.with(|s| *s.borrow_mut() = access);
}
