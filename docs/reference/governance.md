# Governance and Moderation

> **Checked against the code 2026-12-16:** a goal, not yet the system. The signed moderation log
> is designed in [signed_moderation_logs.md](../design/signed_moderation_logs.md); its first rung
> (`crates/humanity-protocol/src/moderation.rs`: `mod_action_v1` and `space_policy_v1`, built and
> signed by the moderator's own app) encodes the objects and enforces nothing yet. Today the relay
> carries out `/ban`, `/kick` and `/mute` itself, and clients do not verify moderation actions.
> Changes made through the admin action registry are recorded in the server's admin log
> (`src/relay/storage/admin_log.rs`), which is not signed.

## Purpose
Define space governance, authority declaration, and moderation as verifiable state.

## Space sovereignty
- Each space declares:
  - rules
  - authority set (owner/admin/moderator keys)
  - membership policy
  - anti-abuse thresholds

## Signed moderation log
Moderation actions are append-only and signed by authorized keys.
Action types include:
- ban/unban identity keys
- mute/limit identities
- hide/quarantine content object hashes
- role grants/revocations
- membership approvals/removals
- rule and authority updates

## Client enforcement
Clients must:
- verify signatures on moderation actions
- apply actions deterministically
- refuse to display or relay hidden/quarantined content according to policy
- present attribution for moderation actions (who signed)

## Appeals and process
Spaces define their own appeal process.
Platform requirements:
- actions are attributable
- rules are readable
- authority is declared
