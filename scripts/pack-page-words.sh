#!/bin/bash
# =============================================================================
# pack-page-words.sh: each page's own words (scripts/page-words.js) in one archive, with `commit`, the
# commit they were made from.
#
# For the servers, which have no node. The deploy brings it to the server that follows main
# (.github/workflows/deploy.yml), and each release carries it for the servers that follow the releases
# (.github/workflows/build-desktop.yml). scripts/sync-web-root.sh takes it apart, the same lines for both.
#
# Usage: pack-page-words.sh <archive.tar.gz>
# =============================================================================
set -euo pipefail
out="$1"
here="$(cd "$(dirname "$0")/.." && pwd)"
lists="$(mktemp -d)"
trap 'rm -rf "$lists" "$out.part"' EXIT
node "$here/scripts/page-words.js" --out "$lists"
git -C "$here" rev-parse HEAD | tr -d '\n' > "$lists/commit"
# --mode: mktemp's folder is for its owner alone, and the web server has to read what comes out of this one.
# Under its own name only once it is whole, so nothing sends half of it.
tar --mode='u=rwX,go=rX' -czf "$out.part" -C "$lists" .
mv -f "$out.part" "$out"
