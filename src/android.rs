//! The phone build's entry point (Android rung A1, 2026-11-14; docs/design/platforms.md,
//! android/README.md).
//!
//! The operator, 2026-11-14: "It would be nice to have the native app on my one plus nine pro
//! instead of the PWA version." On Android the app is this same library built as a shared object
//! (`cargo rustc --lib --crate-type cdylib` for aarch64-linux-android, in
//! .github/workflows/build-android.yml) and loaded by Android's NativeActivity, which calls
//! [`android_main`] on its own thread with the activity. android-activity (through winit's
//! `android-native-activity` feature) supplies the glue; the APK's few Java classes
//! (android/java/) do what only Java can (the key store, the notices, the stay-connected service).
//!
//! WHAT RUNS BEFORE THE APP:
//! 1. **The app's own folder.** A phone app may write only inside its private folder (removed with
//!    the app, readable by no other app). HOME points there before anything else runs, so every
//!    path the desktop builds from HOME (the storage root, the logs, the config with the encrypted
//!    identity: `humanity_core::storage::os_root`) lands inside it, and TMPDIR points at a folder
//!    in it (Android's default, /data/local/tmp, is not an app's to write). The working folder is
//!    the app's storage root, so a relative `data/` resolves to the data written out on first run.
//! 2. **The log to logcat.** stdout and stderr go nowhere on Android; they are piped to the
//!    system log under the tag `HumanityOS`, so `adb logcat -s HumanityOS` shows every log line and
//!    a panic's message (the game.log and game-crash.log files are written as on a desktop, inside the
//!    app's folder).
//! 3. **The app**, as a desktop runs it (`crate::run_android`), on an event loop built on the
//!    activity.
//!
//! WHAT RUNS AFTER IT (2026-12-04, BUG-463): **the process ends.** One start per process: winit
//! 0.30 builds one event loop per process and refuses a second, and android-activity calls
//! `android_main` again, in the same process, for every new activity. So when the loop is over
//! (the activity went for good, which the frame loop now notices, engine/app_lifecycle.rs; a Quit;
//! a panic) the process ends with it, and the next open is a new process. Until that day the loop
//! never ended on onDestroy, Android's main thread waited for it forever, and an open shortly after
//! a swipe hung on the H logo until Android ended the process.

use std::path::{Path, PathBuf};

use winit::platform::android::activity::AndroidApp;

/// Called by android-activity's NativeActivity glue on a thread of its own, once per activity.
/// Never returns: the process ends with the app (the module docs, "What runs after it").
#[no_mangle]
fn android_main(app: AndroidApp) {
    logcat::pipe_std_streams();
    let code = crate::engine::app_lifecycle::run_then_code(move || start(app));
    end_process(code);
}

/// End the process once the app's loop is over: 0 when it ended, 1 after a panic (whose message
/// the panic hook has already written to game.log and game-crash.log). `_exit`, not `exit`: no C++
/// destructors of the graphics driver or Android's libraries run while their threads still do
/// (a crash there would show "HumanityOS keeps stopping"); everything the app keeps was saved by
/// the way out (`quit::save_before_exit`, which also flushes the settings), and game.log is written
/// as it goes. The last line goes straight to logcat, which the pipe's thread might not reach.
fn end_process(code: i32) -> ! {
    let line = format!("HumanityOS: the app's loop is over (code {code}); the process ends, so the next open starts fresh");
    log::info!("{line}");
    logcat::write_now(&line);
    // SAFETY: _exit ends the process at once; nothing after it runs.
    unsafe { libc::_exit(code) }
}

