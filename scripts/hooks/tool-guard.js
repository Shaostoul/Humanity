#!/usr/bin/env node
// PreToolUse hook for the shell and file-writing tools (wired in .claude/settings.json), 2026-10-22.
//
// The operator approved this on 2026-10-22 ("Sounds like a great idea. Do that, please."):
// the project's standing rules, which until now lived only as sentences in CLAUDE.md and were
// broken often enough to cost real work, are refused mechanically before the command runs.
//
//   1. Sweeping the shared checkout: `git add -A`, `git add .`, `git add -u`, `git commit -a`,
//      a pathless `git stash`, `git reset --hard`, `git checkout -- .`, `git restore .`.
//      Two or three Claude sessions share C:\Humanity; a sweep took another session's work
//      into the wrong commit three times on 2026-07-30. A worktree under .claude/worktrees is
//      one agent's alone, so these are allowed there. A sweep with explicit paths
//      (`git add -A -- app/web`) is not a sweep and is allowed everywhere.
//   2. `cargo fmt` and `rustfmt` in any form: the repo is not rustfmt-clean and a whole-crate
//      fmt rewrites ~240 files and breaks the theme lint.
//   3. PowerShell writing a repo file (Set-Content, Add-Content, Out-File, `>`): PowerShell 5.1
//      reads BOM-less UTF-8 as Windows-1252 and writes a byte-order mark back, garbling every
//      non-ASCII character. Writes into the temp or scratchpad folders are allowed.
//   4. Backticks inside a double-quoted string in a Bash command, or in an unquoted heredoc:
//      bash runs them as commands. Markdown in a `node -e "..."` string ran `just launch-bg`
//      and emptied text in PRIORITIES.md twice on 2026-10-22. Only a single backslash (\`)
//      escapes one: through Claude Code's shell tool `\\\`` RAN (2026-11-08), so a backtick after
//      two or more backslashes is refused too.
//   5. On Windows, cargo's output filtered by a path written with forward slashes only
//      (`cargo check 2>&1 | grep "^src/.*error"`): cargo and rustc print `src\gui\x.rs` there, so
//      the filter matches nothing and a build with errors looks clean (2026-12-10: six type errors
//      hidden, a second ten-minute compile to find them; the operator: "This seems to come up a
//      lot"). Filtering on the message, or a path pattern that takes both separators, passes.
//   6. A release made by hand: `git tag v1.2.3`, a version tag pushed by hand, `gh release create
//      v1.2.3` (which makes the tag on GitHub when it is missing), or a version tag deleted. Only
//      `just tag` (scripts/tag-release.js) makes one, because it delivers the build to the
//      operator's PC first (2026-12-12: two releases tagged around it never reached him). Tags are
//      shared by every worktree, so this holds in worktrees too. Listing tags, and the asset
//      releases (`assets-...`), are not releases and pass. Proven red 2026-12-12: the rule removed
//      failed nine cases, the gh check alone one.
//
//   7. A session another session launched, working in the shared checkout instead of a worktree of
//      its own (2026-12-21): scripts/hooks/main-checkout.js, which says why and who it holds.
//   8. On Windows, `git worktree add` outside .claude/worktrees (2026-12-22). Cargo finds the build
//      slot's settings by looking up the folders, so a build in a scratchpad worktree never waits
//      its turn: one held 10 GB while 21 compiles waited. The disk guard does not see it either.
//
// Exit 2 refuses the command and shows the reason to the agent; exit 0 lets it run. Any error
// inside this script lets the command run (fail open): a broken guard must never stop work.
// Test it with `node scripts/tests/tool-guard.test.js`.
'use strict';

const path = require('path');
const mainCheckout = require('./main-checkout.js');

/**
 * The simple commands of a command line: cut at `||`, `&&`, `;`, `|` and newlines, but only outside
 * quotes and backslash escapes, so a quoted argument stays one argument. (A plain split cut the
 * grep pattern "fmt\|git add -A\|seed" apart and refused the search as a sweep, 2026-10-25.)
 */
function segments(command) {
  const out = [];
  let cur = '';
  let quote = null;
  for (let i = 0; i < command.length; i++) {
    const c = command[i];
    if (quote) {
      cur += c;
      if (c === '\\' && quote === '"' && i + 1 < command.length) cur += command[++i];
      else if (c === quote) quote = null;
      continue;
    }
    if (c === '\\' && i + 1 < command.length) {
      cur += c + command[++i];
      continue;
    }
    if (c === '"' || c === "'") {
      quote = c;
      cur += c;
      continue;
    }
    const pair = command.slice(i, i + 2);
    if (pair === '||' || pair === '&&') {
      out.push(cur);
      cur = '';
      i++;
      continue;
    }
    if (c === '|' || c === ';' || c === '\n') {
      out.push(cur);
      cur = '';
      continue;
    }
    cur += c;
  }
  out.push(cur);
  return out;
}

