# HumanityOS: Incident Playbook

> **Read this when something is on fire.** Each entry is a recipe: symptom → diagnosis → fix → root-cause notes.
>
> **Append rule:** any time we live through a real incident, write it up here while it's fresh. Patterns recur; future-us will thank present-us.

## Section 1: Live failure recipes

### Relay is unreachable (curl /health → connection refused or timeout)

**Diagnosis:**
```bash
ssh humanity-vps "systemctl is-active humanity-relay; systemctl status humanity-relay --no-pager -n 20"
```
- `inactive (dead)` or `failed`: the relay crashed. Read the last journal lines for the panic.
- `activating (auto-restart)`: it's crash-looping (systemd keeps trying). Same, look at journal.
- `active (running)` but unreachable: nginx is the problem, not the relay.

**Common causes + fixes:**
1. **Schema panic on startup** (v0.262.2 incident, 2026-05-17): `messages` or `roles` table missing a column the seed INSERT names. Caused by a migration that added cols to CREATE TABLE without idempotent ALTER. Fix: write the ALTER, ensure it runs BEFORE the seed loop. Test with the rewind-schema regression pattern.
2. **Disk-guard nuked target/** mid-build (2026-05-19 incident): if the relay binary is gone, systemd reports "failed to start". Since 2026-10-30 the relay is built on GitHub and copied in, and the disk guard clears `target/` keeping the relay's program and the deploy's markers (`scripts/humanity-disk-guard.sh`, `clear-build-cache.sh`), so this should not recur. If the program is gone anyway: re-run the last "Deploy to VPS" workflow, or `just sync` (builds on the VPS, slow). Checked against the scripts 2026-12-16.
3. **API_SECRET missing** (after a `.env` edit gone wrong): relay starts but bot endpoints 401 everything. Confirm `grep API_SECRET /opt/Humanity/.env` returns a value. Restart after fixing.

**Recovery commands:**
```bash
ssh humanity-vps "systemctl restart humanity-relay && sleep 3 && systemctl is-active humanity-relay && curl -s http://localhost:3210/health"
```

### nginx is the problem (relay healthy, public URL doesn't work)
```bash
ssh humanity-vps "nginx -t; systemctl status nginx --no-pager -n 10"
```
- `nginx -t` config errors: fix the config in `/etc/nginx/sites-enabled/humanity`, `nginx -s reload`.
- `failed`: `journalctl -u nginx --no-pager -n 30`.

### TLS cert expired / about to expire
```bash
ssh humanity-vps "certbot certificates"
```
Expired: `certbot renew` (`certbot renew --dry-run` tests it without spending a real order). Every certificate renews by webroot through the RUNNING nginx since 2026-12-17 (`scripts/provision-vps.sh`, "RENEWAL"), and a deploy hook reloads nginx after a renewal, so never stop nginx to renew. If renew fails: read `/var/log/letsencrypt/letsencrypt.log`. "Connection refused" means nginx was not answering on port 80: check it is running and that no hook in `/etc/letsencrypt/renewal-hooks/pre/` stops it (the old `stop-nginx.sh` is the classic cause, and re-running `provision-vps.sh` removes it). Otherwise fix the underlying issue (DNS, port 80 reachable from outside, rate limit). A renewal file still saying `authenticator = standalone` (`/etc/letsencrypt/renewal/<domain>.conf`) needs `certbot reconfigure --cert-name <domain> --webroot --webroot-path /var/www/letsencrypt -n`.

### Disk full
```bash
ssh humanity-vps "df -h / /opt"
```
If `/opt` is near 100%:
- `/opt/Humanity/backups/`, disk-guard rotates these but check anyway. Manual: `ls -lh /opt/Humanity/backups/ | head -20`; `rm` anything older than ~30 days.
- `/opt/Humanity/data/uploads/`, user uploads. Quotas enforced (Roles v0.262) but check.
- `/opt/Humanity/target/`, Rust build artifacts. Can be removed safely if disk-pressured; CI rebuilds.

### The relay will not start after an update
**Symptom**: `systemctl status humanity-relay` shows `activating (auto-restart)`, chat does not
connect, the watchdog alerts.

**Diagnosis**: the start checks the database READ-ONLY before the upgrade changes anything, and
says which of the cases below it is (BUG-230, 2026-11-03, from the first release after v0.1547.0).
systemd restarts it every 5 s and each start logs the same lines, so the last 30 are enough:
```bash
ssh humanity-vps "journalctl -u humanity-relay --no-pager -n 30 | grep -E 'ERROR|WARN|panicked'"
```

1. **`DATABASE UPGRADE FAILED`: the new code could not upgrade a healthy file.** The code's fault,
   not the file's. (Lines shown without the journal's time and host prefix.)
   ```
   ERROR humanity_engine::relay: DATABASE UPGRADE FAILED: the relay did not start. /opt/Humanity/data/relay.db is healthy (it passed its check), but this release (v<its version>) could not upgrade it.
   ERROR humanity_engine::relay: The step that failed: src/relay/storage/mod.rs:1292 (error in view read_only_channels after drop column: no such column: read_only).
   ERROR humanity_engine::relay: Nothing in the database was changed: the upgrade is one transaction, and it was undone. No file was moved and no backup was restored.
   ERROR humanity_engine::relay: What to do: run the previous release again (it still opens this file as it is), and report the step above so the upgrade can be fixed. Do not restore a backup over this file: it holds the newest data.
   thread 'main' panicked at src/relay/mod.rs:681:9:  (then the same words again, on one line)
   ```
   **Do**: put the previous code back. united-humanity.us deploys from main: revert the commit
   and push, or `just sync` from the commit before. public.guide deploys from releases: install
   the previous release. It opens the file exactly as it was, nothing lost. Then fix the step
   named (that line of `src/relay/storage/mod.rs`) with a test that opens a database of the live
   shape (BUG-046's lesson; `tests/fixtures/relay/relay_v0_1456.sql` is one), and deploy again.
   **Do not** restore a backup, move `relay.db` or run `pq-wipe.sh`: the file is healthy and the
   newest there is, and a backup would lose everything written since it was taken. The restarts
   every 5 s change nothing in it.
   **One upgrade is FORWARD-ONLY: the DM mailbox rebuild** (BUG-259, the release that keeps
   `dm_mailbox` by mailbox, 2026-11-06). The "run the previous release again" above holds only
   while that upgrade has NOT yet succeeded. Once a release carrying it has started even once, the
   table has no row counter any more, and the release before inserts mail with no `id`: every
   `dm_put` is then refused (DMs, passes, follows, notes all stop) while the relay looks healthy.
   So after that, **roll forward, never back**: fix the problem in a new release. On
   united-humanity.us do NOT revert the commit and push, and do not `just sync` from a commit
   before it; on public.guide do NOT reinstall the previous release. (A failed upgrade is still
   undone whole, so a release that never started successfully can still be replaced by the one
   before.) The upgrade after it (BUG-262, 2026-11-07) deletes the mailbox rows still numbered in
   arrival order, on purpose and on every start, so a backup restored to recover them gives
   nothing back: those envelopes are gone.
   **Going back past the rooms' keep times** (2026-12-24, `docs/design/chat-channels.md` section 9)
   starts, and deletes: the release before knows no room's own time and no server time in minutes. It
   puts its own back at 365 days and cleans at that very start, so everything older than a year goes
   except pinned messages and #announcements. With any room or the server set to keep longer than a
   year, **roll forward, never back**.
2. **`could not be checked`: SQLite could not read the file.** Not damage; nothing was moved.
   ```
   ERROR humanity_engine::relay: The relay did not start: /opt/Humanity/data/relay.db could not be checked (unable to open database file).
   ERROR humanity_engine::relay: This is not damage: SQLite could not read the file (its permissions, a lock another program holds on it, or the disk). Nothing was moved or replaced.
   ERROR humanity_engine::relay: What to do: fix what stops the relay reading the file, then start it again.
   ```
   **Do**: `ls -l /opt/Humanity/data/relay.db*` (the owner and mode: a file copied in as root is
   the usual cause), `df -h /opt`, `fuser -v /opt/Humanity/data/relay.db` (another program holding
   it). Fix that; the next restart starts.
3. **`is damaged`, then `DB RECOVERED from backup`: the file was damaged, and the relay started on
   the newest backup.** It runs, on data as old as that backup.
   ```
   ERROR humanity_engine::relay::storage: The database at /opt/Humanity/data/relay.db is damaged (quick_check found: ...). Looking for the newest backup that passes the check.
   WARN humanity_engine::relay::storage: quarantine: kept /opt/Humanity/data/relay.db as /opt/Humanity/data/relay.db.corrupt-1793744036
   WARN humanity_engine::relay::storage: DB RECOVERED from backup /opt/Humanity/backups/relay-20261103-120000.db; the damaged file is kept as /opt/Humanity/data/relay.db.corrupt-1793744036
   ```
   What was written after that backup is only in the `.corrupt-<time>` file: "SQLite corruption /
   WAL torn" below has the `.recover` step to get rows out of it.
4. **`DB recovery FAILED`: damaged, and no backup could be put in its place.** The damaged file is
   where it was. Follow "SQLite corruption / WAL torn" below.
5. **Case 3, then case 1**: `DB RECOVERED`, then `DATABASE UPGRADE FAILED ... The database was
   damaged, so the backup ... was put in its place first`. Do case 1. From the next start only
   case 1's lines repeat, since the restored copy is healthy and nothing more is moved.

A `relay.db.restoring` left beside the database is a backup's copy from a restore that stopped
part way; the live file was not touched. Delete it.

**Before the fix** (any release up to v0.1547.0, so public.guide until its next release), case 1
looked like case 3: `failed to open or passed integrity check (...). Entering recovery.`, then
`quarantine: moved ...`, then `Restored backup ... failed post-copy verify`, and every restart moved
another file aside. If you see that, the newest data is in the OLDEST `relay.db.corrupt-<time>`
(the first one moved). Stop the relay, rename that file to `relay.db` and its `-wal` to
`relay.db-wal` (delete its `-shm`), and run the previous release.

### SQLite corruption / WAL torn
**Symptom**: relay panics with "database disk image is malformed" or similar.

**Recovery, in order**:
1. **Stop the relay** to prevent further writes: `systemctl stop humanity-relay`.
2. **Back up the corrupt file**: `cp /opt/Humanity/data/relay.db /opt/Humanity/backups/relay-CORRUPT-$(date +%s).db`.
3. **Try sqlite3 .recover**: `sqlite3 /opt/Humanity/data/relay.db ".recover" | sqlite3 /opt/Humanity/data/relay-recovered.db`. If output is sensible: `mv` it into place and restart.
4. **Fall back to backup**: `ls /opt/Humanity/backups/ | sort -r | head -5`, pick the most recent good one. `cp` to `/opt/Humanity/data/relay.db`, restart.
5. **Inc6-style fresh slate**: `bash /opt/Humanity/scripts/pq-wipe.sh --yes`. Last resort; users re-onboard from seed.

> **AUTOMATED since v0.286.0:** the relay now boots via `Storage::open_resilient`, on a failed integrity check it auto-restores the newest *healthy* `backups/relay-*.db` (quarantining the corrupt file to `relay.db.corrupt-<ts>`), and if NO healthy backup exists it refuses to start (loud failure, watchdog alerts) rather than silently wiping. The manual steps above are the fallback if the automated recovery itself can't find a good backup. The relay watchdog (`humanity-relay-watchdog.timer`, every 2 min) catches the refuse-to-start case and logs CRITICAL.
>
> **Since BUG-230's fix (2026-11-03)** the check runs read-only BEFORE the upgrade, and only its verdict sends a file to recovery: a failed upgrade step, or a file that could not be read at all, never restores a backup ("The relay will not start after an update", above). A backup must also hold a relay database (an empty file is passed over), and its copy is checked beside the live file before the swap, so `relay.db` is never missing.

### Server lost, or its database gone (restore from continuous backup)
**Symptom**: the machine is gone (disk dead, VPS deleted), or the database is damaged beyond what
the start-up recovery fixes.

**Recovery** (`docs/admin/continuous-backup.md`, "Restoring"):
1. On the replacement machine, install the release as usual, and put copies of the old server's
   `backup.key` and `backup-destination.secrets.json` in `data/` (the operator's PC keeps them
   in `%USERPROFILE%\HumanityBackups\keys\<server>\`).
2. `./target/release/HumanityOS --restore-backup data/relay.restored.db` (the newest state; add
   `--at YYYY-MM-DDTHH:MM:SSZ` for a moment before a mistake). It prints the time it restored to
   and checks integrity.
3. Move it into place as `data/relay.db` (old `relay.db`, `-wal`, `-shm` moved aside), carry
   `erased-accounts.key` if it survived, start the relay. It keeps streaming to the same
   destination, starting a new generation there.
4. If the destination is the other server and that one is fine, nothing else changes. If both are
   lost, the PC's pulled snapshot is the last resort: `scripts/decrypt-backup.sh <file.db.aes>
   <backup.key>`, at most a few hours old.

### Backups are behind (alert "continuous backup ... behind" or "refused")
**Diagnosis**: Server Settings > Backups says why in one sentence; the relay log has
`continuous backup:` lines.
- **Destination unreachable** (the other server down, the bucket's provider down, the folder's
  disk unmounted): nothing to do on this server; changes wait in `data/backup-stream/pending/`
  and are sent, in order, when it is back (retries back off to every 5 minutes). Watch that
  folder's size on a long outage.
- **"turned away one piece as too big" (HTTP 413)**: the web server in front of the keeping
  server lets less than one piece through (a piece is up to about 4 MB). Give its
  `location /api/backup-host/` a `client_max_body_size` of 6m (docs/admin/continuous-backup.md,
  step 2). Seen 2026-10-25, when nginx's 1 MB default on both servers' `/api/` refused every piece.
- **"no more room"** (HTTP 507): the keeping server's limit for this server is full: raise it there (Keep
  other servers' backups here), or shorten the history kept here.
- **"refused"**: the destination holds another server's backups, or ones made with another
  backup key (the key was replaced?). Choose another folder or prefix; never delete the other
  server's copies to make room.
- **The other server says "not allowed"**: its list no longer has this server's sending key
  (removed, or `backup-destination.secrets.json` was lost here, which makes a new key): give its
  admin the key shown in this server's Backups panel again.
After any fix, press **Try whether it works** (Server Settings, Backups; on the website, Restore drill).

### Stolen recovery phrase (user reports)
The user's identity is the seed. Anyone with the seed is them. There is no central revocation today (key_rotation was removed in Inc5b).

**Communicate to the user**:
1. **Stop using the compromised identity for anything sensitive.** Treat it as burned.
2. **Generate a new identity** (Settings → Identity → Generate New Identity).
3. **Tell trusted contacts the new pubkey + name** via an out-of-band channel.
4. **The OLD identity will keep working for the attacker until the user's contacts learn the new one.** That's the consequence of seed-based identity with no rotation.

> TODO: TIER 1+?, design a soft "I'm switching to this new identity" attestation that contacts can pin. Different from cryptographic rotation but covers the practical case.

### Leaked API_SECRET
```bash
ssh humanity-vps "
  NEW=$(openssl rand -hex 32);
  sed -i \"s/^API_SECRET=.*/API_SECRET=$NEW/\" /opt/Humanity/.env;
  systemctl restart humanity-relay;
  echo NEW SECRET: $NEW
