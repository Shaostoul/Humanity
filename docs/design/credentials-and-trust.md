# Credentials, DIDs, trust and selective disclosure: the /api/v2 identity layer as it exists

**Status (2026-12-11):** built on the relay in April 2026 (v0.101.0 credentials, v0.102.0 the trust
score, v0.103.0 governance weighting, v0.110.0 the liveness schema, v0.111.0 to v0.112.0 the
selective-disclosure verifier, v0.117.0 issuer trust, v0.118.0 the agent dashboard routes, all
2026-04-24 to 2026-04-26 by `git log`). **Much of it has no caller.** Two parts are live for
people: DID resolution (the add-a-person link in both apps) and the trust score (it weights every
governance vote, and the website's Directory page shows it). No app issues a credential, nothing
calls the selective-disclosure or liveness routes, and three storage parts are written or served
but never read by anything a person reaches (section 6). Whether to keep, finish or remove the
unused parts is the operator's decision.
**Code:** `src/relay/api_v2_did.rs`, `api_v2_credentials.rs`, `api_v2_trust.rs`, `api_v2_zk.rs`,
`api_v2_liveness.rs`, `api_v2_ai.rs`, `api_v2_agents.rs`; storage `src/relay/storage/dids.rs`,
`credentials.rs`, `trust_score.rs`, `issuer_trust.rs`, `governance.rs` (the vote weight),
`reputation.rs`, `agent_sessions.rs`, the hooks in `signed_objects.rs`; shared
`crates/humanity-protocol/src/did.rs`, `merkle_disclosure.rs`, `object.rs`.
**Data:** `data/identity/trust_weights.ron` and `data/identity/schemas.ron` exist, but no code reads
either (section 6).
**Related:** [identity.md](identity.md) (the key is the identity), [object_format.md](../network/object_format.md)
(signed objects), [storage-architecture.md](storage-architecture.md) (the object table),
[cryptography.md](../reference/cryptography.md) (rows "DID derivation" and "Federation object
signing"), [kiss-pass.md](kiss-pass.md) (found two of these wire shapes unparsed),
[desktop-network-client.md](desktop-network-client.md).

## 1. What it is for

The April 2026 plan behind this code wanted a portable reputation layer: people and institutions
issue each other signed credentials ("this key is a member", "I vouch for this person", "this AI is
run by that human"), anyone can look up a person by a short identifier (a DID, a decentralised
identifier), a server computes a transparent trust score from the credentials and activity it has
seen, governance votes are weighted by that score, and a person can prove one fact from a
credential without revealing the rest (selective disclosure).

What exists today is the relay half of that plan. The apps use only the lookup and, indirectly, the
score.

## 2. How it works

### 2.1 Signed objects are the substrate

Everything here rides on signed objects: a typed, canonically encoded payload signed by its
author's Dilithium3 key (cryptography.md, "Federation object signing"), posted to
`POST /api/v2/objects` (`src/relay/api_v2_objects.rs`), verified, and stored in `signed_objects`.
The relay accepts any well-signed object, at most 30 a minute per author. On storing,
`signed_objects.rs` runs per-type hooks: P2P groups, governance proposals and votes, and the
credential, revocation, withdrawal and dispute hooks below.

### 2.2 DIDs and their resolution (live)

A DID is `did:hum:` followed by a base58 short hash of the person's Dilithium3 public key; the exact
derivation is cryptography.md's "DID derivation" row (`crates/humanity-protocol/src/did.rs`).

`GET /api/v2/did/{did}` (`api_v2_did.rs`, `Storage::resolve_did` in `storage/dids.rs`) answers the
current public key, its fingerprint, the source of the answer, first and last seen, and the
object count. It looks first in `signed_objects` by author fingerprint, then falls back to the
member roster (`server_members.did_fp`, filled at start by `backfill_member_did_fp`), since most
members never publish an object: before the fallback, 3 of 43 live members resolved. The roster's
key was proven at sign-in, so the answer about the key is sound; only the history is thinner.

**Callers:** the add-a-person link and QR code in both apps resolve a code to a key this way
(`src/gui/pages/chat/people/add_link.rs:175`, `web/shared/add-link.js`, `web/chat/chat-people.js:431`),
and the website's Directory page (`web/pages/identity-app.js`).

### 2.3 Credentials (relay only; no app issues one)

A credential is a signed object whose type names a subject (`storage/credentials.rs`
`extract_subject_did`): self-issued types where the subject is the author (`member_v1`,
`account_age_v1`, `ai_introduction_v1`, `subject_class_v1`) and issued types with
`payload.subject_did` (`vouch_v1`, `verified_human_v1`, `skill_endorsement_v1`, `graduation_v1`,
`employment_v1`, `controlled_by_v1`, `role_v1`, `juror_v1`, `trust_score_v1`, `ai_consent_v1`,
`attested_session_v1`, `liveness_v1`). The list is a `match` in code.

- **Issue**: post the object; `index_credential` adds a row to `vc_index` (issuer, subject,
  schema, issued, expires).
- **Revoke**: a `revocation_v1` referencing it, honoured only from the original issuer.
- **Withdraw**: a `withdrawal_v1`, honoured only from the subject (hidden from display, still
  valid; the Accord's consent rule).
- **Dispute**: a `dispute_v1`, which lowers the issuer's trust (2.5).
- **Read**: `GET /api/v2/credentials` (filters `subject`, `issuer`, `schema`, include revoked or
  withdrawn, `limit`) and `GET /api/v2/credentials/{vc_object_id}`. To verify one, fetch its object
  and check the signature locally.

**Callers:** the website's Directory page lists a DID's credentials (`enrichDid` in
`web/shared/pq-identity.js`). No app builds any of these object types (searched 2026-12-11 across
`web/`, `src/gui/`, `src/net/`, `src/engine/`: `vouch_v1` appears only in a comment example in
`pq-identity.js`), so in practice `vc_index` holds only what someone posted by hand.

### 2.4 The trust score (live through governance)

`GET /api/v2/trust/{did}` (`api_v2_trust.rs`, `Storage::get_trust_score` in
`storage/trust_score.rs`) returns a total from 0 to 1, six sub-scores and the raw inputs (shown on
purpose, so anyone can recompute it), computed on read and kept for 5 minutes in `trust_scores`
(`?fresh=true` recomputes). Each sub-score is `x / (1 + x)` of a count:

| Sub-score | Weight | Input | Today |
|---|---|---|---|
| vcs | 0.30 | live credentials about the DID (5 gives 0.5) | 0 for everyone, since no app issues one |
| vouching_graph | 0.25 | distinct issuers of `vouch_v1` about it (3 gives 0.5) | 0 |
| activity_diversity | 0.15 | distinct object types the DID published in 90 days (4 gives 0.5) | votes, group objects |
| age | 0.10 | days since `server_members.joined_at` (60 gives 0.5) | real |
| economic_stake | 0.10 | none: hard-coded 0 ("Phase 6 will populate") | 0 |
| reputation | 0.10 | none: hard-coded 0 (no DID bridge) | 0 |

The weights are constants in the file (`W_VCS` and the rest, `WEIGHTS_VERSION` 1).

**Where it matters:** `storage/governance.rs` snapshots the voter's score as the vote's weight
when a `vote_v1` is stored, capped at 0.95 (`MAX_VOTE_WEIGHT`), and tallies sum the weights
(`yes_weight`, `no_weight`, `abstain_weight`). Governance voting is live in both apps, so unless
someone posted credentials by hand, every vote today weighs under 0.25 (the activity and age parts
together), set by how long someone has been a member and how many kinds of object they published. The website's Directory page shows the score
and its inputs for a typed DID; the desktop's Identity page (`src/gui/pages/identity.rs`) shows
only text naming the four endpoints and fetches nothing.

### 2.5 Issuer trust (written, never read)

`storage/issuer_trust.rs` keeps, per observing server and issuer DID, a trust value from 0 to 1:
`issuer_trust_good` is called when a credential of a "real" schema is indexed (+0.005), and a
stored `dispute_v1` lowers the disputed issuer through `index_dispute` (-0.02). The plan was for it
to down-weight a bad issuer's credentials in the trust score, but `Storage::issuer_trust` (the
read) is called only by its own tests: the trust score never consults it.

### 2.6 Selective disclosure (no caller)

`POST /api/v2/zk/verify` (`api_v2_zk.rs`) takes the id of a stored presentation object:

- `merkle_disclosure_v1`: real verification (`crates/humanity-protocol/src/merkle_disclosure.rs`).
  The issuer hashes a credential's claim fields into a tree and puts its root (`vc_root`) in the
  credential; the holder later shows one leaf and its path, proving that claim without the rest.
  The code names the hash as BLAKE3; [cryptography.md](../reference/cryptography.md) has no row for
  this yet. The verifier checks that the cited credential exists and carries the same root.
- `stark_presentation_v1`: always answers `"pending"`; the circuit design is deferred.

`GET /api/v2/zk/schema` documents the shapes. Nothing in either app or any script calls either
route, and no app can make a credential with a `vc_root` to disclose from.

### 2.7 Liveness and AI status

- `GET /api/v2/liveness/schema` (`api_v2_liveness.rs`) only documents the `attested_session_v1`
  and `liveness_v1` payload shapes. The file's header describes a `POST /api/v2/liveness/attest`
  that is not registered in the router. No caller.
- `GET /api/v2/ai-status/{did}` (`api_v2_ai.rs`) answers a DID's `subject_class_v1` declaration and
  `controlled_by_v1` binding, for an "AI" badge; the website's Directory page shows it. No app
  issues either object.

### 2.8 Neighbours with no reader

- **Reputation** (`storage/reputation.rs`): `GET /api/reputation/{key}` and
  `/api/reputation/leaderboard` are registered, but nothing calls `add_reputation_event`, so no
  event is ever recorded (its own header says so), and no app calls the routes.
- **Agent sessions** (`api_v2_agents.rs`, `storage/agent_sessions.rs`, v0.118.0): routes for a
  "/agents" dashboard of the repo's AI coordination files (`GET /api/v2/agents/status` reads
  `data/coordination/agent_registry.ron` and `data/coordination/sessions/*.json`;
  `/api/v2/agents/sessions`; an admin-signed `POST /api/v2/agents/override`). No dashboard page
  exists in `web/`, nothing calls the routes, and nothing calls `agent_claim_scope`,
  `agent_heartbeat` or `agent_release_scope`, so the `agent_sessions` table is never written.

## 3. Data and modding

Nothing here is data-driven today. `data/identity/trust_weights.ron` says "Hot-reloadable: edit
this file; relay reloads on next request", and the liveness schema answer tells clients the weights
are tunable there, but `trust_score.rs` uses constants and nothing reads the file.
`data/identity/schemas.ron` is likewise unread: the credential types are a `match` in
`credentials.rs` ("future versions will load this from `data/identity/schemas.ron`"). A modder who
edits either file changes nothing.

## 4. Interfaces

| Route | Auth | Reads / writes | Called by |
|---|---|---|---|
| `POST /api/v2/objects` | object signature | `signed_objects`, the hooks | P2P groups, governance (both apps); credentials only by hand |
| `GET /api/v2/did/{did}` | none | `signed_objects`, `server_members` | add-a-person (both apps), web Directory |
| `GET /api/v2/credentials[/{id}]` | none | `vc_index` | web Directory |
| `GET /api/v2/trust/{did}` | none | `trust_scores`, `vc_index`, `signed_objects`, `server_members` | web Directory; governance internally |
| `GET /api/v2/ai-status/{did}` | none | `ai_status` (`storage/ai_status.rs`) | web Directory |
| `POST /api/v2/zk/verify`, `GET /api/v2/zk/schema` | none | `signed_objects` | nothing |
| `GET /api/v2/liveness/schema` | none | none | nothing |
| `GET /api/v2/agents/status`, `/sessions`; `POST /override` | none; admin signature | files, `agent_sessions` | nothing |
| `GET /api/reputation/{key}`, `/leaderboard` | none | `reputation` tables (always empty) | nothing |

No `/api/v2` route sits behind a server feature switch (`src/relay/features.rs` lists none). The
web helpers are in `web/shared/pq-identity.js` (`window.HumOS.pq`: `resolveDid`, `listCredentials`,
`getCredential`, `getTrustScore`, `getAiStatus`, `getZkSchema`, `getLivenessSchema`, `enrichDid`);
of those, only `resolveDid` and `enrichDid` have a caller.

## 5. Rules that must stay true

- **A revocation counts only from the credential's issuer, a withdrawal only from its subject**
  (`signed_objects.rs` hooks; tests in `storage/credentials.rs`).
- **A trust score always carries its inputs**, so anyone can recompute it (`TrustInputs`).
- **No vote weighs more than 0.95** (`MAX_VOTE_WEIGHT`), and the weight is snapshotted at vote time
  so a tally replays the same (`storage/governance.rs` tests).
- **A DID's key comes only from a proven source**: a verified object's author or a key that passed
  the sign-in challenge.
- Tests: the `#[cfg(test)]` modules in `storage/credentials.rs`, `trust_score.rs`, `dids.rs`,
  `issuer_trust.rs`, `governance.rs`, and `crates/humanity-protocol/src/merkle_disclosure.rs`.

## 6. Limits and known gaps

- **No app issues a credential.** Every credential type, revocation, withdrawal and dispute exists
  only as relay-side indexing; the website's Directory shows an empty credentials list for
  everyone unless someone posted objects by hand.
- **Governance weights rest on two of six inputs.** With no credentials, no stake and no
  reputation, a vote's weight is age and activity only, under 0.25. Changing that (or
  making every vote weigh the same) is a governance decision for the operator.
