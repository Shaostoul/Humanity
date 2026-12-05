# Call audio quality: echo, noise, lost packets and level (researched 2026-12-02)

**Researched 2026-12-02** (Pacific time). Why: the operator, "We need to make calls the best we
possibly can." Added by the operator the same day: every processing area needs two options, one
with AI and one with no AI at all, because some people want no AI and not everyone has the
hardware for it. CLAUDE.md's rule applies: "AI needs to be optional, not required", and no model
ships inside the app.

**Labels used in every table.** **AI** means a neural network runs, and its trained weights are a
model. **No AI** means classical signal processing (filters, adaptive filters, statistics).

**How this was read.** crates.io's public API (its robots.txt: "User-agent: *" with an empty
"Disallow:"); GitHub repositories, READMEs, licence files and source through the GitHub API;
Microsoft Learn and the Windows blog, Apple's developer documentation (its robots.txt disallows
`/reference/` and a few other paths, not `/documentation/` or the JSON these pages load), the
Android NDK reference, the PipeWire documentation, opus-codec.org, jmvalin.ca and two arXiv
abstracts (robots.txt read for each; opus-codec.org, docs.pipewire.org and jmvalin.ca answer 404,
so nothing is disallowed; arXiv allows `/abs` with a 15 s crawl delay, kept). The crates we already
use (unsafe-libopus 0.2.0, nnnoiseless 0.5.2, cpal 0.18.2, str0m 0.25.0) were read in the local
cargo cache. **Nothing was downloaded, built or run.** Adopting any new crate is a download and
needs the operator's yes first. Benchmarks quoted are their authors' own, not ours.

## Two facts found on the way

1. **Our default noise filter is AI shipped inside the app.** `VoiceFilterMode::NoiseSuppression`
   (the default since v0.490) runs RNNoise through `nnnoiseless`, a recurrent neural network whose
   weights file (`src/weights.rnn`, 87,521 bytes) the crate always compiles in
   (`include_bytes!("weights.rnn")` in its `RnnModel::default`; no cargo feature removes it). Its own
   CHANGELOG for 0.5.1: "Reverts to the weights from RNNoise". Under the AI rule this cannot stay the
   default, and strictly it cannot stay in the exe.
2. **Loss repair is already within reach.** unsafe-libopus 0.2.0 (libopus 1.3.1 transpiled to
   Rust) has `opus_decode(..., decode_fec: i32)` and an `opus_encoder_ctl!` macro, and exports
   `OPUS_SET_INBAND_FEC_REQUEST`, `OPUS_SET_PACKET_LOSS_PERC_REQUEST` and `OPUS_SET_DTX_REQUEST`.
   str0m already offers the other side `useinbandfec=1` (`use_inband_fec: Some(true)` in its Opus
   config), but our encoder never turns FEC on, our `Decoder::decode` always passes `decode_fec` 0,
   and `WebrtcEvent::VoiceFrame` keeps only the payload: str0m's `MediaData` also carries `time`
   ("The RTP media time of this packet"), `seq_range` and `contiguous`, which every loss and
   jitter technique below needs.

## Recommendation

Build in this order. Every default is no AI; the one AI option is a download the person chooses.

