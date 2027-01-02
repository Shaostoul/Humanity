#!/bin/bash
# =============================================================================
# provision-vps.sh — build the HumanityOS server from a bare Debian 12 or 13 install (both
# project servers run Debian 13: public.guide from its first install, united-humanity.us upgraded
# in place on 2026-11-27).
#
# Born from the 2026-08-07 incident (see docs/INCIDENT-PLAYBOOK.md, "The TURN
# relay abuse"): the old box was hand-built over months, so its real state and
# the documented state drifted — a security migration written in docs was never
# run on the machine, and the gap was found by an abuse team, not by us. THE
# RULE THIS SCRIPT ENFORCES: everything the server is, this script makes. If a
# change is not in here (or in a file this script installs from the repo), the
# change does not exist after the next rebuild — which is exactly the property
# that makes a rebuild survivable.
#
# Idempotent: safe to re-run at any time; every step checks before it changes.
# Run as root on the VPS, from a clone of the repo, with this node's settings in node.env:
#   git clone https://github.com/Shaostoul/Humanity.git /opt/Humanity
#   cp /opt/Humanity/scripts/node.env.example /opt/Humanity/node.env   # then edit it
#   bash /opt/Humanity/scripts/provision-vps.sh
# (the project's own servers: cp /opt/Humanity/ops/vps/node.env.<server> /opt/Humanity/node.env,
# then add HUMANITY_CERT_MAIL by hand: it is not in the repo)
#
# What it deliberately does NOT install:
#   - coturn: BANNED. The old static-credential config is what got the server
#     null-routed. Calls and STUN are served by the relay itself since
#     2026-10-09 (src/relay/call_forwarder.rs: our own STUN and a forwarder that
#     only passes packets between allocations of one room, never to an outside
#     address). Its UDP port is opened in the firewall only when the operator
#     chooses to (HUMANITY_OPEN_CALL_PORT=1, docs/admin/call-forwarder.md), and
#     the assertions at the end check that only the relay listens on it.
#   - transmission (release seeding): installed only when the operator chooses
#     to (HUMANITY_SEED_RELEASES=1, section 10b; docs/admin/torrent-infrastructure.md),
#     its control port on loopback only, its upload capped, TCP only (no DHT and
#     no uTP, so no public UDP port: the lesson of the 2026-08-07 incident), and
#     its peer port opened in the firewall only then. Even installed, nothing
#     seeds until the server's switch is on (Server settings, Services).
#   - forgejo (git mirror): reinstate later from docs/admin/forgejo-setup.md;
#     it is a mirror of GitHub and loses nothing by waiting.
# =============================================================================
set -euo pipefail

# ── Deployment identity ──────────────────────────────────────────────────────
# Everything site-specific is a setting, read from /opt/Humanity/node.env
# (gitignored; scripts/node.env.example is the template) or the environment:
#
#   HUMANITY_DOMAIN=shop.example.com HUMANITY_CERT_MAIL=me@example.com \
#     bash provision-vps.sh
#
# This is the seam that turns "our recovery script" into "anyone's installer" - a
# merchant federating into the network changes these and nothing else in this file.
#
# NO BUILT-IN IDENTITY (2026-11-28). Until then every setting defaulted to the
# project's own server, so a self-hoster who skipped node.env got united-humanity.us's
# domain in their relay's settings, the project operator's mail address on their
# certificate, and the project operator's SSH keys INSTALLED AS ROOT'S ONLY KEYS:
# the operator could log in to their machine as root and their own keys were gone.
# Now the domain and the mail address are required (refused, before anything
# changes, when missing), and root's SSH keys are touched only when HUMANITY_SSH_KEYS
# names a file of keys, which are then ADDED (section 5). The project's own servers
# keep their settings in the repo: ops/vps/node.env.<server>, copied to node.env on a
# rebuild, with the mail line added there by hand: a personal address never goes into
# the repo (docs/INCIDENT-PLAYBOOK.md).
REPO="${HUMANITY_REPO:-/opt/Humanity}"
[ -f "$REPO/node.env" ] && { set -a; . "$REPO/node.env"; set +a; }
DOMAIN="${HUMANITY_DOMAIN:-}"
CHAT_DOMAIN="${HUMANITY_CHAT_DOMAIN:-chat.$DOMAIN}"
CERT_MAIL="${HUMANITY_CERT_MAIL:-}"
# Extra cert names (space-separated). A node with only an apex and its chat
# subdomain leaves this empty.
CERT_EXTRA_DOMAINS="${HUMANITY_CERT_EXTRA:-}"
# A file of SSH public keys to ADD to root's authorized_keys (section 5), a path
# inside the repo or an absolute one. Unset: root's keys are left exactly as they are.
SSH_KEYS="${HUMANITY_SSH_KEYS:-}"
case "$SSH_KEYS" in "" | /*) ;; *) SSH_KEYS="$REPO/$SSH_KEYS" ;; esac
# The relay's call forwarder and STUN responder (one UDP port), the host clients
# are told to reach it at, and whether the firewall lets it in. Written into the
# relay's .env below (TURN_PORT, TURN_PUBLIC_HOST); the port stays closed unless
# HUMANITY_OPEN_CALL_PORT=1 (the operator's call: docs/admin/call-forwarder.md).
CALL_PORT="${HUMANITY_CALL_PORT:-3478}"
CALL_HOST="${HUMANITY_CALL_HOST:-$DOMAIN}"
OPEN_CALL_PORT="${HUMANITY_OPEN_CALL_PORT:-0}"
# Release seeding (GitHub issue 6): install transmission and open its TCP peer port only with
# HUMANITY_SEED_RELEASES=1, the operator's call, since the swarm spends the server's monthly
# transfer allowance. The port and the upload cap come from scripts/vps/release-seeding.json.
SEED_RELEASES="${HUMANITY_SEED_RELEASES:-0}"
SEED_CONF="$REPO/scripts/vps/release-seeding.json"
seed_setting() { python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))[sys.argv[2]])' "$SEED_CONF" "$1"; }
# Calls over TLS on port 443 (2026-12-08), for people whose network lets only web traffic out:
# the name the relay offers them (a turns: address), e.g. turn.example.org. It must point to this
# box in DNS: it goes on the certificate, and nginx's front door on 443
# (scripts/nginx/humanity-stream.conf) passes connections asking for it to the relay's call
# forwarder over TLS. Unset: the front door passes everything to the website and calls over TLS
# are not offered (calls still work over UDP where the network allows it).
TURN_TLS_DOMAIN="${HUMANITY_TURN_TLS_DOMAIN:-}"

say() { echo -e "\n=== $* ==="; }

# Which server build this machine runs (2026-11-28). The same function, letter for letter, is in
# scripts/relay-follow-releases.sh (scripts/tests/server-arm64.test.js holds them equal and runs
# both). Sets RELAY_ASSET to the release's file for this machine and returns 0; or sets RELAY_WHY
# to a sentence saying why there is none and returns 1 for a 32-bit system (no build, ever) or 2
# for a 64-bit processor the releases do not build for (it can be built from source). getconf
# LONG_BIT is the operating system's own width: a Raspberry Pi 4 can boot a 64-bit kernel under a
# 32-bit Raspberry Pi OS, where uname -m alone says aarch64 and an arm64 program could not start.
relay_asset() {
  local machine bits
  machine="$(uname -m)"
  bits="$(getconf LONG_BIT 2>/dev/null)"
  RELAY_ASSET=""
  RELAY_WHY=""
  case "$machine/$bits" in
    x86_64/64 | amd64/64) RELAY_ASSET="HumanityOS-relay-linux-x64" ;;
    aarch64/64 | arm64/64) RELAY_ASSET="HumanityOS-relay-linux-arm64" ;;
    */32 | arm* | i?86)
      RELAY_WHY="this computer runs a 32-bit operating system ($machine, ${bits:-32}-bit). The HumanityOS server needs a 64-bit one, on an x86-64 or arm64 processor: on a Raspberry Pi (3, 4, 5 or Zero 2 W), install Raspberry Pi OS (64-bit)."
      return 1 ;;
    *)
      RELAY_WHY="there is no ready-made HumanityOS server for this computer ($machine, ${bits:-unknown}-bit): releases carry one for 64-bit x86-64 and arm64 systems. It can be built from source (docs/admin/SELF-HOSTING.md, Option B)."
      return 2 ;;
  esac
}

