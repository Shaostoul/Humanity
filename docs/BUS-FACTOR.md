# HumanityOS: Bus Factor

> **The question this file answers:** if Shaostoul (operator) AND Claude (AI collaborator) both vanished for 6 months, what would the next person need to take this over?
>
> This is intentionally human-readable. The git history is the technical truth; this is the human-context wrapper around it.
>
> **Update rule:** quarterly, or on any personnel/infrastructure change.
>
> **Checked against the repo 2026-12-16:** the deploy pipeline (`.github/workflows/deploy.yml`, `build-desktop.yml`), the workspace, the Forgejo mirror's direction, the torrent seeder and the second server were corrected; nothing on the servers was checked from here.

## Project identity

- **Mission**: end poverty, unite humanity in peaceful harmony. Account for ALL humans and ALL AI (cloud + local). Permanent infrastructure for civilization, not a startup.
- **License**: open source. See repo root.
- **Started**: January 2019 as "Project Universe", renamed to HumanityOS January 2026.
- **Founder + sole maintainer (2026)**: Shaostoul.
- **AI collaborator**: Claude (Anthropic). Multiple sessions per week; outputs in repo as commits with a `Co-Authored-By: Claude ...` trailer naming the model.

## Source of truth

- **Repository**: https://github.com/Shaostoul/Humanity (canonical, deploy source)
- **Mirror**: https://git.united-humanity.us/shaostoul/humanity (Forgejo, self-hosted on VPS)
- **Web**: https://united-humanity.us (chat, marketing, docs)
- **Releases**: https://github.com/Shaostoul/Humanity/releases + https://united-humanity.us/releases/ (BitTorrent seeding is built but not serving: no transmission on the rebuilt server, `docs/admin/torrent-infrastructure.md`)
- **Second server**: public.guide (`humanity-vps2`), the federation's second relay (`docs/admin/site-resilience.md`)

## Infrastructure

### Primary VPS (`humanity-vps` SSH alias)
- **Host**: server1.shaostoul.com (Debian Linux, AMD64)
- **Resources**: see `docs/admin/distribution-mirrors.md` + `docs/admin/torrent-infrastructure.md`
- **Services**:
  - `humanity-relay.service` (systemd), the Rust relay running `HumanityOS --headless`
  - `nginx`, reverse proxy, TLS termination (Let's Encrypt via certbot)
  - `forgejo`, self-hosted git mirror (port 3000, behind nginx)
  - (`transmission-daemon` is not installed since the August 2026 rebuild; `regen-releases-manifest` skips seeding without it)
  - `humanity-disk-guard.timer`, periodic disk-pressure cleanup (rotates `backups/`)
- **Key paths**:
  - `/opt/Humanity/`, repo working tree (CI git-resets here on every deploy)
  - `/opt/Humanity/data/relay.db`, SQLite (the live state)
  - `/opt/Humanity/data/backup.key` and `/opt/Humanity/data/erased-accounts.key`, machine-local secrets kept beside it and OUTSIDE `backups/` (the first opens every encrypted backup; the second is what erased accounts are remembered under). Carry both with `relay.db` when moving the server.
  - `/opt/Humanity/data/uploads/`, user-uploaded images/files
  - `/opt/Humanity/node.env`, the server's settings for `scripts/provision-vps.sh` (its domain, its
    certificate mail address, the operator's SSH keys to add). Written by `just add-server <name>` from
    the server's entry in `data/admin/servers.json`, which lists every server we run; the mail address
    (a personal one, so never in the repo), what each server costs and when it is paid for next are in
    `HumanityBackups/servers-private.json` in the operator's home folder (`docs/INCIDENT-PLAYBOOK.md`,
    the recovery sequence). `just servers` shows how all of them are.
  - `/opt/Humanity/backups/`, automated DB snapshots (pq-wipe.sh writes here)
  - `/opt/Humanity/.env`, env vars (API_SECRET, WEBHOOK_SECRET, VAPID, etc.)
  - `/var/www/humanity/`, nginx-served web root (rsynced from `web/` on deploy)
  - `/etc/systemd/system/humanity-*.{service,timer}`, systemd units