- **Nothing resists one person issuing from many keys**: the vouching sub-score counts distinct
  issuing keys, and issuer trust, which was meant to down-weight bad issuers, is never read.
- **Issuer trust is written but never read** (2.5).
- **Selective disclosure and liveness have no caller**; STARK presentations always answer
  "pending". [kiss-pass.md](kiss-pass.md) (2026-11-29, "Wire shapes nothing parses") already
  lists `api_v2_liveness::AttestedSessionPayload` and `api_v2_zk::StarkPresentationPayload`.
- **`POST /api/v2/liveness/attest`** is described in `api_v2_liveness.rs` but not routed.
- **The desktop's Identity page fetches nothing**: it is a static description of the endpoints,
  so the two apps' Directory pages differ (web fetches, native does not), a dual-UI parity gap.
- **`data/identity/trust_weights.ron` and `schemas.ron` are unread**, and the first claims to be
  hot-reloadable; `docs/STATUS.md` (its "Multi-layer trust score" row) also says the weights are
  tunable there.
- **Reputation and agent sessions** are served or routed but never written (2.8).
- **The Merkle disclosure hash has no row in cryptography.md.**

Suggestion (mine, for the operator to weigh under "Keep It Stupid Simple"): keep DID resolution
(live and load-bearing) and decide the trust score together with governance; the candidates for
removal are the zk, liveness and agent-session routes and tables, issuer trust, reputation, and
the two unread data files, or else a written plan to wire them. None of this is changed here.

