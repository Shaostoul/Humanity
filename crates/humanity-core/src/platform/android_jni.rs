//! The phone app's calls into its own Java (Android rungs A1 and A4, 2026-11-20): Android's key
//! store, the stay-connected service and the notices; since 2026-11-22 the window's insets too
//! (what Android's bars and keyboard cover, `VisibleArea.java`), since 2026-11-23 Attach's
//! document picker (`PickFiles.java`), and since 2026-11-27 handing a downloaded update to Android's
//! installer (`UpdateInstall.java`). Only on Android.
//!
//! Each call attaches the calling thread to the Java VM (cheap when it already is), loads the
//! class through the Application's class loader (a thread the VM did not start sees only
//! Android's own classes through `FindClass`; the Application's loader also sees the app's, so
//! this works from the notices' worker thread as well as the app's main thread), and calls one
//! static method listed in `android_java` (whose test checks every signature against the Java
//! sources). The Java VM and the Application come from ndk-context, which android-activity fills
//! in before `android_main` runs, or, when Android started the app with no activity (the restart
//! receiver, 2026-12-04), from [`start_without_activity`]. A Java exception comes back as an `Err`, never a crash: the
//! whole of it, its stack trace included, goes to the log, and the `Err` carries only its class
//! and message (2026-11-20, the review's finding 6). Nothing here is shown on the screen; Settings
//! says a sentence of its own by key (`auto_unlock::RememberError::words_key`).

use jni::objects::{JByteArray, JClass, JObject, JString};
use jni::signature::RuntimeMethodSignature;
use jni::strings::JNIString;
use jni::{Env, JValue, JValueOwned, JavaVM};

use super::android_java::{self as java, JavaCall};

/// The Java VM and a global reference to the Application, when Android started the app with no
/// activity (2026-12-04, BUG-462: the restart receiver `Boot.java`, through
/// [`start_without_activity`]). ndk-context is filled in only by android-activity, as an activity
/// starts, so until then every call here uses these; after it, these still (the same VM, and the
/// same Application android-activity hands ndk-context). Set once per process, never released.
// reuse: not a reuse: the process's Java VM and Application handles, never data served from memory.
static WITHOUT_ACTIVITY: std::sync::OnceLock<(usize, usize)> = std::sync::OnceLock::new();

/// Run `f` with this thread attached to the app's Java VM and the Application object. `what`
/// names the call in the log.
fn with_app<T>(what: &str, f: impl FnOnce(&mut Env, &JObject) -> jni::errors::Result<T>) -> Result<T, String> {
    let (vm, app) = match WITHOUT_ACTIVITY.get() {
        Some(&(vm, app)) => (vm as *mut std::ffi::c_void, app as *mut std::ffi::c_void),
        None => {
            let ctx = ndk_context::android_context();
            (ctx.vm(), ctx.context())
        }
    };
    if vm.is_null() || app.is_null() {
        return Err("Android has not handed the app its Java VM yet".into());
    }
    // SAFETY: the process's JavaVM and a global reference to the Application, set once (by
    // android-activity in ndk-context, or by start_without_activity) and never released.
    let vm = unsafe { JavaVM::from_raw(vm.cast()) };
    let raw: jni::sys::jobject = app.cast();
    vm.attach_current_thread(|env| -> jni::errors::Result<T> {
        // SAFETY: a valid global reference (above) that outlives this call; the cast does not
        // take ownership, so it is never deleted here.
        let app = unsafe { env.as_cast_raw::<JObject>(&raw) }?;
        f(env, &app)
    })
    .map_err(|e| {
        log::warn!("android: {what}: {e}");
        short(&e)
    })
}

/// A JNI error without a Java stack trace: the exception's class and message.
fn short(e: &jni::errors::Error) -> String {
    match e {
        jni::errors::Error::CaughtJavaException { name, msg, .. } => format!("{name}: {msg}"),
        other => other.to_string().lines().next().unwrap_or_default().to_string(),
    }
}

/// Whether [`bytes_of`] wipes the Java array once copied: yes for a plaintext.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Wipe {
    Yes,
    No,
}

/// The app's class `call.class`, through the Application's class loader.
fn app_class<'l>(env: &mut Env<'l>, app: &JObject, call: &JavaCall) -> jni::errors::Result<JClass<'l>> {
    class_named(env, app, &call.class_name())
}

/// The class `name` ("java.util.Locale", or one of the app's own), through the Application's class
/// loader, which asks Android's own loader first and so finds Android's classes as well as the app's.
fn class_named<'l>(env: &mut Env<'l>, app: &JObject, name: &str) -> jni::errors::Result<JClass<'l>> {
    let loader = env
        .call_method(app, JNIString::from("getClassLoader"), RuntimeMethodSignature::from_str("()Ljava/lang/ClassLoader;")?.method_signature(), &[])?
        .l()?;
    let name = env.new_string(name)?;
    let class = env
        .call_method(
            &loader,
            JNIString::from("loadClass"),
            RuntimeMethodSignature::from_str("(Ljava/lang/String;)Ljava/lang/Class;")?.method_signature(),
            &[JValue::Object(&name)],
        )?
        .l()?;
    env.cast_local::<JClass>(class)
}