[ "$(id -u)" = 0 ] || { echo "run as root"; exit 1; }
[ -d "$REPO/.git" ] || { echo "clone the repo to $REPO first"; exit 1; }
# The machine first, before anything on it changes: a 32-bit system is refused in words (there is
# no server build for one); a 64-bit processor the releases do not build for builds from source
# below (section 9).
relay_rc=0
relay_asset || relay_rc=$?
if [ "$relay_rc" = 1 ]; then
  echo "!! $RELAY_WHY"
  exit 1
fi
# This node's own identity, before anything changes (no defaults: see the header).
if [ -z "$DOMAIN" ]; then
  echo "!! no domain: set HUMANITY_DOMAIN (the domain this node serves) in $REPO/node.env or the environment (scripts/node.env.example is the template)"
  exit 1
fi
if [ -z "$CERT_MAIL" ]; then
  echo "!! no mail address: set HUMANITY_CERT_MAIL (where Let's Encrypt sends this node's certificate warnings) in $REPO/node.env or the environment"
  exit 1
fi
if [ -n "$SSH_KEYS" ] && ! grep -qE '^[^#]*(ssh-|ecdsa-|sk-)' "$SSH_KEYS" 2>/dev/null; then
  echo "!! HUMANITY_SSH_KEYS names $SSH_KEYS, which holds no SSH public key"
  exit 1
fi
# A host name, not an IP address: the certificate and the TLS hello need a name.
if [ -n "$TURN_TLS_DOMAIN" ] && ! grep -Eq '^[a-z0-9.-]+\.[a-z]+$' <<<"$TURN_TLS_DOMAIN"; then
  echo "!! HUMANITY_TURN_TLS_DOMAIN is $TURN_TLS_DOMAIN, which is not a host name like turn.example.org"
  exit 1
fi
say "provisioning $DOMAIN (chat: $CHAT_DOMAIN, cert mail: $CERT_MAIL)"

# ── 1. Base packages ─────────────────────────────────────────────────────────
say "packages"
export DEBIAN_FRONTEND=noninteractive
# Provider templates ship with interrupted package state more often than not,
# and grub-pc's postinst asks an interactive "which disk?" question that hangs
# forever without a tty (it cost this script's first real run 20 minutes).
# Answer it up front and repair dpkg before asking apt for anything.
BOOT_DISK="/dev/$(lsblk -dno NAME,TYPE | awk '$2=="disk"{print $1; exit}')"
echo "grub-pc grub-pc/install_devices multiselect $BOOT_DISK" | debconf-set-selections
dpkg --configure -a || true
apt-get update -qq
# libnginx-mod-stream: the front door on port 443 (scripts/nginx/humanity-stream.conf).
# python3 runs regen-releases-manifest and reads release-seeding.json below (certbot brought it in
# until 2026-12-19; named here so nothing rests on that).
apt-get install -y -qq nginx libnginx-mod-stream certbot fail2ban nftables git curl rsync \
  build-essential pkg-config libssl-dev sqlite3 unattended-upgrades python3

# ── 2. Rust toolchain (the relay builds on the box, same as CI deploy) ───────
say "rust"
if ! command -v cargo >/dev/null 2>&1; then
  curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal
fi
# shellcheck disable=SC1091
. "$HOME/.cargo/env" 2>/dev/null || true

# ── 3. Swap: the old box had 17 MB and died THRASHING instead of recovering ──
say "swap"
if ! swapon --show | grep -q /swapfile; then
  fallocate -l 4G /swapfile && chmod 600 /swapfile && mkswap /swapfile && swapon /swapfile
  grep -q '^/swapfile' /etc/fstab || echo '/swapfile none swap sw 0 0' >> /etc/fstab
fi

# ── 4. Persistent journal: the old box's journal lived in RAM, so the outage
#       investigation had no history. Never again. ───────────────────────────
say "journald"
mkdir -p /var/log/journal
systemd-tmpfiles --create --prefix /var/log/journal 2>/dev/null || true
# ...and kept 14 days, no longer (operator, 2026-12-09). The journal holds the relay's log
# and every other service's; two weeks is enough to look into an outage or abuse, and
# nothing older stays for anyone who reads the disk, a court order included
# (docs/admin/court-orders-and-removals.md). A drop-in, so Debian's own journald.conf
# stays as shipped; written only when it says something else.
mkdir -p /etc/systemd/journald.conf.d
retention=/etc/systemd/journald.conf.d/90-humanity-retention.conf
retention_says=$'[Journal]\nMaxRetentionSec=14day'
if [ "$(cat "$retention" 2>/dev/null || true)" != "$retention_says" ]; then
  printf '%s\n' "$retention_says" > "$retention"
  echo "the system log is now kept 14 days ($retention)"
