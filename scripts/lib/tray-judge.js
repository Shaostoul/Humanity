// The judge of `just verify-tray` (scripts/verify-tray.js): the base service's tray and what closing
// the game does (docs/design/base-service.md, rung 1 piece 1e; docs/design/notifications.md, "The
// tray"), from what the base service answered (`HumanityOS --tray <line>`, one JSON line each) and
// what base.log and game.log say. Pure, so scripts/tests/tray-judge.test.js holds it to a good run and
// to one broken link at a time.
//
// THE CHAIN, each link a check:
//   tray_up            the base service made its icon and this desktop shows it (a rig asks with
//                      HUMANITY_TRAY=1)
//   menu_whole         the menu offers Play, Open Chat, Lock, the mute lengths and Quit
//   mute_from_menu     Mute everything for an hour turned the menu into Unmute (written through the
//                      base service's settings writer), and Unmute brought the lengths back
//   close_saves        the game's close button closed the game by itself, the world saved first
//   stays              with "Keep HumanityOS running in the background" on, the base service stayed
//                      after the game closed, and said so
//   play_from_tray     the tray's Play started the game again, which drew its first frame
//   crash_stays        the game ended outright (a crash): the base service stayed, said it stopped
//                      unexpectedly, and the menu offered Start again and the crash log, not yet more
//   crash_twice_more   after a second crash in a row, the menu also offered the simplest settings and
//                      Report this crash
//   report_opens_why   Report this crash brought up the window that says why, where feedback is sent from
//   simplest_start     Start with the simplest settings started the game with --simplest, which laid
//                      the lowest graphics over that run (game.log says so) and drew its first frame
//   says_why           each of three bad ends opened the window that says why, with the reason that is
//                      true of it: our own mistake, the graphics card, and that nobody knows
//   card_saves         a lost graphics card in the world: the game saved before it stopped
//   forced_says_nothing  ended by the Task Manager or another program: no window
//   quit_ends_both     the tray's Quit asked the game to save and close, and both programs ended
//   taskkill_saves     `taskkill` without /F (another program's close) closed the game by itself,
//                      saved, never forced
//   ends_with_game     with running in the background off, the base service ended with the game
//   no_panics          no PANIC in any game.log or base.log of the run

"use strict";

const has = (text, needle) => typeof text === "string" && text.includes(needle);
const ids = (answer) => (answer && Array.isArray(answer.menu) ? answer.menu : []);
const hasMute = (menu) => menu.some((id) => id.startsWith("mute:"));

