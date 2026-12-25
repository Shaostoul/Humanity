// The website's member list (2026-12-24, docs/design/flood-defense.md section 19): what the page asks
// the server about who is here, and what it takes from the answers. The rules are web/chat/chat-members.js
// `create`; the desktop's twin is src/engine/member_rows.rs, whose tests (member_rows_tests.rs) these follow, and the
// server's half is src/relay/handlers/member_list.rs.
//
// Run: node --test scripts/tests/member-list-web.test.js   (in `just rig-tests`)
//
// The page's own half (the socket, a private message's sender named, the right panel) is the second part,
// over the page's real scripts. HOS_WEB_DIR points the tests at another copy of web/.

const test = require("node:test");
const assert = require("node:assert/strict");
const path = require("node:path");
const vm = require("node:vm");
const { loadChat, settle, WEB } = require("./chat-send-harness.js");

const M = require(path.join(WEB, "chat", "chat-members.js"));
const ADD_LINK = require(path.join(WEB, "shared", "add-link.js"));
const BLAKE3 = require(path.join(WEB, "shared", "blake3.js"));
const NAMES = require(path.join(WEB, "shared", "names.js"));

const id = (key) => ADD_LINK.idOfKey(key, BLAKE3.hash);
/** The time `n` looks after the start. */
const later = (n) => 1_000_000 + n * M.LOOK_EVERY;

/** The page of `me`, signed in on a server of 300 members. */
function page(me = "k_me") {
  const people = {};
  const list = M.create({ people: () => people, me: () => me, idOf: id, folded: NAMES.folded });
  list.signedIn({ type: "peer_list", peers: [{ public_key: me, display_name: "Me", role: "" }], total: 300, online: 12 });
  const users = () => Object.values(people).map((p) => `${p.display_name} ${p.public_key} ${p.online ? p.status || "online" : "offline"}`).sort();
  /** What the page says at `now` with `here` in front of the person. */
  const says = (now, here = []) => list.frames(now, () => here);
  return { list, people, users, says };
}
/** A row as the server sends it. */
const row = (key, name, online, more = {}) => ({ id: id(key), name, ...(online ? { online: true } : {}), ...more });
const names = (rows) => rows.map((r) => r.name);

test("an id is what the server makes of a key, and of a bot's name", () => {
  // The same two are held by src/relay/handlers/member_list_tests.rs and did.rs.
  assert.equal(id("ab".repeat(1952)), ADD_LINK.codeOfKey("ab".repeat(1952), BLAKE3.hash), "a key's id is the code of its add link");
  assert.equal(id("AB".repeat(1952)), id("ab".repeat(1952)), "in any capitals");
  assert.notEqual(id("bot_deploy"), id("bot_other"));
  assert.match(id("bot_deploy"), /^[1-9A-HJ-NP-Za-km-z]{16,24}$/);
});

test("only the people in front of me are named, each of them once", () => {
  const { list, says } = page();
  assert.deepEqual(says(later(0), ["k_bob", "k_ann"]), [{ type: "members_watch", ids: [id("k_bob"), id("k_ann")] }]);
  assert.deepEqual(says(later(1), ["k_bob", "k_ann"]), [], "nobody new, nothing said");
  assert.deepEqual(says(later(1) + 1, ["k_dee"]), [], "and not looked over again at once");
  assert.deepEqual(says(later(2), ["k_dee", "k_bob", "k_ann"]), [{ type: "members_watch", ids: [id("k_dee")], more: true }], "somebody new, beside the others");
  list.onResync(later(2));
  assert.deepEqual(says(later(3), ["k_dee"]), [], "not at once: everybody missed it, and the answers would do it again");
  assert.deepEqual(says(later(62), ["k_dee"]), [{ type: "members_watch", ids: [id("k_dee")] }]);
  assert.deepEqual(says(later(63), ["k_dee"]), []);
});

test("past the most, the nearest are watched and the rest let go; I and the owner stay", () => {
  const { list, people, users, says } = page();
  people.k_owner = { public_key: "k_owner", display_name: "Owner", role: "owner", online: false };
  const some = (from, n) => Array.from({ length: n }, (_, i) => `k_${from + i}`);
  assert.equal(says(later(0), some(0, 150))[0].more, undefined);
  assert.equal(says(later(1), some(150, 150))[0].more, true);
  list.onMembers({ rows: [row("k_3", "Three", true), row("k_299", "Last", true)], total: 300, online: 12 });
  assert.equal(users().length, 4);
  const said = says(later(2), some(299, 150));
  assert.deepEqual([said[0].more, said[0].ids.length], [undefined, 150], "these alone");
  assert.deepEqual(users(), ["Last k_299 online", "Me k_me online", "Owner k_owner offline"], "Three wrote long ago");
  assert.ok(M.WATCH_MOST < 400, "the server takes 400 with me");
});

