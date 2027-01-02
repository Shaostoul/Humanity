// pq-object.js — build + sign Humanity Network signed objects in the browser.
//
// Mirrors crates/humanity-protocol/src/object.rs (ObjectBuilder + signable_bytes + object_id).
// Produces the exact submission shape the relay's POST /api/v2/objects expects
// (see web/shared/pq-identity.js postObject), so a web-built object verifies on
// the relay via put_signed_object → Object::verify_signature.
//
// Correctness rests on web/shared/canonical-cbor.js being byte-identical to the
// Rust encoder, which scripts/group-object-kat.mjs locks against the Rust golden.
//
// This is generic (any object_type); the group_* helpers are the P2P-groups
// payloads (docs/design/p2p-groups.md). The same builder serves votes, vouches,
// recovery shares, etc. — all currently blocked on web-side object construction.
//
// Crypto is INJECTED (sign + blake3) so this module stays pure + unit-testable
// and doesn't hard-bind to a CDN vs vendored bundle. The chat client wires the
// real Dilithium sign (window.pqSignMessage) + blake3.

import { encodeObjectCanonical, cborText, cborBytes, cborMap, cborUint, cborArray, decodeCanonicalCbor } from './canonical-cbor.js';
// For its effect: the website's strict readers of signed JSON (BUG-517), globalThis.HosStrictJson,
// whose canonicalB64 and wholeNumber read a submission's base64 and numbers here.
import './strict-json.js';

const DILITHIUM_PK_LEN = 1952;
const DILITHIUM_SIG_LEN = 3309;
const PAYLOAD_ENCODING_PLAINTEXT = 'cbor_canonical_v1';
/** The payload encodings an object may declare: the one, object.rs PAYLOAD_ENCODING_PLAINTEXT (the
 * label xchacha20poly1305_v1, which nothing ever made, was retired 2026-12-17, GitHub issue 8). */
export const PAYLOAD_ENCODINGS = [PAYLOAD_ENCODING_PLAINTEXT];

function _b64(u8) {
  let s = '';
  for (let i = 0; i < u8.length; i++) s += String.fromCharCode(u8[i]);
  return btoa(s);
}
function _b64d(s) {
  const bin = atob(s);
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
  return out;
}
function _hex(u8) {
  return [...u8].map((x) => x.toString(16).padStart(2, '0')).join('');
}

/**
 * Build + sign a signed object. Returns `{ objectId, submission }` where
 * `submission` is ready to POST to /api/v2/objects (HumOS.pq.postObject).
 *
 * opts:
 *   objectType            (string, required)
 *   payload               (Uint8Array canonical CBOR, required)
 *   authorPublicKey       (Uint8Array, 1952 bytes, required)
 *   sign                  (async (Uint8Array) => Uint8Array 3309-byte sig, required)
 *   blake3                (Uint8Array => Uint8Array 32-byte hash, required)
 *   spaceId, channelId    (string, optional)
 *   createdAt             (number ms, optional but recommended)
 *   references            (string[] of object_id hex; default [])
 *   payloadSchemaVersion  (number, default 1)
 *   payloadEncoding       (string, default "cbor_canonical_v1")
 */
export async function buildSignedObject(opts) {
  const base = {
    protocol_version: 1,
    object_type: opts.objectType,
    space_id: opts.spaceId ?? null,
    channel_id: opts.channelId ?? null,
    author_public_key: opts.authorPublicKey,
    created_at: opts.createdAt ?? null,
    references: opts.references || [],
    payload_schema_version: opts.payloadSchemaVersion ?? 1,
    payload_encoding: opts.payloadEncoding || PAYLOAD_ENCODING_PLAINTEXT,
    payload: opts.payload,
    // Zero-filled placeholder — matches Rust signable_bytes() so the relay
    // recomputes the SAME bytes when it verifies.
    signature: new Uint8Array(DILITHIUM_SIG_LEN),
  };

  const signableBytes = encodeObjectCanonical(base);
  const signature = await opts.sign(signableBytes);
  if (!(signature instanceof Uint8Array) || signature.length !== DILITHIUM_SIG_LEN) {
    throw new Error(`pq-object: sign() must return a ${DILITHIUM_SIG_LEN}-byte Uint8Array`);
  }

  const signed = { ...base, signature };
  const canon = encodeObjectCanonical(signed);
  const objectId = _hex(opts.blake3(canon));

  const submission = {
    protocol_version: 1,
    object_type: opts.objectType,
    author_public_key_b64: _b64(opts.authorPublicKey),
    references: opts.references || [],
    payload_schema_version: opts.payloadSchemaVersion ?? 1,
    payload_encoding: opts.payloadEncoding || PAYLOAD_ENCODING_PLAINTEXT,
    payload_b64: _b64(opts.payload),
    signature_b64: _b64(signature),
  };
  if (opts.spaceId != null) submission.space_id = opts.spaceId;
  if (opts.channelId != null) submission.channel_id = opts.channelId;
  if (opts.createdAt != null) submission.created_at = opts.createdAt;

  return { objectId, submission };
}

