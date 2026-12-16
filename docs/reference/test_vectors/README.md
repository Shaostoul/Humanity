# Conformance Test Vectors

**Checked against the code 2026-12-16:** objects are signed with **Dilithium3 / ML-DSA-65**, not
Ed25519 ([../cryptography.md](../cryptography.md), "Federation object signing"), and the vectors
here were never generated. The vectors the code is held to are files beside the tests:
`scripts/tests/fixtures/signed-object-canonical-v1.json` (canonical bytes and signed objects all
three apps must read alike) and the cross-language known-answer scripts `just group-kat`,
`just vote-kat` and `just mod-kat`.

## Purpose
Provide byte-level test vectors that all implementations must pass.
These vectors prevent protocol drift and ensure long-term interoperability.

## What must be tested
Every implementation must be able to:
- produce canonical CBOR bytes for an object
- compute object_id using BLAKE3
- verify Ed25519 signatures on objects
- compute block_id using BLAKE3
- reject non-canonical encodings that would hash differently

## Rules
- Test vectors are normative.
- If a vector is wrong, add a corrected vector and mark the old one as deprecated, do not delete history.
- Any protocol change requires a new protocol version boundary and a new vector set.

## Files
- object_hash_and_signature_vectors.md
  - canonical CBOR examples
  - object_id expected values
  - signature expected values
  - negative cases

- block_hash_vectors.md
  - raw bytes examples
  - block_id expected values
