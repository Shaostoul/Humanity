# Platforms: HumanityOS on every device

**Status (2026-12-22).** Working today, free, on every release: the desktop app for Windows, macOS
and Linux; the server for 64-bit Linux on Intel/AMD and Arm; the Android phone app (the app's pages,
not the 3D world), which the operator has used on his OnePlus 9 Pro since 2026-11-22 (v0.1570.0) and
which updates itself; and the web app on anything with a browser. Not built: the 3D world on a phone
(A5), F-Droid (A6), a desktop app for Arm Linux (L3), anything for iPhone and iPad beyond the web
app, any store listing, and any operating-system trust label. The rungs below say what is built and
what is next, platform by platform.

**Code:** the builds are `.github/workflows/build-desktop.yml` and `build-android.yml`
(`android/build-apk.sh`, `android/AndroidManifest.xml`, the Java in `android/java/`). The phone app's
entry is `src/android.rs`; what a device can and cannot do is
`crates/humanity-core/src/platform/device.rs`; the pages without the world are
`src/engine/renderer_slot.rs`, `src/engine/world_prep.rs`, `src/engine/redraw.rs`,
`src/renderer/pages_gpu.rs` and `src/renderer/gpu_choice.rs`. The updater is `src/updater.rs` and
`src/updater/`, the map packs `src/map_packs/`, staying connected `src/notifications/stay_connected.rs`.
The web app is `web/` (`web/shared/manifest.json`, `web/sw.js`). **Data:** `data/updater/`
(`check_every.json`, `mirrors.json`, `large_download.json`), `data/maps/packs.json`.

**Its neighbours:** [updater.md](updater.md) says how the updater works step by step; the rules it
keeps, and why, are here in rung A2. [android/README.md](../../android/README.md) has the install
steps, how the APK is built and each Java class. [mobile-pilot.md](mobile-pilot.md) is what a village
on cheap phones would need, [notifications.md](notifications.md) what a notice says,
[humanityos-linux.md](humanityos-linux.md) HumanityOS as a computer's whole screen.

**The facts** (fees, store rules, quotations) behind every line are in the dated finding
[`2026-11-14-app-distribution-costs.md`](../reference/findings/2026-11-14-app-distribution-costs.md);
where this document and the finding disagree, the finding's sources win.

**The record:** how each phone and updater rung was built, every measurement, the reviews of the updater
one by one, the tests and the crate table of 2026-11-14 are word for word in [the build
record](../history/2026-11-platforms.md), under the names used here (A1, S3a, "The app updates itself"
and the rest).

**Checked against the code 2026-12-22**, when this document was split from its record. Corrected:
Android is built and in use, and an APK signed with the project's key is on each release (the old
text waited for the first CI run and the first phone); the crate versions, and that egui, winit and
the rest moved on (the stack table); the licence already qualifies for free Windows signing (two
tables still waited for it); the Windows download's two shader compiler files are built by our own
workflow from open source (W2); the download page's macOS step no longer works on current macOS (M2);
the updater picks its file by exact name in `desktop_asset_name` (L3); the APK holds twelve Java
classes, not three; a tap on a notice opens its conversation; Attach opens Android's own picker
(the Files page still browses from the app's own folder); Android is asked to allow notices at the
first start, not only when Stay connected is turned on; calls over TLS on port 443 are live on
united-humanity.us; the update line's button says Restart to apply; and the current sizes (the APK is
125 MB, the update APK 53 MB in v0.1595.0).

## One page: every device and every store (2027-01-01)

The operator, 1 January 2027: "I guess we should also look into making HOS playable on web and on all devices. I think we're
missing iOS and what?" and "What apps stores should we get on and what do we have to do to actually get on then? Google, Apple,
Steam? GoG? Something else?" **A plan; nothing here is built yet, and no store gets anything before the operator says so (the looks
come first).** What the stores ask, with sources: [the finding of 1 January 2027](../reference/findings/2027-01-01-app-and-game-stores.md).

**What works where today**

| Device | Chat, pages and tools | The 3D world |
|---|---|---|
| Windows, Mac, Linux (Intel or AMD) | yes, the app | yes |
| Android phone or tablet | yes, the app | no (A5) |
| iPhone, iPad | yes, as the web app | no, and no app |
| Any browser | yes, the web app | no: the engine builds for it, but does not start yet |
| Linux on Arm (Raspberry Pi) | the server and the web app; no app (L3) | no |
| Steam Deck | not tried; it runs Linux programs for Intel and AMD | not tried; the game reads no game controller yet |
| VR headset | its browser only | no |
| PlayStation, Xbox, Switch | no | no: each maker wants a contract first, not looked into |

**What is missing, in the order that reaches most people for the least work**

1. **The store edition** (below): one setting of the build, and the same program fits every store read.
2. **itch.io and winget.** No cost, no waiting, nothing to build: our own download, listed where people look.
3. **Steam and the Microsoft Store,** with that edition and the one set of pictures.
4. **The 3D world on Android** (A5). Most people have a phone and no gaming PC. Needs the phone's own kind of packed pictures, lighter
   settings, and the world's files fetched the way the desktop now does it.
5. **The 3D world in a browser.** Nothing to install, and the only way to an iPhone without Apple's yearly fee. **Tried on 1 January
   2027:** with two lines added to `Cargo.toml` (naga with `glsl-out`; `wgpu/naga-ir` and `wgpu/fragile-send-sync-non-atomic-wasm` in the
   `wasm` feature) the engine builds for a browser, 18 MB, 5 MB packed, and loads in a second on this PC.
   It stops at once, where it first asks for the time: a browser has no clock of the kind we use, in about 200 of our files. Behind that
   stands only a small scene of boxes (`src/wasm_entry.rs`), not the ship. So what is left: another clock, everything that starts the
   game, the app's pages drawn there, and the world's files fetched as they are needed, all in the 4 GB a browser gives one page.
6. **A game controller and the Steam Deck.** Steam can turn its buttons into keys, so it may be playable before we read one.
7. **The app for Linux on Arm** (L3): our server is already built there, on GitHub's free machines.
8. **iPhone and iPad as an app** (I1, I2): a build that starts costs nothing, reaching anybody costs 99 dollars a year.
9. **VR**, when the game on a flat screen is right. Then consoles, if ever: each maker wants a contract first.

**One store edition, not a second app.** A setting of the build (`store-edition`, off for our own downloads) that leaves out:

- "Check a coin" and the money page's coin part (`src/gui/pages/coin_check.rs`, `money.rs`);
- tips and any link to paying elsewhere (Donate says "see our website" in words, without a link, where a store allows even that);
- our own updater and the AI programs the app can fetch: the store updates the app. The updater already has one place that says "never
  by itself" (`src/updater/desktop.rs`);
- the Install buttons for other people's programs on the Apps page.

It gets the whole package, so it has no note of missing files and fetches nothing: the small first download already works that way.
There is no wallet to leave out any more: it left the app itself the same day ([wallet.md](wallet.md)). The 24 words stay: they are
who somebody is. What an AI made is one text, `docs/reference/ai-made.md` (planned), used for every
store's form. A page that is left out says so in a line, with whose rule it is.

**Store by store**

| Store | Cost | Ready | Missing | Only the operator can | From yes to live |
|---|---|---|---|---|---|
| itch.io | free | the download, tips allowed | page, pictures, AI tag | account; ask for a larger size limit | days |
| winget | free | a download at a fixed address, its checksum | a small text file for each release, which a script can write | agree to Microsoft's form on GitHub | days |
| Steam | 100 US dollars, once | a game, block, report, rules | store edition, pictures, a film, the AI form, handing over builds | legal name, ID, bank, tax form, paying | about 2 months: up to 30 days for tax, 21 days after paying, 2 weeks "coming soon" in them |
| Microsoft Store | free | block, report, rules, privacy page | store edition, a package of their kind (MSIX), pictures, their yes on the 24 words | ID and a selfie; the name is shown | weeks |
| Google Play | 25 US dollars, once | the phone app, block, report, deleting one's account | store edition, terms accepted before the first message, the reason for staying connected | ID, 12 testers for 14 days; name and country are shown | about 1 month |
| Apple | 99 US dollars a year | the web app | the app itself, a filter for what people post | joining; the name is shown | not before the app exists |
| Epic | 100 US dollars | | store edition; play together across stores; its rules could not be read | account, tax, paying | after Steam |
| GOG | not found | | a nearly finished game; they choose | writing to them | when the game is nearly finished |
| Flathub | free | the source is open | a build wholly from source; a packaging file and a request no AI wrote; the languages a machine translated | writing and answering that request by hand | when somebody wants to do it by hand |
| F-Droid | free | | a person reads its rules first (A6) | reading them | |
| Meta Quest | not found | | VR | | not now |