/* ── Reading a signed object (BUG-516, BUG-517) ──────────────────────────────
 * One reader of a submission's fields and one rule for what any app keeps, the twins of
 * crates/humanity-protocol/src/object.rs `object_from_json` and `Object::check_canonical`, so the
 * desktop, the relay and the website give the same answer for the same signed bytes. Held by the
 * shared fixture scripts/tests/fixtures/signed-object-canonical-v1.json.
 */

const BAD = Symbol('unreadable');
/** Text a Rust string can hold: no unpaired surrogate (serde_json refuses one; TextEncoder would write
 *  it as U+FFFD, so a text naming U+D800 would sign the same as one naming U+FFFD). */
export const wellFormed = (x) => typeof x === 'string' && !/\p{Cs}/u.test(x);
// A whole number 0 to 2^53 - 1, however the carrier wrote it (strict-json.js wholeNumber, the twin of
// strict_json.rs whole_number, which object.rs reads with: `1.0` is `1` there too).
const isWhole = (x) => globalThis.HosStrictJson.wholeNumber(x) !== null;
// Standard base64 in its one form, the bytes or null (strict-json.js canonicalB64, strict_json.rs canonical_b64).
const b64Strict = (x) => globalThis.HosStrictJson.canonicalB64(x);

/**
 * The signed-object fields of a submission (the POST /api/v2/objects shape, or a served object),
 * read the one way every app reads them (object.rs object_from_json), or null. The id and the
 * signature are worked out over the canonical encoding of these fields, so a field two apps read
 * differently gave one object two ids, or a signature that checked in one app only: no field is
 * defaulted, a number written `1.0` is `1`, nothing past 2^53 - 1, base64 in its one form,
 * `space_id`, `channel_id` and `created_at` absent, null or of their kind. Other fields (a served
 * object's `object_id`, `received_at`) are not read.
 */
export function submissionFields(sub) {
  if (!sub || typeof sub !== 'object' || Array.isArray(sub)) return null;
  const absent = (k) => sub[k] === undefined || sub[k] === null;
  const optText = (k) => (absent(k) ? null : wellFormed(sub[k]) ? sub[k] : BAD);
  const f = {
    protocol_version: isWhole(sub.protocol_version) ? sub.protocol_version : BAD,
    object_type: wellFormed(sub.object_type) ? sub.object_type : BAD,
    space_id: optText('space_id'),
    channel_id: optText('channel_id'),
    author_public_key: b64Strict(sub.author_public_key_b64) || BAD,
    created_at: absent('created_at') ? null : isWhole(sub.created_at) ? sub.created_at : BAD,
    references: Array.isArray(sub.references) && sub.references.every(wellFormed) ? sub.references.slice() : BAD,
    payload_schema_version: isWhole(sub.payload_schema_version) ? sub.payload_schema_version : BAD,
    payload_encoding: wellFormed(sub.payload_encoding) ? sub.payload_encoding : BAD,
    payload: b64Strict(sub.payload_b64) || BAD,
    signature: b64Strict(sub.signature_b64) || BAD,
  };
  return Object.values(f).includes(BAD) ? null : f;
}

/**
 * Why no app keeps the object these fields hold, or null (object.rs Object::check_canonical, which the
 * relay applies at its door): an encoding the protocol does not define, or a `cbor_canonical_v1`
 * payload that is not exactly the canonical encoding of what it holds (decodeCanonicalCbor).
 */
export function objectProblem(f) {
  if (!PAYLOAD_ENCODINGS.includes(f.payload_encoding)) return 'an unknown payload_encoding';
  if (f.payload_encoding === PAYLOAD_ENCODING_PLAINTEXT) {
    try { decodeCanonicalCbor(f.payload); } catch (_e) { return 'the payload is not canonical CBOR'; }
  }
  return null;
}

/** Whether the fields' signature checks, as object.rs Object::verify_signature: the key and signature
 *  their lengths, over the canonical encoding with the signature zero-filled. Never throws. */
export async function signatureChecks(f, pqVerify) {
  if (f.author_public_key.length !== DILITHIUM_PK_LEN || f.signature.length !== DILITHIUM_SIG_LEN) return false;
  try {
    return !!(await pqVerify(f.author_public_key, encodeObjectCanonical({ ...f, signature: new Uint8Array(DILITHIUM_SIG_LEN) }), f.signature));
  } catch (_e) { return false; }
}

/**
 * Verify a signed-object SUBMISSION (the POST /api/v2/objects shape, or an object the relay served)
 * LOCALLY: the check the relay runs at its door (`put_signed_object`), so a peer can trust an object
 * received over a P2P DataChannel with no relay involved (P2P-groups Phase 3). Its fields are read
 * by submissionFields, it must pass objectProblem, and its ML-DSA-65 signature must check over the
 * canonical bytes with a zero-filled signature; the `object_id` is BLAKE3 of the canonical bytes with
 * the real signature. The desktop's twin is src/net/api_v2.rs `verify_submission_json`.
 *
 * Returns `{ ok, objectId, payload, authorPubHex, createdAt, references }` on a valid object, or
 * `{ ok: false }` on anything malformed, non-canonical or forged. Never throws.
 *
 * @param submission the JSON object as produced by buildSignedObject / returned by the relay
 * @param deps `{ blake3: (Uint8Array)=>Uint8Array, pqVerify: async (pubBytes, msgBytes, sigBytes)=>bool }`
 */