/// Call the static method `call` with `args`.
fn call_static<'l>(env: &mut Env<'l>, app: &JObject, call: &JavaCall, args: &[JValue]) -> jni::errors::Result<JValueOwned<'l>> {
    let class = app_class(env, app, call)?;
    let sig = RuntimeMethodSignature::from_str(call.sig)?;
    env.call_static_method(&class, JNIString::from(call.method), sig.method_signature(), args)
}

/// A Java `byte[]` as bytes; `None` for null. With [`Wipe::Yes`] the Java array is overwritten
/// with zeros once copied, so the plaintext does not wait in the Java heap for the garbage
/// collector (2026-11-20, the review's finding 5); the caller wipes the `Vec` once used.
fn bytes_of(env: &mut Env, obj: JObject, wipe: Wipe) -> jni::errors::Result<Option<Vec<u8>>> {
    if obj.is_null() {
        return Ok(None);
    }
    let array = env.cast_local::<JByteArray>(obj)?;
    let mut bytes = env.convert_byte_array(&array)?;
    if wipe == Wipe::Yes {
        let zeros = vec![0i8; bytes.len()];
        if let Err(e) = array.set_region(env, 0, &zeros) {
            super::key_wrap::wipe(&mut bytes);
            return Err(e);
        }
    }
    Ok(Some(bytes))
}

// ── Android's key store (rung A1) ───────────────────────────────────────────

/// Make a fresh AES-256-GCM key under `alias` inside Android's key store, replacing any: a
/// separate security chip (StrongBox) when the phone has one, else its secure hardware, else
/// software. Returns where it went (`key_wrap::Protection` codes), plus `key_wrap::UNLOCKED_ONLY`
/// when it carries Android's unlocked-only rule (`key_wrap::KeyInfo::from_code` reads both).
pub fn key_create(alias: &str) -> Result<i32, String> {
    with_app("key_create", |env, app| {
        let alias = env.new_string(alias)?;
        call_static(env, app, &java::KEY_CREATE, &[JValue::Object(&alias)])?.i()
    })
}

/// Seal `plain` with `alias`'s key, binding `aad`: the 12-byte nonce, then the sealed bytes. The
/// Java copy of `plain` is wiped by `KeyStoreBridge.seal` itself; the caller wipes its own.
pub fn key_seal(alias: &str, plain: &[u8], aad: &[u8]) -> Result<Vec<u8>, String> {
    with_app("key_seal", |env, app| {
        let alias = env.new_string(alias)?;
        let plain = env.byte_array_from_slice(plain)?;
        let aad = env.byte_array_from_slice(aad)?;
        let out = call_static(env, app, &java::KEY_SEAL, &[JValue::Object(&alias), JValue::Object(&plain), JValue::Object(&aad)])?.l()?;
        Ok(bytes_of(env, out, Wipe::No)?.unwrap_or_default())
    })
}

/// Open `sealed` with `alias`'s key: `None` when the key store no longer holds that key. The Java
/// array holding the plaintext is overwritten with zeros once copied; the caller wipes the `Vec`.
pub fn key_unseal(alias: &str, nonce: &[u8], sealed: &[u8], aad: &[u8]) -> Result<Option<Vec<u8>>, String> {
    with_app("key_unseal", |env, app| {
        let alias = env.new_string(alias)?;
        let nonce = env.byte_array_from_slice(nonce)?;
        let sealed = env.byte_array_from_slice(sealed)?;
        let aad = env.byte_array_from_slice(aad)?;
        let out = call_static(
            env,
            app,
            &java::KEY_UNSEAL,
            &[JValue::Object(&alias), JValue::Object(&nonce), JValue::Object(&sealed), JValue::Object(&aad)],
        )?
        .l()?;
        bytes_of(env, out, Wipe::Yes)
    })
}

/// Delete `alias`'s key (nothing when there is none).
pub fn key_forget(alias: &str) -> Result<(), String> {
    with_app("key_forget", |env, app| {
        let alias = env.new_string(alias)?;
        call_static(env, app, &java::KEY_FORGET, &[JValue::Object(&alias)])?.v()
    })
}

// ── Staying connected and the notices (rung A4) ─────────────────────────────

/// Start the stay-connected service with its notification's words: false when Android refused
/// it (the reason is in logcat).
pub fn service_start(channel: &str, title: &str, text: &str) -> Result<bool, String> {
    with_app("service_start", |env, app| {
        let channel: JString = env.new_string(channel)?;
        let title = env.new_string(title)?;
        let text = env.new_string(text)?;
        call_static(env, app, &java::SERVICE_START, &[JValue::Object(app), JValue::Object(&channel), JValue::Object(&title), JValue::Object(&text)])?.z()
    })
}

/// Stop the stay-connected service (nothing when it is not running).
pub fn service_stop() -> Result<(), String> {
    with_app("service_stop", |env, app| call_static(env, app, &java::SERVICE_STOP, &[JValue::Object(app)])?.v())
}

/// Turn the restart receiver (`Boot.java`) on or off: on, Android starts staying connected again
/// after a restart or an update (2026-12-04, BUG-462).
pub fn boot_follow(on: bool) -> Result<(), String> {
    with_app("boot_follow", |env, app| call_static(env, app, &java::BOOT_FOLLOW, &[JValue::Object(app), JValue::Bool(on.into())])?.v())
}