test("a row touches only whom it names, and only people whose key this page has are taken in", () => {
  const { list, people, users, says } = page();
  says(later(0), ["k_bea", "k_ann_phone"]);
  const known = list.onMembers({ rows: [row("k_bea", "Bea", false), row("k_ann_phone", "Ann", true), row("k_zed", "Zed", true)], gone: [], total: 300, online: 13 });
  assert.deepEqual(names(known), ["Bea", "Ann"], "Zed's key is not known here");
  assert.deepEqual(users(), ["Ann k_ann_phone online", "Bea k_bea offline", "Me k_me online"]);
  assert.deepEqual(list.howMany(), { total: 300, online: 13 });
  list.onMembers({ rows: [row("k_bea", "Beatrix", true, { status: "busy", live: 5, role: "mod" })], total: 300, online: 14 });
  assert.deepEqual(users(), ["Ann k_ann_phone online", "Beatrix k_bea busy", "Me k_me online"], "a new name is one person still");
  assert.deepEqual([people.k_bea.live, people.k_bea.role], [5, "mod"]);
  assert.ok(!list.stranger("k_bea"));
  list.onMembers({ rows: [], gone: [id("k_bea")], total: 299, online: 13 });
  assert.deepEqual(users(), ["Ann k_ann_phone online", "Me k_me online"], "no longer a member");
  assert.ok(list.stranger("k_bea"), "and nobody waits for their name again");
});

test("the list is asked for only while it is shown, a page at a time", () => {
  const { list } = page();
  const says = (now) => list.frames(now, () => []).filter((f) => f.type === "members_list");
  const paged = (search, from, people, more) => list.onPage({ search, from, more, total: 300, online: 12, rows: people.map(([name, online]) => row(`k_${name.toLowerCase()}`, name, online)) });
  assert.deepEqual(says(later(0)), [], "nobody looks: nothing is asked");
  list.shows("", later(0));
  assert.deepEqual(says(later(0)), [{ type: "members_list", open: true, search: "", from: 0 }]);
  assert.deepEqual(names(list.listed("")), ["Me"], "until the answer is here: the people this page knows");
  assert.ok(list.waiting(""));
  assert.deepEqual(says(later(1)), [], "asked once");
  paged("", 0, [["Ann", true], ["Me", true], ["Bob", false], ["Dee", false]], true);
  assert.deepEqual(names(list.listed("")), ["Ann", "Me", "Bob", "Dee"]);
  assert.deepEqual(list.listed("").map((r) => r.public_key), ["", "k_me", "", ""], "whose key this page has, it has here too, and nobody else's");

  // What changes: Bob comes, Cy is new and belongs before Dee, Zoe belongs after the end of what is here.
  list.onMembers({ rows: [row("k_bob", "Bob", true), row("k_cy", "Cy", false), row("k_zoe", "Zoe", false)], total: 302, online: 13 });
  assert.deepEqual(names(list.listed("")), ["Ann", "Bob", "Me", "Cy", "Dee"]);
  assert.deepEqual(says(later(2)), [], "the end is not on the screen");
  list.endShown();
  assert.deepEqual(says(later(3)), [{ type: "members_list", open: true, search: "", from: 5 }], "the next page, from what is here");
  paged("", 5, [["Dee", false], ["Zoe", false]], false);
  assert.deepEqual(names(list.listed("")), ["Ann", "Bob", "Me", "Cy", "Dee", "Zoe"], "nobody twice");

  // A search: at once from what is here, and the server's own once the typing rests.
  list.shows("zo", later(4));
  assert.deepEqual(names(list.listed("zo")), ["Zoe"]);
  assert.deepEqual(says(later(4)), [], "still typing");
  assert.ok(list.waiting("zo"));
  assert.deepEqual(says(later(4) + M.TYPING_RESTS), [{ type: "members_list", open: true, search: "zo", from: 0 }]);
  paged("", 0, [["Late", true]], false);
  assert.deepEqual(names(list.listed("zo")), ["Zoe"], "an answer to the search before is not this one's");
  paged("zo", 0, [["Lorenzo", true], ["Zoe", false]], false);
  assert.deepEqual(names(list.listed("zo")), ["Lorenzo", "Zoe"]);
  list.onMembers({ rows: [row("k_ann", "Ann", false), row("k_zoe", "Zoe", true)], total: 302, online: 13 });
  assert.deepEqual(names(list.listed("zo")), ["Lorenzo", "Zoe"], "only whom the search finds");

  assert.deepEqual(says(later(4) + M.CLOSED_AFTER * 2), [{ type: "members_list", open: false }], "nobody has looked for a while");
  assert.deepEqual(says(later(4) + M.CLOSED_AFTER * 3), []);
  assert.equal(M.askedAs(`  ${"ab".repeat(1952)} `), "ab".repeat(8), "of a whole key its start is asked for");
});

