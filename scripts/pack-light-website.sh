#!/bin/bash
# =============================================================================
# pack-light-website.sh: what the servers send lighter than the repository holds it, in one archive:
#   words/   each page's own words (scripts/page-words.js)
#   web/     the website's scripts and styles without our comments (scripts/bare-web.js)
#   commit   the commit they were made from
# One that cannot be made is left out, and the servers send what the repository holds.
#
# For the servers, which have no node. The deploy brings it to the server that follows main
# (.github/workflows/deploy.yml), and each release carries it for the servers that follow the releases
# (.github/workflows/build-desktop.yml). scripts/sync-web-root.sh takes it apart, the same lines for both.
#
# Usage: pack-light-website.sh <archive.tar.gz>
# =============================================================================
set -euo pipefail
out="$1"
here="$(cd "$(dirname "$0")/.." && pwd)"
light="$(mktemp -d)"
trap 'rm -rf "$light" "$out.part"' EXIT
part() { # <its folder> <what makes it>...
  if ! "${@:2}" --out "$light/$1"; then
    echo "::warning::${*:2} failed: the archive goes without $1/"
    rm -rf "${light:?}/$1"
  fi
}
part words node "$here/scripts/page-words.js"
part web node --expose-internals "$here/scripts/bare-web.js"
git -C "$here" rev-parse HEAD | tr -d '\n' > "$light/commit"
# --mode: mktemp's folder is for its owner alone, and the web server has to read what comes out of this one.
# Under its own name only once it is whole, so nothing sends half of it.
tar --mode='u=rwX,go=rX' -czf "$out.part" -C "$light" .
mv -f "$out.part" "$out"
