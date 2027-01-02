# Emoji: one set of pictures for both apps

**Started 2026-11-20.** The operator: emoji are first an open set we host ourselves, chosen after the
house comparison ("of that list the OpenMoji sounds better"), then a HumanityOS set drawn by
volunteers, each design proposed and voted on, replacing the open set's emoji one by one
(`docs/PRIORITIES.md` 6b, `docs/outreach/volunteers-wanted.md`, "Emoji designers"). Licence and
credit: `docs/reference/findings/2026-11-20-openmoji.md`.

## The pack (built)

- `assets/emoji/<set>/<CODEPOINTS>.svg`, one picture per emoji, named by code points in upper-case
  hex joined by `-` (OpenMoji's naming). `assets/` is the shared media folder: the website gets it
  whole (`scripts/sync-web-root.sh` rsyncs `assets/` to the web root's `/assets/`, the way the icons
  reach it), and the desktop app reads `assets/` beside the exe. One copy serves both apps.
- `assets/emoji/sets.json`: the sets in look-up order; the first set holding an emoji draws it.
  Today only `openmoji` (OpenMoji 17.0.0, 4,495 pictures, CC BY-SA 4.0). The volunteers' set goes
  AHEAD of it as its own folder (CC0, drawn from scratch), so an adopted design replaces exactly one
  emoji, and each picture's licence follows its folder.
- `assets/emoji/index.json`, generated (`node scripts/gen-emoji-index.js`; `--check`): each set's
  picture names. `scripts/vendor-openmoji.js` copies a new OpenMoji release in, checking every picture
  (shapes only: `scripts/lib/emoji-pack.js` `checkSvg`).
- **Matching rules** (`web/shared/emoji.js`, the comment at its top): what counts as an emoji
  (Unicode's own properties: emoji-by-default characters, pictographs with U+FE0F, skin tones,
  joined sequences, flags, keycaps, tag flags; U+FE0E keeps text), the look-up key (code points with
  every U+FE0F taken out of both sides, because OpenMoji names a single emoji without it and keeps it
  in sequences), and the fallbacks when no set has the whole sequence. The answers both apps must
  give are `scripts/tests/fixtures/emoji-v1.json`.

## The website (built)

`web/shared/emoji.js` (`window.hosEmoji.parse(element)`) replaces Twemoji in the chat: every emoji
in a text node becomes `<img class="emoji">` of its picture on this server, lazily loaded, alt the
exact text. No request leaves the server for an emoji, so the CSP's `img-src` no longer needs
`https://cdn.jsdelivr.net`. Tests: `scripts/tests/emoji-web.test.js`.

**The credit where emoji are picked** (the operator said yes, 2026-11-20): the foot of the
reaction bar's ∞ panel (`web/chat/view/pillPopup.js`, styled `.pill-popup-credit` in
`web/chat/messages.css`) shows OpenMoji's requested attribution, verbatim, small and muted:
"All emojis designed by OpenMoji – the open-source emoji and icon project. License: CC BY-SA 4.0",
with "OpenMoji" linking https://openmoji.org/ and "CC BY-SA 4.0" linking the licence. The words are
`emoji.credit` in `data/i18n/en.json`, its `{{openmoji}}` and `{{licence}}` filled with the links
(`emoji.credit_openmoji`, `emoji.credit_licence`, each with its `_hint`). Held by
`scripts/tests/chat-rows-web.test.js`, which also holds the line to the Credits page's notice.

## The desktop app (rungs 1 to 4 built 2026-11-20)

egui draws every font glyph in one colour, so until rung 2 the native chat showed emoji from the
system's emoji font (then `src/gui/fonts.rs`, `src/gui/fonts/mod.rs` since 2026-12-07), as monochrome shapes, and a machine without one showed
boxes. The same pictures as the website needed three things egui does not have: an SVG rasteriser,
pictures inside a line of text, and the matcher. The system font is still the fallback for any emoji
the pack has no picture for, or when the pack is missing.

