#!/usr/bin/env bash
# server-settings.sh apply|check: what a HumanityOS server sets outside the relay, so that a crowd gets in, people far away and on phones keep a steady
# line, and nobody guesses at its ssh door for long (2026-12-31; on both project servers since 2026-12-27).
#
#   apply   writes the settings and puts them to use (provision-vps.sh runs it on a new server; safe to run again)
#   check   changes nothing: looks at what the running server really uses, says each one it lacks, and ends with 1 if it lacks any
#           (scripts/check-server-files.js runs it on the project's servers over ssh: `just server-files`, `just brief`)
#
# Two more live in the site's own files and are looked at here too: how many may knock at once (`backlog=4096` in scripts/nginx/humanity.conf and
# humanity-stream.conf), and how many nginx takes (scripts/nginx/room.sh).
#
# ETC: another folder than /etc, for the test (scripts/tests/server-settings.test.js).
set -u
ETC=${ETC:-/etc}
NET=$ETC/sysctl.d/90-humanity-net.conf
HTTP2=$ETC/nginx/conf.d/humanity-defaults.conf

# `http2 on;` came with nginx 1.25.1. Debian 12 carries 1.22, which would not start with it.
knows_http2_on() {
  local v; v=$(nginx -v 2>&1 | sed -n 's/^nginx version: nginx\/\([0-9.]*\).*/\1/p')
  [ -n "$v" ] && [ "$(printf '%s\n1.25.1\n' "$v" | sort -V | head -1)" = 1.25.1 ]
}

apply() {
  set -e
  mkdir -p "$ETC/modules-load.d" "$ETC/sysctl.d" "$ETC/ssh/sshd_config.d" "$ETC/nginx/conf.d"
  # Steady speed over lines that lose a little (phones, oceans), and room for 4,096 who knock in the same moment.
  printf 'tcp_bbr\n' > "$ETC/modules-load.d/humanity-bbr.conf"
  printf '%s\n' '# HumanityOS, 2026-12-27: steadier on phones and far away, and room for a rush.' \
    'net.core.default_qdisc = fq' 'net.ipv4.tcp_congestion_control = bbr' 'net.ipv4.tcp_max_syn_backlog = 4096' > "$NET"
  modprobe tcp_bbr || echo "!! this computer's kernel has no bbr: it keeps the way it had"
  sysctl -q -p "$NET" || echo "!! not every setting in $NET was taken (a rented container cannot set its host's)"
  # Three tries for each connection at the ssh door, and no windows sent through it. Whoever keeps more than three keys in their ssh agent
  # names the right one: ssh -o IdentitiesOnly=yes -i <key>.
  printf 'MaxAuthTries 3\nX11Forwarding no\n' > "$ETC/ssh/sshd_config.d/10-humanity.conf"
  if sshd -t; then systemctl reload ssh || echo "!! ssh did not read its settings anew: systemctl status ssh"; else rm -f "$ETC/ssh/sshd_config.d/10-humanity.conf"; echo "!! sshd does not take MaxAuthTries 3: left as it was"; fi
  # One connection for each browser where it opened six.
  if knows_http2_on; then
    printf '# One connection a browser instead of six (2026-12-27).\nhttp2 on;\n' > "$HTTP2"
  else
    rm -f "$HTTP2"
    echo "this nginx is older than 1.25.1, so browsers open several connections each, as they did"
  fi
}

lacks=0
# is <what, in words> <what it is> <what it should be>; at_least the same, for a number.
is() { [ "$2" = "$3" ] && return; lacks=$((lacks + 1)); echo "LACKS $1: ${2:-nothing} where it should be $3"; }
at_least() { [ "${2:-0}" -ge "$3" ] 2>/dev/null && return; lacks=$((lacks + 1)); echo "LACKS $1: ${2:-nothing} where it should be at least $3"; }

check() {
  local all
  is "a steady line over phones and oceans (tcp_congestion_control)" "$(sysctl -n net.ipv4.tcp_congestion_control 2>/dev/null)" bbr
  is "its queue (default_qdisc)" "$(sysctl -n net.core.default_qdisc 2>/dev/null)" fq
  at_least "room for who knocks (tcp_max_syn_backlog)" "$(sysctl -n net.ipv4.tcp_max_syn_backlog 2>/dev/null)" 4096
  at_least "room for who waits at the door (somaxconn)" "$(sysctl -n net.core.somaxconn 2>/dev/null)" 4096
  # What waits at each door: the third column of a listening socket.
  at_least "room at the website's door, port 443" "$(ss -ltnH 2>/dev/null | awk '$4 ~ /:443$/ && (!n || $3 < n) { n = $3 } END { print n }')" 4096
  if ss -ltnH 2>/dev/null | awk '$4 ~ /:8443$/ { f = 1 } END { exit !f }'; then
    at_least "room at the website's inner door, port 8443" "$(ss -ltnH | awk '$4 ~ /:8443$/ { print $3; exit }')" 4096
  fi
  all=$(sshd -T 2>/dev/null)
  is "few tries at the ssh door (MaxAuthTries)" "$(awk '$1 == "maxauthtries" { print $2 }' <<< "$all")" 3
  is "no windows through ssh (X11Forwarding)" "$(awk '$1 == "x11forwarding" { print $2 }' <<< "$all")" no
  all=$(nginx -T 2>/dev/null)
  at_least "how many nginx takes (worker_connections; scripts/nginx/room.sh)" "$(sed -nE 's/^[[:space:]]*worker_connections[[:space:]]+([0-9]+);.*/\1/p' <<< "$all" | head -1)" 16384
  if knows_http2_on; then
    is "one connection for each browser (http2)" "$(grep -qE '^http2 on;' <<< "$all" && echo on)" on
  fi
  [ "$lacks" = 0 ] && echo "SETTINGS OK"
}

case "${1:-}" in
  apply) apply ;;
  check) check; [ "$lacks" = 0 ] ;;
  *) echo "usage: server-settings.sh apply|check"; exit 2 ;;
esac