"
```
Then **update every bot config** that holds the old value (Deploy Bot in GitHub Actions secrets, any local bot dev configs). Bots will fail to identify until they get the new secret.

### DDoS in progress
(Checked against the server 2026-12-23. The comparison behind it:
`docs/reference/research/2026-12-23-ddos-shield/README.md`, section 5.)

**First, which kind.** Does `https://united-humanity.us/health` answer, even slowly?

**It answers but is slow or full** (many real-looking requests):
1. In the app: Server Settings > Security, "Protection against attacks", **Always on**. Members keep getting in.
   Back to **By itself** afterwards.
2. See who is asking:
```bash
ssh humanity-vps 'tail -5000 /var/log/nginx/access.log | cut -d" " -f1 | sort | uniq -c | sort -rn | head'
```
3. If a few addresses make most of it, block them (the server has `nftables`; `iptables` isn't installed):
```bash
ssh humanity-vps "nft insert rule inet filter input ip saddr <BAD_IP> drop"      # ip6 saddr for an IPv6 address
ssh humanity-vps "nft -a list chain inet filter input"                           # shows each rule's handle
ssh humanity-vps "nft delete rule inet filter input handle <N>"                  # undo; a reboot undoes it too
```
4. If one page is being hammered, limit that page with a `limit_req` zone in
   `/etc/nginx/conf.d/humanity-limits.conf` (three exist), then `nginx -t` and reload.
5. If crawlers are the load, look at the git mirror first: `scripts/nginx/git.united-humanity.us.conf` sends
   its pages to GitHub.

**It doesn't answer at all** (the line is full, or the host has cut the address off):
1. The operator opens a ticket with the host: "my server is under a DDoS attack, please filter it", and asks
   how long. Look for a notice in the hosting panel first: the plan's monthly traffic limit (3,000 GB) also
   stops the server.
2. Say on the second server and the social accounts where people can go meanwhile.
3. If the host filters, wait. If it can't, the server is rebuilt at a host with included protection and the
   operator points the DNS there.

Cloudflare's proxy was declined on 2026-08-13 because it reads the public traffic; it stays the operator's own
last resort.

### Relay rejecting legit users with "Too many sign-in attempts" or "Welcome! New accounts wait Ns..."
The anti-spam gates are firing (checked against the code 2026-12-16; the design is
`docs/design/flood-defense.md`). Check:
- `journalctl -u humanity-relay -n 100 | grep -E "rate limit|cap hit"` to see what's triggering.
- **Sign-ins from one address** (a household, a school, a hackathon): the per-address numbers (30
  sign-in attempts a minute, 8 sockets opening at once by default) and each role's allowance are
  set in the app, Server Settings > Security, "For experts" (the website's Server settings page has the
  same numbers), or through the `flood.limits` and `flood.allowance` actions. No redeploy needed; past
  the allowance a person gets a puzzle, not a locked door.
- **New accounts from one address** (checked against the code 2026-12-25): five an hour come straight in, further
  ones answer the small puzzle, up to 100 an hour. Both numbers are in the same place. Write down an elevated
  number; put it back after.
- **"New accounts wait Ns"**: a new key waits 60 seconds before posting in public channels
  (`NEW_IDENTITY_GRACE_SECS` in `src/relay/handlers/chat_gate.rs`); direct messages work at once.

### The download page lags a release (the mirror job failed or timed out)
**Symptom**: <https://united-humanity.us/releases/manifest.json> does not list the newest tag, or
the tag's Build Desktop App run has a red "Mirror binaries to VPS + regen manifest" job. GitHub's
own release is unaffected; only the server's copy is behind.

**Diagnosis**: the job's log ends with the puller's verdict (BUG-288, 2026-11-09):
```bash
gh run list --workflow=build-desktop.yml --limit 3
gh run view <run id> --log | grep -E "\[mirror v[0-9.]+\] (RESULT|not ready|published|skipping)"
```
The `RESULT` line's exit code says which case it is (the full list: `docs/ai/release.md`, "The
server's copy of each release").

**Fix**: run it again. It resumes from the hidden staging folder, skips every file it already
verified, and never touches a published folder:
```bash
ssh humanity-vps "humanity-mirror-release v0.X.Y"
```
- Exit 1 (a file would not come within its tries, or the 50 minutes ran out): run it again; if
  the whole path is slow rather than stalling, add `--speed-limit 100000`.
- Exit 4 (not ready): a build or the data bundle did not finish uploading to the release; fix the
  release first.
- Exit 5 (rate limit): wait until the time it names.
- Exit 7 (a published folder that does not match): look at the files it names. After a retried release run
  (BUG-656) build a whole copy beside the live one and swap it in, so the downloads never go offline: the four
  steps are in `docs/ai/release.md`, under its exit codes. Only when the folder itself is bad, move it out
  (`mv /var/www/humanity/releases/v0.X.Y /root/v0.X.Y.old`) and run it again: until that is done, that version's
  files cannot be downloaded from the server.
- A leftover `/var/www/humanity/releases/.v0.X.Y.partial/` is a run that did not finish; running
  the command for that tag finishes it (or delete the folder: nothing reads it).

### CI broken (deploy didn't fire after a push)
```bash
gh run list --limit 5 --workflow=deploy.yml
```
- All green but VPS is on an older commit: VPS deploy SSH key was rotated / removed. Re-add via GitHub Secrets.
- `failure`: read the run logs (`gh run view <id> --log`).
- Workaround: `just sync` from a dev box force-pulls and builds on the VPS independently of CI (slow, 10 to 11 minutes; it writes the markers the next GitHub deploy reads).

## Section 2: Past incidents (root-cause + lesson, append-only)

### 2026-05-21: release-mirror bloat → disk-guard nuked target/ → relay crash-loop → discovered GLIBC mismatch in pre-built binaries

**What happened**: `/var/www/humanity/releases/` had accumulated 287 versioned release dirs since v0.122.0 (April 30) with no retention policy. Each dir is ~345 MB (Linux + macOS x64 + macOS arm64 + Windows binaries × 2, raw + tar.gz, plus torrents and data archives). Total: 91 GB. At 00:01:55Z on 2026-05-21 the disk-guard timer fired (`disk 92% >= 88%, removing build cache /opt/Humanity/target`), correctly identified `target/` as a reclaimable build cache, but no subsequent deploy was triggered so the relay binary at `/opt/Humanity/target/release/HumanityOS` was simply gone. systemd crash-looped the service for ~25 minutes before discovery.

Compound lesson: while diagnosing, I attempted to recover by copying the pre-built Linux binary from the release mirror (`cp /var/www/humanity/releases/v0.283.1/HumanityOS-linux-x64 /opt/Humanity/target/release/HumanityOS`). The binary copied fine but failed to start with `libssl.so.3: cannot open shared object file` AND `GLIBC_2.32/2.33/2.34/2.35 not found`. **The pre-built binaries in the release mirror were built on the GitHub Actions Ubuntu runner (modern GLIBC 2.35+, OpenSSL 3.x) and CANNOT run on this VPS (Debian 11 / bullseye, GLIBC 2.31, OpenSSL 1.1).** Every previous CI deploy that "worked" actually rebuilt on the VPS via the `cargo build --release` step, never relying on the pre-built artifact. The release mirror's binaries serve END USERS (whose distros usually have newer libraries), NOT the relay's own boot.

**Fix (operational)**: 
1. Stopped disk-guard timer to avoid mid-recovery race.
2. Deleted 277 older release dirs (`v0.122.0` through `v0.275.1`), keeping the last 10. Disk went 91% → 13%.
3. Regenerated `manifest.json` via `/usr/local/bin/regen-releases-manifest`.
4. Re-enabled disk-guard timer.
5. Pushed a commit to trigger CI deploy → CI SSHed VPS and ran `cargo build --release --features relay --no-default-features`, restarted the service.

**Fix (preventive)**: 
1. Added TIER 0 hardening item to `docs/PRIORITIES.md`: extend disk-guard (or add a parallel `releases-rotator.timer`) to enforce retention on `/var/www/humanity/releases/` automatically. The disk-guard's current scope is `/opt/Humanity/backups/` and `/opt/Humanity/target/`, but the actual bloat lives elsewhere.
2. Documented the pre-built-binary GLIBC mismatch here so future recovery attempts skip the cp-from-mirror path and go straight to "trigger CI deploy" or "rebuild on VPS."

**Lessons**:
- Disk-guard's threshold trips on disk usage caused by something it doesn't manage. Cleanup scope and trigger scope must match: if disk-guard reclaims `target/`, it must ALSO be empowered to reclaim the real bloat (releases) OR a different mechanism must run with sufficient frequency.
- Pre-built CI artifacts are NOT portable to the VPS. They serve users; the relay's own binary always rebuilds locally. Don't conflate the two.
- Disk pressure can cascade. The release mirror's unrotated growth caused the disk-guard fire that caused the target/ wipe that caused the relay crash. Single-system disk hygiene needs an explicit owner per directory tree.


**What happened**: an attended `pq-wipe.sh` ran while a `cargo build --features relay` was in progress. The disk-guard had rm'd `target/` (legitimately, disk was pressured); the build was rebuilding; the wipe stopped systemd, started it, found no binary (build still running), the empty `relay.db` got created without the schema the new code expected, the offline seed step then hit 888 "no such table" sqlite errors, the relay crash-looped.

**Fix**: v0.275.0 hardened `pq-wipe.sh`, refuses to run if a `cargo build --features relay` process is alive (pgrep), refuses if the relay binary is missing, polls 30s for schema readiness with diagnostics on failure, verifies seeded message count matches the archive length.

**Lesson**: any "stop service, mutate state, start service" recipe needs explicit gates against concurrent state-mutating processes. Don't trust "it never happens"; CI + disk-guard + a manual wipe combined to make it happen exactly once and we lost an hour.

### 2026-05-17: v0.262.2 schema-ordering panic, total outage
**What happened**: a migration added `can_image_share` + `can_file_share` columns to the `roles` table via `CREATE TABLE IF NOT EXISTS` AND a seed `INSERT` that referenced those columns. On fresh DBs (every test environment): `CREATE` created the cols → seed worked → fresh-DB tests all passed → shipped. On the live VPS: `CREATE TABLE IF NOT EXISTS` was a no-op against the existing 10-column table → seed referenced missing columns → `Storage::open().expect()` panicked → systemd crash-loop → nginx 502 → total outage.

**Fix**: v0.262.2 hotfix moved the guarded ALTER blocks (v0.261 image/file + v0.262 R4 + backfill) to run BEFORE the seed loop. Added regression test `upgrade_from_pre_v0261_roles_schema_does_not_panic` that rewinds the roles table to the pre-v0.261 shape and reopens Storage, panics pre-fix, clean post-fix.

**Lesson**: any migration that adds columns to a CREATE TABLE MUST also add them via idempotent ALTER, and the ALTERs MUST precede any seed/INSERT naming them. ALWAYS add an upgrade-path test (rewind schema + reopen). Fresh-DB tests are necessary but insufficient.

### 2026-04-27: BUG-034 updater corrupted Windows binary
**What happened**: the in-app updater downloaded the only release asset (a tar.gz bundle) and renamed it to `.exe`. Result: a corrupted exe with gzip magic bytes that Windows reported as "Unsupported 16-Bit Application".

**Fix**: v0.124.0 made `build-desktop.yml` publish raw `HumanityOS-windows-x64.exe` alongside the tar.gz bundles. `src/updater.rs::find_platform_asset` now prefers raw and refuses archive-only releases ("No binary for this platform") instead of writing the gzip bytes as a corrupt exe.

**Lesson**: if your updater downloads an asset, validate the format before writing it to disk. The fix is forward-only: pre-v0.124.0 releases only have .tar.gz, and the updater correctly refuses them. Don't add a tar.gz fallback, refusing is the right behaviour.

### 2026-05-15: name-only-kick admin protection gap
**What happened**: `handle_mod_action` only checked the "non-admin cannot act on an admin" gate when an explicit target KEY was supplied. The name-only path (target empty, target_name set) skipped the check entirely. A rogue mod could kick/ban an admin by name.

**Fix**: v0.247.0 resolved `candidate_keys = [target key] + keys_for_name(target_name)` and ran the admin/owner protection against the whole set. Also extended the self-action guard to cover name-only self-target + mute (footgun: a mod muting themselves had no easy self-recovery).

**Lesson**: when a feature has two code paths reaching the same outcome (here: key-targeted vs name-targeted moderation), audit BOTH paths against every invariant. Trust assumptions like "only admins use the UI" are not controls.

### 2026-10-03: dev relays and tests kept stopping the operator with Windows Firewall prompts
**What happened**: many times a day, while agents worked, Windows showed "Windows Defender Firewall has blocked some features of this app" for HumanityOS, at paths like `%TEMP%\verify-copresence-relay-imczal\humanityos.exe`, interrupting whatever the operator was doing until he clicked Cancel. Windows asks once per exe PATH when a program listens on a non-loopback address. Two things listened on `0.0.0.0` from paths that are new all the time:
- **The relay itself.** `run_relay()` bound `0.0.0.0:{PORT}` with no way to change it, and `scripts/lib/throwaway-relay.js` runs a copy from a new `mkdtemp` folder every run (verify-copresence, the second-player relay test). 54 firewall rules were for those copies.
- **Two Host-a-node unit tests** in `src/gui/pages/host_node.rs`: one held `0.0.0.0` itself, the other made the node's port pre-check test-bind it. The lib test binary is `target/<profile>/deps/humanity_engine-<hash>.exe`, a new path after every version bump and in every worktree: 209 of the 274 HumanityOS paths in the rule list.
- **The operator's own saved node** (found by the review of the fix). His profile has Host a node's autostart on, port 3210, "Devices on my network", and autostart ran in EVERY instance that used his profile, including agent boots from new exe paths: `just launch-bg` in a worktree, a boot check of `target/release` in place, each new versioned archive. Rules existed for exactly such paths. It also opened his real node database from an agent's build.

None of it needed the network: every client of a dev relay is on `127.0.0.1`.

**Fix**: the relay reads a new `BIND_ADDRESS` setting (`src/relay/mod.rs` `parse_bind_address`). The DEFAULT stays `0.0.0.0`, because the documented LAN node, a router port forward and a direct Tailscale address need it (`docs/admin/SELF-HOSTING.md`); a value that is not an IP address stops the relay rather than widening to every interface. Every dev launcher sets `BIND_ADDRESS=127.0.0.1`: `throwaway-relay.js`, `verify-live-screen.js`, `just run-relay`. `throwaway-relay.js` then asks the OS (netstat / ss / lsof) what the relay's PID listens on and kills it and throws unless it is loopback only, so a revert, or an exe built before the setting existed, fails loudly after at most ONE prompt: the check can only look once the relay is listening, and Windows asks the moment it listens, so the check cannot prevent that first prompt, only every later one (without it a revert would prompt on every run, unnoticed). `scripts/tests/throwaway-relay.test.js` in `just rig-tests` pins the check and proves `startRelay()` calls it and stops a refused relay (on a stand-in relay in node, so no release build is needed); `run_relay_listens_on_the_bind_address_setting` in `src/relay/mod.rs` fails if `run_relay` stops binding the `BIND_ADDRESS` address. Host a node's autostart is HELD BACK in an instance a script launched (`launch_focus::launch_in_background()`, the same test that keeps such boots out of focus and silent); the first click into the window, or Start node, brings it up, so a person using a launcher still gets the node. Host a node gained "Who can connect" (`Only this computer` = `127.0.0.1`), and the tests use it: no test listens on `0.0.0.0` any more. The network case of the pre-check is pinned by checking WHICH addresses it would bind, without binding them.

**Do not revert this to "simplify".** If a dev relay must be reachable from another device for a real reason, set `BIND_ADDRESS=0.0.0.0` for that one run by hand, and expect the prompt. The other way round matters as much: a relay an agent runs BY HAND (`HumanityOS --headless` from a scratch or temp folder) listens on every interface by default and prompts for its new path, so set `BIND_ADDRESS=127.0.0.1` in front of it (`CONTRIBUTING.md` shows the line). Two scratchpad relay paths in the rule list came from such runs. The ~550 firewall rules already created are the operator's to remove (a firewall settings change, not ours).

**Still able to prompt, by design or untested**: the WebRTC UDP socket (`src/net/webrtc.rs`, `0.0.0.0:0`, opened once a client with an identity connects; no prompt was ever recorded for it, and the firewall research found no source saying UDP-only binds prompt), Host a node on "Devices on my network" (the user asked for the network; one prompt is correct there), and `node scripts/preview-server.js` (listens on every interface, through the one fixed `node.exe` path, so at most one prompt ever).

**Lesson**: a dev tool that listens should listen on loopback, and should CHECK that it does, from the OS's point of view rather than from the env it passed. Anything that runs from a fresh path (temp copies, per-hash test binaries, per-worktree builds) multiplies a one-time annoyance into a daily one.

### 2026-10-05: a crawler filled the disk through the git mirror's archive downloads (BUG-169)
**What happened**: a crawler (`ShapBot/0.1.0`) walked commit pages on git.united-humanity.us and asked for source archives of many commits. Forgejo builds each one on disk in `/var/lib/forgejo/data/repo-archive` and keeps it until its midnight cleanup deletes archives older than a day, so about 60 GB piled up in a few hours (57% to 89% between 17:00 and 20:00 UTC, 100% by 02:00 on the 6th). It stayed full for about 22 hours, until Forgejo's own cleanup at midnight on the 7th.

**What it broke**: the disk guard deleted `target/` under a running deploy build, so the v0.1464.0 and v0.1464.1 deploys both failed and the live relay was left running a deleted binary (it survives only while that process lives; a restart finds nothing to run). The git mirror stopped syncing: Forgejo's queue database kept the disk-full write error after space came back, until a restart. The guard posted its critical alert into #announcements 73 times. The VPS copy of the v0.1464.x release files was cut short (GitHub's copy is whole and is what users download).

