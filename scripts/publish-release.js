#!/usr/bin/env node
/**
 * publish-release.js: publish a release, made as a draft by `just tag --release` (scripts/tag-release.js)
 * or by the first upload, and kept one by every upload step's `draft: true`, once every file it should
 * carry is on it. The tag's workflows run it: build-desktop.yml's `publish`
 * job once its own builds are up (waiting for the phone app's), and build-android.yml after the APKs
 * are up (publishing only when it finished last).
 *
 *   node scripts/publish-release.js <tag> [--wait-minutes=N] [--repo=owner/name]
 *       Publish the draft <tag> when every expected file is on it. While files are missing it asks
 *       again every 30 s for up to N minutes (default 0), then exits 1 naming them, nothing published.
 *   node scripts/publish-release.js <tag> --if-complete
 *       The same, but files still missing are not an error (exit 0): the job that uploads the last
 *       of them publishes it.
 *   node scripts/publish-release.js <tag> --expected
 *       Print the names a complete release carries, one a line.
 *
 * WHY (2026-12-04, BUG-460): GitHub published each release the moment its first build uploaded a
 * file, so for half an hour or more a release was listed with files still missing: the phone app's
 * APKs came about 12 minutes after it appeared and the data manifest about 35 minutes after, and a
 * phone that looked in between found no smaller update and downloaded the whole 162.6 MiB APK
 * instead of the 42.1 MiB update APK and the few files that changed. A self-hosted relay following
 * releases could meet a release without its relay binary the same way. Now a release is listed only
 * once it is whole: every app and server that reads the release list sees all of it or none of it.
 *
 * WHAT A COMPLETE RELEASE CARRIES is EXPECTED below, kept equal to what the workflows upload by
 * scripts/tests/publish-release.test.js (it reads their `files:` lists), so a file added to a workflow
 * and not here, or the other way round, fails that test before a release waits for nothing.
 *
 * A build that fails leaves its release a draft, on purpose: an incomplete release is never listed.
 * Re-run the failed job (its upload, then this script's publish, follow), or publish it as it is with
 * `gh release edit <tag> --draft=false` when what it lacks is known and acceptable (docs/ai/release.md).
 *
 * The commands go through one `run(cmd, args)` function, which the test replaces.
 */
'use strict';

const { spawnSync } = require('child_process');

/** The desktop builds (build-desktop.yml `build` matrix): each label's two bundles and raw program. */
const DESKTOP = [
  { label: 'windows-x64', program: 'HumanityOS-windows-x64.exe' },
  { label: 'linux-x64', program: 'HumanityOS-linux-x64' },
  { label: 'macos-arm64', program: 'HumanityOS-macos-arm64' },
  { label: 'macos-x64', program: 'HumanityOS-macos-x64' },
];
/** The headless relays (build-desktop.yml `relay` matrix). */
const RELAYS = ['linux-x64', 'linux-arm64'];
/** The phone app (build-android.yml): the whole APK, the update APK (the program alone, carrying the
 * data manifest it vouches for), and their checksums. */
const PHONE = [
  'HumanityOS-android-arm64.apk',
  'HumanityOS-android-arm64.apk.sha256',
  'HumanityOS-android-arm64-update.apk',
  'HumanityOS-android-arm64-update.apk.sha256',
];

/** The map packs (2026-12-09, docs/design/platforms.md S8): the phone app leaves them out of its first
 * download and fetches them from the release's own assets when the Maps page first needs them, so a
 * release is published only once every pack its catalog (data/maps/packs.json, read from this checkout,
 * which the tag's workflow checks out) names is on it; build-desktop.yml's bundle-data job uploads them.
 * A checkout without the catalog (a release from before it) waits for none. */
function mapPacks() {
  const fs = require('fs');
  const file = require('path').join(__dirname, '..', 'data', 'maps', 'packs.json');
  if (!fs.existsSync(file)) return [];
  const packs = JSON.parse(fs.readFileSync(file, 'utf8')).packs;
  if (!Array.isArray(packs) || packs.some((p) => typeof p.file !== 'string' || !p.file)) {
    throw new Refusal(`${file} does not read as a list of map packs (scripts/gen-map-pack-catalog.js writes it)`);
  }
  return packs.map((p) => p.file);
}

/** Every file a complete release `tag` carries before it is published (the signed release manifest,
 * added later by the operator's own step, is not among them). */
function expectedAssets(tag) {
  return [
    ...DESKTOP.flatMap(({ label, program }) => [`HumanityOS-${label}.tar.gz`, `HumanityOS-${label}.zip`, `HumanityOS-${label}-whole.zip`, program]),
    ...RELAYS.flatMap((label) => [`HumanityOS-relay-${label}`, `HumanityOS-relay-${label}.sha256`]),
    `HumanityOS-data-${tag}.tar.gz`,
    `data-manifest-${tag}.json`,
    'THIRD-PARTY-NOTICES.txt',
    ...mapPacks(),
    ...PHONE,
  ];
}

