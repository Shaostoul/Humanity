// The judge of `just verify-tray` (scripts/lib/tray-judge.js): a good run passes, and each link of
// the tray's chain, broken alone, fails its own check and only that one.
//
// Run: node --test scripts/tests/tray-judge.test.js   (in `just rig-tests`)
//
// Red first: every "broken" case below is one link broken on purpose; each must FAIL its named check
// (the test asserts the failing ids exactly), so a judge that stopped looking at a link goes red
// here. Rewritten 2026-12-15 for the base service's tray (piece 1e), when the game stopped hiding in
// the tray; the hidden-window chain of 2026-10-31 it replaced is in git history. The crash links (step 4)
// were added the same day.

const test = require("node:test");
const assert = require("node:assert");
const TJ = require("../lib/tray-judge.js");

const MENU = ["play", "open:chat", "lock", "mute:1h", "mute:8h", "mute:until_unmuted", "quit"];
const CRASH1 = ["play", "crash:log", "open:chat", "lock", "mute:1h", "mute:8h", "mute:until_unmuted", "quit"];
const CRASH2 = ["play", "play:simplest", "crash:log", "crash:report", "open:chat", "lock", "mute:1h", "mute:8h", "mute:until_unmuted", "quit"];
/** What the base service's log says when it opens the window that says why. */
const why = (words) => `\n[Base] why the game stopped: ${words}\n[Base] the crash window opened in 150 ms (Hidden)`;
const started = (cmd, gameLog) => ({ answer: { ok: true, menu: MENU }, game_started: true, first_frame: true, cmd, game_log: gameLog, base_log: "[Base] Play: started the game (process 11, Hidden)" });

function good() {
  return {
    first: { ok: true, line: "state", icon: true, seen: true, tooltip: "HumanityOS", menu: MENU },
    muted: { ok: true, line: "mute:1h", icon: true, seen: true, tooltip: "HumanityOS\nMuted until 14:00", menu: ["play", "open:chat", "lock", "unmute", "quit"] },
    unmuted: { ok: true, line: "unmute", icon: true, seen: true, tooltip: "HumanityOS", menu: MENU },
    close: { exited: true, log: "[persistence] World saved to C:\\rig\\saves\\offline_home.json\n===== HumanityOS clean shutdown =====" },
    stayed: { base_running: true, base_log: "[Base] the game (process 7) ended\n[Base] no game and no window open: HumanityOS keeps running in the background, beside the clock" },
    play: { answer: { ok: true, line: "play", menu: MENU }, game_started: true, first_frame: true, base_log: "[Base] tray: Play\n[Base] Play: started the game (process 9, Hidden)" },
    crash1: { exited: true, base_running: true, tray: { menu: CRASH1 }, base_log: "[Base] the game (process 9) stopped unexpectedly, with exit code 1 (1 in a row): game.log says why\n[Base] the game stopped unexpectedly: HumanityOS stays beside the clock to offer starting it again" },
    again: started("C:\\rig\\HumanityOS.exe --play", "[Boot] first frame drawn 900 ms after the window opened"),
    crash2: { exited: true, base_running: true, tray: { menu: CRASH2 }, base_log: "[Base] the game (process 11) stopped unexpectedly, with exit code 1 (2 in a row): game.log says why" },
    report: { answer: { ok: true, menu: CRASH2 }, opened: true, base_log: "[Base] tray: CrashReport\n[Base] why the game stopped: The graphics card stopped answering." },
    simplest: started("C:\\rig\\HumanityOS.exe --play --simplest", "[low-impact] ON (the simplest settings, --simplest): the configured frame rate, window keep\n[Boot] first frame drawn 800 ms after the window opened"),
    quit: {
      game_exited: true,
      base_exited: true,
      game_log: "[BaseLine] the person quit HumanityOS: saving and closing\n===== HumanityOS clean shutdown =====",
      base_log: "[Base] quitting: the game (process 9) is asked to save and close\n[Base] the game closed: HumanityOS quits",
    },
    taskkill: { exited_gracefully: true, log: "window: another program asked HumanityOS to close: quitting\n===== HumanityOS clean shutdown =====" },
    ended: { base_exited: true, base_log: "[Base] the game ended and no tool window is open: this base service, started for the game, ends" },
    panics: 0,
  };
}
/** A good run's four bad ends, each with the window that belongs to it. */
function whole() {
  const r = good();
  r.crash1 = { ...r.crash1, how: "panic", base_log: r.crash1.base_log + why("A mistake in our code stopped it. It was nothing you did.") };
  r.crash2 = { ...r.crash2, how: "card", game_log: "[persistence] World saved to C:\\rig\\saves\\offline_home.json", base_log: r.crash2.base_log + why("The graphics card stopped answering.") };
  r.crash3 = { exited: true, base_running: true, how: "77", base_log: "[Base] the game (process 12) stopped unexpectedly, with exit code 77 (3 in a row)" + why("We do not know why. The game's log does not say.") };
  r.crash4 = { exited: true, base_running: true, how: "forced", base_log: "[Base] the game (process 13) stopped unexpectedly, with exit code 1 (4 in a row)" };
  return r;
}

