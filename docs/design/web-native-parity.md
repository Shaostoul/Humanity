# Web ⇄ Native Parity: rebuild plan

> **Status:** steps 1 to 6 done (2026-05-20 to 2026-10-22); what still differs is listed under "What still differs". A second sweep, the look of every page, was planned on 2026-12-19 from the operator's "The app is how the web should look": "The website looks like the app", near the end; its rung 1 (the shell) and rung 2 (the chat page) are built. Operator directive: the native app is the canonical/parent design; the web chat is the old/broken UI and must be rebuilt to mirror it. This is the systematic divergence map + migration order the rebuild executes against. **Incremental, component-by-component, the web chat stays usable throughout** (no big-bang rewrite).

## Approach

- **Native (egui) leads; web (HTML/CSS) mirrors.** Match native's structure + UX + layout. Web MAY render richer visuals where egui can't (emoji, gradients, video) but must NOT *diverge* in structure or behavior. egui's constraints define the shape; web fills it in faithfully.
- **Theme is already shared**, `web/shared/theme.css` is generated from `data/gui/theme.ron` (same tokens native reads). So colors/spacing/radii/fonts are already aligned; the divergence is **layout + component structure + which elements exist**, not palette.
- **Keep it working.** Migrate one component at a time behind the existing markup; never leave the web chat broken between increments.

## Divergence map (web current → native target)

