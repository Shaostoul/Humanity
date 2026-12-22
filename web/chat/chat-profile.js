// ── Profile System ──
// Goal: keep the local profile store in sync with the relay and render the View
// Profile overlay. (The block list lives in chat-privacy.js since step C.)
//
// CANONICAL PROFILE EDITOR (2026-07-14, docs/UI-AUDIT.md section 5):
// the standalone /profile PAGE (web/pages/profile.html) is the ONE place a user
// edits their profile. It mirrors the native app's Profile page
// (src/gui/pages/profile.rs) and is the fuller surface (network profile, socials,
// interests, skills, streaming, private-only sections).
//
// The old in-chat "Edit Profile" modal was a SECOND editor over the same data and
// had already drifted (it only knew a subset of the fields, and the page kept its
// own separate localStorage key). It is retired:
//   - openEditProfileModal() now ROUTES every in-chat entry point to /profile
//     (the /profile command, the Account nav hash, onboarding step 4, the sidebar
//     link, which already pointed at the page).
//   - The leftover #edit-profile-overlay markup in chat/index.html is stripped
//     from the DOM on load (see removeRetiredEditProfileModal below) so its inline
//     onclick handlers can never fire now that the modal functions are gone.
//   - FOLLOW-UP for whoever next owns chat/index.html: delete the "Edit Profile
//     Modal" block (the #edit-profile-overlay div). Nothing references it any more.
//
// The /profile page writes the SAME localStorage object this file reads
// (`humanity_profile`), and this file owns the only push path to the relay
// (WS `profile_update`): immediately via the cross-tab `storage` event when the
// page saves while chat is open, else once the server's copy has been heard on
// the next connect. Only fields changed in this browser are sent, on top of the
// server's own copy, and a change is forgotten only once the server's copy
// carries it (BUG-195, 2026-10-11; /shared/profile-changes.js), so a change made
// on another device is never pushed back over and a save the server turns down
// is not lost.
//
// Depends on (from app.js): ws, myKey, myName, esc, generateIdenticon,
//   roleBadge, peerData, isFriend, isFollowing, myFollowing, myFollowers,
//   addSystemMessage. For signing the copy of my profile that other servers
//   keep (signProfileCopy, BUG-191): myDilithiumSecret (crypto.js),
//   window.pqSignMessage (pq.js) and window.HosProfileCopy
//   (/shared/profile-copy.js).

/** Canonical local store for the network-facing profile. Also written by /profile. */
const PROFILE_LS_KEY = 'humanity_profile';

/** name (lowercase) → { bio, socials, avatar_url, banner_url, pronouns, location, website } */
let profileCache = {};
let lastProfileUpdateSent = 0;
let pendingProfileView = null; // name we're waiting for profile_data on

/** Persist the full profile object to localStorage for offline pre-fill. */
function saveProfileLocal(data) {
  localStorage.setItem(PROFILE_LS_KEY, JSON.stringify(data));
}
/** Load the locally cached profile object. */
function loadProfileLocal() {
  try {
    return JSON.parse(localStorage.getItem(PROFILE_LS_KEY) || '{}');
  } catch { return {}; }
}

// The retired modal's markup still ships in chat/index.html and its buttons carry
// handlers (saveProfile(), togglePrivacyField(...)) for functions that no longer exist. Remove the node so those handlers are unreachable and no
// stale second editor can be surfaced by accident.
(function removeRetiredEditProfileModal() {
  const dead = document.getElementById('edit-profile-overlay');
  if (dead && dead.parentNode) dead.parentNode.removeChild(dead);
})();

/**
 * The single "edit my profile" entry point for the chat client. Every in-chat
 * affordance calls this (the /profile command in chat-ui.js, the #profile hash
 * from the Account nav button in app.js, onboarding step 4). It no longer opens a
 * modal, it routes to the canonical editor at /profile.
 *
 * Preference is a NEW TAB so the chat socket stays alive and no in-progress flow
 * (onboarding, a call, an unsent draft) is torn down. When the browser blocks the
 * popup we fall back to navigating in place, which always works.
 *
 * Kept under the old name deliberately: it is the name all four call sites use,
 * and renaming it would mean editing files this change does not own.
 */
function openEditProfileModal() {
  let opened = null;
  try { opened = window.open('/profile', '_blank'); } catch (e) { opened = null; }
  if (opened) {
    try { opened.opener = null; } catch (e) { /* cross-origin guard, same-origin here */ }
    if (typeof addSystemMessage === 'function') {
      addSystemMessage(i18n.t('chat.card.page_opened'));
    }
    return;
  }
  window.location.href = '/profile'; // popup blocked, go there in this tab
}

/**
 * A link set as the JSON text a profile_update carries (2026-11-29, /shared/profile-links.js): the
 * stored object written in the one key order both apps use, and a set the server would refuse (the
 * fixed handles kept before the link sets, {"github":...}) sent as no links, so it never takes the
 * whole update down with it.
 */
function linkSetText(stored) {
  const L = window.HosProfileLinks;
  if (!L) return JSON.stringify(stored && typeof stored === 'object' ? stored : {});
  return L.toText(L.parse(stored && typeof stored === 'object' ? stored : {}));
}

/** True when the locally stored profile holds anything worth sending. */
function hasProfileData(local) {
  return !!(local.bio
    || (local.socials && Object.keys(local.socials).length > 0)
    || (local.socials_for_friends && Object.keys(local.socials_for_friends).length > 0)
    || local.avatar_url || local.banner_url
    || local.pronouns || local.location || local.website
    || (local.privacy && Object.keys(local.privacy).length > 0));
}

/**
 * The two link sets of the server's own copy of my profile last taken in on this socket (as
 * linkSetText writes them), the base a save's links start from: {socials, socials_for_friends}, or
 * null before this socket heard what the server holds (2026-11-29, the second critic's review).
 */
let ownLinksBase = null;

/** Shape the locally stored profile into the relay's profile_update message. */
function buildProfileUpdate(local) {
  return {
    type: 'profile_update',
    bio:        local.bio        || '',
    // The two link sets (2026-11-29): the public one, and the one kept for friends, which the server
    // shows only to someone holding my friendship pass and puts in no copy.
    socials:    linkSetText(local.socials),
    socials_for_friends: linkSetText(local.socials_for_friends),
    // What the links above started from: the server's copy they were put on top of. The server then
    // puts them together link by link with anything another device saved since (the relay's
    // storage/profile.rs save_profile_as), so two saves in flight at once both keep their links.
    links_base: ownLinksBase || undefined,
    avatar_url: local.avatar_url || undefined,
    banner_url: local.banner_url || undefined,
    pronouns:   local.pronouns   || undefined,
    location:   local.location   || undefined,
    website:    local.website    || undefined,
    // privacy: per-field locks ({pronouns|location|website: "private"}) plus the
    // member-directory choice: {directory: "listed"} puts you in /api/members; anything else,
    // no key included (never chose), leaves you out (BUG-241, 2026-11-03).
    privacy:    JSON.stringify(local.privacy || {}),
    // Files in messages (2026-10-11, /shared/files-in-messages.js): who I accept files from,
    // "nobody", "friends" or "anyone", so a sender's app can say so before they send one. Sent
    // only while a choice made on this device has not gone yet; left out, the server keeps the
    // word it has (see filesAcceptUnsent below).
    accepts_files: filesAcceptUnsent() ? profileAcceptsFiles() : undefined,
  };
}

// ── "Accept files from" in the profile (2026-10-11) ──
// The relay saves a profile_update WHOLE: every field left out is saved empty. So accepts_files
// only ever rides with the full local profile, and only while a choice made on this device has
// not been sent yet (`hos_files_accept_unsent`, kept in this browser so a choice made offline
// still goes): otherwise it is left out and the server keeps its word, so a newer choice made
// on another device is not undone. A choice made while the local profile is empty waits until
// this connection has heard the server's copy of my profile, or heard there is none (the relay
// sends it before the channel list): an empty local copy then never overwrites a profile written
// on another device, because app.js has copied the server's into it first.
//
// Which word wins when nothing waits (BUG-200, 2026-10-11). The choice is one per device but a
// word in my profile on each server, and senders' apps go by the server's. Taking every different
// word as another device's choice meant a server that never got this device's choice (a new
// server, or one holding no profile for me, which says "friends") turned the setting back, and two
// servers holding different words flipped it at each switch. So this device remembers, per server
// (its did:hum, else its address), the word it last saw that server hold, and whether the person
// ever chose here (/shared/files-in-messages.js acceptServerStep has the rule):
//   - a server whose word changed since this device last saw it: another device chose there, take
//     it (never one more open than now while the protected setup is on);
//   - a server this device never saw, or still holding what it last saw, and saying something else:
//     if the person chose here, this device's choice goes to it (waiting, as a choice made here,
//     so it rides the whole profile and counts as saved on the echo); if not, take its word.
// The word is remembered once it is settled: confirmed by the echo, taken, or already the same.
const FILES_ACCEPT_UNSENT_KEY = 'hos_files_accept_unsent';
let ownProfileHeard = false;

function filesAcceptUnsent() {
  try { return window.localStorage.getItem(FILES_ACCEPT_UNSENT_KEY) === '1'; } catch (e) { return false; }
}

function setFilesAcceptUnsent(on) {
  try {
    if (on) window.localStorage.setItem(FILES_ACCEPT_UNSENT_KEY, '1');
    else window.localStorage.removeItem(FILES_ACCEPT_UNSENT_KEY);
  } catch (e) { /* this browser keeps nothing: it goes with this page's next push or not at all */ }
}

// ── Profile changes made in this browser (2026-10-11, BUG-195 and its review) ──
// The /profile page and a privacy level record WHICH fields they changed
// (/shared/profile-changes.js). My own copy from the server (the server puts my privacy map on my
// own copies only, which is how they are told from the public copy of my save) becomes the stored
// profile, with each field still waiting taken from here; a change the server's copy carries is
// done. So nothing changed elsewhere is put back, and a save the server turned down stays waiting.

function profileStorage() {
  try { return window.localStorage; } catch (e) { return null; }
}

/** The fields changed here that the server's copy does not carry yet. */
function profileChangesWaiting() {
  const P = window.HosProfileChanges;
  return P ? P.read(profileStorage()) : [];
}

/** My own complete copy from the server (app.js profile_data). */
function adoptOwnProfile(msg) {
  if (!msg || typeof msg.privacy !== 'string') return; // not my own complete copy
  const P = window.HosProfileChanges;
  if (!P) return;
  const parse = (text) => {
    try { const v = JSON.parse(text || '{}'); return v && typeof v === 'object' ? v : {}; } catch (e) { return {}; }
  };
  const server = {
    bio:        msg.bio        || '',
    socials:    parse(msg.socials),
    socials_for_friends: parse(msg.socials_for_friends),
    avatar_url: msg.avatar_url || '',
    banner_url: msg.banner_url || '',
    pronouns:   msg.pronouns   || '',
    location:   msg.location   || '',
    website:    msg.website    || '',
    privacy:    parse(msg.privacy),
  };
  ownLinksBase = { socials: linkSetText(server.socials), socials_for_friends: linkSetText(server.socials_for_friends) };
  const storage = profileStorage();
  const changes = P.read(storage);
  const before = loadProfileLocal();
  const after = P.merge(server, before, changes);
  followOnProfilePage(before, after);
  saveProfileLocal(after);
  P.write(storage, P.stillWaiting(server, before, changes));
}

// The /profile page keeps its own drafts (every field as typed, saved as you type) and its own
// per-field privacy locks. A page field follows the server's copy where it still holds what the
// stored profile held, which is what last went to the server or came from it; a field typed there
// and not saved yet stays. The desktop's rule (src/gui/pages/own_profile.rs, take_in).
const PROFILE_PAGE_KEY = 'humanity_profile_full_v1';
const PROFILE_PAGE_PRIVACY_KEY = 'humanity_profile_privacy';
const PROFILE_PAGE_FIELDS = [['bio', 'bio'], ['pronouns', 'pronouns'], ['location', 'location'],
  ['website', 'website'], ['avatar-url', 'avatar_url'], ['banner-url', 'banner_url']];
const PROFILE_PAGE_LOCKS = ['pronouns', 'location', 'website'];
// What a lock starts as when never chosen: the /profile page's PRIVACY_DEFAULTS (2026-11-28).
const PROFILE_PAGE_LOCK_DEFAULTS = { pronouns: 'public', location: 'private', website: 'public' };

/**
 * The /profile page's list of links ({ links: [{url, friends, stream}], live }) a stored profile's
 * two link sets make (2026-11-29, /shared/profile-links.js join), or null without the rules.
 */
function profilePageLinksOf(p) {
  const L = window.HosProfileLinks;
  if (!L) return null;
  const j = L.join(L.parse((p && p.socials) || {}), L.parse((p && p.socials_for_friends) || {}));
  return { links: j.pairs.map(([l, friends]) => ({ url: l.url, friends, stream: l.stream === true })), live: j.live };
}

function followOnProfilePage(before, after) {
  const read = (key) => {
    try { const v = JSON.parse(window.localStorage.getItem(key) || 'null'); return v && typeof v === 'object' ? v : null; } catch (e) { return null; }
  };
  const same = (a, b) => String(a == null ? '' : a).trim() === String(b == null ? '' : b).trim();
  const page = read(PROFILE_PAGE_KEY);
  if (page) {
    for (const [id, key] of PROFILE_PAGE_FIELDS) {
      if (same(page[id], before[key])) page[id] = after[key] || '';
    }
    // The links and "I'm live" follow link by link (the critic's review of 2026-11-29): the page's
    // list, the stored profile's (what it started from) and the server's are put together by
    // /shared/profile-links.js mergeThree, so a link left alone on the page follows the server (a
    // link another device moved to friends only stays there), and a link changed on the page and
    // not saved yet keeps the page's choice.
    const was = profilePageLinksOf(before);
    const now = profilePageLinksOf(after);
    const L = window.HosProfileLinks;
    if (was && now && L) {
      if (!Array.isArray(page.links)) {
        page.links = now.links;
        page.live = now.live;
      } else {
        const texts = (list) => {
          const sets = L.split(list.links.map((l) => [{ url: l.url, stream: l.stream === true }, l.friends !== false]), list.live);
          return [L.toText(sets.public), L.toText(sets.friends)];
        };
        const held = { links: page.links, live: typeof page.live === 'number' ? page.live : null };
        const merged = L.mergeThree(texts(was), texts(held), texts(now));
        const back = L.join(L.parse(merged[0]), L.parse(merged[1]));
        page.links = back.pairs.map(([l, friends]) => ({ url: l.url, friends, stream: l.stream === true }));
        page.live = back.live;
      }
    }
    // Only the word "listed" lists (BUG-241), and the page's box starts unticked.
    const listed = (p) => !!(p && p.directory === 'listed');
    const pageListed = page['directory-listed'] === undefined ? false : !!page['directory-listed'];
    if (pageListed === listed(before.privacy)) page['directory-listed'] = listed(after.privacy);
    try { window.localStorage.setItem(PROFILE_PAGE_KEY, JSON.stringify(page)); } catch (e) { /* keeps nothing */ }
  }
  const locks = read(PROFILE_PAGE_PRIVACY_KEY);
  if (locks) {
    // A lock's word, or its default where none was chosen (the page's PRIVACY_DEFAULTS, the
    // desktop's FRIENDS_ONLY_BY_DEFAULT: location friends only), since both apps write the word.
    const word = (p, f) => (p && (p[f] === 'private' || p[f] === 'public') ? p[f] : PROFILE_PAGE_LOCK_DEFAULTS[f]);
    for (const f of PROFILE_PAGE_LOCKS) {
      if (word(locks, f) === word(before.privacy, f)) locks[f] = word(after.privacy, f);
    }
    try { window.localStorage.setItem(PROFILE_PAGE_PRIVACY_KEY, JSON.stringify(locks)); } catch (e) { /* keeps nothing */ }
  }
}