| Rung | What to build | Label | Expected gain | Cost |
|---|---|---|---|---|
| 1 | **Desktop echo cancelling and a no-AI default noise filter: `sonora`** (pure-Rust port of WebRTC's audio processing) in the voice thread: AEC3 + WebRTC noise suppression + high-pass. The far-end reference is the call mix we already push to the speaker ring; the delay is the ring's fill plus cpal's capture and playback timestamps (`InputCallbackInfo`, `OutputCallbackInfo`), passed to `set_stream_delay_ms`. Move the user's gain slider after the cleaner (clipping before an echo canceller breaks it). RNNoise leaves the default. | No AI | The far end stops hearing themselves when you use speakers (the operator's TV setup); steady noise removed without a neural network | About 36 µs per 20 ms frame for the whole chain (author's benchmark: 17.8 µs per 10 ms, section 2's machine); the download is the 7 sonora crates alone (`tracing` 0.1.44, `derive_more` 2.1.1 and `cpufeatures` 0.3.1 are already in our `Cargo.lock`); one AI question (question b) |
| 2 | **Loss repair with what we have**: carry RTP time and sequence numbers in `VoiceFrame`; turn on Opus in-band FEC with a packet-loss percentage; on a gap, decode the next packet's FEC copy (`decode_fec` 1) or run Opus concealment (empty input) instead of playing a hole | No AI | A lost packet becomes a short patch instead of 20 ms of silence and a click | No new crate; a few kbit/s more when loss is expected |
| 3 | **Adaptive jitter buffer: `neteq`** (line-by-line Rust port of WebRTC NetEq), one per peer, our Opus decoder behind its `AudioDecoder` trait; it replaces the fixed 60 ms prebuffer and the "drop back to 0.25 s" rule, and takes over rung 2's FEC and concealment calls | No AI | Delay follows the network (low on good links, deeper on bad), clock drift handled by slight speed-up or slow-down instead of dropped audio, statistics for the Dev page | 1 crate, which calls itself "early preview"; CPU cost not published |
| 4 | **Level control**: AGC2's limiter (fixed digital gain, no neural network runs) now; then a classical adaptive level controller of our own, driven by the noise suppressor's speech estimate | No AI | No clipping when someone shouts; quiet talkers lifted | Tiny; see the AGC2 note in section 4 |
| 5 | **Android: stop double processing.** When the VOICE_COMMUNICATION preset is active (Android 9+), our filter defaults to Light; on Android 8, where the preset does not exist, run rung 1's chain | No AI in our code | No two noise suppressors in a row (pumping, thin voice); less battery | Small |
| 6 | **AI noise suppression as an optional download: DeepFilterNet3**, run by the separate AI engine the [model-runtime finding](../../findings/2026-11-09-model-runtime.md) settled on (tract inside `humanity-ai.exe`), or in-process as `dfn3_rs` built without its weights, which then arrive as a downloaded file. Falls back to rung 1's filter for any frame that comes back late | AI | The strongest noise removal here (its paper: "able to match state-of-the-art speech enhancement benchmarks") | 0.5 to 3.8 ms per 20 ms frame on one CPU core, no GPU; adds 30 ms of delay; weights about 5.3 to 8 MB |
| 7 | Later: Opus DTX and comfort noise for open-mic calls; a WASAPI loopback of the speaker as the echo reference, so game sounds playing through the same speakers are cancelled too (cpal opens one: `AUDCLNT_STREAMFLAGS_LOOPBACK` in its WASAPI host); Opus Deep PLC and DRED (AI) only if a pure-Rust Opus ever has them | Mixed | Smaller | Each its own increment |

**Two questions only the operator can settle, with my recommendation.** (a) RNNoise: remove
`nnnoiseless` from the exe in rung 1 and bring AI noise removal back as rung 6's download (my
recommendation, the literal rule), or keep its 85 KB as a stated exception, off by default and
labelled AI. (b) `sonora` always links `sonora-agc2`, whose small recurrent voice detector has its
weights compiled in (`rnn_vad/weights_hidden_gru.inc`, `weights_hidden_gru_recurrent.inc`) even
when gain control is off and the network never runs. Recommendation: a small patch making AGC2
optional, kept in `vendor/` like the ndk patch and offered upstream; the alternative is to accept it.

**How the app says which mode a person is in** (the hardware-notice rule):
- Settings, Voice: each noise-filter choice carries a tag, "No AI" or "AI, optional download",
  says in plain words what it removes, the delay it adds, and what it costs on this computer,
  measured by a two-second self-test (milliseconds of work per 20 ms of sound). The default is
  the standard no-AI filter.
- The AI choice when not installed: "Needs the AI engine download (size). Until then the standard
  filter (no AI) is used." When too slow: the voice thread times every frame, and if the AI filter
  takes more than half the 20 ms or misses frames it switches to the standard filter for that call
  and says so, with the measured number: "AI noise removal took 14 ms for every 20 ms of sound on
  this computer, too slow for live calls. The standard filter (no AI) is on instead."
- An echo-cancelling line: "Echo cancelling: on (no AI)"; on Android "Your phone's own echo
  cancelling is on (made by your phone's maker; Android does not say how it works)"; on the web
  "Your browser's echo cancelling is on".
- One status line in the call bar ("Mic clean-up: standard, no AI. Echo cancelling: on"), and on
  the Dev page per-stage microseconds per frame, the estimated echo delay, the jitter buffer's
  target, losses and FEC recoveries. Every word through `data/i18n/en.json`, with `[[echo
  cancelling]]` and `[[neural network]]` glossary terms and a hint on each control.

## 1. Echo cancelling (the desktop has none today)

| Option | Label | Licence, quoted | Publisher, newest release, activity | Windows and Android build | Far-end reference and delay | Verdict |
|---|---|---|---|---|---|---|
| **sonora** 0.3.0 (`sonora-aec3`) | No AI: the upstream neural residual echo estimator "is not ported" | crates.io `"BSD-3-Clause"`; `LICENSE` opens "Copyright (c) 2011, The WebRTC Project Authors. All rights reserved." and adds "Copyright (c) 2026, dignifiedquire. All rights reserved." | dignifiedquire; 0.1.0 2026-02-11, 0.3.0 2026-11-07; repo pushed 2026-11-30; 103 stars, 12 dependent crates | Pure Rust. README: "Windows \| x86_64 \| SSE2, AVX2 \| Build, test"; Android aarch64, armv7, x86_64, i686 "Build, test (via [cross])". Minimum Rust 1.91 (we pin 1.100.1) | We hand it the far-end audio (`process_render_f32`) and the mic (`process_capture_f32`) in 10 ms frames. `set_stream_delay_ms`: "This must be called if echo cancellation is enabled", clamped to 0 to 500 ms; AEC3 does "automatic delay estimation" on top | **Choose.** "Ported from the WebRTC Native Code (M145) audio processing module, plus 15 later upstream fixes up to M156"; "The full C++ test suite passes against this Rust version." Risks: young, one maintainer, ported "(AI assisted)" |
| **webrtc-audio-processing** 2.1.0 | No AI | crates.io `license-file` `COPYING`: "Copyright (c) 2011, Google Inc. All rights reserved." then the BSD terms | tonarino; 2026-05-13; pushed 2026-07-16; 332 stars | Binds the C++ library. Building it needs "`clang` or `gcc`", "`pkg-config`", "`meson`", "`ninja-build`"; its CI runs Ubuntu and macOS only | Same WebRTC module | No: a C++ toolchain on every target, against our no-C-toolchain build and the Android cross-compile. sonora's README: "If you need the battle-tested C++ implementation with a Rust wrapper, use tonarino" |
| **aec3** 0.4.0 | No AI | crates.io `"MIT OR BSD-3-Clause"`; `LICENSE` headed "WebRTC Derivative Work License and Patent Grant" | RubyBit; first 2025-11-18, 0.4.0 2026-09-16; 63 stars | Pure Rust | Graph of render and capture ports | No: "This is a work in progress and the API is expected to evolve" |
| **Speex echo canceller** via `speexdsp` 0.1.2 or `aec-rs` 1.0.0 | No AI | both crates `"MIT"`; the C library's `COPYING` opens "Copyright 2002-2008", a tab, "Xiph.org Foundation" | rust-av 2022-04-28; thewh1teagle 2024-12-08; C speexdsp tagged 1.2.1 on 2022-06-17 | Both need the C library: `speexdsp`'s `echo` and `preprocess` modules exist only under feature `sys` | Caller aligns the delay; no delay estimator described | No: C toolchain and an older algorithm than AEC3 |
| **Windows communications category** (`AudioCategory_Communications` through `SetClientProperties`) | Depends on the PC. Windows 11's Voice Clarity is AI: "Powered by low complexity AI models, Voice Clarity cancels echo, suppresses background noise" (Windows blog, 2024-01-26) | Part of Windows (proprietary, not shipped by us) | Microsoft Learn, "Audio Signal Processing Modes", dated 2025-03-26 | cpal 0.18.2 never calls `SetClientProperties` (searched its source): needs a cpal patch | Windows supplies it | Not as the default. Windows 10 (the operator's PC) gets only the PC maker's effects, if any; apps "cannot find out what mode is used for each of their streams"; and "tagging a stream as Communications will let Windows know to pause background music". A later named option at most |
| **Windows 11 `IAcousticEchoCancellationControl`** | Not a canceller itself | Proprietary | Doc dated 2023-02-28; "Minimum supported client: Windows Build 22621" | Own WASAPI code | Sets "the audio render endpoint that should be used as the reference stream" | Only with the category above; Windows 11 only |
| **Voice Capture DSP** (`CLSID_CWMAudioAEC`) | Not stated by Microsoft (a Windows Vista component) | Proprietary | Page dated 2018-05-31 | COM DMO code | Its source mode runs the devices itself | No: output "Samples per second: 8,000; 11,025; 16,000; or 22,050" (no full-band voice) |
| **macOS VoiceProcessingIO** / `setVoiceProcessingEnabled` (macOS 10.15+) | Not stated by Apple | Proprietary | Apple documentation, undated: "provides voice processing features" | Own CoreAudio code (cpal does not use it) | macOS supplies it | Only if a Mac build ships; sonora covers macOS meanwhile |
| **PipeWire `module-echo-cancel`** (Linux) | No AI: "aec/libspa-aec-webrtc" | `COPYING`: "Copyright © 2018 Wim Taymans", then the MIT terms | PipeWire 1.6.12 docs; repo pushed 2026-12-02 | n/a | It "creates virtual echo-cancel-capture source and echo-cancel-playback sink nodes"; the person sets it up | sonora gives Linux the same result with no setup |
| **Android VOICE_COMMUNICATION preset** (ours since v0.1586.0) | Not stated (the phone maker's) | Part of Android | NDK reference: "Use this preset when doing telephony or voice messaging.", "Added in API level 28" | Done (`vendor/ndk`) | Android supplies it | Keep |

## 2. Noise suppression

| Option | Label | Licence, quoted | Release | CPU per 20 ms frame and hardware | Delay | Notes |
|---|---|---|---|---|---|---|
| Our high-pass + gate ("Light") | No AI | ours | in the app | Not measured; a few multiply-adds per sample | none | Only helps between words |
| **WebRTC noise suppression** (`sonora-ns`) | No AI ("Wiener filter-based noise reduction with voice activity detection") | as sonora | 0.3.0, 2026-11-07 | 33 µs (author: 16.5 µs per 10 ms, 48 kHz mono, AMD Ryzen 9 5950X, `-C target-cpu=native`); any x86-64 (SSE2 assumed, AVX2 detected at run time) or ARM64 (NEON); no GPU | inside the 10 ms block | **The new default.** Levels from "Low suppression (~6 dB)" to "Very high suppression (~21 dB)" |
| Speex preprocessor | No AI | as Speex above | C 1.2.1, 2022 | not published | | No: C library; RNNoise's author on it: "It kinda works, but it's not great." |
| **RNNoise** via `nnnoiseless` 0.5.2 (today's default) | **AI**: "based on a recurrent neural network"; 85 KB of weights compiled in | crates.io `"BSD-3-Clause"`; `COPYING` opens "Copyright (c) 2020, Joe Neeman" | 2025-12-18 (0.5.1 was 2022-12-16) | The C original "runs about 60x faster than real-time on an x86 CPU" (2017 demo page), so about 0.33 ms; the Rust port not measured | 10 ms (480-sample frames) | Leaves the exe (question a) |
| RNNoise 0.2 (Xiph, C) | AI | `COPYING` opens "Copyright (c) 2007-2017, 2024 Jean-Marc Valin" | tag v0.2; repo pushed 2025-02-22 | not published | | C only; its newer models are not in `nnnoiseless` |
| **DeepFilterNet3** via `deep-filter-rt` 0.2.0 | AI | crates.io `"MIT OR Apache-2.0"`; upstream README: "All code and model weights in this repository are dual-licensed" (MIT or Apache 2.0) | 2026-11-07 (GitLab, chpio); upstream's last release v0.5.6, 2023-08-31 | README: "about 2.5 % of a CPU core in release builds" (machine not stated), so about 0.5 ms; the paper: "a real-time-factor of 0.19", "on a single threaded notebook CPU", so about 3.8 ms; no GPU | "a delay of 30 ms" | Runs on tract (pure Rust) but "has the DeepFilterNet3 model embedded": would need its model made a download |
| **DeepFilterNet3** via `dfn3_rs` 0.1.2 | AI | crates.io `"MIT OR Apache-2.0"` | 2026-11-12, TanixLu, 0 stars | "AVX2/FMA/F16C kernels on supported x86-64 CPUs, with a scalar fallback"; only dependency `realfft`; no GPU | 30 ms | "Disable default features to build inference code without them" (the weights, 5,260,224 bytes). Fits a download (`realfft` is already in our lock file), but brand new |
| Windows Deep Noise Suppression (Windows 11 24H2) | AI: "implemented as an AI/machine learning solution" | Proprietary | Microsoft Learn 2025-03-26 | not published | | Only through the communications category |
| Apple Voice Isolation (macOS 12+) | Not stated by Apple | Proprietary | Apple docs | not published | | "The microphone mode that the user selects in Control Center" |
| Android preset noise suppression | Not stated (phone maker's) | Part of Android | API 28+ | not published | | Already on with the preset |

## 3. Lost packets and jitter

| Option | Label | Licence, quoted | Release | Fit | Verdict |
|---|---|---|---|---|---|
| Our fixed 60 ms prebuffer after running dry (`release_playback`) | No AI | ours | added 2026-12-02 | A gap plays as silence; drift is handled by dropping audio above 0.5 s | Replace (rungs 2 and 3) |
| **Opus in-band FEC** (unsafe-libopus) | No AI | crates.io `"BSD-3-Clause"`; `LICENSE` opens "Copyright 2001-2011 Xiph.Org, Skype Limited, Octasic," | 0.2.0, 2024-06-23 (libopus 1.3.1) | Opus docs: `decode_fec` is a "Flag (0 or 1) to request that any in-band forward error correction data be decoded"; `OPUS_SET_PACKET_LOSS_PERC` default 0 ("Higher values trigger progressively more loss resistant behavior") | Rung 2 |
| **Opus concealment (PLC)** | No AI in 1.3.1 | same | same | "Use a NULL pointer to indicate packet loss"; for PLC and FEC "frame_size must be a multiple of 2.5 ms" (our 960 samples is 20 ms) | Rung 2 |
| Opus DTX and comfort noise | No AI | same | same | `OPUS_SET_DTX` "Configures the encoder's use of discontinuous transmission (DTX)"; matters for open mic, not our push-to-talk default | Rung 7 |
| **neteq** 1.0.4 | No AI ("fixed-point packet loss concealment and time stretching") | crates.io `"(MIT OR Apache-2.0) AND BSD-3-Clause"`; README: "Our own code is licensed under MIT OR Apache-2.0." | 2026-11-30 (29 versions since 2025-07-03); security-union, videocall-rs, 1,818 stars | "a line-by-line Rust port of Google WebRTC's NetEq"; "All 100 scenario × codec runs (PCM16B at 8–48 kHz and Opus, mono and stereo) are identical" to the C++; "Zero unsafe"; native dependencies `log`, `serde`, `thiserror`, `web-time`; its `AudioDecoder` trait has `decode_redundant` for FEC. Status: "early preview – API is settling, performance tuning in progress." | **Rung 3** |
| An adaptive buffer of our own | No AI | ours | | Target delay from measured arrival jitter, plus rung 2 | Only if neteq is declined |
| Opus RED (each frame repeated in the next packet) | No AI | str0m `"MIT OR Apache-2.0"` | str0m has `set_red_pt` for Opus | Doubles audio bitrate | Not now; FEC first |
| Opus 1.5 Deep PLC and DRED | **AI**: "Opus 1.5 is the first release to make extended use of ML in the encoder and decoder" (2024-03-04) | libopus BSD | C library | Deep PLC "about 1% of a laptop CPU core", "about 1 MB" of binary; DRED "about 2 MB". The pure-Rust Opus crates (`opus-pure`, `rusty-opus`, `opus-rs`, all 2026) track libopus 1.6.1, and their READMEs do not mention DRED or Deep PLC | Rung 7 at most, as an optional AI download |

## 4. Gain control

| Option | Label | Notes |
|---|---|---|
| Our manual gain slider (today) | No AI | Keep, but apply it after echo cancelling |
| AGC2 fixed digital gain + limiter (`sonora`) | No AI | "Setting a value greater than zero turns the limiter into a compressor"; the voice detector is created only when the adaptive or input-volume controller is on (read in sonora's `gain_controller2.rs`) |
| AGC2 adaptive digital (`sonora-agc2`) | **AI**: "RNN-based voice activity detection (VAD) drives an adaptive digital gain controller" | Weights compiled in (question b); offer only with the AI option |
| Our own classical adaptive level control | No AI | Track speech level only while the noise suppressor says speech, slow gain changes, AGC2's limiter last. Rung 4 |
| Speex preprocessor AGC | No AI | C library |
| Windows communications mode AGC, Apple `kAUVoiceIOProperty_VoiceProcessingEnableAGC`, Android preset | Not stated | The OS's; Android's is already on |

## 5. Android: one noise suppressor, not two

Today an Android call runs the phone's noise suppressor (the VOICE_COMMUNICATION preset) and then
our RNNoise default on the result. Two suppressors in a row remove more voice with the noise and
can pump (judgement; not measured on a phone). Recommendation: while the preset is active (Android
9, API 28, and later, where `vendor/ndk` sets it), our filter defaults to Light; the person can
still choose another; on Android 8 the preset is missing, so the stream has no echo cancelling and
rung 1's chain should run there. The web mirror keeps the browser's own processing
(`getUserMedia` constraints in `web/chat/chat-voice-rooms.js`).

## Still unknown

1. **sonora's cost in our build** (the benchmarks use `-C target-cpu=native` on a Ryzen 9 5950X and
   an Apple M4 Max) and on the operator's i7-8700K; measured once wired in.
2. **How AEC3 copes with a separate microphone and speaker** (different clocks, a TV's added delay
   over HDMI); settled by a test call on the operator's setup.
3. **Whether the linker drops sonora-agc2's weights** when gain control is never constructed; not
   checked (question b avoids relying on it).
4. **The Rust port's RNNoise cost** and **neteq's CPU cost**: neither publishes one.
5. **Whether Apple's voice processing, Apple Voice Isolation, the Voice Capture DSP or Android's
   preset effects use neural networks**: their documentation does not say.
6. **Listening comparisons** of WebRTC NS, RNNoise and DeepFilterNet3 on our calls: no primary
   source compared all three; a recorded test on the same noisy clip settles it.

All licences above were read on 2026-12-02 from crates.io's API and the repositories' own files, as
quoted; licences change, so re-read the newest version's licence at the moment of adoption.

## Rung 1 built (2026-12-02)

Operator's answers to the two questions, the same day: (a) RNNoise stays built in as a filter
choice, labelled AI, never the default; (b) sonora is used as published, sonora-agc2 included (its
gain controller is never constructed).

**What was built** (`src/net/voice.rs`, `InputProcessor` and `Cleaner`):
- `sonora` 0.3.0 under the `native` feature. The lock file gained its 7 crates and nothing else
  new (`derive_more-impl` now also uses `unicode-xid`, already in the lock). The relay build does
  not compile it.
- The microphone chain is now echo cancelling (AEC3), then the noise filter, then the person's
  gain, then the transmit gate. Filter choices: Off, Light, Standard noise removal (WebRTC's
  suppressor at its High level plus WebRTC's high-pass; no AI; the desktop's default), RNNoise
  (AI). Each choice's words in Settings end in "(No AI)" or "(AI)", and there is an echo
  cancelling toggle (on by default; config field `voice_echo_cancel`).
- Android: our canceller is never run (`OWN_ECHO_CANCELLER`), the Settings line says the phone's
  own is on, and the default filter is Light. This is rung 5's default done early; rung 5's other
  half (run our chain on Android 8, where the preset does not exist) is not built.
- The saved filter names changed outright: `NoiseSuppression` now names the WebRTC filter and
  `Rnnoise` is new, so a config written before today moves to the no-AI default with no
  migration code.

**What differed from the plan.**
1. *How the far-end reference is fed.* The plan said to feed the mix to the reverse stream as it
   is pushed to the speaker ring. Playback arrives in bursts (60 ms after the jitter buffer
   releases, then nothing while nobody talks), and AEC3 expects the two streams to advance
   together, one 10 ms chunk each. So the mix (48 kHz, before the resampler) goes into a queue
   beside the speaker ring at the same moment, and each microphone chunk feeds one chunk from
   that queue to the canceller (silence when it is empty). The queue and the ring get the same
   samples at the same time and both drain at one second per second.
2. *The delay.* For every chunk: the speaker ring's fill, plus the microphone samples not yet
   processed, plus cpal's two stream-timestamp latencies (capture-to-callback, callback-to-
   playback), minus what the reference queue still holds; clamped to 0 to 500 ms and passed to
   `set_stream_delay_ms`. Once a session, after five seconds of far-end sound, the log and the
   debug console get one line with our figure and AEC3's own estimate. A guard drops old
   reference when our figure stays below zero for half a second (the microphone's clock running
   slower than the speaker's).
3. *The order inside sonora* is WebRTC's own and fixed: high-pass, echo canceller, noise
   suppressor (the plan's wording put the high-pass last). The high-pass is switched on with the
   Standard filter; the echo canceller alone also filters lows (`enforce_high_pass_filtering`,
   sonora's default).
4. *Processing rate.* sonora's default caps internal processing at 32 kHz; we set 48 kHz so the
   voice keeps everything above 16 kHz.
5. *The mic test* (hear yourself) runs the filter but never the echo canceller: what comes out
   of the speaker there is your own voice.

**Measured** (tests in `src/net/voice.rs`, this PC, an i7-8700K; sonora's crates at opt-level 3,
no `target-cpu=native`, our own wrapper unoptimised as in every test build):
- Echo: 12 s of speech-like far-end sound, returned to the microphone 40 ms later at half level
  with a weaker reflection, nobody talking at the near end. Over the last 4 s the cleaned signal
  is **50.0 dB** below the echo with cancelling on and **0.0 dB** with it off; 47.9 dB and 48.9 dB
  when the delay we report is 60 ms too long or 30 ms too short; 68.1 dB with the Standard
  filter on as well. The test's floor is 25 dB.
- Noise: steady hiss comes out 18.5 dB quieter through the Standard filter.
- CPU per 20 ms frame: about 0.21 ms echo cancelling alone, 0.05 ms noise suppression alone,
  0.25 ms both (1.25 % of one core). The author's 36 µs was a Ryzen 9 5950X with
  `target-cpu=native`; unknown 1 above is answered for this PC.

**Still open from rung 1.** Unknown 2 (a real room: separate microphone and speaker clocks, the
TV's HDMI delay) needs a test call on the operator's setup; the session's delay line in the log
is the first thing to read after it. The plan's two-second self-test in Settings (cost on this
computer shown beside each choice), the call bar's status line and the Dev page's per-stage
numbers are not built.

## Rung 2 built (2026-12-04)

**What was built** (`src/net/voice.rs`, `PeerReceiver`; `src/net/webrtc.rs`, `VoiceFrame`):
- `WebrtcEvent::VoiceFrame` carries each packet's RTP sequence number (16 bits) and media time
  (32 bits, 48 kHz), from str0m's `MediaData.seq_range` and `.time`, through to the voice thread.
- The encoder turns on Opus in-band FEC with an expected loss of **10 %**
  (`EXPECTED_LOSS_PERCENT`). At 0 libopus sends no copy; at a few percent the copy is coarse or
  left out; 10 % is a home Wi-Fi or mobile link on a bad minute; well above it the copy takes
  bits from every call's main voice. It is a fixed figure: following the loss the other side
  reports (RTCP) is not built. DTX stays off.
- Per peer, a `PeerReceiver` follows the numbering (wrapping arithmetic, so 65535 to 0 is one
  step). A hole of up to 5 packets is filled before the arriving packet plays: the last missing
  frame from that packet's FEC copy (`decode_fec`), any before it by Opus concealment. A longer
  hole stays silent and the decoder starts clean. A packet behind the expected number is dropped
  (late, or sent twice) unless it is more than a second behind or carries a newer media time,
  which is the same person back with new numbering.
- Nothing arriving in time: while the speaker is playing but holds under 30 ms and a peer has
  nothing queued, that peer gets one concealed frame, at most 5 between two real packets. A frame
  concealed that way is not filled again when the hole is found, and a packet that was only late
  still plays (nothing real is thrown away; rung 3's buffer is what will trade delay properly).
- One line in the log and the debug console per session: frames rebuilt, concealed, late packets
  dropped, restarts.

**What differed from the plan.**
1. *The Opus crate's concealment was broken, and is now patched.* unsafe-libopus 0.2.0 conceals
   a lost SILK or hybrid frame as constant full scale (a translation slip in a 16-bit clamp;
   `vendor/README.md` has the account). With FEC on, our own streams are SILK or hybrid (FEC
   exists only there), so as published, every concealed frame would have been a blast at the
   listener. The crate is now built from `vendor/unsafe-libopus/` with six literals fixed, under
   `[patch.crates-io]`, the same way as rav1d. So "no new crate" held, but "no change to the
   crates" did not. libopus runs the same concealment itself for a 5 ms cross-fade when a stream
   switches from SILK or hybrid to CELT; without FEC our encoder made that switch 0.22 s into
   the test's speech, so the fault was reachable before this rung too.
2. *A hole of two to five packets* uses the FEC copy for its last frame as well, not concealment
   for all of them.
3. *The bitrate did not rise.* With FEC on the test's speech is hybrid at about 35 kbit/s,
   against about 37 kbit/s CELT without it: the copy is paid for out of the main voice's bits.

**Measured** (tests in `src/net/voice.rs`; error is the energy of the difference from what a
listener hears with nothing lost, over that frame's energy: 0 identical, 1 silence):
- One packet lost in the loudest part of a syllable: the frame rebuilt from the next packet's
  copy scores **0.023**; concealment alone 0.183; silence 1.000. From three packets later on the
  sound is the clean sound again (0.0000). The test's ceiling for the rebuilt frame is 0.35.
- Three packets lost in a row in a held vowel: the three filled frames carry 0.72, 0.33 and 0.42
  of the clean frames' energy (the test wants between 0.25 and 2.5: sound, at the voice's level).
- 65535 to 0 is not a gap and gives the same samples as no wrap; a repeated packet, a late one
  already patched and a swapped pair each play once.

**Red first.** With the filling and the encoder's FEC switched off, five tests failed: the lost
frame's time was not filled (47,040 samples for 48,000; 45,120 for the three-packet hole), and
the late-packet, wraparound and nothing-in-time tests failed at their filling steps. The
numbering and the late-packet rule were already in that first version, so "65535 to 0 is the
next packet" and "a repeated packet adds nothing" were never seen failing on their own. The
first green run then showed the concealed frames at 51 and 33 times the clean energy, which is
how the crate's fault was found; the test's upper bound is there for it.

**Still open from rung 2.** No call over a lossy link has been made: the figures are from tests,
not from ears. The loss percentage does not follow what the far side reports. Settings shows
nothing about loss repair, and the Dev page has no counters (the log line is all). Packets are
taken to be 20 ms, the browsers' default; a sender using another frame length would get its
holes filled with 20 ms frames.