**One set for all stores.** Made once, at the largest size any store asks, and cut down from there by a script: a main picture with the
name and one without, eight screenshots of the real game and pages at 1920 by 1080 or more, one film of 30 to 60 seconds, one
text of 80 characters, one of 300 and one long, in our own words file so that they can be translated. They show only what the
newest release really looks like, so they come after the looks.

**What was built for the phone and the desktop should have** (the operator, the same day: "I guess the lesson here is we need to
consider things on mobile that might benefit our desktop application. We want to maximize performance and quality.")

| Built for the phone | On the desktop today | Worth doing? |
|---|---|---|
| Files fetched one by one, a small first download | yes, since 1 January 2027 | done |
| Pages drawn only when something changes (`src/engine/redraw.rs`) | no: every frame, also while somebody only reads | **yes, first:** a quiet and cool PC while on the pages, and more of it free for other programs |
| Asking first on a connection paid by the amount | on Windows, for the game's world and the new packs; not for updates | yes, small |
| Updates of only what changed in the program itself (S6) | not built on either | yes, for both at once |
| Weak graphics chips get the pages and a plain reason | yes | done |
| Codes read with the camera | no | later: a laptop has a camera too |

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
| Windows | Free open-source code signing (SignPath Foundation; the licence qualifies since 2026-11-14) for direct downloads; the Microsoft Store's free MSIX route for a download with no warning at all | Artifact Signing from 9.99 USD a month; certificates from 69 EUR (Certum's open-source set) to 129 USD a year plus key storage (SSL.com) |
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

The versions are those in `Cargo.toml` on 2026-12-22. The table as it stood on 2026-11-14, before the
Android build, is in [the record](../history/2026-11-platforms.md).

| Piece | What we use | Android | iOS (not built) | Notes |
|---|---|---|---|---|
| Windowing | winit 0.30 | yes, on `android-activity`'s NativeActivity | yes | On Android the engine's library is the `cdylib` with `android_main` in `src/android.rs`; `suspended` and a later `resumed` drop and rebuild the surface (`src/engine/app_lifecycle.rs`) |
| GPU | wgpu 30 | Vulkan, then OpenGL ES 3.0 | Metal | wgpu's README calls Vulkan and Metal "First Class Support" |
| GUI | egui 0.38 through egui-winit and egui-wgpu (no eframe) | yes | through winit | The pages are laid out only in the part of the window that nothing covers (`src/gui/visible_area.rs`); typing goes through a real text connection (`src/gui/text_input.rs`), since winit 0.30 passes on neither |
| Audio | kira 0.12 on cpal 0.18 | AAudio, Android 8.0 (API 26) and later | CoreAudio | The microphone needs a permission prompt on both |
| Camera (scanning codes) | Android's Camera2 through one Java class, quircs to read the QR | yes, asked for when Scan is tapped | not built (AVFoundation, a later rung) | The desktop has no camera reader and says so. Why Camera2 and quircs: [the scan](../reference/research/2026-12-08-qr-scanning/) |
| Key storage | keyring 4 | our own code over Android's key store (rung A1) | Keychain | keyring has no Android backend and stays out of the phone build: its in-memory stand-in would forget the key |
| Clipboard | arboard 3 | **no** (its platform code excludes Android) | **no** | A picture paste needs the platform's clipboard through JNI or UIKit; words still copy and paste inside egui |
| Tray icon | tray-icon 0.28 | **no** (Windows, macOS, Linux, FreeBSD) | **no** | Left out of the Android build |
| TLS | rustls on aws-lc-rs, with the compiled-in Mozilla roots | the same | the same | One TLS for every Rust connection on every platform, offering the hybrid post-quantum key exchange first ([cryptography.md](../reference/cryptography.md), the Transport row; [why](../reference/research/2026-12-06-pq-tls/)) |
| Database | rusqlite, bundled SQLite | yes | yes | Bundled C source compiles with the NDK and Xcode |
| Starting other programs | `std::process::Command` | an app may start only its own code | not allowed | The Apps page says why on a phone; the other screens that start a program still need their notice (A1, still to do) |
| Files | `data/` and `assets/` as loose folders beside the exe | files inside an APK are not a normal folder | the app bundle is readable | The APK carries the pages' files, and the first start of each version copies them into the app's folder. The 3D world's files are a later download (A5) |

## The phone's GPU against the game renderer

The operator's phone (OnePlus's spec page): Snapdragon 888, Adreno 660, 12 GB LPDDR5, shipped with
Android 11.

- **Device limits.** The 3D world asks for wgpu's standard limits (`src/renderer/gpu_choice.rs`),
  which wgpu documents as "a reasonable set of limits if they are targeting only desktop and modern
  mobile devices". Buffer size follows the adapter, and the star catalogue already trims itself to the
  device's limit. So the world's device should be creatable on a recent phone; only running it proves
  it. The pages need far less: they open on wgpu's light limits, or through OpenGL ES, on a chip short
  of these ("Weak phones' graphics" in rung A1).
- **Optional features are already optional.** Indirect drawing, timestamp queries and BC block
  compression are requested only when the adapter offers them, so a phone without them does not
  fail to start.
- **Textures.** BC (the desktop block compression) is a desktop format; phone GPUs use ASTC and ETC2.
  Without BC the garment textures fall back to uncompressed, which costs video memory a phone shares
  with everything else. A mobile tier needs an ASTC path.
- **Heat and battery.** A phone holds its top speed for minutes, not hours. The 3D world on a phone
  needs its own lighter settings (resolution scale, shadow distance, vegetation density, cloud
  quality), stated in words per the graphics-settings rule ([`graphics-settings.md`](graphics-settings.md)).
  The app pages on a phone redraw only when something changes, and a phone starts without the world's
  renderer at all (rung A1).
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
   (below); the Store's policies are in the stores' finding of 1 January 2027.
2. **W2, free signing for direct downloads.** Nothing is waiting on the licence any more (the code is
   AGPL-3.0-or-later, OSI-approved, since 2026-11-14): apply to SignPath Foundation, add the signing
   step to the release workflow (it signs builds made in CI from the repository), publish the "Code
   signing policy" page it requires (team roles, the privacy line), turn on multi-factor sign-in for
   every member, and approve each release by hand. First ask SignPath two things. Do the two DXC DLLs
   in the Windows download (`dxcompiler.dll`, `dxil.dll`), which our own workflow has built from their
   open source since 2026-11-21 ([`build-dxc.yml`](../../.github/workflows/build-dxc.yml),
   [the finding](../reference/findings/2026-11-21-dxc-redistribution.md)), fit its "No proprietary code"
   rule? And do the CC0 data and the CC BY-SA docs in the download count as "components" under its
   "OSI-approved ... for all components" rule
   ([`2026-11-14-licence-change.md`](../reference/findings/2026-11-14-licence-change.md))?
3. **W3, the download page says what each state means.** Built 2026-12-22 (`web/pages/download.html`, the
   Windows steps): "Run anyway", why the warning appears, and that Smart App Control blocks the program with
   no way past. What changes once signing lands is written then.

### macOS

1. **M1, a proper app bundle.** CI ships a bare executable today; a `.app` bundle with an icon and an
   Info.plist is what macOS users expect. Free.
2. **M2, the Privacy & Security steps on the download page**, in plain words, with the reason (an
   Apple rule, the notarization fee). Free. **Built 2026-12-22**, as numbered steps on the Mac's own card:
   `download.mac_step_extract`, `mac_step_open` and `mac_step_allow` (data/i18n/en.json); not tried on a Mac.
3. **Needs money: notarization** (99 USD a year).

### Linux

1. **L1, the direct download.** Exists (`HumanityOS-linux-x64`, built on Ubuntu 22.04). Free. The
   headless SERVER is built for both kinds of 64-bit Linux machine: `HumanityOS-relay-linux-x64` and
   `HumanityOS-relay-linux-arm64` (an Arm VPS, a Raspberry Pi 3, 4, 5 or Zero 2 W on Raspberry Pi OS
   (64-bit)). One job on GitHub's free `ubuntu-22.04` and `ubuntu-22.04-arm` runners builds them and
   runs the relay's test battery on each processor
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
   desktop updater takes `HumanityOS-linux-x64` on every Linux (`src/updater.rs`,
   `desktop_asset_name`) and would need an arm64 branch; the release mirror counts a fixed set of
   platform files (`scripts/vps/humanity-mirror-release`) and the download page offers one Linux
   build; and on a Pi the 3D world must say plainly that this computer cannot run it and open on the
   app pages, as the phone does (the hardware-notice rule). Until then a Pi runs the server and the
   website in its own browser.
5. **HumanityOS as the whole screen of a Linux computer** (a "HumanityOS" choice on the sign-in
   screen, then an installer image, then HumanityOS as the compositor; never a distribution of its
   own): [humanityos-linux.md](humanityos-linux.md), planned 2026-12-16.

### Android (the operator's phone first)

#### A1, the app pages on a phone