/** "Accept files from" was changed here (chat-privacy.js): the person chose here; send it with the profile. */
function filesAcceptChanged() {
  const F = window.HosFilesInMessages;
  if (F) F.markAcceptChosen(profileStorage());
  setFilesAcceptUnsent(true);
  pushProfileToRelay();
}

/** The server this page is signed in to, as the seen words are kept: its did:hum, else its address. */
function filesAcceptServer() {
  if (window.hosServerDid) return String(window.hosServerDid);
  try { return String((window.location && window.location.host) || ''); } catch (e) { return ''; }
}

/**
 * The server's word for my "Accept files from" (BUG-200; the rule is above). Returns true when
 * this device's choice is now waiting to go to this server and has to be pushed.
 */
function filesAcceptHeard(value, stored) {
  const F = window.HosFilesInMessages;
  if (!F) return false;
  const storage = profileStorage();
  // Remembered per server and person: a different recovery phrase here starts with no word seen.
  const server = F.acceptSeenKey(filesAcceptServer(), typeof myKey === 'string' ? myKey : '');
  const word = F.acceptsFilesOf(value);
  const mine = F.readSettings(storage);
  const step = F.acceptServerStep({
    word,
    mine: mine.accept,
    waiting: filesAcceptUnsent(),
    chosen: F.acceptChosen(storage),
    seen: F.acceptSeen(storage, server),
    stored,
    protectedOn: typeof protectedIsOn === 'function' && protectedIsOn(),
  });
  if (step === 'saved') {
    // A choice made here counts as saved once the server's copy carries it (an update the server
    // turned down leaves it waiting).
    setFilesAcceptUnsent(false);
    F.recordAcceptSeen(storage, server, word);
  } else if (step === 'same') {
    F.recordAcceptSeen(storage, server, word);
  } else if (step === 'take') {
    if (F.writeSettings(storage, Object.assign({}, mine, { accept: word }))) F.recordAcceptSeen(storage, server, word);
    if (typeof renderSafetyPanel === 'function') renderSafetyPanel();
  } else if (step === 'publish') {
    setFilesAcceptUnsent(true);
    return true;
  }
  return false;
}

/** The server has said what it holds of my profile, or that it holds none (app.js, channel_list). */
function ownProfileSettled() {
  if (ownProfileHeard) return;
  ownProfileHeard = true;
  // It holds no links of mine: a save's links start from none.
  if (!ownLinksBase) ownLinksBase = { socials: '{}', socials_for_friends: '{}' };
  // No copy of mine came before the channel list: this server holds no profile for me, and a
  // sender's app hears its default word for me (BUG-200's second sighting: the device said
  // "anyone", the server "friends", and nothing went).
  const F = window.HosFilesInMessages;
  if (F) filesAcceptHeard(F.DEFAULTS.accept, false);
  pushWaitingOnce();
}

// Changes waiting from before this connection go once the server's copy has been heard, once per
// socket: not again on every copy that comes back (a bio the server tidies, its HTML taken out, never
// matches exactly, and would otherwise go every 30 seconds).
let waitingPushedOnce = false;

/** A new socket (app.js openSocket): nothing goes until this one has heard the server's copy, and
 *  what waits then goes once on it (a change made while the socket was down, or a relay restart,
 *  was otherwise never sent until the page was reloaded: the web review of 2026-10-11). */
function profileSocketOpened() {
  ownProfileHeard = false;
  waitingPushedOnce = false;
  ownLinksBase = null;
}

function pushWaitingOnce() {
  if (waitingPushedOnce) return;
  waitingPushedOnce = true;
  if (profileChangesWaiting().length || filesAcceptUnsent()) pushProfileToRelay();
}

/**
 * My own profile from the server (app.js profile_data, after the local copy is filled in). Only my
 * own complete copy counts, the one carrying my privacy map: the public copy of a save names me
 * too, and the own copy of the same save follows it.
 */
function ownProfileArrived(msg) {
  if (!msg || typeof msg.privacy !== 'string') return;
  // The server asks this device to sign the copy of my profile that other servers keep (BUG-191).
  signProfileCopy(msg);
  noteProfileCopyHeld(msg); // an erase's withdrawal is dated after it
  ownProfileHeard = true;
  const pushedAlready = waitingPushedOnce;
  const publish = filesAcceptHeard(msg.accepts_files, msg.stored !== false);
  pushWaitingOnce();
  // A choice that waits only from now on goes now: the once-per-socket push has already gone.
  if (publish && pushedAlready) pushProfileToRelay();
}

// ── The copy of my profile that other servers keep (BUG-191, 2026-10-12) ──
// docs/design/bug-191-profile-copies-plan.md 3.3, 3.4 and 3.11. The server never signs my profile
// for me: when it wants the servers it is linked with to have a new copy (after a save from any of
// my devices, or when the copy out there shows more than I now allow), my own copy comes with
// `sign_now: true`. This device then builds the PUBLIC copy of exactly what the server stored
// (/shared/profile-copy.js: the fields I keep for friends blank, everything blank when I am
// unlisted), signs it with my Dilithium3 key, and sends one `profile_sign`. The server rebuilds the
// copy itself, checks the signature, keeps it and passes it on. Nothing is sent without `sign_now`.
//
// The time on it is after the clock, after the copy the server holds (`signed_at`), and after the
// last one this page signed for that server, so a device whose clock runs fast cannot win every
// later edit.

/** Server (its did:hum, else its address) to the time of the last copy this page signed for it. In memory: this page's run. */
const profileCopyLastAt = {};

/**
 * Sign the copy of my profile that other servers keep, when my own copy `msg` (a profile_data)
 * asks for it, and send it as `profile_sign`. Returns true when one was sent.
 */
async function signProfileCopy(msg) {
  if (!msg || msg.sign_now !== true) return false; // the server did not ask
  if (typeof msg.privacy !== 'string') return false; // my own complete copy only, never the public one
  const C = window.HosProfileCopy;
  if (!C || typeof window.pqSignMessage !== 'function') return false;
  if (typeof myDilithiumSecret === 'undefined' || !myDilithiumSecret || !myKey) return false; // no identity yet
  if (!ws || ws.readyState !== WebSocket.OPEN) return false;
  // A copy routed to another key under my name is that device's to sign, not this one's.
  if (typeof msg.target === 'string' && msg.target.toLowerCase() !== String(myKey).toLowerCase()) return false;
  const copy = C.publicCopy(msg.name, msg, msg.privacy);
  if (!C.withinLimits(myKey, copy)) {
    // The server never asks for one of these; signing it would only be refused.
    console.warn('Profile copy for other servers not signed: it is over the limits a save holds.');
    return false;
  }
  const server = filesAcceptServer(); // the server this page is signed in to
  const at = C.nextCopyTime(Date.now(), msg.signed_at, profileCopyLastAt[server]);
  profileCopyLastAt[server] = at; // before the wait, so a second ask meanwhile is dated after this one
  const sock = ws;
  let sig = null;
  try {
    sig = await window.pqSignMessage(myDilithiumSecret, new TextEncoder().encode(C.copyText(myKey, copy, at)));
  } catch (e) {
    sig = null;
  }
  if (!sig) {
    console.warn('Profile copy for other servers not signed: the signature could not be made.');
    return false;
  }
  // The socket it was asked on, still open: a new socket has not asked (and may be another server).
  if (ws !== sock || !ws || ws.readyState !== WebSocket.OPEN) return false;
  ws.send(JSON.stringify({ type: 'profile_sign', at, signature: profileCopyHex(sig) }));
  return true;
}

/** A signature's bytes as lowercase hex. */
function profileCopyHex(sig) {
  let hex = '';
  for (let i = 0; i < sig.length; i++) hex += sig[i].toString(16).padStart(2, '0');
  return hex;
}

// ── Erasing my account takes my profile off the linked servers too (BUG-191 Wave 2B) ──
// When I erase my account on this server (chat-privacy.js deleteMyAccount), the erase carries the
// WITHDRAWAL of the copy of my profile that other servers keep (every field blank), signed here
// with my key. The server keeps it over the copy it holds and passes it on to the servers it is
// linked with BEFORE it erases, so they stop holding my profile. Only my key can sign it, which is
// why an admin's erase of my account cannot take my profile off those servers. It is dated after
// the copy the server holds, as my last own copy from it said (`signed_at`), and after the last one
// this page signed there.

/** Server (its did:hum, else its address) to the time of the copy it holds for my key, as my last own copy from it said. */
const profileCopyHeldAt = {};

/** Note the time of the copy the server holds for my key (`signed_at`) from my own copy `msg`. */
function noteProfileCopyHeld(msg) {
  if (!msg || typeof msg.signed_at !== 'number') return;
  if (typeof msg.target === 'string' && msg.target.toLowerCase() !== String(myKey).toLowerCase()) return;
  profileCopyHeldAt[filesAcceptServer()] = msg.signed_at;
}

/**
 * The withdrawal an erase carries, {at, signature}, signed with my key for the server this page is
 * signed in to; null when it cannot be made (no identity, no builder, the signing failed).
 */
async function signProfileWithdrawal() {
  const C = window.HosProfileCopy;
  if (!C || typeof window.pqSignMessage !== 'function') return null;
  if (typeof myDilithiumSecret === 'undefined' || !myDilithiumSecret || !myKey) return null;
  const server = filesAcceptServer();
  const at = C.nextCopyTime(Date.now(), profileCopyHeldAt[server], profileCopyLastAt[server]);
  profileCopyLastAt[server] = at;
  let sig = null;
  try {
    sig = await window.pqSignMessage(myDilithiumSecret, new TextEncoder().encode(C.copyText(myKey, C.withdrawal(), at)));
  } catch (e) {
    sig = null;
  }
  return sig ? { at, signature: profileCopyHex(sig) } : null;
}

/**
 * The erase frame for my account on this server: the name I typed and, when it can be made, the
 * signed withdrawal of my profile's copy on the linked servers. Without it the erase still goes,
 * and the copy stays on those servers.
 */
async function accountDeleteFrame(confirmName) {
  const frame = { type: 'account_delete', confirm_name: confirmName };
  const withdrawal = await signProfileWithdrawal();
  if (withdrawal) frame.withdrawal = withdrawal;
  else console.warn('Erase sent without taking the profile off linked servers: the withdrawal could not be signed.');
  return frame;
}

/** This device's "Accept files from" as the profile publishes it; left out without the module. */
function profileAcceptsFiles() {
  const F = window.HosFilesInMessages;
  if (!F) return undefined;
  let storage = null;
  try { storage = window.localStorage; } catch (e) { storage = null; }
  return F.profileValue(F.readSettings(storage));
}

/** Every field of the stored profile a person writes (for the recovery-phrase guard). */
function profileFieldTexts(local) {
  const out = [local.bio, local.avatar_url, local.banner_url, local.pronouns, local.location, local.website];
  // Every link of both sets (2026-11-29): a phrase pasted into an address is as dangerous there.
  for (const key of ['socials', 'socials_for_friends']) {
    const set = local[key] && typeof local[key] === 'object' ? local[key] : {};
    const links = Array.isArray(set.links) ? set.links : [];
    for (const l of links) if (l && typeof l.url === 'string') out.push(l.url);
    for (const v of Object.values(set)) if (typeof v === 'string') out.push(v);
  }
  return out.filter((v) => typeof v === 'string' && v);
}

let profilePushTimer = null;

/**
 * Push the locally stored profile to the relay. This is the ONLY write path to
 * the server's copy of the profile; the /profile page edits the local store and
 * this function ships it.
 *
 * Self-throttled to one update per 30s (the server's rate limit). A save inside
 * that window is DEFERRED, not dropped, so the last edit always lands.
 */
async function pushProfileToRelay() {
  if (!ws || ws.readyState !== WebSocket.OPEN) return;
  const local = loadProfileLocal();
  // Only a change made here goes (BUG-195), and only once the server's copy of my profile has been
  // heard and taken in (the whole profile is saved: see above), so the fields not changed here are
  // the server's and never a stale copy over a newer one.
  if (!profileChangesWaiting().length && !filesAcceptUnsent()) return;
  if (!ownProfileHeard) return;
  // Never my recovery phrase in a profile field (step F, chat-warnings.js).
  // Checked before the throttle below, which then runs without a pause, so
  // two pushes at once still send once. Said here, in the chat, because the
  // profile page itself holds no identity to check with.
  if (typeof recoveryPhraseGuardStops === 'function'
      && await recoveryPhraseGuardStops(profileFieldTexts(local), i18n.t('chat.card.not_sent'))) return;
  if (!ws || ws.readyState !== WebSocket.OPEN) return;

  const waitMs = 30000 - (Date.now() - lastProfileUpdateSent);
  if (waitMs > 0) {
    clearTimeout(profilePushTimer);
    profilePushTimer = setTimeout(pushProfileToRelay, waitMs + 100);
    return;
  }
  lastProfileUpdateSent = Date.now();
  const update = buildProfileUpdate(local);
  ws.send(JSON.stringify(update));
  // Nothing is counted as saved here: the changes and a waiting "Accept files from" are done when
  // the server's copy comes back carrying them (adoptOwnProfile, ownProfileArrived). The server
  // turns a whole update down for a link that is not https or a handle it refuses.
}

