// THE PROGRAM'S FINGERPRINT AT A RELEASE TAG (2026-11-28; docs/design/platforms.md, rung A2,
// "Smaller updates"; src/updater/data_sync.rs).
//
// The question it answers: does this release need the phone (or desktop) to install a new program,
// or are only its files new? Every release bumps the version, so the program's own bytes always
// differ (the version is compiled in); what matters is whether anything the program is MADE FROM
// changed. When two releases' fingerprints are equal, the newer one is a release of files only: the
// app fetches the files that changed (src/updater/data_sync.rs) and installs no APK.
//
// THE DEFINITION. Every file, as git holds it at the tag, under:
//   - build.rs's FINGERPRINT_INPUTS (the source stamp's list of every source the build compiles in:
//     the Rust, the shaders, the compiled-in data the game does not read from disk first; read out
//     of the TAG's build.rs, so the list travels with the code; scripts/lib/compiled-in.js keeps it
//     complete, failing a build that compiles in a file the list does not cover);
//   - every data file compiled into the program as a fallback copy (crates/humanity-core/src/
//     embedded_data.rs EMBEDDED_KEYS, read out of the tag's file): the program's data folder refresh
//     writes those, keeping a person's edits, so a release that changes one of them counts as a
//     program release and the file sync never has to write them;
//   - EXTRA_INPUTS: the phone app's own build (android/: the Java, the manifest, build-apk.sh), the
//     Rust toolchain's pin, and the Android workflow (its NDK and flags make the program too).
// Each file's bytes with CRLF turned into LF (as the source stamp does), hashed with SHA-256; in
// Cargo.toml and Cargo.lock the workspace's own version is blanked first (Cargo.toml's
// `version = "<it>"` lines; Cargo.lock's version line under each `name = "humanity-..."` package), so a
// version bump alone changes nothing, while any dependency's version still does. The manifest is
// "hos-program v1\n" and one "<sha256> <path>\n" line per file, sorted by the paths' UTF-8 bytes; the
// fingerprint is its SHA-256.
//
// WHERE IT IS USED: scripts/make-release-manifest.js writes it into the release's signed manifest
// (`program`), computed from the tag itself on the machine that signs, never taken from CI. The app
// compares two signed manifests' values: the newest release's and the one of the version it runs.
// Only ever compared with another output of this function, so it need not match the source stamp.
// A wrong "equal" could only keep the program a person already has; the definition errs towards
// "different" (a whole folder counts when any file in it changed).
//
// Usage:  node scripts/lib/program-fingerprint.js <tag-or-commit> [--repo <path>]

const { execFileSync } = require("child_process");
const crypto = require("crypto");
const path = require("path");

const HEADER = "hos-program v1\n";
const EXTRA_INPUTS = ["android", "rust-toolchain.toml", ".github/workflows/build-android.yml"];

const sha256 = (buf) => crypto.createHash("sha256").update(buf).digest("hex");
const byteOrder = (a, b) => Buffer.compare(Buffer.from(a, "utf8"), Buffer.from(b, "utf8"));

/** CRLF -> LF; a lone CR stays (the source stamp's rule, build.rs crlf_to_lf). */
function crlfToLf(buf) {
  const out = [];
  let start = 0;
  for (let i = 0; i + 1 < buf.length; i++) {
    if (buf[i] === 0x0d && buf[i + 1] === 0x0a) {
      out.push(buf.subarray(start, i));
      start = i + 1;
    }
  }
  out.push(buf.subarray(start));
  return out.length === 1 ? buf : Buffer.concat(out);
}

/** build.rs's FINGERPRINT_INPUTS, from its text. */
function parseInputs(buildRs) {
  const m = buildRs.match(/const\s+FINGERPRINT_INPUTS\s*:\s*&\s*\[\s*&\s*str\s*\]\s*=\s*&\s*\[([^\]]*)\]\s*;/);
  if (!m) throw new Error("build.rs has no FINGERPRINT_INPUTS list");
  const items = [...m[1].replace(/\/\/[^\n]*/g, "").matchAll(/"([^"\\]*)"/g)].map((x) => x[1]);
  if (!items.length) throw new Error("build.rs's FINGERPRINT_INPUTS reads as empty");
  return items;
}