/**
 * The command's pipelines: split on `;`, `&&`, `||` and new lines outside quotes, a single `|`
 * kept (so each pipeline's own segments come from `segments`).
 */
function pipelines(command) {
  const out = [];
  let cur = '';
  let quote = null;
  for (let i = 0; i < command.length; i++) {
    const c = command[i];
    if (quote) {
      cur += c;
      if (c === '\\' && quote === '"' && i + 1 < command.length) cur += command[++i];
      else if (c === quote) quote = null;
      continue;
    }
    if (c === '\\' && i + 1 < command.length) {
      cur += c + command[++i];
      continue;
    }
    if (c === '"' || c === "'") {
      quote = c;
      cur += c;
      continue;
    }
    const pair = command.slice(i, i + 2);
    if (pair === '||' || pair === '&&') {
      out.push(cur);
      cur = '';
      i++;
      continue;
    }
    if (c === ';' || c === '\n') {
      out.push(cur);
      cur = '';
      continue;
    }
    cur += c;
  }
  out.push(cur);
  return out;
}

/** True when `dir` is inside an agent worktree (one agent's alone) rather than the shared checkout. */
function inWorktree(dir) {
  return /[\\/]\.claude[\\/]worktrees[\\/]/i.test(String(dir || '') + path.sep);
}

/** The folder a git command acts on: `git -C <dir>`, else a leading `cd <dir>`, else the hook's cwd. */
function gitDir(segment, fullCommand, cwd) {
  const c = segment.match(/\bgit\s+-C\s+("([^"]+)"|'([^']+)'|(\S+))/);
  if (c) return c[2] || c[3] || c[4];
  const cd = fullCommand.match(/(?:^|&&|;)\s*cd\s+("([^"]+)"|'([^']+)'|(\S+))/);
  if (cd) return cd[2] || cd[3] || cd[4];
  return cwd;
}

/** Tokens of one simple command, quotes removed (good enough for flags and paths). */
function tokens(segment) {
  const out = [];
  const re = /"([^"]*)"|'([^']*)'|(\S+)/g;
  let m;
  while ((m = re.exec(segment))) out.push(m[1] !== undefined ? m[1] : m[2] !== undefined ? m[2] : m[3]);
  return out;
}

/** The arguments after `git [-C dir] [-c k=v]... <sub>`, or null when this is not that git subcommand. */
function gitArgs(segment, sub) {
  const t = tokens(segment);
  let i = t.findIndex((x) => x === 'git' || /[\\/]git(\.exe)?$/i.test(x));
  if (i < 0) return null;
  i++;
  while (i < t.length && (t[i] === '-C' || t[i] === '-c' || t[i] === '--git-dir' || t[i] === '--work-tree')) i += 2;
  if (t[i] !== sub) return null;
  return t.slice(i + 1);
}

const WHOLE_TREE = new Set(['.', ':/', ':', '*', './', ':/*']);

/** A game release's tag name: v<major>.<minor>.<patch>, alone or as refs/tags/... */
const RELEASE_TAG = /^(refs\/tags\/)?v\d+\.\d+\.\d+$/;
const BY_HAND = 'A release tag is made only by `just tag` (scripts/tag-release.js), which first delivers the release build to the operator\'s PC, so his game is never behind a release (2026-12-12: v0.1589.9 and v0.1589.10 were tagged around it and never reached him). Run `just tag` (`just tag --release <notes-file>` for the GitHub release) instead.';