## 7. What is next

Written plans only: PRIORITIES TIER 4 item 2, "STARK selective disclosure. The scaffold exists;
circuit design deferred" (also `[future]` in [ROADMAP.md](../ROADMAP.md)). No written plan
schedules credential issuing in the apps, issuer trust, economic stake or the reputation bridge;
the code's own comments ("Phase 2.5", "Phase 5", "Phase 6") refer to the April 2026 plan, which is
not a current document.

## 8. Where to look

- `src/relay/api_v2_did.rs`, `src/relay/storage/dids.rs`, `crates/humanity-protocol/src/did.rs`:
  DIDs.
- `src/relay/api_v2_credentials.rs`, `src/relay/storage/credentials.rs`: the credential index.
- `src/relay/storage/signed_objects.rs`: the per-type hooks (index, revoke, withdraw, dispute,
  issuer trust).
- `src/relay/api_v2_trust.rs`, `src/relay/storage/trust_score.rs`: the score.
- `src/relay/storage/governance.rs`: `MAX_VOTE_WEIGHT`, the weighted tally.
- `src/relay/storage/issuer_trust.rs`: issuer trust.
- `src/relay/api_v2_zk.rs`, `crates/humanity-protocol/src/merkle_disclosure.rs`: disclosure.
- `src/relay/api_v2_liveness.rs`, `src/relay/api_v2_ai.rs`, `src/relay/api_v2_agents.rs`,
  `src/relay/storage/agent_sessions.rs`, `src/relay/storage/reputation.rs`: the rest.
- Callers: `web/shared/pq-identity.js`, `web/pages/identity-app.js`, `web/shared/add-link.js`,
  `src/gui/pages/chat/people/add_link.rs`, `src/gui/pages/identity.rs`.