export async function verifyObjectSubmission(submission, { blake3, pqVerify }) {
  try {
    const f = submissionFields(submission);
    if (!f || objectProblem(f)) return { ok: false };
    if (!(await signatureChecks(f, pqVerify))) return { ok: false };
    return {
      ok: true,
      objectId: _hex(blake3(encodeObjectCanonical(f))),
      payload: f.payload,
      authorPubHex: _hex(f.author_public_key),
      createdAt: f.created_at,
      references: f.references,
    };
  } catch (_e) {
    return { ok: false };
  }
}

/* ── Signed moderation (rung 1; crates/humanity-protocol/src/moderation.rs) ───────────
 *
 * The MODERATOR'S CLIENT signs a moderation action, never the relay. A relay
 * cannot hold a moderator's key, and a log signed by the party whose behaviour
 * it exists to constrain proves only that the relay agrees with itself. So
 * these are built and signed here, exactly like a vote, and the relay verifies.
 *
 * Byte-locked to the Rust encoder by scripts/mod-object-kat.mjs
 * <-> crates/humanity-protocol/src/moderation.rs::cross_language_kat (`just mod-kat`).
 * If these drift, an action signed in a browser is unverifiable and the audit
 * log silently contains only what was done from the other client.
 */

/** Actions a mod_action_v1 may carry. Mirrors moderation.rs::MOD_ACTIONS. */
export const MOD_ACTIONS = [
  'ban', 'unban', 'mute', 'unmute', 'hide', 'unhide', 'grant_role', 'revoke_role', 'revoke',
  'hide_and_keep', 'held_restore', 'held_export', 'held_legal_hold', 'held_destroy',
  'owner_handover', 'owner_successor', 'owner_successor_remove', 'owner_change_accept',
];

/** The server owner's own actions. Mirrors moderation.rs::OWNER_ACTIONS. */
export const OWNER_ACTIONS = ['owner_handover', 'owner_successor', 'owner_successor_remove'];

/** A recipient's acceptance of an owner change (the owner review's finding 5): it names the change's
 *  signed action by its object id (target_kind object), carries no end date, and its reason is
 *  `checked <digest>` (/shared/held-seal.js acceptanceDigest). Mirrors moderation.rs::OWNER_ACCEPT. */
export const OWNER_ACCEPT = 'owner_change_accept';

/** What a target names. Mirrors moderation.rs::TARGET_KINDS. */
export const TARGET_KINDS = ['identity', 'object', 'report', 'held'];

/** The actions of hide and keep. Mirrors moderation.rs::HELD_ACTIONS. */
export const HELD_ACTIONS = ['hide_and_keep', 'held_restore', 'held_export', 'held_legal_hold', 'held_destroy'];

/** The target_kind a held action names, or null. Mirrors moderation.rs::held_target_kind. */
export function heldTargetKind(action) {
  if (action === 'hide_and_keep') return 'report';
  return HELD_ACTIONS.includes(action) ? 'held' : null;
}

/**
 * `mod_action_v1` payload. Validation mirrors moderation.rs::mod_action_payload
 * exactly, including the mandatory reason: an action nobody can explain cannot
 * be appealed, and a schema that permits an empty reason will collect them.
 */
export function modActionV1Payload({ action, target, targetKind, reason, rule, expiresAt, role }) {
  if (!MOD_ACTIONS.includes(action)) {
    throw new Error(`mod_action_v1: unknown action "${action}"`);
  }
  if (!TARGET_KINDS.includes(targetKind)) {
    throw new Error(`mod_action_v1: target_kind must be identity, object, report or held, got "${targetKind}"`);
  }
  if (!String(target || '').trim()) throw new Error('mod_action_v1: target is required');
  if (!String(reason || '').trim()) {
    throw new Error(
      'mod_action_v1: a reason is required, because an unexplained moderation action is what the appeals requirement exists to prevent',
    );
  }
  const roleAction = action === 'grant_role' || action === 'revoke_role';
  const roleStr = String(role || '');
  if (roleAction && !roleStr.trim()) {
    throw new Error('mod_action_v1: grant_role and revoke_role require a role');
  }
  if (!roleAction && roleStr.trim()) {
    throw new Error('mod_action_v1: role is only meaningful for grant_role and revoke_role');
  }
  const heldKind = heldTargetKind(action);
  if ((heldKind && heldKind !== targetKind) || (!heldKind && (targetKind === 'report' || targetKind === 'held'))) {
    throw new Error('mod_action_v1: hide_and_keep names a report, the other held actions a held item, and nothing else names either');
  }
  if (heldKind && action !== 'held_legal_hold' && (Number(expiresAt) || 0) !== 0) {
    throw new Error('mod_action_v1: of the held actions only held_legal_hold carries an end date');
  }
  if (OWNER_ACTIONS.includes(action)) {
    if (targetKind !== 'identity') throw new Error('mod_action_v1: the owner\'s actions name a person');
    if ((Number(expiresAt) || 0) !== 0) throw new Error('mod_action_v1: of the held and owner actions only held_legal_hold carries an end date');
  }
  if (action === OWNER_ACCEPT) {
    if (targetKind !== 'object') throw new Error('mod_action_v1: an acceptance names the change it accepts, a signed object');
    if ((Number(expiresAt) || 0) !== 0) throw new Error('mod_action_v1: of the held and owner actions only held_legal_hold carries an end date');
  }
  // Key ORDER does not matter: cborMap sorts, and the Rust side canonicalizes
  // with the identical rule. Listed in the schema's reading order regardless.
  return cborMap([
    [cborText('action'), cborText(action)],
    [cborText('target'), cborText(target)],
    [cborText('target_kind'), cborText(targetKind)],
    [cborText('reason'), cborText(reason)],
    [cborText('rule'), cborText(String(rule || ''))],
    [cborText('expires_at'), cborUint(Number(expiresAt) || 0)],
    [cborText('role'), cborText(roleStr)],
  ]);
}

