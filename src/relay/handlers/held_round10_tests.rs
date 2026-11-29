// Child of handlers/held_tests.rs (#[path]): the owner branch's ninth review (2026-11-22), M2 and
// the M5 edge cases, fixed in round 10 (2026-11-27). Each test was seen failing once, recorded at
// the test (scratchpad ownfix12-red-relay.log).

use super::*;
use crate::relay::storage::reports::PARTIAL_HIDE_PREFIX;

/// Tom's posts at `stamps` (each after his first, at 42) in #global, and the report's evidence
/// naming every one of them in order, 42 first.
fn more_posts(st: &RelayState, id: i64, tom: &Person, stamps: &[i64]) {
    for stamp in stamps {
        st.db
            .with_conn(|c| {
                c.execute(
                    "INSERT INTO messages (msg_type, from_key, from_name, content, timestamp, raw_json, channel_id) VALUES ('chat', ?1, 'Tom', 'and another', ?2, '{}', 'global')",
                    rusqlite::params![tom.key, stamp],
                )
            })
            .unwrap();
    }
    let mut all = vec![json!({ "kind": "post", "from": tom.key, "timestamp": 42 })];
    all.extend(stamps.iter().map(|s| json!({ "kind": "post", "from": tom.key, "timestamp": s })));
    let evidence = serde_json::Value::Array(all).to_string();
    st.db.with_conn(|c| c.execute("UPDATE reports_v2 SET evidence = ?2 WHERE id = ?1", rusqlite::params![id, evidence])).unwrap();
}

/// Make the `n`th hide from now (1-based, counting a post found already gone) find no owner key
/// card to seal to: each hide's hook sets the next one's, and the `n`th takes the card away.
fn card_gone_at(st: &Arc<RelayState>, d: &Dirs, n: usize) {
    fn hook(st: Arc<RelayState>, held: std::path::PathBuf, left: usize) -> Box<dyn FnMut() + Send> {
        let mut once = Some((st, held));
        Box::new(move || {
            let Some((st, held)) = once.take() else { return };
            if left <= 1 {
                st.db.with_conn(|c| c.execute("DELETE FROM key_cards", [])).unwrap();
            } else {
                let next = hook(st, held.clone(), left - 1);
                crate::relay::storage::held::BEFORE_HIDE.lock().unwrap().push((held, next));
            }
        })
    }
    let held = held_dir_beside(d.folders());
    crate::relay::storage::held::BEFORE_HIDE.lock().unwrap().push((held.clone(), hook(st.clone(), held, n)));
}

/// The owner's key card, kept here again (after `card_gone_at` took it away).
fn card_back(st: &RelayState, own: &Person) {
    let c = key_card::sign_card(&own.seed, TS).unwrap();
    assert!(st.db.store_key_card(&c).unwrap().stored(), "test setup: the card is back");
}

/// `who` decides report `id` as `hide_and_keep` straight through `hide_and_keep_in` (the words it
/// returns, as the decision path tells them).
fn hide(st: &Arc<RelayState>, d: &Dirs, id: i64, who: &Person) -> Result<String, String> {
    let report = st.db.report_by_id(id).unwrap().unwrap();
    let raw = json!({ "action": signed(st, who, "hide_and_keep", "report", id, 0) });
    block(hide_and_keep_in(st, &who.key, &report, crate::relay::handlers::reports::posts_of(&report), &raw, d.folders()))
}

fn signed_records(st: &RelayState) -> i64 {
    st.db.with_conn(|c| c.query_row("SELECT COUNT(*) FROM held_actions WHERE action = 'hide_and_keep'", [], |r| r.get(0))).unwrap()
}

