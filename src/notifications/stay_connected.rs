//! Staying connected while the phone app is closed (Android rung A4, 2026-11-20;
//! docs/design/platforms.md "Staying connected: the foreground service and UnifiedPush",
//! android/README.md).
//!
//! Android stops an app that is not on the screen, and with it the chat connection, so a phone
//! got no messages or notices while HumanityOS was in the background. The operator, 2026-11-20, on
//! how to keep it connected: "Whichever one you believe is best." The choice, compared in
//! platforms.md: a FOREGROUND SERVICE (`ChatService`, android/java/), which keeps the app's own
//! process and its own connection alive, so no extra app is needed and no third party sees that a
//! message arrived; UnifiedPush (a distributor app such as ntfy wakes the app) can come later as a
//! battery-saving choice. Android's price for a foreground service is a notification in the bar
//! for as long as it runs, so it is the person's choice: Settings, Notifications, "Stay connected
//! while HumanityOS is closed", OFF by default ([`LABEL`], [`HINT`]).
//!
//! What a notice says while the app is closed is decided where it always is
//! (`notifications::decide`, the "What a notice shows" choice): who it is from by default, never
//! the message unless the person chose that. On the locked screen of a phone with a screen lock (a
//! PIN, pattern or password; a swipe-only lock shows every notice whole, Android's rule) it shows
//! a line saying only that something new arrived in HumanityOS, unless the person turns off "Show a
//! line on the locked screen" ([`LOCK_SCREEN_LABEL`], ON by default since 2026-12-01: the operator,
//! "For the tech illiterate default off might be bad"; the Android notice `Backend` in `toast.rs`),
//! and then it shows nothing. The line hides who it is from and the message only where the phone's
//! own "hide sensitive content" setting is on, which its hint says ([`LOCK_SCREEN_HINT`]). The connection stays the app's own, so sealed messages
//! stay sealed end to end.
//!
//! On a desktop the same switch is the base service's (src/base/links.rs, piece 1d), while HumanityOS
//! runs in the background (`background`, piece 1e); everything here does nothing there. A web page cannot hold a connection while closed at all; the website's
//! notices come from Web Push, so the website has no such switch (docs/design/notifications.md).

/// The switch's words (data/i18n/en.json).
pub const LABEL: &str = "notifications.stay_connected";
/// Its hint: what it does, that a notification stays in the bar, that it uses some battery.
pub const HINT: &str = "notifications.stay_connected_hint";
/// The words when Android refused to start it.
pub const REFUSED: &str = "notifications.stay_connected_refused";
/// The words when Android is not letting the app show notices.
pub const BLOCKED: &str = "notifications.android_blocked";
/// The choice of a line on the locked screen (on by default) and its hint, which says the line
/// depends on the phone's own "hide sensitive content" setting.
pub const LOCK_SCREEN_LABEL: &str = "notifications.lock_screen_line";
pub const LOCK_SCREEN_HINT: &str = "notifications.lock_screen_line_hint";