**How it was found**: four days later, at a session start, from the two red Deploy to VPS runs; nothing reports the relay binary itself, so `systemctl status humanity-relay` showing `(deleted)` was found only by looking. The cause was reconstructed from directory change times (`find / -xdev -type d -newermt ... ! -newermt ...` across the minutes the disk freed), because the guard's journal only ever said "disk 100%".

**Recipe if it recurs**: `journalctl -t humanity-disk-guard | grep WHERE` (the guard now logs folder sizes at 88%); if `repo-archive` is large, the guard clears it at 88%; check `ls -l /proc/$(pgrep -f 'HumanityOS --headless')/exe` for `(deleted)` and redeploy with `just sync` if so; restart Forgejo if `gitea.log` still shows "no space left" with the disk below 90%.

**Lesson**: the 2026-05-21 lesson again, one directory over: the guard's trigger (disk percent) and its cleanup scope covered different things, so it deleted the cache the relay needed while the cause sat untouched. Every service that writes a cache to this disk needs that cache named in the guard, the guard must never delete a build cache under a running build, and an alert must fire once per incident, not once per run.

### 2026-11-09: the release upload to the server hung for hours (BUG-288)
**What happened**: for v0.1552.0 the Build Desktop App run's mirror job sat in `appleboy/scp-action`'s
upload for 1 h 42 min, despite its 15-minute command timeout, and again on a re-run; the server's
release folder was never created, so united-humanity.us/releases lagged the release. Disk and ssh
were fine. A long download from the server to GitHub's CDN slowed to 168 KB/s on its first
connection while a fresh connection got 5.3 MB/s: the path degrades a long transfer.

