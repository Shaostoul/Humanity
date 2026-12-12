# Network Scope

## Purpose
Define the scope, surfaces, and non-goals of the Humanity OS communication and community network.

**Checked against the code 2026-12-11:** roles (a data-driven `roles` table), direct messages
(a server mailbox), attachments and device-to-device big files, calls (through the server's call
forwarder by default), and device management (linked devices can be listed, labelled and revoked).

## System name
Humanity Network (implementation name). Part of Humanity OS.

## Required surfaces

### Community
- Servers (federated, each independently operated) and channels within them —
  see [server_federation.md](server_federation.md). There is no separate
  "space" governance-object layer in code; a `space_id` field exists only as
  an optional scoping tag on governance proposals (`src/relay/storage/governance.rs`).
- Membership and roles (server-scoped): members in the `server_members` table, roles as data
  with capabilities and limits in the `roles` table (`src/relay/storage/roles.rs`,
  [docs/design/roles-system.md](../design/roles-system.md))
- Reactions, pins, threads (message replies)
- Mentions
- Search (`GET /api/search`, shipped)

### Messaging
- Channels
- Direct messages: sealed-sender v2, left in the recipient's mailbox on the server (`dm_put`,
  `src/relay/relay.rs`; `src/relay/storage/dms.rs`). [social_graph.md](social_graph.md) holds
  the friendship principles; its DM model is out of date
- Presence
- Notifications

### Content
- Attachments (`POST /api/upload`, server-stored), and device-to-device big files, built
  2026-10-11: a WebRTC data channel through the server's call forwarder, nothing stored on the
  server (`src/net/file_link.rs`; the design is
  [docs/design/file-transfer-at-scale.md](../design/file-transfer-at-scale.md), whose first
  draft was [file_sharing.md](file_sharing.md))
- Signed-objects substrate for P2P groups, governance, and credentials (see
  [object_format.md](object_format.md))

### Clients
- Native desktop client (Rust/egui)
- Web client

## Operating modes
- Hybrid transport: calls and voice rooms use WebRTC (shipped, see
  [native_voice.md](native_voice.md)), carried by default through the server's own call
  forwarder so nobody sees another's network address; a person may choose Direct, device to
  device (`src/net/call_connection.rs`, `src/relay/call_forwarder.rs`). P2P groups
  (`docs/design/p2p-groups.md`) are sealed signed objects the relay stores and serves. Relay
  fallback is mandatory.
- Central services: identity signature verification, relay, abuse controls.
  Identity is the Dilithium3 keypair derived from the user's BIP39 seed; there is no
  sign-up with an email, phone number or password. A person's linked devices can be listed, labelled and revoked
  (`handle_device_list_request`, `handle_device_label`, `handle_device_revoke` in
  `src/relay/handlers/msg_handlers.rs`).

## Trust boundaries
- Client signs actions; server verifies.
- Private identity keys remain client-side.
- Governance/moderation for the objects that have it today (P2P groups,
  governance votes) is enforced by signed, append-only logs — see
  `docs/design/signed_moderation_logs.md`.

## Non-goals
- Guaranteed deletion in decentralized replication.
- Anonymous global chat without moderation controls.
- Global consensus ledger or blockchain dependency (Solana is used only for
  the optional wallet feature, not network consensus).
- Perfect metadata secrecy.

## Success criteria
- A user can participate from desktop and web with one identity.
- Spam and abuse are containable per-channel and per-server with platform safeguards.
- Transport failures degrade gracefully without data loss.