/**
 * Build + sign a `mod_action_v1`. `references` carries the superseded object
 * id for a `revoke` and is empty otherwise, which is how supersession is
 * expressed without mutating an append-only log.
 */
export async function buildModActionV1({
  spaceId, action, target, targetKind, reason, rule, expiresAt, role,
  references, authorPublicKey, sign, blake3, createdAt,
}) {
  return buildSignedObject({
    objectType: 'mod_action_v1',
    spaceId,
    payload: modActionV1Payload({ action, target, targetKind, reason, rule, expiresAt, role }),
    references: references || [],
    authorPublicKey, sign, blake3,
    createdAt: createdAt ?? Date.now(),
  });
}

/**
 * `space_policy_v1` payload: who may moderate this space and under what rules.
 * Mirrors moderation.rs::space_policy_payload.
 *
 * `rulesHash` is what makes "the rules were published before you participated"
 * checkable rather than merely asserted: a client can prove which text was in
 * force when an action was taken.
 */
export function spacePolicyV1Payload({ owner, moderators, rulesUrl, rulesHash, appeals, unsignedAllowed }) {
  if (!String(owner || '').trim()) throw new Error('space_policy_v1: owner is required');
  const mods = moderators || [];
  const allowed = unsignedAllowed || [];
  for (const a of allowed) {
    if (!MOD_ACTIONS.includes(a)) {
      throw new Error(`space_policy_v1: unknown action "${a}" in unsigned_allowed`);
    }
  }
  const arr = (v) => cborArray(v.map((x) => cborText(String(x))));
  return cborMap([
    [cborText('owner'), cborText(owner)],
    [cborText('moderators'), arr(mods)],
    [cborText('rules_url'), cborText(String(rulesUrl || ''))],
    [cborText('rules_hash'), cborText(String(rulesHash || ''))],
    [cborText('appeals'), cborText(String(appeals || ''))],
    [cborText('unsigned_allowed'), arr(allowed)],
  ]);
}

/**
 * Build + sign a `space_policy_v1`. Must be signed by the CURRENT owner; the
 * newest valid policy signed by the current owner wins. Changing the owner key
 * is how a space forks, which the Accord treats as legitimate, so the mechanism
 * is deliberately available rather than prevented.
 */
export async function buildSpacePolicyV1({
  spaceId, owner, moderators, rulesUrl, rulesHash, appeals, unsignedAllowed,
  authorPublicKey, sign, blake3, createdAt,
}) {
  return buildSignedObject({
    objectType: 'space_policy_v1',
    spaceId,
    payload: spacePolicyV1Payload({ owner, moderators, rulesUrl, rulesHash, appeals, unsignedAllowed }),
    references: [],
    authorPublicKey, sign, blake3,
    createdAt: createdAt ?? Date.now(),
  });
}

/* ── Governance payloads (Phase 5; src/relay/storage/governance.rs) ────── */

/** `vote_v1` payload: `{ choice }` where choice is "yes" | "no" | "abstain", or for an open question the
 *  id of one of its `answers` (docs/design/votes-with-choices.md).
 *  Mirrors the native client (src/gui/pages/votes.rs::build_vote). The
 *  relay indexes any other string as "abstain", so we validate here to keep
 *  a typo from silently becoming an abstention. */
export function voteV1Payload(choice, answers = ['yes', 'no', 'abstain']) {
  if (!answers.includes(choice)) {
    throw new Error(`vote_v1: choice must be ${answers.join('/')}, got "${choice}"`);
  }
  return cborMap([[cborText('choice'), cborText(choice)]]);
}

/**
 * Convenience: build + sign a `vote_v1` referencing `proposalId` (the
 * proposal's object_id hex). One vote per (proposal, voter) — the relay keeps
 * the FIRST vote and ignores later ones, so votes are final; on an open question
 * the newest counts.
 * Locked byte-for-byte to the Rust encoder by scripts/vote-object-kat.mjs
 * ↔ crates/humanity-protocol/src/object.rs::vote_v1_cross_language_kat (`just vote-kat`).
 * Returns `{ objectId (= the vote id), submission }`.
 */
export async function buildVoteV1({ proposalId, choice, answers, authorPublicKey, sign, blake3, createdAt }) {
  return buildSignedObject({
    objectType: 'vote_v1',
    payload: voteV1Payload(choice, answers),
    references: [proposalId],
    authorPublicKey, sign, blake3,
    createdAt: createdAt ?? Date.now(),
  });
}

