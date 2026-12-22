// A session another session launched works in a worktree of its own, never in the shared checkout
// (2026-12-21). The Chinese translation session was launched with the default folder, which is
// C:\Humanity itself, while the orchestrator's four unpushed commits stood there: had it committed
// and pushed, those would have gone out unchecked. The operator: "We need to put in a fix to make
// sure that doesn't accidentally happen again."
//
// WHO IT HOLDS. Claude Code writes, as the first line of a launched session's transcript,
//   {"type":"derived-from",...,"sessions":[{...,"via":"launch"}]}
// and nothing of the kind in a session the operator opened himself (checked over 40 transcripts
// that day: 15 launched, each with it; 25 not). A session he opens, and that session's own
// subagents, are never held. Nor is a cloud session (CLAUDE_CODE_REMOTE): its checkout is its own.
//
// WHAT IT DOES
//   - SessionStart (`node scripts/hooks/main-checkout.js`, wired in .claude/settings.json): tells a
//     launched session that starts in the shared checkout to make its worktree first.
//   - PreToolUse, through tool-guard.js: while such a session stands in the shared checkout it may
//     look (read, search, git's read commands) and make its worktree, and nothing else; once it has
//     moved, it still may not write a file of the shared checkout or run git there that changes it.
//
// THE WAY OUT, when the operator himself wants a launched session to work in the shared checkout (a
// new orchestrator started from the old one): `node scripts/hooks/main-checkout.js allow <session id>`,
// run by a session that is not held. It is kept in %LOCALAPPDATA%\HumanityOS\main-checkout-sessions.txt.
//
// Any doubt lets the call through (no transcript, an unreadable one, a new shape of that line): a
// guard that cannot tell must never stop work. Tests: scripts/tests/main-checkout.test.js.
'use strict';

const fs = require('fs');
const os = require('os');
const path = require('path');

const MOVE =
  'Make your own worktree first: the EnterWorktree tool, or `git worktree add -b <branch> .claude/worktrees/<name> origin/main` and work from there.';

/** The shared checkout this hook belongs to: the folder whose `.git` is a folder. Called from a
 *  worktree's copy, whose `.git` is a file naming <main>/.git/worktrees/<name>. Null when unknown. */
function sharedCheckout(from = path.resolve(__dirname, '..', '..')) {
  try {
    const dot = path.join(from, '.git');
    if (fs.statSync(dot).isDirectory()) return from;
    const m = fs.readFileSync(dot, 'utf8').match(/^gitdir:\s*(.+)$/m);
    const main = m && m[1].trim().match(/^(.*)[\\/]\.git[\\/]worktrees[\\/][^\\/]+[\\/]?$/);
    return main ? path.resolve(from, main[1]) : null;
  } catch {
    return null;
  }
}

/** A path in one spelling: Git Bash's /c/x as C:/x, one kind of slash, no case on Windows. */
function spell(p, cwd) {
  let s = String(p);
  if (process.platform === 'win32') s = s.replace(/^\/([a-zA-Z])(?=\/|$)/, '$1:/');
  s = path.resolve(cwd || '.', s).replace(/\\/g, '/').replace(/\/+$/, '');
  return process.platform === 'win32' ? s.toLowerCase() : s;
}

/** Whether `p` is in the shared checkout itself: under it, and not in one of its worktrees. */
function inShared(p, main, cwd) {
  if (!main) return false;
  const at = spell(p, cwd);
  const root = spell(main);
  if (at !== root && !at.startsWith(root + '/')) return false;
  return !at.startsWith(root + '/.claude/worktrees/');
}

const LIST = path.join(process.env.LOCALAPPDATA || path.join(os.homedir(), '.local', 'share'), 'HumanityOS', 'main-checkout-sessions.txt');

/** Whether another session launched the session this hook input comes from. */
function launched(input, { env = process.env, list = LIST } = {}) {
  if (String(env.CLAUDE_CODE_REMOTE || '').toLowerCase() === 'true') return false;
  let first;
  let fd;
  try {
    fd = fs.openSync(input.transcript_path, 'r');
    const buf = Buffer.alloc(16384);
    first = JSON.parse(buf.toString('utf8', 0, fs.readSync(fd, buf, 0, buf.length, 0)).split('\n')[0]);
  } catch {
    return false;
  } finally {
    if (fd !== undefined) fs.closeSync(fd);
  }
  if (first.type !== 'derived-from' || !Array.isArray(first.sessions)) return false;
  if (!first.sessions.some((s) => s && s.via === 'launch')) return false;
  try {
    if (fs.readFileSync(list, 'utf8').split(/\s+/).includes(input.session_id)) return false;
  } catch {
    // No list: nobody was let in.
  }
  return true;
}

/** Git subcommands that only read, or that make the worktree (`worktree`, `fetch`). */
const GIT_LOOKS = new Set(['status', 'log', 'show', 'diff', 'grep', 'blame', 'ls-files', 'ls-tree', 'ls-remote', 'rev-parse', 'rev-list', 'cat-file', 'merge-base', 'describe', 'shortlog', 'for-each-ref', 'show-ref', 'name-rev', 'reflog', 'help', 'version', 'fetch', 'worktree']);
/** Commands that only read, whatever their arguments (sed, find and git are looked at further). */
const LOOKS = new Set(['cd', 'ls', 'dir', 'cat', 'head', 'tail', 'grep', 'rg', 'egrep', 'wc', 'stat', 'file', 'du', 'df', 'sort', 'uniq', 'cut', 'tr', 'nl', 'diff', 'cmp', 'echo', 'printf', 'pwd', 'date', 'true', 'test', '[', 'which', 'env', 'basename', 'dirname', 'realpath', 'jq', 'tasklist', 'sleep', 'sed', 'find', 'git', 'get-content', 'get-childitem', 'select-string', 'select-object', 'where-object', 'measure-object', 'test-path', 'get-location', 'set-location', 'get-date', 'for', 'done', 'fi', 'esac']);
const SHELL_WORDS = /^(do|then|else|elif|if|while|until|!|\{|\(|\}|\))$/;

