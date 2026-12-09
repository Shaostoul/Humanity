//! The Java the phone app carries, and every call the Rust side makes into it (Android rungs A1
//! and A4, 2026-11-20; android/README.md "The Java in the APK").
//!
//! The app is a NativeActivity, so until now the APK held no Java at all. Two things need some:
//! a foreground service (rung A4, "stay connected while closed") is a Java class Android
//! instantiates itself, and Android's key store is a Java interface (since then the window's
//! insets, `VisibleArea`, and Attach's document picker, `PickFiles`, an activity of its own because
//! only an activity receives a picker's answer, 2026-11-23; and since 2026-12-04 the keyboard's text
//! connection, `TextInput`, src/gui/text_input.rs, BUG-461). The Java is a few small
//! classes under `android/java/`, compiled by android/build-apk.sh with `javac` against the
//! platform's android.jar and turned into `classes.dex` with `d8`, both from the SDK on GitHub's
//! runner (no Gradle). The key store's work is done in Java (`KeyStoreBridge`) rather than as a
//! chain of JNI calls from Rust because `javac` checks every Android class, method and argument
//! against android.jar when the APK is built, where a JNI call names a method in a string that
//! only fails on a phone.
//!
//! What `javac` cannot check is the other direction: that each call Rust makes (a class, a
//! method, a JNI signature, below) names a method the Java declares with those argument types.
//! [`ALL`] lists them, and the test beside it reads the Java sources and fails on any mismatch.

/// The app's Java package (the manifest's `package`).
pub const PACKAGE: &str = "us.united_humanity.humanityos";

/// One static method the Rust side calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JavaCall {
    /// The class's simple name, in [`PACKAGE`].
    pub class: &'static str,
    pub method: &'static str,
    /// The JNI signature, as `javap -s` prints it.
    pub sig: &'static str,
}

impl JavaCall {
    /// The class's binary name, as `ClassLoader.loadClass` takes it.
    pub fn class_name(&self) -> String {
        format!("{PACKAGE}.{}", self.class)
    }
}

/// Make a fresh sealing key under an alias (replacing any): returns where it lives
/// (`key_wrap::Protection` codes), plus `key_wrap::UNLOCKED_ONLY` when it carries Android's
/// unlocked-only rule (`key_wrap::KeyInfo::from_code`).
pub const KEY_CREATE: JavaCall = JavaCall { class: "KeyStoreBridge", method: "create", sig: "(Ljava/lang/String;)I" };
/// Seal bytes with an alias's key and associated data: returns the nonce, then the sealed bytes.
pub const KEY_SEAL: JavaCall = JavaCall { class: "KeyStoreBridge", method: "seal", sig: "(Ljava/lang/String;[B[B)[B" };
/// Open sealed bytes (alias, nonce, sealed, associated data): null when the key is gone.
pub const KEY_UNSEAL: JavaCall = JavaCall { class: "KeyStoreBridge", method: "unseal", sig: "(Ljava/lang/String;[B[B[B)[B" };
/// Delete an alias's key.
pub const KEY_FORGET: JavaCall = JavaCall { class: "KeyStoreBridge", method: "forget", sig: "(Ljava/lang/String;)V" };
/// Start the stay-connected service (context, channel name, title, text): false when Android
/// refused it.
pub const SERVICE_START: JavaCall = JavaCall {
    class: "ChatService",
    method: "start",
    sig: "(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Z",
};
/// Stop it.
pub const SERVICE_STOP: JavaCall = JavaCall { class: "ChatService", method: "stop", sig: "(Landroid/content/Context;)V" };
/// Post a notice (context, channel name, tag, title, body, whether the person chose a line on the
/// locked screen, that line's title, that line's body, and since 2026-11-30 what a tap opens: the
/// server, the conversation and the room, through `Arrive`).
pub const NOTICE_SHOW: JavaCall = JavaCall {
    class: "Notices",
    method: "show",
    sig: "(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;ZLjava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
};
/// Take a notice back by its tag.
pub const NOTICE_WITHDRAW: JavaCall = JavaCall { class: "Notices", method: "withdraw", sig: "(Landroid/content/Context;Ljava/lang/String;)V" };
/// Whether Android lets the app show notices.
pub const NOTICES_ALLOWED: JavaCall = JavaCall { class: "Notices", method: "allowed", sig: "(Landroid/content/Context;)Z" };
/// Ask the person to allow notices (Android 13 and later; nothing earlier).
pub const NOTICES_ASK: JavaCall = JavaCall { class: "Notices", method: "ask", sig: "(Landroid/app/Activity;)V" };
/// Start keeping the window's insets: the system bars, a display cutout, the on-screen keyboard
/// (2026-11-22, src/gui/visible_area.rs).
pub const VISIBLE_AREA_LISTEN: JavaCall = JavaCall { class: "VisibleArea", method: "listen", sig: "(Landroid/app/Activity;)V" };
/// The latest insets (left, top, right, bottom, in the window's pixels): null before Android first
/// reported them.
pub const VISIBLE_AREA_INSETS: JavaCall = JavaCall { class: "VisibleArea", method: "insets", sig: "()[I" };

