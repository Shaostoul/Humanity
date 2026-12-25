# Forgejo Self-Host on the VPS

> **Status 2026-09-29: LIVE again, as a PULL mirror of GitHub.** Forgejo
> v16.0.5 fetches `github.com/Shaostoul/Humanity` every 8 hours by itself
> (all branches and tags; LFS on, for when the repo uses it), so it never
> depends on anyone's push. `just brief`'s MIRROR row reads its last sync from
> its own API and flags it when it is late or unreachable.
>
> History: live from v0.127.0 (2026-04-29) as a push mirror. It was lost
> when the VPS was rebuilt on Debian 12 in August 2026 (last push landed
> 2026-08-03), and `just ship` pushed to it with errors ignored, so nothing
> said so for eight weeks. Found and reinstalled on 2026-09-29; the push was
> taken out of `just ship` in the same change.
> Step 1 of the [distribution-mirrors](distribution-mirrors.md) plan.
>
> **Checked against the code 2026-12-16:** `just brief`'s MIRROR row (`scripts/brief.js`) reads
> the mirror's last sync from `https://git.united-humanity.us/api/v1/repos/shaostoul/Humanity` and
> warns when it is late or no longer a mirror, and `just ship` pushes to `origin` alone. The
> server-side table below describes the VPS and was not re-checked from here.

