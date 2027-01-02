// WHAT A RELEASE'S DOWNLOAD CARRIES BESIDE THE PROGRAM, in ONE place (2026-11-10).
//
// Three things ship the game's data and assets, and until today each listed them its own way:
//   - the platform bundles (HumanityOS-<platform>.zip and .tar.gz, the fresh-install download),
//     built in .github/workflows/build-desktop.yml's "Bundle binary with data" step with `cp -r`;
//   - the data archive (HumanityOS-data-<tag>.tar.gz), the same workflow's "Create data archive"
//     step, with `tar` and its own `--exclude`s;
//   - the per-file data manifest (data-manifest-<tag>.json, scripts/gen-data-manifest.js), which
//     walked only data/, assets/icons/ and assets/shaders/, so it named none of the models,
//     textures or sounds the archive carries, and named the audio placeholders the archive leaves
//     out: a client syncing file by file from it would have asked for files the release does not
//     have and never fetched files it does.
// Now all three take their list from `releaseFiles` here: the bundle step copies it (`--copy`), the
// archive step hands it to tar (`--list`), and the manifest lists it. scripts/tests/release-files.test.js
// checks the list against what the app reads.
//
// WHAT IS LEFT OUT, and why (each rule names its reason):
//   - data/audio/sfx, data/audio/music, data/audio/ambient: large audio placeholders (the rule both
//     steps carried before; the folders are empty today, the music's own recordings live in
//     data/music and ship).
//   - the garments' source PNGs (assets/models/characters/makehuman/garments/<id>/*.png but each
//     garment's <id>.thumb.png): MakeHuman's full-resolution textures, up to 4096 texels a side, 72
//     files and about 154 MiB. Since 2026-11-10 the app reads each garment's .dds, which the
//     converter (scripts/gen-makehuman-look.js) packs and BC7-encodes from them, and never the
//     PNGs (checked: nothing under src/ or crates/ opens one). They stay whole in git, where the
//     converter's `--check` reads them (CLAUDE.md's space rule keeps real data whole in the repo,
//     not in every person's download of files nothing reads). The thumbnails ship: about 3 MiB, and
//     the wardrobe choosers are where they belong (nothing reads them yet either; they are the
//     garments' own preview pictures, kept so a picture chooser needs no new download).
//   - the plants' files nothing reads (2027-01-01, 90 MB of the packed download): three plants no scene
//     places, and beside the single trees and tufts the game draws their source (all of them in one
//     file), a merged copy, and pictures no single one names. They stay whole in git, for whoever draws
//     them next. `readLeftOut` proves it on every push (its test) and in every build (--copy,
//     --copy-first refuse): no data file, no code and no guide names one, and every model that ships
//     has all its files.
//
// Usage:
//   node scripts/lib/release-files.js --list            one path a line (POSIX), for `tar -T`
//   node scripts/lib/release-files.js --copy <dest>     copy every file to <dest>/<path>
//   node scripts/lib/release-files.js --summary         counts and sizes, shipped and left out
//   node scripts/lib/release-files.js --copy-first <dest>  copy the first download's files (below), with the
//                                                       list of the release's files and the note of the rest
//   node scripts/lib/release-files.js --first-list      the first download's files, one a line
//   node scripts/lib/release-files.js --phone-list      the phone app's files, one a line (the letters with them)
//   node scripts/lib/release-files.js --first-summary   their count and size, and what comes later
//   node scripts/lib/release-files.js --optional        the files a device fetches only when asked (below)
//
// THE FIRST DOWNLOAD (2027-01-01, docs/design/downloadable-packs.md section 7; the operator: "Can we
// separate what is absolutely necessary from what can be loaded after?"). It carries the program and the
// files the app's PAGES read, and leaves out what only the 3D world reads (WORLD, each with its reason),
// most of a release's size, and the map packs. The phone app was made this way first (Android rung A1,
// 2026-11-14; android/README.md): a phone has no 3D world yet, its APK carries the same files, and its
// first start writes them into the app's own folder (src/android.rs). On a computer the app fetches the
// rest by itself from its first start on (src/updater/world_files.rs): out of the release's whole package
// (HumanityOS-linux-x64-whole.zip), each file checked against the list --copy-first puts beside the
// program (updates/data-manifest-v<version>.json); updates/data-left-out.json says that something is left.
//
// OPTIONAL FILES (2026-12-09, docs/design/platforms.md S8; docs/design/mobile-pilot.md C2 (b)). Files
// a device fetches only when a person asks for them (OPTIONAL, each rule with its reason): the phone
// app's APK leaves them out, the data manifest marks them `optional` (scripts/gen-data-manifest.js),
// and an update keeps a held one up to date and never fetches one the device does not hold
// (src/updater/data_sync.rs `plan`, src/updater/desktop.rs `plan`). On a computer they come with the
// game's world: its 3D ground around home is drawn from them. The first is the map packs, 82.6
// MB of a 189.1 MB APK at v0.1589.0 that never changed in nine releases: the Maps page fetches them
// (src/map_packs/), each checked against data/maps/packs.json, and each release carries them as its
// own assets (scripts/publish-release.js waits for them, scripts/make-release-manifest.js signs them).