/// The restart receiver's start, from the arguments Java passed its native method
/// (`Boot.reconnect(Context app, String filesDir)`, src/android.rs, 2026-12-04, BUG-462): keeps the
/// Java VM and a global reference to the Application for every later call here
/// ([`WITHOUT_ACTIVITY`]: no activity has started, so ndk-context holds nothing), and gives the
/// app's own folder, the one NativeActivity hands the windowed app (`getFilesDir`).
///
/// # Safety
/// `env` is the JNIEnv Java passed the native method, on this thread, and `app` and `files_dir`
/// are its local references to the Application and a String; used only during that call.
pub unsafe fn start_without_activity(
    env: *mut std::ffi::c_void,
    app: *mut std::ffi::c_void,
    files_dir: *mut std::ffi::c_void,
) -> Result<String, String> {
    if env.is_null() || app.is_null() || files_dir.is_null() {
        return Err("Java handed the restart's start a null argument".into());
    }
    // SAFETY: the caller's contract: a valid JNIEnv for this thread, inside the native call.
    let mut unowned = unsafe { jni::EnvUnowned::from_raw(env.cast()) };
    let app_raw: jni::sys::jobject = app.cast();
    let dir_raw: jni::sys::jobject = files_dir.cast();
    let outcome = unowned.with_env(|env| -> jni::errors::Result<String> {
        // SAFETY: Java's own local references for this call (the caller's contract).
        let app = unsafe { env.as_cast_raw::<JObject>(&app_raw) }?;
        let dir = unsafe { env.as_cast_raw::<JString>(&dir_raw) }?;
        if WITHOUT_ACTIVITY.get().is_none() {
            let vm = env.get_java_vm()?;
            // Never released: the handle lives as long as the process (WITHOUT_ACTIVITY).
            let global = env.new_global_ref(app)?.into_raw();
            let _ = WITHOUT_ACTIVITY.set((vm.get_raw() as usize, global as usize));
        }
        dir.try_to_string(env)
    });
    match outcome.into_outcome() {
        jni::Outcome::Ok(dir) => Ok(dir),
        jni::Outcome::Err(e) => {
            log::warn!("android: start_without_activity: {e}");
            Err(short(&e))
        }
        jni::Outcome::Panic(_) => Err("reading Java's arguments panicked".into()),
    }
}

/// The words of one notice: what it says, and what a locked phone's screen may show instead.
pub struct NoticeWords<'a> {
    pub channel: &'a str,
    pub tag: &'a str,
    pub title: &'a str,
    pub body: &'a str,
    /// The person chose a line on the locked screen (Settings, Notifications, off by default).
    /// Without it a phone's secure lock screen (a PIN, pattern or password) shows nothing of the
    /// notice (`Notices.lockScreenVisibility`); a swipe-only lock shows it whole either way.
    pub lock_screen_line: bool,
    pub public_title: &'a str,
    pub public_body: &'a str,
}

/// What a tap on a notice opens (2026-11-30, `Arrive.java`): the server, the conversation as the
/// Chat page names it, and the room (empty for a person). The default, all empty: the app only.
#[derive(Default)]
pub struct NoticeOpens<'a> {
    pub server: &'a str,
    pub conversation: &'a str,
    pub room: &'a str,
}

/// Post a notice whose tap opens the app; one with the same tag replaces it.
pub fn notice_show(w: &NoticeWords) -> Result<(), String> {
    notice_show_opening(w, &NoticeOpens::default())
}

/// Post a notice whose tap opens `o`'s conversation; one with the same tag replaces it.
pub fn notice_show_opening(w: &NoticeWords, o: &NoticeOpens) -> Result<(), String> {
    with_app("notice_show", |env, app| {
        let channel = env.new_string(w.channel)?;
        let tag = env.new_string(w.tag)?;
        let title = env.new_string(w.title)?;
        let body = env.new_string(w.body)?;
        let public_title = env.new_string(w.public_title)?;
        let public_body = env.new_string(w.public_body)?;
        let server = env.new_string(o.server)?;
        let conversation = env.new_string(o.conversation)?;
        let room = env.new_string(o.room)?;
        let args = [
            JValue::Object(app),
            JValue::Object(&channel),
            JValue::Object(&tag),
            JValue::Object(&title),
            JValue::Object(&body),
            JValue::Bool(w.lock_screen_line.into()),
            JValue::Object(&public_title),
            JValue::Object(&public_body),
            JValue::Object(&server),
            JValue::Object(&conversation),
            JValue::Object(&room),
        ];
        call_static(env, app, &java::NOTICE_SHOW, &args)?.v()
    })
}

/// Take the notice tagged `tag` back.
pub fn notice_withdraw(tag: &str) -> Result<(), String> {
    with_app("notice_withdraw", |env, app| {
        let tag = env.new_string(tag)?;
        call_static(env, app, &java::NOTICE_WITHDRAW, &[JValue::Object(app), JValue::Object(&tag)])?.v()
    })
}

