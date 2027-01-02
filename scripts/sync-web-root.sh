#!/bin/bash
# =============================================================================
# sync-web-root.sh — lay out the public web root from a repo checkout.
#
# THE ONE definition of how /var/www/humanity is structured. Extracted from
# .github/workflows/deploy.yml (2026-08-11) because the provision script had
# re-implemented it naively and served a 404 homepage: two copies of layout
# logic is exactly the drift class the 2026-08-07 incident documents. CI's
# deploy step and provision-vps.sh BOTH call this; neither carries its own.
#
# Usage: sync-web-root.sh [repo_dir] [web_root]
# =============================================================================
set -euo pipefail

SRC="${1:-/opt/Humanity}"
DST="${2:-/var/www/humanity}"

mkdir -p "$DST"

# Chat client (its own dir, deletions tracked - stale chat JS is a live bug).
rsync -a --delete "$SRC/web/chat/" "$DST/chat/"
rsync -a "$SRC/web/shared/" "$DST/shared/"
# What we send lighter than the repository holds it: each page's own words (words/, scripts/page-words.js,
# docs/design/words-i18n.md section 13) and the scripts and styles without our comments (web/, scripts/bare-web.js,
# docs/design/web-shell.md section 2.8). The deploy makes them on GitHub and brings them as
# target/light-website.tar.gz, since the live servers have no node; `commit` in there is the commit they were
# made from. A computer with node makes them itself. One without node that stands on a release (public.guide, and
# everybody whose server follows the releases) fetches them from that release: here and not in
# relay-follow-releases.sh, because an update is run by the OLD copy of that script, and by the release's own copy
# of this one. What none of the three gives is sent as the repository holds it: a page reads the whole list of
# words (web/shared/i18n-en.js), and the scripts have their comments. Slower, and complete. Nothing here may end
# the script: half a copy would leave half a website. safe.directory: as further down, for data/.
LIGHT="$DST/.light"
rm -rf "$LIGHT"
mkdir -p "$LIGHT"
packed="$SRC/target/light-website.tar.gz"
light_git() { git -c safe.directory="$SRC" -C "$SRC" "$@" 2>/dev/null || true; }
made_from() { tar -xzOf "$packed" ./commit 2>/dev/null || true; }
laid_out="$(light_git rev-parse HEAD)"
release="$(light_git describe --tags --exact-match --match 'v*' HEAD)"
if [ -n "$release" ] && [ "$(made_from)" != "$laid_out" ] && ! command -v node >/dev/null 2>&1; then
  mkdir -p "$SRC/target" && curl -fsSL --connect-timeout 15 --max-time 180 -o "$packed" \
    "${DOWNLOAD_BASE:-https://github.com/Shaostoul/Humanity/releases/download}/$release/light-website.tar.gz" ||
    echo "The release $release brought no lighter website"
fi
if [ -n "$laid_out" ] && [ "$(made_from)" = "$laid_out" ] &&
  tar -xzf "$packed" -C "$LIGHT" --no-same-owner --no-same-permissions 2>/dev/null; then
  :
else
  rm -rf "$LIGHT"
  mkdir -p "$LIGHT"
  if command -v node >/dev/null 2>&1; then
    node "$SRC/scripts/page-words.js" --out "$LIGHT/words" || rm -rf "$LIGHT/words"
    node --expose-internals "$SRC/scripts/bare-web.js" --out "$LIGHT/web" || rm -rf "$LIGHT/web"
  fi
fi
rm -rf "$DST/shared/words"
if [ -d "$LIGHT/words" ]; then
  mv "$LIGHT/words" "$DST/shared/words"
else
  echo "The pages' own word lists could not be made here: every page reads the whole list"
fi
rsync -a "$SRC/assets/" "$DST/assets/"

# Orphaned pages from retired designs. The pages copy below has no --delete
# (the web root also hosts releases/ and uploads/ that no rsync owns), so
# retired filenames must be removed by name or they serve forever.
for old in skills equipment quests logbook vault knowledge systems streams studio learn resources agents \
           ai-usage audit dashboard data landing projects; do
  rm -f "$DST/${old}.html"
done
rm -f "$DST/pages/resources-app.js"
# Retired 2026-10-20: the Tools page became Apps (apps.html), the Media page became Files
# (files.html) and the Shared Files page became one of its places. Without these lines the old
# pages kept loading on the live site and called routes that no longer exist.
for old in tools media shared-files; do
  rm -f "$DST/${old}.html"