**Built 2026-11-14 and in use on the operator's OnePlus 9 Pro since 2026-11-22.** The pages (chat,
Settings and the rest) run on the phone; the 3D world does not yet (A5).

- **The build** ([build-android.yml](../../.github/workflows/build-android.yml),
  [android/build-apk.sh](../../android/build-apk.sh)): the engine's own library compiled for
  `aarch64-linux-android` as a `cdylib` (so desktop builds never link one), packaged by Google's SDK
  tools on GitHub's free runner. No Gradle and no Android libraries: a hand-written NativeActivity
  manifest and twelve small Java classes. Why these tools and not cargo-apk or xbuild:
  [research/2026-11-14-android-build-tools](../reference/research/2026-11-14-android-build-tools/README.md).
- **The entry** ([src/android.rs](../../src/android.rs)): `android_main` points HOME and TMPDIR at the
  app's private folder before anything runs, so the storage root, the logs and the encrypted identity
  live there; storage is always the per-user mode on a phone. It writes the data compiled into the
  app, copies the page files the APK carries once per version (the release's files less the 3D world's
  models, textures, planets and sky, and less the map packs, S8 below: `release-files.js --phone-list`),
  and pipes stdout and stderr to logcat.
- **Leaving and coming back** ([app_lifecycle.rs](../../src/engine/app_lifecycle.rs)): `suspended`
  saves and drops the wgpu surface, and a later `resumed` makes a new one on the same window. While
  away the app runs its hidden tick (`engine/event_loop.rs`). When Android ends the activity for good
  (a swipe in the recent-apps list), the app saves and its process ends, so the next open starts fresh
  (BUG-463).
- **What a phone lacks is said on the screen where a person meets it**
  ([device.rs](../../crates/humanity-core/src/platform/device.rs), words under `device.*`): the 3D
  world (Play's Enter button becomes the notice, and every way in lands on Play), launching programs
  (the Apps page), and calls or scanning once Android was told never to allow the microphone or the
  camera. tray-icon, arboard and keyring are left out of the phone build in `Cargo.toml`.
- **Remembering the key** (operator, 2026-11-20: "We should add that."): Settings, Unlock on App
  Launch works through Android's key store. The rules:
  - The key store holds keys, not secrets, so each of the desktop's two modes keeps the same 32 bytes
    (the seed for Remember on this device, the device key for Quick PIN) sealed with AES-256-GCM by a
    key made inside the key store that cannot be copied out: StrongBox first, else the phone's secure
    hardware, else software. Settings says which, and tells a phone without secure hardware that its
    passphrase is the safer choice. The sealed 68 bytes live in the app's folder.
  - Every switch between the modes goes through one function that forgets the other mode's secret
    (BUG-335).
  - The key is usable only while the phone is unlocked, on Android 9 and later with a screen lock;
    Settings says whether this phone's key carries the rule. The Quick PIN is checked by HumanityOS,
    not by Android, and its words say so.
  - Nothing of the app's folder goes into a backup or a device-to-device transfer. A remembered file
    this phone's key store has no key for reads as not remembered.
  - The plaintext copies are wiped on both sides of JNI, and a Java stack trace goes to the log, never
    the screen.

  Code: `crates/humanity-core/src/platform/key_wrap.rs` (tested on a PC),
  `android/java/.../KeyStoreBridge.java`, `platform/android_jni.rs`. The row in
  [cryptography.md](../reference/cryptography.md), "Remembering the key on a phone".
- **The Java in the APK**: small classes under `android/java/`, for what only Java can ask Android.
  `build-apk.sh` compiles them with the runner's `javac` and the SDK's `d8` into `classes.dex`. Every
  call Rust makes into them is checked against their source by `platform::android_java`'s test, and the
  manifest by `tests/android_manifest_lint.rs`. Each class is described in
  [android/README.md](../../android/README.md), "The Java in the APK".
- **Touch**: egui lays the pages out at the phone's own scale (about 412 points wide on the
  operator's phone), and every control is at least the theme's `touch_target` high (44 points,
  Theme > Buttons and sizes). Rows that put a label beside a control stack on a phone's width, grids wrap
  (`widgets::fitted_grid`), words with a button or a count at the right edge wrap in the room left of it
  (`widgets::words_beside`), a frame or a switch in a wrapping row starts a new line where it does not fit
  (`widgets::wrap_before`), and no page may be laid out wider than the phone (BUG-432).
  `HUMANITY_PHONE_PREVIEW=1` shows a desktop the phone's view.
- **A pages-only start** ([renderer_slot.rs](../../src/engine/renderer_slot.rs),
  [pages_gpu.rs](../../src/renderer/pages_gpu.rs)): a phone makes only the device and the window's
  surface, which is all egui needs. The 3D world's renderer, the star sky and the planet surfaces are
  built the first time the world is entered, which on a phone is never. A stray reach for the world in
  a pages-only run is logged by its source line (`[PagesOnly] world touched from ...`) and fails
  `just verify-phone-start`. Measured 2026-11-20: 947 ms from window to first frame, against
  18,588 ms with the world built first.
- **The desktop starts pages-first too** ([world_prep.rs](../../src/engine/world_prep.rs),
  [world_build.rs](../../src/renderer/world_build.rs)). The operator, verbatim, 2026-11-20: "Can we
  skip building the 3D world's graphics immediately? Could we draw it out over several seconds to get
  people in chat faster?", and on the default: "I figure the all at start could be an option, but I'd
  like to default to having to press play from now on. That way we can test non-game stuff faster."
  - Settings > Graphics > Prepare the 3D world has three choices: **only when I press Play** (the
    default), **in the background after start**, and **at start, before the pages** (the old order).
  - The world's renderer is built off the frame: `Renderer::build_world_detached` needs the device
    and the surface's format and size, never the surface, so a worker thread builds it while the pages
    keep drawing, and the frame installs it (`adopt_surface`). The frame's share of that has a 2 ms
    budget, timed every frame.
  - Beside the pages the build is polite (his standing rule: gradual, never a burst): its threads run
    one step below normal priority, the cloud volumes go to the graphics card a 64 MiB slab at a time
    with a pause between, and it begins a second after the first frame. A build someone waits for
    (Play) runs at normal priority. Its threads keep off the first core, which the frame needs
    (`world_build::build_thread`), and the star sky makes its graphics memory only once the renderer's
    pipelines are compiled (`world_build::compiles_running`), because wgpu makes all GPU memory under
    one lock (BUG-338).
  - Play before the world is ready keeps the page and shows a card: the step under way in words, a
    bar, and "Stay on the pages". The world opens by itself when ready; the window never freezes on
    it. The dev autopilot's entry answers once the world has loaded, so every rig waits for the world
    itself.
  - `just verify-phone-start` fails a page frame before Play whose longest stretch passes 100 ms,
    long gaps past 5% of the frames while the world is built, and any one of them past 300 ms. The
    log's `[WorldPrep]` lines name the stretch. The measurements behind these limits (on this PC, the
    first page frame at 914 ms against 8,814 ms in the old order) are in the record.
- **Drawing only on change** ([redraw.rs](../../src/engine/redraw.rs)): on a phone a frame is drawn
  for input, for egui's own requests (animations, spinners, a page's timer, from any thread), when the
  network brings something the pages show (the sockets are read four times a second without drawing,
  as the hidden window does), for a dev request, and every frame while a call is ringing or voice is
  live (BUG-455). Otherwise the event loop sleeps. A page that moves by itself must ask for its frames
  (the chat's typing marks, the Music page while music plays, chat videos, pictures finished in the
  background). The Dev, Maps and Watch pages draw on purpose while open. The menu's RGB colour cycle
  holds still on a phone, since it had asked for every frame. The log's `[Redraw]` line says what asked,
  and `HUMANITY_REDRAW_ALWAYS=1` keeps a preview drawing every frame, for the comparison.
- **Weak phones' graphics** (the village pilot's gap C9, [mobile-pilot.md](mobile-pilot.md)): every
  adapter offered is ranked ([gpu_choice.rs](../../src/renderer/gpu_choice.rs)) and the first whose
  device starts draws the pages. The standard limits are used where the chip has them, else wgpu's
  light limits (WebGL2's, all egui needs). On Android and Linux a second pass through OpenGL (ES 3.0 or
  later) runs only after Vulkan offered nothing that worked, so a phone that works on Vulkan never has a
  GL surface made on its window. A desktop that lands on the light limits or a software renderer starts
  pages-only, and Play says why (`device.world_3d_graphics`). When nothing can draw at all, Android's own
  dialog ([no_gpu.rs](../../src/engine/no_gpu.rs), `android/java/.../NoGpu.java`) says what the app
  needs, what this phone offered and why each fell short, and what works instead: the website chat in
  the phone's browser, with a button that opens it.
