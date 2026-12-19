# The Music page: listen, explore, written music, your music, the orchestra

> Version 1 written 2026-11-13 (explore, tune, keep, take anywhere, see; its rung 1 built that day).
> **Version 2 written 2026-11-20**, after the operator looked at the page on his 65-inch screen and
> asked for a condensed layout, the whole piece in the piano roll, written music as a searchable
> list, a plainer Explore, a Like button and an orchestra (section 1). The whole feature is planned
> once and built in rungs (CLAUDE.md, "Plan the whole feature, build it in rungs"); section 20 lists
> them. **Version 3 planned 2026-11-21** (section 28), **its rung 1 built the same day** (section 29:
> the one list in `src/gui/pages/music/queue.rs`, the transport bar at the bottom; rung 2 and on are
> not built as of 2026-12-11): one list of written pieces, composed pieces
> and stations, the transport bar at the bottom with drawn icons, your choice holding on every page
> and in the world with danger still breaking in, and Now playing laid out the operator's way.
> The engine it steers is [music.md](music.md) (the live score, genres as data, pieces by seed
> in section 7c, the budget in section 14), the written pieces are [score-player.md](score-player.md),
> and the crate's card is [humanity-music.md](../crates/humanity-music.md).

## 0. In plain words

The game composes its own music while you play: a genre's rules plus a number, the SEED, make a
piece, and a new seed makes a new piece. It also plays WRITTEN music: real scores (Beethoven, Grieg)
kept as files, played on the game's own instruments. The Music page is where a person chooses what
plays, everywhere in the app and the world, until they choose again.

Version 2 lays it out like a music player on a wide screen. Along the top, always in view, a strip
says what plays now and holds the buttons a person reaches for most: pause, the previous and the
next piece, and **Like**, which keeps the piece in your favourites in one click. Below it, five tabs:
**Listen** (what plays, the piano roll and the mixer), **Explore** (a card for each genre and each
mood that says plainly what it is, and the pieces you heard), **Written music** (a list of every
written piece you can search and sort, with where each came from), **Your music** (your favourites,
the music you picked for each mood, share codes and audio files) and, in a later rung, the
**Orchestra** (a stage you lay out by dragging instruments and microphones). On a wide screen the
piano roll stays docked along the bottom on every tab, and a slider says how much of the piece it
shows, from a few bars to the whole thing.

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

What his screenshots showed (2560x1440 on a 65-inch television at about 4 feet): one long scroll
whose panels used the left quarter of the width; Now playing large at the top; the piano roll
("See") at the very bottom; keeping a favourite meant typing a name in a box far down the page;
Explore was rows of radio buttons with genre and mood names and long paragraphs.

His closing question ("What else could we do?") is answered by the proposals marked **(proposed)**
below, each in a rung, each for him to strike.

## 2. What exists (read 2026-11-20)

- **Version 1, rung 1 (built 2026-11-13, section 22):** the page in the Apps group; What plays (let
  the game choose, or the person's choice); Explore (genre, mood and seed as radios and buttons);
  Tune (key, tempo, lead voices, each part's level and mute); Keep (a named favourite, "my music"
  for a mood, share codes, export to WAV); the visualizer; the piano roll of four bars around the
  playhead with chord symbols and section letters.
- **One place chooses (2026-11-14):** the choice lives in the person's settings
  (`MusicSettings`), read by the score, this page and Settings > Music (section 4).
- **Written pieces (score-player.md, 2026-11-20):** `data/music/scores/index.ron` lists four MEI
  files (Ode to Joy, Für Elise, In the Hall of the Mountain King, the first movement of Beethoven's
  Fifth), each with its edition, its source, its licence and a credit; the page lists them with Play
  and Stop, and the piano roll draws the one playing from its own timeline.
- **The data the page reads:** genres (`data/music/genres/*.ron`, eight files, each with a name and
  an "about" sentence by key), moods (`data/music/moods/*.ron`, six files, a name by key),
  "A new piece" choices (`data/music/pieces.ron`).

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
  runs"). Favourites, saved stage layouts and (rung 2) the history are the person's data, like a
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

`GuiPage::Music` (page id `music`), in the Apps group of the navigation; its web mirror is `/music`.

**The Music page is THE place that chooses what plays (2026-11-14).** The operator: "When I go to the
settings it plays one music and when I go to the music page it goes to another. We should have one
place ideally or at least have the synced so users don't get different music on different pages."
The choice is one state in the person's settings (config.json's `music` object,
`humanity_music::MusicSettings`: `genre`, `game_chooses`, `mood`, `seed`, `tune`, `written`), read
by the score, by this page and by Settings > Music, and it keeps playing after the page is left.
**Let the game choose** (the default) plays new pieces of the person's genre in the mood of the
place and the moment, a mood's "my music" where one is picked, a new piece every "A new piece"
minutes; **Play my choice** plays the genre, mood, seed and tuning chosen here. Choosing a mood, a
seed, any change of tuning, opening a favourite or pasting a code picks the person's choice by
itself. Settings > Music keeps only how the music sounds and says, in the same words as this page,
what plays now (`music::now_playing_words`, one function for both). There is one genre control in
the app, on this page (`there_is_one_genre_control_and_no_settings_page_draws_one`).

## 5. The layout (version 2)

```
+--------------------------------------------------------------------------------------------+
| Music                                                                                      |
| [Pause] [<< Previous] [Next >>]  Now playing: Electro swing, seed 4242, your choice ...    |
|                                  [Electro swing] [Mothership calm] [seed 4242]   [ Like ]  |
| [Listen] [Explore] [Written music] [Your music] [Orchestra (later)]                        |
+------------------------------------------+-------------------------------------------------+
| What plays           | the piece in words, the visualizer                                  |
| Tune: key, tempo,    |                                                                     |
| lead voices, parts   |                                                                     |
+------------------------------------------+-------------------------------------------------+
| Piano roll   Show: [-----o---------] 16 bars   [x] Follow the music                         |
| overview: |||||||[====window====]||||||||||||||||||||||||||||||||||||||||||||||||||||||     |
| the bars in the window, chord symbols, section letters, bar numbers, the playhead          |
+--------------------------------------------------------------------------------------------+
```

- **The Now playing strip** (always visible, section 6) sits under the title.
- **The tabs** sit under the strip, each a page of the page. The tab chosen is kept in memory for
  the session (a tab is not a choice worth a file).