fi
systemctl restart systemd-journald

# ── 5. SSH: key-only, no passwords. (Console tty login is unaffected.) ───────
# Root's keys are the machine owner's. This section ADDS the keys in the file
# HUMANITY_SSH_KEYS names (each one not already there) and never removes one; with
# the setting unset it does not touch /root/.ssh/authorized_keys at all (until
# 2026-11-28 it replaced the file with the project operator's keys on every machine,
# see the header). Password login is turned off only once root has a key: turning
# it off on a machine where root logs in with a password would lock its owner out.
# To take a key away, delete its line from /root/.ssh/authorized_keys by hand.
say "sshd"
if [ -n "$SSH_KEYS" ]; then
  [ -d /root/.ssh ] || { mkdir -p /root/.ssh && chmod 700 /root/.ssh; }
  [ -f /root/.ssh/authorized_keys ] || install -m 600 /dev/null /root/.ssh/authorized_keys
  added=0
  while IFS= read -r key || [ -n "$key" ]; do
    key="${key%$'\r'}"
    case "$key" in "" | "#"*) continue ;; esac
    if ! grep -qxF -- "$key" /root/.ssh/authorized_keys; then
      printf '%s\n' "$key" >> /root/.ssh/authorized_keys
      added=$((added + 1))
    fi
  done < "$SSH_KEYS"
  echo "added $added SSH key(s) from $SSH_KEYS to /root/.ssh/authorized_keys (none removed)"
fi
if grep -qE '^[^#]*(ssh-|ecdsa-|sk-)' /root/.ssh/authorized_keys 2>/dev/null; then
  printf 'PermitRootLogin prohibit-password\nPasswordAuthentication no\n' \
    > /etc/ssh/sshd_config.d/harden.conf
  systemctl reload ssh
else
  echo "!! root has no SSH key in /root/.ssh/authorized_keys, so password login is left as it is (turning it off now would lock you out). Add your public key there, or name a file of keys with HUMANITY_SSH_KEYS, then run this again."
fi

# ── 6. No autologin consoles. The old provider image autologged root on the
#       serial console: a passwordless root shell for anyone with panel access.
say "getty"
rm -rf /etc/systemd/system/serial-getty@*.service.d \
       /etc/systemd/system/getty@tty1.service.d
systemctl daemon-reload

# ── 7. Firewall: default-deny inbound. 22/80/443, plus the relay's own call
#       forwarder port (UDP $CALL_PORT) ONLY when the operator opened it with
#       HUMANITY_OPEN_CALL_PORT=1, and the release seeder's TCP peer port ONLY
#       with HUMANITY_SEED_RELEASES=1. Never 5349, never coturn (see the header). ──
say "nftables"
CALL_RULE=""
if [ "$OPEN_CALL_PORT" = 1 ]; then
  CALL_RULE="udp dport $CALL_PORT accept"
fi
SEED_RULE=""
if [ "$SEED_RELEASES" = 1 ]; then
  SEED_RULE="tcp dport $(seed_setting peer_port) accept"
fi
cat > /etc/nftables.conf <<NFT
#!/usr/sbin/nft -f
flush ruleset
table inet filter {
  chain input {
    type filter hook input priority 0; policy drop;
    ct state established,related accept
    iif lo accept
    ip protocol icmp accept
    meta l4proto ipv6-icmp accept
    tcp dport { 22, 80, 443 } accept
    $CALL_RULE
    $SEED_RULE
  }
  chain forward { type filter hook forward priority 0; policy drop; }
  chain output  { type filter hook output  priority 0; policy accept; }
}
NFT
systemctl enable --now nftables
nft -f /etc/nftables.conf

# ── 8. fail2ban (sshd jail on by default) + unattended security updates ──────
say "fail2ban + unattended-upgrades"
# Minimal Debian 12 has no rsyslog, so /var/log/auth.log does not exist and
# fail2ban's default sshd jail CRASHES - a few seconds AFTER systemctl has
# already returned success, so a naive `enable --now` looks green while the
# service dies behind it. Point it at the systemd journal instead, and let the
# assertion block at the end catch any regression.
printf '[sshd]
enabled = true
backend = systemd
' > /etc/fail2ban/jail.d/sshd-systemd.conf
systemctl enable --now fail2ban
systemctl restart fail2ban
printf 'APT::Periodic::Update-Package-Lists "1";\nAPT::Periodic::Unattended-Upgrade "1";\n' \
  > /etc/apt/apt.conf.d/20auto-upgrades

# ── 9. The relay: user, env, build, unit ─────────────────────────────────────
say "relay"
id -u humanity >/dev/null 2>&1 || useradd -r -s /bin/false humanity
mkdir -p "$REPO/data"
if [ ! -f "$REPO/.env" ]; then
  # ADMIN_KEYS intentionally left empty: it is the operator's chat public key,
  # set once by the operator (docs/admin/SELF-HOSTING.md "first admin").
  # ALLOWED_ORIGINS is THE white-label seam (v0.1139): the relay's WS-Origin
  # check, CORS, and CSP all build from it, so browser chat works on THIS
  # node's domain and its chat subdomain. Unset, the relay names only itself
  # (its TURN_PUBLIC_HOST and its own https pages, BUG-329), never another server.
  printf 'ADMIN_KEYS=\nAPI_SECRET=%s\nRUST_LOG=info\nALLOWED_ORIGINS=https://%s,https://%s\n' \
    "$(openssl rand -hex 32)" "$DOMAIN" "$CHAT_DOMAIN" > "$REPO/.env"
  chmod 600 "$REPO/.env"
elif ! grep -q '^ALLOWED_ORIGINS=' "$REPO/.env"; then
  # Existing node from before the seam: append the domain allowlist once.
  printf 'ALLOWED_ORIGINS=https://%s,https://%s\n' "$DOMAIN" "$CHAT_DOMAIN" >> "$REPO/.env"
fi
# The call forwarder's settings are this script's, not hand edits: set (or
# replace) them on every run so the port the relay listens on, the port the
# firewall rule names and the port the assertions check are one value.
set_relay_env() {
  if grep -q "^$1=" "$REPO/.env"; then
    sed -i "s|^$1=.*|$1=$2|" "$REPO/.env"
  else
    printf '%s=%s\n' "$1" "$2" >> "$REPO/.env"
  fi
}
set_relay_env TURN_PORT "$CALL_PORT"
set_relay_env TURN_PUBLIC_HOST "$CALL_HOST"
# Calls over TLS: the relay offers turns:<name>:443 and listens for TURN over TCP on
# 127.0.0.1:$CALL_PORT (TURN_TCP_PORT, the call port by default), where nginx's TLS ending sends it.
if [ -n "$TURN_TLS_DOMAIN" ]; then
  set_relay_env TURN_TLS_HOST "$TURN_TLS_DOMAIN"