const failed = (r) => r.checks.filter((c) => !c.ok).map((c) => c.id);

test("a good run passes every link", () => {
  const r = TJ.judgeTray(whole());
  assert.deepStrictEqual(failed(r), []);
  assert.strictEqual(r.ok, true);
  assert.match(TJ.verdictLines(r).at(-1), /RESULT: PASS/);
});

const broken = [
  ["no icon (the rig did not ask for the tray)", (r) => (r.first.icon = false), ["tray_up"]],
  ["an icon this desktop does not show", (r) => (r.first.seen = false), ["tray_up"]],
  ["the menu lost Quit", (r) => (r.first.menu = MENU.filter((id) => id !== "quit")), ["menu_whole"]],
  ["the menu lost the mute lengths", (r) => (r.first.menu = MENU.filter((id) => !id.startsWith("mute:"))), ["menu_whole"]],
  ["Mute everything changed nothing (the write never reached the base service)", (r) => (r.muted.menu = MENU), ["mute_from_menu"]],
  ["Unmute left it muted", (r) => (r.unmuted.menu = r.muted.menu), ["mute_from_menu"]],
  ["the close never ended the game", (r) => (r.close.exited = false), ["close_saves"]],
  ["the close did not save the world", (r) => (r.close.log = "===== HumanityOS clean shutdown ====="), ["close_saves"]],
  ["the base service ended although running in the background is on", (r) => (r.stayed.base_running = false), ["stays"]],
  ["it stayed without saying why", (r) => (r.stayed.base_log = "[Base] the game (process 7) ended"), ["stays"]],
  ["Play started no game", (r) => (r.play.game_started = false), ["play_from_tray"]],
  ["the game it started drew nothing", (r) => (r.play.first_frame = false), ["play_from_tray"]],
  ["the base service ended with the crashed game", (r) => (r.crash1.base_running = false), ["crash_stays"]],
  ["a crash read as a good end", (r) => (r.crash1.base_log = "[Base] the game (process 9) ended"), ["crash_stays", "says_why"]],
  ["one crash already offered the simplest settings", (r) => (r.crash1.tray.menu = CRASH2), ["crash_stays"]],
  ["no crash log offered", (r) => (r.crash1.tray.menu = MENU), ["crash_stays"]],
  ["the second crash was not counted in a row", (r) => (r.crash2.base_log = "[Base] the game (process 11) stopped unexpectedly, with exit code 103 (1 in a row)" + why("The graphics card stopped answering.")), ["crash_twice_more"]],
  ["two crashes offered nothing more", (r) => (r.crash2.tray.menu = CRASH1), ["crash_twice_more"]],
  ["the window did not open", (r) => (r.crash1.base_log = r.crash1.base_log.replace("the crash window opened", "")), ["says_why"]],
  ["a lost graphics card was called our mistake", (r) => (r.crash2.base_log = r.crash2.base_log.replace("The graphics card stopped answering.", "A mistake in our code stopped it.")), ["says_why"]],
  ["it made up a reason it cannot know", (r) => (r.crash3.base_log = r.crash3.base_log.replace("We do not know why.", "The graphics card stopped answering.")), ["says_why"]],
  ["a lost graphics card took the last minutes with it", (r) => (r.crash2.game_log = ""), ["card_saves"]],
  ["a game ended by the Task Manager brought a window", (r) => (r.crash4.base_log += why("We do not know why.")), ["forced_says_nothing"]],
  ["Report this crash opened no window", (r) => (r.report.opened = false), ["report_opens_why"]],
  ["the simplest start lost --simplest", (r) => (r.simplest.cmd = "C:\\rig\\HumanityOS.exe --play"), ["simplest_start"]],
  ["--simplest laid nothing over", (r) => (r.simplest.game_log = "[Boot] first frame drawn 800 ms after the window opened"), ["simplest_start"]],
  ["Quit left the game running", (r) => (r.quit.game_exited = false), ["quit_ends_both"]],
  ["Quit left the base service running", (r) => (r.quit.base_exited = false), ["quit_ends_both"]],
  ["the game was not asked (it was killed)", (r) => (r.quit.game_log = "===== HumanityOS clean shutdown ====="), ["quit_ends_both"]],
  ["taskkill had to force it", (r) => (r.taskkill.exited_gracefully = false), ["taskkill_saves"]],
  ["taskkill's close was not told from a person's", (r) => (r.taskkill.log = "===== HumanityOS clean shutdown ====="), ["taskkill_saves"]],
  ["the base service outlived the game with running in the background off", (r) => (r.ended.base_exited = false), ["ends_with_game"]],
  ["a panic", (r) => (r.panics = 1), ["no_panics"]],
];

for (const [what, breakIt, expect] of broken) {
  test(`one broken link fails its own check: ${what}`, () => {
    const run = whole();
    breakIt(run);
    const r = TJ.judgeTray(run);
    assert.deepStrictEqual(failed(r), expect, what);
    assert.strictEqual(r.ok, false);
    assert.match(TJ.verdictLines(r).at(-1), /RESULT: FAIL/);
  });
}
