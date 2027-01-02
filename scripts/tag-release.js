#!/usr/bin/env node
/**
 * tag-release.js: tag HEAD with the version in Cargo.toml and push the tag, refusing every
 * way that has gone wrong before. This is `just tag`.
 *
 *   node scripts/tag-release.js                       tag HEAD v<version>, push the tag
 *   node scripts/tag-release.js --release notes.md    ... then gh release create v<version> --draft
 *                                                     --title v<version> --notes-file notes.md
 *
 * THE RELEASE IS A DRAFT UNTIL IT IS WHOLE (2026-12-04, BUG-460): the tag's workflows upload their
 * files to it and publish it once every one is there (scripts/publish-release.js). Until then GitHub
 * listed each release the moment its first file arrived, and a phone that looked in the next half hour
 * found no smaller update and downloaded the whole APK. The draft is made right after the tag push,
 * minutes before the first build uploads anything; every upload step says `draft: true`, which keeps
 * it a draft (softprops/action-gh-release publishes a draft at the end of a step otherwise).
 *   node scripts/tag-release.js --dry-run [...]       every check, then say what it would run
 *
 * WHY (CLAUDE.md "Sharing this checkout" and "git commit -F, never -m"):
 *   - 2026-08-25: a session tagged v0.1212.2 from its own arithmetic while Cargo.toml said
 *     0.1214.2 (another session had shipped three releases meanwhile).
 *   - 2026-09-29: a grep with no matches stopped a chain before the version was read, and
 *     the tag line after it still ran: a tag named just "v", and a release marked Latest.
 *   - 2026-06-11 and 06-12: a commit silently failed (PowerShell split its -m message) and
 *     the tag and release that followed landed on the PREVIOUS commit (v0.415.0, v0.421.1).
 * So the number is READ, never typed; nothing is tagged unless every check passes first;
 * and nothing here ever runs `git commit`.
 *
 * REFUSES (each before anything is changed), with exit 1:
 *   1. Cargo.toml's [package] version is missing, empty or not plain X.Y.Z.
 *   2. HEAD's committed Cargo.toml says a different version (a bump not committed yet, or
 *      a commit that failed and left HEAD on the previous release: the v0.415.0 case).
 *   3. The tag v<version> already exists here.
 *   4. The tag already exists on origin, or origin cannot be asked (offline: nothing is
 *      tagged rather than guessing).
 *   5. HEAD is not on origin/main yet: the safe order pushes main first, so the release
 *      builds a commit that main has (CLAUDE.md's pattern: commit, push main, then tag).
 *   6. With --release: the notes file is missing or empty, or `gh` is not installed.
 *   7. This is a worktree, not the main checkout: the operator's exe lives in the main checkout
 *      (C:\Humanity), and a build archived from a worktree lands in the worktree's own folder.
 *   8. The operator's exe cannot be made to hold exactly this tree's code. `check-delivery.js
 *      --fix` runs BEFORE the tag: it archives a waiting release build of this tree into his
 *      taskbar copy, and refuses when no such build exists (the release is built, and checked,
 *      before it is tagged). So a tag never exists that his PC does not have.
 * Never deletes or moves a tag (the never-delete, never-re-tag rule).
 *
 * WHY 7 AND 8 (2026-12-12, the operator: "What can we do to prevent this desync from
 * happening?"): v0.1589.9 was tagged in the same second as its commit and v0.1589.10 on a commit
 * that arrived from elsewhere; neither was ever built on his PC, and he kept launching the build
 * from before both, 174 files behind. Delivering was a separate last step of the release skill
 * that any other path skipped. scripts/hooks/tool-guard.js refuses a release tag made by hand
 * (`git tag v1.2.3`, a tag pushed by hand, `gh release create v1.2.3`), so this is the one door.
 * PROVEN RED, 2026-12-12: guard 8 removed failed 2 tests (the delivery before the tag, and the
 * missing build); a failed delivery ignored, 1; guard 7 removed, 1 (the worktree); the dry run
 * archiving, 1. Each restored after its run.
 *
 * The commands go through one `run(cmd, args)` function, which scripts/tests/
 * tag-release.test.js replaces so it can record pushes and gh calls instead of making them.
 *
 * PROVEN RED, 2026-10-19: each guard removed in turn, scripts/tests/tag-release.test.js
 * run, the guard restored. Every removal failed at least one test. With guard 2 gone, the
 * test's repo (HEAD committed at 1.2.3, Cargo.toml edited to 1.2.4) printed
 *   tagged v1.2.4 at 4a3d1bc / pushed v1.2.4 to origin
 * a tag naming a version the tagged commit does not contain: the 2026-08-25 mislabel.
 * The others: the X.Y.Z shape, the empty version, the local tag, the origin tag, origin
 * unreachable (also failing the real-command test), HEAD not on origin/main, the notes
 * file, gh missing, and the push-failure message.
 */