/// Battery savers (2026-11-30, docs/design/mobile-pilot.md gap C1 (c)): many phone makers stop
/// background apps on their own, even a foreground service Android itself would keep. Under the
/// switch, Settings says what to do in plain words ([`BATTERY_LINE`]), whether Android's own
/// battery optimisation already leaves the app alone ([`battery_exempt`]: [`BATTERY_EXEMPT`] or
/// [`BATTERY_NOT_EXEMPT`]), and offers [`BATTERY_OPEN`], which opens Android's list of apps and
/// their battery optimisation ([`open_battery_settings`]; [`BATTERY_NO_SCREEN`] when the phone has
/// none). The list needs no permission; the direct request needs one app stores restrict, so it is
/// never used. A phone maker's own saver (Autostart, background limits) cannot be read by any app,
/// so the line names where it usually is.
pub const BATTERY_LINE: &str = "notifications.battery_line";
pub const BATTERY_EXEMPT: &str = "notifications.battery_exempt";
pub const BATTERY_NOT_EXEMPT: &str = "notifications.battery_not_exempt";
pub const BATTERY_OPEN: &str = "notifications.battery_open";
pub const BATTERY_OPEN_HINT: &str = "notifications.battery_open_hint";
pub const BATTERY_NO_SCREEN: &str = "notifications.battery_no_screen";
/// After a restart or an update (2026-12-01, the operator's phone: nothing arrived after a restart
/// until he opened the app once). Since 2026-12-04 (BUG-462) the app reconnects by itself: the
/// restart receiver (android/java/.../Boot.java, on while the switch is, [`follow_restarts`])
/// loads the library and runs the connection with no window (engine/connection_only.rs), when the
/// identity opens without the person ("Remember on this device"). The line says so, and that with
/// a passphrase or a Quick PIN the person still opens the app once, and that Android tells an app
/// of a restart only after the phone's first unlock (its rule, Google's: the app's folder cannot
/// be read before it).
pub const BATTERY_RESTART: &str = "notifications.battery_restart";

