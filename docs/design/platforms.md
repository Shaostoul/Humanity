# Platforms: HumanityOS on every device

> **Status:** plan (2026-11-14). Built today: the desktop app for Windows, Linux and macOS (CI makes
> all four builds on every release, `.github/workflows/build-desktop.yml`) and the web app (PWA,
> `web/shared/manifest.json` and `web/sw.js`). Not built: iOS, any store listing,
> any operating-system trust label.
>
> **Checked against the code 2026-12-11:** the status line said Android was not built; the Android
> app is built (rungs A1 and A4, A2 in part, and the updater's rungs below, each marked BUILT with
> its date), and `.github/workflows/build-android.yml` builds the APK, green on 2026-12-11. The three
> old `data/updates/` paths are `data/updater/` (`check_every.json`, `mirrors.json`,
> `large_download.json`; read by `src/updater.rs`). The "What our stack already supports" table
> keeps the versions pinned on 2026-11-14 (egui is 0.38 and wgpu 30 since 2026-12-07). The facts, fees and quotations behind every line below are in
> the dated finding
> [`2026-11-14-app-distribution-costs.md`](../reference/findings/2026-11-14-app-distribution-costs.md);
> where this document and the finding disagree, the finding's sources win.

## Origin

The operator, 2026-11-14, verbatim:

> "How much work do we have to actually put in to make our software run on all devices? we got PCs.
> What about mobile OSes? Are there any costs involved? I think there was signing we still need to do
> for the app to get it labeled safe to install on Windows?"

> "It would be nice to have the native app on my one plus nine pro instead of the PWA version."

> "I guess we need to separate things between what we can do with the cheap hardware today and what
> would need millions in funding to actually work."

> "Let's aim for free."

> "I guess direct downloads are always a thing for all devices?"

> "Do I absolutely need a Mac to build for iPhone and iPad? Does Github not cover it?"

## The decision: aim for free

"Let's aim for free." So the plan is the free route on every platform, and anything that costs money
is listed beside it as a fact, never as the plan:

| Platform | The free route (the plan) | What it costs if money ever arrives (fact, not plan) |
|---|---|---|
| Windows | Free open-source code signing (SignPath Foundation, once the licence qualifies) for direct downloads; the Microsoft Store's free MSIX route for a download with no warning at all | Artifact Signing from 9.99 USD a month; certificates from 69 EUR (Certum's open-source set) to 129 USD a year plus key storage (SSL.com) |
| macOS | Direct download, unnotarized, with plain steps for System Settings > Privacy & Security | Apple Developer Program, 99 USD a year, for notarization |
| Linux | Direct download (exists today); Flathub, with its AI policy in mind | none found |
| Android | Direct APK download (sideloading) and F-Droid; a free Limited Distribution registration before 2027 | Google Play 25 USD once; full Android developer verification 25 USD |
| iPhone, iPad | Build and test in the Simulator on GitHub's free macOS runners; nothing reaches other people's devices | Apple Developer Program, 99 USD a year, for any install on another person's device |
| Web (PWA) | Live today, every device with a browser | none |
| Builds | GitHub's standard hosted runners (Windows, Linux, macOS), free for public repositories | none |

Two signings are easy to confuse. This document is about each operating system's own trust label
(Windows' Authenticode and SmartScreen, Apple's notarization, Android's developer verification). The
project's own release signature, the one the desktop updater checks, is a separate subject
([`signing-tiers.md`](signing-tiers.md)) and is not part of this plan.

## The Windows "safe to install" label, in plain words

Windows decides with two things: is the file signed by a known publisher, and has this exact file
been downloaded by many people without trouble ("reputation"). Today HumanityOS is not signed, so:

- **SmartScreen** shows "Windows protected your PC" and the person has to choose "Run anyway". Every
  new release starts again from zero reputation.
- **Smart App Control** (Windows 11, on some computers) blocks an unsigned app it cannot vouch for,
  and Microsoft says there is "currently no way to bypass" it for one app: the person would have to
  turn the whole feature off. This is the strongest reason to sign.
- **Signing does not make the warning disappear on day one.** A signed file still shows an
  "unrecognized" warning, with the publisher's name, until reputation builds ("several weeks and
  hundreds of clean installs"). What signing changes: the publisher is named, Smart App Control lets
  it run, and reputation carries over from one release to the next instead of resetting.
- **Paying more does not help.** Microsoft: EV certificates "no longer bypass SmartScreen".
- **The only route with no warning at all is the Microsoft Store**, which signs the package itself.
  Registration is free for individuals (an ID check and a selfie) and an MSIX package is signed and
  hosted by Microsoft for free. The account publishes under the account holder's own name.
- **The free certificate for open-source projects** (SignPath Foundation) requires "an OSI-approved
  Open Source license". Since 2026-11-14 HumanityOS's code is AGPL-3.0-or-later, which the OSI approved
  in 2008, so it meets that rule (plan B of
  [`2026-10-25-licence-options.md`](../reference/findings/2026-10-25-licence-options.md), adopted in
  [`2026-11-14-licence-change.md`](../reference/findings/2026-11-14-licence-change.md)); SignPath's
  other conditions still apply. The publisher name Windows shows would then be "SignPath Foundation".

## Direct downloads, platform by platform

"I guess direct downloads are always a thing for all devices?" Almost: on every platform except
iPhone and iPad.

| Platform | Where a downloaded app installs | What the person sees | How they allow it |
|---|---|---|---|
| Windows | Anywhere; the app runs from its folder | "Windows protected your PC" (SmartScreen); blocked outright where Smart App Control is on | "Run anyway"; Smart App Control has no per-app exception |
| macOS | Anywhere (normally Applications) | Gatekeeper refuses an app that is not notarized | Since macOS Sequoia, no Control-click override: System Settings > Privacy & Security (Apple's words: "to review security information for software before allowing it to run") |
| Linux | Anywhere | Nothing from a platform holder (no gatekeeper sits between a download and running it) | Mark the file executable |
| Android | Installed by the system package installer | Android blocks it until the person allows the browser or file manager it came from | "Install unknown apps" for that source (Android 8.0 and later). From 2027, an app from an unregistered developer also needs Google's one-time "advanced flow", with a 24-hour wait, or ADB |
| iPhone, iPad | No route outside Apple's program | Not possible | Only the developer's own devices, through Xcode on a Mac, for 7 days at a time; in the EU only, notarized apps from alternative marketplaces or an authorized developer's website (both paid, both EU-only) |
| Web (PWA) | The browser's own "Install" or "Add to Home screen" | Nothing extra | Nothing extra |

## "Do I absolutely need a Mac to build for iPhone and iPad? Does Github not cover it?"

GitHub covers the building. Apple keeps the installing.

- **Building and testing: no Mac needed.** GitHub's standard macOS runners (Apple M1, 3 cores, 7 GB,
  with an `xcode-27` label) are free for public repositories, and HumanityOS already builds its macOS
  desktop app on them. An iOS build and the iOS Simulator run there too, so CI can prove the app
  compiles and starts on iOS without anyone owning a Mac.
- **Putting it on a real iPhone or iPad: needs Apple.** A device install needs a signing certificate
  and a provisioning profile from Apple. Free: Xcode on a Mac, signed in to a free Apple Account,
  installs on up to 3 of your own devices, and the install expires after 7 days. Paid (99 USD a year):
  TestFlight, the App Store, and the EU's alternative routes. Whether the free 7-day profile can be
  made on a GitHub runner instead of a Mac is untested; Apple's page ties it to signing in to Xcode.
- The operator's phone is Android, so iOS is not on his path either way.

## What our stack already supports

From the crates' own documentation in the local cargo registry (versions as pinned in `Cargo.toml`
on 2026-11-14):

| Piece | What we use | Android | iOS | Notes |
|---|---|---|---|---|
| Windowing | winit 0.30 | yes, through `android-activity`; the app must be a `cdylib` with an `android_main` entry | yes | Built 2026-11-14: the engine's lib is the `cdylib` on Android with `android_main` in `src/android.rs`, and `suspended` / a later `resumed` drop and rebuild the surface (`src/engine/app_lifecycle.rs`) |
| GPU | wgpu 24 | Vulkan (wgpu's README: "First Class Support") | Metal ("First Class Support") | The renderer already picks Vulkan or Metal off Windows (`src/renderer/mod.rs`) |
| GUI | egui 0.31 through egui-winit and egui-wgpu (no eframe) | eframe lists Android; egui-winit is the same layer | through winit | Touch input needs testing on a phone. The on-screen keyboard and the system bars: BUILT 2026-11-22, the pages laid out only in the part of the window nothing covers (`src/gui/visible_area.rs`; Android's insets through `android/java/.../VisibleArea.java`, since winit 0.30 drops NativeActivity's content-rect event). Typing: BUILT 2026-12-04, a real text connection for swipe typing, suggestions and emoji (`src/gui/text_input.rs`, `android/java/.../TextInput.java`, BUG-461) |
| Audio | kira 0.12 on cpal 0.18 | AAudio, Android 8.0 (API 26) and later | CoreAudio | Microphone needs a permission prompt on both |
| Camera (scanning codes) | none in Rust: Android's Camera2 through one Java class, quircs to read the QR | **BUILT 2026-12-08** (`android/java/.../Camera.java`, `src/gui/scan/`), asked for when Scan is tapped | not built (AVFoundation, a later rung) | The desktop has no camera reader and says so; why Camera2 and quircs: `docs/reference/research/2026-12-08-qr-scanning/` |
| Key storage | keyring 3 | **no backend** (Linux, BSD, macOS, iOS, Windows only) | Keychain | **Android: BUILT 2026-11-20** through Android's own key store (rung A1 below): keyring stays out of the phone build (its in-memory mock would forget the key) |
| Clipboard | arboard 3 | **no** (its platform code excludes Android) | **no** | Needs the platform's clipboard through JNI or UIKit. The phone build leaves arboard out; words still copy and paste inside egui |
| Tray icon | tray-icon 0.26 | **no** (Windows, macOS, Linux, FreeBSD) | **no** | Left out of the Android build (2026-11-14); the tray makes no icon there |
| TLS for the chat socket | tungstenite on rustls (aws-lc-rs, the compiled-in Mozilla roots) | yes, the same | yes, the same | **Done on every platform (2026-12-06)**: one TLS for every Rust connection, offering the hybrid post-quantum key exchange first (`docs/reference/cryptography.md`, the Transport row). Android left `native-tls` on 2026-11-14 (OpenSSL would have had to be cross-compiled), the desktop on 2026-12-06 (Windows 10's SChannel has no TLS 1.3, nor has macOS's Secure Transport) |
| Database | rusqlite, bundled SQLite | yes | yes | Bundled C source compiles with the NDK and Xcode |
| Starting other programs | `std::process::Command` in 23 files (Tools page, Games library, launchers) | restricted | not allowed | The Apps page says why on a phone (2026-11-14); the other screens that start a program still need their notice |
| Files | `data/` and `assets/` as loose folders beside the exe (`crates/humanity-core/src/storage.rs`), about 0.94 GB together | files inside an APK are not a normal folder | the app bundle is readable | Built 2026-11-14: the APK carries the pages' files (about 135 MiB, the release's 772 MiB less the 3D world's) and the first start of each version copies them into the app's folder. The 3D world's files are a later download (rung A5) |

## The phone's GPU against the game renderer

The operator's phone (OnePlus's spec page): Snapdragon 888, Adreno 660, 12 GB LPDDR5, shipped with
Android 11.