const fs = require("fs");
const path = require("path");

/** The folders the download carries, relative to the repo root. assets/emoji (2026-11-20): the emoji
 * pack (OpenMoji's SVGs, their LICENSE.md, sets.json and index.json, about 24 MB), which the desktop's
 * chat draws its emoji from (src/gui/widgets/emoji/pack.rs, docs/design/emoji.md rung 2); the phone
 * app carries it too, its chat draws them the same way. */
const ROOTS = ["data", "assets/icons", "assets/shaders", "assets/models", "assets/textures", "assets/audio", "assets/emoji"];

/** Single files the download carries: the licence files travel with every download (the ODbL offer
 * for the OpenStreetMap region files and the CC BY-SA offer for the star catalogues are in
 * LICENSES.md, 2026-11-08), and LICENSING.md says which licence covers which folder (2026-11-14).
 * THIRD-PARTY-NOTICES.txt (2026-11-20, scripts/gen-third-party-notices.js) is the copyright and
 * licence notices of every Rust package the programs link and of the website's vendored code, which
 * their MIT, BSD and Apache-2.0 licences ask to travel with the program; the app reads it from here
 * (beside data/) for Settings > Credits. */
const FILES = ["LICENSE", "LICENSING.md", "LICENSES.md", "CREDITS.md", "THIRD-PARTY-NOTICES.txt"];

/** What is left out of ROOTS: each rule a test on a POSIX path relative to the repo root, and why. */
const EXCLUDED = [
  {
    what: "data/audio/sfx/, data/audio/music/, data/audio/ambient/",
    why: "large audio placeholders (the music's recordings live in data/music and ship)",
    test: (rel) => /^data\/audio\/(sfx|music|ambient)\//.test(rel),
  },
  {
    what: "the garments' source PNGs (assets/models/characters/makehuman/garments/**/*.png but *.thumb.png)",
    why: "the app reads each garment's .dds the converter made from them, never the PNGs; they stay whole in git",
    test: (rel) => rel.startsWith("assets/models/characters/makehuman/garments/") && rel.endsWith(".png") && !rel.endsWith(".thumb.png"),
  },
  {
    what: "three plants no scene places (assets/models/plants/fern_02, potted_plant_01, shrub_01)",
    why: "nothing reads them; they stay whole in git. To draw one, take its name out of this rule",
    test: (rel) => /^assets\/models\/plants\/(fern_02|potted_plant_01|shrub_01)\//.test(rel),
    unread: "set",
  },
  {
    what: "the fir's, the pine's and the grass tuft's source, merged copy and unnamed pictures (assets/models/plants/)",
    why: "the game draws the single trees and tufts (<name>_v1.gltf and on) and the pictures those name; to read one of these, take it out of this rule",
    test: (rel) => /^assets\/models\/plants\/(fir_sapling|grass_medium_02|pine_sapling_small)\/(\1(_merged|_[12]k)?\.(bin|gltf)|textures\/\1_(\w+_)?(arm|nor_gl)_[12]k\.jpg|textures\/\1_twigs?_diff_[12]k\.jpg)$/.test(rel),
    unread: "file",
  },
];

