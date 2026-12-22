// Tests for scripts/hooks/tool-guard.js (the PreToolUse guard). Run: node scripts/tests/tool-guard.test.js
'use strict';
const assert = require('assert');
const { review, checkCargoPathFilter, checkWorktreeAdd } = require('../hooks/tool-guard.js');
const MAIN = 'C:/Humanity';
const WT = 'C:/Humanity/.claude/worktrees/agent-x';
const bash = (command, cwd = MAIN) => review({ tool_name: 'Bash', tool_input: { command }, cwd });
const ps = (command, cwd = MAIN) => review({ tool_name: 'PowerShell', tool_input: { command }, cwd });
const refused = (r) => r.length > 0;
const cases = [
  // [description, result, expected refused?]
  ['git add -A in the shared checkout', bash('git add -A'), true],
  ['git add . in the shared checkout', bash('git add .'), true],
  ['git add -u', bash('git add -u'), true],
  ['git add --all', bash('git add --all'), true],
  ['git commit -am', bash('git commit -am "x"'), true],
  ['git commit -a -F', bash('git commit -a -F msg.txt'), true],
  ['pathless git stash', bash('git stash'), true],
  ['git stash push no paths', bash('git stash push -m wip'), true],
  ['git reset --hard in main', bash('git reset --hard origin/main'), true],
  ['git checkout -- .', bash('git checkout -- .'), true],
  ['git restore .', bash('git restore .'), true],
  ['git -C main add -A from a worktree', bash('git -C C:/Humanity add -A', WT), true],
  // 2026-11-22: sqlite3 on a running relay's live relay.db deleted its -wal and -shm (CLAUDE.md).
  ['sqlite3 on the live relay.db over ssh', bash('ssh humanity-vps "sqlite3 /opt/Humanity/data/relay.db \'SELECT 1\'"'), true],
  ['sqlite3 on a local relay.db', bash('sqlite3 data/relay.db "PRAGMA integrity_check;"'), true],
  ['sqlite3 on relay.db from PowerShell', ps('sqlite3 C:\\Humanity\\data\\relay.db ".tables"'), true],
  ['sqlite3 on a copy in a recovery folder', bash('ssh humanity-vps "cd /opt/Humanity/data/recover-1 && sqlite3 relay.db \'PRAGMA integrity_check;\'"'), false],
  ['sqlite3 on a copy in /tmp', bash('sqlite3 /tmp/relay-copy/relay.db "SELECT 1"'), false],
  ['a search that names sqlite3 and relay.db', bash('git grep -n "sqlite3 .*relay.db" -- docs'), false],
  // 2026-12-12: v0.1589.9 and v0.1589.10 were tagged around `just tag` and never reached the
  // operator's PC. A release is made only by `just tag`, which delivers first.
  ['a release tag typed by hand', bash('git tag v0.1589.11'), true],
  ['an annotated release tag by hand', bash('git tag -a v1.2.3 -F notes.md'), true],
  ['a release tag by hand from a worktree (tags are shared)', bash('git tag v1.2.3', WT), true],
  ['a release tag chained after a commit', bash('git commit -F m.txt && git tag v1.2.3 && git push origin v1.2.3'), true],
  ['a release tag pushed by hand', bash('git push origin refs/tags/v1.2.3'), true],
  ['every tag pushed at once', bash('git push --tags'), true],
  ['a release made on GitHub by hand', bash('gh release create v1.2.3 --notes-file n.md'), true],
  ['a release tag deleted', bash('git tag -d v1.2.3'), true],
  ['a release tag by hand from PowerShell', ps('git tag v1.2.3'), true],
  ['listing release tags', bash('git tag --list "v0.1589.*"'), false],
  ['listing one release tag', bash('git tag -l v1.2.3'), false],
  ['tags that contain HEAD', bash('git tag --contains HEAD'), false],
  ['an asset release', bash('gh release create assets-models-2 m.zip --latest=false --notes-file n.md'), false],
  ['pushing main', bash('git push origin main'), false],
  ['just tag itself', bash('just tag --release notes.md'), false],
  ['a search that names a release tag', bash('grep -n "git tag v1.2.3" docs/ai/release.md'), false],
  ['cargo fmt', bash('cargo fmt -p humanity-engine'), true],
  ['rustfmt', bash('rustfmt src/lib.rs'), true],
  ['backtick in node -e double quotes', bash('node -e "console.log(`x`)"'), true],
  ['backtick in unquoted heredoc', bash('cat <<EOF > f.md\nuse `just x`\nEOF'), true],
  // 2026-11-08: `\\\`` (three backslashes) inside double quotes is a literal backtick by bash's own
  // rules, yet through Claude Code's shell tool it RAN: `echo "x \\\`nosuchcmd123\\\` y"` printed
  // "nosuchcmd123\: No such file or directory", and an agent's node -e edit of a findings document
  // ran three of them. Only a single backslash (\`) holds, so two or more are refused.
  ['three backslashes then a backtick in double quotes', bash('echo "x \\\\\\`nosuchcmd123\\\\\\` y"'), true],
  ["the agent's node -e template literal with \\\\\\` inside", bash('node -e "const a=\\`see \\\\\\`assets/x.md\\\\\\` now\\`; console.log(a)"'), true],
  ['two backslashes then a backtick in double quotes', bash('echo "a \\\\`b\\\\` c"'), true],
  ['three backslashes then a backtick in an unquoted heredoc', bash('cat <<EOF > f.md\nuse \\\\\\`just x\\\\\\`\nEOF'), true],
  ['one backslash then a backtick in an unquoted heredoc', bash('cat <<EOF > f.md\nuse \\`just x\\`\nEOF'), false],
  ['PowerShell Set-Content to repo', ps('(Get-Content a.rs) | Set-Content a.rs'), true],
  ['PowerShell Out-File to repo', ps('"x" | Out-File docs/x.md'), true],
  ['PowerShell > to repo', ps('"x" > docs/x.md'), true],
  ['powershell from bash writing repo', bash("powershell -Command 'Set-Content -Path src/a.rs -Value x'"), true],
  // allowed
  ['git add by name', bash('git add src/a.rs docs/b.md'), false],
  ['scoped git add -A -- app/web', bash('git add -A -- app/web'), false],
  ['git add -A inside a worktree', bash('git add -A', WT), false],
  ['cd worktree && git add -A', bash('cd C:/Humanity/.claude/worktrees/agent-y && git add -A'), false],
  ['git reset --hard in a worktree', bash('git reset --hard origin/main', WT), false],
  ['git stash with paths', bash('git stash push -- src/a.rs'), false],
  ['git stash list', bash('git stash list'), false],
  ['git commit -F', bash('git commit -F msg.txt'), false],
  ['git checkout a file', bash('git checkout -- src/a.rs'), false],
  ['cargo build', bash('cargo build --features native'), false],
  ['backtick in single quotes', bash("node -e 'console.log(`x`)'"), false],
  ['backtick in quoted heredoc', bash("cat <<'EOF' > f.md\nuse `just x`\nEOF"), false],
  ['escaped backtick in double quotes', bash('echo "a \\`b\\`"'), false],
  ['$() in double quotes', bash('echo "$(date)"'), false],
  ['backtick in a comment', bash('ls # see `x`'), false],
  ['PowerShell 2>$null', ps('git status 2>$null'), false],
  ['PowerShell > $null', ps('Remove-Item x > $null'), false],
  ['PowerShell Set-Content to scratchpad', ps('Set-Content -Path "$env:TEMP/x.txt" -Value 1'), false],
  ['PowerShell Get-Content read only', ps('Get-Content a.txt -TotalCount 5'), false],
  ['empty', bash(''), false],
  ['commit message heredoc that mentions the banned commands', bash("cat > m.txt <<'EOF'\nrefuses git commit -a and cargo fmt\nEOF\ngit commit -F m.txt"), false],
  ['a real sweep after a heredoc is still refused', bash("cat > m.txt <<'EOF'\ntext\nEOF\ngit add -A"), true],
  ['the word PowerShell in a heredoc, bash > to temp', bash("cat > \"$TEMP/j.js\" <<'EOF'\nPowerShell 5.1 notes\nEOF"), false],
  ['bash > to a repo file is bash, not PowerShell', bash('echo hi > docs/x.md'), false],
  // A separator inside quotes is part of the argument (2026-10-25: a grep for the banned commands was refused).
  ['a quoted grep pattern naming git add -A', bash('grep -n -i "cargo fmt\\|git add -A\\|git add \\.\\|seed phrase" CONTRIBUTING.md'), false],
  ['a quoted pattern naming cargo fmt with a pipe', bash("grep -n 'x|cargo fmt' a.md"), false],
  ['a real sweep after a quoted pipe is still refused', bash('grep "a|b" x.txt && git add -A'), true],
  ['a real sweep after an unquoted pipe is still refused', bash('echo x | git add -A'), true],
  ['a real sweep after a semicolon in single quotes is still refused', bash("echo 'a;b'; git add ."), true],
  ['powershell call with a bash redirect of its output', bash("powershell -NoProfile -Command 'Get-Date' > out.txt"), false],
  // Rule 5, 2026-12-10: on Windows cargo prints src\gui\x.rs, so a forward-slash path filter hid six
  // errors (the first command below is the one that did). Checked as on Windows and as on Linux.
  ['cargo output filtered by src/ on Windows', checkCargoPathFilter('cargo check -p humanity-engine --lib --tests --message-format=short 2>&1 | grep -E "^(src|crates|tests)/.*(error|warning)" | head -20', 'win32'), true],
  ['a just recipe filtered by src/ on Windows', checkCargoPathFilter('just test-lib stuff 2>&1 | grep "src/gui"', 'win32'), true],
  ['cargo after cd and an env assignment', checkCargoPathFilter('cd /c/Humanity && CARGO_TARGET_DIR=x cargo build 2>&1 | rg "crates/humanity-core"', 'win32'), true],
  ['the same filter on Linux, where cargo prints forward slashes', checkCargoPathFilter('cargo check 2>&1 | grep -E "^src/.*error"', 'linux'), false],
  ['cargo output filtered by the message', checkCargoPathFilter('cargo check 2>&1 | grep -E "error|warning|Finished|could not compile" | head -20', 'win32'), false],
  ['a path pattern taking both separators', checkCargoPathFilter('cargo check 2>&1 | grep -E "src[/\\\\]gui"', 'win32'), false],
  ['a path pattern with the backslash first', checkCargoPathFilter('cargo check 2>&1 | grep -E "src[\\\\/]gui"', 'win32'), false],
  ['a grep for src/ with no cargo in the line', checkCargoPathFilter('git diff --stat | grep "src/gui"', 'win32'), false],
  ['a grep for src/ BEFORE cargo is not a filter of its output', checkCargoPathFilter('grep -rn "src/gui" docs | head -3; cargo check', 'win32'), false],
  // A false refusal of 2026-12-10: a grep AFTER the pipeline ends (;, &&, ||, a new line) reads its
  // own file, not cargo's output. Only the filters cargo's output flows into count.
  ['a grep of a file after ; is not a filter of cargo output', checkCargoPathFilter('just test-lib --crate humanity-core x 2>&1 | grep -E "test result|FAILED"; grep -c "while" crates/humanity-core/src/sealed_file.rs', 'win32'), false],
  ['a grep of a file after && is not a filter of cargo output', checkCargoPathFilter('cargo check 2>&1 | tail -3 && grep -n "fn" src/gui/x.rs', 'win32'), false],
  ['a grep of a file on the next line is not a filter of cargo output', checkCargoPathFilter('cargo check\ngrep -n "fn" src/gui/x.rs', 'win32'), false],
  ['a path filter after tee in the same pipeline is still refused', checkCargoPathFilter('cargo check 2>&1 | tee log.txt | grep "src/gui"', 'win32'), true],
  ['a second pipeline that runs cargo again is still checked', checkCargoPathFilter('echo a; cargo check 2>&1 | grep "src/gui"', 'win32'), true],
  // Rule 8, 2026-12-22: two lanes' landing worktrees in their scratchpads built outside the build slot.
  ['a landing worktree in the scratchpad', checkWorktreeAdd('git worktree add C:/Users/x/AppData/Local/Temp/claude/s/1/scratchpad/land origin/main', WT, 'win32'), true],
  ['the same through a variable', checkWorktreeAdd('S="C:/Users/x/AppData/Local/Temp/s"; git -C C:/Humanity worktree add -b local/land "$S/land" origin/main', WT, 'win32'), true],
  ['the same from PowerShell', checkWorktreeAdd('$S = "C:\\Users\\x\\scratch"; git worktree add --detach "$S\\land" origin/main', MAIN, 'win32'), true],
  ['a worktree beside the checkout', checkWorktreeAdd('git worktree add ../land origin/main', MAIN, 'win32'), true],
  ['a worktree where they belong', checkWorktreeAdd('git worktree add -b mine .claude/worktrees/lane origin/main', MAIN, 'win32'), false],
  ['the same by its whole path, from another worktree', checkWorktreeAdd('git worktree add --detach C:\\Humanity\\.claude\\worktrees\\lane origin/main', WT, 'win32'), false],
  ['a variable that names the right folder', checkWorktreeAdd('W=/c/Humanity/.claude/worktrees; git worktree add -b mine "$W/lane" origin/main', MAIN, 'win32'), false],
  ['a variable set somewhere else', checkWorktreeAdd('git worktree add "$ELSEWHERE/lane" origin/main', MAIN, 'win32'), false],
  ['a throwaway repo in the temp folder', checkWorktreeAdd('cd /tmp/repo && git worktree add ../land', MAIN, 'win32'), false],
  ['listing and removing worktrees', checkWorktreeAdd('git worktree list && git worktree remove C:/Users/x/scratchpad/land', MAIN, 'win32'), false],
  ['a worktree anywhere on Linux, which has no build slot', checkWorktreeAdd('git worktree add /home/x/land origin/main', '/home/x/Humanity', 'linux'), false],
];
let failed = 0;
for (const [name, result, expected] of cases) {
  const ok = refused(result) === expected;
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${ok ? '' : ` (expected ${expected ? 'refused' : 'allowed'}, got ${JSON.stringify(result)})`}`);
}
console.log(failed ? `${failed} failed` : `all ${cases.length} passed`);
process.exit(failed ? 1 : 0);
