// Organisations, rung 2 (docs/design/organisations.md, section 3; 2026-11-15): an organisation's
// changes reach every member as sealed DMs. The website's twin of src/gui/org_mail.rs: the note
// text, who gets what, and what is taken. No socket here; web/pages/orgs-app.js sends and reads.
//
// THE NOTE. `[[hum:org:v1]]` and then the carried text (`bundleText`: the organisation's id and
// whole signed objects), the text of an ordinary signed sealed-sender v2 DM sealed only to the key
// on the member's own checked key card. Pinned to native CTL_ORG (src/net/dm_pq.rs) by
// scripts/tests/org-mail-web.test.js, which also takes the very notes in
// scripts/tests/fixtures/org-note-v1.json through these rules, as org_mail_tests.rs does on the
// desktop: the same bytes, the same state.
//
// WHO GETS WHAT (`recipients`, `deliveries`): my entry goes to every member of the organisation as
// it is once the entry applies, except me, plus the person a removal names, plus my own mailbox; an
// invitation also goes, as the invitation text, to the person invited. The inviter's app forwards an
// acceptance of its own invitation and sends the new member the whole log (`joinedByMyInvitation`).
//
// WHAT IS TAKEN (`judge`): my own key's notes; a member's (or an open invitee's or handover
// recipient's) note to an organisation I am in; an invitation for me from its inviter. A note from
// someone not yet known as a member is parked for the log that proves them; anything else is not
// merged. Whatever is taken, the fold checks every signature, rank and order.

import { bundleText, parseBundle, foldInvitation, memberOf, openInvites, openTransfer, hex } from './org-log.js';
import { withPasses, passesOf } from './org-door.js';
import { withAnswers, rsvpJson, NOTE_MAX as RSVP_NOTE_MAX } from './org-answers.js';
import { withLines, lineJson, NOTE_MAX as SAY_NOTE_MAX } from './org-chat.js';

export const CTL_ORG = '[[hum:org:v1]]';
// D6 of docs/reference/research/2026-12-08-org-round8/design.md, packing by bytes (BUG-491), the
// desktop's src/gui/org_mail.rs constants (scripts/tests/org-mail-web.test.js pins them):
// NOTE_BYTES_MAX, the most bytes of text one note carries as the sealed inner payload carries it
// (JSON-escaped, passes included), so the inner fits the 65,536 padding bucket; FRAME_MAX, the largest
// dm_put frame sent (the relay ends a socket whose message passes 131,072). Deliveries are chunked by
// bytes, not by a count of ids (about 6 typical entries a note, org-log-v1's mean 8,533 carried bytes;
// BUG-511: CHUNK_IDS 7 split every window of 7 real entries into a full note and a note of one).
export const NOTE_BYTES_MAX = 53000;
export const FRAME_MAX = 131072 - 8192;
export const PARKED_MAX = 64;

const sameBytes = (a, b) => a.length === b.length && a.every((x, i) => x === b[i]);

export function isNote(text) { return typeof text === 'string' && text.startsWith(CTL_ORG); }

function noteOf(orgId, subs) { return CTL_ORG + bundleText(orgId, subs); }

/** The bytes `text` takes inside the sealed inner payload: its JSON string, quotes and escapes included. */
export function carriedBytes(text) { return new TextEncoder().encode(JSON.stringify(text)).length; }

/** A note carrying no objects, only passes (the organisation door, /shared/org-door.js withPasses). */
export function bareNote(orgId) { return noteOf(orgId, []); }

/** The bytes `s` adds inside a JSON string (carriedBytes without the two quotes). */
const escapedBytes = (s) => carriedBytes(s) - 2;
/** A pass as a note's `passes` list writes it (/shared/org-door.js withPasses). */
function passJson(p) { const o = { pass: p.pass }; if (p.from) o.from = p.from; if (p.to) o.to = p.to; return o; }
const PASSES_OPEN = escapedBytes(',"passes":[]');
const RSVP_OPEN = escapedBytes(',"rsvp":[]');
const SAY_OPEN = escapedBytes(',"say":[]');