/// M2: A DECISION ON A PARTLY HIDDEN REPORT KEEPS THE RECORD OF WHAT WAS HIDDEN, THE LIST SAYS HOW
/// MANY OF ITS POSTS ARE HELD, AND A DISMISS SAYS WHAT HAPPENS TO THEM. A hide stops after the first
/// of two posts; the Reports list sends `held: 1` with the report and its part-way words; a second
/// moderator dismisses it with a note: they are told the held post stays held (and who can put it
/// back), and the decided report holds the part-way words AND the note.
/// Each check is collected and all are reported together, so one red run shows every fix missing.
/// Seen red 2026-11-27 (scratchpad ownfix12-red-rust.log): with every round-10 fix put back,
/// "recorded" failed first (left 0, right 1); with the list's count, the Dismiss words and the
/// appended note put back, all three of those checks failed in one run.
#[test]
fn a_decision_on_a_partly_hidden_report_keeps_its_record_and_says_what_stays_held() {
    let d = dirs("r10_dismiss");
    let (st, id, _rae, tom, ada) = reported_post("r10_dismiss", &d);
    make_owner(&st, &person(9), true);
    more_posts(&st, id, &tom, &[43]);
    card_gone_at(&st, &d, 2);
    let words = hide(&st, &d, id, &ada).expect_err("it stopped part-way");
    assert!(words.starts_with(PARTIAL_HIDE_PREFIX), "{words}");
    assert_eq!(signed_records(&st), 1, "the post it did hide was hidden under the moderator's signed action, recorded");
    let mut fails: Vec<String> = Vec::new();

    let mut rx = st.broadcast_tx.subscribe();
    crate::relay::handlers::reports::handle_list(&st, &ada.key, &json!({ "state": "open" }));
    let items = drain(&mut rx)
        .into_iter()
        .find_map(|m| match m {
            RelayMessage::Reports { to, items, .. } if to == ada.key => Some(items),
            _ => None,
        })
        .expect("the list");
    let item = items.iter().find(|i| i["id"].as_i64() == Some(id)).expect("the report is listed open");
    if item["held"] != json!(1) {
        fails.push(format!("the list says how many of its posts are held: {}", item["held"]));
    }
    if item["decision_note"].as_str() != Some(words.as_str()) {
        fails.push(format!("the list sends the part-way words: {}", item["decision_note"]));
    }

    let mo = person(4);
    st.db.set_role(&mo.key, "admin").unwrap();
    let mut rx = st.broadcast_tx.subscribe();
    block(handle_decide_in(&st, &mo.key, &json!({ "type": "report_decide", "id": id, "decision": "dismiss", "note": "nothing more to do" }), d.folders()));
    let said = told(&drain(&mut rx), &mo.key);
    if !(said.contains("stay held") && said.contains("does not put them back") && said.contains("only the owner can restore them")) {
        fails.push(format!("the Dismiss says what happens to the held post: {said}"));
    }
    let r = st.db.report_by_id(id).unwrap().unwrap();
    assert_eq!(r.decision.as_deref(), Some("dismiss"));
    if r.decision_note != format!("{words}\nnothing more to do") {
        fails.push(format!("the decided report keeps the record of what was hidden, then the note: {:?}", r.decision_note));
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// M5 EDGE: A SECOND PART-WAY RUN ADDS ITS WORDS AFTER THE FIRST RUN'S. Three posts: the first run
/// hides post 1 and stops at post 2; the second hides post 2 and stops at post 3. The report stays
/// open and names both runs' posts, each run's signed action recorded.
/// Seen red 2026-11-27 with every round-10 fix put back (scratchpad ownfix12-red-rust.log): the
/// report held only the second run's words ("the report names what both runs hid").
#[test]
fn a_second_part_way_run_adds_its_words_after_the_first_runs() {
    let d = dirs("r10_twice");
    let (st, id, _rae, tom, ada) = reported_post("r10_twice", &d);
    let own = person(9);
    make_owner(&st, &own, true);
    more_posts(&st, id, &tom, &[43, 44]);
    card_gone_at(&st, &d, 2);
    let first = hide(&st, &d, id, &ada).expect_err("the first run stops at post 2");
    assert!(first.contains("Post 2 could not be hidden"), "{first}");
    card_back(&st, &own);
    card_gone_at(&st, &d, 3);
    let second = hide(&st, &d, id, &ada).expect_err("the second run stops at post 3");
    assert!(second.starts_with(PARTIAL_HIDE_PREFIX) && second.contains("post(s) 2 in the report's order") && second.contains("Post 3 could not be hidden"), "{second}");
    let r = st.db.report_by_id(id).unwrap().unwrap();
    assert_eq!(r.state, "open");
    assert_eq!(r.decision_note, format!("{first}\n{second}"), "the report names what both runs hid");
    assert_eq!(signed_records(&st), 2, "each run's signed action is recorded");
}

/// M5 EDGE: A RUN THAT FINDS THE REST GONE CARRIES OUT THE DECISION AND SAYS THE EARLIER POSTS STAY
/// HELD. Two posts: the first run hides post 1 and stops at post 2; Tom then deletes post 2. The
/// next run finds nothing in view: the report is decided (every post held or gone), the moderator
/// is told the earlier post stays held, and the report keeps the first run's words. A run that fails
/// with nothing hidden while an earlier run's post is held says so too.
/// Seen red 2026-11-27 (scratchpad ownfix12-red-rust.log): with every round-10 fix put back, the
/// failing run said "Nothing was hidden" ("not 'Nothing was hidden' while post 1 is held"); with only
/// the appended note put back, "the report keeps the first run's words". Seen red 2026-11-28 (the
/// round-10 critic) with the run that hid nothing still recording its signed action: "only the run
/// that hid something is recorded" (left 2, right 1).
#[test]
fn a_run_that_finds_the_rest_gone_carries_out_the_decision_and_says_the_earlier_posts_stay_held() {
    let d = dirs("r10_gone");
    let (st, id, _rae, tom, ada) = reported_post("r10_gone", &d);
    let own = person(9);
    make_owner(&st, &own, true);
    more_posts(&st, id, &tom, &[43]);
    card_gone_at(&st, &d, 2);
    let first = hide(&st, &d, id, &ada).expect_err("the first run stops at post 2");
    // A run that fails before hiding anything while post 1 is held (the card back for its start,
    // gone again by post 2).
    card_back(&st, &own);
    card_gone_at(&st, &d, 2);
    let again = hide(&st, &d, id, &ada).expect_err("no card for post 2");
    assert!(again.contains("Nothing more was hidden") && again.contains("stay held"), "not 'Nothing was hidden' while post 1 is held: {again}");
    card_back(&st, &own);
    st.db.with_conn(|c| c.execute("DELETE FROM messages WHERE timestamp = 43", [])).unwrap();
    let all = decide(&st, &d, &ada, id, "hide_and_keep");
    let said = told(&all, &ada.key);
    let r = st.db.report_by_id(id).unwrap().unwrap();
    assert_eq!(r.decision.as_deref(), Some("hide_and_keep"), "the report is decided: {said}");
    assert!(said.contains("Nothing more to hide") && said.contains("stay held"), "the earlier post stays held: {said}");
    assert!(r.decision_note.starts_with(&first), "the report keeps the first run's words: {}", r.decision_note);
    assert_eq!(signed_records(&st), 1, "only the run that hid something is recorded (the public count of hides counts it once)");
}

/// M5 EDGE: A START DOES NOT COMPLETE A HIDE A STOP CUT SHORT BETWEEN TWO POSTS. Two posts: post 1
/// is sealed and out of view (a crash right after), post 2 still in view. The start leaves the
/// report open with words saying which is held and which is not (never "the post out of view, as
/// decided"), queues the linked servers' delete for the held post, and a second start leaves it be.
/// Seen red 2026-11-27 with every round-10 fix put back: "a start completes none" failed (left 1, right 0): the report
/// was decided with UNFINISHED_HIDE_NOTE_NO_RECORD while post 2 was in view.
#[test]
fn a_start_does_not_complete_a_hide_a_stop_cut_short_between_two_posts() {
    let d = dirs("r10_crash");
    let (st, id, _rae, tom, ada) = reported_post("r10_crash", &d);
    make_owner(&st, &person(9), true);
    more_posts(&st, id, &tom, &[43]);
    st.db.hide_run_begin(id, &ada.key, 1).unwrap(); // the run's mark, before it hid anything
    assert!(st.db.hide_post_in(id, &tom.key, 42, &ada.key, 1, d.folders()).unwrap().is_some(), "post 1 sealed and out of view");
    assert_eq!(block(crate::relay::handlers::held::complete_unfinished_hides(&st)), 0, "a start completes none");
    let r = st.db.report_by_id(id).unwrap().unwrap();
    assert_eq!((r.state.as_str(), r.decision.as_deref()), ("open", None), "the report stays open");
    assert!(
        r.decision_note.starts_with(PARTIAL_HIDE_PREFIX)
            && r.decision_note.contains("server stopped")
            && r.decision_note.contains("Post(s) 2 in the report's order are still in view")
            && r.decision_note.contains("signed record of the run that stopped was lost")
            && r.decision_note.ends_with("Held now: post(s) 1 of the report's 2."),
        "the report says which post is held and which is not: {}",
        r.decision_note
    );
    assert!(outbox_kinds(&st).iter().any(|k| k == "delete"), "the linked servers' delete for the held post is queued");
    let note = r.decision_note.clone();
    assert_eq!(block(crate::relay::handlers::held::complete_unfinished_hides(&st)), 0, "a second start completes none");
    assert_eq!(st.db.report_by_id(id).unwrap().unwrap().decision_note, note, "and leaves the words as they were");
}

/// THE ROUND-10 CRITIC: A SECOND RUN A STOP CUTS SHORT IS SEEN AT START TOO. Three posts: a live run
/// hides post 1 and stops at post 2, saying so; a second run hides post 2 and the server is killed
/// before it writes anything (its words and its signed record never land; its mark stays). The
/// start finds that run's mark and adds words: post 3 still in view, the run's record lost, what is
/// held now. A second start leaves them be. A report with no run marked is left alone.
/// Seen red 2026-11-28 against round 10 (the start passed by every report whose words began with
/// the part-way prefix): "the start adds words saying what is held now" failed, the words still
/// saying post 2 was in view.
#[test]
fn a_second_run_a_stop_cuts_short_is_seen_at_start() {
    let d = dirs("r10_second_kill");
    let (st, id, _rae, tom, ada) = reported_post("r10_second_kill", &d);
    let own = person(9);
    make_owner(&st, &own, true);
    more_posts(&st, id, &tom, &[43, 44]);
    card_gone_at(&st, &d, 2);
    let first = hide(&st, &d, id, &ada).expect_err("the first run stops at post 2");
    assert!(first.ends_with("Held now: post(s) 1 of the report's 3."), "the words end with what is held: {first}");
    assert_eq!(block(crate::relay::handlers::held::complete_unfinished_hides(&st)), 0);
    assert_eq!(st.db.report_by_id(id).unwrap().unwrap().decision_note, first, "a start leaves words that are still true alone");
    card_back(&st, &own);
    // The second run, killed after hiding post 2: the post is held, nothing else landed.
    st.db.hide_run_begin(id, &ada.key, 2).unwrap();
    assert!(st.db.hide_post_in(id, &tom.key, 43, &ada.key, 2, d.folders()).unwrap().is_some(), "post 2 sealed and out of view");
    assert_eq!(block(crate::relay::handlers::held::complete_unfinished_hides(&st)), 0, "post 3 is still in view: nothing is completed");
    let r = st.db.report_by_id(id).unwrap().unwrap();
    assert_eq!(r.state, "open");
    let added = r.decision_note.strip_prefix(&format!("{first}\n")).unwrap_or("").to_string();
    assert!(
        added.contains("server stopped") && added.contains("Post(s) 3 in the report's order are still in view") && added.contains("signed record of the run that stopped was lost") && added.ends_with("Held now: post(s) 1, 2 of the report's 3."),
        "the start adds words saying what is held now: {}",
        r.decision_note
    );
    assert_eq!(block(crate::relay::handlers::held::complete_unfinished_hides(&st)), 0);
    assert_eq!(st.db.report_by_id(id).unwrap().unwrap().decision_note, r.decision_note, "a second start leaves them be");
}

/// THE ROUND-10 CRITIC: A COPY WAITING FOR AN OWNER CHANGE IS NOT SAID TO BE SEALED. A post hidden
/// while an owner change is in progress waits, unsealed; a Dismiss of its report says so, never
/// "sealed to the owner's key card".
/// Seen red 2026-11-28 against round 10: "the Dismiss says the copy waits, unsealed" failed (it said
/// "sealed to the owner's key card").
#[test]
fn a_copy_waiting_for_an_owner_change_is_not_said_to_be_sealed() {
    let d = dirs("r10_waiting");
    let (st, id, _rae, tom, ada) = reported_post("r10_waiting", &d);
    make_owner(&st, &person(9), true);
    more_posts(&st, id, &tom, &[43]);
    assert!(st.db.hide_post_waiting_in(id, &tom.key, 42, &ada.key, 1, d.folders()).unwrap().is_some(), "post 1 out of view, its copy waiting");
    let mo = person(4);
    st.db.set_role(&mo.key, "admin").unwrap();
    let mut rx = st.broadcast_tx.subscribe();
    block(handle_decide_in(&st, &mo.key, &json!({ "type": "report_decide", "id": id, "decision": "dismiss", "note": "" }), d.folders()));
    let said = told(&drain(&mut rx), &mo.key);
    assert!(said.contains("stay held") && said.contains("waiting, unsealed") && !said.contains("sealed to the owner's key card"), "the Dismiss says the copy waits, unsealed: {said}");
}

/// THE ROUND-10 CRITIC'S SECOND LOOK: A START NEVER TAKES THE OWNER'S DESTROY NOW FOR A STOP. Three
/// posts: a run holds posts 1 and 2 and stops at post 3, saying so; the author deletes post 3; the
/// owner destroys post 1's held copy; the relay starts again. No run was cut short, so the report
/// stays open with its words as they were: no decision recorded under anyone, no "completed when the
/// server started again".
/// Seen red 2026-11-28 against the round-10 start, which inferred a stop from the held set no longer
/// matching the words: "a destroyed copy is no stop" failed (left 1, right 0), hide_and_keep
/// recorded under Ada with UNFINISHED_HIDE_NOTE.
#[test]
fn a_start_never_takes_the_owners_destroy_now_for_a_stop() {
    let d = dirs("r10_destroyed");
    let (st, id, _rae, tom, ada) = reported_post("r10_destroyed", &d);
    make_owner(&st, &person(9), true);
    more_posts(&st, id, &tom, &[43, 44]);
    card_gone_at(&st, &d, 3);
    let words = hide(&st, &d, id, &ada).expect_err("the run stops at post 3");
    assert!(words.ends_with("Held now: post(s) 1, 2 of the report's 3."), "{words}");
    st.db.with_conn(|c| c.execute("DELETE FROM messages WHERE timestamp = 44", [])).unwrap();
    let first = st.db.held_items().unwrap().into_iter().find(|h| h.stamp == 42).expect("post 1's held copy");
    assert!(st.db.held_destroy_in(first.id, d.folders()).unwrap(), "the owner destroys post 1's copy");
    assert_eq!(block(crate::relay::handlers::held::complete_unfinished_hides(&st)), 0, "a destroyed copy is no stop");
    let r = st.db.report_by_id(id).unwrap().unwrap();
    assert_eq!((r.state.as_str(), r.decision.as_deref(), r.decided_by.as_deref()), ("open", None, None), "nothing is decided");
    assert_eq!(r.decision_note, words, "and the words are as the run left them");
}

/// THE ROUND-10 CRITIC'S SECOND LOOK: A RUN FINISHED AT START IS CREDITED TO ITS OWN MODERATOR. Ada's
/// run holds post 1 and stops at post 2; Mo's run hides post 2 and the server is killed before the
/// decision lands. The start records the decision under Mo, whose run it was, saying his signed
/// record was lost (it never landed), and drops the mark.
/// Seen red 2026-11-28 against the round-10 start: "the run's own moderator is credited" failed
/// (left Some(Ada's key), right Some(Mo's key)): the first held row's moderator was credited.
#[test]
fn a_run_finished_at_start_is_credited_to_its_own_moderator() {
    let d = dirs("r10_credit");
    let (st, id, _rae, tom, ada) = reported_post("r10_credit", &d);
    let own = person(9);
    make_owner(&st, &own, true);
    more_posts(&st, id, &tom, &[43]);
    card_gone_at(&st, &d, 2);
    let first = hide(&st, &d, id, &ada).expect_err("Ada's run stops at post 2");
    card_back(&st, &own);
    let mo = person(4);
    st.db.set_role(&mo.key, "admin").unwrap();
    st.db.hide_run_begin(id, &mo.key, 5).unwrap();
    assert!(st.db.hide_post_in(id, &tom.key, 43, &mo.key, 5, d.folders()).unwrap().is_some(), "Mo's run hides post 2, then the stop");
    assert_eq!(block(crate::relay::handlers::held::complete_unfinished_hides(&st)), 1, "nothing left in view: completed");
    let r = st.db.report_by_id(id).unwrap().unwrap();
    assert_eq!(r.decided_by.as_deref(), Some(mo.key.as_str()), "the run's own moderator is credited");
    assert_eq!(r.decision_note, format!("{first}\n{}", crate::relay::handlers::held::UNFINISHED_HIDE_NOTE_NO_RECORD), "with words saying his record was lost");
    assert!(st.db.hide_runs().unwrap().is_empty(), "and the mark is gone");
}

// ── The round-10 critic's last look (2026-11-28): its low residuals ──
// Each seen red by mutation, the fix put back to how it was (scratchpad ownfix13-red-rust.log).

/// (a) THE MARK SAYS THE SIGNED RECORD LANDED EXACTLY WHEN IT DID. The record and the mark's note
/// are one transaction: with the mark's update made to fail, the record does not land either, so a
/// start never says a record was lost that held_actions holds.
/// Seen red with the two writes apart (the second's error dropped): "the mark says the record landed
/// exactly when it did" (left false, right true).
#[test]
fn the_mark_says_the_signed_record_landed_exactly_when_it_did() {
    let d = dirs("r11_atomic");
    let (st, id, _rae, _tom, ada) = reported_post("r11_atomic", &d);
    make_owner(&st, &person(9), true);
    st.db.with_conn(|c| c.execute_batch("CREATE TRIGGER r11_no_mark_update BEFORE UPDATE ON hide_runs BEGIN SELECT RAISE(ABORT, 'test: the mark cannot be updated'); END;")).unwrap();
    hide(&st, &d, id, &ada).expect("the hide is carried out");
    let run = st.db.hide_runs().unwrap().pop().expect("the mark stays until the decision is recorded");
    assert_eq!(run.recorded, signed_records(&st) == 1, "the mark says the record landed exactly when it did");
}

/// (b) A RUN THAT HID ONLY WAITING POSTS IS FINISHED AT START. A run (its mark written) hides post 1
/// while an owner change is in progress, so its copy waits, and the server stops; the start cannot
/// seal it. The start still sees the post the run hid (by the run's time on the waiting note), so
/// the report gets words saying post 2 is still in view and what is held, and the mark goes.
/// Seen red with only held items looked at: the run was taken for one that hid nothing, its mark
/// dropped and the report left with no words ("the start finishes the run in words").
#[test]
fn a_run_that_hid_only_waiting_posts_is_finished_at_start() {
    let d = dirs("r11_waiting_run");
    let (st, id, _rae, tom, ada) = reported_post("r11_waiting_run", &d);
    make_owner(&st, &person(9), true);
    more_posts(&st, id, &tom, &[43]);
    st.db.hide_run_begin(id, &ada.key, 7).unwrap();
    assert!(st.db.hide_post_waiting_in(id, &tom.key, 42, &ada.key, 7, d.folders()).unwrap().is_some(), "post 1 out of view, its copy waiting");
    assert_eq!(block(crate::relay::handlers::held::complete_unfinished_hides_in(&st, d.folders())), 0);
    let r = st.db.report_by_id(id).unwrap().unwrap();
    assert!(
        r.decision_note.contains("Post(s) 2 in the report's order are still in view") && r.decision_note.ends_with("Held now: post(s) 1 of the report's 2."),
        "the start finishes the run in words: {:?}",
        r.decision_note
    );
    assert!(st.db.hide_runs().unwrap().is_empty(), "and the mark is gone");
}

/// (c) A HIDE TASK THAT STOPS WITH AN ERROR IS FINISHED IN WORDS AT ONCE, while the server runs on.
/// The task panics right after hiding post 1 of 2; the decision path finishes that run now: words
/// saying it stopped with an error, post 2 still in view, its record lost, and no mark left for a
/// later start to finish after newer words.
/// Seen red without the finish on a panicked task: the mark stayed and the report had no words
/// ("the run is finished in words at once").
#[test]
fn a_hide_task_that_stops_with_an_error_is_finished_in_words_at_once() {
    let d = dirs("r11_panic");
    let (st, id, _rae, tom, ada) = reported_post("r11_panic", &d);
    make_owner(&st, &person(9), true);
    more_posts(&st, id, &tom, &[43]);
    let held = held_dir_beside(d.folders());
    crate::relay::handlers::held::PANIC_AFTER_A_HIDE.lock().unwrap().push(held.clone());
    decide(&st, &d, &ada, id, "hide_and_keep");
    crate::relay::handlers::held::PANIC_AFTER_A_HIDE.lock().unwrap().retain(|p| *p != held);
    let r = st.db.report_by_id(id).unwrap().unwrap();
    assert_eq!(r.state, "open");
    assert!(
        r.decision_note.contains("stopped with an error") && r.decision_note.contains("Post(s) 2 in the report's order are still in view") && r.decision_note.contains("was lost with it"),
        "the run is finished in words at once: {:?}",
        r.decision_note
    );
    assert!(st.db.hide_runs().unwrap().is_empty(), "no mark is left for a later start");
}

/// (d) THE WORDS THAT FINISH A RUN ARE WRITTEN ONCE. A run's part-way words and the end of its mark
/// are one transaction: with the mark's removal made to fail, the words do not land either, and the
/// start then writes the run's account once. Never the run's words and then the start's too.
/// Seen red with the words and the mark's end apart: the report held two accounts of the run (left
/// 2, right 1).
#[test]
fn the_words_that_finish_a_run_are_written_once() {
    let d = dirs("r11_once");
    let (st, id, _rae, tom, ada) = reported_post("r11_once", &d);
    make_owner(&st, &person(9), true);
    more_posts(&st, id, &tom, &[43]);
    st.db.with_conn(|c| c.execute_batch("CREATE TRIGGER r11_no_mark_delete BEFORE DELETE ON hide_runs BEGIN SELECT RAISE(ABORT, 'test: the mark cannot be removed'); END;")).unwrap();
    card_gone_at(&st, &d, 2);
    hide(&st, &d, id, &ada).expect_err("the run stops at post 2");
    st.db.with_conn(|c| c.execute_batch("DROP TRIGGER r11_no_mark_delete;")).unwrap();
    block(crate::relay::handlers::held::complete_unfinished_hides(&st));
    let note = st.db.report_by_id(id).unwrap().unwrap().decision_note;
    assert_eq!(note.matches(PARTIAL_HIDE_PREFIX).count(), 1, "one account of the run: {note:?}");
    assert!(st.db.hide_runs().unwrap().is_empty(), "and the mark is gone");
}
