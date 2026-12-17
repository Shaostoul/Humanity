# Web Client Constraints

**Checked against the code 2026-12-16.** These rules hold, with one gap to know. Realtime goes
through the relay (WebSocket), and the website accepts no inbound connections (calls go through
the relay's own call forwarder, so people in a call see only the server's address:
`docs/admin/call-forwarder.md`). The browser keeps DM history and other local
state in IndexedDB, and asks the browser to keep the site's data; when the browser will not promise
that, the chat page says so (`web/chat/crypto.js`, `web/chat/chat-storage-card.js`). The site's
Content-Security-Policy is `script-src 'self'` with no inline script since 2026-11-20
(`scripts/nginx/humanity.conf`). **The gap:** the identity's key is kept in plain form in
localStorage (`humanity_key_backup`) until the person sets a passphrase; then it is wrapped with
WebCrypto (the "Vault encryption (web)" row of `docs/reference/cryptography.md`) and the plain copy
can be removed (`removeUnwrappedKey`). So "local key material must be protected" is true only once a
passphrase is set (`docs/design/privacy-notice.md` says the same).

## Purpose
Define rules and limitations for the browser client so it remains correct and predictable.

## Constraints
- Browsers cannot reliably run background tasks.
- Storage is quota-limited and may be cleared by the user agent.
- Network connectivity may be suspended when tabs sleep.

## Required behaviors
- Relay-first for realtime.
- Store encrypted local state in IndexedDB where possible.
- Treat local cache as best-effort; server feeds remain the recovery source.
- Never require the web client to accept inbound connections.

## Security requirements
- Local key material must be protected using WebCrypto.
- Do not log decrypted private payloads.
- Use strict content security policy in the web application.
