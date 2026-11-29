// THE SERVER FOR ARM64 LINUX (2026-11-28; operator: "Can we make arm64 servers that support
// HumanityOS? And would the non-game stuff run on a raspberry pi? What's the minimum
// requirements?"). Releases carry the headless relay for two machines, HumanityOS-relay-linux-x64
// and HumanityOS-relay-linux-arm64, built by one job on GitHub's x86-64 and arm64 runners
// (docs/reference/research/2026-11-28-arm64-server-build/ compares the routes), and every place
// that fetches the server picks the one for the machine it runs on and refuses a 32-bit system in
// words. Pure node and bash, no network, no build: runs in `just rig-tests`.
//
// Run: node --test scripts/tests/server-arm64.test.js
//
// What it holds:
//   1. The release workflow builds the relay on both machines with the same steps: the glibc check
//      (no newer than Debian 12's 2.36), the relay's test battery before anything is published,
//      a .sha256 naming the bare file, both published on tags; runnable by hand.
//   2. The deploy builds on the runner of the VPS's own kind.
//   3. provision-vps.sh and relay-follow-releases.sh choose with one function (the same text in
//      both), run here under bash for every machine: x86-64 and arm64 get their build, a 32-bit
//      system (armv7l, or a 32-bit Raspberry Pi OS on a 64-bit kernel) is refused, another 64-bit
//      processor builds from source. provision-vps.sh refuses before changing anything.
//   4. The self-hosting guide's download lines choose the same way, run here too, and no page
//      offers the x86-64 server alone.
// The follower's whole run on an arm64 and a 32-bit machine is in relay-follow.test.js.
//
// Each check was seen to fail on the tree before the change: the failure is written beside it.

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { spawnSync } = require("node:child_process");

// HOS_ARM64_ROOT points the checks at another copy of the files they read (how each was seen red:
// a folder holding the tree's copies from before the change).
const ROOT = process.env.HOS_ARM64_ROOT || path.resolve(__dirname, "..", "..");
const read = (rel) => fs.readFileSync(path.join(ROOT, rel), "utf8").replace(/\r\n/g, "\n");
const WINDOWS = process.platform === "win32";
const STUBS = path.join(__dirname, "fixtures", "relay-follow");

// Git for Windows' bash, not the WSL launcher in System32 that a bare "bash" can resolve to.
function bashPath() {
  if (!WINDOWS) return "bash";
  for (const p of ["C:/Program Files/Git/bin/bash.exe", "C:/Program Files/Git/usr/bin/bash.exe"]) {
    if (fs.existsSync(p)) return p;
  }
  return "bash";
}
const px = (p) => (WINDOWS ? p.replace(/\\/g, "/").replace(/^([A-Za-z]):/, (_, d) => `/${d.toLowerCase()}`) : p);

// The stand-ins for uname and getconf (scripts/tests/fixtures/relay-follow/), at LF, in a folder
// of their own put first on PATH.
const stubDir = fs.mkdtempSync(path.join(os.tmpdir(), "hos-arm64-stubs-"));
for (const f of ["uname", "getconf"]) {
  fs.writeFileSync(path.join(stubDir, f), fs.readFileSync(path.join(STUBS, f), "utf8").replace(/\r\n/g, "\n"));
  fs.chmodSync(path.join(stubDir, f), 0o755);
}
test.after(() => fs.rmSync(stubDir, { recursive: true, force: true }));

/** Run a bash snippet as if on `machine` with a `bits`-bit system. */
function onMachine(machine, bits, script) {
  const r = spawnSync(bashPath(), ["-c", 'export PATH="$STUB_DIR:$PATH"; ' + script], {
    encoding: "utf8",
    env: { ...process.env, STUB_DIR: px(stubDir), FAKE_MACHINE: machine, FAKE_LONG_BIT: bits },
  });
  return { code: r.status, out: `${r.stdout || ""}${r.stderr || ""}` };
}

/** One job of a workflow: its lines from `  <name>:` to the next job at the same indent. */
function job(yml, name) {
  const at = yml.indexOf(`\n  ${name}:\n`);
  assert.ok(at >= 0, `the workflow has a ${name} job`);
  const rest = yml.slice(at + 1);
  const next = rest.slice(1).search(/\n  [a-z][a-z0-9-]*:\n/);
  return next < 0 ? rest : rest.slice(0, next + 1);
}

/** One step of a job, from its `- name:` line to the next step. */
function step(jobText, name) {
  const at = jobText.indexOf(`- name: ${name}`);
  assert.ok(at >= 0, `the job has its "${name}" step`);
  const next = jobText.indexOf("\n      - ", at + 1);
  return jobText.slice(at, next < 0 ? undefined : next);
}

