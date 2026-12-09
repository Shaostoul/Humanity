# HumanityOS on Android

The phone app, rung A1 of [docs/design/platforms.md](../docs/design/platforms.md): the app's pages
(Chat, Settings and the rest) on a phone. The 3D world is a later rung (A5) with its own lighter
settings; on a phone the Play page says so in place of its Enter button.

The operator, 2026-11-14: "It would be nice to have the native app on my one plus nine pro instead
of the PWA version." and, on cost: "Let's aim for free."

## Install it on your phone

You install the APK file yourself ("sideloading"). Google Play is not used (the reasons and the
costs: [the distribution finding](../docs/reference/findings/2026-11-14-app-distribution-costs.md)).

1. **Get the APK.** On your phone, open the newest release on GitHub
   (`https://github.com/Shaostoul/Humanity/releases`) and tap `HumanityOS-android-arm64.apk`. Until
   a release carries one, a build from the **Build Android App** workflow is a zip in that run's
   Artifacts section (`humanity-android-arm64`), which needs a GitHub sign-in to download; unzip it
   on the phone and use the `.apk` inside.
2. **Allow your browser (or Files app) to install apps.** The first time, Android says "For your
   security, your phone currently isn't allowed to install unknown apps from this source." Tap
   **Settings**, turn on **Allow from this source**, and go back. (On a OnePlus phone the same
   switch is under Settings > Apps > Special app access > Install unknown apps, then the browser
   or Files app you used.) You can turn it off again after installing.
3. **Install.** Tap **Install**. Google Play Protect may say it does not recognise the developer
   and offer to scan the app; scanning is fine, and **Install anyway** (under "More details" on
   some versions) finishes it. It warns because the app is not from Google Play, not because
   anything was found.
4. **Open HumanityOS** from the app drawer. The first start writes the app's files into its own
   private folder and takes a little longer than the ones after it.

**Updating.** The app updates itself (2026-11-27). On Android 12 and later, with **Install by
itself** (the default since 2026-11-28, below), it needs nothing from you. With **Ask me first**, or
when Android wants you anyway, when a newer release carries the phone app, a
line at the bottom of every page says "A new version of HumanityOS is ready", with the version and
its size. Tap **Download**: the app downloads it with its progress on that line and checks it
against the checksum published beside it (a file that does not match is deleted, and the line says
so). Then tap **Install**: Android asks you to confirm the update. The first time, Android also asks
you to allow HumanityOS to install apps: tap **Settings**, turn on **Allow from this source**, and
come back (if Android closed the app meanwhile, open it again and the line offers Install). Android
then closes HumanityOS to replace it; open it again and the line says "Updated to v...". **Not
now** hides the line until the app starts again. It looks when the app starts and once an hour
while it is open; Settings, Updates, **Look for updates: Never by itself** stops that (Check now
still looks when you press it), on a phone as on a desktop.