/**
 * On connect: a profile change made here while chat was closed goes once the server's copy has
 * been heard (pushProfileToRelay waits for it). Called from app.js once the socket is open.
 */
function syncProfileOnConnect() {
  pushProfileToRelay();
}

// Cross-tab sync: the /profile page writes the same `humanity_profile` store, and
// the browser fires `storage` in THIS tab when another tab changes it. So a chat
// tab that is already connected ships profile edits to the relay the moment the
// user saves them on the profile page, instead of waiting for a reconnect.
window.addEventListener('storage', (e) => {
  if (e.key !== PROFILE_LS_KEY) return;
  pushProfileToRelay();
});

// ── View Profile Modal ──
/**
 * Show the view-profile overlay for a given user, fetching from the server
 * if their profile isn't already cached locally.
 * @param {string} name      - Display name
 * @param {string} publicKey - Ed25519 public key hex
 */
/**
 * The name a profile card shows: the opener's, else found from the key (the member list, the DM
 * list, then the start of the key), never blank (BUG-244, the desktop's twin is modals.rs
 * card_name: an opener with only a key drew a card with no name).
 */
function profileCardName(name, publicKey) {
  const given = String(name || '').trim();
  if (given) return given;
  if (!publicKey) return '';
  const p = typeof peerData !== 'undefined' && peerData ? peerData[publicKey] : null;
  if (p && p.display_name) return p.display_name;
  const dm = typeof dmConversations !== 'undefined' && Array.isArray(dmConversations) ? dmConversations.find((c) => c.partner_key === publicKey) : null;
  if (dm && dm.partner_name) return dm.partner_name;
  return typeof shortKey === 'function' ? shortKey(publicKey) : String(publicKey).slice(0, 8);
}

/** A word from en.json, or the key while the word source is missing. */
function profileWord(key, vars) {
  return (window.i18n && typeof i18n.t === 'function') ? i18n.t(key, vars) : key;
}

// The sites shown with their mark and name on a profile card (data/social/sites.json, the file the
// desktop reads too: each site's real logo where the brand allows it, else a neutral icon, on the
// file's one tile), asked for the first time a card is drawn; until it is in (or offline) every link
// shows as a plain link with its host.
let profileSitesList = { logoTile: null, sites: [] };
let profileSitesAsked = false;

/** The recognised sites read so far ({ logoTile, sites }), asking for the file once. */
function profileSites() {
  const L = window.HosProfileLinks;
  if (!profileSitesAsked && L && typeof fetch === 'function') {
    profileSitesAsked = true;
    Promise.resolve()
      .then(() => fetch('/data/social/sites.json'))
      .then((r) => (r && r.ok ? r.text() : ''))
      .then((text) => {
        if (!text) return;
        profileSitesList = L.parseSites(text);
        // A card drawn before the file came draws again with the sites' names and icons.
        const open = document.getElementById('view-profile-overlay');
        if (lastProfileCard && open && open.classList.contains('open')) showViewProfileCard(lastProfileCard.name, lastProfileCard.publicKey, lastProfileCard.profile);
      })
      .catch(() => { /* offline or refused: plain links */ });
  }
  return profileSitesList;
}

/** The card on show, to draw again once the sites file is in. */
let lastProfileCard = null;

function requestViewProfile(name, publicKey) {
  name = profileCardName(name, publicKey);
  pendingProfileView = { name, publicKey };
  // The cached copy at once, and a fresh one asked for all the same (2026-11-29): the copy kept
  // here may be the public broadcast of their last save, without the links they keep for friends,
  // or an "I'm live" that has changed since; the answer redraws the card (app.js profile_data).
  const cached = profileCache[name.toLowerCase()];
  if (cached) showViewProfileCard(name, publicKey, cached);
  // Request from server.
  if (ws && ws.readyState === WebSocket.OPEN) {
    // The owner's friendship pass, when we hold one, unlocks their friends-only
    // fields (passes v2, chat-social.js; the relay checks it).
    const req = { type: 'profile_request', name: name };
    const pass = publicKey && typeof friendPassFor === 'function' ? friendPassFor(publicKey) : null;
    if (pass) req.friend_cert = pass;
    ws.send(JSON.stringify(req));
    if (cached) return; // the cached card stays up until the answer redraws it
    // Show loading state.
    document.getElementById('view-profile-content').innerHTML =
      '<div style="color:var(--text-muted);font-style:italic;">' + esc(i18n.t('chat.loading_profile')) + '</div>';
    document.getElementById('view-profile-overlay').classList.add('open');
  }
}

/**
 * Renders a read-only profile card in the view-profile overlay.
 * Accepts a profile object (all fields optional) so callers pass profileCache[name]
 * directly; fields absent from the server response (privacy-filtered) are simply
 * not rendered, no placeholder text shown.
 *
 * @param {string} name      - Display name of the profile owner
 * @param {string} publicKey - Ed25519 public key hex (used for identicon + follow actions)
 * @param {object} profile   - Profile data: { bio, socials, avatar_url, banner_url, pronouns, location, website }
 */
function showViewProfileCard(name, publicKey, profile) {
  // Accept either the new object form or the legacy (bio, socialsStr) positional args.
  if (typeof profile === 'string') {
    // Legacy call: showViewProfileCard(name, key, bio, socialsStr), 4th arg is socialsStr.
    // eslint-disable-next-line prefer-rest-params
    profile = { bio: profile, socials: arguments[3] || '{}' };
  }
  profile = profile || {};
  name = profileCardName(name, publicKey); // never a card with no name (BUG-244)
  lastProfileCard = { name, publicKey, profile };
  const bio        = profile.bio        || '';
  const avatarUrl  = profile.avatar_url || '';
  const bannerUrl  = profile.banner_url || '';
  const pronouns   = profile.pronouns   || '';
  const location   = profile.location   || '';
  const website    = profile.website    || '';
  // Their links (2026-11-29, /shared/profile-links.js): the public set, and the set they keep for
  // friends when the server showed it to me (my friendship pass from them). A set in any other shape
  // (the fixed handles of before) reads as no links.
  const L = window.HosProfileLinks;
  const publicSet = L ? L.parse(profile.socials || '{}') : { links: [], live: null };
  const friendsSet = L ? L.parse(profile.socials_for_friends || '{}') : { links: [], live: null };
  const links = publicSet.links.map((l) => [l, false]).concat(friendsSet.links.map((l) => [l, true]));
  const liveNow = !!L && (L.liveShown(publicSet.live, Date.now()) || L.liveShown(friendsSet.live, Date.now()));
  const siteFile = profileSites();
  const sites = siteFile.sites;

  const isBot = publicKey && publicKey.startsWith('bot_');
  const identiconSrc = !isBot && publicKey ? generateIdenticon(publicKey, 64) : '';

  // Banner strip, shown only when the user has set one.
  let html = '';
  if (bannerUrl) {
    html += '<div class="profile-card-banner" style="background-image:url(' + esc(bannerUrl) + ')"></div>';
  }

  html += '<div class="profile-card-header">';
  // Avatar: prefer user-set image, fall back to identicon, then bot emoji.
  if (avatarUrl) {
    html += '<img src="' + esc(avatarUrl) + '" class="profile-card-avatar" alt="">';
  } else if (isBot) {
    html += '<span class="identicon-large" style="font-size:48px;line-height:64px;display:inline-block;width:64px;text-align:center;">🤖</span>';
  } else if (identiconSrc) {
    html += '<img src="' + identiconSrc + '" class="identicon-large" alt="">';
  }

  // Look up role badge.
  const peerRole = (peerData[publicKey] && peerData[publicKey].role) ? peerData[publicKey].role : '';
  const badge = roleBadge(peerRole);

  html += '<div>';
  html += '<div class="profile-name">' + esc(name) + badge + '</div>';
  if (pronouns) {
    html += '<span class="profile-card-badge">' + esc(pronouns) + '</span>';
  }
  html += '</div>';
  html += '</div>'; // .profile-card-header

  const hasBio     = bio.trim().length > 0;
  const hasLocation = location.trim().length > 0;
  const hasWebsite  = website.trim().length > 0;
  const hasSocials  = links.length > 0;
  const hasAnything = hasBio || hasLocation || hasWebsite || hasSocials;

  // "Streaming live now" (2026-11-29, docs/design/stream-live-status.md rung 1): they said so
  // themselves, under 12 hours ago; one "Watch on <site>" per link they stream on. The site's own
  // page, in a new tab: its player, its adverts, nothing taken from it.
  if (liveNow) {
    html += '<div class="profile-card-live"><span class="role-badge role-streaming">' + esc(profileWord('profile_links.badge')) + '</span> '
      + esc(profileWord('profile_links.live_now')) + '</div>';
    html += '<div class="profile-card-socials">';
    for (const [l] of links.filter(([x]) => x.stream)) {
      const site = L.siteFor(l.url, sites);
      const siteName = site ? site.name : L.hostOf(l.url);
      html += '<div class="social-item"><a href="' + esc(l.url) + '" target="_blank" rel="noopener noreferrer"'
        + ' data-i18n-tip="profile_links.watch_hint" data-tip-desc="' + esc(profileWord('profile_links.watch_hint')) + '">'
        + hosIcon(site ? site.icon : 'video', 16) + ' ' + esc(profileWord('profile_links.watch_on', { site: siteName })) + '</a></div>';
    }
    html += '</div>';
  }

  if (!hasAnything) {
    html += '<div class="profile-card-empty">' + esc(i18n.t('chat.card.empty')) + '</div>';
  } else {
    if (hasBio) {
      html += '<div class="profile-card-bio">' + esc(bio) + '</div>';
    }
    // Location shown inline (privacy-filtered fields simply won't be present in profile).
    if (hasLocation) {
      html += '<div class="profile-card-socials"><div class="social-item"><span class="social-label">📍 ' + esc(i18n.t('profile.location_label')) + '</span> ' + esc(location) + '</div></div>';
    }
    if (hasWebsite || hasSocials) {
      html += '<div class="profile-card-socials">';
      if (hasWebsite) {
        if (website.startsWith('https://')) {
          html += '<div class="social-item"><span class="social-label">🌐 ' + esc(i18n.t('profile.website_label')) + '</span> <a href="' + esc(website) + '" target="_blank" rel="noopener">' + esc(website) + '</a></div>';
        } else {
          html += '<div class="social-item"><span class="social-label">🌐 ' + esc(i18n.t('profile.website_label')) + '</span> ' + esc(website) + '</div>';
        }
      }
      // Every link, any site: its mark on the one tile (the site's real logo where the brand allows
      // it, else a neutral icon, data/social/sites.json), the person's handle beside a logo or the
      // site's name beside a neutral icon (the host for a plain link), the site's name, or why there
      // is no logo, as the tile's hover; a link kept for friends marked with a lock. Facebook's name
      // never stands beside its logo (profile-links.js rowLabel).
      for (const [l, forFriends] of links) {
        const site = L.siteFor(l.url, sites);
        const m = siteFile.logoTile ? L.mark(l.url, site, siteFile.logoTile) : null;
        const why = m ? L.reason(m, site) : null;
        const name = why ? profileWord(why.key, why.vars) : (site ? site.name : L.hostOf(l.url));
        const label = m ? L.rowLabel(l.url, site, m) : (site ? site.name : L.hostOf(l.url));
        const mark = m ? L.tileHtml(m, siteFile.logoTile, name) : hosIcon('link', 16) + ' ';
        const lock = forFriends ? ' <span title="' + esc(profileWord('profile_links.kept_for_friends')) + '">' + hosIcon('lock', 12) + '</span>' : '';
        html += '<div class="social-item"><span class="social-label">' + mark + esc(label) + lock + '</span> '
          + '<a href="' + esc(l.url) + '" target="_blank" rel="noopener noreferrer">' + esc(l.url) + '</a></div>';
      }
      html += '</div>';
    }
  }

  // Public key (click to copy), use DOM API instead of inline onclick.
  if (publicKey) {
    const shortPk = publicKey.length > 24 ? publicKey.substring(0, 24) + '…' : publicKey;
    html += '<div class="profile-card-key" id="profile-pk-copy" title="' + esc(i18n.t('chat.card.copy_key_hint')) + '">🔑 ' + esc(shortPk) + '</div>';
  }

  // No wallet section here (removed 2026-11-19): it made a "Solana address" out of this
  // person's identity key, but a wallet address cannot be worked out from anyone's public
  // identity. The wallet key is derived from their private seed under its own label
  // (web/shared/wallet.js walletKeyFromSeed), and the identity key has been Dilithium3, never an
  // Ed25519 address, since the PQ cutover. Someone who wants to be paid shares their address.

  // Follow/friend status + button
  if (publicKey && publicKey !== myKey) {
    const friend = isFriend(publicKey);
    const following = isFollowing(publicKey);
    const followsYou = myFollowers.has(publicKey);
    let statusText = '';
    if (friend) statusText = hosIcon('users', 14) + ' ' + esc(i18n.t('chat.card.friends_mutual'));
    else if (following && followsYou) statusText = hosIcon('users', 14) + ' ' + esc(i18n.t('chat.people.friends'));
    else if (following) statusText = hosIcon('eye', 14) + ' ' + esc(i18n.t('chat.card.you_follow'));
    else if (followsYou) statusText = hosIcon('eye', 14) + ' ' + esc(i18n.t('chat.card.follows_you'));
    html += '<div style="margin-top:var(--space-md);padding-top:var(--space-md);border-top:1px solid var(--border);">';
    if (statusText) html += '<div style="font-size:0.75rem;color:var(--text-muted);margin-bottom:var(--space-sm);">' + statusText + '</div>';
    html += '<div style="display:flex;gap:var(--space-md);flex-wrap:wrap">';
    // Add (a stranger: the contact request), Follow back or Unfollow, and a friend's Invite
    // (chat-people.js; the card's Follow sent frames the relay stopped reading on 2026-08-24).
    if (typeof hosPeople !== 'undefined') html += hosPeople.followHtml(publicKey, name);
    html += '<button id="profile-endorse-btn" style="background:var(--bg-input);color:var(--text);border:1px solid var(--border);border-radius:var(--radius);padding:var(--space-sm) var(--space-xl);font-size:0.78rem;cursor:pointer;" title="' + esc(i18n.t('chat.card.endorse_hint')) + '">🏅 ' + esc(i18n.t('chat.card.endorse')) + '</button>';
    html += '</div></div>';
  }

  // Your settings for <name> (per-person controls), below the person's actions.
  html += personControlsHtml(name, publicKey);

  document.getElementById('view-profile-content').innerHTML = html;
  wirePersonControls(name, publicKey);
  // Attach click handler via DOM API (not inline onclick).
  if (publicKey) {
    const pkEl = document.getElementById('profile-pk-copy');
    if (pkEl) {
      pkEl.addEventListener('click', () => {
        navigator.clipboard.writeText(publicKey).then(() => addSystemMessage(i18n.t('chat.card.key_copied')));
      });
    }
  }
  // Add, Follow back, Unfollow and Invite (chat-people.js): the request goes only on Add's tap.
  if (publicKey && publicKey !== myKey && typeof hosPeople !== 'undefined') hosPeople.wireCard(publicKey, name);
  // Endorse skill button, prompts for skill ID + level, then sends request to the peer
  if (publicKey && publicKey !== myKey) {
    const endorseBtn = document.getElementById('profile-endorse-btn');
    if (endorseBtn) {
      endorseBtn.addEventListener('click', () => {
        const skillId = prompt(i18n.t('chat.card.endorse_ask', { name }));
        if (!skillId || !skillId.trim()) return;
        const levelStr = prompt(i18n.t('chat.card.endorse_level', { skill: skillId }), '1');
        const level = parseInt(levelStr, 10) || 1;
        if (typeof requestSkillEndorsement === 'function') {
          requestSkillEndorsement(name, skillId.trim(), level);
        }
      });
    }
  }
  // Funding section, shown only on server owner's profile card
  if (publicKey) {
    fetch('/api/server-info').then(function(r) { return r.json(); }).then(function(info) {
      if (!info.owner_key || info.owner_key !== publicKey || !info.funding || !info.funding.enabled) return;
      var funding = info.funding;
      var sources = funding.sources || [];
      var fhtml = '<div id="profile-funding-section" style="margin-top:var(--space-md);padding-top:var(--space-md);border-top:1px solid var(--border);">';
      fhtml += '<div style="font-size:0.72rem;font-weight:700;color:var(--text-muted);text-transform:uppercase;letter-spacing:0.1em;margin-bottom:var(--space-sm);">' + esc(i18n.t('chat.card.funding')) + '</div>';
      for (var i = 0; i < sources.length; i++) {
        var src = sources[i];
        fhtml += '<div style="display:flex;align-items:center;justify-content:space-between;gap:var(--space-md);padding:var(--space-xs) 0;font-size:0.8rem;">';
        if (src.type === 'github_sponsors' && src.url) {
          fhtml += '<span style="color:var(--text);">\uD83D\uDC9C ' + esc(src.label || 'GitHub Sponsors') + '</span>';
          fhtml += '<a href="' + esc(src.url) + '" target="_blank" rel="noopener" style="color:var(--accent);font-size:0.72rem;text-decoration:none;">' + esc(i18n.t('chat.card.sponsor')) + ' \u2192</a>';
        } else if (src.address) {
          var shortAddr = src.address.length > 12 ? src.address.substring(0, 4) + '...' + src.address.substring(src.address.length - 4) : src.address;
          var icon = src.type === 'solana' ? '\u25CE' : src.type === 'bitcoin' ? '\u20BF' : '\uD83D\uDCB0';
          fhtml += '<span style="color:var(--text);">' + icon + ' ' + esc(src.label || src.type) + ': <span style="font-family:monospace;font-size:0.72rem;">' + esc(shortAddr) + '</span></span>';
          fhtml += '<button class="profile-funding-copy" data-addr="' + esc(src.address) + '" style="background:none;border:1px solid var(--border);border-radius:var(--radius);padding:2px 6px;font-size:0.68rem;color:var(--text-muted);cursor:pointer;">' + esc(i18n.t('common.copy')) + '</button>';
        }
        fhtml += '</div>';
      }
      fhtml += '<a href="/donate" style="font-size:0.72rem;color:var(--accent);text-decoration:none;margin-top:var(--space-sm);display:inline-block;">' + esc(i18n.t('chat.card.funding_page')) + ' \u2192</a>';
      fhtml += '</div>';
      var contentEl = document.getElementById('view-profile-content');
      if (contentEl) {
        contentEl.insertAdjacentHTML('beforeend', fhtml);
        // Attach copy handlers
        var copyBtns = contentEl.querySelectorAll('.profile-funding-copy');
        for (var j = 0; j < copyBtns.length; j++) {
          (function(btn) {
            btn.addEventListener('click', function() {
              navigator.clipboard.writeText(btn.getAttribute('data-addr')).then(function() {
                btn.textContent = i18n.t('donate.copied');
                setTimeout(function() { btn.textContent = i18n.t('common.copy'); }, 2000);
              });
            });
          })(copyBtns[j]);
        }
      }
    }).catch(function() { /* server-info unavailable, skip funding section */ });
  }

  if (window.hosEmoji) hosEmoji.parse(document.getElementById('view-profile-content'));
  document.getElementById('view-profile-overlay').classList.add('open');
}