/** What names a file the app reads: its data, its code and its shaders, and the guides for people who change
 * the game. Not the words of other languages, nor the Library's copies of documents (its history names all). */
const READERS = ["data", "src", "crates", "assets/shaders", "docs/user"];
const NOT_READERS = /^(data\/(i18n|library|announcements)|crates\/[^/]+\/llama-src\/)/;

/** What is wrong with leaving those files out, one line each; none when nothing reads them. A rule with
 * `unread` says so of its files: nothing in READERS may name one (of a whole set, its name). And every model
 * that ships has the files it is made of. */
function readLeftOut(root, readers) {
  const wrong = [];
  const names = new Map();
  for (const { path: rel, rule } of leftOut(root)) {
    if (!rule.unread) continue;
    const name = rule.unread === "set" ? rel.split("/")[3] : path.posix.basename(rel).replace(/\.gltf$/, "");
    if (!names.has(name)) names.set(name, rel);
  }
  const texts = readers || READERS.flatMap((d) => walk(path.join(root, d), [])).map((f) => path.relative(root, f).split(path.sep).join("/"))
    .filter((f) => /\.(rs|ron|json|csv|toml|js|wgsl|txt|md)$/.test(f) && !NOT_READERS.test(f));
  for (const f of texts) {
    const text = fs.readFileSync(path.join(root, f), "latin1");
    for (const [name, rel] of names) if (text.includes(name)) wrong.push(`${f} names ${name}, and the release leaves ${rel} out`);
  }
  const ships = new Set(releaseFiles(root));
  for (const rel of ships) {
    if (!rel.endsWith(".gltf")) continue;
    const model = JSON.parse(fs.readFileSync(path.join(root, rel), "utf8"));
    for (const { uri } of [...(model.buffers || []), ...(model.images || [])]) {
      if (!uri || uri.startsWith("data:")) continue;
      const needs = path.posix.join(path.posix.dirname(rel), decodeURIComponent(uri));
      if (!ships.has(needs)) wrong.push(`${rel} ships without ${needs}`);
    }
  }
  return wrong;
}

/** Whether a build has to stop, rather than leave a file out that something reads; it says which. */
function refused(root) {
  const wrong = readLeftOut(root);
  if (wrong.length) console.error("release-files: REFUSED, a file the release leaves out is read:\n  " + wrong.join("\n  "));
  return wrong.length > 0;
}

/** What only the 3D world reads: the first download leaves it out (the comment at the top). Each rule a
 * test on a POSIX path relative to the repo root, and why. */
const WORLD = [
  {
    what: "assets/models/, assets/textures/",
    why: "the 3D world's models and textures (about 450 MiB)",
    test: (rel) => rel.startsWith("assets/models/") || rel.startsWith("assets/textures/"),
  },
  {
    what: "data/planets/ except its *.ron, data/stars.csv, data/stars.bin, data/galaxy_glow.png",
    // The planets' own .ron files stay (28 KB for all five): the Colony page reads one for a planet
    // colony's card, on a phone too (2026-12-21, docs/design/colonies.md). So does data/stars-map.bin
    // (1.7 MB): the Maps page's galaxy reads it, with no world drawn.
    why: "the 3D world's planet maps and sky (about 190 MiB): read only when the world is drawn",
    test: (rel) =>
      (rel.startsWith("data/planets/") && !rel.endsWith(".ron")) || ["data/stars.csv", "data/stars.bin", "data/galaxy_glow.png"].includes(rel),
  },
  {
    what: "data/water/pieces/, data/clouds/bodies/",
    why: "the moving water's and the clouds' recorded shapes (21 MB packed): read only when the world is drawn",
    test: (rel) => rel.startsWith("data/water/pieces/") || rel.startsWith("data/clouds/bodies/"),
  },
];