- **Calls in the phone app** (gap C3): every way into a call (the person card's Call, a direct
  message's menu, the incoming call's Accept, a voice room's join) goes through one gate
  ([call_gate.rs](../../src/gui/pages/chat/call_gate.rs)). The manifest declares `RECORD_AUDIO`, which
  asks nothing at install. The gate's card first says why the microphone is needed, then Allow shows
  Android's own question (`android/java/.../Microphone.java`,
  [mic_access.rs](../../src/gui/pages/chat/mic_access.rs)), and the call starts by itself once allowed.
  A NativeActivity is not told the answer, so the gate looks when the window's focus comes back. Not
  allowed: Ask again. Refused for good (Android stops asking): the card says how to allow it in
  Android's settings, with a button that opens them, and what works meanwhile (the website chat).
  *Known limits:* cpal opens AAudio with its default input preset and usage, so the phone's own echo
  cancelling for calls is not asked for and the other person's voice comes from the loudspeaker at
  media volume; earphones avoid the echo. Setting the preset needs either cpal to expose it or a
  capture written on the NDK's AAudio directly, the next rung if a phone shows it matters. Calls
  themselves: [calls-and-voice-rooms.md](calls-and-voice-rooms.md).
- **Scanning a code** (gaps C6 (b) and C11 (c)): the manifest declares `CAMERA` (asking nothing at
  install) and `android.hardware.camera` as not required, so a phone without a camera still installs
  the app. Scan beside My code, and "Scan the code from my other device" in the first run, open the
  scanner ([src/gui/scan/](../../src/gui/scan/mod.rs)), which asks for the camera the way the call gate
  asks for the microphone. Refused for good, the device notice (`Capability::ScanCodes`) has a button
  to Android's settings; the code's link pasted always works. `android/java/.../Camera.java` runs the
  back camera through Camera2 and hands over only the brightness plane when asked; quircs reads it on
  its own thread. The camera stops when the scanner closes and when the app leaves the screen, and
  nothing is saved or sent. Video in calls would need more of this layer: the front camera and a
  switch, steady colour frames (or a `Surface` handed to MediaCodec), a size and rate agreed with the
  call, and an encoder.
- **Calls on phone networks**: a phone carrier often puts many phones behind one shared address
  (carrier-grade NAT), which stops two phones reaching each other directly. That does not stop our
  calls: by default (Private) a call or voice room connects only through the server's own forwarder
  ([call-forwarder.md](../admin/call-forwarder.md), `src/relay/call_forwarder.rs`), each phone sending
  to the server's UDP port 3478 and hearing back on the same path; Direct adds direct paths but keeps
  the forwarder, so it falls back to the server by itself. A network that blocks UDP, or lets only web
  traffic out, is reached over TURN over TLS on port 443 after three seconds of silence over UDP
  (`src/relay/call_stream.rs`, `src/net/turn_stream.rs`), and a line says the call goes through the
  server over a web connection. When nothing gets through, the line names the network, not the server's
  setup. Port 443 is live on united-humanity.us since 2026-12-09; any other server needs the steps in
  [call-forwarder.md](../admin/call-forwarder.md), "Calls over TLS on port 443". Why this shape:
  [2026-12-08-calls-over-443](../reference/research/2026-12-08-calls-over-443/README.md).
- **The keyboard** (BUG-461): NativeActivity hands the app key presses only, so swipe typing, picked
  suggestions, voice typing and the keyboard's emoji (committed text, which no key press carries) need
  a real editor. `android/java/.../TextInput.java` gives the keyboard one: an invisible view whose
  `onCreateInputConnection` is Android's own `BaseInputConnection` over a copy of the box, reporting
  each change. `src/gui/text_input.rs` turns each step into egui events and keeps the copy in step with
  the box. Secret boxes ask for a password keyboard with no suggestions and no learning. GameActivity
  was compared and rejected: it brings 17 libraries to merge by hand without Gradle, and winit 0.30.13
  drops its text events anyway.

**Not yet recorded on a phone** (tests on a PC and in CI hold each of them): the camera scan, a weak
phone's graphics, swipe typing and emoji after BUG-461, the reopen after BUG-463, and repeated calls
after BUG-455 to BUG-458. `docs/PRIORITIES.md` plans one session with the phone on USB for them.

**Still to do in A1:** the network wakes a waiting phone by a four-times-a-second tick rather than by
the socket itself (a socket thread waking the loop would let it sleep longer); Attach opens Android's
own picker, but the app's own file browser (the Files page) still starts in the app's folder; and
launching programs is noticed on the Apps page only, not yet on the other screens whose buttons start a
program (`std::process::Command`: the relay control page, Settings, the dev pages, the music controls
and the media player's ffmpeg among them).

#### A2, the APK as a release asset, and an app that updates itself

**Built.** Each release carries `HumanityOS-android-arm64.apk`, signed with the project's own key
(`just android-signing-key` made it: two repository secrets, and an encrypted backup). Only an APK
signed with that key goes on a release; a build without it is named `-test-signed` and stays a workflow
artifact, because a later APK could never install over it.

The website's Download page shows the APK and the walk-through unless this server's list says that the
newest release came without one. The page learns of a release's files only from the server's own `/releases/manifest.json`,
never GitHub's API (BUG-281). united-humanity.us writes it from the files it holds; a server that follows releases writes it
from GitHub's answer every hour (`scripts/relay-follow-releases.sh`, issue 232); with no list the buttons go to GitHub's
newest release. The mirror takes the APK as an optional file (`PHONE_RE` in
`scripts/vps/humanity-mirror-release`), so a release without one mirrors as before. **No native mirror of
that page, by choice:** the desktop app is itself the download, and the phone app is installed from the
phone's own browser. A "send it to my phone" card in the desktop app (a QR code to the download page) is
a possible later step.

The rest of A2 is the updater, for the phone and the desktop alike. [updater.md](updater.md) walks
through it step by step; what follows are the rules it keeps and why.

**The app updates itself.** The phone makes the desktop's own check ([src/updater.rs](../../src/updater.rs)):
the same release feed (GitHub's release list), the same setting (Settings, Updates, **Look for
updates**) and the same timing.
- It offers a release only when it is newer than the one running, not held back, and carries both
  `HumanityOS-android-arm64.apk` and its checksum `HumanityOS-android-arm64.apk.sha256`
  ([src/updater/phone.rs](../../src/updater/phone.rs) `apk_assets`).
- The offer is a line at the bottom of every page (`src/gui/bottom_strip/update_offer.rs`), never a
  window that interrupts, with **Download** and **Not now**. Not now hides that step of the line until
  the next start; Settings still shows it. On a phone the line steps aside while a text box is typed in
  (BUG-424).
- The checksum is read first, the APK is hashed as it arrives in a `.part` file in the app's own
  `files/updates` folder, and it is renamed to `HumanityOS-<version>.apk` only when it matches. A
  mismatch deletes it and the line says so plainly.
- **Install** hands it to Android's installer (`android/java/.../UpdateInstall.java`, a
  PackageInstaller session). Android ends the app to replace it and does not open it again, so the next
  start says "Updated to v0.X" once. A start deletes every update not newer than the running version and
  keeps a newer checked one.
- There is no version picker on a phone: Android does not install an older version over a newer one (a
  platform holder's rule, Google's), and the page says so. The website has no update line, since a page
  it serves is always the newest.

**Install by itself.** Settings, Updates on the phone has **When a new version is found**: **Install by
itself (recommended)**, the default, or **Ask me first** (config.json `update_install`,
`src/updater.rs` `InstallMode`). The operator, 2026-11-28: "What's it going to take to make the phone app
auto-updateable without having to download the apk manually every time?" and, on the default: "I feel
like auto-update should be default on to protect users." Settings' note, always shown whatever the hints
setting, says what the default does.

