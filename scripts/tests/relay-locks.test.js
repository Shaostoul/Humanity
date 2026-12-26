// The check that the relay's locks are taken in one order (scripts/relay-locks.js).
"use strict";

const test = require("node:test");
const assert = require("node:assert/strict");
const { edges, circles, held, blanked, locksIn, relayFiles } = require("../relay-locks.js");

const LOCKS = ["peers", "user_statuses", "game_world", "lockdown", "told"];
const found = (text) => Object.keys(edges({ "a.rs": text }, LOCKS)).sort();

test("two functions that take two locks in opposite order are found", () => {
  const list = `
pub async fn first(state: &RelayState) -> Vec<Row> {
    let statuses = state.user_statuses.read().await;
    let peers = state.peers.read().await;
    keys.map(|key| peers.get(&key)).collect()
}`;
  const one = `
async fn second(state: &RelayState, lower: &str) -> Option<Row> {
    let now = Now {
        online: state.peers.read().await.values().any(|p| p.name == lower),
        hidden: state.db.presence_hidden(&first),
        status: state.user_statuses.read().await.get(lower).cloned(),
    };
    Some(now)
}`;
  const both = edges({ "a.rs": list, "b.rs": one }, LOCKS);
  assert.deepEqual(circles(both).sort(), ["peers -> user_statuses", "user_statuses -> peers"]);
  assert.deepEqual(both["peers -> user_statuses"], ["b.rs:4 second"], "and it says where");
  assert.deepEqual(circles(edges({ "b.rs": one }, LOCKS)), [], "one order alone is no circle");
});

test("one lock let go before the next is asked for is none held", () => {
  for (const body of [
    "let on = state.peers.read().await.len(); let s = state.user_statuses.read().await;",
    "{ let p = state.peers.read().await; p.len(); } state.user_statuses.write().await.clear();",
    "let p = state.peers.read().await; drop(p); state.user_statuses.write().await.clear();",
    "let locked = *state.lockdown.read().await; if locked { state.peers.write().await.clear(); }",
    "if state.peers.read().await.is_empty() { state.user_statuses.write().await.clear(); }",
    "if let Some(p) = state.peers.read().await.get(k) { p.wave(); }\n state.user_statuses.write().await.clear();",
    "let p = state.peers.read().await; tokio::spawn(async move { state.user_statuses.write().await.clear(); });",
    // state.user_statuses.write().await in a comment, or in words
    'let p = state.peers.read().await; say("state.user_statuses.write().await"); // state.user_statuses.write().await',
  ]) assert.deepEqual(found(`async fn f(state: &S) {\n    ${body}\n}`), [], body);
});

test("a lock is held as long as the language holds it", () => {
  for (const body of [
    "let p = state.peers.read().await; state.user_statuses.write().await.clear();",
    "let p = &mut *state.peers.write().await; state.user_statuses.write().await.clear();",
    "if let Some(p) = state.peers.read().await.get(k) { state.user_statuses.write().await.clear(); }",
    "match state.peers.read().await.get(k) { Some(p) => state.user_statuses.write().await.clear(), None => {} }",
    "for p in state.peers.read().await.values() { state.user_statuses.write().await.remove(p); }",
    "tell(state.peers.read().await.len(), state.user_statuses.read().await.len());",
    // Let go in one branch alone.
    "let p = state.peers.read().await; if p.is_empty() { drop(p); return; } state.user_statuses.write().await.clear();",
  ]) assert.deepEqual(found(`async fn f(state: &S) {\n    ${body}\n}`), ["peers -> user_statuses"], body);
});

test("what a function called meanwhile waits for counts, in the file that is meant", () => {
  const files = {
    "a.rs": "async fn f(state: &S) { let p = state.peers.read().await; b::tell(state).await; let n = tidy(state); }",
    "b.rs": "pub async fn tell(state: &S) { deeper(state).await }\nasync fn deeper(state: &S) { state.user_statuses.write().await.clear(); }",
    "c.rs": "pub async fn tell(state: &S) { state.game_world.write().await.step(); }\npub async fn tidy(state: &S) { state.lockdown.read().await; }",
  };
  assert.deepEqual(edges(files, LOCKS), { "peers -> user_statuses": ["a.rs:1 f, through tell"] });
});

test("the same lock asked for again by whoever holds it is a circle too", () => {
  assert.deepEqual(circles(edges({ "a.rs": "async fn f(state: &S) { let p = state.peers.read().await; state.peers.write().await.clear(); }" }, LOCKS)), ["peers -> peers"]);
});

test("it reads the relay: its locks, and pairs that are really held together", () => {
  const files = relayFiles();
  const locks = locksIn(files["relay.rs"]);
  for (const l of ["peers", "user_statuses", "voice_rooms", "live_conns", "kicked_keys", "game_world", "attacks"]) assert.ok(locks.includes(l), l);
  assert.ok(!locks.includes("lending"), "a std lock, never held over an await");
  const now = edges(files, locks);
  // The join takes its seat under the world's lock: if this is no longer found, the check has stopped seeing.
  assert.ok(now["game_world -> live_conns"]?.some((w) => /handle_game_join/.test(w)), JSON.stringify(now["game_world -> live_conns"]));
  assert.deepEqual(circles(now), []);
});

test("blanked text keeps its length and lines", () => {
  const s = 'let a = "x{y"; // {\nlet b = \'{\'; /* } */ r#"{"#;';
  assert.equal(blanked(s).length, s.length);
  assert.ok(!/[{}]/.test(blanked(s)));
  assert.deepEqual(held("{ let p = x.peers.read().await; a(); }", 10, 30), [[30, 37]]);
});