/** The matrix rows of a job: each `- os: X` row with its `label: Y`. */
function matrixRows(jobText) {
  const rows = [];
  const re = /- os: (\S+)\n\s+label: (\S+)/g;
  let m;
  while ((m = re.exec(jobText))) rows.push({ os: m[1], label: m[2] });
  return rows;
}

/** a <= b, as version numbers. */
function notNewer(a, b) {
  const pa = a.split(".").map(Number);
  const pb = b.split(".").map(Number);
  for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
    if ((pa[i] || 0) !== (pb[i] || 0)) return (pa[i] || 0) < (pb[i] || 0);
  }
  return true;
}

// ── 1. The release workflow ─────────────────────────────────────────────────────────────────────

// Seen red on build-desktop.yml as it was (one job on ubuntu-22.04 with the x64 name written in):
// "the relay is built on both machines: []", no matrix rows at all.
test("the release builds the relay on an x86-64 and an arm64 runner, with the same steps, and publishes both", () => {
  const yml = read(".github/workflows/build-desktop.yml");
  assert.match(yml, /^on:\n(?:.*\n)*?\s+workflow_dispatch:/m, "the workflow can be run by hand (workflow_dispatch)");
  const relay = job(yml, "relay");
  const rows = matrixRows(relay);
  assert.deepStrictEqual(
    rows,
    [{ os: "ubuntu-22.04", label: "linux-x64" }, { os: "ubuntu-22.04-arm", label: "linux-arm64" }],
    `the relay is built on both machines: ${JSON.stringify(rows)}`,
  );
  assert.match(relay, /^    runs-on: \$\{\{ matrix\.os \}\}$/m, "each row runs on its own runner");
  // The same steps for both: nothing in the job is limited to one machine.
  assert.ok(!/if: .*matrix\./.test(relay), "no step of the relay job is skipped for one machine");

  const build = step(relay, "Build headless relay");
  assert.match(build, /cargo build --release --features relay --no-default-features/);

  // The glibc check: present, and its ceiling no newer than Debian 12's 2.36, the oldest system a
  // self-hoster may run.
  const glibc = step(relay, "Check it starts on");
  assert.match(glibc, /objdump -T target\/release\/HumanityOS/, "the check reads the program's own glibc needs");
  const ceiling = /printf '%s\\n([0-9.]+)\\n' "\$need"/.exec(glibc);
  assert.ok(ceiling, "the check compares against a fixed glibc version");
  assert.ok(notNewer(ceiling[1], "2.36"), `the check allows glibc ${ceiling[1]}, newer than Debian 12's 2.36`);
  assert.ok(!/^\s+if:/m.test(glibc), "the glibc check runs on both machines");

  // The relay's test battery, on the machine the program is for, before anything is published.
  const tests = step(relay, "The relay's test battery");
  assert.match(tests, /cargo test --workspace --features relay --no-default-features --lib/, "the battery `just verify-relay` runs");
  assert.ok(!/^\s+if:/m.test(tests), "the test battery runs on both machines");
  const publishAt = relay.indexOf("- name: Publish to Release");
  assert.ok(publishAt > relay.indexOf("- name: The relay's test battery"), "the tests run before the program is published");
  assert.ok(publishAt > relay.indexOf("- name: Check it starts on"), "the glibc check runs before the program is published");

  // Staged under the machine's name, with a checksum that names the bare file (made inside dist/),
  // so `sha256sum -c` works beside a download.
  const stage = step(relay, "Stage artifact");
  assert.match(stage, /cp target\/release\/HumanityOS dist\/HumanityOS-relay-\$\{\{ matrix\.label \}\}/);
  assert.match(stage, /\(cd dist && sha256sum HumanityOS-relay-\$\{\{ matrix\.label \}\} > HumanityOS-relay-\$\{\{ matrix\.label \}\}\.sha256\)/, "the .sha256 is made inside dist/ and names the bare file");

  // Published on tags, both files, for every row.
  const publish = step(relay, "Publish to Release");
  assert.match(publish, /if: startsWith\(github\.ref, 'refs\/tags\/'\)/);
  const files = publish.split("files: |")[1] || "";
  for (const { label } of rows) {
    const expand = (s) => s.replace(/\$\{\{ matrix\.label \}\}/g, label);
    assert.ok(expand(files).includes(`dist/HumanityOS-relay-${label}\n`), `the ${label} program is published`);
    assert.ok(expand(files).includes(`dist/HumanityOS-relay-${label}.sha256`), `the ${label} checksum is published`);
  }
});