/// The phone's start, from the app's folder to the end of its event loop (the module docs).
fn start(app: AndroidApp) {
    // The window takes over (2026-12-04, BUG-462): a connection running with no window since a
    // restart or an update (`Java_us_united_1humanity_humanityos_Boot_reconnect` below) stops,
    // saves and closes before anything here reads a file, and none starts after it.
    crate::engine::connection_only::RUNNER.hand_over();
    match app.internal_data_path() {
        Some(home) => {
            let root = use_app_folder(&home);
            // An update's files first (2026-11-28, src/updater/data_sync.rs): the ones that changed,
            // fetched and checked before the update was installed, take their places before anything
            // reads them; a start that dies part-way finishes the move at the next start.
            crate::updater::data_sync::commit_at_start(&root);
            // The data files compiled into the app (and their stamp, which the data folder's refresh
            // keeps current), then the rest of the page files the APK carries (none in the update
            // APK, whose files came by themselves).
            humanity_core::storage::extract_data_if_needed();
            unpack_apk_files(&app, &root);
        }
        None => eprintln!("HumanityOS: Android gave no private folder; files will not be saved"),
    }
    if let Ok(mut held) = APP.lock() {
        // SAFETY: the activity's global reference lives as long as the AndroidApp that owns it,
        // which this static keeps until the process ends (there is no later start in it).
        unsafe { humanity_core::platform::android_jni::set_activity(app.activity_as_ptr()) };
        *held = Some(app.clone());
    }
    // What Android's bars and on-screen keyboard cover, kept by the app's Java from now on, so the
    // pages lay out only where they can be seen (gui/visible_area.rs, 2026-11-22).
    if let Err(e) = humanity_core::platform::android_jni::visible_area_listen() {
        eprintln!("HumanityOS: the window's insets are not followed ({e}); only the content rect is");
    }
    // Staying connected while closed (rung A4, 2026-11-20), when the person turned it on: started
    // now, while the app is coming onto the screen, since Android 12 and later refuse to start a
    // foreground service from the background (crate::notifications::stay_connected).
    let config = crate::config::AppConfig::load();
    // The restart receiver follows the switch at every start, either way (2026-12-04, BUG-462):
    // so it is on for a person who turned Stay connected on before the receiver existed, and off
    // for one whose config.json says off whatever happened since.
    crate::notifications::stay_connected::follow_restarts(config.notifications.stay_connected);
    if config.notifications.stay_connected {
        crate::notifications::stay_connected::apply(true);
    }
    // Notices at all (2026-12-01): Android 13 and later show none until the person allows them,
    // whatever staying connected is set to, so the app asks as it starts once the first run is
    // done (crate::notifications::stay_connected::ask_at_start says why and when).
    if crate::notifications::stay_connected::ask_at_start(config.completed_onboarding, config.notifications.desktop) {
        crate::notifications::stay_connected::ask_for_notices();
    }
    crate::run_android(app);
}

/// The running app, kept so the activity reference handed to humanity-core
/// (`platform::android_jni::set_activity`, for asking to allow notices) stays valid.
static APP: std::sync::Mutex<Option<AndroidApp>> = std::sync::Mutex::new(None);

/// The restart receiver's native start (2026-12-04, BUG-462; android/java/.../Boot.java): Android
/// delivered BOOT_COMPLETED (the phone restarted and was unlocked) or MY_PACKAGE_REPLACED (an update
/// replaced the app) to the receiver, which the app turns on only while Stay connected is on
/// (`stay_connected::follow_restarts`). No activity has started, so android_main has not run, and
/// neither has anything in [`start`]. On Android's main thread, inside the receiver's onReceive:
/// the app's folder, the log, the settings and the stay-connected service here, quickly, while
/// Android's exemption for starting a foreground service from these two broadcasts certainly holds
/// (Boot.java quotes it); the app's state and the connection on a thread of their own
/// (engine/connection_only.rs) until the person opens the app and the window takes over
/// ([`start`]). Nothing may unwind into Java, which would end the process: a panic is caught (the
/// panic hook has written it to the log), and the app connects as before when it is opened.
///
/// The arguments are JNI's raw `JNIEnv*`, `jclass`, `jobject` (the Application) and `jstring` (the
/// app's folder), read by humanity-core (`android_jni::start_without_activity`), which holds the
/// app's JNI.
#[no_mangle]
pub extern "system" fn Java_us_united_1humanity_humanityos_Boot_reconnect(
    env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    app: *mut std::ffi::c_void,
    files_dir: *mut std::ffi::c_void,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reconnect(env, app, files_dir)));
}

