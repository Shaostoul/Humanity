# The Music page: listen, explore, written music, your music, the orchestra

<!-- planned files: data/music/ensembles/*.ron, data/music/seatings/*.ron, data/music/rooms/*.ron, data/music/mics/*.ron, data/music/cues/*.ron -->

**Status (2026-12-22):** version 3's first rung is built (2026-11-21): one list of written pieces,
composed pieces and stations, the transport bar at the bottom of every tab, the Now playing tab laid
out the operator's way, and your choice holding on every page and in the world with danger still
breaking in. Before it, version 2's cards, catalogue, mixer, sound styles, MIDI import and export and
the history were built. The Library, playlists, the merged History tab, the bar on the other pages,
the orchestra's stage and the rest are not built. Sections 20 and 28.12 have the lists.

**Code:** the page is `src/gui/pages/music/` (`mod.rs` lays it out; `queue.rs` the one list,
`transport.rs` the bar, `parts.rs` the parts row, `roll.rs` and `view.rs` the piano roll and the piece
in words, `controls.rs` What plays and the Sound area, `explore.rs`, `written.rs`, `styles.rs`,
`like.rs`, `files.rs`, `history.rs`, `keys.rs`), with the icons in
`src/gui/widgets/transport_icons.rs`. What it chooses is played by `src/engine/music.rs` and the crate
`crates/humanity-music/` (its card: [humanity-music.md](../crates/humanity-music.md); for this page
`tune.rs`, `sheet.rs`, `favourite.rs`, `style.rs`, `smf.rs`, `mei_write.rs`, `own.rs`, `render.rs`
in its `src/`).
The website's mirror is `web/pages/music.html` and `web/pages/music-app.js`.
**Data:** `data/music/genres/`, `data/music/moods/`, `data/music/styles/`, `data/music/scores/`,
`data/music/pieces.ron`; the words are `music_page.*` in `data/i18n/en.json`. The person's own files
are in the data folder's `music/`: `favourites.json`, `queue.json`, `heard.json`, `scores/`.

**Its neighbours:** the engine it steers is [music.md](music.md) (the live score, genres as data,
pieces by seed in section 7c, the budget in section 14), and the written pieces are played by
[score-player.md](score-player.md). They stay three documents because this one is about what a person
does and those are about how the sound is made; music.md's opening says more.

**The record:** the versions 1 and 2 layouts, how each rung was built with its tests and measurements,
what the page replaced and why, and the questions as asked are word for word in
[the build record](../history/2026-11-music-page.md), under the section numbers used here.

**Checked against the code 2026-12-22**, when this document was split from its record. Corrected:
`strip.rs` and `mixer.rs` are gone (the bar, `like.rs` and `parts.rs` do their work, 6 and 8); the keys
are N, P, S, R and U besides the older ones, and 1 to 4 for four tabs, not 1 to 5 (16); an imported
piece's id starts with `own_`, not `own:` (28.2); `midly` is in the app, so reading MIDI files is
built and only the keyboard waits for a download (15a, 17); an imported file plays by its instrument
numbers, not on the piano alone (15a).

## 0. In plain words

The game composes its own music while you play: a genre's rules plus a number, the SEED, make a
piece, and a new seed makes a new piece. It also plays WRITTEN music: real scores (Beethoven, Grieg)
kept as files, played on the game's own instruments. The Music page is where a person chooses what
plays, everywhere in the app and the world, until they choose again.

The page is laid out like a music player. Along the bottom, always in view, a bar holds the buttons a
person reaches for most: previous, play or pause, next, shuffle, repeat, where the music is in the
piece, **Like** (which keeps the piece in your favourites in one click), what plays next, and the
volume. Above it, four tabs: **Now playing** (what plays, how it sounds, each part's level, and the
notes as a piano roll), **Explore** (a card for each genre and each mood that says plainly what it is,
and the pieces you heard), **Written music** (a list of every written piece you can search and sort,
with where each came from) and **Your music** (your favourites, the music you picked for each mood,
share codes and audio files). On a wide screen the piano roll stays in view on every tab, and a slider
says how much of the piece it shows, from a few bars to the whole thing.

It is a generative studio, not a digital audio workstation: the engine composes, the person
steers, keeps and exports (section 13).

## 1. Why, in the operator's words

**2026-11-13**, verbatim: "We need to add a way in the settings menu or like a dedicated music page
to try infinite seeds and variations and genres and what not. That way we or a random person can
find the exact seeds we want using the genre we want and all that and set some as permanent. Like
maybe seed X has a particular sound I love and want to combat or just to listen to in my real-life
car. We'll want to add all the features we can for like visualizing and tuning the music. Like it'd
be cool if we could see the song in some sort of music sheet kind of thing and have a visualizer
that moves around to the beat." ("to combat" is read as "for combat": a favourite can be the music
for a mood.)

**2026-11-20**, looking at the page, verbatim: "I feel like we need to improve the music page GUI.
Like, I love the bars view at the bottom but, could we draw the whole song or variable? Like a slider
or something choosing visualized length. Also, we have a lot of real estate for the UI. We could
condense things. Incorporate the infinite of X rule. Like the written music we want to make like a
searchable list for infinite songs, including the little details, like the origin/source. We need to
find some way to make the explore section more intuitive. What each style means and mood is kind of
confusing. We should add a button to save a liked seed. Also, we could have like a drag and drop
section for like all the places in the orchestra. The instruments themselves AND their placement
relative to mics so we could have actual 2D representations of the pins or something. This would
essentially set us up for in-game orchestras with NPCs or players playing the instruments. It'd be
cool to broadcast real orchestras in-game in real stadiums/concert halls/locations. What else could
we do to improve this UX?"

His words for version 3, 2026-11-21, are in section 28.1.

## 2. What it is made of

- **One place chooses.** The choice lives in the person's settings (`MusicSettings`), read by the
  score, this page and Settings > Music (section 4). The page plays nothing itself.
- **One list** (`Queue`): the item playing, Up next, the station at the end, and history (section
  28.3).
- **Three kinds of music**: written, composed, and stations (section 28.2).
- **Written pieces** (score-player.md): `data/music/scores/index.ron` lists four MEI files (Ode to
  Joy, Für Elise, In the Hall of the Mountain King, the first movement of Beethoven's Fifth), each with
  its edition, its source, its licence and a credit. A person's own MIDI files join them.
- **The data the page reads:** eight genres, six moods, three sound styles, the "A new piece" choices.
  A new file is a new card, with no code change.

## 3. The rules this follows

- **Native first, the website mirrors it** (CLAUDE.md, "Rust-first canonical UI", "Web MIRRORS
  native"), in the same rung (section 19).
- **Every word by key, every control with a hint that says what it changes** (CLAUDE.md, "One word
  source"); theme tokens only; every Area and Window through `src/gui/layers.rs`.
- **Infinite-of-X** ([infinite-of-x.md](infinite-of-x.md)). Genres, moods, written pieces,
  ensembles, seatings, rooms and microphone arrays are data files; the page hardcodes no list of
  any of them. A new genre file gets its card, a new score its row, a new ensemble its stage,
  with no code change (each held by a test).
- **Nothing kept across runs except the person's own data** (CLAUDE.md, "No caches kept across
  runs"). Favourites, the list, the history and saved stage layouts are the person's data, like a
  save. In-memory reuse (the piano roll's transcript, the catalogue's sorted order) is tagged by what
  it was made from and obeys `humanity_core::reuse::enabled()`.
- **The budget** (music.md section 14): the page adds nothing to the audio thread unless it is open;
  cosmetic audio (the orchestra's placement, reverb) is computed on each client, never networked.
- **Every new tool is compared before it is adopted** (CLAUDE.md): the MIDI keyboard crate has its
  scan ([research/2026-11-20-midi-input](../reference/research/2026-11-20-midi-input/README.md)).
- **Legal questions are researched and dated first** (CLAUDE.md): broadcasting real orchestras has
  its finding ([2026-11-20-orchestra-broadcast-rights.md](../reference/findings/2026-11-20-orchestra-broadcast-rights.md)).
- **Say what we will not build, and why** (CLAUDE.md, 2026-09-18): where a recording or a stream is
  out of reach because of a law or a platform holder's rule, the page says which, on the screen
  where a person meets it.
- **AI is optional**: nothing here uses a model; the engine is rules and a seed.

## 4. Where the page sits, and one place chooses

`GuiPage::Music` (page id `music`), among the apps in the navigation (`data/gui/navigation.json`); its
web mirror is `/music`.

**The Music page is THE place that chooses what plays (2026-11-14).** The operator: "When I go to the
settings it plays one music and when I go to the music page it goes to another. We should have one
place ideally or at least have the synced so users don't get different music on different pages."
The choice is one state in the person's settings (config.json's `music` object,
`humanity_music::MusicSettings`: `genre`, `game_chooses`, `mood`, `seed`, `tune`, `minutes`, `written`,
`style`, `styles`), read by the score, by this page and by Settings > Music, and it keeps playing after
the page is left. **Let the game choose** (the default) plays new pieces of the person's genre in the
mood of the place and the moment, a mood's "my music" where one is picked, a new piece every "A new
piece" minutes; **Play my choice** plays the list (section 28.6). Choosing a mood, a seed, any change of
tuning, opening a favourite or pasting a code picks the person's choice by itself. Settings > Music
keeps only how the music sounds and says, in the same words as this page, what plays now
(`music::now_playing_words`, one function for both). There is one genre control in the app, on this
page (`there_is_one_genre_control_and_no_settings_page_draws_one`).

## 5. The layout

- **The transport bar** is docked at the very bottom on every tab (section 28.5).
- **The tabs** sit under the title: Now playing, Explore, Written music, Your music (`Tab::ALL`). The
  tab chosen is kept in memory for the session (a tab is not a choice worth a file).
- **Wide** (the page at least 1100 points wide, `WIDE_POINTS`; the operator's 2560 at 100% scaling):
  a tab's content sits in columns, and the piano roll is docked above the bar on every tab, so a person
  exploring sees the notes of what they just chose. On Now playing the parts row is docked above the
  roll.
- **Narrow** (a small window, the phone with `HUMANITY_PHONE_PREVIEW=1`, about 412 points): one
  column; the tabs wrap; the roll moves into Now playing, under the parts row.
- Sizes are for a reader at 4 feet from a 65-inch screen at 2560x1440: the theme's body size, no
  smaller text than the theme's small size, buttons at the theme's control height.
- The drawings of both layouts are in section 28.8.

## 6. What plays, and Like

The bar says what plays and who chose it (`now_playing_words`), and Now playing's first line says which
KIND of music it is (`music::kind_words`): "Kind of music: written. Ode to Joy plays the same notes
every time." or "Kind of music: composed. The app makes new music as it plays, in the genre Lo-fi and
the mood Mothership calm.", with how to hear the other kind.

**Like** keeps the piece shown, with every change made to it (key, tempo, lead voices, each part's
level, mute and solo), as a favourite, in one click. Its name is made for you ("Electro swing,
seed 4242", words by key) and can be changed later on Your music, where the list shows a Rename
button. Nothing leaves the computer: favourites are the person's own file, `music/favourites.json`.
When the piece shown is already a favourite (same genre, mood, seed and tuning), the button says
**Liked**; clicking it opens Your music with that favourite marked, never removing it (an unlike
by accident would lose a name the person gave it). A written piece's Like is greyed, with the hint that
written pieces join favourites with playlists (section 28.4).

## 7. The piano roll

- **How much it shows:** a slider from 2 bars to the whole piece (2, 4, 8, 16, 32, 64 ... all; 8 to
  start), the number of bars written beside it. The bars shown carry their numbers (bar 1 is the
  first), so a person can say "listen at bar 40".
- **The overview:** a thin strip above the bars drawing the whole piece at once (each part's notes as
  marks in its colour, the section letters along it), the bars shown marked as a window, the playhead
  as a line. Clicking or dragging on the overview moves the window (and turns following off).
  Each planned phrase's energy is a band along its bottom, the climax stronger, and a section's letter
  is written where there is room for it.
- **Follow the music:** on (the default), the window keeps the playhead in its first quarter; off, it
  stays where the person put it.
- **Section letters and chord symbols** sit above the bars, and the header names the stage of the piece
  the playhead is in and its energy (music.md section 7h).
- **The whole piece:** a written piece is its file, drawn whole from its timeline. A composed piece is
  its PLAN, drawn whole (`sheet::skeleton`: every bar line, letter, stage and energy, a few hundred
  phrases of arithmetic; a piece that plays on shows 20 minutes past the playhead), with the notes of
  the bars in view written down from the bar itself (`sheet::transcribe_from`), so "how the piece looks
  X minutes out" costs the same as the bars now playing. A danger mood is outside the plan and is
  written down from its start.
- **Clicking a bar seeks there**, in a written piece and in a composed one (`MusicContext::seek`; the
  chord and the drone are struck again at the bar). A drag on the overview only moves the window. After
  a seek the next piece still comes when this one's length has played.
- **Cost:** the bars in view are written down again when the piece or the view changes, and every frame
  with "turn off all reuse" off; drawing is one rectangle per note in view (merged past 3,000), and the
  overview at most one mark per pixel column per part.

## 8. The parts row (the mixer)

One column per part (pads, bass, drone, choir, bells, melody, drums, texture; the roles of
`tune::ROLE_IDS`), 64 points wide on a wide page: the part's colour and name, its live level bar beside a
fader (-24 to +6 dB), **Mute** and **Solo** under them (`Tune::solo`: with any part soloed only the
soloed parts sound), **Reset the mixer**, and at the row's right end the beat pulse and the frequency
spectrum. A part the genre does not play is greyed with the reason. On a phone the row wraps into two
rows of four parts, with the pulse and spectrum below them.

The level bars are the sound each part makes: while the page is open, the voice pool sums each voice's
dry samples by part and the score turns them into an RMS a part (`MusicStatus::roles`), quick up and
falling over a third of a second, on a -60 to 0 dB meter. A drum machine's hits and a build's rolls count
as the drums, and risers, stingers and swells as the texture (`tune::part_of`), for the faders, the
meters and the exports alike. A written piece hears the mixer too. The shared reverb is in no part.

## 9. Explore made plain

- **A card for each genre** (`data/music/genres/*.ron`): its name, ONE plain sentence of what it
  is for a person who knows no music words ("Relaxed beats for studying or unwinding, like a rainy
  afternoon"; the file's `plain_words`, by key, or `plain` for a community genre), its tempo range
  in beats a minute, and the instruments it plays (from the file's leads, palette and added parts,
  by their words). The chosen genre's card is marked; clicking a card chooses the genre. The longer
  "about" sentence shows only on the chosen card.
- **A card for each mood** (`data/music/moods/*.ron`): its name and WHERE it plays, in a plain
  sentence ("Aboard the ship on an ordinary day"; the file's `where_words`, by key, or `where_plain`),
  and its tempo. Danger moods (an intensity band names them) say so.
- **The seed**: Previous, Next, Random and a box to type one.
- **The pieces you heard**: a list of the last 50 pieces that played (genre, mood, seed, a written
  piece's title, how long ago), newest first, each with Play again, Like and Add to Up next, and a
  Clear button. It is kept in the person's data folder (`heard.json`), so it survives a restart.
- **An audition**: a card's Listen plays 20 seconds of that genre or mood, then what played before comes
  back at the place it left, without changing the person's choice. Stop ends it early.
- **Sound style cards** (section 15a).
- **Seed sweeps** (rung 4, not built): play 20 seconds of each seed in a range, Like the good ones as
  they pass.

## 10. Written music as a catalogue

Every written piece is a row in a list a person can **search** (title, composer, edition, source,
instrumentation: any word), **sort** (title, composer, era, year, length) and **filter** (by
composer, by era). Choosing a row opens its **detail panel** (beside the list on a wide screen,
under it on a narrow one): the title and the composer with their years, the era, the year written,
the key, the length, the instruments (from each staff's part), the edition it follows, its source
with a link, the typesetter, the licence, the credit, and the findings behind its tempo; with Play
or Stop.

Everything comes from data: `data/music/scores/index.ron` (one entry per piece, the fields above,
words by key where a person reads them) beside each MEI file. Adding a score is adding its file and
its entry; a test holds every shipped entry's `length_s` to the length of the piece its file plays.
A person's own imported pieces are in the same list, and their details are theirs to edit. Rung 4 lists
an MEI file dropped in without an entry from its own header (`titleStmt`), played on the piano part
until an entry names its instruments, and keeps the list quick at thousands of pieces (rows drawn only
where they are on screen; the search over words held in memory, rebuilt when the data is read again).

## 11. Your music

The favourites (each with its name, genre, mood and seed; **Open**, **Rename**, **Copy code**,
**Export**, **Add to Up next**, **Remove**), "my music" for each mood, a pasted share code, and where
exports go: `Music\HumanityOS\` in the home folder. Like names a favourite for you; Rename changes it.
Playlists are section 28.4; my music for a place (a room, a zone) is rung 4.

## 12. Take it anywhere

- **Audio**: a favourite as a WAV file of 1, 3, 5, 10, 30 or 60 minutes, rendered on its own thread by
  the crate's own renderer (`render::export_favourite`), written as it renders. Compressed formats wait
  for a written scan of the encoders with their licences quoted.
- **MEI and MIDI**: the piece playing, written or composed, saved to a name and folder the person picks.
  A written piece's MEI is its own file, copied exactly; a composed piece is written down from the same
  sheet the piano roll draws, by our own MEI writer (`write_mei`), or as a standard MIDI file through
  midly (`write_smf`: a conductor track with tempo, meter, key, section markers and chord text, then a
  track a part).
- **A share code**: a favourite in about 90 characters (the seed, the tuning, the genre, the mood and a
  name of at most 24 bytes, with a checksum), starting `HOSM1-`.

## 13. Is this a DAW?

No: a generative studio. A digital audio workstation records and arranges sound a person makes;
here the engine composes and the person steers, keeps and exports. The bridge to real DAWs is the
export (MEI, MIDI, stems), opened in LMMS, Ardour, MuseScore or Reaper. **Editing what the engine
made** (lock a section, edit notes, hum a motif) stays deferred by the operator's decision of
2026-11-13: "I'm okay with exporting and editing in another app until we're much further along in
development."

## 14. The orchestra (rung 3, then the world in rung 5)

A 2D **stage plot**, seen from above: the stage, each instrument as a **pin** (a seat: an
instrument part and a position in metres), the **microphones**, and the **listener**. A person drags
pins, microphones and the listener; what they hear follows.

- **As data** (infinite-of-X): `data/music/ensembles/*.ron` (string quartet, piano trio, chamber
  orchestra, symphony orchestra: each a list of seats, each seat a part id from `parts.ron` and a
  default position), `data/music/seatings/*.ron` (the usual plans: the American seating with the
  cellos on the right, the German or antiphonal seating with the first and second violins facing
  each other, the quartet's two layouts), `data/music/rooms/*.ron` (studio, chamber hall, concert
  hall, cathedral, stadium: size, reverberation time, early reflections, air absorption) and
  `data/music/mics/*.ron` (a spaced pair, an ORTF pair, a Decca tree, a close mic per section).
- **What a position changes, per part:** pan from the angle between the part and the listener (or
  the microphone pair's axis), level by distance (inverse distance, held near the critical distance
  of the room so a far part is quieter but never vanishes), high frequencies softened by distance
  (air absorption), and the share sent to the room's reverb rising with distance (the
  direct-to-reverberant ratio). A written piece's staves already name a part and a pan; on the
  stage, each staff takes the seat whose part matches, and the seat's position replaces the fixed
  pan.
- **Layouts saved** as the person's own files (`music/stages/<name>.ron` beside the favourites),
  shared as a code the way favourites are.
- **Seats for players and NPCs** (rung 5): each pin is a seat that an NPC or a player can take in an
  in-world venue (a concert hall, a stadium, a ship's mess). A venue's data maps the plot's metres to
  its stage. A networked performance syncs only what cannot be computed: the score's id, its
  position (a bar and a beat with a time anchor), the stage layout's code and who holds which seat;
  each client renders the sound itself. About 60 bytes when anything changes and a 16-byte heartbeat
  every two seconds: under 10 bytes a second per venue, against the budget's "gameplay state at a
  low rate".
- **Cost:** per part a pan, a gain, a one-pole low-pass and a reverb send, applied where the score
  already mixes each voice: a few operations a sample, under a microsecond a block for twelve parts
  (to measure in rung 3 against the 0.05 ms block budget). The plot itself draws a few dozen shapes.
- **Two modes** (CLAUDE.md, "Every deep system ships two modes"): **Simple** (pick an ensemble, a
  room and where you sit: front row, middle, balcony) and **Full** (every pin, microphone and room
  value).

## 15. Broadcasting real orchestras in the game (rung 6)

The finding, [2026-11-20-orchestra-broadcast-rights.md](../reference/findings/2026-11-20-orchestra-broadcast-rights.md),
settles the ground. A free composition does not make a free recording: the performers and the
recording's producer hold rights of their own, with their own terms, by LAW (in the US 17 U.S.C.
1401 for recordings made before 1972; in the EU Directive 2011/77/EU; in the UK section 13A). So:

1. **Our own renderings of public-domain scores** need no one's permission (the score player
   already does this; US law limits a recording's rights so that an independent recording of the
   same music is not a copy, 17 U.S.C. 114(b)). This is rung 1 of broadcasting, already built.
2. **Openly licensed recordings**, checked file by file (the finding names Musopen's uploads to the
   Internet Archive: some CC0, some the Public Domain Mark, some CC BY 3.0 with credit), as optional
   downloads the person chooses, each with its licence and credit on the screen. The Great 78
   Project is for research only, so it is not offered.
3. **A live stream of a real orchestra** needs, by LAW, the performers' consent (US 17 U.S.C. 1101,
   the WPPT treaty, national performers' rights), a performance licence only for a composition still
   in copyright, and the broadcaster's permission when it is someone else's broadcast. So it is a
   partnership with an orchestra that agrees, never a capture of a stream. A concert on YouTube can
   be shown only as YouTube's own player on an in-world screen (CLAUDE.md's embedded-browser
   amendment): YouTube's developer policies forbid separating a video's sound, which is a PLATFORM
   HOLDER'S RULE, not a law. No patent is involved.

Where a person meets one of these limits on the page (a venue offering a stream, a recording not
offered), the page names which kind of limit it is, with a link to the finding's plain-words page.

## 15a. Any piece in a sound style, MIDI files, and scene cues

The operator, 2026-11-20, verbatim: "Is there a genre like mode for playing any music piece in midi
like the original Elite Frontier 2 game plays music". That game is his reference only, for the
feel: classical pieces played through an early-90s sound card's synthesiser. Nothing of it is named
in the product or copied (its sounds, its pairings of pieces and moments, its words).

**(a) Sound styles: any written piece, played in a chosen style (built 2026-11-21).** A STYLE is data
(`data/music/styles/*.ron`, crate `style.rs`; a new file is a new choice and a new Explore card). It
says what plays each staff: an imported file's staff by its General MIDI program (`programs`) and a drum
track key by key (`drums`); any other staff by its part (`parts`), else its role (`roles`), else
`default` (none: the staff's own instruments). Each target names a synthesised instrument and,
optionally, a part whose best installed recording plays it, with a level and a pan. The piece keeps its
notes; only its sound changes. A program or drum key with no instrument of ours plays on
`program_default` or `drum_default`, and the piece's details say so in words, never dropping it in
silence.

Three styles ship:

- **Retro FM synth** (`retro_fm`): the early-90s sound-card sound, made from our own synthesis: fourteen
  instruments of kind `FmOps` (up to four operators wired as data, the early chips' four waveforms,
  feedback, key scaling, a drum's pitch drop), with no recorded sample of any old card copied.
- **Solo piano** (`solo_piano`), a PIANO REDUCTION: every staff on the piano part; each note folded by
  octaves into A0 to C8; notes struck within 30 ms on the same key sound once, credited to the most
  prominent staff; at most ten keys together, keeping the highest and the lowest and then each note that
  adds a pitch class, so only doublings are lost; the top note full, the bass 0.9, the inner notes 0.75.
- **General-MIDI-like** (`general_midi`): an instrument of ours for each General MIDI program and drum
  key we have one for. It is how an imported file plays unless another style is chosen
  (`style::IMPORTED_STYLE`).

A style is chosen for all written music (`MusicSettings::style`: the Written music tab, the Sound area,
or a card on Explore, "As written" first) or for one piece from its details (`styles`, by piece id); a
piece's own choice comes first. It is applied on the music's build thread, so the audio thread only reads
a drum key's instrument from a table made beforehand.

Still to come (rung 3b): **Orchestral** (the recorded parts where installed, on the orchestra's stage of
section 14) and **Chiptune** (square and triangle waves and a noise channel from our oscillators, the
parts limited to four voices with the rest dropped by a stated rule: the lowest and highest kept).
Known limits: a part's program change after its first is not kept; there is no instrument of ours yet
for the sound effects (programs 120 to 127), most synth effects, several ethnic and pipe instruments and
the hand percussion; a style's level is one number for every piece.

**(b) MIDI files beside MEI (built 2026-11-20).** Standard MIDI Files (format 0 and 1) import as written
pieces: Open a MIDI file (Written music, and the Music files card) reads the file with **midly** (the
Unlicense; the operator, 2026-11-20: "Yes. Let's download it."; the scan of ten readers is
[research/2026-11-20-midi-input](../reference/research/2026-11-20-midi-input/README.md)), writes it as
MEI, reads that back with our own reader, and keeps it in `music/scores/` beside the favourites with a
line in the person's own `index.ron`. Its title, composer, year, source and licence are the person's to
edit; Remove deletes its file after a second click. What cannot be read is refused in words (not MIDI,
timed in film frames, a format 2 file, no notes, more than 16 MB). Lyrics are not kept.

**(c) Where free MIDI comes from.** The finding's section F
([2026-11-20-orchestra-broadcast-rights.md](../reference/findings/2026-11-20-orchestra-broadcast-rights.md))
settles it: a MIDI file of a public-domain piece is free only when its own licence says so. The
Mutopia Project's MIDI files are generated by LilyPond from the same source as each score and carry
that piece's licence (Für Elise: public domain), so they are the first source, read file by file. A
person's hand-sequenced MIDI file can carry rights of its own (in the US the Copyright Office may
register it as a musical work, never as a sound recording; in the UK it may count as a sound
recording), so such files come only under a stated open licence (Wikimedia Commons lists some, each
with its own). Classical Archives' terms forbid redistribution, and IMSLP keeps no MIDI of standard
repertoire: neither is a source. Each limit here is a LAW (copyright in the sequence) or the site's
own terms (a site's rule, which binds whoever downloads from it), and the page says which beside a
file the person cannot have.

**(d) Scene cues (proposed).** A CUE ties a written piece (in a style) to a moment of the game, as
data (`data/music/cues/*.ron`: the moment's id, the piece, the style, whether it plays once or
loops, how it fades in and out): a public-domain waltz while the ship docks, a march at a launch.
The moments are the game's own events (docking, launch, arrival at a station, a jump), the pairings
our own choice; no game's specific pairing or wording is copied. A person can change or turn off
any cue on the Music page (Your music), and "my music" for a place (rung 4) can name a cue. Cues are
cosmetic, local and never networked.

## 16. Keyboard shortcuts

Only while no text box and no other control has the keyboard, no file picker is open, and no modifier is
held (`keys.rs`):

| Key | Does |
|---|---|
| Space | pause or play |
| N or Right, P or Left | the next item, the one before |
| S, R | shuffle; repeat off, all, one |
| U | show or hide Up next |
| L | like the piece playing (a composed one) |
| 1 to 4 | the tabs |
| [ and ] | fewer or more bars in the piano roll |
| F | follow the music |
| / | search Written music |

They are listed under "Keyboard shortcuts" by the page's title. They are not in the app's keyboard
settings yet, which take no page shortcuts.

## 17. A MIDI keyboard (rung 7)

A person plugs in a MIDI keyboard and plays the genre's instruments live over the music, and (later)
records what they play into a sheet. It needs a crate to read the keyboard; the scan,
[research/2026-11-20-midi-input](../reference/research/2026-11-20-midi-input/README.md), recommends
**midir** (MIT licence; it uses each system's own MIDI service: WinMM on Windows, CoreMIDI on macOS,
ALSA on Linux) to read it; midly, already in the app, decodes the notes. **Adopting midir is a crate
download, which needs the operator's yes; nothing is downloaded until he says so.**

## 18. Performance

| Where | Cost |
|---|---|
| Audio thread | the score as it is; while the page is open, the analyser (about 0.007 ms a block); a written piece in a sound style held to 0.25 ms a block and to 1.5 times the piece as written (`STYLE_OVER_WRITTEN`; section 25); the orchestra's per-part placement in rung 3b (to measure) |
| Game thread | the bars in view written down when the piece or the view changes; one rectangle per note in view, and the overview one mark per pixel column per part; the catalogue filters and sorts its rows each frame (four rows today, thousands in rung 4: a sorted order kept in memory tagged by the query and the data); the list, section 28.10 |
| Export | its own thread, faster than real time |
| Disk | the person's own data only: favourites, the list and the history (kilobytes); exports where the person asked |
| Network | none, until rung 5's venues: under 10 bytes a second per venue (section 14); cosmetic audio is local |

In-memory reuse is tagged and behind the reuse switch.

## 19. The web mirror

The website cannot run the Rust engine yet, so it mirrors what it can, from the same data and the same
words (`web/pages/music.html`, `music-app.js`):

- the same four tabs by the same keys, and the shortcuts 1 to 4 and /;
- Now playing says plainly that the desktop app plays the music and why, with the bar's controls drawn
  as our own icons, named and greyed (section 28.11);
- the genre, mood and style cards with the same sentences;
- the Written music list with the same search, sort, filters and details, and each piece's MEI file to
  download;
- the favourites as share codes, and the written pieces opened, kept in the browser
  (`hos_music_favourites`, `hos_music_opened`).

The data reaches it as `data/music/catalogue.json`, written from the RON files by
`node scripts/gen-music-catalogue.js` (a test refuses a stale copy, like the Library's).

Later, **the music crate as WebAssembly**: the web page plays, sees and exports like the app. That it
cannot today is the order we build in, not a law, a patent or a platform rule.

## 20. The rungs

Versions 1 and 2, and what is left of them. Version 3's own rungs are section 28.12. The rungs as
planned, with their tests, are in the record.

| Rung | What it is | State |
|---|---|---|
| Version 1, rung 1 | explore, tune, keep, share, export, see | built 2026-11-13 |
| Rung 1 | the wide layout, the tabs, Like, the piano roll's slider and overview, the cards, the catalogue | built 2026-11-20 |
| Rung 2 | the mixer with Solo and meters, the audition, the history kept, seeking, MEI and MIDI, the shortcuts, MIDI import | built 2026-11-20 |
| Rung 3a | sound styles; tuning, swing and intensity on the page | built 2026-11-21 |
| Rung 3b | the orchestral and chiptune styles; the first ensemble the string quartet, then the full orchestra for the Fifth (the operator, 2026-11-20); the orchestra's stage plot (section 14): ensembles, seatings, rooms and microphone arrays as data; drag the pins, the microphones and the listener; pan, distance, air and reverb per part; layouts saved and shared; Simple and Full modes. Web: the plot and layout codes, without sound | not built |
| Rung 4 | my music for a place; scene cues (section 15a); seed sweeps; the catalogue at thousands | not built (playlists are version 3's rung 2) |
| Rung 5 | in-world venues: a hall or stadium whose stage is a saved layout, its seats taken by NPCs or players, a networked performance syncing only the score and its position (section 14) | not built |
| Rung 6 | broadcasting (section 15): openly licensed recordings as optional downloads with their licences and credits; a live stream from an orchestra that consents, as a partnership; each limit named on the screen by kind | not built |
| Rung 7 | a MIDI keyboard (section 17) | waits for the operator's yes to the crate download |

**Carried from version 1:** the lead sheet on a real staff (published engraving rules); the full
score and printing; the music crate as WebAssembly; editing what the engine made (deferred by the
operator, 2026-11-13).

## 21. Decisions

- **Like on a piece already liked** says Liked and opens Your music with that favourite marked, never
  removing it.
- **The pieces heard are kept across restarts**, in the person's data folder, with a Clear button (the
  operator, 2026-11-20: "Yes").
- **A card's Listen plays 20 seconds**, then what was playing comes back (the operator, 2026-11-20:
  "Agree").
- **The orchestra's first ensemble**: the string quartet (four pins, every part already in
  `parts.ron`), then the symphony orchestra with the Fifth's twelve staves.
- **The midly download**: yes (2026-11-20).
- **The first sound styles**: retro FM and solo piano (2026-11-20).
- **A one-tempo genre's tempo** may move 10% either way.
- Version 3's own questions are section 28.13.

## 22. The engine's half: a tune, a sheet, a favourite

What the page hands to the crate, and what it gets back (`crates/humanity-music/src/`):

- **`tune.rs`**: the `Tune` a `MusicContext` carries: the transposition (every key the piece plays, its
  bridge's included), the tempo (`Tune::tempo_range`), the swing, the intensity, the chosen leads, and
  each role's level, mute and solo. The draws the seed makes are taken whatever the person chose, so a
  tempo change leaves the rest of the piece alone. A muted role's notes never start a voice, and the
  composer composes them all the same.
- **`sheet.rs`**: `transcribe` runs a composer through the score's own loop, so each note is stamped with
  the sample the score starts it on: notes with lengths, chords with their symbols spelled in the key,
  sections, bar lines, the lead picks.
- **`favourite.rs`**: `Favourite`, `SavedTune` (by ids), `Favourites` (saved through a temporary file and
  a rename; an unreadable file set aside as `favourites.unreadable.json`), and share codes in Crockford
  base32.
- **`render.rs`**: `export_favourite` renders and writes as it goes;
  `just music-render x x <seconds> --favourite <code>` goes through the export itself.
- **The analyser** in `score.rs` (ten octave bands and a meter per role) runs only with
  `MusicContext::analyse`.

**The runtime** (`src/engine/music.rs`): `choice_now` is the person's choice from the settings while
`game_chooses` is off, page open or not, else the favourite that is the music for the mood playing. A
change of choice takes over at the next bar line; a chosen piece is never replaced by "A new piece". The
runtime reports what plays, with its data and starting context, in `MusicReadout::playing`.

## 23. The cards' and the catalogue's words

Each genre file names `plain_words` (one plain sentence, by key `music.genre.<id>_plain`; `plain` for a
community genre), each mood file `where_words` (`music.mood.<id>_where`; `where_plain`), and each entry
of `data/music/scores/index.ron` its catalogue details (`era_words`, `year`, `composer_years`,
`key_root`, `key_mode`, `length_s`, `source_url`, `typesetter`, `tempo_words`, `tempo_finding`). Tests
hold every genre and mood to its sentence and every piece's `length_s` to the length its file plays,
within a second. The catalogue's search reads every word typed against title, composer, era, year,
edition, source, typesetter, licence and instruments; composers sort by surname, eras in the order they
came. On a phone each control of the search row sits in a cell of its own (at most 240 points), its label
above it, in a top-aligned row.

## 24. The audition, the history and music files

- **The audition**: `choice_now` plays the card's `MusicChoice` in place of everything for 20 seconds of
  the audio's own clock (`AUDITION_S`), keeping what played (`ReturnTo`: its choice, seed and place, or a
  written piece's bar), which then comes back where it was. The same return serves danger over a written
  piece (section 28.6).
- **The pieces heard** (`history.rs`): `heard.json`, written when a new piece begins or on Clear, read
  once when the music first runs. An unreadable file is set aside, said in words.
- **Music files** (`smf.rs`, `mei_write.rs`, `own.rs`; the page's `files.rs`): a piece as notes in ticks
  (`Notated`, 960 a quarter, so triplets and quintuplets land exactly), from a MIDI file (`read_smf`),
  from a written piece's MEI (`Notated::from_mei`, exact) or from a composed piece's sheet
  (`Notated::from_sheet`: each bar's seconds spread over its beats, so swing lands where it was heard).

## 25. Sound styles: their budget

What a style is, and the three that ship, are section 15a. The gate
(`each_style_stays_within_the_block_budget`) plays the symphony, twelve staves, in each style: at most
0.25 ms a 128-frame block (under a tenth of the 2.67 ms a block lasts), and at most 1.5 times the piece as
written (`STYLE_OVER_WRITTEN`). 1.5 and not less because the ratio between the two engines differs by
processor, not by load: retro FM costs 0.87 times the orchestra on the dev machine and 1.26 times it on
GitHub's Linux runners (BUG-554). The measured table is in the record.

The Sound area on Now playing sets the TUNING (A = 432 Hz or 440 Hz, the same setting as Settings >
Music's), the SWING (the off-beats' place from 50%, straight, to 75% of the beat, or the genre's own) and
the INTENSITY (0 to 100%, or the mood's own; 70% and over plays the action band's mood), beside the key,
the tempo and the lead voices.

## 26. Seekable pieces on the page

The composer half is music.md section 7h; what the piano roll does with it is section 7. "A new piece"
offers 20, 30 and 60 minutes too, because with an arc a long piece has a shape across its length.

## 27. Back to composed music

A written piece is a choice like any other, and it plays in place of composed music until the person
chooses again (BUG-343: once, only Stop cleared it, and a genre card changed nothing heard). The rule now:
**choosing composed music anywhere plays it** (`music::back_to_composed`): a genre or mood card, even the
one already marked chosen; a seed; a piece heard again; an opened favourite or a pasted code; and What
plays' two switches. A change of the mixer is not a choice, since the mixer mixes the written piece too.
Next, with nothing up next, plays the station. An audition is not a choice: it goes back to the written
piece.

## 28. Version 3 (planned 2026-11-21): one list, the transport at the bottom, your choice everywhere

### 28.1 Why, in the operator's words

On 2026-11-21: "I still think we need to work on the music page. The layout isn't quite right. I feel
like we need to do better. Let's start with figuring out all of the elements we need. Like we need the
controls for play, pause, forward, back, etc. We need a playlist of music. We have the premade music and
we have procedural music which are kind of the same but, different." His answers the same day:

- One list: "I think one list would be better."
- The choice holds everywhere: "Yes. We still want danger music breaking in but, generally the music
  should be consistent regardless of which page we're on."
- The transport at the bottom: "Bottom would probably be best for phone users and most consistent
  across all other media players like VLC."
- Icons: "Let's add icons for the buttons too. Like play, fastword, etc."
- **The layout of Now playing:** "What if we have the piano roll at the bottom like it is now, then
  just above that we have a row for that kind of music section. Then instead of having two sections
  that kind of show the same thing we move those volume bars in the mixer next to the actual kind of
  music section so we waste less vertical space on kind of similar elements?"

The orchestrator's call on the icons: drawn by us as vector shapes in theme colours (egui painter
shapes in the app, inline SVG we draw ourselves on the website): no icon licence, no download, no font
glyph (`tests/icon_glyph_lint.rs` fails on glyphs egui draws as boxes).

### 28.2 Three kinds of music, one model

Everything that can play is an **item** (`gui/pages/music/queue.rs` `Item`, saved as JSON with a
`kind` tag):

| Kind | What it is | Fields | Its length |
|---|---|---|---|
| `written` | A score note by note: a shipped piece in `data/music/scores`, or a MIDI file the person imported (ids starting `own_`) | `id` | The file's own (`length_s` in the index, the timeline for an import) |
| `composed` | One composed piece, fixed and reproducible: since the seekable composer (section 26) any bar of it is computed from its seed | `genre`, `mood`, `seed`, `tune` (a `SavedTune`, by ids), `minutes` | `minutes`, set when it is made: the "A new piece" length (the game's options on the Music page), or the endless round (`pieces.ron` `endless_minutes`) when that is Never |
| `station` | A genre and a mood composed without end: a new piece every "A new piece" minutes, like a radio station | `genre`, `mood`, `seed` (the piece playing now), `tune` | None: it plays on, and the page says so |

A composed piece and a station are "kind of the same but different", as the operator put it: the same
rules make both, but a composed piece is ONE piece you can come back to, seek in and keep, and a
station is a stream of them. A written piece and a composed piece behave alike in the list: both end,
both seek, both repeat.

### 28.3 One queue: Up next, the station at the end, and history

`Queue` (`music/queue.json` beside the favourites, the person's own data like the pieces heard,
written through a temporary file and a rename when it changes, never a cache; an unreadable file is
set aside as `queue.unreadable.json` and said in words):

- `now`: the item playing (none before the person has chosen anything);
- `up_next`: the items to play after it, in order, any mix of the three kinds;
- `station`: the station that plays when Up next runs out, sitting at the end of the list like a radio
  (none set: the station of the genre and mood last chosen);
- `history`: the items played, oldest first, at most 50 (Previous walks back through it);
- `shuffle` (on or off), `repeat` (off, one, all) and the shuffle's own seed, so a shuffled order is
  reproducible in a test.

**The rules, the same for every kind:**

- **Next**: the item playing goes into history; the next item of Up next plays (with shuffle on, one
  drawn at random from Up next); with Up next empty, the station plays its next piece. With repeat
  all, an item that finishes goes to the end of Up next, so the list comes round again and the
  station waits.
- **Previous**: the item playing goes back to the front of Up next and the last item of history plays
  again. Always the previous item (no "back to the start after three seconds": the seek bar's start
  does that, so the two buttons never mean two things). A station piece goes into history as the
  composed piece it was, so Previous brings back exactly what was heard.
- **An item ending** (a written piece's last bar played, a composed piece's minutes played): repeat
  one plays it again from its start; otherwise Next. A station piece ending starts the station's next
  piece (a new seed), staying the station.
- **Choosing music anywhere plays it now** (a written piece's Play, a genre or mood card, a seed, a
  favourite opened, a piece heard played again, a pasted share code): the item playing goes into
  history and the choice becomes `now`; Up next is kept. A genre or mood card chooses the STATION of
  that genre and mood (and it becomes the station at the end); a seed, a favourite or a piece heard is
  a COMPOSED piece; a written piece is WRITTEN. This is what "Back to composed music" (section 27)
  becomes: choosing a station or a composed piece, or pressing Next with nothing up next.
- **Add to Up next** on every item wherever it is listed (written pieces, favourites, pieces heard,
  stations, playlists).

How it reaches the music: the item playing is written into the person's settings
(`MusicSettings::written`, `genre`, `mood`, `seed`, `tune`, and `minutes`, the composed piece's length),
which the score reads every frame (section 4). The queue also OBSERVES the settings each frame
(`Queue::observe`), so any control that writes them (the cards, the seed row, the Sound area) is adopted
as "play now" with no second path to keep in step: a new seed is a composed piece, a new genre or mood
with the seed unchanged is a station, a tuning change retunes the item playing. `Queue::tick` moves on
when an item ends, page open or not; nothing ends while the game chooses, while an audition or danger
plays, or before the score plays the item. Next from the game's own music, with no station of the
person's yet, makes the station of what plays, so "skip this piece" gives one like it.

### 28.4 Playlists and Like (rung 2)

A **playlist** is a named list of items of any kind (`music/playlists/<id>.json`: its name, when it
was made, its items). Make one, rename it, add to it from anywhere an item is listed, reorder it, play
it (it replaces Up next) or add it to Up next. **Like** saves the item playing to the **Liked**
playlist, whatever its kind: a written piece too, which waited for playlists (section 6). A composed
piece liked is also a favourite as today (Your music, "my music" for a mood, share codes, exports); a
station liked keeps its genre and mood.

### 28.5 The transport bar, at the bottom

One bar along the bottom of the Music page on every tab, always in view (VLC, phone players and the
operator's choice): left to right on a wide screen,

```
| [|<] ( > ) [>|]  [shuffle] [repeat]  0:42 ======o=================== 4:00  Ode to Joy, written    [heart] [list]  [speaker] ====o== |
```

- **Previous, Play or Pause, Next** (Play/Pause is `MusicSettings::music_on`, Settings' own switch);
- **Shuffle** and **Repeat** (off, all, one: one button that steps through them, its icon and its
  name saying which);
- **the seek bar** with the position and the length (a written or composed piece; a click or a drag
  moves to that bar, through the same seek the piano roll uses); for a station there is no end, and
  the bar says so in words ("A station plays on: a new piece every 4 minutes") in place of a length;
- **what plays, in words**: the item's title (a written piece's title, "Electro swing, seed 4242", a
  station's genre and mood) and its kind, and while the game chooses, that the game chooses;
- **Like**, **Up next** (opens the list above the bar: now playing, Up next with Play now, Up, Down
  and Remove on each, the station at the end, Clear), and **the volume** (the Music Volume Settings >
  Audio keeps; the speaker drawn crossed out at zero).

Every button is an ICON drawn as vector shapes in the theme's colours (`widgets/transport_icons.rs`:
play, pause, previous, next, shuffle, repeat, repeat one, the list, the heart, the speaker), with its
name and what it does in words by key as its hint, and the name as its accessible name (the a11y
walk), so a screen reader hears "Next" and a pointer resting on it reads "Next: plays the next item
in Up next, or the station when Up next is empty." Both apps draw the files of `data/gui/icons/`
(since 2026-12-23; before it each had a drawing of its own), each button with its name.

**The compact bar elsewhere: rung 2.** While music plays, every other app page gets a one-row bar
along its bottom (Previous, Play or Pause, Next, what plays, and a button to the Music page), hidden on
the Music page itself (its own bar is there) and in the 3D world (the world keeps its screen; Escape
opens a page, where the bar shows). It lives in the app's shell, so it comes after rung 1 proves the
bar on the Music page.

### 28.6 Your choice holds everywhere; danger still breaks in

**What plays is one of two things, a switch** (today's What plays radios): **Your music** (the queue:
the item playing, then Up next, then the station) or **Let the game choose** (new pieces of your genre
in the mood of the place and the moment, "my music" for a mood, a new piece every few minutes, places
and a blend, as section 4). Your music plays on every page and in the 3D world alike: opening another
page or walking into the world never changes it, only how loud (Settings > Music's switch for the app
pages, the door duck over the world, a video's duck).

**Danger breaks in, then your music comes back.** When the game's danger intensity enters a band that
names a mood (`data/music/intensity.ron`: tension from 0.35, action from 0.7), the danger music plays
whatever you chose, and when it falls back (with the band's hysteresis) your music returns:

- a composed piece or a station keeps playing its own seed, and the composer itself takes it into the
  danger mood with the stinger and the riser and settles it back after `fall_bars` (music.md section
  7b): the score's intensity is the higher of yours and the game's while the game's is in a danger
  band;
- a written piece cannot be composed into danger, so the danger music takes over at the next bar (a
  composed piece of your genre in the danger mood), and when it ends the written piece comes back at
  the bar it left (the same return the 20-second audition uses, section 24).

### 28.7 The areas (Library, Playlists and History are rung 2)

Four areas, in this order (the tabs' row, keys 1 to 4). Today's tabs are Now playing, Explore, Written
music and Your music; the last three become the areas below.

1. **Now playing.** From the bottom up, the operator's layout: the transport bar at the very bottom;
   the piano roll just above it (as now, with its length slider, overview and follow); one **parts
   row** above the roll that merges the visualizer's part bars and the Mixer, one column per part
   (Pads, Bass, Drone, Choir, Bells, Melody, Drums, Texture), each with its live level bar and its
   fader side by side and Mute and Solo under them, with the beat pulse and the frequency spectrum at
   the row's right end and Reset the mixer in the row; above that, what plays in words (the kind of
   music, the piece in words, the section and chord) with the switch (Your music or Let the game
   choose, the game's options under it) and a compact **Sound** area that folds open: the tuning, the
   swing, the intensity, the key, the tempo, the lead voices and the sound style of written music.
2. **Library.** Everything you can play in one place with ONE search and kind filters (Written,
   Composed, Stations, Imported): the written catalogue with its details, your favourites (composed
   pieces), the stations as genre by mood cards with their 20-second previews, the seed row (a
   composed piece by number), the sound styles, MIDI import, share codes and exports.
3. **Playlists.** Up next in full, the Liked playlist and your own playlists.
4. **History.** The pieces heard (today's list, kept in your data folder) and the queue's history in
   one list, newest first, each with Play again and Add to Up next, and Clear.

**Where each control goes** when rung 2 builds the areas (nothing is lost):

| Today | Then |
|---|---|
| Explore: genre and mood cards, Listen 20 s | Library: stations |
| Explore: sound style cards | Library: styles |
| Explore: seed row | Library: composed by number |
| Explore: pieces heard, Play again, Clear | History |
| Written music: catalogue, details, Play/Stop, style, MEI, MIDI import | Library: written |
| Your music: favourites, Open, Rename, Copy code, Export, Remove, my music, paste a code, Music files | Library: composed and imports |

### 28.8 Layouts

**2560 by 1440** (the operator's screen at 100%, four feet from a 65-inch TV; theme sizes, nothing
smaller than the small size):

```
+--------------------------------------------------------------------------------------------------+
| Music   [Keyboard shortcuts]                                                                      |
| [Now playing] [Explore] [Written music] [Your music]                                              |
+--------------------------------------------------------------------------------------------------+
| Kind of music: composed ... Electro swing in Mothership calm.   (o) Your music  ( ) Let the game  |
| D harmonic minor, AABA, 128 beats a minute; section A, Dm7          [> Sound: tuning, swing ...]  |
+--------------------------------------------------------------------------------------------------+
| Pads  Bass  Drone Choir Bells Melody Drums Texture  [Reset]  | pulse | spectrum 31 63 ... 16k     |
| |#| | |#| | ...  (level bar beside each fader)                |       |                            |
| Mute Mute ...                                                                                     |
| Solo Solo ...                                                                                     |
+--------------------------------------------------------------------------------------------------+
| Piano roll   Show [----o----] 8 bars  [x] Follow     overview ||||||[==window==]||||||||||||      |
| bars ...                                                                                          |
+--------------------------------------------------------------------------------------------------+
| |< (>) >|  shuffle repeat   0:42 =====o================ 4:00  Electro swing, seed 4242   heart list  spk == |
+--------------------------------------------------------------------------------------------------+
```

**A wide window that is not tall enough** (2026-12-25, BUG-759: his screen with the text at 200% is
1280 by 720 points). The roll and the parts row stay docked over the transport bar only while at least
240 points are left above them for the area itself (`music/mod.rs` `docks`, `TAB_LEAST`; the roll
counts 240 more, `ROLL_LEAST`, the parts row `parts::ROW_H`). Where they are not docked, Now playing
holds them at the end of what scrolls, as a phone does, and the other areas have the room to
themselves. The roll is docked only while a piece plays: with none, Now playing says so in one line
and the other areas leave it out (it kept half the page empty). Checked against the code 2026-12-25.

**A phone** (about 412 points wide): one column. The transport bar stays docked at the bottom in rows:
what plays (one line), the seek bar with its times, then the buttons (shuffle, previous, play, next,
repeat, like, Up next), then the volume. The parts row **wraps into two rows of four parts**, each
column a quarter of the width with its level bar and fader side by side and Mute and Solo under them,
and the pulse and spectrum as a strip of their own below. Two rows rather than a sideways scroll: a
scrolled row hides parts (a muted part off the screen is a part you cannot see is muted), and on a
touch screen a sideways scroll fights the faders' upward drags. The roll follows the parts row in the
column; the Sound area is folded until opened.

### 28.9 Words by key

Every word through `data/i18n/en.json`: `music_page.t_*` (the transport's names and hints),
`music_page.q_*` (Up next), `music_page.item_*` (an item's words by kind), `music_page.parts_*` (the parts
row), `music_page.sound_*` (the Sound area), `music_page.key_*` (the shortcuts).

### 28.10 The per-frame budget

Nothing here touches the audio thread except the danger rule, which is one comparison per block in
the context the score already reads. Per frame on the game thread: the queue's observe and ending
check are a few string and number comparisons; the queue file is written only when it changes (a few
kilobytes). The transport bar is about fifteen widgets and some ten shapes an icon; the parts row is
the mixer's eight strips and the visualizer's bands moved together, so it costs what the two did
apart, less one card. Library, Playlists and History draw only the rows on screen (`show_rows`), so a
list of 10,000 items costs what a screenful does; the one search filters the catalogue as the written
list does today.

### 28.11 The website

The website plays no music yet (section 19), so it shows what it can of the page: the same tabs by
the same keys (Now playing first), the same words, and on Now playing the transport bar's controls as
our own inline SVG icons with their `aria-label`s and hints, greyed, with the sentence that the desktop
app plays the music and the browser cannot yet (the order we are building in, not a law, a patent or a
platform rule). When the music crate runs in the browser (WebAssembly, carried from version 1) the bar
works there too.

### 28.12 The rungs of version 3

- **Rung 1 (2026-11-21, section 29):** the item model and one queue (Up next, the station at the end,
  history) kept in the person's data folder; the transport bar at the bottom of every Music tab with
  drawn icons; Next and Previous the same for every kind; shuffle; repeat off, all and one; the seek
  bar for written and composed pieces; the volume; Like and Up next on the bar; Add to Up next on
  written pieces, favourites and pieces heard; your choice holding on every page and in the world,
  danger breaking in and your music coming back (a written piece too); the Now playing tab in the
  operator's layout (the parts row merging the visualizer and the Mixer, the Sound area); the keys S,
  R and U; the website's tab and the bar's icons.
- **Rung 2:** Library (one search, kind filters, stations as cards), Playlists (make, rename, add,
  reorder, play), Like for any kind (the Liked playlist), History (the pieces heard and the queue's
  history as one list), and the compact bar on every other app page.
- **Rung 3:** sharing a playlist (a code of codes; a written piece by its id; an imported file cannot
  travel without its file, said where it happens), dragging to reorder Up next and playlists, a
  crossfade between items as a setting.
- **Rung 4:** the stage plot (section 14) on Now playing for a written piece played by an ensemble;
  scene cues as playlists (section 15a).
- **Rung 5:** the bar playing on the website, with the music crate in the browser.

### 28.13 Questions, and how each was built

As built on the recommendation; none has been answered otherwise.

1. **The compact bar in the 3D world**: not in the world (it keeps its screen for the game; Escape opens
   a page, where the bar shows), on every app page from rung 2.
2. **When Up next runs out with repeat off**: the station plays (the station of the genre and mood last
   chosen when none is set), so the music never stops by itself; a "stop when Up next ends" switch later
   if wanted.
3. **A composed piece's length**: the "A new piece" minutes (4 by default; the endless round of 8 minutes
   when that is Never), kept on the item when it is made.
4. **Previous**: always the previous item, never "back to the start after three seconds"; the seek bar's
   start is the way back to the start.

## 29. Version 3's first rung, and its limits

Sections 28.2, 28.3, 28.5, 28.6 and the Now playing half of 28.7 are built as written there. In the code:
`Item` and `Queue` in `queue.rs`; `danger_now` and `danger_choice` in `src/engine/music.rs` (danger is the
lowest intensity band that names a mood, held with the bands' hysteresis); `TransportIcon` and
`IconButton` in `src/gui/widgets/transport_icons.rs`; the website's buttons take the same files
through `hosIcon` (`web/shared/icons.js`). The seek bar's arrow keys move five seconds while it has the keyboard, and
the speaker silences the Music Volume and brings it back to where it was.

**Known limits, for rung 2:** Like on a written piece waits for playlists (the heart is greyed with the
reason); Up next reorders by Up and Down only (dragging is rung 3); the queue's history and the pieces heard
are two lists until History merges them.