'use strict';

const fs = require('fs');
const path = require('path');
const { spawnSync } = require('child_process');

const VERSION_SHAPE = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/;

/** The `version = "..."` line of one table (`[package]`, `[workspace.package]`) in a Cargo.toml's
 * text: the version, `{ workspace: true }` for `version.workspace = true`, or null. */
function tableVersion(text, table) {
  const start = text.search(new RegExp(`^\\[${table.replace('.', '\\.')}\\]\\s*$`, 'm'));
  if (start < 0) return null;
  for (const line of text.slice(start).split('\n').slice(1)) {
    if (/^\s*\[/.test(line)) break; // the next table
    const m = /^\s*version\s*=\s*"([^"]*)"\s*(#.*)?$/.exec(line);
    if (m) return m[1];
    if (/^\s*version\s*\.\s*workspace\s*=\s*true\s*(#.*)?$/.test(line) || /^\s*version\s*=\s*\{\s*workspace\s*=\s*true\s*\}/.test(line)) return { workspace: true };
  }
  return null;
}

/** The [package] version in a Cargo.toml's text, or null. Since the crate split's rung 1
 * (2026-11-01) the package takes it from the workspace (`version.workspace = true`), so it is
 * [workspace.package]'s, the one version every member carries. */
function packageVersion(toml) {
  const text = String(toml).replace(/\r\n/g, '\n');
  const v = tableVersion(text, 'package');
  if (v && typeof v === 'object') {
    const w = tableVersion(text, 'workspace.package');
    return typeof w === 'string' ? w : null;
  }
  return v;
}

function defaultRun(cmd, args, opts = {}) {
  const r = spawnSync(cmd, args, { cwd: opts.cwd, encoding: 'utf8', shell: false });
  if (r.error) return { status: 127, stdout: '', stderr: String(r.error.message || r.error) };
  return { status: r.status, stdout: r.stdout || '', stderr: r.stderr || '' };
}

class Refusal extends Error {}

function parseArgs(argv) {
  const out = { release: null, dryRun: false };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === '--release') {
      out.release = argv[++i];
      if (!out.release) throw new Refusal('--release needs a notes file: just tag --release notes.md');
    } else if (a === '--dry-run') {
      out.dryRun = true;
    } else {
      throw new Refusal(`unknown argument "${a}". Usage: just tag [--release <notes-file>] [--dry-run]`);
    }
  }
  return out;
}

/**
 * Do it. Returns { code, lines, tag }. `run` is the command runner; `cwd` the checkout.
 */