**Worked round** the same day by hand: the server fetched the 14 files from the GitHub release with
`curl -C -`, a stall limit and retries, each checked against GitHub's SHA-256, into a staging
folder moved into place afterwards, then `regen-releases-manifest`.

**Fixed** by making that procedure the job: the server pulls with
`/usr/local/bin/humanity-mirror-release` (scripts/vps/), and the job, the ssh session and the
script each have a time limit, so a hang ends within the hour. Recipe above ("The download page
lags a release").

**Lesson**: an action's own timeout is not a bound on the job; a job without `timeout-minutes`
runs for GitHub's six hours. And one long transfer over a degraded path never finishes, while
short resumable ones do: move the bytes in pieces that can be checked and resumed.

## Section 3: Anticipated failures (haven't happened yet but probably will)

### nginx maps to wrong upstream after a restart
Mostly happens after an OS update reorders systemd unit start times. Symptom: nginx returns 502 for a few seconds then recovers. If persistent: `systemctl restart nginx`.

### A federated peer turns hostile
The trust-tier system gates inbound federation. If a peer goes bad:
1. Identify them in `federated_servers` table (`sqlite3 /opt/Humanity/data/relay.db "SELECT server_id, name, url, trust_tier FROM federated_servers"`).
2. Demote: `UPDATE federated_servers SET trust_tier = 0 WHERE server_id = '...';` (trust_tier < 2 disconnects them; see `federation.rs::start_federation_connections`).
3. Restart relay to drop active connection.

### Federation flood (any kind of frame)
A misconfigured or hostile peer sends faster than its allowance (chat, edits, deletes, bans, profile copies, signed objects or catch-up requests). Since 2026-10-22 every kind has a per-peer allowance (`src/relay/handlers/federation_flow.rs`): the peer is slowed, and after 15 seconds of the last minute spent slowed it is paused, for longer each time (5, 5, 10, 15, 25, 40, 65, 105 s). The log says `Federation: <key> sent faster than its allowance for too long and is paused`. What it sent while paused is asked for again from its numbered log afterwards, so nothing is lost. The Server settings page's federation list shows each peer's `link.flow` (state, pauses, frames set aside, what it sent by kind). If it keeps happening: demote or remove the peer per above. (Before 2026-10-22 profile copies had no limit at all, and chat and objects over their limits were dropped for good.)

### Multi-device same-identity sync conflict
A user logs in from web + native simultaneously, edits profile from both, clocks are off by minutes. Last-timestamp-wins per `signed_profiles`. If a user reports "I edited my bio and it reverted", suspect clock skew. Mitigation: warn users in Settings → Profile about multi-device editing.

## Section 4: Common "is this normal?" anchors

- **`/health` returns `{"status":"ok"}` with HTTP 200**, relay is alive.
- **Connection count via `/api/stats`**, should be > 0 during normal hours; near 0 at 3am is fine.
- **`journalctl -u humanity-relay -n 100`**, look for `ERROR` or `WARN` lines. Routine `INFO` chatter (peer joined / left, federation hellos) is normal.
- **Disk usage trend on `/opt`**, uploads + DB grow over time; 10GB free is comfortable for the operator's current scale.
- **`backups/` count**, disk-guard keeps the most recent 5 by default. More than that means the rotator isn't firing.

## Update log
- 2026-05-20, initial creation; populated with the four real incidents from the last 30 days + the anticipated failure list seeded from the audit work.
- 2026-10-03, added the dev-relay Windows Firewall prompts (BIND_ADDRESS, loopback-only dev launchers and tests).
- 2026-11-03, added "The relay will not start after an update" (BUG-230: a failed upgrade is told apart from a damaged file).
- 2026-11-09, added "The download page lags a release" and the hung release upload (BUG-288: the server pulls each release itself, verified and resumable).

## The TURN relay abuse and the 12-hour invisible outage (2026-08-07)

**What the operator saw:** "Seems like it is taking a long time to load the
website and connect to the chat server." The site was not slow - it was DOWN,
and the service worker was serving the cached site from local disk while chat
(which has no cache to hide behind) failed honestly.

**What had happened:** Namecheap's abuse team null-routed the VPS at ~10:00 UTC
for "being used for Network Attacks." The coturn TURN relay (voice calls) was
running its LEGACY static credential (`lt-cred-mech`, password committed to the
public repo until v0.857). The code had been fixed and a migration doc written
(docs/admin/turn-rotation.md) - but the attended VPS migration WAS NEVER RUN,
so anyone who read the repo had working relay credentials. Attackers used the
server as a DDoS reflector from ~Aug 4; the relayed packet flood also drove the
box into all-core softirq RCU stalls (17 MB swap, no headroom), so it was dying
AND attacking at once.

**How it was diagnosed (the useful part):**
1. curl from outside: connect timeout on 443 - not slow, DEAD.
2. ssh timeout + 100% packet loss + DNS fine + IP unchanged = network-level
   block or dead host, NOT an application problem.
3. The operator's inbox had the answer (abuse notice). CHECK EMAIL EARLY.
4. VNC console: kernel RCU stalls / soft lockups on every CPU = something
   pegging all cores. Reboot BEFORE forensics when the console is wedged -
   with the network blocked, malware cannot phone home anyway.
5. Evidence chain on the rebooted box: `last` (wtmp) clean; journalctl EMPTY
   because the journal was in RAM (fix: /var/log/journal); /var/log/auth.log
   showed ONLY operator + GitHub CI logins (verify CI IPs against
   api.github.com/meta "actions" ranges before calling them foreign!);
   authorized_keys held exactly one known key; cron clean; `ss -tlnp`
   enumerated every listener as a known service - EXCEPT the one whose config
   was wrong. The "intrusion" needed no intrusion: the credential was public.
6. Backups: the operator-PC pull task had a valid relay.db from 02:00 the same
   morning. Data loss: zero. This task is the reason the rebuild was calm.

**Corrections made along the way (worth remembering):**
- "Dark for 3 days" was WRONG - inferred from the last CI deploy. The backup
  log showed SSH working at 02:00 the same day. Date the outage from the last
  thing that TOUCHED the box, not the last thing that happened to push.
- Three root logins from 68.154.115.179 looked like the smoking gun. That IP
  is a GitHub Actions runner (68.154.0.0/17 is in api.github.com/meta) and the
  logins were our own deploys. VERIFY IP ownership before accusing.

**Remediation:** full OS reinstall (Debian 12), key-only SSH, and
scripts/provision-vps.sh now builds the ENTIRE server from the repo -
firewall default-deny (TURN ports closed), 4 GB swap, persistent journal, no
autologin consoles, fail2ban, unattended upgrades, drift assertions at the
end. coturn is BANNED from the box until the ephemeral-credential migration is
implemented in the provision script itself.

**The class-level lesson:** a security fix whose last step is "then run these
commands on the VPS" is NOT SHIPPED until something verifies it ran. Config
that lives only on the box WILL drift from the repo; the provision script +
its assertions are the fix. Corollary: every monitor we had ran ON the box, so
a whole-box outage was invisible for 12 hours - the off-box uptime check
(HEALTH-DASHBOARD item 1) is operator-actionable and now overdue.

**Recovery sequence if network is blocked (provider abuse case):**
1. Email first, then provider panel: status, VNC console.
2. Root password for console login is set via the panel (SSH keys don't help
   at a tty). noVNC "paste" DROPS AND MANGLES characters - type by hand, and
   verify typed keys with `ssh-keygen -lf` against a known fingerprint.
3. Reply to the abuse ticket with SPECIFIC cause + remediation; ask for flow
   logs; reinstall the OS rather than disinfect.
4. ssh-keygen -R the hostname on the operator PC (host key changes on
   reinstall), put `ops/vps/operator-pubkeys.txt` into root's authorized_keys, then
   `just add-server <name>` on the operator PC does the rest: it writes the server's
   settings from `data/admin/servers.json`, with the certificate's mail address from
   the private file on that PC (a personal address, so it is never in the repo), and
   runs provision-vps.sh there. Without that PC: clone the repo to /opt/Humanity on
   the server, write /opt/Humanity/node.env by hand (the settings are described in
   `scripts/node.env.example`; `node scripts/servers.js env <name>` prints them on any
   computer with the repo) and run provision-vps.sh. Since
   2026-11-28 the script has no built-in identity: without the domain or the mail
   line it refuses to start and names the missing one, and the operator's SSH keys
   are added only because the file's `HUMANITY_SSH_KEYS` line names them.
