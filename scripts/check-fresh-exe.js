#!/usr/bin/env node
// Freshness guard for the release exe. Answers ONE question before anything
// boots the app: "is this binary actually the build I am about to make claims
// about?"
//
// Why this exists as a mechanical gate rather than a rule in someone's head:
// on 2026-07-30 `just launch-bg` shipped booting the newest v*_HumanityOS.exe
// ARCHIVE instead of the build that was just compiled, so an agent verifying a
// renderer change saw a clean boot from a binary that predated the change. That
// is the same failure class as v0.782-784 and v0.1029-1038, where releases
// shipped broken because the verification never exercised the real binary.
//
// HOW IT ANSWERS (since BUG-133, 2026-10-03): by CONTENT, not by date.
// build.rs hashes every compiled-in source into the binary (the source stamp;
// the list is FINGERPRINT_INPUTS in build.rs, the definition is at the top of
// scripts/lib/src-fingerprint.js). This gate hashes the same files in the tree
// it is run from and compares (the gate itself is judgeFresh in that file; this is
// its command line, and every rig runs it in its own process through runFreshGate):
//   1. the exe exists
//   2. it carries exactly one well-formed stamp
//   3. the stamp's fingerprint equals this tree's
// Anything else refuses, naming both fingerprints and which files differ.
//
// The DATE checks it used to make are gone, on purpose, because the content
// check answers both of their questions exactly and they only ever answered
// them approximately:
//   - "no compiled-in source is newer than the exe": a source EDITED after the
//     build now changes the tree's fingerprint, so it is caught by content; one
//     only TOUCHED (a git checkout, an editor re-save) no longer refuses a build
//     that does contain it. And the date check could not see what BUG-133 was:
//     a build of ANOTHER tree that happened to be newer passed as current.
//   - "not older than the newest v*_HumanityOS.exe archive": an older binary
//     whose stamp matches this tree IS this tree's build; an archive built from
//     the same sources has the same fingerprint, and one built from different
//     sources is a different tree, which (3) refuses whatever the dates say.
//
// Usage:
//   node scripts/check-fresh-exe.js [--exe PATH] [--tree DIR] [--quiet]
//        [--allow-other-build "<reason>"] [--json-out FILE]
//   node scripts/check-fresh-exe.js --print-manifest tree|exe [--exe PATH] [--tree DIR]
//
//   --tree DIR     compare against another checkout (default: the one this script is in),
//                  e.g. a worktree's build against the main checkout: --tree C:\Humanity
//   --allow-other-build "<reason>"
//                  run a DIFFERENT build on purpose (a red check against an old build).
//                  Passes, but prints loudly that the binary is not this tree; the rigs
//                  pass it through and record other_build in their manifest. Needs a reason.
//   --json-out F   write the verdict as JSON (what the rigs read; see runFreshGate)
//   --print-manifest tree|exe
//                  print the per-file manifest (sha256 + path), to diff two trees or a
//                  tree against a build by hand
// Exit 0 = safe to boot (this tree's build, or another build allowed on purpose).
// Exit 1 = refuse, with the exact rebuild command.

const fs = require("fs");
const path = require("path");
const PLAT = require("./lib/platform.js");
const FP = require("./lib/src-fingerprint.js");

const REPO = path.resolve(__dirname, "..");
const args = process.argv.slice(2);
const opt = (name, def) => {
  const i = args.indexOf(name);
  return i >= 0 && args[i + 1] !== undefined && !args[i + 1].startsWith("--") ? args[i + 1] : def;
};
const EXE = path.resolve(opt("--exe", PLAT.builtExe(REPO)));
const TREE = path.resolve(opt("--tree", REPO));
const JSON_OUT = opt("--json-out", null);
const PRINT = opt("--print-manifest", null);

function refuse(lines) {
  console.error("");
  for (const l of lines) console.error(l);
  console.error("");
  process.exit(1);
}

// ── --print-manifest: a hand tool, to diff two trees or a tree against a build ──
if (args.includes("--print-manifest")) {
  if (PRINT === "tree") {
    let tree;
    try {
      tree = FP.fingerprintTree(TREE);
    } catch (e) {
      refuse([`CANNOT FINGERPRINT THE TREE: ${e.message}`]);
    }
    process.stdout.write(tree.text);
    process.exit(0);
  }
  if (PRINT === "exe") {
    if (!fs.existsSync(EXE)) refuse([`NO BINARY: ${EXE} does not exist.`]);
    const exeInfo = FP.readExeStamp(EXE);
    if (exeInfo.stamps.length !== 1) refuse([`--print-manifest exe: ${EXE} carries ${exeInfo.stamps.length} valid stamps, not 1.`]);
    const s = exeInfo.stamps[0];
    process.stdout.write(FP.MANIFEST_HEADER + [...s.files].map(([p, h]) => `${h} ${p}\n`).join(""));
    process.exit(0);
  }
  refuse(["USAGE: --print-manifest tree   (this tree's per-file manifest)  or  --print-manifest exe   (the build's)"]);
}

// ── The verdict ──────────────────────────────────────────────────────────────
const g = FP.judgeFresh({ exe: EXE, tree: TREE, allowOther: FP.allowOtherFrom(args), quiet: args.includes("--quiet") });
if (JSON_OUT) fs.writeFileSync(JSON_OUT, JSON.stringify(g.record, null, 2));
for (const l of g.out) console.log(l);
for (const l of g.err) console.error(l);
process.exit(g.status);
