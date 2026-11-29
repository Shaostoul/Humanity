// Which profile fields were changed in this browser (web/shared/profile-changes.js, BUG-195), for
// the link sets of 2026-11-29 (docs/design/stream-live-status.md): the links are tracked LINK BY
// LINK and SETTING BY SETTING ("link:<address>" added or removed, "link-friends:<address>" and
// "link-stream:<address>" a setting changed, "links:live" for I'm live), the way each privacy word
// is, so a change waiting here never puts this browser's whole list, or a whole link, over another
// device's (the critics' reviews of 2026-11-29).
//
// Run: node --test scripts/tests/profile-changes-web.test.js
//
// HOS_WEB_DIR points the checks at another copy of web/ (used to see each one red).
//
// RED EVIDENCE (2026-11-29): against the file before the link sets (HOS_WEB_DIR), "two different
// lists of links are different" failed (sameSocials compared each key's value with String(), and
// every list of objects is "[object Object]"). Against the first link-set version, which tracked
// the two sets as two whole fields, every test here failed; "the critic's case" on its first check,
// the change recorded as the whole "socials" where only "links:live" changed (the whole list that
// then went over the desktop's, Facebook public again). Against the version that tracked a link's
// place as one setting ("link:<address>" for a move or a stream mark alike), "the second critic's
// case" failed on its first check (["link:https://www.twitch.tv/ann"] where only
// "link-stream:..." changed), and "each link is a change of its own" on "Facebook moved to friends
// only".

const test = require('node:test');
const assert = require('node:assert');
const path = require('node:path');

const WEB = process.env.HOS_WEB_DIR || path.join(__dirname, '..', '..', 'web');
const P = require(path.join(WEB, 'shared', 'profile-changes.js'));

const TW = 'https://www.twitch.tv/ann';
const FB = 'https://www.facebook.com/ann';
const twitch = { links: [{ url: TW, stream: true }], live: 1764400000000 };
const github = { links: [{ url: 'https://github.com/ann' }] };

test('two different lists of links are different, and the same set in another key order is the same', () => {
  assert.deepEqual(P.changedFields({ socials: { links: twitch.links } }, { socials: github }), ['link:' + TW, 'link:https://github.com/ann'], 'two different lists of links are different');
  assert.ok(!P.sameSocials(twitch, github), 'and sameSocials says so');
  assert.ok(!P.sameSocials(twitch, { links: twitch.links }), 'a live time taken away is a change');
  assert.ok(P.sameSocials(twitch, { live: 1764400000000, links: [{ stream: true, url: TW }] }), 'the same set, keys in another order');
  assert.ok(P.sameSocials({}, undefined) && P.sameSocials({}, null), 'no set is the empty set');
});

test('each link is a change of its own: added, removed, moved to friends only, marked a stream; and I\'m live', () => {
  const before = { socials: { links: [{ url: TW, stream: true }, { url: FB }] }, socials_for_friends: {} };
  assert.deepEqual(P.changedFields(before, { socials: { links: [{ url: TW, stream: true }] }, socials_for_friends: { links: [{ url: FB }] } }), ['link-friends:' + FB], 'Facebook moved to friends only');
  assert.deepEqual(P.changedFields(before, { socials: { links: [{ url: TW, stream: true }, { url: FB }], live: 1764400000000 }, socials_for_friends: {} }), ['links:live'], 'I\'m live turned on');
  assert.deepEqual(P.changedFields(before, { socials: { links: [{ url: TW }, { url: FB }] }, socials_for_friends: {} }), ['link-stream:' + TW], 'no longer a stream');
  assert.deepEqual(P.changedFields(before, { socials: { links: [{ url: FB }] }, socials_for_friends: { links: [{ url: TW }] } }), ['link-friends:' + TW, 'link-stream:' + TW], 'moved and unmarked: two changes');
  assert.deepEqual(P.changedFields(before, before), [], 'nothing');
});