/**
 * One packing step (D6, packing by bytes; the desktop's pack_step): at most `maxNotes` notes carrying
 * the first of `subs` of `orgId`, the first of the organisation `passes` and the first of the
 * answers `rsvp` (rung 3e, /shared/org-answers.js) and the first of the chat lines `say` (rung 3g,
 * /shared/org-chat.js), each note within NOTE_BYTES_MAX carried bytes. A note takes the waiting
 * passes first, then the answers (at most org-answers NOTE_MAX a note, as the reader takes them), then
 * the lines (at most org-chat NOTE_MAX: five lines typed in a row to one member go in one note), then
 * as many whole objects as fit (one object always goes, alone if it must). Answers and lines count in
 * the note's bytes like every other piece. Each object's and each pass's carried size is
 * reckoned once and the notes are packed with a running total, so a step is linear in what waits and
 * packs only the notes it can send (BUG-513: re-serialising a whole note for every pass tried froze a
 * page 14 s with 1,000 passes waiting). The carried size of a note is the empty note's plus each
 * piece's escaped bytes plus a comma between two (JSON escapes character by character).
 * {notes: [{text, carries, objects: [start, end], passes, rsvp, say}], objects, passes, rsvp, say}: how
 * many of the objects, the passes, the answers and the lines the notes carry; the rest wait for the
 * next step.
 */
export function packStep(orgId, subs, passes = [], rsvp = [], say = [], maxNotes = Infinity) {
  const empty = carriedBytes(bareNote(orgId));
  const objSize = subs.map((s) => escapedBytes(JSON.stringify(s)));
  const passSize = passes.map((p) => escapedBytes(JSON.stringify(passJson(p))));
  const rsvpSize = rsvp.map((r) => escapedBytes(JSON.stringify(rsvpJson(r))));
  const saySize = say.map((l) => escapedBytes(JSON.stringify(lineJson(l))));
  const notes = [];
  let o = 0; let p = 0; let r = 0; let l = 0;
  while ((o < subs.length || p < passes.length || r < rsvp.length || l < say.length) && notes.length < maxNotes) {
    let size = empty;
    const start = o; const ps = []; const rs = []; const ls = [];
    while (p < passes.length) {
      const add = passSize[p] + (ps.length ? 1 : PASSES_OPEN);
      if (ps.length && size + add > NOTE_BYTES_MAX) break;
      size += add; ps.push(passes[p]); p++;
    }
    while (r < rsvp.length && rs.length < RSVP_NOTE_MAX) {
      const add = rsvpSize[r] + (rs.length ? 1 : RSVP_OPEN);
      if ((rs.length || ps.length) && size + add > NOTE_BYTES_MAX) break;
      size += add; rs.push(rsvp[r]); r++;
    }
    while (l < say.length && ls.length < SAY_NOTE_MAX) {
      const add = saySize[l] + (ls.length ? 1 : SAY_OPEN);
      if ((ls.length || ps.length || rs.length) && size + add > NOTE_BYTES_MAX) break;
      size += add; ls.push(say[l]); l++;
    }
    while (o < subs.length) {
      const add = objSize[o] + (o > start ? 1 : 0);
      if ((o > start || ps.length || rs.length || ls.length) && size + add > NOTE_BYTES_MAX) break;
      size += add; o++;
    }
    notes.push({ text: withLines(withAnswers(withPasses(noteOf(orgId, subs.slice(start, o)), ps), rs), ls), carries: ps.length > 0, objects: [start, o], passes: ps, rsvp: rs, say: ls });
  }
  return { notes, objects: o, passes: p, rsvp: r, say: l };
}

/**
 * The notes carrying `subs` of `orgId` and the organisation `passes` (packStep, every note): [{text,
 * carries}]. So a note never grows past the limit however many passes wait (BUG-491: ten passes in
 * one note made a 139,930-byte frame and the relay ended the connection).
 */
export function packNotes(orgId, subs, passes = []) {
  return packStep(orgId, subs, passes).notes.map((n) => ({ text: n.text, carries: n.carries }));
}

/** The notes carrying `subs` of `orgId`, no passes (packNotes). */
export function noteTexts(orgId, subs) { return packNotes(orgId, subs).map((n) => n.text); }

/**
 * What a refusal of a note means (D4; the desktop's on_refused): 'budget_out' (the day's door budget:
 * none go until the relay's next day; it waits), 'again' (the server's burst, or a pass of theirs
 * that ran out: it goes again, the ordinary way for the latter), 'drop' (its size: the packer keeps
 * every note far below the limit) and, for every other refusal (a withdrawn pass, a mute, an
 * unwritable mailbox: the relay's `other`), 'passes_back': the passes it carried for others wait
 * again. "A note refused for any reason but its size puts its passes back" (BUG-512: only reach,
 * rate and door_budget did, and a forwarder muted by one member lost every pass for them).
 */