// ── Your settings for <name>: the per-person controls (2026-11-03) ──
// docs/design/per-person-controls.md, section 4; the desktop's twin is
// src/gui/pages/chat/person_controls.rs. One plain section on another person's
// card: Notifications from them (THE rule's from_level), Calls and messages come
// through quiet hours (the always-allow list, chat-notify.js), Files from them
// (/shared/person-controls.js fileVerdict, read by chat-dms.js and
// chat-file-transfer.js), a friend's Message, Call and Trade ticks (chat-social.js
// setFriendTick, which asks the protected setup's PIN), and their conversation's
// mute while one holds. Every word by key, every control with its hint. Kept in
// this browser (hos_person_controls); never told to any server.

function personControlsStorage() {
  try { return window.localStorage; } catch (e) { return null; }
}

function personControlsT(key, vars) {
  return window.i18n && typeof i18n.t === 'function' ? i18n.t(key, vars) : key;
}

/** A control's hint attributes, as the website's hint scanner reads them. */
function personControlsTip(key) {
  return ` data-i18n-tip="${key}" data-tip-desc="${esc(personControlsT(key))}"`;
}

/** The section's markup for `publicKey` shown as `name`; '' for myself, a bot, or no module. */
function personControlsHtml(name, publicKey) {
  if (!publicKey || publicKey === myKey || publicKey.startsWith('bot_') || !window.HosPersonControls) return '';
  const T = personControlsT;
  const tip = personControlsTip;
  const P = window.HosPersonControls;
  const c = P.get(personControlsStorage(), myKey, publicKey);
  const levels = (window.HosNotifyRules && HosNotifyRules.file().person_levels) || [];
  const caption = (key) => `<div class="person-controls-caption" style="font-size:0.72rem;color:var(--text-muted);margin-top:var(--space-sm);">${esc(T(key, { name }))}</div>`;
  const note = (words) => `<div class="person-controls-note" style="font-size:0.72rem;color:var(--text-muted);margin-top:var(--space-xs);">${esc(words)}</div>`;
  const box = 'width:100%;box-sizing:border-box;background:var(--bg-input);color:var(--text);border:1px solid var(--border);border-radius:var(--radius);padding:var(--space-xs) var(--space-sm);font-size:0.8rem;';
  const tick = (id, key, hintKey, on) => `<label style="display:inline-flex;align-items:center;gap:var(--space-xs);margin:var(--space-xs) var(--space-md) 0 0;font-size:0.8rem;color:var(--text);cursor:pointer;"><input type="checkbox" data-pc="${id}"${on ? ' checked' : ''} data-i18n-tip="${hintKey}" data-tip-desc="${esc(T(hintKey))}"> <span>${esc(T(key))}</span></label>`;
  let h = `<div id="person-controls" style="margin-top:var(--space-md);padding-top:var(--space-md);border-top:1px solid var(--border);">`;
  h += `<div class="person-controls-heading"${tip('person.heading_hint')} style="font-size:0.75rem;font-weight:700;color:var(--text-muted);">${esc(T('person.heading', { name }))}</div>`;
  // Notifications from them.
  h += caption('person.notices');
  h += `<select data-pc="notices" aria-label="${esc(T('person.notices', { name }))}" data-i18n-tip="person.notices_hint" data-tip-desc="${esc(T('person.notices_hint'))}" style="${box}">`;
  for (const l of levels) h += `<option value="${esc(l.id)}"${l.id === c.notices ? ' selected' : ''}>${esc(T(l.label))}</option>`;
  h += '</select>';
  // Calls and messages through quiet hours: the always-allow list.
  const allowed = !!(window.HosChatNotify && HosChatNotify.allowed(publicKey));
  h += `<div style="margin-top:var(--space-xs);">${tick('quiet', 'person.quiet_allow', 'person.quiet_allow_hint', allowed)}</div>`;
  if (c.notices === 'nothing') h += note(T('person.quiet_allow_nothing'));
  // Files from them.
  h += caption('person.files');
  h += `<select data-pc="files" aria-label="${esc(T('person.files', { name }))}" data-i18n-tip="person.files_hint" data-tip-desc="${esc(T('person.files_hint'))}" style="${box}">`;
  for (const id of P.FILES) h += `<option value="${id}"${id === c.files ? ' selected' : ''}>${esc(T('person.files_' + id))}</option>`;
  h += '</select>';
  if (c.files === 'up_to') {
    h += `<div style="display:flex;align-items:center;gap:var(--space-sm);margin-top:var(--space-xs);"><input type="number" data-pc="mb" aria-label="${esc(T('person.files_mb_hint'))}" min="${P.MB_MIN}" max="${P.MB_MAX}" step="1" value="${P.mb(c)}" data-i18n-tip="person.files_mb_hint" data-tip-desc="${esc(T('person.files_mb_hint'))}" style="${box}width:6rem;"><span style="font-size:0.8rem;color:var(--text-muted);">${esc(T('person.files_mb_unit'))}</span></div>`;
  }
  if (c.files !== 'mine') h += note(T('person.files_' + c.files + '_hint'));
  // What a friend may do: their pass's ticks (10c-ii); anyone else, the line saying what applies.
  const store = (window.hosDmStore && hosDmStore.ready) ? hosDmStore : null;
  const friend = !!(store && typeof store.passFriends === 'function' && store.passFriends().includes(publicKey));
  if (friend && typeof friendTicks === 'function') {
    const ticks = friendTicks(publicKey);
    h += caption('person.may');
    h += `<div style="margin-top:var(--space-xs);">${tick('may-message', 'person.may_message', 'person.may_message_hint', !!ticks.message)}${tick('may-call', 'person.may_call', 'person.may_call_hint', !!ticks.call)}${tick('may-trade', 'person.may_trade', 'person.may_trade_hint', !!ticks.trade)}</div>`;
    h += note(T('person.may_note'));
  } else {
    h += note(T('person.not_friend'));
  }
  // Their conversation's mute, while one holds.
  const until = window.HosChatNotify && typeof HosChatNotify.personMuted === 'function' ? HosChatNotify.personMuted('dm:' + publicKey) : null;
  if (until !== null && until !== undefined) {
    h += `<div style="display:flex;flex-wrap:wrap;align-items:center;gap:var(--space-sm);margin-top:var(--space-sm);font-size:0.75rem;color:var(--text-muted);"><span>${esc(T('notifications.muted_notice', { until: HosChatNotify.untilWords(until) }))}</span>`
      + `<button type="button" data-pc="unmute" data-i18n-tip="notifications.unmute_hint" data-tip-desc="${esc(T('notifications.unmute_hint'))}" style="background:none;border:1px solid var(--border);border-radius:var(--radius);padding:2px 8px;font-size:0.72rem;color:var(--text);cursor:pointer;">${esc(T('notifications.unmute_person'))}</button></div>`;
  }
  h += note(T('person.kept_here'));
  h += '</div>';
  return h;
}

/** Wire the section drawn by personControlsHtml; each change redraws it. */
function wirePersonControls(name, publicKey) {
  const root = document.getElementById('person-controls');
  if (!root || !window.HosPersonControls) return;
  const P = window.HosPersonControls;
  const redraw = () => {
    const el = document.getElementById('person-controls');
    if (!el) return;
    el.outerHTML = personControlsHtml(name, publicKey);
    wirePersonControls(name, publicKey);
  };
  const keep = (patch) => {
    const storage = personControlsStorage();
    P.set(storage, myKey, publicKey, Object.assign(P.get(storage, myKey, publicKey), patch));
    redraw();
  };
  const on = (id, ev, fn) => {
    const el = root.querySelector(`[data-pc="${id}"]`);
    if (el) el.addEventListener(ev, fn);
  };
  on('notices', 'change', (e) => keep({ notices: e.target.value }));
  on('files', 'change', (e) => keep({ files: e.target.value }));
  on('mb', 'change', (e) => keep({ files_mb: parseInt(e.target.value, 10) || P.MB_DEFAULT }));
  on('quiet', 'change', (e) => {
    if (window.HosChatNotify) HosChatNotify.setAllowed(publicKey, e.target.checked, name);
    redraw();
  });
  for (const kind of ['message', 'call', 'trade']) {
    on('may-' + kind, 'change', async (e) => {
      if (typeof setFriendTick === 'function') await setFriendTick(publicKey, kind, e.target.checked).catch(() => false);
      redraw();
    });
  }
  on('unmute', 'click', () => {
    if (window.HosChatNotify) HosChatNotify.setPersonMute(publicKey, null);
    redraw();
  });
}

function closeViewProfileModal(e) {
  if (e.target === document.getElementById('view-profile-overlay')) {
    closeViewProfileOverlay();
  }
}
function closeViewProfileOverlay() {
  document.getElementById('view-profile-overlay').classList.remove('open');
  pendingProfileView = null;
}

// (The block list moved to chat-privacy.js in step C, 2026-10-09: it is a list
// of identity keys kept in the encrypted local store and synced between my
// devices, replacing the old list of names in localStorage outright.)

// ── Recovery Phrase (BIP39) UI ──
// Goal: let users back up and restore their Ed25519 identity using a standard
// 24-word BIP39 mnemonic, writeable on paper, hardware-wallet compatible.

/**
 * Open a modal showing the identity as a 24-word BIP39 mnemonic.
 * Words are derived deterministically from the 32-byte identity seed via
 * SHA-256 checksum → 264 bits → 24×11-bit word indices.
 * The user can copy the phrase or write it on paper for offline recovery.
 */