This is the sovereignty layer for HumanityOS source code. GitHub stays the
discovery layer (download links, CI builds, the public face); Forgejo is the
copy you control, and it keeps itself current. If GitHub ever went away, turn
the mirror into an ordinary repository (its Settings, "Convert to regular
repository") and push to it directly.

## What's running

| Component | Where | Notes |
|-----------|-------|-------|
| Forgejo binary | `/usr/local/bin/forgejo` | v16.0.5 (2026-09-29, checksum verified against Codeberg's .sha256), single Go binary |
| Config | `/etc/forgejo/app.ini` | owned `forgejo:forgejo`, mode `640` |
| Data | `/var/lib/forgejo/data/` | SQLite DB at `forgejo.db`, repos at `forgejo-repositories/`, LFS at `lfs/` |
| Logs | `/var/lib/forgejo/log/` | one log per service component |
| systemd unit | `/etc/systemd/system/forgejo.service` | `User=forgejo`, hardening flags |
| nginx vhost | `/etc/nginx/sites-available/git.united-humanity.us` | reverse proxy `127.0.0.1:3000`, `client_max_body_size 1024m` for LFS |
| TLS | `/etc/letsencrypt/live/git.united-humanity.us/` | Let's Encrypt by **webroot** (`/var/www/letsencrypt`, served by the port-80 block), so it renews with nginx running. Since 2026-12-17 the main site's certificate renews the same way (it is only first issued standalone), and a deploy hook reloads nginx after any renewal (`scripts/provision-vps.sh`, "RENEWAL"). Until then the main certificate's hooks stopped nginx before every renewal attempt, so this one failed with "Connection refused" |
| Git | `/usr/bin/git` | Debian 13's 2.47.3 since the server's upgrade on 2026-11-27 (Debian 12's 2.39.5 before it), new enough (Forgejo needs 2.34.1 or later; Debian 11's 2.30.2 was not, which is why the first install built 2.45.2 from source) |

## What's the public surface

- **Web UI**: https://git.united-humanity.us
- **HTTPS clone**: `https://git.united-humanity.us/shaostoul/humanity.git`
- **SSH clone**: `forgejo@git.united-humanity.us:shaostoul/humanity.git` (system sshd on port 22; Forgejo's `RUN_USER=forgejo` so SSH user is `forgejo`, NOT `git`, there is no `git` system user on the VPS)
- **Self-registration**: disabled. Only the admin (`shaostoul`) can create accounts.
- **OpenID sign-in**: disabled.
- **API**: only `https://git.united-humanity.us/api/v1/repos/shaostoul/Humanity` since 2026-12-23
  (see [What the mirror answers](#what-the-mirror-answers-2026-12-23); other web pages go to GitHub too)

## Nothing pushes to it

Since 2026-09-29 the mirror PULLS from GitHub every 8 hours, so `just ship`
pushes only to `origin`. A pull mirror refuses pushes, so the SSH-key and
credential-manager setup this section used to describe no longer applies. The
local `forge` remote, if a clone has one, is
`https://git.united-humanity.us/shaostoul/Humanity.git`, fetch-only. To make it
take pushes again (only if GitHub is gone), convert it to a regular repository
first (see the top of this page).

## Operations

| Action | Command |
|--------|---------|
| Service status | `ssh humanity-vps 'systemctl status forgejo --no-pager'` |
| Restart | `ssh humanity-vps 'sudo systemctl restart forgejo'` |
| Tail logs | `ssh humanity-vps 'sudo journalctl -u forgejo -f'` |
| Tail HTTP error log | `ssh humanity-vps 'sudo tail -f /var/lib/forgejo/log/forgejo.log'` |
| App config | `ssh humanity-vps 'sudo nano /etc/forgejo/app.ini'` (then restart) |
| Database backup | `ssh humanity-vps 'sudo -u forgejo cp /var/lib/forgejo/data/forgejo.db /var/lib/forgejo/data/forgejo.db.bak'` |
| Upgrade Forgejo | replace `/usr/local/bin/forgejo` with new release binary, restart service. Read release notes for migrations. |


## What the mirror answers (2026-12-23)

The site's config is `scripts/nginx/git.united-humanity.us.conf` in the repo,
installed by hand as `/etc/nginx/sites-available/git.united-humanity.us` (no
deploy or provisioning step copies it).

**A browser goes to GitHub.** Forgejo answers only:

- `git clone`, `git fetch` and LFS over https (the repo tracks no LFS files today);
- the repository's front page with its README, which our site and docs link to,
  and what that page loads (`/` redirects to it);
- `/robots.txt`, and `/api/v1/repos/shaostoul/Humanity` (for `just brief`).

Every other address is a 302 to the same page on GitHub: `src` to `tree`
(GitHub turns it into `blob` for a file), `raw`, `blame`, `commits`,
`commit`, `compare`, `archive` (zip and tar.gz), `releases`, `tags`,
`branches` and the feeds. What GitHub has no page for (search, activity,
`.bundle` files, the rest of the API, sign-in) goes to the repository's front
page. 302 is temporary, so no browser remembers it. The mirror's own pull from
GitHub does not pass through nginx.

**Why the earlier limits were not enough** (BUG-169, BUG-650): they counted
requests, not bytes, and left a lot open. One old page a second is still 86,400
a day; a plain commit page (about 400 KB) and compare pages had no limit (2.2 GB
on 23 December from plain commit pages alone); an archive a minute came to
1.8 GB. robots.txt already asks crawlers to skip all of these, and they do not.

**Size.** 23 December had 499,513 requests (8.5 GB) under `/shaostoul`, from
295,698 different addresses. A redirect is about 450 bytes, so the same requests
would be about 0.22 GB of answers. Each new connection also costs a TLS
handshake that the log does not count (estimated 3 to 4 KB, so up to about 1.2 GB
more when almost every address asks once or twice).

**Why not something else.** Forgejo 16 has no setting for this
(`REQUIRE_SIGNIN_VIEW` would stop anonymous cloning;
[cheat sheet](https://forgejo.org/docs/v16.0/admin/config-cheat-sheet/)), and a
proof-of-work gate such as [Anubis](https://github.com/TecharoHQ/anubis) (MIT)
is a second service that asks readers for JavaScript and cookies by default and
still serves every heavy page to a crawler that solves it.

**If GitHub is gone:** in the site's file change `set $to_github 1;` to `0`,
then `nginx -t && systemctl reload nginx`. Forgejo answers every page again,
with no limit on old commits' pages.

**Signing in** (for "Synchronize now" or the repository's settings) now goes
through a tunnel: `ssh -L 3000:127.0.0.1:3000 humanity-vps`, then
http://localhost:3000/user/login.

### Apply, test, undo

From the repo's root on your PC. Apply (keeps the old file, and puts it back if
`nginx -t` refuses the new one):

```bash
scp scripts/nginx/git.united-humanity.us.conf humanity-vps:/root/nginx-git.new
ssh humanity-vps 'cd /etc/nginx/sites-available && cp -n git.united-humanity.us /root/nginx-git.before-allow-list && cp /root/nginx-git.new git.united-humanity.us && if nginx -t; then systemctl reload nginx; else cp /root/nginx-git.before-allow-list git.united-humanity.us; fi'
```

Test. `nginx -t` must say "test is successful", then six requests:

```bash
ssh humanity-vps 'nginx -t'
# 1. front page: 200
curl -s -o /dev/null -w "%{http_code}\n" https://git.united-humanity.us/shaostoul/Humanity
# 2. git itself: one line, a commit id and HEAD
git ls-remote https://git.united-humanity.us/shaostoul/Humanity.git HEAD
# 3. a file: 302 https://github.com/Shaostoul/Humanity/tree/main/README.md
curl -s -o /dev/null -w "%{http_code} %{redirect_url}\n" https://git.united-humanity.us/shaostoul/Humanity/src/branch/main/README.md
# 4. a commit page: 302 https://github.com/Shaostoul/Humanity/commit/7019df1b1e
curl -s -o /dev/null -w "%{http_code} %{redirect_url}\n" "https://git.united-humanity.us/shaostoul/Humanity/commit/7019df1b1e?style=split"
# 5. a page GitHub has not: 302 https://github.com/Shaostoul/Humanity
curl -s -o /dev/null -w "%{http_code} %{redirect_url}\n" https://git.united-humanity.us/shaostoul/Humanity/activity
# 6. what `just brief` reads: 200
curl -s -o /dev/null -w "%{http_code}\n" https://git.united-humanity.us/api/v1/repos/shaostoul/Humanity
```

Undo:

```bash
ssh humanity-vps 'cp /root/nginx-git.before-allow-list /etc/nginx/sites-available/git.united-humanity.us && nginx -t && systemctl reload nginx'
```

## Archive downloads and crawlers (incident 2026-10-05, BUG-169)

Every commit page offers its source as a `.zip`, `.tar.gz` or `.bundle`.
Forgejo builds the file on disk the first time someone asks, in
`/var/lib/forgejo/data/repo-archive/`, and its `archive_cleanup` cron deletes
archives only once a day (at midnight, those older than 24 hours). On 5 October
a crawler (`ShapBot/0.1.0`) asked for archives of many commits and about 60 GB
piled up in a few hours: the VPS disk sat at 100% for a day, two relay deploys
failed and this mirror stopped syncing (its queue kept the write error after
space came back, until a restart).

What protects the disk now (applied 2026-10-09):

- **nginx sends archive requests to GitHub** (2026-12-23; before that one a
  minute was allowed, which still applies with the redirect off): see [What the mirror answers](#what-the-mirror-answers-2026-12-23).
- **Forgejo deletes each archive ten minutes after building it** (a zip is
  downloaded right after it is built, so nobody loses one), added to
  `/etc/forgejo/app.ini`:
  ```ini
  [cron.archive_cleanup]
  ENABLED = true
  RUN_AT_START = true
  SCHEDULE = @every 10m
  OLDER_THAN = 10m
  ```
  Together that keeps the cache to about ten archives (about 5 GB) at the
  worst. To stop offering archives altogether (cloning and browsing are
  unaffected, and GitHub still offers them):
  `[repository] DISABLE_DOWNLOAD_SOURCE_ARCHIVES = true`, then restart Forgejo.
- **The disk guard** (`scripts/humanity-disk-guard.sh`) clears
  `repo-archive/` at 88% and logs a `WHERE:` line naming the biggest folders.
  The files are a cache: Forgejo builds an archive again when one is asked for.
- **If the mirror stops syncing after a full disk:** `gitea.log` shows
  `MirrorsIterate: ... no space left on device` even with the disk below 90%.
  Restart Forgejo; the queue reopens and the next sync runs within the 8-hour
  interval (or press "Synchronize now" on the repository's settings page as the
  admin).

## Reproducing the install (for future operators)

**The safe order (2026-09-29).** Forgejo's first-run page lets whoever reaches
it first create the admin account, so keep it private until that is done:
`HTTP_ADDR = 127.0.0.1` in app.ini, and the nginx site answering 503 for
everything except the certificate challenge. The operator finishes the web
installer through an SSH tunnel (`ssh -L 3000:127.0.0.1:3000 humanity-vps`,
then http://localhost:3000); only then does nginx switch to the proxy block.
After it, `/install` is gone and sign-up says registration is disabled. Then
New Migration, GitHub, `https://github.com/Shaostoul/Humanity`, "This
repository will be a mirror" (and LFS). The older sequence below built git
from source and pushed; neither is needed on Debian 12 with a pull mirror.

The exact sequence used for the original setup, ordered:

```bash
# DNS A record: git.united-humanity.us → VPS IP (out of scope for this doc)

# On VPS:
# 1. Install Forgejo
sudo curl -sL -o /usr/local/bin/forgejo \
    'https://codeberg.org/forgejo/forgejo/releases/download/v15.0.0/forgejo-15.0.0-linux-amd64'
sudo chmod +x /usr/local/bin/forgejo

# 2. Create user + dirs
sudo useradd --system --shell /bin/bash --create-home \
    --home-dir /var/lib/forgejo --user-group forgejo
sudo mkdir -p /var/lib/forgejo/{custom,data,log}
sudo chown -R forgejo:forgejo /var/lib/forgejo
sudo chmod 750 /var/lib/forgejo
sudo mkdir -p /etc/forgejo
sudo chown forgejo:forgejo /etc/forgejo
sudo chmod 750 /etc/forgejo

# 3. Newer git (Debian 11 ships 2.30.2, Forgejo needs ≥2.34.1)
sudo apt install -y build-essential libssl-dev libcurl4-openssl-dev libexpat1-dev gettext zlib1g-dev
cd /tmp && curl -sLO https://mirrors.edge.kernel.org/pub/software/scm/git/git-2.45.2.tar.gz
tar xzf git-2.45.2.tar.gz && cd git-2.45.2
make prefix=/usr/local NO_TCLTK=1 NO_GETTEXT=1 NO_PERL=1 -j4 all
sudo make prefix=/usr/local NO_TCLTK=1 NO_GETTEXT=1 NO_PERL=1 install

# 4. app.ini (see /etc/forgejo/app.ini for current contents - pre-configured paths,
# git binary path, server domain, root URL, disable self-registration, SQLite3)

# 5. systemd unit (see /etc/systemd/system/forgejo.service)
sudo systemctl daemon-reload
sudo systemctl enable --now forgejo

# 6. nginx vhost (reverse proxy 127.0.0.1:3000, client_max_body_size 1024m for LFS)
# bump server_names_hash_bucket_size to 128 if nginx complains about hash overflow

# 7. TLS via certbot, by webroot through the running nginx. Do this BEFORE enabling the vhost of
# step 6 (its https block names this certificate, so nginx -t fails without it): the main
# config's default port-80 server already answers the check from /var/www/letsencrypt. It renews
# the same way, and the deploy hook provision-vps.sh installs reloads nginx afterwards
sudo install -d /var/www/letsencrypt
sudo certbot certonly --webroot --webroot-path /var/www/letsencrypt -d git.united-humanity.us \
    --non-interactive --agree-tos --email <admin-email>

# 8. Browser: visit https://git.united-humanity.us
# Complete the web installer:
#   - leave database / paths at the pre-configured defaults
#   - untick OpenID sign-in
#   - fill in admin username, email, password
#   - click Install Forgejo

# 9. Log in, create the empty `humanity` repo (don't initialize)

# 10. From a developer machine with the GitHub repo cloned:
git remote add forge https://git.united-humanity.us/<user>/humanity.git
git push forge --all
git push forge --tags
```

## Future work tracked separately

- Wire CI on Forgejo (Forgejo Actions or external Woodpecker) so the build
  doesn't depend on GitHub Actions exclusively.
- ForgeFed, when Forgejo's federation protocol implementation ships, federate
  with Codeberg + other community Forgejo instances. Step beyond mere
  mirroring into actual federated source distribution.
- Mirror-mode pull from `Shaostoul/Humanity` on GitHub as a backstop, in case
  a `just ship` push to forge fails silently and isn't noticed.
- SSH push key setup for Linux/macOS contributors who don't get GCM's free
  browser SSO (mostly cosmetic, PAT works fine).