/// Open Android's document picker over the app, for Attach (2026-11-23, PickFiles.java; the app's
/// own file browser cannot see the phone's pictures under scoped storage).
pub const PICK_FILES_START: JavaCall = JavaCall { class: "PickFiles", method: "start", sig: "(Landroid/app/Activity;)V" };
/// The picker's answer, taken: "picked" then each chosen document's URI, "cancelled", or "failed"
/// then why; null while the person has not answered.
pub const PICK_FILES_TAKE: JavaCall = JavaCall { class: "PickFiles", method: "take", sig: "()[Ljava/lang/String;" };
/// A chosen document's name and size in bytes ("-1" when its provider does not know it).
pub const PICK_FILES_DESCRIBE: JavaCall = JavaCall {
    class: "PickFiles",
    method: "describe",
    sig: "(Landroid/content/Context;Ljava/lang/String;)[Ljava/lang/String;",
};
/// Copy a chosen document, streamed, into a file in the app's folder, at most so many bytes: the
/// bytes copied, or -1 when it holds more.
pub const PICK_FILES_COPY: JavaCall = JavaCall {
    class: "PickFiles",
    method: "copy",
    sig: "(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;J)J",
};

/// Stream the downloaded, checked update (its file name in the app's `updates` folder) into a
/// PackageInstaller session without committing it, by itself (no question, where Android allows it;
/// with the SHA-256 the signed release manifest names, other bytes refused) or asking the person
/// (2026-11-27, a session since 2026-11-28; UpdateInstall.java, src/updater/phone.rs): "" once
/// staged, a "needs-person:" word when an install by itself needs the person, otherwise why not.
pub const UPDATE_STAGE: JavaCall = JavaCall {
    class: "UpdateInstall",
    method: "stage",
    sig: "(Landroid/app/Activity;Ljava/lang/String;ZLjava/lang/String;)Ljava/lang/String;",
};
/// Inspect a downloaded update APK (its file name in the app's `updates` folder) before any of the
/// smaller update's files are fetched on its word (2026-12-04, BUG-460; UpdateInstall.java,
/// src/updater/phone.rs `inspect`): {"same-key", its version name, the data manifest it carries} when
/// Android's APK verifier finds it signed with the installed app's certificate and it is this app,
/// {"other-key", why} when not, {"failed", why} when it cannot be read.
pub const UPDATE_INSPECT: JavaCall = JavaCall {
    class: "UpdateInstall",
    method: "inspect",
    sig: "(Landroid/content/Context;Ljava/lang/String;)[Ljava/lang/String;",
};
/// Hand the staged session to Android: "" once committed, otherwise why not.
pub const UPDATE_COMMIT: JavaCall = JavaCall { class: "UpdateInstall", method: "commit", sig: "(Landroid/app/Activity;)Ljava/lang/String;" };
/// Drop the staged session (the person came back before it was handed over).
pub const UPDATE_ABANDON: JavaCall = JavaCall { class: "UpdateInstall", method: "abandon", sig: "(Landroid/app/Activity;)V" };
/// At start: drop every session of the app's own left from an earlier run.
pub const UPDATE_CLEAR: JavaCall = JavaCall { class: "UpdateInstall", method: "clear", sig: "(Landroid/content/Context;)V" };
/// Whether the network in use is metered (mobile data): an install by itself downloads on its own
/// only on an unmetered one unless the person allowed mobile data (2026-11-28).
pub const NETWORK_METERED: JavaCall = JavaCall { class: "UpdateInstall", method: "metered", sig: "(Landroid/content/Context;)Z" };
/// Whether the screen is on: with it off, an install by itself need not wait (2026-11-28).
pub const SCREEN_ON: JavaCall = JavaCall { class: "UpdateInstall", method: "screenOn", sig: "(Landroid/content/Context;)Z" };
/// Whether the phone is plugged in to charge: with "Only while charging" on, a download or install by
/// itself waits for the charger (2026-11-29).
pub const CHARGING: JavaCall = JavaCall { class: "UpdateInstall", method: "charging", sig: "(Landroid/content/Context;)Z" };
/// Android's answer about the session, taken: "confirm", "declined", or "failed" then a word for
/// why and Android's message; null while none waits (2026-11-28).
pub const UPDATE_TAKE: JavaCall = JavaCall { class: "UpdateInstall", method: "take", sig: "()[Ljava/lang/String;" };