/** The kind of proposal an open question is, and the last day of what has none (open_votes.rs KIND, NO_END). */
export const OPEN_QUESTION = 'open_question';
export const NO_END = 8_640_000_000_000_000;

/** An open question's payload: a question with answers of its own and no last day. The twin of
 *  crates/humanity-protocol/src/open_votes.rs `Question::payload`, held to the same bytes by
 *  scripts/tests/fixtures/open-question-v1.json. `q`: `{ title, body, choices: [{ id, label, about?, picture? }],
 *  written_by?, ready_made?, opens_after?, opens_on? }`. */
export function openQuestionPayload(q, opensAt) {
  const row = (o, keys) => keys.filter((k) => o[k]).map((k) => [cborText(k), cborText(o[k])]);
  if (!Array.isArray(q.choices) || q.choices.length < 2 || q.choices.length > 12) throw new Error('open_question: 2 to 12 answers');
  return cborMap([
    [cborText('proposal_type'), cborText(OPEN_QUESTION)],
    [cborText('scope'), cborText('local')],
    [cborText('title'), cborText(q.title)],
    [cborText('body'), cborText(q.body)],
    [cborText('opens_at'), cborUint(opensAt)],
    [cborText('choices'), cborArray(q.choices.map((c) => cborMap(row(c, ['id', 'label', 'about', 'picture']))))],
    ...row(q, ['written_by', 'ready_made', 'opens_after', 'opens_on']),
  ]);
}

/** Build and sign an open question; `objectId` of the answer is what a question that waits for it names. */
export async function buildOpenQuestion({ question, authorPublicKey, sign, blake3, createdAt }) {
  const now = createdAt ?? Date.now();
  return buildSignedObject({ objectType: 'proposal_v1', payload: openQuestionPayload(question, now), authorPublicKey, sign, blake3, createdAt: now });
}

/** The two governance scopes. Mirrors src/gui/pages/votes.rs::SCOPES and
 *  the `scope` field of every entry in data/governance/proposal_types.ron. */
export const PROPOSAL_SCOPES = ['local', 'civilization'];

/** Smallest voting window the native builder will produce, in days (about 58
 *  minutes). Mirrors the `.max(0.04)` clamp in
 *  src/gui/pages/votes.rs::build_proposal, which exists because an
 *  unclamped sub-day value used to truncate to 0 and yield a proposal that was
 *  already closed the moment it was posted. */
export const PROPOSAL_WINDOW_MIN_DAYS = 0.04;

const MS_PER_DAY = 86_400_000;

/**
 * `proposal_v1` payload: the six fields the relay indexes plus the two text
 * fields it carries but does not index.
 *
 * Mirrors src/gui/pages/votes.rs::build_proposal. `proposal_type`, `scope`,
 * `opens_at` and `closes_at` are read by
 * src/relay/storage/governance.rs::index_proposal (a payload with no
 * `proposal_type` is silently NOT indexed, so it would never appear in any
 * proposal list); `title` and `body` are read back out of the stored object by
 * the clients (governance.rs::payload_texts).
 *
 * The pairs are listed in the native builder's order for readability only:
 * `cborMap` sorts keys canonically (shorter encoded key first, then bytewise),
 * exactly as the Rust `to_canonical_bytes` does, so the emitted bytes are
 * `body, scope, title, opens_at, closes_at, proposal_type` either way. The
 * object_id is a hash of those bytes, so this ordering is not cosmetic on the
 * wire, it just is not decided here.
 *
 * `scope` is validated for the same reason `voteV1Payload` validates `choice`:
 * the relay quietly falls back to "local" for anything it does not recognise,
 * so a typo would silently file a civilization proposal as a local one.
 */
export function proposalV1Payload({ proposalType, scope, title, body, opensAt, closesAt }) {
  if (typeof proposalType !== 'string' || !proposalType.trim()) {
    throw new Error('proposal_v1: proposal_type is required');
  }
  if (!PROPOSAL_SCOPES.includes(scope)) {
    throw new Error(`proposal_v1: scope must be one of ${PROPOSAL_SCOPES.join('/')}, got "${scope}"`);
  }
  if (typeof title !== 'string' || !title.trim()) throw new Error('proposal_v1: title is required');
  if (typeof body !== 'string' || !body.trim()) throw new Error('proposal_v1: body is required');
  if (!Number.isInteger(opensAt) || opensAt < 0) throw new Error('proposal_v1: opens_at must be a non-negative integer (ms)');
  if (!Number.isInteger(closesAt) || closesAt <= opensAt) {
    throw new Error('proposal_v1: closes_at must be an integer after opens_at (ms)');
  }
  return cborMap([
    [cborText('proposal_type'), cborText(proposalType)],
    [cborText('scope'), cborText(scope)],
    [cborText('title'), cborText(title)],
    [cborText('body'), cborText(body)],
    [cborText('opens_at'), cborUint(opensAt)],
    [cborText('closes_at'), cborUint(closesAt)],
  ]);
}

