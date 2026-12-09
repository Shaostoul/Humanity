#!/usr/bin/env bash
# Build the phone app's APK (Android rung A1, 2026-11-14; android/README.md, docs/design/platforms.md).
#
# Runs on GitHub's ubuntu runners, which carry the Android SDK and NDK (ANDROID_HOME and
# ANDROID_NDK_HOME are set there): .github/workflows/build-android.yml. Nothing here downloads an
# SDK; the workflow installs the Rust target and cargo-ndk before calling this.
#
# The route, compared in docs/reference/research/2026-11-14-android-build-tools/README.md:
#   1. cargo-ndk sets up the NDK's compilers and linker for the target and runs
#      `cargo rustc --lib --crate-type cdylib`, so the app's library is built as the shared object
#      NativeActivity loads (libhumanity_engine.so). The desktop's builds never make a cdylib.
#   2. Google's own SDK tools package it: aapt2 makes the APK from android/AndroidManifest.xml and
#      the icon, zip adds the library, zipalign aligns it, apksigner signs it.
#
# Signing: with ANDROID_SIGNING_KEY_B64 and ANDROID_SIGNING_CERT_B64 set (the project's key, kept
# as two repository secrets; `just android-signing-key` makes them), every build is signed with
# that key, so a new APK installs over the last one and keeps the app's files. Without them a key
# is made for this one build and the file is named ...-test-signed.apk: installing a later build
# over it is refused, and uninstalling it deletes the app's files, the identity included.
#
# Usage: android/build-apk.sh [out-dir]     (default: dist)
set -euo pipefail

cd "$(dirname "$0")/.."
OUT="${1:-dist}"
: "${ANDROID_HOME:?ANDROID_HOME is not set (GitHub's ubuntu runners set it)}"
: "${ANDROID_NDK_HOME:?ANDROID_NDK_HOME is not set (GitHub's ubuntu runners set it)}"

MIN_SDK=26          # Android 8.0: AAudio (the sound, through cpal) needs it
TARGET_SDK=35
ABI=arm64-v8a       # every phone of the last several years, the operator's OnePlus 9 Pro included
TRIPLE=aarch64-linux-android
NAME=HumanityOS-android-arm64

# The newest build tools and the newest stable platform the runner has (a beta platform such as
# android-37.2-beta3 has letters after its number and is passed over).
BT="$(ls -d "$ANDROID_HOME"/build-tools/*/ | sort -V | tail -1)"
BT="${BT%/}"
PLATFORM="$(ls -d "$ANDROID_HOME"/platforms/android-*/ | grep -E '/android-[0-9]+/$' | sort -V | tail -1)"
PLATFORM="${PLATFORM%/}"
echo "build tools: $BT"
echo "platform:    $PLATFORM"
echo "NDK:         $ANDROID_NDK_HOME"

# The version: the workspace's (Cargo.toml), and a version code that grows with it, which Android
# needs to install a new APK over an old one: 0.1561.2 is 1561002.
VERSION="$(tr -d '\r' < Cargo.toml | sed -n 's/^version = "\([0-9.]*\)"$/\1/p' | head -1)"
IFS=. read -r V_MAJOR V_MINOR V_PATCH <<<"$VERSION"
CODE=$(( V_MAJOR * 100000000 + V_MINOR * 1000 + V_PATCH ))
echo "version:     $VERSION (code $CODE)"

# 1. The library. 16 KB pages: Android 15 phones may use them, and a library whose segments are
#    aligned to 4 KB does not load there.
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"
cargo ndk -t "$ABI" -P "$MIN_SDK" rustc --lib --release --crate-type cdylib
LIB="target/$TRIPLE/release/libhumanity_engine.so"
test -f "$LIB" || { echo "no $LIB was built" >&2; exit 1; }

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/lib/$ABI" "$WORK/res/mipmap-xxxhdpi" "$OUT"
"$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-strip" --strip-debug -o "$WORK/lib/$ABI/libhumanity_engine.so" "$LIB"
ls -l "$LIB" "$WORK/lib/$ABI/libhumanity_engine.so"

