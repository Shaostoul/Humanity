// TEMPORARY (never merged): break the code in rounds, each break caught by a different test; run; expect the named test
// to fail; put the code back.
const fs = require("fs"), cp = require("child_process");
const R = "src/relay/", H = R + "handlers/";
const ML = H + "member_list.rs", HA = H + "homes_away.rs", HS = R + "storage/homes_away.rs", AC = R + "storage/account.rs", HP = H + "home_plots.rs", MH = H + "msg_handlers.rs", SB = H + "shared_build.rs", SU = H + "sign_ups.rs", FL = R + "flood.rs", RL = R + "relay.rs", WL = R + "world_line.rs", QW = R + "queue_watch.rs", GI = H + "game_interest.rs";
const NR = "src/engine/net_route.rs", FW = "src/engine/frame_ws_poll.rs", EH = "src/engine/home_plot.rs", CA = "src/gui/pages/chat/people/card_actions.rs", GL = "src/gui/world_line.rs", PH = "src/gui/pages/server_settings/homes.rs";
const FRIEND = "a_friend_goes_ahead_only_as_far_as_the_owner_says";
const rounds = [
  [
    [ML, "        tokio::time::sleep(GATHER_FOR).await;\n", "", "a_change_goes_only_to_whoever_is_looking"],
    [HS, "ORDER BY last_here_day, assigned_at, plot_id", "ORDER BY plot_id", "the_longest_away_comes_first"],
    [HS, "let off = (today - known.unwrap_or(today) - 1).max(0);", "let off = (today - known.unwrap_or(today) - 1).max(0) * 0;", "a_day_the_server_was_off_counts_for_nobody"],
    [AC, "DELETE FROM world_pieces WHERE owner_did = ?1 OR packed_for = ?1", "DELETE FROM world_pieces WHERE owner_did = ?1", "an_erase_takes_the_day_and_what_was_packed"],
    [HA, "away.retain(|(_, holder)| !here.contains(holder));", "let _ = here;", "whoever_is_here_keeps_their_home"],
    [SB, "for up in [(false, false), (false, true), (true, false), (true, true)] {", "for up in [(false, false)] {", "what_was_packed_moves_onto_the_grid_together"],
    [EH, "WelcomeHome::Guest { .. } if !told_guest => return None,", "WelcomeHome::Guest { .. } if !told_guest && false => return None,", "whoever_comes_back_is_told_what_became_of_their_home"],
    [SU, "saturating_add(doublings)", "saturating_add(doublings * 0)", "past_five_new_accounts_an_hour_an_address_answers_a_puzzle_and_past_a_hundred_none_comes_in"],
    [FL, "s.new_accounts_most_per_hour = s.new_accounts_most_per_hour.clamp(1, 1_000);", "s.new_accounts_most_per_hour = s.new_accounts_most_per_hour.max(1);", "the_owner_sets_how_many_new_accounts"],
    [RL, "state.flood.harder(puzzle, crate::relay::handlers::sign_ups::puzzle_for_new(&state, &client_ip, &public_key))", "state.flood.harder(puzzle, None)", "a_sixth_new_account_from_an_address_answers_a_puzzle_and_is_in"],
    [WL, "if !self.inside.contains_key(by) {\n            return Err(NotAhead::Outside)", "if !self.inside.contains_key(by) && false {\n            return Err(NotAhead::Outside)", FRIEND],
    [CA, "if !state.world_people.line.friends_ahead || !friends(state, key) {", "if !state.world_people.line.friends_ahead {", "a_friends_card_brings_them_into_the_shared_world"],
    [GL, "Some(\"enough\") => \"line.bring_enough\",", "Some(\"enough\") => \"line.bring_done\",", "a_place_a_turn_and_a_full_line_are_read_and_said"],
    [QW, "capacity.max(1).next_power_of_two()", "capacity.max(1)", "the_slowest_reader_and_the_hours_skips_are_told"],
    [GI, "drawn.iter().filter(|id| !now.contains_key(*id))", "drawn.iter().filter(|id| !now.contains_key(*id) && false)", "whoever_missed_messages_is_told_what_is_not_as_they_draw_it"],
    [NR, "people.into_iter().chain(world.query::<&RemoteNpc>().iter().map(|n| n.entity_id)).collect()", "people.into_iter().chain(world.query::<&RemoteNpc>().iter().map(|n| n.entity_id).take(0)).collect()", "after_a_skip_the_app_names_whom_it_draws"],
    [FW, "            out.push(Deferred::Game(val.to_string())); // who is in view", "            // who is in view", "a_resync_reaches_the_shared_world"],
  ],
  [
    [HS, "CASE last_here_day WHEN 0 THEN ?2 ELSE", "CASE last_here_day WHEN 0 THEN 0 ELSE", "a_home_from_before_counts_from_the_first_start"],
    [HS, "owner_did = ?3 AND last_here_day < ?4", "owner_did = ?3 AND last_here_day < ?4 + 100000", "what_stood_there_is_packed_and_comes_back"],
    [HA, "        if free_of(world, db, &start.plot_kind)? > 0 {", "        if free_of(world, db, &start.plot_kind)? > 0 && false {", "the_home_away_longest_goes_to_whoever_asks_and_only_on_a_full_ship"],
    [HA, "if days == 0 {", "if days == 0 && false {", "whoever_is_here_keeps_their_home"],
    [HA, "    shared_build::put_up(state, world, &frame, fitting);\n", "", "whoever_comes_back_finds_their_things"],
    [HA, "away_days: self.away_days.min(3650)", "away_days: self.away_days", "the_days_are_the_owners_to_set"],
    [HP, "                homes_away::make_room(state, &mut world, my_key, &kind);\n", "                let _ = &kind;\n", "a_choice_frees_one_too_and_says_how_long_a_home_is_kept"],
    [SB, "    if book.by_frame.get(frame).is_some_and(|f| !f.pieces.is_empty()) {\n        return Vec::new();", "    if book.by_frame.get(frame).is_some_and(|f| !f.pieces.is_empty() && false) {\n        return Vec::new();", "what_was_packed_moves_onto_the_grid_together"],
    [SU, "NewAccount::Puzzle(_) if solved => {}", "NewAccount::Puzzle(_) => {}", "a_hundred_at_the_same_moment_do_not_slip_past_the_puzzle"],
    [WL, "if mine.len() >= self.rules.friends_an_hour as usize {", "if mine.len() >= self.rules.friends_an_hour as usize && false {", FRIEND],
    [CA, "if !state.world_people.line.friends_ahead || !friends(state, key) {", "if !friends(state, key) {", "a_friends_card_brings_them_into_the_shared_world"],
    [QW, "now.saturating_duration_since(**at) < HOUR).count()", "now.saturating_duration_since(**at) < HOUR * 9).count()", "the_slowest_reader_and_the_hours_skips_are_told"],
    [GI, "now.saturating_duration_since(*at) < AGAIN_AFTER)", "now.saturating_duration_since(*at) < AGAIN_AFTER * 0)", "whoever_missed_messages_is_told_what_is_not_as_they_draw_it"],
    [RL, "crate::relay::handlers::game_interest::view_again(&state_clone, &my_key_for_recv, &raw).await;", "", "after_a_skip_whoever_is_gone_is_taken_away"],
    [NR, "at.get_or_insert(now + if welcomed { VIEW_AGAIN } else { WELCOME_WITHIN });", "at.replace(now + if welcomed { VIEW_AGAIN } else { WELCOME_WITHIN });", "after_a_skip_the_app_names_whom_it_draws"],
  ],
  [
    [HA, "state.live_conns.read().await.sockets.keys().map(", "state.live_conns.read().await.sockets.keys().take(0).map(", "whoever_is_here_keeps_their_home"],
    [MH, "    super::homes_away::before_join(state, &mut world, my_key, &mut join_home);\n", "    let _ = &mut join_home;\n", "a_home_of_somebody_away_goes_and_their_things_come_back"],
    [RL, "                            let bits = state.flood.harder(None, Some(bits));\n", "                            let _ = bits;\n                            let bits = None;\n", "whoever_loses_the_race_is_asked_again_and_not_refused"],
    [WL, "if self.friends_now() >= most {", "if self.friends_now() >= most && false {", FRIEND],
    [WL, "\"why_not\": said.err().map(NotAhead::word)", "\"why_not\": said.err().map(|_| \"off\")", "a_friend_in_the_world_brings_one_ahead_of_the_line"],
    [QW, "        skips.push_back(now);\n", "", "after_a_skip_whoever_is_gone_is_taken_away"],
  ],
  [[WL, "        self.invited.remove(&id);\n", "", FRIEND]],
  [[WL, "self.put(who, *spot, address, ticket, *brought, now);", "self.put(who, *spot, address, ticket, *brought && false, now);", FRIEND]],
  [[WL, "        self.invited.retain(|_, until| *until > now);\n", "", FRIEND]],
];
const filter = ["member_list", "homes_away", "a_home_of_somebody_away", "what_was_packed", "whoever_comes_back", "sign_ups", "new_account", "whoever_loses_the_race", "world_line", "a_friend", "a_place_a_turn", "queue_watch", "game_interest", "after_a_skip", "a_resync"];
const cargo = (extra) => cp.spawnSync("cargo", ["test", "--lib", "-p", "humanity-engine", "--no-fail-fast", "--", ...extra], { encoding: "utf8", maxBuffer: 1 << 28 });
const tell = (out) => console.log(out.split("\n").filter((l, i, all) => /^test result|^error|^ +--> |FAILED$|panicked at/.test(l) || /panicked at/.test(all[i - 1] || "") || /^ +(left|right): /.test(l)).slice(0, 200).join("\n"));
let bad = 0;
console.log("::group::As it is");
{ const r = cargo(filter); tell(r.stdout + r.stderr); if (r.status) bad++; console.log(r.status ? "RED AS IT IS" : "green as it is"); }
console.log("::endgroup::");
{ const r = cargo(["what_one_sign_in_costs", "--nocapture"]); console.log(r.stdout.split("\n").filter((l) => /MEASURED/.test(l)).join("\n") || "MEASURED NOTHING"); }
for (const round of rounds) {
  const good = new Map();
  for (const [f, a, b] of round) {
    const s = fs.readFileSync(f, "utf8").replace(/\r\n/g, "\n");
    if (!good.has(f)) good.set(f, s);
    if (s.split(a).length !== 2) { console.log("NOT FOUND ONCE:", f, a.slice(0, 80)); bad++; continue; }
    fs.writeFileSync(f, s.replace(a, () => b));
  }
  if (process.argv[2] === "look") { for (const [f, s] of good) fs.writeFileSync(f, s); continue; }
  const r = cargo(filter), out = r.stdout + r.stderr, built = !out.includes("could not compile");
  for (const [f, s] of good) fs.writeFileSync(f, s);
  tell(out);
  for (const [, a, , name] of round) {
    const red = out.split("\n").some((l) => l.startsWith("test ") && l.includes(name) && l.endsWith("FAILED"));
    if (!red) bad++;
    console.log(!built ? "NOT TESTED, a break does not compile:" : red ? "RED  " : "GREEN!", name, "<-", a.trim().slice(0, 70));
  }
}
process.exit(bad ? 1 : 0);
