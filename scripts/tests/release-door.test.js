// One door for releases: nothing but `just tag` (scripts/tag-release.js) may make a release tag.
//
// Why (2026-12-15): a v* tag starts the Build Desktop App workflow, so a tag IS a release, and
// `just tag` delivers the release build to the operator's PC before it tags (guard 8, 2026-12-12),
// so a release he does not have can never exist. Until 2026-12-15 the Justfile's `_commit` recipe
// ended with a `node -e` that ran `git tag v<Cargo.toml version>` and pushed it after every push,
// and `ship` bumped the patch version first, so every `just ship` cut a release around that door:
// v0.1589.1 to v0.1589.10 were all made that way, and he kept launching a build 174 files behind
// (operator: "What can we do to prevent this desync from happening?"). The tool guard
// (scripts/hooks/tool-guard.js rule 6) refuses a tag typed by hand, but it never sees a command a
// recipe or a script runs, so this test reads them all instead.
//
// What it reads: the Justfile, every script under scripts/ and tools/ (this folder's tests left
// out: they tag throwaway repositories, never this one) and the GitHub workflows. Comment lines are
// skipped, so a script may still describe what it refuses. What counts as making a release:
//   git-tag        `git tag <name>` in a shell line or a command string (`git tag -l`, a bare
//                  `git tag` and `git describe --tags` only read)
//   git-tag-argv   the same as an argument list: ['tag', x] or a git('tag', x) helper
//   tag-push       a push of a tag: refs/tags/, --tags, --follow-tags, or a tag pushed by name
//   gh-release     `gh release create`
// ALLOWED names each file that may, and why. An entry that no longer matches anything fails too,
// so the list can only shrink with the code.
//
// Runs in `just rig-tests` (discovery). PROVEN RED, 2026-12-15: the removed `_commit` line put back
// into the Justfile failed "nothing but tag-release.js makes a release tag" on git-tag (the
// `execSync('git tag '+tag)`) and tag-push (the `git push origin '+tag`); restored, green.

'use strict';

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');