done
rm -f "$DST/pages/tools-app.js" "$DST/shared/media.css"
# Retired 2026-12-08: the space background became a ladder of sizes (shared/bg/galaxy-core-<width>.jpg,
# scripts/gen-web-galaxy-bg.js); the single picture and the hero crop nothing used went with it.
rm -f "$DST/shared/bg/galaxy-core.jpg" "$DST/shared/bg/galaxy-core-hero.jpg"
rm -f "$DST"/pages/media-*.js
# Retired 2026-10-20 with the app's Platform tab: its developer tools are the Dev tab (the website's
# /dev), its Calculator, Notes, Calendar and Browser are on Apps, and Recovery is linked from
# Settings. The hub page had no script of its own (its styles were inline).
rm -f "$DST/platform.html"
# Retired 2026-11-15: Guilds retired into Organisations (/orgs; nginx sends /guilds there). The
# page had no script of its own.
rm -f "$DST/guilds.html"
# Retired 2026-11-27: the Trade page joined the Market (/market,
# pages/market-trades.js), and player trades left the game on 2026-12-24; /trade went with no redirect (CLAUDE.md 2026-10-19).
rm -f "$DST/trade.html" "$DST/pages/trade-app.js"
# Retired 2026-12-11: one name each (docs/design/navigation.md 16.1): Web became Websites
# (websites.html at /websites) and Admin became Server settings (server-settings.html at
# /server-settings); the old addresses went with no redirect (CLAUDE.md 2026-10-19).
rm -f "$DST/web.html" "$DST/pages/web-app.js" "$DST/admin.html" "$DST/pages/admin-app.js" "$DST/pages/admin-console.js"
# Retired 2026-12-17: the Civilization page folded into Mission (its live numbers are /mission's
# "Where we stand", mission-app.js), and /mission stopped forwarding to the Library, so its
# forwarder script went too; /civilization went with no redirect (CLAUDE.md 2026-10-19).
rm -f "$DST/civilization.html" "$DST/pages/civilization-app.js" "$DST/pages/mission-redirect.js"
# Retired 2026-12-18 (BUG-545): the service worker moved to the site root (sw.js, copied below), where it
# covers every page; at shared/sw.js it covered only /shared/, where no page is. Removed by name so a
# browser that registered the old one finds it gone at its next update check and lets it go.
rm -f "$DST/shared/sw.js"
# Retired 2026-12-19: the Crafting page folded into Inventory (its recipe book is the Play page's
# Crafting tab until 2026-12-24); /crafting went with no redirect (CLAUDE.md
# 2026-10-19).
rm -f "$DST/crafting.html"
# Retired 2026-12-24: the recipe book became the Workshop page (workshop.html, pages/workshop-app.js).
rm -f "$DST/pages/crafting-app.js"
# Retired 2026-12-19: the Inventory page became the website's Play page (/play, pages/play-app.js),
# when the desktop's Inventory, Crafting and Quests pages folded into Play; /inventory went with no
# redirect (CLAUDE.md 2026-10-19).
rm -f "$DST/inventory.html" "$DST/pages/inventory-app.js"
# Retired 2026-12-19: the Identity page (its look-up of a DID) became a part of People (people.html,
# "Look someone up", people-app.js), beside the member directory; /identity went with no redirect
# (CLAUDE.md 2026-10-19).
rm -f "$DST/identity.html" "$DST/pages/identity-app.js"
# Retired 2026-12-20: Settings' list of sections carries no icons (the app's has none), and the
# script that drew them went with them.
rm -f "$DST/pages/settings-icons.js"
# Retired 2026-12-20: Play names the realm now, and the page it opens is Avatar (avatar.html,
# pages/avatar-app.js; the desktop's pages/avatar.rs); /play went with no redirect (CLAUDE.md 2026-10-19).
rm -f "$DST/play.html" "$DST/pages/play-app.js" "$DST/data/play_example.json"
# Retired 2026-12-22: the Onboarding page folded into Tasks (tasks.html, "My tasks"), which shows the
# learn-by-doing guides without a sign-up too; /onboarding went with no redirect (CLAUDE.md 2026-10-19).
rm -f "$DST/onboarding.html" "$DST/pages/onboarding-app.js" "$DST/pages/onboarding-icons.js"
# Retired 2026-12-24: Play's Market page went, with trading between players: nothing in the game is bought or
# sold (docs/design/ship-stores.md); /game-market went with no redirect (CLAUDE.md 2026-10-19).
rm -f "$DST/game-market.html" "$DST/pages/market-trades.js" "$DST/pages/trading.js" "$DST/shared/trading.css"
# Retired 2026-07-30: three catalogs merged into data/external/catalog.json.
rm -f "$DST/data/resources.json" "$DST/data/resources/catalog.json" "$DST/data/tools/catalog.json"
# Ops draws the admin map itself since 2026-12-21 (ops-app.js).
rm -f "$DST/pages/ops-admin-map.js"
# The music page's buttons are the app's icon files since 2026-12-23 (shared/icons.js), as every icon is.
rm -f "$DST/shared/transport-icons.js"
# The crypto wallet left on 2027-01-01 (docs/design/wallet.md).
rm -f "$DST/wallet.html" "$DST/wallet-guide.html" "$DST/pages/wallet-app.js" "$DST/pages/wallet-guide-app.js" "$DST/shared/wallet.js" "$DST/pages/wallet-qrcode-loader.js"
rm -f "$DST/data/wallet/guide.json" "$DST/data/i18n/es/wallet/guide.json" "$DST/data/i18n/zh/wallet/guide.json"
# The monthly funding figures became a server's books (2026-12-22, docs/design/money-page.md).
rm -f "$DST/pages/donate-figures.js" "$DST/chat/chat-funding-admin.js"

