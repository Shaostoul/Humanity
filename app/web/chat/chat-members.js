// ── chat-members.js ───────────────────────────────────────────────────────
// Who is on the server, as far as this page asked (2026-12-24; the relay's half is
// src/relay/handlers/member_list.rs, docs/design/flood-defense.md section 19; the desktop app's
// twin is src/engine/member_rows.rs). Until then every sign-in was sent the whole list, some 4 KB
// for each account ever made there.
//
// WHAT THE PAGE KEEPS. `peerData` (app.js) holds the people whose WHOLE KEY this page has: me, the
// owner, and everyone it named to the server because they are in front of me (peopleHere: whoever I
// write with or follow, a group's members, whoever wrote what the open room shows). The server
// answers with each one's name, role and presence, and says when one of them changes. Beside them
// is the LIST as the server gives it, a page at a time while it is on the screen: a row has a name
// and an id, and no key.
//
// AN ID is what stands after `did:hum:` in the person's DID and after `#` in their add link, about
// 22 letters (/shared/add-link.js idOfKey). A WHOLE KEY is asked for when somebody in the list is
// opened (keyOf), and is only taken when it has the id it was asked for by. It is their public name
// and nothing is sealed with it: a key to seal with comes only from their own signed key card
// (chat-key-cards.js).
//
// window.hosMembers in the page. `create` alone (no page, no socket, no clock) is what
// scripts/tests/member-list-web.test.js holds to the desktop's rules.
//
// Depends on: /shared/add-link.js, /shared/blake3.js, /shared/names.js; at call time app.js (ws, myKey,
// peerData, activeDmPartner, handleMessage), chat-dm-store.js, chat-key-cards.js, chat-dms.js,
// chat-voice-rooms.js and chat-people.js. Loaded before app.js.
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  /** The most people named to the server (the relay's WATCH_MOST, less me). */
  const WATCH_MOST = 399;
  /** The most names asked about in one question (the relay's NAMES_MOST), and in one sign-in. */
  const NAMES_MOST = 60;
  const NAMES_EVER = 5000;
  /** The most lines of the open room whose writers are named, the newest first. */
  const LINES_MOST = 150;
  /** How often the people in front of me are looked over for new ones, ms. */
  const LOOK_EVERY = 500;
  /** How long typing must rest before the server is asked to search, ms. */
  const TYPING_RESTS = 250;
  /** How long after it was last on the screen the list counts as closed, ms. */
  const CLOSED_AFTER = 20000;
  /** How long an answer may take before the same is asked again, ms. */
  const ASK_AGAIN = 10000;
  /** How long a notice waits for its sender's name, ms. */
  const NAME_WITHIN = 2000;

  /** What the server is asked to search for: nothing longer than a name, and of a whole key its start. */
  function askedAs(search) {
    const s = String(search == null ? '' : search).trim();
    return s.slice(0, s.length > 64 && /^[0-9a-fA-F]+$/.test(s) ? 16 : 64);
  }

  /**
   * What this page knows of the server's members. `host`: `people()` the object of people by key
   * (peerData), `me()` my key, `idOf(key)` the id a server's list has a key under, `folded(name)` one
   * spelling of its capitals. Nothing here looks at a clock: each `now` is handed in, in ms.
   */
  function create(host) {
    let s = null;

    /** Everything known of this server's members since the sign-in. */
    function fresh() {
      return {
        // The list as far as it has come, whoever is here first and then by name, and the search it
        // answers; null: no page has come since the sign-in. `more`: there are more after them.
        rows: [], rowsFor: null, more: false,
        // How many members the server has, and how many of them are here.
        total: 0, online: 0,
        // The search the screen shows the list with, when it last did and since when it has been that
        // one; whether the end of the rows is on the screen; the search the server holds the list open
        // with; when a page was asked for that has not come.
        drawn: null, endShown: false, open: null, asked: null,
        // Each key this page has by its id, and its id by the key.
        keys: new Map(), ids: new Map(),
        // Everyone the server told of, by id, and by name as a mention writes it.
        seen: new Map(), byName: new Map(),
        // The ids it said are nobody's here (an erased account, a sender from another server).
        strangers: new Set(),
        // The names this page came across and does not know, those still to ask about, and the ones in each question
        // that has no answer yet.
        namesAsked: new Set(), toAsk: [], questions: [],
        // Whom the server was told about on this socket; null: nobody yet.
        watched: null,
        lookedAt: null, againAt: null,
        // When each key was asked for by its id, and the keys that came that way.
        keysAsked: new Map(), fetched: [],
      };
    }
    s = fresh();

    const fold = (name) => host.folded(String(name == null ? '' : name));
    /** A name as a mention writes it, folded: a bot's spaces are dashes. */
    const spoken = (name) => fold(String(name || '').replace(/ /g, '-'));

    /** The id of `key`, remembering both. */
    function learn(key) {
      let id = s.ids.get(key);
      if (id === undefined) {
        id = host.idOf(key);
        s.ids.set(key, id);
        s.keys.set(id, key);
      }
      return id;
    }

    function read(v) {
      if (!v || typeof v.id !== 'string' || !v.id || typeof v.name !== 'string' || !v.name) return null;
      const online = v.online === true;
      const live = typeof v.live === 'number' ? v.live : null;
      return {
        id: v.id, name: v.name, role: typeof v.role === 'string' ? v.role : '', online,
        status: online ? (v.status || 'online') : 'offline', live, card: typeof v.card === 'number' ? v.card : null, bot: v.bot === true,
      };
    }
    const readAll = (rows) => (Array.isArray(rows) ? rows : []).map(read).filter(Boolean);

    /** `row` with the person's whole key when this page has it, else ''. */
    const withKey = (row) => ({ ...row, public_key: s.keys.get(row.id) || '' });

    function note(row) {
      s.byName.set(spoken(row.name), row.id);
      s.seen.set(row.id, row);
      s.strangers.delete(row.id);
    }

    function counts(v) {
      if (typeof v.total === 'number' && typeof v.online === 'number') { s.total = v.total; s.online = v.online; }
    }

    /** The row of somebody whose key this page has, as the rest of the chat reads it. */
    function put(row) {
      host.people()[row.public_key] = { public_key: row.public_key, display_name: row.name, role: row.role, online: row.online, status: row.status, live: row.live };
    }

    /** `p` of peerData as a row. */
    function rowOf(p) {
      const online = p.online === true;
      return { id: learn(p.public_key), public_key: p.public_key, name: p.display_name || '', role: p.role || '', online, status: online ? (p.status || 'online') : 'offline', live: p.live || null, card: null, bot: String(p.public_key).startsWith('bot_') };
    }

    /** The people whose key this page has, as rows. */
    const known = () => Object.values(host.people()).filter((p) => p && p.display_name).map(rowOf);

    const before = (a, b) => (a.online !== b.online ? a.online : a.name.toLowerCase() < b.name.toLowerCase());

    /** Each of `rows` in its place in the list, or out of it when it belongs after its end. */
    function place(rows) {
      if (s.rowsFor === null) return;
      const search = fold(s.rowsFor);
      for (const came of rows) {
        // One row a name: a second device of theirs is the same member, under the list's own id.
        const name = fold(came.name);
        const same = s.rows.find((r) => fold(r.name) === name);
        const row = same ? { ...came, id: same.id } : came;
        s.rows = s.rows.filter((r) => r.id !== row.id && fold(r.name) !== name);
        if (search && !name.includes(search)) continue;
        let at = s.rows.findIndex((r) => !before(r, row));
        if (at < 0) at = s.rows.length;
        if (at < s.rows.length || !s.more) s.rows.splice(at, 0, row);
      }
    }

    // ── What comes in ──

    /** `peer_list`: the server took my sign-in. Nothing is known of its members yet but me and the owner,
     *  whose own rows it carries. */
    function signedIn(msg) {
      s = fresh();
      counts(msg);
      const people = host.people();
      for (const key of Object.keys(people)) delete people[key];
      for (const p of Array.isArray(msg.peers) ? msg.peers : []) {
        if (!p || typeof p.public_key !== 'string' || !p.public_key) continue;
        people[p.public_key] = { ...p, online: p.public_key === host.me() };
        if (p.display_name) note(rowOf(people[p.public_key]));
      }
    }

    /** `members`: what the server says of the people this page named, and of the list. Returns the rows of
     *  those whose key this page has. */
    function onMembers(msg) {
      counts(msg);
      const rows = readAll(msg.rows);
      rows.forEach(note);
      place(rows);
      for (const id of Array.isArray(msg.gone) ? msg.gone : []) {
        s.rows = s.rows.filter((r) => r.id !== id);
        s.seen.delete(id);
        s.strangers.add(id);
        for (const [name, of] of s.byName) if (of === id) s.byName.delete(name);
        const key = s.keys.get(id);
        if (key) delete host.people()[key];
      }
      const theirs = rows.map(withKey).filter((r) => r.public_key);
      theirs.forEach(put);
      return theirs;
    }

    /** `members_page`: a page of the list, unless another search was asked for since. */
    function onPage(msg) {
      counts(msg);
      if (s.open === null || msg.search !== s.open) return false;
      s.asked = null;
      s.endShown = false;
      if (msg.from === 0) s.rows = [];
      s.rowsFor = s.open;
      s.more = msg.more === true;
      for (const row of readAll(msg.rows)) {
        note(row);
        if (!s.rows.some((r) => r.id === row.id)) s.rows.push(row);
      }
      return true;
    }

    /** `members_named`: who goes by the names of the oldest question. Returns those names, and whether it knows any. */
    function onNamed(msg) {
      const rows = readAll(msg.rows);
      rows.forEach(note);
      return { names: s.questions.shift() || [], any: rows.length > 0 };
    }

    /** `member_key`: taken only when it is the key of the id it was asked for by. A server that hands out another
     *  person's key is not believed. Returns the key, or ''. */
    function onKey(msg) {
      const id = String(msg.id || '');
      const key = typeof msg.public_key === 'string' ? msg.public_key : '';
      if (!s.keysAsked.delete(id) || !key || host.idOf(key) !== id) return '';
      learn(key);
      s.fetched.unshift(key);
      // Their row as the server told it, so whatever opens on them knows their name and role at once.
      if (s.seen.has(id)) put(withKey(s.seen.get(id)));
      return key;
    }

    /** `resync`: this socket missed some of what the server sent, maybe a change, so everything is asked again in
     *  ten to twenty seconds. Not at once: what makes one socket miss something usually makes them all, and the
     *  answers would do it again. */
    function onResync(now) {
      if (s.againAt === null) s.againAt = now + 10000 + 10000 * ((learn(host.me()).charCodeAt(0) * 7) % 100) / 100;
    }

    // ── What the screens ask ──

    /** A screen shows the list now, with this search. While it says so, the server keeps it true. */
    function shows(search, now) {
      const asks = askedAs(search);
      const since = s.drawn && s.drawn.search === asks ? s.drawn.since : now;
      s.drawn = { search: asks, at: now, since };
    }

    /** The end of the list is on the screen: the next page is wanted. */
    function endShown() { s.endShown = true; }

    /** The list for `search`, whoever is here first and then by name. Until the server's answer is here: what this
     *  page already has of it, or the people it knows. */
    function listed(search) {
      const asks = askedAs(search);
      let rows;
      if (s.rowsFor !== null) rows = s.rows.map(withKey);
      else rows = known().sort((a, b) => (before(a, b) ? -1 : before(b, a) ? 1 : 0));
      if (s.rowsFor !== asks && asks) {
        const wanted = fold(asks);
        const start = /^[0-9a-f]{8,}$/.test(asks.toLowerCase()) ? asks.toLowerCase() : '';
        rows = rows.filter((r) => fold(r.name).includes(wanted) || r.id === asks || (start && r.public_key.startsWith(start)));
      }
      return rows;
    }

    /** Whether the server has not answered for `search` yet, and whether it has more of the list than is here. */
    const waiting = (search) => s.rowsFor !== askedAs(search);
    const more = () => s.rowsFor !== null && s.more;

    /** How many members the server has, and how many of them are here. */
    function howMany() {
      if (s.total) return { total: s.total, online: s.online };
      const people = Object.values(host.people());
      return { total: people.length, online: people.filter((p) => p && p.online).length };
    }

    /** Whoever goes by `name` of all the server's members, or null. With `ask`, somebody the server has not told of
     *  is asked about, so the answer may be another one in a moment. Only for what the server has seen, a room's
     *  line: a name in a private message, a group or a note stays in this browser. ('again': though it was asked.) */
    function called(name, ask) {
      const spokenAs = spoken(name);
      if (!spokenAs) return null;
      const id = s.byName.get(spokenAs);
      if (id && s.seen.has(id)) return withKey(s.seen.get(id));
      const here = known().find((r) => spoken(r.name) === spokenAs);
      if (here) return here;
      if (ask === 'again') s.namesAsked.delete(spokenAs);
      if (ask && s.namesAsked.size < NAMES_EVER && !s.namesAsked.has(spokenAs)) {
        s.namesAsked.add(spokenAs);
        s.toAsk.push(spokenAs);
      }
      return null;
    }

    /** The whole key of `id` when this page has it, else ''; `frame` is the question to send for it, null while one
     *  is on its way. */
    function keyOf(id, now) {
      const key = s.keys.get(id) || '';
      const at = s.keysAsked.get(id);
      if (key || !id || (at !== undefined && now - at < ASK_AGAIN)) return { key, frame: null };
      s.keysAsked.set(id, now);
      return { key: '', frame: { type: 'member_key', id } };
    }

    /** The owners the server told of whose key this page does not have: every device knows the server's owner by
     *  their key (chat-owner.js), so it is asked for. */
    const ownersUnknown = () => [...s.seen.values()].filter((r) => r.role === 'owner' && !s.keys.has(r.id)).map((r) => r.id);

    // ── What goes out ──

    /** The frame that names `people` (keys, the nearest first) to the server; null when it knows them. */
    function watch(people) {
      const ids = people.slice(0, WATCH_MOST).map(learn);
      const known = s.watched || (s.watched = new Set());
      const fresh_ = ids.filter((id) => !known.has(id));
      if (!fresh_.length) return null;
      if (known.size && known.size + fresh_.length <= WATCH_MOST) {
        fresh_.forEach((id) => known.add(id));
        return { type: 'members_watch', ids: fresh_, more: true };
      }
      s.watched = new Set(ids);
      // The server watches these alone from now on: what this page knows of the rest gets old, so it is let go.
      // I and the owner stay.
      const all = host.people();
      for (const key of Object.keys(all)) {
        if (key !== host.me() && !(all[key] && all[key].role === 'owner') && !s.watched.has(s.ids.get(key))) delete all[key];
      }
      return { type: 'members_watch', ids };
    }

    /** The frame that opens the list, asks for its next page, searches it or closes it, when it is time to. */
    function list(now) {
      const shown = s.drawn && now - s.drawn.at < CLOSED_AFTER ? s.drawn : null;
      if (!shown) {
        if (s.open === null) return null;
        s.open = null;
        return { type: 'members_list', open: false };
      }
      let from = 0;
      if (s.open !== shown.search) {
        if (s.open !== null && now - shown.since < TYPING_RESTS) return null;
      } else if (s.asked !== null) {
        if (now - s.asked < ASK_AGAIN) return null;
        // No answer came: the same again.
        from = s.rowsFor === shown.search ? s.rows.length : 0;
      } else if (s.more && s.endShown) {
        from = s.rows.length;
      } else {
        return null;
      }
      s.open = shown.search;
      s.asked = now;
      return { type: 'members_list', open: true, search: shown.search, from };
    }

    /** The frame that asks who goes by the names this page came across. */
    function askNames() {
      const names = s.toAsk.splice(0, NAMES_MOST);
      if (!names.length) return null;
      s.questions.push(names);
      return { type: 'members_named', names, start: '' };
    }

    /** What to say to the server now. `peopleHere()` gives the people in front of me, the nearest first. */
    function frames(now, peopleHere) {
      if (s.againAt !== null && now >= s.againAt) {
        s.againAt = null; s.watched = null; s.lookedAt = null; s.open = null;
      }
      const out = [];
      if (s.lookedAt === null || now - s.lookedAt >= LOOK_EVERY) {
        s.lookedAt = now;
        out.push(watch(peopleHere()));
      }
      out.push(list(now), askNames());
      return out.filter(Boolean);
    }

    return {
      signedIn, onMembers, onPage, onNamed, onKey, onResync,
      shows, endShown, listed, known, waiting, more, howMany, called, keyOf, ownersUnknown, learn, frames,
      /** Whether the server has said that `key` is nobody's here. */
      stranger: (key) => s.strangers.has(learn(key)),
      /** Look the people over again with the next `frames`. */
      lookNow: () => { s.lookedAt = null; },
      fetched: () => s.fetched,
    };
  }

  if (typeof module === 'object' && module && module.exports) {
    module.exports = { create, askedAs, LOOK_EVERY, TYPING_RESTS, CLOSED_AFTER, ASK_AGAIN, WATCH_MOST };
    return;
  }

  // ── In the page ──────────────────────────────────────────────────────────

  /* Other scripts' top-level `let`s are not on window, but every classic script shares one scope. */
  /* global ws, myKey, peerData, activeDmPartner */
  const people = () => (typeof peerData !== 'undefined' && peerData ? peerData : {});
  const me = () => (typeof myKey !== 'undefined' && myKey ? myKey : '');
  const idOf = (key) => root.HosAddLink.idOfKey(key, root.HosBlake3.hash);
  const list = create({ people, me, idOf, folded: (n) => root.HosNames.folded(n) });

  /** The socket the server took my sign-in on; nothing is asked on another. */
  let socket = null;
  let timer = null;
  const open = () => !!socket && typeof ws !== 'undefined' && ws === socket && socket.readyState === 1;
  const say = (frame) => { if (frame && open()) socket.send(JSON.stringify(frame)); };

  /** Senders whose names are waited for (named). key -> [resolve] */
  const unnamed = new Map();
  /** Whole keys (keyOf) and names (whoIs) waited for: id or folded name -> [resolve] */
  const keysWaited = new Map();
  const namesWaited = new Map();
  const wait = (map, at, ms) => new Promise((resolve) => {
    if (!map.has(at)) map.set(at, []);
    map.get(at).push(resolve);
    setTimeout(() => {
      const left = (map.get(at) || []).filter((r) => r !== resolve);
      if (left.length) map.set(at, left); else map.delete(at);
      resolve('');
    }, ms);
  });
  function settle(map, at, value) {
    const waiting = map.get(at);
    if (!waiting) return;
    map.delete(at);
    waiting.forEach((resolve) => resolve(value));
  }

  /** The people in front of me, the nearest first: who sent what waits for a name, the open conversation, the owner,
   *  the open group, whoever wrote what the open room shows, whoever this page may seal to, the groups, whoever
   *  was picked from the list, and whoever is blocked (Settings names them). */
  function peopleHere() {
    const seen = new Set(['', me()]);
    const out = [];
    const add = (key) => {
      if (typeof key !== 'string' || /^(bot_|fed:|__)/.test(key) || seen.has(key)) return;
      seen.add(key);
      out.push(key);
    };
    for (const key of unnamed.keys()) add(key);
    if (typeof activeDmPartner !== 'undefined' && activeDmPartner) add(activeDmPartner);
    for (const p of Object.values(people())) if (p && p.role === 'owner') add(p.public_key);
    const groups = Array.isArray(root._p2pGroups) ? root._p2pGroups : [];
    const inGroup = root.activeP2pGroup ? groups.find((g) => g && g.group_id === root.activeP2pGroup.id) : null;
    ((inGroup && inGroup.members) || []).forEach(add);
    const lines = root.document ? Array.from(root.document.querySelectorAll('#messages .message[data-from]')) : [];
    lines.slice(-LINES_MOST).reverse().forEach((el) => add(el.dataset.from));
    if (typeof hosKeyCards !== 'undefined') hosKeyCards._people().forEach(add);
    groups.forEach((g) => ((g && g.members) || []).forEach(add));
    list.fetched().forEach(add);
    if (root.hosDmStore && root.hosDmStore.ready) root.hosDmStore.blockedList().forEach((b) => add(b.key));
    return out;
  }

  /** Whether `el` is on the screen of a page somebody can see. */
  function onScreen(el) {
    if (!el || root.document.hidden || typeof el.getBoundingClientRect !== 'function') return false;
    const r = el.getBoundingClientRect();
    return r.width > 0 && r.height > 0 && r.bottom > 0 && r.right > 0 && r.top < root.innerHeight && r.left < root.innerWidth;
  }

  /** The search the list is on the screen with: the People list's while it is open, else the right panel's, which has
   *  none; null when neither shows it. */
  function shownWith() {
    const sheet = root.hosPeople && typeof root.hosPeople.shownWith === 'function' ? root.hosPeople.shownWith() : null;
    if (sheet !== null) return sheet;
    return onScreen(root.document.querySelector('#peer-list [data-usid="server-main"]:not(.collapsed)')) ? '' : null;
  }

  /** Say who is in front of me, and ask what the screens want to show. */
  function pump() {
    if (!open()) return;
    const now = Date.now();
    const search = shownWith();
    if (search !== null) list.shows(search, now);
    list.frames(now, peopleHere).forEach(say);
  }

  /** Draw what shows the members again. */
  function draw() {
    if (typeof renderPresenceSidebarForActiveContext === 'function') renderPresenceSidebarForActiveContext();
    if (root.hosPeople && typeof root.hosPeople.redraw === 'function') root.hosPeople.redraw();
  }

  /** The end of a drawn list, watched so that the next page is asked for as it comes near. */
  let ends = null;
  const endOf = new Map(); // the list's element -> the end in it
  function endDrawn(container, end) {
    if (typeof root.IntersectionObserver !== 'function') return;
    if (!ends) {
      ends = new root.IntersectionObserver((all) => {
        if (all.some((one) => one.isIntersecting)) { list.endShown(); pump(); }
      });
    }
    if (endOf.has(container)) ends.unobserve(endOf.get(container));
    endOf.delete(container);
    if (end) { endOf.set(container, end); ends.observe(end); }
  }

  /** `peer_list`: the server took my sign-in on this socket. */
  function onSignedIn(msg) {
    list.signedIn(msg);
    socket = typeof ws !== 'undefined' ? ws : null;
    if (timer === null) timer = setInterval(pump, LOOK_EVERY);
    draw();
    pump();
  }

  /** `members`. */
  function onMembers(msg) {
    const known = list.onMembers(msg);
    const gone = new Set(Array.isArray(msg.gone) ? msg.gone : []);
    for (const row of known) {
      // "Streaming live now" (2026-11-29): shown while it is under 12 hours old (/shared/profile-links.js).
      people()[row.public_key].streaming_live = streaming(row);
      // No key to seal with comes from here: only the time of their card, so a newer one is fetched and checked.
      if (typeof hosKeyCards !== 'undefined') hosKeyCards.noteListed(row.public_key, row.card);
      settle(unnamed, row.public_key, row.name);
    }
    for (const key of [...unnamed.keys()]) if (gone.has(list.learn(key))) settle(unnamed, key, '');
    if (typeof dmNamesLearned === 'function') dmNamesLearned(known);
    if (typeof writersLearned === 'function') writersLearned(known);
    list.ownersUnknown().forEach((id) => { keyOf(id); });
    draw();
    // A pass owed to a friend whose key card is pinned can go now.
    if (typeof sweepFriendPasses === 'function') sweepFriendPasses();
  }

  /** `members_named`: the names it knows light up in the lines already drawn. */
  function onNamed(msg) {
    const { names, any } = list.onNamed(msg);
    for (const name of names) settle(namesWaited, name, list.called(name));
    if (any && typeof markMentions === 'function') markMentions();
  }

  /** `member_key`. */
  function onKey(msg) {
    const key = list.onKey(msg);
    if (msg.public_key && !key) console.warn('members: the server gave a key that is not the one asked for; not taken');
    settle(keysWaited, String(msg.id || ''), key);
    if (key) { draw(); pump(); }
  }

  /** Ask about the @names in `text`, a room's line, that this page does not know. */
  function askNames(text) {
    if (String(text || '').includes('@')) root.HosNames.mentions(text, (name) => !!list.called(name, true));
  }

  const shown = (row) => ({ ...row, streaming_live: streaming(row) });
  const streaming = (row) => !!(root.HosProfileLinks && root.HosProfileLinks.liveShown(row.live, Date.now()));

  /** The whole key of the member `id`: at once when this page has it, else when the server has said it; '' when it
   *  does not. */
  function keyOf(id) {
    const { key, frame } = list.keyOf(id, Date.now());
    if (key || !id || !open()) return Promise.resolve(key);
    say(frame);
    return wait(keysWaited, id, ASK_AGAIN);
  }

  /** The key of whoever goes by `name` on this server, or ''. */
  async function keyOfName(name) {
    let row = list.called(name, 'again');
    if (!row && open()) {
      const answer = wait(namesWaited, root.HosNames.folded(String(name).replace(/ /g, '-')), ASK_AGAIN);
      pump();
      row = await answer;
    }
    return row ? row.public_key || keyOf(row.id) : '';
  }

  /** Once the server has said who `key` is (at once when this page knows them, and after two seconds at the most), so
   *  what is said of them has their name and not the start of a key. */
  function named(key) {
    if (!key || key === me() || people()[key] || !open() || list.stranger(key)) return Promise.resolve();
    const answer = wait(unnamed, key, NAME_WITHIN);
    list.lookNow();
    pump();
    return answer;
  }

  root.hosMembers = {
    idOf, keyOf, keyOfName, named, askNames, draw, endDrawn, onSignedIn, onMembers, onNamed, onKey, pump,
    onPage: (msg) => { if (list.onPage(msg)) draw(); },
    onResync: () => list.onResync(Date.now()),
    learn: list.learn, called: list.called, howMany: list.howMany, more: list.more,
    waiting: (search) => open() && list.waiting(search),
    listed: (search) => list.listed(search).map(shown),
    known: () => list.known().map(shown),
  };
})(typeof window !== 'undefined' ? window : globalThis);
