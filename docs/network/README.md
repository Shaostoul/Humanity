# Network

Protocol and architecture specifications for the Humanity Network, covering transport, sync, federation, security, and real-time communication.

## Contents

Real, shipped protocol/infrastructure docs (cross-checked against `src/relay/`,
`src/net/`, and CLAUDE.md as of 2026-06-30):

**Checked against the code 2026-12-11:** the `social_graph.md` line (follows and DMs), the
`voice_video_streaming.md` line (live video shipped) and the `file_sharing.md` line
(device-to-device big files built).

- `file_sharing.md`, Peer-to-peer file sharing, the first draft (device-to-device big files have been built since 2026-10-11 through the server's call forwarder, `src/net/file_link.rs`; the current design is `docs/design/file-transfer-at-scale.md`)
- `native_voice.md`, Native (Rust desktop) voice chat implementation reference (shipped)
- `object_format.md`, Signed-objects wire format underlying P2P groups, governance, and credentials (shipped)
- `scope.md`, Network scope, surfaces, and non-goals
- `server_federation.md`, Server federation design (trust tiers + profile gossip shipped; signed root registry is forward design)
- `snapshot_delta_recovery.md`, Multiplayer snapshot/delta desync recovery
- `social_graph.md`, Follows/friends/DM model (its follows table and DM wire are out of date: the relay's `follows` table was dropped 2026-08-24, and DMs are sealed-sender v2 mail in a server mailbox, `dm_put` in `src/relay/relay.rs`; P2P routing tiers are forward design)
- `transport_security.md`, Transport and protocol-layer security (replay resistance, abuse controls)
- `unified_comms_sidebar_plan.md`, Unified communications sidebar plan
- `voice_video_streaming.md`, Voice, video, and livestreaming protocols (voice shipped; live video shipped v0.853 as a one-to-many fanout through the server, `src/relay/live.rs`, see `docs/design/streaming.md`; an SFU and the rest are forward design)
- `web_client_constraints.md`, Web client technical constraints

Sixteen other files in this folder (`api_and_endpoints.md`,
`authority_model.md`, `architecture.md`, `hybrid_replication.md`,
`indexing.md`, `membership_and_roles.md`, `memory_sync.md`,
`notifications_model.md`, `object_type_schemas.md`, `offline_first_sync.md`,
`protocol_versioning.md`, `realtime_relay_protocol.md`,
`realtime_transport.md`, `space_creation_and_governance_objects.md`,
`space_policy_format.md`, `tailnet_onboarding.md`) were removed 2026-06-30 —
they described a "spaces"/generic-object-forum/session-token/Tailscale design
that was never built. The real system that got shipped instead is P2P groups
(`docs/design/p2p-groups.md`), governance proposals/votes and credentials
(`src/relay/storage/governance.rs`, `credentials.rs`), and simple
channel/server membership (`server_members` table) — see `object_format.md`
above for the actual signed-object substrate those use.
