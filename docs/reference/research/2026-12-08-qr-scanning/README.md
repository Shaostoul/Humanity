# Scanning a QR code with the phone's camera (researched 2026-12-08)

**Researched 2026-12-08** (Pacific time). Why: the village pilot (docs/design/mobile-pilot.md) needs
two things the phone app could not do without a camera: scanning someone's My code to add them
(gap C6 (b); until now the code was a link the phone's own camera app opened) and scanning the code
that moves an account to a new phone (gap C11 (c); until now: typing 24 words). CLAUDE.md's rules
that apply: "every new tool gets compared before it is adopted", "AI is optional, never required"
(no model, and none is involved below), and the C2 constraint of the pilot: prepaid data, so every
kilobyte of the APK is paid for by someone.

**Labels used here.** **No AI**: every decoder below is classical image processing (thresholding,
finder-pattern search, a perspective transform, Reed-Solomon error correction). None ships or needs a
trained model.

**How this was read.** crates.io's public API for each crate's versions, dates and licence field;
the npm registry for the web options; each crate's README and licence file in the local cargo cache;
MDN's browser compatibility data (`@mdn/browser-compat-data` 8.1.12, built 2026-12-03) and its
BarcodeDetector page (last modified 2026-06-11); Google's Maven repository for CameraX's sizes (a
HEAD request, no download). The four Rust decoders were fetched from crates.io into a scratch
project outside the repo and measured there, on our own codes (below).

## Verdicts

| Question | Chosen | Why, in one line |
|---|---|---|
| Capture on Android | **Camera2**, through one small Java class (`android/java/.../Camera.java`) | part of Android since API 21 (our minimum is 26): zero bytes of library, checked by javac in CI, the same pattern as Microphone.java |
| QR decoder | **quircs 0.10.3** (pure Rust) | read the most of our photographed codes and the most at a 50 degree tilt, adds 59 KB, 13.7 ms a 1280 x 720 frame |
| Website | the browser's own **BarcodeDetector** where it exists; otherwise the page says so | already used by the website's Link this device; costs nothing to download; present in Chrome and Samsung Internet on Android, the pilot's browsers |
| Desktop | **no webcam reader**; the scanner says scanning is on the phone, and takes the link pasted | a webcam library is not cheap enough for an optional path on a device the pilot does not use |

## 1. Capturing frames on Android

| Route | Licence | Size in the APK | Fit |
|---|---|---|---|
| **Camera2** (`android.hardware.camera2`, in the platform) | part of Android | 0 (one Java class of ours, compiled into classes.dex) | API 21 and later; our minimum SDK is 26 (Android 8.0). `ImageReader` in YUV_420_888 hands the brightness plane, all a QR code needs |
| CameraX (`androidx.camera`, Jetpack) | Apache-2.0 | camera-core 1.7.0's AAR is 1,271,357 bytes, camera-camera2 1,348,631, camera-lifecycle 63,703 (Google Maven, 2026-12-08), before its androidx dependencies | needs Gradle or hand-merged AARs and resources; our APK is built with javac and d8 alone (android/build-apk.sh); megabytes for what Camera2 does in one class |
| NDK camera (`ACameraManager`, libcamera2ndk.so, with `AImageReader`) | part of Android | 0 | API 24 and later; no Java, but the `ndk` crate we use has no camera module, so it is hand-written unsafe FFI, and the permission question is Java-only anyway |
| `android.hardware.Camera` (the first camera API) | part of Android | 0 | deprecated since API 21 |
| Another app's scanner (an intent to a barcode app, Google's code scanner in Play services) | varies; Google's is proprietary | 0 | depends on an app the person may not have, or on Google Play services (open source only: CLAUDE.md) |

**Chosen: Camera2.** `Camera.java` opens the back camera into an `ImageReader` at the largest preview
size of 1280 pixels or less, with continuous autofocus and the flashlight available as a light. It
copies the brightness plane only when the Rust side asked for a frame, prefixed by a 12-byte header
(width, height, the turn that stands it upright). It saves nothing and sends nothing; the camera runs
only while the scanner is open.

**What video in calls would need from this layer** (out of scope here): a front camera choice and a
switch, frames at a steady rate in colour (the U and V planes too, or a `Surface` handed to a
hardware encoder rather than bytes through JNI), a size and frame rate negotiated with the call, and
an encoder (H.264 or VP8 through MediaCodec, or a software one). The permission, the card that says
why and the refusal path built here carry over unchanged.

## 2. Decoding the QR code in Rust

| Crate | Version (date) | Licence (as published) | Maintenance | Adds to a release binary | Read on our frames (of 144) | Mean time per 1280 x 720 frame |
|---|---|---|---|---|---|---|
| **quircs** | 0.10.3 (2025-10-20) | "MIT" in Cargo.toml; the licence file is quirc's ISC-style permission notice | port of quirc (C, since 2010); releases 2023, 2024, 2025 | **+59,392 bytes** | **54** | **13.7 ms** |
| rqrr | 0.11.0 (2026-09-02) | "(MIT OR Apache-2.0) AND ISC" | active, many releases | +214,528 bytes | 47 | 42.3 ms |
| rxing | 0.9.4 (2026-11-08) | "Apache-2.0" | active (a port of ZXing) | +802,304 bytes | 50 (0 at 50 degrees) | 11.8 ms |
| bardecoder | 0.5.0 (2023-07-29) | "MIT" | quiet since 2023 | +147,456 bytes | 22 (0 at any tilt) | 33.2 ms |
| zbar (bindings) | n/a | LGPL-2.1, C | old C library | not measured | not measured | not measured |