/// Whether Android lets the app show notices (the person can turn them off in Android's settings,
/// and on Android 13 and later they are off until allowed).
pub fn notices_allowed() -> Result<bool, String> {
    with_app("notices_allowed", |env, app| call_static(env, app, &java::NOTICES_ALLOWED, &[JValue::Object(app)])?.z())
}

/// The running NativeActivity, as a raw `jobject`, for the one call that needs an activity rather
/// than the Application (asking to allow notices). Set by the app's entry point (src/android.rs);
/// null until then.
static ACTIVITY: std::sync::atomic::AtomicPtr<std::ffi::c_void> = std::sync::atomic::AtomicPtr::new(std::ptr::null_mut());

/// Hand over the running NativeActivity (android-activity's `AndroidApp::activity_as_ptr`).
///
/// # Safety
/// `activity` must be null or a global reference to the NativeActivity that stays valid until it
/// is replaced by another call (src/android.rs keeps the `AndroidApp` that owns it alive).
pub unsafe fn set_activity(activity: *mut std::ffi::c_void) {
    ACTIVITY.store(activity, std::sync::atomic::Ordering::SeqCst);
}

/// Ask the person to allow notices (Android 13 and later), on the activity [`set_activity`]
/// handed over.
pub fn notices_ask() -> Result<(), String> {
    let activity = ACTIVITY.load(std::sync::atomic::Ordering::SeqCst);
    if activity.is_null() {
        return Err("no activity on screen to ask from".into());
    }
    let raw: jni::sys::jobject = activity.cast();
    with_app("notices_ask", |env, app| {
        // SAFETY: set_activity's contract: a valid global reference until replaced.
        let activity = unsafe { env.as_cast_raw::<JObject>(&raw) }?;
        call_static(env, app, &java::NOTICES_ASK, &[JValue::Object(&activity)])?.v()
    })
}

/// Whether the activity [`set_activity`] handed over is going for good (2026-12-04, BUG-463):
/// `Activity.isFinishing()` (swiped away in the recent-apps list, or the no-GPU dialog's Close) or
/// `Activity.isDestroyed()`. Android sets both on its main thread before it calls the activity's
/// `onDestroy`, which is what wakes the app's loop with android-activity's Destroy, so the loop
/// that asks right after sees them. Two of Android's own methods (API 1 and 17), called directly
/// rather than through a Java class of the app's. src/engine/app_lifecycle.rs says why it matters:
/// winit never ends the app's loop on onDestroy, and Android's main thread waits for that loop.
pub fn activity_ending() -> Result<bool, String> {
    let activity = ACTIVITY.load(std::sync::atomic::Ordering::SeqCst);
    if activity.is_null() {
        return Err("no activity handed over to ask".into());
    }
    let raw: jni::sys::jobject = activity.cast();
    with_app("activity_ending", |env, _app| {
        // SAFETY: set_activity's contract: a valid global reference until replaced.
        let activity = unsafe { env.as_cast_raw::<JObject>(&raw) }?;
        let finishing = env.call_method(&activity, JNIString::from("isFinishing"), RuntimeMethodSignature::from_str("()Z")?.method_signature(), &[])?.z()?;
        if finishing {
            return Ok(true);
        }
        env.call_method(&activity, JNIString::from("isDestroyed"), RuntimeMethodSignature::from_str("()Z")?.method_signature(), &[])?.z()
    })
}

// ── The part of the window a person can see (2026-11-22) ────────────────────

/// Start keeping the window's insets (the status bar, the navigation bar, a display cutout and the
/// on-screen keyboard) on the activity [`set_activity`] handed over: `VisibleArea.java` listens on
/// the window's root view. A second call for the same window adds nothing.
pub fn visible_area_listen() -> Result<(), String> {
    let activity = ACTIVITY.load(std::sync::atomic::Ordering::SeqCst);
    if activity.is_null() {
        return Err("no activity on screen to listen on".into());
    }
    let raw: jni::sys::jobject = activity.cast();
    with_app("visible_area_listen", |env, app| {
        // SAFETY: set_activity's contract: a valid global reference until replaced.
        let activity = unsafe { env.as_cast_raw::<JObject>(&raw) }?;
        call_static(env, app, &java::VISIBLE_AREA_LISTEN, &[JValue::Object(&activity)])?.v()
    })
}

/// How far in from each edge of the window Android's bars, a cutout and the keyboard reach, in the
/// window's pixels: `[left, top, right, bottom]`. `None` before Android first reported them
/// (src/gui/visible_area.rs takes the area inside them as the part a person can see).
pub fn visible_area_insets() -> Result<Option<[i32; 4]>, String> {
    with_app("visible_area_insets", |env, app| {
        let obj = call_static(env, app, &java::VISIBLE_AREA_INSETS, &[])?.l()?;
        if obj.is_null() {
            return Ok(None);
        }
        let array = env.cast_local::<jni::objects::JIntArray>(obj)?;
        let mut out = [0i32; 4];
        array.get_region(env, 0, &mut out)?;
        Ok(Some(out))
    })
}

// ── Attach: Android's document picker (2026-11-23) ──────────────────────────

