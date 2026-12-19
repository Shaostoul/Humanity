#!/usr/bin/env node
// Build a release-manifest.json for the signed-update scheme.
//
// Usage:  node scripts/make-release-manifest.js <version> <dir> [--allow-missing=<name>[,<name>...]]
//                                                              [--catalog=<packs.json>]
//
// Reads the RAW per-platform binaries the in-app updater downloads (NOT the
// .tar.gz bundles) from <dir>, computes each one's SHA-256 + size, and writes
// release-manifest.json in the repo root. The operator then signs that file
// with `HumanityOS --sign-release release-manifest.json` (hybrid Ed25519 +
// Dilithium3) and uploads both to the GitHub release. See docs/admin/release-signing.md.
//
// The manifest covers exactly the asset NAMES the updater's find_platform_asset
// looks for, so the hash check in src/release_update.rs lines up, and the phone
// app's APK (2026-11-28), whose hash src/updater/phone.rs checks before it
// installs an update without asking.
//
// SMALLER UPDATES (2026-11-28, src/updater/data_sync.rs, docs/design/platforms.md rung A2): it also
// lists the phone app's update APK (the program alone, android/build-apk.sh) and the release's data
// manifest (data-manifest-v<version>.json, every file with its SHA-256), so every file the app fetches
// on its own is vouched for by this signed manifest, never by an unsigned place alone; and it carries
// `program`, the fingerprint of everything the program is made from at the release's tag
// (scripts/lib/program-fingerprint.js), computed here from the tag itself, not taken from CI. A release
// whose `program` equals the one of the version a phone runs is a release of files only: the phone
// fetches the files that changed and installs no APK.
//
// A MISSING FILE STOPS IT (2026-11-29, the critic's third look at the updater): every file below is
// one an app fetches and checks against this manifest, so a manifest without it is worse than none for
// that file: a desktop finds its program not listed and refuses the release for good, and a phone
// installs by asking. So it exits with an error naming the missing files instead of warning and
// writing a manifest anyway. A release known to lack one (an Android build that failed, say) is made
// with --allow-missing=<name>, which says what that costs. Until 2026-12-04 the phone's update APK was
// optional; every release has carried it since 2026-11-28, and a release is published only once every
// file is on it (scripts/publish-release.js, BUG-460), so a release without it is one whose Android
// build failed, and says so like any other.
//
// THE MAP PACKS (2026-12-09, docs/design/platforms.md S8): the phone app leaves them out of its first
// download and fetches them when the Maps page first needs them, from the release's own assets, keeping
// one only when its SHA-256 is the one the release's data/maps/packs.json lists. So every pack that
// catalog names is a file the apps fetch: it must be in <dir> (`just sign-release` downloads them) with
// exactly the catalog's hash, or the manifest is refused, the pack named. The catalog is read from the
// tag (`git show v<version>:data/maps/packs.json`), else this checkout's with a warning, or from
// --catalog=<path> (the tests); a release from before the catalog lists none.

const fs = require('fs');
const path = require('path');
const crypto = require('crypto');
const { execFileSync } = require('child_process');
const { programFingerprint } = require('./lib/program-fingerprint');

const positional = process.argv.slice(2).filter(a => !a.startsWith('--'));
const allowFlag = process.argv.slice(2).find(a => a.startsWith('--allow-missing='));
const allowMissing = new Set(allowFlag ? allowFlag.slice('--allow-missing='.length).split(',').filter(Boolean) : []);
const catalogFlag = process.argv.slice(2).find(a => a.startsWith('--catalog='));
const [versionArg, dir] = positional;
if (!versionArg || !dir) {
  console.error('usage: node scripts/make-release-manifest.js <version> <dir> [--allow-missing=<name>[,<name>...]] [--catalog=<packs.json>]');
  process.exit(2);
}
const version = versionArg.replace(/^v/, '');