/**
 * Convenience: build + sign a `proposal_v1` object. No references (a proposal
 * is a root object; votes reference IT). Returns `{ objectId, submission }`,
 * where `objectId` is the proposal id that later `vote_v1` objects reference.
 *
 * `windowDays` is clamped to `PROPOSAL_WINDOW_MIN_DAYS` and, like the native
 * builder, a single `now` serves as both `created_at` and `opens_at`. A
 * non-finite `windowDays` clamps rather than poisoning `closes_at` with NaN,
 * matching Rust's `f64::max`, which returns the other operand when one side is
 * NaN. The day-to-ms product truncates, as `as u64` does in Rust.
 */
export async function buildProposalV1({ proposalType, scope, title, body, windowDays, authorPublicKey, sign, blake3, createdAt }) {
  const now = createdAt ?? Date.now();
  const requested = Number(windowDays);
  const days = Number.isFinite(requested)
    ? Math.max(requested, PROPOSAL_WINDOW_MIN_DAYS)
    : PROPOSAL_WINDOW_MIN_DAYS;
  const closesAt = now + Math.floor(days * MS_PER_DAY);
  return buildSignedObject({
    objectType: 'proposal_v1',
    payload: proposalV1Payload({
      proposalType,
      scope,
      title,
      body,
      opensAt: now,
      closesAt,
    }),
    authorPublicKey, sign, blake3,
    createdAt: now,
  });
}

/* ── P2P group payloads (docs/design/p2p-groups.md object-format spec) ── */

/** `group_v1` payload: `{ name }`, plus `share_history: 1` ONLY when the group
 *  shares its message history with members who join later. Omitting the field
 *  (the private default) keeps the byte-for-byte encoding of pre-history-toggle
 *  groups, so old group_ids + the canonical KAT are unaffected. `share_history`
 *  is part of the SIGNED object so the policy is tamper-proof + travels with the
 *  group (multi-device / future multi-admin all see the same choice).
 *  The group_id = the resulting object's id. */
export function groupV1Payload(name, shareHistory) {
  const pairs = [[cborText('name'), cborText(name)]];
  if (shareHistory) pairs.push([cborText('share_history'), cborUint(1)]);
  return cborMap(pairs); // cborMap sorts keys canonically — insertion order is irrelevant
}

/** `group_member_v1` payload: `{ action: "admit"|"remove", subject: <pubkey> }`. */
export function groupMemberV1Payload(action, subjectPubkey) {
  return cborMap([
    [cborText('action'), cborText(action)],
    [cborText('subject'), cborBytes(subjectPubkey)],
  ]);
}

/**
 * Convenience: build + sign a `group_v1` object.
 * Returns `{ objectId (= the group id), submission }`.
 */
export async function buildGroupV1({ name, shareHistory, authorPublicKey, sign, blake3, createdAt }) {
  return buildSignedObject({
    objectType: 'group_v1',
    payload: groupV1Payload(name, shareHistory),
    authorPublicKey, sign, blake3,
    createdAt: createdAt ?? Date.now(),
  });
}

/** Read `share_history` from a fetched group_v1 object (via GET /api/v2/objects/{id},
 *  whose `payload_b64` is the canonical CBOR payload). Returns true only if the
 *  group explicitly opted into sharing history: a whole number other than 0, as the
 *  desktop reads it (group_e2ee.rs payload_shares_history; BUG-517: any truthy value,
 *  `true` or text among them, counted here, so a creator re-sealed history on one app
 *  and not the other). Absent, 0 or anything else → false (private). */
export function groupSharesHistory(payloadBytes) {
  try {
    const p = decodeCanonicalCbor(payloadBytes);
    const v = p && p.share_history;
    return (typeof v === 'number' && v !== 0) || (typeof v === 'bigint' && v !== 0n);
  } catch (_e) { return false; }
}

/**
 * Convenience: build + sign a `group_member_v1` admit/remove entry referencing
 * `groupId`. Phase 1: must be signed by the group creator to take effect.
 */
export async function buildGroupMemberV1({ groupId, action, subjectPubkey, authorPublicKey, sign, blake3, createdAt }) {
  return buildSignedObject({
    objectType: 'group_member_v1',
    payload: groupMemberV1Payload(action, subjectPubkey),
    references: [groupId],
    authorPublicKey, sign, blake3,
    createdAt: createdAt ?? Date.now(),
  });
}

/**
 * Build + sign a `group_disband_v1`: the creator tears the whole group down.
 * References [groupId]. The relay honors it only if the author is the group
 * creator — it then hides the group from every member's list. Empty payload
 * (the group_id reference + creator signature carry all the meaning).
 */
export async function buildGroupDisbandV1({ groupId, authorPublicKey, sign, blake3, createdAt }) {
  return buildSignedObject({
    objectType: 'group_disband_v1',
    payload: cborMap([]),
    references: [groupId],
    authorPublicKey, sign, blake3,
    createdAt: createdAt ?? Date.now(),
  });
}

/** `group_invite_v1` payload: `{ expires_at, secret_hash }` (creator-signed). */
export function groupInviteV1Payload(secretHash, expiresAt) {
  return cborMap([
    [cborText('expires_at'), cborUint(expiresAt)],
    [cborText('secret_hash'), cborBytes(secretHash)],
  ]);
}

