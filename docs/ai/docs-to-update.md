# Docs to update: code that landed, for the cloud project

This file hands work from the code sessions (on the operator's PC and laptop) to the HumanityOS
cloud project, which writes everything except code (`docs/ai/cloud-project.md`). The operator,
2026-12-18: "Since you're focusing on code and the claude duet is focusing on everything else,
make sure you inform the duet to update docs as you develop them."

## How it works

- **Whoever lands code on main adds an entry here in the same commit.** That is the orchestrator
  when it merges a session's branch, or a session that lands its own work. Each entry gives the
  date, the commit, what changed in plain words (what a person now sees or can do), and the docs
  it leaves out of date that the change itself did not fix. To find them, grep the page's,
  setting's or file's name in `docs/user/`, `docs/admin/`, `data/help/` and `docs/OVERVIEW.md`.
- **The code change still keeps its own design doc and agent docs true in the same change** (the
  Router in CLAUDE.md), so the next agent never acts on a stale one. It also records its own bug
  in `docs/BUGS.md`. Everything else goes here:
  - the user and admin guides;
  - the in-app help and how-tos, and the glossary;
  - `docs/FEATURES.md` and `docs/STATUS.md`, when the change did not touch them;
  - the overview and the outreach notes.
- **A cloud thread takes entries from the top.** It updates the docs against the code, adding a
  dated "Checked against the code" line where the doc carries one, and deletes the entry in the
  same pull request. Several entries for one doc can share a pull request.
- **Coming** lists code still on a branch. Leave its docs alone until it lands, or they get
  written twice.

## To update

### 2026-12-18, (BUG-545): the website's service worker is in charge of its pages

The website's service worker is one file at the site root, `/sw.js`, registered once by the shell.
Before, it sat in `/shared/` and covered no page, and the chat registered a `/sw.js` that did not
exist ("SW failed" on every chat load). Now a person who has allowed notifications gets Web Push
from the website when no tab is open: the subscription never completed before. Nothing new asks
anyone anything (the chat still subscribes only after "Turn on" and the browser's own question).
The worker asks the network first for every file, so a page never runs or shows yesterday's file
while online; offline, an open page still gets what it fetched last. The design doc (web-shell.md
2.5), the notifications design, FEATURES.md and the crypto table's Web Push row were updated in
the commit. Out of date: nothing found in `docs/user/`, `docs/admin/`, `data/help/` or
`docs/OVERVIEW.md` (SELF-HOSTING.md's `/api/push/*` row is still true). For the release that
carries it, the outreach line: notifications from the website now reach you with no tab open.

### 2026-12-18, (BUG-546): the app's web bundle lists its homepage once

`scripts/bundle-web.js` no longer writes a redirect to the chat over `app/web/index.html`: the
bundle's `/index.html` is the homepage, listed once in its manifest. Nothing reads the bundle yet,
so nobody sees a difference. Out of date: nothing found (no guide in `docs/user/`, `docs/admin/`,
`data/help/` or `docs/OVERVIEW.md` describes the bundle); delete this entry.

### 2026-12-18, (BUG-543): the website's notes are in the backup and the own-device sync again, still sealed

The website's notes and log go into the file Settings > Export / Import > Export JSON downloads
again, and to your other devices when you press Sync in the chat, both still sealed under your
identity (BUG-534 had left them out of both, so a cleared browser lost them). Importing the file,
or syncing, merges them into the notes this browser keeps; they open only with the identity that
wrote them. Out of date: the Notes help topic in `data/help/topics.json`, "Notes are not copied to
a server or to your other devices": on the website they reach your other devices and your backup
file sealed, never a server.

### 2026-12-18, (BUG-542): words on clickable things are part of them

On the desktop, clicking a note's words in the Notes list opens it (before, only the gaps between
its lines did), and clicking a switch's words flips the switch, wherever the shared switch is drawn
(before, the words did nothing; the Maps page's "Open where I left it" sits over the map, and a
click on it reached neither). Out of date: nothing found. No guide in `docs/user/`, `docs/admin/`,
`data/help/` or `docs/OVERVIEW.md` says where to click, so this entry needs no update; delete it.

### 2026-12-18, eabd0169a (v0.1592.0): the release's outreach entry

v0.1592.0 is tagged. Its release notes (`gh release view v0.1592.0`) are the source. Add its
entry to `docs/outreach/since-last-update.md`, one line each, the way a player would hear it:
- the desktop's Mission, Rules, Roadmap and Devlog pages;
- the four corners menu finished;
- notes kept encrypted;
- the Identity page's Look up and the Wallet's honest send;
- the colony ships at full size (F9 to fly, Z for the zone view, X for the materials look) and
  Maps' Compare ships;
- moderation in the admin log;
- the certificates renewing without stopping the site.

Leave out the contributor items. The notes say the website's notes return to the backup and to
sync between your own devices in the next release. Write that line when the release that carries
BUG-543 is tagged, not before.

### 2026-12-18, "Ship generator rungs 0 and 1": every colony ship size, on Maps and full size in the world

Every size of colony ship (the sector car, Drum 1 as a three-car train, and the colony module at
10,000, 100,000 and 1,000,000 homes) is generated from one small order file in `data/ship/orders/`
by the rules in `data/ship/gen_rules.ron`. A new size is a new order file.
- **On the Maps page:** a fifth view, Compare ships. It shows every size side by side, cut in half
  along the spin axis, in flat zone colours, true scale or each fitted. Under each ship are its
  figures. A click on the legend shows one kind alone, a click on a part names it, and Change
  edits an order's fields in place.
- **In the world:** Z steps the zone view through whole, cut in half, cut across, and off. It is
  also Settings, Graphics, "Ship zone view", with its cost, and the Maps "Ship zones" layer. Every
  size stands at full size in a row past the far end of your ship, smallest first. F9 flies you
  round them, and the mouse wheel speeds the flight up. A saved order or rules file redraws
  within a second.

The design docs (ship-generator.md, ship-geometry.md, the master plan), the crate cards,
`docs/FEATURES.md`, `docs/STATUS.md` and `docs/PRIORITIES.md` were updated in the commit. Still
out of date:
- **`data/help/topics.json`, the Maps topic,** names four views. The Compare ships view and the
  Ship zones layer are missing.
- **`docs/user/creating/ship-and-home.md`** has no section on the ship generator's files. These
  are the order files (homes per ring or a radius, rings per car, cars, the band or drum shape,
  gravity, the shield, the hull material, the head), `gen_rules.ron` (the cell grid, path widths,
  shared cells), `zone_kinds.ron` (the colours) and `drums.ron` (the lineup, the patch settings,
  each part's material). Each file's header comments say what its fields do. Leave the seed ship
  parts alone: see Coming.
- **`docs/user/creating/key-bindings.md`** does not list `toggle_zone_view` (Z) among the actions
  you can rebind, if it lists actions.
- **The glossary:** no card for "zone view" or "spin axis", if the app's words mark them.
- **The release note** in `docs/outreach/since-last-update.md` for the release that ships it.

### 2026-12-18, "The generated ships in their materials" (ship generator goal 2), same landing

X in the zone view, or Settings, Graphics, "Ship look", switches the generated ships between their
zone colours and their materials. Materials is the default: the steel hull's welded plates, glass
roofs in their frames, grass and soil on the floor, the radiators' panels, the shield's water, lit
by the sun with shadows. Each look is one row of `data/ship/looks.ron`, editable in Notepad. Also
in this landing: from far off the ships no longer vanish past the render distance, and faces that
lay on one another no longer flicker.

The design doc (ship-generator.md section 6), `docs/FEATURES.md` and the crate card were updated in
the commit. Still out of date:
- **`docs/user/creating/key-bindings.md`**: `ship_look` (X) joins `toggle_zone_view` (Z), if it
  lists actions.
- **`docs/user/creating/ship-and-home.md`**: `data/ship/looks.ron` (each material's pattern,
  colours, plate size, seam width, roughness; its header says what each field does), beside the
  generator's other files in the entry above.
- **The release note**, as above.

### 2026-12-18, 0c156be85 and "Four corners: the hover made plain app-wide": the four corners finished

What a person now sees, in the desktop app and the website alike. Under the pointer every button
gets a lighter face and a 2-point outline (black on the corners' light bands, so it shows there
too). The clock writes UTC after the time when the Time zone setting is UTC, and a press opens the
Calendar on the day the clock shows. The bell beside Society shows a small dot when a conversation
is unread and no notice is waiting, and its panel says how many, with Open Chat. Tab reads the
bars left to right, top bar first; on a narrow window the clock gives way first. Out of date:
`docs/user/getting-started.md`, the Four corners line, says a press on the date and time opens
"the Calendar on today" (now the day the clock shows) and says nothing of the UTC word, the bell
beside Society or its dot. `docs/user/creating/top-menu.md` was checked and is current;
`data/help/topics.json` says nothing about the corners.

### 2026-12-18, 37716a1d5 (BUG-541): the desktop Wallet cannot send yet, and says so

The desktop Wallet page's send form is gone: its Send button wrote a "Sent" line into the history
and took the amount off the balance without sending anything. The card in its place says the
desktop app cannot send SOL yet and names the website's Wallet page, which can, from the same
wallet. Out of date: the wallet help topic in `data/help/topics.json` ("From the Wallet page you
can check your balance, send and receive payments, stake, see token swaps") is true of the
website only; say what the desktop page does (balance, address, history, tokens).

### 2026-12-18, aafc9374d (BUG-540) and a20e8ee8f (BUG-539): federation key words, every proposal kind

Both apps' New proposal forms now list every kind of proposal the server takes (the nine in
`data/governance/proposal_types.ron`, each with its own turnout and majority) where they offered
three. Out of date: `docs/user/skills/making_an_agreement_that_holds.md`, around line 494, names
the three ("a local rule, a change to one of the server's settings, or an amendment to the
Humanity Accord"). BUG-540 only renamed the Host Node page in messages and the website's Add by
key field (Server settings, under Federation); no guide named it.

### 2026-12-18, 027db82cb (BUG-435): the desktop Identity page's Look up works

Typing a DID on the desktop Identity page and pressing Look up (or Enter) now asks the server
and shows what it knows: the public key, the trust score and its parts, the credentials issued to
it, and whether it says it is an AI, with its own words for each kind of failure. Out of date:
the identity help topic in `data/help/topics.json` says nothing of the page's Look up. Found
while checking: the same topic says "The same key is also your wallet address", untrue since
2026-11-19 (the wallet key is made from the seed under its own label, `docs/design/wallet.md`).

### 2026-12-18, d32bb46f3 (BUG-535): every kick, ban and mute is in the admin log

A kick, ban or mute and their undoing, typed in chat (`/kick`, `/ban`, `/mute` and the rest), from a
profile's buttons or in a report's decision, and the typed `/verify`, `/unverify` and `/donor`, now
write a row in Server Settings > ADMIN > Every admin action > Admin log (what was done, never to
whom); before, only what Server Settings itself ran was logged. Worth a line in
`docs/admin/SELF-HOSTING.md`'s table of chat commands (around line 1153) and in `docs/admin/breach-plan.md`'s "Notice it".

### 2026-12-18, 863c6fad9 (BUG-533) and a6b7d30f0 (BUG-534): notes are kept encrypted per identity

Notes are now kept encrypted under your identity: on the desktop in a file per identity in the
`notes` folder beside config.json (no longer in plain text in personal.json), on the website in
this browser. They open only while your identity is unlocked; locked, the Notes page says so.
Out of date: the Notes help topic in `data/help/topics.json` ("kept in a file on this computer",
"kept in this browser"); check its passphrase-lock and Log lines against
`web/pages/notes-app.js` and `src/gui/pages/notes.rs`.

### 2026-12-18, "The desktop gets Mission, Rules, Roadmap and Devlog": four desktop pages, Civilization folded into Mission

The desktop app now has its own Mission, Rules, Roadmap and Devlog pages, mirroring the website's.
Mission holds the old Humanity page's mission text and the live community numbers (the website's
/civilization page was folded into /mission and deleted, no redirect). The **H** button's Humanity
page is now a hub of cards, one per page of the Humanity row (Mission, Governance, Laws, Rules,
Directory, Donate, Roadmap, Devlog, the Humanity Accord), on both apps. The Rules page's takedown
log and copyright form open on the Files page. The Roadmap shows the newest three updates at its
top, and the Devlog lists every release with Load older releases. The page list
(`docs/user/every-page.md`), `docs/PAGES.md`, `docs/FEATURES.md` and the help topics for Humanity
and Mission were updated in the commit. Still out of date:
- `docs/user/skills/the_law_where_you_live.md` ("How HumanityOS and the game model it") says the
  Laws section is on the Humanity page: Laws is its own page, a card on the Humanity page.
- `docs/user/rights/unfinished_software.md` names the roadmap in the Library and on the website;
  the desktop has a Roadmap page now too.
- The help topics for Roadmap, Devlog and Rules (`data/help/topics.json`) are true but say only
  the basics: what the desktop page adds (the newest updates on the Roadmap, Follow and Load older
  releases on the Devlog, "Open the log" and "Report a copyright problem" on Rules) is unwritten.
- The release note in `docs/outreach/since-last-update.md` for the release that ships it.

### 2026-12-17, c781a634d: certificates renew through the running nginx

Every certificate on the servers now renews by certbot's webroot method through the nginx that is
already running. A deploy hook reloads nginx after each renewal. The provisioning script still gets
the first certificate with nginx stopped, because nginx cannot start without one, and then switches
to webroot. Before this, renewal stopped nginx twice a day and the git mirror's certificate
failed to renew. Update every admin guide that describes getting or renewing a certificate:
`docs/admin/SELF-HOSTING.md`, `docs/admin/site-resilience.md`,
`docs/admin/forgejo-setup.md`, `docs/admin/call-forwarder.md`,
`docs/admin/torrent-infrastructure.md` and `docs/INCIDENT-PLAYBOOK.md`. Check them against
`scripts/provision-vps.sh` and `scripts/nginx/humanity.conf`.

### 2026-12-17, bedbf3268 (v0.1591.0): the Donate page's questions, the HOS coin

The Donate page's questions now open in the desktop app (BUG-529), and a new question there
describes the HOS meme coin, on both websites and in the app. Two updates:
- the v0.1591.0 entry in `docs/outreach/since-last-update.md`;
- the Donate page's help in `data/help/topics.json`, if it lists the ways to give.

Keep the coin's wording exactly as the page has it (`data/i18n/en.json`, the Donate FAQ keys).
It was written from a dated finding.

### 2026-12-15 and 16: the base service (rung 1, pieces 1a to 1f)

One launch now starts two programs: the base service (`HumanityOS --background`, in the system
tray, with no world and no GPU), and the game as a second program. The tray menu carries Play
Project Universe, Open Chat, Unlock or Lock, Mute everything and Quit HumanityOS. The servers
stay connected while the game is closed. The commits kept the agent docs, `docs/FEATURES.md` and
`docs/STATUS.md` up to date, but no guide for people describes any of it. Three updates:
- a short guide in `docs/user/` that assumes no experience: what the tray icon is, what each menu
  item does, and how to quit fully;
- the overview, `docs/OVERVIEW.md`;
- the help of any page that gained a control for it.

The design is `docs/design/base-service.md`; check what is built against the code it names.

## Coming (still on a branch: leave these docs alone)

- **Bug fixes**: each fix adds its own entry when it lands.
- **Colony ships, the home step**: the generator, the zone view and the materials look landed
  (the entries above). Still on the branch: the generated colony ring replaces the hand-built seed
  ship (mothership-1), its First Street, the 55 x 89 m homestead, and the homestead, cabin and
  apartment starts. The operator approved deleting them on 2026-12-18. Don't polish docs about
  the seed ship or that homestead. They get rewritten when this lands.
- **Four corners, the rest**: the chat box folded into Society's corner and fewer buttons in the
  top-left corner (Menu and the path). Both are mocked and waiting for the operator's answer. The
  corners themselves, the hover, the clock's UTC and the bell's dot landed on 2026-12-18 (To
  update, above); guides that describe the chat box or the top-left buttons wait for this.