// The notices file is uploaded once per release, by one job, not by each relay machine (two jobs
// uploading one name would race). Seen red on the workflow as it was: "the relay job does not
// upload THIRD-PARTY-NOTICES.txt" (it was in the relay job's files).
test("THIRD-PARTY-NOTICES.txt is published once, by the release-wide job", () => {
  const yml = read(".github/workflows/build-desktop.yml");
  assert.ok(!job(yml, "relay").includes("THIRD-PARTY-NOTICES.txt\n"), "the relay job does not upload THIRD-PARTY-NOTICES.txt");
  const upload = step(job(yml, "bundle-data"), "Upload data bundle + manifest to GitHub release");
  assert.match(upload, /^\s+THIRD-PARTY-NOTICES\.txt$/m, "bundle-data uploads it");
});

// ── 2. The deploy ───────────────────────────────────────────────────────────────────────────────

// Seen red on deploy.yml as it was: "the plan reads the VPS's machine type" (the build ran on
// ubuntu-22.04 whatever the VPS was).
test("the deploy builds the relay on the runner of the VPS's own kind", () => {
  const yml = read(".github/workflows/deploy.yml");
  const plan = job(yml, "plan");
  assert.match(plan, /machine=\$\(\$SSH 'echo "\$\(uname -m\)\/\$\(getconf LONG_BIT\)"'\)/, "the plan reads the VPS's machine type");
  assert.match(plan, /runner: \$\{\{ steps\.plan\.outputs\.runner \}\}/, "and hands the runner on");
  assert.match(job(yml, "build"), /^    runs-on: \$\{\{ needs\.plan\.outputs\.runner \}\}$/m, "the build runs on that runner");
  const choose = /case "\$machine" in\n[\s\S]*?\n\s*esac/.exec(plan);
  assert.ok(choose, "the plan chooses with a case on the machine");
  for (const [machine, want] of [["x86_64/64", "runner=ubuntu-22.04"], ["aarch64/64", "runner=ubuntu-22.04-arm"]]) {
    const r = onMachine("x", "64", `machine='${machine}'; ${choose[0]}; echo "runner=$runner"`);
    assert.strictEqual(r.code, 0, r.out);
    assert.ok(r.out.trim().endsWith(want), `${machine} builds with ${want}: ${r.out}`);
  }
  const r = onMachine("x", "32", `machine='armv7l/32'; ${choose[0]}; echo "runner=$runner"`);
  assert.strictEqual(r.code, 1, `a 32-bit VPS fails the plan: ${r.out}`);
  assert.match(r.out, /64-bit x86-64 and arm64 systems only/);
});

// ── 3. The fetchers ─────────────────────────────────────────────────────────────────────────────

/** The text of a script's relay_asset function, from its first line to its closing brace. */
function relayAsset(rel) {
  const m = /^relay_asset\(\) \{\n[\s\S]*?\n\}\n/m.exec(read(rel));
  assert.ok(m, `${rel} defines relay_asset()`);
  return m[0];
}

const MACHINES = [
  // [uname -m, getconf LONG_BIT, exit code, RELAY_ASSET, what RELAY_WHY must say]
  ["x86_64", "64", 0, "HumanityOS-relay-linux-x64", null],
  ["aarch64", "64", 0, "HumanityOS-relay-linux-arm64", null],
  ["armv7l", "32", 1, "", /32-bit operating system \(armv7l, 32-bit\)\. The HumanityOS server needs a 64-bit one/],
  ["armv6l", "32", 1, "", /32-bit operating system/],
  // A 32-bit Raspberry Pi OS on a Pi 4's 64-bit kernel: uname -m alone says aarch64.
  ["aarch64", "32", 1, "", /32-bit operating system \(aarch64, 32-bit\)/],
  ["i686", "32", 1, "", /32-bit operating system/],
  ["riscv64", "64", 2, "", /no ready-made HumanityOS server for this computer \(riscv64, 64-bit\).*built from source/],
];

// Seen red on the scripts as they were: "scripts/provision-vps.sh defines relay_asset()" (both
// fetched HumanityOS-relay-linux-x64 whatever the machine).
test("provision-vps.sh and the release follower choose the server build with one function, for every machine", () => {
  const provision = relayAsset("scripts/provision-vps.sh");
  const follower = relayAsset("scripts/relay-follow-releases.sh");
  assert.strictEqual(provision, follower, "the two scripts' relay_asset() are the same text");
  for (const [machine, bits, code, asset, why] of MACHINES) {
    const r = onMachine(machine, bits, `${provision}\nrelay_asset; rc=$?; echo "rc=$rc"; echo "asset=$RELAY_ASSET"; echo "why=$RELAY_WHY"`);
    assert.strictEqual(r.code, 0, r.out);
    assert.match(r.out, new RegExp(`^rc=${code}$`, "m"), `${machine}/${bits}: ${r.out}`);
    assert.match(r.out, new RegExp(`^asset=${asset}$`, "m"), `${machine}/${bits}: ${r.out}`);
    if (why) assert.match(r.out, why, `${machine}/${bits}: ${r.out}`);
    if (code === 1) assert.match(r.out, /Raspberry Pi OS \(64-bit\)/, "a 32-bit refusal says what to install on a Pi");
  }
  // The names chosen are the names the release publishes.
  const labels = matrixRows(job(read(".github/workflows/build-desktop.yml"), "relay")).map((r) => `HumanityOS-relay-${r.label}`);
  assert.deepStrictEqual(MACHINES.filter((m) => m[3]).map((m) => m[3]), labels, "every build the fetchers choose is one the release publishes");
});