/** embedded_data.rs's EMBEDDED_KEYS (paths under data/), from its text. */
function parseEmbeddedKeys(src) {
  const m = src.match(/pub const EMBEDDED_KEYS\s*:\s*&\[&str\]\s*=\s*&\[([\s\S]*?)\n\];/);
  if (!m) throw new Error("embedded_data.rs has no EMBEDDED_KEYS list");
  return [...m[1].replace(/\/\/[^\n]*/g, "").matchAll(/"([^"\\]+)"/g)].map((x) => `data/${x[1]}`);
}

/** The workspace's version: the first `version = "..."` line of Cargo.toml. */
function workspaceVersion(cargoToml) {
  const m = cargoToml.match(/^version = "([^"]+)"/m);
  if (!m) throw new Error("Cargo.toml names no version");
  return m[1];
}

/** Cargo.toml with the workspace's own version blanked. */
function normalizeCargoToml(text, version) {
  return text.split("\n").map((l) => (l.replace(/\r$/, "") === `version = "${version}"` ? 'version = ""' : l)).join("\n");
}

/** Cargo.lock with the version of each of the workspace's own packages blanked. */
function normalizeCargoLock(text, version) {
  const lines = text.split("\n");
  for (let i = 1; i < lines.length; i++) {
    if (lines[i].replace(/\r$/, "") === `version = "${version}"` && /^name = "humanity-/.test(lines[i - 1])) lines[i] = 'version = ""';
  }
  return lines.join("\n");
}

function git(repo, args, input) {
  return execFileSync("git", args, { cwd: repo, input, maxBuffer: 1 << 30 });
}

/** The program's fingerprint at `rev` in the repository `repo`: { fingerprint, files, version }. */
function programFingerprint(repo, rev) {
  const show = (p) => git(repo, ["show", `${rev}:${p}`]).toString("utf8");
  const version = workspaceVersion(show("Cargo.toml"));
  const inputs = [...parseInputs(show("build.rs")), ...EXTRA_INPUTS, ...parseEmbeddedKeys(show("crates/humanity-core/src/embedded_data.rs"))];
  const listing = git(repo, ["ls-tree", "-r", "-z", "--full-tree", rev, "--", ...inputs]).toString("utf8");
  const blobs = new Map();
  for (const line of listing.split("\0").filter(Boolean)) {
    const tab = line.indexOf("\t");
    const [mode, type, sha] = line.slice(0, tab).split(" ");
    // Regular files only: symlinks and submodules are skipped, as the source stamp skips them.
    if (type === "blob" && mode !== "120000") blobs.set(line.slice(tab + 1), sha);
  }
  const paths = [...blobs.keys()].sort(byteOrder);
  // Every blob's bytes in one `git cat-file --batch`: "<sha> blob <size>\n<bytes>\n" each, in order.
  const out = paths.length ? git(repo, ["cat-file", "--batch"], paths.map((p) => blobs.get(p)).join("\n") + "\n") : Buffer.alloc(0);
  let at = 0;
  let text = HEADER;
  for (const p of paths) {
    const eol = out.indexOf(0x0a, at);
    const header = out.toString("utf8", at, eol).split(" ");
    if (header[1] !== "blob") throw new Error(`git cat-file did not answer a blob for ${p}: ${header.join(" ")}`);
    const size = Number(header[2]);
    let bytes = crlfToLf(out.subarray(eol + 1, eol + 1 + size));
    at = eol + 1 + size + 1;
    if (p === "Cargo.toml") bytes = Buffer.from(normalizeCargoToml(bytes.toString("utf8"), version), "utf8");
    if (p === "Cargo.lock") bytes = Buffer.from(normalizeCargoLock(bytes.toString("utf8"), version), "utf8");
    text += `${sha256(bytes)} ${p}\n`;
  }
  return { fingerprint: sha256(Buffer.from(text, "utf8")), files: paths.length, version };
}

module.exports = { programFingerprint, normalizeCargoToml, normalizeCargoLock, parseInputs, parseEmbeddedKeys, workspaceVersion, EXTRA_INPUTS };

if (require.main === module) {
  const args = process.argv.slice(2);
  const repoAt = args.indexOf("--repo");
  const repo = repoAt >= 0 ? path.resolve(args[repoAt + 1]) : path.resolve(__dirname, "..", "..");
  const rev = args.find((a, i) => !a.startsWith("--") && args[i - 1] !== "--repo");
  if (!rev) {
    console.error("usage: node scripts/lib/program-fingerprint.js <tag-or-commit> [--repo <path>]");
    process.exitCode = 2;
  } else {
    const r = programFingerprint(repo, rev);
    console.log(`${r.fingerprint}  (${rev}: ${r.files} files, version ${r.version} blanked)`);
  }
}
