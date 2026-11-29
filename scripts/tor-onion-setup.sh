#!/usr/bin/env bash
# ─────────────────────────────────────────────────────────────────────
# Set up a Tor v3 onion service for a HumanityOS relay (privacy, 2026-08-24;
# an address per circuit, 2026-11-29)
# ─────────────────────────────────────────────────────────────────────
# Gives users transport-level IP privacy: over the .onion address the relay
# never learns their network location. Optional and additive; the clearnet
# https:// endpoint is untouched. Full rationale + limits:
# docs/admin/tor-onion-service.md
#
# Usage: sudo scripts/tor-onion-setup.sh [onion_port]   (default 3212)
#
# onion_port is the relay's ONION DOOR (src/relay/onion.rs): a listener of its
# own on 127.0.0.1 that takes only connections carrying the PROXY line Tor
# writes when `HiddenServiceExportCircuitID haproxy` is set, so the relay
# counts each Tor circuit as its own address (before 2026-11-29 the onion
# pointed at the relay's PORT and every onion visitor was one address). It is
# never the relay's PORT (3210) or its owner's door (3211): the relay refuses
# to start with ONION_PORT equal to either.
#
# What it does: refuses, before changing anything, an onion port the relay's
# .env already uses (PORT, OWNER_PORT); backs up the torrc; sets this service's
# own lines IN PLACE (every other line, the operator's own options for this
# service included, is kept where it is: see the torrc step below); checks the
# result with `tor --verify-config` (restoring the backup if it fails);
# restarts tor; and sets ONION_PORT and PUBLIC_HOSTS in the relay's .env.
# Running it again changes nothing more. Restart the relay afterwards:
# sudo systemctl restart humanity-relay
#
# Tested by scripts/tests/tor-onion-setup.test.js, which runs this script under
# bash with HOS_TORRC and HOS_TOR_HOSTNAME pointing into a scratch folder.

set -euo pipefail

ONION_PORT="${1:-3212}"
HS_DIR="/var/lib/tor/humanity"
TORRC="${HOS_TORRC:-/etc/tor/torrc}"
HOSTNAME_FILE="${HOS_TOR_HOSTNAME:-$HS_DIR/hostname}"
ENV_FILE="${HUMANITY_REPO:-/opt/Humanity}/.env"
MARK="# HumanityOS relay onion service (scripts/tor-onion-setup.sh)"

if [ "$(id -u)" -ne 0 ]; then
  echo "Run with sudo (Tor config + service restart need root)." >&2
  exit 1
fi

case "$ONION_PORT" in
  ''|*[!0-9]*) echo "The onion door's port must be a number, got '$ONION_PORT'." >&2; exit 1 ;;
esac
if [ "$ONION_PORT" -lt 1 ] || [ "$ONION_PORT" -gt 65535 ]; then
  echo "The onion door's port must be 1 to 65535, got $ONION_PORT." >&2
  exit 1
fi

# The onion door needs a port of its own: the relay refuses to start with ONION_PORT equal to its
# PORT (3210 when unset) or its OWNER_PORT, and would then stay down. So the relay's .env is read
# first, and a clash stops here, before anything is changed. A value is read as the relay reads
# it: the last line that sets it, a "# comment" after it and quotes left out.
env_value() {
  [ -f "$ENV_FILE" ] || return 0
  grep -E "^[[:space:]]*$1=" "$ENV_FILE" | tail -n 1 | cut -d= -f2- | sed -e 's/#.*//' | tr -d "[:space:]\"'" || true
}
MAIN_PORT="$(env_value PORT)"
MAIN_PORT="${MAIN_PORT:-3210}"
OWNER_PORT="$(env_value OWNER_PORT)"
if [ "$ONION_PORT" = "$MAIN_PORT" ]; then
  echo "The onion door's port $ONION_PORT is the relay's own PORT ($ENV_FILE, 3210 when unset). Nothing was changed. Give another: sudo $0 <port>" >&2
  exit 4
fi
if [ -n "$OWNER_PORT" ] && [ "$ONION_PORT" = "$OWNER_PORT" ]; then
  echo "The onion door's port $ONION_PORT is the relay's OWNER_PORT ($ENV_FILE). Nothing was changed. Give another: sudo $0 <port>" >&2
  exit 4
fi

if ! command -v tor >/dev/null 2>&1; then
  echo "Installing tor..."
  apt-get update -qq && apt-get install -y tor
fi