/// Open Android's document picker over the app (`PickFiles.java`), on the activity
/// [`set_activity`] handed over: the person chooses from Photos, Downloads, Drive or anything else
/// Android offers. The answer is taken with [`pick_files_take`].
pub fn pick_files_start() -> Result<(), String> {
    let activity = ACTIVITY.load(std::sync::atomic::Ordering::SeqCst);
    if activity.is_null() {
        return Err("no activity on screen to open the picker from".into());
    }
    let raw: jni::sys::jobject = activity.cast();
    with_app("pick_files_start", |env, app| {
        // SAFETY: set_activity's contract: a valid global reference until replaced.
        let activity = unsafe { env.as_cast_raw::<JObject>(&raw) }?;
        call_static(env, app, &java::PICK_FILES_START, &[JValue::Object(&activity)])?.v()
    })
}

/// A Java `String[]` as strings; `None` for null.
fn strings_of(env: &mut Env, obj: JObject) -> jni::errors::Result<Option<Vec<String>>> {
    if obj.is_null() {
        return Ok(None);
    }
    let array = env.cast_local::<jni::objects::JObjectArray<JString>>(obj)?;
    let n = array.len(env)?;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let s: JString = array.get_element(env, i)?;
        out.push(s.try_to_string(env)?);
    }
    Ok(Some(out))
}

/// The picker's answer as `PickFiles.take` holds it ("picked" then each chosen document's URI,
/// "cancelled", or "failed" then why), taken; `None` while the person has not answered. The chat
/// reads it (src/gui/pages/chat/attach_android.rs `parse`).
pub fn pick_files_take() -> Result<Option<Vec<String>>, String> {
    with_app("pick_files_take", |env, app| {
        let out = call_static(env, app, &java::PICK_FILES_TAKE, &[])?.l()?;
        strings_of(env, out)
    })
}

/// A chosen document's name as its provider shows it ("" when it says none) and its size in bytes
/// (`None` when the provider does not know it).
pub fn pick_files_describe(uri: &str) -> Result<(String, Option<u64>), String> {
    with_app("pick_files_describe", |env, app| {
        let uri = env.new_string(uri)?;
        let out = call_static(env, app, &java::PICK_FILES_DESCRIBE, &[JValue::Object(app), JValue::Object(&uri)])?.l()?;
        let parts = strings_of(env, out)?.unwrap_or_default();
        let name = parts.first().cloned().unwrap_or_default();
        let size = parts.get(1).and_then(|s| s.parse::<i64>().ok()).filter(|n| *n >= 0).map(|n| n as u64);
        Ok((name, size))
    })
}

/// Copy a chosen document, streamed, into the file `dest`, at most `max` bytes: the bytes copied,
/// or `None` when it holds more than `max` (the part copied is deleted by the Java).
pub fn pick_files_copy(uri: &str, dest: &str, max: u64) -> Result<Option<u64>, String> {
    with_app("pick_files_copy", |env, app| {
        let uri = env.new_string(uri)?;
        let dest = env.new_string(dest)?;
        let max = i64::try_from(max).unwrap_or(i64::MAX);
        let n = call_static(env, app, &java::PICK_FILES_COPY, &[JValue::Object(app), JValue::Object(&uri), JValue::Object(&dest), JValue::Long(max)])?.j()?;
        Ok(u64::try_from(n).ok())
    })
}

// ── The phone app's own updates (2026-11-27) ────────────────────────────────

/// The activity [`set_activity`] handed over, as a raw `jobject`, for the update's calls.
fn update_activity() -> Result<jni::sys::jobject, String> {
    let activity = ACTIVITY.load(std::sync::atomic::Ordering::SeqCst);
    if activity.is_null() {
        return Err("no activity on screen to install from".into());
    }
    Ok(activity.cast())
}

/// A Java `String` answer as text; "" for null.
fn string_of(env: &mut Env, out: JObject) -> jni::errors::Result<String> {
    if out.is_null() {
        return Ok(String::new());
    }
    let out = env.cast_local::<JString>(out)?;
    out.try_to_string(env)
}

/// Stream the downloaded, checked update `name` (a file in the app's `updates` folder,
/// src/updater/phone.rs) into a PackageInstaller session (`UpdateInstall.java`, since 2026-11-28),
/// without committing it, on the activity [`set_activity`] handed over: `by_itself` asks Android for
/// no question (Android 12 and later, where it allows it) and hands in `sha256`, the hash the signed
/// release manifest names, so other bytes are refused; asking, `sha256` is empty. Returns the Java's
/// answer: "" once staged, a `needs-person:` word when an install by itself needs the person,
/// otherwise why not (src/updater/phone.rs reads it). `Err` is a JNI error. It streams the APK into
/// the session, so it is called on a thread of the app's own, never the frame's.
pub fn update_stage(name: &str, by_itself: bool, sha256: &str) -> Result<String, String> {
    let raw = update_activity()?;
    with_app("update_stage", |env, app| {
        // SAFETY: set_activity's contract: a valid global reference until replaced.
        let activity = unsafe { env.as_cast_raw::<JObject>(&raw) }?;
        let name = env.new_string(name)?;
        let sha256 = env.new_string(sha256)?;
        let args = [JValue::Object(&activity), JValue::Object(&name), JValue::Bool(by_itself.into()), JValue::Object(&sha256)];
        let out = call_static(env, app, &java::UPDATE_STAGE, &args)?.l()?;
        string_of(env, out)
    })
}