/** `group_join_v1` payload: `{ secret }` (joiner reveals the invite secret). */
export function groupJoinV1Payload(secret) {
  return cborMap([[cborText('secret'), cborBytes(secret)]]);
}

/** A fresh 32-byte invite secret. */
export function randomInviteSecret() {
  return crypto.getRandomValues(new Uint8Array(32));
}

/**
 * Build + sign a `group_invite_v1` capability. The creator signs a commitment
 * to `BLAKE3(secret)` + an expiry; the ticket (below) carries the secret
 * out-of-band so a holder can self-admit without the creator online.
 * Returns `{ objectId (= the invite id), submission }`.
 */
export async function buildGroupInviteV1({ groupId, secret, expiresAt, authorPublicKey, sign, blake3, createdAt }) {
  const secretHash = blake3(secret);
  return buildSignedObject({
    objectType: 'group_invite_v1',
    payload: groupInviteV1Payload(secretHash, expiresAt),
    references: [groupId],
    authorPublicKey, sign, blake3,
    createdAt: createdAt ?? Date.now(),
  });
}

/**
 * Build + sign a `group_join_v1`: self-admission by revealing the invite secret.
 * References [groupId, inviteId]. The relay/peers admit the join author iff the
 * secret matches the creator-signed invite and it hasn't expired.
 */
export async function buildGroupJoinV1({ groupId, inviteId, secret, authorPublicKey, sign, blake3, createdAt }) {
  return buildSignedObject({
    objectType: 'group_join_v1',
    payload: groupJoinV1Payload(secret),
    references: [groupId, inviteId],
    authorPublicKey, sign, blake3,
    createdAt: createdAt ?? Date.now(),
  });
}

/* ── Phase 2: E2EE group messages ──────────────────────────────────────────
 * docs/design/p2p-groups.md Phase 2. The relay stores opaque ciphertext and
 * never holds the group key. One 32-byte epoch key per epoch, sealed once to
 * each member's Kyber pub (same ML-KEM-768 → BLAKE3-KDF → AES-256-GCM as the
 * DM envelope in dm_pq.rs, so a member opens their copy with pqDmOpen). On
 * membership change a new epoch is minted; removed members are cut off from
 * future messages (forward secrecy across churn). Messages are AES-GCM under
 * the current epoch key. */

/** Fresh random 32-byte epoch (AES-256) key for a group. */
export function randomEpochKey() {
  return crypto.getRandomValues(new Uint8Array(32));
}

/**
 * Build + sign a `group_epoch_key_v1` — the same 32-byte epoch key sealed
 * (ML-KEM-768 envelope, matching dm_pq.rs / pq.js pqDmSeal) to each member's
 * Kyber pub. Each member finds their `fp` entry and opens it.
 *
 * opts.members: [{ fp: hex, kyber_public: base64 }, ...]
 * opts.epochKey: Uint8Array(32) (use `randomEpochKey()`).
 * opts.seal: async (kyberPubB64, plaintext) => { ek_ct_b64, nonce_b64, ct_b64 }
 *            — pass `window.pqDmSeal` (same scheme as DMs).
 */
export async function buildGroupEpochKeyV1({ groupId, epoch, epochKey, members, seal, authorPublicKey, sign, blake3, createdAt }) {
  // Seal the epoch key (as base64, since pqDmSeal takes a string) to every
  // member who has a Kyber pub registered. Members without one are skipped
  // — they simply can't decrypt this epoch (they'd need to register).
  const epochKeyB64 = _b64(epochKey);
  const recipients = [];
  for (const m of (members || [])) {
    if (!m || !m.kyber_public) continue;
    const env = await seal(m.kyber_public, epochKeyB64);
    if (!env) continue;
    recipients.push(cborMap([
      [cborText('fp'), cborText(m.fp || '')],
      [cborText('ek_ct'), cborBytes(_b64d(env.ek_ct_b64))],
      [cborText('nonce'), cborBytes(_b64d(env.nonce_b64))],
      [cborText('ct'), cborBytes(_b64d(env.ct_b64))],
    ]));
  }
  const payload = cborMap([
    [cborText('epoch'), cborUint(epoch)],
    [cborText('recipients'), cborArray(recipients)],
  ]);
  return buildSignedObject({
    objectType: 'group_epoch_key_v1',
    payload,
    references: [groupId],
    authorPublicKey, sign, blake3,
    createdAt: createdAt ?? Date.now(),
  });
}

/**
 * Open MY copy of an epoch-key object's payload — find the recipient entry
 * whose `fp` matches my Kyber/Dilithium fingerprint and decapsulate it.
 *
 * payloadBytes: the raw `payload` bytes from a SignedObjectResponse (b64-decoded).
 * myFp: my author fingerprint (= first 16 bytes of BLAKE3(my Dilithium pubkey), hex).
 * open: async (myKyberSecret, ek_ct_b64, nonce_b64, ct_b64) => plaintextStr
 *       — pass `window.pqDmOpen`.
 * myKyberSecret: my Kyber768 secret key (the same `myKyberSecret` the DM
 *                opener uses, from crypto.js).
 * Returns `{ epoch, epochKey }` or null if our entry is missing or the open fails.
 */