/** Release tags and releases made by hand (rule 6). Not skipped in worktrees: tags are shared. */
function checkReleaseByHand(segment) {
  const problems = [];
  const tag = gitArgs(segment, 'tag');
  if (tag) {
    const listing = tag.some((a) => /^(-l|--list|-n\d*|-v|--verify|--contains|--no-contains|--merged|--no-merged|--points-at)$/.test(a) || /^--(sort|format|contains|points-at)=/.test(a));
    const deleting = tag.some((a) => a === '-d' || a === '--delete');
    if (tag.some((a) => RELEASE_TAG.test(a)) && (deleting || !listing)) {
      problems.push(deleting ? 'A release tag is never deleted or moved (the never-delete, never-re-tag rule): bump to the next version and tag that with `just tag`.' : BY_HAND);
    }
  }
  const push = gitArgs(segment, 'push');
  if (push && push.some((a) => RELEASE_TAG.test(a.replace(/^\+/, '').split(':').pop()) || a === '--tags' || a === '--follow-tags')) problems.push(BY_HAND);
  const t = tokens(segment);
  const gh = t.findIndex((x) => x === 'gh' || /[\\/]gh(\.exe)?$/i.test(x));
  if (gh >= 0 && t[gh + 1] === 'release' && t[gh + 2] === 'create' && RELEASE_TAG.test(t[gh + 3] || '')) problems.push(BY_HAND);
  return problems;
}

function checkGit(command, cwd) {
  const problems = [];
  for (const segment of segments(command)) {
    problems.push(...checkReleaseByHand(segment));
    const dir = gitDir(segment, command, cwd);
    if (inWorktree(dir)) continue;

    const add = gitArgs(segment, 'add');
    if (add) {
      const flags = add.filter((a) => a.startsWith('-') && a !== '--');
      const paths = add.filter((a) => !a.startsWith('-'));
      const sweepFlag = flags.some((f) => /^(-A|--all|-u|--update|--no-ignore-removal)$/.test(f) || /^-[a-zA-Z]*[Au]/.test(f));
      if ((sweepFlag && paths.length === 0) || paths.some((p) => WHOLE_TREE.has(p))) {
        problems.push(
          'git add sweeps the whole shared checkout. Other sessions have work in progress here; stage your own files by name (`just mine <paths>` or `git add <paths>`).',
        );
      }
    }

    const commit = gitArgs(segment, 'commit');
    if (commit && commit.some((f) => f === '--all' || /^-[a-zA-Z]*a/.test(f) && !f.startsWith('--'))) {
      problems.push('git commit -a commits every modified file in the shared checkout, including other sessions\' work. Stage your files by name, then commit.');
    }

    const stash = gitArgs(segment, 'stash');
    if (stash) {
      const sub = stash[0] && !stash[0].startsWith('-') ? stash[0] : 'push';
      const sep = stash.indexOf('--');
      const hasPaths = sep >= 0 && stash.length > sep + 1;
      if ((sub === 'push' || sub === 'save') && !hasPaths) {
        problems.push('git stash would hide every session\'s uncommitted work in the shared checkout. Never stash here; if you must set your own change aside, copy your files somewhere first.');
      }
    }

    const reset = gitArgs(segment, 'reset');
    if (reset && reset.includes('--hard')) {
      problems.push('git reset --hard in the shared checkout destroys other sessions\' uncommitted work. Re-sync only inside your own worktree.');
    }

    for (const sub of ['checkout', 'restore']) {
      const a = gitArgs(segment, sub);
      if (a && a.some((p) => WHOLE_TREE.has(p))) {
        problems.push(`git ${sub} of the whole tree discards other sessions' work in the shared checkout. Name the files that are yours.`);
      }
    }
  }
  return problems;
}

function checkFmt(command) {
  for (const segment of segments(command)) {
    const t = tokens(segment);
    const i = t.findIndex((x) => /(^|[\\/])cargo(\.exe)?$/i.test(x));
    if (i >= 0 && t.slice(i + 1).some((x) => x === 'fmt')) {
      return ['cargo fmt is never run in this repo: it is not rustfmt-clean, and a whole-crate fmt rewrites about 240 files and breaks theme_token_lint. Match the surrounding style by hand.'];
    }
    if (t.some((x) => /(^|[\\/])(rustfmt|cargo-fmt)(\.exe)?$/i.test(x))) {
      return ['rustfmt is never run in this repo (see CLAUDE.md, "NEVER run cargo fmt"). Match the surrounding style by hand.'];
    }
  }
  return [];
}

