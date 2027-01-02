# Music and the ship's hum: a calm score composed live, tuned to A = 432 Hz

**Status (2026-12-22):** built and playing: the score aboard the ship and on the app's pages, the
hum, six moods, eight genres, danger and action, pieces made from seeds with a planned shape, the
instrument library with its thirteen sets, and written music. Still to come: the game's own menus
playing their own mood, danger raised by the game itself, quiet gaps, the soft-metal guitar and the
soprano, the website, an editor. Section 20 has the list.

**Code:** the engine is the crate `crates/humanity-music/` (its card,
[humanity-music.md](../crates/humanity-music.md), lists the rules and the tests). In the app:
`src/engine/music.rs` (each frame), `src/instrument_packs/` (the recorded instruments),
`src/gui/pages/settings_music.rs` (Settings > Music), `src/gui/pages/settings/instruments.rs`
(Settings > Sound > Instruments), `src/gui/pages/dev_music.rs` (the Dev page's card).
**Data:** `data/music/` (moods, genres, arcs, instruments, parts, packs, places, intensity, pieces,
streaming, tones), `data/audio/hum_sources.ron`, `data/audio/loudness.toml`.

**Its neighbours:** the page where a person chooses, tunes and keeps music is
[music-page.md](music-page.md), and written music (MEI and MIDI) is
[score-player.md](score-player.md). They stay three documents, not one: this one is the engine, the
others are the page and the player, they share little but the rule about who chooses (section 15),
and code and data cite the section numbers of each, which a joined document could not keep.

**The record:** how each part was built, every measurement, the plans the building replaced, the
search for a guitar, the operator's messages in full and the questions as asked are word for word in
[the build record](../history/2026-11-music.md), under the section numbers used here. The dated
findings behind the legal and health statements are
[2026-11-06-music-sources.md](../reference/findings/2026-11-06-music-sources.md) (what may be
shipped; 432 Hz, "healing frequencies" and brown noise) and
[2026-11-12-music-genre-copyright.md](../reference/findings/2026-11-12-music-genre-copyright.md)
(what a genre may take from the music that inspired it).

**Checked against the code 2026-12-22**, when this document was split from its record. Corrected:
there are 102 instruments of ten kinds, not twenty of eight (6); the moods' keys (7); the zones the
places file can meet on today's generated ship (7); the core set is 12.9 MiB, not 10.5 (23); the
adapter sits behind the crate's `kira` feature (4.3); a tuning change is heard from the next note and
held notes do not glide (9); the hum's drive is not at the ship's stern any more (11); the game's
menus do not play the `menu` mood (12); loudness is held by levels in the data, not by a meter that
trims itself (13); quiet gaps, "Lower music while people talk" and the `music_state` and
`music_force` commands were planned and do not exist (15, 16).

## 0. In plain words

- HumanityOS has its own music: calm, slow and spacious, with strings and pads, a wordless choir,
  soft bells, a gentle steel pan and slow deep drums. It plays aboard the ship and on the app's
  pages, made for hanging out on the mothership. A person can pick another genre instead: lo-fi,
  electro swing, house, drum and bass, deep dubstep, synthwave or ambient.
- **The music is composed live by the app**, the way a musician improvises within rules. A new piece
  comes every few minutes, and it follows where you are, the ship's time of day, and danger. Nothing
  is downloaded and nothing goes over the network. (Bigger recorded instruments are a download a
  person can choose, section 23.)
- **Every note is tuned to A = 432 Hz by default**, the operator's choice; A = 440 Hz is one tap
  away. It is offered as a matter of taste: the app does not claim 432 does anything for health.
- **The ship hums.** A soft, deep sound of engines and the ship's structure plays under everything
  while you are aboard, louder and lower near the drive, softer in small rooms, tuned to the
  music's key so the two never clash. It has its own switch and volume, separate from the music.
- **An optional "tones" layer** plays steady tones for people who like them, off unless you turn it
  on, labelled plainly: some people find these tones calming; there is no good evidence that they
  heal.

## 1. Why, in the operator's words (2026-11-06)

> Can you make music for HumanityOS? Like chill orchestral sci-fi operatic soft metal? We need
> something that can play in the menus and in-game. Designed for a peaceful chill environment
> hanging out on the mothership. In 432Hz. And using other healing frequencies?

And, the same evening:

> I was also thinking we could incorporate a subtle brown noise that acts like the hum of the
> engines and the resonance of everything?

## 2. What it is built on

- **The mixer** is `AudioManager` in `crates/humanity-core/src/audio/mod.rs`, over kira 0.12
  ([audio-engine.md](audio-engine.md)). It is an `Option`, so a machine without a sound device still
  starts. `AudioManager::play_data` plays any kira sound; the score and the hum are two such sounds.
- **kira lets us render our own sound on the audio thread.** Its `Sound` trait has
  `process(&mut self, out: &mut [Frame], dt: f64, info: &Info)`, called for each block the sound card
  asks for (128 frames by default, 2.67 ms at 48 kHz), and its docs say its methods "should not
  allocate or deallocate memory". `command_writer_and_reader` is a latest-value-wins channel from the
  game to a playing sound.
- **The game knows where the player is**: aboard or not (`aboard()` in `src/engine/home_plot.rs`),
  the room and its size (`room_at` in `src/gui/pages/hud.rs`), the zone's purpose
  (`ShipZone::purpose`), the ship's hour (`time::local_hour`).
- **It does not know where the engines are**: the generated ship has no engine room a person can
  walk into yet, which is why the hum's sources are still placed by hand (section 11).
- **Loudness** is the app-wide design in [loudness.md](loudness.md); music and ambience are two of
  its categories (section 13).
- `AudioManager::play_music` (loop a file) is still there for a recorded track and nothing calls it
  but a test. The ten `[music.*]` entries of `data/sounds.toml` name files that do not exist, and the
  live score does not use them.

## 3. The rules this follows

- **Open source only, build what does not exist** (CLAUDE.md). The composer, the instruments and
  the reverb are ours. Samples, where used, are public domain (CC0) libraries the finding cleared.
  No proprietary tool, no paid service, no AI service.
- **Realistic-first: the 2030 version.** For an endless calm world that is a generative, adaptive
  score composed live (section 4.1), not a playlist of loops.
- **Infinite-of-x.** Instruments, moods, scales, chord graphs, motifs, places and hum sources are
  data files under `data/music/` and `data/audio/`, never arrays in code.
- **Compute and bandwidth are a hard budget.** The score and the hum run locally on the audio
  thread within a stated budget (section 14). Nothing about music is networked, ever.
- **No caches across runs.** Nothing the music engine computes is kept between runs. Sample
  subsets rendered or trimmed at build time and committed under `data/` are data from the
  repository, not a cache.
- **No health claim the evidence cannot carry** (the finding, Part E; memory
  `project_teaching_data_needs_refutation`). The words in section 15 are the only things the app
  says about tuning, tones and the hum.
- **Two realities.** The app's everyday pages are real life; the game is a place you walk into. The
  score was made for the game; since 2026-11-11 it plays on the pages too, with a switch (section 12).
- **GUI-first, words by key, theme tokens, dual-UI parity.** Every control in Settings, every word
  from `data/i18n/en.json`, every control with a hint; the website mirrors it (rung 9).
- **Dev tooling is permanent.** The Dev page's music panel, the offline renderer and the probes
  stay (section 16).

## 4. The approach

### 4.1 Why live and generative, not recorded tracks

A calm place people stay in for hours wears out any loop: a three-minute track heard twenty times
is noise. A live score:

- **never repeats**, because it composes from rules and a seed rather than playing back;
- **follows the world**: the place, the time of day and what the player is doing steer it in real
  time, with no seams;
- **obeys the tuning exactly**: every pitch is computed, so A = 432 or 440 changes every note,
  sampled ones included (section 9);
- **costs almost nothing on disk**: synthesised voices are code; sampled voices need only small
  curated sets;
- **has no licence tangle**: we wrote every note's rules and own nothing anyone else can claim.

Procedural game scores have shipped for years (Spore's and No Man's Sky's are well known); what is
new here is doing it entirely with open, data-driven parts, inside a strict audio budget, and
making it place-aware aboard a ship.

### 4.2 The pieces

```
 game thread (each frame)                 audio thread (each 128-frame block)
 ------------------------                 -----------------------------------
 MusicContext (Copy):                     ScoreSound  (kira::sound::Sound)
   gain, tuning A4, mood, the genre and     - Composer: reads the latest context, plans the
   a second one to blend, intensity,          piece, the phrase and the bar (once a beat)
   duck amount, tune, seek, piece length    - Voice pool (64, made once): every kind of
         |                                     section 6
         |  kira command_writer_and_reader  - Mix: per-role levels, ducking under the kick,
         +-------------------------------->    delay, gated room, reverb, recipe, limiter
         |                                  BedSound  (kira::sound::Sound, its own track)
 Dev page and Music page <-- MusicStatus,   - brown noise, resonances at the key root,
 a triple buffer the audio thread writes      breathing, place-shaped level; the tones
```

- **The composer runs on the audio thread, inside the score's own `Sound`.** It makes decisions
  about once a beat, from tables made beforehand, so timing is exact to the sample and never depends
  on the frame rate. The game sends only a small `Copy` context (`MusicContext` in
  `crates/humanity-music/src/score.rs`); the audio thread sends back a small `Copy` status
  (`MusicStatus`: mood, key, chord, bar, piece, section, tempo, voices, cost, the spectrum and role
  meters while the Music page is open).
- **Nothing allocates in `process()`.** Voices come from a fixed pool (`MAX_VOICES`, 64), buffers are
  sized at creation, and the data is parsed before the sound is made. A changed file means a new
  score, which takes over from the old one with a crossfade (section 12).
- **Deterministic for tests and rigs**: the composer's randomness is a seeded generator. The seed is
  random per session for play, fixed by `HUMANITY_MUSIC_SEED` for rigs and tests, and shown on the
  Dev page. Section 7h has the whole seed scheme.
- **The hum is a second `Sound` on its own kira track**, so turning music off leaves the hum and the
  other way round. It is told the key the score is in.

### 4.3 Where the code goes

- **The crate `crates/humanity-music`** is pure Rust: no sound device, no GPU, nothing read on the
  hot path. It holds the composer, the voices, the effects, the hum and the tones, and renders into
  a plain `&mut [[f32; 2]]`. So it is tested without a sound card at faster than real time, renders
  offline (section 16), and can compile to WebAssembly for the website (rung 9).
- **A thin adapter in the crate itself** (`humanity_music::kira_sound`, behind the crate's `kira`
  feature, which its default `native` turns on): `ScoreSoundData` and `BedSoundData` are kira sounds
  over the engines, with `ScoreHandle` and `BedHandle` carrying the context in and the status out. It
  is not in `humanity_core::audio`, because the core is the bottom of the stack and every music edit
  would then rebuild the whole workspace.
- **The engine side** (`src/engine/music.rs`, native only) builds the context each frame from state
  the game already has (section 8) and hands it over.
- **The server build never sees any of it**: it does not compile the crate.

## 5. The operator's blend, made concrete

| He said | What it becomes in the score |
|---|---|
| **Chill** | Slow: a 52 to 72 beats-per-minute feel, often floating with no felt beat at all; chords that last two to four bars; soft dynamics (pianissimo to mezzo-forte), swells over whole phrases, no sudden accents; quiet gaps between pieces. |
| **Orchestral** | Sustained string sections (sampled, CC0) and synth string pads, harp and piano arpeggios, soft horn swells; voicings spread over four octaves; smooth voice leading (shared notes held, others moving by step). |
| **Sci-fi** | Detuned saw and wavetable pads through slowly moving filters; FM and modal bells; glassy textures (wine glasses, vibraphone with long tails); a big, modulated reverb; a "shimmer" (the reverb fed an octave up) on high voices; Lydian colour (the raised fourth) for wonder. |
| **Operatic** | A wordless choir ("ah", "oh", "oo") from formant synthesis as a pad; now and then a single high soprano line, slow and legato with real vibrato, carrying a motif. No words. |
| **Soft metal** | Colour, never aggression: a low, clean or lightly driven electric guitar playing slow volume-swelled power chords and open fifths (CC0 hollowbody samples through our own amplifier and cabinet model), drop-tuned sub drones, and in "lift" moments only, slow half-time drums felt more than heard. |

Harmony: modal (Ionian, Lydian, Dorian, Aeolian, Mixolydian), extended chords (add9, maj7, maj9,
sus2, sus4, m9, m11, maj7#11), pedal points under moving chords, key changes only by pivot chords
and only at section ends. Form: phrases of 8 or 16 bars, sections of four phrases, a quiet gap of
20 to 90 seconds now and then. Motifs: each mood has a small bank of three-to-five-note motifs the
composer repeats with variation (transposed to fit the chord, rhythm loosened, a note changed), so
it sounds composed rather than random.

What is built of it today: everything but the guitar's soft-metal colour, the solo soprano and the
shimmer (rung 8), and the quiet gaps between pieces (rung 7).

What the research supports (finding E3) is built in: slow tempo, low rhythmic and harmonic
complexity, gentle dynamics, pauses, and choice (moods people can pick and steer, because
preference and familiarity matter as much as the music's properties). None of it is described to
players as therapy.

## 6. Instruments as data

`data/music/instruments/<id>.ron`, one file per instrument; kinds are the engine's code
(`InstrumentKind` in `crates/humanity-music/src/instrument.rs`), instruments are data. Today there
are 102: 68 synthesised and 34 recorded (the core set of section 23).

| Kind | What it is | Honest quality |
|---|---|---|
| `Synth` | oscillators (saw, square, triangle, sine, pulse, a wavetable; any of them in unison), a filter, envelopes and LFOs, and the bass toolkit of section 7d | Excellent for pads, drones, basses, soft leads: this is synthesis's home ground |
| `Choir` | formant synthesis: a glottal-like source with vibrato, jitter and breath through vowel formants that can glide between vowels | Good as a choir **pad** ("ah", "oh"). It does not sing words, and a solo voice sounds synthetic up close |
| `Modal` | a sum of decaying partials at given ratios (bells, celesta, glass, the steel pan) | Very good for bells and mallets; the physics is simple |
| `Membrane` | a struck skin: a round membrane's modes, a falling pitch and a noise strike (deep drums, taiko, kicks) | Good |
| `Fm` | two-operator FM (electric piano, the growl) | Good; it is the real thing for electric keys and basses |
| `FmOps` | up to four operators wired as data, for the retro FM sound style ([music-page.md](music-page.md) section 15a) | The real thing for early sound chips |
| `Plucked` | extended Karplus-Strong (string damping, pick position, body filter) | Fair for harp, pizzicato, soft plucks; a clean guitar is recognisable, a convincing one is not |
| `Noise` | filtered noise with a tonal body and crackle (snares, hats, brushes, vinyl crackle) | Good |
| `Sampler` | recordings, pitched by playback rate, with velocity layers, round robins and loops, and a synthesised fallback | Good for piano, harp, bells, vibraphone and slow string pads. Without dedicated legato recordings, string and horn lines do not connect like a real section |
| `DrumMachine` | a drum machine's analogue voice: tones with a falling pitch, noise, metal and a click (section 7f) | The real thing: those drums were circuits |

The hardest to make convincing, in order: a distorted metal guitar, a solo operatic voice, a
legato string or brass section, a sung choir with words. The design leans on what each technique
does well and keeps the hard ones to colour.

A synthesised instrument's file, `data/music/instruments/soft_saw_pad.ron`:

```ron
Instrument(
    id: "soft_saw_pad",
    words: "music.instrument.soft_saw_pad",
    kind: Synth((
        oscillators: [
            (wave: Saw, detune_cents: -7.0, pan: -0.65),
            (wave: Saw, detune_cents: 0.5, pan: 0.0),
            (wave: Saw, detune_cents: 6.5, pan: 0.65),
        ],
        filter: Some((kind: LowPass, cutoff_hz: 850.0, q: 0.75, key_track: 1.5, lfo_hz: 0.045, lfo_depth_hz: 650.0)),
        envelope: (attack_s: 3.5, release_s: 5.5),
    )),
    level_db: -22.0,
    reverb_send: 0.4,
)
```

A recorded one is a `Sampler` whose zones (key range, velocity range, round robin) each name a file
and the frequency it was recorded at. It also names the `part` of the score it plays, a `rank` (the
best installed wins), and its `licence`, `source` and `credit`; its recordings are in
`data/music/samples/<id>/` with the library's licence text. These files are written by
`just instrument-packs` (section 23) from `scripts/instrument-recipes.json`, never by hand; the
reader's shape is `src/instrument_packs/definition.rs`.

### 6a. Two of our own instruments, and how a recording takes a part

- **The steel pan** (operator, 2026-11-06: "Could we deep drums and steel drums"): modal synthesis.
  A pan's note area is hammered so its fundamental, octave (2:1) and twelfth (3:1) are in tune with
  each other; around them ring weaker inharmonic modes and a second mode a few cents off the
  fundamental (the shimmer, about 1.5 Hz of beating at A4 = 432); a short rubber-mallet strike sits
  on top. Every partial follows `note_hz`, so the pan is tuned to 432 like everything else. In
  "mothership calm" it is a gentle motif colour (the Melody role, density 0.3, about 9 LU under the
  whole).
- **The deep drum** (taiko, frame drum, timpani-like): modal synthesis of an ideal circular membrane
  (its modes at the Bessel-zero ratios 1, 1.594, 2.136, 2.296, 2.653, 2.918, 3.156, 3.501), struck
  near the centre; the pitch starts 6% sharp and falls back in 80 ms (the skin's tension rising as it
  is hit), a felt mallet's 8 ms rise and a low thud. Tuned to the key's root (D2, 72.08 Hz at 432).
  In "mothership calm" it plays slow heartbeat pulses ("lub-dub" once a bar, in about half the
  phrases, about 8 LU under the whole), never busy. `taiko` and `taiko_hit` are harder-struck
  versions for the danger moods. Where a recorded drum is installed it plays instead.
- **How a recording takes a part.** A mood's or a genre's role names the PART it plays
  (`part: Some("deep_drum")`, an id of `data/music/parts.ron`) beside its own synthesised
  `instrument`. When a score starts, `src/instrument_packs/score.rs` asks the library for the best
  recording installed for each part, adds it as a `Sampler` whose fallback is the role's synthesised
  voice, and levels it to that voice (one note's RMS each) so the mood's balance holds. With no
  recording the role keeps its synthesised voice, so the music always plays. A recording made at
  A = 440 plays 31.77 cents slower at 432. A recording with exact keys (the Hang, `handpan`: only
  its nine D-minor notes, as its makers ask) plays the keys it has, and its fallback plays the rest.

## 7. Moods as data

`data/music/moods/<id>.ron`. A mood is what the music is about here, the frame the composer
improvises in. Its fields (`Mood` in `crates/humanity-music/src/mood.rs`):

- `words`, `where_words`: its name and where it is heard, by key;
- `keys`: the key centres and modes, each with a weight. Chords are written relative to the key
  centre (a chord's root in semitones above it), so a mood's keys are transpositions;
- `chords`, `moves` (weighted moves between them), `cadences` (what a phrase may end on), `start`;
- `phrase_bars`, `chord_bars`, `tempo_bpm`, `beat_felt`, `beats_per_bar`;
- `roles`: which instrument and part plays the Pad, Bass, Drone, Choir, Bells, Melody, Percussion and
  Texture, each with a register, a density, a level and, for a slow pulse, its hits. `options` are
  other voices a piece may draw for a role, each with the roles it `rests`;
- `motifs`: short figures the composer varies;
- `level_db` (so the mood measures at the music category's loudness), `no_repeat_s` (a phrase is
  re-planned if it repeats one played in that time; ten minutes by default), `reverb_t60_s`,
  `reverb_wet`;
- for the danger moods, `urgent`, `tempo_follows_intensity`, `groove`, `drums`, `pad_patterns`,
  `bass_patterns` (section 7b).

| Mood | Where and when | Keys | Tempo | Voices |
|---|---|---|---|---|
| `mothership_calm` | aboard by day, and the app's pages; the default | D Lydian, sometimes A or G Lydian | 56 to 64, beat barely felt | strings or soft pads, now and then the choir in their place, bells, drone, a sparse steel pan, the deep drum's heartbeat |
| `garden_morning` | gardens, greenhouses and hydroponics by day | G Ionian, sometimes D or C Ionian | 66 to 72, gentle pulse | light strings, harp, bells |
| `night_watch` | from 21:00 to 5:00, and the observatory | A Aeolian, sometimes E or D Aeolian | 52 to 58, no beat | low strings, the vibraphone, a rare steel pan, a slower heartbeat |
| `menu` | chosen by a person on the Music page (section 12) | D Lydian | 60, no beat | wide pads, long held chords, few bells |
| `tension` | danger from 0.35 (section 7b) | D Phrygian, sometimes A Phrygian | 84 to 100, rising | section 7b |
| `action` | danger from 0.7 (section 7b) | D Phrygian | 118 to 132, rising | section 7b |

**Places.** `data/music/places.ron` maps a zone's purpose, a word in a room's id or type, and the
ship's hours to a mood. The most specific rule wins (a room 4, a zone 2, the hours 1, added), so a
greenhouse by day is the garden morning whatever its zone. A room is matched by a word because
`RoomBounds` carries no type key; one there would be cleaner. The file still has rules for the old
ship's zones (`residence`, `bay`, `corridor`, `agriculture`); the generated ship's zones are
`commons`, `street` and the homes' own, so today the rooms and the hours do the choosing and
everywhere else is the default mood.

## 7a. Genres: tailoring the music to different tastes

The operator, 2026-11-06: "Your procedural idea is actually really cool. I'm curious how we could
tailor it to different tastes. Like what if someone likes dubstep or electroswing or whatever." And
then: "Loving this idea."

**A genre is a layer of data over a mood** (`data/music/genres/<id>.ron`): the mood says where you
are and what the music is about; the genre says how it sounds. Every field is optional, so the
default genre, "Mothership calm", changes nothing. A genre may set:

| Part | What it is | Lo-fi (built) |
|---|---|---|
| Tempo range, a felt beat | over the mood's | 70 to 82 bpm, felt |
| Groove | swing (where the second of each pair of grid steps lands: 0.5 straight, 0.667 triplet), the grid (eighths or sixteenths), syncopation, humanised timing | swung sixteenths at 0.6, 9 ms |
| Drum pattern grammar | each part an instrument and patterns written as text over the grid (`x` a hit, `o` softer, `g` a ghost, `.` a rest); a phrase picks one | kick, brushed snare, hats |
| Pad and bass patterns | the chord restruck on a pattern (comping), the bass on its own (`x` root, `5` fifth, `o` octave, `3` third) | electric piano comps; bass root and fifth |
| Harmony rules | every chord its diatonic seventh, or plain triads, chord lengths | sevenths, 1 to 2 bars |
| Palette | which instrument plays each role; roles turned off or added | FM electric piano, soft lead, round plucked bass, vinyl crackle; no choir, drone or deep drums |
| Sound-design recipe | tape wow and flutter, a low-pass over the mix, saturation, the reverb's share | wow 7 cents, low-pass 5.2 kHz, drier |
| Level | so the genre still renders at the music category's loudness | +4.9 dB |

There are eight files: Mothership calm (`mothership_calm`), lo-fi (`lofi`), electro swing, deep
dubstep (7e), house, drum and bass, synthwave and ambient (7g). Lo-fi came first because it is calm
and every timbre it needs synthesises well here.

**The genre selector.** The operator, 2026-11-12: "for the procedural music, let's add a genre
selector. That way we can change how it sounds. I'd like to hear how the math interprets electro
swing music similar to the band Caravan Palance." and "Let's have ours be 128bpm". His word, GENRE, is
the one used everywhere (the files, the settings, the words). The ship's own score, "Mothership calm",
is the first genre and the default, and the tuning setting is the same for every genre.

**Electro swing (built 2026-11-12, `data/music/genres/electro_swing.ron`)**, the third genre: swing-era
jazz laid over house music, as the genre is generally understood.

| Part | Electro swing |
|---|---|
| Tempo, meter | 128 bpm (the operator's number), 4/4 |
| Groove | swung eighths: the second eighth of each beat at 0.64 of it (straight is 0.5, a triplet 0.667), 4 ms of human timing |
| Drums (house) | a kick four on the floor, a clap on 2 and 4, an open hi-hat on every off-beat, a jazz ride's "ding, ding-a ding" on the closed hat; synthesised, which for house drums is the genuine article |
| Bass | an upright bass that WALKS (`w` steps: the root on a chord's first beat, chord tones and scale steps heading for the next chord, a half step into its root on the beat before, now and then its fifth) or plays a TWO-FEEL (root on 1, fifth on 3); a phrase picks |
| Comping | a gypsy-jazz (manouche) guitar's "la pompe": a chord on every beat, 2 and 4 accented, strummed low to high in 9 ms and choked after 0.3 of a beat |
| Brass | horn STABS pushing the off-beats (the choir role's voice-led upper chord tones struck short on a pattern: the "and" of 2 and 4, the Charleston, an anticipation into the next bar) |
| Melody | CALL AND RESPONSE: the clarinet calls on one chord, the trombone answers on the next with the same rhythm from another chord tone, ending a step lower; riffs in the minor blues scale, short punched notes |
| Harmony (its own progressions) | D harmonic minor (G for a section), so the hum stays in tune: minor sixth chords (i6, iv6), ii-V-i (E half-diminished, A7 or A7 flat nine, D minor six), diminished passing chords (D sharp diminished between i and ii, C sharp diminished leading home), the iv, D7 into it, B flat seven sliding into A7; chords one or two bars; phrases end on i6 or on V7 (a turnaround) |
| Dynamics | each phrase at its own level, 0.75 to 1 of full (a softer breakdown, a louder chorus) |
| Recipe, level | a little vinyl crackle and wow, saturation 0.15, a drier room (reverb x 0.5); +1.6 dB: -18 LUFS within 1 LU over 60 s, with the core set's recordings (-17.8 measured) and with its stand-ins alone |

The genre layer grew these, all data any genre may use: its own `progressions` (key centres and a
chord graph) and `motifs` in place of the mood's in calm moods; `beats_per_bar`; lists of
`pad_patterns`, `bass_patterns` and `stab_patterns` a phrase picks from; `comping` (strum and hold);
`stab_hold_beats`; `call_and_response`; `motif_scale` (two scales joined the modes: the harmonic
minor and the minor blues); a motif's `hold` per note; `dynamics`. A DANGER mood still plays as
written in every genre (its own keys, chords, tempo and drums): the intensity raises tension and
action over electro swing exactly as over the ship's score, and on settling the genre's own harmony
and 128 bpm come back (a test walks every genre through it). Places still choose the mood (its
reverb, its level); in electro swing a mood's own voices and chords give way to the genre's, so the
ship sounds like one band wherever you are. A later rung could let a place lean the band (a quieter
two-feel set at night).

**What is captured, and what is not (copyright).** Only the GENRE's general characteristics: the
tempo, the swing, the house kit, the walking bass, la pompe, minor-key jazz harmony, stabs, call and
response. Never any band's recordings, melodies, lyrics, riffs or one song's distinctive combination
of elements, and never a band's name in the app (the operator's mention stays a quotation in the
data file's comment and here). The dated finding
[`2026-11-12-music-genre-copyright.md`](../reference/findings/2026-11-12-music-genre-copyright.md)
sets out why from the primary sources: copyright protects a composition (words included) and a sound
recording; it leaves ideas and methods, scales, standard chord progressions and a genre's
commonplace building blocks free. Its riffs are short scale fragments the composer varies live, so it
improvises in the style rather than quoting anyone.

**What a piece may draw besides.** All of it data, each with its synthesised stand-in when its pack
is not installed:

| Genre or mood | What a piece may now draw (by weight, from its seed) | From |
|---|---|---|
| Electro swing | its KIT: the house kit, or the BRUSHES (a brushed snare on 2 and 4, the brush stirring on every beat, the ride played with brushes, the hi-hat's foot), the house kick four on the floor under either; its COMPING: the Martin's la pompe or a HONKY-TONK PIANO's chop; its BASS: the upright bass or a TUBA, walking or two to the bar | the "Brushes and jazz drum kits" and "Band and jazz" packs |
| Lo-fi | its KIT: the soft drum machine or a JAZZ KIT played with sticks (kick, snare, closed hi-hat), on the same boom-bap patterns; its COMPING: the piano or an ELECTRIC PIANO (the Wurlitzer, the CP80 or the Pianet) | the "Brushes and jazz drum kits" and the credited "Electric pianos" packs |
| The calm moods (mothership calm, garden morning, night watch, menu) | their PAD: the strings, or the four CHOIR voices singing "ah" as one choir (one piece in three), the choir role resting while it does | the credited "Choir" pack |

A drum line may name a `part` (so a kit's recording plays it) and one or several `kits`; a genre
lists its `kits` and a piece draws one; a drum of no kit plays under every kit. `leads` serve any
role, so comping and bass choices are leads too. A part may be several VOICES (`parts.ron`'s
`choir_ah`: basses, tenors, altos and sopranos), played as one instrument where every voice is
installed, each note from the voice whose range holds it (`score::voice_bands`). The Music page says
plainly which parts of the chosen genre play a synthesised stand-in, and names the pack whose
recording would play each. Electro swing's guitar is the Martin HD-28 steel-string of the core set, a
stand-in for the Selmer-Maccaferri acoustic of gypsy jazz, of which no public-domain recording was
found (the search is in the record).

**A person's choice** is on the Music page (since 2026-11-14 the one place that chooses what plays,
[music-page.md](music-page.md) section 4; it was in Settings > Music before): the genre (the list is
the files, so a dropped-in file appears), and while the game chooses, a second genre to **blend** with and a slider (tempo, swing
and the recipe move smoothly;
each role takes the second genre's instrument with a chance equal to the blend; both genres' drums
play, each at its share), and **"Let places pick a livelier genre"** (off by default): with it on, a
place in `places.ron`'s `genre_suggestions` (a gym, a workshop) plays its genre while you are there.

**Community genres** are files: anyone can write one and share it, as a mod. A file with no words key
in en.json gives its name in plain words (`name`, `about`).

**What we will not do, and why** (said in Settings too): genres built on RECORDED timbres (swing-era
brass, vocal chops) need samples; the app uses only recordings free to share (CC0), and **never
samples copyrighted recordings without permission, because copyright law forbids it** (a law, not a
platform rule); a genre never copies any artist's recordings, melodies or lyrics (the 2026-11-12
finding above).
Public-domain recordings (old 78s) might be usable, but that needs a dated legal finding first
(CLAUDE.md, "Research a legal question, then write it down and date it"); none has been written,
and nothing here decides it.

## 7c. Pieces: variety by seed (built 2026-11-13)

The operator, 2026-11-13: "we don't want the same electro swing song for hours on end, we
definitely want variety to the music. Even different chords and what not. Are we able to have like
procedural seeds for music? So it generates a track based on the seed and then we can vary the seed
X amount of minutes to mix up the music?"

**A piece is a seed** (`crates/humanity-music/src/piece.rs`). A score plays one piece, and its seed
draws, within the genre's rules (every rule is data in the genre's file):

| What | From the genre's data | Electro swing |
|---|---|---|
| The key | its `keys`, by weight; a bridge may move to another (about a third of pieces) | D, G, A, C, E or F harmonic minor |
| The tempo | its tempo range (the piece keeps one tempo) | 128, its range being 128 to 128 |
| The form | its `forms`, by weight: the order its sections play in, a letter a section | AABA, ABAB, AABB, ABAC |
| Each section's chords | its `grammar` (below), or for a genre with only a chord graph, a walk of that graph with this piece's own leanings (each move's weight times 0.3 to 1.7, fixed by the seed) | shapes of tonic, subdominant and dominant chords plus the style's embellishments |
| Its riffs | its `motif_rules`: how many, notes each, rhythm cells strung together, contours by weight, steps of its scale with a leap now and then, a range, how much of each note sounds | five riffs of 3 to 6 notes in the minor blues |
| Its lead voices | its `leads`, by weight, one per role, never two roles on one voice | the call: clarinet, violin, tenor saxophone, vibraphone or piano; the answer: trombone, violin or trumpet |
| Section lengths | its `phrase_bars` over the mood's | eight bars (the swing era's 32-bar song is four of them) |

**The grammar** (a genre's `progressions.grammar`): each chord's function (tonic, subdominant side,
dominant) and SHAPES, runs of functions such as "T S D T", by weight. A section takes a shape, fills
each slot with a chord of that function (leaning by the seed, avoiding the chord just played), ends
on a tonic (the form's last section) or, as a turnaround, a tonic or a dominant; then, each by its
chance, a secondary dominant (the seventh chord a fifth above the next chord, in the last bar
before it), a tritone substitute (a dominant played as the seventh chord a tritone away) and a
passing diminished chord (a half step under the next chord). The derived chords are made when the
data is resolved (a derived chord that is already one of the named ones, the V7 of the tonic, is
that chord), so the generator only picks indices and allocates nothing on the audio thread. These
are the commonplace building blocks of the style (the 2026-11-12 finding); no tune's changes or
melody is written anywhere.

**Sections that return.** The same letter is the same chords all piece (each section has its own
seed, from the piece's seed and the harmony playing). The first time through the form a letter
also keeps its tune (its riffs drawn from the section's seed), so the second A is the first A
again; after that the band improvises new riffs over the same chords, the second half of each
section reharmonised for that time through (its own seed), re-drawn while a phrase repeats one in
the mood's `no_repeat_s`, so even "Never" plays no two minutes twice in an hour. A danger mood plays
free, as written, and the form picks up where it was when the danger settles.

**A new piece every few minutes** (the Music page, "A new piece", while the game chooses: every 2, 3,
4, 6, 10, 20, 30 or 60 minutes, or Never; the choices are `data/music/pieces.ron`, 4 minutes by
default). The runtime builds the next piece while the old one plays and starts it at the old one's
next phrase, the two crossfading (each score's 1.5 s fade). A rebuild that is not a new piece (the
data read again with reuse off, a pack installed) carries on the SAME piece from the bar it was at
(`ScoreEngine::resume`). The first piece's seed is the session's; each next piece's is the session's
plus the piece's number times the golden ratio's constant. The Dev page's Music card shows the
playing piece's seed, its section and its time through the form.

Which genres have what: only electro swing has a grammar; all but Mothership calm and lo-fi generate
their riffs (`motif_rules`); all but Mothership calm have leads to draw from; Mothership calm and
lo-fi walk their mood's chord graph.

A piece's draws (its form, riffs and section chords) are keyed by its genre's and mood's ids, never
their places in the list of files, so adding a genre changes no other genre's pieces (BUG-299). The
ship's own genre plays no ABAB: its long sections made the first time through repeat over two minutes
note for note.

## 7d. The electronic toolkit: structure and the bass (rungs E1 and E2)

The research behind it is section 6 of
[2026-11-13-instrument-libraries](../reference/research/2026-11-13-instrument-libraries/README.md).
All of it is our own code (`dsp.rs`, `voice.rs`, `composer.rs`) from published methods, no code
copied.

**E1, a genre's STRUCTURE** (`structure` in a genre file, `genre::Structure`): its sections in order,
each a phrase of its own bar count, in place of the genre's forms. A section names the roles that play
in it; a drum line names the sections it plays in (`sections`); a section that returns by name plays
its chords again, as a form's letter does. A BUILD rolls a snare that speeds up across it (eighth
notes for its first half, sixteenths for the next quarter, 32nds for the last, louder as it goes)
under a riser that starts `beats` before the end, and ends in `gap_beats` of silence in which nothing
is struck and everything held lets go; a DROP begins with an impact, the bass in full. Each section
start is an event (`Event::Structure`), so the Music page and the tests can follow it.

**E2, the bass toolkit**, every piece opt-in data on a synth (or an FM voice):

| Piece | Field | What it does |
|---|---|---|
| Two-stage filter | `filter.stages: 2` | 24 dB an octave, the wobble's slope |
| Filter drive | `filter.drive` | a resonant filter pushed harder, so it squelches |
| LFO shapes | `filter.lfo_shape` | sine, triangle, ramps up and down, square, sample and hold (a new value each cycle, the same each time a seed plays) |
| Per-bar rates | `filter.lfo_rates` | cycles a beat, one per bar in turn (`[2.0, 3.0]`: eighth notes, then eighth-note triplets); the LFO runs on the music's beat clock, so its rate locks to the tempo |
| LFO restart | `filter.lfo_restart` | the sweep starts afresh at each note instead |
| Glide | `glide_s` | each note slides from the pitch its role last played |
| Waveshaping | `fx.shaper` | soft, hard, folding or asymmetric curves, mixed with the clean sound (parallel distortion), then fewer bits and a lower sample rate |
| Protected sub | `fx.sub` | a clean sine at the note (or an octave under), added after every distortion and filter, the processed sound high-passed above it |
| FM depth | `index_lfo`, `index_lfo_depth` | an FM voice's index moved in time (more FM is buzzier: a growl) |
| Formant (vowel) filter | `fx.formant` | three resonances of the vowels a, e, i, o, u (the bass voice's formants, Csound manual Appendix D, read 2026-11-13) morphing along a list in time with the music: "talking" bass |
| Comb | `fx.comb` | the sound plus itself a moment later, again and again: rings at the note (`key_ratio`) or a set delay, swept by an LFO (the wet, metallic edge) |
| Phaser | `fx.phaser` | four all-pass stages swept between two frequencies, so notches move through the sound |

These answer the operator's question of what makes dubstep "goopy or wet": resonant sweeps, vowels
morphing, glide, comb and phaser movement, FM sweeps, distortion then filtering. With any of the
chain present a voice is processed in mono (a bass sits in the centre).

**Ducking under the kick** (a genre's `sidechain`): a drum line marked `ducks` tells the score the
moment it hits (the composer's own event, exact, with no detector listening), and the roles the
`sidechain` names dip by its depth and come back over its release, a straight line across each block
so the dip never clicks.

## 7e. Deep dubstep

The operator: "We'll even want to consider how we could make music like dubstep." and, choosing
among its kinds, deep, sub-led dubstep first, the heavier styles later as their own choices.
`data/music/genres/deep_dubstep.ron`, the fourth genre:

| Part | Deep dubstep |
|---|---|
| Tempo, feel | 140 bpm in half-time: the snare (and in the drops a clap) on beat 3, so 140 feels like 70; the kick on 1 with a lazy one later in the bar; sixteenth-note hats |
| Sub | a clean sine at the note under everything (the wobble bass's protected sub), ducking 9 dB under each kick and back over a quarter second |
| Wobble | two detuned saws and a square an octave down through a resonant 24 dB low-pass swept in time, eighth notes, eighth notes, eighth-note triplets, eighth notes, bar by bar; a little drive into the filter, a soft shaper half wet after it, a short glide |
| Growl | two-operator FM, its depth moved by a triangle LFO at a rate changing bar by bar, an asymmetric shaper with fewer bits, a formant filter morphing o, a, e, a, a slow phaser; short riffs low down (two to four notes of the Phrygian mode), in the drops only |
| Structure | a 16-bar intro, an 8-bar build (the snare rolling faster under a riser, a beat of silence), a 16-bar drop (the sub drop, the bass and growls), an 8-bar middle, a second build and drop, an 8-bar outro: 80 bars, 137 s, then from the top |
| Harmony | D (or E, G, A, F) in the Phrygian or Aeolian mode: the minor chord, the flat second leaning on it, the fourth, the flat sixth and seventh; chords two to four bars long |
| Instruments | the core set's LMMS hits (electronic kick, punchy snare, layered clap, closed and open hats, the sweep riser and the sub drop), each with a synthesised stand-in; the wobble bass and the growl synthesised (`wobble_bass.ron`, `fm_growl.ron`), as electronic basses genuinely are; a dub pad (`dub_pad.ron`: the dark pad's saws without its own sub, a 2.5 s release), sparse celesta and crackle |
| Level | levelled so one time through its structure measures -18 LUFS, its drop no more than 2 LU over the whole (E6: heavy never means louder than the category) and its intro no more than 5 LU under the drop (measured with the stand-ins: the intro -20.4, the drop -16.6, the whole -17.8) |
| Cost | its drop 0.035 ms a 128-frame block on average, the calm score 0.037 in the same run (the gate: the calm budget, 0.05) |

Pieces by seed work as in the other genres (section 7c): the structure is the piece's form, each
section name a letter (the second drop plays the first drop's chords), each piece its own key, chords
and growl riffs. Only the genre's commonplace building blocks are written anywhere (the 2026-11-12
copyright finding): no artist's recordings, melodies or riffs, no name of any.

## 7f. The oscillators and the drum machine (rungs E5 and E4)

All of it is our own code (`osc.rs`, `wavetable.rs`, `drum_machine.rs` in
`crates/humanity-music/src/`), from published methods, each cited where it is used; every piece is
opt-in data. The measurements behind it are in the record.

**The wavetable** (`wave: Table`, with the synth's `wavetable`). Waves are named `<set>/<file>` as
their set's `waves.ron` lists them (`akwf_core/AKWF_hvoice/AKWF_hvoice_0001.wav`), from the core set
(`data/music/waves/`) or any installed pack (`data/music/packs/<pack>/waves/`). When the data is read
(every time a score starts; nothing kept across runs), each wave's harmonics come from a discrete
Fourier transform of its one cycle and are written out again as tables, one for every half octave of
harmonic count, each wave levelled to a sawtooth's loudness. Playing, the oscillator picks the table
whose top harmonic stays under Nyquist at the note's pitch, so no harmonic folds back. That is Nigel
Redmon's method ("A wavetable oscillator", earlevel.com, Part 2, 2012-05-08), at half-octave steps.
The morph walks the list from `position`, swept by an LFO in time with the music (as E2's) or at a
rate in hertz, over `depth`, and moved by the envelope times `env`. A wave that is missing (a pack
not installed) plays the instrument's `fallback`; a missing wave with no fallback is an error naming
the instrument and the wave.

**Unison and the supersaw** (`unison` on any oscillator). Seven oscillators at the offsets, the detune
curve and the mix curve that Adam Szabo measured on the Roland JP-8000 ("How to Emulate the Super
Saw", KTH, Stockholm 2010), each starting at a random phase at every note, with a high-pass at the
fundamental. Fewer copies keep the centre (an odd count) and the pairs from the outside in; each copy
is panned by its offset (`spread`). A supersaw is `wave: Saw` with seven; a wavetable or a pulse can
be unison too.

**The pulse** (`wave: Pulse`, its `width`, and the synth's `pwm`). High for `width` of the cycle,
polyBLEP at both edges, its offset taken out so the sound stays centred as the width moves; `pwm`
sweeps every pulse's width by `depth` with an LFO in time with the music or a free one.

**The drum machine** (kind `DrumMachine`). One voice of optional parts, so every drum is a file: up to
two TONES (a sine at a ratio of the note, starting `pitch` times sharp and falling over `pitch_s`,
dying over `decay_s`), DRIVE into a soft saturation, a CLICK of low-passed noise, NOISE through a
filter (and a high-pass under it), struck in quick BURSTS for a clap before its tail, METAL (square
waves at inharmonic frequencies through a band-pass and a high-pass), and a CHOKE group (a closed
hi-hat cuts the open one short). The circuits followed are Gordon Reid's "Synth Secrets" descriptions
(Sound On Sound, February, April and July 2002). The hats' six frequencies are our own: the paper
that gives the 808's is on hosts whose robots.txt bars automated readers, so it was not read and no
value of it is claimed. The claps, the rimshot and the cowbell are our own designs.

| Voice | What it is | In a genre |
|---|---|---|
| `kick_808` | a deep sine ringing about a second, 6% sharp at the strike | lo-fi's 808 kit |
| `snare_808` | two tones 1.83 apart over noise high-passed at 1.8 kHz | lo-fi's 808 kit |
| `hat_808_closed`, `hat_808_open` | six squares through a band-pass at 10 kHz and a high-pass at 8 kHz, 70 ms and 550 ms, one choke group | lo-fi's 808 kit |
| `clap_808` | band-passed noise struck three times 10 ms apart, then its tail | house's 808 kit; synthwave's choruses, layered on the gated snare (section 7g) |
| `tom_808` | a sine sliding down from 18% sharp; its pitch is the note | fills in house's 808 kit and synthwave (section 7g) |
| `cowbell_808`, `rimshot_808` | two squares through a band-pass; two high tones, a click and noise | house's 808 kit (the rimshot playing the clave); drum and bass's ghost notes on the rimshot (section 7g) |
| `kick_909` | a sine swept down from 3.2 times the note, driven, with a click | electro swing's 909 kit |
| `snare_909` | two tones falling 35% in pitch, over noise low-passed then high-passed into a band | drum and bass's snare; under house's 909 clap now and then; both genres' build rolls (section 7g) |
| `clap_909` | band-passed noise struck four times 8 ms apart, a roomier tail | electro swing's 909 kit |
| `hat_909_closed`, `hat_909_open` | six squares tuned higher, a brighter band and a little noise, one choke group | electro swing's 909 kit |
| `tom_909` | a sine with a deeper sweep than the 808's, driven, a click | fills in house's 909 kit and drum and bass (section 7g) |

Lo-fi's third kit is the 808 and electro swing's third is the 909. Deep dubstep's pieces draw their
growl (the FM growl, or the wavetable growl by weight 2 to 1) and their pad (the dub pad, or the
pulse-width pad an octave higher). Each voice that stands beside another in a piece is within 2 dB of
it, so a genre keeps its loudness whichever it draws
(`every_new_option_is_as_loud_as_what_it_stands_beside`).

## 7g. The mix's effects, fills, and four more genres (rungs E3 and E6)

All our own code (`fx.rs`, `score.rs`, `composer.rs`, `voice.rs` and `drum_machine.rs`), every piece
opt-in data. What each effect is FOR, and its numbers, come from the production sources the research
read on 2026-11-13
([`electronic-genres-and-synthesis.md`](../reference/research/2026-11-13-instrument-libraries/electronic-genres-and-synthesis.md),
sections 2 to 5 and 7), quoted where they are used.

| Effect | Data | What it does |
|---|---|---|
| Tempo delay | a genre's `delay`: `division` ("1/8." dotted, "1/4", "1/8t" a triplet), `feedback`, `low_cut_hz` and `high_cut_hz`, `ping_pong`, each role's send, `wet`, `reverb` | a recirculating stereo delay line whose time is the note value at the music's tempo (a new tempo glides over 60 ms, as a tape machine's would), its repeats filtered inside the loop (each pass thinner and darker) and softly saturated, so feedback never runs away; ping-pong sends both sides in on the left and crosses each pass to the other side; a share of the repeats goes on into the reverb. Sound On Sound ("Sound Design For Ambient Music", November 2018): "a tape-delay emulation, sync'ed to the project tempo and with the lows rolled off at 600Hz and the highs at 1200Hz" |
| Gated reverb | a genre's `gated_reverb` (`t60_s`, `hold_s`, `release_s`, `wet`) and a drum line's `gated` share | a small dense room (four delay lines and a Hadamard matrix after two all-pass diffusers) with a long decay, so its tail stays level, through a gate the composer opens at each gated hit (its own event: exact, no detector), held open, then closed in a straight line. "Make your own gated reverb effect by heavily compressing a non-linear reverb tail, then placing a noise gate plugin across it to chop off the release" (MusicRadar, 5 August 2020); "a noise gate that cuts the tail of the reverb" (Wikipedia, "Gated reverb", 9 October 2026). The long decay stands in for the compressor: no compressor is built |
| Reverb low cut | a genre's `recipe.reverb_low_cut_hz` | a two-pole high-pass (12 dB an octave) on the reverb's send: "a 6 or 12 dB/octave low-cut filter at 300-400 Hz, to stop the sound getting too muddy" (Sound On Sound, November 2018) |
| A genre's own hall | `recipe.reverb_t60_s` | the reverb's decay over the mood's (ambient's nine seconds) |
| Downlifter | `downlifter.ron`; a structure's `downlifter`, a section's `fall` | noise through a band-pass whose centre falls with its envelope, from about 7 kHz to 250 Hz over three seconds, at the start of a section marked `fall` (out of a drop) |
| Reversed cymbal | a drum machine's `reverse`; `reverse_cymbal.ron`; a structure's `reverse_cymbal` (its `beats`), a section's `swell` | a crash's decay run backwards: it swells from far down to the strike and stops dead (2 ms) exactly on the downbeat of a section marked `swell`, the composer giving it the time to that downbeat |
| Tape stop | a section's `tape_stop_beats` (at most a bar) | over the section's last beats nothing new is struck and the whole score slows to nothing: the score renders on into a short read-back buffer that is read at the falling speed (1 to 0 in a straight line, interpolated), so the pitch, the tempo, the reverb and the delay all fall together, and the level falls with the speed (a playback head's voltage follows the tape's speed); at its end everything the tape held is silenced and the next section strikes afresh. It stands in for a build's silence. "emulating the effect of a tape deck slowing down" (MusicRadar, 30 August 2017) |
| Arpeggio | a genre's `comping.strum_beats` | the struck chord's notes a set part of a beat apart, lowest first, locked to the tempo: a quarter of a beat makes "a simple, ascending four-note arpeggio" (MusicRadar, 5 August 2020) in sixteenths |

A delay whose note value is longer than its line holds at the genre's slowest tempo (1.36 s at 48
kHz) is refused when the data is read, never played short.

**Fills (E6).** A drum line marked `fill` plays only in a phrase's last bar (never a build's, whose
roll is its fill), and from its first hit to the bar's end the other lines rest, except those marked
`under_fills` (house's kick keeps the floor); a line's `notes` list lets its patterns strike several
pitches (`1` to `9`, here high, middle and low toms), and a pattern of rests is a phrase with no
fill (one in three or four, by the piece's draws). The 808 and 909 toms now play fills in house, drum
and bass and synthwave.

**The four genres** (`data/music/genres/`, each a person's choice on the Music page, never a default;
only each genre's commonplace building blocks are written, per the 2026-11-12 copyright finding: no
artist's recordings, melodies or riffs, and no name of any):

| | House | Drum and bass | Synthwave | Ambient |
|---|---|---|---|---|
| Tempo, feel | 120 to 126 bpm, a light swing (0.54) | 170 to 176, straight | 80 to 118, straight | 60 to 68, no beat felt |
| Drums | a piece draws the 909 kit (kick four on the floor, clap on 2 and 4, open hat on every off-beat, closed hats between, now and then the 909 snare) or the 909 kick under the 808's percussion (its clap and hats, a cowbell now and then, the rimshot playing the three-two clave); fills down the 909 or 808 toms | the two-step (the kick on 1 and the "and" of 3, now and then a second), the 909 snare on 2 and 4 (its second an eighth late or early now and then), the 909 closed hat as a ride on every eighth, ghost notes on the rimshot, fills down the 909 toms | the 909 kick on 1 and 3 (or four on the floor), the 808 snare on 2 and 4 through the gated room, the 808 clap layered on it in the choruses, eighth or sixteenth 808 hats, fills down the 808 toms | none |
| Bass | the pulse bass off the beat, syncopated or jumping octaves, pumping under the kick | the REESE (two saws 55 cents either side of the note, a two-stage low-pass sweeping over two bars, a clean sine sub under it), ducking under the kick | steady sixteenths through the chord's root, or octaves, pumping under the kick | none (the mood's drone) |
| Chords and lead | minor sevenths struck short off the beat on the FM electric piano or the supersaw, pumping; a riff in the minor pentatonic on the soft or the gliding lead | the wavetable pad or the soft pad; sparse electric-piano phrases through a dotted-eighth delay | the SUPERSAW arpeggiating each chord (four notes a sixteenth apart, lowest first); the WAVETABLE PAD or the pulse-width pad holding it; the gliding lead in the choruses through a tape-style dotted-eighth delay | the WAVETABLE PAD or the dark pad over the drone; the celesta or the harp, a few notes far apart, through a quarter-note tape delay band-limited 600 Hz to 1.2 kHz |
| Harmony | Aeolian keys: i7, iv7, v7, bIIImaj7, bVImaj7, bVII, a chord a bar or two | Aeolian: i9, iv9, v7, bIIImaj7, bVImaj7, bVII, two to four bars | Aeolian: i (and i add 9), iv, v, bIII, bVI, bVII (the minor chord to the flat sixth, the flat third, the flat seventh), a bar or two | Ionian: Imaj9, Isus2, ii7, iii7, IVmaj7, Vsus4, vi7, four to eight bars |
| Structure | an intro of drums alone (8 bars), the bass joining (8), the main groove (16), a breakdown (8, a downlifter as it begins), a build (8: the 909 snare rolling under the riser, a beat of silence), the drop (16, a reversed cymbal swelling into it), an outro (8, a downlifter) | an intro (16), a build ending in a two-beat TAPE STOP (8), the drop (16, the sub drop), a breakdown (16, a downlifter), a build into a beat of silence (8), a second drop (16, a reversed cymbal into it), an outro (8) | intro (8), verse (16), chorus (16, a reversed cymbal swelling into each), verse, chorus, bridge (8, a downlifter), chorus, outro (8) | a form of two or three sixteen-bar sections (AB, ABC or AABB) |
| Mix | the chords and the bass duck 6 dB under the kick; a ping-pong dotted-eighth delay on the stabs and the riff; the reverb's lows cut at 250 Hz | the bass ducks 6 dB; the reverb's lows cut at 300 Hz | the gated room on the snare and clap (2.5 s decay, open 0.25 s, closed over 30 ms); a five-second hall with its lows cut at 220 Hz; a little tape wow and a 9 kHz low-pass | a nine-second hall, wetter, its lows cut at 350 Hz; a little tape wow |

Pieces by seed work as in the other genres (section 7c): a structure is the piece's form (ambient's
is a form of two or three sixteen-bar sections), and each piece draws its key, tempo, chords, riffs,
kit (house) and voices (the pads, the riff's lead, the bells).

**What remains (E7):** resampling (render a growl and replay it: a buffer that must obey the Dev
page's reuse switch), granular textures and a frozen reverb for ambient, the heavier dubstep kinds
(brostep, riddim) as genres of their own, trance (the supersaw's other home), the reese's own
movement (two filters drifting apart), and a compressor for the gated room should the long decay ever
prove too plain.

## 7h. Seekable pieces and the long arc (built 2026-11-21)

The operator, 2026-11-20: "couldn't we just say, here's how the song will look X minutes out? Then
isn't a 'new song' just a new seed? Would that help us have more complex songs?" The answers given
that day: yes, on the same version of the app and without the adaptive layers; a new song is a new
seed; and yes, being able to compute any moment from the seed is what makes long-range structure
possible. Both halves are built.

**The long arc** (`crates/humanity-music/src/arc.rs`, `data/music/arcs/*.ron`, infinite-of-X). A
genre names an ARC (`arc: Some("song")` in its file); an arc is the stages a piece passes through over
its whole length, planned before a note is played. Each stage says:

| Field | What it is |
|---|---|
| `kind` | Intro, Theme, Develop, Build, Climax, Return or Coda (the page names it; the planner places the climax by it) |
| `share` | its share of the piece's length |
| `energy` | its energy at its start and end (1 = the genre as levelled): velocities follow it (`arc::velocity_of`, 0.4 + 0.6 x energy) and so does how often the riffs, the choir and the heartbeat play (`arc::density_of`, a factor on each role's density) |
| `letters` / `sections` | the sections it plays in turn: letters of a form ("BA"; none: the piece's own form), or for a genre with a structure, section names (each genre plays the names its structure has; none left: the structure between its first and last sections) |
| `roles`, `drums` | the roles that may play in it (instruments entering and leaving over the whole piece) and whether the drums do |
| `key` | `Home` (a bridge may still move, as a form's does), `Away` (the piece's second key) or `Up(n)` (the harmony's key nearest n semitones above home: a lifted climax) |
| `tune` | its sections play their own tunes (the theme stated or returning); otherwise the band improvises over each section's chords, the second half reharmonised |

and the arc's `climax_at` is where the climax stage may begin (a piece's seed picks within it). The
planner (`arc::plan`) scales the shares to the piece's length in bars, places the climax, the stages
before it scaled to end there and the rest to fill the piece, and lays out every phrase: its letter,
its bars (a letter's length drawn once from the plan's seed, so the same letter is as long all piece;
a structure's section as long as the data says), its first bar, its stage, its energy (by the phrase's
middle along the stage), its roles, its key move, and whether it plays its tune (and if the tune was
heard already: a return). A stage gets at least one phrase. The composer's section and bar writers
fill what the plan says. Three arcs ship: `song` (electro swing, lo-fi: an intro on the theme's chords
with the band thinned, the theme stated, a development away from home, a build, the climax two
semitones up at 1.4, the theme's return, a coda), `drift` (the ship's own score and ambient: no
drums added, a gentle swell at 1.2) and `club` (deep dubstep, drum and bass, house and synthwave, by
their sections' names). These are the commonplace shapes of song, jazz and club arrangement (the
2026-11-12 copyright finding); no piece's own arrangement is written anywhere.

**The length** is the piece's: "A new piece" on the Music page (2, 3, 4, 6, 10, and now 20, 30 or 60
minutes, `data/music/pieces.ron`), which reaches the score as `MusicContext::piece_s`; a piece that
plays on (Never, or a chosen piece, a favourite) goes round its arc every `endless_minutes` (8), each
round's improvised sections numbered on from the last so no two rounds reharmonise alike. A context
with no length (offline renders and tests that set none) plays the genre's form over and over: still a
plan (one stage, one time through the form, its tunes the first time), so still seekable. A genre with
no arc does the same.

**The seed scheme** (`composer.rs`, one documented derivation: `piece::mix`, SplitMix64's finaliser
over `a + b x 0x9e3779b97f4a7c15`, every seed a child of the piece's seed S):

| Seed | Is | Draws |
|---|---|---|
| S | the piece (session seed + n x the golden-ratio constant, section 7c) | its key, tempo, lead voices, kit, bridge (`Piece::new`, `mix(S, k)` for fixed k) |
| `mix(S, 0xf0 ^ genre)` | the form | which of the genre's forms |
| `plan_seed(S, genre) = mix(S, 0xa2c0 ^ genre)` | the plan | the climax's place, each letter's length |
| `mix(mix(S, harmony + 0x5ec), letter + 1)` | a section | its chords (the same letter, the same chords), then its tune |
| `mix(section, chorus)` | an improvised time through a section | its second half's reharmonisation |
| `phrase_seed(S, i) = mix(mix(S, 0x9a5e), i)`, then `mix(that, attempt)` | planned phrase i (counted over every round) | its riffs, choir, heartbeat, drum and comping patterns, dynamics (attempt 0, or a later one if it sounds like a phrase of its letter in the mood's no-repeat window) |
| `bar_seed(S, n) = mix(mix(S, 0xba70), n)` | piece bar n | everything decided within the bar: drum syncopation and timing, velocities, pans, the walking bass's choices, the heartbeat's hits |
| `mix(mix(S, 0xda90), bars since the start)` | a bar outside the plan (danger) | the same, not seekable |

Note tags are per bar too (the bar's number shifted 12 bits, the top bit for a bar outside the plan),
so a bar's tags are the same however it was reached (they repeat after 2^19 bars, eleven days at 128
bpm). Three more things made a bar independent of the bars long before it: a beat's start is computed
from its number (`tempo_origin + beats x beat_len`), never summed, so it lands on the same sample at
any distance; a step fires on the first sample at or after its time (it fired up to half a sample
early before, when a block happened to end there, so where blocks fell changed the music); and pads
and choir are VOICED nearest the register's reference voicing (`register_ref`, evenly spaced notes)
rather than led from the last voicing, so a voicing depends on its chord alone (consecutive voicings
still move no voice more than a fourth: the rung 3 test holds), and a phrase's first bass note is
placed from the middle of its register. The no-repeat window (section 7c) is now checked from the plan:
an improvised phrase is drawn again (up to six times) while it sounds like (same key, chords and
fingerprint as any attempt of) an earlier phrase of the same letter within the window, each earlier
phrase recomputed from its seeds, so a seek makes the same choice. Danger moods keep the remembered
history.

**Seeking** (`Composer::seek_to_bar`): plan the piece for the steer as it is, reset to the start of
the phrase before the one bar N is in (its time computed), and compose silently from there to bar N's
first sample. What a phrase plays depends only on the phrase before it, so the next bar played is bar
N exactly as playing from the start would have played it, note for note, sample for sample (the test
compares four genres up to twenty minutes in, and a bar two days in). The work is at most two phrases,
whatever N. The score seeks on the audio thread when the page asks (`MusicContext::seek` now moves a
composed piece too) and strikes again what is held there (the chord, the drone), so the harmony
sounds from the bar; a rebuild of the same piece (`ScoreEngine::resume`) carries on from the bar the
playing phrase began on (the status's `form_pos` is now that bar). Players in one place hearing one
piece need only its seed and when it started.

**What the seed does not decide**: the adaptive layers on top, which steer the composer as they
happen: danger and action (a danger mood plays outside the plan; when it settles, the plan picks up at
the phrase it had reached, so the piece's clock no longer matches the wall clock), a move to another
place's mood (another harmony and its voices over the same plan), a blend or a genre chosen, and the
Music page's Tune (a tempo change re-plans the piece in bars). Same version only: a change to the
composer or the data changes what a seed plays.

## 7b. Danger and action: the score rising with the game

The operator, 2026-11-06: "Let's also see what we can generate for high octane situations like a
meteor storm puncturing a bunch of holes through the ship or an alien invasion."

- **An intensity, 0..1, that the game sets** (a hull breach, a meteor storm, an invasion, combat).
  It is the Dev page's Music card (a slider and a hull-breach toggle) and the `music_intensity` and
  `music_breach` showcase verbs (a rig drives them through the MCP's `game_showcase`). No game system
  raises it yet; they raise the same value when they exist.
- **Bands as data** (`data/music/intensity.ron`): from 0 the place's own mood (calm is wherever you
  are), from 0.35 `tension`, from 0.7 `action`, with a hysteresis of 0.08 so an intensity hovering
  at an edge never flips the band every bar.
- **Transitions never cut.** Rising into a band: on the next beat a STINGER (the big drum and a
  two-note alarm in the bells), a RISER (noise through an opening band-pass) building to the next bar
  line (the one after if the bar is nearly over), and at that bar line the danger mood begins a new
  phrase. Falling back: at the next two-bar boundary, quietly; the long pad envelopes carry the settle.
- **Tension** (D Phrygian, the flat second's dread, and now and then A Phrygian; the hum follows the
  key): taiko on the beat, a second taiko past 0.5, a pulsing eighth-note bass, the bells as an alarm
  (a minor third rocking), a dark pad, a low choir; 84 to 100 bpm rising with the intensity.
  **Action** (D Phrygian power chords, the soft-metal colour): the big drum on the downbeats, a taiko
  ostinato, a backbeat, the taiko's sixteenths from 0.85, low brass stabs on a pattern, a galloping
  bass, the bells' alarm, the choir only at the very peak; 118 to 132 bpm. Both are URGENT moods:
  they play as written in every genre (danger sounds like danger), and the genre keeps only its
  recipe and level.
- **The hum strains in a breach** (`hum_sources.ron`'s `alarm`): louder by 5 dB, its low-pass opened,
  its resonances wavering 25 cents, and a distant two-tone klaxon tuned to the key (A4 and D5, 432.0
  and 576.7 Hz at A = 432), heard through the walls (a low-pass); the alarm follows the intensity
  above 0.35 while the breach toggle is on.
- **Loudness**: a danger peak sits louder than calm (tension about -17 LUFS, action about -16.5,
  calm -18) and under the same -1 dBTP ceiling; the limiter catches the drums' transients (under 1%
  of samples in the meteor storm render).
- **Later rungs**: a danger palette per genre (lo-fi's own tension), game systems setting the
  intensity, a "dread" band under tension for slow threats, stingers per event kind.

## 8. Adaptivity: what steers it

What steers the score today, all from state the game already has (`Inputs` in `src/engine/music.rs`):

- **where it is heard from** (`Hearing`): in the world, on a page opened over the world, or on another
  page (section 12); in the world it plays only aboard the ship;
- **the place and the hour**: the zone's purpose, the room and the ship's local hour choose the mood
  (section 7). A new mood begins at the next phrase, and the long envelopes carry the change;
- **danger**: the intensity (section 7b), which also plays the denser drum lines and raises the tempo
  in the danger moods;
- **other sound**: a chat video ducks the score; a call silences everything (section 12);
- **the person**: their choice on the Music page wins over the place, and danger wins over their
  choice (`choice_now`).

Planned and not built (rung 7):

- **doing**: idle, walking, building (the construction editor open), tending crops, crafting,
  travelling between spaces; turned into an intensity from 0 to 1, smoothed over tens of seconds;
- **events**: arriving home, a harvest finished, a guest at the door: small musical gestures
  ("stingers": a bell motif, a choir swell) placed on the next beat, never louder than the score.

Where the score lands in the mix is always the same: intensity adds and removes layers and changes
the tempo within the mood's range; it never makes a calm score loud.

## 9. Tuning: A = 432 Hz or A = 440 Hz

- One function makes every frequency: `f = a4 x 2^((midi - 69) / 12)`, with `a4` from Settings
  (432 by default, the operator's wish; 440 the other choice). Equal temperament throughout.
- Synthesised voices take the frequency directly. Sampled voices play at
  `rate = f_wanted / f_recorded`; at 432 every sample plays 31.77 cents lower than at 440 (a 1.8%
  slower rate), far too small to change the instrument's character.
- The hum's resonances follow the score's key root at the same tuning (section 11), so the bed and
  the music agree.
- A change of tuning is heard from the next note struck; a note already sounding keeps the pitch it
  began with.

## 10. The optional "tones" layer

The operator asked for "other healing frequencies". The finding found no good evidence that any
frequency heals (Part E2), and the app will not say one does. What is offered:

- A layer of steady, soft tones (the "solfeggio" set as data: 174, 285, 396, 417, 528, 639, 741, 852
  and 963 Hz, plus any frequency typed in), pure or gently shaped, with a slow swell.
- **Off by default.** In Settings under the music, with the words in section 15.
- **These fixed frequencies are not notes of the score's scale** (528 Hz falls between C5 and C#5 at
  either tuning), so a tone under the music would clash. The tone therefore plays only while the
  music is off, and the hum keeps its own key.
- No binaural beats: they need headphones, and the evidence read is mixed; not planned.
- Cost: one oscillator and an envelope, negligible.

## 11. The ship's ambient bed: the hum

**What it is.** A layer beside the music, in its own category (ambience) with its own volume:
turning music off keeps the hum, and turning the hum off keeps the music.

**How it is made** (per channel, per sample; all of it in the sketch, section 19):

1. Brown noise (1/f^2): a leaky integral of white noise, the two channels partly correlated so it
   is wide but not hollow.
2. A high-pass at about 24 Hz (no rumble a speaker cannot play) and a low-pass at about 420 Hz.
3. **Soft resonances tuned to the score's key root and fifth at the chosen tuning** (in the sketch:
   D1, D2, A2, D3, A3, D4 at A = 432 Hz, that is 36.0, 72.1, 108.0, 144.2, 216.0 and 288.3 Hz),
   narrow band-passes added to the noise so it reads as engines and the structure ringing, not
   plain noise. The higher ones matter: a television or laptop speaker cannot play 36 to 72 Hz, so
   the hum must carry something between 100 and 300 Hz to be heard on them at all.
4. A faint tonal line at the low root, two oscillators 0.07 Hz apart, so it beats slowly like two
   engines slightly out of step.
5. **Breathing**: the level and the resonances move slowly with two long cycles (27 and 41 seconds
   in the sketch), never in step, so it is alive but never pulsing.
6. When the score changes key, the resonances glide to the new root over about 8 seconds (a 2.7 s
   time constant). With the music off, the hum keeps the last key (D at start).

**Where it plays.**

- **Aboard the mothership only.** Off the ship, on a planet's open ground or outside the hull, it
  fades out over about 3 seconds; those places get their own beds later (wind on a planet, a suit's
  fans and breathing outside the hull), as data chosen by place.
- **Louder and lower near the engines**: hum sources are data (`data/audio/hum_sources.ron`: kind,
  the ship's part it stands at, strength, colour), so any number can exist (a drive, a reactor, life
  support fans). Each source's contribution falls with distance (about 6 dB per doubling past 4 m,
  plus `wall_db`, 6 dB, per room boundary crossed), and all of them together add at most
  `max_boost_db`, 12 dB. Near a strong source the low-pass drops (420 Hz toward 250 Hz) and the lowest
  resonances rise.
- **A source names a part of the ship, never a place** (2026-12-22, BUG-616): the game generates the
  ship ([ship-generator.md](ship-generator.md)) and finds where that part stands each time it reads
  the music data (`place_hum`, `src/engine/music.rs`), so a change to the ship moves the hum. The
  drive and the reactor pair both stand at the disc at the stern (`stern_disc.disc_frame`), about
  4.8 km from the home, so at home only the everywhere-hum is heard. When the ship has parts of their
  own for them, only the ids in the file change. A part the ship lacks is silent and named in the log.
- **Softer in small rooms**: level from the room's volume (its `RoomBounds`), from about -4 dB in a
  cabin-sized room (25 m3) to 0 dB at 2,000 m3 and over.
- **Smooth between spaces**: every target is approached with a 2.5 second time constant, so walking
  through a door is a crossfade, never a step.
- **In a breach it strains** (section 7b).

**What it does not claim.** Brown noise has popular claims for focus and sleep; the finding (Part
E4) found no studies of brown noise for attention, very low quality evidence for continuous noise
as a sleep aid, and no difference in arousal between white, pink and brown noise. The hum is there
because a ship should sound like a ship. It is quiet by default (about 18 LU under the music in the
sketch), because Riedy and colleagues note continuous noise "may also negatively affect sleep and
hearing".

The audio thread's budget for it is 0.02 ms per 128-frame block (section 14).

## 12. Menus, the world, and the app's other pages

Where the music is heard from decides what plays (`hearing` and `gains` in `src/engine/music.rs`):

- **In the world, aboard the ship**: the place's mood, and the hum. Off the ship nothing plays.
- **On a page opened from the world** (Escape, or a key such as the inventory's): the world's music and
  hum keep playing 6 dB down (`OVER_WORLD_DB`), as if through a door, until the person moves on to
  another page or goes back in.
- **On any other page** (the title screen included): the score plays from the app's start and all
  session when "Music on the app's pages" is on, which it is by default (the operator, 2026-11-11:
  "Play on the app pages as well."). There is no hum on a page.

Not built (rung 4): the game's own menus playing the `menu` mood (a page plays the default mood, or
the night watch at night; a person can choose the `menu` mood on the Music page), and the low-pass
"as if heard through a door" on a page over the world.

## 12a. Other sound, and how a new score takes over

- **A chat video wins** (BUG-269): while any chat video's sound plays (on the app's screen, docked,
  in its Full window, or on a screen in the world: `ChatVideos::sounding`), the score sits 12 dB
  under itself (`VIDEO_DUCK_DB`), going down within 1 dB of that in 0.3 s and coming back in 1.5 s
  (`DUCK_DOWN_S` 0.08 s and `DUCK_UP_S` 0.5 s). The hum is not ducked. The Media page's player does
  not duck it yet.
- **A call silences it all**: while a 1:1 call or a voice room is live, and while a call rings either
  way, the music, the tones and the hum are silent, not ducked (`Inputs::voice_live`, read in
  `gains`). A phone's loudspeaker reaches its own microphone and neither app cancels echo yet, so any
  music playing during a call would be sent to the other person. When echo cancellation exists, a
  duck of about 9 dB under a voice can take this silence's place. Held by
  `music_tests::a_live_call_or_voice_room_silences_the_music_tones_and_hum`.
- **Interface clicks and notifications** pass over the score untouched.
- **The build runs on a worker thread** (BUG-270): `engine::music::build` reads the data, chooses and
  decodes the recordings (on up to four threads, `decode::decode_files`) and resolves them, while the
  frame only starts it, polls it and starts the score when it is done. With reuse on, decoded
  recordings are kept between builds until what is installed changes or the music is let go.
- **When the new score takes over** (`Take`): another genre, or the person's choice, at the next BAR
  (BUG-297: it once took up to a minute); a new piece, or a rebuild, at the next PHRASE. The old score
  fades out over 1.5 s. A build for a genre no longer chosen is dropped.
- **What asks for a build**: a new piece, a change of choice, a pack installed or removed (BUG-266),
  a change of the genres in use (only their parts' recordings are decoded), and, with the Dev page's
  "turn off all reuse" switch off, once every phrase (BUG-267), so nothing stale survives a phrase.
- **A sound not wanted for 30 seconds is let go** (`LET_GO_S`), with its memory.

## 13. Loudness

- **The targets are the app's** ([loudness.md](loudness.md), `data/audio/loudness.toml`): music -18
  LUFS, ambience -26 LUFS, and no output over a true peak of -1 dBTP.
- **Each mood and genre carries a `level_db`** that puts it at the music target within 1 LU, measured
  with `just music-render` and held by the crate's tests. Change a mood or a genre and level it again.
- **Calm means a narrow range**: a loudness range of 6 LU or less, and no change of more than about 3
  LU within a second of short-term loudness.
- **Danger sits a little louder**: tension about -17 LUFS, action about -16.5. A drop is never more
  than 2 LU over its whole piece, so heavy is not louder. A soft limiter at -1 dBTP is a safety net,
  never the sound.
- **The hum** at gain 1 in an open space is at the ambience target; at its default level (0.35) it is
  about 17 LU under the music.
- **The person's own sliders sit on top**: Master, Music, Ambience, and the Ship hum's level.
- **Not built (rung 5): the score metering itself** (the BS.1770 meter on its own output, trimming its
  gain toward the target over tens of seconds, at most 1 dB per 10 s). It would close the gap measured
  on 2026-11-07: with recordings in place of the synthesised voices they were levelled with, the calm
  moods came out 1 to 2 LU under the target.
- Nothing is cached: if any measured value were ever reused across frames it would obey the Dev
  page's "turn off all reuse" switch.

## 14. The budget

| Where | Budget | What it is now |
|---|---|---|
| Audio thread, score | average 0.05 ms per 128-frame block (2% of one core); worst block 0.25 ms (10%) so the sound card never runs dry | the calm score 0.037 to 0.048 ms; each genre's busiest stretch at or under 0.05 |
| Audio thread, danger | over the calm budget, accepted for the moments of danger | tension about 0.08 ms, action at its peak about 0.13 with more than 40 voices |
| Audio thread, one voice | 0.02 ms, the whole bass toolkit on one note included | the dearest, the wavetable growl, 0.014 |
| Audio thread, hum | 0.02 ms per block (under 1%) | 0.006 ms |
| Voices | 64 at most; the calm moods use 12 to 24 | The pool is fixed; the composer drops the quietest voice first |
| Seeking, planning | inside the worst block | any bar in about 80 microseconds, however far in; a 60-minute piece planned in about 9 |
| Game thread | under 0.05 ms per frame | Building a `Copy` context and writing it to kira's channel |
| Memory | synth only: under 2 MB; with recordings: under 64 MB decoded | a long recording holds only its attack (half a second) and its notes stream the rest through 32 rings (4 MiB in all, section 23) |
| GPU | none | Nothing in the music touches the GPU |
| Network | none, ever | Each player's game composes its own music; nothing is synchronised |
| Disk | under 30 MB shipped | the core set is 12.9 MiB; the packs are downloads |

The measurements behind these, all on the operator's i7-8700K, are in the record.

**How the gates measure on a shared machine** (`crates/humanity-music/src/tests_cost.rs`). A block's
time includes whatever else the computer is doing, so a plain timing fails beside another program's
build. Two things make the gates fair. Each piece is rendered from scratch several times and each
block's time is its FASTEST across those renders: the engine is deterministic, so an expensive block
stays expensive every time, while an interruption would have to strike the same block every time. And
every gate times a YARDSTICK among the subject's own blocks (fixed arithmetic that shares no code with
the engine) and divides by how much slower than quiet the yardstick ran, never by less than 1, so a
quiet machine holds every figure exactly. The limits: under an extreme memory load the engine reads
low, so there a regression has to be bigger to fail. Two judgements need a quiet machine, and
`just music-quiet-budgets` waits for one: streamed notes within a quarter of notes held whole, and
the yardstick's own quiet figure (a new compiler can change it).

## 15. Settings, and the words

**One place chooses what plays:** the Music page ([music-page.md](music-page.md) section 4). The
operator, 2026-11-14: "When I go to the settings it plays one music and when I go to the music page it
goes to another. We should have one place ideally". The genre, the mood, the seed, the blend, "A new
piece" and the tuning of a piece are there, kept in one state, `MusicSettings`
(`crates/humanity-music/src/settings.rs`, config.json's `music` object), that the score, the page and
Settings all read. Settings > Music (`src/gui/pages/settings_music.rs`) sets only how the music
sounds. The words are `settings.music.*` in `data/i18n/en.json`:

| Control | Key | Default | Words |
|---|---|---|---|
| What plays | `settings.music.what_plays` | | what is playing now, in the Music page's words, and the "Choose the music" button that opens it |
| Music (switch) | `settings.music.music_on` | on | "The game's own calm music, composed live as you play. It never repeats." |
| Music on the app's pages | `settings.music.music_on_pages` | on | "Plays the game's music on the app's pages too, from the moment HumanityOS opens and all session, not only in the game. It plays alongside your own music player, each at its own volume in Windows, so turn this off if you would rather have the pages quiet." |
| Tuning | `settings.music.tuning` | A = 432 Hz | "The pitch every note is tuned to. 432 sounds very slightly lower than the usual 440. A matter of taste: no health effect is claimed." |
| Ambience Volume | `settings.music.ambience_volume` | 0.6 | "Background sounds of places, like the ship's hum. Separate from the music." |
| Ship hum (switch) | `settings.music.ship_hum` | on | "The soft sound of the ship's engines and structure while you are aboard. Louder near the engines, quieter in small rooms." |
| Ship hum level | `settings.music.ship_hum_level` | 0.35 | "How loud the ship's hum is among the background sounds. It follows Ambience Volume and the dial for everything, not the music's volume, so the hum stays when the music is off." |
| Tones (switch) | `settings.music.tones_on` | off | "Steady tones some people like to listen to. Some people find these tones calming; there is no good evidence that they heal. They play only when no music is playing." (Today they play only while it is off.) |
| Tone | `settings.music.tone_hz` | 528 | the named frequencies of `data/music/tones.ron` and a number field: "The tone's pitch in hertz." |
| Tone volume | `settings.music.tone_volume` | 0.3 | "How loud the tone is." |

Music Volume and Even out loudness are in Settings > Sound.

Every word a person reads about tuning, tones and the hum is in this table; nothing anywhere else in
the app may say more (no "healing", no "432 Hz is natural", no "brown noise helps you focus").

Two controls of the first plan do not exist: Quiet gaps ("Moments of silence between pieces of
music.", rung 7) and "Lower music while people talk" (a call silences the music instead, section 12a).

## 16. Dev tooling (permanent)

- **The Dev page's Music card** (`src/gui/pages/dev_music.rs`): the danger knob (an intensity slider,
  a hull-breach switch, "Restart the music", which reads the files again), and what the music is doing:
  the mood and the place's mood, key, tempo, phrase and bar, voices, the audio thread's mean and worst
  block, the hum's level, cutoff and alarm, the zone, the piece's seed and section, and the memory its
  recordings and rings take.
- **The showcase verbs** `music_intensity` and `music_breach` reach the knob from a rig.
- **`just music-render <mood> <genre> <seconds>`** renders the real engine offline to a WAV (never
  into the repository) and reports its loudness, true peak, loudness range, tuning and cost. Options:
  `--a4 440`, `--seed N`, `--out PATH`, `--blend GENRE:T`, `--intensity V`, `--ramp "S:V,S:V"` (the
  danger over time), `--hum`, `--breach`, `--stems` (each role against the whole), `--favourite` (a
  favourite's share code, rendered exactly as the page exports it).
- **`HUMANITY_MUSIC_SEED`** fixes the composer's seed for rigs and tests.
- **`just music-quiet-budgets`** judges the budgets that need a quiet machine (section 14).
- **To listen to instruments and pieces**: the ignored test `pieces_to_listen_to` takes
  `instrument:<id>` items and a genre's pieces (`deep_dubstep:1:melody=wavetable_growl`,
  `lofi:1:kit=808`).
- **The Music page** is the person's side of this: explore, tune, keep, export and see the music
  ([music-page.md](music-page.md)).
- **Not built (rung 5):** `music_state` and `music_force` on the dev IPC and MCP, buttons that force a
  mood or a stinger, and the live loudness against its target.

## 17. What we will not build, and why

- **No health claims, anywhere** (evidence, not law): the finding read every trial it could find and
  none supports them.
- **No AI music generation in the app**: the one openly licensed model read (Magenta RealTime) would
  share the GPU with the renderer, and generated audio cannot follow the tuning or the place the way
  the live score does; the services read either forbid commercial use on free tiers (Suno) or could
  not be read (Udio) (finding, Parts B and C). This is a licence and budget reason; if a player asks,
  the Credits page can say so. Since 2026-12-22 a second openly
  licensed model is known, ACE-Step 1.5 (MIT; its training data is its makers' claim, unchecked). The
  GPU and live-score reasons stand
  ([the scan](../reference/research/2026-12-22-ai-game-skills/README.md)).
- **No Sonatina Symphonic Orchestra or Philharmonia samples inside the app**, because their licences
  forbid shipping them as samples (a licence, the finding A6 and A7). Nobody meets this on screen;
  it is recorded here and in the finding.
- **No binaural beats** (section 10).

## 18. Contributions

- Composers can add moods, motifs, chord graphs and instrument presets as data, and recorded stems
  or sample sets, under **CC0 1.0**, listing every sample library, plugin and AI service used
  (finding, Part D and its judgement calls). CC BY 4.0 is accepted only with a credit line in
  `CREDITS.md`; NonCommercial and share-alike are not.
- A choir recorded by volunteers singing "ah", "oh" and "oo" on a few notes under CC0 would replace
  the synthesised choir's weakest point.
- In-app, the Music panel grows an editor (rung 10) so moods can be shaped without a text editor.

## 19. The direction sketch

`scripts/music-sketch.js` (`node scripts/music-sketch.js --outdir <folder>`) renders a 90-second
"mothership calm" with no samples and no models. It was made on 2026-11-06 to hear the direction
before the engine existed, and stays as the reference the engine was first compared against. It is a
sketch, not the engine: it plays one written progression. What it measured, and what the engine's
first renders measured beside it (19a), are in the record.

## 20. The rungs

Each rung is built, tested (every new test seen red first, its red evidence in the test's comment)
and shipped before the next. The rungs as first planned, with their tests, are in the record.

| Rung | What it is | State |
|---|---|---|
| 1 | The score's skeleton plays aboard | built 2026-11-06 |
| 2 | The hum and the Ambience category | built 2026-11-06 |
| 3 | The composer: chord graphs, motifs, moods, places | built 2026-11-06 |
| 4 | Menus and the world, and ducking | partly: the page over the world, the video duck, the silence in a call, music on the pages. To come: the game's menus and character showroom playing the `menu` mood and flowing into the world's in the same key, the low-pass "through a door", the Media page's player ducking the score |
| 5 | Loudness and the Dev panel | partly: the Dev card and `just music-render`. To come: the self-meter and slow trim (section 13), `music_state` and `music_force` |
| 6 | Recorded instruments | built 2026-11-06, streaming from the disk 2026-11-14 (section 23). To come: streaming a looped recording |
| 7 | Intensity, stingers, quiet gaps, tones | partly: danger's stinger and riser (7b), the tones. To come: game systems raising the intensity, what the player is doing, small gestures for events (section 8), quiet gaps |
| 8 | The soft-metal colour and the soprano | not built: the guitar through our own amplifier and cabinet, drop-tuned sub drones, half-time drums only in lift moments, a formant soprano line with glides and vibrato. Tests: drums only above an intensity threshold; the guitar never above the pads |
| 9 | The website | not built: the crate compiled to WebAssembly in an AudioWorklet, the same controls saved in the browser, the same seed giving the same notes as native. Until then the website plays no music and its settings say so |
| 10 | Making music in the app | not built: an editor for moods and motifs with live reload, and a guide for contributing CC0 moods, presets, stems and recorded choirs. The operator is content for it to wait (below, "Not a DAW, for now") |
| E1 to E6 | The electronic rungs: structure, the bass toolkit, the mix's effects, the drum machine, the oscillators, four more genres | built 2026-11-13 and 2026-11-14 (7d to 7g) |
| E7 | Resampling, granular textures, brostep, riddim, trance | not built (7g, "What remains") |

## 21. Decisions, and what is still open

Decided by the operator:

- **Real instruments come from CC0 sample libraries played live by our own engine** (2026-11-06:
  "Awesome, let's build up our free library."). Each download is still asked first.
- **Music plays on the app's pages by default** (2026-11-11: "we should have the music start playing
  when HumanityOS starts", and, asked whether it should stop at the first trip into the world, "Play
  on the app pages as well."). One switch, "Music on the app's pages".
- **Which genres came first**: electro swing at 128 bpm (2026-11-12), then deep, sub-led dubstep with
  the heavier styles later as their own choices (2026-11-13).

Built on the recommendation, no answer asked for or recorded since:

- **No AI-generated music**, in the app or offline (section 17).
- **The tones play only while the music is off.** Retuning the whole score to a chosen tone would mean
  an A of about 444 Hz for 528, which works against the choice of 432.
- **The hum about 17 LU under the music.** Say so if it should be more present.
- **The danger moods' cost**, 2.5 times the calm budget at the peak, for the moments of danger. The
  taiko is the first thing to make cheaper if a rig shows trouble during a storm.

Still open:

- **A recorded choir from volunteers under CC0**: recommended, later (section 18).
- **Public-domain recordings (old 78s) as sample sources**: not without a dated legal finding first.
- **Where the hum's sources go** on the generated ship (section 11).

Section 22, a list of what the first design left out, is in the record.

## 23. The free instrument library

The operator, 2026-11-06: "Awesome, let's build up our free library." and "Let's go all in. Then in
the settings we can have a section for filling out the instrument list, kind of like we do with the
star catalog and skybox." Also: "Could we deep drums and steel drums. Let's just keep focusing of 432
Hz." And on 2026-11-13: "I'm interested in having all the instruments."

**Where they come from.** The libraries are downloaded whole to a folder outside git, each verified
and recorded with its size, SHA-256, source and licence text in
[`docs/reference/instrument-sources.md`](../reference/instrument-sources.md). Libraries under CC0 may
go anywhere; libraries that need a credit line (CC BY) go in optional packs only, never in the core
set; share-alike and NonCommercial libraries are left out. The libraries found and not yet taken, each
ranked with its licence quoted:
[2026-11-13-instrument-libraries](../reference/research/2026-11-13-instrument-libraries/README.md).

**The pipeline** (`just instrument-packs`, `scripts/instrument-packs.js`, recipes in
`scripts/instrument-recipes.json`): per instrument it keeps the samples the recipe asks for, trims
silence and long tails, **measures each sample's pitch** and encodes **Ogg Vorbis** (bitexact, so a
rebuild is byte for byte the same). **Nothing is retuned on disk**: each zone records the frequency it
was recorded at and the engine plays it at `note_hz(key, a4) / recorded_hz`, section 9's rate, so A =
432 and A = 440 both come from the same files. Where a library names its notes an octave out, the
measurement catches it and the definition's `tuning_note` says so. **Wave sets** (the AKWF single
cycles) are kept as the library's own PCM bytes, because a lossy codec smears a 600-sample cycle
(`src/instrument_packs/waves.rs`).

**The sets** (sizes, checksums, and each instrument's velocity layers, round robins, samples and
seconds: `data/music/packs.ron`). The core set ships in the app; each pack is one archive, a GitHub
release asset under `assets-instruments-1` (`docs/ai/release.md`, "Instrument packs"):

| Set | Size | What it holds |
|---|---|---|
| **Core**, in the app | 12.9 MiB | 34 instruments, small cuts: upright piano, concert harp, vibraphone, glockenspiel, tubular bells, wine glasses, violins, cellos, solo violin, plucked double bass, steel pan, bass drum, trumpet, trombone, clarinet, tenor saxophone, the Gretsch and Martin guitars, a jazz guitar, an electric bass, accordion, ukulele, twelve electronic hits and risers; and 207 AKWF single-cycle waves |
| **Keys** | 222.7 MiB | 25: Steinway B and Kawai grands, four uprights, five harpsichords, the pipe organ, the Renaissance organ, the TX81Z's FM piano |
| **Strings** | 67.6 MiB | 22: violin, viola and cello sections and the double bass, each held, plucked, spiccato and tremolo; the solo violin the same; the concert harp whole |
| **Orchestral winds and brass** | 104.8 MiB | 49: French horn, trumpet, trombones, tuba, flute, piccolo, oboe, clarinet, bassoon, tenor saxophone, saxello, four baroque recorders, each in its ways of playing |
| **Mallets and bells** | 39.2 MiB | 15: vibraphone (soft, hard, bowed), xylophone with three mallets, tubular bells, glockenspiels, the bell tree, the steel pan with all its takes |
| **Guitars** | 41.2 MiB | 7: both hollowbody electrics with every layer and take, and the Martin uncut |
| **Percussion and deep drums** | 130.8 MiB | 260: Big Rusty Drums whole, and every VCSL drum and small percussion instrument and way of playing it |
| **Band and jazz** | 37.6 MiB | upright bass, alto and baritone saxophones, tuba, electric bass, honky-tonk piano, jazz guitar |
| **Brushes and jazz drum kits** | 3.7 MiB | a jazz kit with sticks, a brushed kit |
| **Folk and world** | 42.5 MiB | 39: bagpipe, steel pan version 2, the Hang, folk harp, dan tranh, psaltery, kalimbas, mbiras, balafon, ocarinas, harmonicas, the didgeridoo |
| **Synth waves** | 9.1 MiB | all 4,358 AKWF single cycles |
| **Electric pianos** (credited, CC BY 4.0) | 5.4 MiB | Wurlitzer EP200, Yamaha CP80, Hohner Pianet T |
| **Choir** (credited, CC BY 4.0) | 16.6 MiB | sopranos, altos, tenors and basses singing "ah" |

A pack instrument that is the whole recording of a core one names it (`full_of`), and a data test
holds each such pair to more layers, round robins or samples, or longer ones. A credited pack names
its `data/credits.ron` rows. No CC0 recording of a real taiko was found
([2026-11-06-steel-pan-and-deep-drums.md](../reference/findings/2026-11-06-steel-pan-and-deep-drums.md)),
so the danger moods' taiko is synthesised.

**Settings > Sound > Instruments** (`src/gui/pages/settings/instruments.rs`): the core set (always
installed), then each pack with what it holds, its size, its licence in plain words, Download or
Remove with progress, and for each instrument the part it plays and what plays that part now. A set
of more than 12 instruments folds its list under a count. A download is checked against its SHA-256
before anything is unpacked and swapped in whole (`src/instrument_packs/install.rs`); a damaged one is
refused and deleted.

**Always music.** Each instrument names its `part` (`data/music/parts.ron`, 417 parts, one per way of
playing, shared where instruments are alternatives) and a `rank`; for each part the best installed
instrument plays (`instrument_packs::library::InstrumentLibrary::choose`), else the part's
`fallback_part`, else its synthesised voice. A sustained part's recordings made without loop points
are held by a crossfaded loop. A part no mood or genre plays yet is marked `not_used_yet` (371 of
them today), and Settings says so; a data test holds the marks to the music.

**Not a cache.** An installed pack is data the person chose to install: never worked out again from
anything, checked against its published checksum before it lands, and removing it changes what plays.
Decoded samples kept in memory obey the Dev page's "turn off all reuse" switch
(`instrument_packs::samples::SampleBank`).

**Memory: long recordings stream from the disk** (`humanity_music::stream`,
`data/music/streaming.ron`). A recording longer than 2 s that a note plays straight through (no loop
of its own, a part that does not sustain) keeps only its ATTACK in memory, its first half second, and
a worker thread decodes the rest just ahead of the note into a ring buffer for that note, as
disk-streaming samplers do (sfizz, the open SFZ player, was the reference).

- **The rings:** 32 (the budget), each 32,768 frames (0.68 s), 4 MiB together, made once. A note
  claims one with a compare-and-swap and gives it back when it ends; each ring has one writer (the
  worker) and one reader (the note), so it needs no lock and the audio thread neither allocates nor
  waits.
- **Exact:** the worker decodes each file from its start and lets its attack go (a Vorbis packet
  depends on the one before it, so seeking would not give the same frames), so a streamed note is
  the whole-file note to the bit, interpolation across the attack's end included.
- **When the stream cannot keep up** (the disk stalls, or all 32 rings are in use), the note sees
  that its frames will run out within a block and a fade and fades out over the frames it has (20
  ms), so it plays its attack and a release, never a click. Offline renders (the Music page's export,
  the tests) wait for the worker instead (`ScoreEngine::set_offline`).
- **What stays whole:** a looped recording (its loop is read at will) and every recording of a part
  that sustains (the strings' crossfaded loop). The full strings pack's held notes are up to 30 s
  each and stay whole for now: streaming a loop is the next rung.
- **Not a cache:** a ring is refilled from the file for every note, and the attacks obey the reuse
  switch exactly as whole recordings did.
- **What it saves:** the full Steinway holds 14.6 MiB in place of 452, and lo-fi's build that decodes
  its recordings takes 1.5 s in place of 21 (measured 2026-11-14; the record has the rest).
- **Shown:** Settings > Sound > Instruments says, for the core set and each installed pack, the
  memory its parts take while they play (the instruments the music would choose, each recording's
  length read from its file's header, nothing decoded) and what it would take held whole; the Dev
  page's music card says the playing score's memory, its recordings and its rings, and how many notes
  stream now.

**The website** plays no music yet (rung 9), so it has no Instruments list; it mirrors this one when
it does.

## The operator on electro swing (2026-11-13, after v0.1558.0)

What of those messages still decides something; all of them, in full, are in
[the record](../history/2026-11-music.md#the-operator-on-electro-swing-2026-11-13-after-v015580).

- **Pieces by seed, accepted.** A new piece every 4 minutes by default, returning sections for the ship's own score too, and the 2 s overlap of two keys at a change: "Sounds good." Full-length instruments: "I'm interested in having all the instruments." (optional packs of every layer and round robin of the approved libraries).
- **Room for the full-length instruments.** Asked the same day, among the home room program's questions, about the full-length packs, estimated at 3 to 6 GB: "That's plenty small. I'd be willing to put 20GB to procedural music instruments." So the optional packs may grow to 20 GB on disk in all before their size is a question for him. (Moved here on 2026-12-20 from the home room program, folded into [home-grid.md](home-grid.md) section 17.)
- **Not a DAW, for now.** On editing what the engine made (lock, regenerate, edit notes, hum a motif): "I love the idea of eventually making it a full holistic tool but, I'm okay with keeping it simple while we develop more important things. We mostly just need the music for the game right now but, we might find tracks we like. I'm okay with exporting and editing in another app until we're much further along in development and are looking for things to expand beyond their first stage of development." So the Music page stops at explore, tune, keep, export (WAV, then MIDI and stems) and see; editing waits.

## The operator's wishes of 2026-11-16

- **Beethoven and Grieg in the game** ("For the music, could we somehow play music like Beethoven? I'd
  love to hear In The Hall of the Mountain King by Edward Grieg in-game."): written music is the score
  player's job, built since 2026-11-20 ([score-player.md](score-player.md)). A genre in a composer's
  STYLE (Romantic harmony, an orchestral palette, a sonata-like form) needs no score and fits the
  genre system as it is; none is written yet.
- **The choir singing the Humanity Accord as vowels** ("Could we say, use the Humanity Accord as a
  template to generate that kind of music for Humanity OS?"): not built. The choir's formant voice
  grows from "ah" and "oh" to the five vowels, each syllable of the Accord keeps its vowel, one per
  melody note, and the line being sung scrolls on screen like a karaoke line. No AI: it is synthesis.
  Its hooks are in score-player.md section 11.

Both messages, and the third that made them a goal, are word for word in
[the record](../history/2026-11-music.md#the-operators-wishes-of-2026-11-16-not-built-each-needs-its-plan).