export async function openGroupEpochKey(payloadBytes, myFp, open, myKyberSecret) {
  let payload;
  try { payload = decodeCanonicalCbor(payloadBytes); }
  catch (e) { return null; }
  if (!payload || typeof payload !== 'object') return null;
  const epoch = payload.epoch;
  const recipients = Array.isArray(payload.recipients) ? payload.recipients : [];
  for (const r of recipients) {
    if (!r || r.fp !== myFp) continue;
    const ek_ct_b64 = _b64(r.ek_ct);
    const nonce_b64 = _b64(r.nonce);
    const ct_b64 = _b64(r.ct);
    const plain = await open(myKyberSecret, ek_ct_b64, nonce_b64, ct_b64);
    if (!plain) return null;
    let epochKey;
    try { epochKey = _b64d(plain); } catch (e) { return null; }
    if (epochKey.length !== 32) return null;
    return { epoch, epochKey };
  }
  return null;
}

async function _aesKey(rawKey32) {
  return crypto.subtle.importKey('raw', rawKey32, { name: 'AES-GCM' }, false, ['encrypt', 'decrypt']);
}

/** AES-256-GCM encrypt a UTF-8 string under the epoch key. Returns `{nonce, ct}`. */
export async function aesGcmEncrypt(epochKey, plaintext) {
  const key = await _aesKey(epochKey);
  const nonce = crypto.getRandomValues(new Uint8Array(12));
  const ct = new Uint8Array(await crypto.subtle.encrypt(
    { name: 'AES-GCM', iv: nonce }, key, new TextEncoder().encode(plaintext),
  ));
  return { nonce, ct };
}

/** AES-256-GCM decrypt → UTF-8 string, or null on failure (wrong key / tampered). */
export async function aesGcmDecrypt(epochKey, nonce, ct) {
  try {
    const key = await _aesKey(epochKey);
    const plain = await crypto.subtle.decrypt({ name: 'AES-GCM', iv: nonce }, key, ct);
    return new TextDecoder().decode(plain);
  } catch (e) {
    return null;
  }
}

/**
 * Build + sign a `group_msg_v1` — AES-GCM ciphertext under the epoch key.
 * Payload = canonical CBOR `{epoch, nonce, ct}`. The relay can't read it.
 */
export async function buildGroupMsgV1({ groupId, epoch, epochKey, plaintext, authorPublicKey, sign, blake3, createdAt }) {
  const { nonce, ct } = await aesGcmEncrypt(epochKey, plaintext);
  const payload = cborMap([
    [cborText('epoch'), cborUint(epoch)],
    [cborText('nonce'), cborBytes(nonce)],
    [cborText('ct'), cborBytes(ct)],
  ]);
  return buildSignedObject({
    objectType: 'group_msg_v1',
    payload,
    references: [groupId],
    authorPublicKey, sign, blake3,
    createdAt: createdAt ?? Date.now(),
  });
}

/**
 * Parse a `group_msg_v1` payload back to `{epoch, nonce, ct}` (Uint8Arrays).
 * Pair with `aesGcmDecrypt(epochKey, nonce, ct)` to get the plaintext.
 */
export function parseGroupMsgPayload(payloadBytes) {
  let p;
  try { p = decodeCanonicalCbor(payloadBytes); }
  catch (e) { return null; }
  if (!p || typeof p !== 'object') return null;
  return { epoch: p.epoch, nonce: p.nonce, ct: p.ct };
}

/**
 * Parse a `group_epoch_key_v1` payload back to `{epoch, recipients}` where
 * each recipient is `{fp, ek_ct, nonce, ct}` (binary fields as Uint8Array).
 * Used by the creator's rekey-on-join logic to inspect who's already covered.
 */
export function parseGroupEpochKeyPayload(payloadBytes) {
  let p;
  try { p = decodeCanonicalCbor(payloadBytes); }
  catch (e) { return null; }
  if (!p || typeof p !== 'object') return null;
  const recipients = Array.isArray(p.recipients) ? p.recipients : [];
  return { epoch: p.epoch, recipients };
}

/* ── Connection ticket (shared out-of-band: copy/paste or QR) ──
 * Phase 1 carries what a joiner needs to self-admit through any relay:
 * group id + name, the invite id, and the secret. (Phase 4 adds bootstrap
 * peers + kyber pubs for relay-free connection.) It is NOT itself signed —
 * its authority is the creator-signed group_invite_v1 it points at, which the
 * relay/peers already hold and verify. */
export function encodeInviteTicket({ groupId, groupName, inviteId, secret }) {
  const obj = {
    v: 1,
    g: groupId,
    n: groupName,
    i: inviteId,
    s: _b64(secret),
  };
  const json = JSON.stringify(obj);
  // base64url so it is URL/QR-safe.
  return btoa(json).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

export function decodeInviteTicket(str) {
  const b64 = str.replace(/-/g, '+').replace(/_/g, '/');
  const json = atob(b64);
  const o = JSON.parse(json);
  if (!o || o.v !== 1 || !o.g || !o.i || !o.s) throw new Error('invalid invite ticket');
  const secret = Uint8Array.from(atob(o.s), (c) => c.charCodeAt(0));
  return { groupId: o.g, groupName: o.n || '', inviteId: o.i, secret };
}