/// No graphics adapter could draw the pages (2026-11-30, NoGpu.java, src/engine/no_gpu.rs): Android's
/// own dialog with the words (activity, title, body, the open button, the website chat's address,
/// the close button).
pub const NO_GPU_SHOW: JavaCall = JavaCall {
    class: "NoGpu",
    method: "show",
    sig: "(Landroid/app/Activity;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
};

/// Whether the person lets the app use the microphone (2026-11-30, Microphone.java; asked only when a
/// call starts, src/gui/pages/chat/call_gate.rs).
pub const MIC_ALLOWED: JavaCall = JavaCall { class: "Microphone", method: "allowed", sig: "(Landroid/content/Context;)Z" };
/// Ask for the microphone with Android's own question.
pub const MIC_ASK: JavaCall = JavaCall { class: "Microphone", method: "ask", sig: "(Landroid/app/Activity;)V" };
/// Whether asking again shows Android's question (false once Android stopped asking).
pub const MIC_CAN_ASK_AGAIN: JavaCall = JavaCall { class: "Microphone", method: "canAskAgain", sig: "(Landroid/app/Activity;)Z" };
/// Open Android's settings page for this app, where the microphone can be allowed.
pub const MIC_OPEN_SETTINGS: JavaCall = JavaCall { class: "Microphone", method: "openSettings", sig: "(Landroid/app/Activity;)V" };

/// Whether the person lets the app use the camera (2026-12-08, Camera.java; asked only when the
/// person taps Scan, src/gui/scan/).
pub const CAMERA_ALLOWED: JavaCall = JavaCall { class: "Camera", method: "allowed", sig: "(Landroid/content/Context;)Z" };
/// Ask for the camera with Android's own question.
pub const CAMERA_ASK: JavaCall = JavaCall { class: "Camera", method: "ask", sig: "(Landroid/app/Activity;)V" };
/// Whether asking again shows Android's question (false once Android stopped asking).
pub const CAMERA_CAN_ASK_AGAIN: JavaCall = JavaCall { class: "Camera", method: "canAskAgain", sig: "(Landroid/app/Activity;)Z" };
/// Open Android's settings page for this app, where the camera can be allowed.
pub const CAMERA_OPEN_SETTINGS: JavaCall = JavaCall { class: "Camera", method: "openSettings", sig: "(Landroid/app/Activity;)V" };
/// Open the back camera and start its frames: "" when on its way, else why not.
pub const CAMERA_START: JavaCall = JavaCall { class: "Camera", method: "start", sig: "(Landroid/app/Activity;)Ljava/lang/String;" };
/// Stop the camera and forget its last frame.
pub const CAMERA_STOP: JavaCall = JavaCall { class: "Camera", method: "stop", sig: "()V" };
/// "off", "opening", "on", or "failed:" and why (src/gui/scan/camera.rs `CamState::parse`).
pub const CAMERA_STATE: JavaCall = JavaCall { class: "Camera", method: "state", sig: "()Ljava/lang/String;" };
/// The newest frame not taken yet (a 12-byte header, then the brightness), or null
/// (src/gui/scan/read.rs `Frame::from_java`).
pub const CAMERA_TAKE: JavaCall = JavaCall { class: "Camera", method: "take", sig: "(Landroid/app/Activity;)[B" };
/// Whether the camera has a light that can stay on.
pub const CAMERA_HAS_LIGHT: JavaCall = JavaCall { class: "Camera", method: "hasLight", sig: "()Z" };
/// Turn the light on or off: false when it cannot.
pub const CAMERA_LIGHT: JavaCall = JavaCall { class: "Camera", method: "light", sig: "(Z)Z" };

/// What arrived from outside the app, taken (2026-11-30, Arrive.java, src/links/mod.rs): {"notice",
/// server, conversation, room} for a tap on a message notice, {"link", the link} for a humanityos://
/// link; null while nothing waits.
pub const ARRIVE_TAKE: JavaCall = JavaCall { class: "Arrive", method: "take", sig: "()[Ljava/lang/String;" };
/// Whether Android already leaves the app out of its battery optimisation (2026-11-30,
/// src/notifications/stay_connected.rs); needs no permission.
pub const BATTERY_EXEMPT: JavaCall = JavaCall { class: "ChatService", method: "batteryExempt", sig: "(Landroid/content/Context;)Z" };
/// Open Android's battery optimisation list (the list, which needs no permission; never the direct
/// request): false when this phone has no such screen.
pub const BATTERY_SETTINGS_OPEN: JavaCall = JavaCall { class: "ChatService", method: "openBatterySettings", sig: "(Landroid/app/Activity;)Z" };
/// Turn the restart receiver on or off to match Stay connected (2026-12-04, BUG-462: `Boot` starts
/// staying connected again after a restart or an update, only while the person has it on;
/// src/notifications/stay_connected.rs `follow_restarts`).
pub const BOOT_FOLLOW: JavaCall = JavaCall { class: "Boot", method: "follow", sig: "(Landroid/content/Context;Z)V" };