/// Whether Android's battery optimisation already leaves the app alone: `None` on a desktop, or
/// when Android could not be asked.
pub fn battery_exempt() -> Option<bool> {
    #[cfg(target_os = "android")]
    {
        match humanity_core::platform::android_jni::battery_exempt() {
            Ok(exempt) => Some(exempt),
            Err(e) => {
                log::warn!("notifications: could not ask Android about its battery optimisation: {e}");
                None
            }
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        None
    }
}

/// Open Android's battery optimisation list over the app: false when this phone has none (or on a
/// desktop, which has none).
pub fn open_battery_settings() -> bool {
    #[cfg(target_os = "android")]
    {
        match humanity_core::platform::android_jni::battery_settings_open() {
            Ok(opened) => opened,
            Err(e) => {
                log::warn!("notifications: the battery optimisation list did not open: {e}");
                false
            }
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        false
    }
}

/// Start or stop the stay-connected service to match `on`. False when Android refused to start
/// it (Android 12 and later refuse while the app is in the background; Settings says so). On a
/// desktop nothing, and true.
pub fn apply(on: bool) -> bool {
    #[cfg(target_os = "android")]
    {
        use humanity_core::i18n::t;
        use humanity_core::platform::android_jni as jni;
        let result = if on {
            jni::service_start(
                t("notifications.android_channel_connection"),
                t("notifications.android_ongoing_title"),
                t("notifications.android_ongoing_text"),
            )
        } else {
            jni::service_stop().map(|()| true)
        };
        match result {
            Ok(started) => {
                log::info!("stay connected: {}", if !on { "stopped" } else if started { "started" } else { "refused by Android" });
                started
            }
            Err(e) => {
                log::warn!("stay connected: {e}");
                false
            }
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = on;
        true
    }
}

/// Have Android start staying connected again by itself after a restart or an update, or not: the
/// restart receiver (android/java/.../Boot.java, 2026-12-04, BUG-462) is on exactly while the
/// switch is. Called at every start of the phone app (src/android.rs), whichever way the switch is
/// set, and whenever the person changes it (Settings, the first run's step). On a desktop nothing.
///
/// Not part of [`apply`]: a run with no window that ends by itself (its identity would not open)
/// takes the service down with `apply(false)` and must leave the receiver on for the next restart.
pub fn follow_restarts(on: bool) {
    #[cfg(target_os = "android")]
    {
        if let Err(e) = humanity_core::platform::android_jni::boot_follow(on) {
            log::warn!("stay connected: the restart receiver could not be turned {}: {e}", if on { "on" } else { "off" });
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = on;
    }
}

/// Ask Android to let the app show notices (Android 13 and later, where they are off until the
/// person allows them; the dialog is Android's own). Asked when the person turns staying connected
/// on, the moment its purpose is plain, and as the app starts once the first run is done
/// ([`ask_at_start`]). Nothing on a desktop.
pub fn ask_for_notices() {
    #[cfg(test)]
    ASKED.with(|n| n.set(n.get() + 1));
    #[cfg(target_os = "android")]
    {
        // The activity was handed to humanity-core by the entry point (src/android.rs).
        if let Err(e) = humanity_core::platform::android_jni::notices_ask() {
            log::warn!("notifications: could not ask Android to allow them: {e}");
        }
    }
}

// How many times this thread asked Android to allow notices (tests only: what an ask produced).
// A plain comment: rustc ignores a doc comment on a macro call (unused_doc_comments).
#[cfg(test)]
thread_local! {
    pub(crate) static ASKED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Whether the app asks Android to allow notices as it starts (2026-12-01, the operator's phone
/// test of v0.1581.0: messages reached the bell, and nothing ever reached Android's bar or locked
/// screen). The app targets Android 15 (android/build-apk.sh), so on Android 13 and later Android
/// drops every notice of an app the person has not allowed, without a word; until today the app
/// asked only when the person turned staying connected on, so anyone who left it off (the
/// default), said Not now on the first run, or set the app up before that offer existed was never
/// asked and never got a notice. Now it asks at every start once the first run is done (a new
/// person is not asked over the first run's own screens) and while their notices are on
/// (Settings, Notifications, the `notifications.desktop` switch). `Notices.ask` returns at once when they are allowed,
/// and Android itself stops showing the question after the person has refused it twice, so this
/// never nags.
pub fn ask_at_start(completed_onboarding: bool, notices_on: bool) -> bool {
    completed_onboarding && notices_on
}

/// Whether the phone lets the app show notices: `Some(false)` when Android blocks them (Settings
/// says how to allow them), `None` on a desktop.
pub fn notices_allowed() -> Option<bool> {
    #[cfg(target_os = "android")]
    {
        match humanity_core::platform::android_jni::notices_allowed() {
            Ok(allowed) => Some(allowed),
            Err(e) => {
                log::warn!("notifications: could not ask Android whether they are allowed: {e}");
                None
            }
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Off unless the person turns it on, a config.json from before it reads off, and its words
    /// say what Android will do: a notification in the bar, some battery. Seen red 2026-11-20 with
    /// the hint written "it uses some power": "the hint must say it uses some battery: ...".
    #[test]
    fn notices_are_asked_for_at_start_whatever_staying_connected_is() {
        // Once the first run is done and notices are on; never over the first run, never when the
        // person turned notices off.
        assert!(ask_at_start(true, true));
        assert!(!ask_at_start(false, true), "a new person is not asked over the first run's screens");
        assert!(!ask_at_start(true, false), "notices turned off: nothing to ask for");
        // The phone's start asks outside the stay-connected branch. Seen red 2026-12-01 against
        // v0.1581.0's src/android.rs, which asked only when staying connected was turned on:
        // "the phone's start never asks Android to allow notices".
        let src = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("src/android.rs")).unwrap();
        let ask = src.find("stay_connected::ask_at_start(").expect("the phone's start never asks Android to allow notices");
        let branch = src.find("if config.notifications.stay_connected {").expect("the stay-connected start");
        let branch_end = branch + src[branch..].find('}').unwrap();
        assert!(ask > branch_end, "the ask must not sit inside the stay-connected branch");
    }

    #[test]
    fn staying_connected_is_off_by_default_and_says_what_it_costs() {
        assert!(!crate::notifications::LocalSettings::default().stay_connected);
        let old: crate::notifications::LocalSettings = serde_json::from_str(r#"{"desktop":true,"tray":true}"#).unwrap();
        assert!(!old.stay_connected, "a config.json from before it: off");
        let en: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/i18n/en.json")).unwrap()).unwrap();
        let words = |key: &str| en.pointer(&format!("/{}", key.replace('.', "/"))).and_then(|v| v.as_str()).map(str::to_string);
        for key in [
            LABEL,
            HINT,
            REFUSED,
            BLOCKED,
            "notifications.android_channel_connection",
            "notifications.android_channel_messages",
            "notifications.android_ongoing_title",
            "notifications.android_ongoing_text",
            "notifications.android_locked_body",
        ] {
            assert!(words(key).is_some_and(|w| !w.is_empty()), "{key} is not in en.json");
        }
        // After a restart or an update it reconnects by itself with a remembered identity (since
        // 2026-12-04, BUG-462); with a passphrase or a Quick PIN the line says to open it once, and
        // it names the first-unlock wait as Android's rule, Google's (CLAUDE.md, saying what we
        // will not build and why). Seen red 2026-12-01 with the key missing from en.json:
        // "notifications.battery_restart is not in en.json". Seen red 2026-12-04 against the line
        // before the restart receiver: "the restart line must say it comes back by itself".
        let restart = words(BATTERY_RESTART).unwrap_or_else(|| panic!("{BATTERY_RESTART} is not in en.json")).to_lowercase();
        assert!(restart.contains("restart") && restart.contains("open humanityos once"), "the restart line must say to open HumanityOS once after a restart: {restart}");
        assert!(restart.contains("comes back by itself"), "the restart line must say it comes back by itself: {restart}");
        assert!(restart.contains("remember on this device"), "the restart line must name the unlock choice it needs: {restart}");
        assert!(restart.contains("its rule, google's"), "the restart line must name the first-unlock wait as Android's rule: {restart}");
        let hint = words(HINT).unwrap().to_lowercase();
        assert!(hint.contains("notification in the bar"), "the hint must say a notification stays in the bar: {hint}");
        assert!(hint.contains("battery"), "the hint must say it uses some battery: {hint}");
        assert!(hint.contains("off unless you turn it on"), "the hint must say it is off by default: {hint}");
    }

    /// A locked phone with a screen lock shows a line unless the person turns it off (ON by default
    /// since 2026-12-01, the operator's decision), a config.json from before the choice reads it on,
    /// and the choice's hint says what the locked screen shows and that the line depends on the
    /// phone's own "hide sensitive content" setting and that, with it off, the whole notice shows
    /// (the review's finding 1). The Java's side is held by `platform::android_java`'s
    /// `message_notices_show_nothing_on_a_locked_screen_by_default`. Seen red 2026-11-20 before
    /// the words were in en.json: "notifications.lock_screen_line is not in en.json". Seen red
    /// 2026-12-01 against the default of off: "the line is on by default".
    ///
    /// (The test that sat here, `on_a_desktop_nothing_happens`, called the desktop's stubs, which
    /// return constants, so it could not fail on anything that mattered; the review said so and
    /// it was removed on 2026-11-20.)
    #[test]
    fn a_locked_phone_shows_a_line_unless_the_person_turns_it_off() {
        assert!(crate::notifications::LocalSettings::default().lock_screen_line, "the line is on by default");
        let old: crate::notifications::LocalSettings = serde_json::from_str(r#"{"desktop":true,"stay_connected":true}"#).unwrap();
        assert!(old.lock_screen_line, "a config.json from before it: on");
        let en: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/i18n/en.json")).unwrap()).unwrap();
        let words = |key: &str| en.pointer(&format!("/{}", key.replace('.', "/"))).and_then(|v| v.as_str()).map(str::to_string);
        assert!(words(LOCK_SCREEN_LABEL).is_some_and(|w| !w.is_empty()), "{LOCK_SCREEN_LABEL} is not in en.json");
        let hint = words(LOCK_SCREEN_HINT).unwrap_or_else(|| panic!("{LOCK_SCREEN_HINT} is not in en.json"));
        assert!(hint.contains("On unless you turn it off"), "the hint must say it is on by default: {hint}");
        assert!(hint.contains("only that something new arrived in HumanityOS"), "the hint must say what the locked screen shows: {hint}");
        assert!(hint.contains("Hide sensitive content"), "the hint must name the phone's own setting: {hint}");
        assert!(hint.contains("shows the whole notice"), "the hint must say what shows when that setting is off: {hint}");
    }
}
