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
- **Colony ships**: the generated colony ring replaces the hand-built seed ship (mothership-1),
  its First Street, the 55 x 89 m homestead, and the homestead, cabin and apartment starts. The
  operator approved deleting them on 2026-12-18. Don't polish docs about the seed ship or that
  homestead. They get rewritten when this lands.
- **Four corners**: the desktop's corner menus (the chat box, a stronger hover highlight, the
  top-left corner's buttons). Guides that describe the menus wait for it.