async function openSeedPhraseModal() {
  // The protected setup (step G, docs/design/blocking-and-safe-mode.md 10h):
  // while it is on, the PIN first, because whoever has these words can set a
  // new PIN through "Forgot the PIN?". Every way here goes through this line:
  // the Seed button and /recovery (confirmRevealSeedPhrase), the onboarding
  // launch pad, and Safety's Show the recovery phrase.
  if (!protectedTake('show_phrase')) return protectedAskThen('show_phrase', () => openSeedPhraseModal());
  let mnemonic;
  try {
    mnemonic = await generateMnemonic();
  } catch (e) {
    addSystemMessage(i18n.t('identity.phrase.unavailable_why', { error: e.message }));
    return;
  }
  if (!mnemonic) {
    addSystemMessage(i18n.t('identity.unlock.needed'));
    return;
  }

  const words = mnemonic.trim().split(/\s+/);
  const overlay = document.createElement('div');
  overlay.id = 'seed-phrase-overlay';
  overlay.style.cssText = 'position:fixed;inset:0;background:rgba(0,0,0,.85);z-index:var(--z-shade);display:flex;align-items:center;justify-content:center;padding:var(--space-xl);box-sizing:border-box;';

  overlay.innerHTML = `
    <div style="background:var(--bg-secondary);border:1px solid var(--border);border-radius:var(--radius-lg);padding:var(--space-2xl);width:100%;max-width:600px;font-family:'Segoe UI',system-ui,sans-serif;color:var(--text);max-height:90vh;overflow-y:auto">
      <h2 style="font-size:1rem;font-weight:700;color:var(--accent);margin:0 0 var(--space-sm)">🔑 ${esc(i18n.t('identity.phrase.title'))}</h2>
      <p style="font-size:.76rem;color:var(--text-muted);line-height:1.5;margin:0 0 var(--space-xl)">
        ${wordsWithMarkup(i18n.t('identity.phrase.intro'), { are: `<em>${esc(i18n.t('identity.phrase.intro_are'))}</em>`, never: `<strong style="color:var(--danger)">${esc(i18n.t('identity.phrase.intro_never'))}</strong>` })}
      </p>

      <!-- The words go here covered, until Show the words (/shared/phrase-cover.js). -->
      <div id="sp-phrase-cover" style="margin-bottom:var(--space-xl)"></div>

      <p style="font-size:.7rem;color:var(--text-muted);margin:0 0 var(--space-lg)">${esc(i18n.t('identity.phrase.pick'))}</p>

      <div style="display:grid;gap:var(--space-md);margin-bottom:var(--space-xl)">
        <!-- Paper -->
        <div style="background:var(--bg);border:1px solid var(--border);border-radius:var(--radius);padding:var(--space-lg) var(--space-xl);display:flex;align-items:center;justify-content:space-between;gap:var(--space-lg);flex-wrap:wrap">
          <div>
            <p style="font-size:.8rem;color:var(--text);font-weight:600;margin:0 0 var(--space-xs)">📝 ${esc(i18n.t('identity.phrase.paper'))}</p>
            <p style="font-size:.72rem;color:var(--text-muted);margin:0">${esc(i18n.t('identity.phrase.paper_note'))}</p>
          </div>
          <div style="display:flex;align-items:center;gap:var(--space-md)">
            <button id="sp-copy-btn" style="background:none;border:1px solid var(--border);color:var(--text-muted);border-radius:var(--radius);padding:var(--space-sm) var(--space-xl);font-size:.75rem;cursor:pointer">${hosIcon('copy', 14)} ${esc(i18n.t('common.copy'))}</button>
            <span id="sp-copy-msg" style="font-size:.68rem;color:var(--success)"></span>
          </div>
        </div>

        <!-- Encrypted file -->
        <div style="background:var(--bg);border:1px solid var(--border);border-radius:var(--radius);padding:var(--space-lg) var(--space-xl)">
          <p style="font-size:.8rem;color:var(--text);font-weight:600;margin:0 0 var(--space-xs)">${hosIcon('save', 14)} ${esc(i18n.t('identity.phrase.file'))}</p>
          <p style="font-size:.72rem;color:var(--text-muted);margin:0 0 var(--space-md)">${esc(i18n.t('identity.phrase.file_note'))}</p>
          <div style="display:flex;gap:var(--space-md);align-items:center;flex-wrap:wrap">
            <input id="sp-enc-pass" type="password" placeholder="${esc(i18n.t('identity.phrase.file_passphrase'))}" autocomplete="new-password"
              style="flex:1;min-width:150px;background:var(--bg-input);border:1px solid var(--border);border-radius:var(--radius);padding:var(--space-sm) var(--space-lg);color:var(--text);font-size:.76rem;outline:none">
            <button id="sp-enc-btn" style="background:none;border:1px solid var(--border);color:var(--text-muted);border-radius:var(--radius);padding:var(--space-sm) var(--space-xl);font-size:.75rem;cursor:pointer;white-space:nowrap">${hosIcon('save', 14)} ${esc(i18n.t('nav.download'))}</button>
          </div>
          <span id="sp-enc-msg" style="font-size:.7rem;color:var(--success);display:block;margin-top:var(--space-sm);min-height:1em"></span>
        </div>

        <!-- Password manager -->
        <div style="background:var(--bg);border:1px solid var(--border);border-radius:var(--radius);padding:var(--space-lg) var(--space-xl);display:flex;align-items:center;justify-content:space-between;gap:var(--space-lg);flex-wrap:wrap">
          <div>
            <p style="font-size:.8rem;color:var(--text);font-weight:600;margin:0 0 var(--space-xs)">🔐 ${esc(i18n.t('identity.phrase.manager'))}</p>
            <p style="font-size:.72rem;color:var(--text-muted);margin:0">${wordsWithMarkup(i18n.t('identity.phrase.manager_note'), { first: '<strong translate="no" style="color:var(--text-muted)">Bitwarden</strong>', second: '<strong translate="no" style="color:var(--text-muted)">1Password</strong>' })}</p>
          </div>
          <div style="display:flex;align-items:center;gap:var(--space-md);flex-shrink:0">
            <button id="sp-pm-btn" style="background:none;border:1px solid var(--border);color:var(--text-muted);border-radius:var(--radius);padding:var(--space-sm) var(--space-xl);font-size:.75rem;cursor:pointer">${hosIcon('copy', 14)} ${esc(i18n.t('common.copy'))}</button>
            <span id="sp-pm-msg" style="font-size:.68rem;color:var(--success)"></span>
          </div>
        </div>
      </div>

      <p style="font-size:.66rem;color:var(--text-muted);margin:0 0 var(--space-xl)">
        ${wordsWithMarkup(i18n.t('identity.phrase.identity'), { key: `<code style="color:var(--text-muted)">${(window.myIdentity && myIdentity.publicKeyHex || '').slice(0,20)}…</code>` })}
      </p>
      <div style="display:flex;justify-content:flex-end">
        <button ${hosOn.attr('click', `hosOn.byId('seed-phrase-overlay').remove()`)}
          style="background:var(--accent);color:#000;border:none;border-radius:var(--radius);padding:var(--space-md) var(--space-md);font-size:.82rem;font-weight:700;cursor:pointer">${esc(i18n.t('chat.modals.done'))}</button>
      </div>
    </div>
  `;
  document.body.appendChild(overlay);
  overlay.addEventListener('click', e => { if (e.target === overlay) overlay.remove(); });
  // The words, covered until Show the words (/shared/phrase-cover.js, 2026-10-16). The two Copy
  // buttons are there only while the words are shown (BUG-214): a stray click on covered words
  // must not put them on the clipboard, which the cover's hold exists to prevent.
  const copyBtns = ['#sp-copy-btn', '#sp-pm-btn'].map((sel) => overlay.querySelector(sel)).filter(Boolean);
  const showCopy = (shown) => copyBtns.forEach((b) => { b.style.display = shown ? '' : 'none'; });
  showCopy(false);
  const phraseCover = window.HosPhraseCover
    ? window.HosPhraseCover.words(overlay.querySelector('#sp-phrase-cover'), words.join(' '), { onChange: showCopy })
    : null;
  const wordsShown = () => !!(phraseCover && phraseCover.isShown());

  // Wire copy buttons and encrypted download
  const _mn = mnemonic;
  overlay.querySelector('#sp-copy-btn').addEventListener('click', () => {
    if (!wordsShown()) return;
    navigator.clipboard.writeText(_mn).then(() => {
      overlay.querySelector('#sp-copy-msg').textContent = i18n.t('identity.phrase.copied');
      overlay.querySelector('#sp-copy-btn').textContent = i18n.t('donate.copied');
    }).catch(() => { overlay.querySelector('#sp-copy-msg').textContent = i18n.t('identity.phrase.copy_failed'); });
  });

  overlay.querySelector('#sp-pm-btn').addEventListener('click', () => {
    if (!wordsShown()) return;
    navigator.clipboard.writeText(_mn).then(() => {
      overlay.querySelector('#sp-pm-msg').textContent = i18n.t('identity.phrase.copied_manager');
      overlay.querySelector('#sp-pm-btn').textContent = i18n.t('donate.copied');
    }).catch(() => { overlay.querySelector('#sp-pm-msg').textContent = i18n.t('identity.phrase.copy_failed'); });
  });

  overlay.querySelector('#sp-enc-btn').addEventListener('click', async () => {
    const pass = overlay.querySelector('#sp-enc-pass').value.trim();
    const encMsg = overlay.querySelector('#sp-enc-msg');
    const encBtn = overlay.querySelector('#sp-enc-btn');
    if (pass.length < 8) { encMsg.innerHTML = '<span style="color:var(--danger)">' + esc(i18n.t('identity.backup.passphrase_short')) + '</span>'; return; }
    encBtn.disabled = true; encBtn.textContent = i18n.t('identity.backup.encrypting'); encMsg.textContent = '';
    try {
      await downloadEncryptedMnemonic(_mn, pass);
      encMsg.textContent = i18n.t('identity.phrase.file_downloaded');
      encBtn.textContent = i18n.t('identity.phrase.file_downloaded_button');
    } catch(e) {
      encMsg.innerHTML = `<span style="color:var(--danger)">${esc(e.message)}</span>`;
      encBtn.disabled = false; encBtn.innerHTML = hosIcon('save', 14) + ' ' + esc(i18n.t('nav.download'));
    }
  });
}

/**
 * Open the restore-from-mnemonic modal.
 * User pastes or types their 24 BIP39 words; on submit calls
 * restoreIdentityFromMnemonic() which validates the checksum, rebuilds the
 * Ed25519 keypair, stores it, then reloads to reconnect as the restored identity.
 */
function openRestoreFromMnemonicModal() {
  const overlay = document.createElement('div');
  overlay.id = 'restore-mnemonic-overlay';
  overlay.style.cssText = 'position:fixed;inset:0;background:rgba(0,0,0,.85);z-index:var(--z-shade);display:flex;align-items:center;justify-content:center;padding:var(--space-xl);box-sizing:border-box;';

  const fileNote = wordsAround(i18n.t('identity.restore.phrase_file_note'), 'file');
  overlay.innerHTML = `
    <div style="background:var(--bg-secondary);border:1px solid var(--border);border-radius:var(--radius-lg);padding:var(--space-2xl);width:100%;max-width:540px;font-family:'Segoe UI',system-ui,sans-serif;color:var(--text);max-height:90vh;overflow-y:auto">
      <h2 style="font-size:1rem;font-weight:700;color:var(--accent);margin:0 0 var(--space-sm)">🔑 ${esc(i18n.t('settings.account.restore_open'))}</h2>
      <p style="font-size:.78rem;color:var(--text-muted);line-height:1.5;margin:0 0 var(--space-xl)">
        ${myIdentity && myIdentity.canSign ? '<strong style="color:var(--danger)">' + esc(i18n.t('identity.restore.replaces_forever')) + '</strong>' : esc(i18n.t('identity.restore.two_methods'))}
      </p>

      <!-- Tab: type words -->
      <div style="border:1px solid var(--border);border-radius:var(--radius);padding:var(--space-xl) var(--space-xs);margin-bottom:var(--space-lg)">
        <p style="font-size:.82rem;color:var(--text);font-weight:600;margin:0 0 var(--space-md)">✍️ ${esc(i18n.t('identity.restore.type_words'))}</p>
        <textarea id="rm-words" rows="3" placeholder="${esc(i18n.t('identity.restore.phrase_placeholder'))}" autocomplete="off" autocorrect="off" autocapitalize="off" spellcheck="false"
          style="width:100%;background:var(--bg);border:1px solid var(--border);border-radius:var(--radius);padding:var(--space-md) var(--space-lg);color:var(--text);font-size:.85rem;font-family:'Courier New',monospace;resize:vertical;outline:none;box-sizing:border-box;line-height:1.6"></textarea>
        <div id="rm-word-count" style="font-size:.7rem;color:var(--text-muted);margin:var(--space-sm) 0 0">${esc(i18n.t('identity.restore.words_typed', { count: 0, total: 24 }))}</div>
      </div>

      <!-- Tab: decrypt encrypted file -->
      <div style="border:1px solid var(--border);border-radius:var(--radius);padding:var(--space-xl) var(--space-xs);margin-bottom:var(--space-xl)">
        <p style="font-size:.82rem;color:var(--text);font-weight:600;margin:0 0 var(--space-sm)">${hosIcon('save', 14)} ${esc(i18n.t('identity.restore.phrase_file'))}</p>
        <p style="font-size:.72rem;color:var(--text-muted);margin:0 0 var(--space-md)">${esc(fileNote[0])}<code>humanity-phrase-backup.json</code>${esc(fileNote[1])}</p>
        <div style="display:flex;gap:var(--space-md);align-items:center;flex-wrap:wrap">
          <input id="rm-file" type="file" accept=".json,application/json"
            style="flex:1;min-width:120px;background:var(--bg);border:1px solid var(--border);border-radius:var(--radius);padding:var(--space-sm) var(--space-md);color:var(--text-muted);font-size:.74rem;cursor:pointer">
          <input id="rm-file-pass" type="password" placeholder="${esc(i18n.t('identity.restore.passphrase_box'))}" autocomplete="current-password"
            style="flex:1;min-width:110px;background:var(--bg);border:1px solid var(--border);border-radius:var(--radius);padding:var(--space-sm) var(--space-lg);color:var(--text);font-size:.76rem;outline:none">
          <button id="rm-file-btn"
            style="background:none;border:1px solid var(--border);color:var(--text-muted);border-radius:var(--radius);padding:var(--space-sm) var(--space-xl);font-size:.74rem;cursor:pointer;white-space:nowrap">${esc(i18n.t('identity.restore.phrase_file_button'))}</button>
        </div>
        <div id="rm-file-msg" style="font-size:.7rem;color:var(--success);min-height:1em;margin-top:var(--space-sm)"></div>
      </div>

      <div id="rm-msg" style="font-size:.75rem;min-height:1.2em;margin-bottom:var(--space-lg)"></div>
      <div style="display:flex;gap:var(--space-lg);justify-content:flex-end">
        <button ${hosOn.attr('click', `hosOn.byId('restore-mnemonic-overlay').remove()`)}
          style="background:none;border:1px solid var(--border);color:var(--text-muted);border-radius:var(--radius);padding:var(--space-md) var(--space-xs);font-size:.82rem;cursor:pointer">${esc(i18n.t('common.cancel'))}</button>
        <button id="rm-btn" ${hosOn.attr('click', `doRestoreFromMnemonic()`)}
          style="background:var(--accent);color:#000;border:none;border-radius:var(--radius);padding:var(--space-md) var(--space-xs);font-size:.82rem;font-weight:700;cursor:pointer">${esc(i18n.t('identity.restore.restore_button'))}</button>
      </div>
    </div>
  `;
  document.body.appendChild(overlay);
  overlay.addEventListener('click', e => { if (e.target === overlay) overlay.remove(); });

  const ta = document.getElementById('rm-words');
  const counter = document.getElementById('rm-word-count');
  ta.addEventListener('input', () => {
    const count = ta.value.trim().split(/\s+/).filter(Boolean).length;
    counter.textContent = i18n.t('identity.restore.words_typed', { count, total: 24 });
    counter.style.color = count === 24 ? 'var(--success)' : 'var(--text-muted)';
  });
  ta.focus();

  // Wire the encrypted-file decrypt button, decrypts and fills the textarea.
  document.getElementById('rm-file-btn').addEventListener('click', async () => {
    const fileInput = document.getElementById('rm-file');
    const pass      = document.getElementById('rm-file-pass').value;
    const fileMsg   = document.getElementById('rm-file-msg');
    if (!fileInput.files.length) { fileMsg.innerHTML = '<span style="color:var(--danger)">' + esc(i18n.t('identity.restore.select_file')) + '</span>'; return; }
    if (!pass) { fileMsg.innerHTML = '<span style="color:var(--danger)">' + esc(i18n.t('identity.restore.enter_passphrase')) + '</span>'; return; }
    try {
      const text   = await fileInput.files[0].text();
      const blob   = JSON.parse(text);
      const words  = await decryptMnemonic(blob, pass);
      ta.value = words;
      ta.dispatchEvent(new Event('input'));
      fileMsg.textContent = i18n.t('identity.restore.words_decrypted');
    } catch(e) {
      fileMsg.innerHTML = `<span style="color:var(--danger)">⚠ ${esc(e.message)}</span>`;
    }
  });
}