/// The work of [`Java_us_united_1humanity_humanityos_Boot_reconnect`].
fn reconnect(env: *mut std::ffi::c_void, app: *mut std::ffi::c_void, files_dir: *mut std::ffi::c_void) {
    use crate::engine::connection_only::{self as headless, RUNNER};
    use crate::notifications::stay_connected as stay;
    logcat::pipe_std_streams();
    if !RUNNER.idle() {
        eprintln!("HumanityOS: a restart's start, with the app already open or connected: nothing to do");
        return;
    }
    // SAFETY: Java's own arguments to this native call, on its thread, during the call.
    let home = match unsafe { humanity_core::platform::android_jni::start_without_activity(env, app, files_dir) } {
        Ok(dir) => PathBuf::from(dir),
        Err(e) => {
            eprintln!("HumanityOS: a restart's start could not read what Java handed it ({e}); the app connects when it is opened");
            return;
        }
    };
    let root = use_app_folder(&home);
    crate::start_logging();
    log::info!("connection only: Android told the app of a restart or an update, with no window open");
    let Some(config) = crate::config::AppConfig::load_if_exists() else {
        stay::follow_restarts(false);
        return;
    };
    if !config.notifications.stay_connected {
        // The receiver was on while the switch is off: it follows the switch again.
        stay::follow_restarts(false);
        return;
    }
    if !headless::reconnects_alone(&config) {
        log::info!("connection only: Stay connected is on, but the identity opens only with the person (a passphrase or a Quick PIN): it connects when the app is opened");
        return;
    }
    humanity_core::i18n::set_language(&config.language);
    if !stay::apply(true) {
        log::warn!("connection only: Android refused the stay-connected service after the restart; the app connects when it is opened");
        return;
    }
    // An update's files and the data compiled into the app, laid out as the windowed start lays
    // them out (the page files the APK carries wait for that start: they need the activity's
    // asset manager, and the connection needs none of them).
    crate::updater::data_sync::commit_at_start(&root);
    humanity_core::storage::extract_data_if_needed();
    let started = RUNNER.start(headless::Start {
        data_dir: crate::native_app::find_data_dir(),
        saves_dir: humanity_systems::persistence::saves_dir(),
        config: Some(config),
        on_end: Box::new(|_| {
            // The identity did not open after all (the key store refused), or the run panicked:
            // no notification over a connection that is not there. The receiver stays on.
            stay::apply(false);
        }),
    });
    if started {
        // An update by itself left "HumanityOS is updating itself" in the bar (updater/phone.rs).
        let _ = humanity_core::platform::android_jni::notice_withdraw(crate::updater::phone::UPDATING_TAG);
    } else if !RUNNER.window_here() {
        stay::apply(false);
    }
}

/// The page files the APK carries (android/build-apk.sh: `assets/files/<path>`, listed in
/// `assets/files.txt`, made by scripts/lib/release-files.js --phone-list) copied into the app's
/// folder, once per version of the app: `apk-files.stamp` holds the version and the list's size,
/// so an updated APK writes its files again and a start after that writes nothing.
///
/// The data files compiled into the app are skipped: the data folder's refresh owns them
/// (crates/humanity-core/src/storage/refresh.rs), keeping a person's edits across updates, as on a
/// desktop. Everything else is written over on each new version, the way a desktop's new download
/// replaces its folder. A path that would leave the folder is refused.
///
/// On the start's own thread, before the first frame (a few seconds the first time: about 135 MiB
/// on 2026-11-14). Android's input watchdog does not run before the window exists.
fn unpack_apk_files(app: &AndroidApp, root: &Path) {
    use std::io::Read;
    let assets = app.asset_manager();
    let Some(mut list) = assets.open(c"files.txt") else {
        // The update APK (android/build-apk.sh step 3c, 2026-11-28): the program alone. The files
        // the app's folder holds are kept; the ones that changed came by themselves before it was
        // installed (src/updater/data_sync.rs) and were moved in above.
        eprintln!("HumanityOS: this APK carries no page files (the update APK); the app's folder keeps its own");
        return;
    };
    let mut text = String::new();
    if let Err(e) = list.read_to_string(&mut text) {
        eprintln!("HumanityOS: files.txt could not be read: {e}");
        return;
    }
    let stamp_path = root.join("apk-files.stamp");
    let stamp = format!("{} {}\n", env!("CARGO_PKG_VERSION"), text.len());
    if std::fs::read_to_string(&stamp_path).ok().as_deref() == Some(stamp.as_str()) {
        return;
    }
    let compiled_in: std::collections::HashSet<&str> =
        humanity_core::embedded_data::EMBEDDED_KEYS.iter().copied().collect();
    let started = std::time::Instant::now();
    let (mut files, mut bytes, mut failed) = (0u32, 0u64, 0u32);
    for rel in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if rel.starts_with('/') || rel.split('/').any(|part| part == ".." || part.is_empty()) {
            eprintln!("HumanityOS: refused a path that leaves the app's folder: {rel}");
            failed += 1;
            continue;
        }
        if rel.strip_prefix("data/").is_some_and(|d| compiled_in.contains(d)) {
            continue;
        }
        let Ok(name) = std::ffi::CString::new(format!("files/{rel}")) else { continue };
        let Some(mut asset) = assets.open(&name) else {
            eprintln!("HumanityOS: {rel} is listed but not in the APK");
            failed += 1;
            continue;
        };
        let dest = root.join(rel);
        if let Some(dir) = dest.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        match std::fs::File::create(&dest).and_then(|mut out| std::io::copy(&mut asset, &mut out)) {
            Ok(n) => {
                files += 1;
                bytes += n;
            }
            Err(e) => {
                eprintln!("HumanityOS: {rel} could not be written: {e}");
                failed += 1;
            }
        }
    }
    eprintln!(
        "HumanityOS: wrote {files} files ({:.1} MiB) from the APK into {} in {:.1} s{}",
        bytes as f64 / 1_048_576.0,
        root.display(),
        started.elapsed().as_secs_f32(),
        if failed > 0 { format!("; {failed} not written") } else { String::new() }
    );
    // Stamped only when every file was written, so a start after a failure tries again.
    if failed == 0 {
        let _ = std::fs::write(&stamp_path, stamp);
    }
}

