// ── reach.js ──────────────────────────────────────────────────────────────
// "Who can reach me" (step B, 2026-10-09, docs/design/blocking-and-safe-mode.md
// 10c): the words, the safe defaults and the rules, shared by the web chat
// client (web/chat/chat-privacy.js draws Settings > Safety from them,
// web/chat/crypto.js builds and opens contact requests with them,
// web/chat/chat-social.js gives a friend the pass their "People I choose"
// ticks call for, 10c-ii) and by Node,
// where scripts/tests/reach-web.test.js holds them to the spec.
//
// One audience per kind of contact, narrowest first:
//   nobody  - no one
//   chosen  - holders of a pass from me whose `may` includes this kind
//   friends - holders of any pass from me
//   groups  - friends, plus people who share a P2P group with me
//   anyone  - everyone (strangers still spend the relay's daily knock budget)
// The relay enforces it (message at dm_put, voice_message at a dm_put flagged
// `voice_message`, call at voice_call, give when somebody near holds a
// thing out in the game) and its `reach_settings` is the source of truth for what the
// Safety page shows; the client applies the same rule to DMs that reach it
// anyway, showing them as a contact request with no text.
//
// A contact request (10c, as amended in review the same day) is an ordinary
// signed, sealed v2 DM deposited with `"contact_request": true`, whose text is
//   [[hum:contact-request:v1]]{"name":"<sender's registered name>","pass":"<pass JSON>"}
// where the pass is the sender's v2 friendship pass for the recipient with the
// default `may`: asking to connect is consenting to hear back, and the reply
// gets through the sender's relay gate because it carries that pass. The DM's
// own signature says who sent it; the recipient checks the pass and shows only
// the name its member list has for that key, never the claimed one.
//
// A classic script in the browser (its names land on window), a CommonJS
// module under Node. Load before crypto.js.
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  /** A key's words (data/i18n/en.json), its {{name}}s filled: the page's i18n (/shared/i18n.js), or
      English under Node, where the tests run this file. */
  function say(key, vars) {
    if (root.i18n && typeof root.i18n.t === 'function') return root.i18n.t(key, vars);
    let cur = root.HOS_I18N_EN;
    if (!cur && typeof module === 'object' && module && module.exports) cur = require('../../data/i18n/en.json');
    for (const part of key.split('.')) cur = cur && typeof cur === 'object' ? cur[part] : undefined;
    if (typeof cur !== 'string') return key;
    return cur.replace(/\{\{(\w+)\}\}/g, (m, name) => (vars && vars[name] !== undefined ? String(vars[name]) : m));
  }

  // The kinds the relay enforces now, in the order the Safety page lists them
  // (src/net/reach.rs ReachKind::ALL). voice_message joined on 2026-12-08
  // (docs/design/voice-messages.md): a dm_put flagged `voice_message`. (invite
  // stays a valid word in a pass for later: 10c.)
  // The last is no way in, but is asked and kept like one: who sees the person's name in the
  // shared world (2026-12-25, docs/design/names-in-the-world.md).
  const REACH_KINDS = ['message', 'voice_message', 'call', 'give', 'name'];
  // The kinds with a tick beside each friend in "People I choose" (10c-ii;
  // src/net/reach.rs ReachKind::TICKS). A voice message has no tick of its own:
  // it travels with the Message tick (REACH_TICK_WORDS.message), so a friend
  // ticked for Message may also send voice messages to a row set to People I choose.
  const REACH_TICK_KINDS = ['message', 'call', 'give'];
  // Narrowest first. Must match the relay's list.
  const REACH_AUDIENCES = ['nobody', 'chosen', 'friends', 'groups', 'anyone'];
  // May `kind` be set to `audience`? A name is for nobody, for friends or for everybody.
  const reachTakes = (kind, audience) => REACH_KINDS.includes(kind)
    && (kind === 'name' ? ['nobody', 'friends', 'anyone'] : REACH_AUDIENCES).includes(audience);
  // A person with no saved settings (10c): messages, voice messages and gifts
  // from friends, who also see the name, calls only from people they choose.
  const REACH_DEFAULTS = Object.freeze({ message: 'friends', voice_message: 'friends', call: 'chosen', give: 'friends', name: 'friends' }); // i18n-exempt: the settings' ids

  const REACH_KIND_LABELS = Object.freeze({
    message: say('reach.kind.message'),
    voice_message: say('reach.kind.voice_message'),
    call: say('reach.kind.call'),
    give: say('reach.kind.give'),
    name: say('reach.kind.name'),
  });
  const REACH_AUDIENCE_LABELS = Object.freeze({
    nobody: say('reach.audience.nobody'),
    chosen: say('reach.audience.chosen'),
    friends: say('reach.audience.friends'),
    groups: say('reach.audience.groups'),
    anyone: say('reach.audience.anyone'),
  });

  // "People I choose" (10c-ii, 2026-10-10): each friend once, with a tick per
  // kind, labelled in the singular. The ticks decide what the pass I give that
  // friend allows, and so who gets through a row set to "People I choose".
  const REACH_TICK_LABELS = Object.freeze({ message: say('reach.tick.message'), call: say('reach.tick.call'), give: say('reach.tick.give') });
  // A friend with no saved choice: Message and Give ticked, Call not, which is
  // exactly what a new pass carries (step A's FRIEND_PASS_DEFAULT_MAY).
  const REACH_TICK_DEFAULTS = Object.freeze({ message: true, call: false, give: true });
  // What each tick puts in the pass. An invitation and a voice message are
  // forms of messaging, so they travel with Message (the relay enforces
  // `message` and, since 2026-12-08, `voice_message`).
  const REACH_TICK_WORDS = Object.freeze({
    message: Object.freeze(['invite', 'message', 'voice_message']),
    call: Object.freeze(['call']),
    give: Object.freeze(['give']),
  });
  // The pass a friend keeps with all three ticks off. The pass format refuses
  // an empty `may` (FriendMay::from_words in crates/humanity-protocol/src/pq_crypto.rs, and
  // friendPassMay in /shared/friend-pass.js), and `invite` gives nothing the
  // relay enforces today, so it is the harmless word that keeps the pass valid.
  // Unticking everything does not end the friendship: under "Friends" this
  // friend still gets through.
  const REACH_EMPTY_MAY = Object.freeze(['invite']);
  // The sentences under the list (10c-ii): which rows use the ticks now.
  const REACH_TICKS_NOTE = say('reach.chosen_ticks_note');
  const REACH_TICKS_UNUSED = say('reach.chosen_ticks_unused');
  // A refused message's notice and the words for
  // someone not taking contact requests are keys in data/i18n/en.json (chat.reach.*), which both
  // apps read (web/chat/chat-privacy.js reachNoticeWords).

  // The control marker a contact request's text starts with. Must match native.
  const CONTACT_REQUEST_MARKER = '[[hum:contact-request:v1]]';

  // The line under each row, by kind and audience, is a key both apps read:
  // reach.meaning.<kind>.<audience> (src/net/reach.rs `Audience::meaning`; the batch
  // review of 2026-10-10 found the two clients differing in 11 of what were then 15; the
  // voice messages row brought them to 20 on 2026-12-08). The three "People I choose"
  // lines name the list the ticks are on (10c-ii); a contact request still gets through
  // under it (the relay refuses one only under "Nobody"), so the Messages line says so.
  // The Message tick carries voice messages, so their line names that tick.

  /** One line under a row of the Safety page saying what the choice means ('' for a kind or audience it does not know). */
  function reachExplain(kind, audience) {
    return reachTakes(kind, audience) ? say(`reach.meaning.${kind}.${audience}`) : '';
  }

  /**
   * The settings a `reach_settings` frame carries, with every kind filled in:
   * a kind missing or holding a word this client does not know shows its default.
   */
  function reachSettingsFrom(raw) {
    const out = {};
    for (const kind of REACH_KINDS) {
      const v = raw && typeof raw === 'object' ? raw[kind] : undefined;
      out[kind] = reachTakes(kind, v) ? v : REACH_DEFAULTS[kind];
    }
    return out;
  }

  /**
   * The `reach_set` frame for these changes (any subset of kinds), or null when
   * there is nothing to send or a kind or audience is unknown (the relay would
   * refuse the whole set; we do not send it).
   */
  function reachSetFrame(changes) {
    if (!changes || typeof changes !== 'object') return null;
    const settings = {};
    for (const [kind, audience] of Object.entries(changes)) {
      if (!reachTakes(kind, audience)) return null;
      settings[kind] = audience;
    }
    if (Object.keys(settings).length === 0) return null;
    return { type: 'reach_set', settings };
  }

  /**
   * Would this audience let a person reach me for `kind`?
   *   passMay     - the `may` of the passes I gave them that still stand
   *                 (comma-joined), or null when I gave them none
   *   sharesGroup - do we share a P2P group
   */
  function reachAllows(audience, kind, who) {
    const passMay = who && typeof who.passMay === 'string' && who.passMay ? who.passMay : null;
    const sharesGroup = !!(who && who.sharesGroup);
    switch (audience) {
      case 'nobody': return false;
      case 'chosen': return !!passMay && passMay.split(',').includes(kind);
      case 'friends': return !!passMay;
      case 'groups': return !!passMay || sharesGroup;
      case 'anyone': return true;
      default: return false; // an unknown word reaches no one
    }
  }

  /**
   * A friend's ticks on the "People I choose" list, read from the `may` of the
   * passes I gave them (comma-joined): the pass itself is the record (10c-ii),
   * so there is no second list to fall out of step with it. With no pass, the
   * defaults, which is what the next pass minted for them will carry.
   */
  function reachTicksFromMay(may) {
    if (typeof may !== 'string' || !may) return Object.assign({}, REACH_TICK_DEFAULTS);
    const words = may.split(',');
    const out = {};
    for (const kind of REACH_TICK_KINDS) out[kind] = words.includes(kind);
    return out;
  }

  /**
   * The `may` words (sorted, the canonical order) of the pass a friend with
   * these ticks holds: Message gives message, invite and voice_message; Call
   * gives call; Give gives give; a kind not given in `ticks` takes its
   * default. All three off gives `invite` alone (see REACH_EMPTY_MAY).
   */
  function reachMayFromTicks(ticks) {
    const words = [];
    for (const kind of REACH_TICK_KINDS) {
      const on = ticks && typeof ticks[kind] === 'boolean' ? ticks[kind] : REACH_TICK_DEFAULTS[kind];
      if (on) for (const w of REACH_TICK_WORDS[kind]) if (!words.includes(w)) words.push(w);
    }
    return (words.length ? words : REACH_EMPTY_MAY.slice()).sort();
  }

  /**
   * Does a pass allowing `may` let its holder through for a kind the relay
   * checks (message, voice_message, call, give) that `want` does not? That is, would
   * replacing it with a `want` pass TAKE something away? Both are comma-joined
   * `may` words. Only the checked kinds count: going from the all-unticked
   * pass (`invite` alone) to one with Give drops `invite`, which takes nothing
   * away anyone can feel. The desktop app's src/net/reach.rs `grants_beyond`.
   */
  function reachGrantsBeyond(may, want) {
    const has = (m, k) => String(m || '').split(',').includes(k);
    return REACH_KINDS.some((k) => has(may, k) && !has(want, k));
  }

  /** "A", "A and B", "A, B and C". */
  function reachListWords(items) {
    if (items.length <= 1) return items.join('');
    return say('common.list_and', { rest: items.slice(0, -1).join(say('common.list_separator')), last: items[items.length - 1] });
  }

  /**
   * The line under "These ticks count for a row set to People I choose."
   * (10c-ii): which rows use the ticks now, and for the rows that do not, who
   * gets through instead, in plain words. `settings` is {message,
   * voice_message, call, give} as the Safety page shows them (unknown words
   * read as the defaults), in the page's row order (Messages, Voice messages,
   * Calls, Gifts; the name in the world, which no tick is about, is left out),
   * word for word as src/net/reach.rs `chosen_in_use_line`.
   */
  function reachTicksInUse(settings) {
    const s = reachSettingsFrom(settings);
    const ways = REACH_KINDS.filter((k) => reachTakes(k, 'chosen'));
    const used = ways.filter((k) => s[k] === 'chosen');
    if (used.length === 0) return REACH_TICKS_UNUSED;
    let line = say('reach.in_use', { rows: reachListWords(used.map((k) => REACH_KIND_LABELS[k])) });
    // The other rows, grouped by their audience in the page's order, so two
    // rows on the same audience read as one sentence ("Messages and Gifts
    // are set to Friends"). The row names are plural nouns, so "are" fits each.
    const groups = [];
    for (const kind of ways) {
      if (s[kind] === 'chosen') continue;
      let g = groups.find((x) => x.audience === s[kind]);
      if (!g) groups.push(g = { audience: s[kind], kinds: [] });
      g.kinds.push(kind);
    }
    for (const g of groups) {
      line += ' ' + say(`reach.others.${g.audience}`, { rows: reachListWords(g.kinds.map((k) => REACH_KIND_LABELS[k])) });
    }
    return line;
  }

  /**
   * The text of a contact request from `name` carrying `passJson` (the
   * sender's pass for the recipient), or null when the name is not a
   * registered-name word or there is no pass.
   */
  function contactRequestText(name, passJson) {
    const names = root.HosNames || (typeof require === 'function' ? require('./names.js') : null);
    if (!names || names.check(name) !== '') return null;
    if (typeof passJson !== 'string' || !passJson) return null;
    return CONTACT_REQUEST_MARKER + JSON.stringify({ name, pass: passJson });
  }

  /** Is this DM text a contact request (whatever follows the marker)? */
  function isContactRequestText(text) {
    return typeof text === 'string' && text.startsWith(CONTACT_REQUEST_MARKER);
  }

  /**
   * Read a contact request's text: {name, pass}, or null when it is not one or
   * its body is not the JSON object with both strings. The pass is not checked
   * here (crypto.js pqVerifyFriendCert does that) and the name is never shown.
   */
  function contactRequestParse(text) {
    if (!isContactRequestText(text)) return null;
    let v;
    try { v = JSON.parse(text.slice(CONTACT_REQUEST_MARKER.length)); } catch { return null; }
    if (!v || typeof v !== 'object' || typeof v.name !== 'string' || typeof v.pass !== 'string' || !v.pass) return null;
    return { name: v.name, pass: v.pass };
  }

  const api = {
    REACH_KINDS, REACH_TICK_KINDS, REACH_AUDIENCES, REACH_DEFAULTS, REACH_KIND_LABELS, REACH_AUDIENCE_LABELS,
    CONTACT_REQUEST_MARKER,
    REACH_TICK_LABELS, REACH_TICK_DEFAULTS, REACH_TICK_WORDS, REACH_EMPTY_MAY,
    REACH_TICKS_NOTE, REACH_TICKS_UNUSED,
    reachTakes, reachExplain, reachSettingsFrom, reachSetFrame, reachAllows,
    reachTicksFromMay, reachMayFromTicks, reachGrantsBeyond, reachListWords, reachTicksInUse,
    contactRequestText, isContactRequestText, contactRequestParse,
  };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  else Object.assign(root, api);
})(typeof globalThis !== 'undefined' ? globalThis : this);