test("a whole key is taken only when it is the one asked for", () => {
  const { list, users } = page();
  list.onMembers({ rows: [row("k_ann", "Ann", true)], total: 300, online: 12 });
  assert.deepEqual(list.keyOf(id("k_ann"), later(0)), { key: "", frame: { type: "member_key", id: id("k_ann") } });
  assert.deepEqual(list.keyOf(id("k_ann"), later(1)), { key: "", frame: null }, "asked once");
  assert.equal(list.onKey({ id: id("k_ann"), public_key: "k_eve" }), "", "another person's key is not taken");
  assert.equal(list.onKey({ id: id("k_eve"), public_key: "k_eve" }), "", "nor one nobody asked for");
  assert.deepEqual(users(), ["Me k_me online"]);
  list.keyOf(id("k_ann"), later(2));
  assert.equal(list.onKey({ id: id("k_ann"), public_key: "k_ann" }), "k_ann");
  assert.deepEqual(users(), ["Ann k_ann online", "Me k_me online"]);
  assert.equal(list.keyOf(id("k_ann"), later(3)).key, "k_ann");
  list.onMembers({ rows: [row("k_new", "New", true, { role: "owner" })], total: 300, online: 12 });
  assert.deepEqual(list.ownersUnknown(), [id("k_new")], "a new owner's key is asked for: this page takes an owner's word from it alone");
});

test("a name is looked for among all the members, and one not to be asked about is not", () => {
  const { list } = page();
  const asked = (now) => list.frames(now, () => []).filter((f) => f.type === "members_named");
  assert.equal(list.called("ME", true).public_key, "k_me", "in any capitals");
  for (let i = 0; i < 3; i++) {
    assert.equal(list.called("ann", true), null);
    assert.equal(list.called("nobody", true), null);
    assert.equal(list.called("a-secret"), null);
  }
  assert.deepEqual(asked(later(0)), [{ type: "members_named", names: ["ann", "nobody"], start: "" }]);
  assert.deepEqual(asked(later(1)), [], "asked once");
  assert.deepEqual(list.onNamed({ start: "", rows: [row("k_ann", "Ann", false), row("bot_air", "Air Watch", true)] }), { names: ["ann", "nobody"], any: true });
  assert.deepEqual([list.called("ann").id, list.called("ann").public_key], [id("k_ann"), ""]);
  assert.equal(list.called("air-watch").name, "Air Watch", "a bot's spaces are dashes in a mention");
});

// ── In the page ───────────────────────────────────────────────────────────

const ME = "a1".repeat(32);
const ANN = "b2".repeat(32);

/** The chat page signed in as ME, over its real scripts; `sent` is what it says, `say` a frame of the server's. */
async function signedIn() {
  const chat = await loadChat();
  chat.set(`myKey = '${ME}'; peerData = {};`);
  const say = async (frame) => { await chat.ctx.handleMessage(frame); await settle(); };
  await say({ type: "peer_list", peers: [{ public_key: ME, display_name: "Me", role: "" }], total: 300, online: 12, server_version: "1" });
  chat.sent.length = 0;
  const members = chat.set("hosMembers");
  return { ...chat, say, members };
}

// That a private row asks about nothing is held by chat-rows-web.test.js, over the page's own drawing.
test("the words of any message are drawn without asking who goes by a name in them", async () => {
  const { ctx, sent, members } = await signedIn();
  const asked = () => { members.pump(); return sent.splice(0).filter((f) => f.type === "members_named").flatMap((f) => f.names); };
  ctx.formatBody("tell @the-secret", ANN);
  assert.deepEqual(asked(), [], "a private message is drawn by the same words");
  members.askNames("hello @bob and @ann");
  assert.deepEqual(asked(), ["bob", "ann"], "only a caller that says so asks");
});

test("a private message waits for its sender's name, once, and not for a stranger's again", async () => {
  const { sent, say, members } = await signedIn();
  let named = false;
  members.named(ANN).then(() => { named = true; });
  await settle();
  assert.deepEqual(sent.splice(0), [{ type: "members_watch", ids: [id(ANN)] }], "the server is asked who it is");
  assert.ok(!named, "it waits");
  await say({ type: "members", rows: [], gone: [id(ANN)], total: 300, online: 12 });
  assert.ok(named, "the server knows nobody by that key: on with it");
  named = false;
  members.named(ANN).then(() => { named = true; });
  await settle();
  assert.ok(named, "the next message of theirs does not wait");
});

