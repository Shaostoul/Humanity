# Object Format

> **Shipped.** This is the real, implemented wire format for the Humanity Network
> signed-objects substrate (`crates/humanity-protocol/src/object.rs`, `src/relay/api_v2_objects.rs`).
> `crates/humanity-protocol/src/object.rs` itself points back at this file as its canonical spec —
> keep them in sync. Consumers in production today: P2P groups
> ([docs/design/p2p-groups.md](../design/p2p-groups.md): `group_v1`, `group_member_v1`,
> `group_invite_v1`, `group_join_v1`, `group_disband_v1`, `group_epoch_key_v1`,
> `group_msg_v1`), governance proposals/votes (`proposal_v1`, `vote_v1`,
> `src/relay/storage/governance.rs`), and the credentials/trust graph (`vouch_v1`,
> `member_v1`, `revocation_v1`, `withdrawal_v1`, `dispute_v1`,
> `src/relay/storage/credentials.rs`), signed moderation (`mod_action_v1`, `space_policy_v1`:
> built by `crates/humanity-protocol/src/moderation.rs`, taken in by the relay since v0.1299.0 in
> `src/relay/storage/moderation.rs`, and carried by every hide-and-keep action,
> `src/relay/handlers/held.rs`; [docs/design/signed_moderation_logs.md](../design/signed_moderation_logs.md)),
> and the Market directory (`provider_v1`, `offering_v1`, v0.1140: validated by
> `crates/humanity-protocol/src/market_payloads.rs` against `schemas/provider.toml` and
> `schemas/offering.toml`). There is no separate forum/thread/post object
> family in code; do not reintroduce one here without shipping it first.
>
> **Checked against the code 2026-12-11:** the consumers list above gained the signed
> moderation and Market object kinds, which it left out.
>
> **Checked against the code 2026-12-13 (BUG-517):** the validation rules below now say how
> every app reads an object (one field reader, one decoder, the door's rule), which they did not.

## Purpose
Define the canonical data formats used for:
- P2P groups, governance proposals/votes, and credentials/trust objects
- offline-first storage and synchronization
- peer-to-peer replication (P2P groups) and relay gossip (federation)
- verification and integrity checks

All shareable content is represented as immutable signed objects.
Large attachments (voice/file transfer) use separate mechanisms; see
[native_voice.md](native_voice.md) and [file_sharing.md](file_sharing.md).

## Normative standards
Canonical encoding is implemented in `crates/humanity-protocol/src/encoding.rs` (Rust) and
`web/shared/canonical-cbor.js` (JS), locked byte-identical by
`scripts/group-object-kat.mjs`.

Algorithms:
- Canonical encoding: Canonical CBOR
- Hash: BLAKE3
- Signatures: **ML-DSA-65 (Dilithium3)**, FIPS 204 (see CLAUDE.md "Cryptography"
  table). Ed25519 is not used for objects; it is retained only for the legacy
  migration bridge and the optional Solana wallet, neither of which are objects.

## Definitions
- Object: a signed, immutable record with structured payload.
- Block: raw bytes addressed by cryptographic hash.
- object_id: BLAKE3 hash of canonical object bytes.
- block_id: BLAKE3 hash of block bytes.
- Canonical bytes: Canonical CBOR encoding.

## Immutability
Objects are immutable.
Edits are new objects referencing prior objects.

## Object structure (logical fields)
Objects are encoded as a CBOR map with these fields (matches `Object` in
`crates/humanity-protocol/src/object.rs` exactly):

- protocol_version: integer
- object_type: text
- space_id: optional text (scoping field; used by governance proposals, not a
  general "community" object — no `space_create`/`space_policy` object types exist)
- channel_id: optional text
- author_public_key: bytes (1952-byte Dilithium3 public key)
- created_at: optional integer (informational only)
- references: array of text (object_id strings)
- payload_schema_version: integer
- payload_encoding: text, one of the two below; any other is refused
  - "cbor_canonical_v1" for plaintext payload
  - "xchacha20poly1305_v1" for ciphertext payload (defined for object-level encryption,
    which no app writes today; group messages instead use their own AES-256-GCM
    epoch-key scheme within the plaintext payload, see p2p-groups.md)
- payload: bytes
  - when payload_encoding is cbor_canonical_v1: EXACTLY the canonical CBOR encoding of
    what it holds (no repeated key, keys in canonical order, shortest integers and
    lengths, no indefinite length, no float, no tag, nothing left over: the rules in
    [canonical_cbor_rules.md](../reference/canonical_cbor_rules.md)). A number with a
    fraction (a price, a coordinate) is decimal text, never a float.
  - ciphertext bytes when payload_encoding is xchacha20poly1305_v1, opaque to every reader
- signature: bytes (3309-byte Dilithium3 signature)

## Canonical bytes for hashing and signing
Canonical object bytes are:
- the Canonical CBOR encoding of the entire object map, including signature field bytes.

Object identifier:
- object_id = BLAKE3(canonical_object_bytes)

## The JSON form
On the wire (`POST /api/v2/objects`, a served object, a peer's push in a P2P group, an
organisation's carried text) an object is JSON: the fields above by name, the three byte fields
as `author_public_key_b64`, `payload_b64` and `signature_b64`. Every app reads it the ONE way
(BUG-517, 2026-12-13; organisations since BUG-516): Rust `object_from_json` in
`crates/humanity-protocol/src/object.rs` (the relay's door, the desktop), its website twin
`submissionFields` in `web/shared/pq-object.js`:
- no field is filled in: `protocol_version`, `object_type`, `author_public_key_b64`,
  `references`, `payload_schema_version`, `payload_encoding`, `payload_b64` and
  `signature_b64` must be there; `space_id` and `channel_id` are absent, null or text,
  `created_at` absent, null or a number;
- each number is a whole number from 0 to 2^53 - 1, however it is written (`1.0` is `1`),
  because the website reads every JSON number as a double (`strict_json::whole_number`, the
  website's `HosStrictJson.wholeNumber`);
- base64 is standard base64 in its one form (padded, no spaces or line breaks, nothing in the
  unused bits: `strict_json::canonical_b64`, the website's `HosStrictJson.canonicalB64`);
- a field written twice counts as its last (what serde_json and JSON.parse both do); fields not
  listed here (a served object's `object_id`, `received_at`) are not read.

## Validation rules (as enforced by `put_signed_object`, `src/relay/storage/signed_objects.rs`)
An object is accepted only if:
1. It is read from its JSON form as above (`object_from_json`, called by `post_object` in
   `src/relay/api_v2_objects.rs`; a linked server's gossip carries the same fields).
2. It is in its one form (`Object::check_canonical`, from a submission and from gossip alike):
   every number at most 2^53 - 1, a payload encoding this page defines, and a
   `cbor_canonical_v1` payload exactly the canonical encoding of what it holds (the one decoder,
   `encoding::from_canonical_bytes`; the website's is `decodeCanonicalCbor`). Refused with 400.
3. `author_public_key` is exactly 1952 bytes (Dilithium3 public key length).
4. `payload` is at most `MAX_SIGNED_OBJECT_PAYLOAD` (256 KiB).
5. The Dilithium3 signature verifies over the canonical object bytes
   (signable bytes = canonical CBOR with the signature field zero-filled), the envelope rebuilt
   from the fields as read and the payload the bytes as sent, never re-encoded.
6. Per-`object_type` structural checks pass where they exist (e.g. `group_v1`/
   `group_member_v1` roster rules in `groups_p2p.rs`, `vote_v1`/`proposal_v1`
   tallying rules in `governance.rs`, revocation/withdrawal/dispute checks in
   `signed_objects.rs`).
7. Per-author submission rate limit is respected (30 objects / 60s, see
   `post_object` in `api_v2_objects.rs`).

The desktop and the website apply rules 1, 2 and 5 to an object they are handed rather than
served by their own relay (a peer's push: `humanity_protocol::object::verified_object_from_json`,
twin `verifyObjectSubmission`), so all three keep the same objects. The shared fixture
`scripts/tests/fixtures/signed-object-canonical-v1.json` holds the three to one answer.

A row stored before rule 2 existed (2026-12-13) may hold a payload not in its one form. Every
read-back of a stored payload goes through `signed_objects::stored_payload`: such a row is
skipped, never read the old way and never fatal, and the relay's log names it by its object id.

There is no separate "moderation action" object type or space-authority-set
enforcement layer today; governance for the objects that exist (P2P groups,
governance votes, credentials) is described in
[docs/design/p2p-groups.md](../design/p2p-groups.md) and
[docs/design/signed_moderation_logs.md](../design/signed_moderation_logs.md).

## Ordering and duplication
- Transport is at-least-once.
- Clients must deduplicate by object_id (`put_signed_object` is INSERT-OR-IGNORE:
  resubmitting a known object returns `stored: false`, not an error).
- Timestamps (`created_at`) are informational and must not define authoritative ordering.

## Federation gossip
A newly-stored, locally-submitted object is gossiped to federated peers
(`gossip_signed_object`, `src/relay/handlers/federation.rs`). Objects received
from a peer are re-verified locally before storage; a relay never trusts a
peer's claim that an object is valid.

## Forward compatibility
- Unknown `object_type`: the signature and size checks above still apply; the
  object is stored (available via `GET /api/v2/objects`) even if no client
  currently renders it. There is no "strict vs permissive" mode switch in code.
- `payload_schema_version` is currently informational per object type; no
  central schema-version enforcement table exists.
