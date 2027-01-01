# For admins

This folder is for **people who run a HumanityOS server** (a "relay"), whether for
yourself, a family, or a community. You do not have to be a professional sysadmin. If
you can follow a short recipe in a terminal, you can host one.

## What hosting means here

A server is a **meeting place, not an owner**. It relays messages and stores public
content, but it cannot read anyone's private messages, and people keep their identity
across every server. So running one is low-stakes and high-value: you give your
community a home without becoming its gatekeeper.

## Start here

(Checked against the code on 2026-12-01; what Server Settings holds again on 2026-12-31.)

- **[SELF-HOSTING.md](/library#self-hosting)** run your own relay in under 10 minutes. One
  binary, SQLite built in, no external services required. Much of the day-to-day running
  is already in the desktop app's **Server Settings** (moderation, the rooms and how long they
  keep messages, attacks and drills, who may enter the shared world, the line for a crowd,
  the homes on the ship, reports, backups, and
  "Who runs this server", which every server's privacy page shows first); the rest still
  needs a terminal, and the app's Admin map says which.
- **[breach-plan.md](https://github.com/Shaostoul/Humanity/blob/main/docs/admin/breach-plan.md)** if someone gets at what your server keeps: what to
  check, how to stop it, the legal clocks (the Philippines, Singapore) and who to tell.
- **[court-orders-and-removals.md](https://github.com/Shaostoul/Humanity/blob/main/docs/admin/court-orders-and-removals.md)** how your server answers a
  court order, a preservation order or a removal notice, and the 24-hour removal of child
  sexual abuse material.

## Operations and infrastructure

- **[security-hardening-tasks.md](https://github.com/Shaostoul/Humanity/blob/main/docs/admin/security-hardening-tasks.md)** the operator-only
  security items from the 2026-06-12 audit (nginx edge rate limit, GitHub branch
  protection, release signing). The code-side fixes are already shipped; these live in
  GitHub settings or the VPS config.
- **[release-signing.md](https://github.com/Shaostoul/Humanity/blob/main/docs/admin/release-signing.md)** how releases are cryptographically signed
  so the auto-updater only ever installs trusted code. Read this before you publish
  builds.
- **[tor-onion-service.md](https://github.com/Shaostoul/Humanity/blob/main/docs/admin/tor-onion-service.md)** optional: run a Tor v3 onion service
  so users can reach your relay without revealing their IP address. Opt-in and additive;
  the clearnet endpoint is unchanged. The application-layer answer to connection-level
  IP exposure.
- **[distribution-mirrors.md](/library#distribution-mirrors)** distributing HumanityOS beyond
  GitHub (mirrors, torrents, archives) so it survives any single host going down.
- **[torrent-infrastructure.md](/library#torrent-infrastructure)** the BitTorrent seeder setup
  for sovereign, censorship-resistant distribution.
- **[forgejo-setup.md](https://github.com/Shaostoul/Humanity/blob/main/docs/admin/forgejo-setup.md)** running the self-hosted Forgejo git mirror.
- **[continuous-backup.md](/library#continuous-backup)** continuous backup: every change copied
  within seconds, sealed, to a folder, an S3-compatible bucket or another HumanityOS server;
  restores, the restore drill, and two servers keeping each other's copies.

## Related

- Backup replication is [continuous-backup.md](/library#continuous-backup), above (the old
  `operations/` folder held only the never-deployed Litestream plan it replaces).
- Incident recipes for when something breaks are in
  **[../INCIDENT-PLAYBOOK.md](https://github.com/Shaostoul/Humanity/blob/main/docs/INCIDENT-PLAYBOOK.md)**.
- The team's operational posture: **[../SECURITY-CADENCE.md](https://github.com/Shaostoul/Humanity/blob/main/docs/SECURITY-CADENCE.md)**,
  **[../HEALTH-DASHBOARD.md](https://github.com/Shaostoul/Humanity/blob/main/docs/HEALTH-DASHBOARD.md)**, **[../BUS-FACTOR.md](https://github.com/Shaostoul/Humanity/blob/main/docs/BUS-FACTOR.md)**.

## A note on the GUI-first goal

A core rule of HumanityOS is that **anything an admin can do should eventually be doable
from inside the app, not only from a terminal**. The CLI recipes here are the ground
truth today; the in-app ops console is being built to put a button on each of them. If
you hit something that forces you into a shell, that is tracked debt, not the intended
end state.