# 2. The app's files for its pages (scripts/lib/release-files.js --phone-list: the release's files
#    less what only the 3D world reads), as APK assets under files/, with their list in files.txt.
#    The first start copies them into the app's own folder (src/android.rs, unpack_apk_files).
mkdir -p "$WORK/assets/files"
node scripts/lib/release-files.js --phone-list > "$WORK/assets/files.txt"
while IFS= read -r rel; do
  [ -n "$rel" ] || continue
  mkdir -p "$WORK/assets/files/$(dirname "$rel")"
  cp "$rel" "$WORK/assets/files/$rel"
done < "$WORK/assets/files.txt"
node scripts/lib/release-files.js --phone-summary
# The map packs are not among them (2026-12-09, docs/design/platforms.md S8): 82.6 MB of the 189.1 MB
# APK at v0.1589.0, fetched instead when the Maps page first needs them (src/map_packs/), each checked
# against data/maps/packs.json, which the APK does carry (release-files.js OPTIONAL).
if grep -q '\.hmpack$' "$WORK/assets/files.txt"; then echo "the APK's files carry a map pack; release-files.js OPTIONAL leaves them out" >&2; exit 1; fi
grep -qx 'data/maps/packs.json' "$WORK/assets/files.txt" || { echo "the APK's files do not carry data/maps/packs.json, the catalog the map packs are checked against" >&2; exit 1; }