else
  sed -i '/^TURN_TLS_HOST=/d' "$REPO/.env"
fi
# The names people's apps reach this relay by (src/relay/audience.rs, 2026-11-21): every signed
# request and sign-in names one, and the relay refuses any other. Written once; an onion address
# scripts/tor-onion-setup.sh adds later stays.
grep -q '^PUBLIC_HOSTS=' "$REPO/.env" || printf 'PUBLIC_HOSTS=%s,%s\n' "$DOMAIN" "$CHAT_DOMAIN" >> "$REPO/.env"
# ── The relay binary: FETCH if we can, build only if we must ────────────────
#
# Measured on the live VPS: RUNNING the relay costs 19.7 MB RSS, 0.5% of one
# core, and a 26 MB binary. BUILDING it costs 1-2 GB of peak rustc memory,
# 1.4 GB of target/, and 31-35 minutes on FOUR cores. If provisioning always
# built, the minimum spec for a HumanityOS node would be set by the COMPILER
# rather than by the software - pricing a small provider out of the federation
# over a cost the software never actually incurs at runtime. A 1 GB / 1 core /
# 20 GB VPS runs this comfortably; it cannot compile it.
#
# So: prefer the prebuilt headless relay published by CI
# (build-desktop.yml, job "relay"), verify its checksum, and fall back to
# building from source only when no prebuilt binary is available for this
# platform. HUMANITY_BUILD_FROM_SOURCE=1 forces the build path. The prebuilt
# file is this machine's (relay_asset, at the top): HumanityOS-relay-linux-x64
# on x86-64, HumanityOS-relay-linux-arm64 on arm64 (2026-11-28).
#
# Provisioning defines the MACHINE; keeping the binary current is the deploy
# pipeline's job - which is why this is skipped entirely when a binary is
# already present.
RELEASE_TAG="${HUMANITY_RELAY_TAG:-latest}"
if [ -x "$REPO/target/release/HumanityOS" ]; then
  say "relay binary already present - leaving it to the deploy pipeline"
elif [ "${HUMANITY_BUILD_FROM_SOURCE:-0}" = "1" ]; then
  say "building relay from source (forced)"
  ( cd "$REPO" && cargo build --release --features relay --no-default-features )
elif [ -z "$RELAY_ASSET" ]; then
  say "building relay from source: $RELAY_WHY"
  echo "(needs ~2 GB RAM and ~1.4 GB disk; on a 1 GB box set up swap first)"
  ( cd "$REPO" && cargo build --release --features relay --no-default-features )
else
  say "fetching prebuilt headless relay $RELAY_ASSET ($RELEASE_TAG)"
  mkdir -p "$REPO/target/release"
  base="https://github.com/Shaostoul/Humanity/releases"
  url="$base/latest/download/$RELAY_ASSET"
  [ "$RELEASE_TAG" = "latest" ] || url="$base/download/$RELEASE_TAG/$RELAY_ASSET"
  tmp="$(mktemp -d)"
  if curl -fsSL "$url" -o "$tmp/relay" && curl -fsSL "$url.sha256" -o "$tmp/relay.sha256"; then
    # The checksum file names the CI path, so compare hashes not filenames.
    want="$(awk '{print $1}' "$tmp/relay.sha256")"
    got="$(sha256sum "$tmp/relay" | awk '{print $1}')"
    if [ -n "$want" ] && [ "$want" = "$got" ]; then
      install -m 755 "$tmp/relay" "$REPO/target/release/HumanityOS"
      say "installed prebuilt relay (sha256 verified)"
    else
      echo "!! checksum mismatch on the downloaded relay - refusing it"
      echo "   expected $want"
      echo "   got      $got"
      rm -rf "$tmp"; exit 1
    fi
  else
    echo "no prebuilt relay available for this platform/tag - building from source"
    echo "(needs ~2 GB RAM and ~1.4 GB disk; on a 1 GB box set up swap first)"
    ( cd "$REPO" && cargo build --release --features relay --no-default-features )
  fi
  rm -rf "$tmp"
fi
# time-sync.target means a real clock sync only while systemd-time-wait-sync is enabled; its wait
# is capped so a box without network time still starts the relay (2026-11-21).
if systemctl cat systemd-time-wait-sync.service >/dev/null 2>&1; then
  mkdir -p /etc/systemd/system/systemd-time-wait-sync.service.d
  printf '[Service]\nTimeoutStartSec=90\n' > /etc/systemd/system/systemd-time-wait-sync.service.d/humanity-limit.conf
  systemctl enable systemd-time-wait-sync.service >/dev/null 2>&1 || true
fi
cat > /etc/systemd/system/humanity-relay.service <<UNIT
[Unit]
Description=Humanity Network Relay
# Once the clock is set (2026-11-21): the relay refuses a signed request made before its own
# start, so a start on a clock still wrong at boot refused everything until it caught up.
After=network.target time-sync.target
Wants=time-sync.target

[Service]
Type=simple
User=humanity
Group=humanity
WorkingDirectory=$REPO
ExecStart=$REPO/target/release/HumanityOS --headless
EnvironmentFile=$REPO/.env
Restart=always
RestartSec=5
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=$REPO/data
NoNewPrivileges=true
PrivateTmp=true
# Every file the relay makes is readable by its own account alone (BUG-285): the database, its
# log, its backups and keys. The deploy also installs this as a drop-in on every server
# (scripts/systemd-dropins/humanity-relay-owner-only.conf).
UMask=0077
# Every socket is an open file, beside the database, the log and the uploads; the default soft
# limit of 1024 would refuse sockets before the relay's own limits decide (flood defense, 2026-11-28;
# also the drop-in scripts/systemd-dropins/humanity-relay-open-files.conf).
LimitNOFILE=65536

[Install]
WantedBy=multi-user.target
UNIT
chown -R humanity:humanity "$REPO/data"
systemctl daemon-reload
systemctl enable humanity-relay

# ── 10. Watchdog + disk guard (repo-owned units) ─────────────────────────────
say "watchdog"
install -m 644 "$REPO"/scripts/systemd/humanity-*.{service,timer} /etc/systemd/system/
systemctl daemon-reload
# The backup timer is the reason the rebuilt box had ZERO backups: it was
# referenced by deploy.yml but its unit file never existed, so every enable
# silently failed under `|| true`. It is a repo-owned unit now (installed by
# the glob above); enable it here and assert it below.
systemctl enable --now humanity-relay-watchdog.timer humanity-disk-guard.timer \
  humanity-backup-db.timer humanity-reboot-if-needed.timer