1. **The matcher in Rust (built).** `src/gui/widgets/emoji/mod.rs`: `find` (each emoji's byte range),
   `pieces` (text and pictures, each picture with its byte range, set folder and file name, the same
   fallbacks as `emoji.js`), `key_of`, and `EmojiIndex` (reads `assets/emoji/index.json`; the first
   set holding a key wins). It follows `emoji.js` rule for rule, the bare red heart exception
   included, and is held to `scripts/tests/fixtures/emoji-v1.json` by
   `the_desktop_matcher_gives_every_answer_of_the_shared_fixture` (`widgets/emoji/tests.rs`).
   **Unicode's properties: a generated table, compared and chosen 2026-11-20.** The open options:
   the regex crate's tables (regex-syntax 0.8.11, already in `Cargo.lock`), which carry Unicode 16.0
   and have no look-ahead, so the rules would be hand-written anyway; a Unicode-properties crate
   (none is in `Cargo.lock`, so a download); or a table generated from the Unicode data the website's
   engine has. The pack is OpenMoji 17.0.0, which draws Unicode 17.0's new emoji (U+1F6D8 landslide,
   U+1FAEA distorted face), and with the regex crate's Unicode 16 tables the desktop showed them as
   text (`unicode_17_emoji_in_the_pack_are_pictures`, seen red that way). So `props.rs` is written by
   `scripts/gen-emoji-props.js` from Node's own `\p{...}` (Unicode 17.0, the same data `emoji.js`
   asks), and `scripts/tests/emoji-props.test.js` holds it there: exact with a Node of the same
   Unicode version, a superset with an older one (CI's Node 20), and a failure saying to regenerate
   with a newer one. No crate added. The matcher is pure Rust; it lives under `src/gui/` (native
   only) because only the GUI draws emoji, and moves to `humanity-core` if a second surface needs it.
2. **Rasterising the SVGs (built).** `src/gui/widgets/emoji/pack.rs`: resvg 0.51 (with usvg,
   tiny-skia 0.12 and, since 0.51 on 2026-12-07, filtra for the SVG filters, Apache-2.0 OR MIT
   like resvg; no default features; chosen at 0.50, and its licences quoted, in
   `docs/reference/findings/2026-11-20-svg-rasteriser.md`; the operator approved the download)
   draws each picture at the text's pixel size times the screen's scale (`rasterise`: scaled to fit
   the square and centred, as a browser draws the `<img>`) into a texture of the egui context that
   asks. `PackPictures` is rung 3's `EmojiPictures`; `install_pack` hands it, with the pack's
   `EmojiIndex`, to every egui context through `gui::install_fonts` (the main window and every wall
   screen, so a screen never draws emoji the main window does not). Without `assets/emoji/` beside
   the exe it installs nothing (said once in the log) and emoji stay the system font's glyphs.
   **Reuse, per CLAUDE.md's no-caches rule:** a drawn picture is kept in memory only, keyed by set,
   file and pixel size (the size already carries the theme's font scale and the screen's scale) and
   tagged with the pack's version, which a watcher of `assets/emoji/` bumps on any change there; a
   changed pack drops every kept picture and reads the list again (`inline::source` asks
   `pack::due`). With the Dev page's "Turn off all reuse" (`HUMANITY_NO_REUSE=1`) every ask reads
   and draws its file again and the list is read again every `LIST_REUSE_OFF_S` (1 s). Nothing is
   written to disk. A picture that cannot be drawn is logged, kept as "none" (not read again every
   frame) and stays the font's glyph. Over 2,048 kept pictures, those unused for 30 s are let go.
   **Cost** (measured 2026-11-20 in a debug test build with resvg, usvg and tiny-skia optimised, as
   the dev profile builds them; `pack_tests.rs` prints both): drawing a picture at 24 px, reading its
   file included, took 0.853 ms on average over all 4,495 pictures, and 3.7 ms for a process's very
   first picture (cold file and code). A reused picture took 0.006 ms, a hash look-up. So a frame pays
   only for emoji it has never drawn at that size: opening the ∞ panel the first time draws up to 42
   pictures (up to about 36 ms, once: a visible hitch on that one frame), and every later frame reuses
   them. That hitch is gone since the panel's pictures are drawn ahead, gradually, by a worker after
   start-up (below, "Drawn ahead, gradually"); there is still no cache on disk.
3. **Pictures in a line of text (built).** `src/gui/widgets/emoji/inline.rs`. egui's text layout has
   no inline images, so `with_pictures` gives each emoji that has a picture its own section of the
   layout job: the same characters, drawn transparent, at the font size that makes their run the
   picture's room wide (1.35 em: the website's 1.2 em picture with its 0.1 em and 0.05 em margins,
   `web/chat/base.css`), with the line height of the text around it so no row grows. After layout,
   `picture_rects` reads each placeholder's run back from the galley's glyphs (in whichever row
   wrapping put it) and `paint` draws the picture there, centred on the row. The galley's text is
   unchanged, so wrapping, click hit-testing (mentions, links) and copying all see the real emoji.
   `layout` / `layout_singleline` are the drop-in for `painter.layout_job` / `layout_no_wrap`: with
   nothing installed, or no picture for an emoji, the job is laid out exactly as before (the system
   font's glyph). Wired into **chat message bodies** (`widgets::row::message_row`, so the Settings
   page's message-row preview too) and **reaction pills** (`pages::chat` `compute_pill_width` and
   `paint_timestamp_pill`, measured and painted the same way). Tests: `widgets/emoji/tests.rs` (a
   picture on its placeholder, wrapping, nothing changes without a picture) and
   `pages/chat/emoji_tests.rs` (the pill on the real chat page; the drawn text and Copy text keep the
   real emoji), each with a stand-in texture made in code. **The reaction buttons** (the quick row
   beside the Þ and the ∞ panel, `pages::chat::rows`) were egui buttons, which lay out their own
   text; since 2026-11-20 each is `widgets::emoji::button::button`, framed and coloured as egui's
   button is, its emoji laid out through `layout`. Since 2026-12-05 names drawn by a painter are
   pictures too (rung 5's `inline::text`, the drop-in for `painter.text`): the room rows
   (`chat/channel_row.rs`), the conversation and group rows, the server rows and voice rooms'
   people (`chat/left_panel.rs`), a reply's quote (`chat/rows.rs`); a message's author already was,
   in the message's own line. The names egui draws as labels (the member list, profile headers,
   menus) followed the same day ("Names in labels" below). Still to follow: the other surfaces the
   website's `hosEmoji.parse` reaches (words inside buttons, combo boxes and hover texts).