/** The map packs the release's catalog names, each { file, bytes, sha256 } (the comment at the top). */
function mapPacks() {
  const repo = path.resolve(__dirname, '..');
  let text = null;
  if (catalogFlag) {
    text = fs.readFileSync(catalogFlag.slice('--catalog='.length), 'utf8');
  } else {
    try {
      text = execFileSync('git', ['-C', repo, 'show', `v${version}:data/maps/packs.json`], { stdio: ['ignore', 'pipe', 'ignore'] }).toString();
    } catch {
      const local = path.join(repo, 'data', 'maps', 'packs.json');
      if (fs.existsSync(local)) {
        console.warn(`  the map pack catalog of v${version} is not in this checkout (\`git fetch --tags\` brings it); checking against ${local}`);
        text = fs.readFileSync(local, 'utf8');
      }
    }
  }
  if (text === null) return [];
  const packs = JSON.parse(text).packs;
  if (!Array.isArray(packs) || packs.some(p => typeof p.file !== 'string' || !/^[0-9a-f]{64}$/.test(String(p.sha256)))) {
    console.error('The map pack catalog does not read as a list of packs with their SHA-256 (data/maps/packs.json, scripts/gen-map-pack-catalog.js).');
    process.exit(1);
  }
  return packs;
}
const PACKS = mapPacks();

// The raw platform binaries (must match build-desktop.yml asset_name values +
// the updater's find_platform_asset patterns), and the phone app's APK
// (2026-11-28, build-android.yml): the phone installs an update WITHOUT asking
// only when this signed manifest lists the APK's hash (src/updater/phone.rs
// `vet`); a release whose manifest lacks it installs by asking. Then the
// smaller update's two files (above). Every one must be there (above).
const WANTED = [
  'HumanityOS-windows-x64.exe',
  'HumanityOS-linux-x64',
  'HumanityOS-macos-arm64',
  'HumanityOS-macos-x64',
  'HumanityOS-android-arm64.apk',
  'HumanityOS-android-arm64-update.apk',
  `data-manifest-v${version}.json`,
  // The release's notes (2026-11-29, src/updater/whats_new.rs): `just sign-release` saves them here
  // from the release, so What's new shows the notes as signed, and a page edited on GitHub later
  // changes nothing the app shows.
  'release-notes.md',
  // The map packs the release's catalog names (2026-12-09, the comment at the top).
  ...PACKS.map(p => p.file),
];
const missing = WANTED.filter(name => !fs.existsSync(path.join(dir, name)));
const refused = missing.filter(name => !allowMissing.has(name));
if (refused.length > 0) {
  console.error(`Missing from ${dir}: ${refused.join(', ')}.`);
  console.error('Every app fetches these and checks them against this manifest, so no manifest is written without them.');
  console.error('If the release finished building, download them again; a release known to lack one: --allow-missing=<name>.');
  process.exit(1);
}
for (const name of missing) {
  console.warn(`  skip (missing, allowed by --allow-missing): ${name}`);
}

const artifacts = [];
for (const name of WANTED) {
  const p = path.join(dir, name);
  if (!fs.existsSync(p)) continue;
  const bytes = fs.readFileSync(p);
  const sha256 = crypto.createHash('sha256').update(bytes).digest('hex');
  artifacts.push({ name, sha256, size: bytes.length });
  console.log(`  ${name}  sha256=${sha256}  ${bytes.length}B`);
}

// A map pack whose bytes are not the catalog's would be refused by every phone that fetched it, so it
// stops the manifest here, named (the comment at the top).
const wrongPacks = PACKS.filter(p => {
  const a = artifacts.find(x => x.name === p.file);
  return a && (a.sha256 !== p.sha256.toLowerCase() || (p.bytes && a.size !== p.bytes));
});
if (wrongPacks.length > 0) {
  console.error(`Not the map packs the release's catalog lists: ${wrongPacks.map(p => p.file).join(', ')} (data/maps/packs.json names other bytes).`);
  console.error('Every phone would refuse them. Upload the packs of this tag again (build-desktop.yml, bundle-data), then make the manifest again.');
  process.exit(1);
}

// The program's fingerprint at the tag. Without the tag in this checkout (`git fetch --tags` brings
// it) the manifest is written without it, and every phone treats the release as a program release,
// which is safe: it installs the update APK as before.
let program;
try {
  program = programFingerprint(path.resolve(__dirname, '..'), `v${version}`).fingerprint;
  console.log(`  program  ${program}`);
} catch (e) {
  console.warn(`  no program fingerprint (${String(e.message).split('\n')[0]}): run \`git fetch --tags\` and make the manifest again to let releases of files only skip the APK`);
}

const manifest = program ? { version, program, artifacts } : { version, artifacts };
fs.writeFileSync('release-manifest.json', JSON.stringify(manifest, null, 2) + '\n');
console.log(`Wrote release-manifest.json: version ${version}, ${artifacts.length} artifact(s).`);
console.log('Next: HumanityOS --sign-release release-manifest.json  (sets HUMANITY_SIGNING_PASSPHRASE)');