export function onRefused(reason, ranOut) {
  if (reason === 'door_budget') return 'budget_out';
  if (reason === 'rate' || (reason === 'reach' && ranOut)) return 'again';
  if (reason === 'size') return 'drop';
  return 'passes_back';
}

/** `{org, objects}` of a note, or null. */
export function parseNote(text) {
  if (!isNote(text)) return null;
  const b = parseBundle(text.slice(CTL_ORG.length));
  return b.error ? null : b;
}

/** Who an entry I signed goes to besides my own mailbox: keys (Uint8Array), sorted by hex, once each. */
export function recipients(after, me, act) {
  const out = new Map();
  for (const m of after.members.values()) if (!sameBytes(m.key, me)) out.set(hex(m.key), m.key);
  if (act.act === 'remove' && !sameBytes(act.who, me)) out.set(hex(act.who), act.who);
  return [...out.keys()].sort().map((k) => out.get(k));
}

/**
 * A join's whole log for the newcomer `to`, as one outbox item (section 6, B4): the log of `orgId`
 * from position `from` on, as this browser stores it; the pump moves the position on as notes go, so
 * the outbox holds one small item per newcomer however long the log (BUG-510).
 */
export function joinStream(orgId, to, from = 0) { return { org: orgId, to, ids: [], from }; }

/**
 * The `dm_put` frame of one note (the half of orgs-app.js `sealedPut` with no socket, so a test can
 * build real frames): the sealed envelope `content` for `to`, its `ref`, and the door fields (the
 * recipient's `org_pass` for me, `carries_pass`). `seal(text)` is web/chat/pq.js pqDmSeal's result.
 */
export function noteFrame(to, content, ref, door) {
  const put = { type: 'dm_put', to, content, ref };
  if (door && door.orgPass) { put.org_pass = door.orgPass; if (door.carries) put.carries_pass = true; }
  if (door && door.self) put.door = 'org';
  return put;
}

/** What to queue when this browser signed `entryId`, applied in `after` (see the file's WHO GETS WHAT). */
export function deliveries(after, me, entryId, act, invitation) {
  const out = [{ org: after.orgId, to: hex(me), ids: [entryId] }];
  for (const k of recipients(after, me, act)) out.push({ org: after.orgId, to: hex(k), ids: [entryId] });
  if (act.act === 'invite' && invitation) out.push({ org: after.orgId, to: hex(act.who), ids: invitation.slice() });
  return out;
}

async function invitesMe(orgId, subs, me, from, nowMs, deps) {
  const r = await foldInvitation(orgId, subs, nowMs, deps);
  if (!r.state || memberOf(r.state, me)) return false;
  return openInvites(r.state, nowMs).some((i) => sameBytes(i.who, me) && sameBytes(i.by, from));
}

/** `'merge'`, `'park'`, or `'drop:<why>'` for a note from `from` carrying `incoming`, this browser holding `mine`. */
export async function judge(orgId, mine, incoming, me, from, nowMs, deps) {
  if (sameBytes(from, me)) return 'merge';
  const both = [...mine, ...incoming];
  const view = mine.length ? (await foldInvitation(orgId, mine, nowMs, deps)).state : null;
  if (!view) return (await invitesMe(orgId, incoming, me, from, nowMs, deps)) ? 'merge' : 'drop:not_invited';
  const inIt = !!memberOf(view, me) || openInvites(view, nowMs).some((i) => sameBytes(i.who, me));
  if (!inIt) return (await invitesMe(orgId, both, me, from, nowMs, deps)) ? 'merge' : 'drop:not_mine';
  const known = (st) => !!memberOf(st, from) || openInvites(st, nowMs).some((i) => sameBytes(i.who, from)) || !!(openTransfer(st, nowMs) && sameBytes(openTransfer(st, nowMs).who, from));
  if (known(view)) return 'merge';
  const wider = (await foldInvitation(orgId, both, nowMs, deps)).state;
  return wider && known(wider) ? 'merge' : 'park';
}

/** Members whose joining applied in `after` but not `before`, through an invitation `me` made: [{key, accept, invite}]. */
export function joinedByMyInvitation(before, after, me) {
  const out = [];
  for (const m of after.members.values()) {
    if (before.members.has(m.did)) continue;
    const line = after.log.find((l) => !l.refused && sameBytes(l.actor, m.key) && l.act && l.act.act === 'accept'
      && after.invites.has(l.act.invite) && sameBytes(after.invites.get(l.act.invite).by, me));
    if (line) out.push({ key: m.key, accept: line.entryId, invite: line.act.invite });
  }
  return out;
}
