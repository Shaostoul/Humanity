// TEMPORARY (never merged): break the code in rounds, each break caught by a different test; run; expect the named test
// to fail; put the code back.
const fs = require("fs"), cp = require("child_process");
const WL = "src/relay/world_line.rs", FL = "src/relay/flood.rs", API = "src/relay/world_line_api.rs", GUI = "src/gui/world_line.rs", HP = "src/engine/home_plot.rs", P = "src/gui/pages/server_settings/world_line.rs", MH = "src/relay/handlers/msg_handlers.rs";
const rounds = [
  [
    [WL, "mine.max(self.round[rest as usize]) + 1", "(mine * 0).max(self.round[rest as usize]) + 1", "an_address_with_a_crowd_gets_one_place_a_round"],
    [WL, "let shut = |a: &KeyId| at.get(a).is_some_and(|n| *n >= share);", "let shut = |a: &KeyId| at.get(a).is_some_and(|n| *n >= share && share == 0);", "one_address_cannot_fill_the_world_or_the_line"],
    [WL, "|| i.kept.is_some_and(|until| until > now)", "|| i.kept.is_some_and(|until| until > now && false)", "a_place_in_the_world_outlasts_a_dropped_connection"],
    [WL, "if n < 1.0 {\n            return None;\n        }", "let n = n.max(1.0);", "the_time_is_from_the_places_that_came_free"],
    [WL, "if staff && self.rules.staff_go_ahead {", "if staff {", "who_goes_ahead_is_the_owners_to_say"],
    [WL, "self.put(who, *spot, address, ticket, now);", "self.put(who, *spot, address, ticket.map(|b| b ^ 1), now);", "a_restart_does_not_empty_the_line"],
    [FL, "&& !live.world.holders.contains(&kid)", "", "whoever_is_next_in_the_worlds_line_gets_a_connection"],
    [API, "if banned || ", "let _ = banned;\n    if ", "standing_in_line_is_signed_for"],
    [WL, "kept.extend(changes.clone());", "kept = changes.clone();", "a_number_from_server_settings_wins_over_the_file"],
    [GUI, "let hours = most >= 180;", "let hours = most >= 90;", "gui::world_line::tests::"],
    [HP, " || g.in_line {", " {\n        let _ = g.in_line;", "engine::home_plot::"],
    [P, "    (\"idle_minutes_always\", \"line_admin.idle_minutes_always\", \"line_admin.idle_minutes_always_hint\"),\n];", "    (\"idle_minutes\", \"line_admin.idle_minutes_always\", \"line_admin.idle_minutes_always_hint\"),\n];", "the_panel_sends_what_the_registry_takes"],
  ],
  [
    [WL, "if let Some(ends) = w.turn.filter(|ends| *ends <= now) {", "if let Some(ends) = w.turn.filter(|ends| *ends <= now && false) {", "a_turn_is_held_and_then_goes_to_the_next"],
    [WL, "if other.due >= now && !shut", "if !shut", "whoever_is_away_is_passed_by_and_keeps_their_place"],
    [WL, "*served = w.spot.1.max(*served);", "let _ = served;", "nobody_waits_for_ever_behind_new_addresses"],
    [WL, "if self.waiting.is_empty() { 0 } else { r.idle_minutes_in_line }", "r.idle_minutes_in_line", "whoever_does_nothing_while_others_wait_steps_out"],
    [MH, "if !crate::relay::world_line::let_in(state, &world, my_key, from) {", "if !crate::relay::world_line::let_in(state, &world, my_key, from) && false {", "the_second_person_waits_until_the_first_leaves"],
    [FL, "let open_here = open_cap - live.world.kept.min(open_cap / 2);", "let open_here = open_cap;", "whoever_is_next_in_the_worlds_line_gets_a_connection"],
  ],
  [
    [FL, "newcomers < open_cap + reserve / 2 && ", "", "whoever_is_next_in_the_worlds_line_gets_a_connection"],
  ],
];
const filter = ["world_line", "the_second_person_waits", "whoever_is_next", "the_panel_sends_what_the_registry_takes", "engine::home_plot::"];
const run = () => cp.spawnSync("cargo", ["test", "--lib", "-p", "humanity-engine", "--no-fail-fast", "--", ...filter], { encoding: "utf8", maxBuffer: 1 << 28 });
const tell = (out) => console.log(out.split("\n").filter((l, i, all) => /^test result|^error|^ +--> |FAILED$|panicked at/.test(l) || /panicked at/.test(all[i - 1] || "") || /^ +(left|right): /.test(l)).slice(0, 90).join("\n"));
let bad = 0;
console.log("::group::As it is");
{ const r = run(); tell(r.stdout + r.stderr); if (r.status) bad++; console.log(r.status ? "RED AS IT IS" : "green as it is"); }
console.log("::endgroup::");
for (const round of rounds) {
  const good = new Map();
  for (const [f, a, b] of round) {
    const s = fs.readFileSync(f, "utf8").replace(/\r\n/g, "\n");
    if (!good.has(f)) good.set(f, s);
    if (s.split(a).length !== 2) { console.log("NOT FOUND ONCE:", f, a.slice(0, 80)); bad++; continue; }
    fs.writeFileSync(f, s.replace(a, () => b));
  }
  const r = run(), out = r.stdout + r.stderr, built = !out.includes("could not compile");
  for (const [f, s] of good) fs.writeFileSync(f, s);
  tell(out);
  for (const [, a, , name] of round) {
    const red = out.split("\n").some((l) => l.startsWith("test ") && l.includes(name) && l.endsWith("FAILED"));
    if (!red) bad++;
    console.log(!built ? "NOT TESTED, a break does not compile:" : red ? "RED  " : "GREEN!", name, "<-", a.trim().slice(0, 70));
  }
}
process.exit(bad ? 1 : 0);