/** The sqlite3 tool run as a command (not a word in a search pattern or a message). */
const SQLITE_CMD = /(^|[\s"';&|(])sqlite3(\.exe)?(\s|$)/i;
/** A copy's folder: where querying a relay.db is harmless. */
const DB_COPY = /\/tmp\/|\\temp\\|\/temp\/|scratchpad|recover|copy/i;
/** Commands whose arguments only name sqlite3 (a search, a message), never run it. */
const MENTIONS_ONLY = /^(grep|rg|git|echo|printf)$/i;

/**
 * NEVER point the sqlite3 tool at a relay's live relay.db (2026-11-22): two read-only SELECTs as
 * root deleted both servers' relay.db-wal and relay.db-shm under the running relays when the tool
 * closed, and every write failed with "disk I/O error" for 25 minutes (CLAUDE.md Known gotchas,
 * docs/ai/storage.md). A copy in a temp, scratchpad or recovery folder is fine.
 */
function checkLiveDb(command) {
  for (const segment of segments(command)) {
    const first = tokens(segment)[0] || '';
    if (MENTIONS_ONLY.test(first)) continue;
    if (SQLITE_CMD.test(segment) && /relay\.db\b/i.test(segment) && !DB_COPY.test(command)) {
      return ['Never point sqlite3 at a relay\'s live relay.db, even to read: on 2026-11-22 a read-only SELECT deleted both servers\' -wal and -shm files under the running relays and every write failed for 25 minutes (CLAUDE.md, docs/ai/storage.md). Read through the relay (its API, the admin routes, Server Settings), or copy relay.db and its -wal to a temp folder and query the copy.'];
    }
  }
  return [];
}

/** A path or variable that points at a temp or scratchpad folder, where a PowerShell write is harmless. */
const TEMP_TARGET = /\$env:TEMP|\$env:TMP|\$TEMP\b|\$TMP\b|\$\{TEMP\}|%TEMP%|\\Temp\\|\/Temp\/|\/tmp\/|scratchpad|\$null|\bNUL\b/i;

/** `powershell -Command ...` or `pwsh -File ...` run from bash: the word alone (in a message, a heredoc) is not a call. */
const POWERSHELL_CALL = /(^|[\s;&|(])(powershell|pwsh)(\.exe)?\s+-/i;

function checkPowerShellWrites(command, redirects = true) {
  const problems = [];
  // Look at each statement on its own so a temp write in one does not excuse a repo write in another.
  for (const stmt of command.split(/;|\n|\|\||&&/)) {
    if (/\b(Set-Content|Add-Content|Out-File)\b|(^|\|)\s*(sc|ac)\s/i.test(stmt) && !TEMP_TARGET.test(stmt)) {
      problems.push(
        'PowerShell Set-Content / Add-Content / Out-File would rewrite a file with Windows-1252 text and a byte-order mark (CLAUDE.md, "NEVER round-trip a repo source file through PowerShell"). Use the Edit or Write tool, or a byte-exact node script. Writes into the temp or scratchpad folder are allowed.',
      );
      break;
    }
    // `> file` or `>> file` (not 2>, not > $null), to a path that is not a temp folder.
    const redirect = redirects && stmt.match(/(^|[^0-9>])>>?\s*("[^"]+"|'[^']+'|[^\s;|]+)/);
    if (redirect &&!/^\$null$|^NUL$/i.test(redirect[2].replace(/["']/g, '')) && !TEMP_TARGET.test(redirect[2])) {
      problems.push(
        'PowerShell `>` writes UTF-16 or a byte-order-marked file, which garbles a repo file. Use the Write tool or a node script, or write into the temp or scratchpad folder.',
      );
      break;
    }
  }
  return problems;
}

/**
 * Backticks bash would execute: an unescaped backtick inside a double-quoted string, or inside
 * the body of an unquoted heredoc. Single-quoted text and quoted heredocs (<<'EOF') are literal.
 */
function checkBackticks(command) {
  const lines = command.split('\n');
  let body = null; // { tag, literal }
  const scan = [];
  const bodies = [];
  for (const line of lines) {
    if (body) {
      if (line.replace(/^\t+/, '') === body.tag) {
        body = null;
      } else if (!body.literal) {
        bodies.push(line);
      }
      continue;
    }
    scan.push(line);
    const h = line.match(/<<-?\s*(['"]?)([A-Za-z_][A-Za-z0-9_]*)\1/);
    if (h) body = { tag: h[2], literal: h[1] !== '' };
  }

  const problems = [];
  // A backtick with no backslash before it runs; so does one with TWO OR MORE (2026-11-08: through
  // Claude Code's shell tool, `\\\`` ran as a command although bash's own rules make it literal).
  // Only a single backslash (\`) holds in every case.
  if (bodies.some((l) => /(^|[^\\])`|\\{2,}`/.test(l))) {
    problems.push(
      'An unquoted heredoc (<<EOF) runs its backticks as commands, and a backtick after two or more backslashes runs too (only \\` holds). Quote the tag (<<\'EOF\') so the text stays literal.',
    );
  }

  const text = scan.join('\n');
  let inSingle = false;
  let inDouble = false;
  for (let i = 0; i < text.length; i++) {
    const ch = text[i];
    if (inSingle) {
      if (ch === "'") inSingle = false;
      continue;
    }
    if (ch === '\\') {
      // A run of backslashes: pairs are literal, an odd last one escapes the next character.
      let k = 0;
      while (text[i + k] === '\\') k++;
      if (inDouble && text[i + k] === '`' && k >= 2) {
        // By bash's rules `\\\`` is a literal backtick, but through Claude Code's shell tool it RAN
        // (2026-11-08: `echo "x \\\`nosuchcmd123\\\` y"` executed nosuchcmd123, and an agent's node -e
        // edit ran three). Only a single backslash (\`) holds, so any longer run is refused.
        problems.push(
          'A backtick after two or more backslashes inside double quotes is run as a command by the shell tool (only a single \\` stays literal; this corrupted an agent\'s node -e edit on 2026-11-08). Put the script in a file and run it, use single quotes or a quoted heredoc (<<\'EOF\'), or the Write/Edit tool.',
        );
        break;
      }
      i += k - 1;
      if (k % 2 === 1) i++;
      continue;
    }
    if (inDouble) {
      if (ch === '"') inDouble = false;
      else if (ch === '`') {
        problems.push(
          'A backtick inside a double-quoted string is run by bash as a command (this ran `just launch-bg` from markdown in a node -e string on 2026-10-22). For literal text use single quotes, a quoted heredoc (<<\'EOF\'), or the Write/Edit tool; for command substitution write $(...).',
        );
        break;
      }
      continue;
    }
    if (ch === "'") inSingle = true;
    else if (ch === '"') inDouble = true;
    else if (ch === '#' && (i === 0 || /\s/.test(text[i - 1]))) {
      // A comment runs to the end of the line.
      const nl = text.indexOf('\n', i);
      if (nl < 0) break;
      i = nl;
    }
  }
  return problems;
}

/**
 * The command without its heredoc bodies: text fed to a program (a commit message, a script) is
 * data, so a body that mentions "git commit -a" or "cargo fmt" is not a command. Bash only.
 */
/** A command that prints cargo's or rustc's messages: cargo, rustc, or a just recipe (they run cargo). */
const CARGO_CMD = /(^|[\\/])(cargo|rustc)(\.exe)?$/i;
/** A filter run on the output. */
const FILTER_CMD = /^(grep|egrep|rg)$/i;
/** A source path written with a forward slash, also as the end of a group: `(src|crates)/`. */
const SLASH_PATH = /\b(src|crates|tests|vendor|benches|examples)\)?\//;
/** A pattern that also takes a backslash: a class holding both separators, or an escaped backslash. */
const BOTH_SEPARATORS = /\[[^\]]*\/[^\]]*\\[^\]]*\]|\[[^\]]*\\[^\]]*\/[^\]]*\]|\\\\/;

/**
 * Rule 5: on Windows, cargo's output filtered by a forward-slash path. `platform` is for the tests.
 */
function checkCargoPathFilter(command, platform = process.platform) {
  if (platform !== 'win32') return [];
  // Only a filter cargo's output flows into counts: one later in the SAME pipeline. A grep after
  // `;`, `&&`, `||` or a new line reads its own file (a false refusal of 2026-12-10).
  const bad = pipelines(command).some((pipeline) => {
    const segs = segments(pipeline);
    const at = segs.findIndex((seg) => {
      const t = tokens(seg).filter((x) => !/^[A-Za-z_][A-Za-z0-9_]*=/.test(x));
      return t.some((x) => CARGO_CMD.test(x)) || /^just$/i.test(t[0] || '');
    });
    return at >= 0 && segs.slice(at + 1).some((seg) => {
      const first = tokens(seg)[0] || '';
      return FILTER_CMD.test(first) && SLASH_PATH.test(seg) && !BOTH_SEPARATORS.test(seg);
    });
  });
  if (!bad) return [];
  return ['On Windows cargo and rustc print paths with backslashes (src\\gui\\x.rs:12:5: error[E0308]), so this filter for a forward-slash path matches nothing and a build with errors looks clean (2026-12-10, six errors hidden). Filter on the message instead: grep -E "error|warning|Finished|could not compile" (the last line proves the filter saw the end); to match a path, take both separators: src[/\\\\]. docs/ai/builds.md, "Filtering cargo\'s output".'];
}

/** `word` with each `$NAME` the same command sets filled in; null when one is set somewhere else. */
function withVariables(word, fullCommand) {
  let known = true;
  const out = word.replace(/\$\{?([A-Za-z_][A-Za-z0-9_]*)\}?/g, (all, name) => {
    const set = fullCommand.match(new RegExp('(?:^|[\\s;&(])\\$?' + name + '\\s*=\\s*("([^"]*)"|\'([^\']*)\'|([^\\s;&]+))'));
    if (!set) known = false;
    return set ? set[2] || set[3] || set[4] || '' : all;
  });
  return known ? out : null;
}

/** Rule 8: on Windows, a worktree of this repo made where the build slot cannot see it. */
function checkWorktreeAdd(command, cwd, platform = process.platform) {
  if (platform !== 'win32') return [];
  for (const segment of segments(command)) {
    const a = gitArgs(segment, 'worktree');
    if (!a || a[0] !== 'add') continue;
    const repo = withVariables(gitDir(segment, command, cwd), command);
    if (repo === null || /^\/tmp\/|[\\/]te?mp[\\/]/i.test(repo + '/')) continue; // a throwaway repo, not this one
    let i = 1;
    while (i < a.length && a[i].startsWith('-')) i += /^(-b|-B|--reason)$/.test(a[i]) ? 2 : 1;
    const target = a[i] && withVariables(a[i], command);
    if (!target) continue;
    const where = /^([A-Za-z]:|[\\/])/.test(target) ? target : repo + '/' + target;
    if (inWorktree(where)) continue;
    return ['Make worktrees under C:\\Humanity\\.claude\\worktrees\\ (git worktree add -b <branch> C:/Humanity/.claude/worktrees/<name> origin/main). Outside it cargo does not find the build slot, so the builds there take memory without waiting their turn and starve every other session (2026-12-22: 10 GB held, 21 compiles waiting), and the disk guard never clears its target folder. docs/ai/builds.md, "Where it lives".'];
  }
  return [];
}

function withoutHeredocBodies(command) {
  const kept = [];
  let tag = null;
  for (const line of command.split('\n')) {
    if (tag) {
      if (line.replace(/^\t+/, '') === tag) tag = null;
      continue;
    }
    kept.push(line);
    const h = line.match(/<<-?\s*(['"]?)([A-Za-z_][A-Za-z0-9_]*)\1/);
    if (h) tag = h[2];
  }
  return kept.join('\n');
}

/** Every problem with one tool call: [] means it may run. */
function review(input) {
  const tool = input && input.tool_name;
  const command = String((input && input.tool_input && input.tool_input.command) || '');
  const cwd = (input && input.cwd) || process.cwd();
  const held = mainCheckout.review(input, shell);
  if (held.length || !command) return held;
  const commandsOnly = tool === 'Bash' ? withoutHeredocBodies(command) : command;
  const problems = [...checkGit(commandsOnly, cwd), ...checkFmt(commandsOnly), ...checkLiveDb(commandsOnly), ...checkWorktreeAdd(commandsOnly, cwd)];
  // In the PowerShell tool every write counts. From bash, only an actual powershell call does, and
  // only its cmdlets: a `>` in that command line is bash's own, which writes bytes unchanged.
  if (tool === 'PowerShell') problems.push(...checkPowerShellWrites(command, true));
  else if (POWERSHELL_CALL.test(command)) problems.push(...checkPowerShellWrites(command, false));
  if (tool === 'Bash') problems.push(...checkBackticks(command), ...checkCargoPathFilter(commandsOnly));
  return [...new Set(problems)];
}

const shell = { segments, tokens, gitDir };

module.exports = { review, shell, checkGit, checkFmt, checkPowerShellWrites, checkBackticks, checkCargoPathFilter, checkWorktreeAdd };

if (require.main === module) {
  let raw = '';
  process.stdin.setEncoding('utf8');
  process.stdin.on('data', (d) => (raw += d));
  process.stdin.on('end', () => {
    try {
      const problems = review(JSON.parse(raw || '{}'));
      if (problems.length) {
        process.stderr.write(
          'Refused by the project tool guard (scripts/hooks/tool-guard.js):\n' + problems.map((p) => ' - ' + p).join('\n') + '\n',
        );
        process.exit(2);
      }
    } catch (e) {
      // Fail open: a broken guard must never stop work.
    }
    process.exit(0);
  });
}