/// Point HOME, TMPDIR and the working folder at the app's private folder (the module docs), and
/// return the app's storage root (`humanity_core::storage::os_root`, under HOME).
/// Runs before any thread of the app's own reads the environment (from [`start`], or from the
/// restart receiver's start before the connection's thread exists), so setting it here is sound;
/// a second call in the process sets the same values.
fn use_app_folder(home: &Path) -> PathBuf {
    let tmp = home.join("tmp");
    let _ = std::fs::create_dir_all(&tmp);
    std::env::set_var("HOME", home);
    std::env::set_var("TMPDIR", &tmp);
    let root: PathBuf = humanity_core::storage::os_root().unwrap_or_else(|| home.to_path_buf());
    let _ = std::fs::create_dir_all(&root);
    if let Err(e) = std::env::set_current_dir(&root) {
        eprintln!("HumanityOS: could not work in {}: {e}", root.display());
    }
    eprintln!("HumanityOS: the app's folder is {}", root.display());
    root
}

/// stdout and stderr into the system log (the module docs).
mod logcat {
    use std::ffi::CString;
    use std::io::{BufRead, BufReader};
    use std::os::fd::FromRawFd;
    use std::os::raw::{c_char, c_int};

    #[link(name = "log")]
    extern "C" {
        fn __android_log_write(prio: c_int, tag: *const c_char, text: *const c_char) -> c_int;
    }

    /// android/log.h's ANDROID_LOG_INFO.
    const INFO: c_int = 4;

    /// One line straight to logcat under the tag `HumanityOS`, not through the pipe: for the last
    /// line before the process ends (`end_process`), which the pipe's thread might never read.
    pub fn write_now(text: &str) {
        let (Ok(tag), Ok(text)) = (CString::new("HumanityOS"), CString::new(text.replace('\0', ""))) else { return };
        // SAFETY: both pointers are NUL-terminated strings that outlive the call.
        unsafe {
            __android_log_write(INFO, tag.as_ptr(), text.as_ptr());
        }
    }

    /// Replace stdout and stderr with a pipe whose lines a thread writes to logcat. Nothing
    /// happens when the pipe cannot be made (the app runs on; its log files are still written).
    /// Once per process: the restart receiver's start and the windowed app's both ask.
    pub fn pipe_std_streams() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(pipe_now);
    }

    fn pipe_now() {
        let mut fds = [0 as libc::c_int; 2];
        // SAFETY: pipe fills two descriptors on success; dup2 and close take descriptors we own.
        unsafe {
            if libc::pipe(fds.as_mut_ptr()) != 0 {
                return;
            }
            libc::dup2(fds[1], libc::STDOUT_FILENO);
            libc::dup2(fds[1], libc::STDERR_FILENO);
            libc::close(fds[1]);
        }
        let read_end = fds[0];
        let _ = std::thread::Builder::new().name("logcat".into()).spawn(move || {
            // SAFETY: the read end is ours alone from here on.
            let file = unsafe { std::fs::File::from_raw_fd(read_end) };
            let tag = CString::new("HumanityOS").expect("no NUL in the tag");
            for line in BufReader::new(file).split(b'\n') {
                let Ok(mut bytes) = line else { break };
                bytes.retain(|b| *b != 0);
                if let Ok(text) = CString::new(bytes) {
                    // SAFETY: both pointers are NUL-terminated strings that outlive the call.
                    unsafe {
                        __android_log_write(INFO, tag.as_ptr(), text.as_ptr());
                    }
                }
            }
        });
    }
}
