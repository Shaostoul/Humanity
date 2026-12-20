# Voice messages

**Status (2026-12-08): rung 1 built in both apps.** Gap C4 of the village pilot
([mobile-pilot.md](mobile-pilot.md)). The format scan behind it, with its sources:
[docs/reference/research/2026-12-08-voice-message-encoding/](../reference/research/2026-12-08-voice-message-encoding/README.md).

A voice message is a short recording sent into a direct message or a group, played back with a
row under the message: Play or Pause, how far it has played, its length and who sent it. It is the
sound and nothing else: no transcription and nothing that needs a model (CLAUDE.md, "AI is
optional"). It is sealed exactly as any private file is, so the server holds only ciphertext.

## 1. The whole plan

Written in full first, so the first rung is a rung of the real thing (CLAUDE.md, "Plan the whole
feature, build it in rungs").

| Part | Rung 1 (built) | Later rungs |
|---|---|---|
| Where | direct messages and groups, where files are sealed | a voice message to a server's room is not offered: room files are public files, and a voice is personal. The Voice button is simply not there |
| Recording | hold Voice to record, let go to send, slide away before letting go to cancel; a short tap records without holding until Send (or Voice again) or Cancel; Enter or Space on the focused button does the same; the length and the longest shown while recording; a level meter | lock-while-holding (slide up), a pause in the middle, a listen-before-sending step |
| Encoding | Opus, mono, 48 kHz, 20 ms frames, at one of the levels in data/chat/voice_messages.json (12 kbit/s "Smaller", the default; 16 kbit/s "Clearer"), chosen in Settings > Files in messages | more levels are a line of data each; a "cellular / Wi-Fi" automatic choice |
| Format | ONE format, Ogg Opus (RFC 7845), `audio/ogg`, `voice-message.opus`; the website rewraps its WebM recording into Ogg before sending | none expected |
| Length | at most `max_seconds` (300) and `max_bytes_per_second` (3,400), both data; below `min_ms` (700) a recording is not sent ("too short") | a server-chosen longest, below the data's, if a server wants it |
| Sending | the sealed attachment path (a fresh key per file, `?encrypted=1`, the key inside the `[[hum:file:v1]]` marker), the marker carrying `"voice":{"ms":N}`; one upload at a time (a voice message waits for a file still going) | a queue of several |
| Reach | the `voice_message` kind in "Who can reach me", its own row (default Friends), held by the relay (the `dm_put`'s flag) and by the recipient's app (its own row, whatever the flag said) | |
| Playing | nothing fetched until Play; fetched, opened and decoded on a worker; played through the app's mixer at the master volume; one at a time; a click along the bar jumps | playback speed (1.5x, 2x), the next one playing on, a "played" mark |
| Phone | the call gate's microphone card first (Android's permission), in a voice message's own words; nothing records by itself once allowed | |
| No microphone | said in words: what is needed, what was found, and that typing works | |

## 2. The format, and why

From the scan: MediaRecorder in every engine records WebM with Opus inside (Chrome, Edge and
Samsung Internet by default, Firefox when asked, Safari from 18.4); only Firefox records Ogg. Ogg
Opus plays in Chrome, Edge, Firefox and Safari 18.4 or newer. The desktop must never need an AAC
decoder, and Ogg is the container the Opus RFC names. So:

- **The desktop and the phone app** encode with the calls' libopus (`src/net/voice.rs`
  `Encoder::for_messages`: VOIP mode, the voice signal hint, the chosen bitrate, no FEC) and write
  Ogg with `src/net/ogg_opus.rs` (no new crate). The pre-skip is the encoder's look-ahead; the last
  page's granule position trims the padding of the last frame, so a file decodes to exactly the
  samples recorded.
- **The website** records `audio/webm;codecs=opus` and rewraps the same Opus packets into Ogg in
  JavaScript (web/shared/ogg-opus.js): no re-encoding, no WebAssembly, nothing downloaded. A browser
  whose MediaRecorder cannot record WebM Opus says so (`voice_note.web_cannot_record`) and offers
  typing; it never sends AAC or anything else.
- **The reader on both sides is strict** (one stream, checksums, the header pages in place, granules
  that only grow, an end-of-stream page, a valid end position). A file that breaks a rule is
  refused with "This voice message could not be played", never half played.

Size: at 12 kbit/s a minute is about 95 KB; at 16 kbit/s about 125 KB (the Ogg pages add about 80
bytes a second; Settings says both). The longest message at the larger level, plus the 16 bytes
sealing adds, fits the smallest private-file limit a server may set (1 MB).

## 3. How it fits the existing pieces

| Piece | File |
|---|---|
| The rules (levels, longest, least, the tap time, the slide distance) | data/chat/voice_messages.json, read by `src/net/voice_note.rs` `rules()` (the website: web/chat/chat-voice-notes.js) |
| Ogg Opus reading and writing | `src/net/ogg_opus.rs` |
| Encoding, decoding, the recorder thread | `src/net/voice_note.rs` (`encode_pcm`, `decode`, `Recorder`) over `src/net/voice.rs` (the calls' microphone path: `find_device`, `build_input`, `Resampler`, `InputProcessor`; on Android cpal's input stream asks for the voice-communication source, vendor/ndk) |
| The Voice button, the recording bar, the send, the player row | `src/gui/pages/chat/voice_note.rs`, drawn from `composer_tools.rs` (the button), `composer.rs` (the bar), `rows.rs` (the player), `modals.rs` `draw_call_bar` (`tick`, every frame on every page) and `engine/frame_audio.rs` (`sync_sound`) |
| The sealed upload | `attach_send.rs` `run_voice` (`run`'s sealed path, then the voice marker) |
| The marker | `src/net/dm_pq.rs` `build_voice_marker`, `file_marker_voice_ms`; the shared fixture scripts/tests/fixtures/file-marker-voice.json |
| The `dm_put` flag | `src/gui/pages/chat.rs` `build_dm_puts` (`voice_message: true` when the text is a voice marker) |
| The relay's gate | `src/relay/handlers/reach.rs` (`Kind::VoiceMessage`, `DmAsk::VoiceMessage`), `src/relay/relay.rs` (`DmPut.voice_message`) |
| The recipient's own check | `src/engine/reach.rs` `file_if_refused_in` (a voice marker meets the `voice_message` row) and `on_reach_refused` (`Refusal::VoiceRefused`, its own notice) |
| The reach row | `src/net/reach.rs` (`ReachKind::VoiceMessage`; the "People I choose" Message tick carries it), `src/gui/pages/safety.rs` |
| The microphone card on a phone | `src/gui/pages/chat/call_gate.rs` (`CallIntent::RecordVoice`) |
| The level choice | `src/gui/pages/files/in_messages.rs`, `FilesInMessages.voice_level` |

What the relay learns: that a sealed direct message is a voice message (the flag), which it needs
to hold the person's `voice_message` row. It never learns the sound, its length or its name: those
ride inside the seal. A group message carries no flag (the relay holds no reach rule for group
messages), and each member's app checks its own row.

## 4. The rules people meet

- **Hold, slide, tap.** A press records. Let go after `tap_ms` (350 ms): sent. Let go sooner: it was
  a tap, and it records on without holding until Voice is pressed again, or Send, or Cancel. Held
  and slid further than `slide_cancel_points` (72 points) from where it began: the bar says letting
  go cancels, and letting go there throws it away; sliding back sends again.
- **Shorter than `min_ms`:** "That was too short to send", and how to record.
- **At the longest:** it stops by itself and is sent, saying so.
- **Over the person's private-file limit on this server:** its size and the limit, in words.
- **Leaving the conversation while recording, or a call starting:** the recording is thrown away.
- **A file still going:** "Your voice message will go as soon as the file before it has finished
  sending."
- **Not accepted from this sender** (Settings > Files in messages, "Accept files from", or their
  card): the row asks before anything is fetched, as a file's does; Never on their card: the line
  only.
- **Its ciphertext on another website:** the row says playing it shows that website this device's
  address, and Play is the click that allows it.

## 5. What only a device proves

The tests prove the format, the encoding, the sealing, the reach rules and the controls on synthetic
sound, a stand-in microphone (a test build never opens a real one) and kira's mock mixer. A recorder
in a test waits while the voice session's own test holds a live session (`src/net/voice.rs`
`TEST_SESSION_TURN`; BUG-562, checked against the code 2026-12-19), since the app refuses a voice
message while a call has the microphone and that session is one per app. One real
browser has decoded both files (2026-12-08, Chromium 156 in the Claude desktop app's browser pane):
the desktop's fixture gave exactly 81,600 samples (1.7 s), silence and then the 440 Hz tone at the
loudness it was written with, and the website's gave 72,000 (1.5 s); its `<audio>` element plays Ogg
Opus ("probably"). Firefox and Safari were not run. These need a real phone and a real person (the
operator's adb session):

1. **Android's microphone question** for a voice message: Voice on a phone that has not allowed the
   microphone shows the card, Allow brings up Android's question, and once allowed a second press
   records.
2. **The echo-cancelling source**: a recording on the phone sounds clean, with the phone's own
   noise suppression, at the Smaller level.
3. **Hold, slide and tap with a finger**: the press, the slide-away and the tap feel right on a
   touch screen (the distances are data: retune them in data/chat/voice_messages.json).
4. **Playing through the phone's speaker** at the app's volume.
5. **A message recorded on the phone plays on the desktop and in Chrome, Firefox and Safari 18.4**,
   and one recorded in each browser plays on the phone.
6. **A real microphone on the desktop** (and the input device chosen in Settings > Audio).

## 6. Left out of rung 1, on purpose

- **Speech-to-text or any model:** AI is optional; a voice message is the sound.
- **Voice messages in a server's room:** room files are public; a voice is personal.
- **A queue of several uploads:** the chat has one upload slot; a voice message waits for the file
  before it, and the waiting is said.
- **Playback speed and "played" marks:** later rungs, above.