// Seen red on provision-vps.sh as it was: "provision-vps.sh has its machine check" (none: it
// fetched HumanityOS-relay-linux-x64 on any machine).
test("provision-vps.sh refuses a 32-bit system before changing anything, and fetches the build for its machine", () => {
  const sh = read("scripts/provision-vps.sh");
  // The script's commands, its comment lines blanked (a comment may name a command it never runs there).
  const code = sh.split("\n").map((l) => (/^\s*#/.test(l) ? "" : l)).join("\n");
  const gate = /^relay_rc=0\n[\s\S]*?\nfi\n/m.exec(code);
  assert.ok(gate, "provision-vps.sh has its machine check");
  const firstChange = Math.min(...["apt-get ", "dpkg ", "debconf-set-selections", "systemctl ", "install -"].map((w) => code.indexOf(w)).filter((i) => i >= 0));
  assert.ok(gate.index < firstChange, "provision-vps.sh decides the machine before apt-get or anything else that changes the system");
  // The check itself, under the script's own `set -euo pipefail`, for each machine.
  const fn = relayAsset("scripts/provision-vps.sh");
  for (const [machine, bits, code, asset] of MACHINES) {
    const r = onMachine(machine, bits, `set -euo pipefail\n${fn}\n${gate[0]}echo "went on with asset=$RELAY_ASSET"`);
    if (code === 1) {
      assert.strictEqual(r.code, 1, `${machine}/${bits} is refused: ${r.out}`);
      assert.match(r.out, /^!! this computer runs a 32-bit operating system/m);
      assert.ok(!r.out.includes("went on"), "nothing after the check runs");
    } else {
      assert.strictEqual(r.code, 0, `${machine}/${bits} goes on: ${r.out}`);
      assert.match(r.out, new RegExp(`went on with asset=${asset}$`, "m"));
    }
  }
  // The download is this machine's build; a machine with none builds from source.
  assert.match(code, /url="\$base\/latest\/download\/\$RELAY_ASSET"/);
  assert.match(code, /url="\$base\/download\/\$RELEASE_TAG\/\$RELAY_ASSET"/);
  assert.match(code, /elif \[ -z "\$RELAY_ASSET" \]; then\n\s+say "building relay from source: \$RELAY_WHY"/);
  assert.ok(!code.replace(fn, "").includes("HumanityOS-relay-linux-x64"), "no command outside relay_asset names the x86-64 build");
});

// ── 4. The self-hosting guide and the pages that point at the download ─────────────────────────

// Seen red on SELF-HOSTING.md as it was: "the guide chooses the build in at least two places
// (Option A and Production Setup), found 0" (it named HumanityOS-relay-linux-x64 only).
test("the self-hosting guide's download lines choose the build by machine, and no page offers the x86-64 server alone", () => {
  const doc = read("docs/admin/SELF-HOSTING.md");
  const blocks = doc.match(/case "\$\(uname -m\)\/\$\(getconf LONG_BIT\)" in\n[\s\S]*?\nesac/g) || [];
  assert.ok(blocks.length >= 2, `the guide chooses the build in at least two places (Option A and Production Setup), found ${blocks.length}`);
  for (const block of blocks) {
    for (const [machine, bits, code, asset] of MACHINES) {
      const r = onMachine(machine, bits, `${block}\necho "RELAY=\${RELAY:-}"`);
      assert.strictEqual(r.code, 0, r.out);
      assert.match(r.out, new RegExp(`^RELAY=${asset}$`, "m"), `${machine}/${bits}: ${r.out}`);
      if (code === 1) assert.match(r.out, /32-bit system: the server needs a 64-bit one/, `${machine}/${bits}: ${r.out}`);
    }
  }
  assert.match(doc, /## Run a node on a Raspberry Pi/, "the guide has its Raspberry Pi section");
  assert.match(doc, /Raspberry Pi OS \(64-bit\)/);
  // A download address written out for one machine skips the choice: none in the pages people copy from.
  for (const rel of ["docs/admin/SELF-HOSTING.md", "README.md", "web/home/technical.html"]) {
    assert.ok(!read(rel).includes("releases/latest/download/HumanityOS-relay-linux-x64"), `${rel} offers the x86-64 server's download alone`);
  }
});