4. **Ship it (built 2026-11-20).** `assets/emoji` is in `scripts/lib/release-files.js` `ROOTS` (about
   24 MB; the phone app's files follow the release's, so its chat has them too), and the system-font
   path stays the fallback when a picture fails. **The desktop picker shows the same credit**: the
   foot of its ∞ reaction panel (`pages::chat::rows`, the web panel's twin) carries the same line from
   the same keys (`emoji.credit` with its two links and hints, `widgets::emoji::button::credit`),
   small and muted, while the pack's pictures are installed (`emoji::pack_installed`); system-font
   emoji are not OpenMoji's and owe no credit. The native chat is in the `openmoji` row's `shown_in`
   in `data/credits.ron`, and resvg, usvg and tiny-skia's notices are in `THIRD-PARTY-NOTICES.txt`.

## Pictures in text boxes (rung 5, built 2026-12-05)

Since v0.1588.0 the phone's keyboard types emoji into the app's text boxes (BUG-461,
`src/gui/text_input.rs`), and egui's `TextEdit` drew them as font glyphs: one colour on the desktop,
and on Android (whose own emoji font is Noto Color Emoji, a colour-bitmap font egui cannot read)
grey shapes from egui's small bundled emoji font or empty boxes. A box now shows the pack's
pictures, the same ones the messages show.

**How** (`src/gui/widgets/emoji/text_box.rs`). egui lets a caller give a `TextEdit` its own
layouter. The layouters here (`one_line`, `lines`, `in_font` for a box with its own font) make the
job egui's own layouter makes (the box's font and text colour, wrapped or on one line) and lay it out
through rung 3's `inline::layout`, so each emoji with a picture becomes a transparent placeholder of
its own characters, the picture's room wide and no taller than the line. Because the placeholder is
the same characters, everything that works on the box's text sees what it saw before: the cursor
index, a tap's hit-test, the selection, the IME's preedit (typed text still being composed), Undo,
Copy and Cut. Only the glyph widths change, so the cursor after an emoji sits right after its
picture. The layouter can only return a galley, so it notes the pictures for the pass, keyed by the
laid-out job (egui copies the galley to paint a selection into it, but the copy holds the same job);
after the box is drawn, `paint` puts each picture on its placeholder at `TextEditOutput::galley_pos`
(which already carries a single-line box's sideways scroll), clipped to the box's own text clip.
Pictures are painted over the text, so a selection's highlight shows round and through each
picture's clear parts. `show` is `ui.add(edit)` plus `paint`; `show_sized` is `ui.add_sized`. A box
with a layouter of its own (the line limit's red, `widgets/over_limit.rs`) ends in
`text_box::layout`, so the composer and the profile's bio keep their red past the limit and get
pictures. Nothing is kept past the pass and nothing on disk: the pictures are rung 2's kept
textures, under the reuse switch.

**Never on a password box.** egui hides a password behind dots only inside its own layouter; a box
given any layouter draws its text as given. So `widgets/secret_field.rs` and every password box keep
egui's layouter (and a shown secret's picture would say nothing its text does not).

**Where pictures now draw in boxes:**
- Chat: the composer (`chat/composer.rs`, with the line limit), the in-game chat box
  (`pages/chat.rs`), editing a message (`chat/rows.rs`), a report's note (`chat/report_dialog.rs`),
  your name in the sidebar (`chat/left_panel.rs`), a new server's name, a channel's name and
  description, a new group's name (`chat/modals.rs`); the server settings' name, description and
  channel table (`pages/server_settings.rs`).
- Names: your name at first start (`pages/title.rs`) and in Settings (`pages/settings.rs`), a
  character's name (`pages/showroom.rs`), an organisation's name, about, role names and your listing
  name (`pages/orgs.rs`).
- Writing: notes' title and body (`pages/notes.rs`), tasks, calendar events and proposals' titles and
  descriptions (`tasks.rs`, `calendar.rs`, `governance.rs`), listings, reviews and offers
  (`market.rs`, `market_publish.rs`), a trade's note (`trading.rs`), file titles,
  descriptions, names and notes (`files/add.rs`, `files/edit.rs`), the profile's bio, private
  notes, pronouns, location, website and interests (`pages/profile.rs`), a bug report's title and
  description (`pages/bugs.rs`), the AI chat box (`gui/talk/card.rs`). Every box drawn through
  `visible_area::add_kept` paints its pictures when it was given a layouter.

**Left plain, and why:** password and secret boxes (above); web addresses, keys, codes, numbers,
amounts, and the boxes that ask a person to type a word to confirm (an emoji there means nothing, and
the exact characters matter; the profile's website box is the exception, drawn by the same line as
pronouns and location, and a picture there changes nothing but the drawing); the recovery phrase; consoles, monospace and code boxes; search and
filter boxes (short, and an emoji typed there is rare); admin and legal forms (takedown notices); the
planet tuner and other dev boxes. A box can join with one `.layouter(...)` and `show` when a reason
appears.

**The website** keeps the browser's own emoji in its boxes: a `<textarea>` or `<input>` cannot hold
pictures, and every browser has a colour emoji font, so no box there is empty. The parity is in
showing a real emoji, not identical art, while typing; once sent, both apps show the pack's picture.

**Names drawn by a painter** (rung 3's "still to follow", in part): `inline::text` is `painter.text`
with pictures, used for the room rows, conversation and group rows, server rows, voice rooms'
people and a reply's quote. The server row's shortening measures with the pictures too, and so
does the message row's reaction pill offset (`widgets/row.rs`), so a name with an emoji no longer
puts the pill in the wrong place.

**Cost** (measured 2026-12-05, `text_box_tests.rs` `what_the_layouter_costs_for_twenty_emoji`, a
debug test build, a composer-sized box 400 points wide holding 20 emoji among words, 202
characters, 200 layouts averaged after a first that fills egui's galley cache): 0.27 ms a layout
with the stand-in's pictures and 0.38 ms with the shipped pack's (every picture already kept), against
0.0056 ms through the same layouter with nothing installed (0.029 ms since its four U+FE0F are
drawn as nothing, "Names in labels" below) and 0.0050 ms for egui's own layout. The
difference is the matcher and the kept pictures' look-ups, run on every layout; egui's galley cache
still serves the laid-out text. A box lays out once a frame, twice on the frame its text changes, so
a 20-emoji draft costs about 0.4 to 0.8 ms of a debug frame and a box with no emoji nothing
measurable. Nothing is reused across frames for it (the no-caches rule): if a release build ever
shows it in a frame's cost, the fix is a reuse keyed by the text and the pack's version, obeying the
reuse switch.

**Tests** (each seen failing once on purpose, the break recorded at the test):
`widgets/emoji/text_box_tests.rs` (a box draws its emoji as a picture on the placeholder inside the
box; the cursor index after an emoji matches egui's plain box and a tap on either half of the
picture lands on the right side of it; a multi-line box wraps a picture onto its line; a single-line
box scrolled sideways keeps its pictures inside; a selection's highlight lies under a picture and a
preedit emoji is a picture; without a picture installed the box lays out exactly egui's job; and,
a measurement rather than a check, the cost for 20 emoji), `pages/chat/emoji_tests.rs` `the_composer_draws_typed_emoji_as_pictures` (the
real chat page: a draft's emoji are pictures in the composer, and a phone keyboard's typed emoji
joins them), and the GPU snapshot `just snapshot chat_emoji`, whose composer now holds a draft
with two emoji.

**Emoji with no picture: the fallback font (built 2026-12-05).** Measured 2026-12-05 against
Unicode 17.0: with the pack installed every emoji whose standard look is a picture has one, but 74
characters whose standard look is text (U+23EF, U+2697, U+26F0, U+270D, U+1F321 and more), typed
without U+FE0F, had no glyph in any font the app bundled, so Android drew them as empty boxes;
without the pack it was 504. The comparison and the licences, quoted:
`docs/reference/findings/2026-12-05-emoji-fallback-font.md`. The operator said yes to OpenMoji
Black the same day ("Let's download the pack. I'd rather have a full set instead of seeing boxes
everywhere."), and it is installed as described below the table.

| Option | File, size | Licence, publisher | Coverage | Verdict |
|---|---|---|---|---|
| egui's bundled `NotoEmoji-Regular` (today) | in the exe, 418,804 B | OFL 1.1 | 848 of 1,426 emoji code points | leaves 74 boxes with the pack, 504 without |
| Full Noto Emoji | `NotoEmoji[wght].ttf`, 1,982,596 B | OFL 1.1, Google | very likely Unicode 15.1 (released 2024-06-05) | runner-up: without the pack the newest emoji stay boxes; a variable font; a second style |
| **OpenMoji Black 17.0.0** | **`OpenMoji-black-glyf.ttf`, 1,475,052 B** | **CC BY-SA 4.0, HfG Schwäbisch Gmünd** | **all 1,426 (Unicode 17.0), plus U+FE0F, U+200D, U+20E3, flag tags** | **chosen**: the pack's own drawings in one colour, credit already shown |

The file: <https://github.com/hfg-gmuend/openmoji/tree/17.0.0/font/OpenMoji-black-glyf> (the one
TTF, not the 56.8 MB all-formats zip), now `data/fonts/OpenMoji-black-glyf.ttf` with
`data/fonts/OpenMoji-LICENSE.md` beside it (its source, size, git blob and SHA-256). It is compiled
in with `include_bytes!` as Noto Sans is (the phone app needs no separate file), placed in
`src/gui/fonts/mod.rs` after egui's own faces and before the system CJK and emoji fonts in both chains
(every glyph drawn before stays the same; the phone and the desktop draw the same glyph for every
gap), and named in the `openmoji` row of `data/credits.ron`. Measured after the download: every
character that starts one of the pack's 4,495 pictures (1,872 of them, OpenMoji's extras included)
now has a glyph with no system font at all, and U+FE0F, U+200D and the flag tags map to empty
glyphs, so a leftover one draws nothing. Held by `fonts.rs`
`bundled_fonts_draw_every_emoji_the_pack_has` (a real egui `Fonts` with the system fonts taken out;
896 missing by egui's own count before the font) and `openmoji_black_comes_after_eguis_faces_and_before_the_system_fonts`.
The website needs no font: a browser draws an emoji that is not a picture with the device's own
colour emoji font, which it can read and egui cannot.
**Left after it:** U+FE0E (asks for the text look) is in no font the app has (Windows' Segoe UI
Emoji maps it, which is why only the phone showed it). Since 2026-12-05 our own layout draws it as
nothing, and a U+FE0F left outside a picture too ("Marks drawn as nothing" below), wherever text goes
through `inline::layout`; no font change was needed for that.

## Names in labels, and marks drawn as nothing (built 2026-12-05)

Rung 3 and rung 5 left the names egui draws as labels: the member list, a person's profile card,
menus, the in-game chat's room and conversation switcher. egui's `Label` and `SelectableLabel` lay
their text out inside themselves, where `inline::layout` cannot reach, so a name with an emoji showed
the fonts' one-colour glyph there (on Android a grey shape or an empty box) while the same name in a
message's line showed the picture.

**How** (`src/gui/widgets/emoji/label.rs`). `emoji::Label` is egui's `Label` with the same options
(`wrap`, `truncate`, `extend`, `sense`, `selectable`, `halign`); `emoji::label(ui, text)` is
`ui.label(text)` and `emoji::selectable_label(ui, selected, text)` is `ui.selectable_label`. A text
with no emoji and no mark drawn as nothing (`label::changes`: all-ASCII text never has one) goes to
egui's own widget untouched, so most labels are exactly what they were, and with no pictures
installed every label without a variation selector is. Otherwise the widget does what egui's does,
line for line (its sense, so a clickable name still clicks; text selection; the hover text of a
shortened label; the words a screen reader is given), with the layout through `inline::layout` and
the pictures painted over the text. Two differences, both deliberate:
- **Shortened with "…".** egui puts its "…" in the format of the glyph before the cut. When that
  glyph is a picture's invisible placeholder, the "…" was invisible and the picture painted over its
  place; when it is a mark drawn as nothing, the "…" was invisible and a hair wide. So when egui's
  cut lands there (`cut_shows`), `cut_before_a_whole_emoji` cuts again before a whole emoji, the "…"
  in the name's own colour and size. The drawn text is then the start and the "…" (what a selection
  of it copies); the hover text and the screen reader still get the whole name.
- **In a grid** egui left-aligns a label by asking `Ui::is_grid`, which only egui itself may call. A
  grid's cells run left to right, which places a label left the same way.

**Marks drawn as nothing** (`inline::drawn_as_nothing`). U+FE0E (asks for the text look), a U+FE0F
left over outside a picture (an emoji with no picture, or a stray one) and the tag letters of a
subdivision flag (U+E0020 to U+E007F) when the flag is no picture are format characters a browser
draws as nothing; egui draws its replacement box for any character no font has, and on Android no
font the app has holds these (the finding above). `inline::layout` now gives each such mark its own
section: transparent, at a ten-thousandth of a point, no taller than the line. Until egui 0.33 it
was 0.1 point, whose glyphs rounded to zero pixels; since 0.33 a glyph advances by its exact width,
so a mark takes a ten-thousandth of a point of room and its glyph is one transparent pixel (epaint
refuses a size of zero). A font family with no faces would take no room and draw no glyph at all,
but epaint 0.33 places such a glyph at the start of its line, so the cursor beside the mark jumped
there (tried and dropped, 2026-12-06). The character
stays in the text, so a text box's cursor counts it, a selection holds it and Copy gives it; only
its drawing goes. A U+FE0F inside a picture stays part of that picture's placeholder. It works with
no pictures installed as well (the phone without the pack), and everywhere `inline::layout` lays
text out: message lines, reaction pills and buttons, text boxes, names drawn by a painter and the
labels here. Text drawn by egui's own widgets still shows the box, which is why
`tests/icon_glyph_lint.rs` keeps refusing U+FE0F in the app's own words.

**Where names now draw pictures:**
- Chat: the member and friends lists (`chat/right_panel.rs` `draw_user_row`, through `inline::text`,
  laid out once where it was laid out twice), a person's profile card (`chat/modals.rs`), "Your
  settings for" a person (`chat/person_controls.rs`), "Report" a person (`chat/report_dialog.rs`),
  your name on My code (`chat/people/my_code.rs`), pinned messages' and search results' names, the
  incoming, outgoing and current call's name and "Joined group" (`chat/modals.rs`), a group's and a
  server's menu heading (`chat/left_panel.rs`), a group's heading (`chat/rows.rs`), a conversation's
  and a group's heading, the in-game chat's room, conversation and group switcher
  (`emoji::selectable_label`) and its lines' names (`pages/chat.rs`), the conversation's name in
  the chat box (`gui/chat_box.rs`, the bottom strip's chat footer until 2026-12-18).
- Elsewhere: an organisation's name, its members' names, an invitation's and a handover's words
  (`pages/orgs.rs`); your name on the profile (`pages/profile.rs`); the people you blocked or
  reported (`pages/safety.rs`); banned and muted people, the member search and the owner's name
  (`pages/server_settings.rs`, `server_settings/owner.rs`); the market directory's providers
  (`pages/market_directory.rs`); the stream chat's names and its room picker (`pages/studio.rs`);
  the servers' names in Relay control (`pages/relay_control.rs`).

**Left plain, and why:** names inside BUTTONS (the organisations list, `widgets::Button`, and the
composer's @mention list, `egui::Button`): a button lays its words out inside itself, as egui's label
did, and needs a picture-aware button of its own (the reaction button, `button.rs`, is the pattern);
a combo box's chosen text (egui draws it inside the box; its menu's rows are wired); hover texts;
file names (attachments, the Files pages: a file's name, not a person's, and the exact characters
matter); the trades page's partners (shown as a shortened key, not a name); places in Where you live; dev
pages. A label joins with one call
(`ui.label` to `emoji::label`, `egui::Label` to `emoji::Label`) when a reason appears.

**Cost** (measured 2026-12-05 in a debug test build on a shared machine, 100 frames averaged after
the first, two runs): the chat page's real member list (`pages/chat/emoji_tests.rs`
`the_member_list_draws_pictures_and_what_fifty_cost`, 50 members whose names each hold an emoji,
the shipped pack) costs 3.6 to 3.9 ms a frame of the whole right rail with the names' pictures,
against 1.3 to 1.8 ms for the same names with nothing installed and 2.0 to 2.2 ms for 50 names with
no emoji. Fifty `emoji::label`s on their own (`label_tests.rs` `what_fifty_labels_cost`, the
stand-in): 2.0 to 3.2 ms a frame, against 0.5 to 0.9 ms for egui's own labels, and the same 0.5 to
0.9 ms for names with no emoji through `emoji::label` (they go to egui's label untouched). The
difference, 30 to 45 microseconds a name in this debug build, is the matcher and the pictures'
look-ups run every frame (nothing is kept across frames, the no-caches rule); egui's galley cache
still serves the laid-out text. Marks drawn as nothing take the same path: with nothing installed,
the text box above (four of its 20 emoji are hearts typed with U+FE0F) now lays out in 0.029 ms
where it took 0.006 ms, each selector cut into its own section.

**Tests** (each seen failing once on purpose, the break recorded at the test):
`widgets/emoji/label_tests.rs` (a label with an emoji paints its picture on the placeholder, as
`label` and shortened; with nothing installed, and with a source that has no pictures, a label lays
out exactly as egui's (wrapped, shortened, with a sense); a label's click still registers on its
picture and on its words, and `selectable_label`'s too; a shortened label cuts before a whole emoji
and shows its "…" in the name's colour at every width from 40 to 260 points, and its hover shows
the whole name; marks draw nothing, with and without the pictures; and, a measurement, 50 labels),
`widgets/emoji/text_box_tests.rs` `a_selector_in_a_box_draws_nothing_and_the_cursor_counts_it`
("a", U+FE0E, "b" typed: the cursor after "b" at index 3 where "ab" puts it, the selector no glyph),
`pages/chat/emoji_tests.rs` `the_member_list_draws_pictures_and_what_fifty_cost` (the real right
rail: a picture for each of 50 names, and the frame's cost), and the GPU snapshot `just snapshot
chat_emoji`, whose member list now holds a member named with a sunflower.

## Pictures of things (built 2027-01-02)

A newcomer's backpack was a wall of colored squares, each with the first letter of a name in it (the walk through the
first hour, `first-hour-2027-01.md`, row 39). Every thing now has a picture on its tiles: the backpack and the home's
storage, a thing's card, the garden's places, the animals, your abilities, the places you wear things (faint: what goes there), and in the Workshop what a recipe makes, needs
and uses. The
Home page's garden tiles had their plants' pictures since 2026-12-18.

- **Which picture is data.** `data/inventory/item_pictures.json` for the 1,594 items of `data/items.csv`, the animals and
  the things that have only a name; `data/garden/plant_icons.json` for whatever is a plant, so a tomato looks the same
  everywhere. The first file's `_comment` says how a thing finds its picture: its whole id, its plant, the last words of
  its id, its kind. So a mod's new "copper_hammer" shows a hammer with nothing written for it, and a new kind of food a
  bowl. Seeds show their plant with a small seed in the corner (`marks`).
- **The code.** `src/gui/item_pictures.rs` finds it, `src/gui/widgets/thing_tile.rs` draws it, the ground in a little of
  the thing's category's color. A thing that nothing names keeps its letter. The website's example asks the same two files
  (`scripts/lib/item-pictures.js`); `item_pictures_tests.rs` holds both to the same answers, and every item to a picture
  that the pack has.
- **A sign that is text by default** (the shield, the sword, the gear) needs U+FE0F after it in the file, or it is drawn
  as text: the test says which.
- **What comes later.** A picture drawn from the thing's own model in the game, one file's picture at a time, as
  `setting_preview` and `portrait` already do for a setting and for you. Until then 40 parts of guns and bows share a
  bolt, and all the swords one sword. The Market's own goods and the equipment slots have no pictures yet.

Checked against the code 2027-01-02.

## The outline on a dark theme (built 2026-11-20)

OpenMoji draws every picture with black lines, which vanish on a dark ground: in the GPU snapshot
`chat_emoji` the faces lost their edge and the seedling showed as two green dashes. The operator
approved (2026-11-20) "a faint light halo behind each emoji on dark themes, as a theme setting so it
can be adjusted or turned off".

- **One source, two tokens.** `data/gui/theme.ron` `emoji_outline` (its colour, with its opacity:
  how faint it is) and `emoji_outline_width` (in points; 0 is off). `Theme::emoji_outline` and
  `emoji_outline_tokens` read them; Theme > Colors > "Emoji outline" edits
  both, words by key with their hints (`settings.emoji_outline_*`); `tests/theme_editor_coverage.rs`
  holds them there. `node scripts/gen-theme-css.js` copies them into the website's `theme.css` as
  `--emoji-outline` and `--emoji-outline-width`.
- **Per theme.** The desktop has one palette, dark: on. The website's dark theme is that palette:
  on. The website's light theme sets the width to 0 (`LIGHT_OTHER` in the generator): on a light
  ground OpenMoji's own black lines read, and a light edge would only blur them.
- **Desktop: drawn into the picture.** `src/gui/widgets/emoji/outline.rs` `apply`, called by
  `pack::rasterise`: the picture's alpha silhouette grown by the width (an exact disc: each
  neighbour is covered by the share of it lying within the width of a drawn pixel, measured once per
  outline on an 8 by 8 grid, so edges stay soft and fractional widths work), filled with the colour,
  laid beneath the picture (premultiplied "over", in sRGB as egui blends). Since each picture is
  rasterised once and kept, the outline costs nothing per frame. The outline is part of a kept
  picture's key (with set, file, size and the pack's version), so a theme change draws the pictures
  again. The width is in points times the screen's scale, the same on screen at every emoji size,
  as the website's CSS pixels are. `Theme::apply_to_egui` hands each egui context the tokens
  (`outline::set_tokens`), at start-up, after an edit in Settings, and every frame for a wall screen;
  `inline::layout` reads them before it lays a line out.
- **Website: the same three steps as an SVG filter.** `web/shared/emoji.js` `applyOutline` reads
  the two variables from `<html>`'s computed style and builds one hidden filter, `#hos-emoji-outline`:
  `feMorphology` dilating `SourceAlpha` by the width, `feFlood` in the colour and opacity with
  `feComposite in` (the grown silhouette coloured), `feMerge` with the picture over it,
  `color-interpolation-filters="sRGB"`. While it is on, `<html data-emoji-outline>` and
  `web/chat/base.css` give every `img.emoji` `filter: url(#hos-emoji-outline)`. A
  `MutationObserver` on `<html>`'s `data-theme`, `class` and `style` reads the tokens again, so
  switching to the light theme turns it off. CSS `drop-shadow` was weighed and refused: chained
  offset shadows with a see-through colour compound into an uneven, lopsided edge, and a blurred
  shadow gives thin lines (the seedling's stems) almost no edge at all, which is the case this exists
  for.
- **How the two were compared.** The browser's `feMorphology` grows by a square of whole pixels; the
  desktop grows by a disc with fractional widths, which stays round at large sizes. resvg follows the
  SVG filter specification as the browsers do, so `outline_tests.rs`
  `the_desktop_outline_matches_the_websites_filter` draws the website's exact filter round the same
  pictures with resvg and compares the outline each lays round the picture (the summed opacity of
  the ring outside the silhouette, and its colour) at 24 px with a 1 px width and 48 px with 2 px.
  Measured 2026-11-20 on the seedling, the grinning face and the red heart: both reach the same
  ring pixels (75 and 75, 300 and 300, 272 and 272: never more than one apart), in the same colour
  (within 3 of 255 on each channel), and the desktop's ring holds 0.79 to 0.86 of the website's
  opacity, because the browser's square fills each diagonal neighbour whole where the disc fills
  its share (pi/4 at a 1 px width). The test holds the reach within 10% and the opacity within 0.75
  to 1.25. The comparison pictures (plain, desktop, website, scaled up 8 times on the theme's black)
  come from `write_the_outline_comparison_pictures` (`HUMANITY_EMOJI_OUTLINE_PNGS=<folder>`); by
  eye the desktop's and the website's are the same picture, the seedling's stem and leaves now
  drawn where they had been two green dashes. A real browser was not driven for this comparison;
  resvg's filter code, written to the same specification, stands in for it (worth one look in a
  browser at the live chat after the next deploy).
- **The shipped values**: `emoji_outline: (0.92, 0.92, 0.95, 0.55)` (near-white with a little blue,
  at 55% opacity: a faint grey ring on black, #808083 where it is whole) and `emoji_outline_width:
  1.0` point, chosen by looking at the comparison pictures and the GPU snapshot `chat_emoji`
  (`tests/snapshots/chat_emoji.png`): the faces have their edge again and the seedling reads as a
  seedling, while the ring stays fainter than the emoji's own colours. Settings offers 0 to 3 points.

## Drawn ahead, gradually (built 2026-11-20)

Each picture is drawn the first time it is asked for, so the first opening of the ∞ reaction panel
drew up to 42 pictures in one frame (the hitch the operator asked about). He then set the rule for
the fix (2026-11-20): "Just remember we don't want to precache all at once. We want to do it
gradually so the app doesn't hang."

- **The worker.** `src/gui/widgets/emoji/warm.rs`, called once a frame from the app's main frame
  (`engine::frame_ui_run`). From `warm::START_AFTER_S` (2 s) after the pictures were installed, it
  hands a worker thread the reaction panel's pictures: the palette's reactions
  (`data/reactions.json`) at the quick row's size (the body text) and the ∞ panel's (egui's button
  text), with the theme's outline, through the same size rule the chat asks with
  (`inline::picture_px`). The worker draws ONE picture, rests `warm::GAP_MS` (15 ms), draws the next:
  never a burst, never holding a core, and it holds a lock only to look and to hand a picture over.
  A new list (a font size, a screen scale, a theme or a pack change) replaces the old one and stops
  its worker.
- **The frame's share.** Each frame turns at most `warm::UPLOADS_PER_FRAME` (4) finished pictures into
  textures, and stops early past `warm::FRAME_BUDGET_MS`: **the budget is 2 ms of emoji work per
  frame**. Nothing waits for the worker: a picture asked for before it is ready is drawn then, as
  before, and a finished one still waiting is used instead of being drawn twice.
- **Reuse.** The drawn-ahead pictures are kept pictures like the rest (memory only, tagged with the
  pack's version, keyed by size and outline). With "Turn off all reuse" nothing is drawn ahead
  (`PackPictures::stop_ahead`), since every ask draws again anyway.
- **Measured** (2026-11-20, `pages/chat/emoji_tests.rs`
  `the_panels_first_opening_draws_no_picture_on_the_frame`, a debug test build with resvg, usvg and
  tiny-skia optimised, the chat page at 1280x800, the shipped pack and theme, frames about 8 ms
  apart):
  - **While the worker draws ahead** (two runs): 52 pictures (the quick row's 10 and the panel's
    42, each at its own size) over 79 to 83 frames and 828 to 859 ms; the worst frame 1.8 to 5.4 ms,
    the drawing-ahead's share of any frame at most 0.27 to 0.38 ms (the budget is 2 ms), at most 1
    upload in a frame, nothing drawn on a frame.
  - **The panel's first opening:** before, the frame that opened ∞ took 51.0 ms (42 pictures drawn
    in it) and the hover that showed the quick row 10.5 ms (10 pictures); after, 7.4 to 11.5 ms and
    3.0 to 5.3 ms, with no picture drawn on any frame of the opening. What is left is egui laying
    the panel out for the first time (its 42 buttons, and the placeholder font sizes it meets for
    the first time), in a debug build.

**Tests** (each seen red, the break recorded at the test): `widgets/emoji/pack_tests.rs` (a
rasterised emoji's drawn pixels cover its share of the square in the file's own colours; every one of
the pack's 4,495 pictures draws; the reuse switch: with it off a second ask draws again; a missing
picture stays text and is tried once; when the list is read again; the credit's two links; a reaction
button paints its picture), `widgets/emoji/outline_tests.rs` (a dark-outlined picture gets a ring in
the outline's colour on the dark theme and is exactly the plain picture with the token off; the
desktop's outline against the website's filter drawn by resvg; a theme change draws the pictures
again), `widgets/emoji/warm_tests.rs` (drawing ahead is gradual and so are the uploads; a waiting
picture is used, not drawn twice; the reuse switch and the start delay), `pages/chat/emoji_tests.rs`
(the ∞ panel draws every reaction as a picture and carries the credit only for the pack's pictures;
its first opening draws no picture on the frame), `scripts/tests/emoji-web.test.js` test 5 (the
website's outline from the tokens, off in the light theme), and the GPU snapshot
`just snapshot chat_emoji` (it refuses a frame that painted no emoji picture).