/** The files a device fetches only when a person asks for them (the comment at the top): left out of
 * the phone app's APK, marked `optional` in the data manifest, carried by the desktop's download. Each
 * rule a test on a POSIX path relative to the repo root, and why. */
const OPTIONAL = [
  {
    what: "data/maps/packs/*.hmpack",
    why: "the map packs (82.6 MB): the Maps page fetches them when it first needs them, each checked against data/maps/packs.json (docs/design/platforms.md S8)",
    test: (rel) => /^data\/maps\/packs\/[^/]+\.hmpack$/.test(rel),
  },
];

/** The rule that makes `rel` optional, or null. */
function optionalBy(rel) {
  return OPTIONAL.find((r) => r.test(rel)) || null;
}

/** The release's optional files (OPTIONAL), relative and POSIX, sorted. */
function optionalFiles(root) {
  return releaseFiles(root).filter((rel) => optionalBy(rel));
}

/** The letters a computer's first download leaves for later (2026-12-31's plan, rung 4): 19 MB packed that
 * most people's first minutes never need. The app fetches them before everything else that is left
 * (data/updater/large_download.json, `first_to_come`), and until they are here it writes Chinese, Japanese and
 * Korean with the computer's own letters (src/gui/fonts/system.rs), or where there are none with the small file
 * data/fonts/noto-cjk-first/ (scripts/first-letters.js), which the first download has. The phone app carries
 * them all: nothing fetches them for it. Each rule a test on a POSIX path relative to the repo root, and why. */
const LETTERS = [
  {
    what: "data/fonts/noto-cjk/",
    why: "Chinese, Japanese and Korean (15.6 MB packed): Windows, Mac and most Linux systems have letters of their own for them, and our own texts' letters are in data/fonts/noto-cjk-first/",
    test: (rel) => rel.startsWith("data/fonts/noto-cjk/"),
  },
  {
    what: "three rare scripts in data/fonts/noto/",
    why: "sign writing, Tangut and Duployan shorthand (3.8 MB packed), the three largest files of the other scripts",
    test: (rel) => /^data\/fonts\/noto\/(NotoSansSignWriting|NotoSerifTangut|NotoSansDuployan)-Regular\.ttf$/.test(rel),
  },
];

/** Whether only the 3D world reads `rel`. */
function isWorld(rel) {
  return WORLD.some((r) => r.test(rel));
}

/** The phone app's files: the release's, less WORLD and OPTIONAL (the comments at the top). */
function phoneFiles(root) {
  return releaseFiles(root).filter((rel) => !isWorld(rel) && !optionalBy(rel));
}

/** The files of a computer's first download: the phone app's, less LETTERS. */
function firstFiles(root) {
  return phoneFiles(root).filter((rel) => !LETTERS.some((r) => r.test(rel)));
}

/** The rule that leaves `rel` out, or null when it ships. */
function excludedBy(rel) {
  return EXCLUDED.find((r) => r.test(rel)) || null;
}

function walk(dir, out) {
  if (!fs.existsSync(dir)) return out;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) walk(full, out);
    else if (entry.isFile()) out.push(full);
  }
  return out;
}