- **Wide** (the page at least 1100 points wide, the operator's 2560 at 100% scaling): the tab's
  content in columns (Listen: the controls in a column about a third of the width, the piece in
  words and the visualizer beside them; Written music: the list and its detail panel side by side),
  and the piano roll docked along the bottom on every tab, about a quarter of the height (a person
  exploring sees the notes of what they just chose).
- **Narrow** (a small window, the phone with `HUMANITY_PHONE_PREVIEW=1`, about 412 points): one
  column; the tabs wrap; the strip wraps its buttons onto two lines; the piano roll moves into the
  Listen tab, below the visualizer.
- Sizes are for a reader at 4 feet from a 65-inch screen at 2560x1440: the theme's body size, no
  smaller text than the theme's small size, buttons at the theme's control height.

## 6. The Now playing strip and Like

From left to right: **Pause / Play** (the music on or off everywhere: `MusicSettings::music_on`,
the same switch as Settings > Music's), **Previous** and **Next** (for a composed piece the seed
before and after; for a written piece the one before and after it in the Written music list as
sorted and filtered), the sentence that says what plays and who chose it (`now_playing_words`), then
chips for the genre, the mood and the seed (each opens its tab), and **Like**.

**Like** keeps the piece shown, with every change made to it (key, tempo, lead voices, each part's
level, mute and solo), as a favourite, in one click. Its name is made for you ("Electro swing,
seed 4242", words by key) and can be changed later on Your music, where the list shows a Rename
button. Nothing leaves the computer: it is the same `music/favourites.json` the Keep button wrote.
When the piece shown is already a favourite (same genre, mood, seed and tuning), the button says
**Liked**; clicking it opens Your music with that favourite marked, never removing it (an unlike
by accident would lose a name the person gave it). For a written piece the strip shows Like greyed,
with the hint that written pieces join favourites with playlists (rung 4).

## 7. The piano roll (version 2)

- **How much it shows:** a slider from 2 bars to the whole piece (2, 4, 8, 16, 32, 64 ... all), the
  number of bars written beside it. The bars shown carry their numbers (bar 1 is the first), so a
  person can say "listen at bar 40".
- **The overview:** a thin strip above the bars drawing the whole piece at once (each part's notes as
  marks in its colour, the section letters along it), the bars shown marked as a window, the playhead
  as a line. Clicking or dragging on the overview moves the window (and turns following off).
- **Follow the music:** on (the default), the window keeps the playhead in its first quarter, as
  version 1 did; off, it stays where the person put it.
- **Section letters and chord symbols** stay above the bars, as in version 1.
- **The whole piece:** a written piece is its file, drawn whole from its timeline. A composed piece
  is computed from its seed (the composer run dry, deterministic, music.md section 7c): a piece with
  a set length ("A new piece" every 4 minutes: the length is the time until the next piece, as the
  score reports it) is transcribed to its end and drawn whole; an endless piece (**Never**, or the
  person's own choice, which "A new piece" never replaces) shows a window: the transcription reaches
  40 seconds past the playhead, made again further on as the playhead nears its end, up to 20
  minutes, and the overview says it is the part written so far.
- **Clicking a bar seeks there** for a written piece (rung 2: the written player gains a seek to a
  bar line, sent through `MusicChoice` like a choice; a composed piece cannot be sought into the
  middle without composing the bars before it, which the score does in under a second for minutes of
  music, so rung 3 offers it for composed pieces too).
- **Cost:** the dry run composes minutes of music in tens of milliseconds, once per piece (made again
  every frame with "turn off all reuse" off); drawing is one rectangle per note in view, and the
  overview at most one mark per pixel column per part (a 20-minute piece at 2000 pixels is 16,000
  marks at most, merged per column).

## 8. The mixer (rung 2)

The Tune card's part levels become **strips**, one per part (pads, bass, drone, choir, bells, melody,
drums, texture; the roles from `tune::ROLE_IDS`): the part's colour and name, a level fader (-24 to
+6 dB), **Mute**, **Solo** (the `Tune::solo` bits the engine already obeys: with any part soloed only
the soloed parts sound), and a level meter fed by the score's role meters (`MusicStatus::roles`,
measured on the audio thread only while the page is open). A part the genre does not play is
greyed with the reason. Strips are compact (a column 64 points wide each on a wide screen; a row
each on a narrow one).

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
- **The seed**: Previous, Next, Random and a box to type one, as in version 1.
- **The pieces you heard**: a list of the last 50 pieces that played this session (genre, mood,
  seed, a written piece's title, how long ago), newest first, each with Play (make it the choice
  again) and Like. Rung 1 keeps it in memory (gone when the app closes); rung 2 keeps it in the
  person's data folder beside the favourites, with a Clear button.
- **An audition** (rung 2, proposed): a card's Listen plays 20 seconds of that genre or mood, then
  what played before comes back, without changing the person's choice.
- **Seed sweeps** (rung 4): play 20 seconds of each seed in a range, Like the good ones as they pass.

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
Rung 4 lists an MEI file dropped in without an entry from its own header (`titleStmt`), played on
the piano part until an entry names its instruments, and keeps the list quick at thousands of pieces
(rows drawn only where they are on screen; the search over words held in memory, rebuilt when the
data is read again).

## 11. Your music

