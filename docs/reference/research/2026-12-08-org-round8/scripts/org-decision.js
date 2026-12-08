// org-decision.js: organisation decisions on the website (rung 6, 2026-11-30,
// docs/design/organisations.md, "Rung 6, as built"). One member, one vote (the operator,
// 2026-11-30), the roster when a proposal opens as its electorate, counted by every member's app.
//
// The twin of crates/humanity-protocol/src/org_decision.rs, folded inside web/shared/org-log.js (a
// proposal and a vote are two more acts of the organisation's signed log, `propose` and `vote`).
// The rules, in short (the Rust module says them in full): opening needs `votes.open`; the
// electorate is the members at the proposal's place in the record; a member who joins later does
// not vote on it; a member removed or leaving keeps the vote they cast and the electorate does not
// shrink; a second vote replaces the first (the latest in the record's order counts, once); a vote
// dated after the close, or following anything dated after it, does not count; a vote must follow
// the proposal. Votes are open: every member sees who voted and how.
//
// Both apps fold the frozen log scripts/tests/fixtures/org-decision-v1.json to the count recorded
// beside it (scripts/tests/org-decision-web.test.js; org_decision::tests on the desktop side).

import { cborText, cborUint } from './canonical-cbor.js';

export const OPEN = 'votes.open';
export const TITLE_MAX = 120;
export const BODY_MAX = 2000;
export const TYPE_ID_MAX = 32;
export const MIN_OPEN_MS = 10 * 60 * 1000;
export const MAX_OPEN_MS = 90 * 86400000;
export const PASS_PCT_MAX = 99;
/** The choices, in the order the apps show them. */
export const CHOICES = ['yes', 'no', 'abstain'];

function chars(s) { return [...s].length; }
function plain(s, max) { return typeof s === 'string' && chars(s) <= max && !/\p{Cc}/u.test(s); }
function kindOk(id) { return typeof id === 'string' && id.length >= 1 && id.length <= TYPE_ID_MAX && /^[a-z0-9_]+$/.test(id); }
function isUint(v) { return (typeof v === 'number' && Number.isInteger(v) && v >= 0) || (typeof v === 'bigint' && v >= 0n); }
function num(v) { return typeof v === 'bigint' ? Number(v) : v; }
function hex(u8) { return [...u8].map((x) => x.toString(16).padStart(2, '0')).join(''); }

/** Why a motion `{kind, title, body, closesAt, quorumPct, passPct}` is not acceptable, or null. */
export function motionProblem(m) {
  if (!m || !kindOk(m.kind)) return 'kind';
  if (typeof m.title !== 'string' || !m.title.trim() || !plain(m.title, TITLE_MAX)) return 'title';
  // Line breaks are allowed in the details, no other control character.
  if (typeof m.body !== 'string' || chars(m.body) > BODY_MAX || /\p{Cc}/u.test(m.body.replace(/\n/g, ''))) return 'body';
  if (!Number.isInteger(m.quorumPct) || m.quorumPct < 0 || m.quorumPct > 100 || !Number.isInteger(m.passPct) || m.passPct < 0 || m.passPct > PASS_PCT_MAX) return 'rules';
  return null;
}

/** The payload pairs of a motion (beside `act`), for org-log.js `actPayload`. */
export function motionPairs(m) {
  return [
    [cborText('body'), cborText(m.body)],
    [cborText('closes_at'), cborUint(m.closesAt)],
    [cborText('pass_pct'), cborUint(m.passPct)],
    [cborText('proposal_type'), cborText(m.kind)],
    [cborText('quorum_pct'), cborUint(m.quorumPct)],
    [cborText('title'), cborText(m.title)],
  ];
}

/** A motion from a decoded payload map, or null when it is malformed. */
export function motionFrom(m) {
  if (typeof m.proposal_type !== 'string' || typeof m.title !== 'string' || typeof m.body !== 'string') return null;
  if (!isUint(m.closes_at) || !isUint(m.quorum_pct) || !isUint(m.pass_pct)) return null;
  const motion = { kind: m.proposal_type, title: m.title, body: m.body, closesAt: num(m.closes_at), quorumPct: num(m.quorum_pct), passPct: num(m.pass_pct) };
  return motionProblem(motion) ? null : motion;
}

// ── The count (integers only, so both apps agree to the vote) ──

/** How many votes reach a quorum of `quorumPct` percent of `electorate`. */
export function votesNeeded(electorate, quorumPct) { return Math.floor((electorate * quorumPct + 99) / 100); }
/** Whether `cast` votes reach the quorum (never with no electorate). */
export function quorumMet(cast, electorate, quorumPct) { return electorate > 0 && cast * 100 >= quorumPct * electorate; }
/** Whether `yes` is MORE than `passPct` percent of the yes and no votes (a tie at 50 does not pass). */
export function passing(yes, no, passPct) { const d = yes + no; return d > 0 && yes * 100 > passPct * d; }

/** Whether voting on proposal `p` has closed by `nowMs` (the reader's clock decides only this). */
export function closed(p, nowMs) { return nowMs >= p.motion.closesAt; }

