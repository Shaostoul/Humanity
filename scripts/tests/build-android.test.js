// THE PHONE APP'S BUILD (Android rung A1, 2026-11-14; android/README.md), checked where a phone or
// a CI run is not needed. Pure node, no game, the real repo: runs in `just rig-tests`.
//
// Run:  node --test scripts/tests/build-android.test.js
//
// The APK is built only on GitHub's runners (.github/workflows/build-android.yml runs
// android/build-apk.sh), so a mismatch between its parts shows up as a failed run half an hour
// later, or worse, as an APK that installs and then cannot start. These are the parts that must
// agree, each checked against the file that sets it. Each was seen to FAIL with its part broken:
// the break and the failure are written beside it.

const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const path = require("path");
const release = require("../lib/release-files.js");

const ROOT = path.resolve(__dirname, "..", "..");
const read = (rel) => fs.readFileSync(path.join(ROOT, rel), "utf8").replace(/\r\n/g, "\n");

// NativeActivity loads lib<name>.so, <name> from the manifest; the build makes the library of the
// root package, whose lib name is its package name with dashes as underscores. Broken 2026-11-14 by
// setting the manifest's value to "humanityos": "the manifest's library ... humanityos".
test("the manifest names the library the build makes", () => {
  const manifest = read("android/AndroidManifest.xml");
  const lib = /android\.app\.lib_name"\s+android:value="([^"]+)"/.exec(manifest);
  assert.ok(lib, "no android.app.lib_name in the manifest");
  const cargo = read("Cargo.toml");
  const pkg = /\[package\]\s*\nname = "([^"]+)"/.exec(cargo);
  assert.ok(pkg, "no [package] name in Cargo.toml");
  const libName = pkg[1].replace(/-/g, "_");
  assert.strictEqual(lib[1], libName, `the manifest's library is ${lib[1]}, the package's ${libName}`);
  const script = read("android/build-apk.sh");
  assert.ok(script.includes(`lib${libName}.so`), `build-apk.sh does not copy lib${libName}.so`);
  assert.ok(/rustc --lib --release --crate-type cdylib/.test(script), "build-apk.sh does not build the lib as a cdylib");
  assert.ok(manifest.includes('android:name="android.app.NativeActivity"'), "the manifest's activity is not NativeActivity");
  // Since 2026-11-20 the APK carries a little Java (android/java/: the key store, the
  // stay-connected service, the notices), so the manifest must not say hasCode="false" (Android
  // would never load classes.dex) and the build must compile it. Broken by putting hasCode="false"
  // back: "the APK carries Java now".
  assert.ok(!manifest.includes('android:hasCode="false"'), "the APK carries Java now: the manifest must not say android:hasCode=\"false\"");
  assert.ok(/find android\/java -name '\*\.java'/.test(script) && script.includes("classes.dex"), "build-apk.sh does not compile android/java into classes.dex");
});

// The desktop keeps remembering the key through its own key store (keyring) exactly as before,
// and the phone's JNI crates are the phone's alone (2026-11-20). Broken by gating the desktop's
// keychain_stash to no target ("#[cfg(any())]"): "the desktop's keychain_stash no longer goes
// through keyring".
test("the desktop keeps keyring and the phone's JNI crates are phone-only", () => {
  const unlock = read("crates/humanity-core/src/auto_unlock.rs");
  for (const f of ["keychain_stash", "keychain_load", "keychain_clear"]) {
    const desktop = new RegExp(`#\\[cfg\\(not\\(target_os = "android"\\)\\)\\]\\npub fn ${f}\\([^]*?keyring::Entry::new`);
    assert.ok(desktop.test(unlock), `the desktop's ${f} no longer goes through keyring`);
  }
  const core = read("crates/humanity-core/Cargo.toml");
  const coreAndroid = (core.split("[target.'cfg(target_os = \"android\")'.dependencies]")[1] || "").split("\n[")[0];
  for (const name of ["jni", "ndk-context"]) {
    assert.ok(new RegExp(`^${name} = `, "m").test(coreAndroid), `humanity-core does not declare ${name} for Android`);
    const deps = (core.split("\n[dependencies]\n")[1] || "").split("\n[")[0];
    assert.ok(!new RegExp(`^${name} = `, "m").test(deps), `${name} is in humanity-core's [dependencies], for every target`);
  }
});