The favourites (each with its name, genre, mood and seed; **Open**, **Rename**, **Copy code**,
**Export**, **Remove**), "my music" for each mood, a pasted share code, and where exports go:
version 1's Keep, with the name box gone (Like names a favourite for you; Rename changes it).
Rung 4 adds playlists of favourites and written pieces (in order or shuffled, each for "A new
piece" minutes) and my music for a place (a room, a zone).

## 12. Take it anywhere

- **Audio** (built): a favourite as a WAV file of 1 to 60 minutes, rendered on its own thread
  (version 1, section 22). Compressed formats wait for a written scan of the encoders with their
  licences quoted.
- **MEI and MIDI** (rung 2): a composed piece written out as MEI 5.1 (the open format the written
  pieces already use: our own writer beside the crate's reader, so MuseScore, Verovio and other
  open tools open it) and as a standard MIDI file (each part a track, the tempo, the key signature,
  the section letters as markers and the chord symbols as text events; the file format is a short
  published specification, so our own writer, no crate). Both are written from the same sheet the
  piano roll draws, so the file holds the notes the person saw.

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

**(a) Sound styles: any written piece, played in a chosen style.** A STYLE is data
(`data/music/styles/*.ron`, infinite-of-X): for each part a score names (its staff's part id, or a
MIDI program number for a MIDI file), the instrument of ours that plays it, with its level, pan and
effects (reverb, a low-pass, the drive), and the room. The person picks a style on a written piece's
details or for all written music; the piece keeps its notes, only its sound changes. Styles to ship
first:

- **Retro FM synth**: the early-90s sound-card sound, made from our own synthesis (the engine's
  two-operator FM voice, music.md section 6a, with short envelopes and little reverb), with no
  recorded sample of any old card copied.
- **General-MIDI-like palette**: one of our instruments for each of the 128 General MIDI program
  numbers' families (pianos, organs, strings, brass, reeds, synth leads, percussion on channel 10),
  so any MIDI file plays sensibly; the table is data, each row naming the instrument it uses.
- **Orchestral**: the recorded parts (strings, winds, brass, timpani) where installed, their
  synthesised voices otherwise, on the orchestra's stage when rung 3 lands (section 14).
- **Piano solo**: every part on the piano part (a reduction played as written, not re-voiced).
- **Chiptune**: square and triangle waves and a noise channel from our oscillators, the parts
  limited to four voices with the rest dropped by a stated rule (the lowest and highest kept).

A style is chosen like a genre (a card each on Explore with its one plain sentence, words by key),
saved with a favourite of a written piece (rung 4's playlists), and costs what the instruments it
names cost (no new audio path: it is the score player's staff-to-instrument map, made data).

**(b) MIDI files beside MEI.** Standard MIDI Files (format 0 and 1: tempo, time and key signatures,
track names, program changes, notes with velocities) import as written pieces: a `.mid` file and an
index line, played through a style's General-MIDI table. The scan,
[research/2026-11-20-midi-input](../reference/research/2026-11-20-midi-input/README.md) (section
"Reading MIDI files"), compares ten reader crates with their licences quoted and recommends
**midly** (released into the public domain under the Unlicense; pure Rust, no other crate, reads
damaged files the others fail on), the same crate it recommends for a MIDI keyboard, so one
approved download covers both; writing our own small reader is the fallback if the operator
declines. **Either is the operator's call: adopting midly is a crate download, which needs his yes;
nothing is downloaded until he says so.** Export of a composed piece as MIDI (section 12) is our
own writer either way.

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

## 16. Keyboard shortcuts (rung 2)

Only while no text box has the keyboard: **Space** pause or play, **Left / Right** the previous or
next piece, **L** like, **1 to 5** the tabs, **[ / ]** fewer or more bars in the piano roll, **F**
follow the music, **/** the Written music search. Listed in a hint beside the strip, and in the app's
keyboard settings once those take page shortcuts.

## 17. A MIDI keyboard (rung 7)

A person plugs in a MIDI keyboard and plays the genre's instruments live over the music, and (later)
records what they play into a sheet. It needs a crate to read the keyboard; the scan,
[research/2026-11-20-midi-input](../reference/research/2026-11-20-midi-input/README.md), recommends
**midir** (MIT licence; it uses each system's own MIDI service: WinMM on Windows, CoreMIDI on macOS,
ALSA on Linux) to read it and **midly** (the Unlicense) to decode the notes. **Adopting it is a crate
download, which needs the operator's yes; nothing is downloaded until he says so.**

## 18. Performance

| Where | Cost | Basis |
|---|---|---|
| Audio thread | the score as it is; with the page open, the analyser (about 0.007 ms a block, measured 2026-11-13); the orchestra's per-part placement in rung 3b (to measure); a written piece in a sound style (rung 3a, section 25: the symphony's densest stretch about 0.10 ms a block as written at the machine's quiet speed, retro FM and solo piano under it; held to 0.25 ms) | the analyser runs only while the page is open; a style is applied on the build thread, the audio thread only reads a drum key's table |
| Game thread | the dry composer run once per piece (tens of milliseconds for minutes of music); the roll draws one rectangle per note in view and the overview one mark per pixel column per part; the catalogue filters and sorts its rows each frame (four rows today, thousands in rung 4: a sorted order kept in memory tagged by the query and the data) | in-memory reuse tagged and behind the reuse switch |
| Export | its own thread, faster than real time | music.md's offline renderer |
| Disk | favourites and stage layouts (kilobytes); exports where the person asked | the person's own data only |
| Network | none, until rung 5's venues: under 10 bytes a second per venue (section 14) | cosmetic audio is local |

## 19. The web mirror

The website cannot run the Rust engine yet, so it mirrors what it can, rung by rung, from the same
data and the same words:

- **Rung 1:** the same tabs (Explore, Written music, Your music; Listen says plainly that the desktop
  app plays the music and why); the genre and mood cards with the same sentences; the Written music
  list with the same search, sort, filters and detail; the favourites kept as share codes in the
  browser. The data reaches the website as `data/music/catalogue.json`, written from the RON files
  by `node scripts/gen-music-catalogue.js` (a test refuses a stale copy, like the Library's).
- **Rung 2 on:** each native rung's web half where it needs no engine (the orchestra's plot and
  layouts as share codes in rung 3).
- **The music crate as WebAssembly** (version 1's rung 5): the web page plays, sees and exports like
  the app. That it cannot today is the order we build in, not a law, a patent or a platform rule.

## 20. The rungs

**Rung 1 (version 2; built 2026-11-20, section 23).** The condensed wide layout: the Now playing
strip (pause, previous, next, the chips, Like in one click with a name made for you), the tabs
(Listen, Explore, Written music, Your music), the docked piano roll on a wide screen, usable at
phone width. The piano roll's length slider (2 bars to the whole piece), the overview with the
window marked, follow the music, bar numbers, the whole piece for written music and for composed
pieces of a set length. Explore's cards with one plain sentence each (genre `plain_words`, mood
`where_words`, by key) and the pieces heard this session. Written music as a searchable, sortable,
filterable list with a detail panel, from the index's new fields. Rename on Your music. The web
mirror: tabs, cards, the catalogue, the favourites. Tests: Like saves the playing piece and its
changes in one click; the slider changes how many bars are drawn (counted from what is drawn); the
overview's window matches the bars drawn; the written list filters and sorts by composer, era and
search text from data; every genre file gets a card with its sentence, and a new genre file a card
with no code change; the website's tabs, cards and catalogue. Budget: no audio-thread change; the
roll's whole-piece transcription once per piece.

**Rung 2 (built 2026-11-20, section 24; swing, intensity and A = 432/440 on the page built with rung
3a, 2026-11-21, section 25).** The mixer strips with Solo and meters (section 8); the audition (proposed); the history
kept in the person's data folder; clicking a bar seeks in a written piece; MEI and MIDI export
(section 12); keyboard shortcuts (section 16); swing and intensity on the page; A = 432/440 shown on
the page. Web: the history kept in the browser; the shortcuts.

**Rung 2 also, after the operator's yes for the midly download (section 15a; "Yes. Let's download it.",
2026-11-20; built, section 24, each part on the piano until rung 3's styles):** MIDI files read as
written pieces, played through the General-MIDI-like style. Without that yes, our own small reader
instead.

**Rung 3a (built 2026-11-21, section 25).** Sound styles as data (section 15a): retro FM, piano solo
and the General-MIDI-like table for imported files, chosen per written piece or for all of them; rung
2's swing, intensity and tuning on the page. **Rung 3b.** The orchestral and chiptune styles; the
first ensemble the string quartet, then the full orchestra for the Fifth (the operator, 2026-11-20);
the orchestra's stage plot (section 14): ensembles, seatings, rooms and microphone arrays
as data; drag the pins, the microphones and the listener; pan, distance, air and reverb per part;
layouts saved and shared; Simple and Full modes. Measured against the block budget. Web: the plot
and layout codes, without sound.

**Rung 4.** Playlists of favourites and written pieces; my music for a place; scene cues (section
15a); seed sweeps; the catalogue at thousands (drop-in MEI files listed from their headers, rows drawn only on screen).

**Rung 5.** In-world venues: a hall or stadium whose stage is a saved layout, its seats taken by
NPCs or players, a networked performance syncing only the score and its position (section 14).

**Rung 6.** Broadcasting (section 15): openly licensed recordings as optional downloads with their
licences and credits; a live stream from an orchestra that consents, as a partnership; each limit
named on the screen by kind.

**Rung 7.** A MIDI keyboard (section 17), after the operator's yes for the crate download.

**Carried from version 1:** the lead sheet on a real staff (published engraving rules); the full
score and printing; the music crate as WebAssembly; editing what the engine made (deferred by the
operator, 2026-11-13).

## 21. Questions for the operator, each with a recommendation

1. **Like on a piece already liked.** Recommendation: it says Liked and opens Your music with that
   favourite marked, never removing it (an accidental unlike would lose a name you gave it).
2. **The pieces-heard history across runs.** Recommendation: kept in your data folder from rung 2,
   with a Clear button, since it is your own listening; this session only until then.
3. **The audition (proposed).** Recommendation: a card's Listen plays 20 seconds then returns to
   what played, so exploring never changes your choice until you choose.
4. **The orchestra's first ensemble.** Recommendation: the string quartet first (four pins, every
   part already in `parts.ron`), then the symphony orchestra with the Fifth's twelve staves.
5. **The midly download** (section 15a): one crate, public domain, pure Rust, for MIDI files and a
   MIDI keyboard both. Recommendation: yes; without it we write our own small file reader and the
   keyboard waits.
6. **The first sound styles.** Recommendation: retro FM synth and piano solo first (they need no
   recordings), then the General-MIDI-like table with MIDI files. Answered 2026-11-20: retro FM and
   solo piano first; built with the General-MIDI-like table in rung 3a (section 25).
7. **Version 1's questions** (the tempo range of a one-tempo genre, where exports go) stand as
   answered by default: 10% either way, and `Music\HumanityOS\` in your home folder.

## 22. As built: version 1, rung 1 (2026-11-13)

**The engine's half** (`crates/humanity-music`):
- `tune.rs`: the `Tune` a `MusicContext` carries (and the composer's `Steer`). The composer reads
  the transposition (every key the piece plays, its bridge's included), the tempo (`Tune::tempo_for`,
  inside `Tune::tempo_range`: the genre's range, or 10% either way of a one-tempo genre), the swing
  and the chosen lead entries when it plans a phrase; the draws the seed makes are taken whatever the
  person chose, so a tempo change leaves the rest of the piece alone. The score's sink applies each
  role's gain (level, mute, solo) as notes reach the voices: a muted role's notes never start a
  voice, and the composer composes them all the same.
- `sheet.rs`: `transcribe` runs a `Composer` through the score's own loop (128-frame blocks, chunks
  of at most 64 samples cut at each decision), so each note is stamped with the sample the score
  starts it on: notes with lengths, chords (the `Event::Chord` now carries its root) and their
  symbols (`chord_symbol`, spelled in the key: `key_uses_flats`), sections with key, mode and tempo,
  bar lines, the lead picks (`Composer::lead_picks`), and an FNV hash of every note-on and note-off
  with its sample. `Sheet::bar_notes` is the piano roll's bar.
- `favourite.rs`: `Favourite`, `SavedTune` (by ids), `Favourites` (load; save through a `.tmp` and a
  rename; an unreadable file moved aside to `favourites.unreadable.json`), `explore_intensity`, and
  share codes: the seed as a seven-bits-a-byte number, the tuning, the genre, mood and name (24 bytes
  at most), a 16-bit checksum, Crockford base32. About 90 characters for a favourite with a short
  name and no changes, about 120 with every part of the tuning changed.
- `render.rs`: `export_favourite` renders and writes as it goes (an hour would be 1.4 GB held in
  memory) through `WavWriter`; the test holds it byte for byte to the buffered `write_wav` path that
  `just music-render` takes, and `just music-render x x <seconds> --favourite <code>` renders a
  favourite through the export itself.
- `score.rs`: the analyser (ten octave band-pass filters on the output and a meter per role) runs
  only with `MusicContext::analyse`; the status carries the beat position. Measured: about 0.007 ms
  a block, under the run-to-run noise (`the_pages_analyser_is_within_the_budget`).

**The runtime** (`src/engine/music.rs`): `choice_now` is the person's choice from the settings
(`music::chosen`, while `game_chooses` is off; since 2026-11-14 it plays whether the page is open or
not, section 4), else the favourite that is the music for `mood_now`. A change of choice
(`Take::Choice`) takes over at the next bar line; a chosen piece is never replaced by "A new piece".
The runtime keeps a copy of the playing score's `Resolved` and its starting context and reports them
in `MusicReadout::playing`. The page's export runs on a `music-export` thread.

**Known limits:** with "turn off all reuse" off the runtime rebuilds the score every phrase and
resumes it mid-piece; the resumed composer is not the one that started, so the piano roll (written
from the start) can drift from what is heard until the piece changes. Solo, swing and the intensity
are in the `Tune` and the share code but have no control on the page yet (rung 2).

## 23. As built: version 2, rung 1 (2026-11-20)

**The data** (infinite-of-X): each genre file names `plain_words` (one plain sentence, by key
`music.genre.<id>_plain`; `plain` for a community genre), each mood file `where_words`
(`music.mood.<id>_where`; `where_plain`), and each entry of `data/music/scores/index.ron` its
catalogue details (`era_words`, `year`, `composer_years`, `key_root`, `key_mode`, `length_s`,
`source_url`, `typesetter`, `tempo_words`, `tempo_finding`). The crate's tests hold every genre and
mood to its sentence and every piece's `length_s` to the length its file plays, within a second
(`every_written_piece_carries_its_catalogue_details`).

**The page** (`src/gui/pages/music/`): `mod.rs` lays it out (the `Tab`s, `WIDE_POINTS` = 1100: wide,
the Listen columns and the roll docked along the bottom; narrow, one column with the roll in
Listen); `strip.rs` is the Now playing strip (`like`, `liked_favourite`, `already_liked`); `roll.rs`
the piano roll (`length_steps`, `bars_shown`, `first_bar`, the overview, the bars with their numbers;
notes merged per two-pixel column past 3,000 in view); `explore.rs` the cards (`genre_cards`,
`mood_where`) and the pieces heard (`Heard`, `note_heard`, at most 50, noted every frame by
`engine/music.rs`, page open or not); `written.rs` the catalogue (`catalogue`: every word typed
against title, composer, era, year, edition, source, typesetter, licence and instruments; composers
by surname; eras in the order they came; the details panel with the source link). `view.rs` keeps
the piece in words, the visualizer and `ensure_sheet`, which now writes a composed piece of a set
length down to its end (the score's `next_piece_s` says how long is left). Your music lost the name
box (Like names a favourite) and gained Rename.

**The website** (`web/pages/music.html`, `music-app.js`): the same four tabs by the same keys, the
cards and the Written music list from `data/music/catalogue.json` (`scripts/gen-music-catalogue.js`
writes it from the RON through `scripts/lib/ron-read.js`), the favourites as before.

**Tests:** `tests_v2.rs` (`like_keeps_the_playing_piece_and_its_changes_in_one_click`,
`the_length_slider_changes_how_many_bars_are_drawn`, `the_overview_window_matches_the_visible_bars`,
`the_written_list_filters_and_sorts_from_data`, `every_genre_and_mood_file_gets_a_card_with_its_sentence`,
`the_pieces_heard_list_each_piece_once_newest_first`), each counting what the page drew; the version
1 tests moved to the tabs; `scripts/tests/music-web.test.js` for the website (the catalogue is
current, the same search, sort and cards, the tabs by the app's keys).

**Known limits, for rung 2:** a composed piece's whole length is the time until the next piece as
the score reports it, so its last bar can fall a beat short of where the next piece takes over; the
history lasts the session; Like on a written piece waits for playlists.

## 24. As built: version 2, rung 2 (2026-11-20)

The operator's answers of 2026-11-20: midly "Yes. Let's download it." (0.5.3, the Unlicense, without its
`parallel` feature, so no other crate came with it); the pieces heard across restarts "Yes" (in his
data folder, with Clear); a card's Listen "Agree" (20 seconds, then back to what was playing).

(2026-12-11: `mixer.rs` was removed by version 3 rung 1 on 2026-11-21; its faders, Mute and Solo
now sit in the parts row, `src/gui/pages/music/parts.rs`, section 29.)

**The mixer** (`src/gui/pages/music/mixer.rs` (removed in v3 rung 1), on Listen beside Tune, which keeps the key, the tempo
and the lead voices): a strip per part, side by side on a wide page (each `STRIP_W` = 64 points, a
vertical fader named for its part, the meter beside it, Mute and Solo), a row each on a narrow one.
**The meters** are the sound each part makes: `VoicePool` (crate `voice.rs`) squares and sums each
voice's dry samples by part as they are written into the mix while the page is open (`set_metering`),
and `ScoreEngine::analyse` turns them into an RMS a part, quick up and falling over a third of a
second; `score::meter_fraction` puts it on a -60 to 0 dB meter. **Solo** was in the engine since rung 1
(`Tune::solo`), but a genre's drum machine and build rolls (role 255) and its risers, stingers and
swells (254) were in no part, so soloing the bass left electro swing's drums playing (found by the
meter test's first run); `tune::part_of` now puts 255 in the drums and 254 in the texture, for the
gains, the meters and the exports. A written piece hears the mixer too (`written_choice` carries the
levels, mutes and solos; the composing half stays the composer's).

**The audition** (`explore.rs` `listen_row` under each card; `engine/music.rs`): Listen asks for a
`MusicChoice` (the card's genre in the mood shown, or the genre shown in the card's mood, the seed
shown), which `choice_now` plays in place of everything while it lasts. When it takes over, the
runtime keeps what played (`ReturnTo`: its choice, seed and phrase, or a written piece's bar); its
clock is the audio it has played (the score's own seconds), and at `AUDITION_S` = 20 the readout says
`audition_done`, the frame ends it, and the piece before comes back with its seed, carried on from
where it was (`ScoreEngine::resume`, or the written player's `seek_bar`). Stop ends it early.

**The pieces heard** (`history.rs`): `music/heard.json` beside the favourites, written when a new
piece begins or on Clear (through a temporary file), read once when the music first runs; each entry
keeps its tuning as the favourites do (`SavedTune`) and when it began in seconds since 1970, so "how
long ago" survives a restart. An unreadable file is set aside, said in words.

**The seek** (`roll.rs`): a click on a bar of the roll, or on the overview, while a written piece plays
raises `MusicPage::seek` (a number and the bar); the engine sends both in the score's context
(`MusicContext::seek`, `seek_bar`), and `ScoreEngine::set_context` moves the written player to that
bar's start and lets the sounding notes go, once per number. A drag on the overview still only moves
the window; a composed piece cannot be sought yet (rung 3).

**Music files** (crate `smf.rs`, `mei_write.rs`, `own.rs`; page `files.rs`): a piece as notes in
ticks (`Notated`, 960 a quarter: triplets and quintuplets land exactly), from a MIDI file
(`read_smf`), from a written piece's MEI as read (`Notated::from_mei`: exact; a pickup bar is its own
short meter so the bar lines land where they were written) or from a composed piece's sheet
(`Notated::from_sheet`: each bar's seconds spread over its beats, so swing lands where it was heard).
Out to MIDI through midly (`write_smf`: format 1, a conductor track with tempo, meter, key, markers and
chord text, then a track a part); out to MEI by our own writer (`write_mei`: bars from the meters,
overlapping notes in further layers, chords, each beat written straight or as a triplet when its notes
sit on the triplet grid, ties over beats and bar lines, accidentals by a musician's rules plus
`accid.ges` on every note, `vel`, tempo marks). Your music's **Music files** card saves the piece
playing (a written piece's MEI is its own file, copied exactly; a composed piece is written down for its
set length, else the audio export's length) to a name and a folder the person picks (the in-app folder
picker); a written piece's details save it too. **MIDI import**: Open a MIDI file (Written music, and
the Music files card) reads it, notates it as MEI and reads that back with our reader before keeping
it in `music/scores/` beside the favourites (its MEI file and a line in the person's own
`index.ron`, the shipped index's shape: `load_written` looks there for an id the shipped index lacks);
its parts get roles by pitch (the highest the melody, the lowest the bass, a drum track the drums) and
play on the piano part (a drum track on one drum) until rung 3's styles; its details (title, composer,
year, where it came from, licence) are the person's to edit, and Remove deletes its file after a second
click. What it cannot read it refuses in words (not MIDI, timed in film frames, a format 2 file, no
notes, more than 16 MB).

**Keyboard shortcuts** (`keys.rs`): section 16's keys, taken only when no widget has the keyboard
(`wants_keyboard_input`: a text box, or a control reached with Tab) and no file picker is open, and
only with no modifier held; listed in "Keyboard shortcuts" under the strip.

**The website**: the shortcuts 1 to 4 and / (never while typing, never with a modifier), the written
pieces opened kept in the browser (`hos_music_opened`, newest first, with Clear: the app's pieces heard,
since the website plays nothing), and each written piece's MEI file to download (the catalogue now
names each `file`), with a sentence saying MIDI files are saved from the app and why.

**Tests:** the crate's `tests_rung2.rs` (`the_meters_follow_each_parts_real_level`,
`solo_silences_the_other_parts_in_the_rendered_audio`, `a_seek_moves_the_written_piece_to_the_bar`,
`export_then_import_round_trips_a_written_pieces_notes` (exact, Ode to Joy and Für Elise),
`a_composed_piece_exports_as_midi_and_mei_with_its_notes`, `a_malformed_midi_file_is_refused_in_words`,
`an_imported_piece_is_kept_in_the_persons_folder_and_read_from_there`); the page's `tests_rung2.rs`
(the mixer's Solo heard in the rendered score, the pieces heard across a restart and Clear, a click on
bar 6 seeking to it on the score's clock, a malformed file refused on the page, the shortcuts held back
while typing); the runtime's `an_audition_plays_20_seconds_then_the_piece_before_comes_back`; the web's
three in `music-web.test.js`. Each was seen red, recorded in its comment.

**Known limits, for rung 3:** a composed piece cannot be sought; every imported part plays on the piano
(the General-MIDI-like style is rung 3); swing, intensity and A = 432/440 on the page wait; a MIDI file's
lyrics and program changes after the first are not kept; the meters measure each part's dry sound
(the shared reverb is in no part).

## 25. As built: version 2, rung 3a (2026-11-21): sound styles

The operator's answers of 2026-11-20: the first sound styles are RETRO FM and SOLO PIANO (question 6);
his question "Is there a genre like mode for playing any music piece in midi like the original Elite
Frontier 2 game plays music" is answered by the style itself: any written or imported piece played
through one palette of our own instruments. That game is his reference for the feel only; nothing of
it is named in the product, sampled or copied. The ensembles and the stage plot are rung 3b (section
14), not built here.

**Styles as data** (`data/music/styles/*.ron`, crate `style.rs`, read with the library, so a new file
is a new choice and a new Explore card with no code change). A style says what plays each staff: an
imported file's staff by its General MIDI program (`programs`, ranges 0 to 127 as a file counts them)
and a drum track key by key (`drums`, the General MIDI drum map on channel 10); any other staff by its
part (`parts`), else its role (`roles`), else `default` (none: the staff's own instruments). Each target
names a synthesised instrument and, optionally, a part of `parts.ron` whose best installed recording
plays it, with a level and a pan. A program or drum key no row names plays on `program_default` or
`drum_default` and is returned as a `StyleNote`, which the piece's details put in words ("Part 3
(Melody) asks for program 124, Bird tweet, which has no instrument of ours yet, so it plays on the
Piano."); a style with no drum rows leaves a drum track out and says so. The import now keeps each
part's program and whether it played on channel 10 (`StaffSpec::program`, `drums`).

**Where it is applied:** on the music's build thread (`engine/music.rs` `styled`), after the piece is
read and BEFORE the parts are attached, so a style's recorded parts are attached like any staff's; the
audio thread only reads a drum key's instrument from a 128-entry table made beforehand
(`WrittenPlayer::set_drums`). The choice is `MusicChoice::style`; a change rebuilds the piece. The
readout names the style playing and its notes (`written_style`, `style_notes`).

**Chosen:** for all written music (`MusicSettings::style`: the Written music tab's chooser and a card
each on Explore, "As written" first) or for one piece (`styles`, by piece id, from its details, which
also list each part and what plays it). A piece's own choice comes first; `as_written` keeps its own
instruments under a style chosen for all. An imported file with no choice plays BY INSTRUMENT NUMBER
(the General-MIDI-like style, `style::IMPORTED_STYLE`): its "as written" is the instruments it asks for.

**Retro FM** (`fm_ops.rs`, `InstrumentKind::FmOps`; fourteen instruments `retro_fm_*`): Chowning's
frequency modulation (1973) with up to four operators wired as data (each names the earlier operators
that modulate it, and whether it is heard), each with its frequency ratio and detune, its level (a
carrier's amplitude, a modulator's index in radians), its own envelope, one of four waveforms (the sine,
the half sine, the rectified sine and the pulsed quarter sine that the early-1990s sound cards' FM chips
cut from it), key scaling (dB an octave above middle C, by note number) and velocity sensitivity; the
first operator's feedback on itself (the mean of its last two samples, stable; pushed past six radians
it turns to noise, which makes the snare, the hi-hat and the cymbal); a block-rate vibrato and tremolo;
a drum's pitch drop. Lead, keys (two pairs: a body and a hammer), strings (two detuned pairs), brass
(Chowning's rising index), reed (a half-sine carrier), flute, bass, organ (three added carriers), bell
(Chowning's 1:1.4 bell), kick, snare, hi-hat, cymbal and tom (the timpani's notes too). Parts map by
family (woodwinds to reed and flute, horns and trumpets to brass, strings to strings, the double bass to
bass), every General MIDI program to a voice, every drum key to a drum.

**Solo piano**, the PIANO REDUCTION (the plan left the rule open; decided here, written in `style.rs`):
every staff on the `piano` part (the core set's FreePats upright, CC0, where installed; the electric
piano otherwise); each note folded by octaves into A0 to C8; notes struck within 30 ms on the same key by
several staves sound once, at the loudest velocity, credited to the most prominent staff (the melody,
then the bass, then score order); at most ten keys together, keeping the highest and the lowest and then
each note that adds a pitch class not yet held, from the top down, so only doublings are lost; each
chord voiced top note full, bass 0.9, inner notes 0.75. The symphony keeps 7,488 of its 11,665 notes,
never more than ten together, and every role is heard soloed (measured).

**Rung 2's leftovers on the page** (the Listen tab's Tune card): the TUNING, A = 432 Hz or 440 Hz as
radios (the setting Settings > Music keeps, for everything the page plays); SWING, the off-beats' place
from 50% (straight) to 75% of the beat, or the genre's own; INTENSITY, 0 to 100%, or the mood's own
(`Tune::intensity`, kept in `SavedTune`, favourites and share codes, one byte after the swing; it reaches
the score as the choice's intensity, so 70% and over plays the action band's mood).

**The website**: Explore's style cards (from `catalogue.json`'s `styles`), saying the app plays them;
the Listen tab names the tuning, swing and intensity the app's Tune card sets.

**The block budget** (section 18; `each_style_stays_within_the_block_budget`): the symphony, twelve
staves, timed block by block, the fastest of two renders. Measured 2026-11-21 on the dev machine (i7-8700K)
while other agents compiled (the calm score 0.0740 ms against its quiet 0.037, so a load factor of 2.0):

| Style | Densest 10 s (bar 484, 690 notes): mean, p99 | First 90 s: mean, p99 |
|---|---|---|
| As written | 0.2047 ms, 0.4352 ms | 0.1060 ms, 0.3323 ms |
| Retro FM | 0.1555 ms, 0.3720 ms | 0.1052 ms, 0.3166 ms |
| Solo piano (the synthesised stand-in) | 0.1254 ms, 0.2375 ms | 0.0853 ms, 0.2387 ms |

Scaled by the load, the worst is the as-written orchestra's densest stretch at about 0.10 ms a block,
twice the calm score's 0.05 ms budget, which written pieces were never held to: the gate now holds every
style to 0.25 ms a block (under a tenth of the 2.67 ms a block lasts) and to no more than 1.5 times
the piece as written (`STYLE_OVER_WRITTEN`). On the dev machine retro FM costs less than the orchestra it
replaces (four sines and envelopes a voice against the strings' detuned saws and filters): 0.87 times
it, quiet, on 2026-12-19. On GitHub's Linux runners the same commit read 1.26 and 1.27 times, so the
ratio between the two engines is the CPU's, not the load's, and the first limit, a quarter over, failed
CI on docs-only pull requests (BUG-554, GitHub issue 46). 1.5 holds both CPUs measured with room and
still fails a style costing half again the orchestra; the 0.25 ms budget holds each style on its own.

**Tests** (each seen red, the evidence in its comment): the crate's `tests_style.rs`
(`a_style_file_changes_the_instruments_heard`, `retro_fm_renders_at_the_tuning`,
`solo_piano_plays_every_part_of_a_written_piece`,
`an_imported_files_programs_pick_their_instruments_and_a_missing_one_is_said`,
`swing_moves_the_off_beats_by_the_stated_amount`, `intensity_changes_the_measured_level_and_density`,
`each_style_stays_within_the_block_budget`); the page's `tests_style.rs` (the sliders, the tuning, the
style chosen for all and for one piece, a missing program said); the runtime's
`a_style_chosen_on_the_page_plays_and_a_change_rebuilds_it` and
`solo_piano_plays_every_part_on_the_piano_recording`; the website's style cards in `music-web.test.js`.

**Known limits, for later rungs:** chiptune and the orchestral style wait (chiptune's four-voice rule and
the orchestra's stage are rung 3b); a General MIDI program change after a part's first is not kept, so a
file that switches instruments mid-track plays its first throughout; the General-MIDI-like table has no
instrument of ours yet for the sound effects (programs 120 to 127), most of the synth effects, several
ethnic and pipe instruments and the hand percussion (the details name each); a style's level is one
number for every piece (`level_db`), not measured per piece.

## 26. As built: seekable pieces and the long arc on the page (2026-11-21)

The composer half is music.md section 7h (every calm piece planned whole from its genre's arc, any bar
computed from the piece's seed). On the page:

**The roll draws the whole plan and writes down only the bars in view** (`view.rs` `planned_sheet`): the
crate's `sheet::skeleton` gives every bar line, section letter and planned phrase (its stage and energy)
of the piece's whole length (a set length, or 20 minutes past the playhead for a piece that plays on) in a
few hundred phrases of arithmetic, and `sheet::transcribe_from` writes down the notes of the bars the roll
shows from the bar itself (seeking there, the phrase before composed silently), so "how the piece looks X
minutes out" costs the same as the bars now playing. Made again when the piece changes, when the bars in
view are not written down, and every frame with "turn off all reuse" off. A piece outside the plan (a
danger mood) is written down from its start as before. The OVERVIEW draws each planned phrase's energy as
a band along its bottom, the climax stronger, and each section's letter where there is room for it (a
20-minute plan is some 80 phrases, which on a phone overprinted into one smear); the header says the roll
shows the plan to minute N with the notes of the bars on screen (`music_page.roll_planned`), and names the
stage the playhead is in and its energy (`music_page.roll_stage`, its hint saying what the arc is).

**A click on a bar seeks a composed piece too** (rung 2 sought only written pieces): the same
`MusicContext::seek`, now handled by the score for the composer (`Composer::seek_to_bar`, on the audio
thread, at most two phrases composed silently, nothing allocated), the chord and the drone struck again at
the bar. The runtime's time into the piece is the score's own clock, so after a seek the next piece still
comes when this one's length is played.

**"A new piece" offers 20, 30 and 60 minutes** (`data/music/pieces.ron`): with an arc, a long piece has a
shape across its length rather than one pass of its form improvised on.

**The Written music tab at phone width** (`written.rs` `cell`): the search box, the sort and the two
filters each sit in a cell of their own with the label above the control, laid out at a known width (at
most 240 points, the screen's width on a phone), so the row wraps cell by cell. Rung 1 put each combo with
its label beside it inside one wrapping row; egui does not wrap inside a combo, so on a phone the row ran
off the screen and pushed the details card past its edge. The cells wrap in a TOP-aligned row
(`Layout::left_to_right(Align::Min).with_main_wrap(true)`), not `horizontal_wrapped`: that centres each
cell on a row that grows as the cells arrive, which drew the four labels as a staircase on the operator's
screen (17 to 31 points apart) and left about 74 points from one stacked label to the next on a phone.

**Tests** (each seen red, the evidence in its comment): the crate's `tests_arc.rs` (music.md section 7h)
and the page's `tests_arc.rs` (`the_written_tab_fits_a_phone`: drawn 412 points wide, every word of the
search row and of the details card inside the screen, and the cells stacked;
`the_written_search_row_lines_up`: the labels level at 2560 by 1440, and at most 60 points from one
stacked label to the next on a phone; `the_rolls_section_letters_never_overprint`: a chosen piece's
20-minute plan on the roll, no two letters on a line overlapping at 412 or 2560 wide). The GPU snapshots `music` and `phone_music_listen` draw a chosen
piece round its arc at the library's endless length, as the game's context gives it, so the roll shows the
energy band and the stage the player hears.

## 27. As built: back to composed music (2026-11-21, BUG-343)

The operator, on v0.1568.0: "I can't seem to play the procedural music any more. I can click play 20
seconds but, then it seems to switch back to the sheet music." A written piece chosen on the Written
music list is the person's choice in their settings (`MusicSettings::written`) and plays in place of
composed music until it is cleared; only Stop on that piece and Play again on a composed piece in the
pieces heard cleared it, so a genre or mood card changed nothing heard, and a card's Listen (an
audition, section 9) went back, as it should, to the written piece.

**Choosing composed music anywhere plays it.** One rule, `music::back_to_composed`, clears the written
choice; composed music then takes over at the next bar. Every choice of composed music calls it: a genre
or mood card, chosen or not (a click on the card already marked chosen is how a person says "this, not
the written piece"); a genre, mood or seed changed through the page's controls (`music::apply`: the seed
row, a piece heard again; a change of the MIXER is not one, since the mixer mixes the written piece too);
an opened favourite or a pasted share code (`music::open_favourite`); and What plays' Let the game choose
and Play my choice, each a choice of composed music. The strip's Previous and Next, and the keys N and P,
still follow what plays: the written piece before or after in the list while one is the choice, the seed
before or after once composed music is (L likes only composed music, as before).

**The way back is in view, and the page says which kind plays.** While a written piece is the choice the
Now playing strip (section 6) shows **Back to composed music** beside the piece's title chip
(`music_page.composed_back`, its hint saying it stops the written piece and composed music comes back
from the next bar, in the genre and mood chosen on Explore). The Listen tab's first line says which kind
of music is the person's (`music::kind_words`): "Kind of music: written. Ode to Joy plays the same notes
every time.", with how to hear composed music again, or "Kind of music: composed. The app makes new music
as it plays, in the genre Lo-fi and the mood Mothership calm." Explore says, while a written piece plays,
that its cards play composed music again, and the cards' hints say so.

**The audition is unchanged**: Listen plays 20 seconds and then exactly what played before comes back,
the written piece included, without changing the person's choice (Listen is not a click on its card).

**The website** plays no music and has no Now playing strip (section 19), so it needed no change; the
cards' new hint words are the app's.

**Tests** (each seen red, the evidence in its comment): in `src/engine/music_tests_back.rs` the real page
is drawn over a runtime playing Ode to Joy, the click's settings are handed to the runtime, and what the
RUNTIME plays is read from its readout: `with_a_written_piece_playing_a_genre_card_plays_composed_music`
(the card already chosen), `..._a_mood_card_plays_composed_music`,
`..._the_strips_back_control_plays_composed_music` and `an_audition_over_a_written_piece_goes_back_to_it`;
in `src/gui/pages/music/tests_back.rs`, `the_page_says_which_kind_of_music_plays_and_the_keys_follow_it`.
The GPU snapshots `music_listen_written` (the strip and the Listen tab with Für Elise as the choice) and
`music` (a composed piece) show both kinds.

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
| `written` | A score note by note: a shipped piece in `data/music/scores`, or a MIDI file the person imported (`own:` ids) | `id` | The file's own (`length_s` in the index, the timeline for an import) |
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
(`MusicSettings::written`, `genre`, `mood`, `seed`, `tune`, and the new `minutes`, the composed
piece's length), which the score reads every frame as before (section 4). The queue also OBSERVES the
settings each frame (`Queue::observe`), so any control that writes them (the cards, the seed row,
Tune) is adopted as "play now" with no second path to keep in step: a new seed is a composed piece, a
new genre or mood with the seed unchanged is a station, a tuning change retunes the item playing.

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
in Up next, or the station when Up next is empty." The website draws the same icons as inline SVG of
its own, each button with an `aria-label`.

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

### 28.7 The areas, in place of today's tabs

Four areas, in this order (the tabs' row, keys 1 to 4):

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

**Every control a person uses today, and where it goes** (nothing is lost):

| Today | Version 3 |
|---|---|
| Strip: Pause/Play, Previous, Next | Transport bar (icons) |
| Strip: what plays sentence | Transport bar's what plays; Settings > Music keeps the same words |
| Strip: genre, mood, seed chips (open Explore) | What plays names them; the tabs remain one click away |
| Strip: a written piece's title chip | The transport's title (opens its details in Library) |
| Strip: Back to composed music | Choosing a station or a composed piece, or Next (to the station) |
| Strip: Like | Transport bar's Like |
| Keyboard shortcuts fold-out | Under the page title, as now |
| Listen: What plays radios and the game's options | Now playing: the switch, the game's options under it |
| Listen: piece in words, section and chord | Now playing: what plays in words |
| Listen: visualizer (beat pulse, part bars, spectrum) | Now playing: the parts row (part bars beside the faders; pulse and spectrum at its end) |
| Listen: Mixer (faders, meters, Mute, Solo, Reset) | Now playing: the parts row |
| Listen: Tune (tuning, key, tempo, swing, intensity, lead voices, Reset) | Now playing: the Sound area |
| Piano roll (slider, overview, follow, click a bar to seek) | Now playing: above the bar (wide: docked on every area, as now) |
| Explore: genre and mood cards, Listen 20 s | Library: stations (rung 2; on Explore until then) |
| Explore: sound style cards | Library: styles (rung 2) |
| Explore: seed row | Library: composed by number (rung 2) |
| Explore: pieces heard, Play again, Clear | History (rung 2) |
| Written music: catalogue, details, Play/Stop, style, MEI, MIDI import | Library: written (rung 2) |
| Your music: favourites, Open, Rename, Copy code, Export, Remove, my music, paste a code, Music files | Library: composed and imports (rung 2) |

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

**A phone** (about 412 points wide): one column. The transport bar stays docked at the bottom in rows:
what plays (one line), the seek bar with its times, then the buttons (shuffle, previous, play, next,
repeat, like, Up next), then the volume. The parts row **wraps into two rows of four parts**, each
column a quarter of the width with its level bar and fader side by side and Mute and Solo under them,
and the pulse and spectrum as a strip of their own below. Two rows rather than a sideways scroll: a
scrolled row hides parts (a muted part off the screen is a part you cannot see is muted), and on a
touch screen a sideways scroll fights the faders' upward drags. The roll follows the parts row in the
column; the Sound area is folded until opened.

### 28.9 Words by key

Every word through `data/i18n/en.json`: `music_page.t_*` (the transport's names and hints:
`t_prev`, `t_play`, `t_pause`, `t_next`, `t_shuffle`, `t_repeat_off`, `t_repeat_all`,
`t_repeat_one`, `t_like`, `t_up_next`, `t_volume`, `t_seek`, each with `_hint`), `music_page.q_*`
(Up next: the list's title, Play now, Up, Down, Remove, Clear, Add to Up next, the station row, the
empty list), `music_page.item_*` (an item's words by kind), `music_page.parts_*` (the parts row),
`music_page.sound_*` (the Sound area), `music_page.tab_now_playing` (the renamed tab), and the key
help's new lines (S shuffle, R repeat, U Up next).

### 28.10 The per-frame budget

Nothing here touches the audio thread except the danger rule, which is one comparison per block in
the context the score already reads. Per frame on the game thread: the queue's observe and ending
check are a few string and number comparisons; the queue file is written only when it changes (a few
kilobytes). The transport bar is about fifteen widgets and some ten shapes an icon; the parts row is
the mixer's eight strips and the visualizer's bands moved together, so it costs what the two did
apart, less one card. Library, Playlists and History draw only the rows on screen (`show_rows`), so a
list of 10,000 items costs what a screenful does; the one search filters the catalogue as the written
list does today. Measured for rung 1 in section 29.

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

### 28.13 Questions for the operator, each with a recommendation

1. **The compact bar in the 3D world.** Recommendation: not in the world (it keeps its screen for the
   game; Escape opens a page, where the bar shows), on every app page from rung 2.
2. **When Up next runs out with repeat off.** Recommendation: the station plays (the station of the
   genre and mood last chosen when none is set), so the music never stops by itself; a "stop when Up
   next ends" switch later if wanted.
3. **A composed piece's length.** Recommendation: the "A new piece" minutes (the game's options on the Music page; 4 by default;
   the endless round of 8 minutes when that is Never), kept on the item when it is made.
4. **Previous.** Recommendation: always the previous item, never "back to the start after three
   seconds", as built; the seek bar's start is the way back to the start.

## 29. As built: version 3, rung 1 (2026-11-21)

**The one list** (`src/gui/pages/music/queue.rs`): `Item` (`written`, `composed` with its `minutes`,
`station`), `Queue` (`now`, `up_next`, `station`, `history` of at most 50, `shuffle`, `repeat`, the
shuffle's own `rng`), kept in `music/queue.json` beside the favourites (`queue::load`, `queue::save`
through a temporary file; an unreadable file set aside as `queue.unreadable.json` and said in Up next).
`Queue::apply` writes the item playing into the person's settings, and `MusicSettings` gained `minutes`
(crate `settings.rs`): the composed piece's length, which `chosen_composed` hands the score as the
choice's `length_s`. `Queue::observe` adopts a change of the settings made by any control as "play now"
(a new seed a composed piece; a new genre or mood with the same seed a station; a written id; a tuning
change retunes the item playing). `Queue::tick` runs in the engine's music frame, page open or not
(`MusicPage::tick_queue`, after the pieces heard): it moves on when a written piece has gone once
through (its times-through count rises), when a composed piece's minutes have played on the score's own
clock, and when a station piece's "A new piece" minutes have; repeat one seeks a composed piece back to
its first bar (a written piece goes round by itself); nothing ends while the game chooses, while an
audition or the danger plays, or before the score plays the item. Next from the game's own music, with
no station of the person's yet, makes the station of what plays (its genre and the game's mood), so
"skip this piece" gives one like it. A favourite opened or a piece heard played again is a composed
piece explicitly (`play_now`), whatever it shares with the piece before.

**The runtime** (`src/engine/music.rs`): a choice's `length_s` is the length its arc is planned over
(`context_of`) and what `next_piece_s` counts down, so the piano roll and the seek bar know a composed
piece's end. **Danger breaks in** (`danger_now`: the lowest intensity band that names a mood, held with
the bands' hysteresis): a chosen composed piece's intensity rises to the game's while the danger lasts,
so the composer takes the same piece into the danger mood and settles it back; a written piece gives way
to `danger_choice` (the game's composed music in the person's genre at the game's intensity) at the next
bar, and the audition's `ReturnTo` (now any "break-in": an audition, or the danger over a written piece)
brings it back at the bar it left. The readout says `danger`, which Up next and the bar put in words.
This replaced the 2026-11-14 rule that a chosen piece ignored the game's danger (the operator's answer of
2026-11-21 asked for danger to break in), and `a_choice_made_on_the_music_page_plays_after_leaving_it`
now asserts it.

**The transport bar** (`transport.rs`, docked first among the page's bottom panels, so it sits under the
roll and the parts row on every tab): the seek bar across the top (`SEEK_ID`; a click or a drag goes to
the bar holding that time, through the same seek the roll uses; the arrow keys move five seconds while
it has the keyboard; a station or a piece that plays on says so in words instead), then Previous, Play
or Pause (the larger round button), Next, Shuffle and Repeat (off, all, one: one button that steps),
what plays, Like, Up next and the volume (the speaker silences the Music Volume and brings it back to
where it was; the slider is Settings > Audio's Music Volume). **What plays** in the bar is
`now_playing_words`, the sentence Settings > Music also shows (so the two pages never say different
things); Up next names each item with its kind. A phone gets the same bar in rows (what plays, the seek
bar, the buttons wrapping). **Up next** opens above the bar: the item playing, each item with Play now,
Up, Down and Remove, Clear, the station at the end, how far Previous goes back. Add to Up next sits on a
written piece's details, on each favourite and on each piece heard.

**The icons** (`src/gui/widgets/transport_icons.rs`): `TransportIcon` (play, pause, previous, next,
shuffle, repeat, repeat one, the list, the heart outlined and filled, the speaker and the speaker
crossed out) painted as triangles, rectangles, lines and a heart curve in the theme's colours, and
`IconButton`, which names the button for assistive technology (`WidgetInfo::labeled`), shows its name and
hint on hover and under the keyboard's focus, and is drawn under a stable id so a test reads its place
(`Context::read_response`). The website's twin is `web/shared/transport-icons.js`.

**Now playing** (the Listen tab renamed, `Tab::NowPlaying`, `music_page.tab_now_playing`): on a wide page
what plays in words (the kind of music, the piece in words, its section and chord) and the **Sound** area
(`music_page.sound_title`, open on a wide page and folded on a phone: the Tune card's tuning, key, tempo,
swing, intensity and lead voices, and the sound style for all written music) beside What plays (your
music or the game's, the game's options under it); docked from the bottom up, the transport bar, the
piano roll and the **parts row** (`parts.rs`, the Mixer and the visualizer merged: one column a part with
its live level bar, 14 points wide, beside its fader, Mute and Solo under them, Reset the mixer, and the
beat pulse and the spectrum at the row's right end). A page too narrow for eight columns and the spectrum
(a phone) wraps the parts into two rows of four with the pulse and spectrum below them, in the one column
with the roll after it.

**Keys** (`keys.rs`): Space, N and P through the one list, and S shuffle, R repeat, U Up next, none while
a text box has the keyboard or with a modifier held.

**The website** (`web/pages/music.html`): the Now playing tab by the app's key, and on it the bar's eight
controls as our own SVG icons, each named (`aria-label` by key) and greyed, with the sentence that the app
plays the music and this website cannot yet.

**Tests** (each seen red, the evidence in its comment): `src/gui/pages/music/tests_v3.rs`
(`the_transport_bar_draws_at_the_bottom_wide_and_on_a_phone`,
`the_transport_icons_are_drawn_shapes_not_glyphs`,
`the_parts_row_is_one_row_wide_and_two_rows_of_four_on_a_phone`,
`the_keys_s_r_and_u_act_and_never_while_typing`,
`shuffle_plays_each_item_once_and_repeat_all_comes_round`, `the_queue_survives_a_restart`,
`a_choice_made_anywhere_is_adopted_as_play_now`); `src/engine/music_tests_v3.rs`, each heard in the
runtime (`each_transport_button_does_its_action_through_the_engine`,
`next_and_previous_step_the_same_for_written_composed_and_into_the_station`,
`repeat_one_starts_a_piece_again_and_repeat_off_moves_on`,
`the_seek_bar_seeks_a_composed_and_a_written_piece`,
`danger_breaks_in_over_a_written_piece_and_it_comes_back_at_its_bar`); the changed
`a_choice_made_on_the_music_page_plays_after_leaving_it` (another page and the world, danger in and out),
`with_a_written_piece_playing_next_plays_the_station` (BUG-343's way back is Next now) and
`the_page_says_which_kind_of_music_plays_and_the_keys_follow_it`; the website's
`the transport bar: our own drawn icons, each button named and greyed`. The GPU snapshots `music`,
`music_now_playing_written`, `phone_music` and `phone_music_now_playing` show the bar, the parts row and
the list.

**Known limits, for rung 2:** Like on a written piece still waits for playlists (the heart is greyed with
the reason); Up next reorders by Up and Down only (dragging is rung 3); the compact bar on the other app
pages, Library, Playlists and History are rung 2; the queue's history and the pieces heard are two lists
until History merges them.