/// A text box took the focus (2026-12-04, BUG-461, src/gui/text_input.rs): the keyboard's copy starts
/// as its text and selection (UTF-16), a secret box asks for a password keyboard, the last int is the
/// copy's number.
pub const TEXT_INPUT_START: JavaCall =
    JavaCall { class: "TextInput", method: "start", sig: "(Landroid/app/Activity;Ljava/lang/String;IIZI)V" };
/// The box changed by itself: the copy is put right (text, selection, the copy's number).
pub const TEXT_INPUT_SYNC: JavaCall = JavaCall { class: "TextInput", method: "sync", sig: "(Landroid/app/Activity;Ljava/lang/String;III)V" };
/// The focused box was tapped: the keyboard opens again (BUG-451).
pub const TEXT_INPUT_SHOW: JavaCall = JavaCall { class: "TextInput", method: "show", sig: "(Landroid/app/Activity;)V" };
/// No box has the focus: the keyboard closes.
pub const TEXT_INPUT_STOP: JavaCall = JavaCall { class: "TextInput", method: "stop", sig: "(Landroid/app/Activity;)V" };
/// The keyboard's reports since the last call (seven strings each), taken; null when none.
pub const TEXT_INPUT_TAKE: JavaCall = JavaCall { class: "TextInput", method: "take", sig: "()[Ljava/lang/String;" };
/// Wait (up to 30 s) until the keyboard changes its copy: true when it did.
pub const TEXT_INPUT_WAIT: JavaCall = JavaCall { class: "TextInput", method: "waitForChange", sig: "()Z" };

/// Every call, for the test against the Java sources.
pub const ALL: [JavaCall; 50] = [
    KEY_CREATE,
    KEY_SEAL,
    KEY_UNSEAL,
    KEY_FORGET,
    SERVICE_START,
    SERVICE_STOP,
    NOTICE_SHOW,
    NOTICE_WITHDRAW,
    NOTICES_ALLOWED,
    NOTICES_ASK,
    VISIBLE_AREA_LISTEN,
    VISIBLE_AREA_INSETS,
    PICK_FILES_START,
    PICK_FILES_TAKE,
    PICK_FILES_DESCRIBE,
    PICK_FILES_COPY,
    UPDATE_STAGE,
    UPDATE_INSPECT,
    UPDATE_COMMIT,
    UPDATE_ABANDON,
    UPDATE_CLEAR,
    UPDATE_TAKE,
    NETWORK_METERED,
    SCREEN_ON,
    CHARGING,
    NO_GPU_SHOW,
    MIC_ALLOWED,
    MIC_ASK,
    MIC_CAN_ASK_AGAIN,
    MIC_OPEN_SETTINGS,
    CAMERA_ALLOWED,
    CAMERA_ASK,
    CAMERA_CAN_ASK_AGAIN,
    CAMERA_OPEN_SETTINGS,
    CAMERA_START,
    CAMERA_STOP,
    CAMERA_STATE,
    CAMERA_TAKE,
    CAMERA_HAS_LIGHT,
    CAMERA_LIGHT,
    ARRIVE_TAKE,
    BATTERY_EXEMPT,
    BATTERY_SETTINGS_OPEN,
    TEXT_INPUT_START,
    TEXT_INPUT_SYNC,
    TEXT_INPUT_SHOW,
    TEXT_INPUT_STOP,
    TEXT_INPUT_TAKE,
    TEXT_INPUT_WAIT,
    BOOT_FOLLOW,
];

/// The JNI descriptor of a Java type as the sources write it (the few the calls use).
#[cfg(test)]
fn descriptor(java: &str) -> Option<String> {
    Some(match java {
        "int" => "I".into(),
        "long" => "J".into(),
        "boolean" => "Z".into(),
        "void" => "V".into(),
        "byte[]" => "[B".into(),
        "int[]" => "[I".into(),
        "String" => "Ljava/lang/String;".into(),
        "String[]" => "[Ljava/lang/String;".into(),
        "Context" => "Landroid/content/Context;".into(),
        "Activity" => "Landroid/app/Activity;".into(),
        _ => return None,
    })
}