# The front page with the search became /start (start.html, pages/start-app.js), 2026-12-28.
rm -f "$DST/pages/index-app.js"

# Governance, the page, is called Votes since 2026-12-31 (votes.html, pages/votes-app.js); nginx sends
# /governance there until the DPG review ends (scripts/nginx/humanity.conf).
rm -f "$DST/governance.html" "$DST/pages/governance-app.js"

# Standalone pages: HTML flattened to the root (the site's URLs are
# /profile.html style), their JS under pages/.
mkdir -p "$DST/pages"
for f in "$SRC"/web/pages/*.html; do
  [ -f "$f" ] && cp "$f" "$DST/$(basename "$f")"
done
for f in "$SRC"/web/pages/*.js; do
  [ -f "$f" ] && cp "$f" "$DST/pages/$(basename "$f")"
done

# Root-level files the pages declare by ABSOLUTE path: /favicon.svg, /favicon.png,
# /favicon.ico. Nothing above copies web/*.* at the top level (the loops take
# web/pages/, web/shared/, web/chat/, web/home/), so these shipped in the repo
# and 404'd on every page of the site anyway. Caught 2026-08-25 by fetching them
# against the LIVE origin after a green deploy, which is the only way a
# never-copied file shows up: the repo looks correct and CI looks correct.
for f in "$SRC"/web/favicon.*; do
  [ -f "$f" ] && cp "$f" "$DST/$(basename "$f")"
done
# The crawlers' two files (2026-11-02, docs/design/front-door.md 4.5): /robots.txt (what a search
# engine may fetch: never /api/, the uploads or a person's own pages) and /sitemap.xml (the public
# pages, written by scripts/gen-sitemap.js). nginx's `location /` serves both as files.
for f in robots.txt sitemap.xml; do
  [ -f "$SRC/web/$f" ] && cp "$SRC/web/$f" "$DST/$f"
done
# The service worker, /sw.js (2026-12-18, BUG-545): a worker covers only the folder its script sits
# in, so it lives at the root to be in charge of every page (web/sw.js says why). nginx's
# `location /` serves it as a file.
cp "$SRC/web/sw.js" "$DST/sw.js"
# The one-line Linux setup (2026-12-16, docs/user/install-linux.md): the guide's line downloads
# https://united-humanity.us/install-linux.sh, so the site serves the repo's own copy, current with
# every deploy. nginx's `location /` serves it as a file.
[ -f "$SRC/scripts/install-linux.sh" ] && cp "$SRC/scripts/install-linux.sh" "$DST/install-linux.sh"

# The homepage IS pages/index.html; the loop above already placed it at the
# root. Assert rather than assume - a 404 landing page is the whole reason
# this script exists.
[ -f "$DST/index.html" ] || { echo "!! no index.html landed at the web root"; exit 1; }

# Homepage FLAVORS (web/home/): served under /home/ so an operator can pick
# one for the per-node override exactly as SELF-HOSTING.md documents:
#   ln -sfn /var/www/humanity/home/technical.html /var/www/humanity-site/index.html
# A LINK, so the front page follows every update; a copy is frozen the day it
# is made (public.guide served a months-old copy until 2026-10-12).
# (v0.1144 fix: the flavors shipped in-repo since v0.1141 but this script
# never placed them, so the documented command had nothing to point at on a
# fresh deploy.) Note /home is the Home PAGE route; nginx's $uri.html try_files
# resolves the file before the directory, so home.html keeps winning.
if [ -d "$SRC/web/home" ]; then
  mkdir -p "$DST/home"
  rsync -a "$SRC/web/home/" "$DST/home/"
fi

for dir in activities; do
  if [ -d "$SRC/web/$dir" ]; then
    mkdir -p "$DST/$dir"
    rsync -a "$SRC/web/$dir/" "$DST/$dir/"
  fi
done

# The game data's JSON files, and ONLY those the repo tracks (2026-10-20). On the server $SRC/data
# is also the RUNNING relay's data folder, so copying every *.json under it (as this did until
# then) would publish anything the relay writes there as JSON: a members-only upload of a .json
# file, an upload waiting to be published, a fresh server's files. The repo's list is the game
# data the website is meant to show; nothing the server makes at run time is on it.
mkdir -p "$DST/data"
# safe.directory: on a self-hosted box the checkout can belong to the relay's user while this runs
# as root, and git refuses such a checkout without it (relay-follow-releases.sh does the same).
src_git() { git -c safe.directory="$SRC" -C "$SRC" "$@"; }
if ! src_git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  echo "sync-web-root: $SRC is not a git checkout, so the game data's files cannot be told from the server's own; refusing to copy data/" >&2
  exit 1
fi
# And the tracked data CSVs a page reads, no others (2026-12-08; narrowed 2026-12-09, the seam
# review, after a wildcard over data/*.csv published data/stars.csv, 33.9 MB that no page reads):
# the Library's catalog of things (web/pages/library-things.js) reads data/things/categories.csv and
# data/things/columns.csv, then every list categories.csv names in its file column (plants.csv,
# items.csv, chemistry/elements.csv, ...), the same files the app reads; the Profile page
# (web/pages/profile-app.js) reads data/skills/skills.csv. Tracked only, for the reason above: git
# lists only the tracked files among the names. NUL-separated, for rsync --from0.
# And the Library's translated documents, data/i18n/<code>/library/*.md (2026-12-22: only JSON went
# out, so every one answered 404 and the page showed the English).
# And the pictures the pages draw, data/gui/backgrounds and data/gui/pictures (2026-12-25: the Roadmap's
# planets answered 404, BUG-772), and the scores the Music page offers to download.
# And the app's icons, data/gui/icons (2026-12-28: /hi draws four of them beside its links).
# (scripts/tests/web-root-retired.test.js runs this function on the checkout.)
web_data_files() {
  lists=$(grep -v '^#' "$SRC/data/things/categories.csv" | tail -n +2 | cut -d, -f3 | tr -d '\r' | sed -e '/^$/d' -e 's#^#data/#')
  # shellcheck disable=SC2086 # one name per word: the lists' file names hold no spaces
  src_git ls-files -z -- 'data/*.json' 'data/i18n/*/library/*.md' data/things/categories.csv data/things/columns.csv data/skills/skills.csv data/governance/pictures data/gui/backgrounds data/gui/icons data/gui/pictures 'data/music/scores/*.mei' $lists
}
web_data_files | rsync -a --from0 --files-from=- "$SRC/" "$DST/"
# The Library ships its markdown so the web library renders the SAME documents
# the native Library reads from disk.
rsync -a --delete "$SRC/data/library/" "$DST/data/library/"

# What the Dev workbench's Claude tab shows of main and of TIER 0 (web/pages/dev-claude.js), from
# this checkout, which a deploy has just set to main: so the tab never asks GitHub's API and never
# sends a reader's address to GitHub (BUG-281, 2026-11-07). The commit's subject is one line; its
# backslashes and quotes are escaped for JSON and any control character dropped. Outside data/, on
# purpose: the website's data/ holds only the tracked files above.
mkdir -p "$DST/dev-info"
if subject=$(src_git log -1 --format=%s 2>/dev/null) && at=$(src_git log -1 --format=%cI 2>/dev/null); then
  subject=$(printf '%s' "$subject" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g' | tr -d '\000-\037')
  printf '{"at":"%s","subject":"%s"}\n' "$at" "$subject" > "$DST/dev-info/main.json"
fi
if [ -f "$SRC/docs/PRIORITIES.md" ]; then
  cp "$SRC/docs/PRIORITIES.md" "$DST/dev-info/priorities.md"
fi

# The lighter scripts and styles (above), over the full ones that are all in place by now. One file at a time, each
# whole at once; whatever stops this leaves a full file where a lighter one belongs, which is the same program.
# With the time of our own file: a browser asks by time and size whether its copy is still good, and a deploy
# that did not change a file must not make everybody load it again.
if [ -d "$LIGHT/web" ]; then
  (cd "$LIGHT/web" && find . -type f) | while IFS= read -r f; do
    if [ -f "$DST/$f" ] && touch -r "$SRC/web/$f" "$LIGHT/web/$f"; then mv -f "$LIGHT/web/$f" "$DST/$f"; fi
  done || true
else
  echo "The scripts without our comments could not be made here: they are sent as the repository holds them"
fi
rm -rf "$LIGHT"

echo "web root synced: $SRC -> $DST"