/// Inspect the downloaded update APK `name` in the app's `updates` folder (UpdateInstall.java `inspect`,
/// 2026-12-04): its answer, `None` when the Java answered null. Needs no activity on screen: the
/// download thread asks it, the app open or not.
pub fn update_inspect(name: &str) -> Result<Option<Vec<String>>, String> {
    with_app("update_inspect", |env, app| {
        let name = env.new_string(name)?;
        let out = call_static(env, app, &java::UPDATE_INSPECT, &[JValue::Object(app), JValue::Object(&name)])?.l()?;
        strings_of(env, out)
    })
}

/// Hand the staged session to Android: "" once committed, otherwise why not.
pub fn update_commit() -> Result<String, String> {
    let raw = update_activity()?;
    with_app("update_commit", |env, app| {
        // SAFETY: set_activity's contract: a valid global reference until replaced.
        let activity = unsafe { env.as_cast_raw::<JObject>(&raw) }?;
        let out = call_static(env, app, &java::UPDATE_COMMIT, &[JValue::Object(&activity)])?.l()?;
        string_of(env, out)
    })
}

// ── The phone's language (2026-12-08) ───────────────────────────────────────

/// The phone's language as a language tag ("es-MX", "zh-Hant-TW"): `Locale.getDefault()`, which
/// Android sets from the phone's own language when the app starts, and its `toLanguageTag()`
/// (API 21). The first run's language step preselects from it (humanity_core::i18n
/// `device_languages`, gap C10 (b) of docs/design/mobile-pilot.md). Two of Android's own methods,
/// called directly rather than through a Java class of the app's, as `activity_ending` calls its two.
pub fn device_language() -> Result<String, String> {
    with_app("device_language", |env, app| {
        let class = class_named(env, app, "java.util.Locale")?;
        let locale = env
            .call_static_method(&class, JNIString::from("getDefault"), RuntimeMethodSignature::from_str("()Ljava/util/Locale;")?.method_signature(), &[])?
            .l()?;
        if locale.is_null() {
            return Ok(String::new());
        }
        let tag = env
            .call_method(&locale, JNIString::from("toLanguageTag"), RuntimeMethodSignature::from_str("()Ljava/lang/String;")?.method_signature(), &[])?
            .l()?;
        string_of(env, tag)
    })
}

/// Drop the staged session (the person came back before it was handed over).
pub fn update_abandon() -> Result<(), String> {
    let raw = update_activity()?;
    with_app("update_abandon", |env, app| {
        // SAFETY: set_activity's contract: a valid global reference until replaced.
        let activity = unsafe { env.as_cast_raw::<JObject>(&raw) }?;
        call_static(env, app, &java::UPDATE_ABANDON, &[JValue::Object(&activity)])?.v()
    })
}

/// At start: drop every update session of the app's own left from an earlier run.
pub fn update_clear() -> Result<(), String> {
    with_app("update_clear", |env, app| call_static(env, app, &java::UPDATE_CLEAR, &[JValue::Object(app)])?.v())
}

/// Whether the network in use is metered (mobile data), as Android's `isActiveNetworkMetered` says.
pub fn network_metered() -> Result<bool, String> {
    with_app("network_metered", |env, app| call_static(env, app, &java::NETWORK_METERED, &[JValue::Object(app)])?.z())
}

/// Whether the screen is on (`PowerManager.isInteractive`).
pub fn screen_on() -> Result<bool, String> {
    with_app("screen_on", |env, app| call_static(env, app, &java::SCREEN_ON, &[JValue::Object(app)])?.z())
}

/// Whether the phone is plugged in to charge (the sticky battery broadcast's `EXTRA_PLUGGED`).
pub fn charging() -> Result<bool, String> {
    with_app("charging", |env, app| call_static(env, app, &java::CHARGING, &[JValue::Object(app)])?.z())
}

/// Android's answer about the update's session, as `UpdateInstall.take` holds it ("confirm",
/// "declined", or "failed" then a word for why and Android's message), taken; `None` while none
/// waits. src/updater/phone.rs `parse_answer` reads it.
pub fn update_take() -> Result<Option<Vec<String>>, String> {
    with_app("update_take", |env, app| {
        let out = call_static(env, app, &java::UPDATE_TAKE, &[])?.l()?;
        strings_of(env, out)
    })
}

// ── No graphics adapter could draw the pages (2026-11-30) ────────────────────

/// Show src/engine/no_gpu.rs's words in Android's own dialog over the app (`NoGpu.java`), on the
/// activity [`set_activity`] handed over: with no GPU the app cannot draw them itself.
pub fn no_gpu_show(title: &str, body: &str, open: &str, url: &str, close: &str) -> Result<(), String> {
    let activity = ACTIVITY.load(std::sync::atomic::Ordering::SeqCst);
    if activity.is_null() {
        return Err("no activity on screen to show the words on".into());
    }
    let raw: jni::sys::jobject = activity.cast();
    with_app("no_gpu_show", |env, app| {
        // SAFETY: set_activity's contract: a valid global reference until replaced.
        let activity = unsafe { env.as_cast_raw::<JObject>(&raw) }?;
        let title = env.new_string(title)?;
        let body = env.new_string(body)?;
        let open = env.new_string(open)?;
        let url = env.new_string(url)?;
        let close = env.new_string(close)?;
        let args = [
            JValue::Object(&activity),
            JValue::Object(&title),
            JValue::Object(&body),
            JValue::Object(&open),
            JValue::Object(&url),
            JValue::Object(&close),
        ];
        call_static(env, app, &java::NO_GPU_SHOW, &args)?.v()
    })
}