# Prime it once so a fresh box has a backup within seconds, not 30 minutes.
[ -x /usr/local/bin/humanity-backup-db ] || \
  install -m 755 "$REPO/scripts/humanity-backup-db.sh" /usr/local/bin/humanity-backup-db
systemctl start humanity-backup-db.service || true
# Release-mirror manifest regenerator: the Build Desktop App workflow calls
# this after every mirror upload, so its absence fails the tag build (learned
# on v0.1118.0, the first tag after the rebuild: the original lived ONLY on
# the old box). Installed unconditionally so provisioner runs refresh it.
# Works HTTP-only; picks up torrents automatically if transmission returns.
install -m 755 "$REPO/scripts/vps/regen-releases-manifest" \
  /usr/local/bin/regen-releases-manifest
# The release mirror's puller (BUG-288, 2026-11-09): the same workflow's mirror job runs it over
# ssh for each tag, and it fetches the release's files from GitHub itself, verified, then runs the
# regenerator above. Its absence fails the mirror job, so it is installed unconditionally too
# (every deploy also refreshes both from scripts/server-files.txt).
install -m 755 "$REPO/scripts/vps/humanity-mirror-release" \
  /usr/local/bin/humanity-mirror-release
# ── 10b. The release seeder, ONLY with HUMANITY_SEED_RELEASES=1 (GitHub issue 6;
#        docs/admin/torrent-infrastructure.md). transmission-daemon seeds each
#        release file in place, from the release folder nginx serves, so nothing
#        is copied. The regenerator above makes the torrents and hands them over,
#        and only while the server's switch is on. Its control port listens on
#        loopback only, behind a password made here and kept in /root (never in
#        git); TCP only, upload capped; it never downloads.
if [ "$SEED_RELEASES" = 1 ]; then
  say "release seeder (transmission)"
  DEBIAN_FRONTEND=noninteractive apt-get install -y -q transmission-daemon transmission-cli
  if [ ! -s /root/.transmission-rpc-password ]; then
    (umask 077; head -c 24 /dev/urandom | base64 | tr -d '/+=' > /root/.transmission-rpc-password)
  fi
  chmod 600 /root/.transmission-rpc-password
  # The daemon writes its settings back when it stops, so they are changed while it is stopped.
  systemctl stop transmission-daemon || true
  # The password is read from its file inside Python, never passed on a command line (which any
  # user could read in the process list).
  python3 - "/etc/transmission-daemon/settings.json" /root/.transmission-rpc-password \
    "$(seed_setting peer_port)" "$(seed_setting upload_kb_per_s)" <<'PY'
import json, sys
path, port, up = sys.argv[1], int(sys.argv[3]), int(sys.argv[4])
password = open(sys.argv[2]).read().strip()
try:
    settings = json.load(open(path))
except FileNotFoundError:
    settings = {}
settings.update({
    # Control: loopback only, a password, nothing else may ask.
    "rpc-enabled": True,
    "rpc-bind-address": "127.0.0.1",
    "rpc-port": 9091,
    "rpc-whitelist-enabled": True,
    "rpc-whitelist": "127.0.0.1",
    "rpc-authentication-required": True,
    "rpc-username": "humanity",
    "rpc-password": password,  # the daemon stores it salted and hashed when it starts
    # Peers: one fixed TCP port, no UDP (no DHT, no uTP, no local discovery), no router mapping.
    "peer-port": port,
    "peer-port-random-on-start": False,
    "port-forwarding-enabled": False,
    "dht-enabled": False,
    "utp-enabled": False,
    "lpd-enabled": False,
    "pex-enabled": True,
    "encryption": 1,
    # Upload capped; it seeds what is already on disk and never needs to download.
    "speed-limit-up": up,
    "speed-limit-up-enabled": True,
    "speed-limit-down": 1,
    "speed-limit-down-enabled": True,
    "ratio-limit-enabled": False,
    "idle-seeding-limit-enabled": False,
    "download-dir": "/var/www/humanity/releases",
    "incomplete-dir-enabled": False,
    "start-added-torrents": True,
    # Errors only in the log (2 = error in 4.x): no peer addresses kept.
    "message-level": 2,
})
json.dump(settings, open(path, "w"), indent=4)
PY
  systemctl enable --now transmission-daemon
  # Hand it what is already published (the regenerator seeds only while the switch is on).
  /usr/local/bin/regen-releases-manifest || true
fi
mkdir -p /var/www/humanity/releases

# ── 11. Web root + nginx. Certs must exist before the TLS config loads, so:
#        certbot standalone first (needs :80 free), then the real config. ─────
say "nginx + certs"
# One layout definition, shared with CI's deploy step (see the header of
# sync-web-root.sh for why a second copy of this logic is banned).
bash "$REPO/scripts/sync-web-root.sh" "$REPO" /var/www/humanity
# The operator-owned homepage override (nginx prefers its index.html over the
# repo default; see the "Landing page" block in scripts/nginx/humanity.conf).
# Deploy syncs never touch this tree, so a custom homepage survives updates.
mkdir -p /var/www/humanity-site/site
if [ ! -f /var/www/humanity-site/README.txt ]; then
  cat > /var/www/humanity-site/README.txt <<'SITE'
Your node's homepage lives here.

Drop an index.html in this directory and nginx serves it at / instead of the
stock landing page; delete it to fall back. Ready-made flavors ship in the
repo at web/home/ (e.g. technical.html, the engineer-facing intro). Link
one rather than copying it, so it follows every update:

  ln -sfn /var/www/humanity/home/technical.html /var/www/humanity-site/index.html

