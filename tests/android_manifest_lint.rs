//! The phone app's manifest carries what its Java needs on current Android (Android rungs A1 and
//! A4, 2026-11-20; android/README.md "The Java in the APK", docs/design/platforms.md).
//!
//! Nothing on this PC can build or install the APK (no Android SDK here; the build runs on GitHub,
//! .github/workflows/build-android.yml), and a manifest mistake shows only on a phone: Android 14
//! and later throw when a foreground service starts without a declared type and its permission,
//! Android 13 and later show no notices without POST_NOTIFICATIONS, and a service the manifest
//! does not name never starts. So this reads android/AndroidManifest.xml (comments removed) and
//! the Java beside it, and fails on any of those:
//!
//! - the permissions: INTERNET, FOREGROUND_SERVICE, FOREGROUND_SERVICE_SPECIAL_USE (the type's
//!   own, required since Android 14) and POST_NOTIFICATIONS (Android 13 and later);
//! - the stay-connected service (`ChatService`): named with its package, not exported, type
//!   `specialUse` with the `PROPERTY_SPECIAL_USE_FGS_SUBTYPE` property saying why in words,
//!   `stopWithTask="true"` (swiping the app away ends it, as android/README.md says);
//! - the Java agrees with it: `ChatService.java` starts in the same type
//!   (`FOREGROUND_SERVICE_TYPE_SPECIAL_USE`), every class the manifest names has its source under
//!   android/java/, and the application no longer says `hasCode="false"`;
//! - android/build-apk.sh compiles that Java (javac and d8) into the APK;
//! - the update hand-off (2026-11-27, a PackageInstaller session since 2026-11-28):
//!   REQUEST_INSTALL_PACKAGES, UPDATE_PACKAGES_WITHOUT_USER_ACTION, the `UpdateInstall` receiver
//!   private, and no provider left over from the ACTION_VIEW hand-off.
//!
//! Std-only, compiled standalone like the other lints (`just lints`):
//!   CARGO_MANIFEST_DIR=<repo> rustc --test --edition 2021 tests/android_manifest_lint.rs
//!
//! Seen red 2026-11-20 against the manifest before the service was added: "the manifest lacks the
//! permission android.permission.FOREGROUND_SERVICE" and the rest of the list, then "no <service>
//! named us.united_humanity.humanityos.ChatService".

use std::fs;
use std::path::{Path, PathBuf};

const PACKAGE: &str = "us.united_humanity.humanityos";

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The manifest's text with its `<!-- -->` comments taken out (they mention attributes in words).
fn manifest() -> String {
    let raw = fs::read_to_string(repo().join("android/AndroidManifest.xml")).expect("android/AndroidManifest.xml");
    let mut out = String::new();
    let mut rest = raw.as_str();
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        match rest[start..].find("-->") {
            Some(end) => rest = &rest[start + end + 3..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Every element `<tag ...>` (or `<tag .../>`) in `xml`, as its text between the angle brackets.
fn elements<'a>(xml: &'a str, tag: &str) -> Vec<&'a str> {
    let open = format!("<{tag}");
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(i) = rest.find(&open) {
        let after = &rest[i + open.len()..];
        if after.starts_with(|c: char| c.is_whitespace() || c == '>' || c == '/') {
            let end = after.find('>').unwrap_or(after.len());
            out.push(&after[..end]);
        }
        rest = &rest[i + open.len()..];
    }
    out
}

/// The value of `name="..."` in an element's text.
fn attr<'a>(element: &'a str, name: &str) -> Option<&'a str> {
    let key = format!("{name}=\"");
    let i = element.find(&key)? + key.len();
    let end = element[i..].find('"')?;
    Some(&element[i..i + end])
}