async function doRestoreFromMnemonic() {
  const ta  = document.getElementById('rm-words');
  const msg = document.getElementById('rm-msg');
  const btn = document.getElementById('rm-btn');
  const mnemonic = ta.value.trim().toLowerCase().replace(/\s+/g, ' ');

  const wordCount = mnemonic.split(' ').filter(Boolean).length;
  if (wordCount !== 24) {
    msg.innerHTML = `<span style="color:var(--danger)">${esc(i18n.t('identity.restore.word_count', { total: 24, count: wordCount }))}</span>`;
    return;
  }

  btn.disabled = true; btn.textContent = i18n.t('identity.restore.restoring'); msg.innerHTML = '';

  try {
    const identity = await restoreIdentityFromMnemonic(mnemonic);
    msg.innerHTML = `<span style="color:var(--success)">${wordsWithMarkup(i18n.t('identity.restore.restored'), { key: `<code>${identity.publicKeyHex.slice(0,16)}…</code>` })}<br>${esc(i18n.t('identity.restore.reloading_in'))}</span>`;
    setTimeout(() => location.reload(), 2000);
  } catch (e) {
    msg.innerHTML = `<span style="color:var(--danger)">⚠ ${esc(e.message)}</span>`;
    btn.disabled = false; btn.textContent = i18n.t('identity.restore.restore_button');
  }
}

/**
 * Confirm-then-reveal wrapper for the recovery phrase.
 *
 * openSeedPhraseModal() paints all 24 words the instant it opens, which is the
 * last thing you want from a stray click while screen-sharing or streaming. The
 * permanent entry points (the Account & Identity menu button and the /recovery
 * command) therefore route through this guard. Onboarding step 4 still calls the
 * modal directly, because there the user is deliberately in a set-up-my-backups
 * flow and has just been told what the words are for.
 *
 * No key material is touched here. This asks, then delegates.
 */
async function confirmRevealSeedPhrase() {
  if (!await holdConfirm(
    i18n.t('identity.phrase.confirm_reveal'),
    { seconds: 5 }
  )) return;
  openSeedPhraseModal();
}

// ── Identity Backup / Restore UI ──
// Goal: give users a secure, frictionless way to protect and recover their
// cryptographic identity from loss of device or browser data clear.

/**
 * Open the encrypted backup modal. Prompts user for a passphrase then downloads
 * an AES-256-GCM encrypted identity backup file they can store anywhere.
 */
function openEncryptedBackupModal() {
  // The protected setup (10h): the file holds the identity the recovery phrase
  // comes from, so while it is on, the PIN first (as for the phrase itself).
  if (!protectedTake('show_phrase')) { protectedAskThen('show_phrase', () => openEncryptedBackupModal()); return; }
  const overlay = document.createElement('div');
  overlay.id = 'encrypted-backup-overlay';
  overlay.style.cssText = `
    position:fixed;inset:0;background:rgba(0,0,0,.75);z-index:var(--z-shade);
    display:flex;align-items:center;justify-content:center;
  `;
  const intro = wordsAround(i18n.t('identity.backup.intro'), 'separate');
  overlay.innerHTML = `
    <div style="background:var(--bg-secondary);border:1px solid var(--border);border-radius:var(--radius-lg);padding:var(--space-2xl);width:100%;max-width:480px;font-family:'Segoe UI',system-ui,sans-serif;color:var(--text)">
      <h2 style="font-size:1rem;font-weight:700;color:var(--accent);margin-bottom:var(--space-md)">${hosIcon('lock', 14)} ${esc(i18n.t('identity.backup.title'))}</h2>
      <p style="font-size:.82rem;color:var(--text-muted);line-height:1.6;margin-bottom:var(--space-2xl)">
        ${esc(intro[0])}<strong style="color:var(--text)">${esc(i18n.t('identity.backup.intro_separate'))}</strong>${esc(intro[1])}
      </p>
      <div style="margin-bottom:var(--space-xl)">
        <label style="display:block;font-size:.72rem;font-weight:600;color:var(--text-muted);text-transform:uppercase;letter-spacing:.05em;margin-bottom:var(--space-sm)">${esc(i18n.t('identity.restore.passphrase'))}</label>
        <input id="eb-passphrase" type="password" placeholder="${esc(i18n.t('identity.backup.passphrase_min'))}" autocomplete="new-password"
          style="width:100%;background:var(--bg-input);border:1px solid var(--border);border-radius:var(--radius);padding:var(--space-md) var(--space-lg);color:var(--text);font-size:.85rem;outline:none">
      </div>
      <div style="margin-bottom:var(--space-2xl)">
        <label style="display:block;font-size:.72rem;font-weight:600;color:var(--text-muted);text-transform:uppercase;letter-spacing:.05em;margin-bottom:var(--space-sm)">${esc(i18n.t('identity.backup.passphrase_confirm'))}</label>
        <input id="eb-passphrase2" type="password" placeholder="${esc(i18n.t('identity.backup.passphrase_repeat'))}" autocomplete="new-password"
          style="width:100%;background:var(--bg-input);border:1px solid var(--border);border-radius:var(--radius);padding:var(--space-md) var(--space-lg);color:var(--text);font-size:.85rem;outline:none">
      </div>
      <div id="eb-msg" style="font-size:.75rem;margin-bottom:var(--space-xl)"></div>
      <div style="display:flex;gap:var(--space-lg);justify-content:flex-end">
        <button ${hosOn.attr('click', `this.closest('#encrypted-backup-overlay').remove()`)}
          style="background:none;border:1px solid var(--border);color:var(--text-muted);border-radius:var(--radius);padding:var(--space-md) var(--space-xs);font-size:.82rem;cursor:pointer">${esc(i18n.t('common.cancel'))}</button>
        <button id="eb-btn" ${hosOn.attr('click', `doEncryptedBackup()`)}
          style="background:var(--accent);color:#000;border:none;border-radius:var(--radius);padding:var(--space-md) var(--space-xs);font-size:.82rem;font-weight:700;cursor:pointer">${esc(i18n.t('identity.backup.download_button'))}</button>
      </div>
    </div>
  `;
  document.body.appendChild(overlay);
  overlay.addEventListener('click', e => { if (e.target === overlay) overlay.remove(); });
  document.getElementById('eb-passphrase').focus();
}

async function doEncryptedBackup() {
  const p1 = document.getElementById('eb-passphrase').value;
  const p2 = document.getElementById('eb-passphrase2').value;
  const msg = document.getElementById('eb-msg');

  if (p1.length < 8) { msg.innerHTML = '<span style="color:var(--danger)">' + esc(i18n.t('identity.backup.passphrase_short')) + '</span>'; return; }
  if (p1 !== p2)     { msg.innerHTML = '<span style="color:var(--danger)">' + esc(i18n.t('passphrase.no_match')) + '</span>'; return; }

  const btn = document.getElementById('eb-btn');
  btn.disabled = true; btn.textContent = i18n.t('identity.backup.encrypting');
  msg.innerHTML = '';

  try {
    await exportEncryptedIdentityBackup(p1);
    msg.innerHTML = '<span style="color:var(--success)">' + esc(i18n.t('identity.backup.downloaded')) + '</span>';
    btn.textContent = i18n.t('chat.modals.done');
    setTimeout(() => document.getElementById('encrypted-backup-overlay')?.remove(), 2500);
  } catch (e) {
    msg.innerHTML = `<span style="color:var(--danger)">${esc(i18n.t('identity.backup.error', { error: e.message }))}</span>`;
    btn.disabled = false; btn.textContent = i18n.t('identity.backup.download_button');
  }
}

/**
 * Open the restore identity modal. Accepts a file upload (plain or encrypted)
 * and optionally a passphrase for encrypted backups.
 */
function openRestoreIdentityModal() {
  const overlay = document.createElement('div');
  overlay.id = 'restore-identity-overlay';
  overlay.style.cssText = `
    position:fixed;inset:0;background:rgba(0,0,0,.75);z-index:var(--z-shade);
    display:flex;align-items:center;justify-content:center;
  `;
  const intro = wordsAround(i18n.t('identity.restore.file_intro'), 'warning');
  overlay.innerHTML = `
    <div style="background:var(--bg-secondary);border:1px solid var(--border);border-radius:var(--radius-lg);padding:var(--space-2xl);width:100%;max-width:480px;font-family:'Segoe UI',system-ui,sans-serif;color:var(--text)">
      <h2 style="font-size:1rem;font-weight:700;color:var(--accent);margin-bottom:var(--space-md)">${hosIcon('save', 14)} ${esc(i18n.t('identity.restore.restore_button'))}</h2>
      <p style="font-size:.82rem;color:var(--text-muted);line-height:1.6;margin-bottom:var(--space-2xl)">
        ${esc(intro[0])}<strong style="color:var(--danger)">${esc(i18n.t('identity.restore.file_replaces'))}</strong>${esc(intro[1])}
      </p>
      <div style="margin-bottom:var(--space-xl)">
        <label style="display:block;font-size:.72rem;font-weight:600;color:var(--text-muted);text-transform:uppercase;letter-spacing:.05em;margin-bottom:var(--space-sm)">${esc(i18n.t('identity.restore.file_box'))}</label>
        <input id="ri-file" type="file" accept=".json,application/json"
          style="width:100%;background:var(--bg-input);border:1px solid var(--border);border-radius:var(--radius);padding:var(--space-md) var(--space-lg);color:var(--text);font-size:.82rem;cursor:pointer">
      </div>
      <div style="margin-bottom:var(--space-2xl)">
        <label style="display:block;font-size:.72rem;font-weight:600;color:var(--text-muted);text-transform:uppercase;letter-spacing:.05em;margin-bottom:var(--space-sm)">${esc(i18n.t('identity.restore.passphrase_if'))}</label>
        <input id="ri-passphrase" type="password" placeholder="${esc(i18n.t('identity.restore.passphrase_blank'))}" autocomplete="current-password"
          style="width:100%;background:var(--bg-input);border:1px solid var(--border);border-radius:var(--radius);padding:var(--space-md) var(--space-lg);color:var(--text);font-size:.85rem;outline:none">
      </div>
      <div id="ri-msg" style="font-size:.75rem;margin-bottom:var(--space-xl)"></div>
      <div style="display:flex;gap:var(--space-lg);justify-content:flex-end">
        <button ${hosOn.attr('click', `this.closest('#restore-identity-overlay').remove()`)}
          style="background:none;border:1px solid var(--border);color:var(--text-muted);border-radius:var(--radius);padding:var(--space-md) var(--space-xs);font-size:.82rem;cursor:pointer">${esc(i18n.t('common.cancel'))}</button>
        <button id="ri-btn" ${hosOn.attr('click', `doRestoreIdentity()`)}
          style="background:var(--accent);color:#000;border:none;border-radius:var(--radius);padding:var(--space-md) var(--space-xs);font-size:.82rem;font-weight:700;cursor:pointer">${esc(i18n.t('identity.restore.restore_button'))}</button>
      </div>
    </div>
  `;
  document.body.appendChild(overlay);
  overlay.addEventListener('click', e => { if (e.target === overlay) overlay.remove(); });
}

// ── Link this device (2026-07-12): the TARGET side of moving your identity to
// a new device (phone). Presents every method with clear pros/cons, and -- the
// piece that was missing -- a real CAMERA QR SCANNER so the QR shown by
// "Link New Device" on another device can actually be scanned instead of
// pasting a huge JSON blob by hand. Web-derives the SAME key as native from the
// same seed, so a linked phone becomes your real identity (name + role + all). ──