The licence words that carry the meaning, quirc's (in quircs' LICENSE): "Permission to use, copy,
modify, and/or distribute this software for any purpose". rxing's README: "ZXing is licensed under the
Apache License 2.0". All four Rust crates are permissive and fit the project's AGPL-3.0; zbar was left
out as LGPL C needing a native build for Android.

**How it was measured.** Our two codes, drawn by the code that draws them in the app (widgets/qr.rs:
6 pixels a module, a 4-module quiet zone): My code's add link (53 characters) and the device link
(264 characters, a denser code). Each was "photographed" into a 1280 x 720 frame: at 360 and 220
pixels across, turned 0, 30 and 50 degrees away from the camera (a perspective) and 12 degrees in the
picture, blurred 0, 1, 2 and 3 pixels, in three lights (a room; a dim room with the camera's gain up,
heavy noise; low light without gain, a narrow dark range), with uneven light across the frame. 144
frames, every decoder the same frames. Release builds on an i7-8700K, Windows; the size is the
growth of a small release exe that decodes one frame (160,256 bytes with none).

What the numbers said:
- **quircs** read the most overall and the most at 50 degrees (12 of 48; rqrr 11, rxing and
  bardecoder none), and held up in every light (19, 19, 16 of 48). It was the only one besides rxing to read the sample
  photograph (30 degrees, blurred 2 pixels, dark).
- **rxing** read well when the code faced the camera (31 of 48) but nothing at 50 degrees, and is
  thirteen times quircs' size: 0.8 MB on prepaid data.
- **rqrr** read slightly fewer, three times slower, four times larger.
- **bardecoder** read nothing tilted, and PANICKED on a camera frame in one run ("Image index (1280,
  540) out of bounds (1280, 720)"); it also pulls a second copy of the `image` crate (0.24).
- Halving the frame first did not help quircs (54 again); it helped rxing (58) at a cost.

**Chosen: quircs**, run on its own thread (`qr-read`), a fresh decoder per frame (nothing kept
between frames, so CLAUDE.md's reuse rule has nothing to switch off), on the brightness plane as
Android hands it. Its tests in the repo draw our codes and photograph them the same way
(src/gui/scan/tests.rs).

## 3. The website

| Option | Licence | Download | Fit |
|---|---|---|---|
| **BarcodeDetector** (the browser's own, Shape Detection API) | part of the browser | 0 | MDN data 8.1.12: Chrome on Android 83+, Samsung Internet 13+, Opera on Android, Android WebView 83+; desktop Chrome "Supported on ChromeOS and macOS only"; Firefox no; Safari behind a flag. MDN's page: "Limited availability" |
| jsQR (npm `jsqr`) | Apache-2.0 | 279,741 bytes unpacked | last release 1.4.0 on 2021-04-24: unmaintained five years |
| zxing-wasm | MIT | 3,485,835 bytes unpacked | current (3.1.8, 2026-11-24), but megabytes for every visitor who taps Scan |
| `barcode-detector` (a polyfill on zxing-wasm) | MIT | 264,650 bytes plus zxing-wasm's binary | the same weight, behind the same API |
| quircs built to WebAssembly | (as above) | tens of KB, not measured | a later rung: one decoder for both, if the browsers without BarcodeDetector matter |

**Chosen: BarcodeDetector** where the browser has it (the website's Link this device already used
it), and where it does not, the words say so in place and point at pasting the link into the People
search, which opens the same card. The pilot's phones are Android, whose Chrome and Samsung Internet
have it; an iPhone's browsers do not, and say so.

## 4. The desktop

nokhwa (0.10.11, 2026-05-15, Apache-2.0) is the usual Rust webcam crate. It brings a capture backend
per system (Media Foundation, AVFoundation, V4L2), a macOS camera permission of its own, and a
second camera code path to keep working, for a device the village pilot does not use. Not adopted:
the desktop scanner says, in place, that scanning with a camera is in the phone app and the link the
code holds works when pasted (CLAUDE.md, saying plainly what the hardware cannot do). A later rung
could add it behind the same scanner if desktops want it.

## Sources (read 2026-12-08)

- crates.io API: <https://crates.io/api/v1/crates/quircs>, `/rqrr`, `/rxing`, `/bardecoder`,
  `/nokhwa` (versions, dates, licence fields as quoted above).
- quircs 0.10.3 README and LICENSE (cargo cache); repository <https://github.com/dignifiedquire/quircs>.
- rqrr 0.11.0 LICENSE-ISC, LICENSE-MIT, LICENSE-APACHE; <https://github.com/WanzenBug/rqrr>.
- rxing 0.9.4 README; <https://github.com/rxing-core/rxing>.
- bardecoder 0.5.0 README; <https://github.com/piderman314/bardecoder>.
- npm registry: <https://registry.npmjs.org/jsqr>, `/zxing-wasm`, `/barcode-detector`.
- MDN: <https://developer.mozilla.org/en-US/docs/Web/API/BarcodeDetector> (last modified
  2026-06-11) and `@mdn/browser-compat-data` 8.1.12 (`api.BarcodeDetector`).
- Google Maven: <https://dl.google.com/android/maven2/androidx/camera/camera-core/1.7.0/camera-core-1.7.0.aar>
  and its camera-camera2 and camera-lifecycle siblings (Content-Length).
- Android: `android.hardware.camera2` (API 21), `ImageReader`, `CameraCharacteristics.FLASH_INFO_AVAILABLE`,
  <https://developer.android.com/reference/android/hardware/camera2/package-summary>.