/** The words of a simple command, its leading VAR=x and shell words (`do`, `if`) taken off. */
function words(segment, tokens) {
  const t = tokens(segment.replace(/^\s*[({]+/, ' '));
  while (t.length && (SHELL_WORDS.test(t[0]) || /^[A-Za-z_][A-Za-z0-9_]*=/.test(t[0]))) t.shift();
  return t;
}

/** Whether a command only looks, or makes a worktree. */
function onlyLooks(command, { segments, tokens }) {
  // A redirect into a file writes one; into /dev/null, $null or another stream it does not.
  const unquoted = command.replace(/"(?:[^"\\]|\\.)*"|'[^']*'/g, '""');
  if (/>{1,2}(?!\s*(\/dev\/null|\$null|&\d))/.test(unquoted.replace(/[-=]>/g, ''))) return false;
  if (/[`]|\$\(/.test(command.replace(/'[^']*'/g, ''))) return false;
  return segments(command).every((segment) => {
    const t = words(segment, tokens);
    if (!t.length) return true;
    const name = t[0].replace(/^.*[\\/]/, '').replace(/\.exe$/i, '').toLowerCase();
    if (!LOOKS.has(name)) return false;
    if (name === 'sed') return !t.some((a) => /^-[a-zA-Z]*i|^--in-place/.test(a));
    if (name === 'find') return !t.some((a) => /^-(delete|exec|execdir|ok|okdir|fprint.*|fls)$/.test(a));
    if (name === 'env') return t.length === 1;
    if (name === 'git') return GIT_LOOKS.has(gitSub(t));
    return true;
  });
}

/** The git subcommand of a git command's words, past `-C dir` and `-c k=v`. */
function gitSub(t) {
  let i = t.findIndex((x) => /^(.*[\\/])?git(\.exe)?$/i.test(x)) + 1;
  while (/^-/.test(t[i] || '')) i += /^(-C|-c|--git-dir|--work-tree)$/.test(t[i]) ? 2 : 1;
  return t[i] || 'help';
}

/** The problems with one tool call by a held session: [] lets it run. `shell` is tool-guard.js's own
 *  command reading: { segments, tokens, gitDir }. `opts` are for the tests. */
function review(input, shell, opts = {}) {
  const main = opts.main !== undefined ? opts.main : sharedCheckout();
  if (!main || !input) return [];
  const cwd = input.cwd || process.cwd();
  const args = input.tool_input || {};
  const here = inShared(cwd, main);
  const file = args.file_path || args.notebook_path;
  if (file) {
    if (!inShared(file, main, cwd) || !launched(input, opts)) return [];
    return [`Another session launched this one, so it does not write in the shared checkout (${main}): other sessions' unfinished work stands there. ${MOVE}`];
  }
  const command = String(args.command || '');
  if (!command) return [];
  const changesGit = shell.segments(command).some((segment) => {
    const t = words(segment, shell.tokens);
    return /^(.*[\\/])?git(\.exe)?$/i.test(t[0] || '') && !GIT_LOOKS.has(gitSub(t)) && inShared(shell.gitDir(segment, command, cwd), main, cwd);
  });
  // Standing in the shared checkout, a command that names another folder to work in is not there.
  const cd = command.match(/^\s*cd\s+("([^"]+)"|'([^']+)'|([^\s;&|]+))/);
  const stands = cd ? inShared(cd[2] || cd[3] || cd[4], main, cwd) : here;
  const bad = changesGit || (here && stands && !onlyLooks(command, shell));
  if (!bad || !launched(input, opts)) return [];
  return [`Another session launched this one, so in the shared checkout (${main}) it only looks: other sessions' unfinished work and unpushed commits stand there. ${MOVE}`];
}

/** What a launched session that starts in the shared checkout is told, or ''. */
function startWords(input, opts = {}) {
  const main = opts.main !== undefined ? opts.main : sharedCheckout();
  if (!main || !inShared(input.cwd || process.cwd(), main) || !launched(input, opts)) return '';
  return `You were launched by another session and you are standing in the shared checkout, ${main}, where other sessions have unfinished work. ${MOVE} Until then the project's guard lets you read here and nothing else.`;
}

module.exports = { review, startWords, launched, inShared, onlyLooks, sharedCheckout };

if (require.main === module) {
  if (process.argv[2] === 'allow') {
    const id = process.argv[3] || '';
    if (!/^[0-9a-f-]{36}$/i.test(id)) {
      console.error('usage: node scripts/hooks/main-checkout.js allow <session id>');
      process.exit(2);
    }
    fs.mkdirSync(path.dirname(LIST), { recursive: true });
    fs.appendFileSync(LIST, id + '\n');
    console.log(`Session ${id} may work in the shared checkout (${LIST}).`);
  } else {
    let raw = '';
    process.stdin.setEncoding('utf8');
    process.stdin.on('data', (d) => (raw += d));
    process.stdin.on('end', () => {
      try {
        const said = startWords(JSON.parse(raw || '{}'));
        if (said) console.log(said);
      } catch {
        // Fail open.
      }
    });
  }
}