/** What a release may carry and is whole without, so nothing waits for it: each page's own words and the scripts without our
 * comments, for the servers without node that follow the releases (scripts/sync-web-root.sh; without it they send the repository's). */
const WITHOUT_WAITING = ['light-website.tar.gz'];

const TAG_SHAPE = /^v(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/;
const ASK_EVERY_MS = 30000;

function defaultRun(cmd, args) {
  const r = spawnSync(cmd, args, { encoding: 'utf8', shell: false });
  if (r.error) return { status: 127, stdout: '', stderr: String(r.error.message || r.error) };
  return { status: r.status, stdout: r.stdout || '', stderr: r.stderr || '' };
}

function defaultSleep(ms) {
  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
}

class Refusal extends Error {}

function parseArgs(argv) {
  const out = { tag: null, waitMinutes: 0, ifComplete: false, expected: false, repo: process.env.GITHUB_REPOSITORY || null };
  for (const a of argv) {
    if (a === '--if-complete') out.ifComplete = true;
    else if (a === '--expected') out.expected = true;
    else if (a.startsWith('--wait-minutes=')) {
      out.waitMinutes = Number(a.slice('--wait-minutes='.length));
      if (!Number.isFinite(out.waitMinutes) || out.waitMinutes < 0) throw new Refusal(`--wait-minutes needs a number of minutes, not "${a}"`);
    } else if (a.startsWith('--repo=')) out.repo = a.slice('--repo='.length);
    else if (!a.startsWith('--') && !out.tag) out.tag = a;
    else throw new Refusal(`unknown argument "${a}". Usage: node scripts/publish-release.js <tag> [--wait-minutes=N] [--if-complete] [--expected]`);
  }
  if (!out.tag || !TAG_SHAPE.test(out.tag)) throw new Refusal(`a release tag like v1.2.3 is needed, not "${out.tag || ''}"`);
  return out;
}

/** Do it. Returns { code, lines }. */
function publishRelease({ argv = [], run = defaultRun, sleep = defaultSleep, now = Date.now, log = () => {} }) {
  const lines = [];
  const say = (s) => {
    lines.push(s);
    log(s);
  };
  try {
    const opts = parseArgs(argv);
    const expected = expectedAssets(opts.tag);
    if (opts.expected) {
      expected.forEach(say);
      return { code: 0, lines };
    }
    const repo = opts.repo ? ['--repo', opts.repo] : [];
    const deadline = now() + opts.waitMinutes * 60000;
    for (;;) {
      const view = run('gh', ['release', 'view', opts.tag, '--json', 'isDraft,assets', ...repo]);
      let missing;
      if (view.status !== 0) {
        missing = null; // the release itself is not readable (not made yet, or the network)
      } else {
        const info = JSON.parse(view.stdout);
        if (!info.isDraft) {
          say(`${opts.tag} is published already.`);
          return { code: 0, lines };
        }
        // An asset still uploading is listed with another state than "uploaded".
        const have = new Set((info.assets || []).filter((a) => !a.state || a.state === 'uploaded').map((a) => a.name));
        missing = expected.filter((name) => !have.has(name));
      }
      if (missing && missing.length === 0) {
        const edit = run('gh', ['release', 'edit', opts.tag, '--draft=false', ...repo]);
        if (edit.status !== 0) throw new Refusal(`every file is on ${opts.tag}, but publishing it failed: ${edit.stderr.trim()}\n  Retry with: gh release edit ${opts.tag} --draft=false`);
        say(`published ${opts.tag}: all ${expected.length} files are on it.`);
        return { code: 0, lines };
      }
      const what = missing ? `still without ${missing.join(', ')}` : `not readable (${view.stderr.trim() || `gh exit ${view.status}`})`;
      if (now() < deadline) {
        say(`${opts.tag} is ${what}; asking again in ${ASK_EVERY_MS / 1000} s.`);
        sleep(ASK_EVERY_MS);
        continue;
      }
      if (opts.ifComplete) {
        say(`${opts.tag} is ${what}, so it stays a draft for now: the job that uploads the last file publishes it.`);
        return { code: 0, lines };
      }
      throw new Refusal(
        `${opts.tag} is ${what}, so it stays a draft (an incomplete release is never listed).\n` +
          '  Re-run the build that failed: its upload, then this publish, follow. Or, when what it lacks is\n' +
          `  known and acceptable: gh release edit ${opts.tag} --draft=false (docs/ai/release.md).`,
      );
    }
  } catch (e) {
    if (!(e instanceof Refusal)) throw e;
    say(`x publish-release refused: ${e.message}`);
    return { code: 1, lines };
  }
}

module.exports = { publishRelease, expectedAssets, DESKTOP, RELAYS, PHONE, WITHOUT_WAITING };

if (require.main === module) {
  const { code } = publishRelease({ argv: process.argv.slice(2), log: (s) => console.log(s) });
  process.exitCode = code;
}