Root-absolute includes (/shared/theme.css, /shared/shell.js) keep working in
a custom page, so it inherits the site nav and theme. Put extra assets in
the site/ subdirectory; they are served under /site/. Updates never touch
this directory.
SITE
fi
# THE NAMES ON THE CERTIFICATE, one for all: the domain, its chat name, the TURN name, any HUMANITY_CERT_EXTRA, and the domain with
# www in front, which people type and humanity.conf sends on to the domain (2027-01-01). Each name must point to THIS box or certbot
# fails the whole order (a www that never existed cost this script's second run), so www is asked for when it points where the chat name does.
addresses() { getent ahosts "$1" 2>/dev/null | awk '{ print $1 }' | sort -u; }
www_is_here() { [ -n "$(addresses "www.$DOMAIN")" ] && [ "$(addresses "www.$DOMAIN")" = "$(addresses "$CHAT_DOMAIN")" ]; }
cert_wanted() {
  { printf '%s\n' "$DOMAIN" "$CHAT_DOMAIN" $CERT_EXTRA_DOMAINS $TURN_TLS_DOMAIN
    if www_is_here; then echo "www.$DOMAIN"; fi; } | awk 'NF && !seen[$0]++'
}
cert_has() { openssl x509 -in "/etc/letsencrypt/live/$DOMAIN/cert.pem" -noout -ext subjectAltName 2>/dev/null | grep -o 'DNS:[^, ]*' | cut -d: -f2 || true; }
if [ ! -d "/etc/letsencrypt/live/$DOMAIN" ]; then
  systemctl stop nginx || true
  cert_args=()
  for name in $(cert_wanted); do cert_args+=(-d "$name"); done
  certbot certonly --standalone -n --agree-tos -m "$CERT_MAIL" "${cert_args[@]}" || {
      echo "!! certbot failed (does each of these point here in DNS: $(cert_wanted | tr '\n' ' ')?) - nginx left stopped; re-run when ready"; exit 1; }
fi
# A node that gains a name later (TURN, www): the certificate it already has does not name it, so the same order is made again with the
# name added and every name it has kept (--expand keeps the certificate's folder).
missing="$(cert_wanted | grep -vxF -f <(cert_has) | tr '\n' ' ' || true)"
if [ -n "$missing" ]; then
  systemctl stop nginx || true
  cert_args=()
  for name in $({ cert_wanted; cert_has; } | awk '!seen[$0]++'); do cert_args+=(-d "$name"); done
  certbot certonly --standalone --expand --cert-name "$DOMAIN" -n --agree-tos -m "$CERT_MAIL" "${cert_args[@]}" || {
      systemctl start nginx || true
      echo "!! certbot could not add ${missing% } to the certificate (DNS for it not pointing here yet?)"; exit 1; }
fi
www_is_here || echo "note: www.$DOMAIN does not point to this server, so whoever types it gets no page. Add the DNS record and run this again."
# The site config includes two certbot companion files that only the
# certbot-NGINX plugin creates; standalone certonly does not (third landmine
# this script's first live run found). Both are public, stable content:
# the options file is certbot's standard TLS config, the dhparams are the
# RFC 7919 ffdhe2048 group - the very bytes certbot ships.
if [ ! -f /etc/letsencrypt/options-ssl-nginx.conf ]; then
  cat > /etc/letsencrypt/options-ssl-nginx.conf <<'SSLOPT'
ssl_session_cache shared:le_nginx_SSL:10m;
ssl_session_timeout 1440m;
ssl_session_tickets off;
ssl_protocols TLSv1.2 TLSv1.3;
ssl_prefer_server_ciphers off;
ssl_ciphers "ECDHE-ECDSA-AES128-GCM-SHA256:ECDHE-RSA-AES128-GCM-SHA256:ECDHE-ECDSA-AES256-GCM-SHA384:ECDHE-RSA-AES256-GCM-SHA384:ECDHE-ECDSA-CHACHA20-POLY1305:ECDHE-RSA-CHACHA20-POLY1305:DHE-RSA-AES128-GCM-SHA256:DHE-RSA-AES256-GCM-SHA384:DHE-RSA-CHACHA20-POLY1305";
SSLOPT
fi
if [ ! -f /etc/letsencrypt/ssl-dhparams.pem ]; then
  cat > /etc/letsencrypt/ssl-dhparams.pem <<'DHPARAM'
-----BEGIN DH PARAMETERS-----
MIIBCAKCAQEA//////////+t+FRYortKmq/cViAnPTzx2LnFg84tNpWp4TZBFGQz
+8yTnc4kmz75fS/jY2MMddj2gbICrsRhetPfHtXV/WVhJDP1H18GbtCFY2VVPe0a
87VXE15/V8k1mE8McODmi3fipona8+/och3xWKE2rec1MKzKT0g6eXq8CrGCsyT7
YdEIqUuyyOP7uWrat2DX9GgdT0Kj3jlN9K5W7edjcrsZCwenyO4KbXCeAvzhzffi
7MA0BM0oNC9hkXL+nOmFg/+OTxIy7vKBg8P+OxtMb61zO7X8vC7CIAXFjvGDfRaD
ssbzSibBsu/6iGtCOGEoXJf//////////wIBAg==
-----END DH PARAMETERS-----
DHPARAM
fi
# Debian's nginx computes a 32-byte server-names hash bucket on this CPU,
# too small for our domain set (fourth landmine); 64 is the universal fix.
printf 'server_names_hash_bucket_size 64;\n' > /etc/nginx/conf.d/hash-bucket.conf
# The rate-limit ZONES the site config consumes. Their declarations lived in
# a hand-edited nginx.conf on the old box and were never in the repo (fifth
# landmine, and the incident's whole lesson in miniature). limit_req_zone is
# only legal at http{} scope, hence a conf.d snippet rather than the vhost.
cat > /etc/nginx/conf.d/humanity-limits.conf <<'LIMITS'
limit_req_zone $binary_remote_addr zone=api_read_limit:10m rate=10r/s;
limit_req_zone $binary_remote_addr zone=upload_limit:10m rate=2r/m;
limit_req_zone $binary_remote_addr zone=resumable_limit:10m rate=120r/m;
LIMITS
# Compress text files for browsers (2026-11-30: Debian's gzip types are HTML only, so scripts and
# styles went out at full size, 197 KB for chat/app.js where 63 KB does). JSON is left out on
# purpose: API answers carry per-person data, and compressing a secret beside visitor-controlled
# text can leak it (BREACH). docs/admin/SELF-HOSTING.md says the same.
cat > /etc/nginx/conf.d/humanity-gzip.conf <<'GZIP'
gzip_vary on;
gzip_comp_level 5;
gzip_min_length 1024;
gzip_types text/css text/plain text/xml text/javascript application/javascript application/xml image/svg+xml application/wasm application/manifest+json;
GZIP
# What else a server sets outside the relay: steady lines, room at the door, few tries at ssh, one connection for each browser (2026-12-31).
bash "$REPO/scripts/server-settings.sh" apply
# The web server's logs hold every visitor's internet address. Keep today's file and 2 older ones,
# about 3 days (fail2ban reads them), as united-humanity.us has since 2026-10-12, because every
# server's privacy page says "about 3 days on a server set up the standard way" (2026-11-30,
# src/relay/server_operator.rs; docs/design/privacy-notice.md). Debian's nginx package keeps 14.
# Only the counts in the package's own file change.
if [ -f /etc/logrotate.d/nginx ]; then
  sed -i -E 's/^([[:space:]]*)(weekly|monthly)[[:space:]]*$/\1daily/; s/^([[:space:]]*)rotate[[:space:]]+[0-9]+/\1rotate 2/' /etc/logrotate.d/nginx