test('the critic\'s case: I\'m live turned on here while the desktop moved Facebook to friends only', () => {
  // This browser, offline: I'm live on, Facebook still public in its copy.
  const before = { bio: 'hi', socials: { links: [{ url: TW, stream: true }, { url: FB }] }, socials_for_friends: {} };
  const local = { bio: 'hi', socials: { links: [{ url: TW, stream: true }, { url: FB }], live: 1764400000000 }, socials_for_friends: {} };
  const waiting = P.changedFields(before, local);
  assert.deepEqual(waiting, ['links:live']);
  // The server's copy, after the desktop moved Facebook to friends only.
  const server = { bio: 'hi', socials: { links: [{ url: TW, stream: true }] }, socials_for_friends: { links: [{ url: FB }] }, privacy: {} };
  const merged = P.merge(server, local, waiting);
  assert.deepEqual(merged.socials, { links: [{ url: TW, stream: true }], live: 1764400000000 }, 'Facebook stays out of the public set; the live time goes on');
  assert.deepEqual(merged.socials_for_friends, { links: [{ url: FB }] }, 'Facebook stays friends only');
  assert.deepEqual(P.stillWaiting(server, local, waiting), ['links:live'], 'waiting until the server carries the live time');
  assert.deepEqual(P.stillWaiting(merged, merged, waiting), [], 'done once it does');
});

test('a link added here goes after the server\'s, and one removed here stays removed', () => {
  const before = { socials: { links: [{ url: TW, stream: true }] }, socials_for_friends: { links: [{ url: FB }] } };
  const local = { socials: { links: [{ url: TW, stream: true }] }, socials_for_friends: { links: [{ url: 'https://example.org/ann' }] } };
  const waiting = P.changedFields(before, local);
  assert.deepEqual(waiting.sort(), ['link:' + FB, 'link:https://example.org/ann'].sort());
  const server = { socials: { links: [{ url: TW, stream: true }, { url: 'https://kick.com/ann', stream: true }] }, socials_for_friends: { links: [{ url: FB }] } };
  const merged = P.merge(server, local, waiting);
  assert.deepEqual(merged.socials, { links: [{ url: TW, stream: true }, { url: 'https://kick.com/ann', stream: true }] }, 'the other device\'s new link is kept');
  assert.deepEqual(merged.socials_for_friends, { links: [{ url: 'https://example.org/ann' }] }, 'Facebook removed here, example.org added here');
});

test('the second critic\'s case: marked a stream here while the desktop moved it to friends only', () => {
  // This browser: Twitch marked a stream; in its copy Twitch is still public.
  const before = { socials: { links: [{ url: TW }] }, socials_for_friends: {} };
  const local = { socials: { links: [{ url: TW, stream: true }] }, socials_for_friends: {} };
  const waiting = P.changedFields(before, local);
  assert.deepEqual(waiting, ['link-stream:' + TW]);
  // The server's copy, after the desktop moved Twitch to friends only.
  const server = { socials: {}, socials_for_friends: { links: [{ url: TW }] }, privacy: {} };
  const merged = P.merge(server, local, waiting);
  assert.deepEqual(merged.socials, {}, 'Twitch does not go public again');
  assert.deepEqual(merged.socials_for_friends, { links: [{ url: TW, stream: true }] }, 'friends only, and a stream');
  assert.deepEqual(P.stillWaiting(server, local, waiting), ['link-stream:' + TW], 'waiting until the server carries the stream mark');
  assert.deepEqual(P.stillWaiting(merged, merged, waiting), [], 'done once it does');
});

test('a setting changed here on a link the server no longer has keeps the link, as mergeThree does', () => {
  const before = { socials: { links: [{ url: FB }] }, socials_for_friends: {} };
  const local = { socials: {}, socials_for_friends: { links: [{ url: FB }] } };
  const waiting = P.changedFields(before, local);
  assert.deepEqual(waiting, ['link-friends:' + FB]);
  const merged = P.merge({ socials: {}, socials_for_friends: {}, privacy: {} }, local, waiting);
  assert.deepEqual(merged.socials_for_friends, { links: [{ url: FB }] }, 'moved to friends only here, removed elsewhere: the move stands');
});