*Wi-Fi only unless the person chooses otherwise* (the operator, 2026-11-28: "Good call. Default to
install by itself, with the option to auto download on wifi, and for people with unlimited data they can
have it auto-update on mobile data."):
- An install by itself downloads on its own only on an unmetered network (`UpdateInstall.metered`,
  Android's `isActiveNetworkMetered`). It asks again once a minute while an update waits, and every
  8 MiB while it downloads. A download that the phone moves onto mobile data stops cleanly, keeps its
  part, and continues on Wi-Fi (`Refusal::OnMobileData`).
- On mobile data the line offers the update with its size and Download (`app_update.offer_metered`).
- **Also download on mobile data** (off by default; config.json `update_mobile_data`) lets it download
  there too. Its note names the size of the newest release and says it suits an unlimited data plan.
- Before downloading anything on its own, the app fetches the release's signed manifest and checks that
  it lists the APK; a release that does not is not downloaded by itself, and the line offers it, saying
  which (`app_update.offer_unverified`).

*When it installs.* Android ends the app to replace it, so an install by itself waits until the person is
away (`Updater::left_app`): a minute after they left (`AWAY_BEFORE_INSTALL`), or at once when the screen
is off (`UpdateInstall.screenOn`).
- The APK is streamed into Android's session first (`stage`) and handed over (`commit`) only if, asked
  again at that moment, the person is still away, left no words behind, and either has been away a minute
  or the screen is still off; otherwise the session is dropped (`abandon`). Each start drops any session
  an earlier run streamed and never handed over (`UpdateInstall.clear`); one already handed over is left
  alone, because it may be waiting for the person's confirmation.
- "Words behind" means a text box with the keyboard, or words typed and not yet sent or saved anywhere in
  the app, read from each page's own state by one list, `src/gui/drafts.rs`. A test fails when a file
  gains a multi-line text box and is in neither that list nor its list of boxes that hold nothing to
  lose. Server settings being edited while the saved copy is unknown count too (fail safe).
- Not now means not now: that version neither downloads nor installs by itself until the next start.
- With Stay connected on, a notice says just before the hand-off that staying connected stops while it
  updates (`app_update.notice_title`, `notice_body`); rung A4 says how it comes back.
- What no check can close: once handed over, Android's install takes some seconds, and a person who comes
  back during them finds the app closing.
- With Stay connected off (the default) Android often pauses the app before the minute is up, so in
  practice the install by itself is expected to happen when the screen turns off with HumanityOS open. It
  fails safe, and Settings' words say so.

*What Android allows* is in the dated finding,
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

*The installer route* is a PackageInstaller session, for both choices. Not the APK's link opened in the
browser: a person new to tech would have to find the download in the notification shade and tap it, and
the app could not check the file before Android sees it. Not ACTION_VIEW either, which always asks: only
a session can ask for no question. Android's answer comes back as a broadcast (not exported, through the
app's own PendingIntent), and a declined or failed install is said in plain words
(`app_update.declined`, `failed_storage`, `failed_conflict`, `failed_incompatible`, `failed_blocked`,
`failed_invalid`, `install_failed`). HumanityOS is not on Google Play, so the permission's Play policy
does not apply (Play forbids self-updating anyway, Google Play below).

*What protects what (the security model, written down so nobody over-trusts it), now that no person may
see an update before it runs:*
- **Android's same-key rule** (Android's own check, not ours): an update installs over the app only when
  it is signed with the same key as the app installed. It stops a file made by anyone without that key: a
  fake download, a tampered mirror, someone on the network path, whatever its checksum. It does NOT stop
  someone who can sign with the project's key. That key is kept as two of the repository's secrets, which
  the Android workflow signs with, so a takeover of the account that publishes releases (or of the
  repository's secrets, or of the workflow) can publish an APK Android accepts as an update.
- **The checksum** (published by the same workflow beside the APK, which checks it before publishing;
  checked again by the app before Android sees the file): stops a download cut short or damaged on the
  way, and an APK swapped without its checksum. Published by the same account as the APK, it adds nothing
  against that account's takeover.
- **The signed release manifest, read before any install, in both modes** (`phone::vet`): the desktop
  updater's own check, reused, not a second scheme (`humanity_protocol::release_signature`). The
  release's `release-manifest.json`, signed off GitHub with the project's release keys (Ed25519 and
  Dilithium3, both must verify against the keys compiled into the app), is fetched before Install hands
  anything to Android and before anything downloads by itself.
  - When it is of this version and lists the APK, its hash goes to `UpdateInstall.stage`, which hashes the
    bytes as it streams them into Android's session and refuses any others: such a file is deleted, the
    line says it is not the version that was signed for release, and there is no Install
    (`app_update.not_signed_release`).
  - A manifest that does not check out (a signature that does not verify, another version, not a manifest)
    is a refusal too (`release_record_invalid`). Its version is checked before what it lists, so another
    release's real signed pair copied onto a newer one is refused.
  - Only a release with no manifest, or whose signed manifest does not list the APK, is installed by
    asking without a hash, and the line says which and says plainly that then only Android's same-key
    check protects the person (`fallback_unverified`, `offer_unverified`).
  - Once the phone has seen a signed manifest listing the APK (config.json `update_signed_seen`, kept on
    the device), a release without one is suspect: it never downloads or installs by itself, the line
    warns before any asked install (`suspect_unsigned`, `suspect_offer`), and an Install tapped before
    that warning was on the line shows it and hands Android nothing (the orchestrator's call, 2026-11-28;
    the operator may overrule it).
  - Any verdict but "signed" is read again when Install is tapped, and a version missing from the release
    list counts as unreadable, not unsigned. A manifest that cannot be fetched is tried again once a
    minute, an Install waiting too, and nothing installs meanwhile (`check_unreachable`).
  - What it does and does not stop: the manifest records whatever APK is on the release when the manifest
    is made and signed, so it stops an APK swapped on the release, a mirror or the network AFTER that; an
    APK already replaced on the release before the manifest was made is listed and signed along with it.
- **The files of a smaller update, and the update APK** (below): each file is checked against its SHA-256
  in the release's data manifest, whose own SHA-256 the signed manifest names, before it is kept; the
  update APK against its own hash in the signed manifest, and Android is handed only those bytes. Never a
  hash from an unsigned place alone; a mismatch is refused and said (`app_update.file_mismatch`). The same
  limit as the APK's: what was on the release when the manifest was signed is what it vouches for.
- **The update APK's certificate** (S3a below): with no signed manifest, the data manifest inside the
  update APK vouches for the files, once Android's APK verifier has found the update APK signed with the
  installed app's own certificate, the same certificate the whole APK's install already rests on then.
- **HTTPS** to GitHub carries the feed, the checksum, the manifest, the APK and the files.
- **The person's confirmation**: with **Ask me first**, Android asks before every install by an app
  outside Google Play. With **Install by itself**, the default, nobody confirms a release that passes the
  signed check; the person can switch to Ask me first at any time, and Android still asks on Android 11
  and older, while "Install unknown apps" is off (which only the person turns on), and whenever it decides
  to.

**Downloads that continue where they stopped.** Every download, the phone's APK, each of its files and the
desktop's program alike, goes into a `.part` file through one function
([src/updater/fetch.rs](../../src/updater/fetch.rs)), and a later try asks the server only for the rest
(`bytes=<held>-`; GitHub's release host refuses the suffix form with 501, so only the open-ended form is
sent).
- A dropped connection is tried again three times, after 2, 5 and 15 seconds. A download by itself whose
  connection stays down waits a minute, then two, then four, up to an hour while it keeps failing
  (`app_update.offer_interrupted`); one the person asked for stops with Try again, which continues too.
- The SHA-256 covers the whole file, the held bytes included. A continued file that does not match is
  deleted and fetched whole once, since its old bytes may be the fault; a whole one that does not match is
  refused.
- A server that ignores a range answers 200, and the part is started over. A start keeps the part of a
  version newer than the one running. One download runs at a time.
- The desktop reads the release's signed manifest before it downloads, so a release it cannot check costs
  no download, and names its part for the version (`HumanityOS.exe.update-<version>.part`).

**Smaller updates: only what changed.** The operator, approving it on 2026-11-28: "Especially that
smaller downloads. No point in redownloading everything if we only need 1 or 2 things." Measured over the
releases of that month: the program changed in every release, and a median of 12 other files, 10.9 MB,
changed beside it, or 2 to 3 files, 1.1 MB, when the Library did not change. So an update takes the
program and a few files, never the files the device already has. The way is the one game patchers use
(Steam's depots, for one): content-addressed pieces, a signed manifest, and only the pieces whose hash
differs fetched. The sizes on 2026-12-22 (v0.1595.0): the whole APK 125 MB, the update APK 53 MB.
- **S1, the signed release vouches for every file. Built.** `scripts/gen-data-manifest.js` writes each
  file's size and SHA-256, and marks the files only the 3D world reads (`world`) and the data files
  compiled into the program (`compiled_in`, `crates/humanity-core/src/embedded_data.rs`
  `EMBEDDED_KEYS`). `scripts/make-release-manifest.js` lists that data manifest and the update APK in the
  signed release manifest beside the APK, so the release keys vouch for every file's hash, never an
  unsigned place alone. It carries `program` too (S4).
- **S2, only the files that changed. Built.** [src/updater/data_sync.rs](../../src/updater/data_sync.rs):
  - The app reads the data manifest (checked against the signed hash, every path kept inside the app's
    folder) and compares it with the files it holds by size and then SHA-256, read from the disk each time,
    never from a record that could go stale. It fetches only the ones that differ, one at a time, each
    checked against its hash before it is kept, into `updates/data-<version>/files/`. Only when every file
    is in and checked is the folder marked ready.
  - The files take their places at the next start of the program they belong to (`commit_at_start`), before
    anything reads them, ALL OR NOTHING: every file is checked first, the file each replaces is kept beside
    it (`.hos-before-update`), and if any rename fails every file goes back, the ready mark stays for the
    next start, and the line says so once (`app_update.files_unfinished`). A start first finishes or wholly
    undoes a move an earlier start left half done, and a staging folder is never removed while that undo
    could not finish. So a stop halfway leaves the old files with the old program, never a half-written
    file or a mix.
  - A release of files only moves in at a start only if its hold was read, and found clear, within the last
    two hours (`gated.json` beside its files), and never once a hold for it is saved: its files are dropped
    instead. A program release needs no such stamp: Android installs its APK only after the hand-off's own
    read of the hold.
  - Staging a release drops the files of older releases still waiting, since the new release was planned
    against the folder as it is. The plan is made only when a download is really going to happen.
  - The data files compiled into the program are left to its data folder refresh, which keeps a person's
    edits (BUG-163); a phone skips the 3D world's files.
  - Files come from GitHub's raw file host at the release's tag
    (`raw.githubusercontent.com/Shaostoul/Humanity/<tag>/<path>`), which serves text gzipped and answers
    ranges; the hash decides what is kept, so the host is trusted for nothing.
  - **No release may turn a file into a folder, or a folder into a file:** this sync could never move it
    in. `just tag` refuses one (`scripts/check-path-kinds.js`, against every path the release's folders ever
    held; BUG-431), and a change of layout takes a new name.
- **S3, the program alone. Built.** `android/build-apk.sh` also builds
  `HumanityOS-android-arm64-update.apk`, the same APK without its page files (same package, version code
  and key), and the workflow publishes it with its checksum. An installed app fetches the changed files,
  then the update APK (checked against the signed manifest's hash for it), and hands that to Android.
  **The full APK stays the first install's:** a person installing for the first time gets a working app
  with no connection. A thin first install would need a connection and thousands of requests at its first
  start.
- **S3a, the update APK vouches for the files when the release has no signed manifest. Built**
  (BUG-460). `android/build-apk.sh` puts the release's data manifest inside the update APK
  (`assets/data-manifest.json` (inside the APK), the same generator from the same tag). With no signed
  manifest the phone (`data_sync.rs` `Vouch::UpdateApk`):
  - fetches the update APK first, checked against its published checksum; asks Android's own APK verifier
    for its signing certificate and compares it, and the package name, with the installed app's
    (UpdateInstall.java `inspect`: `getPackageArchiveInfo`); and only then reads the manifest out of it,
    plans again from that manifest, and fetches each changed file checked against its hash there;
  - on any other answer deletes the update APK, stages nothing, says why
    (`app_update.update_apk_refused`), and Try again takes the whole APK;
  - installs only by asking, since installing by itself needs the signed hash.

  Why this grants nothing new: the whole-APK route of a release with no signed manifest already trusts
  exactly this certificate, and every file is still checked against a hash that certificate vouches for.
  The raw file host is probed before the update APK is fetched, so a network that filters it falls back to
  the whole APK without the download wasted. A "no signed manifest" answer is asked again when the hourly
  release list shows the release carrying one (`recheck_unsigned`). A release is published only once every
  file is on it (`scripts/publish-release.js`, [release.md](../ai/release.md)).
- **S4, a release of files only installs nothing. Built.** The signed manifest carries `program`, the
  fingerprint of everything the program is made from at the release's tag
  ([scripts/lib/program-fingerprint.js](../../scripts/lib/program-fingerprint.js): build.rs's
  `FINGERPRINT_INPUTS`, the compiled-in data files, `android/`, the toolchain pin and the Android workflow,
  the version bump itself blanked), computed on the signing machine from the tag, never taken from CI. When
  the newest release's value equals the running version's own, the update is its changed files alone: no
  APK, no Android question, and the line says they are used from the next start
  (`app_update.ready_files`). A wrong "equal" could only keep the program a person already has, and the
  definition errs towards "different".
- **S5, the same on the desktop. Built** (BUG-430): "The desktop" under the approved list below.
- **S6, smaller still. NOT BUILT.** A binary delta of the program between consecutive versions (the app
  can read its own installed APK, and Google Play builds the new APK on the phone from the old one and a
  patch, verified by its hash, the same way); and the Library's search index split per document, since it is
  most of a release's changed bytes whenever the Library changes.
- **S7, files from the project's own servers. Part built** ("Our own servers" below): the big files (a
  desktop's program, the phone's whole APK, the desktop's data archive) come from the release mirror at
  united-humanity.us when GitHub fails; the single files of a smaller update still come from GitHub's raw
  file host alone (the mirror keeps archives and whole programs).
- **S8, optional packs. Built** ([mobile-pilot.md](mobile-pilot.md) gap C2 (b); `src/map_packs/`). The
  phone app's APK leaves out the two map packs (`data/maps/packs/*.hmpack`, 82,654,934 bytes).
  `scripts/lib/release-files.js` `OPTIONAL` names them; the phone list leaves them out, and
  `android/build-apk.sh` refuses an APK that carries one. The desktop's download keeps them: its 3D world
  draws the ground around home from them.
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

*Which route an update takes.* The line names what the download really is ("v0.1575.0, 44.2 MB (only what
changed)", `app_update.offer_smaller`), read from the plan, and says "up to" the whole size before the plan
is made. The whole APK is taken instead, and the line says why (`app_update.whole_*`), when:
- the release carries neither part, or the smaller update would be most of the whole APK anyway or more
  than 2,000 files (`data_sync::MAX_FILES`);
- the smaller route cannot be fetched from this network while the release-asset host answers
  (`app_update.smaller_fell_back`), as when a school's, an office's or a country's filter refuses GitHub's
  raw file host. A failed fetch first asks whether the release-asset host answers at all (`reaches`): when
  it does not, the phone is offline or the connection dropped, which is a plain failed download, tried again
  later with its partial files kept;
- a file, the data manifest or the update APK is not the one the signed release names. That update is
  refused and the line says so (`app_update.file_mismatch`), and Try again downloads the whole APK, which is
  checked on its own.

**Holding back a bad release.** Android cannot roll an app back, and phones install updates by themselves,
so the project needs a stop flag: a way to mark a published release "held" so no app installs it, by itself
or offered, until a fix is out.
- *Where the flag lives, and why there:* a small signed file on the held release itself,
  `release-hold.json` (`{"kind":"hos-release-hold-v1","version":"0.X.Y","held":true,"reason":"...",
  "issued_at":<seconds>}`) with `release-hold.json.sig.json` beside it: the release keys' hybrid signature
  (Ed25519 and Dilithium3, both must verify), the same keys and scheme as the signed release manifest
  ([release_hold.rs](../../crates/humanity-protocol/src/release_hold.rs)). So nobody without the release
  keys can forge one to hold back a good release (a file that does not check out holds nothing, and is
  logged), and neither the manifest nor the hold can pass for the other (each names its kind;
  `deny_unknown_fields` on the hold). A statement found on another release than the one it names says
  nothing about it. A field in the release manifest itself was passed over: changing it later would mean
  re-signing and replacing the file every app already checked.
- *Not dropped by a mirror:* every app remembers each statement it has checked (config.json
  `update_holds`), so a later release list without the file un-holds nothing; only a NEWER signed statement
  (a later `issued_at`, the lift for a release held by mistake) changes it.
- *When it is read:* the list's holds once an hour, whatever the updater is doing, and each release's hold
  AGAIN at its fixed address on the release (`hold::read_release`) right before every download, every
  hand-off to Android and every swap of the desktop's program (`hold::gate`). Held, the step stops.
  Unreadable, the step waits and is tried again (after a minute, the wait doubling up to an hour,
  `app_update.hold_unreadable`), and what was downloaded is kept: only a hold actually read and saved
  discards it. A release whose hold is listed but not read yet is neither offered nor downloaded nor
  installed.
- *Where it is read from:* the release on GitHub. If the project's own servers ever serve the release list,
  the app must keep reading the hold and the signed manifest from GitHub as well, a hold from either
  counting, since a mirror copies a release once, when it is published, and a hold comes later. What no file
  can stop, said plainly: someone controlling every place an app reads withholding a hold from an app that
  never saw it.
- *What an app does* ([src/updater/hold.rs](../../src/updater/hold.rs)): passes the held release over as if
  unpublished (the newest release not held is offered, the fix once it is out); deletes, on a phone,
  whatever it downloaded of it; never hands it to Android, by itself or asked; never downloads it through
  Try again or the desktop's version picker (which lists it as held); and the line says "v0.X.Y was held
  back by the HumanityOS project, so it will not be installed: <why>" (`app_update.held`,
  `held_no_reason`). Settings > Updates says it too. A desktop that already swapped the held version in
  goes back to the one before ("The desktop, hardened" below).
- *Setting it, GUI-first:* Settings > Updates, "Hold back a release", shown only on the computer that holds
  the release key (`release-signing-key.enc` beside the source), and never at a phone's layout. The version
  (picked from the release list or typed), one line saying why, the key's passphrase in a hidden box (typed
  each time, never saved; the form's copy is zeroed and the box's undo history dropped when the job
  starts), **Hold back** or **Lift the hold**. It signs on a thread, checks the statement against the
  build's own release keys, and uploads both files with `gh release upload --clobber`. Underneath:
  `HumanityOS --hold-release <version> [--lift] [--reason ...]` and `just hold-release` /
  `just lift-hold`. The step to take when a bad release ships is in [docs/ai/release.md](../ai/release.md),
  "When a bad release ships".

**The rest of the approved list.** The operator, approving the list: "Yeah, let's start with 1, 2 and 5
first. Then we want the rest." Smaller downloads, resuming and the signed hold were 1, 2 and 5; these are
the rest, all built 2026-11-29. The rules every one keeps: the signed release manifest is the only
authority over bytes (a host, GitHub included, is trusted for nothing), a hold is read afresh before every
download and every install, a person's own Download or Install always goes ahead whatever a by-itself rule
says, and every choice is kept with the settings (config.json) and drawn from data where it is a list.
- *Only while charging.* Settings > Updates, off by default: the default protects people by updating soon,
  and a person who wants to save battery opts in. With it on, a download by itself starts only while the
  device is charging, asks again as it downloads, stops cleanly when the charger comes out (its part kept),
  and an install by itself waits for the charger too. The phone asks Android (`UpdateInstall.charging`;
  unknown counts as not charging, as unknown counts as metered). A desktop asks its operating system
  (`updater::power`): Windows' `GetSystemPowerStatus`, Linux's `/sys/class/power_supply`, where only the
  computer's own supplies count, not a wireless mouse's battery. A computer that reports no battery is on
  mains power, so it always counts as charging, and the setting says so there. macOS is not read yet, said
  plainly on the setting.
- *How often.* Settings > Updates, **How often**, under "Look for updates": the choices are data
  (`data/updater/check_every.json`: each an id, its seconds, its words and hint by key), hourly by default
  and never under an hour. The hold is still read every hour while a version is offered, downloading or
  waiting (`HOLD_READ_EVERY`), whatever the choice: the check's interval decides how soon an update is
  found, never how soon a hold is obeyed.
- *What's new.* After an update installs, the first start of the new version says "Updated to v..." with
  **What's new**, and the release's notes open in a window with Close (drawn as plain text, their links not
  followed). They are kept when the update is downloaded (`whats-new.json` in the updates folder), so the
  start that shows them needs no network. They are the SIGNED notes when the release's signed manifest lists
  `release-notes.md` (`just sign-release` saves the release's notes beside the binaries), so a changed page
  on GitHub changes nothing the app shows; else the release's own notes from GitHub's list, and the window
  says which. At most 64 KiB is kept.
- *Our own servers.* The big files (a desktop's program, the phone's whole APK, the desktop's data archive)
  come from GitHub first and, when GitHub's download host fails, from the project's own server, which
  already copies each release's files (`humanity-mirror-release`, [docs/ai/release.md](../ai/release.md)).
  The servers are data (`data/updater/mirrors.json`, each with its address pattern), so another server is a
  line there. One part file serves every host (`to_part_from`), so a download stopped on one continues on
  the next. WHY THIS ORDER: GitHub's CDN is free and fast worldwide, and the project's one server is a
  single machine on a small budget, so it carries what GitHub cannot; trust plays no part in the order,
  since every byte is checked against the signed manifest. What stays on GitHub alone: the release list,
  the signed manifest, the hold, the files of a smaller update and the update APK. A network that cannot
  reach GitHub at all therefore cannot update; the release list and the hold from our own servers is a later
  rung (the server would publish both).
- *The desktop.* A desktop's update also brings the files that changed (`data_sync` against the desktop's
  own folder, the 3D world's files included), staged and moved in at the next start before anything reads
  them, as on the phone, never into a source tree's folder or one reached through a link. **Install by
  itself** is the desktop's default too: a new version found is downloaded, checked and put in place by
  itself, and it starts the next time HumanityOS opens; the line says so and offers Restart to apply. WHY NO
  RESTART BY ITSELF: the swap never touches the running app, so the only unsafe moment would be a restart,
  and a desktop gives no signal as clear as a phone's "the person left the app"; the next start is always a
  safe moment. A developer's build (an exe in a source tree's `target` folder, or a data folder in a source
  tree) never updates by itself.
- *The desktop, hardened.* The rules the desktop's update keeps, most of them learned from eight reviews of
  the first version; the record has each review, what it broke and the test that holds the fix:
  - **A hold read after the swap still wins.** The exe a swap replaced is kept beside the new one
    (`HumanityOS.exe.old`; on Windows, since the program is in two parts, the big part before in `program/` and
    `place.rs`'s record of which one runs: updater.md), and the copies the new version's files replaced (`updates/replaced-<version>/`),
    until the next update replaces them. A hold that arrives while the swapped version waits to start puts
    the old exe back (`desktop::undo_swap`) and drops the files staged for it. A hold found on the version
    already running puts the version before it back in its place (`desktop::roll_back`), its files at the
    next start before anything reads them (`put_back_marked`), and the line says so with Restart. A hold
    this app read before and kept is obeyed at start. Restart to apply shows only while the version waiting
    may be installed.
  - **Against what the folder holds, not the running release.** A desktop keeps a record of what its folder
    holds (`updates/data-held.json`, data_sync.rs `Held`): the files of the release a fresh install came
    with, and the hash of every file an update wrote since. A file whose bytes match the record is
    untouched; any other bytes are the person's. So a sync that was skipped is caught up at the next update,
    and nothing the updater wrote is ever called the person's edit. The data manifest that names a fresh
    install's files is read without a signature, because it only decides how a differing file is treated,
    never which bytes are installed: every file's check against the TARGET release's signed manifest decides
    that. A release whose data manifest is not there is asked for once and never again; its files that no
    update wrote are then replaced with a copy kept. A file the folder does not have is fetched, unless an
    update wrote it there before (then the person removed it).
  - **A person's edits stay.** A file the person edited that the release changes gets the new version, and
    the person's copy is kept in `kept-edits/v<version>/` beside the data folder; the line says how many and
    where, once. One the release does not change is left alone. When the manifest of the release the record
    names cannot be read, nothing is replaced blind: the files wait. An install whose files drifted under
    the updates before 2026-11-29 is not repaired by an update (BUG-430 says why): a fresh install cures it.
  - **A move and a put back converge from any interruption, and one copy of the app moves at a time.** What
    a move changes is written down before any copy moves; each step looks at what is already done; until
    every file is in, a move is all or nothing, and once every file is in, it is only ever finished, never
    undone. Whether a move has begun is said by marks (moving, moved, dropping: `data_sync::begun`), never
    guessed from the files. A put back takes each file by what is still to do, keeps any file the person
    edited after the move in `kept-edits/v<version>-put-back/`, and is finished at any start but the held
    version's own; nothing moves while one is pending. A start holds the system's file lock on the updates
    folder for its whole move, so a second copy of the app waits. Desktop and phone run one start sequence
    (data_sync.rs `start`: the trash, a held version's put back, the record, the commit).
  - **One staging folder at a time, and folders removed whole.** Before a release is staged, every other
    staging folder that only waits is discarded, never a newer release's (`make_room`), and a folder whose
    move has begun makes staging wait for the next start. Staging takes turns (`data-stage.lock`). The ready
    mark is written only on a folder whose move has not begun and that still holds every file it lists; a
    ready folder that is missing a staged file, or holds one that differs, is dropped. A folder is removed by
    one rename to a `trash-` name, then deleted; what a stop leaves of the trash is deleted at the next start
    and never read (`discard_folder`, `remove_trash`). The phone's discard of a held release goes the same
    way (`data_sync::discard_staging`).
  - **A plan is only good for the folder it was made against.** The ready mark names what the updates had
    written into the folder when its plan was made (`Ready::planned_against`); a roll back since then changes
    that, and the start drops those files and says so on the line, the next update bringing them. The files
    an update left out go to the release that left them out, or to the version that runs next when that is
    newer (`Updater::left_out_target`).
  - **Copies that would be lost are kept.** An undo that meets a moved file the person changed keeps the copy
    that file replaced in `kept-edits/v<version>-undone/` and drops the folder, so the move is never done
    again over the edit. A copy waiting beside a place before a move begins is older than the move, and is
    kept in `kept-edits/v<version>-before/`, never taken for what the move replaced.
  - **Every record is written beside its place, its bytes synced, then renamed.** A record that is there and
    cannot be read is never taken for none: the updater stops there, removes nothing, and the line says so.
    ACCEPTED: such a stop lasts until the install is replaced from the Download page (files stop moving; the
    program still updates), since a record damaged from outside cannot be trusted to say what to undo. A
    record of what the folder holds that cannot be read is replaced by a fresh one, so later updates keep the
    person's files as copies.
  - **Files never hold the program back.** The changed files come one by one from GitHub's raw file host;
    when that host cannot serve them, or serves bytes that are not the signed ones, or a release changes more
    than 2,000 of them, they come from the release's data archive (`HumanityOS-data-<tag>.tar.gz`, from
    GitHub's release host, then our server), read as it downloads, each file checked against the signed data
    manifest and only the files wanted kept; a link or any entry kind an update never writes is refused, and
    a long-name or pax entry over 64 KiB, or not UTF-8, ends that archive unread. One host's bad bytes are
    that host failing, never a refusal of the release. When no route can, a download by itself tries again
    later, three times for a release, counted across starts (`updates/data-files-tries.txt`), and then the
    program updates anyway; the line says its files stayed as they were
    (`app_update.ready_desktop_files_skipped`), and the next update catches them up.
  - **A refusal is final, never "the connection dropped".** The signed manifest is read and checked
    before the program downloads: one that does not check out, or does not list this computer's
    program, costs no download. Program bytes that are not the signed ones (from every host) and a
    swap that failed (its checked download kept, so Try again downloads nothing) each stop with
    their own words and are not tried again by itself. Only a dropped connection, files that could
    not come, and the charger are.
  - **A server is trusted for nothing.** Every download stops at the size the signed record (or the
    release's list) names; every request gives up on a host that does not connect within 30 s or goes silent
    for 60 s; and a server in `data/updater/mirrors.json` on this computer or a private network is refused,
    judged by the address the WHATWG URL parser reads, with the special-purpose ranges besides
    (`src/net/http.rs`'s tests). Where a NAME leads is not checked, which is no hole in what is installed:
    every byte is checked against the signed record.
  - **Never through a link, never in a rig.** The move into the folder checks every folder on the way to
    every file, and the whole move stops at a link (a rig's data folder is a junction into the checkout). A
    boot a script started to check one exe (every rig and `just launch-bg` set `HUMANITY_NO_HANDOFF`, held by
    `scripts/tests/rig-boot.test.js`) never updates by itself. A data or assets folder a person moved to
    another drive behind a link is no developer's build: its program updates by itself, its files are left as
    they are, and Settings and the update line say so (`app_update.files_left_alone`).
  - **The game's world comes by itself, beside the updates** (2027-01-01, `src/updater/world_files.rs`;
    [downloadable-packs.md](downloadable-packs.md) section 7). The first download holds the program, the
    pages and the tools, and a note of what is not in it (`updates/data-left-out.json`). From the first
    start the app reads the missing files, packed, out of the release's whole package a stretch at a time,
    puts each in place once its checksum is right, and says on a quiet line how much is left and about how
    long, with Pause. A connection that is paid by the amount is asked about first; Play waits for the last
    file, says so, and then opens the world by itself. An update does the same with files the folder never
    had, when together they come to more than `data/updater/large_download.json`'s `with_an_update_bytes`
    (100 MiB): a program on its own, without its data, lacks all of them. (Until then an update asked
    "Download the world's files, 557 MB?" once: the operator, 2026-11-29.) The choice is kept
    (config.json `update_world_files`: `by_itself`, `paused`, `any_line`).
  - **Only while charging stops the desktop's download too** when the charger comes out (its part kept),
    asked at least every second and every megabyte, whichever host or archive is serving.
  - **Testing this kind of code:** a fault sweep proves only the states its fixture can reach. List the
    states the fixture cannot build (another caller, a file gone, an earlier stage of another release, lost
    bytes, another entry point) before trusting a sweep, and build each. The sweeps are in
    `src/updater/data_sync_tests.rs` (`every_interruption_converges`, `every_roll_back_converges`,
    `an_undo_meeting_the_persons_edit_converges` and the tests after them), and each drives the real start.
- *Settings on a phone and on a narrow desktop pane.* Settings' label-and-control rows (`settings_row`)
  stack below about 460 points and the Widgets section's two columns (`widgets::columns_or_stacked`) below
  600, on a desktop too: a pane that narrow cannot show them side by side without cutting one off. Form rows
  stack at 300 points on a phone and 200 on a desktop.

**Not yet recorded on a phone:** the smaller update since BUG-460, the update APK installing over the full
one and the files moving in at its first start, Android installing by itself without a question, whether
Android stops the app before its minute, a real network dropping and coming back, and a real hold.

#### A3, a free Limited Distribution registration before 2027

It keeps the operator's phone (and up to 50 authorized devices, per Google's guide) installing without the
advanced flow when developer verification reaches everyone. Needs the operator's own Google account.

#### A4, chat while the app is closed

**Built 2026-11-20; notices with it on reached the operator's phone on 2026-12-01.** Android stops an app
that is not on the screen, and its connection with it. Settings, Notifications, **Stay connected while
HumanityOS is closed** (phone only, OFF by default, offered once in the first run; its hint says a
notification stays in the bar and it uses some battery) starts a foreground service, `ChatService`
(`android/java/`, `src/notifications/stay_connected.rs`), that keeps the app's process and its own
connection alive. The rules:
- **It is started while the app is on the screen** (at launch, or the moment it is turned on), since Android
  12 and later refuse a foreground service started from the background. Settings says when Android blocks
  notices or refused the service.
- **Its type is `specialUse`**, with its reason in the manifest: `dataSync` stops after 6 hours a day on
  Android 15, and `remoteMessaging` is described as moving messages between a person's own devices.
- **Swiping the app away in the recent-apps list closes it**, notification and all (`stopWithTask`, and the
  process ends, BUG-463). The manifest lists every configuration change so none re-creates the activity.
- **Back by itself after a restart or an update** (BUG-462): a broadcast receiver, `Boot`, for
  BOOT_COMPLETED and MY_PACKAGE_REPLACED, declared disabled and turned on by the app exactly while the
  switch is on, loads the library and starts the service and the connection with no window
  (`src/engine/connection_only.rs`), only when the identity opens without the person ("Remember on this
  device"); the windowed app takes over in the same process when the person opens it. Android allows it (the
  words are quoted in `Boot.java`). Android sends BOOT_COMPLETED only after the phone's first unlock, which
  Settings names as Android's rule.
- **Notices on a phone go through the same rule as a desktop's** (`notifications::decide`): who a message is
  from by default, the message itself only when the person chose "Who it is from and the message". Android is
  asked to allow notices at the first run's offer and at a later start, whatever Stay connected is set to
  (BUG-447). A tap opens the conversation (`Arrive.java`, [notifications.md](notifications.md) section 13).
- **On the locked screen of a phone with a screen lock** (a PIN, pattern or password) a notice shows NOTHING
  (`VISIBILITY_SECRET`). Android hides notices only on a secure lock screen, so a phone locked only by a
  swipe shows every notice whole, which the setting's hint says. Settings, Notifications, **Show a line on
  the locked screen** (off by default) makes it `VISIBILITY_PRIVATE` with a line as the public version, and
  its hint says the line hides the message only where the phone's own "hide sensitive content" setting is on,
  which by default it is not.
- **Stopping the service right after starting it cannot crash the app** (Android kills an app whose
  foreground service ends before `startForeground`): every start owes a new `startForeground`, and a stop
  waits for it, both under one lock.

Not yet: a wake lock (with the screen off Android may pause the app between packets; an arriving message
wakes it), and the return after a restart or an update seen on a phone. Free.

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

#### A5, the 3D world on a phone

Vulkan, ASTC textures, the lighter settings above, measured on the OnePlus 9 Pro. Free. Not built.

#### A6, F-Droid

After a person reads its Inclusion Policy (Claude may not read f-droid.org). Not started.

#### Google Play, only if chosen later

25 USD once, an ID check, a 14-day closed test with 12 testers for a personal account, no self-updating,
and no downloaded native code, so a Play build could not download the separate AI runtime ("AI is
optional" puts that runtime in its own download).

### iPhone and iPad

1. **I1, an iOS build and a Simulator run in CI** on GitHub's free macOS runners: proves the code
   compiles and starts on iOS. Free.
2. **Needs money: everything that reaches a device beyond the developer's own for 7 days** (99 USD a
   year). An individual's iOS build may not download code that changes what the app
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
| Windows: signed direct downloads | SignPath Foundation (the licence is OSI-approved since 2026-11-14), once it accepts the project | Artifact Signing 9.99 USD a month (US/Canada individuals); Certum 69 EUR set; SSL.com 129 USD a year plus a 379 USD YubiKey or a cloud subscription; renewed at least every 460 days |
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
3. **Start Android now, app pages first?** *Recommendation:* yes. It is free, it is your phone, and rungs
   A1 and A2 need nothing from anyone else. *Answered 2026-11-14:* "Yeah, I'd like to try it on my
   phone." A1 and A2 are built (above), and the APK signing key is made (`just android-signing-key`):
   every APK signed with it installs over the last and keeps the app's files.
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