# 3. The APK: the manifest, the icon (the window's icon, assets/icon.png) and the files, then the
#    library.
cp assets/icon.png "$WORK/res/mipmap-xxxhdpi/ic_launcher.png"
# The data extraction rules the manifest names (2026-11-20): nothing of the app's folder leaves
# the phone by backup or device-to-device transfer.
mkdir -p "$WORK/res/xml"
cp android/res/xml/*.xml "$WORK/res/xml/"
"$BT/aapt2" compile --dir "$WORK/res" -o "$WORK/res.zip"
"$BT/aapt2" link -o "$WORK/unaligned.apk" \
  -I "$PLATFORM/android.jar" \
  --manifest android/AndroidManifest.xml \
  --min-sdk-version "$MIN_SDK" --target-sdk-version "$TARGET_SDK" \
  --version-code "$CODE" --version-name "$VERSION" \
  -A "$WORK/assets" \
  "$WORK/res.zip"
(cd "$WORK" && zip -q -r unaligned.apk "lib/$ABI/libhumanity_engine.so")

# 3b. The Java (2026-11-20, android/README.md "The Java in the APK"): the few small classes under
#     android/java/ (Android's key store for "Remember on this device", the stay-connected
#     service, the notices), compiled against the platform's android.jar by the runner's JDK and
#     turned into classes.dex by the SDK's d8. No Gradle, no libraries: only Android's own
#     classes. javac checks every Android class, method and argument they use; that the Rust side
#     calls them with the right signatures is checked by a host test (crates/humanity-core/src/
#     platform/android_java.rs).
mkdir -p "$WORK/classes" "$WORK/dex"
find android/java -name '*.java' > "$WORK/java-sources.txt"
# The newest JDK the runner has (its android.jar may hold class files a JDK 17 cannot read).
JAVAC="${JAVA_HOME_21_X64:+$JAVA_HOME_21_X64/bin/}javac"
"$JAVAC" -version
"$JAVAC" -source 8 -target 8 -Xlint:-options -encoding UTF-8 \
  -bootclasspath "$PLATFORM/android.jar" -d "$WORK/classes" @"$WORK/java-sources.txt"
find "$WORK/classes" -name '*.class' > "$WORK/classes.txt"
# shellcheck disable=SC2046  # a handful of class files, in a folder mktemp made (no spaces)
"$BT/d8" --release --min-api "$MIN_SDK" --lib "$PLATFORM/android.jar" --output "$WORK/dex" $(cat "$WORK/classes.txt")
test -f "$WORK/dex/classes.dex" || { echo "d8 made no classes.dex" >&2; exit 1; }
(cd "$WORK/dex" && zip -q ../unaligned.apk classes.dex)
unzip -l "$WORK/unaligned.apk" | grep -q ' classes\.dex$' || { echo "classes.dex is not in the APK" >&2; exit 1; }
"$BT/zipalign" -p -f 4 "$WORK/unaligned.apk" "$WORK/aligned.apk"

# 3c. The update APK (2026-11-28, src/updater/data_sync.rs, docs/design/platforms.md rung A2 "Smaller
#     updates"): the same APK without its page files (assets/files/ and assets/files.txt), the program
#     alone, about 43 MB against 169 MB on v0.1574.0. An installed app updates itself with it after
#     fetching only the files that changed, each checked against the signed release's data manifest;
#     the full APK stays the first install's (it works at a first start with no connection). Same
#     package, same version code, signed with the same key: Android installs either over the other.
#     Nothing indexes assets/, so taking them out leaves a whole APK.
#     THE DATA MANIFEST INSIDE IT (2026-12-04, BUG-460): the release's data manifest, made by the same
#     generator from the same tag as the data-manifest-v<version>.json asset, as
#     assets/data-manifest.json. Signed inside the update APK with the app's own key, it vouches for
#     every file the phone fetches when the release has no signed release manifest: the phone checks
#     the update APK's certificate is the installed app's before it reads the manifest
#     (UpdateInstall.java `inspect`, src/updater/data_sync.rs `Vouch::UpdateApk`). The app's start
#     reads only assets/files.txt, which the update APK does not carry, so this file changes nothing
#     there.
cp "$WORK/unaligned.apk" "$WORK/unaligned-update.apk"
zip -q -d "$WORK/unaligned-update.apk" 'assets/*'
mkdir -p "$WORK/update-assets/assets"
node scripts/gen-data-manifest.js "v$VERSION" --out="$WORK/update-assets/assets/data-manifest.json"
(cd "$WORK/update-assets" && zip -q ../unaligned-update.apk assets/data-manifest.json)
if unzip -l "$WORK/unaligned-update.apk" | grep ' assets/' | grep -qv ' assets/data-manifest\.json$'; then echo "the update APK still carries page files under assets/" >&2; exit 1; fi
unzip -l "$WORK/unaligned-update.apk" | grep -q ' assets/data-manifest\.json$' || { echo "the update APK does not carry assets/data-manifest.json" >&2; exit 1; }
"$BT/zipalign" -p -f 4 "$WORK/unaligned-update.apk" "$WORK/aligned-update.apk"

# 4. Signed: the project's key when the secrets are there, else a key for this build only.
if [ -n "${ANDROID_SIGNING_KEY_B64:-}" ] && [ -n "${ANDROID_SIGNING_CERT_B64:-}" ]; then
  printf '%s' "$ANDROID_SIGNING_KEY_B64" | base64 -d > "$WORK/key.pk8"
  printf '%s' "$ANDROID_SIGNING_CERT_B64" | base64 -d > "$WORK/cert.pem"
  APK="$OUT/$NAME.apk"
  UPDATE_APK="$OUT/$NAME-update.apk"
  echo "signing with the project's key"
else
  openssl req -x509 -newkey rsa:4096 -nodes -days 3650 -subj "/CN=HumanityOS test build" \
    -keyout "$WORK/key.pem" -out "$WORK/cert.pem" 2>/dev/null
  openssl pkcs8 -topk8 -nocrypt -inform PEM -outform DER -in "$WORK/key.pem" -out "$WORK/key.pk8"
  APK="$OUT/$NAME-test-signed.apk"
  UPDATE_APK="$OUT/$NAME-update-test-signed.apk"
  echo "::warning::No signing secrets: $APK is signed with a key made for this build only. A later build will not install over it, and uninstalling it deletes the app's files."
fi
"$BT/apksigner" sign --key "$WORK/key.pk8" --cert "$WORK/cert.pem" --out "$APK" "$WORK/aligned.apk"
"$BT/apksigner" verify --verbose --print-certs "$APK"
"$BT/apksigner" sign --key "$WORK/key.pk8" --cert "$WORK/cert.pem" --out "$UPDATE_APK" "$WORK/aligned-update.apk"
"$BT/apksigner" verify "$UPDATE_APK"
( cd "$OUT" && sha256sum "$(basename "$APK")" > "$(basename "$APK").sha256" )
( cd "$OUT" && sha256sum "$(basename "$UPDATE_APK")" > "$(basename "$UPDATE_APK").sha256" )
ls -l "$OUT"
echo "APK=$APK" >> "${GITHUB_OUTPUT:-/dev/null}"