/// The JNI signature of every `public static` method in a Java source, by name.
#[cfg(test)]
fn java_signatures(src: &str) -> std::collections::BTreeMap<String, String> {
    let mut out = std::collections::BTreeMap::new();
    for line in src.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("public static ") else { continue };
        let Some(open) = rest.find('(') else { continue };
        let Some(close) = rest.find(')') else { continue };
        let head: Vec<&str> = rest[..open].split_whitespace().collect();
        let [ret, name] = head[..] else { continue };
        let mut sig = String::from("(");
        let mut ok = true;
        for param in rest[open + 1..close].split(',').map(str::trim).filter(|p| !p.is_empty()) {
            let ty = param.split_whitespace().find(|w| *w != "final").unwrap_or("");
            match descriptor(ty) {
                Some(d) => sig.push_str(&d),
                None => ok = false,
            }
        }
        sig.push(')');
        match descriptor(ret) {
            Some(d) if ok => {
                sig.push_str(&d);
                out.insert(name.to_string(), sig);
            }
            _ => {
                out.insert(name.to_string(), format!("<a type the test does not know: {line}>"));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// Each call Rust makes names a `public static` method its Java class declares with exactly
    /// that JNI signature. Seen red 2026-11-20 with KEY_SEAL's signature written
    /// "(Ljava/lang/String;[B)[B" (the associated data left out): "KeyStoreBridge.seal: Rust calls
    /// (Ljava/lang/String;[B)[B, the Java declares (Ljava/lang/String;[B[B)[B".
    #[test]
    fn every_call_rust_makes_matches_the_java() {
        let dir = Path::new(env!("HUMANITY_REPO_ROOT")).join("android/java").join(PACKAGE.replace('.', "/"));
        let mut problems = Vec::new();
        for call in ALL {
            let path = dir.join(format!("{}.java", call.class));
            let src = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            assert!(src.contains(&format!("package {PACKAGE};")), "{} is not in package {PACKAGE}", path.display());
            match java_signatures(&src).get(call.method) {
                Some(sig) if sig == call.sig => {}
                Some(sig) => problems.push(format!("{}.{}: Rust calls {}, the Java declares {sig}", call.class, call.method, call.sig)),
                None => problems.push(format!("{}.{}: no public static method of that name", call.class, call.method)),
            }
        }
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    fn java(class: &str) -> String {
        let path = Path::new(env!("HUMANITY_REPO_ROOT")).join("android/java").join(PACKAGE.replace('.', "/")).join(format!("{class}.java"));
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    /// The text of the method that starts with `head` (up to its closing brace at the method's own
    /// indentation), with `//` comments taken out.
    fn method<'a>(src: &'a str, head: &str) -> String {
        let start = src.find(head).unwrap_or_else(|| panic!("no method {head:?}"));
        let indent = src[..start].rsplit('\n').next().unwrap_or("").len();
        let close = format!("\n{}}}", " ".repeat(indent));
        let end = src[start..].find(&close).map(|e| start + e + close.len()).unwrap_or(src.len());
        src[start..end].lines().map(|l| l.split("//").next().unwrap_or("")).collect::<Vec<_>>().join("\n")
    }

    /// A message notice shows NOTHING on a locked phone's SECURE lock screen (a PIN, pattern or
    /// password; Android's own word for VISIBILITY_SECRET is "secure lockscreen", and a swipe-only
    /// lock shows every notice whole) unless the person chose the line (Settings, Notifications,
    /// off by default): VISIBILITY_SECRET. VISIBILITY_PRIVATE shows the
    /// whole notice there on every phone whose "hide sensitive content" setting is off, which is
    /// Android's default, so it is used only on the person's choice; VISIBILITY_PUBLIC never (the
    /// review's finding 1, 2026-11-20). Seen red 2026-11-20 against the Notices.java that set
    /// VISIBILITY_PRIVATE on every notice: "Notices.show sets the visibility without the person's
    /// choice".
    #[test]
    fn message_notices_show_nothing_on_a_locked_screen_by_default() {
        let src = java("Notices");
        assert!(!src.contains("VISIBILITY_PUBLIC"), "a notice is never fully public on a locked screen");
        let show = method(&src, "public static void show(");
        assert!(show.contains("setVisibility(lockScreenVisibility(lockScreenLine))"), "Notices.show sets the visibility without the person's choice:\n{show}");
        assert!(!show.contains("VISIBILITY_PRIVATE") && !show.contains("VISIBILITY_SECRET"), "Notices.show picks a visibility of its own:\n{show}");
        let choice = method(&src, "static int lockScreenVisibility(boolean lineChosen)");
        let default_branch = choice.rsplit_once("if (lineChosen)").map(|(_, rest)| rest).unwrap_or("");
        let after_if = default_branch.split_once('}').map(|(_, rest)| rest).unwrap_or("");
        assert!(after_if.contains("return Notification.VISIBILITY_SECRET;"), "without the person's choice a notice is VISIBILITY_SECRET:\n{choice}");
        assert!(!after_if.contains("VISIBILITY_PRIVATE"), "VISIBILITY_PRIVATE outside the person's choice:\n{choice}");
    }

    /// The line on the locked screen (on by default since 2026-12-01, the operator: "For the tech
    /// illiterate default off might be bad") names nobody: whenever a notice is VISIBILITY_PRIVATE
    /// it carries a public version, built from the app's name and the fixed locked words only, never
    /// the notice's own title (who it is from) or body (the message); the Rust side hands Java those
    /// two and nothing of the message (notifications/toast.rs, the Android Backend). Seen red
    /// 2026-12-01 with the public version's `setContentTitle(publicTitle)` changed to
    /// `setContentTitle(title)`: "the locked line's public version is the app's name and the locked
    /// words".
    #[test]
    fn the_locked_screen_line_names_nobody() {
        let show = method(&java("Notices"), "public static void show(");
        let (before, rest) = show.split_once("b.setPublicVersion(").expect("Notices.show gives a public version");
        assert!(before.trim_end().ends_with("if (lockScreenLine) {"), "the public version goes with every VISIBILITY_PRIVATE notice (the line chosen):\n{show}");
        let public = rest.split_once(".build());").map(|(p, _)| p).unwrap_or(rest);
        assert!(public.contains(".setContentTitle(publicTitle)") && public.contains(".setContentText(publicBody)"), "the locked line's public version is the app's name and the locked words:\n{public}");
        for own in ["(title)", "(body)", "BigTextStyle"] {
            assert!(!public.contains(own), "the locked line's public version shows the notice's own {own}:\n{public}");
        }
        let toast = std::fs::read_to_string(Path::new(env!("HUMANITY_REPO_ROOT")).join("src/notifications/toast.rs")).unwrap().replace("\r\n", "\n");
        let android = toast.split_once("lock_screen_line: t.lock_screen_line,").map(|(_, r)| r).expect("the Android Backend passes the choice");
        let words: Vec<&str> = android.lines().map(str::trim).filter(|l| !l.is_empty()).take(2).collect();
        assert_eq!(words, ["public_title: APP_NAME,", "public_body: words(\"notifications.android_locked_body\"),"], "the Rust side hands Java the app's name and the fixed locked words");
    }

    /// The setting's words say what a locked screen really shows: nothing only on a phone with a
    /// screen lock (a PIN, pattern or password), and the whole notice on a phone locked only by a
    /// swipe, whatever is chosen, since Android hides VISIBILITY_SECRET and VISIBILITY_PRIVATE only
    /// on a secure lock screen (the second review's D). Seen red 2026-11-20 against the words that
    /// said a locked phone "shows nothing of a message notice" on every phone: "the lock-screen
    /// words must say a screen lock (a PIN, pattern or password) is needed".
    #[test]
    fn the_lock_screen_words_say_a_screen_lock_is_needed() {
        let en: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(Path::new(env!("HUMANITY_REPO_ROOT")).join("data/i18n/en.json")).unwrap()).unwrap();
        let hint = en.pointer("/notifications/lock_screen_line_hint").and_then(|v| v.as_str()).unwrap_or_default();
        assert!(hint.contains("PIN, pattern or password"), "the lock-screen words must say a screen lock (a PIN, pattern or password) is needed: {hint}");
        assert!(hint.contains("swipe") && hint.contains("whole notice whatever you choose"), "the lock-screen words must say a swipe-only lock shows the whole notice: {hint}");
    }

    /// Stopping the stay-connected service right after starting it never crashes the app: Android
    /// kills an app whose service started with startForegroundService ends before calling
    /// startForeground, so `stop` calls stopService only once the service is in the foreground,
    /// and the service stops itself, after startForeground, when it was told to stop before it got
    /// there (the review's finding 7). Seen red 2026-11-20 against the ChatService.java whose stop
    /// called stopService at once: "ChatService.stop must not call stopService before the service
    /// is in the foreground".
    #[test]
    fn stopping_the_service_before_it_started_cannot_crash() {
        let src = java("ChatService");
        let stop = method(&src, "public static void stop(");
        let guard = stop.find("if (!foreground)");
        let call = stop.find("stopService(");
        assert!(guard.is_some_and(|g| call.is_some_and(|c| g < c)), "ChatService.stop must not call stopService before the service is in the foreground:\n{stop}");
        let start = method(&src, "public int onStartCommand(");
        let fg = start.find("startForeground(").expect("onStartCommand calls startForeground");
        let selfstop = start.find("stopSelf(").expect("onStartCommand stops itself when told to stop before it started");
        assert!(fg < selfstop, "the service stops itself only after startForeground:\n{start}");
        assert!(src.contains("public void onDestroy()"), "onDestroy notes the service left the foreground");
    }

    /// Off, on, off before onDestroy has run never stops the new instance before its
    /// startForeground: `foreground` means "the latest start has been answered by
    /// startForeground", so start sets it false (a new one is owed) and stop sets it false as it
    /// stops the service, each under LOCK together with its system call, so a start and a stop
    /// never interleave (the second review's E). Seen red 2026-11-20 against the ChatService.java
    /// whose stop left `foreground` true until onDestroy: "stop must note the service left the
    /// foreground before stopService".
    #[test]
    fn a_stop_then_start_never_stops_the_new_instance_early() {
        let src = java("ChatService");
        let stop = method(&src, "public static void stop(");
        let start = method(&src, "public static boolean start(");
        let before = |m: &str, first: &str, then: &str| m.find(first).is_some_and(|a| m.find(then).is_some_and(|b| a < b));
        assert!(before(&stop, "foreground = false;", "stopService("), "stop must note the service left the foreground before stopService:\n{stop}");
        assert!(before(&start, "foreground = false;", "startForegroundService("), "start must note a new startForeground is owed before startForegroundService:\n{start}");
        for (m, call) in [(&stop, "stopService("), (&start, "startForegroundService(")] {
            assert_eq!(m.matches("synchronized (LOCK)").count(), 1, "one LOCK block:\n{m}");
            assert!(before(m, "synchronized (LOCK)", call), "{call} must run under LOCK, so a start and a stop never interleave:\n{m}");
        }
    }

    /// The plaintext copies on the Java side are wiped: the 32 bytes handed to `seal` once sealed,
    /// and the array `unseal` returns once Rust has copied it (android_jni.rs writes zeros over it)
    /// (the review's finding 5). Seen red 2026-11-20 against the KeyStoreBridge.java without the
    /// wipe: "KeyStoreBridge.seal must wipe the plaintext it was handed".
    #[test]
    fn the_java_plaintext_copies_are_wiped() {
        let seal = method(&java("KeyStoreBridge"), "public static byte[] seal(");
        assert!(seal.contains("finally") && seal.contains("Arrays.fill(plain, (byte) 0)"), "KeyStoreBridge.seal must wipe the plaintext it was handed:\n{seal}");
        let jni = std::fs::read_to_string(Path::new(env!("HUMANITY_REPO_ROOT")).join("crates/humanity-core/src/platform/android_jni.rs")).unwrap();
        let unseal = method(&jni, "pub fn key_unseal(");
        assert!(unseal.contains("bytes_of(env, out, Wipe::Yes)"), "key_unseal must wipe the Java array it copied:\n{unseal}");
        assert!(jni.contains("set_region(env, 0, &zeros)"), "the wipe writes zeros over the Java array");
    }

    /// The reader itself: a known declaration comes out as its JNI signature.
    #[test]
    fn the_java_reader_writes_jni_signatures() {
        let sigs = java_signatures("    public static byte[] seal(String alias, byte[] plain, byte[] aad) throws Exception {\n    public static void ask(final Activity a) {");
        assert_eq!(sigs["seal"], "(Ljava/lang/String;[B[B)[B");
        assert_eq!(sigs["ask"], "(Landroid/app/Activity;)V");
    }

    /// A tap on a message notice carries its conversation to `Arrive` (2026-11-30): the notice's
    /// PendingIntent targets Arrive by class with the three extras Arrive reads, under a request
    /// code of the notice's own tag (one shared code would make every notice open the latest
    /// conversation, since Android takes PendingIntents that differ only in extras for one); Arrive
    /// reads those extras only through its private door, never through the exported link alias the
    /// manifest declares; and what it keeps is the array src/links/mod.rs `Arrival::from_java`
    /// reads, in that order. Seen red 2026-11-30 against Notices.java before the change: "no method
    /// \"static PendingIntent openConversation(\"" (and every_call_rust_makes_matches_the_java on
    /// Notices.show's three new strings).
    #[test]
    fn a_notice_tap_carries_its_conversation_through_the_private_door() {
        let notices = java("Notices");
        let open = method(&notices, "static PendingIntent openConversation(");
        for needed in ["new Intent(ctx, Arrive.class)", "Arrive.EXTRA_SERVER", "Arrive.EXTRA_CONVERSATION", "Arrive.EXTRA_ROOM"] {
            assert!(open.contains(needed), "the notice's tap must target Arrive with the extras Arrive reads (no {needed:?}):\n{open}");
        }
        assert!(open.contains("getActivity(ctx, tag.hashCode()"), "each notice's PendingIntent needs its own request code (its tag):\n{open}");
        assert!(open.contains("FLAG_IMMUTABLE"), "the PendingIntent must be immutable:\n{open}");
        let show = method(&notices, "public static void show(");
        assert!(show.contains("openConversation(ctx, tag, server, conversation, room)"), "show must hand its conversation to the tap:\n{show}");

        let arrive = java("Arrive");
        let of = method(&arrive, "static String[] arrivalOf(");
        let link_at = of.find("if (throughLink)").expect("Arrive.arrivalOf decides by the door first");
        let extras_at = of.find("getStringExtra(EXTRA_SERVER)").expect("Arrive reads the server extra");
        assert!(link_at < extras_at, "the link door must return before any extra is read:\n{of}");
        let link_branch = &of[link_at..extras_at];
        assert!(!link_branch.contains("getStringExtra"), "nothing from the link door may read a notice's extras:\n{link_branch}");
        assert!(of.contains("new String[] {\"notice\", server, conversation, room == null ? \"\" : room}"), "the notice's array order is what links::Arrival::from_java reads:\n{of}");
        assert!(of.contains("new String[] {\"link\", link}"), "a link's array is what links::Arrival::from_java reads:\n{of}");
        let manifest = std::fs::read_to_string(Path::new(env!("HUMANITY_REPO_ROOT")).join("android/AndroidManifest.xml")).unwrap();
        let door = arrive
            .lines()
            .find_map(|l| l.trim().strip_prefix("static final String LINK_DOOR = \"").and_then(|r| r.strip_suffix("\";")))
            .expect("Arrive.LINK_DOOR");
        let alias = manifest.split("<activity-alias").nth(1).and_then(|a| a.split('>').next()).unwrap_or("");
        assert!(alias.contains(&format!("android:name=\"{door}\"")), "Arrive.LINK_DOOR ({door}) must be the manifest's link alias: <activity-alias{alias}>");
    }

    /// The battery optimisation screen Settings opens is the LIST, which needs no permission, never
    /// the direct request, whose permission app stores restrict (2026-11-30). Seen red 2026-11-30
    /// with the intent written ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS: "Settings must open the
    /// battery optimisation list".
    #[test]
    fn the_battery_screen_is_the_list_that_needs_no_permission() {
        let service = java("ChatService");
        let open = method(&service, "public static boolean openBatterySettings(");
        assert!(open.contains("Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS"), "Settings must open the battery optimisation list:\n{open}");
        let code: String = service.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
        assert!(!code.contains("ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS"), "never the direct request: its permission is restricted by app stores");
        let manifest = std::fs::read_to_string(Path::new(env!("HUMANITY_REPO_ROOT")).join("android/AndroidManifest.xml")).unwrap();
        let mut elements = String::new();
        let mut rest = manifest.as_str();
        while let Some(i) = rest.find("<!--") {
            elements.push_str(&rest[..i]);
            rest = rest[i..].find("-->").map(|e| &rest[i + e + 3..]).unwrap_or("");
        }
        elements.push_str(rest);
        assert!(!elements.contains("REQUEST_IGNORE_BATTERY_OPTIMIZATIONS"), "the manifest must not ask for REQUEST_IGNORE_BATTERY_OPTIMIZATIONS");
    }

    /// THE KEYBOARD'S TEXT CONNECTION (2026-12-04, BUG-461): the copy is reported when the
    /// keyboard's outermost batch ends (BaseInputConnection batches each of its own edits, so every
    /// commit, composing step and deletion reaches the app); a key is never handed to
    /// BaseInputConnection's own sendKeyEvent (it sends the key through the window, whose input
    /// NativeActivity takes, so the box would change and the copy would not); a secret box asks for a
    /// password keyboard with no suggestions and no learning; no box opens the keyboard's full-screen
    /// editing view; and nothing typed is written to the log. Seen red 2026-12-04 with
    /// `super.sendKeyEvent(event)` put back at the end of TextInput.Connection.sendKeyEvent: "a key
    /// must never go through the window NativeActivity reads".
    #[test]
    fn the_keyboard_connection_reports_every_change_and_keeps_secrets() {
        let src = java("TextInput");
        let end = method(&src, "public boolean endBatchEdit(");
        assert!(end.contains("report(view)"), "the copy is reported when the outermost batch ends:\n{end}");
        let keys = method(&src, "public boolean sendKeyEvent(");
        assert!(!keys.contains("super.sendKeyEvent"), "a key must never go through the window NativeActivity reads:\n{keys}");
        let editor = method(&src, "public InputConnection onCreateInputConnection(");
        assert!(editor.contains("IME_FLAG_NO_EXTRACT_UI") && editor.contains("IME_FLAG_NO_FULLSCREEN"), "no full-screen editing view:\n{editor}");
        let secret = editor.split("if (secret) {").nth(1).and_then(|r| r.split("} else {").next()).unwrap_or_else(|| panic!("no secret branch:\n{editor}"));
        for flag in ["TYPE_TEXT_VARIATION_PASSWORD", "TYPE_TEXT_FLAG_NO_SUGGESTIONS", "IME_FLAG_NO_PERSONALIZED_LEARNING"] {
            assert!(secret.contains(flag), "a secret box asks for {flag}:\n{secret}");
        }
        assert!(editor.contains("!secret && Build.VERSION.SDK_INT >= 30"), "a secret box's text is not handed over as surrounding text:\n{editor}");
        for line in src.lines().filter(|l| l.contains("Log.")) {
            assert!(!line.contains("copy") && !line.contains("+ text"), "nothing typed is written to the log: {line}");
        }
    }
}