/**
 * Open the phone camera and scan for a QR code. Hands the decoded string to
 * onResult once the camera is closed. Uses the browser's own BarcodeDetector
 * (Chrome and Samsung Internet on Android; desktop Chrome only on macOS and
 * ChromeOS; not Firefox or Safari: MDN's compatibility data, 2026-12-08,
 * docs/reference/research/2026-12-08-qr-scanning/); where it is missing, or the
 * camera is refused, the words say so and point at the paste path.
 *
 * `opts` (2026-12-08, the People list's Scan, chat-people.js): the i18n keys of
 * the words (`how`, `unsupported`, `denied`) and `check(text)`, which answers
 * null for a code to take, or the key of why not (the camera keeps reading and
 * the overlay says it). Without opts: the Link-this-device words.
 */
async function scanQrWithCamera(onResult, opts) {
  const o = Object.assign({ how: 'scan.web_how_account', unsupported: 'scan.web_unsupported_account', denied: 'scan.web_denied_account', check: null }, opts || {});
  const T = (k) => (window.i18n && window.i18n.t ? window.i18n.t(k) : k);
  const say = (k) => { if (typeof addNotice === 'function') addNotice(T(k), 'red', 10); else alert(T(k)); };
  if (!('BarcodeDetector' in window) || !navigator.mediaDevices) {
    say(o.unsupported);
    return;
  }
  let stream;
  try {
    stream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: 'environment' } });
  } catch (e) {
    say(o.denied);
    return;
  }
  const overlay = document.createElement('div');
  overlay.id = 'qr-scan-overlay';
  overlay.style.cssText = 'position:fixed;inset:0;background:#000;z-index:calc(var(--z-shade) + 2);display:flex;flex-direction:column;align-items:center;justify-content:center;'; // theme-exempt: the camera view for scanning a code is black in both themes
  overlay.innerHTML = `
    <video id="qr-scan-video" playsinline muted style="width:100%;max-width:480px;max-height:70vh;border-radius:var(--radius);object-fit:cover"></video>
    <p id="qr-scan-how" style="color:#fff;font-size:.85rem;margin:var(--space-lg);text-align:center"></p>
    <p id="qr-scan-wrong" hidden style="color:var(--warning);font-size:.85rem;margin:0 var(--space-lg) var(--space-lg);text-align:center"></p>
    <button id="qr-scan-cancel" style="background:var(--bg-secondary);border:1px solid var(--border);color:var(--text);border-radius:var(--radius);padding:var(--space-md) var(--space-2xl);font-size:.85rem;cursor:pointer">${esc(T('common.close'))}</button>`;
  document.body.appendChild(overlay);
  document.getElementById('qr-scan-how').textContent = T(o.how);
  document.getElementById('qr-scan-cancel').title = T('scan.close_hint');
  const video = document.getElementById('qr-scan-video');
  video.srcObject = stream;
  let done = false;
  const cleanup = () => { done = true; stream.getTracks().forEach(t => t.stop()); overlay.remove(); };
  document.getElementById('qr-scan-cancel').onclick = cleanup;
  try { await video.play(); } catch (e) {}
  const detector = new BarcodeDetector({ formats: ['qr_code'] });
  const tick = async () => {
    if (done) return;
    try {
      const codes = await detector.detect(video);
      if (codes && codes.length) {
        const raw = codes[0].rawValue;
        const why = o.check ? o.check(raw) : null;
        if (!why) { cleanup(); onResult(raw); return; }
        // Not a code this scan is for: say why and keep reading.
        const wrong = document.getElementById('qr-scan-wrong');
        wrong.textContent = T(why);
        wrong.hidden = false;
      }
    } catch (e) { /* transient decode error; keep trying */ }
    requestAnimationFrame(tick);
  };
  requestAnimationFrame(tick);
}

/**
 * Decode a device-link payload from EITHER the fragment-URL form
 * (https://.../chat/index.html#devicelink=<base64url(json)>, the current QR
 * format -- a URL so a system camera navigates instead of searching the seed)
 * OR raw JSON (pasted code / older QRs). Returns the parsed backup object.
 */