/** The count and where it stands: `{yes, no, abstain, cast, electorate, needed, quorumMet, passing, outcome}`. */
export function tally(p, nowMs) {
  const count = (c) => [...p.ballots.values()].filter((b) => b.choice === c).length;
  const yes = count('yes'); const no = count('no'); const abstain = count('abstain');
  const cast = yes + no + abstain;
  const electorate = p.electorate.size;
  const q = quorumMet(cast, electorate, p.motion.quorumPct);
  const ok = passing(yes, no, p.motion.passPct);
  const outcome = !closed(p, nowMs) ? 'open' : !q ? 'no_quorum' : ok ? 'passed' : 'not_passed';
  return { yes, no, abstain, cast, electorate, needed: votesNeeded(electorate, p.motion.quorumPct), quorumMet: q, passing: ok, outcome };
}

// ── Applying (called by org-log.js `apply`, the member check done) ──

/** Open a proposal; a refusal word or null. `mayOpen`: whether the signer's role grants votes.open. */
export function open(st, id, at, actor, motion, mayOpen) {
  if (!mayOpen) return 'lacks_permission';
  if (motion.closesAt < at + MIN_OPEN_MS || motion.closesAt > at + MAX_OPEN_MS) return 'bad_close';
  const electorate = new Map();
  for (const m of st.members.values()) electorate.set(hex(m.key), m.key);
  st.proposals.set(id, { id, by: actor, openedAt: at, motion, electorate, ballots: new Map() });
  return null;
}

/** Count a vote; a refusal word or null. `seen`: `{followsProposal, latest}` from its place in the record. */
export function cast(st, id, at, actor, proposal, choice, seen) {
  const p = st.proposals.get(proposal);
  if (!p) return 'no_such_proposal';
  if (!seen.followsProposal) return 'no_such_proposal';
  const k = hex(actor);
  if (!p.electorate.has(k)) return 'not_in_electorate';
  if (at > p.motion.closesAt || seen.latest > p.motion.closesAt) return 'vote_closed';
  const was = p.ballots.get(k);
  p.ballots.set(k, { entry: id, choice, at, replaced: was ? was.replaced + 1 : 0, key: actor });
  return null;
}

// ── Proposal types as data (data/orgs/decisions.json) ──

/** `{types: [{id, quorumPct, passPct, hours}], hours: [..]}` from the file's JSON, or throws. */
export function decisionBookFrom(json) {
  const hours = (json.close_after_hours || []).filter((h) => Number.isInteger(h));
  const fits = (h) => h * 3600000 >= MIN_OPEN_MS && h * 3600000 <= MAX_OPEN_MS;
  if (!hours.length || !hours.every(fits)) throw new Error('decisions.json: close_after_hours must be between 10 minutes and 90 days');
  const types = (json.types || []).map((t) => ({ id: t.id, quorumPct: t.quorum_pct, passPct: t.pass_pct, hours: t.hours }));
  for (const t of types) {
    const p = motionProblem({ kind: t.id, title: 'x', body: '', closesAt: 0, quorumPct: t.quorumPct, passPct: t.passPct });
    if (p) throw new Error(`decisions.json: type ${t.id} (${p})`);
    if (!fits(t.hours)) throw new Error(`decisions.json: type ${t.id} stays open too briefly or too long`);
  }
  if (!types.length) throw new Error('decisions.json: no types');
  return { types, hours };
}

// ── What a member sees ──

/**
 * Every proposal as `viewer` may see it, newest first, or `{refused: 'not_a_member'}`. Each:
 * `{id, by, openedAt, motion, tally, voters: [{who, choice}], notVoted: [who], left, mine, canVote}`
 * where `who` is what org-log.js `shown` says and `canVote` is null or the end of
 * `orgs.decide.why_not.<word>`. `memberOf` and `shown` come from org-log.js.
 */
export function proposalsView(st, viewer, nowMs, { memberOf, shown }) {
  if (!memberOf(st, viewer)) return { refused: 'not_a_member' };
  const me = hex(viewer);
  const out = [...st.proposals.values()].map((p) => {
    const voted = [...p.ballots.values()].sort((a, b) => a.at - b.at || (a.entry < b.entry ? -1 : a.entry > b.entry ? 1 : 0));
    const keys = [...p.electorate.keys()].sort();
    return {
      id: p.id,
      by: shown(st, viewer, p.by),
      openedAt: p.openedAt,
      motion: p.motion,
      tally: tally(p, nowMs),
      voters: voted.map((b) => ({ who: shown(st, viewer, b.key), choice: b.choice })),
      notVoted: keys.filter((k) => !p.ballots.has(k) && memberOf(st, p.electorate.get(k))).map((k) => shown(st, viewer, p.electorate.get(k))),
      left: keys.filter((k) => !memberOf(st, p.electorate.get(k))).length,
      mine: p.ballots.has(me) ? p.ballots.get(me).choice : null,
      canVote: closed(p, nowMs) ? 'closed' : !p.electorate.has(me) ? 'joined_after' : null,
    };
  });
  out.sort((a, b) => b.openedAt - a.openedAt || (a.id < b.id ? 1 : a.id > b.id ? -1 : 0));
  return { proposals: out };
}