| Area | Native (target) | Web (current) | Action |
|---|---|---|---|
| **Left rail nav** | Stacked **collapsible sections** all visible at once: scratchpad row → DMs → Groups → Servers→channels (`draw_left_panel`, each section has a collapse caret) | **Tabbed**, Servers / Groups / DMs tabs, only one visible at a time (`#sidebar-tabs`) | **#1 priority.** Replace tabs with stacked collapsible sections matching native's order + collapse behavior. Biggest feel change. |
| **Studio placement** | (none in chat yet, to be added per studio-streaming.md) | Embedded in the LEFT sidebar (metrics bar + pills + voice channels) | Remove from left; relocate to the RIGHT rail top per studio-streaming.md (that's Track S, but the *removal* from left happens here). |
| **Right rail** | Friends (collapsible) + Members (collapsible) (`draw_right_panel`) | "People & Streams": Friends / Groups / United-Humanity | Align section set + naming + collapse behavior to native. Streaming viewer widgets are Track S. |
| **Channel header** | `# general | General discussion` with the lock/cog affordances native uses | Similar but older styling | Match native's header layout + affordances. **Done 2026-10-22 (step 4).** |
| **Message rows** | Native bubble/row style, timestamp pill (Þ), reactions inline in the pill, reply/quote, context menu | Older message styling (`messages.css` 16K) | Match row layout, timestamp-pill, inline reactions. Largest CSS surface. **Done 2026-10-22 (step 3).** |
| **Composer** | Input at bottom, search/pin/help/Send affordances | Similar | Align affordance set + styling. **Done 2026-10-22 (step 4).** |
| **Top nav** | Labeled page buttons with icons, one wrapping row of category-coloured groups with a dot between groups (`escape_menu.rs`; native dropped its two-tier layout in v0.196) | Labeled, wrapping, the same groups | **Done 2026-10-22 (step 5):** the dots and Chat's own group. |

## Migration order

1. **Left rail: tabs → stacked collapsible sections. ✅ ALREADY DONE (verified 2026-05-20).** The static `index.html` still has the tab markup, but `chat-ui.js::initUnifiedLeftSidebar` (called at runtime via `setTimeout(..., 0)`) rewrites it into stacked collapsible `.unified-section`s in native's order (DMs/Groups/Servers) with header counts + carets, and the CSS forces all panes visible in unified mode (`.sidebar-unified-left .sidebar-tab-content { display:block !important }`). The web left rail already matches native's structure. **Lesson: the static HTML misled the audit; the runtime DOM is the truth, always verify the rendered state, don't rebuild from the markup.**
   - **Studio relocation (1b), DONE v0.287.4.** The studio panel (`#stream-studio-panel`) was still in the left rail; native puts streaming on the right. `relocateStudioToRightRail()` (chat-ui.js) now moves it to the TOP of `#right-sidebar` at runtime (above the people list), preserving every control's id/handler. The full right-rail studio *widget redesign* (compact widget + modal + viewers) is Track S; this step just gets it onto the correct side.
   - **Scratchpad top row (1c), DONE v0.287.8.** Native's `draw_left_panel` renders a `# scratchpad` row at the very TOP of the left rail (above DMs/Groups/Servers) for a local-only workspace. Web already had the `__scratch__` channel (localStorage `hos_scratch_msgs`, `isScratchPad()`) but nested it INSIDE the Humanity server's channel list (vanished when collapsed). `initUnifiedLeftSidebar` now injects `#unified-scratch-row` as the first child of `#sidebar-unified-left` (click → `switchChannel('__scratch__')`, a one-time `switchChannel` wrapper keeps `.active` synced); the in-server copy was removed. `.unified-scratch-row` CSS (sidebar.css) styles it as a section-header peer with native's purple active accent.
   - **Identity header relocation (1d), DONE v0.287.9.** Native's left rail has NO persistent identity header (clean start, identity lives off the channel list). Web's `#my-identity` block (Profile link, public-key display, Share/Add contact card, Sync peers, Protect key, System info, My devices, sign-status) sat at the top of the left `#sidebar`. `relocateIdentityToMenu()` (chat-ui.js) now moves it at runtime into a header `#identity-menu` popover toggled by a 👤 `#account-toggle` button, same runtime-move approach as the studio (every control's id/handler preserved, idempotent, graceful). The web left rail now starts clean like native.
2. **Right rail align to native. ✅ DONE (v0.287.5 + v0.287.6).** Dropped the "People & Streams" overarching title (native has none). `renderUnifiedRightSidebar` now builds Friends + a full server-member list (count matches native; was de-duping → "(1)" vs native "(3)"); removed the right-rail Groups section (native keeps Groups left-rail only).
3. **Message rows + timestamp pill + inline reactions. ✅ DONE 2026-10-22** (the grouped rows and the bare pill came first, 3a and 3 of 2026-05-26). Native is `src/gui/widgets/row.rs` `message_row` and `src/gui/pages/chat.rs` `paint_timestamp_pill`, the `pill_expand` and `pill_ts_expand` Areas and the row's `context_menu`. On the web:
   - **The pill** (`web/chat/view/timestampPill.js`) holds the time (a `<time>` element), the Þ and the reactions INSIDE it, each its emoji and count, sorted, yours in the accent on a tinted ground (`reactionBadgesHTML`, which `chat-messages.js renderReactions` draws). The reactions were separate bordered pills beside it. The Þ is a real button.
   - **The expanded pill** (`web/chat/view/pillPopup.js`): hovering the Þ opens a bar at the pill's right edge, ↩ Reply, Pin, Edit, a Þ, the quick reactions and ∞ for all of them (`data/reactions.json` `top` and `all`), and the full time "YYYY-MM-DD HH:MM:SS UTC" left of the Þ. It stays while the pointer is on the pill or the bar. What the web adds: a click or tap opens it too; Enter or Space opens it with the focus on Reply, the arrow keys, Home and End move, Escape closes it and gives the focus back; it hangs off `<body>` so the list's edge never cuts it; where there is no room right of the pill (a phone) it opens under it, and the full time goes above the Þ instead of covering it. A private row (a P2P group, the scratch pad) offers Reply alone (BUG-178). Pin is offered to admins and moderators only, the people the relay lets pin; native offers it to everyone and the relay refuses the rest ("Only admins and mods can pin messages."), a native gap noted below. The old emoji strip (`showReactionPicker`, two copies) was removed.
   - **The message menu** (`web/chat/view/messageMenu.js`): a right-click, or the Menu key or Shift+F10 on the focused Þ, opens native's menu: Copy text, ↩ Quote / reply, Pin message, Pin for me (web only), Edit, Delete, then Report and Block on someone else's message. Each entry presses the row's own `.msg-actions` button, so it offers exactly what the row's rules allow. A right-click on a link, a picture, a player or a selection is left to the browser. With a mouse there is no hover action bar any more (native has none); a tap on a touch screen still shows it.
   - **The look:** sender groups alternate their ground, native's `bg_primary` then `row_stripe` (a new `--row-stripe` token, with a light value); names in the brightest ink at the body's size; rows flush, no hover ground; a solid ground under the list (the site's galaxy showed through the words); a reply's "↩ Name: words" line across the top of the row, muted; DM rows striped like a channel's (they had an accent bar and an orange wash).
   - **Fixed on the way:** a quote or list left an empty line under it (formatBody); a quote's bar, a list or a code block ran under the floated name and pill; code blocks are native's panel (card ground, as wide as the code, language and Copy always shown), and in the light theme their lines sat on pale boxes; a reaction showed for a moment and vanished (applied at once AND toggled back by the relay's copy, which goes to the sender too; now it waits for that copy, as native does); the site's hover hint covered the bar (`data-no-tip` in `shell.js`).
4. **Channel header + composer affordances. ✅ DONE 2026-10-22.** Header (native `draw_center_panel`): the darkest sidebar ground, "# global" at the heading size (`--text-xl`), then "|  description" small and muted (was "- description"); a DM's header is Back, "DM: Ada" in the DM ink, Report and Block; a group's is Back, its name in the group ink, "end-to-end encrypted" and Copy invite ticket (`--dm-accent`, `--group-accent`, new tokens from `theme.ron`). Composer (native input bar): one rounded box with the web's + first, then the text, Search, Pins with the count, ?, Attach (the word) and Send, the hint naming where the message goes ("Message #general", "Message Ada", "Message <group> (encrypted)"), the reply banner "↩ Replying to Ada: words". Wider than a phone, the pin bar over the messages and the header's search give way to the composer's buttons; on a phone they stay, so the text box keeps the room the phone check of 2026-10-12 gave it (191 px at 375 px wide, the hint on one line). A DM or a group clears the pin count.
5. **Top nav alignment. ✅ DONE 2026-10-22** (labels added v0.287.7). The "tiered nav" this step waited for no longer exists: native went back to one wrapping row in v0.196 ("The single row main menu is cleaner"), which is what the web's `shell.js` nav already is, with the same groups in the same order and the same category colours. Aligned: between groups a small dot, native's `separator_dot` (it was a 1 px line with no room around it), and Chat a group of its own before Watch and Files, as native groups it. Kept on purpose: the web's front-door icon first, Onboarding where native has Quests (Quests is in-game, native only), no Characters or Studio (native-only features).
6. **Sweep. ✅ DONE 2026-10-22.** `style.css` and `chat-voice.js` were already gone. Removed rules nothing draws: the old standalone voice rooms list (`.voice-room-item`, `.vr-name` and the rest), the category headers, `.dm-section`, `.dm-preview`, `.unified-stream-preview`, `.status-offline`, `.status-text-display`, the federation status dots, the delete-confirm and deleted-placeholder blocks, the profile `.bio-counter`, `.profile-field-row` and `.privacy-toggle`, `.message .time`, and the `--chat-speaking-ink` variable they used; and the dead `addMessageToChat` in `chat-social.js`. Spacing: the message list now runs nearly edge to edge as native's does (it had 18 px at the sides plus the rows' 10 px).

Each step is its own increment + its own version bump; the web chat is usable after every step.

## What still differs (checked 2026-10-22)

Compared at 1280 x 900 against the native snapshot `tests/snapshots/chat.png` (rendered 2026-09-27; `src/gui/widgets/row.rs` has not changed since; a fresh `just snapshot chat` was tried twice that day and the compiler ran out of memory both times, the machine at 1.5 GB free under other sessions' builds) and `tests/snapshots/nav_bar_wrapped.png`, and in a browser against a local relay, dark and light, at 1280 and 375 px wide. Screenshots of each step were kept with the work's report.

On purpose (the web is richer where the DOM allows, or the feature is web only):
- The avatar is the sender's identicon; native draws a coloured circle with their initial. Both are in the person's own colour since 2026-12-25 (`docs/design/chat-layout.md`, "Each person's own color").
- A row shows the signature check (✓) after the name; native does not. (The sender's role badge is in both since 2026-12-25.)
- A date line between days and "N earlier messages"; native has neither (its pill's full time carries the date).
- Threads (a reply count under a message and the thread panel) are web only.
- The composer's + (command palette) is web only, and its bottom keeps room for the site footer's tab (on a phone only where the tab reaches up over the page, with the warning strip muted: `--hos-tab-over`, `web/shared/shell.js`).
- Pin for me (a personal pin kept in this browser) is web only.
- On a touch screen a tap shows the row's action bar; native has no touch.

Still to do:
- A DM's rows have no Þ: native's DM rows open the expanded pill with Reply alone, and its menu offers Copy, Quote / reply, Report and Block. The web needs a reply that works in a DM before the Þ goes there.
- Native offers Pin to everyone in the expanded pill and the menu, and the relay refuses anyone but admins and moderators; native should offer it only where it works, as the web does.
- The full time beside the Þ is anchored left of it on both, so on a short name it covers the name and avatar; native lets it run into the left rail, the web keeps it inside the window.
- `docs/design/chat-layout.md` plans a single `view/chat-view.css` and engine/view split; the rows, pill, popup and menu are view modules now, the rails and modals are not.

### A page where the website is ahead (2026-12-21)

- **Profile's Skills tab, the real-life twin.** The website's Profile has a Skills tab
  (`web/pages/profile-app.js`, the skills base set): every skill by family with its named stages,
  and a "Practised" button that adds practice points weighed by `data/skills/practice_quality.json`,
  kept in that browser. The app's Profile has no such tab: since 2026-12-20 the game's own skill
  sheet is a section of Avatar (`src/gui/pages/avatar/skills.rs`), and the app has no real-life
  record of skills. **Why it is not ported:** the tab is the "points for a real task" that
  `docs/design/skills.md` section 5 proposes replacing with a learning log, evidence, signed
  attestations and real certificates, because a points counter cannot measure a real skill and
  invites gaming it; that choice is the operator's (skills.md section 9, question 8). Building the
  tab in egui now would build what that rung removes. **When it closes:** skills.md rung 7, the
  real-life twin, built in the app first and mirrored on the website, once question 8 is answered;
  the website's tab is replaced by it then, not kept beside it.

## How to check

`node --test scripts/tests/chat-rows-web.test.js` (in `just rig-tests`) covers the pill, the reactions, the expanded pill (hover, click, keys, private rows, placement), the message menu, the rows the chat draws, formatBody's quotes, the header, the composer and the nav's dots. To look at the real thing, run a throwaway loopback relay (`scripts/lib/throwaway-relay.js` `startRelay`) and `node scripts/preview-server.js <port> --api http://127.0.0.1:<relay port>`, then open `/chat#joined` in two browser origins (127.0.0.1 and localhost) for two people.

## Guardrails

- **Don't regress working features.** The web chat has real, mature functionality (DMs, groups, voice/WebRTC, search, pins, reactions, profiles). Parity is about matching native's LOOK + STRUCTURE, not deleting capability. Anything web has that native lacks (voice, streaming) stays, native catches up separately.
- **Theme tokens only.** No hardcoded colors in the rebuilt CSS, use the `theme.css` vars (the web equivalent of native's theme-token rule).
- **Verify visually.** UI parity is judged by the operator on a real build (screenshots), like the prior server-settings styling work, ship incrementally so each step can be eyeballed.

## Relationship to Track S (studio/streaming)

The left-rail studio REMOVAL happens here (parity); the right-rail studio widget + viewers + persistent stream + privacy guard are Track S (`studio-streaming.md`). They interlock at the rails, so do parity step 1 (left rail) + step 2 (right rail) before Track S's S1 (right-rail studio widget) lands in the cleaned-up frame.

## The Humanity row's pages (2026-12-17)

Four website pages had no desktop page: `/mission`, `/rules`, `/roadmap` and `/devlog`
([navigation.md](navigation.md), section 9, "Build on the desktop"). They were built on the desktop
one at a time, each reading what its website twin reads, every word by key from `data/i18n/en.json`.
Where a twin cannot match exactly, it says so here.

**Devlog** (`src/gui/pages/devlog.rs`, `web/pages/devlog.html`). The same cards from the same
server answer (`GET /api/releases`, 25 at a time, Load older releases), the same signed dressing,
the same Follow line (`data/devlog/follow.json`, read by both; `tests/page_parity_lint.rs`). What
differs, and why:
- A card's date names the month in full ("December 15", `calendar.date_short`); the website asks
  the browser for its own short local form ("Dec 15"), which no key can give.
- The website lists the release feed in its `<head>` for feed readers, which a desktop page has no
  place for; the Follow line's RSS link is on both.
- The desktop asks for the list again when the page is opened anew or the server changes (a
  website page is loaded again each visit).

**Roadmap** (`src/gui/pages/roadmap.rs`, `web/pages/roadmap.html` with `roadmap-app.js`). The same
file (`data/roadmap.json`, a `tests/page_parity_lint.rs` pair), the same words by key (`roadmap.*`; the
website wrote every word in English in its script until this day), the same order: the newest three
update cards with Every update, how much is done, the filter with a hint on each status, Right now
(shown whatever the filter, on both), the themes with their progress and folds, and Recently shipped
(under All and Done). The website gained the three cards. What differs, and why:
- The website's page carried a hand-written "Proposed Minigames" section from March 2026 (v0.37),
  listed nowhere else in the repo, so it was removed rather than copied to the desktop. Its three
  ideas, kept here so they are not lost: Trash Collector (pick up litter on a map, tied to
  Sponsor-a-Can; teaches recycling and community cleanup), Resource Rush (a falling-block puzzle that
  sorts wood, metal and food into the right community bins; teaches resource allocation) and Signal
  Tower (place relay servers to keep communities connected against waves of disconnection; teaches
  federation and network resilience). An idea like these belongs in docs/ROADMAP.md, which feeds the
  file both pages read, or in the activities catalog (docs/design/activities.md).
- The desktop reads the file again when it changes on disk (its modified time); the website reads it
  on each visit.

**Rules** (`src/gui/pages/rules.rs`, `web/pages/rules.html`). One file for both, `data/rules/page.json`
(blocks of keys and links, a `tests/page_parity_lint.rs` pair), its words `rules.*` in en.json. The
desktop draws it; the website's page is the same file written as plain HTML between two markers by
`scripts/gen-rules-html.js` (`scripts/tests/rules-web.test.js` fails while the two differ). What
differs, and why:
- The website's words are in the HTML itself, not drawn by a script: a rules page must read with
  JavaScript off and for someone who is banned, so its words cannot wait on a script. Every element
  still carries its key, so a language other than English replaces them as on any page.
- The takedown log and the copyright form are a part of the website's /rules (`files-takedown.js`);
  on the desktop the two buttons open them on the Files page, where they already are, rather than a
  second copy of the same form. The log's button says "Open the log" (`rules.log_open`), because
  the heading over it already names the log.
- Rule 7 is the hosting paragraph both apps show beside Add to Files (`data/files/licences.json`), the
  same words by key (`rules.rule_7`); a test holds the two equal.
- Three sentences that ran on into a link ("is in", "Open an issue at", "tracked in the open, in")
  now end with a colon before it (`rules.hard_more`, `rules.appeal_banned`, `rules.gap_progress`), so a
  sentence is one key and its link another on both apps; and the takedown log's note says "each time
  it is opened" (`rules.log_about`), true of both apps.

**Mission** (`src/gui/pages/mission.rs`, `web/pages/mission.html` with `mission-app.js`). The same
words by key (`mission.*`, moved from `humanity.*` when the Mission Dashboard left the Humanity
page) in the same order (`scripts/tests/mission-web.test.js` compares the two pages' keys one by
one), and the same eight tiles and activity lines from the same server answer (`GET /api/civilization`).
The website's `/civilization` page, which showed those numbers its own way (six cards of its own,
coloured by hand), was folded in and deleted. What differs, and why:
- Get oriented opens the game's Quests on the desktop and Tasks on the website, whose first cards are the
  learn-by-doing chains: a browser has no game. Each button has the hint for its own page.
- The Humanity Accord opens in the Library on both. `/accord` is an address to share that opens it
  there (2026-12-22; it was a page of its own until then).
- Until 2026-12-17 the desktop's Read the Humanity Accord opened its own copy in a popup (built into
  the exe); it opens the Library's now, one copy of the document.
- Follows left the numbers on both: the server keeps no follow graph, so the tile was always 0.
  Since 2026-12-18 the server's answer carries no follow count either
  (`src/relay/storage/civilization.rs`).

**Humanity** (`src/gui/pages/humanity.rs`, `web/pages/humanity.html` with `humanity-app.js`). The row's
hub on both apps: one card per page of the Humanity row from `data/humanity/cards.json` (a
`tests/page_parity_lint.rs` pair), each card's words and hint by key. A card names the page it opens on
each app (`page` or `library` for the desktop, `web` for the website), since the Accord is a Library
page there.

**People** (`src/gui/pages/people.rs` with `people/look_up.rs` and `people/credits.rs`,
`web/pages/people.html` with `people-app.js`; built 2026-12-19, navigation.md section 8). The same five
parts, words by key in the same order (`scripts/tests/people-web.test.js` compares them): this server's
counts (`GET /api/server-info`), who runs it (`GET /api/server-operator`) and its listed admins and
moderators (`GET /api/members?staff=true`), the member directory (`GET /api/members`, only those who
chose to be listed), Look someone up (the four `/api/v2` questions about a DID, read the same way),
and the contributions log (`data/contributions.json`, which the website serves at
`/data/contributions.json`). It took in the desktop's Identity page and the website's `/identity`
(deleted, no redirect) and Settings > Credits' contributions log. What differs, and why:
- A name opens the person card (Add, Follow, Message) on the desktop and is words on the website: the
  card is the chat's and needs the chat's connection, which the website's page does not open. A row's
  Look up works on both.
- The desktop has Licences and attributions (to Settings > Credits); the website does not: those are
  the notices of what is compiled into the desktop app.

## The website looks like the app (operator, 2026-12-19)

The operator, with the desktop's chat page and the website's side by side at 2560 x 1440: "Can we
bring the website more in line with the desktop's appearance? Let's commit to the coloring on pages,
even when using the mobile menu so the four corners is at least partly on the web. The appearance
between web and the app is getting to be too much. The app is how the web should look with its
widgets, styling, elements, etc."

The app is the reference: where the two differ in look, the website changes. The steps of 2026-10-22
above matched the chat's structure; this sweep matches the look of every page. It is planned whole
here and built in rungs, each checked side by side before the next: the app's snapshot
(`tests/snapshots/`) beside the website at 2560 x 1440 and on a phone 412 wide.

**What differs, seen 2026-12-19** (the live website with the corners chosen, against the snapshots):

| Where | The app | The website |
|---|---|---|
| Top bar | The four corners, his choice | The two rows: the corners were a choice nobody had made in that browser |
| A phone | The one-row bar and the Menu page | The same, with no realm colours |
| The ground | Black (`bg_primary`), the realm's tint at the edges | The galaxy picture at 34% behind every page, the tint over it |
| A page's frame | The whole width, about 6 px from the edges, the heading at the left | A column in the middle, about 1050 px wide |
| Headings | `font_size_heading` (24.3 px), egui's regular weight | Larger, bold |
| Words | Noto Sans; the body 16.5 px, small 11.9 px, regular weight but where a widget asks for strong | Noto Sans; many sizes of each page's own, bold labels and buttons |
| Buttons | The body's size, regular weight, a dark fill, a 1 px edge, 4 px corners; the accent ones orange with dark words | Small bold words, each page's own shapes |
| The chat page | The scratch pad, Notices, DMs (red), Groups (green), Commons (blue), Servers; the member list; a thin header and composer | Notices, DMs, Groups with Create Group and Join Group buttons, Servers holding the rooms, Federation; no Commons; other sizes and edges |

**The rungs:**

1. **The shell, shared by every page (built 2026-12-19).** The website's own is the four corners; a
   phone shows them partly (the realms on the Menu page, the page's realm colour at the edges and
   under the bar); the choice in Settings too. In full: [navigation-redesign.md](navigation-redesign.md) 13.21.
2. **The chat page, the worked example (built 2026-12-19).** The side panel's sections in the app's
   order and colours, each section header, row and count as the app draws them; the member list; the
   header; the composer. What the website has that the app lacks (voice, threads) stays. In full:

   - **The rails** (`web/chat/sidebar.css`): both the dark sidebar colour (`bg_sidebar_dark`), nothing
     inside the edge, 220 px wide at first and 150 to 400 when dragged, as `chat.rs` desktop_columns.
   - **The left rail's headings** as `tinted_section_header_with_buttons`: 28 px, the section's colour
     15 brighter, a 12 px triangle 8 px in (drawn by the stylesheet, down open and right folded, the
     heading's `aria-expanded` saying which), the words in the small size and regular weight, the
     buttons' 14 px icons at the right with the app's names and hints by key. The words and counts are
     the app's keys (`chat.left_panel.dms_section` and the rest): Servers counts the servers (this one
     and each linked one), Groups the groups. Between the scratch pad's row and each section, the app's
     6 px of the rail's ground.
   - **The rows** as `channel_row.rs` and `left_panel.rs`: a line of the body text tall, the body size
     and weight, `item_padding` + 2 px in, square; each section's own colours (a room open: a fifth of
     the accent plus 15, with its bar; a DM: its hover colour and the DM accent's bar; a group: 28 and 40
     brighter). The scratch pad's row is the app's: `# scratchpad` by key, the card colour, its own
     colour washed over it while open (the sRGB form of the app's alpha 70, as `gen-theme-css.js`
     overlay), its hint the website's own, since here a file in the pad is kept sealed on the server.
     An empty Groups says only "No groups yet": new and join are the heading's + and arrow, as in the
     app, so the list's own Create and Join buttons went. An empty DMs says "No conversations yet" the
     same way (`.section-empty`, both).
   - **The DMs cog** opens the app's menu (`left_panel.rs`, the DM settings popup): its title, a line,
     Clear all DMs and Delete my server mailbox, each a press-and-hold row (`.hos-hold`, 5 s), and the
     DM notification switch, greyed with the app's words until the server has answered, then saying
     how it stands. Until then the website's cog flipped the switch at once, and Delete my server
     mailbox was a big red row at the foot of the conversation list. Clear all DMs erases this
     browser's copy of every conversation, as its words say. The app's "How much of each message"
     choice is left out: the website's list shows names only (below).
   - **The servers** as `draw_server_row`: 24 px, the server colour 20 brighter, the triangle, the link
     dot, the name in the body size. The linked servers are server rows under this one (their
     triangle's place blank, their rooms being on their own website), not a web-only "Federation"
     subheading with coloured emoji; the list's second, admin-only Add Server went (the heading's +).
   - **No Commons on the website, and why.** The app shows a Commons section only for a room that two
     or more of *your* servers carry (`commons.rs` `commons_rooms`, [federation-ux.md](federation-ux.md)):
     the website is one server's page, so a federated room stays under that server with its bridge
     badge, exactly as the app shows it to someone on one server.
   - **The member list** as `right_panel.rs`: My code and Scan at the top (the universal button's
     primary look; they left the account menu, which had them a second time), then "Friends (n)" and
     this server's members under its address with the count, each heading as `section_header` (32 px,
     the tertiary colour, a 12 px triangle 10 px in, small and regular). A person's row: the presence
     dot (`status_dot_size`, green, amber away, red busy, muted offline), the name (muted offline or
     blocked, where the website struck it through with a mark), the role's letter in a 14 px square
     (not among Friends: a role is one server's), LIVE, and the follow arrow (both ways, you follow
     them, they follow you, with the app's hover words). Online people first, then by name. With
     nobody, the app's words (`chat.right_panel.no_friends`, `no_users`). The website's own buttons
     at a row's end (Message a friend, Join their voice room, Watch their stream) stay.
   - **The header** as `draw_channel_header`: the name at the heading size in the regular weight
     (egui's `strong()` gives way to the colour it is given); Back and Copy link the ghost button.
   - **The composer**: Send the primary button, Attach the secondary, Search, Pins, ? and the website's
     `+` the ghost, all the universal button below; the box was already the app's.
   - **The universal button on the website**: `.hos-button` in `web/shared/theme.css` with
     `primary`, `secondary` and `ghost`, the twin of `widgets/button.rs` (the body size, the button
     padding from `theme.ron`, the corner radius, the hover fill over its own, a finger's size on a
     touch screen). Rung 3 grows the rest of the family from it.

   **Still differing after rung 2, each for a reason:** the Studio panel at the top of the website's
   right rail (the app moved going live out of Chat on 2026-11-23; the website has no Studio page to
   move it to yet); the Voice button (the app paints its own, not a Button: rung 3); a DM row's
   second line, the last words, which the website cannot read when it draws the list (the note in
   `web/chat/chat-dms.js` renderDmList); a DM's name is the app's otherwise (regular, the primary
   colour while open or unread). The strip across the top of the website's chat (its name, the
   message count, Sound, People, Account and the connection), which the app does not draw once
   connected: it holds the website's account and sound menus, whose places in the app are other pages,
   so it moves with them in rung 4 (the chat page's own pass). The corners of every control (the
   website's Settings defaulted them to 8 px where `theme.ron` says 4): made the theme's in rung 3.
   Tests: `scripts/tests/chat-page-look-web.test.js`, eight, each seen red on main's website first.
3. **The widgets.** One shared CSS class (or JS component) per widget of `src/gui/widgets/`, reading
   theme tokens only: the button and the accent button, text boxes, check boxes, radio rows, toggles,
   sliders, section headers, list rows, badges, cards, tabs. Compared on the website's `/widgets`
   page against the app's. With them the page frame (the whole width, the app's margins, the heading
   at the left), the type (the app's sizes, regular weight) and the ground (black, as the app's).
   Whether the website keeps its galaxy is settled there, by what the app draws behind a page.

   **Rung 3, first part: the theme's own defaults (built 2026-12-19).**
   - **The corners** are `theme.ron`'s 4 px on every page. The website's Settings customizer had its
     own default of 8 (`web/shared/defaults.js`) and wrote it, its 1.6 line spacing and its own three
     state colours (#44aa99, #cc4444, #ccaa33, where the theme has #33bf4d, #e64033 and #f2bf1a) over
     the theme whenever any of its sliders moved, and saved them. Now every one of those starts as the
     theme's (`settings-app.js` themeValue reads theme.css itself), Reset goes back to the theme's, and
     a person's choice is kept only while it differs. The stored names changed with that meaning
     (since 2026-12-23 the app's own names, `size_border_radius`, `color_dark_success` and the rest, and `text_lines`:
     theme-page.md), so what the old page saved by itself is not read.
   - **The headings**: a page's title at the title size (32.5 px), a section's at the heading size
     (24.3 px), both in the regular weight, as the app draws them (egui has no bold face). A page's own
     heading rules still win until its rung 4 pass.
   - **Where the website stays apart, and why.** The line spacing stays 1.6, now theme.css's one value:
     the typeface research (typography.md) found 1.5 the readable minimum (the British Dyslexia
     Association; WCAG 1.4.8, 1.4.12), and the app's egui lays Noto Sans at the font's own 1.362, so
     there the app is the one to change. Bold in running text (`<strong>`) stays: the app drops a
     Library document's bold outright (`widgets/markdown.rs`), which loses emphasis rather than
     showing it. The galaxy behind the website's pages stays on: the app draws plain black, but the
     galaxy is the operator's own choice (2026-07-16, its size ladder 2026-12-08), so turning it off
     by default is his to say.
   Tests: `scripts/tests/web-theme-light.test.js`, section 7 (three tests, each seen red on main).

   **Rung 3, second part: the shared widgets (built 2026-12-19).** In `web/shared/theme.css`, each
   rule naming the desktop widget it copies, every size and colour a theme variable (new from
   `theme.ron` through `gen-theme-css.js`: the card padding, the badge padding, the check box size,
   the slider's track height, knob and track colour, the settings label width, the section and row
   gaps, and egui's own 6 px control corner as `--widget-radius`):
   - `.hos-card` (`.clickable`, `.hos-card-title`): widgets::card, card_clickable, card_with_header.
     `.card-suggested` takes the card padding too.
   - `.hos-badge` (`.success`, `.danger`, `.warning`, `.info`, `.sm`): badge and badge_sm, the ink
     on each colour the accent's (Theme::ink_on gives the same in both themes).
   - `.hos-tabs`: tab_bar, ghost buttons with the current one primary; `.hos-button` gains
     `.danger`, `.success` and `.active` (Button::active).
   - `.hos-check`, `.hos-toggle`: custom_checkbox and toggle, the words in the label column flipping
     the box. `.hos-radio`, `.hos-radio-row`: egui's radio as the theme colours it.
   - `.hos-slider`: styled_slider, the accent before the knob (`web/shared/widgets.js` keeps it where
     Firefox does not draw it itself).
   - `.hos-text`: the app's text box (`text_box_style.rs`). The website keeps its focus ring: the app
     outlines a focused box in the ink colour, which does not show on its black.
   - `.hos-rows > .hos-row`: shelf.rs list_row, striped, the chosen row the accent at 16 percent.
   - `.hos-section-header`: section_header.
   All are on the website's Widget Playground (`/widgets`), whose buttons and toggle are now the shared
   ones (its own slide switch, which the app never had, is gone), beside the app's Theme page (Buttons and sizes).
   The pages move onto them in rung 4.

   **Rung 3, third part: the page frame (built 2026-12-20).** `.hos-page`: the whole width with the
   16-point margin the app's pages draw round their content (Notes, Tasks, Calendar), the title (the
   page's `h1`) at its top left; `.dense` is `widgets::page_frame`'s card padding. Many website
   pages are a narrow column in the middle of the screen (the playground was 720 px wide); the app's
   pages use the whole window, so a page moved onto `.hos-page` in rung 4 does too. It paints no
   ground of its own: the app paints its panel colour (black), and painting that here would hide the
   galaxy, which is the operator's to turn off. The Widget Playground is the first: a page frame
   whose cards are the shared card (as Theme > Buttons and sizes draws its own), its inline hold the shared
   press-and-hold row.
   Tests: `scripts/tests/shared-widgets-web.test.js` (six).
4. **The pages, in order of use**, each moved onto the widgets of rung 3 and checked side by side: the
   Menu and Settings (the shell's own pages), Play and Your home, then Life's (Notes, Tasks, Calendar,
   Files, Profile, Maps, Library), Society's (People, Governance, Watch), System's, each realm's rest A
   to Z. Every page done is ticked here with its date.
   - **Menu, 2026-12-20.** Its rows are the app's (`mod.rs` big_row): no card round them, the icon the
     heading size across, the name at the heading size in the strong text colour (regular), the hint
     at the body size; the page you came from tinted with the accent and its 4 px bar. Each chapter's
     heading over a 3 px line in its colour: without the corners, the category's (`navigation.json`'s
     `nav_cat_*`, now theme.css's `--nav-cat-*` and carried in `NAV_TREE` by gen-navigation.js); the
     realm's with them; the accent for Help and How buttons show. Help's topics without cards, Report a
     problem the shared button. How buttons show is the app's big radio rows (theme.css `.hos-choice`,
     `.hos-option`), on Theme > Menu and corners too. Kept apart: under the pointer a row takes the hover
     fill and outline every website control has; the app's big_row draws the tertiary colour, which
     does not show on its black (the app is the one to change, per the operator's 2026-12-17 "more
     drastic" hover). Tests: `scripts/tests/menu-look-web.test.js`, three, each seen red on main.
   - **Settings, 2026-12-20.** As the app's (`settings.rs`): each section wears its colour
     (`section_accent`; the website's own sections take one of the same colours, neighbours differing;
     theme.css gained `--nav-tools` and `--nav-dev` for it): its name in the list in it (no icons; the
     open one tinted, white, inside the top menu's animated border), its band tinted and edged in it as
     the app mixes them (linear light, 12 and 110 of 255), its title at the title size in it, each
     group's title beside a 4 px tick over the group's card (`.hos-card`; `subsection_header` over
     `widgets::card`). A row is the app's `labelled_row`: the words in the settings label width at the
     regular weight in the secondary colour, the controls after them, the description under both;
     below 460 px the controls go under the words. Every switch is the shared checkbox with its words
     a label for it (the 27 pill switches are gone); the sliders (`.hos-slider`, filled by
     `widgets.js` after the page sets them, the sound levels' too), text boxes (`.hos-text`) and
     buttons (`.hos-button`) are the shared ones; lists and colours have egui's outline and corner.
     `settings-icons.js`, which only drew the list's icons, is gone. Not yet the app's: the website
     shows one section at a time where the app scrolls through all of them, its sections are its own
     (section 2.7 of settings-page.md), and the Theme Customizer's preview strip, the shortcut keys,
     the vault, Server Info and the backup notices keep colours of their own. Tests:
     `scripts/tests/settings-look-web.test.js`, five, each seen red on main.
   - **Notes, 2026-12-21.** As the app's (`notes.rs`): a side panel 220 points wide in the side panel
     colour with its 8 point margin and egui's line at its edge, then the editor in the panel colour
     with the page margin. In the side panel, the title at the title size, "+ New Note" the shared
     primary button, "Search:" before the shared text box, the notes as cards (none filled until
     open, then the card colour inside a 1 px accent line, egui's corner), each saying its title at
     the body size, when it changed in the app's words ("Just now", "5m ago") and its first line, small
     and muted, and the count right under them. In the editor, the title box at the heading size the
     app's 300 points wide, "Saved" or "Unsaved changes" at its right in the success or warning colour,
     B and I (each adds its mark at the end of the note, as the app's; the shared secondary button), a
     line, the counts, a line, "Modified:", the shared text box filling the panel, and "Delete Note",
     which asks "Delete this note?" with Yes, Delete and Cancel in a row of its own where the website
     asked in a press-and-hold pop-up. The website's own parts wear the same widgets: the Notes and Log
     tabs are the shared tab row, the order of the list a list box with egui's outline, Preview, Export
     and the lock the shared secondary buttons (on, the active one), the passphrase box a card. The Log
     tab, which the app has not, is drawn as Notes is, in the success colour where Notes has the
     accent; its tags take six theme colours where it had six of its own. No bold, no page colour, no
     style in the markup. Kept apart: the website's eli5 words, page hint and "Kept in this browser"
     line stay; its search box writes at the body size, as every shared text box does, where the
     app's search box falls back to egui's own smaller size (the app is the one to change); after a
     delete the website shows no note where the app opens the first. Tests:
     `scripts/tests/notes-look-web.test.js`, five, each seen red on main at 06091c22a.
   - **Tasks, 2026-12-21.** As the app's (`tasks.rs`): the board in the panel colour with the card
     padding, "Tasks" at the title size, "Hide suggestions" (the shared secondary button) and "+ New
     Task" (primary) at its right; the kinds as the shared tab row, who sees them small in the
     secondary colour; on My tasks "Project:" with the names in `data/tasks/default_projects.json`
     (each a label, as the app's; read by the website from the same file), then "Search:" before the
     shared text box and "Priority:" before its list (All, Low, Medium, High, Critical), which shows
     only the tasks of the one picked and hides the suggestions (they have neither). "+ New Task"
     shows the app's form as a card above the columns (where the website had a pop-up): the heading
     in the accent, Title, Description, Priority, Labels with Project, Create and Cancel; a new one of
     mine starts in Todo. Three columns on My tasks, each its name at the heading size, its count in
     the app's badge and egui's line under them; a task is the shared card hugging what it holds: its
     title with the priority as the app's small badge in the priority's colour (low muted, medium
     info, high warning, critical danger), the description's start small and muted, "Steps: 1 of 4",
     who does it, the labels as small badges in the info colour, then View (the shared secondary
     button; the card itself is no longer a button, and says no age), "No tasks" in an empty column.
     A suggested card is the shared one: the label and the count, the title in the strong colour, the
     purpose, the 4 px bar, each step the shared check box and its title, the open one its words with
     "Go there" and "Open the how-to" as small secondary buttons, then "Add to my tasks". View opens
     the details as the app's side panel beside the board (the website had a drawer over the page):
     280 to 360 points wide in the side panel colour with a 12 point margin, "Task Detail" at the
     heading size with X, the title at the title size in the accent, its badge, "Status:" and
     "Priority:" (and who does it), the description in a card, the steps, the labels, then Edit (and
     Delete on mine). Edit turns Status and Priority into lists with Save and Cancel, as the app's,
     where the website changed a task the moment a list moved. The board keeps its own parts in the
     same widgets: four columns with Testing, the scopes as the shared tab row (each number in its
     scope's colour, from `data/tasks/scopes.json`), its projects' picker with their colours and
     icons, the stats, a task's number, when it was made, the test votes (the shared buttons, the one
     cast active) and the comments with their box; its Edit also changes who does it, in one
     `task_update` to the relay. Kanban and Quests are the shared tab row, the quests the shared
     cards, check boxes, badges and buttons (their types' colours are theme colours; the website had
     its own). While My tasks cannot open (no identity in this browser), the title, the kinds, who sees
     them and the locked words are all that show, as the app's (added the same day, after the live check).
     On a phone the columns stand one under another in both, and in both a task's details take the
     board's place until X or Back, which returns to the board where it was scrolled to (BUG-601,
     2026-12-22: the app squeezed the columns beside them, the website put them under the board). No bold, no page colour, no style in the
     markup. Kept apart: the website's eli5 words and page hint stay; the Quests tab, which the app
     has not; on the board, the projects are the server's (the app's board offers the same names as
     My tasks), and Created and the test votes are the website's alone. Tests:
     `scripts/tests/tasks-look-web.test.js`, five, each seen red on main at 7e1b727d7.
   - **Profile, 2026-12-21** (before Calendar and Files: since that day Life's corner opens it). As the
     app's (`profile_page.rs`, `profile.rs`, `profile_links.rs`): a side panel 210 points wide in the
     side panel colour, "Profile" at the heading size, then the parts in their groups, PRIVATE in the
     app's red, PERSONAL in the accent, PUBLIC in green, each a dot and small words over its rows. The
     row open is white, filled and edged in its group's colour (30 and 100 of 255, linear light).
     That list is a new shared widget, `.hos-section-nav` in theme.css, the twin of
     `widgets::section_nav`, on the Widget Playground too. Then the part: its title at the title size,
     where its words go small and muted, its cards (`.hos-card`) of rows as `widgets::form_row`, the
     words 140 wide and the box 220. Body & Measurements sits in two columns from 760 wide. Network
     Profile is one card in the app's order, and pronouns, location and website each have the app's
     Friends only box where the website had a button saying Public or Friends with an emoji. Social
     links and Streaming draw a link as the app does, Streaming listing the links marked I stream here.
     Before, the website's was a column 1,400 wide in the middle, its list boxed buttons, its parts'
     titles in tinted bands, its labels uppercase over boxes edged red, green or blue, and its Height
     hint cut at a backslash. The website's own parts wear the same widgets: Personal details, the
     Skills tab (its families the shared side list, its skills shared cards; who has a skill is a
     dialog) and the stream keys. Kept apart: the page hint and eli5 words; Save All, though the page
     also saves as you type; the app's Identity part, which the website has not (its Network Profile
     holds the name); the character picker above the app's list; Market and Organisations in it, which
     the website reaches from their own corners' buttons. The stream platforms are still written into
     the page, not a data file (infinite-of-x). Tests: `scripts/tests/profile-look-web.test.js`, five,
     each seen red on main at b14c3e8c8.
     Its words come from the word file by key (the group `profile_form`) and every control on it has
     a plain-language hint, where 57 had none: the app's `profile.rs` can take the same keys.
   - **Files, 2026-12-21** (before Calendar, which waits for the operator's word on the Planner,
     [tasks.md](tasks.md)). As the app's (`files.rs`, `files/`): the page is the window's width; its
     name at the title size with Add to Files, Suggest a category, Refresh (new here), the view switch
     and How this page works beside it; then cards side by side. The places are the shared side list
     (`.hos-section-nav`) in red, green and blue, at the top of the left pane, and in a card beside the
     Gallery and the Admin section, where they were a row across the top. A row and a tile show a kind
     without a picture by the app's painted mark (a play triangle, a box, a picture's frame, a page);
     a tile is 220 wide, its picture whole in 150, then title, first line, by whom, its facts, and
     Featured, Kept by the server, Members only and the labels as coloured words where they were
     pills. An item's details go in the app's order: who and how much, the buttons with Edit first,
     what was said, the licence, the files. Every button, box, tick and card is a shared widget; the
     app's small button is new among them, `.hos-button.sm`. The tinted sections' headings and a file
     badge's words lost their bold everywhere they show, the chat included, as the app has none. The
     empty panes no longer hang down the page (its entry in docs/BUGS.md). Kept apart: Add to
     Files opens in the page above the panes, at the app window's width, so that more files can be
     dropped on the page while it is open; the line saying why this browser is not signed in, with Try
     again; Close over an item's details; the page's boxes
     at the body size where the app's drop-downs are egui's own small ones; the server's data folder,
     whose three columns keep the data browser's styles. Tests: `scripts/tests/files-look-web.test.js`,
     six, each seen red on main at b14c3e8c8.
   - **Maps, 2026-12-21.** As the app's (`maps/mod.rs`, `body_list.rs`, `panes.rs`): it opens on the
     solar system, the bodies in a list down the left, the page's name with Planet, Solar System and
     Galaxy over the map, the chosen body's details at the right, the three taking turns on a phone.
     The map is still one zoom from the galaxy to a street, the operator's choice of 2026-10-20 for
     both apps ([maps-zoom-to-anything.md](maps-zoom-to-anything.md), section 7): the views are the
     places on it a press goes to, and the lit one says where you are. The list, its order, the
     details and their number formats come from `data/star_systems/sol.json`, the app's own file
     (`web/pages/maps-panels.js`); a press on the map chooses a body, one in the list goes to it, an
     asteroid draws with its orbit while chosen, and Orbits, Names and Belts switch what is drawn.
     Gone: the address line, the slider, and the Sim and Real switch, which only jumped to the Earth
     ([two-realities.md](two-realities.md)). Kept apart: Your ship, the plan's button, where the app's
     level picker stands in the Solar System view; the three zoom buttons for a person without a
     wheel; the lead above the page, left out on a phone. Not here yet: Night Sky, Compare ships, the
     stations, the clock's controls, sky events, Lagrange points and Diagram; the Earth up close is
     still drawn by hand and the stars are 30 where the app has the real catalogue. Tests:
     `scripts/tests/maps-look-web.test.js`, five, each seen red on main at b14c3e8c8.
   - **Library, 2026-12-21.** As the app's (`library.rs`, `library/things_view.rs`,
     `things_entry.rs`, `widgets/markdown.rs`): the whole width, one lead, the tree's sections and
     shelves as egui's folds with the line down what they hold, a document's text small under its
     title and section sizes, the shared buttons and boxes, no bold and no capitals. A phone shows
     Shelves or Reading, as the app does (`widgets/one_pane.rs`), where the whole tree used to stand
     above the document. New here because the app has them: Define words over a document, the
     dictionary's subjects as chips with its count and Clear. Every word is by key, every control has
     a hint. Kept apart: one scrollbar, the page's, with the shelves travelling beside it (operator,
     2026-09-25) where the app scrolls each pane; the document's words at the body size on a phone,
     where a small size is hard to read; the galaxy behind; a search result's line of context; bold
     in a document shown as the brighter colour (the app leaves the marks out and shows nothing).
     Tests: `scripts/tests/library-look-web.test.js`, five: two seen red on main at b14c3e8c8,
     three with the page's rule for each taken out.
   - **People, 2026-12-21.** As the app's (`people.rs`, `people/look_up.rs`, `people/credits.rs`): the
     five cards in the app's column of 860 (in the middle of the page since 2026-12-23), each with its heading at the heading size,
     the counts as cards 194 wide, a name in the accent with its role and day beside it in the small
     size, the four answers of a look-up one under the other, no bold. A server that does not answer
     says so in the app's notice (`widgets::alert`), where the website used the same grey words as for
     an empty list; that notice is a shared widget now, `.hos-alert`, shown on /widgets. Kept apart: a
     name is words here (the app opens the chat's person card, which needs the chat's connection);
     no Licences and attributions button (the website has no such list); the boxes are at the body
     size on a phone. Tests: `scripts/tests/people-look-web.test.js`, four: one seen red on main at
     b14c3e8c8, three with the page's rule for each taken out.
   - **Governance, 2026-12-21.** As the app's (`governance.rs`): the two tab rows with New proposal and
     Refresh (new here) at the right, the form in the app's order with its slider for the voting
     window, and each proposal a row that opens, saying how long it has left, how many voted and
     whether it is passing; inside, the text, the kind and the proposer, the three weights as bars,
     and how many must vote. The quorum and the standing were nowhere on the website. A browser with
     no key says so where the vote buttons go, and Submit stays off until there is a key, a title and
     a body. The proposals are asked for once and the tabs choose among them, as the app does. The
     row is a shared widget now (`widgets::expandable_row`, `details.hos-fold`), shown on /widgets.
     Gone: the orange box about the Accord, whose words the app's two lines carry; the object's id;
     the note about the signature, which Submit's hint says; 22 words no page used any more. Kept
     apart: the link to the Humanity Accord after the two lines; the exact closing time, on the row's
     hint; what became of a vote is said on its own row (the app says it above the list). Tests:
     `scripts/tests/governance-look-web.test.js`, four: one seen red on main at b14c3e8c8, three with
     the page's rule for each taken out.
   - **Watch, 2026-12-21.** As the app's (`watch.rs`): the page's name and one line; the stream being
     watched, with LIVE, its name and Stop watching over the picture, only while there is one (the
     website had an empty black box with nothing in it); what is live as rows with a Watch button; and
     Watch by name, new here. The list is asked for every 5 seconds, as the app's is. A stream that is
     not live keeps saying so (its closing used to replace the reason with "The stream ended").
     Every word is by key, in the group `watch`, whose words are the ones `watch.rs` has written in
     it, so the app's page can take the same keys. Kept apart: a stream has its own address
     (/watch?s=name), which Watch opens and people share; its size and rate beside the frames; a link
     to the app, whose Studio sends the streams; the strip that says which server this is. Tests:
     `scripts/tests/watch-look-web.test.js`, four: one seen red on main at b14c3e8c8, three with the
     page's rule for each taken out.
   - **Dev, 2026-12-21.** The first of System's. The app's Dev holds the game's tools, the website's its
     own, so this page keeps its contents and takes the app's look: the page's name and a line, tabs, cards
     and rows from the shared widgets, no bold, no capitals, a hint on every control and every word by key
     (the group `dev_page`). What it lists is read, never typed: the icons from icons.js; the files from
     the server, whose list this page had never been able to show (BUG-638); every colour and size from
     the style sheet as it is now, and which of them Settings changes from settings.js itself (the old
     page's 15 colours and 23 names were typed in and had fallen behind). Each tab has an address. Gone:
     its own copies of buttons and badges, no other page's (the real ones are on the Widget Playground,
     linked), and Upload and Delete, which this server refuses here and never had to do with these files
     (Files adds a file). Its row of links shows only where there is no strip to repeat. Tests:
     `scripts/tests/dev-look-web.test.js`, four: one seen red on main at b14c3e8c8, three with the page's
     rule for each taken out.
   - **Bugs, 2026-12-21.** As the app's (`bugs.rs`): the page's name with Show who sent each report and
     Refresh, the version, the form in a card, what this server holds in cards, each with its badges, its
     line and its whole description. The app's words by key; the website's own copies of them went. Three
     boxes went (steps, expected, actual): no list in either app ever showed what was typed there, and the
     description asks for it in the app's words. A report now carries what the page said it carried
     (BUG-640), and one holding this person's recovery phrase is not sent, as the app refuses one. Kept,
     the website's own: a vote on each report, choices that narrow the list, the link to GitHub. The app
     could take the first two. Tests: `scripts/tests/bugs-look-web.test.js`, four: one seen red on main at
     b14c3e8c8, three with the page's rule for each taken out.
   - **Ops and the Widget Playground, 2026-12-21.** Only the website has Ops; its admin map is the app's
     (`server_settings.rs` `draw_admin_map`), now in the app's words, as rows that open. The commands it
     lists are a data file held to the justfile: three it listed were gone, and two opened the live
     server's database, which is never done. It says how many are online (it said 0 whatever the server
     answered, BUG-641). Its sample buttons went to the Widget Playground, which says the words of the
     app's test bench (Theme > Buttons and sizes). The version is the shell's, so a release stamps one file less.
     Tests: `scripts/tests/ops-look-web.test.js`, five: one seen red on main at b14c3e8c8, four with the
     rule for each taken out.
   - **Server settings, 2026-12-22.** The ADMIN section of the app's page (`server_settings.rs`), its panels in
     that order and those words; the numbers that were six boxes, a panel of health and three more are one
     System health card with the last day under it. Remove, Pause and Stop keeping ask on the button
     itself, as the app's do, where the browser's plain box asked. A server is no longer offered to itself
     as a peer. Only the website has the suggested peers and what a server goes without when it has none:
     kept, and the app could take them. Tests: `scripts/tests/server-settings-look-web.test.js`,
     five: one seen red on main at b14c3e8c8, four with the rule for each taken out.
   - **Apps, 2026-12-22.** Its parts, tiles and words were already the app's (`apps.rs`); now its frame,
     search box, buttons and weights are too, the hint bar over its title is gone, and its words are by
     key (`apps_page`), held to the app's own in the Rust. The app reads its words from the code still:
     those keys are ready for it. The fold of "How this page works" lost its bold on every page that has
     one. Tests: `scripts/tests/apps-look-web.test.js`, three: one seen red on main at b14c3e8c8, two with
     the rule for each taken out. A fourth since 2026-12-24 holds the List's columns and headings.
   - **Calculator, 2026-12-22.** One pad as the app's (`calculator.rs`), its functions over its keys and the
     history beside it, where the website had two pads down the middle, one with the functions and one
     without. Its Converter and Currency are only here, and the app's Pulleys only there: Converter would
     serve the app too. Its hints said radians, its pow key could not be finished, and the app's + - * /
     could not be read (BUG-632). Tests: `scripts/tests/calculator-look-web.test.js`, five: one seen red
     on main at b14c3e8c8, four with the rule for each taken out. Later the same day both came to one set
     of rules (BUG-655): the app worked from the left, so 2 + 3 * 4 was 20. The app's keys are now the
     website's twelve functions; `web/shared/sums.js` is the twin of `calculator/sums.rs`, and both are
     held to `tests/fixtures/calculator_sums.txt`: a new rule goes there first, then in both.
   - **Music, 2026-12-22.** The app's look (`src/gui/pages/music/`): the keys folded over the tabs, the
     group titles in Apps' colour with their tick, each card named at the heading size, and the written
     pieces in one box beside the details. The first piece's details showed with no piece marked in the
     list; it is marked now, as the app's. The lines over Explore's cards said "click a card to choose
     it" where no card here can be chosen; they say the desktop app plays the one chosen there. Tests:
     `scripts/tests/music-look-web.test.js`, four: one seen red on main at b14c3e8c8, three with the rule
     for each taken out.
   - **Websites, 2026-12-22, both sides.** The app's page still called itself BROWSER over "The readable
     web", with every word in the code; both pages now say Websites and ask for the same words
     (`websites_page`). The website takes the app's look: each website's own icon where it drew letters
     in made-up colours, the topics as buttons and their titles in the topics' colours. Adding one is a
     card on the page, not a round + and a window over it. The search and a person's own websites are
     only here; both would serve the app too. Tests: `scripts/tests/websites-look-web.test.js`, five: one
     seen red on main at b14c3e8c8, four with the rule for each taken out.
   - **How-to, 2026-12-22, website only.** It had the app's three panes, data and rules already, with
     looks of its own: bold headings, pills with edges, a line between the steps, typed arrows and
     triangles. It takes the shared frame, buttons, ticks and boxes, and the app's picture beside each
     category (eight of the app's drawings added to `web/shared/icons.js` under the names the data
     uses). The page is drawn afresh on every press, which threw the keyboard back to the top; it now
     stays on what it pressed. Tests: `scripts/tests/how-to-look-web.test.js`, four: one seen red on
     main at b14c3e8c8, three with the rule for each taken out.
   - **Home plans, 2026-12-22, website only.** The page was called Home over a button that says Home
     plans; it now has the button's words, in the tab too. It takes the shared frame and the app's
     lines and sizes: the group's title in the text colour, pills with the app's room in them, dashes
     before a list's lines, no boxes round the notes, and no inner names of the game's parts. The
     Library's Things share those cards, pills and tables (`web/shared/list-views.css`) and lost their
     bold with them. What one home cannot close is a paragraph here and a card each in the app, whose
     file (`data/self_sufficiency/cannot_close.ron`) the website cannot read yet. Tests:
     `scripts/tests/home-plans-look-web.test.js`, four: one seen red on main at b14c3e8c8, three with
     the rule for each taken out.
   - **Market, 2026-12-22, website only.** White browser buttons, three category lists of its own, a
     Stores tab whose list was empty in the code (the Directory's Providers are the stores) and a box
     over the page for everything opened. It now has the app's two tabs with one list of categories
     beside both (the new shared `.hos-side-nav`, `widgets::sidebar_nav`), an offering a row, a
     listing a card, and what you open in its list's place with Back. My Listings is a tick box in the
     Classifieds, not a tab. Signed out it says how to sign in; it used to say there were no listings.
     The website keeps what only it has: Edit and Mark Sold, the condition, payment and location of a
     listing, reviews by stars. The app has a form to publish an offering and the website none yet.
     Tests: `scripts/tests/market-look-web.test.js`, six: one seen red on main at b14c3e8c8, five with
     the rule for each taken out.
   - **Stuff, 2026-12-22, website only.** Its layout was the app's from the start (2026-12-10); its
     buttons, boxes and notices were its own: grey buttons, bold names, the chosen filter told only by
     its edge. They are the shared widgets now, a chosen one filled in the accent, Delete in the danger
     colour, a list kept aside a warning. The list is drawn anew at every press, and the keyboard fell
     out of the page each time; it stays on what takes the pressed control's place. The notice that
     names where a list was kept ran 130 px past a phone's edge.
     Tests: `scripts/tests/stuff-look-web.test.js`, four, each rule seen red with it taken out.
   - **Humanity, Mission, Roadmap, Devlog, Rules and Laws, 2026-12-22.** The three pairs share a button
     each since the folds (navigation-redesign.md 13.23), so they are seen side by side, and each had
     headings, bold letters, pills and a column of its own. They have the app's: the badge and accent
     line on Humanity and Mission, the Roadmap's bar, pills and themes that fold at their title, the
     Devlog's cards in the app's sizes (the front page's too), the Rules in one 760-point column whose
     table of powers becomes cards on a phone, the Laws' two rows of tabs and a rule a row that opens in
     place. Folding a theme or choosing a filter keeps the keyboard where it was; both lists used to be
     drawn anew under it. A law nobody has checked, where a mistake costs liberty or life, still never
     shows its summary (laws.rs `is_gated`), and a test holds that now. The Rules keep their public
     takedown log on the page, where the app opens it on Files, so a person who is banned can read it.
     **In the app too:** Mission's words run no wider than People's column (860 points).
     **Shared:** `.hos-select` (egui's drop-down, ten copies until now) and `.hos-progress`
     (`widgets::progress_bar`), both on the Widget Playground.
     Tests: `scripts/tests/society-look-web.test.js`, six: two seen red on the website before it, the
     others with a rule for each taken out.
   - **Pages of one column stand in the middle, 2026-12-23, both apps.** The operator, of Mission hard against
     the left menu: "Can we center the block here? ... I guess we'd call this a single column page?" One rule
     draws them, `widgets::single_column::scroll` in the app and `.hos-page.column` here, one width for all
     (the theme's `column_width`, 860), so the columns this list gave page by page (People's 860, the Rules'
     760, Download's 1,100, Stuff's 760, the app's Testing 1,024 and Menu 960) are gone. The table of which
     pages take it, and why the others do not, is in `docs/PAGES.md`, "Single-column pages".
     **Website only:** the footer's arrow tab stands in the middle of the bottom bar on a wide window, folded
     and open, where it lay over the words at the page's end; the app has no footer.
     Tests: `scripts/tests/single-column-web.test.js` (every page in the table at 1280, 1920 and 2560 wide,
     then on a phone), `src/gui/widgets/single_column_tests.rs`, and `site-footer-web.test.js` (6).
   - **Donate, Organisations and Recovery, 2026-12-22, website only.** Each had cards, buttons, rows and bold
     letters of its own. Donate's cards are as wide as their words, with the app's 44-pixel circles;
     Organisations has its buttons beside the title and its choices as round ones; Recovery's words, all
     typed into the page before, are the app's (`settings.recovery.*`), and taking the pieces back asks on a
     line of the page, as the app does, not in a browser box. A form's row is a shared widget now
     (`.hos-form-row`, `widgets::form_row`'s 140-wide words), and so is a box to tick with its words
     (`.hos-check-row`): Profile, Market and Organisations each had their own. Held by
     `scripts/tests/forms-look-web.test.js`.
   - **Privacy and the small pages, 2026-12-22, website only.** A document is drawn by one stylesheet,
     `web/shared/document.css` (the app's `widgets/markdown.rs`), in the Library, Files and Privacy; there
     were four. `/accord` was the Library's shelf drawn a second way: it is an address to share that opens
     the Library there now, and its links go straight to it. The add, join, hi and not-found pages, which
     the app has no twin of, use the shared buttons and sizes, and hi's words come from the word list. Held
     by `scripts/tests/small-pages-look-web.test.js`.
   - **Download, 2026-12-22, website only** (the app has no such page: you have it already, and its updates
     are in Settings, Updates). This device's own card is on top with one button and its steps open, drawn
     from the same card further down; then a card for every computer and phone; then five questions that
     fold open. Gone: the cards of "modules" with made-up sizes and an "Installed" mark, four ideas nobody
     has planned (the Roadmap says what comes), a paragraph of highlights that aged, and the version typed
     into the page at every release (its links go to the newest release; sizes come from this server's
     list). Every word is by key. Held by `scripts/tests/download-web.test.js`.
   - **Onboarding is folded into Tasks, 2026-12-22, website only.** Its chains were already Tasks' suggested
     cards, as on the desktop, whose own Onboarding page went the same way. What it had that Tasks did not was
     a visitor with no account: Tasks shows them the cards now, under the words that say My tasks need one,
     and keeps their ticks in the browser. The four paragraphs, the eight links and the second set of cards
     are gone; the front door's "What brought you here?" and Mission's Get oriented open Tasks.
   - **The front door, 2026-12-22, website only.** `web/pages/index.html` is dressed as the app's title screen
     (`src/gui/pages/title.rs` `draw_hub`): the name first, in the title size and the accent, the mission under
     it, the facts small (its one 300-wide button gave way to the choices it opened later the same day). Its menu tiles, goals, answer and welcome
     step are `.hos-card`, its buttons `.hos-button`, its boxes `.hos-text`, the emergency line `.hos-alert`.
     Differences, on purpose: the app's list of every page is not here, since the corners hold it and a newcomer
     needs eight doors, not 27; the app has no search or update cards on its title screen. Two hint faults it
     showed are fixed for every page: a card's hint is titled by its first line, and a box the page itself puts
     the cursor in opens no hint. Held by `scripts/tests/front-door-look-web.test.js`.

**How each rung is checked:** the node tests of the website's mirrors (`just rig-tests`), the app's
lib tests and snapshots, and side-by-side screenshots at 2560 x 1440 and 412 x 915. Auto mode refused
starting the local preview server on 2026-12-17 and again on 2026-12-19, so a rung's website side is
looked at on the live site once it lands (a push deploys the website).

## Earlier documents this replaces

Deleted 2026-12-19 in the docs condense pass (CLAUDE.md, Keep It Stupid Simple); each can still be
read from git at the commit named, for example `git show 1e9c3e1c5:docs/design/web_vs_native_capabilities.md`.

- `web_vs_native_capabilities.md` (at 1e9c3e1c5): an early "web as control plane, native as gameplay runtime" split; the `humanity://` launcher it recommended was never built.