const RULES = {
  'git-tag': [/\bgit(?:\s+-[Cc]\s+\S+)*\s+tag\s+(?![-|;&)]|$)/],
  'git-tag-argv': [/\[\s*['"`]tag['"`]\s*,/, /\bgit\w*\(\s*['"`]tag['"`]\s*,/],
  'tag-push': [
    /\bgit\b.*\bpush\b.*(?:refs\/tags\/|--tags\b|--follow-tags\b)/,
    /\[\s*['"`]push['"`].*refs\/tags\//,
    // A tag pushed by name: a version, a $tag/$TAG variable, or a name joined on ('push origin '+tag).
    /\bgit\s+push\s+\S+\s+(?:['"`]\s*\+|["']?\$\{?\w*(?:tag|TAG|ver|VER)|["']?v\d)/,
  ],
  'gh-release': [/\bgh\s+release\s+create\b/],
};

// file (repo-relative, forward slashes) -> { rule: why }
const ALLOWED = {
  'scripts/tag-release.js': {
    'git-tag': 'the one door: its refusal messages name the command it ran',
    'git-tag-argv': 'the one door: it tags after delivering the build to the operator\'s PC',
    'tag-push': 'the one door pushes the tag it made',
    'gh-release': 'the one door makes the draft release for the tag it made',
  },
  'scripts/ai-catalog.js': { 'gh-release': 'prints, never runs, the command for the assets-ai release (no v tag)' },
  'scripts/gen-makehuman-look.js': { 'gh-release': 'prints, never runs, the command for the garment texture pack release (no v tag)' },
  '.github/workflows/build-dxc.yml': { 'gh-release': 'the assets-dxc-* release of the shader compiler files (no v tag)' },
};

const EXTS = new Set(['.js', '.mjs', '.cjs', '.sh', '.bash', '.ps1', '.psm1', '.py', '.yml', '.yaml']);

function walk(dir, out) {
  if (!fs.existsSync(dir)) return out;
  for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, ent.name);
    if (ent.isDirectory()) {
      if (ent.name === 'node_modules' || ent.name === 'target') continue;
      if (full === path.join(ROOT, 'scripts', 'tests')) continue;
      walk(full, out);
    } else if (EXTS.has(path.extname(ent.name).toLowerCase())) {
      out.push(full);
    }
  }
  return out;
}

function filesToRead() {
  const files = [path.join(ROOT, 'Justfile')];
  for (const dir of ['scripts', 'tools', path.join('.github', 'workflows')]) walk(path.join(ROOT, dir), files);
  return files;
}

/** A whole line that is a comment in any of the languages read (JS, shell, Justfile, YAML, PowerShell, Python). */
function isComment(line) {
  const t = line.trim();
  return t.startsWith('//') || t.startsWith('/*') || t.startsWith('*') || t.startsWith('#') || t.startsWith('<#');
}

/** Every [rule, lineNumber, text] in `text` that makes a release. */
function findReleaseMakers(text) {
  const hits = [];
  text.split(/\r?\n/).forEach((line, i) => {
    if (isComment(line)) return;
    for (const [rule, patterns] of Object.entries(RULES)) {
      if (patterns.some((re) => re.test(line))) hits.push([rule, i + 1, line.trim()]);
    }
  });
  return hits;
}

test('the scanner sees the auto-tag `_commit` had until 2026-12-15, and the forms around it', () => {
  // The exact line removed from the Justfile's `_commit` recipe.
  const removed = `    @node -e "const fs=require('fs'),{execSync}=require('child_process');const v=fs.readFileSync('Cargo.toml','utf8').match(/^version = \\"(.+)\\"/m)[1];const tag='v'+v;try{execSync('git rev-parse '+tag,{stdio:'ignore'});console.log('Tag '+tag+' already exists');}catch(e){try{execSync('git tag '+tag,{stdio:'inherit'});execSync('git push origin '+tag,{stdio:'inherit'});console.log('Tagged and pushed '+tag+' to origin (the forge mirror pulls it)');}catch(err){console.warn('Tag failed: '+err.message);}}"`;
  const rules = findReleaseMakers(removed).map((h) => h[0]);
  assert.ok(rules.includes('git-tag'), `the removed line's git tag not seen: ${rules}`);
  assert.ok(rules.includes('tag-push'), `the removed line's tag push not seen: ${rules}`);

  const makers = {
    'git tag v1.2.3': 'git-tag',
    'git tag "v$VER"': 'git-tag',
    'git -C "$dir" tag $TAG': 'git-tag',
    "execSync(`git tag ${tag}`)": 'git-tag',
    "spawnSync('git', ['tag', tag])": 'git-tag-argv',
    "git('tag', tag)": 'git-tag-argv',
    'git push origin refs/tags/v1.2.3': 'tag-push',
    'git push --follow-tags origin main': 'tag-push',
    'git push origin --tags': 'tag-push',
    'git push origin "$TAG"': 'tag-push',
    'git push origin v1.2.3': 'tag-push',
    "['git', ['push', 'origin', `refs/tags/${tag}`]]": 'tag-push',
    'gh release create v1.2.3 --notes-file n.md': 'gh-release',
  };
  for (const [line, rule] of Object.entries(makers)) {
    assert.ok(findReleaseMakers(line).some((h) => h[0] === rule), `${JSON.stringify(line)} not seen as ${rule}`);
  }

  const readers = [
    'git tag -l "v*"',
    'git tag --list',
    'git tag --points-at HEAD',
    "execSync('git tag')",
    'git tag | grep v0',
    'git describe --tags --abbrev=0',
    'git push origin main',
    'git push origin "$branch"',
    "for (const k of ['program', 'tag']) {}",
    'const tag = gitArgs(segment, \'tag\');',
    '# then gh release create v<version> --notes-file notes.md',
    '// `git tag v1.2.3` is refused by the tool guard',
    ' * (`git tag v1.2.3`, a tag pushed by hand, `gh release create v1.2.3`)',
  ];
  for (const line of readers) {
    assert.deepStrictEqual(findReleaseMakers(line), [], `${JSON.stringify(line)} wrongly seen as making a release`);
  }
});

test('nothing but tag-release.js makes a release tag', () => {
  const found = [];
  const used = new Set();
  for (const file of filesToRead()) {
    const rel = path.relative(ROOT, file).split(path.sep).join('/');
    for (const [rule, line, text] of findReleaseMakers(fs.readFileSync(file, 'utf8'))) {
      if (ALLOWED[rel] && ALLOWED[rel][rule]) {
        used.add(`${rel} ${rule}`);
        continue;
      }
      found.push(`${rel}:${line} (${rule}): ${text.slice(0, 160)}`);
    }
  }
  assert.deepStrictEqual(
    found,
    [],
    'Only `just tag` (scripts/tag-release.js) may make a release tag: it delivers the build to the ' +
      "operator's PC first. Remove these, or release through the release skill:\n  " + found.join('\n  '),
  );
  const stale = [];
  for (const [rel, rules] of Object.entries(ALLOWED)) {
    for (const rule of Object.keys(rules)) if (!used.has(`${rel} ${rule}`)) stale.push(`${rel} ${rule}`);
  }
  assert.deepStrictEqual(stale, [], `ALLOWED entries that no longer match anything (remove them): ${stale.join(', ')}`);
});

module.exports = { findReleaseMakers, isComment };
