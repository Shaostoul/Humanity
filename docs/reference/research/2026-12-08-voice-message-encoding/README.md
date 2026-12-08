# Voice messages: which file format both apps record and play (read 2026-12-08)

**Research date: 2026-12-08** (Pacific). Every source below was read that day; byte-exact copies of
the pages, JSON files and source files were saved in the session's scratchpad while the scan ran.
The browser-support values are quoted as data (the exact JSON values of MDN's browser-compat-data
and caniuse), the browser engines' behaviour by file and line in their own source, and the
licences by their SPDX identifiers and one quotation. Where two sources disagree, both are given.

This scan serves gap C4 of the village pilot (docs/design/mobile-pilot.md): voice messages in
direct messages and groups, recorded and played by the desktop app, the phone app and the website.
The design that uses it is docs/design/voice-messages.md.

## The short answer

**Ogg Opus (RFC 7845), mono, 12 or 16 kbit/s, one file per message.** The desktop and the phone app
write and read it with the libopus they already carry (`unsafe-libopus`, the calls' codec) and a
small Ogg reader and writer of our own (`src/net/ogg_opus.rs`, about 400 lines, no new crate). The
website records with MediaRecorder as WebM with Opus inside, the one recording every engine offers,
and rewraps the same Opus packets into Ogg in JavaScript before anything leaves the browser: no
re-encoding, no WebAssembly, nothing downloaded. Ogg Opus plays in the audio element of Chrome,
Edge, Firefox and Safari 18.4 or newer. A browser that cannot record or play it says so on the
screen, with what works instead.

Why not the others, in a line each:

- **WebM as the shared format**: every browser can record it, but the desktop would need a WebM
  (Matroska) writer and a reader for three engines' muxer variants; the only Rust WebM crate found
  reads and does not write. Ogg is the smaller, simpler container and the one the Opus RFC names.
- **WebCodecs (AudioEncoder) on the website**: Opus encoding without MediaRecorder, but no Firefox
  for Android at all and Safari only from 26; and the page would still write the container itself.
- **libopus compiled to WebAssembly** (opus-recorder and the like): records Ogg anywhere, but its
  encoder is about 385 KB to download, against a voice message of about 95 KB a minute, on the data
  plans the pilot is for.
- **AAC (Safari's default recording)**: the desktop must never need an AAC decoder, and AAC is
  patent-licensed. Ogg Opus is royalty-free.

## What each engine records (MediaRecorder)

| Engine | Records Ogg Opus | Records WebM Opus | Source |
|---|---|---|---|
| Chrome, Edge, Chrome for Android, Samsung Internet (Chromium) | no | yes (the default for audio) | `third_party/blink/renderer/modules/mediarecorder/media_recorder_handler.cc`, last commit 2026-12-07: audio types accepted at lines 145-148 (audio/webm, audio/x-matroska, audio/matroska, audio/mp4; audio/ogg is not among them); with no type and audio only the output is audio/webm (line 809); `audio_track_recorder.cc` `GetPreferredCodec()` returns `kOpus` |
| Firefox (desktop) | yes (its default for audio) | yes | `dom/media/MediaRecorder.cpp`, last commit 2026-08-26: audio/ogg, audio/webm and video/webm accepted, Opus the only audio codec (lines 279-303); with no type and audio only it records `audio/ogg; codecs=opus` (lines 700-716) |
| Firefox for Android | unclear | unclear | the sources disagree: MDN's browser-compat-data gives `firefox_android` `"mirror"` (25) for MediaRecorder, caniuse `mediarecorder.json` gives `and_ff` 161 `"n"`. The website asks the browser (`MediaRecorder.isTypeSupported`) rather than trusting either |
| Safari (macOS and iOS) | never | yes, from 18.4 | WebKit `MediaRecorderPrivateAVFImpl.cpp`, last commit 2026-12-06: with no type it records audio/mp4 (line 109) with AAC (`MediaRecorderPrivateEncoder.cpp` line 143); audio/webm with Opus is accepted when the `MediaRecorderEnabledWebM` preference is on, which `UnifiedWebPreferences.yaml` marks stable and on by default for macOS and iOS. The WebKit blog "WebKit Features in Safari 18.4" (https://webkit.org/blog/16574/, 31 March 2025, Media section) announces WebM recording with Opus audio; Apple's own Safari 18.4 release notes do not list it |

So WebM with Opus is the only recording all three engines make, and only Firefox makes Ogg. The
website records WebM and rewraps it; it never sends a file in a format the desktop does not read.

## What each engine plays (the audio element)

| Engine | Plays Ogg Opus | Source |
|---|---|---|
| Chrome, Edge, Chrome for Android, Samsung Internet | yes | `media/base/mime_util_internal.cc`, last commit 2026-11-06: audio/ogg maps to FLAC, OPUS and VORBIS. caniuse `opus.json`: chrome 33+ `"y"`, edge 14+ `"y"`, and_chr `"y"`, samsung `"y"` |
| Firefox, Firefox for Android | yes | caniuse `opus.json`: firefox 15+ `"y"`, and_ff `"y"` |
| Safari | from 18.4, and on macOS only from Sequoia 15.4 | Apple's Safari 18.4 release notes, Media, New Features, radar 131407707 (Ogg Opus and Ogg Vorbis on macOS Sequoia 15.4, iOS 18.4, iPadOS 18.4, visionOS 2.4), https://developer.apple.com/documentation/safari-release-notes/safari-18_4-release-notes (the page carries no date). caniuse `opus.json`: safari `"18.4":"a #4"` (note 4: macOS 15.4 Sequoia or later required), ios_saf `"18.4":"y"`. caniuse `ogg-vorbis.json`: safari 18.4 `"y"`, ios_saf 18.4 `"y"` |

An older Safari (before 18.4, or 18.x and 26 on macOS older than Sequoia 15.4) cannot play Ogg Opus.
For it the website may fall back to WebCodecs' AudioDecoder (Safari 26 decodes `opus`, from the
WebKit source below); when neither works it says so in words (`voice_note.web_cannot_play`: which
Safari is needed, and that Chrome, Edge, Firefox and the HumanityOS app play them).

The caniuse files were last committed 2026-12-07 by its automated data update, so the date each
value last changed in substance is not known from them.

## WebCodecs, for comparison

From MDN's browser-compat-data, `api/AudioEncoder.json` and `api/AudioDecoder.json` (both last
changed 2025-06-17, commit 27fd6154b5, "Updates for Safari 26 beta"), identical values for both:
chrome `{"version_added":"94"}` (Edge, Chrome for Android, Opera, WebView and Samsung Internet
`"mirror"`), firefox `{"version_added":"130"}`, firefox_android `{"version_added":false}`, safari
`{"version_added":"26"}` (iOS `"mirror"`). Firefox's own source confirms the Android gap
(`dom/media/webcodecs/AudioEncoder.cpp`, `CanEncode()` returns false on Android, Bug 1840508).

The W3C Opus codec registration (https://www.w3.org/TR/webcodecs-opus-codec-registration/, Group
Note Draft, 24 September 2026) gives `OpusBitstreamFormat` the values `"opus"` (bare packets, the
default) and `"ogg"` (packets as RFC 7845 section 3 defines them, the identification header in
`AudioDecoderConfig.description`). Neither makes the encoder write Ogg pages. Chromium throws
`NotSupportedError` for `"ogg"` (`audio_encoder.cc` lines 169-173, last commit 2026-11-18); WebKit's
`AudioEncoderCocoa.cpp` (lines 113-144, last commit 2026-11-03) rejects it too. WebKit's
`AudioDecoderCocoa.cpp` (`isCodecSupported`, lines 200-231, last commit 2026-11-04) decodes `opus`,
which is what makes it the fallback player for an older Safari. Apple's notes and the WebKit blog
do not list the codecs of the shipped Safari 26.0 build, so that list is from the source as of
November 2026, not from a release.

## Licences

| What | Licence | Publisher | Notes |
|---|---|---|---|
| Opus (the codec, RFC 6716, Standards Track, September 2012) | BSD-3-Clause reference implementation; royalty-free patent grants | Xiph.Org, with grants from Broadcom and Microsoft | https://opus-codec.org/license/ (footer "Copyright © 2011-2024", no date of change shown): "Opus is available on a royalty-free basis and can be deployed by anyone". The grants are filed at https://datatracker.ietf.org/ipr/1524/, /1526/ and /1914/ (Microsoft's terms dated 11-7-2012). The same page names potentially royalty-bearing disclosures by Qualcomm, Huawei, France Telecom and Ericsson, and reports outside counsel's advice that Opus can be implemented without licensing them |
| Ogg Opus encapsulation (RFC 7845, Standards Track, April 2016) | an IETF specification | IETF | recommends the media type `audio/ogg` and the extension `.opus`; the identification header's magic is `OpusHead` (section 5.1). Our files follow both |
| Ogg (RFC 3533, Informational, May 2003) | an IETF specification | Xiph.Org | no patent section; its introduction states Xiph.Org's intent that Ogg be usable without intellectual-property concerns |
| `unsafe-libopus` (the Rust crate the calls already use, vendored in vendor/unsafe-libopus) | BSD-3-Clause (crates.io, every version) | DCNick3 (libopus transpiled to Rust by c2rust) | newest upload 0.1.3 (2024-11-21); its LICENSE is the libopus BSD text with the three patent-grant links. Nothing new is added: voice messages reuse it |
| `ogg` crate (RustAudio), considered | BSD-3-Clause | RustAudio | 0.9.2 (2025-01-12), a pure-Rust Ogg reader and writer of about 30 KB. Not adopted: a voice message needs one stream of one codec, about 400 lines of our own with the strict checks below, and the house rule is no new dependency where a small module does the job |
| `matroska-demuxer` crate, considered | Zlib OR MIT OR Apache-2.0 | | 0.8.1 (2026-08-07), reads Matroska and WebM but does not write them: the desktop could not record WebM with it |
| Mediabunny (JavaScript, considered for the website's rewrap) | MPL-2.0 | | npm 1.66.5 (2026-11-26); reads and writes Ogg and WebM, small when tree-shaken. Not adopted: the website needs one WebM reading path (SimpleBlocks of one Opus track) and one Ogg writing path, about the size of our Rust writer, and a second copy of a whole media toolkit is more to keep than the code it would replace |
| opus-recorder (JavaScript plus WebAssembly libopus), considered | MIT wrapper, libopus BSD | | 8.0.5, last published 2021-10-15; `encoderWorker.min.js` is 385,096 bytes with the WebAssembly inlined. Rejected for the download size (above) |

No new cryptography is involved: a voice message is sealed as any private file is
(docs/reference/cryptography.md, the "Encrypted attachments (DMs and P2P groups)" row), and no algorithm is named here beyond
that reference.

## How the one format is held to

- **The desktop's reader is strict** (`src/net/ogg_opus.rs` `read`): one logical stream, pages in
  sequence with valid checksums, `OpusHead` version 1 with one or two channels and mapping family 0
  alone on the first page, `OpusTags` from the second page, audio starting on a fresh page, granule
  positions that only grow (and are -1 on a page that ends no packet), an end-of-stream page with
  nothing after it, every packet's length readable from its first byte, and an end position past
  the pre-skip and within the decoded samples. Anything else is refused, never half played.
- **Fixtures cross the apps**: `scripts/tests/fixtures/voice-note-desktop.opus` (written by the
  desktop's encoder) is read by the website's tests, and the website's rewrap writes
  `scripts/tests/fixtures/voice-note-web.opus`, which the desktop's tests decode.
- **Size**: 300 seconds at the larger level (16 kbit/s plus about 80 bytes a second of Ogg pages)
  stays under the 3,400 bytes a second the rules allow, so the longest message (1,020,000 bytes,
  plus the 16 bytes sealing adds) fits the smallest private-file limit a server may set (1 MB,
  relay/storage/roles.rs). `src/net/voice_note_tests.rs` holds both numbers.

## Not adopted, and why it matters later

- **Two-channel recording**: speech needs one. The reader still plays a two-channel file (mixed to
  one) so a future recorder or another app's file is not refused.
- **A transcription or any model**: AI is optional in this project (CLAUDE.md); a voice message is
  the sound and nothing else.