/// Judge one run. `run`:
///   first        the tray's answer with the game running (`--tray state`)
///   muted        its answer to `mute:1h`; unmuted: to `unmute`
///   close        { exited: bool, log: game.log since the close }
///   stayed       { base_running: bool, base_log: base.log since the close }
///   play         { answer: to `play`, game_started: bool, first_frame: bool, base_log }
///   crash1, crash2  { exited, base_running, tray: the answer to `state` after, base_log since }
///                (how: "panic" and "card"; game_log since), crash3: an exit code nobody planned, crash4: "forced"
///   again        the game started from the tray after the first crash (as `simplest`), again3, again4
///   report       { answer: to `crash:report`, opened: bool, base_log }
///   simplest     { answer, game_started, first_frame, cmd: the game's command line, game_log, base_log }
///   quit         { game_exited, base_exited, game_log, base_log } (since the Quit)
///   taskkill     { exited_gracefully: bool, log: the second boot's game.log since the taskkill }
///   ended        { base_exited: bool, base_log: the second boot's base.log }
///   panics       PANIC lines in every log of the run
/// Returns { ok, checks: [{ id, ok, why }] }.
function judgeTray(run) {
  const checks = [];
  const check = (id, ok, why) => checks.push({ id, ok: !!ok, why });

  const first = run.first || {};
  check("tray_up", first.icon === true && first.seen === true, `icon ${first.icon}, seen ${first.seen}`);
  const menu = ids(first);
  const want = ["play", "open:chat", "lock", "quit"];
  const missing = want.filter((id) => !menu.includes(id));
  check("menu_whole", missing.length === 0 && hasMute(menu), `menu ${JSON.stringify(menu)}${missing.length ? `, missing ${missing.join(", ")}` : ""}${hasMute(menu) ? "" : ", no mute length"}`);

  const muted = ids(run.muted);
  const unmuted = ids(run.unmuted);
  check(
    "mute_from_menu",
    muted.includes("unmute") && !hasMute(muted) && !unmuted.includes("unmute") && hasMute(unmuted),
    `after mute:1h ${JSON.stringify(muted)}, after unmute ${JSON.stringify(unmuted)}`
  );

  const close = run.close || {};
  const cl = close.log || "";
  check(
    "close_saves",
    close.exited === true && has(cl, "World saved to") && has(cl, "clean shutdown"),
    `the game exited ${close.exited}, world saved ${has(cl, "World saved to")}, clean shutdown ${has(cl, "clean shutdown")}`
  );
  const stayed = run.stayed || {};
  check(
    "stays",
    stayed.base_running === true && has(stayed.base_log, "keeps running in the background"),
    `the base service still running ${stayed.base_running}, said so ${has(stayed.base_log, "keeps running in the background")}`
  );

  const play = run.play || {};
  check(
    "play_from_tray",
    play.game_started === true && play.first_frame === true && has(play.base_log, "Play: started the game"),
    `a game started ${play.game_started}, its first frame ${play.first_frame}, base.log says so ${has(play.base_log, "Play: started the game")}`
  );

  const c1 = run.crash1 || {};
  const m1 = ids(c1.tray);
  check(
    "crash_stays",
    c1.exited === true && c1.base_running === true && has(c1.base_log, "stopped unexpectedly") && has(c1.base_log, "(1 in a row)") && m1.includes("play") && m1.includes("crash:log") && !m1.includes("play:simplest"),
    `the game ended ${c1.exited}, the base service stayed ${c1.base_running} (said so ${has(c1.base_log, "stopped unexpectedly")}, 1 in a row ${has(c1.base_log, "(1 in a row)")}), menu ${JSON.stringify(m1)}`
  );
  const c2 = run.crash2 || {};
  const m2 = ids(c2.tray);
  const again = run.again || {};
  check(
    "crash_twice_more",
    again.game_started === true && c2.base_running === true && has(c2.base_log, "(2 in a row)") && m2.includes("play:simplest") && m2.includes("crash:report"),
    `started again ${again.game_started}, after the second crash the base service stayed ${c2.base_running} (2 in a row ${has(c2.base_log, "(2 in a row)")}), menu ${JSON.stringify(m2)}`
  );
  const OPENED = "the crash window opened";
  const c3 = run.crash3 || {};
  const c4 = run.crash4 || {};
  const said = [[c1, "A mistake in our code"], [c2, "The graphics card stopped answering"], [c3, "We do not know why"]];
  check(
    "says_why",
    said.every(([c, why]) => has(c.base_log, `why the game stopped: ${why}`) && has(c.base_log, OPENED)),
    said.map(([c, why]) => `${c.how}: "${why}" ${has(c.base_log, `why the game stopped: ${why}`)}, its window opened ${has(c.base_log, OPENED)}`).join("; ")
  );
  check("card_saves", c2.exited === true && has(c2.game_log, "World saved to"), `world saved ${has(c2.game_log, "World saved to")}`);
  check(
    "forced_says_nothing",
    c4.exited === true && !has(c4.base_log, "why the game stopped") && !has(c4.base_log, OPENED),
    `the game ended ${c4.exited}, a window opened ${has(c4.base_log, OPENED)}`
  );
  const report = run.report || {};
  check("report_opens_why", report.opened === true, `the window that says why opened ${report.opened}`);
  const simplest = run.simplest || {};
  check(
    "simplest_start",
    simplest.game_started === true && simplest.first_frame === true && /(^|\s)--simplest(\s|$)/.test(simplest.cmd || "") && has(simplest.game_log, "[low-impact] ON (the simplest settings"),
    `a game started ${simplest.game_started} with --simplest ${/(^|\s)--simplest(\s|$)/.test(simplest.cmd || "")}, the lowest graphics laid over ${has(simplest.game_log, "[low-impact] ON (the simplest settings")}, its first frame ${simplest.first_frame}`
  );

  const quit = run.quit || {};
  check(
    "quit_ends_both",
    quit.game_exited === true &&
      quit.base_exited === true &&
      has(quit.game_log, "the person quit HumanityOS") &&
      has(quit.game_log, "clean shutdown") &&
      has(quit.base_log, "HumanityOS quits"),
    `the game exited ${quit.game_exited} (asked ${has(quit.game_log, "the person quit HumanityOS")}, clean ${has(quit.game_log, "clean shutdown")}), the base service exited ${quit.base_exited} (said so ${has(quit.base_log, "HumanityOS quits")})`
  );

  const tk = run.taskkill || {};
  const tl = tk.log || "";
  check(
    "taskkill_saves",
    tk.exited_gracefully === true && has(tl, "another program asked HumanityOS to close") && has(tl, "clean shutdown"),
    `closed without force ${tk.exited_gracefully}, asked-to-close logged ${has(tl, "another program asked HumanityOS to close")}, clean shutdown ${has(tl, "clean shutdown")}`
  );
  const ended = run.ended || {};
  check(
    "ends_with_game",
    ended.base_exited === true && has(ended.base_log, "started for the game, ends"),
    `the base service ended ${ended.base_exited}, said why ${has(ended.base_log, "started for the game, ends")}`
  );
  check("no_panics", Number(run.panics || 0) === 0, `${run.panics || 0} PANIC line(s)`);
  return { ok: checks.every((c) => c.ok), checks };
}

/// The verdict's lines, one per check, then the result.
function verdictLines(result) {
  const lines = result.checks.map((c) => `${c.ok ? "PASS" : "FAIL"}  ${c.id.padEnd(18)} ${c.why}`);
  const failed = result.checks.filter((c) => !c.ok).length;
  lines.push(result.ok ? `RESULT: PASS  ${result.checks.length}/${result.checks.length} links of the tray's chain held` : `RESULT: FAIL  ${failed} of ${result.checks.length} links broke`);
  return lines;
}

module.exports = { judgeTray, verdictLines };