fi
# (resumable_limit added 2026-11-07: humanity.conf's /api/upload/resumable has used it since
# 2026-10-11 and the live server declares it, but a fresh server provisioned from this script did
# not, so its `nginx -t` below would have failed with "zero size shared memory zone".)
install -m 644 "$REPO/scripts/nginx/humanity.conf" /etc/nginx/sites-available/humanity
# The repo config is written for the canonical instance; substitute this
# node's domains into the installed copy (server_name lines AND letsencrypt
# paths). Ordered: the chat subdomain first, else the apex rule eats it.
sed -i "s/chat\.united-humanity\.us/$CHAT_DOMAIN/g; s/united-humanity\.us/$DOMAIN/g" \
  /etc/nginx/sites-available/humanity
ln -sf /etc/nginx/sites-available/humanity /etc/nginx/sites-enabled/humanity
rm -f /etc/nginx/sites-enabled/default
# The front door on port 443 (2026-12-08): a stream block at nginx's top level, so it is its own
# file included once at the end of nginx.conf (after the http block closes), never a sites file.
# The TURN name first, else the domain rule turns turn.united-humanity.us into turn.<domain>; no
# TURN name, no turn line, and every TLS connection goes to the website.
install -m 644 "$REPO/scripts/nginx/humanity-stream.conf" /etc/nginx/humanity-stream.conf
if [ -n "$TURN_TLS_DOMAIN" ]; then
  sed -i "s/turn\.united-humanity\.us/$TURN_TLS_DOMAIN/g" /etc/nginx/humanity-stream.conf
else
  sed -i '/# humanity-turn-route$/d' /etc/nginx/humanity-stream.conf
fi
# The node's domain on the certificate paths, and its call port on the relay's loopback listener.
sed -i "s/united-humanity\.us/$DOMAIN/g; s/127\.0\.0\.1:3478;/127.0.0.1:$CALL_PORT;/" /etc/nginx/humanity-stream.conf
grep -q '^include /etc/nginx/humanity-stream.conf;' /etc/nginx/nginx.conf ||
  printf '\n# The front door on port 443: scripts/nginx/humanity-stream.conf\ninclude /etc/nginx/humanity-stream.conf;\n' >> /etc/nginx/nginx.conf
# As many connections as the relay behind it has room for (2026-12-26).
bash "$REPO/scripts/nginx/room.sh" /etc/nginx/nginx.conf
nginx -t
systemctl enable --now nginx
systemctl reload nginx
bash "$REPO/scripts/server-settings.sh" check || echo "!! the settings named above did not take; the server runs without them"
# RENEWAL (2026-12-17). The certificate is first issued --standalone above (nginx cannot start
# before it exists), but it RENEWS through the running nginx: --webroot, answered from
# /var/www/letsencrypt by humanity.conf's port-80 server, and a deploy hook reloads nginx when a
# certificate actually renews. Until 2026-12-17 the renewal stopped nginx before every attempt and
# started it after: seconds of downtime twice a day whenever any certificate on the box was due,
# and a webroot certificate beside it (git.united-humanity.us) could never renew, since its check
# hit a stopped nginx ("Connection refused"). The --expand above writes standalone back into the
# renewal file, which is why this runs after it, on every run.
install -d /var/www/letsencrypt /etc/letsencrypt/renewal-hooks/deploy
rm -f /etc/letsencrypt/renewal-hooks/pre/stop-nginx.sh /etc/letsencrypt/renewal-hooks/post/start-nginx.sh
printf '#!/bin/sh\nsystemctl reload nginx\n' > /etc/letsencrypt/renewal-hooks/deploy/reload-nginx.sh
chmod +x /etc/letsencrypt/renewal-hooks/deploy/reload-nginx.sh
grep -q '^authenticator = webroot' "/etc/letsencrypt/renewal/$DOMAIN.conf" ||
  certbot reconfigure --cert-name "$DOMAIN" --webroot --webroot-path /var/www/letsencrypt -n

# ── 12. DB restore, if a backup was delivered ────────────────────────────────
say "database"
if [ -f /root/relay-restore.db ]; then
  systemctl stop humanity-relay || true
  install -o humanity -g humanity -m 644 /root/relay-restore.db "$REPO/data/relay.db"
  echo "restored relay.db from /root/relay-restore.db"
fi
mkdir -p "$REPO/backups" && chown humanity:humanity "$REPO/backups"
systemctl start humanity-relay

# ── 13. Config drift assertions: the class of failure that caused the rebuild.
#        Each one is a promise the deploy pipeline can also check remotely. ───
say "assertions"
fail=0
if [ -f /etc/turnserver.conf ] && grep -q "lt-cred-mech" /etc/turnserver.conf; then
  echo "!! coturn is installed with static credentials - the exact config that got the server null-routed"; fail=1
fi
# Captured, not piped: under pipefail, `producer | grep -q` fails on the
# producer's SIGPIPE when grep quits at the first match (sixth landmine).
sshd_eff="$(/usr/sbin/sshd -T 2>/dev/null || true)"
grep -q "^passwordauthentication no" <<<"$sshd_eff" || { echo "!! sshd accepts passwords (section 5 turns them off once root has an SSH key: add one, then run this again)"; fail=1; }
nft_rules="$(/usr/sbin/nft list ruleset 2>/dev/null || true)"
grep -q "policy drop" <<<"$nft_rules" || { echo "!! firewall is not default-deny"; fail=1; }
swapon --show | grep -q swap || { echo "!! no swap"; fail=1; }
[ -d /var/log/journal ] || { echo "!! journal is not persistent"; fail=1; }
grep -qx 'MaxRetentionSec=14day' /etc/systemd/journald.conf.d/90-humanity-retention.conf 2>/dev/null || { echo "!! the system log is not kept 14 days (/etc/systemd/journald.conf.d/90-humanity-retention.conf), which the privacy page and SELF-HOSTING.md say"; fail=1; }
grep -Eq '^[[:space:]]*rotate[[:space:]]+2[[:space:]]*$' /etc/logrotate.d/nginx 2>/dev/null || { echo "!! nginx logs are not kept about 3 days (/etc/logrotate.d/nginx), which the privacy page says"; fail=1; }
ok=0; for i in $(seq 1 15); do curl -fsS -m 3 http://127.0.0.1:3210/health >/dev/null 2>&1 && { ok=1; break; }; sleep 2; done
[ $ok = 1 ] || { echo "!! relay /health not answering after 30s"; fail=1; }
# The call forwarder's port: the relay listens on it, and NOTHING else does (the
# relay binds it before /health answers). A coturn left behind, or any other
# program on this port, is exactly the reflector the 2026-08-07 incident was.
call_rows="$(ss -Hulnp "sport = :$CALL_PORT" 2>/dev/null || true)"
if [ -z "$call_rows" ]; then
  echo "!! nothing listens on UDP $CALL_PORT: the relay's call forwarder did not start (voice switched off in data/server-config.json, the port taken, or a relay binary from before 2026-10-09; see journalctl -u humanity-relay)"; fail=1