/** ONLY COMMITTED FILES SHIP (2026-11-29). The list walks the disk, and a developer's checkout holds
 * more under ROOTS than the repo does: what Settings downloaded (data/music/packs/, ~16,000 files;
 * data/models/packs/, data/characters/packs/), and a relay run by hand leaves its database, its keys
 * and its owner claim code in data/ (data/relay.db, data/vapid_private.key, data/owner-claim-code.txt
 * were all on this list on the operator's PC that day). Releases are built on GitHub from a fresh
 * checkout, where none of those exist, so nothing leaked; but a list made on a developer's machine
 * (`--copy`, android/build-apk.sh by hand, the data manifest's size test) carried them, and the size
 * test failed on that PC alone. So when `root` is a git work tree's top, a file ships only if git
 * tracks it: deny by default, the same answer on every machine. A root that is not one (a test's
 * temporary folder) is walked whole, as before. Nothing in the workflow writes files under ROOTS
 * before the list is made (checked: build.rs only embeds). */
const UNTRACKED = {
  what: "files git does not track (downloaded packs, a hand-run relay's database and keys)",
  why: "only committed files ship, so a list made on a developer's machine matches the release's",
};

/** The paths git tracks under ROOTS and FILES, or null when `root` is not the top of a git work tree. */
function trackedFiles(root) {
  const { execFileSync } = require("child_process");
  const git = (args) => execFileSync("git", ["-C", root, ...args], { stdio: ["ignore", "pipe", "ignore"], maxBuffer: 1 << 28 }).toString();
  try {
    if (path.resolve(git(["rev-parse", "--show-toplevel"]).trim()) !== path.resolve(root)) return null;
    return new Set(git(["ls-files", "-z", "--", ...ROOTS, ...FILES]).split("\0").filter(Boolean));
  } catch {
    return null;
  }
}

/** Every file under ROOTS and every one of FILES, relative and POSIX, sorted; `left` (when given)
 * collects the files a rule left out, with the rule. */
function scan(root, left) {
  const tracked = trackedFiles(root);
  const shipped = [];
  for (const r of ROOTS) {
    for (const full of walk(path.join(root, r), [])) {
      const rel = path.relative(root, full).replace(/\\/g, "/");
      const rule = tracked && !tracked.has(rel) ? UNTRACKED : excludedBy(rel);
      if (rule) {
        if (left) left.push({ path: rel, rule });
      } else {
        shipped.push(rel);
      }
    }
  }
  for (const f of FILES) {
    if (fs.existsSync(path.join(root, f)) && (!tracked || tracked.has(f))) shipped.push(f);
  }
  return shipped.sort();
}

/** The files a release's download carries beside the program, relative to `root`, POSIX, sorted. */
function releaseFiles(root) {
  return scan(root, null);
}

/** The files left out, each with the rule that left it out. */
function leftOut(root) {
  const left = [];
  scan(root, left);
  return left.sort((a, b) => a.path.localeCompare(b.path));
}

function bytesOf(root, rels) {
  return rels.reduce((s, rel) => s + fs.statSync(path.join(root, rel)).size, 0);
}

const mib = (b) => (b / 1048576).toFixed(1);

/** The release's version, as its tag says it: the workspace's in Cargo.toml. */
function versionOf(root) {
  return require("./program-fingerprint.js").workspaceVersion(fs.readFileSync(path.join(root, "Cargo.toml"), "utf8"));
}

function copyInto(root, files, dest) {
  for (const rel of files) {
    const to = path.join(dest, rel);
    fs.mkdirSync(path.dirname(to), { recursive: true });
    fs.copyFileSync(path.join(root, rel), to);
  }
}

/** The note the app reads at its start (src/updater/desktop.rs `LeftOut`): how many of the release's files
 * are not in this package, and about how many bytes fetch them, packed as the whole package packs them. */
function leftForLater(root, first) {
  const here = new Set(first);
  const later = releaseFiles(root).filter((rel) => !here.has(rel));
  const bytes = later.reduce((s, rel) => s + require("zlib").deflateRawSync(fs.readFileSync(path.join(root, rel))).length, 0);
  return { version: versionOf(root), files: later.length, bytes };
}

