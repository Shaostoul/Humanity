#!/usr/bin/env bash
# room.sh [nginx.conf]: how many connections nginx takes, so that it never fills before the relay behind it does.
#
# The relay finds by itself how many people it has room for (docs/design/flood-defense.md, section 24), but everybody
# comes through nginx, which has a limit of its own for each of its processes (one for each core). One person takes four
# connections there: in from their device at the front door on port 443 (humanity-stream.conf) and out of it to the
# website's own door, in at that one and out to the relay.
#
# 16,384 for each process is some 4,000 people a core, more than their memory holds, and costs about 7 MB a core. Every
# connection is an open file too, so the most open files goes up with it.
#
# Run by provision-vps.sh on a new server, and once by hand on an older one: sudo bash scripts/nginx/room.sh
# Safe to run again. Without a file named it checks the whole configuration before nginx takes it, puts the old one back if that fails, and
# everybody who is connected stays connected.
set -euo pipefail

CONNECTIONS=16384
FILES=32768
CONF=${1:-/etc/nginx/nginx.conf}

old=$(mktemp)
trap 'rm -f "$old"' EXIT
cp -p "$CONF" "$old"

if ! grep -qE '^[[:space:]]*worker_connections[[:space:]]+[0-9]+;' "$CONF"; then
  echo "!! $CONF has no worker_connections line: set it to $CONNECTIONS in its events block by hand" >&2
  exit 1
fi
sed -i -E "s/^([[:space:]]*)worker_connections[[:space:]]+[0-9]+;/\1worker_connections $CONNECTIONS;/" "$CONF"
if grep -qE '^[[:space:]]*worker_rlimit_nofile[[:space:]]+[0-9]+;' "$CONF"; then
  sed -i -E "s/^([[:space:]]*)worker_rlimit_nofile[[:space:]]+[0-9]+;/\1worker_rlimit_nofile $FILES;/" "$CONF"
else
  # Outside every block, before the first of them.
  sed -i -E "0,/^[[:space:]]*events[[:space:]]*\{?/s//worker_rlimit_nofile $FILES;\n&/" "$CONF"
fi

if cmp -s "$old" "$CONF"; then
  echo "nginx already takes $CONNECTIONS connections for each of its processes"
  exit 0
fi
# Whoever names the file checks and reloads themselves (provision-vps.sh, once everything is in place).
if [ $# -eq 0 ]; then
  if ! nginx -t; then
    cat "$old" > "$CONF"
    echo "!! nginx does not take the new numbers: the old file is back" >&2
    exit 1
  fi
  # A server that is only being set up starts it later.
  if systemctl is-active --quiet nginx; then systemctl reload nginx; fi
fi
echo "nginx takes $CONNECTIONS connections for each of its processes now"