test("somebody opened from the list has their key asked for, and only the right key is given on", async () => {
  const { sent, say, members } = await signedIn();
  await say({ type: "members", rows: [row(ANN, "Ann", true)], gone: [], total: 300, online: 12 });
  sent.length = 0;
  let key = null;
  members.keyOf(id(ANN)).then((k) => { key = k; });
  await settle();
  assert.deepEqual(sent.splice(0).filter((f) => f.type === "member_key"), [{ type: "member_key", id: id(ANN) }]);
  await say({ type: "member_key", id: id(ANN), public_key: ANN });
  assert.equal(key, ANN);
  assert.equal(await members.keyOf(id(ANN)), ANN, "and from then on at once");
  let byName = null;
  members.keyOfName("ANN").then((k) => { byName = k; });
  await settle();
  assert.equal(byName, ANN, "by name as well");
});

// A line is drawn before the server has said who wrote it; their role's letter comes when it does (chat-messages.js
// writersLearned), one letter, the same as a line drawn afterwards has.
test("a line drawn before its writer was known gets their role's letter", () => {
  const { ctx } = loadChat();
  const beside = [];
  const line = {
    dataset: { from: "bea", role: "" },
    querySelector: (what) => (what === ".meta .author" ? { after: (el) => beside.push(el) } : null),
    querySelectorAll: () => beside.map((el) => ({ remove: () => beside.splice(beside.indexOf(el), 1) })),
  };
  // Only the question about lines is answered with it: the page still asks others as it loads.
  const page = ctx.document;
  const lines = (what) => (what.includes(".message[data-role]") ? [line] : page.querySelectorAll(what));
  ctx.document = new Proxy({}, { get: (_, asked) => (asked === "querySelectorAll" ? lines : page[asked]) });
  const learned = (key, role) => { vm.runInContext("writersLearned", ctx)([{ public_key: key, role }]); return beside.map((el) => el.textContent).join(""); };
  assert.equal(learned("cy", "mod"), "", "somebody else's role is not theirs");
  assert.equal(learned("bea", "mod"), "M");
  const [m] = beside;
  assert.equal(vm.runInContext("roleBadge", ctx)("mod"), `<span class="${m.className}" title="${m.title}">${m.textContent}</span>`, "the letter every other line has");
  assert.equal(learned("bea", "admin"), "A", "one letter, the new one");
  assert.equal(learned("bea", ""), "", "and none for whoever has no role any more");
});

test("the owner and a role the server made itself have a badge that says what it is (BUG-766)", async () => {
  const { ctx, sent, say, set } = await signedIn();
  set("identityConfirmed = false");
  await say({ type: "peer_list", peers: [], total: 0, online: 0, server_version: "1" });
  assert.ok(sent.some((f) => f.type === "server_settings_request"), "the roles are asked for at the sign-in");
  const badge = (role) => { const el = vm.runInContext("roleBadgeElement", ctx)(role); return el && { letter: el.textContent, words: el.title, style: el.style.background || "" }; };
  const word = (key, vars) => vm.runInContext("i18n", ctx).t(key, vars);
  assert.deepEqual(badge("owner"), { letter: "O", words: word("chat.role_badge.owner"), style: "" });
  assert.equal(badge("moderator").letter, "M");
  assert.equal(badge("shipwright"), null, "nothing to say of a role before the server's list has come");
  // The server's list of roles, as the relay sends it; one colour that is none.
  await say({ type: "role_list", roles: [
    { id: "admin", label: "Admin", color: "#E57373" }, { id: "donor", label: "Supporter", color: "red;x:y" }, { id: "shipwright", label: "Shipwright", color: "#112233" },
  ] });
  assert.deepEqual(badge("shipwright"), { letter: "S", words: word("chat.role_badge.own", { role: "Shipwright" }), style: "#112233" });
  assert.deepEqual(badge("admin"), { letter: "A", words: word("chat.role_badge.admin"), style: "#E57373" }, "in the server's colour");
  assert.deepEqual(badge("donor"), { letter: "S", words: word("chat.role_badge.own", { role: "Supporter" }), style: "" }, "renamed, and its colour is none");
  for (const none of ["", "member", "unverified", "muted", "gone"]) assert.equal(badge(none), null, none);
  assert.match(vm.runInContext("roleBadge", ctx)("shipwright"), /style="background:#112233;color:#fff"/);
  assert.match(vm.runInContext("roleBadge", ctx)("admin"), /style="background:#E57373;color:#000"/);
});