- **Device limits.** The renderer asks for wgpu's `Limits::default()` (`src/renderer/mod.rs`), which
  wgpu documents as "a reasonable set of limits if they are targeting only desktop and modern mobile
  devices". Buffer size follows the adapter, and the star catalogue already trims itself to the
  device's limit. So the device should be creatable on a recent phone; only running it proves it.
  The pages need far less: since 2026-11-30 they open on wgpu's light limits, or through OpenGL ES,
  on a chip short of these (rung A1's "Weak phones' graphics" below).
- **Optional features are already optional.** Indirect drawing, timestamp queries and BC block
  compression are requested only when the adapter offers them, so a phone without them does not
  fail to start.
- **Textures.** BC (the desktop block compression) is a desktop format; phone GPUs use ASTC and ETC2.
  Without BC the garment textures fall back to uncompressed, which costs video memory a phone shares
  with everything else. A mobile tier needs an ASTC path.
- **Heat and battery.** A phone holds its top speed for minutes, not hours. The 3D world on a phone
  needs its own lighter settings (resolution scale, shadow distance, vegetation density, cloud
  quality), stated in words per the graphics-settings rule ([`graphics-settings.md`](graphics-settings.md)).
  The app pages already redraw only when something changes, and a phone starts without the world's
  renderer at all (both 2026-11-20, rung A1 below).
- **Say it plainly.** Per the hardware-notice rule, a phone that cannot run the 3D world (or a
  setting) says so on the screen where the person meets it: what it needs, what this phone has, and
  what works instead (the app pages always work).

## The work in rungs

Each rung is a real step of the finished thing, not a throwaway. App pages first everywhere; the 3D
world follows with its own lighter settings.

### Windows

1. **W1, the Microsoft Store (free, no warning).** An MSIX package of the same build, submitted under
   a free individual account. A Store install updates through the Store, so the Store build turns
   off the desktop updater and says so in Settings. Before listing: the California age-signal law
   (below) and the Store's policies for the wallet and the relay, which the finding did not read.
2. **W2, free signing for direct downloads.** The licence condition is met since 2026-11-14 (the code
   is AGPL-3.0-or-later, OSI-approved; plan B, chosen that day): apply to SignPath Foundation, add the signing step to the release workflow
   (it signs builds made in CI from the repository), publish the "Code signing policy" page it
   requires (team roles, the privacy line), turn on multi-factor sign-in for every member, and
   approve each release by hand. First ask SignPath whether the DXC DLLs the Windows build loads
   when present count against its "No proprietary code" rule, and whether the CC0 data and the CC BY-SA
   docs in the download count as "components" under its "OSI-approved ... for all components" rule
   ([`2026-11-14-licence-change.md`](../reference/findings/2026-11-14-licence-change.md)).
3. **W3, the download page says what each state means.** Built 2026-12-22 (`web/pages/download.html`, the
   Windows steps): "Run anyway", why the warning appears, and that Smart App Control blocks the program with
   no way past. What changes once signing lands is written then.

### macOS

1. **M1, a proper app bundle.** CI ships a bare executable today; a `.app` bundle with an icon and an
   Info.plist is what macOS users expect. Free.
2. **M2, the Privacy & Security steps on the download page**, in plain words, with the reason (an
   Apple rule, the notarization fee). Built 2026-12-22; until then the page still said to right-click and
   choose Open, which macOS has not allowed since Sequoia (macOS 15).
3. **Needs money: notarization** (99 USD a year).

### Linux

1. **L1, the direct download.** Exists (`HumanityOS-linux-x64`, built on Ubuntu 22.04). Free.
   The headless SERVER is built for both 64-bit Linux machines since 2026-11-28:
   `HumanityOS-relay-linux-x64` and `HumanityOS-relay-linux-arm64` (an Arm VPS, a Raspberry Pi 3, 4,
   5 or Zero 2 W on Raspberry Pi OS (64-bit)), one job on GitHub's free `ubuntu-22.04` and
   `ubuntu-22.04-arm` runners that also runs the relay's test battery on each processor
   ([research/2026-11-28-arm64-server-build](../reference/research/2026-11-28-arm64-server-build/README.md);
   requirements and the Pi in [`../admin/SELF-HOSTING.md`](../admin/SELF-HOSTING.md)). A 32-bit
   system has no build, and the fetchers say so.
2. **L2, Flathub.** Possible but uncertain: everything built from source with no network (Rust
   crates vendored into the manifest), a development history it judges meaningful, and its Generative
   AI policy. HumanityOS is largely written with AI, so the submission must disclose that honestly,
   the manifest must be written by a person, and the pull request must be opened by a person ("AI
   tools or agents must not open or automate Flathub submission pull requests"). Reviewers decide.
3. Distribution packages, Snap and AppImage were not researched; each needs its own dated read first.
4. **L3, the desktop app for arm64 Linux (a Raspberry Pi's desktop). Not built.** The runner exists
   (the server is built on it), and the build itself is one more row in the desktop matrix
   (`libasound2-dev` and `libudev-dev` are packaged for arm64). What makes it more than a row: the
   desktop updater picks `linux-x64` on every Linux (`src/updater.rs`, `find_platform_asset`) and
   would need an arm64 branch; the release mirror counts a fixed set of platform files
   (`scripts/vps/humanity-mirror-release`) and the download page offers one Linux build; and on a Pi
   the 3D world must say plainly that this computer cannot run it and open on the app pages, as the
   phone does (the hardware-notice rule). Until then a Pi runs the server and the website in its own
   browser.
5. **HumanityOS as the whole screen of a Linux computer** (a "HumanityOS" choice on the sign-in
   screen, then an installer image, then HumanityOS as the compositor; never a distribution of its
   own): [humanityos-linux.md](humanityos-linux.md), planned 2026-12-16.

### Android (the operator's phone first)

1. **A1, the app pages on a phone. BUILT 2026-11-14, waiting on its first CI run and the phone.**
   (2026-12-11: the CI build runs and is green; the phone test is not recorded here.)
   What exists ([android/README.md](../../android/README.md) has the detail and the install steps):
   - **The build** ([.github/workflows/build-android.yml](../../.github/workflows/build-android.yml),
     [android/build-apk.sh](../../android/build-apk.sh)): the engine's own library compiled for
     `aarch64-linux-android` as a `cdylib` (`cargo ndk ... rustc --lib --crate-type cdylib`, so
     desktop builds never link one), packaged by Google's SDK tools on GitHub's free runner with a
     hand-written NativeActivity manifest: no Java code, no Gradle. The tool comparison (cargo-ndk,
     cargo-apk, xbuild, licences quoted):
     [research/2026-11-14-android-build-tools](../reference/research/2026-11-14-android-build-tools/README.md).
   - **The entry** ([src/android.rs](../../src/android.rs)): `android_main` points HOME and TMPDIR at
     the app's private folder before anything runs (so the storage root, the logs and the encrypted
     identity live there; storage is always the per-user mode on a phone), writes the data compiled
     into the app, copies the page files the APK carries (about 135 MiB: the release's files less
     the 3D world's models, textures, planets and sky, `release-files.js --phone-list`) once per
     version, and pipes stdout and stderr to logcat.
   - **Leaving and coming back** ([src/engine/app_lifecycle.rs](../../src/engine/app_lifecycle.rs)):
     `suspended` saves and drops the wgpu surface (now an `Option` in `renderer/surface.rs`), a later
     `resumed` makes a new one on the same window; while away the app runs its hidden tick
     (`engine/event_loop.rs`).
   - **What a phone lacks, said on screen**
     ([crates/humanity-core/src/platform/device.rs](../../crates/humanity-core/src/platform/device.rs),
     words under `device.*`): the 3D world (Play's Enter button becomes the notice; every way in lands
     on Play), launching programs (the Apps page). tray-icon, arboard and keyring are left out of the
     phone build in `Cargo.toml`; the tray makes no icon there and a clipboard picture paste returns
     nothing.
   - **Remembering the key (2026-11-20; operator: "We should add that.")**: Settings, Unlock on App
     Launch works on a phone through Android's key store. It holds keys, not secrets, so each of the
     desktop's two modes keeps the same 32 bytes (the seed for Remember on this device, the device key
     for Quick PIN) SEALED with AES-256-GCM by a key made inside the key store that cannot be copied
     out (StrongBox first, else the phone's secure hardware, else software, and Settings says which:
     a phone without secure hardware is told its passphrase is the safer choice). The sealed 68 bytes
     live in the app's folder (`crates/humanity-core/src/platform/key_wrap.rs`, host-tested); the key
     store's work is Java (`android/java/.../KeyStoreBridge.java`, checked by `javac`), called through
     JNI (`platform/android_jni.rs`, the `jni` crate already in the tree). The row in
     [cryptography.md](../reference/cryptography.md). Not proven on a phone yet. **Fixed after the
     review (2026-11-20):** every switch between the modes goes through one function that forgets
     the other mode's secret (BUG-335: Remember, then Quick PIN, left the seed remembered, on a
     desktop too); the key is usable only while the phone is unlocked (Android 9+, on a phone with a screen
     lock; Settings says whether this phone's key carries the rule) and the Quick
     PIN's words say the PIN is checked by HumanityOS, not by Android; data extraction rules keep
     the app's folder out of device-to-device transfers as well as backups, and a remembered file
     this phone's key store has no key for reads as not remembered (Settings offers Remember again);
     the plaintext copies are wiped on both sides of JNI; a Java stack trace goes to the log, never
     the screen.
   - **The Java in the APK (2026-11-20)**: three small classes under `android/java/` (the key store,
     the stay-connected service, the notices), compiled by `build-apk.sh` with the runner's `javac`
     and the SDK's `d8` into `classes.dex`; still no Gradle and no libraries. Every call Rust makes
     into them is checked against their source by `platform::android_java`'s test, and the manifest
     by `tests/android_manifest_lint.rs`.
   - **TLS**: the chat socket uses rustls with the compiled-in Mozilla roots, on Android since
     2026-11-14 and on the desktop too since 2026-12-06; rustls's one provider is aws-lc-rs in every
     build (the hybrid post-quantum key exchange first), which the APK already carried through
     str0m's DTLS certificate (`docs/reference/research/2026-12-06-pq-tls/`).
   - **Touch**: egui lays the pages out at the phone's own scale (about 412 points wide on the
     operator's phone), and on a phone every control is at least the theme's new `touch_target` high
     (44 points, Settings > Widgets). `HUMANITY_PHONE_PREVIEW=1` shows a desktop the phone's view.
   - **A pages-only start** (2026-11-20, [src/engine/renderer_slot.rs](../../src/engine/renderer_slot.rs),
     [src/renderer/pages_gpu.rs](../../src/renderer/pages_gpu.rs)): a phone makes only the device and
     the window's surface, all egui needs; the 3D world's renderer (every shader module and pipeline,
     the cloud-noise and ground-texture bakes), the star sky and the planet surfaces are built the first
     time the world is entered, which on a phone is never. Measured that day (`just verify-phone-start`,
     release build, the PC busy with other builds): the first frame came 18,588 ms after the window
     opened on the desktop start of then (adapter 1.3 s, device 4.2 s, shaders and pipelines 9.5 s) and
     947 ms on a pages-only one, and wgpu held 6 render pipelines and no compute pipeline on the pages
     against 53 and 12 with the world built. A stray reach for the world in a pages-only run is logged by
     its source line (`[PagesOnly] world touched from ...`) and fails the rig.
   - **The desktop starts pages-first too** (2026-11-20, [src/engine/world_prep.rs](../../src/engine/world_prep.rs),
     [src/renderer/world_build.rs](../../src/renderer/world_build.rs)). The operator, verbatim: "Can we
     skip building the 3D world's graphics immediately? Could we draw it out over several seconds to get
     people in chat faster?", and the same day, on the default: "I figure the all at start could be an
     option, but I'd like to default to having to press play from now on. That way we can test non-game
     stuff faster." So a desktop draws its pages first, as a phone does, and prepares the world as
     Settings > Graphics > Prepare the 3D world says: **only when I press Play** (the default), **in the
     background after start**, or **at start, before the pages** (the old order). The world's renderer is
     built OFF THE FRAME: `Renderer::build_world_detached` needs the device and the surface's format and
     size, never the surface, so a worker thread builds it while the pages keep drawing, and the frame
     installs it (`adopt_surface` moves the surface over and follows a resize made meanwhile). The
     frame's share (looking whether it is done, installing it) has a 2 ms budget, timed every frame and
     judged by the rig. Beside the pages the build is POLITE (his standing rule: gradual, never a burst):
     every thread it starts runs one step below normal priority, the pipeline compiles' included, and the
     320 MiB of cloud volumes go to the graphics card a 64 MiB slab at a time with a pause between. Play
     before it is ready keeps the page and shows a card (the step under way in words, "Step 4 of 10: the
     drawing programs for every kind of surface", a bar, "Stay on the pages"), and the world opens by
     itself when ready; the window never freezes on it. The dev autopilot's entry answers once the world
     has loaded, so every rig waits for the world itself. Measured on this PC
     (`just verify-phone-start`, release build, other agents compiling, 2026-11-20): window to first
     page frame 914 ms on the default start against 8,814 ms in the old order (773 ms with the
     background choice, 782 ms in the phone preview); Play to the world ready 8,765 ms and to the world
     loaded 10,403 ms on the default start; with the background choice the world was ready 10,503 ms
     after the window opened, and Play then loaded it in 1,147 ms (10,214 ms when pressed during the
     preparation). The frame's share of the preparation: worst 0.04 ms against its 2 ms budget. The page
     frames (a hidden rig window, about 30 a second): with nothing being built the worst gap was 80 ms;
     beside the background build 262 ms; under Play's progress card 529 ms. Each long gap is logged with
     its parts and, since 2026-11-21, each frame's longest stretches (`[WorldPrep] a page frame N ms
     after the last ...; the frame before's longest: ...`, laps kept by `humanity_core::frame_costs`
     for page frames too), and the judge classifies it: idle (a phone that drew nothing because
     nothing asked) or slow, with the stretch named. **The causes, pinned 2026-11-21** (BUG-338): the
     3,051 ms gap before Play on v0.1567.0 was the boot frame's file work after its present (the
     instruments' first read, the settings' save with its flush to disk) on a busy disk, now off the
     frame (the instruments read on their own thread, the frame's saves on a writer thread,
     `config.rs` `save_order`); the gaps under Play's card (worst 606 ms, 10% of its frames) were the
     frame's thread losing its core to the build's forty-odd threads on every core, now kept off the
     first core (`world_build::build_thread`, no priority lowered). After: before Play no long gap
     (worst 34 ms); beside the background build 0 to 2 long gaps in about 360 frames; under the card
     1 to 5% of frames. The one card frame of every build that still froze for 440 to 940 ms was the
     star sky's thread making the Milky Way glow's GPU memory beside the renderer's own build: those
     creations crawled, and wgpu makes all GPU memory, every upload's staging included, under one
     lock, so the frame's own small uploads waited behind them. Now the star sky makes its memory only
     once the renderer's pipelines are compiled (`world_build::compiles_running`, closed before
     either thread starts): the worst card frame 127 ms, the world ready after Play 9.0 s (BUG-338).
     `just verify-phone-start` fails a page frame before Play whose longest stretch passes 100 ms,
     long gaps past 5% of the frames while the world is built, and any one of them past 300 ms. Begun on the first frame itself, the
     background build had held that frame
     970 ms, so it begins a second later; and the world's frame stages wait for the world to be entered
     (they had cost the first page frame after the install 189 ms). A build someone waits for (Play)
     runs at normal priority: with its threads below normal it took 121 s instead of 9 s while other
     compiles kept the processors busy.
   - **Drawing only on change** (2026-11-20, [src/engine/redraw.rs](../../src/engine/redraw.rs)): on
     a phone a frame is drawn for input, for egui's own requests (animations, spinners, a page's
     timer, from any thread), when the network brings something the pages show (the sockets read
     four times a second without drawing, as the hidden window does), and for a dev request;
     otherwise the event loop sleeps. An idle ten seconds drew 300 frames before (the background frame cap)
     and 0 after in the phone preview (45 wakes for the network tick, none drawn). Pages that move by themselves ask for their frames: the chat's typing
     marks (already did), the Music page's visualizer and roll while music plays, pictures the image
     cache finishes in the background (its workers wake the frame), chat videos (already did).
     The Dev, Maps and Watch pages draw on purpose while open (live numbers, the orrery, a video).
     The menu's RGB colour cycle holds still on a phone (an attack pulse still moves): the menu is on
     every page, and it had asked for every frame even with animations off; the [Redraw] line names
     what asked egui for each window's frames, which is how it was found.
     `HUMANITY_REDRAW_ALWAYS=1` keeps a preview drawing every frame, for the comparison.
   - **Weak phones' graphics** (2026-11-30, the village pilot's gap C9,
     [mobile-pilot.md](mobile-pilot.md)). Until then the pages asked for one adapter and wgpu's
     standard limits and stopped at an `expect`, a black screen, when either failed. Now every
     adapter offered is ranked ([src/renderer/gpu_choice.rs](../../src/renderer/gpu_choice.rs), pure
     and host-tested) and the first whose device starts draws the pages: the standard limits where the
     chip has them, else wgpu's light limits (WebGL2's, all egui needs, so a chip that runs a WebGL2
     page in a browser holds them), and on Android and Linux a second pass through OpenGL (ES 3.0 or
     later, what wgpu's GL backend needs) only after Vulkan offered nothing that worked, so a phone
     that works on Vulkan today never has a GL surface made on its window. **What that brings in:**
     phones whose Vulkan driver is missing, broken or reports less than the standard limits (older
     and cheaper chips), as long as their OpenGL ES 3.0 driver or their Vulkan can draw the pages. A
     phone never draws the 3D world, so the light limits cost it nothing; a desktop that lands on them
     or on a software renderer starts pages-only and Play says why (`device.world_3d_graphics`). When
     nothing can draw at all, Android's own dialog ([src/engine/no_gpu.rs](../../src/engine/no_gpu.rs),
     `android/java/.../NoGpu.java`) says what the app needs, what this phone offered and why each fell
     short, and what works instead: the website chat in the phone's browser at this server's
     address, with a button that opens it. Not yet tried on a weak phone (none here).
   - **Calls in the phone app** (2026-11-30, the village pilot's gap C3). Every way into a call (the
     person card's Call, the incoming call's Accept, a voice room's join) goes through one gate
     ([src/gui/pages/chat/call_gate.rs](../../src/gui/pages/chat/call_gate.rs)). The manifest
     declares `RECORD_AUDIO`, which asks nothing at install; on a phone the gate's card first says why
     the microphone is needed, then Allow shows Android's own question
     (`android/java/.../Microphone.java`, through
     [mic_access.rs](../../src/gui/pages/chat/mic_access.rs)), and the call starts by itself once
     allowed. A NativeActivity is not told the answer, so the gate looks: the window's focus goes while
     Android's question is up and comes back when it closes. Not allowed: Ask again. Refused for good
     (Android stops asking): the card says how to allow it in Android's settings, with a button that
     opens them, and what works meanwhile (the website chat), and calls are noted missing
     (`Capability::VoiceCalls`) until it is allowed, when a call held on the card goes ahead. The
     capture is the desktop's own path (`src/net/voice.rs`): cpal 0.18's AAudio backend (Android 8.0
     and later) opens the default microphone and speaker, and a microphone that will not open says so
     under the call bar (`calls.voice_failed`). **Known limits, for the phone test:** cpal opens AAudio
     with its default input preset and usage, so the phone's own echo cancelling for calls (the
     voice-communication preset) is not asked for and the other person's voice comes from the
     loudspeaker at media volume; earphones avoid the echo. Setting the preset needs either cpal to
     expose it or a capture written on the NDK's AAudio directly: the next rung once a phone shows
     whether it matters. Not built on this PC (no Android toolchain here); not yet tried on a phone.
   - **Scanning a code** (2026-12-08, the village pilot's gaps C6 (b) and C11 (c)). The manifest
     declares `CAMERA` (asking nothing at install) and `android.hardware.camera` as not required, so
     a phone without a camera still installs the app. Scan beside My code, and "Scan the code from my
     other device" in the first run, open the scanner ([src/gui/scan/](../../src/gui/scan/mod.rs)),
     which asks for the camera the way the call gate asks for the microphone: why first, then
     Android's question, Ask again, and once refused for good the device notice
     (`Capability::ScanCodes`) with a button to Android's settings; the code's link pasted always
     works. `android/java/.../Camera.java` runs the back camera through Camera2 into an
     `ImageReader` and hands over the brightness plane when asked; quircs reads it on its own thread.
     The camera stops when the scanner closes and when the app leaves the screen. **What video in
     calls would add to this layer:** the front camera and a switch, steady colour frames (or a
     `Surface` handed to MediaCodec), a size and rate agreed with the call, and an encoder. Not built
     on this PC (no Android toolchain here); not yet tried on a phone.
   - **Calls on phone networks** (2026-11-30, read from the code that day). A phone carrier often
     puts many phones behind one shared address (carrier-grade NAT), which stops two phones reaching
     each other directly. That does not stop our calls: by default (Private) a call or voice room
     connects only through the server's own forwarder ([call-forwarder.md](../admin/call-forwarder.md),
     `src/relay/call_forwarder.rs`), each phone sending to the server's UDP port 3478 and hearing back
     on the same path, which a shared address allows; Direct adds direct paths but keeps the
     forwarder, so it falls back to the server by itself. During a call the media and str0m's
     connection checks keep the carrier's mapping open. **What does stop a call:** a network that
     blocks UDP, or lets only web traffic out (some carriers' cheapest plans, captive portals, some
     office and school Wi-Fi). The forwarder speaks UDP only, so such a call fails, and the line then
     says "this server is not set up for that yet", which blames the server for the network. **What
     would be needed:** TURN over TCP, and over TLS on port 443, between each device and the
     forwarder (RFC 5766 allows both): a TCP listener with the stream's framing in the forwarder,
     `turn:...?transport=tcp` and `turns:` addresses offered to the website (browsers speak both
     already), a TCP transport in the app's own TURN client (`mod turn` in `src/net/webrtc.rs`), and
     a line that names the network as a possible cause. Medium, not built in this wave.
     **Built 2026-12-08** (not live until the server config is applied): TURN over TCP in the
     forwarder (`src/relay/call_stream.rs`), reached as TURN over TLS on port 443 through nginx's
     front door, a TCP and TLS transport in the app's TURN client (`src/net/turn_stream.rs`, used
     after three seconds of silence over UDP), the `turns:` address offered to both apps, a line
     saying the call goes through the server over a web connection, and a line that names the
     network instead of the server's setup when nothing gets through. The research note:
     [2026-12-08-calls-over-443](../reference/research/2026-12-08-calls-over-443/README.md); the
     operator's steps: [call-forwarder.md](../admin/call-forwarder.md), "Calls over TLS on port 443".

   **The keyboard (BUILT 2026-12-04, BUG-461):** NativeActivity hands the app key presses only, so
   swipe typing, picked suggestions, voice typing and the keyboard's emoji (committed text, which no
   key press carries) typed nothing. `android/java/.../TextInput.java` gives the keyboard a real
   editor: an invisible view whose `onCreateInputConnection` is Android's own `BaseInputConnection`
   over a copy of the box, reporting each change; `src/gui/text_input.rs` turns each step into egui
   events (the word being composed as egui's preedit, committed words and whole emoji, Backspace per
   character the keyboard removed, Enter) and keeps the copy in step with the box (focus, a tap, Send
   emptying it). Secret boxes ask for a password keyboard with no suggestions and no learning.
   GameActivity was compared and rejected: its AAR extends AppCompatActivity (androidx.appcompat
   1.7.0 lists 17 libraries, Kotlin's among them, merged by hand without Gradle), and winit 0.30.13
   drops its text events anyway. Only a phone shows each keyboard's own behaviour.

   **Still to do in A1:** the network wakes a waiting phone by a four-times-a-second
   tick rather than by the socket itself (a socket thread waking the loop would let it sleep longer);
   the file browser still starts outside the app's folder; launching programs is
   noticed on the Apps page only, not yet on the other screens whose buttons start a program
   (`std::process::Command` sits in 19 source files: the relay control page, Settings, the dev pages,
   the music controls, the media player's ffmpeg among them).
2. **A2, the APK as a release asset**, signed with a key the project keeps, and a page that walks
   through "Install unknown apps". PARTLY BUILT 2026-11-14: the workflow publishes the APK on a
   release tag once the operator has made the key (`just android-signing-key`, which sets two
   repository secrets and keeps an encrypted backup); until then each build is test-signed and stays
   a workflow artifact. The walk-through is in [android/README.md](../../android/README.md), and
   since 2026-11-20 the website's download page shows it, with the APK's download, only when this
   server's newest release carries `HumanityOS-android-arm64.apk` (the page learns of a release's
   files only from the mirror's `/releases/manifest.json`, never GitHub's API, BUG-281); otherwise
   its Android card says plainly that the phone app is not published yet. The VPS mirror takes the
   APK as an optional file for that (`PHONE_RE` in scripts/vps/humanity-mirror-release: never
   required, so a release without one mirrors as before; an APK attached after the mirror ran is not
   added to that release's folder, and the Android workflow's ten minutes against the desktop
   builds' thirty-five keep it ahead). **No native mirror, by choice:** the download page is web-only
   in [PAGES.md](../PAGES.md) because the desktop app is itself the download, and the phone app is
   installed from the phone's own browser, which reaches the website, not the desktop app. A "send
   it to my phone" card in the desktop app (a QR code to the download page) is a possible later step.
   Free.

   **The app updates itself. BUILT 2026-11-27, waiting on the phone.** The operator asked on
   2026-11-22 how to update the phone app; the answer was a release page a person new to tech had
   to find. Now the phone makes the desktop's own check ([src/updater.rs](../../src/updater.rs)): the
   same release feed (GitHub's release list), the same setting (Settings, Updates, **Look for
   updates**: Always, or Never by itself, kept on the device since that day on both; before, it went
   back to Always at every start) and the same timing (at start, then once an hour while open, by the
   clock; a failed check is tried again at the next hour). It offers a release only when it carries
   both `HumanityOS-android-arm64.apk` and its checksum `HumanityOS-android-arm64.apk.sha256`
   ([src/updater/phone.rs](../../src/updater/phone.rs) `apk_assets`): a desktop-only release, an asset
   release, a release whose APK is not attached yet, and any version not newer than the one running
   offer nothing. The offer is a line at the bottom of every page, on the desktop's pages too
   (`src/gui/bottom_strip/update_offer.rs`), never a window that interrupts: "A new version of
   HumanityOS is ready: v0.X, 87 MB." with **Download** and **Not now** (hides that step of the line
   until the next start, the offer, a version waiting for Install or a stopped download alike, since
   2026-11-28; Settings still shows it). On a phone the line steps aside while a text box is typed in,
   as the unfinished-software warning and the folded chat footer do (2026-11-28; sideways with the
   keyboard up it took room a bug report's box needed). Download fetches the APK inside the app with its progress on the line,
   after first reading the checksum, hashing the APK as it streams into a `.part` file in the app's
   own `files/updates` folder, and renaming it to `HumanityOS-<version>.apk` only when it matches; a
   mismatch deletes it and the line says so plainly. **Install** hands it to Android's installer
   (`android/java/.../UpdateInstall.java`, a PackageInstaller session since 2026-11-28), which asks
   the person to confirm the update, and the first time to allow HumanityOS to install apps (Settings,
   Allow from this source); Android then ends the app to replace it and does not open it again, so
   the next start says "Updated to v0.X" once on the line. A start deletes
   half-downloaded files and every update not newer than the running version; a newer checked one
   stays, so a person whom Android's settings detour closed comes back to Install, not a second
   download. Settings, Updates shows the same words (`app_update.*`, one word source with the line and
   the world's HUD notice) and, on a phone, no version picker: Android does not install an older
   version over a newer one (a platform holder's rule, Google's), and the page says so. The website
   has no line (a page the website serves is always the newest); its Download page says the phone
   app updates itself.

   **Install by itself. BUILT 2026-11-28, waiting on the phone.** The operator asked that day: "What's
   it going to take to make the phone app auto-updateable without having to download the apk
   manually every time?" Settings, Updates on the phone now has **When a new version is found**:
   **Install by itself (recommended)**, the default, or **Ask me first** (everything above; config.json
   `update_install`, src/updater.rs `InstallMode`). *Default on, the operator's decision the same day,
   over the brief's "ask first":* "I feel like auto-update should be default on to protect users." A
   config from before the setting gets the default too, and Settings' note, always shown whatever the
   hints setting, says what the default does.

   *Wi-Fi only unless the person chooses otherwise* (the batch critic, 2026-11-28, and the operator's
   decision that day: "Good call. Default to install by itself, with the option to auto download on
   wifi, and for people with unlimited data they can have it auto-update on mobile data."). Each update
   was the whole app again (until the smaller updates below, 2026-11-29): 169,035,979 bytes for v0.1574.0 (the app shows 161.2 MB), and the eight
   releases from 2026-11-21 to 2026-11-29 were 168 to 169 MB each, about 1.35 GB in eight days. So an
   install by itself downloads on its own only on an unmetered network (`UpdateInstall.metered`,
   Android's `isActiveNetworkMetered`, which needs `ACCESS_NETWORK_STATE`), asking again once a minute
   while an update waits, and every 8 MiB while it downloads: a download by itself that the phone moves
   onto mobile data stops cleanly and waits for Wi-Fi, continuing there where it stopped
   (`Refusal::OnMobileData`; since 2026-11-29 the part is kept, below). On mobile data the
   line offers the update with its size and Download (`app_update.offer_metered`). **Also download on
   mobile data** (off by default; config.json `update_mobile_data`; shown under Install by itself)
   lets it download there too; its note names the size of the newest release, read from the release,
   and says it suits an unlimited data plan. The downloading line names the size as well. Before
   downloading anything on its own, the app fetches the release's signed manifest (a few kilobytes)
   and checks it lists the APK (below); a release that does not is not downloaded by itself and the
   line offers it, saying which (`app_update.offer_unverified`).

   *When it installs.* Android ends the app to replace it and does not open it again, so an install
   by itself waits until the person is away (`Updater::left_app`, from engine/app_lifecycle.rs
   `suspended`; checked again on each tick while away, engine/event_loop.rs): a minute after they
   left (`AWAY_BEFORE_INSTALL`), or at once when the screen is off (`UpdateInstall.screenOn`). The
   APK is streamed into Android's session first (`stage`) and handed over (`commit`) only if, asked
   again at that moment, the person is still away, left no words behind, and either has been away a
   minute or the screen is still off (the screen can time out, the stream start, and the person wake
   and unlock the phone before the app returns to the screen); otherwise the session is dropped
   (`abandon`). A failed hand-off drops its session too, and each start drops any left from an earlier
   run that was streamed and never handed over (`UpdateInstall.clear`), since each holds a whole APK;
   a session already handed over is left alone, because it may be waiting for the person's
   confirmation (Android 10 and later, where `SessionInfo.isCommitted` tells them apart; on Android 8
   and 9 none is touched). "Words behind": a text box with the
   keyboard, or words typed and not yet sent or saved anywhere in the app, read from each page's own
   state by one list, `src/gui/drafts.rs` (a chat message, a message being edited, a report's note, a
   bug report, a new event, task, proposal or Market listing (its title alone too) or a review's
   comment, a shop or offer form, a Files form or takedown note, a file in the app's folder being
   edited, a recovery phrase being restored, an organisation's name, About or new role, a profile bio
   not saved or an interest or link typed and not added, server settings or a new channel, test
   notes); one-line boxes of words count on those pages, and server settings being edited while the
   saved copy is unknown count too (fail safe). A test fails
   when a file gains a multi-line text box and is in neither that list nor its list of boxes that hold
   nothing to lose (Notes, saved as typed; a pasted code; a secret). Not now on the line means not
   now: that version neither downloads nor installs by itself until the next start. With Stay
   connected on, a notice says just before the hand-off that staying connected stops while it
   updates (`app_update.notice_title`, `notice_body`): Android ends the app, and the stay-connected
   service with it (rung A4), to replace it. Until 2026-12-04 it stayed stopped until HumanityOS was
   opened again, since the chat connection ran only with the app (the finding, 8); since then
   (BUG-462) the restart receiver hears MY_PACKAGE_REPLACED and brings it back with no window when
   the identity opens without the person (rung A4's "Back by itself after a restart or an update"),
   the notice says so, and it is taken back once the connection runs. The next start says
   "Updated to v0.X" once (`phone::take_updated`, a note left in the updates folder before the
   hand-off). A residue no check can close: once handed over, Android's install takes some seconds,
   and a person who comes back during them finds the app closing.

   *UNPROVEN, and the likely behaviour without Stay connected:* "a minute after they leave" needs the
   app's tick to run while it is away. With Stay connected off (the default) nothing keeps the process
   running, and Android's cached-app freezer may stop it well before the minute, so on most phones
   the install by itself will in practice happen when the person turns the screen off with HumanityOS
   open (checked at once), and otherwise wait for the next such moment. It fails safe (nothing
   installs over a person using the app), and Settings' words say so ("Android often pauses it
   sooner unless Stay connected is on"). Only a phone shows which.

   What Android allows is in the dated finding,
   [docs/reference/findings/2026-11-28-android-self-update.md](../reference/findings/2026-11-28-android-self-update.md):
   Android 12 (API 31) and later, `UPDATE_PACKAGES_WITHOUT_USER_ACTION` declared,
   `setRequireUserAction(USER_ACTION_NOT_REQUIRED)` asked, the APK's target recent enough (35 meets
   every floor listed), "Install unknown apps" on for HumanityOS, and the app updating itself. Each
   case Android keeps for the person falls back to asking for that release, and the line says it as
   Android's rule, Google's, the platform holder's: Android 11 and older
   (`app_update.fallback_android`), "Install unknown apps" off (`fallback_allow`), and Android asking
   anyway (`fallback_confirm`: the session is dropped rather than Android's window started over
   whatever the person is doing, the reference's own advice). **Not built, because Android does not
   allow it:** the first install without the person; turning "Install unknown apps" on for them;
   reopening the app after it replaced itself (no app may open its window from the background since
   Android 10).

   *The installer route: a PackageInstaller session (2026-11-28), after ACTION_VIEW over a provider
   of our own (2026-11-27).* Not the APK's link opened in the browser: the browser route needs no
   permission, but a person new to tech then watches the browser's own download, has to find it in
   the notification shade and tap it, and the app cannot check the file before Android sees it. The
   first rung handed the APK to Android as ACTION_VIEW, what a browser or the Files app sends when a
   downloaded APK is tapped, through a minimal read-only content provider (the APK carries no
   AndroidX). ACTION_VIEW always asks the person; only a session can ask for no question, so
   `UpdateInstall` now streams the checked APK from the `updates` folder into a session (both choices
   use it; `stage`, then `commit` or `abandon`) and takes Android's answer as a broadcast receiver (not
   exported; the answer comes through the app's own PendingIntent): the confirmation to start when the
   person tapped Install, a declined or failed install said in plain words (`app_update.declined`,
   `failed_storage`, `failed_conflict`, `failed_incompatible`, `failed_blocked`, `failed_invalid`,
   `install_failed`). The provider was removed: a session reads nothing through a content://
   address. Not on Google Play, so the permission's Play policy does not apply (Play forbids
   self-updating anyway, item 7 below).

   *What protects what (the security model, written down so nobody over-trusts it), and what
   changed now that no person may see an update before it runs:*
   - **Android's same-key rule** (Android's own check, not ours): an update installs over the app
     only when it is signed with the same key as the app installed. It stops a file made by anyone
     without that key: a fake download, a tampered mirror, someone on the network path, whatever its
     checksum. It does NOT stop someone who can sign with the project's key. That key is kept as two
     of the repository's secrets, which the Android workflow signs with, so a takeover of the
     account that publishes releases (or of the repository's secrets, or of the workflow) can
     publish an APK Android accepts as an update.
   - **The checksum** (published by the same workflow beside the APK, which checks it with
     `sha256sum -c` before publishing; checked again by the app before Android sees the file): stops
     a download cut short or damaged on the way, and an APK swapped without its checksum. Published
     by the same account as the APK, it adds nothing against that account's takeover.
   - **The signed release manifest, read before any install** (2026-11-28, `phone::vet`; in both
     modes since the batch critic's second review): the desktop updater's own check, reused, not a
     second scheme (`humanity_protocol::release_signature`, what the desktop's download runs before
     it replaces the exe). The release's `release-manifest.json`, signed off GitHub with the
     project's release keys (Ed25519 and Dilithium3, both must verify against the keys compiled into
     the app), is fetched before Install hands anything to Android, asked or not (Install waits for
     it, `app_update.checking_release`), and before anything downloads by itself. When it is of this
     version and lists `HumanityOS-android-arm64.apk`, its hash goes to `UpdateInstall.stage`, which
     hashes the bytes as it streams them into Android's session and refuses any others, in either
     mode: such a file is deleted, the line says it is not the version that was signed for release,
     and there is no Install (`app_update.not_signed_release`; before, a mismatch fell back to asking,
     and Android's one generic "update this app?" would have installed a file swapped after the
     manifest was made, and "Ask me first" never read the manifest at all). A manifest that does not
     check out (a signature that does not verify, another version, not a manifest) is a refusal too
     (`release_record_invalid`); its version is checked before what it lists, so another release's
     real signed pair copied onto a newer one is refused, not read as "does not list the APK". Only a
     release with no manifest, or whose signed manifest does not list the APK, is installed by asking
     without a hash, and the line says which and says plainly that then only Android's same-key
     check protects the person (`fallback_unverified`, `offer_unverified`, the reason in small type
     under it). Once the phone has seen a signed manifest listing the APK (config.json
     `update_signed_seen`, kept on the device), a release without one is suspect: it never downloads
     or installs by itself, the line warns before any asked install (`suspect_unsigned`,
     `suspect_offer`), and an Install tapped before that warning was on the line shows it and hands
     Android nothing (the orchestrator's call, 2026-11-28; the operator may overrule it). Any verdict
     but "signed" is read again when Install is tapped (a release's manifest is signed and uploaded
     after its build), and a version missing from the release list counts as unreadable, not
     unsigned. A manifest that cannot be fetched (or is over a mebibyte) is tried again once a
     minute, an Install waiting too, and nothing installs meanwhile (`check_unreachable`).
     `scripts/make-release-manifest.js` and `just sign-release` list the APK beside the desktop
     binaries since that day. What it does and does not stop: the manifest records whatever APK is on
     the release when the manifest is made and signed, so it stops an APK swapped on the release, a
     mirror or the network AFTER that; an APK already replaced on the release before the manifest was
     made is listed and signed along with it.
   - **The files of a smaller update, and the update APK** (2026-11-29, "Smaller updates" below): each
     file is checked against its SHA-256 in the release's data manifest, whose own SHA-256 the signed
     manifest names, before it is kept; the update APK against its own hash in the signed manifest,
     and Android is handed only those bytes. Never a hash from an unsigned place alone; a mismatch is
     refused and said (`app_update.file_mismatch`). The same limit as the APK's: what was on the
     release when the manifest was signed is what it vouches for.
   - **The update APK's certificate** (2026-12-04, BUG-460, S3a below): with no signed manifest, the
     data manifest inside the update APK vouches for the files, once Android's APK verifier has found
     the update APK signed with the installed app's own certificate; the same certificate the whole
     APK's install already rests on then, so it vouches for nothing more than Android would install.
   - **HTTPS** to GitHub carries the feed, the checksum, the manifest, the APK and the files.
   - **The person's confirmation**: with **Ask me first**, Android asks before every install by an
     app outside Google Play. With **Install by itself**, the default, nobody confirms a release that
     passes the signed check; the person can switch to Ask me first at any time, and Android still
     asks on Android 11 and older, while "Install unknown apps" is off (which only the person turns
     on), and whenever it decides to.

   *Testing it on the phone:* the first release carrying this code is installed by hand once more
   (the phone's current app cannot look for anything, or install without asking); every release after
   it that carries an APK is then downloaded on Wi-Fi and installed when the screen turns off with the
   app open, or a minute after the person leaves the app if Android keeps it running (Install by
   itself, the default), or offered on the line with Ask me first or on mobile data. The PC-side tests
   cover what does not need a phone: `src/updater/phone_tests.rs` (a checksum mismatch refused against
   a loopback server; a download told to stop leaves nothing; the Java's answers, its
   USER_ACTION_NOT_REQUIRED only when by itself, its streaming that takes only the signed bytes in both
   modes and commits nothing, a failed hand-off and leftovers dropped, all read from its source; what a
   signed manifest says about the APK, the real v0.1547.0 pair among them), the updater's own tests in
   src/updater.rs (by itself only when the person left without words behind, a minute after or with
   the screen off, dropped when they came back or the screen came back on while it streamed; Wi-Fi
   only unless mobile data is allowed, and a download moved onto mobile data waits for Wi-Fi; a file
   the signed manifest contradicts refused in either mode, Ask me first reading the manifest before
   installing, a manifest that does not check out refused; a release without a signed listing, or
   Android asking anyway, falls back to asking, and is suspect once a signed record was seen; Install
   reading the manifest again unless it was signed; an unreadable manifest retried once a minute;
   Not now holds; the notice before it; leftovers dropped at start; no second download),
   `src/gui/drafts.rs`'s tests (every multi-line text box listed or excused; words not yet sent
   counted, one-line boxes too; an edit whose saved copy is unknown counted),
   `tests/android_manifest_lint.rs` and the JNI signature test.
   Only the phone shows: Android's installer taking the session and installing without a question;
   a committed session left alone at start while Android's question waits (only when the app starts
   again with "update this app?" still open, which is hard to arrange by hand);
   the metered and screen answers; whether the cached-app freezer stops the app before its minute
   (lock the phone with HumanityOS open and see the install; leave it with Home and see whether it
   installs within a few minutes, with Stay connected off and on); the notice surviving the update;
   and the update keeping the person's files.

   **Downloads that continue where they stopped. BUILT 2026-11-29, waiting on the phone.** The
   operator approved it on 2026-11-28 with seven other update improvements ("let's start with 1, 2 and
   5 first. Then we want the rest."). Every download, the phone's APK, each of its files (the smaller updates below) and the desktop's exe alike, now
   goes into a `.part` file through one function ([src/updater/fetch.rs](../../src/updater/fetch.rs)),
   and a later try asks the server only for the rest with an HTTP Range request (`bytes=<held>-`). A
   dropped connection is tried again three times, after 2, 5 and 15 seconds, from where it stopped; a
   download by itself whose connection stays down goes back to waiting and continues in a minute, then
   two, then four, up to an hour while it keeps failing (`app_update.offer_interrupted`; the review of
   2026-11-29: a network that never reached the host was asked every minute), one the person asked for stops with Try again, which continues
   too; a phone moved onto mobile data keeps its part and continues on Wi-Fi; and a start keeps the
   part of a version newer than the one running (each start deletes only those not newer). The
   SHA-256 covers the whole file (the part's bytes are hashed first), and the file is renamed to its
   final name only when it matches the hash it is held to: a continued file that does not match is
   deleted and fetched whole once (its old bytes may be the fault), a whole one is refused as before.
   One download at a time, as before. *Measured on GitHub that day:* the release-asset host answers
   `bytes=169000000-` with 206 and a `Content-Range`, and refuses a suffix range (`bytes=-2000000`)
   with 501, so only the open-ended form is sent; a server that ignores a range answers 200 and the
   part is started over. The desktop now reads the release's signed manifest before it downloads (an
   unsigned release costs no download) and names its part for the version
   (`HumanityOS.exe.update-<version>.part`). The tests (`src/updater/fetch_tests.rs`, against a
   loopback server that answers ranges and misbehaves on purpose, `src/updater/test_server.rs`): a
   dropped connection continued from exactly the bytes held, a part left by an earlier run continued,
   a server ignoring the range starting the part over, a stop keeping the part, a whole part judged as
   it is, a 404 never retried; and in phone_tests.rs a stopped APK download continued with a Range
   request, a continued download that does not match fetched whole once, a start keeping a newer
   part. Only a phone shows a real network dropping and coming back.

   **Smaller updates: only what changed. RUNGS S1 TO S4 BUILT 2026-11-29, waiting on the phone and
   on the first release made after them.** The operator, approving it on 2026-11-28: "Especially that
   smaller downloads. No point in redownloading everything if we only need 1 or 2 things."

   *Measured that day* (v0.1574.0's APK, its zip directory read with one HTTP range request rather
   than downloading it; the data manifests of v0.1565.0 to v0.1574.0; `git diff` between the tags):

   | | |
   |---|---|
   | The APK | 169.0 MB |
   | its program (`libhumanity_engine.so`, 124.6 MB deflated to 42.8 MB; `classes.dex` a few KB) | 42.8 MB, 25% |
   | its page files (160.1 MB unpacked, 6,181 files), compressed | 124.6 MB, 74% |
   | of those, two map packs (`data/maps/packs/*.hmpack`, stored) that never changed in nine releases | 82.6 MB |
   | files changed between consecutive releases, median | 12 files, 10.9 MB |
   | the same, when the Library did not change (its 9.4 MB search index then stays) | 2 to 3 files, 1.1 MB |
   | releases from v0.1560.0 to v0.1574.0 that changed the program | 14 of 14 |

   So most updates need the program and a few files, never the 125 MB of files the phone already has,
   and a release of files only needs no program at all. (The emoji pack's arrival in v0.1567.0 added
   4,500 files at 16 MB; every other release changed 2 to 53 files.)

   *The plan, the way game patchers do it (Steam's depots, for one: content-addressed pieces, a signed
   manifest, only the pieces whose hash differs fetched):*
   - **S1, the signed release vouches for every file. BUILT.** `scripts/gen-data-manifest.js` writes
     each file's size and SHA-256, marks the files only the 3D world reads (`world`) and the data files
     compiled into the program (`compiled_in`, crates/humanity-core/src/embedded_data.rs
     `EMBEDDED_KEYS`), and no longer carries a Forgejo address per file (1.2 MB of its 2.1 MB, which
     nothing read): about 1.0 MB. `scripts/make-release-manifest.js` (`just sign-release`) lists the
     data manifest and the update APK in the signed release manifest beside the APK, so every file
     hash is vouched for by the release keys through it, never by an unsigned place alone, and
     carries `program` (S4).
   - **S2, only the files that changed. BUILT.** [src/updater/data_sync.rs](../../src/updater/data_sync.rs):
     the app reads the data manifest (checked against the signed hash, every path kept inside the
     app's folder), compares it with the files it holds by size and then SHA-256 (content-addressed,
     read from the disk each time, never from a record that could go stale), and fetches only the
     ones that differ, one at a time, each continued where it stopped (fetch.rs) and checked against
     its hash before it is kept, into `updates/data-<version>/files/`. Only when every file is in and
     checked is the folder marked ready (written whole by a rename). The files take their places at
     the next start of the program they belong to (`commit_at_start`, src/android.rs, before anything
     reads them), each by a rename, ALL OR NOTHING (the review of 2026-11-29): every file checked
     first, the file each replaces kept beside it, and if any rename fails every file goes back (the
     moved ones to the staging folder, the kept ones to their places), the ready mark stays for the next
     start, and the line says so once (`app_update.files_unfinished`); a start that dies part-way
     finishes the move at the next one, and a staged file that changed after its check is not moved in.
     So a stop halfway leaves the old files with the old program, never a half-written file or a mix.
     Since the second look of 2026-11-29, a start finishes or wholly undoes a move an earlier start left
     half done (the kept `.hos-before-update` copies put back) before anything else, and a staging folder
     is never removed while that undo could not finish (it stays for the next start). A release of files
     only moves in at a start only if its hold was read, and found clear, within the last two hours
     (`gated.json` beside its files, written when the hold is read after the download, again with the
     hourly read while it waits, and when the app goes to the background), and never once a hold for it
     is saved: its files are dropped instead (`data_sync::commit`, given the saved holds). A program
     release needs no such stamp: Android installs its APK only after the hand-off's own read. A
     release that turns a file into a folder, or a folder into a file, could never be moved in by this
     sync, so none is made: since 2026-12-17 `just tag` refuses one (`scripts/check-path-kinds.js`,
     against every path the release's folders ever held; BUG-431), and a change of layout takes a new
     name. Checked against the code 2026-12-17.
     Staging a release drops the files of older releases still waiting (a release of files only staged
     and not yet moved in): the new release was planned against the folder as it is, and the older
     files, moved in later, would put back what it changed back. The plan is made on the download's own
     thread, so only when a download is really going to happen (not on mobile data that is waiting for
     Wi-Fi). One HTTP agent serves all of a sync's files, its connections kept open between them. The data files compiled into the program are
     left to its data folder refresh (which keeps a person's edits, BUG-163); a phone skips the 3D
     world's files. Files come from GitHub's raw file host at the release's tag
     (`raw.githubusercontent.com/Shaostoul/Humanity/<tag>/<path>`), which serves text gzipped (the
     9.4 MB search index arrives as 3.4 MB, measured that day) and answers ranges; the hash decides
     what is kept, so the host is trusted for nothing.
   - **S3, the program alone. BUILT.** `android/build-apk.sh` also builds
     `HumanityOS-android-arm64-update.apk`, the same APK without its page files (same package, version
     code and key, about 43 MB), and the Android workflow publishes it with its checksum. An installed
     app that planned a smaller update fetches the changed files, then the update APK (checked against
     the signed manifest's hash for it: Android is handed only those bytes), and hands that to Android
     as before. **The full APK stays the first install's**, on the website's Download page: the
     trade-off weighed was a thin first install fetching its 6,181 files at the first start, which
     needs a connection at first start and thousands of requests against GitHub's raw host (with its
     rate limits), against 125 MB once; a person installing for the first time gets a working app
     with no connection, and every update after it is small.
   - **S4, a release of files only installs nothing. BUILT.** The signed manifest carries `program`,
     the fingerprint of everything the program is made from at the release's tag
     ([scripts/lib/program-fingerprint.js](../../scripts/lib/program-fingerprint.js): build.rs's
     `FINGERPRINT_INPUTS`, the compiled-in data files, `android/`, the toolchain pin and the Android
     workflow, each file as git holds it, the version bump itself blanked), computed on the signing
     machine from the tag, never taken from CI. When the newest release's value equals the one in the
     running version's own signed manifest, the update is its changed files alone: no APK, no Android
     question, and the line says they are used from the next start (`app_update.ready_files`); the
     move notes the release (`updates/data-version.json`, naming the program too) so it is not offered
     again. A wrong "equal" could only keep the program a person already has, and the definition errs
     towards "different".
   - **S3a, the update APK vouches for the files when the release has no signed manifest. BUILT
     2026-12-04 (BUG-460).** Until then S2 and S3 ran only for a release whose signed release manifest
     listed the data manifest and the update APK, and a release carries that manifest only from the
     moment it is added, often hours or days after the release came out: every other update downloaded
     the whole 162.6 MiB APK instead of the 42.1 MiB update APK and the changed files (median 1 to 11
     MB), and a "no signed manifest" answer was kept for the whole run, so a manifest added later went
     unseen. Now `android/build-apk.sh` puts the release's data manifest INSIDE the update APK
     (`assets/data-manifest.json` (inside the APK), the same generator from the same tag as the release asset), and
     with no signed manifest the phone (data_sync.rs `Vouch::UpdateApk`) fetches the update APK FIRST,
     checked against its published checksum; asks Android's own APK verifier for its signing
     certificate and compares it, and the package name, with the installed app's
     (UpdateInstall.java `inspect`: `getPackageArchiveInfo`, which verifies the signature it reads);
     only then reads the manifest out of it, plans again from that manifest, and fetches each changed
     file checked against its hash THERE (the release's published copy only sized the offer). Any other
     answer deletes the update APK, stages nothing, says why (`app_update.update_apk_refused`), and Try
     again takes the whole APK. **Why this grants nothing new:** the whole-APK route of a release with
     no signed manifest already trusts exactly this certificate (Android installs only an APK signed
     with the installed app's key), and every file is still checked against a hash that certificate
     vouches for; an update APK of this route still installs only by asking (installing by itself
     needs the signed hash). The raw file host is probed before the update APK is fetched, so a network
     that filters it falls back to the whole APK without the 42 MB wasted. A "no signed manifest"
     answer is now asked again when the hourly release list shows the release carrying one
     (`recheck_unsigned`). The line says "up to" the whole size before the download plans the smaller
     update, and when the whole APK is chosen it says why (`app_update.whole_*`). And a release is
     published only once every file is on it (scripts/publish-release.js; docs/ai/release.md), so no
     phone meets a release whose update APK or data manifest has not arrived yet. Held by
     src/updater/update_apk_tests.rs and the Java and build checks in phone_tests.rs.
   - **S5, the same on the desktop. BUILT 2026-11-29** (BUG-430; "The desktop" under the approved
     list below). Found while measuring: the desktop's update replaced only the exe, so an installed
     desktop's `assets/` (icons, shaders, sounds, models, textures) and its data files not compiled in
     kept whatever version first ran there; only the compiled-in data was brought up to date (BUG-163's
     refresh).
   - **S6, smaller still. NOT BUILT.** A binary delta of the program between consecutive versions
     (the app can read its own installed APK, and Google Play builds the new APK on the phone from the
     old one and a patch, verified by its hash, the same way); and the Library's search index split
     per document, since it is most of a release's changed bytes whenever the Library changes.
   - **S7, files from the project's own servers. PART BUILT 2026-11-29** ("Our own servers" below):
     the big files (a desktop's program, the phone's whole APK, the desktop's data archive) come from
     the release mirror at united-humanity.us when GitHub fails; the single files of a smaller update
     still come from GitHub's raw file host alone (the mirror keeps archives and whole programs).
   - **S8, optional packs. BUILT 2026-12-09** (mobile-pilot.md gap C2 (b); `src/map_packs/`). The
     phone app's APK leaves out the two map packs (`data/maps/packs/*.hmpack`, 82,654,934 bytes of
     the 189,146,475-byte v0.1589.0 APK, both stored uncompressed, read from the release's own zip
     directory), so the next APK is about **106.5 MB** (189,146,475 less 82,654,934 is 106,491,541
     bytes, plus the few hundred of the catalog below; 44% smaller). `scripts/lib/release-files.js`
     `OPTIONAL` names them; the phone list leaves them out, and `android/build-apk.sh` refuses an APK
     that carries one. The desktop's download keeps them: its 3D world draws the ground around home
     from them.
     - **What vouches for a pack.** `data/maps/packs.json` (`scripts/gen-map-pack-catalog.js`; `just
       map-packs` rewrites it, `just preflight` and the release's bundle-data job refuse a stale one)
       lists each pack's size and SHA-256. It is a data file, so it arrives the way all data does:
       inside the APK (Android checks the APK's signature), then through each update, checked against
       the data manifest the signed release manifest or the update APK vouches for. The release
       manifest also lists each pack (`scripts/make-release-manifest.js`, which refuses a pack whose
       bytes are not the catalog's), and the data manifest marks them `optional`: an update keeps a
       held pack up to date and never fetches one the device does not hold (`data_sync::not_asked_for`,
       on the desktop too, so Settings > Data's Remove sticks).
     - **Where it comes from.** The release's own asset (each release uploads its packs; it is
       published only once they are on it), then GitHub's raw file host at the tag, which also serves
       releases cut before this (checked 2026-12-09: a Range request for the v0.1589.0 pack answered
       206). The release is the one whose files the app runs on (`data_sync::data_version`). A
       download goes into `<pack>.part`, continues where it stopped (the updater's `fetch::to_part_from`:
       retries, Range), and is renamed into place only when its SHA-256 is the catalog's; the Planet
       view checks each listed pack again every time it reads it (a damaged one is not drawn and is
       offered again). Nothing unsigned is ever drawn. A pack the catalog does not list (one a
       developer built, a mod) is the person's own file and loads as before.
     - **What the person sees.** The Planet view says what it needs and its size, on the phone whether
       this is mobile data and what that costs of the plan, and downloads only on Download; progress
       and Stop, "Continue on mobile data" after a pause, a failure line and Try again. The other views
       work without the packs, and the card says so. Settings > Data > Map packs downloads or removes
       them ahead of time with their size and, on the phone, "Download them by themselves on Wi-Fi"
       (off by default; such a download pauses on mobile data, its part kept, and goes on by itself on
       Wi-Fi, the updater's rule). The website's Maps page draws OpenStreetMap's own tiles, not these
       packs, so it has nothing to mirror.
     - **What a release must do** (docs/ai/release.md): the bundle-data job uploads
       `data/maps/packs/*.hmpack` beside the data archive, publish waits for them, and `just
       sign-release` downloads them for the manifest. Held by src/map_packs/tests.rs,
       src/gui/pages/maps/planet_view/tests.rs, data_sync_tests.rs (an optional file), and the node
       tests of the release scripts.

   *Before and after, by v0.1574.0's sizes:* a release that changes the program and the Library: 169 MB
   before, about 43 MB of program and 10.9 MB of files listed after (about 47 MB on the wire, the
   search index gzipped), 72% less; one that changes the program and two or three files: about 44 MB,
   74% less; a release of files only: 1.1 to 10.9 MB, no APK, 94 to 99% less. The line names what the
   download really is ("v0.1575.0, 44.2 MB (only what changed)", `app_update.offer_smaller`), read from
   the plan, and Settings' mobile-data note names the update APK's size when the newest release carries
   it. A release whose signed manifest lists neither part (or the parts are not on it yet) downloads the
   whole APK, as before, and so does a program release whose smaller update would be most of the whole
   APK anyway or more than 2,000 files (`data_sync::MAX_FILES`); a smaller route that cannot be fetched
   from this network (GitHub's raw file host refused, as by a school's, an office's or a country's
   filter, while the release-asset host answers) falls back to the whole APK at once, and the line says
   so (`app_update.smaller_fell_back`; the review of 2026-11-29: such a network never updated). Only
   then: since the second look of 2026-11-29 a failed fetch first asks whether the release-asset host
   answers at all (the release's checksum address, `reaches`), and when it does not, the phone is
   simply offline or the connection dropped, which is a plain failed download, tried again later with
   the wait doubling, its partial files kept to continue, the smaller route kept (a dropped connection
   once sent every later update to the whole APK); and
   when a file, the data manifest or the update APK is not the one the signed release names
   (after one whole fetch of a continued file), the update is refused and the line says so
   (`app_update.file_mismatch`), and Try again downloads the whole APK instead, which is checked on its
   own. Tests: src/updater/data_sync_tests.rs (only the changed files fetched, the compiled-in and 3D
   world files left out; a data manifest used only when the signed hash vouches for it and every path
   stays inside; a staged file with other bytes refused and no ready mark written; a stop leaving the
   app's folder as it was and the next attempt continuing; the move at start whole and finished after a
   crash; a file changed after its check not moved in; a release of files only counted as installed),
   src/updater/smaller_tests.rs (the signed manifest's parts handed on; the plan fetching only what
   changed and the program alone, or no program when the fingerprints match; the download staging the
   files then the update APK, an update APK that is not the signed one refused, an update APK without
   its files never offered; Android handed the update APK's own hash; a release of files only handing
   Android nothing; the offer naming the real size), scripts/tests/program-fingerprint.test.js (equal
   across a version bump and a changed page file, different for a source, a compiled-in data file, the
   phone build, a dependency's version); since the review of 2026-11-29 also a smaller route that cannot be fetched falling back to the whole APK, nothing planned on mobile data that waits for Wi-Fi, an update APK without its signed hash refused, the wait doubling, the move all or nothing, older staged files dropped, and a nearly whole smaller update taking the whole APK; since the second look that day, a release of files only moving in only after a fresh read of its hold and dropped once held, a start undoing a half-done move before it drops a broken folder, a dropped connection retried rather than sent to the whole APK, and a release of files only marked as read for its hold when it arrives. Only a phone shows the update APK installing over the full one
   and the files moving in at its first start.

   **Holding back a bad release. BUILT 2026-11-29, waiting on the phone and on a first real use.**
   Android cannot roll an app back, and phones now install updates by themselves, so the project
   needed a stop flag: a way to mark a published release "held" so no app installs it, by itself or
   offered, until a fix is out. Approved by the operator on 2026-11-28 with the other improvements.
   - *Where the flag lives, and why there:* a small signed file on the held release itself,
     `release-hold.json` (`{"kind":"hos-release-hold-v1","version":"0.X.Y","held":true,"reason":"...",
     "issued_at":<seconds>}`) with `release-hold.json.sig.json` beside it: the release keys' hybrid
     signature (Ed25519 and Dilithium3, both must verify), the same keys and scheme as the signed
     release manifest ([crates/humanity-protocol/src/release_hold.rs](../../crates/humanity-protocol/src/release_hold.rs)).
     So nobody without the release keys can forge one to hold back a good release (a file that does
     not check out holds nothing, and is logged), and neither the manifest nor the hold can pass for
     the other (each names its kind; `deny_unknown_fields` on the hold). A statement found on another
     release than the one it names says nothing about it. A field in the release manifest itself was
     weighed and passed over: the manifest is signed when the release ships, and changing it later
     would mean re-signing and replacing the file every app already checked, where a separate statement
     adds one small file and leaves the release's record as it was.
   - *Not dropped by a mirror:* every app remembers each statement it has checked (config.json
     `update_holds`), so a later release list without the file (a mirror that dropped it) un-holds
     nothing; only a NEWER signed statement (a later `issued_at`, the lift for a release held by
     mistake) changes it. A release whose hold is listed but not read yet, or could not be read, waits
     (neither offered nor downloaded nor installed) until it is read. The list's holds are read once an
     hour whatever the updater is doing (offering, downloading, waiting to install), and each release's
     hold is read AGAIN at its fixed address on the release (`hold::read_release`, not through the
     list) right before every download, every hand-off to Android and every swap of the desktop's exe
     (`hold::gate`): held, the step stops; unreadable, the step waits and is tried again (a hand-off
     after a minute, the wait doubling up to an hour while it stays unreadable,
     `app_update.hold_unreadable`), and what was downloaded is kept: a finished phone download stays
     waiting rather than being discarded (only a hold actually read and saved discards it), and the
     desktop's checked download goes back to its partial file, so the next attempt only checks it
     again. Before that review of 2026-11-29 the holds were read
     only with the release list, which is read only while nothing is offered or waiting, so a phone
     that downloaded a release before its hold could install it by itself after. Holds are kept for
     every release, older ones included, so the desktop's version picker never installs a held one.
     The app reads the hold from the release on GitHub; when the project's own servers serve releases (the next approved improvement,
     "download from our own servers"), the app must keep reading the hold and the signed manifest from
     GitHub as well as from the mirror, a hold from either counting, since a mirror copies a release
     once, when it is published, and a hold comes later. What no file can stop, said plainly: someone
     controlling every place an app reads withholding a hold from an app that never saw it.
   - *What an app does* (src/updater/hold.rs): passes the held release over as if unpublished (the
     newest release not held is offered, the fix once it is out); deletes, on a phone, whatever it
     downloaded of it, and throws away a download of it under way when it ends; never hands it to
     Android, by itself or asked; never downloads it through Try again or the desktop's version picker
     (which lists it as held); and the line says "v0.X.Y was held back by the HumanityOS project, so it
     will not be installed: <why>" (`app_update.held`, `held_no_reason` when no reason was given), with
     Close; Settings > Updates says it whatever the line's Close. *Limit:* a desktop's exe already
     swapped in before the hold was read stays swapped (the picker installs an earlier version); a
     rollback of that swap is a later rung.
   - *Setting it, GUI-first:* Settings > Updates, "Hold back a release", shown only on the computer
     that holds the release key (`release-signing-key.enc` beside the source), and never at a phone's
     layout (`device::phone()`, the phone preview included; it still fits a narrow window, its words
     wrapping and its boxes taking the width given, held by the phone sweep's
     `settings_release_hold_form` scene; since 2026-11-29, when the sweep counted the form's faults on
     Settings > Updates only on the computer that has the key): the version (picked
     from the release list or typed), one line saying why, the key's passphrase in a hidden box (typed
     each time, taken out of the form the moment the job starts, the form's copy zeroed and the box's
     undo history dropped, since egui keeps plain-text snapshots for undo even in a password box;
     never saved; copies made while it was typed are out of reach), **Hold back**
     or **Lift the hold**. It signs on a thread, checks the statement against the build's own release
     keys, and uploads both files with `gh release upload --clobber`. Underneath: `HumanityOS
     --hold-release <version> [--lift] [--reason ...]` and `just hold-release` / `just lift-hold`.
     The step to take when a bad release ships is in [docs/ai/release.md](../ai/release.md), "When a
     bad release ships".
   - *Tests:* crates/humanity-protocol/src/release_hold_tests.rs (a hold checks out only with the
     release keys; a signed release manifest cannot pass for a hold; what a hold may say),
     src/updater/hold_tests.rs (a held release neither offered nor installed and the line saying why; a
     held version already downloaded never installed; a hold not yet read offering nothing; a forged
     hold holding nothing; a hold remembered through a list without it, kept across a restart, and freed
     only by a later signed lift; the latest statement counting; since the review of 2026-11-29, through the real flow, a hold published after the download stopping the install by itself, a hold unreadable at the hand-off waiting a minute, the holds read hourly while a version waits, the desktop never downloading a release held meanwhile, and the version picker never installing a held older release; since the second look of 2026-11-29, an unreadable hold never deleting a finished download, the hand-off's wait doubling while the hold stays unreadable, and the desktop keeping its checked download when the hold cannot be read before the swap), src/gui/phone_path_tests.rs (the form never drawn at a phone's layout with the key present, the sweep the same whether the machine running it has the key or not, the form alone fitting a phone's width at no fault), src/gui/widgets/secret_field_tests.rs (the box's undo history forgotten), src/release_update.rs (the statement
     signed with the release key unlocked by the passphrase typed, a wrong passphrase signing nothing).
     Only a phone shows the line on a real held release.

   **The rest of the approved list, planned whole (2026-11-29).** The operator, approving the list:
   "Yeah, let's start with 1, 2 and 5 first. Then we want the rest." Smaller downloads, resuming and
   the signed hold were 1, 2 and 5; these are the rest, each built as a rung of the whole plan below.
   The rules every rung keeps: the signed release manifest is the only authority over bytes (a host,
   GitHub included, is trusted for nothing), a hold is read afresh before every download and every
   install, a person's own Download or Install always goes ahead whatever a by-itself rule says, and
   every choice is kept with the settings (config.json) and drawn from data where it is a list.
   - *Only while charging. BUILT 2026-11-29.* Settings > Updates, **Only while charging** (off by
     default: a phone on the charger every night would wait a day at most, but the default protects
     people by updating soon, the operator's 2026-11-28 rule, and a person who wants to save battery
     opts in). With it on, a download by itself starts only while the device is charging, asks again
     every 8 MiB as it asks about mobile data, stops cleanly when the charger comes out (its part kept,
     fetch.rs, so it continues on the charger), and an install by itself waits for the charger too.
     The phone asks Android (`UpdateInstall.charging`: plugged in, from the sticky battery broadcast;
     unknown counts as not charging, as unknown counts as metered). A desktop asks its operating
     system (`updater::power`): Windows' `GetSystemPowerStatus`, Linux's `/sys/class/power_supply`; a
     computer that reports no battery is on mains power, so it always counts as charging, and the
     setting says so on that computer. macOS is not read yet, said plainly on the setting there.
   - *How often. BUILT 2026-11-29.* Settings > Updates, **How often**, under "Look for updates":
     the choices are data (`data/updater/check_every.json`: each an id, its seconds, its words and
     hint by key), not a list in code; the default is hourly, as before. Each choice says what it
     means: the app looks when it starts and then every so often while it runs (or only when it
     starts). The hold is still read every hour while a version is offered, downloading or waiting
     (`HOLD_READ_EVERY`), whatever the choice: the check's interval decides how soon an update is
     found, never how soon a hold is obeyed.
   - *What's new. BUILT 2026-11-29.* After an update installs, the first start of the new version
     says "Updated to v..." with **What's new**, on a desktop as on a phone, and the release's notes
     open in a window with Close (words by key; the notes drawn as plain text, their links not
     followed). The notes are kept when the update is downloaded (`whats-new.json` in the updates
     folder), so the start that shows them needs no network. They are the SIGNED notes when the
     release's signed manifest lists `release-notes.md` (`just sign-release` saves the release's notes
     beside the binaries and the manifest lists them like any artifact, so a changed page on GitHub
     changes nothing the app shows), else the release's own notes from GitHub's list, and the window
     says which. At most 64 KiB is kept.
   - *Our own servers. BUILT 2026-11-29.* The big files (a desktop's program, the phone's whole
     APK) come from GitHub first and, when GitHub's download host fails (refused, unreachable, an
     outage), from the project's own server, which already copies each release's files
     (`humanity-mirror-release`, docs/ai/release.md). The servers are data
     (`data/updater/mirrors.json`, each with its address pattern), so another server is a line there.
     One part file serves every host (fetch.rs `to_part_from`): a download stopped on one continues on
     the next. WHY THIS ORDER: GitHub's CDN is free and fast worldwide, and the project's one server
     is a single machine on a small budget, so it carries what GitHub cannot; trust plays no part in
     the order, since every byte is checked against the signed manifest. What stays on GitHub alone,
     said plainly: the release list, the signed manifest and the hold (a mirror copies a release once,
     when it is published, and a hold comes later, so a mirror's word on a hold would be stale), the
     files of a smaller update and the update APK (the mirror keeps archives and whole programs, not
     single files). A network that cannot reach GitHub at all therefore cannot update; the release
     list and the hold from our own servers is a later rung (the server would publish both).
   - *The desktop. BUILT 2026-11-29.* BUG-430 fixed: a desktop's update also brings the files that
     changed (`data_sync` against the desktop's own folder, the 3D world's files included), staged and
     moved in at the next start before anything reads them, as on the phone, never into a source
     tree's folder or one reached through a link (the data refresh's own rule). Only files that changed
     between the running release and the new one are fetched (both releases' signed data manifests),
     so a folder that never held a file is not filled by an update. **Install by itself** is the
     desktop's default too (the operator, 2026-11-28: "I feel like auto-update should be default on to
     protect users."): a new version found is downloaded, checked and put in place by itself, and it
     starts the next time HumanityOS opens; the line says so and offers Restart now. WHY NO RESTART BY
     ITSELF: the swap never touches the running app, so the only unsafe moment would be a restart, and
     a desktop gives no signal as clear as a phone's "the person left the app" (a program running in
     the background would come back to the front by itself); the next start is always a safe moment. A developer's
     build (an exe in a source tree's `target` folder, or a data folder in a source tree) never updates
     by itself. The desktop's download by itself is retried with the doubling wait when it stops,
     an unreadable hold before the swap included (its checked download kept).
   - *The desktop, hardened. BUILT 2026-11-29* (the critic's third and fourth looks at the batch):
     - **A hold read after the swap still wins.** The exe a swap replaced is kept beside the new one
       (`HumanityOS.exe.old `), and the copies the new version's files replaced
       (`updates/replaced-<version>/`), until the next update replaces them (not only until a first
       hold read came back clear, the fourth look: a hold published later could not roll back). A hold
       that arrives while the swapped version waits to start puts the old exe back
       (`desktop::undo_swap`) and drops the files staged for it; a hold found on the version already
       running puts it aside and the version before it back in its place (`desktop::roll_back`), its
       files at the next start before anything reads them (data_sync.rs `put_back_marked`), and the
       line says so with Restart. A hold this app read before and kept is obeyed at start: the held
       version's files are not moved in (`commit_at_start`) and the app restarts at once into the
       version before it. So a held version never runs on, as long as the version before it is still
       kept: it is, until the next update. Restart to apply shows only while the version waiting may be
       installed.
     - **Against what the folder holds, not the running release** (the fourth and fifth looks). A
       desktop keeps a record of what its folder holds (`updates/data-held.json`, data_sync.rs `Held`):
       the files of the release a fresh install came with (named at its first start, read from that
       release's data manifest on the release host at the first update) and the hash of every file an
       update wrote since. A file whose bytes match the record is untouched; any other bytes are the
       person's. Planned against it, a sync that was skipped is caught up at the next update, and
       nothing the updater wrote is ever called the person's edit. That data manifest is read without
       its release's signed manifest (many releases carry none): it only decides how a differing file is
       treated, never which bytes are installed, which every file's check against the TARGET release's
       signed manifest decides. A release whose data manifest is not there (never published) is asked
       for once and never again: its install's files that no update wrote are then replaced with a copy
       kept, so nothing is lost and nothing waits for ever (the fifth look: the sync waited for that
       manifest for ever, and every download by itself waited minutes each start). A file the folder
       does not have is fetched, whether the release adds it or the install never had it (a bare
       program), unless an update wrote it there before (then the person removed it).
     - **A move and a put back converge from any interruption, and one copy of the app moves at a
       time** (the fifth and sixth looks). Until every file is in, a move is all or nothing (a rename that
       fails puts every file back, and a moved file the person changed since stays, its earlier copy
       kept); once every file is in, a moved mark is written and the move is only ever finished from
       then on, never undone (a re-run once undid a finished move whose folder had stayed, and every file
       went with it). What a move changes is written down before any copy moves, each later step looks at
       what is already done, the record is written before the staging folder goes, and that folder goes
       last (a removal that fails is logged, and the next start finishes). A put back takes each file by
       what is still to do (a file whose kept copy is gone is back already, never taken for an edit),
       keeps any file the person edited after the move in `kept-edits/v<version>-put-back/`, and is
       finished at any start but the held version's own (no update plans while it is pending). Every
       disk operation of both goes through one place, so data_sync_tests.rs `every_interruption_converges`
       (and since the seventh look `an_undo_meeting_the_persons_edit_converges` and
       `every_roll_back_converges`) stops them after each operation in turn (a crash; one operation failing alone, as a file held open
       does; and that with a crash inside the undo it causes) and checks the next start: no file lost,
       the record matching the folder, every edit of the person's in place or kept. A start holds the
       system's file lock on the updates folder for its whole move, so a second copy of the app waits.
     - **One staging folder at a time, folders removed whole, and the sweep runs the real start** (the
       seventh look). Before a release is staged, every other staging folder that only waits is
       discarded, and a folder whose move has begun makes staging wait for the next start, which
       finishes it (data_sync.rs `make_room`): two folders once interacted, an older finished move
       undoing a newer one. Whether a move has begun is said by marks, never guessed from the files: a
       moving mark is written before the first file leaves its place and goes only when an undo has put
       every file back (a move stopped between a file going aside and the staged copy taking its place
       left every staged file there, and read as a folder that only waits), a moved mark once every
       file is in, and a dropping mark (`data_sync::begun`). A folder is removed by one
       rename to a `trash-` name, then deleted; what a stop leaves of the trash is deleted at the next
       start and never read (`discard_folder`, `remove_trash`), because removing a folder file by file
       stopped at a file held open and left a ready mark without its moved mark. Once an undo meets a
       moved file the person changed, it writes the dropping mark before anything else, keeps the copy
       that file replaced in `kept-edits/v<version>-undone/`, and drops the folder, so the move is never
       done again over the edit. What a move replaced is written
       down per release and gone on from by any later move of it (a second move of a release, its world
       files left out of the first download, is rolled back with the first); a put back removes that
       record before its folder, so copies left by a removal that failed are never taken for a new
       move's, and it first finishes a move of the held version that had begun, so no copy is ever
       beside its place when files go back. Desktop and phone run one start sequence (data_sync.rs
       `start`: the trash, a held version's put back, the record, the commit), and every start in the
       sweep is that one. The sweep also removes folders part-way (a failed removal deletes every file
       but the ready mark), edits a file after a crash so the undo meets it, rolls back from every state
       a failed start leaves, runs the phone's path through its files-only gate, and tries to make a
       second staging folder. The lesson: a fault sweep proves only the states its fixture can reach.
       The sixth look's sweep stopped operations before they ran, used one staging folder, and ran a
       different start sequence from the real one, and every failure the seventh look found sat exactly
       where those assumptions broke. Each check of the sweep was seen to fail with its fix taken out.
       (That look also removed the stop "nothing moves while a put back is pending", reasoning that
       nothing else is staged then; the eighth look refuted that, below, and the stop is back.)
     - **The states the seventh look's sweep never built** (the eighth look, 2026-11-30). Its
       fixture had one caller staging at a time, every staged file present, nothing staged before a
       roll back's mark, records whose bytes always survived, and no discard on a phone; the eighth
       look found a failure in each. Fixed, each with a test that builds the state and drives the real
       start through it, stopped after each operation in turn (data_sync_tests.rs, after "the states the
       seventh look's sweep never built"):
       - The files left out of an update go to the release that left them out, or to the version that
         runs next when that is newer (`Updater::left_out_target`; during the update's download they
         went to the running version, whose staging discarded the update's own files). Making room never
         discards a newer release's waiting folder (`make_room` refuses), and the note of files left out
         goes only once they are staged (`room_is_never_made_over_a_newer_release`,
         `a_sync_for_an_older_release_never_touches_a_newer_ones_files`,
         `the_files_left_out_go_to_the_release_that_left_them_out`).
       - A desktop's ready mark names what the updates had written into the folder when its plan was
         made (`Ready::planned_against`, a hash of the record's `files`); a roll back's put back since
         then changes that, and the start drops those files and says so on the line, the next update
         bringing them. Nothing moves while a put back is pending, and no copies are removed while its
         mark is there (`a_newer_release_staged_before_a_roll_back_never_moves_in`,
         `no_copies_go_while_a_put_back_is_marked`). Before, a fixed release downloading while the held
         one was rolled back moved in over the files put back, and with the put back stopped part-way its
         move removed the copies the put back still needed.
       - Staging takes turns: a staging lock (`data-stage.lock`) is held from making room to the ready
         mark, and the ready mark is written under the move lock, only on a folder whose move has not
         begun and that still holds every file it lists. A ready folder whose move has not begun and that
         is missing a staged file (or holds one that differs) is broken, and is dropped with nothing to
         undo (`two_stagings_at_once_leave_one_whole_folder`,
         `the_ready_mark_never_lands_on_a_folder_a_start_took`,
         `a_ready_folder_missing_a_staged_file_is_never_moved_in`). Before, a missing staged file counted
         as moved by an earlier start and was written down as the release's while its place kept older
         bytes.
       - Every record is written beside its place, its bytes synced, renamed, and (on the phone) its
         folder synced; the put-back mark is JSON, so one cut short never reads as another version; a kept
         copy is synced before its rename (`every_record_write_is_synced_before_its_rename`). A record
         that is there and cannot be read (now only damage from outside can do that) is never taken for
         none: the updater stops there, removes nothing, and the line says so; a record of what the folder
         holds that cannot be read is replaced by a fresh one, so later updates keep the person's files as
         copies (`a_record_cut_short_stops_and_loses_nothing`). ACCEPTED: such a stop lasts until the
         install is replaced from the Download page (files stop moving; the program still updates), since
         a record damaged from outside cannot be trusted to say what to undo. Measured 2026-11-30 on the
         development PC's system drive (Windows 10), a whole-record write of 2 KB took 0.8 to 0.9 ms plain
         and 2.9 to 4.0 ms synced; a phone's update writes about five records (the ready mark and the gate
         mark at staging; the moving and moved marks, and the release of files only, at the start), so
         15 to 20 ms per update here, never per file. Not measured on a phone, whose flash syncs more
         slowly; at a few tens of milliseconds a sync it stays well under a second per update, so every
         record is synced on both.
       - A copy waiting beside a place before a move begins is older than the move, and is kept in
         `kept-edits/v<version>-before/` before the move begins, never taken for what the move replaced
         (`a_copy_beside_a_place_from_before_the_move_is_kept`). Before, the move overwrote the file in the
         place.
       - The phone's discard of a held release removes its staging folder by the same rename to the trash
         as every removal, and leaves a folder whose move began for the next start to undo
         (`data_sync::discard_staging`; `a_held_phone_release_discarded_mid_move_converges`). The desktop's
         undo of a swap uses it too.
       - The minor one (an undo that left an edited added file in place removed the moving mark) now
         leads to a ready folder missing a staged file, which is dropped; its convergence is checked
         (`an_undo_meeting_an_edited_added_file_converges`; not red before, since the move then finished
         around the edit, an outcome the test also accepts).
       The lesson, the same as the seventh look's and still the one that recurs: list the states the
       fixture cannot build (another caller, a file gone, an earlier stage of another release, lost bytes,
       another entry point) before trusting a sweep, and build each.
     - **Files never hold the program back.** The changed files come one by one from GitHub's raw file
       host; when that host cannot serve them, or serves bytes that are not the signed ones, or a release
       changes more than 2,000 of them, they come from the release's data archive
       (`HumanityOS-data-<tag>.tar.gz`, from GitHub's release host, then our server), read as it
       downloads, each file checked against the signed data manifest as it is unpacked and only the
       files wanted kept; a link or any entry kind an update never writes is refused, and a long-name or
       pax entry over 64 KiB, or not UTF-8, ends that archive unread. One host's bad bytes are that host
       failing, never a refusal of the release (the fourth look: a mirror serving the wrong archive
       blocked the program's update for good). When no route can, a download by itself tries again
       later, three times for a release, counted across starts (`updates/data-files-tries.txt`), and
       then the program updates anyway; the line says its files stayed as they were
       (`app_update.ready_desktop_files_skipped`), and the next update catches them up.
     - **A refusal is final, never "the connection dropped".** The signed manifest is read and checked
       before the program downloads: one that does not check out, or does not list this computer's
       program, costs no download. Program bytes that are not the signed ones (from every host) and a
       swap that failed (its checked download kept, so Try again downloads nothing) each stop with
       their own words and are not tried again by itself. Only a dropped connection, files that could
       not come, and the charger are.
     - **A person's edits stay.** A file the person edited that the release changes gets the new
       version, and the person's copy is kept in `kept-edits/v<version>/` beside the data folder; the
       line says how many and where, once. One the release does not change is left alone. When the
       manifest of the release the record names cannot be read, nothing is replaced blind: the files
       wait. An install whose files drifted under the old updates is not repaired by an update (BUG-430
       says why): a fresh install cures it.
     - **A server is trusted for nothing.** Every download stops at the size the signed record (or the
       release's list) names; every request gives up on a host that does not connect within 30 s or
       goes silent for 60 s (ureq has no read timeout of its own); a server in data/updater/mirrors.json
       on this computer or a private network is refused, judged by the address the WHATWG URL parser
       reads (`127.1` is loopback to it; ureq 3 sends by `http::Uri`, which reads no other server:
       src/net/http.rs's tests), with the special-purpose ranges besides (benchmarking,
       reserved, multicast, documentation, and the IPv6 prefixes that lead to IPv4: NAT64, 6to4, Teredo,
       IPv4-compatible), and How often cannot be set under an hour. Where a NAME leads
       is not checked: a public-looking name whose DNS answer is this computer passes. That is no hole
       in what is installed (every byte is checked against the signed record); the check only limits
       what a hostile local edit of the file can make the app contact.
     - **Never through a link, never in a rig.** The move into the folder checks every folder on the
       way to every file, and the whole move stops at a link (a rig's data folder is a junction into
       the checkout). A boot a script started to check one exe (every rig and `just launch-bg` set
       `HUMANITY_NO_HANDOFF`, held by scripts/tests/rig-boot.test.js) never updates by itself. A data
       or assets folder a person moved to another drive behind a link (or a folder inside one) is no
       developer's build (the fourth look: Settings called it one): its program updates by itself, its
       files are left as they are, asked up front so nothing is staged for a move a link would refuse
       (the fifth look), and Settings and the update line say so (`app_update.files_left_alone`).
     - **A large first download asks first** (the operator, 2026-11-29: "Sure, Let's go with 2."). A
       bare program holds only what it unpacks itself, so its first update would otherwise fetch the
       whole world by itself (about 557 MB in v0.1576.0). Files the install's own release listed that
       the folder never had are counted apart from a release's changes (desktop.rs `plan`
       `never_had`); when together they come to more than `data/updater/large_download.json`'s
       `ask_above_bytes` (100 MiB), an update leaves them out (`updates/data-left-out.json`) and the
       update line asks once, on its own row with their size: "Download the world's files, 557 MB?",
       Download and Not now. The program and every other file update by themselves whatever is
       answered. Download keeps a yes (config.json `update_world_files`), fetches them now, each checked
       against that release's signed record, staged for the next start, and every later update brings
       such files like any other; Not now is kept too, the line asks again only when a newer release
       comes, and Settings, Updates always offers them with their size and count.
     - **Only while charging stops the desktop's download too** when the charger comes out (its part
       kept), asked at least every second and every megabyte, files read past in the data archive
       included, and a stop stops every host (the fourth look: the archive route went on unasked); on
       Linux only the computer's own supplies count (a wireless mouse's battery once made a tower read
       as on battery).
     - **Stacking on a narrow desktop pane is intended.** Settings' label-and-control rows
       (`settings_row`) stack below about 460 points (the label column's 200 and a control's 260), and
       the Widgets section's two columns (`widgets::columns_or_stacked`) below 600, on a desktop too, not
       only on a phone: a pane that narrow cannot show them side by side without cutting one off. (Form
       rows stack at 300 points on a phone and 200 on a desktop, BUG-432's follow-up.)
   - *Settings on a phone. BUILT 2026-11-29.* BUG-432 fixed: egui's grid (Settings > Graphics' choice
     grids) took the width first and remembered it from frame to frame, 1,383 points on a 412-point
     phone; then each row wider than the room widened every row after it. Grids now wrap
     (`widgets::fitted_grid`), settings and form rows stack on a phone's width, long words wrap, and
     the Widgets section stacks; Settings is laid out within the phone, and the phone sweep's total
     fell from 372 faults to 237.

3. **A3, a free Limited Distribution registration before 2027**, so the operator's phone (and up to
   50 authorized devices, per Google's guide) keeps installing without the advanced flow when
   developer verification reaches everyone. Needs the operator's own Google account.
4. **A4, chat while the app is closed. BUILT 2026-11-20, waiting on the phone.** Android stops an app
   that is not on the screen, and its connection with it. Settings, Notifications, **Stay connected
   while HumanityOS is closed** (phone only, OFF by default; its hint says a notification stays in the
   bar and it uses some battery) starts a foreground service, `ChatService`
   (`android/java/`, `src/notifications/stay_connected.rs`), that keeps the app's process and its own
   connection alive; turning it on asks Android to allow notices (Android 13 and later), and Settings
   says when Android blocks them or refused the service. It is started while the app is on the
   screen (at launch, or the moment it is turned on), since Android 12 and later refuse a foreground
   service started from the background. The service's type is `specialUse` with its reason in the
   manifest: `dataSync` stops after 6 hours a day on Android 15, and `remoteMessaging` is described
   as moving messages between a person's own devices. `stopWithTask`: swiping the app away in the
   recent-apps list closes it, notification and all. Until 2026-12-04 it did not (BUG-463): winit
   0.30 never ends the app's loop on Android's onDestroy and android-activity holds Android's main
   thread until that loop ends, so the process stayed, frozen but still connected, and an open soon
   after hung on the H logo; now the frame loop asks Android whether the activity is going for good,
   saves, and the process ends (`src/engine/app_lifecycle.rs`, `src/android.rs`), and the manifest
   lists every configuration change so none re-creates the activity. **Back by itself after a
   restart or an update** (2026-12-04, BUG-462): a broadcast receiver, `Boot`, for BOOT_COMPLETED
   and MY_PACKAGE_REPLACED, declared disabled and turned on by the app exactly while the switch is
   on, loads the library and starts the service and the connection with no window
   (`src/engine/connection_only.rs`: the engine booted with no GPU, the hidden window's tick on a
   thread), only when the identity opens without the person ("Remember on this device"); the
   windowed app takes over in the same process when the person opens it. Android allows it: an app
   targeting Android 12 or later may start a foreground service from the background when it
   "receives the ACTION_BOOT_COMPLETED, ACTION_LOCKED_BOOT_COMPLETED, or ACTION_MY_PACKAGE_REPLACED
   intent action in a broadcast receiver", and Android 15's list of types
   a BOOT_COMPLETED receiver may not start (dataSync, camera, mediaPlayback, phoneCall,
   mediaProjection, microphone) does not include `specialUse` (developer.android.com, the
   background-start restrictions and the Android 15 behaviour changes, read 2026-12-04; quoted in
   `Boot.java`). Android sends BOOT_COMPLETED only after the phone's first unlock, which Settings
   names as Android's rule. **Notices on a phone** go through the same rule
   as a desktop's (`notifications::decide`): who a message is from by default, the message itself
   only when the person chose "Who it is from and the message". On the locked screen of a phone
   with a screen lock (a PIN, pattern or password) a notice shows NOTHING (`VISIBILITY_SECRET`;
   Android hides notices only on a secure lock screen, so a phone locked only by a swipe shows
   every notice whole, which the setting's hint says since the second review; corrected
   2026-11-20 after a review: the first build made each
   `VISIBILITY_PRIVATE` with a public version and said a locked screen showed only "Something new
   arrived", but Android shows the private version there unless the phone's own "hide sensitive
   content" setting is on, and by default it is off). Settings, Notifications, **Show a line on the
   locked screen** (off by default) makes it `VISIBILITY_PRIVATE` with that line as the public
   version, and its hint says the line hides the message only where the phone's setting is on.
   Stopping the service right after starting it cannot crash the app (Android kills an app whose
   foreground service ends before `startForeground`): `stop` waits for the foreground, and the
   service stops itself when told before it got there; since the second review every start owes
   a new `startForeground` and a stop marks the service gone as it stops it, both under one lock,
   so off, on, off quickly never stops the new instance early. A tap opens the app (not yet
   the conversation). Not yet: a wake lock (with the screen off Android may pause the app between
   packets; an arriving message wakes it), opening the conversation from a tap. Free.

   **Staying connected: the foreground service and UnifiedPush (compared 2026-11-20, from
   developer.android.com's foreground service types, its Android 15 behaviour changes and its
   notification permission pages, read that day).** The operator, 2026-11-20: "Whichever one you
   believe is best." A FOREGROUND SERVICE first: the app keeps its own connection to its own server,
   so it needs no other app, no third party learns when a message arrives, and messages stay sealed
   end to end; the price is the notification Android requires for as long as it runs, and the battery
   a held connection costs. UNIFIEDPUSH can come later as a battery-saving choice: a distributor app
   the person installs (ntfy, for example) holds one connection for every app that uses it and wakes
   ours when the relay posts to it, so ours can stop between messages; but it needs that second app
   and a push server (the distributor's or the person's own) that sees when messages arrive, and the
   relay would need to post to it. Google's push service (FCM) is not used: it needs Google's code in
   the app and Google's servers in the path.
5. **A5, the 3D world on a phone**: Vulkan, ASTC textures, the lighter settings above, measured on the
   OnePlus 9 Pro. Free.
6. **A6, F-Droid**, after a person reads its Inclusion Policy (Claude may not read f-droid.org).
7. **Google Play only if chosen later**: 25 USD once, an ID check, a 14-day closed test with 12
   testers for a personal account, no self-updating, and no downloaded native code, so a Play build
   could not download the separate AI runtime ("AI is optional" puts that runtime in its own download).

### iPhone and iPad

1. **I1, an iOS build and a Simulator run in CI** on GitHub's free macOS runners: proves the code
   compiles and starts on iOS. Free.
2. **Needs money: everything that reaches a device beyond the developer's own for 7 days** (99 USD a
   year). An individual's iOS build must leave out the virtual currency wallet (guideline 3.1.5(i):
   "developers enrolled as an organization" only), may not download code that changes what the app
   does (2.5.2, so no downloaded AI runtime), and push notifications need the paid membership. A
   nonprofit legal entity that sells nothing could get the fee waived; an individual cannot.

### The web app

Live on every device with a browser, free. It keeps mirroring the native app. A store listing of the
PWA is possible in the Microsoft Store and in Google Play (as a Trusted Web Activity) but not in
Apple's App Store, which rejects a "repackaged website".

## Free with today's cheap hardware, and what needs money

The operator's split: what we can do now, free, on the hardware we have, and what needs money.

| Work | Free, with today's cheap hardware | Needs money |
|---|---|---|
| Windows builds | Yes (GitHub runners, his PC) | |
| Windows: no warning at all | Microsoft Store, MSIX, free individual account | |
| Windows: signed direct downloads | SignPath Foundation, once the licence is OSI-approved | Artifact Signing 9.99 USD a month (US/Canada individuals); Certum 69 EUR set; SSL.com 129 USD a year plus a 379 USD YubiKey or a cloud subscription; renewed at least every 460 days |
| macOS builds | Yes (GitHub's free macOS runners) | |
| macOS: no Gatekeeper block | | Apple Developer Program, 99 USD a year |
| Linux builds and downloads | Yes | |
| The server on arm64 (Arm VPSes, Raspberry Pi) | Yes, built and tested on GitHub's free arm64 runners (2026-11-28) | |
| Linux: Flathub | Free, if its reviewers accept the AI disclosure | |
| Android build, APK downloads | Yes (GitHub's Linux runners, his OnePlus 9 Pro to test) | |
| Android: past 2027 without the advanced flow | Limited Distribution registration, free, up to 50 devices | Full distribution 25 USD |
| Android: Google Play | | 25 USD once, plus 12 testers for 14 days |
| iOS: compile and Simulator | Yes (GitHub's free macOS runners) | |
| iOS: any real device beyond the developer's own for 7 days | | 99 USD a year, and a Mac or the 7-day free route for his own devices |
| Web app | Yes, live | |

**What would need millions?** Nothing on this page. Every cost here is between 25 USD once and about
130 USD a year. The things that genuinely need serious money sit outside app distribution (servers
at MMO scale, console development under each console maker's agreements, which were not researched
and may not be public), and belong in their own documents.

## Blockers, named

Per the rule on saying what we will not build and why ("Saying what we will not build, and why" in
`CLAUDE.md`): each limit says whether it is a law, a patent or a platform holder's rule, in the docs
and on the screen where a person meets it (the download page, and the app's own Settings on each build).

| Limit | Kind | Whose |
|---|---|---|
| SmartScreen warns on new or unsigned downloads | Platform holder's rule | Microsoft |
| Smart App Control blocks unsigned apps, no per-app exception | Platform holder's rule | Microsoft |
| Notarization costs 99 USD a year; unnotarized apps need Privacy & Security | Platform holder's rule | Apple |
| No install on other people's iPhones without the paid program | Platform holder's rule | Apple |
| The EU-only alternative routes exist | Law (the EU's Digital Markets Act), as Apple implements it | EU, Apple |
| iOS: a currency wallet only from an organization account | Platform holder's rule | Apple |
| iOS: no downloaded code that changes the app | Platform holder's rule | Apple |
| iOS: push notifications need the paid program | Platform holder's rule | Apple |
| Android: from 2027, unregistered developers' apps need the advanced flow | Platform holder's rule | Google |
| Google Play: no self-updates, no downloaded native code | Platform holder's rule | Google |
| Flathub: AI-generated material may be rejected | Platform holder's rule (a distributor's policy) | Flathub |
| A store listing would very likely trigger age signals from 1 January 2027 | Law (California AB 1043 as amended by AB 1856) | California ([finding](../reference/findings/2026-10-10-california-ab-1043-age-signals.md)) |
| Which video codecs each platform decodes | Patent, and each platform's own decoders | ([finding](../reference/findings/2026-10-17-platform-video-decoders.md)) |

## Questions only the operator can answer

Each with a recommendation, the free routes first.

1. **The Microsoft Store under your own name?** It is free and the only route with no warning at all,
   but an individual account publishes "under your own name", so your legal name would show as the
   publisher, and it needs an ID check with a selfie. *Recommendation:* yes, if you are comfortable
   with your name on it; if not, skip it and rely on W2.
2. **The licence (answered 2026-11-14).** You chose plan B ("Let's do it."): the code is
   AGPL-3.0-or-later, which SignPath's licence rule accepts, so W2 no longer waits on the licence.
3. **Start Android now, app pages first?** *Recommendation:* yes. It is free, it is your phone, and
   rungs A1 and A2 need nothing from anyone else. *Answered 2026-11-14:* "Yeah, I'd like to try it
   on my phone." A1 is built (above). **Make the APK signing key?** Once, with
   `just android-signing-key`: every APK signed with it installs over the last and keeps the app's
   files; a test-signed APK cannot be updated in place. *Recommendation:* yes, before the phone holds
   an identity you care about.
4. **Register a free Limited Distribution account before 2027?** It needs your own Google account
   (creating it is your step). *Recommendation:* yes, once A2 produces an APK, so your phone keeps
   updating without the advanced flow.
5. **iOS: park it, with only the Simulator build in CI?** *Recommendation:* yes. Every device route
   costs 99 USD a year (or needs a nonprofit entity), and you do not have an iPhone.
6. **macOS: an unnotarized download with plain Privacy & Security steps?** *Recommendation:* yes;
   notarization waits for money.
7. **Flathub: try it with an honest AI disclosure, with you writing the manifest and opening the pull
   request yourself?** Flathub forbids an AI agent from opening it. *Recommendation:* yes, once the
   Linux build is solid, accepting that its reviewers may say no.
8. **Store listings wait for the age-signal decision?** *Recommendation:* yes, decide California AB
   1043 first (it starts 1 January 2027), as `docs/PRIORITIES.md` already says, before any listing,
   the Microsoft Store included.
9. **Google Play?** *Recommendation:* not now. The direct APK, F-Droid and the free Limited
   Distribution account cover it without the fee, the ID check or the 12 testers.