// ── The microphone, asked for when a call starts (2026-11-30) ───────────────

/// Run `f` with the activity [`set_activity`] handed over (`what` names the call in the log): the
/// microphone's calls that need an activity rather than the Application.
fn with_activity<T>(what: &str, f: impl FnOnce(&mut Env, &JObject, &JObject) -> jni::errors::Result<T>) -> Result<T, String> {
    let activity = ACTIVITY.load(std::sync::atomic::Ordering::SeqCst);
    if activity.is_null() {
        return Err("no activity on screen".into());
    }
    let raw: jni::sys::jobject = activity.cast();
    with_app(what, |env, app| {
        // SAFETY: set_activity's contract: a valid global reference until replaced.
        let activity = unsafe { env.as_cast_raw::<JObject>(&raw) }?;
        f(env, app, &activity)
    })
}

/// Whether the person lets the app use the microphone (`Microphone.allowed`).
pub fn mic_allowed() -> Result<bool, String> {
    with_app("mic_allowed", |env, app| call_static(env, app, &java::MIC_ALLOWED, &[JValue::Object(app)])?.z())
}

/// Ask for the microphone with Android's own question (`Microphone.ask`). Only the call gate asks
/// (src/gui/pages/chat/mic_access.rs), at the moment a person starts or answers a call.
pub fn mic_ask() -> Result<(), String> {
    with_activity("mic_ask", |env, app, activity| call_static(env, app, &java::MIC_ASK, &[JValue::Object(activity)])?.v())
}

/// Whether asking again shows Android's question (`Microphone.canAskAgain`).
pub fn mic_can_ask_again() -> Result<bool, String> {
    with_activity("mic_can_ask_again", |env, app, activity| call_static(env, app, &java::MIC_CAN_ASK_AGAIN, &[JValue::Object(activity)])?.z())
}

/// Open Android's settings page for this app (`Microphone.openSettings`).
pub fn mic_open_settings() -> Result<(), String> {
    with_activity("mic_open_settings", |env, app, activity| call_static(env, app, &java::MIC_OPEN_SETTINGS, &[JValue::Object(activity)])?.v())
}

// ── The camera, asked for when the person taps Scan (2026-12-08) ────────────

/// Whether the person lets the app use the camera (`Camera.allowed`).
pub fn camera_allowed() -> Result<bool, String> {
    with_app("camera_allowed", |env, app| call_static(env, app, &java::CAMERA_ALLOWED, &[JValue::Object(app)])?.z())
}

/// Ask for the camera with Android's own question (`Camera.ask`). Only the scanner asks
/// (src/gui/scan/camera.rs), after the person tapped Scan and its card said why.
pub fn camera_ask() -> Result<(), String> {
    with_activity("camera_ask", |env, app, activity| call_static(env, app, &java::CAMERA_ASK, &[JValue::Object(activity)])?.v())
}

/// Whether asking again shows Android's question (`Camera.canAskAgain`).
pub fn camera_can_ask_again() -> Result<bool, String> {
    with_activity("camera_can_ask_again", |env, app, activity| call_static(env, app, &java::CAMERA_CAN_ASK_AGAIN, &[JValue::Object(activity)])?.z())
}

/// Open Android's settings page for this app (`Camera.openSettings`).
pub fn camera_open_settings() -> Result<(), String> {
    with_activity("camera_open_settings", |env, app, activity| call_static(env, app, &java::CAMERA_OPEN_SETTINGS, &[JValue::Object(activity)])?.v())
}

/// Open the back camera and start its frames (`Camera.start`): "" when on its way, else why not.
pub fn camera_start() -> Result<String, String> {
    with_activity("camera_start", |env, app, activity| {
        let out = call_static(env, app, &java::CAMERA_START, &[JValue::Object(activity)])?.l()?;
        string_of(env, out)
    })
}

/// Stop the camera and forget its last frame (`Camera.stop`).
pub fn camera_stop() -> Result<(), String> {
    with_app("camera_stop", |env, app| call_static(env, app, &java::CAMERA_STOP, &[])?.v())
}

/// The camera's state as `Camera.state` words it.
pub fn camera_state() -> Result<String, String> {
    with_app("camera_state", |env, app| {
        let out = call_static(env, app, &java::CAMERA_STATE, &[])?.l()?;
        string_of(env, out)
    })
}

/// The newest frame not taken yet (`Camera.take`: a 12-byte header, then the brightness), or `None`.
pub fn camera_take() -> Result<Option<Vec<u8>>, String> {
    with_activity("camera_take", |env, app, activity| {
        let out = call_static(env, app, &java::CAMERA_TAKE, &[JValue::Object(activity)])?.l()?;
        bytes_of(env, out, Wipe::No)
    })
}