# The torrc, edited IN PLACE (the review of 2026-11-29: the first version dropped every
# HiddenService line after its mark, so the operator's own HiddenServicePoWDefensesEnabled and
# HiddenServiceMaxStreams for this service, and the next onion service in the file, were deleted).
# Tor reads every HiddenService option as belonging to the HiddenServiceDir above it, so this
# service's section runs from its HiddenServiceDir line to the next HiddenServiceDir. In that section
# the script owns three lines (the virtual port 80, the version, the circuit line) and rewrites them
# right under the HiddenServiceDir line; every other line in the file stays as it is and where it
# is. Without the service in the file, its block is added at the end. Option names are matched
# without regard to case, as Tor reads them.
BACKUP="$TORRC.bak.$(date +%Y%m%d-%H%M%S)"
cp -p "$TORRC" "$BACKUP"
awk -v dir="$HS_DIR" -v port="$ONION_PORT" -v mark="$MARK" '
  function owned() {
    print "HiddenServicePort 80 127.0.0.1:" port
    print "HiddenServiceVersion 3"
    # Tor then writes a PROXY line naming the circuit of each connection, read by the onion door.
    print "HiddenServiceExportCircuitID haproxy"
  }
  {
    low = tolower($0)
  }
  low ~ /^[ \t]*hiddenservicedir[ \t]/ {
    d = substr($0, index(low, "hiddenservicedir") + 16)
    sub(/^[ \t]+/, "", d); sub(/[ \t\r]+$/, "", d); sub(/\/+$/, "", d)
    ours = (d == dir)
    print
    if (ours) { found = 1; owned() }
    next
  }
  ours && (low ~ /^[ \t]*hiddenserviceport[ \t]+80([ \t\r]|$)/ || low ~ /^[ \t]*hiddenserviceversion([ \t\r]|$)/ || low ~ /^[ \t]*hiddenserviceexportcircuitid([ \t\r]|$)/) { next }
  { print }
  END {
    if (!found) {
      print ""
      print mark
      print "HiddenServiceDir " dir "/"
      owned()
    }
  }
' "$BACKUP" > "$TORRC.new"
cat "$TORRC.new" > "$TORRC"
rm -f "$TORRC.new"

# Checked the way Debian's tor unit checks it before every start (its ExecStartPre), so the
# check judges the file as the service will read it (the service's user and data folder).
VERIFY=(tor -f "$TORRC" --verify-config)
if [ -f /usr/share/tor/tor-service-defaults-torrc ]; then
  VERIFY=(tor --defaults-torrc /usr/share/tor/tor-service-defaults-torrc -f "$TORRC" --RunAsDaemon 0 --verify-config)
fi
if ! VERIFY_SAID="$("${VERIFY[@]}" 2>&1)"; then
  cat "$BACKUP" > "$TORRC"
  echo "tor --verify-config refused the new torrc, so the old one was put back ($BACKUP). What it said:" >&2
  echo "$VERIFY_SAID" >&2
  exit 3
fi
echo "Onion-service block written to $TORRC (onion door 127.0.0.1:$ONION_PORT; backup $BACKUP)."

systemctl restart tor

# The hostname file appears a moment after restart.
for _ in $(seq 1 20); do
  if [ -f "$HOSTNAME_FILE" ]; then break; fi
  sleep 0.5
done

if [ ! -f "$HOSTNAME_FILE" ]; then
  echo "Tor restarted but no hostname yet; check 'journalctl -u tor' and re-run." >&2
  exit 2
fi

ONION="$(tr -d '[:space:]' < "$HOSTNAME_FILE")"
echo ""
echo "Onion address (publish this alongside your clearnet URL):"
echo "$ONION"

# The relay must answer to the onion name (2026-11-21): every signed request and sign-in names
# the address the app connected to, and the relay refuses a name it was not given
# (src/relay/audience.rs). Tor's port 80 is the default, so the name has no port. And it must
# open the onion door Tor now points at (ONION_PORT, 2026-11-29).
if [ -f "$ENV_FILE" ]; then
  cp -p "$ENV_FILE" "$ENV_FILE.bak.$(date +%Y%m%d-%H%M%S)"
  if grep -q '^PUBLIC_HOSTS=' "$ENV_FILE"; then
    grep -q "^PUBLIC_HOSTS=.*$ONION" "$ENV_FILE" || sed -i "s|^PUBLIC_HOSTS=\(.*\)|PUBLIC_HOSTS=\1,$ONION|" "$ENV_FILE"
  else
    printf 'PUBLIC_HOSTS=%s\n' "$ONION" >> "$ENV_FILE"
  fi
  if grep -q '^ONION_PORT=' "$ENV_FILE"; then
    sed -i "s|^ONION_PORT=.*|ONION_PORT=$ONION_PORT|" "$ENV_FILE"
  else
    printf 'ONION_PORT=%s\n' "$ONION_PORT" >> "$ENV_FILE"
  fi
  echo "$ENV_FILE names the onion address (PUBLIC_HOSTS) and the onion door (ONION_PORT=$ONION_PORT)."
  echo "Restart the relay to take them: sudo systemctl restart humanity-relay"
  echo "Until it restarts, onion visitors reach nothing (Tor points at the onion door, which only a relay with ONION_PORT opens)."
else
  echo "No $ENV_FILE here: add the onion address to the relay's PUBLIC_HOSTS and set ONION_PORT=$ONION_PORT, then restart the relay."
fi