// The library's entry point is the function NativeActivity's glue calls, and winit's backend for
// it is on in the phone build. Broken by renaming android_main: "src/android.rs has no android_main".
test("the entry point and winit's NativeActivity backend are there", () => {
  const entry = read("src/android.rs");
  assert.ok(/#\[no_mangle\]\s*\nfn android_main\(app: AndroidApp\)/.test(entry), "src/android.rs has no android_main");
  const cargo = read("Cargo.toml");
  const androidTable = cargo.split("[target.'cfg(target_os = \"android\")'.dependencies]")[1] || "";
  assert.ok(/winit = \{[^}]*"android-native-activity"/.test(androidTable.split("\n[")[0]), "winit's android-native-activity feature is not on for Android");
  const lib = read("src/lib.rs");
  assert.ok(/#\[cfg\(all\(feature = "native", target_os = "android"\)\)\]\s*\npub mod android;/.test(lib), "src/lib.rs does not declare the android module for the phone build");
});

// The crates with no Android code are declared for every target but Android. Broken by moving
// tray-icon back to [dependencies]: "tray-icon is declared outside the not-Android table".
test("the desktop-only crates are left out of the phone build", () => {
  const cargo = read("Cargo.toml");
  const notAndroid = (cargo.split("[target.'cfg(not(target_os = \"android\"))'.dependencies]")[1] || "").split("\n[")[0];
  for (const name of ["tray-icon", "arboard", "keyring"]) {
    assert.ok(new RegExp(`^${name} = `, "m").test(notAndroid), `${name} is declared outside the not-Android table`);
    const deps = (cargo.split("\n[dependencies]\n")[1] || "").split("\n[")[0];
    assert.ok(deps.length > 0, "no [dependencies] table in Cargo.toml");
    assert.ok(!new RegExp(`^${name} = `, "m").test(deps), `${name} is still in [dependencies], for every target`);
  }
  // The chat socket is on rustls (aws-lc-rs, the hybrid post-quantum key exchange) on EVERY platform
  // since 2026-12-06: one declaration for every target, and the system's TLS (native-tls) nowhere.
  // Broken by putting native-tls back on the desktop: "native-tls is back in Cargo.toml".
  const allTargets = (cargo.split("\n[dependencies]\n")[1] || "").split("\n[")[0];
  assert.ok(/^tungstenite = \{[^}]*"rustls-tls-webpki-roots"/m.test(allTargets), "the chat socket is not on rustls in [dependencies], for every target");
  assert.ok(!/^tungstenite = /m.test(notAndroid), "tungstenite is declared again for the desktop alone");
  const android = (cargo.split("[target.'cfg(target_os = \"android\")'.dependencies]")[1] || "").split("\n[")[0];
  assert.ok(!/^tungstenite = /m.test(android), "tungstenite is declared again for the phone alone");
  assert.ok(!/"native-tls/.test(cargo), "native-tls is back in Cargo.toml");
  const core = read("crates/humanity-core/Cargo.toml");
  const coreNotAndroid = (core.split("[target.'cfg(not(target_os = \"android\"))'.dependencies]")[1] || "").split("\n[")[0];
  assert.ok(/^keyring = /m.test(coreNotAndroid), "humanity-core declares keyring for Android, whose mock store forgets the key");
});

// The mirror on the VPS takes a release's platform files by name, and a platform must have all three
// of its files before the release counts as ready: an APK taken as a platform would hold the release
// back. It takes the APK as an OPTIONAL file instead (PHONE_RE, 2026-11-20), so its manifest lists the
// phone app and the download page shows the install steps (web/pages/download-app.js), and never its
// .sha256. Broken by naming the APK HumanityOS-android-arm64.zip: "the mirror would take ... as a
// platform"; by dropping PHONE_RE's branch: "the mirror would not list".
test("the VPS mirror takes the APK as an optional file, never as a platform", () => {
  const mirror = read("scripts/vps/humanity-mirror-release");
  const m = /PLATFORM_RE = re\.compile\(r"(.*)"\)/.exec(mirror);
  assert.ok(m, "no PLATFORM_RE in the mirror");
  const platform = new RegExp(m[1]);
  const p = /PHONE_RE = re\.compile\(r"(.*)"\)/.exec(mirror);
  assert.ok(p && /elif PHONE_RE\.match\(name\):/.test(mirror), "the mirror would not list the phone app (no PHONE_RE branch)");
  const phone = new RegExp(p[1]);
  const workflow = read(".github/workflows/build-android.yml");
  const names = [...workflow.matchAll(/dist\/(HumanityOS-android[^\s']*)/g)].map((x) => x[1]);
  assert.ok(names.length >= 2, "the workflow publishes no APK");
  for (const n of names) {
    assert.ok(!platform.test(n), `the mirror would take ${n} as a platform`);
    // The update APK (2026-11-28, android/build-apk.sh step 3c) is the program alone, which only an
    // installed app uses (src/updater/data_sync.rs, from GitHub): the mirror must NOT take it, or the
    // download page could offer a first install with none of the app's files.
    const firstInstall = n.endsWith(".apk") && !n.endsWith("-update.apk");
    assert.strictEqual(phone.test(n), firstInstall, `PHONE_RE on ${n}`);
  }
});

// THE UPDATE APK CARRIES THE RELEASE'S DATA MANIFEST (2026-12-04, BUG-460): a release with no signed
// release manifest still updates a phone with only what changed, the manifest inside the update APK
// (signed with the app's key, checked by the phone against the installed app's certificate) vouching
// for each file (src/updater/data_sync.rs `Vouch::UpdateApk`). It goes in after the page files come out
// (or it would come out with them) and before the update APK is aligned and signed (or the signature
// would not cover it). Seen red 2026-12-04 against the build before: "build-apk.sh does not make the
// data manifest for the update APK".
test("the update APK carries the release's data manifest, and no page files", () => {
  const script = read("android/build-apk.sh");
  const step = script.split("\n# 3c.")[1].split("\n# 4.")[0];
  const strip = step.indexOf("zip -q -d \"$WORK/unaligned-update.apk\" 'assets/*'");
  const make = step.indexOf('node scripts/gen-data-manifest.js "v$VERSION" --out="$WORK/update-assets/assets/data-manifest.json"');
  const add = step.indexOf("zip -q ../unaligned-update.apk assets/data-manifest.json");
  const align = step.indexOf('zipalign" -p -f 4 "$WORK/unaligned-update.apk"');
  assert.ok(strip >= 0, "build-apk.sh no longer takes the page files out of the update APK");
  assert.ok(make >= 0, "build-apk.sh does not make the data manifest for the update APK");
  assert.ok(add >= 0, "build-apk.sh does not add assets/data-manifest.json to the update APK");
  assert.ok(strip < make && make < add && add < align, "the data manifest is not added between taking the page files out and aligning the update APK");
  assert.ok(step.includes("grep -q ' assets/data-manifest\\.json$'"), "build-apk.sh does not check the manifest is in the update APK");
});

// A test-signed APK is never a release asset: the release step publishes only the name the
// project's key gives. Broken by publishing dist/*.apk: "the release step publishes ... -test-signed".
test("only an APK signed with the project's key goes on a release", () => {
  const workflow = read(".github/workflows/build-android.yml");
  const publish = workflow.split("- name: Publish to Release")[1].split("- name:")[0];
  assert.ok(publish.includes("hashFiles('dist/HumanityOS-android-arm64.apk') != ''"), "the release step does not wait for the signed APK");
  assert.ok(!/\*\.apk/.test(publish), "the release step publishes every .apk, -test-signed ones included");
  const script = read("android/build-apk.sh");
  assert.ok(script.includes('APK="$OUT/$NAME-test-signed.apk"'), "build-apk.sh does not name a test-signed APK so");
  assert.ok(/NAME=HumanityOS-android-arm64\n/.test(script), "build-apk.sh's name differs from the workflow's");
});

// The phone's files: the release's, less what only the 3D world reads, and never the app's own
// words or theme left out. Broken by adding data/i18n/ to WORLD: "data/i18n/en.json is not in".
test("the phone app carries the pages' files and not the 3D world's", () => {
  const files = release.phoneFiles(ROOT);
  const all = release.releaseFiles(ROOT);
  assert.ok(files.length > 0 && files.length < all.length, "the phone list is empty or the whole release");
  for (const rel of ["data/i18n/en.json", "data/gui/theme.ron", "data/gui/navigation.json", "data/fonts/noto-cjk/NotoSansCJK-Regular.ttc"]) {
    if (all.includes(rel)) assert.ok(files.includes(rel), `${rel} is not in the phone's files`);
  }
  // What the Colony page reads for a planet colony: the planet file each colony names (Earth's card).
  const colonies = fs.readdirSync(path.join(ROOT, "data", "colonies")).filter((n) => n.endsWith(".json"));
  for (const n of colonies) {
    const { planet } = JSON.parse(read(`data/colonies/${n}`));
    if (planet) assert.ok(files.includes(`data/${planet}`), `data/${planet}, which data/colonies/${n} names, is not in the phone's files`);
  }
  for (const rel of files) {
    const planetMap = rel.startsWith("data/planets/") && !rel.endsWith(".ron");
    assert.ok(!rel.startsWith("assets/models/") && !rel.startsWith("assets/textures/") && !planetMap, `${rel} is the 3D world's`);
    assert.ok(!rel.split("/").includes(".."), `${rel} leaves the folder`);
  }
  assert.ok(read("android/build-apk.sh").includes("release-files.js --phone-list"), "build-apk.sh does not package the phone list");
});