/// Whether the camera has a light that can stay on (`Camera.hasLight`).
pub fn camera_has_light() -> Result<bool, String> {
    with_app("camera_has_light", |env, app| call_static(env, app, &java::CAMERA_HAS_LIGHT, &[])?.z())
}

/// Turn the camera's light on or off (`Camera.light`): false when it cannot.
pub fn camera_light(on: bool) -> Result<bool, String> {
    with_app("camera_light", |env, app| call_static(env, app, &java::CAMERA_LIGHT, &[JValue::Bool(on.into())])?.z())
}

// ── What arrives from outside the app, and battery savers (2026-11-30) ──────

/// The oldest arrival `Arrive.java` keeps, taken: {"notice", server, conversation, room} for a tap
/// on a message notice, {"link", the link} for a humanityos:// link; `None` while nothing waits.
/// src/links/mod.rs `Arrival::from_java` reads it.
pub fn arrive_take() -> Result<Option<Vec<String>>, String> {
    with_app("arrive_take", |env, app| {
        let out = call_static(env, app, &java::ARRIVE_TAKE, &[])?.l()?;
        strings_of(env, out)
    })
}

/// Whether Android already leaves the app out of its battery optimisation
/// (`PowerManager.isIgnoringBatteryOptimizations`, no permission needed).
pub fn battery_exempt() -> Result<bool, String> {
    with_app("battery_exempt", |env, app| call_static(env, app, &java::BATTERY_EXEMPT, &[JValue::Object(app)])?.z())
}

/// Open Android's battery optimisation list over the app, on the activity [`set_activity`] handed
/// over: false when this phone has no such screen.
pub fn battery_settings_open() -> Result<bool, String> {
    let activity = ACTIVITY.load(std::sync::atomic::Ordering::SeqCst);
    if activity.is_null() {
        return Err("no activity on screen to open the battery list from".into());
    }
    let raw: jni::sys::jobject = activity.cast();
    with_app("battery_settings_open", |env, app| {
        // SAFETY: set_activity's contract: a valid global reference until replaced.
        let activity = unsafe { env.as_cast_raw::<JObject>(&raw) }?;
        call_static(env, app, &java::BATTERY_SETTINGS_OPEN, &[JValue::Object(&activity)])?.z()
    })
}

// ── The keyboard's text connection (2026-12-04, BUG-461) ─────────────────────

/// A text box took the focus (`TextInput.start`, src/gui/text_input.rs): the keyboard's copy starts
/// as `text` with the selection `sel` (UTF-16), as copy number `generation`, and the keyboard opens,
/// as a password keyboard with no suggestions and no learning when `secret`.
pub fn text_input_start(text: &str, sel: (i32, i32), secret: bool, generation: i32) -> Result<(), String> {
    with_activity("text_input_start", |env, app, activity| {
        let text = env.new_string(text)?;
        let args = [
            JValue::Object(activity),
            JValue::Object(&text),
            JValue::Int(sel.0),
            JValue::Int(sel.1),
            JValue::Bool(secret.into()),
            JValue::Int(generation),
        ];
        call_static(env, app, &java::TEXT_INPUT_START, &args)?.v()
    })
}

/// The box changed by itself (`TextInput.sync`): the copy becomes `text` with the selection `sel`
/// (UTF-16), nothing composed, as copy number `generation`.
pub fn text_input_sync(text: &str, sel: (i32, i32), generation: i32) -> Result<(), String> {
    with_activity("text_input_sync", |env, app, activity| {
        let text = env.new_string(text)?;
        let args = [JValue::Object(activity), JValue::Object(&text), JValue::Int(sel.0), JValue::Int(sel.1), JValue::Int(generation)];
        call_static(env, app, &java::TEXT_INPUT_SYNC, &args)?.v()
    })
}

/// The focused box was tapped (`TextInput.show`): the keyboard opens again (BUG-451).
pub fn text_input_show() -> Result<(), String> {
    with_activity("text_input_show", |env, app, activity| call_static(env, app, &java::TEXT_INPUT_SHOW, &[JValue::Object(activity)])?.v())
}

/// No box has the focus (`TextInput.stop`): the keyboard closes.
pub fn text_input_stop() -> Result<(), String> {
    with_activity("text_input_stop", |env, app, activity| call_static(env, app, &java::TEXT_INPUT_STOP, &[JValue::Object(activity)])?.v())
}

/// The keyboard's reports since the last call (`TextInput.take`: seven strings each, read by
/// src/gui/text_input.rs `parse_reports`), taken; `None` when there are none.
pub fn text_input_take() -> Result<Option<Vec<String>>, String> {
    with_app("text_input_take", |env, app| {
        let out = call_static(env, app, &java::TEXT_INPUT_TAKE, &[])?.l()?;
        strings_of(env, out)
    })
}

/// Wait (up to 30 s) until the keyboard changes its copy (`TextInput.waitForChange`): true when it
/// did. The app's "keyboard" thread calls it in a loop and asks egui for a frame on true.
pub fn text_input_wait() -> Result<bool, String> {
    with_app("text_input_wait", |env, app| call_static(env, app, &java::TEXT_INPUT_WAIT, &[])?.z())
}
