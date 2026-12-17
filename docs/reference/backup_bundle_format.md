# Backup Bundle Format

**Checked against the code 2026-12-16: not built as specified.** No portable backup bundle with
XChaCha20-Poly1305 exists, and nothing in the code encrypts with XChaCha20-Poly1305 (the object
format still accepts the payload label `xchacha20poly1305_v1` as opaque bytes; nothing makes one). A person's account is
restored from the recovery phrase; a relay's backups are sealed with AES-256-GCM (and the server
script's AES-256-CBC copies). The algorithms the code really uses are in [cryptography.md](cryptography.md) ("Backups at
rest", "Vault encryption").

## Purpose
Define a portable encrypted backup bundle for:
- profile migration
- multi-device restore
- resilience against local corruption

## Bundle properties
- Encrypted at rest.
- Integrity-protected.
- Versioned.

## Contents (recommended)
- encrypted database snapshot
- encrypted outbox queue (optional)
- block store manifest (list of block_ids and sizes)
- identity metadata (public keys, device enrollment metadata)
- sync cursors

Do not include plaintext private keys.

## Format
- Container: a single file bundle
- Internal structure:
  - header (version, algorithms, creation time)
  - encrypted payload section
  - authentication tag / integrity section

Encryption:
- XChaCha20-Poly1305 over the payload section.
Key derivation:
- Argon2id from a user-provided passphrase or recovery secret.

## Restore procedure
1. Verify integrity.
2. Decrypt locally.
3. Restore database and outbox.
4. Restore block manifest.
5. Fetch missing blocks from server or peers as needed.