function tagRelease({ cwd, argv = [], run = defaultRun, log = () => {}, platform = process.platform }) {
  const lines = [];
  const say = (s) => {
    lines.push(s);
    log(s);
  };
  const git = (...args) => run('git', args, { cwd });
  try {
    const opts = parseArgs(argv);

    // 1. The version, read from the file.
    let toml;
    try {
      toml = fs.readFileSync(path.join(cwd, 'Cargo.toml'), 'utf8');
    } catch {
      throw new Refusal('there is no Cargo.toml here; run `just tag` from the repository root.');
    }
    const version = packageVersion(toml);
    if (version === null || version === '') {
      throw new Refusal('Cargo.toml has no [package] version (or it is empty), so there is no number to tag. Nothing was tagged.');
    }
    if (!VERSION_SHAPE.test(version)) {
      throw new Refusal(`Cargo.toml's version is "${version}", which is not a plain X.Y.Z version. Nothing was tagged.`);
    }
    const tag = `v${version}`;

    // 2. HEAD must carry the same number: the bump is committed, and HEAD is the commit
    //    that was meant (not the one before a commit that silently failed).
    const head = git('show', 'HEAD:Cargo.toml');
    if (head.status !== 0) {
      throw new Refusal(`could not read Cargo.toml at HEAD (${head.stderr.trim() || 'no commit?'}). Nothing was tagged.`);
    }
    const headVersion = packageVersion(head.stdout);
    if (headVersion !== version) {
      throw new Refusal(
        `Cargo.toml says ${version} but the commit you would tag (HEAD) says ${headVersion || 'nothing'}.\n` +
          '  Either the version bump is not committed yet, or the last commit failed and HEAD is\n' +
          '  still the previous release (how v0.415.0 and v0.421.1 landed on the wrong commit).\n' +
          '  Commit the bump first (stage Cargo.toml, Cargo.lock and the stamp files by name,\n' +
          '  git commit -F <file>), push main, then run `just tag` again. Nothing was tagged.',
      );
    }

    // 3. Not already a tag here.
    if (git('rev-parse', '-q', '--verify', `refs/tags/${tag}`).status === 0) {
      throw new Refusal(
        `the tag ${tag} already exists in this checkout. Tags are never moved or re-made here:\n` +
          '  bump to the next version (node scripts/bump-version.js patch), commit, push, tag that.',
      );
    }

    // 4. Not already a tag on origin (and origin must answer).
    const remote = git('ls-remote', '--tags', 'origin', `refs/tags/${tag}`);
    if (remote.status !== 0) {
      throw new Refusal(
        `could not ask origin whether ${tag} exists (${remote.stderr.trim() || `exit ${remote.status}`}).\n` +
          '  Nothing was tagged. Check the network and `git remote -v`, then run `just tag` again.',
      );
    }
    if (remote.stdout.trim()) {
      throw new Refusal(
        `origin already has the tag ${tag} (another session shipped this number first?).\n` +
          '  Bump to the next version, commit, push main, and tag that. Nothing was tagged.',
      );
    }

    // 5. HEAD is on origin/main.
    const onMain = git('merge-base', '--is-ancestor', 'HEAD', 'origin/main');
    if (onMain.status !== 0) {
      throw new Refusal(
        (onMain.status === 1
          ? 'HEAD is not on origin/main yet.'
          : `could not compare HEAD with origin/main (${onMain.stderr.trim() || `exit ${onMain.status}`}).`) +
          '\n  Push main first (git push origin main), so the release builds a commit main has. Nothing was tagged.',
      );
    }

    // 6. The release notes and gh, before anything is pushed.
    let notes = null;
    if (opts.release) {
      notes = path.resolve(cwd, opts.release);
      let size = -1;
      try {
        size = fs.statSync(notes).size;
      } catch {
        /* missing */
      }
      if (size <= 0) {
        throw new Refusal(`the release notes file ${opts.release} is ${size < 0 ? 'missing' : 'empty'}. Write it first. Nothing was tagged.`);
      }
      if (run('gh', ['--version'], { cwd }).status !== 0) {
        throw new Refusal('--release needs the GitHub CLI (gh), which did not run. Nothing was tagged.');
      }
    }

    // 7. The main checkout, where the operator's exe lives: a worktree's git folder is not the
    //    common one.
    const gitDir = git('rev-parse', '--git-dir');
    const common = git('rev-parse', '--git-common-dir');
    if (gitDir.status === 0 && common.status === 0 && path.resolve(cwd, gitDir.stdout.trim()) !== path.resolve(cwd, common.stdout.trim())) {
      throw new Refusal(
        'this is a worktree. A release is tagged in the main checkout, where the operator\'s exe lives:\n' +
          '  a build archived here would land in this worktree\'s folder and never reach him.\n' +
          '  Merge the work to main, build the release there, and run `just tag` there. Nothing was tagged.',
      );
    }

    // 7b. No path changes kind (BUG-431, 2026-12-17): a device holding a path as a file can never
    //     move in a release where it is a folder, nor the reverse, so such a release is refused
    //     here (scripts/check-path-kinds.js, against every path the release's folders ever held).
    const kinds = run('node', [path.join(cwd, 'scripts', 'check-path-kinds.js')], { cwd });
    if (kinds.status !== 0) {
      throw new Refusal(String(kinds.stderr || kinds.stdout || '').trim() || 'scripts/check-path-kinds.js did not pass. Nothing was tagged.');
    }

    // 8. The operator's exe holds exactly this tree's code BEFORE the tag exists: a waiting
    //    release build is archived into his taskbar copy, and a missing or stale one refuses.
    const delivery = path.join(cwd, 'scripts', 'check-delivery.js');
    const notBuilt = (out) =>
      'there is no release build of exactly this tree, so the operator\'s PC cannot have this release.\n' +
      '  Build it and run its checks first (the release skill, steps 2 and 3:\n' +
      '  cargo build --features native --release), then run `just tag` again. Nothing was tagged.' +
      (out ? `\n  The delivery check said: ${out}` : '');
    const firstProblem = (out) => (String(out).split('\n').find((l) => /NOT (BUILT|DELIVERED)|NO STAMP/.test(l)) || '').trim();
    if (opts.dryRun) {
      const d = run('node', [delivery], { cwd });
      if (d.status !== 0 && /NOT BUILT/.test(d.stdout)) throw new Refusal(notBuilt(firstProblem(d.stdout)));
      say(d.status === 0 ? 'delivery: the operator\'s exe already holds this tree\'s code' : 'delivery: would archive the waiting release build into the operator\'s exe first');
    } else {
      const d = run('node', [delivery, '--fix'], { cwd });
      if (d.status !== 0) throw new Refusal(notBuilt(firstProblem(d.stdout)));
      say('delivered: the operator\'s exe holds exactly this tree\'s code (check-delivery.js --fix)');
      if (platform !== 'win32') {
        say('  (this delivered this computer\'s own build; the Windows PC takes this tag\'s exe with `just deliver-release` once its Build Desktop run has uploaded it)');
      }
    }

    const sha = git('rev-parse', '--short', 'HEAD').stdout.trim();
    const steps = [
      ['git', ['tag', tag]],
      ['git', ['push', 'origin', `refs/tags/${tag}`]],
    ];
    const create = ['release', 'create', tag, '--draft', '--title', tag, '--notes-file'];
    if (notes) steps.push(['gh', [...create, notes]]);

    if (opts.dryRun) {
      say(`dry run: every check passed for ${tag} at ${sha}. Would run:`);
      for (const [c, a] of steps) say(`  ${c} ${a.join(' ')}`);
      return { code: 0, lines, tag };
    }

    // Tag, push, release. Each failure says exactly what state it left.
    let r = git('tag', tag);
    if (r.status !== 0) {
      throw new Refusal(`git tag ${tag} failed: ${r.stderr.trim()}. Nothing was pushed.`);
    }
    say(`tagged ${tag} at ${sha}`);
    r = git('push', 'origin', `refs/tags/${tag}`);
    if (r.status !== 0) {
      throw new Refusal(
        `the tag ${tag} exists here but the push failed: ${r.stderr.trim()}\n` +
          `  Push it again with: git push origin refs/tags/${tag}\n` +
          '  Do not delete or move the tag.',
      );
    }
    say(`pushed ${tag} to origin`);
    if (notes) {
      r = run('gh', [...create, notes], { cwd });
      if (r.status !== 0) {
        throw new Refusal(
          `${tag} is tagged and pushed, but gh release create failed: ${r.stderr.trim()}\n` +
            `  Retry with: gh release create ${tag} --draft --title ${tag} --notes-file ${opts.release}`,
        );
      }
      say(`released ${tag} as a draft: its workflows publish it once every file is on it (scripts/publish-release.js)`);
    }
    // Which ship this release has, so the servers can say when the released game cannot come in.
    r = run('node', [path.join(cwd, 'scripts', 'released-ship.js')], { cwd });
    say(r.status === 0 ? r.stdout.trim() : `the ship of ${tag} is not written down (${(r.stderr || '').trim()}): run node scripts/released-ship.js and commit data/server/released_ship.json`);
    say('Next: gh release list --limit 3  (the new release is a Draft until its builds finish; nothing stray, and Latest is the release before it until then)');
    return { code: 0, lines, tag };
  } catch (e) {
    if (!(e instanceof Refusal)) throw e;
    say(`x just tag refused: ${e.message}`);
    return { code: 1, lines, tag: null };
  }
}

module.exports = { tagRelease, packageVersion, defaultRun };

if (require.main === module) {
  const root = (() => {
    const r = defaultRun('git', ['rev-parse', '--show-toplevel'], { cwd: process.cwd() });
    return r.status === 0 ? r.stdout.trim() : process.cwd();
  })();
  const { code } = tagRelease({ cwd: root, argv: process.argv.slice(2), log: (s) => console.log(s) });
  process.exitCode = code;
}
