# Client-Side Identity Keys With Server Verification

## Status
Accepted

**Checked against the code 2026-12-11:** the principle holds (keys stay on the device; servers
verify signatures), but parts of the Decision below were never built that way:
- **No server-issued session tokens.** Every identity-keyed request carries its own Dilithium3
  signature, naming the server, fresh and used once (`src/relay/signed_request.rs`;
  `docs/reference/cryptography.md`, "Signed requests"), and a WebSocket is bound only after the
  app signs the server's nonce challenge ("Sign-in"). The one token is a per-socket upload token
  used on file routes only ([../network/transport_security.md](../network/transport_security.md)).
- **Devices.** The identity key is derived from the recovery phrase, so a restored device holds
  the same key. A person may also add another key under their name on a server with a link code,
  and list, label and revoke those keys (`handle_device_list_request`, `handle_device_label`,
  `handle_device_revoke` in `src/relay/handlers/msg_handlers.rs`). There is no separate device key
  bound into a token.
- **Recovery.** The 24-word recovery phrase, and recovery through trusted people (built
  2026-10-21, [recovery-through-trusted-people.md](recovery-through-trusted-people.md)).
- **Protection at rest.** No passkeys or hardware keys yet: the desktop keeps the seed in a
  passphrase vault (AES-256-GCM, PBKDF2-SHA-256 at 600,000 rounds), optionally remembered by the
  OS keychain, and the Android app in the Android key store (`docs/reference/cryptography.md`).

## In a browser

*Written with the code, 2026-12-22 (BUG-621): `web/shared/key-store.js`, which every page that uses the
key loads first; held by `scripts/tests/identity-unlock-web.test.js`.*

The whole account is one 32-byte seed, and the browser keeps it in one form at a time:

- **No passphrase set** (as every account starts): readable, in this browser's storage. Anyone who can
  open that storage has the account, and Settings, Security says so.
- **A passphrase set** (Chat, the account menu, Lock my account): only sealed with it. The sealed copy is
  written, read back and opened before the readable one goes, so a browser whose storage is full loses
  nothing.

**Unlocking.** The first page that needs the key asks for the passphrase, once. The key then stays open
in the tab, and other tabs of the site get it from there. It locks again when the last tab is closed;
after the time chosen in Settings, Security without a touch, a key press or a scroll (30 minutes unless
another is chosen, or never); and with Lock now. Locking starts every open page over, so nothing made
from the key is left in them. It never locks during a call, when nobody touches the page.

**What it does and does not protect.** While the key is locked, whoever opens the browser's storage gets
nothing they can use without the passphrase. While it is open, the seed is readable to anything that can
run in the site's pages, which is why the site runs no inline script and no script of other sites. A
closed tab brought back by the browser brings its storage back too, so the carried copy is refused after
two minutes without a page (unless the browser itself had put the page to sleep), and removed.

**A forgotten passphrase.** Nobody can open the sealed copy. The recovery phrase brings the account back;
without it, the person can choose a new account, which is a different one, and the sealed copy is left
where it is. The site never makes a new account by itself in place of a locked one.

An account restored from its phrase or a backup file starts with no passphrase.

## Context
Humanity OS needs:
- offline-first operation
- cross-device use (desktop, game, web)
- secure account validity and device revocation
- resistance to impersonation
- privacy-preserving communication modes, including private spaces

If the server can decrypt user private identity keys, then:
- a server breach compromises all user identities
- server operators (or attackers) can impersonate users
- end-to-end encryption cannot be meaningfully guaranteed

Offline-first also requires that users can sign actions without server availability.

## Decision
User identity is represented by a cryptographic keypair.

- The private identity key is created and used on the client.
- The server stores only the public identity key and account status.
- The server never needs to decrypt user private identity keys.
- Clients sign actions (messages, posts, updates). Servers verify signatures.
- Each device has a device key (or equivalent enrollment proof) that can be revoked.
- Server-issued session tokens are short-lived and bind:
  - user identity
  - enrolled device
  - permissions
  - expiration

Key recovery uses encrypted backups:
- the server may store encrypted key material as a backup artifact
- the server cannot decrypt the backup artifact without client-held secrets

Preferred protection for identity keys is a non-exportable mechanism (passkeys or hardware keys).
Where not available, use an encrypted keystore unlocked locally.

## Consequences

### Positive
- Server compromise does not automatically enable universal impersonation.
- Offline-first signing works without server access.
- End-to-end encryption is compatible with the identity model.
- Device-level revocation is possible.

### Negative
- Key recovery is harder and must be designed carefully.
- Users can lose keys if recovery is poorly implemented.
- Web clients require careful local decryption and secure storage handling.

### Non-negotiable requirements created by this decision
- All user-generated actions must be verifiable by signature.
- Server endpoints must reject unsigned or invalidly signed actions.
- Device enrollment and revocation must exist.
- Recovery procedures must be documented and tested.

## Rejected alternatives

### Server-held private keys
Rejected because it allows server-side impersonation and catastrophic breach impact.

### Password-only identity without cryptographic signing
Rejected because it weakens offline-first operation and makes tamper-proof attribution harder.

### Shared single key across all devices without device revocation
Rejected because compromise of one device compromises all devices indefinitely.

## Follow-up tasks
- Define device enrollment and revocation flows.
- Define encrypted backup format and recovery steps.
- Define minimum acceptable client key storage mechanisms for each platform.