**Install by itself** (2026-11-28, Android 12 and later; the default, the operator's decision: "I
feel like auto-update should be default on to protect users."). In Settings, Updates, **When a new
version is found** is **Install by itself** unless you choose **Ask me first** (then everything in the
paragraph above applies to every update). On Wi-Fi the app downloads a new version as soon as it
finds one; each update is the whole app again, about 160 MB. On mobile data it waits for Wi-Fi, and
the line offers the update with its size and Download, unless you turn on **Also download on mobile
data** (off by default; for an unlimited data plan); a download by itself that moves onto mobile
data stops and starts again from the beginning on Wi-Fi. It installs without Android asking when the
screen turns off with the app open, or a minute after you leave the app if Android keeps it running
(it often pauses the app sooner unless Stay connected is on, so locking the phone with the app open
is the sure way), never while you are typing or have words not yet sent or saved (a chat message, a
report, a new event, task or listing, an edit not saved); if you come back, or the screen comes back
on, while it is being handed to Android, it waits for the next time. Open the app again afterwards
and the line says "Updated to v...". **Not now** keeps that version from downloading or installing by itself until the
app starts again. With **Stay connected** on, a notice says staying connected stops while it updates;
it comes back by itself once the new version is in when Settings, Security, **Unlock on App Launch**
is **Remember on this device**, and otherwise when you open HumanityOS again. Before any install, asked or not, the app reads the
release's manifest, signed off GitHub with the project's keys: when it lists the APK, Android is
handed only the bytes it names, and a download that does not match is deleted and refused, never
offered. A release without such a record downloads only when you tap Download and installs only by
asking, and the line says why: then only Android's same-key check protects you. Once your phone has
seen a release with a signed record, one without it is treated as suspect, and the line warns you
before you install it.
Android keeps some questions for you by its own rule (Google's): every update on Android 11 and
older, allowing HumanityOS to install apps the first time (turn on **Allow from this source** once,
with Install), and whenever it decides to ask; the line then says so and Install asks as before. What
Android allows, with its own words:
[docs/reference/findings/2026-11-28-android-self-update.md](../docs/reference/findings/2026-11-28-android-self-update.md).
How it works and what protects you: [docs/design/platforms.md](../docs/design/platforms.md), rung A2,
"The app updates itself" and "Install by itself".

You can still install a newer APK by hand, the same way as the first; it replaces the old one and
keeps your files, as long as both were signed with the project's key. An APK whose name ends in `-test-signed.apk` was
built before that key existed: a later APK will not install over it, and uninstalling it deletes
the app's files, your identity included. Before uninstalling a test-signed copy, write down your
recovery phrase (Settings, Account: Reveal recovery phrase) so you can restore your identity afterwards.

**What a phone does not have yet**, each said on the screen where you meet it:

| What | Why | What works instead |
|---|---|---|
| The 3D world | Needs lighter graphics settings and a test on a phone's graphics chip first (rung A5) | The pages; the world in the desktop app |
| Launching programs (Apps page) | Android lets an app start only its own code (a platform holder's rule, Google's) | Open them on the phone yourself |
| Opening a conversation from a notice | A tap opens the app, not yet the conversation | Open the conversation yourself |
| Pasting a picture from the clipboard | The clipboard library has no Android code | Attach the picture as a file |

## Remembering your key

Settings, Account, **Unlock on App Launch** works on a phone (2026-11-20). **Remember on this
device** unlocks by itself when the app starts; **Quick PIN** asks for a short PIN instead of the
passphrase. Either way your passphrase still unlocks it. Choosing one way forgets what the other
remembered, and **Always ask for passphrase** forgets both. Should forgetting fail, Settings says
so, with **Try again**, and the app tries again each time it starts. Remembering again keeps the
old secret working until the new one is safely kept, so a remember that fails changes nothing.

How: Android's key store makes a key that cannot be copied off the phone and works only for
HumanityOS, and the secret the desktop's key store would keep (your key, or the PIN's device key) is
sealed with it into the app's private folder. On Android 9 and later, on a phone with a screen lock
(a PIN, pattern or password), Android also refuses to use that key while the phone is locked;
Settings says whether this phone's key carries that rule, since Android 8 has none and some phones
refuse it. The Quick PIN itself is checked by HumanityOS, not by Android
(each guess is slowed down on purpose). Settings says where this phone keeps that key: in a
separate security chip (StrongBox), in its secure hardware, or, on a phone without either, in
software, where Settings says your passphrase is the safer choice. Uninstalling the app forgets it,
and nothing of the app's folder goes into a backup or moves to a new phone: set a new phone up
from your recovery phrase. The detail: [docs/reference/cryptography.md](../docs/reference/cryptography.md),
"Remembering the key on a phone".

## Staying connected while closed

Android stops an app that is not on the screen, so by default a phone gets no messages or notices
while HumanityOS is in the background. Settings, Notifications, **Stay connected while HumanityOS
is closed** (off unless you turn it on) keeps it running: Android then shows a notification in the
bar for as long as it runs, and it uses some battery. Turning it on asks Android to allow notices
(Android 13 and later); if they are blocked, Settings says how to allow them.

- What a notice says is your choice in the same Settings page (**A notice shows**): who it is from
  by default, the message itself only if you choose **Who it is from and the message**.
- On a phone with a screen lock (a PIN, pattern or password), the locked screen shows nothing of a
  notice, unless you turn on **Show a line on the locked screen** (off unless you turn it on). A
  phone locked only by a swipe is not locked as far as Android is concerned, so its locked screen
  shows every notice whole whatever you choose. With the line on, a locked phone shows only "Something new
  arrived" if your phone's own setting hides sensitive content on the lock screen ("Hide sensitive
  content", or on newer Android "Show sensitive content when locked" turned off); if your phone
  shows sensitive content there, which is Android's default, the locked screen shows the whole
  notice. Android decides that, not HumanityOS.
- Swiping HumanityOS away in the recent-apps list closes it, notification and all, and the next
  open starts it fresh (since 2026-12-04, BUG-463: until then an open soon after a swipe could
  hang on the H logo and close).
- After the phone restarts, or after HumanityOS updates itself, staying connected comes back by
  itself (2026-12-04, BUG-462) when Settings, Security, **Unlock on App Launch** is **Remember on
  this device**: the app can open your identity without you, so it reconnects with no window
  open, and the notification shows again. Android tells an app about a restart only after you
  first unlock the phone (that is Android's rule, Google's: until then the app's folder cannot be
  read). With a passphrase or a Quick PIN, open HumanityOS once after a restart; until you do,
  messages wait on the server. Settings says this under the switch.
- If the phone still closes it after a while (some phones, OnePlus among them, are strict), set
  HumanityOS's battery use to **Unrestricted** (or "Don't optimise") in Android's Settings, Apps,
  HumanityOS, Battery.

Why a notification in the bar and not a push service: [docs/design/platforms.md](../docs/design/platforms.md),
rung A4.

## How the APK is built

Free, on GitHub's runners, by [.github/workflows/build-android.yml](../.github/workflows/build-android.yml),
which runs [build-apk.sh](build-apk.sh). Nothing is installed on anyone's PC.

1. **The library.** The app's library (the `humanity-engine` package, the same code as the desktop)
   is built for `aarch64-linux-android` as a shared object, `libhumanity_engine.so`, with
   `cargo ndk -t arm64-v8a -P 26 rustc --lib --release --crate-type cdylib`. cargo-ndk points cargo
   at the NDK's compilers and linker; `--crate-type cdylib` makes the shared object without making
   every desktop build link one too.
2. **The package.** Google's own SDK tools from the runner: `aapt2` makes the APK from
   [AndroidManifest.xml](AndroidManifest.xml) and the app's icon, `zip` adds the library,
   `zipalign` aligns it and `apksigner` signs it.
3. **NativeActivity.** The manifest names Android's own `NativeActivity`, which loads the library and
   calls its `android_main` ([src/android.rs](../src/android.rs)), so the app itself is Rust and
   needs no Gradle. winit's `android-native-activity` feature supplies the glue.

### The Java in the APK

Twelve small classes under [java/](java/us/united_humanity/humanityos/) (since 2026-11-20), compiled by
`build-apk.sh` with the runner's `javac` against the platform's `android.jar` and turned into
`classes.dex` by the SDK's `d8`; no Gradle, no libraries:

- `KeyStoreBridge`: Android's key store, for remembering your key.
- `ChatService`: the foreground service that keeps the app connected while closed.
- `Boot` (2026-12-04, BUG-462): the restart receiver. Declared disabled and not exported, turned on
  by the app exactly while Stay connected is on (`follow`), it hears BOOT_COMPLETED and
  MY_PACKAGE_REPLACED, loads the library itself and calls its one native method, `reconnect`
  (src/android.rs), which starts `ChatService` and the connection with no window
  (src/engine/connection_only.rs). Its comment quotes what Android allows a BOOT_COMPLETED receiver
  to start, read on 2026-12-04: Android 15 forbids six foreground service types there, and
  `specialUse` is not one of them.
- `Microphone` (2026-11-30): asks for the microphone at the moment a call or a voice room needs it,
  and tells "not now" from "Don't allow" for good.
- `Camera` (2026-12-08, the village pilot's C6 (b) and C11 (c)): the camera for scanning a code.
  Asks for CAMERA only when Scan is tapped (after the scanner said why), tells "not now" from
  "Don't allow" for good, and opens Android's settings. `start` opens the back camera with Camera2
  into an `ImageReader` (YUV_420_888, the largest preview size of 1280 pixels or less, continuous
  autofocus) on its own thread; `take` hands over the newest brightness plane only when the Rust side
  asked for one, behind a 12-byte header (width, height, the turn that stands it upright); `light`
  turns the flashlight on for a dark code; `stop` closes everything. Nothing is saved or sent. Why
  Camera2 and not CameraX or the NDK's camera, and why quircs reads the codes:
  [docs/reference/research/2026-12-08-qr-scanning/](../docs/reference/research/2026-12-08-qr-scanning/README.md).
- `NoGpu` (2026-11-30): Android's own dialog, with the app's words, when no graphics adapter can
  draw the app's pages.
- `Notices`: the phone's notices, and the request to allow them.
- `VisibleArea` (2026-11-22): how far Android's status bar, navigation bar, a camera cutout and the
  on-screen keyboard reach over the window (its insets), for the pages to stay clear of them.
- `UpdateInstall` (2026-11-27; a PackageInstaller session since 2026-11-28): the app updating
  itself. `stage` streams a downloaded, checked update from the app's `updates` folder into an
  install session, asking Android for no question for Install by itself (USER_ACTION_NOT_REQUIRED,
  Android 12 and later) and then taking only the bytes whose SHA-256 the signed release manifest
  names; `commit` hands the session to Android once the app checked again that the person is still
  away, `abandon` drops it, and `clear` at start drops sessions left from an earlier run that were
  never handed over (a committed one may be waiting for the person, so it stays; Android 10 and
  later, `SessionInfo.isCommitted`); the class is the broadcast receiver Android sends the session's answer to
  (not exported), kept for `take`. `metered` and `screenOn` answer whether the network is mobile data
  and whether the screen is on. The manifest asks for REQUEST_INSTALL_PACKAGES,
  UPDATE_PACKAGES_WITHOUT_USER_ACTION and ACCESS_NETWORK_STATE for it. Until 2026-11-28 it was a
  read-only content provider opened with ACTION_VIEW, which always asks.
- `PickFiles` (2026-11-23): Attach. A transparent activity started over the app that opens
  Android's own document picker (ACTION_OPEN_DOCUMENT, several at once), keeps what the person
  chose, and reads each chosen document's name, size and bytes through the ContentResolver. An
  activity of its own because only an activity receives a picker's answer (onActivityResult), and
  NativeActivity offers none to native code; a headless Fragment would too, but android.app.Fragment
  has been deprecated since Android 9.
- `Arrive` (2026-11-30): what brings the app forward from outside it. A tap on a message notice
  (its conversation rides on the notice's PendingIntent) and a `humanityos://` link (a server's
  join link, through the exported `OpenLink` alias) both come to this window-less activity, which
  keeps what came for the app's thread, starts the app and finishes in onCreate. An activity of
  its own because the app is launched singleTask and NativeActivity ignores a second intent
  (`onNewIntent`). A notice's extras are read only through its private door, never through the
  link alias (docs/design/notifications.md section 13). `ChatService` also answers whether
  Android's battery optimisation leaves the app alone and opens Android's battery list.
- `TextInput` (2026-12-04, BUG-461): the keyboard's text connection. NativeActivity hands the app
  key presses only, so swipe typing, picked suggestions, voice typing and emoji (committed text)
  typed nothing. An invisible 1x1 view laid over NativeActivity's gives the keyboard a real editor
  (`onCreateInputConnection`: Android's own `BaseInputConnection` over a copy of the box) and
  reports each change; [src/gui/text_input.rs](../src/gui/text_input.rs) turns each step into egui
  events and keeps the copy in step with the box. Secret boxes get a password keyboard with no
  suggestions and no learning. Nothing typed is written to the log; `adb logcat -s HumanityOS`
  shows "text input:" lines when the keyboard opens and closes.

Why Java and not a chain of JNI calls from Rust: `javac` checks every Android class, method and
argument when the APK is built, where a JNI call names its method in a string that fails only on a
phone. The other direction, that each call Rust makes matches what the Java declares, is checked
on every PC by a test (`crates/humanity-core/src/platform/android_java.rs`), and the manifest's
permissions and service by `tests/android_manifest_lint.rs`.

Why these tools and not cargo-apk or xbuild, with their licences quoted:
[docs/reference/research/2026-11-14-android-build-tools/](../docs/reference/research/2026-11-14-android-build-tools/README.md).

**Signing.** The workflow signs with the project's key when the repository secrets
`ANDROID_SIGNING_KEY_B64` and `ANDROID_SIGNING_CERT_B64` are set; the operator makes them once with
`just android-signing-key` ([scripts/android-signing-key.sh](../scripts/android-signing-key.sh)),
which also keeps a passphrase-encrypted backup outside the repository. Without them the APK is
test-signed and named so, and a release does not publish it.

## What the code does differently on a phone

- **Entry and folders** ([src/android.rs](../src/android.rs)): HOME and TMPDIR point at the app's
  private folder before anything runs, so the storage root, the logs and the encrypted identity all
  live inside it; storage is always the per-user ("Installed") mode, and the first start writes the
  data files compiled into the app there. stdout and stderr go to logcat under the tag `HumanityOS`.
- **Leaving and coming back** ([src/engine/app_lifecycle.rs](../src/engine/app_lifecycle.rs)): the
  drawing surface is dropped when the app leaves the screen and made again when it returns; while
  away the app saves, draws nothing and reads its sockets a few times a second.
- **What the phone lacks** ([crates/humanity-core/src/platform/device.rs](../crates/humanity-core/src/platform/device.rs)):
  one list of capabilities and the words for each missing one (`device.*` in `data/i18n/en.json`).
  The tray icon, the clipboard picture library and the key store's crate are left out of the
  phone build in `Cargo.toml` (the key is remembered through Android's own key store instead,
  above); the chat socket uses rustls there instead of OpenSSL.
- **The part of the window you can see** ([src/gui/visible_area.rs](../src/gui/visible_area.rs),
  2026-11-22): the pages are laid out only where nothing of Android's covers them: below the status
  bar, above the navigation bar's buttons, and above the on-screen keyboard while it is up. A text
  box that gains focus, or that the keyboard comes up over, is scrolled into view with a line under
  it showing (the recovery phrase box shows the line being typed), and the recovery phrase's words
  are numbered under its box as you type them, a misspelled word named by its number. Android says
  what covers the window two ways and the app takes the smaller area: the window's insets, which
  `VisibleArea.java` listens for, and NativeActivity's content rectangle. The insets are needed
  because a window laid out edge to edge (Android 15 does that for every app targeting it) keeps a
  content rectangle the size of the whole window. The run log says what covers the window each time
  it changes (`[VisibleArea] covered px ...`).
- **Attach** ([src/gui/pages/chat/attach_android.rs](../src/gui/pages/chat/attach_android.rs),
  2026-11-23): Attach opens Android's own document picker, opening on your pictures, where you
  choose from Photos, Downloads, Drive or anything else the phone offers, several at once (the
  app's own file browser cannot see the phone's pictures: Android keeps every app to its own
  folder). Each chosen file is copied into the app's folder, streamed, and goes through the same
  attach step as on a desktop; a file over the conversation's size limit is not copied, and the chat
  says so. The copies are deleted at the next Attach once nothing is still sending.
- **Windows fit the screen** ([src/gui/widgets/window_fit.rs](../src/gui/widgets/window_fit.rs),
  2026-11-23): every window (a dialog, a confirmation, the passphrase, the recovery phrase) is no
  wider or taller than the part of the screen you can see; a long one scrolls inside itself, and a
  centred one stays centred.
- **Passphrases and PINs** ([src/gui/widgets/secret_field.rs](../src/gui/widgets/secret_field.rs),
  2026-11-22): every box you type a secret into has an eye beside it that shows what you typed, to
  check it; it hides again when the window closes or you switch to another app.
- **Scanning a code** ([src/gui/scan/](../src/gui/scan/mod.rs), 2026-12-08): Scan beside My code
  (People) and "Scan the code from my other device" (the first run's identity step) open the
  scanner, which says why it needs the camera before Android asks, and when refused offers Ask
  again, then the device notice with "Open Android's settings" (`device.scan_codes`), and always a
  box for the code's link pasted. The camera's frames are read on a thread of their own by quircs
  (no AI model); someone's My code goes to the link router as an opened link does, a device-link
  code becomes this phone's account through the path the typed 24 words take. The camera stops
  when the scanner closes (Close, Back, a code read) and when the app leaves the screen. A desktop
  has no camera reader and says so.
- **Touch**: on a phone every control is at least the theme's `touch_target` high (44 points by
  default, Settings > Widgets), and egui lays the pages out at the phone's own scale (the
  operator's phone is about 412 points wide).
- **A pages-only start** ([src/engine/renderer_slot.rs](../src/engine/renderer_slot.rs)): the phone
  makes only the GPU device and the window's surface; the 3D world's renderer (its pipelines, the
  cloud-noise bake, the ground textures, the star sky) is never built, since nothing on a phone
  enters the world.
- **Drawing only on change** ([src/engine/redraw.rs](../src/engine/redraw.rs)): a frame for a touch, a
  key, an animation or a page's timer, or a network message the pages show; otherwise the app sleeps.
  The run log says every ten seconds how many frames it drew (`[Redraw] reactive: ...`).

**The phone preview on a desktop.** `HUMANITY_PHONE_PREVIEW=1` at start shows the pages as a phone
shows them (the notices, the touch sizes, no world) on a desktop, for checking a layout without a
phone, and starts the way a phone starts: pages-only, drawing only on change. Make the window narrow
to see the phone's width. `HUMANITY_REDRAW_ALWAYS=1` beside it draws every frame again, for a
comparison; `HUMANITY_PAGES_FIRST=1` alone starts a desktop pages-only with the world still
enterable (built at the first Enter). `just verify-phone-start` boots all of these and judges them.

## What only a phone can prove

The workflow proves the library compiles and links for Android, that the Java compiles against
Android's own classes, and that the APK is well formed and signed. Whether it starts, draws, takes
touch and the on-screen keyboard, whether the pages stay clear of the bars and the keyboard, survives leaving and coming back, how long the first start takes,
whether remembering the key and staying connected work (and come back by themselves after a
restart or an update, and whether an open soon after a swipe starts fresh), whether Attach's document picker opens on
your pictures and what you choose in it sends, whether the update line's Install opens Android's
installer and the update keeps your files, only the phone shows. Reading its log needs a PC
with `adb` (`adb logcat -s HumanityOS`); without one, the app's own logs are inside its private
folder.

**The scanner on a phone (2026-12-08), what the operator's phone session checks:**
1. Chat, People, Scan: the card says why the camera is needed; Android's question comes only after
   Allow the camera, never at install or start.
2. "Don't allow" once: the words and Ask again; Ask again shows Android's question again. Refused
   for good: the notice with Open Android's settings, which opens HumanityOS's page there; allowing
   Camera there and coming back starts the camera by itself.
3. The preview stands upright with the phone held upright and turned sideways, and focuses on a
   code a hand's length away.
4. Another phone's My code on its screen, and one printed on paper, open that person's card (on a
   server not saved here, the join question first); a poster's or a product's code keeps the camera
   reading and says it is not a HumanityOS link.
5. In a dim room: Turn the light on lights the flashlight and the code reads; Close turns it off.
6. On a new phone (or after clearing the app's data): the first run's "Scan the code from my other
   device" reads Settings, Account, Link a Device's code from the desktop or the other phone and
   this phone becomes that account (a passphrase asked for next); someone's My code there says what
   it is.
7. The camera's light on the phone (Android's green dot) goes off when the scanner closes, when the
   app leaves the screen, and on Back; coming back to an open scanner starts the camera again.
8. How quickly a code reads on a cheap phone, and the log: `adb logcat -s HumanityOS` shows
   "scan:" lines (the camera starting, "a code opens through the link router"), never what a code
   says.
