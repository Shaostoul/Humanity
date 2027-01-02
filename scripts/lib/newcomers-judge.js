// The newcomers rig's judge (scripts/verify-newcomers.js, `just verify-newcomers`; operator, 2026-12-27: "Our main
// focus is getting the mmo test without home claiming up and running"): what somebody brand new met on a server whose
// homes are closed, as a server ships. Pure: it reads one run's record and the tree's own data, and boots nothing.

"use strict";

const fs = require("fs");
const path = require("path");

/// How much nearer than the arrival rule two people may read (a figure sways where it stands).
const SWAY_M = 0.15;
/// Words of a home that a guest does not have: the garden, the animals, the machines.
const OF_A_HOME = /\b(your (bed|beds|home|house|garden|greenhouse|tower|towers|hens?|animals?|feeder|drone|battery)|flowering|feeder|drone)\b/i;

/// What the tree says a newcomer meets: the sentence a guest is told, the quest everybody is given, the least distance.
function treeData(repo) {
  const read = (f) => fs.readFileSync(path.join(repo, "data", f), "utf8");
  const told = JSON.parse(read("i18n/en.json")).shared_world.guest_arrival_not_open;
  const quest = /^\s*opening:\s*Some\("([^"]+)"\)/m.exec(read("homes/starts.ron"));
  const apart = /^\s*apart_m:\s*\[([^\]]+)\]/m.exec(read("ship/newcomers.ron"));
  if (!told || !quest || !apart) throw new Error("the tree's data has no guest sentence, opening quest or arrival distances");
  return { told, quest: quest[1], apart_m: Math.min(...apart[1].split(",").map(Number)) };
}

/**
 * `run`: { homes: { open, map } as the server had them, others: how many people were there first, probe: the game's
 * record once welcomed (its last frame's `players` in it), notices: every notice seen on screen, panics: lines }.
 * Returns [{ name, ok, detail }].
 */
function judge(run, tree) {
  const out = [];
  const check = (name, ok, detail) => out.push({ name, ok: !!ok, detail });
  const p = run.probe || {};
  const notices = run.notices || [];
  check("homes_closed", run.homes && run.homes.open === false && run.homes.map === false, `the server's homes: ${JSON.stringify(run.homes)}`);
  check("a_guest", p.game_joined && p.last_welcome === "guest" && p.home_away === true && !p.home_plot, `joined ${p.game_joined}, the welcome did "${p.last_welcome}", home put away ${p.home_away}, plot ${JSON.stringify(p.home_plot || null)}`);
  check("told_why", notices.includes(tree.told), `told: ${JSON.stringify(notices)}`);
  const ofAHome = notices.filter((n) => n !== tree.told && OF_A_HOME.test(n));
  check("nothing_of_a_home", ofAHome.length === 0, ofAHome.length ? `a guest was told ${JSON.stringify(ofAHome)}` : "no line about a home they do not have");
  const frame = (p.frames || []).at(-1) || {};
  const me = p.camera_end && p.camera_end.pos;
  const far = me ? (frame.players || []).map((o) => ({ name: o.name, m: Math.hypot(o.pos[0] - me[0], o.pos[2] - me[2]) })) : [];
  check("sees_the_others", far.length >= run.others, `${far.length} of ${run.others} people in view`);
  const near = far.reduce((a, b) => (a && a.m <= b.m ? a : b), null);
  check("stands_apart", near && near.m >= tree.apart_m - SWAY_M, near ? `the nearest, ${near.name}, is ${near.m.toFixed(2)} m away` : "nobody to measure from");
  const q = p.quest_on_hud;
  check("first_steps", q && q.id === tree.quest, `the HUD's quest: ${JSON.stringify(q || null)}`);
  check("no_panic", (run.panics || []).length === 0, `${(run.panics || []).length} panics in game.log`);
  return out;
}

module.exports = { judge, treeData };