#[test]
fn the_manifest_asks_for_what_the_java_needs() {
    let xml = manifest();
    let permissions: Vec<&str> = elements(&xml, "uses-permission").iter().filter_map(|e| attr(e, "android:name")).collect();
    let mut missing = Vec::new();
    for p in [
        "android.permission.INTERNET",
        "android.permission.FOREGROUND_SERVICE",
        "android.permission.FOREGROUND_SERVICE_SPECIAL_USE",
        "android.permission.POST_NOTIFICATIONS",
    ] {
        if !permissions.contains(&p) {
            missing.push(format!("the manifest lacks the permission {p}"));
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

#[test]
fn the_stay_connected_service_is_declared_for_current_android() {
    let xml = manifest();
    let name = format!("{PACKAGE}.ChatService");
    let service = elements(&xml, "service")
        .into_iter()
        .find(|e| attr(e, "android:name") == Some(name.as_str()))
        .unwrap_or_else(|| panic!("no <service> named {name}"));
    assert_eq!(attr(service, "android:exported"), Some("false"), "the service is the app's own: not exported");
    assert_eq!(attr(service, "android:foregroundServiceType"), Some("specialUse"), "Android 14 needs the type declared");
    assert_eq!(attr(service, "android:stopWithTask"), Some("true"), "swiping the app away ends it (android/README.md)");
    // The property sits inside the service element.
    let body_start = xml.find(service).expect("the service's text") + service.len();
    let body = &xml[body_start..xml[body_start..].find("</service>").map(|e| body_start + e).expect("</service>")];
    let property = elements(body, "property")
        .into_iter()
        .find(|e| attr(e, "android:name") == Some("android.app.PROPERTY_SPECIAL_USE_FGS_SUBTYPE"))
        .expect("specialUse needs PROPERTY_SPECIAL_USE_FGS_SUBTYPE inside the service");
    assert!(attr(property, "android:value").is_some_and(|v| v.split_whitespace().count() >= 5), "the property says why in words");

    let java = fs::read_to_string(repo().join("android/java").join(PACKAGE.replace('.', "/")).join("ChatService.java")).expect("ChatService.java");
    assert!(java.contains("FOREGROUND_SERVICE_TYPE_SPECIAL_USE"), "ChatService must start in the type the manifest declares");
    assert!(java.contains("START_NOT_STICKY"), "the service never restarts without the app");
}

/// Nothing of the app's folder leaves the phone by backup OR by device-to-device transfer: the
/// remembered keys (`key-store/`, sealed by keys that never leave this phone's key store) and the
/// config with the passphrase-sealed identity and the Quick PIN's blob live there. At targetSdk 31
/// and later `allowBackup="false"` stops the cloud backup but, on some makers' phones, not a
/// device-to-device transfer (developer.android.com, "Behavior changes: Apps targeting Android 12",
/// Backup and restore, read 2026-11-20), so the manifest names data extraction rules that exclude
/// everything from both (the review's finding 3). Seen red 2026-11-20 against the manifest with
/// only allowBackup="false": "the <application> names no android:dataExtractionRules".
#[test]
fn nothing_leaves_the_phone_by_backup_or_device_transfer() {
    let xml = manifest();
    let application = elements(&xml, "application").into_iter().next().expect("<application>");
    assert_eq!(attr(application, "android:allowBackup"), Some("false"), "no cloud backup (and none at all before Android 12)");
    let rules = attr(application, "android:dataExtractionRules").expect("the <application> names no android:dataExtractionRules");
    let name = rules.strip_prefix("@xml/").expect("the rules are an XML resource: @xml/<name>");
    let path = repo().join("android/res/xml").join(format!("{name}.xml"));
    let raw = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    // Comments out, as for the manifest.
    let mut text = String::new();
    let mut rest = raw.as_str();
    while let Some(start) = rest.find("<!--") {
        text.push_str(&rest[..start]);
        rest = rest[start..].find("-->").map_or("", |end| &rest[start + end + 3..]);
    }
    text.push_str(rest);
    assert!(text.contains("<data-extraction-rules>"), "{} is not a data-extraction-rules file", path.display());
    assert!(elements(&text, "include").is_empty(), "the rules include nothing: an <include> would start a list of what leaves the phone");
    for section in ["cloud-backup", "device-transfer"] {
        let open = format!("<{section}>");
        let close = format!("</{section}>");
        let start = text.find(&open).unwrap_or_else(|| panic!("the rules have no <{section}> section"));
        let body = &text[start..text[start..].find(&close).map(|e| start + e).unwrap_or_else(|| panic!("no {close}"))];
        let excluded: Vec<(Option<&str>, Option<&str>)> = elements(body, "exclude").iter().map(|e| (attr(e, "domain"), attr(e, "path"))).collect();
        for domain in ["root", "device_root", "external"] {
            assert!(
                excluded.contains(&(Some(domain), Some("."))),
                "<{section}> must exclude everything in the {domain} domain (domain=\"{domain}\" path=\".\"): {excluded:?}"
            );
        }
    }
    let build = fs::read_to_string(repo().join("android/build-apk.sh")).expect("android/build-apk.sh");
    assert!(build.contains("android/res/xml"), "android/build-apk.sh must put android/res/xml into the APK's resources");
}

#[test]
fn every_class_the_manifest_names_is_built_into_the_apk() {
    let xml = manifest();
    let application = elements(&xml, "application").into_iter().next().expect("<application>");
    assert_ne!(attr(application, "android:hasCode"), Some("false"), "the APK carries Java now");
    for tag in ["service", "receiver", "activity", "provider"] {
        for e in elements(&xml, tag) {
            let Some(name) = attr(e, "android:name") else { continue };
            if !name.starts_with(PACKAGE) {
                continue; // Android's own (NativeActivity)
            }
            let src = repo().join("android/java").join(format!("{}.java", name.replace('.', "/")));
            assert!(src.is_file(), "the manifest names {name}, but {} does not exist", src.display());
        }
    }
    let build = fs::read_to_string(repo().join("android/build-apk.sh")).expect("android/build-apk.sh");
    for needed in ["android/java", "javac", "/d8\"", "classes.dex"] {
        assert!(build.contains(needed), "android/build-apk.sh must compile the Java into the APK (no {needed:?})");
    }
    assert!(Path::new(&repo().join("android/java")).is_dir());
}

/// Attach's picker activity (2026-11-23, `PickFiles.java`, src/gui/pages/chat/attach_android.rs):
/// declared, so Android starts it; not exported, so only the app does; transparent, so the app shows
/// through until the document picker covers it; never `noHistory`, which would finish it the moment
/// the picker covers it and lose the person's answer; and its own `configChanges`, so turning the
/// phone while the picker is open does not make it again and open a second picker.
///
/// Seen red 2026-11-23 with `android:noHistory="true"` added to it: "PickFiles must keep its place
/// under the picker (no noHistory), or the answer is lost".
#[test]
fn the_attach_picker_activity_is_private_and_waits_for_its_answer() {
    let xml = manifest();
    let name = format!("{PACKAGE}.PickFiles");
    let pick = elements(&xml, "activity").into_iter().find(|e| attr(e, "android:name") == Some(name.as_str()));
    let pick = pick.unwrap_or_else(|| panic!("no <activity> named {name}"));
    assert_eq!(attr(pick, "android:exported"), Some("false"), "PickFiles must not be exported");
    assert!(attr(pick, "android:theme").is_some_and(|t| t.contains("Translucent")), "PickFiles must be transparent");
    assert_ne!(attr(pick, "android:noHistory"), Some("true"), "PickFiles must keep its place under the picker (no noHistory), or the answer is lost");
    assert!(attr(pick, "android:configChanges").is_some_and(|c| c.contains("orientation") && c.contains("screenSize")), "PickFiles must ride out turning the phone");
}

/// The phone app updates itself (2026-11-27; through a PackageInstaller session since 2026-11-28,
/// `UpdateInstall.java`, src/updater/phone.rs, docs/reference/findings/2026-11-28-android-self-update.md):
/// - REQUEST_INSTALL_PACKAGES, without which Android refuses an install started by an app outside
///   Google Play;
/// - UPDATE_PACKAGES_WITHOUT_USER_ACTION, without which Android asks the person about every update,
///   even one they chose to have install by itself (Android 12 and later; a normal permission,
///   granted at install);
/// - the receiver Android sends the session's answer to, NOT exported: the answer comes through the
///   app's own PendingIntent, and nothing else on the phone may send it a fake one;
/// - and no content provider any more: a session reads nothing through a content:// address, so the
///   provider the ACTION_VIEW hand-off needed is gone (nothing unused kept "just in case").
///
/// Seen red 2026-11-28 against the manifest before the session hand-off: "the manifest lacks
/// UPDATE_PACKAGES_WITHOUT_USER_ACTION, so Android would ask about every update"; and, after the
/// batch critic asked for Wi-Fi-only downloads, against the manifest without ACCESS_NETWORK_STATE:
/// "the manifest lacks ACCESS_NETWORK_STATE, so the app cannot tell mobile data from Wi-Fi before a
/// 170 MB download".
#[test]
fn the_update_session_is_allowed_and_answers_only_the_app() {
    let xml = manifest();
    let permissions: Vec<&str> = elements(&xml, "uses-permission").iter().filter_map(|e| attr(e, "android:name")).collect();
    assert!(
        permissions.contains(&"android.permission.REQUEST_INSTALL_PACKAGES"),
        "the manifest lacks REQUEST_INSTALL_PACKAGES, so Android's installer would refuse the update"
    );
    assert!(
        permissions.contains(&"android.permission.UPDATE_PACKAGES_WITHOUT_USER_ACTION"),
        "the manifest lacks UPDATE_PACKAGES_WITHOUT_USER_ACTION, so Android would ask about every update"
    );
    // Whether the network is metered (UpdateInstall.metered, ConnectivityManager.isActiveNetworkMetered,
    // "Requires Manifest.permission.ACCESS_NETWORK_STATE"): an install by itself downloads on its own
    // only on an unmetered network unless the person allowed mobile data (2026-11-28). Without the
    // permission the call throws, and every phone would be taken for metered or crash the check.
    assert!(
        permissions.contains(&"android.permission.ACCESS_NETWORK_STATE"),
        "the manifest lacks ACCESS_NETWORK_STATE, so the app cannot tell mobile data from Wi-Fi before a 170 MB download"
    );
    let name = format!("{PACKAGE}.UpdateInstall");
    let receiver = elements(&xml, "receiver").into_iter().find(|e| attr(e, "android:name") == Some(name.as_str()));
    let receiver = receiver.unwrap_or_else(|| panic!("no <receiver> named {name}: Android's answer about the session would reach nothing"));
    assert_eq!(attr(receiver, "android:exported"), Some("false"), "the update receiver must not be exported: only Android, through the app's own PendingIntent, may answer it");
    assert!(elements(&xml, "provider").is_empty(), "a <provider> is declared, but the session hand-off reads nothing through one: remove it");
    let java = fs::read_to_string(repo().join("android/java/us/united_humanity/humanityos/UpdateInstall.java")).expect("UpdateInstall.java");
    assert!(java.contains("extends BroadcastReceiver"), "UpdateInstall.java must be the receiver the manifest names");
}

/// Calls in the phone app (2026-11-30, the village pilot's gap C3): the manifest declares
/// RECORD_AUDIO, without which Android refuses the microphone however the app asks, and the one
/// class that asks for it does so through requestPermissions, a question at run time (never a
/// grant at install; src/gui/pages/chat/call_gate_tests.rs holds that only the call gate reaches it).
/// Seen red 2026-11-30 against the manifest before the line: "the manifest lacks RECORD_AUDIO".
#[test]
fn the_microphone_is_declared_and_asked_for_at_run_time() {
    let xml = manifest();
    let permissions: Vec<&str> = elements(&xml, "uses-permission").iter().filter_map(|e| attr(e, "android:name")).collect();
    assert!(permissions.contains(&"android.permission.RECORD_AUDIO"), "the manifest lacks RECORD_AUDIO");
    let java = fs::read_to_string(repo().join("android/java/us/united_humanity/humanityos/Microphone.java")).expect("Microphone.java");
    assert!(java.contains("\"android.permission.RECORD_AUDIO\"") && java.contains("requestPermissions("), "Microphone.java must ask for RECORD_AUDIO at run time");
}

/// Scanning a code in the phone app (2026-12-08, the village pilot's gaps C6 (b) and C11 (c)): the
/// manifest declares CAMERA, without which Android refuses the camera however the app asks, and
/// says the app works without one (`uses-feature` android.hardware.camera, required="false"):
/// CAMERA alone would make Play and other stores hide the app from phones without a camera, and a
/// phone with no camera still chats and pastes a code's link. The one class that asks for it does so
/// through requestPermissions, a question at run time (src/gui/scan/tests.rs holds that only the
/// scanner reaches it). Seen red 2026-12-08 against the manifest before the lines: "the manifest
/// lacks CAMERA".
#[test]
fn the_camera_is_declared_optional_and_asked_for_at_run_time() {
    let xml = manifest();
    let permissions: Vec<&str> = elements(&xml, "uses-permission").iter().filter_map(|e| attr(e, "android:name")).collect();
    assert!(permissions.contains(&"android.permission.CAMERA"), "the manifest lacks CAMERA");
    let camera = elements(&xml, "uses-feature").into_iter().find(|e| attr(e, "android:name") == Some("android.hardware.camera"));
    let camera = camera.expect("no <uses-feature> for android.hardware.camera: CAMERA alone makes a camera required");
    assert_eq!(attr(camera, "android:required"), Some("false"), "the app works on a phone without a camera");
    let java = fs::read_to_string(repo().join("android/java/us/united_humanity/humanityos/Camera.java")).expect("Camera.java");
    assert!(java.contains("\"android.permission.CAMERA\"") && java.contains("requestPermissions("), "Camera.java must ask for CAMERA at run time");
}

/// What arrives from outside the app (2026-11-30, `Arrive.java`, src/links/mod.rs,
/// docs/design/notifications.md section 13):
/// - `Arrive`, the activity a notice's tap opens, is NOT exported (only the app's own notices reach
///   it, so only they can carry a conversation), shows no window (NoDisplay: it finishes in
///   onCreate) and stays out of the back stack and the recent-apps list;
/// - the links come through ONE exported alias of it, `OpenLink`, whose filter takes VIEW from a
///   browser (DEFAULT, BROWSABLE) for the whole `humanityos` scheme, so every link kind shares it,
///   and nothing else: no https App Link (the route chosen is a custom scheme opened from the
///   website's join page, which needs no verification file);
/// - the battery optimisation LIST is named in `<queries>` (Android 11 and later hide other apps'
///   screens otherwise), and the restricted direct-request permission is never asked for.
///
/// Seen red 2026-11-30 against the manifest before the change: "no <activity> named
/// us.united_humanity.humanityos.Arrive".
#[test]
fn arrivals_come_through_a_private_door_and_links_through_one_filter() {
    let xml = manifest();
    let name = format!("{PACKAGE}.Arrive");
    let arrive = elements(&xml, "activity").into_iter().find(|e| attr(e, "android:name") == Some(name.as_str()));
    let arrive = arrive.unwrap_or_else(|| panic!("no <activity> named {name}"));
    assert_eq!(attr(arrive, "android:exported"), Some("false"), "Arrive must not be exported: a notice's conversation comes only from the app's own notices");
    assert_eq!(attr(arrive, "android:theme"), Some("@android:style/Theme.NoDisplay"), "Arrive shows no window");
    assert_eq!(attr(arrive, "android:noHistory"), Some("true"), "Arrive never stays in the back stack");
    assert_eq!(attr(arrive, "android:excludeFromRecents"), Some("true"), "Arrive never shows in the recent-apps list");

    let start = xml.find("<activity-alias").expect("no <activity-alias>: the links' door is missing");
    let end = xml[start..].find("</activity-alias>").map(|e| start + e).expect("the <activity-alias> closes");
    let alias_block = &xml[start..end];
    let alias = elements(alias_block, "activity-alias").into_iter().next().expect("the alias's own element");
    let open_link = format!("{PACKAGE}.OpenLink");
    assert_eq!(attr(alias, "android:name"), Some(open_link.as_str()));
    assert_eq!(attr(alias, "android:targetActivity"), Some(name.as_str()), "the links' door opens Arrive");
    assert_eq!(attr(alias, "android:exported"), Some("true"), "a web page's link must be able to open the links' door");
    let actions: Vec<&str> = elements(alias_block, "action").iter().filter_map(|e| attr(e, "android:name")).collect();
    let categories: Vec<&str> = elements(alias_block, "category").iter().filter_map(|e| attr(e, "android:name")).collect();
    let data: Vec<&str> = elements(alias_block, "data").iter().filter_map(|e| attr(e, "android:scheme")).collect();
    assert_eq!(actions, ["android.intent.action.VIEW"]);
    assert!(
        categories.contains(&"android.intent.category.DEFAULT") && categories.contains(&"android.intent.category.BROWSABLE"),
        "a browser's link needs DEFAULT and BROWSABLE: {categories:?}"
    );
    assert_eq!(data, ["humanityos"], "the links' door takes the humanityos scheme and nothing else");
    assert!(!xml.contains("android:autoVerify"), "no https App Link: the join route is the website page's custom-scheme link");
    // Nothing else takes intents from outside: the launcher's filter and this door's are the only
    // exported ones; the third is the restart receiver's, which only Android reaches
    // (`staying_connected_comes_back_after_a_restart_only_when_turned_on`).
    assert_eq!(xml.matches("<intent-filter").count(), 3, "only the launcher's, the links' and the private restart receiver's filters");

    let q = xml.find("<queries>").expect("no <queries>");
    let queries = &xml[q..xml[q..].find("</queries>").map(|e| q + e).unwrap_or(xml.len())];
    assert!(queries.contains("android.settings.IGNORE_BATTERY_OPTIMIZATION_SETTINGS"), "the battery list must be named in <queries>");
    let permissions: Vec<&str> = elements(&xml, "uses-permission").iter().filter_map(|e| attr(e, "android:name")).collect();
    assert!(!permissions.contains(&"android.permission.REQUEST_IGNORE_BATTERY_OPTIMIZATIONS"), "never the restricted direct-request permission");
}

/// The app's NativeActivity is never re-created for a configuration change (2026-12-04, BUG-463):
/// the Rust side can start only once per process (winit 0.30 refuses a second event loop), so a
/// re-created activity cannot draw, and since that day the app ends its process when its activity
/// goes (src/android.rs). Every change Android names is therefore handled in place: the list is
/// android:configChanges as developer.android.com/guide/topics/manifest/activity-element gives it
/// (read 2026-12-04). A language, font-size or bold-text change used to restart the activity.
///
/// Seen red 2026-12-04 against the manifest before the fix: "NativeActivity is re-created (and
/// the app ended) on a change of: colorMode, fontScale, fontWeightAdjustment, grammaticalGender,
/// layoutDirection, locale, mcc, mnc, touchscreen".
#[test]
fn the_app_activity_is_never_re_created_for_a_configuration_change() {
    let xml = manifest();
    let main = elements(&xml, "activity")
        .into_iter()
        .find(|a| attr(a, "android:name") == Some("android.app.NativeActivity"))
        .expect("no <activity> named android.app.NativeActivity");
    let handled: Vec<&str> = attr(main, "android:configChanges").unwrap_or("").split('|').collect();
    let every = [
        "colorMode", "density", "fontScale", "fontWeightAdjustment", "grammaticalGender", "keyboard",
        "keyboardHidden", "layoutDirection", "locale", "mcc", "mnc", "navigation", "orientation",
        "screenLayout", "screenSize", "smallestScreenSize", "touchscreen", "uiMode",
    ];
    let missing: Vec<&str> = every.iter().copied().filter(|c| !handled.contains(c)).collect();
    assert!(missing.is_empty(), "NativeActivity is re-created (and the app ended) on a change of: {}", missing.join(", "));
}

/// Staying connected comes back by itself after a restart or an update, and only for a person who
/// turned it on (2026-12-04, BUG-462; android/java/.../Boot.java): RECEIVE_BOOT_COMPLETED, the
/// `Boot` receiver for BOOT_COMPLETED and MY_PACKAGE_REPLACED, DISABLED in the manifest (the app
/// enables it while Stay connected is on, `Boot.follow`) and not exported (only Android sends the
/// two broadcasts); its Java loads the library and declares the native start src/android.rs
/// exports. The stay-connected service keeps its specialUse type, which Android 15 still lets a
/// BOOT_COMPLETED receiver start (Boot.java quotes the list it forbids).
///
/// Seen red 2026-12-04 against the manifest before the receiver: "the manifest lacks
/// android.permission.RECEIVE_BOOT_COMPLETED".
#[test]
fn staying_connected_comes_back_after_a_restart_only_when_turned_on() {
    let xml = manifest().replace("\r\n", "\n");
    let permissions: Vec<&str> = elements(&xml, "uses-permission").iter().filter_map(|e| attr(e, "android:name")).collect();
    assert!(permissions.contains(&"android.permission.RECEIVE_BOOT_COMPLETED"), "the manifest lacks android.permission.RECEIVE_BOOT_COMPLETED");
    let name = format!("{PACKAGE}.Boot");
    let receiver = elements(&xml, "receiver")
        .into_iter()
        .find(|r| attr(r, "android:name") == Some(name.as_str()))
        .expect("no <receiver> named us.united_humanity.humanityos.Boot");
    assert_eq!(attr(receiver, "android:enabled"), Some("false"), "off until the person turns Stay connected on");
    assert_eq!(attr(receiver, "android:exported"), Some("false"), "only Android may send it the restart");
    let start = xml.find(&format!("android:name=\"{name}\"")).expect("the Boot receiver's name");
    let end = xml[start..].find("</receiver>").map(|e| start + e).expect("the Boot <receiver> closes");
    let actions: Vec<&str> = elements(&xml[start..end], "action").iter().filter_map(|e| attr(e, "android:name")).collect();
    assert_eq!(actions, ["android.intent.action.BOOT_COMPLETED", "android.intent.action.MY_PACKAGE_REPLACED"]);
    let chat = format!("{PACKAGE}.ChatService");
    let service = elements(&xml, "service").into_iter().find(|s| attr(s, "android:name") == Some(chat.as_str())).expect("ChatService");
    let forbidden_at_boot = ["dataSync", "camera", "mediaPlayback", "phoneCall", "mediaProjection", "microphone"];
    let kind = attr(service, "android:foregroundServiceType").unwrap_or("");
    assert!(
        !forbidden_at_boot.iter().any(|t| kind.split('|').any(|k| k == *t)),
        "Android 15 forbids a BOOT_COMPLETED receiver to start a {kind} service"
    );
    let java = fs::read_to_string(repo().join("android/java/us/united_humanity/humanityos/Boot.java")).expect("Boot.java");
    assert!(java.contains("System.loadLibrary(\"humanity_engine\")"), "Boot.java must load the library itself: Rust is not running after a restart");
    assert!(java.contains("private static native void reconnect(Context app, String filesDir);"), "Boot.java declares the native start");
    assert!(java.contains("PackageManager.DONT_KILL_APP"), "turning the receiver on or off must not end the running app");
    let rust = fs::read_to_string(repo().join("src/android.rs")).expect("src/android.rs");
    assert!(rust.contains("fn Java_us_united_1humanity_humanityos_Boot_reconnect"), "src/android.rs must export Boot.reconnect's native start");
    // The receiver follows the switch: at every start of the phone app whichever way it is set
    // (before the stay-connected branch, so a switch turned off turns it off too), and wherever
    // the person changes it.
    let follow = rust
        .find("stay_connected::follow_restarts(config.notifications.stay_connected)")
        .expect("the phone's start does not keep the restart receiver in step with the switch");
    let branch = rust.find("if config.notifications.stay_connected {").expect("the phone's stay-connected start");
    assert!(follow < branch, "the receiver must follow the switch outside the stay-connected branch");
    let settings = fs::read_to_string(repo().join("src/gui/pages/settings/notifications.rs")).expect("settings/notifications.rs");
    assert!(settings.contains("stay::follow_restarts(s.stay_connected)"), "Settings' switch must turn the restart receiver on and off");
    let first_run = fs::read_to_string(repo().join("src/gui/pages/main_menu_stay.rs")).expect("main_menu_stay.rs");
    assert!(first_run.contains("stay_connected::follow_restarts(true)"), "the first run's Turn on must turn the restart receiver on");
    // The windowed app takes over a connection running with no window before it reads a file.
    let start = rust.find("fn start(app: AndroidApp) {").expect("the phone's start");
    let hand_over = rust[start..].find("RUNNER.hand_over();").map(|h| start + h).expect("the phone's start never takes over the connection with no window");
    let first_read = rust[start..].find("app.internal_data_path()").map(|r| start + r).expect("the phone's start reads its folder");
    assert!(hand_over < first_read, "the window must take over before the phone's start touches a file");
}