### Domains + DNS
- `united-humanity.us`, primary
- `chat.united-humanity.us`, subdomain for the chat client (same VPS)
- `git.united-humanity.us`, Forgejo mirror (same VPS)
- DNS provider: see operator records (NOT in repo)

### Secrets: locations, not values
Secrets live in `/opt/Humanity/.env` on the VPS, mode 600, owned by the relay user. They are **never** committed.

| Key | Purpose | Rotation procedure |
|---|---|---|
| `API_SECRET` | Bot authentication for `bot_*` keys + REST `Authorization: Bearer` | `openssl rand -hex 32`, edit `.env`, `systemctl restart humanity-relay`. Then update any bot configs that hold the old value. |
| `WEBHOOK_SECRET` | GitHub webhook HMAC verification | `openssl rand -hex 32`, edit `.env`, **also** update the webhook secret in GitHub repo settings. |
| `data/vapid_private.key` (a file under the relay's WorkingDirectory, `/opt/Humanity`; not an env var) | Web Push notifications (P-256/ES256, `src/relay/web_push.rs`). | Stop the relay, delete the file, start it: a new key is made and written (0600). New keys invalidate existing subscriptions; users must re-allow notifications. (Until 2026-11-06 this row named `VAPID_*` env vars, which nothing reads.) |
| `SERVER_NAME` | Display name on federation hello | Edit `.env`, restart. Cosmetic. |

### Third-party accounts (operator-controlled; not in repo)
- **GitHub**: `Shaostoul` org. Required for releases, CI deploy SSH, GH_TOKEN env on dev machines.
- **GitHub Actions**: configured in `.github/workflows/`. Deploys to VPS via SSH keys stored as GitHub Secrets.
- **Patreon**: $20/mo Patreon account, low-priority income.
- **Solana wallet**: receives donations. Its address is in the server's funding settings (`data/server-config.json`, `funding`), which the operator maintains.
- **Cloud LLM / Claude**: Anthropic API key on operator's dev machine. Cost is a real constraint (see `feedback_financial_context.md` in MEMORY).

### CI / deploy pipeline
1. `git push origin main` → GitHub Actions
2. `build-desktop.yml`: builds Windows/Linux/macOS binaries (Rust + tar.gz + raw exe), uploads to release assets
3. `deploy.yml` ("Deploy to VPS"): a GitHub runner builds the relay when Rust changed; the VPS updates its checkout, swaps the finished program in with one rename, lays out the web root, and restarts `humanity-relay.service` only when something it runs changed, then waits for `/health`. It posts nothing to `#announcements` (operator, 2026-10-09).
4. `build-desktop.yml`'s `mirror-to-vps` job: has the VPS pull the release's files from GitHub into `/var/www/humanity/releases/<tag>/` with `humanity-mirror-release` (each checked against GitHub's SHA-256; it was an scp push until BUG-288, 2026-11-09), which then runs `regen-releases-manifest` to update `manifest.json` (and to seed torrents, once transmission is back). Rerun by hand: `ssh humanity-vps "humanity-mirror-release <tag>"`.

If CI is wedged: `just sync` from local force-pulls + rebuilds on VPS. See `Justfile` and `docs/SOP.md`.

If GitHub vanishes: Forgejo at `git.united-humanity.us` holds a copy, but it is a PULL mirror of GitHub (every 8 hours), not a deploy source, and nothing pushes to it since 2026-09-29 (`docs/admin/forgejo-setup.md`); deploying from it would need a new pipeline. The release-asset mirror at `https://united-humanity.us/releases/` is independent of GitHub.

## Architectural decisions worth knowing

The full reasoning lives in `data/coordination/orchestrator_state.json` `recent_decisions`. The high-leverage ones a successor should know:

1. **One Cargo workspace, feature flags.** The root package in `src/` and the crates cut out of it under `crates/` (`docs/crates/README.md`, `docs/design/crate-split.md`); `native`, `relay`, `wasm` features control what's built. Pre-v0.90's `server/` and `native/` are gone; do not recreate them.
2. **Identity = Dilithium3 (ML-DSA-65) post-quantum.** Ed25519 is now ONLY the Solana wallet, its key derived from the identity seed under its own label (2026-11-19), and one half of the hybrid release signature (a separate key). DMs = pure Kyber768. See CLAUDE.md "Cryptography" section.
3. **No home server.** Profiles are signed objects gossiped between federated servers. Any server can cache; latest timestamp wins.
4. **Data-driven everything.** Anything that can exist more than once is a data file (CSV/TOML/RON/JSON in `data/`), not Rust code. See `docs/design/infinite-of-x.md`.
5. **One theme source.** `data/gui/theme.ron` is canonical. Native reads directly; web's `theme.css` is regenerated. Don't hand-edit `theme.css`.
6. **Game data hot-reloads.** Edit `data/*` while the app runs; changes apply via `notify` file watcher.
7. **The /dm slash command was removed** (v0.279.0). Server can't E2EE on the user's behalf. DM UI handles encryption.

## Who can take over

### Operator (the person running the show)
Today: Shaostoul, sole operator. Family is in the loop and could continue commercial / community side but not the dev/ops side.

To take over the operator role you need:
- SSH access to `humanity-vps` (root + a non-root admin user)
- GitHub `Shaostoul` org owner permissions (or fork + reroute DNS)
- DNS provider access for `united-humanity.us`
- Patreon / Solana wallet access (if continuing fundraising)
- Read access to operator's password manager for the secrets above

### Code contributor (a Rust dev who's never seen this before)
Onboarding path:
1. Read `CLAUDE.md` (auto-loaded; everything load-bearing is there or linked from there)
2. Read `docs/PRIORITIES.md` (this is `next`)
3. Read `docs/SOP.md` for the version-bump / deploy ritual
4. Read `docs/design/ui-system.md` + `docs/design/infinite-of-x.md` before touching UI or data
5. `just --list` for the dev commands
6. `just verify` (both builds, the lib tests through `just test-lib`, the lints) and `just verify-relay` should both pass on a fresh checkout (`docs/contributor/dev-loop.md`)
7. First task: pick from TIER 1 or TIER 3 of `docs/PRIORITIES.md`; nothing in TIER 0 is contributor-safe (operator-attended).

### AI session (Claude or other AI continuing this work)
The orchestrator_state.json is the running journal. `node scripts/agent-status.js` aggregates per-scope status. CLAUDE.md is the rulebook. Trust those plus the test suite, don't trust AI memory from prior sessions; everything load-bearing is checked into the repo.

## Financial floor

Operator's income cap is ~$1k/mo (see MEMORY `project_financial_context.md`). Claude API cost is a real constraint. If finances fail:
- The VPS bill (modest; ~$15-25/mo) is the only hard recurring cost.
- Domain renewals (~$15/yr).
- Letting either lapse = network goes dark.
- The GitHub releases and any copies people keep would survive a temporary VPS outage, and the second server (public.guide) keeps a relay running; the Forgejo mirror lives on the same VPS and would not (BitTorrent would help only once seeding is back and seeds exist on other devices).

## "If I disappeared tomorrow" checklist for the operator to fill in

- [ ] Designate a backup operator (person or trust) with SSH + DNS + repo-owner access.
- [ ] Document the secrets-vault location (1Password, Bitwarden, paper-in-safe) where the backup operator can find creds.
- [ ] Pre-pay 12 months of VPS + domain.
- [ ] Write a "first 30 days as the new operator" letter explaining the project goals.
- [ ] Designate a community announcement channel for transition.

This list is intentionally NOT filled in. The operator should fill it as a real exercise; a populated version sits encrypted somewhere the backup operator can reach.

## Update log
- 2026-05-20, initial creation (v0.283.x); Shaostoul + Claude as the only humans/AIs in the loop.