function main(argv) {
  const root = path.resolve(__dirname, "..", "..");
  const [cmd, arg] = argv;
  if (cmd === "--list") {
    process.stdout.write(releaseFiles(root).join("\n") + "\n");
    return 0;
  }
  if (cmd === "--copy") {
    if (!arg) {
      console.error("usage: release-files.js --copy <dest>");
      return 2;
    }
    if (refused(root)) return 1;
    const files = releaseFiles(root);
    copyInto(root, files, arg);
    const left = leftOut(root);
    console.log(`Copied ${files.length} files (${mib(bytesOf(root, files))} MiB) to ${arg}; left out ${left.length} (${mib(bytesOf(root, left.map((l) => l.path)))} MiB): ${EXCLUDED.map((r) => r.what).join("; ")}`);
    return 0;
  }
  if (cmd === "--summary") {
    const files = releaseFiles(root);
    const left = leftOut(root);
    console.log(`ships ${files.length} files, ${mib(bytesOf(root, files))} MiB`);
    for (const r of EXCLUDED) {
      const mine = left.filter((l) => l.rule === r).map((l) => l.path);
      console.log(`leaves out ${mine.length} files, ${mib(bytesOf(root, mine))} MiB: ${r.what} (${r.why})`);
    }
    return 0;
  }
  if (cmd === "--copy-first") {
    if (!arg) {
      console.error("usage: release-files.js --copy-first <dest>");
      return 2;
    }
    if (refused(root)) return 1;
    const files = firstFiles(root);
    copyInto(root, files, arg);
    const updates = path.join(arg, "updates");
    fs.mkdirSync(updates, { recursive: true });
    const tag = `v${versionOf(root)}`;
    const list = path.resolve(updates, `data-manifest-${tag}.json`);
    require("child_process").execFileSync(process.execPath, [path.join(root, "scripts", "gen-data-manifest.js"), tag, `--out=${list}`], { stdio: "inherit" });
    const note = leftForLater(root, files);
    fs.writeFileSync(path.join(updates, "data-left-out.json"), JSON.stringify(note) + "\n");
    console.log(`Copied ${files.length} files (${mib(bytesOf(root, files))} MiB) to ${arg}; the app fetches the other ${note.files} by itself (${mib(note.bytes)} MiB packed)`);
    return 0;
  }
  if (cmd === "--first-list") {
    process.stdout.write(firstFiles(root).join("\n") + "\n");
    return 0;
  }
  if (cmd === "--phone-list") {
    process.stdout.write(phoneFiles(root).join("\n") + "\n");
    return 0;
  }
  if (cmd === "--first-summary") {
    const files = firstFiles(root);
    console.log(`the first download carries ${files.length} files, ${mib(bytesOf(root, files))} MiB`);
    const all = releaseFiles(root);
    for (const r of [...WORLD, ...OPTIONAL, ...LETTERS]) {
      const mine = all.filter((rel) => r.test(rel));
      console.log(`leaves out ${mine.length} files, ${mib(bytesOf(root, mine))} MiB: ${r.what} (${r.why})`);
    }
    return 0;
  }
  if (cmd === "--optional") {
    process.stdout.write(optionalFiles(root).join("\n") + "\n");
    return 0;
  }
  console.error("usage: release-files.js --list | --copy <dest> | --copy-first <dest> | --summary | --first-list | --phone-list | --first-summary | --optional");
  return 2;
}

module.exports = { ROOTS, FILES, EXCLUDED, UNTRACKED, WORLD, OPTIONAL, LETTERS, excludedBy, optionalBy, isWorld, releaseFiles, optionalFiles, leftOut, readLeftOut, firstFiles, phoneFiles, versionOf };

// exitCode, not process.exit() (2026-11-22): on Linux a write to a pipe finishes in the background,
// so exiting at once could cut `--list` or `--phone-list` off at 64 KiB when read through a pipe
// (gen-data-manifest.js had exactly that bug; CI writes these lists to files, which are written at once).
if (require.main === module) process.exitCode = main(process.argv.slice(2));