elif grep -qv '"HumanityOS"' <<<"$call_rows"; then
  echo "!! something other than the relay listens on UDP $CALL_PORT:"; echo "$call_rows"; fail=1
fi
if pgrep -x turnserver >/dev/null 2>&1; then echo "!! coturn (turnserver) is running"; fail=1; fi
# The front door owns port 443, and no site listens there itself (each would fight it for the port,
# and the reload that brings both fails): every http block listens on 127.0.0.1:8443.
grep -q '^include /etc/nginx/humanity-stream.conf;' /etc/nginx/nginx.conf || { echo "!! nginx.conf does not include the port-443 front door (humanity-stream.conf)"; fail=1; }
public_443="$(grep -hE '^[[:space:]]*listen[[:space:]]+([0-9.]+:|\[::\]:)?443\b' /etc/nginx/sites-enabled/* 2>/dev/null || true)"
[ -z "$public_443" ] || { echo "!! a site listens on port 443 itself, where the front door must (move it to 127.0.0.1:8443 ssl proxy_protocol, as humanity.conf does):"; echo "$public_443"; fail=1; }
if [ -n "$TURN_TLS_DOMAIN" ]; then
  # Calls over TLS: the relay's TCP listener answers on loopback ONLY (nginx's TLS ending is its
  # one door; open to the world it would let anyone skip the front door and claim any address in
  # a PROXY header, which the relay believes only from loopback), and the certificate names it.
  tcp_rows="$(ss -Htlnp "sport = :$CALL_PORT" 2>/dev/null || true)"
  grep -q '127.0.0.1:' <<<"$tcp_rows" || { echo "!! nothing listens on TCP 127.0.0.1:$CALL_PORT: the relay did not open calls over TLS (TURN_TLS_HOST in $REPO/.env, or a relay binary from before 2026-12-08)"; fail=1; }
  [ -n "$tcp_rows" ] && grep -vq '127.0.0.1:' <<<"$tcp_rows" && { echo "!! TCP $CALL_PORT listens beyond loopback:"; echo "$tcp_rows"; fail=1; }
  grep -q "DNS:$TURN_TLS_DOMAIN\b" <<<"$(cert_names)" || { echo "!! the certificate does not name $TURN_TLS_DOMAIN"; fail=1; }
fi
if [ "$OPEN_CALL_PORT" = 1 ]; then
  grep -q "udp dport $CALL_PORT accept" <<<"$nft_rules" || { echo "!! HUMANITY_OPEN_CALL_PORT=1 but the firewall does not let UDP $CALL_PORT in"; fail=1; }
elif grep -q "udp dport" <<<"$nft_rules"; then
  echo "!! the firewall lets a UDP port in although HUMANITY_OPEN_CALL_PORT is not 1"; fail=1
fi
SEED_PORT="$(seed_setting peer_port)"
if [ "$SEED_RELEASES" = 1 ]; then
  systemctl is-active --quiet transmission-daemon || { echo "!! HUMANITY_SEED_RELEASES=1 but transmission-daemon is not running"; fail=1; }
  grep -q "tcp dport $SEED_PORT accept" <<<"$nft_rules" || { echo "!! HUMANITY_SEED_RELEASES=1 but the firewall does not let TCP $SEED_PORT in"; fail=1; }
  rpc_rows="$(ss -Htlnp "sport = :9091" 2>/dev/null || true)"
  [ -n "$rpc_rows" ] && grep -vq '127.0.0.1:' <<<"$rpc_rows" && { echo "!! transmission's control port listens beyond loopback:"; echo "$rpc_rows"; fail=1; }
  [ "$(stat -c %a /root/.transmission-rpc-password 2>/dev/null)" = 600 ] || { echo "!! /root/.transmission-rpc-password is missing or readable by others"; fail=1; }
else
  systemctl is-active --quiet transmission-daemon 2>/dev/null && { echo "!! transmission-daemon runs although HUMANITY_SEED_RELEASES is not 1"; fail=1; }
  grep -q "dport $SEED_PORT accept" <<<"$nft_rules" && { echo "!! the firewall lets port $SEED_PORT in although HUMANITY_SEED_RELEASES is not 1"; fail=1; }
fi
sleep 3; systemctl is-active --quiet fail2ban || { echo "!! fail2ban is not running (it can die AFTER start reports success)"; fail=1; }
# The backup timer must be ARMED and must have produced at least one real
# backup - the rebuilt box looked healthy for days with neither (2026-08-12).
systemctl is-active --quiet humanity-backup-db.timer || { echo "!! DB backup timer is not armed"; fail=1; }
compgen -G "$REPO/backups/relay-*.db*" >/dev/null || { echo "!! no DB backup has ever been written"; fail=1; }
# Renewal goes through the running nginx (see RENEWAL), or the certificate expires ~60 days out.
grep -q '^authenticator = webroot' "/etc/letsencrypt/renewal/$DOMAIN.conf" || { echo "!! the certificate does not renew through nginx (its authenticator is not webroot)"; fail=1; }
[ ! -e /etc/letsencrypt/renewal-hooks/pre/stop-nginx.sh ] || { echo "!! a renewal hook stops nginx: downtime at every renewal attempt"; fail=1; }
[ -x /etc/letsencrypt/renewal-hooks/deploy/reload-nginx.sh ] || { echo "!! no hook reloads nginx after a renewal: it would keep serving the old certificate"; fail=1; }
[ $fail = 0 ] && say "PROVISION COMPLETE - all assertions pass" || { say "PROVISION FINISHED WITH FAILURES"; exit 1; }
