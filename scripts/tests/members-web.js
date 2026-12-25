// The people of a stand-in server, told to a chat page as the server tells them (2026-12-24;
// docs/design/flood-defense.md section 19, web/chat/chat-members.js). Until then the tests gave the page
// `full_user_list`, everyone at every sign-in, which no server sends any more.
//
//   for (const rel of MEMBER_SCRIPTS) run(rel);          // before chat/app.js, as web/chat/index.html loads them
//   await handle(membersTold(ctx, [{ public_key, name, role, online }]));

const vm = require("node:vm");

/** What the member list needs beside /shared/names.js, in the order the page loads it (person-color.js: each
 *  person's own colour, by their id, 2026-12-25). */
const MEMBER_SCRIPTS = ["shared/blake3.js", "shared/add-link.js", "shared/theme-values.js", "shared/person-color.js", "chat/chat-members.js"];

/**
 * The `members` frame about `users` ({public_key, name, role, online, live, key_card_at, kyber_public}), as though the
 * page `ctx` had named every one of them to the server (`members_watch`), so that it has their keys. A row on the wire
 * has an id and no key. `kyber_public` is not on it either: it is a stand-in key, pinned as a checked key card would
 * be where the page has key-pins-shim.js.
 */
function membersTold(ctx, users) {
  const learn = vm.runInContext("hosMembers.learn", ctx);
  if (ctx.__pinStandInKeys) ctx.__pinStandInKeys(users.map((u) => [u.public_key, u.kyber_public]));
  const rows = users.map((u) => ({
    id: learn(u.public_key), name: u.name, role: u.role || undefined, online: u.online === true || undefined, live: u.live, card: u.key_card_at,
  }));
  return { type: "members", rows, gone: [], total: users.length, online: users.filter((u) => u.online).length };
}

module.exports = { MEMBER_SCRIPTS, membersTold };