function decodeDeviceLinkPayload(str) {
  str = (str || '').trim();
  const m = str.match(/[#&]devicelink=([A-Za-z0-9\-_]+)/);
  if (m) {
    let b64 = m[1].replace(/-/g, '+').replace(/_/g, '/');
    while (b64.length % 4) b64 += '=';
    return JSON.parse(atob(b64));
  }
  return JSON.parse(str);
}

/** Import an identity from a scanned/pasted device-link string (URL or JSON). */
async function importIdentityFromLinkString(str) {
  let parsed;
  try { parsed = decodeDeviceLinkPayload(str); }
  catch (e) { alert(i18n.t('identity.link.not_a_code')); return; }
  try {
    const result = await importIdentityBackup(parsed);
    alert(result && result.name ? i18n.t('identity.link.linked_named', { name: result.name }) : i18n.t('identity.link.linked_unnamed'));
    setTimeout(() => location.reload(), 1200);
  } catch (e) {
    alert(i18n.t('identity.link.import_failed', { error: e.message }));
  }
}

/**
 * The TARGET-side chooser: "Link this device to your identity." Lists every
 * method with a one-line pro/con so the user picks what fits (operator ask,
 * 2026-07-12). Routes to the camera scanner + existing import/restore flows.
 */
function openLinkThisDeviceModal() {
  const existing = document.getElementById('link-this-device-overlay');
  if (existing) existing.remove();
  const overlay = document.createElement('div');
  overlay.id = 'link-this-device-overlay';
  overlay.style.cssText = 'position:fixed;inset:0;background:rgba(0,0,0,.8);z-index:calc(var(--z-shade) + 1);display:flex;align-items:center;justify-content:center;padding:var(--space-xl);';
  const method = (icon, title, pro, con, id) => `
    <button id="${id}" style="display:block;width:100%;text-align:left;background:var(--bg-input);border:1px solid var(--border);border-radius:var(--radius);padding:var(--space-lg);margin-bottom:var(--space-md);cursor:pointer;color:var(--text)">
      <div style="font-weight:700;font-size:.9rem;margin-bottom:2px">${icon} ${title}</div>
      <div style="font-size:.72rem;color:var(--success)">${pro}</div>
      <div style="font-size:.72rem;color:var(--text-muted)">${con}</div>
    </button>`;
  const groupLabel = (text) => `<div style="font-size:.7rem;font-weight:700;text-transform:uppercase;letter-spacing:.04em;color:var(--text-muted);margin:var(--space-lg) 0 var(--space-sm)">${text}</div>`;
  overlay.innerHTML = `
    <div style="background:var(--bg-secondary);border:1px solid var(--border);border-radius:var(--radius-lg);padding:var(--space-2xl);width:100%;max-width:460px;max-height:90vh;overflow-y:auto;font-family:'Segoe UI',system-ui,sans-serif;color:var(--text)">
      <h2 style="font-size:1rem;font-weight:700;color:var(--accent);margin-bottom:var(--space-sm)">🔗 ${esc(i18n.t('identity.link.title'))}</h2>
      <p style="font-size:.78rem;color:var(--text-muted);line-height:1.55;margin-bottom:0">
        ${wordsWithMarkup(i18n.t('identity.link.intro'), { become: `<em>${esc(i18n.t('identity.link.intro_become'))}</em>` })}
      </p>
      ${groupLabel(esc(i18n.t('identity.link.group_full')))}
      ${method('📷', esc(i18n.t('identity.link.scan')), esc(i18n.t('identity.link.scan_good')), esc(i18n.t('identity.link.scan_needs')), 'ltd-scan')}
      ${method('📋', esc(i18n.t('identity.link.paste')), esc(i18n.t('identity.link.paste_good')), esc(i18n.t('identity.link.paste_needs')), 'ltd-paste')}
      ${method('🔑', esc(i18n.t('identity.link.phrase')), esc(i18n.t('identity.link.phrase_good')), esc(i18n.t('identity.link.phrase_needs')), 'ltd-seed')}
      ${method('💾', esc(i18n.t('identity.link.file')), esc(i18n.t('identity.link.file_good')), esc(i18n.t('identity.link.file_needs')), 'ltd-file')}
      ${groupLabel(esc(i18n.t('identity.link.group_companion')))}
      <p style="font-size:.72rem;color:var(--text-muted);line-height:1.5;margin:0 0 var(--space-sm)">
        ${wordsWithMarkup(i18n.t('identity.link.companion_note'), { command: '<code style="color:var(--accent)">/link</code>' })}
      </p>
      ${method('🔗', esc(i18n.t('identity.link.code')), esc(i18n.t('identity.link.code_good')), esc(i18n.t('identity.link.code_needs')), 'ltd-code')}
      <div style="text-align:right;margin-top:var(--space-md)">
        <button ${hosOn.attr('click', `hosOn.byId('link-this-device-overlay').remove()`)}
          style="background:none;border:1px solid var(--border);color:var(--text-muted);border-radius:var(--radius);padding:var(--space-md) var(--space-xl);font-size:.82rem;cursor:pointer">${esc(i18n.t('common.close'))}</button>
      </div>
    </div>`;
  document.body.appendChild(overlay);
  overlay.addEventListener('click', e => { if (e.target === overlay) overlay.remove(); });
  const close = () => overlay.remove();
  document.getElementById('ltd-scan').onclick = () => { close(); scanQrWithCamera(importIdentityFromLinkString); };
  document.getElementById('ltd-paste').onclick = () => {
    close();
    const s = prompt(i18n.t('identity.link.paste_ask'));
    if (s) importIdentityFromLinkString(s);
  };
  document.getElementById('ltd-seed').onclick = () => { close(); openRestoreFromMnemonicModal(); };
  document.getElementById('ltd-file').onclick = () => { close(); openRestoreIdentityModal(); };
  document.getElementById('ltd-code').onclick = () => { close(); linkThisDeviceWithCode(); };
}

/**
 * Companion-device path: this device KEEPS its own key but registers under your
 * name by redeeming a one-time /link code from your other device. The relay copies
 * your role to this device's key (so it can upload), but because DMs are
 * end-to-end encrypted to a specific key, this device won't read your existing
 * DMs (use "Enter recovery phrase" / QR for that). Reconnects so the code rides the
 * identify message (app.js consumes `pendingLinkCode`).
 */
function linkThisDeviceWithCode() {
  const name = prompt(i18n.t('identity.link.code_name'));
  if (!name) return;
  const trimmedName = HosNames.tidy(name);
  const refused = HosNames.check(trimmedName);
  if (refused) {
    alert(i18n.t('names.refused.' + refused));
    return;
  }
  const code = prompt(i18n.t('identity.link.code_ask'));
  if (!code || !code.trim()) return;

  // Set the display name locally + persist it so it survives a reload, then push
  // the code onto the pending-identify slot and force a clean re-identify.
  myName = trimmedName;
  try { localStorage.setItem('humanity_name', trimmedName); } catch (e) {}
  const nameInput = document.getElementById('name-input');
  if (nameInput) nameInput.value = trimmedName;
  pendingLinkCode = code.trim();
  identityConfirmed = false;
  if (typeof ws !== 'undefined' && ws) {
    try { ws.onclose = null; ws.close(); } catch (e) {}
    ws = null;
  }
  openSocket();
  alert(i18n.t('identity.link.code_linking', { name: trimmedName }));
}

async function doRestoreIdentity() {
  const fileInput = document.getElementById('ri-file');
  const passphrase = document.getElementById('ri-passphrase').value;
  const msg = document.getElementById('ri-msg');
  const btn = document.getElementById('ri-btn');

  if (!fileInput.files.length) { msg.innerHTML = '<span style="color:var(--danger)">' + esc(i18n.t('identity.restore.file_needed')) + '</span>'; return; }

  btn.disabled = true; btn.textContent = i18n.t('identity.restore.restoring'); msg.innerHTML = '';

  try {
    const text = await fileInput.files[0].text();
    const parsed = JSON.parse(text);
    const result = await importIdentityBackup(parsed, passphrase || undefined);
    HosKey.backedUp('file');

    const done = wordsAround(i18n.t('identity.restore.restored_for'), 'name');
    msg.innerHTML = `<span style="color:var(--success)">${esc(done[0])}<strong>${esc(result.name)}</strong>${esc(done[1])}</span>`;
    setTimeout(() => location.reload(), 1800);
  } catch (e) {
    msg.innerHTML = `<span style="color:var(--danger)">${esc(i18n.t('identity.backup.error', { error: e.message }))}</span>`;
    btn.disabled = false; btn.textContent = i18n.t('identity.restore.restore_button');
  }
}

// ── Passphrase Key Protection UI ──
// Set, change or take off the passphrase the key in this browser is locked with. The keeping and
// the locking are /shared/key-store.js; this is its window in Chat.

/** Whether a passphrase is set and what that means, as the window's first lines say it. */
function drawKeyProtectionState() {
  document.getElementById('kp-state').innerHTML = HosKey.isProtected()
    ? wordsWithMarkup(i18n.t('identity.protect.on'), { state: `<span style="color:var(--success);font-weight:600">${hosIcon('check', 14)} ${esc(i18n.t('identity.protect.on_state'))}</span>` })
    : wordsWithMarkup(i18n.t('identity.protect.off'), { state: `<span style="color:var(--accent);font-weight:600">⚠️ ${esc(i18n.t('identity.protect.off_state'))}</span>`, storage: '<code style="color:var(--text-muted)">localStorage</code>' });
}

/**
 * Open the key-protection modal. Shows current status and lets the user
 * enable, change, or (with care) remove passphrase protection.
 */
function openKeyProtectionModal() {
  const wrapped = HosKey.isProtected();
  const overlay = document.createElement('div');
  overlay.id = 'key-protection-overlay';
  overlay.style.cssText = 'position:fixed;inset:0;background:rgba(0,0,0,.8);z-index:var(--z-shade);display:flex;align-items:center;justify-content:center;';
  overlay.innerHTML = `
    <div style="background:var(--bg-secondary);border:1px solid var(--border);border-radius:var(--radius-lg);padding:var(--space-2xl);width:100%;max-width:500px;font-family:'Segoe UI',system-ui,sans-serif;color:var(--text)">
      <h2 style="font-size:1rem;font-weight:700;color:var(--accent);margin-bottom:var(--space-md)">${hosIcon('lock', 14)} ${esc(i18n.t('identity.protect.title'))}</h2>
      <div id="kp-state" style="font-size:.78rem;color:var(--text-muted);line-height:1.6;margin-bottom:var(--space-xs)"></div>
      <div style="margin-bottom:var(--space-xl)">
        <label style="display:block;font-size:.72rem;font-weight:600;color:var(--text-muted);text-transform:uppercase;letter-spacing:.05em;margin-bottom:var(--space-sm)">${wrapped ? esc(i18n.t('identity.protect.new_passphrase')) : esc(i18n.t('identity.protect.set_passphrase'))}</label>
        <input id="kp-pass1" type="password" placeholder="${esc(i18n.t('identity.backup.passphrase_min'))}" autocomplete="new-password"
          style="width:100%;background:var(--bg-input);border:1px solid var(--border);border-radius:var(--radius);padding:var(--space-md) var(--space-lg);color:var(--text);font-size:.85rem;outline:none;margin-bottom:var(--space-md)">
        <input id="kp-pass2" type="password" placeholder="${esc(i18n.t('identity.protect.confirm_passphrase'))}" autocomplete="new-password"
          style="width:100%;background:var(--bg-input);border:1px solid var(--border);border-radius:var(--radius);padding:var(--space-md) var(--space-lg);color:var(--text);font-size:.85rem;outline:none">
      </div>
      <div id="kp-msg" style="font-size:.75rem;margin-bottom:var(--space-md);min-height:1.2em"></div>
      <div style="display:flex;gap:var(--space-md);flex-wrap:wrap;justify-content:flex-end">
        <button ${hosOn.attr('click', `hosOn.byId('key-protection-overlay').remove()`)}
          style="background:none;border:1px solid var(--border);color:var(--text-muted);border-radius:var(--radius);padding:var(--space-md) var(--space-xs);font-size:.82rem;cursor:pointer">${esc(i18n.t('common.cancel'))}</button>
        ${wrapped ? `<button id="kp-lock-btn" data-i18n-tip="identity.protect.lock_now_hint" data-tip-desc="${esc(i18n.t('identity.protect.lock_now_hint'))}" ${hosOn.attr('click', `HosKey.lock()`)}
          style="background:none;border:1px solid var(--border);color:var(--text);border-radius:var(--radius);padding:var(--space-md) var(--space-xs);font-size:.82rem;cursor:pointer">${esc(i18n.t('identity.protect.lock_now'))}</button>
        <button id="kp-remove-btn" ${hosOn.attr('click', `doRemoveKeyProtection()`)}
          style="background:none;border:1px solid var(--danger);color:var(--danger);border-radius:var(--radius);padding:var(--space-md) var(--space-xs);font-size:.82rem;cursor:pointer"
          title="${esc(i18n.t('identity.protect.remove_hint'))}">${esc(i18n.t('identity.protect.remove'))}</button>` : ''}
        <button id="kp-save-btn" ${hosOn.attr('click', `doEnableKeyProtection()`)}
          style="background:var(--accent);color:#000;border:none;border-radius:var(--radius);padding:var(--space-md) var(--space-xs);font-size:.82rem;font-weight:700;cursor:pointer">
          ${wrapped ? esc(i18n.t('identity.protect.change')) : esc(i18n.t('chat.identity_menu.protect_key'))}</button>
      </div>
    </div>
  `;
  document.body.appendChild(overlay);
  drawKeyProtectionState();
  overlay.addEventListener('click', e => { if (e.target === overlay) overlay.remove(); });
  document.getElementById('kp-pass1').focus();
}

async function doEnableKeyProtection() {
  const p1  = document.getElementById('kp-pass1').value;
  const p2  = document.getElementById('kp-pass2').value;
  const msg = document.getElementById('kp-msg');
  const btn = document.getElementById('kp-save-btn');
  if (p1.length < 8) { msg.innerHTML = '<span style="color:var(--danger)">' + esc(i18n.t('identity.backup.passphrase_short')) + '</span>'; return; }
  if (p1 !== p2)     { msg.innerHTML = '<span style="color:var(--danger)">' + esc(i18n.t('passphrase.no_match')) + '</span>'; return; }
  btn.disabled = true; btn.textContent = i18n.t('identity.backup.encrypting'); msg.innerHTML = '';
  try {
    await HosKey.protect(p1);
    // Update sidebar status immediately.
    const protBtn = document.getElementById('key-protect-btn');
    if (protBtn) { protBtn.innerHTML = hosIcon('lock', 14) + ' ' + esc(i18n.t('identity.protect.on_state')); protBtn.style.color = 'var(--success)'; }
    drawKeyProtectionState();
    msg.innerHTML = '<span style="color:var(--success)">' + hosIcon('check', 14) + ' ' + esc(i18n.t('identity.protect.encrypted')) + '</span>';
    btn.textContent = i18n.t('identity.protect.done'); btn.disabled = false;
    // Change onclick to close instead of re-running protection.
    btn.onclick = () => document.getElementById('key-protection-overlay').remove();
    // Also update the remove-protection button text to be accurate.
    const removeBtn = document.getElementById('kp-remove-btn');
    if (removeBtn) removeBtn.title = i18n.t('identity.protect.revert_hint');
  } catch(e) {
    msg.innerHTML = `<span style="color:var(--danger)">${esc(i18n.t('identity.backup.error', { error: e.message }))}</span>`;
    btn.disabled = false; btn.textContent = i18n.t('chat.identity_menu.protect_key');
  }
}

async function doRemoveKeyProtection() {
  if (!await holdConfirm(i18n.t('identity.protect.confirm_remove'), { seconds: 5 })) return;
  try {
    await HosKey.unprotect();
    const msg = document.getElementById('kp-msg');
    if (msg) {
      msg.innerHTML = '<span style="color:var(--accent)">' + esc(i18n.t('identity.protect.removed')) + '</span>';
      drawKeyProtectionState();
    }
    const protBtn = document.getElementById('key-protect-btn');
    if (protBtn) { protBtn.innerHTML = hosIcon('unlock', 14) + ' ' + esc(i18n.t('chat.identity_menu.protect_key')); protBtn.style.color = ''; }
  } catch(e) {
    const msg = document.getElementById('kp-msg');
    if (msg) msg.innerHTML = `<span style="color:var(--danger)">${esc(i18n.t('identity.backup.error', { error: e.message }))}</span>`;
  }
}

// (Key-rotation UI removed v0.845.2: the relay's key_rotation WS route was
// deleted in Inc5b/v0.265 and no caller remained, so the modal sent an ignored
// message yet swapped the local key regardless, a desync hazard. In-app key
// replacement now lives in the native Settings "Replace Identity" flow.)

// ── System Info ──────────────────────────────────────────────────────────────
// Detects hardware/OS via browser APIs, lets users add overrides, and provides
// a plain-text "Copy for AI" export so AI assistants know the user's machine.

/** Detect system specs using browser APIs. */
function detectSystemSpecs() {
  let gpuRenderer = null, gpuVendor = null;
  try {
    const gl = document.createElement('canvas').getContext('webgl');
    const ext = gl && gl.getExtension('WEBGL_debug_renderer_info');
    if (ext) {
      gpuRenderer = gl.getParameter(ext.UNMASKED_RENDERER_WEBGL);
      gpuVendor = gl.getParameter(ext.UNMASKED_VENDOR_WEBGL);
    }
  } catch (_) { /* WebGL unavailable */ }
  return {
    os: navigator.platform || 'Unknown',
    userAgent: navigator.userAgent,
    cpuCores: navigator.hardwareConcurrency || null,
    ramGB: navigator.deviceMemory || null,
    gpuRenderer,
    gpuVendor,
    screenWidth: screen.width,
    screenHeight: screen.height,
    devicePixelRatio: window.devicePixelRatio,
    colorDepth: screen.colorDepth,
    timezone: Intl.DateTimeFormat().resolvedOptions().timeZone,
    language: navigator.language,
  };
}

function loadSystemProfile() {
  try { return JSON.parse(localStorage.getItem('hos_system_profile') || '{}'); }
  catch { return {}; }
}

function saveSystemProfile(profile) {
  localStorage.setItem('hos_system_profile', JSON.stringify(profile));
}

/** Open the system info modal, detect specs and merge with saved overrides. */
function openSystemInfoModal() {
  const detected = detectSystemSpecs();
  const saved = loadSystemProfile();

  // Render detected specs as read-only rows
  const container = document.getElementById('system-info-detected');
  const rows = [
    [i18n.t('chat.system_info.os'), detected.os],
    [i18n.t('chat.system_info.cpu_cores'), detected.cpuCores || i18n.t('chat.system_info.unknown')],
    [i18n.t('chat.system_info.ram'), detected.ramGB || i18n.t('chat.system_info.unknown')],
    [i18n.t('chat.system_info.gpu'), detected.gpuRenderer || i18n.t('chat.system_info.unknown')],
    [i18n.t('chat.system_info.gpu_vendor'), detected.gpuVendor || i18n.t('chat.system_info.unknown')],
    [i18n.t('chat.system_info.screen'), `${detected.screenWidth} x ${detected.screenHeight} @${detected.devicePixelRatio}x`],
    [i18n.t('chat.system_info.color_depth'), i18n.t('chat.system_info.bits', { count: detected.colorDepth || '?' })],
    [i18n.t('chat.system_info.timezone'), detected.timezone],
    [i18n.t('settings.language'), detected.language],
  ];
  container.innerHTML = rows.map(([label, val]) =>
    `<div style="display:flex;justify-content:space-between;padding:var(--space-sm) 0;border-bottom:1px solid var(--border);font-size:0.8rem;">
       <span style="color:var(--text-muted)">${esc(label)}</span>
       <span style="color:var(--text);text-align:right;max-width:60%;overflow:hidden;text-overflow:ellipsis">${esc(String(val))}</span>
     </div>`
  ).join('');

  // Fill override fields from saved profile
  document.getElementById('sys-gpu-vram').value = saved.gpuVram || '';
  document.getElementById('sys-disk-gb').value = saved.diskGB || '';
  document.getElementById('sys-notes').value = saved.notes || '';

  document.getElementById('system-info-overlay').classList.add('open');
}

/** Save user overrides + detected specs to localStorage. */
function saveSystemOverrides() {
  const detected = detectSystemSpecs();
  const profile = {
    ...detected,
    gpuVram: document.getElementById('sys-gpu-vram').value.trim() || null,
    diskGB: document.getElementById('sys-disk-gb').value.trim() || null,
    notes: document.getElementById('sys-notes').value.trim() || '',
  };
  saveSystemProfile(profile);
  document.getElementById('system-info-overlay').classList.remove('open');
  if (typeof addSystemMessage === 'function') addSystemMessage(i18n.t('chat.system_info.saved'));
}

/** Format system specs as plain text and copy to clipboard for AI chats. */
function copySystemContext() {
  const saved = loadSystemProfile();
  const detected = detectSystemSpecs();
  const p = { ...detected, ...saved };

  const lines = [i18n.t('chat.system_info.copy_title')];
  if (p.os) lines.push(i18n.t('chat.system_info.copy_os', { os: p.os }));
  if (p.cpuCores) lines.push(i18n.t('chat.system_info.copy_cpu', { count: p.cpuCores }));
  if (p.ramGB) lines.push(i18n.t('chat.system_info.copy_ram', { size: p.ramGB }));
  if (p.gpuRenderer) lines.push(i18n.t('chat.system_info.copy_gpu', { gpu: p.gpuRenderer }));
  if (p.gpuVram) lines.push(i18n.t('chat.system_info.copy_vram', { size: p.gpuVram }));
  if (p.diskGB) lines.push(i18n.t('chat.system_info.copy_disk', { size: p.diskGB }));
  lines.push(i18n.t('chat.system_info.copy_display', { width: p.screenWidth, height: p.screenHeight }));
  if (p.timezone) lines.push(i18n.t('chat.system_info.copy_timezone', { zone: p.timezone }));
  if (p.language) lines.push(i18n.t('chat.system_info.copy_language', { language: p.language }));
  if (p.notes) lines.push(i18n.t('chat.system_info.copy_notes', { notes: p.notes }));

  navigator.clipboard.writeText(lines.join('\n')).then(() => {
    if (typeof addSystemMessage === 'function') addSystemMessage(i18n.t('chat.system_info.copied'));
  });
}

/** Sync system profile to the server using Ed25519 auth (same pattern as vault sync). */
async function syncSystemProfile() {
  if (!myIdentity || !myIdentity.canSign) {
    alert(i18n.t('chat.system_info.no_key'));
    return;
  }
  const saved = loadSystemProfile();
  if (!Object.keys(saved).length) {
    alert(i18n.t('chat.system_info.nothing_saved'));
    return;
  }
  // Never my recovery phrase in a field I typed (step F, chat-warnings.js).
  if (typeof recoveryPhraseGuardStops === 'function'
      && await recoveryPhraseGuardStops(Object.values(saved).map((v) => (typeof v === 'string' ? v : JSON.stringify(v))), i18n.t('chat.system_info.not_sent'))) return;
  const timestamp = pqRequestTimestamp();
  // A signed request naming the method and a BLAKE3 hash of the profile it stores (the relay's
  // method_purpose, 2026-11-21), never a chat line's shape.
  const profile = JSON.stringify(saved);
  const hash = typeof pqBlake3 === 'function' ? await pqBlake3(new TextEncoder().encode(profile)) : null;
  const sig = hash ? await pqSignMyRequest('system_profile\nPUT\n' + Array.from(hash, (b) => b.toString(16).padStart(2, '0')).join(''), timestamp) : null;
  if (!sig) { alert(i18n.t('chat.system_info.sign_failed')); return; }

  try {
    const resp = await fetch('/api/me/system', {
      method: 'PUT',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        key: myIdentity.publicKeyHex,
        timestamp,
        sig,
        profile,
      }),
    });
    if (!resp.ok) throw new Error(await resp.text());
    if (typeof addSystemMessage === 'function') addSystemMessage(i18n.t('chat.system_info.synced'));
  } catch (e) {
    alert(i18n.t('chat.system_info.sync_failed', { error: e.message }));
  }
}

/** Fetch system profile from the server (for cross-device restore). */
async function fetchSystemProfile() {
  if (!myIdentity || !myIdentity.canSign) return null;
  const timestamp = pqRequestTimestamp();
  const sig = await pqSignMyRequest('system_profile\nPOST', timestamp); // a signed request (pq.js) naming the method
  if (!sig) return null;
  try {
    // A POST with the signed fields in the body: in the address they make about 10 KB, which nginx
    // refuses with 414 (BUG-518).
    const resp = await fetch('/api/me/system', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ key: myIdentity.publicKeyHex, timestamp, sig }),
    });
    if (!resp.ok) return null;
    const data = await resp.json();
    return JSON.parse(data.profile);
  } catch { return null; }
}
