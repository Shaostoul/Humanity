# Orchestrator journal archive -- 2026-12

Decisions rotated out of `data/coordination/orchestrator_state.json` (oldest first within each batch; newest overall is in the live journal). Source of truth for "why we did X" once it ages past the live tail. See also git log + the GitHub releases.

## 2026-12-01

**Decision:** INCIDENT and fix: lib tests (run by the orchestrator and agents on this PC since the 2026-11-30 menu work made the app save config when the chat room changes) overwrote the operator's real config.json: servers replaced by a test server, name Player, desktop identity emptied. He restored from his recovery phrase and added the servers back; operator: "We need to make sure this never again to me and never happens to anyone else." BUG-443 (cfgsafe: test builds use a stand-in data folder for config_path, os_root and every store; a save that empties the identity keeps config.identity-kept.json; the DM store path kept unchanged on every platform, caught at merge) and BUG-444 (a phone hold reset at 0.8 s by egui long-touch; widgets::held_on) released as v0.1579.0 (dd9d64c41), verified with his config.json untouched across a full lib-test run and the boot. A backup copy config.backup-2026-12-01.json sits beside his config. idsafe running: the identity in its own file written only by identity actions (a one-time move, an active migration to remove at v1.0), a restore offer when only a kept copy exists, every dev launcher sandboxed with a lint, settings kept before each update if room. Memory feedback_tests_never_touch_real_data.


## 2026-12-01

**Decision:** v0.1580.0 released and delivered (a5a611ddb): BUG-445, the identity in identity.json written only by identity actions, the one-time move (active migration listed in CLAUDE.md, remove at v1.0), kept copies, the restore offer, every dev launcher sandboxed (launch-bg had read and written his real config.json). Verified with his config.json untouched. Second release of 2026-12-01. libtruth running: the HumanityOS-specific Library pages (Getting Started, Privacy, Running Your Own Server, How It Helps, the factual Rights pages, Design Overview and Two Realities) checked against the code and updated at their sources. Left for after the reset: settings kept before each update (idsafe step 4), launch-bg logs still in the real logs folder (lib.rs log_dir).


## 2026-12-01

**Decision:** Operator asked for the US regulator research now ("Let's do that research with the usage we got."): docs/reference/findings/2026-12-01-us-privacy-regulators.md (FTC Section 5 open for a free volunteer server; CPPA NOT listed, its law skips non-profits; COPPA commercial operators only; breach laws per state; health-data laws do not reach a server as built). regulators.json gains us-ftc and us-state-ag (7aef851d1). Also: the labels survey page marked closed (no answers came in); the operator clarified both his servers are in the USA and the Philippine or Singapore server is not set up or paid for. Federation gaps for the village, queued first after the reset: servers run by other people (vetted third-party peers) and direct messages between servers.


## 2026-12-01

**Decision:** v0.1581.0 released and delivered (18a3b1bda), a third release that day at the operator's word ("When you're done you can release so I can test."): BUG-446 (both apps hold every frame until the relay signs the socket in; upload token and native chat_users cleared on a drop; the Profile page's dead skill-sync socket deleted), the website mirror of the phone navigation (/menu, the one-row bar under 768 px), the Library's HumanityOS pages updated, the US regulators. The operator tests on his phone next. Usage about 94%. Queued for after the 2026-12-04 reset: orgvote2 (design and his answers in its handoff note), bug-pictures fixes, federation for servers run by others and DMs between servers, settings kept before each update, standard colour profiles, the phone pages' layout faults, TURN over TCP 443, the navigation's animated colour, the remaining audit items (a socket dropped before sign-in loses its queue; the website re-asserts presence and devices only once per page).


## 2026-12-01

**Decision:** OPERATOR PHONE TEST of v0.1581.0: worked: the recovery phrase hold, the menu, notices arriving in the app and the bell opening the chat, phone-to-web notices (Windows popped one and the click opened the chat), web-to-phone file send (the picture needed a tap on the phone), phone-to-web pictures. Broken or missing: Back from the People list went to the dashboard; Who can reach me needed two presses; the Menu scroll has no momentum; swipe typing does not work and the keyboard said emoji images are not supported (NativeActivity: GameActivity text input is the fix, first after the reset); no notice on the lock screen and none while the app was closed (web to phone pushed nothing); he found no way to start a call and a phone-to-Brave call never rang. Back closing the keyboard is normal. Dispatched: phonefix (Back closes People and My code, one-press Who can reach me, Menu momentum), phonediag (why notices and calls fail; small fixes only). Asked him: was stay connected on; was the phone on Wi-Fi when the picture needed a tap; where he looked for Call.


## 2026-12-01

**Decision:** Phone test, continued: notices now reach the phone with stay connected on, even after closing the app from recent apps; after a phone restart nothing arrives until the app is opened once (a boot start needs the connection to run without the window: queued for after the reset). Merged: phonediag (BUG-447 notification permission asked on its own; BUG-448 Call in a phone DM menu; calls ring only if the callee allowed calls from the caller, the default audience Chosen) and phonefix (BUG-449 Back closes People and My code; BUG-450 one-press Who can reach me, phone sweep budget 266 to 273 as a measurement correction; flick momentum widgets/fling.rs; BUG-451 a tap brings the keyboard back). A stray doc-comment warning fixed; v0.1582.0 being built. New from his test: a contact request from phone to website raised no notice; he could not find Call on the website; a phone-to-website call rings and is answered (the website says connected) but the phone never connects. callfix dispatched for those three. Open questions to him: do button sounds play on a fresh start (audio stall), should mutual followers ring by default (recommend keep Chosen and tell the caller), keep the lock screen private by default (recommend yes). Usage 94%.


## 2026-12-01

**Decision:** OPERATOR IDEA (after the reset): affiliate kiosks, the first fit for the planned mall ("Eventually we want to make the mall and this is a decent first fit"). First partner link, which he is fine having public: https://www.sereneherbs.com/MICHAEL66912 (he bought their soursop bitters to try himself). His answers: a banner disclosing the affiliate earning is fine; an "unvetted" tag for partners promoted but not yet proven by him or someone he knows. Plan: kiosks as data (one entry per partner: link, required disclosure, a vetting status: unvetted or vetted with who and when), the disclosure finding (FTC endorsement rules) first, health products described without health claims, and the Library's refutation standard before anything is marked vetted. Existing pieces: the Library's For Affiliate Partners page, the marketplace's provider directory.


## 2026-12-02

**Decision:** Phone updates always download the whole APK (162.6 MiB) instead of the update APK (42.1 MiB) plus changed files: plan_job (src/updater.rs:1298) needs Vetted::Signed, and releases carry no release-manifest.json unless signed (only v0.1578.0 has one), so phone::vet gives NoManifest and download_apk takes the whole APK; a check made before a manifest exists is also reused for the run (1185-1191). Releases are published before their assets (APKs ~12 min later, the data manifest ~35 min, after the whole desktop matrix). NEVER raise signing with the operator: fix in code after the reset: build-apk.sh keeps assets/data-manifest.json in the update APK (generated in build-android.yml), UpdateInstall.java verifies the update APK against the installed certificate and then reads that manifest, so the smaller route needs no separate signed record; re-check a NoManifest version when the list later shows a manifest; the offer line says up to {size} or plans on Wi-Fi; a line note when the whole APK is chosen; publish the release only after every asset (a draft or the last job); drop the update APK from OPTIONAL in make-release-manifest.js. Report: updsize.


## 2026-12-02

**Decision:** CALLS: both servers' call forwarders listened on UDP 127.0.0.1:3478 (TURN_BIND unset, so it took the relay's BIND_ADDRESS=127.0.0.1 behind nginx), unreachable from any phone or browser; the operator saw the server-not-set-up line. Fixed by hand on both servers: TURN_BIND=0.0.0.0 appended to /opt/Humanity/.env (backups /root/env.bak-20261202), relays restarted, now listening on 0.0.0.0:3478 (nftables already allows udp 3478), /health ok on both. Queued code fix: when BIND_ADDRESS is loopback and TURN_PUBLIC_HOST is set, the forwarder binds every interface by default; provision-vps.sh writes TURN_BIND; a server check that warns when the forwarder is loopback-only.


## 2026-12-02

**Decision:** Calls now carry audio both ways (phone app and website). The repeating chirp: most likely the phone app's page music (on by default, bell motifs) played through its speaker into its microphone, the phone having no echo cancellation; music is ducked for video only, not calls. PRIVACY BUG found: while muted the phone stops sending but the voice thread keeps encoding the mic into its send queue (src/net/voice.rs:880-893, up to 256 frames), so unmuting sends about 5 s of what was said while muted; the website mutes correctly. Both dispatched to a lean fix agent (callmute). Later: echo cancellation on native capture (compare open options first), a jitter buffer and loss concealment on the phone, RTP timestamps advancing through gaps.


## 2026-12-02

**Decision:** PHONE TEST, latest (FIRST AFTER THE 2026-12-04 RESET, with the update-size fix and GameActivity): (1) the chirp is NOT the music: with all music off it still plays, on the phone only, in both call directions, shortly after a call starts (five quick quiet sounds, a few seconds of silence, repeating). Leads: the phone's playback has no jitter buffer and plays hard zeros when it runs dry (voice.rs:408, 901-947), voice sent in bursts from the drawn frame, AAudio underruns; or a repeating sound triggered per frame now that the phone draws every frame during a call. Needs the phone's run.log. (2) Relaunching the app a few seconds after closing it shows the H logo, hangs 5-10 s, then closes; the next open works: likely NativeActivity re-created in a process kept alive (the stay-connected service) and one-time Rust init (logger, statics, audio, sockets) hanging or panicking on the second android_main. (3) After one or two calls, calls stop working until the app is closed and reopened: call or voice-session state not reset after a call ends. callmute (the mute privacy leak plus music silenced during calls) is still running and will be merged and released if usage allows.


## 2026-12-02

**Decision:** v0.1584.0 RELEASED and delivered (BUG-457: muted call audio is never queued or sent; music, tones and hum silent while voice is live). verify-runtime entered the world with zero panics; its one failure was the tree-card floor on fuji-forest-ground (783 of 1000), a picture judgment a LOW IMPACT boot (beside the operator's Helldivers 2) cannot meet. Fixed in scripts/probe-sweep.js: under a low-impact boot plan the tree-card floor is logged as a note, not a failure. Also: verify-runtime is now CONDITIONAL (release skill step 3 and CLAUDE.md standing permissions): only when a batch touches the renderer, shaders, pipelines, bind groups, startup, config or identity loading, the updater or the main loop; otherwise skipped and said so in the release commit.

**Why:** Operator, 2026-12-02: 'let's make sure we optimize development. 5-10 minutes is a long time ... If we optimize right we could theoretically stretch our AI usage limits further.' The boot costs his PC 5 to 10 minutes, closes his game, and its logs cost usage to read; a chat-only batch cannot break world entry.


## 2026-12-02

**Decision:** v0.1585.0 RELEASED and delivered: a playback jitter buffer in net::voice (the voice thread pushed each packet to the speaker on arrival, so the ring ran dry between late packets and played hard zeros; now after running dry it waits for 60 ms queued or 120 ms, and fades each restart in over ~2 ms). Aimed at the phone's call chirp, NOT confirmed: ruled out were the ring repeat (RING_EVERY 3 s, ends on answer, on_ring refuses while busy), the stay-connected notice (IMPORTANCE_LOW) and music (v0.1584.0 silences it in calls).

**Why:** Operator, 2026-12-02: 'Let's try to fix that chirp with our last 4%'. Without the phone's run.log the cause could not be proven; the jitter buffer is real VoIP architecture either way.


## 2026-12-02

**Decision:** The chirp SURVIVED v0.1585.0's jitter buffer (operator: 'Still made the sound'). Keep the buffer (real architecture), but the cause is elsewhere. FIRST after the 2026-12-04 reset: (1) a 'Send my log' control on the phone (Settings or the Bugs page: run.log as a file into a chosen DM, or to the bug report), since there is no adb here and no way to get the phone's run.log today; this also serves village support. (2) Voice diagnostics written to run.log with timestamps: every sound effect or notice sound played (id), every audio stream open, close or error, speaker underruns per second, voice session start and stop. Then one call, and read what fired at each chirp. Suspects still open: a sound played per call-signalling frame (ICE candidates arrive in a burst at call start), audio streams reopening, an Android system tone.

**Why:** Guessing has cost two releases; the next move is evidence.


## 2026-12-02

**Decision:** CHIRP DIAGNOSED (half): the phone app has NO ECHO CANCELLATION. adb logcat of a live call (platform-tools now in %LOCALAPPDATA%/Android/Sdk/platform-tools, operator approved it permanent; the app logs to logcat tag HumanityOS) shows the voice thread's AAudio mic opened with input source 6 (VOICE_RECOGNITION, AAudio's default) and the speaker with usage MEDIA / content MUSIC: cpal 0.18.2's aaudio host sets no input preset or usage, so Android applies no AEC. Operator: the chirp plays on the phone, then is heard on the PC 'as if it were going through the mic on my phone'; with the web side muted it still happened; timing 2 to 5 s after connecting, irregular; speech fine. Android played no tone, notification or stream restart during it. FIX (after the 2026-12-04 reset): vendor cpal like vendor/rav1d ([patch.crates-io]) and set the AAudio input preset VoiceCommunication on input streams (only voice uses the mic), plus AudioManager MODE_IN_COMMUNICATION via JNI while a call is live (restore after), so the platform AEC, noise suppression and gain apply; verify the speaker stays the loudspeaker. Then re-test: if the chirp's SOURCE remains (it is still unknown what first plays it: the web mute may not work, a separate bug to check), log every received packet's size and payload type for a call. Also seen again: a second call needed the app fully closed and reopened (the calls-stop-after-1-2 bug).

**Why:** Evidence from the phone's own log instead of guessing; the first two guesses cost two releases.


## 2026-12-02

**Decision:** v0.1586.0 RELEASED and delivered: Android echo cancelling (vendor/ndk sets AAUDIO_INPUT_PRESET_VOICE_COMMUNICATION on every input stream, dlsym-resolved for Android 8). First compile of the patch is CI's Build Android App on the tag. Applies to every mic use (calls, voice rooms, the mic test). PLATFORM STATE: web = the browser's own AEC/NS/AGC (getUserMedia constraints in web/chat/chat-voice-rooms.js); Android = Android's platform AEC from v0.1586; DESKTOP = NO echo cancelling (cpal/WASAPI raw capture; only our high-pass + gate, or RNNoise, in net::voice Proc::process). Speakers on the desktop app echo to the other side; headphones avoid it. TODO: desktop AEC (scan open alternatives per the compare-tools rule first: WebRTC AEC3 ports or bindings, speexdsp AEC, Windows' communications capture), and a recording feature (sing-along, voice notes, music) must choose its own preset (UNPROCESSED), not VOICE_COMMUNICATION: make the preset a per-use choice then. Watch for double noise suppression on Android with RNNoise mode (Android NS + ours may sound pumpy).

**Why:** Operator asked how echo handling differs per platform and whether voice-call mode covers voice rooms.


## 2026-12-02

**Decision:** CALL AUDIO PLAN settled (docs/reference/research/2026-12-02-call-audio-quality, committed 3073faf17). Operator answers: KEEP RNNoise built in as a noise-filter choice (not moved to a download); ACCEPT sonora as published (its sonora-agc2 tiny neural voice detector, no vendor patch). The call default becomes no-AI (sonora's WebRTC NS) when rung 1 lands. Build order: (1) sonora in net::voice: AEC3 echo cancelling on the desktop with the speaker-ring mix as far-end reference and ring fill plus cpal timestamps as the delay, WebRTC NS as the new default filter, gain slider after the cleaner; (2) keep RTP seq/timestamp in VoiceFrame, Opus in-band FEC + loss percentage, decode_fec / PLC on gaps; (3) neteq adaptive jitter buffer (early preview: test hard); (4) AGC2 limiter then adaptive gain; (5) Android single processing (Light while the VOICE_COMMUNICATION preset is active; rung 1 chain on Android 8); (6) DeepFilterNet3 as the optional AI download; (7) DTX/comfort noise, loopback echo reference. v0.1586.0's Android build compiled the vendor/ndk patch (Build Android App: success). CORRECTION to my earlier claim to the operator: RNNoise IS the default (v0.490), not Light.

**Why:** Operator: 'We need to make calls the best we possibly can', with an AI and a no-AI option for everything.


## 2026-12-04

**Decision:** DIRECTION: the communication app first (operator: 'Let's focus on the communication app side of things for now. Since this will be the most appealing to most people.'). docs/PRIORITIES.md TIER 0 gained a NOW block (it was five weeks stale and game-first; the game list is paused under it). Items 1 and 2: close the call work, then the phone blockers (whole-app updates, the reopen hang, swipe typing and emoji, notifications after a phone restart). No release until both are done (operator). In flight: three Fable agents resumed after the weekly limit cut them off with work uncommitted (calls stopping + web mute BUG-458/459, call-audio rung 2 loss repair, Send my log); one new agent on the whole-app update fix (data manifest inside the update APK, trusted through the APK certificate the whole-APK route already relies on). voice.rs and webrtc.rs are touched by both call agents: expect a merge conflict.

**Why:** The operator's assessment request after the reset; the priority file was routing every new session to game work.


## 2026-12-04

**Decision:** MERGED three of the four communication-app agents, no release yet (operator). (1) Send my log (03a56b6c1): Settings > Data and the Bugs page send a scrubbed copy of run.log (last 256 KB) as a sealed DM file; run.log is truncated each launch, so a person must send it BEFORE restarting after a failure (crash.log is not included yet). (2) Calls (e8bbc277e): BUG-458 five causes of later calls failing (shared voice-session flag, ClosePeer leaving the relay wait, socket drop leaving call_active, a dead WebRTC manager never replaced, web ring timer never cancelled) and BUG-459 web mute kept from the bar showing. The phone failure was NOT reproduced; the adb test session confirms. (3) Phone updates (c16eed41c, BUG-460): with no signed manifest the update APK vouches for the smaller route by the installed app certificate (UpdateInstall.java inspect, Android APK verifier, version checked twice); ~44-53 MB per release instead of 162.6 MiB. RELEASES ARE NOW DRAFTS until every file is on them: just tag makes a draft, every upload keeps draft: true, build-desktop.yml publish job runs scripts/publish-release.js (waits up to 90 min for the phone APKs); mirror and announcement wait for it. If the Android build fails, the desktop release stays a draft too: re-run it or gh release edit <tag> --draft=false. WATCH the first tag after this. Loss-repair agent (a97885a984bb2c15b) told to merge main first (voice.rs/webrtc.rs overlap).

**Why:** Operator 2026-12-04: close the call work and fix the phone blockers before any release. Draft-first releases stop phones meeting a release before its APKs and data manifest are on it, which forced the whole-APK download.


## 2026-12-05

**Decision:** PAUSED for the operator to game ("let's pause so i can game"). Two agents STOPPED mid-verify, work uncommitted in their worktrees: phone reopen hang + boot restart (agent-a16812a53ccf1cac4, its just verify had passed warnings and was building lib tests) and swipe typing + emoji (agent-ad83f345dfd49394c, lints passed, rig-tests/KATs and the relay check left). Their leftover cargo test build was killed.

**Why:** One PC, his share: a build beside his game bogs it down.


## 2026-12-05

**Decision:** RELEASED v0.1588.0 (b8509e41f), the communication-app batch, after merging the last two phone agents: swipe typing + emoji (03a5dec4b, BUG-461, our own InputConnection: TextInput.java + src/gui/text_input.rs, secret boxes marked private) and the reopen hang + boot restart (d7ebdfc43, renumbered BUG-463 and BUG-462; the process ends after the event loop with libc::_exit, all 18 configChanges, Boot.java receiver enabled only while Stay connected is on, connection_only headless engine). Checks on the release tree: both builds 0 warnings, 7479 lib tests, lints, rig-tests, verify-runtime 3/3 panics=0, verify-browser-webrtc 4/4. Delivered (check-delivery OK). FIRST DRAFT-FIRST RELEASE: watch it publish once the Android APKs land. Swipe-away now ends the app and its connection (the hint already said so). 124 compatible crate updates deliberately left for after the phone session, so they do not confound it.

**Why:** Operator 2026-12-04: release once items 1 and 2 (close the call work, the phone blockers) are done; both are code-complete.


## 2026-12-05

**Decision:** v0.1588.0 PUBLISHED by the draft-first flow on its first run: the release stayed a draft until all 23 files were on it (the update APK and data manifest included), the publish job flipped it, then the announcement and the VPS mirror ran (all green). MERGED after it, unreleased: Send my log sends the previous run and the crash record (6f3789433; each start moves run.log to run.prev.log, src/log_files.rs; the sent file is humanityos-logs-<date>.txt, 4a2c9f77c; CLAUDE.md names run.prev.log for boot failures) and emoji pictures in text boxes (810624e8b, emoji.md rung 5: widgets/emoji/text_box.rs layouter + paint at galley_pos; never on password boxes; names in room/DM/group/server rows). orgvote2 resumed in its own worktree (agent-a767f697d305a0043) with the handoff design plus the operator's 2026-11-30 answers, vote durations and indefinite votes included.

**Why:** Operator 2026-12-04: the communication app first; these follow-ups make help after a crash and phone typing work.


## 2026-12-05

**Decision:** MERGED emoji in labels (afc8112ff: emoji::Label for names in member/friends lists, profile card, orgs, safety lists; U+FE0E and stray U+FE0F drawn as nothing). orgvote2 reported done (branch worktree-agent-a767f697d305a0043, HEAD 1d6046d6a then a9cc1ea8f) but is NOT MERGED: two critics refuted it. Gate/pages critic: an honest close counts only what 16 heads reach (PREV_MAX) and flipped a 10-10 tie to passed; the new vote-only delivery path lets a removed member fill the 10,000-entry cap; the website judge throws on a malformed non-member note and stalls the page's mail. Protocol critic: a refused-entry chain makes the fold cubic (43 s, 2 GB at 1,610 entries); ghost electorates (a removed or current admin puts questions to keys the fold never counts as members, and wins); any organiser can dispute a settled result forever; closes_at counted from the asker's clock; JSON envelope parity (a float created_at); a refused handover acceptance still voids members (older). All forwarded to the orgvote2 agent (same worktree), which is fixing them; both critics re-attack before any merge.

**Why:** Signed-log rules decided on every member's app need adversarial review; green tests built from honest entries missed all of this twice (memory feedback_signed_log_rules, round two added).


## 2026-12-05

**Decision:** MERGED OpenMoji Black as the bundled emoji fallback font (b614c12dd; operator: "Let's download the pack. I'd rather have a full set instead of seeing boxes everywhere."). orgvote2 PAUSED for the operator's gaming at a clean tree, branch worktree-agent-a767f697d305a0043, commits 302d23fc5 (rules: one membership fold, closes add up instead of disputed, never-voided questions/closes, witness rule, strict envelope, cost fixes), ac97ace88 (delivery gate: a non-member's note carries only their own valid votes, 3 per question, up to a day after closing), a0beab545 (screens + phone scenes), a922ce75e (docs/words WIP). Not merged.

**Why:** Agent asked to commit and stop so the PC was free; its report lists what is still unverified.


## 2026-12-06

**Decision:** Component upgrade wave (operator: "Let's see about updating egui and anything else that we can/should."). MERGED: bc2a5fc77 Windows CJK fonts per need (Yu Gothic + YaHei + Malgun; BUG-464: zh.json drew 26 hanzi as boxes, Korean none). d71de7439 cargo update (129 compatible). In flight, each in its own worktree: (1) egui 0.31 -> 0.38 with wgpu 24 -> 30 (egui-wgpu 0.38 needs wgpu ^30; wgpu 31 exists but cannot be used yet), stepped per minor version, the ONLY agent allowed to boot; (2) RustCrypto generation + bip39 3 + the ml-dsa/ml-kem exact pins, golden vectors first, no output may change; (3) networking/misc: reqwest 0.13, ureq 3 (and whether both are needed), tungstenite 0.30, tower-http 0.7, str0m 0.26, rand 0.10, keyring 4, notify 9 and smaller. Also running: all-scripts research (docs/reference/research/2026-12-06-all-scripts/) and orgvote2 (resumed, with the causal-order rule for backdated removals).

**Why:** egui 0.31 does no shaping or right-to-left and only per-character font fallback; 0.35 adds harfrust, 0.37 system font provider and colour emoji. Keeping components current deliberately (memory feedback_keep_components_current).


## 2026-12-06

**Decision:** Upgrade wave, part 2 MERGED: 3d4da83e8 Library copy of CREDITS.md resynced (check-library-fresh had failed CI Verify on b614c12dd and 026e7cfed; every source doc edit needs node scripts/build-library.js). e6b9df71f crypto generation (aes-gcm 0.11, pbkdf2 0.13, sha2 0.11, hmac 0.13, bip39 3, getrandom 0.4, ml-dsa =0.1.2, ml-kem =0.3.4; golden vectors from Node's OpenSSL first, no byte changed). db61521ff ml-dsa/ml-kem `zeroize` feature ON (the agent left it as an 'operator decision'; it is protection that changes no output, so the orchestrator made the call). cb6986e79 PQ-TLS research (docs/reference/research/2026-12-06-pq-tls/). 3a9920682 networking (reqwest 0.13, tungstenite 0.29, tower-http 0.7, str0m 0.26, rand 0.10, keyring 4, ureq 3.5.2 behind src/net/http.rs and humanity_protocol::http_client, tests/http_client_lint.rs; verify-browser-webrtc 4/4). DISPATCHED: TLS to aws-lc-rs as the only rustls provider (X25519MLKEM768 hybrid on every Rust connection; desktop socket off native-tls/SChannel). orgvote2 round-three fixes reported; both critics re-attacking (scripts in scratchpad critic-orggate3, critic-orgproto3).

**Why:** PQ TLS: ring has no ML-KEM (upstream closed it) and rustls 0.23.48 deprecates it; AWS-LC is ALREADY linked into the desktop and APK via str0m -> dimpl -> rcgen, so the switch removes ring there (KISS: one provider). Both servers' nginx (Debian 13, OpenSSL 3.5) already accept the hybrid from browsers, measured 2026-12-07; leave ssl_ecdh_curve unset (naming the hybrid breaks Debian 12 self-hosts).


## 2026-12-06

**Decision:** Upgrade wave, part 3 MERGED: b7034bc2d post-quantum TLS for every Rust connection. rustls 0.23.48 with aws-lc-rs as its ONLY provider (desktop, relay, phone), X25519MLKEM768 offered first with an X25519 share; tungstenite on rustls on every platform (native-tls and OpenSSL gone from the lock; the desktop arms removed from ws_client.rs and live_viewer.rs); ureq 3.6; test_server::OneGroupServer proves the chat socket, ureq, reqwest and the federation socket each agree the hybrid with a hybrid-only loopback server (hybrid-first test seen red on ring). Both live servers agree X25519MLKEM768 (nginx untouched; Debian 13 OpenSSL 3.5, ssl_ecdh_curve unset). Relay +0.85 MiB. At merge also fixed src/net/client.rs: multiplayer set non-blocking only on plain ws://, so a wss:// link stayed blocking. gen-third-party-notices.js now follows an optional dependency only when an enabled feature turns it on (weak dep?/feat edges listed ring as built in); notices 750 to 696. CI: Verify failed on b7034bc2d for a stale data/library/SELF-HOSTING.md (third time this wave); 4f13c75d5 resynced it and 22d5ba60f put check-library-fresh and the notices regeneration into the merge-agent skill step 4. Everything green on 22d5ba60f, Android (dispatched by hand: Cargo.toml is not in its path filter) included. Still open: DTLS for calls and device files stays DTLS 1.2 classical (dimpl 0.9; hybrid DTLS unreleased).

**Why:** The operator asked for the component updates; ring has no ML-KEM and rustls deprecates it, and AWS-LC was already linked into the desktop and APK, so aws-lc-rs removes a C library there rather than adding one. Lessons: answer is-X-compiled with cargo tree -i or the compiled-package list, never cargo metadata or Cargo.lock (weak features); test-only crates go in [dev-dependencies], not behind test-support; never share CARGO_TARGET_DIR across checkouts (HUMANITY_REPO_ROOT is baked in); rcgen needs default-features=false; Android CI does not run on a Cargo.toml-only change, dispatch it.


## 2026-12-07

**Decision:** Upgrade wave, part 4 MERGED: 70ef10ee6 egui 0.31 to 0.38 and wgpu 24 to 30, seven steps each compiled and tested on its own, merged with main (Cargo.lock re-resolved so every version comes from one of the two tested locks; notices 709). egui PR #8698 carried in vendor/egui and vendor/epaint (right-to-left caret overflow, a crash in dev and test builds typing Arabic or Hebrew); drop the copies when an egui release carries it. gui::theme::translucent keeps 0.31's see-through colour mix (egui 0.32 made faint colours about a fifth as bright: the nav rows and Settings had faded unseen across six steps). Checked on the merged tree: native and relay at 0 warnings, test-lib (one updater flake), lints, Library and doc links, verify-runtime 3/3 with 0 panics (fps noisy, no clear change against earlier sweeps). Also 8717ab06d: just verify runs check-unreferenced first.

**Why:** The operator asked to update egui and anything else we can (2026-12-06). Open: the web mirror mixes rgba() in sRGB as egui 0.38 does, so native was always brighter than its mirror (a look pass can retune and drop the helper); egui's rounder corners and button greys are not pinned; a root panel appearing while an auto-id text box has focus costs focus once (explicit ids plus a lint); next egui pass #8577 and #8990; the crate pass after egui (ron 0.12, toml 1, hecs 0.11, glam 0.34, rapier3d 0.36), then all-scripts step 2.


## 2026-12-07

**Decision:** Organisation decisions round six FAILED both critics (rules: 6 blockers incl. a former owner retaking the organisation by a double handover with a ground smaller-id tie, a removed admin ending a week-long vote on day 1 by dating his close ahead, Final results flipped by a late vote plus a second close or by one more minute re-ordering the book, a removed clerk's minutes, a removed admin minting Passed-Final decisions because the author exempted questions and closes from strong removal; delivery: 4 blockers incl. one global 2,000-entry shadow room a removed member floods to push honest votes off every phone, a book village's votes stored by nobody with no attacker, the join law false at the cap, former members driving want-mail floods). Every round-five blocker closed. A challenger designed round seven (scratchpad org-round7-design.md: numbered book pages with members' support deciding forks, the page as the witness of time, Final/Disputed/Provisional, C4 scope as the brief said, handovers without id ties, per-signer store buckets, a members-only gate, IndexedDB on the website). Operator answered three questions: keep both modes, default no book, with the WIDER no-book promise shown side by side; members' signed activity decides a book fork; disputed ownership waits for a decline for now. Round seven dispatched to the same author, harness first (red on round six in both apps).

**Why:** Six rounds have each fixed one leak and found the next; the round-six laws were right but checked only the store and equivalent copies, never that a Final result keeps its outcome. Memory feedback_signed_log_rules lessons 23-30 and project_org_finality_choice hold the detail.


## 2026-12-08

**Decision:** Upgrade wave, part 5 MERGED: cde461e26 every writing system. 203 bundled Noto Regular files (27.7 MB, OFL 1.1, finding 2026-12-07-noto-fonts-every-script) loaded lazily through egui 0.38's FontProvider from data/fonts/scripts.json; Chinese, Japanese and Korean from the computer's fonts through fontique, locale following the interface language, kana/Hangul messages in their own style; egui PR #8577 (right to left) hand-ported into vendor/epaint plus our caret-in-cluster and Thai/Lao/Khmer/Burmese word-end patches (icu_segmenter dictionary only, the LSTM model left out under AI-optional). 12 Unicode 16/17 scripts have no Noto font yet and are said in words under the message and listed in Settings. Agent checks: test-lib 7554, RTL test red first, Panic glyph policy over every bundled script, epaint's 108 tests, 280 snapshots, verify-runtime 3/3 0 panics; first frame 750 to 764 ms (noise), font setup 20 to 3-8 ms. Organisation round seven reported all gates green (7,667 lib tests, harness red on round six in both apps); both critics re-dispatched against it with an L5 extender and a cap generator before any merge.

**Why:** The operator chose every non-CJK script (~28 MB) on 2026-12-07 so no message shows boxes. Open: the website's side is decided in ui-system.md, not built; Burmese is in the snapshot but not the wrap test; #8990 does not stack with #8577; the crate pass (ron, toml, hecs, glam, rapier, resvg, tungstenite, windows) told to merge main for the new font crates.


## 2026-12-08

**Decision:** v0.1589.0 RELEASED (draft until its builds attach; delivered locally, check-delivery OK): the upgrade wave complete. c3c74752c crate pass merged (resvg 0.51, ron 0.12, toml 1.2, hecs 0.11, glam 0.34; holds with dated reasons: tungstenite 0.29 for axum, windows 0.62 for wgpu-hal/cpal/fontique, rapier3d 0.22 because 0.36 drags glam 0.33 and heapless 0.8; rapier KEPT, it is the planned physics in construction-architecture, simready-props and gravity-and-movement), plus nine compatible updates folded into the release (crypto-bigint 0.7.12 among them). Checks on the release tree: lints, rig tests 2,257, test-lib 7,555, verify-runtime 3/3 0 panics (the blue-marble frame identical to the egui merge's), verify-browser-webrtc. Organisation round seven FAILED both critics (rules: 5 blockers, a founder's prev:[] page stops the book and retakes ownership, a book fork makes a Final vanish, a withdrawn offer is a permanent key, a removed clerk stays keeper, a wrapped future close throws out on-time votes; delivery: 3 blockers, gather's 10,001 input-order cap freezes phones, a former member's votes brick the lifetime, counting reads refused entries the relay never carries so phones split for ever). Round eight designed by the challenger (the book as a true sequencer, results read from closing pages, three-step handovers, one set for store/count/exchange) and, NEW PROCESS, both critics attacked the design on paper before any build: 4 + 2 design blockers, chiefly S3' evicting a signer's own unfollowed closing page so a clerk flips Final(passed) to Final(no_quorum). Designer revising (org-round8-design.md v2, review in org-round8-design-review.md).

**Why:** The operator asked to update egui and anything else we can; the release was promised for his morning. Design review before building costs ~30 minutes against a ~4 hour build-and-attack round; seven build rounds had each failed. Two operator questions pending from the design (who settles two versions of a book page; a removed member's last vote), to be put once v2 survives review.


## 2026-12-08

**Decision:** v0.1589.0 PUBLISHED (Latest; every build attached). Organisation round-eight design v2 FAILED the paper review (5 design blockers: X1 the store's standing test stricter than the count's, X2 a second page bypassing the appointer exclusion, B1 16x128 absorption drain, B2 park livelock, B3 the relay's 1 DM/s per sender makes 2,500-member fan-out unreachable). v3 written by the challenger (scratchpad org-round8-design.md, 880 lines; v2 kept as org-round8-design-v2.md): one standing function for store and count, chain-wise confirmation plus B1b, absorption bounded by what an entry brings in, one latest entry per DEVICE (new dev field, up to 16), a carry act so quiet groups reach final, a top-of-book-only tie-break, co-founders as a fixed list, and SCOPING: rules sound at any size, the first build targeted and stated in the app at 64 members and 10,000 changes per group life (renewal and village-scale delivery are later rungs). v3 sent to both critics for a third paper attack. Operator questions now Q1-Q5 (Q4 the size target, Q5 the no-book limits), to be put once v3 survives. In parallel, from docs/design/mobile-pilot.md: C4 voice messages (both apps, one shared Ogg-Opus-class format, a dated encoder scan) and C12 local search in DMs and groups plus C11 (a)(b) lost-phone words, each in its own worktree, no game boots.

**Why:** The communication app is first (operator, 2026-12-04); TIER 0 items 1 and 2 wait only for the plugged-in phone session with him, and item 3 (organise and vote) is in design review, so the pilot plan's open chat gaps are the next communication work that needs no operator input. The scale cut follows the v2 delivery review: a village-scale claim was arithmetic the relay's send limit refutes, so the app must state a real size and grow in rungs.


## 2026-12-08

**Decision:** Organisation round-eight design converging on paper: v3 FAILED (9 blockers: the relay's reach gate refuses org notes without a friendship pass and the 131,072-byte frame cap drops oversized notes, both code facts v3 never read; chain-wise confirmation flipped a confirmed Final). v4 was a REMOVAL pass (8 mechanisms removed, 10 replaced) with majority confirmation plus an own anchor, the transport's real gates listed from the code, and rung 0 'the org door' (the operator's 2026-11-15 org pass made concrete); both critics: converging. v5 and v6 targeted fixes; v6 judged buildable for rungs 0-3 by the rules critic with one more rule (stay at the fork: an undecided app abstains, since any count-based choice let just over a quarter of the accounts plus the clerk flip a Final). v7 (scratchpad org-round8-design.md) takes every finding; at both critics for a confirming review. Structural finding: without a minute book (no witness of time) every 'same time' rule is the signer's choice, so no-book limits are STATED not prevented, and four of the operator's accepted 2026-12-07 no-book sentences turned out false as worded (rules unchanged; v7 section 10 lists old and new side by side for him). New operator questions: Q4 a first-build size target (64 members, ~10,000 changes per group life, stated in the app), Q6 the org door wording, Q7 whether new groups keep a book by DEFAULT (recommended yes, safe by default). Side findings fixed: BUG-465 (711e5a4ac, dm_batch paged by bytes at 1 MiB: a full mailbox page of ~26 MB exceeded the desktop client's 16 MiB frame limit and its fetch failed for ever); BUG-466 (DMs lost when a socket lags the 256-slot broadcast channel; agent in a worktree, extended with a relay resync notice). Rung 0 waits for BUG-466.

**Why:** Seven implementation rounds failed; designing on paper with two adversarial critics costs ~30-60 minutes a round against ~4 hours per build-and-attack round, and found code facts (reach gate, frame cap, mailbox defects) no implementation round had. The operator decides on the questions' wording, so false wording was treated as a blocker.


## 2026-12-08

**Decision:** Merge queue cleared to main (no release, per the operator: "not worry about a release until the work is done"): 42f511f36 check-schema-paths knows the crate workspace (preflight was red on 105 correct paths); 1f2ddc708 data/input.toml deleted (a keymap nothing ever read; bindings.rs ACTIONS is the one source, a test refuses a second); 5289b8ac3 voice messages (pilot gap C4, the last of C1-C8 in mobile-pilot order) with the file-size ratchet met by moving code (gui/settings_state.rs out of gui/mod.rs, budget 4,800 to 4,380; voice_note::draw_attachment); 89f0298ea death_pack uses its own RULES_FILE; 1d3facb1b website background as a ladder of sizes; 2ce4f0f4e/943a3c1f3/f147a8d70/06010a019 kitchen 123, weapons 142, armor 99, enchantments 92 (all cited; enchantments read by no code yet, by design); the sky band-source and object research, the sky plan (docs/design/sky-spectrum-and-senses.md) and 15 permission-email drafts (docs/outreach/permission-requests/, the operator sends them himself when he chooses); 4447a1be8 his sky answers recorded (standard implants refitted, specialty lost; evolved in the genes; implant-display rule and gene-mod carry-over still his). Build slot found deadlocking (lib-test-native learned 18.1 GB > 17.6 GB idle free): task chip offered; HUMANITY_BUILD_SLOT=off used per command meanwhile. In flight: org design v13 (v12 READY with the delivery critic; the rules critic refuted the pushed-out bound, fixed by restoring a removal with its own org_until, one column), item attachments, missing materials plus borrowed-name renames, a critic over the item numbers.


## 2026-12-09

**Decision:** Operator answers (2026-12-09, "I'm happy with your suggestions"): server system log kept 14 days, set on BOTH servers as /etc/systemd/journald.conf.d/90-humanity-retention.conf (vacuumed; oldest relay entry now 2026-11-27; undo = remove the file and restart systemd-journald); the intro asteroid is a regional strike Earth survives, on Silverdale seen from Mount Rainier, "as big as we can without causing many years of atmospheric poisoning" (intro design agent reworking; the place is his choice, never tied to him personally in docs); loadouts Q1-Q5 accepted with his additions in docs/design/loadouts.md 13.1 (exosuits designed hardware-first, motor size sets limb minimums, same rule for mechs; standard arena kits; designer also an in-world touch display); org round eight: a minute book by DEFAULT, and volumes in the FIRST build ("Why bother putting arbitrary limits if these groups are meant to survive forever?"), v14 design under way; enchantment answers recorded. Merged today: calls over 443 (389c6cf3c, NOT live until DNS), first-run language and the corrected safety page (0a382764f), loadouts plan and rung 0 (3c4840b88), BUG-475 logged.

**Why:** His answers; the org limit exists because one signed history is sent whole to every newcomer and kept on every phone, and volumes remove it.


## 2026-12-09

**Decision:** Merged and pushed overnight while the operator slept: Library Things catalog (3514e03dd); privacy gaps BUG-470..474 (c6a18bb36: MP4/MOV dates, WebM/MKV, TIFF/DNG strips, website HEIC asks, relay log names nobody, journald 14 days in provision); BUG-477 canvas colour profile (acc318aa4); key bindings in data/keybinds.toml, Notepad-editable and hot-reloaded (09bd856b0); map packs fetched when needed, phone APK ~106.5 MB from 189.1 MB, pilot C2 (b) S8 (132f6a188). Org v14 reviewed by both critics (reviews in the round-eight folder, b2762059e): the door passes D5; the book half of volumes kept with lines; the no-book half redesigned in v15 (agent writing it, recommending option A: only owner or organisers start a no-book volume; Q9 to the operator). Rung 0 (the door) dispatched to build. Intro design (Tolmie Peak summit, 250 m at 17.5 km/s, impact.js) verified by a critic and HELD unmerged until the operator says the Silverdale name may be public; its 14 questions go to him.

**Why:** Operator: resume work, merge agents as they report, communication first then organise and vote. Weekly usage at 83% with 1.5 days to reset, so one large build at a time.


## 2026-12-09

**Decision:** Operator answers (afternoon): org Q9 = option A (no-book volumes started only by owner or organisers), Q8 accepted; intro may name Silverdale publicly, Q1 nobody hurt agreed, Q2 gantry and liftoff at I+360 s agreed with one big asteroid plus smaller pieces breaking off on the descent, Q12 (The Dream) undecided: first make the 250 m collision look real from the summit, else a dream sequence of any size with real physics; Q3-11, 13, 14 unanswered (recommendations are working assumptions). Calls over 443 live on united-humanity.us.

**Why:** His replies 2026-12-09 afternoon; the intro agent is recording them and adding fragmentation before its merge.


## 2026-12-09

**Decision:** Evening: intro design merged (dfb73666c; Silverdale public with his go-ahead; fragments section 4.9 not yet critic-checked; rung 1 reads Collins 2017 before relying on companion booms). Camera test gate fix pushed (c3d49788a): 09bd856b0 had broken the relay-feature TEST build (CI Verify red); lesson: after a merge that gates code to native, run verify-relay or the relay test build, not only cargo check. Org rung 0, the door, merged (8f648f005). In flight: seam fixes agent a99a459fcb2c67dab (BUG-478..490: large-WebM privacy, refused key file kept, storage switch carries identity.json and person files via SQLite online backup on a worker thread, planet snapshot, phone sweep, phone Controls card, Portable watch, web root CSVs, desktop map packs); v15 rules and delivery critics (also judging the built door). Next after them: org rung 1 (the harness) per design section 11; public.guide calls-443 steps after the next release.

**Why:** Operator: resume; communication first then organise and vote. Weekly usage 87%, resets 2026-12-11 03:00 UTC.


## 2026-12-10

**Decision:** Overnight 12-09/10: seam fixes merged (e9d17187f, BUG-478..490); v15 critics (reviews/ in the round-8 folder) found the BUILT door not done (3 HIGH: frames past 131,072, ordinary-path bypass of switches, website outbox dropping passes); v16 written and merged (a39ff6549); operator re-confirmed option A after being told the split, reset caveat and 3,400-member cap (b48336f76); door fixed to v16 (c165f8d24, BUG-491..501; open: website half of D10 join-offline test, page load/saveNow end to end, accept-card snapshots). Lesson: a scratch build into the main target/ poisoned HUMANITY_REPO_ROOT for humanity-ai-protocol (cargo clean -p). In flight: v16 rules and delivery critics. Next: rung 1 (the harness) after them, likely after the weekly reset.

**Why:** Operator: organise and vote after communication; usage 92% weekly, resets 2026-12-11 03:00 UTC; another session shares the checkout and the budget.


## 2026-12-10

**Decision:** Operator simplified organisations: no-keeper groups and volumes DROPPED from the first build (e77d33182; round-8 design frozen at v17, Q10 withdrawn); CLAUDE.md gains his no-duplicate-pages rule. Rung 3 planned as docs/design/organisations.md section 8c (cc16b042a): org events in the ONE Calendar, announcements + members chat as the org conversation in the ONE Chat, own events synced between own devices as notes to self; rungs 3a, 3c, 3w first (3a and 3c need nothing; 3w waits for the door). Open question to the operator: the door (approved 2026-11-15 for change notes only) would also carry events and group chat; accept card wording changes. In flight: door finishing agent a430c2192b82bd05f (v16 delivery review items; told to drop MEMBER_CAP). Next after the weekly reset (2026-12-11 03:00 UTC): merge the door, dispatch 3a and 3c in parallel, then 3w, 3d, 3e, 3f, 3g.

**Why:** Operator 2026-12-10: "I almost feel like we are overcomplicating this" then "Yeah, let us do that" and "I want to avoid as many duplicate pages as possible." Usage 96% weekly at 18:40 UTC.


## 2026-12-10

**Decision:** Door finish ready to merge: branch worktree-agent-a430c2192b82bd05f tip 53506eeb2 (BUG-502..514; MEMBER_CAP removed again per scope change; agent ran native+relay checks, 471 lib tests, verify-relay, lints, 142 web tests, doc links on its final tree). Squash blocked by another session's local edits in shared files (en.json, glossary, navigation); background wait running. Before committing: review the 18 removed test lines (git diff main...BRANCH | grep removed asserts), rerun the door web tests on the merged tree. X1 own-devices-first self-copy still unbuilt. Operator approved the door carrying events and group chat (1d8ec83fc).

**Why:** Keep the pending merge across a compaction.


## 2026-12-10

**Decision:** Door (organisations rung 0) finished and merged: 751ec2951 (BUG-502..514). Checked on the merged tree: native + relay checks zero warnings, 471 lib tests, lints, 122 web tests, script versions, doc links 0 broken, encoding, verify-relay ok. Removed test lines reviewed: all replaced by stricter ones. Still unbuilt: X1 own-devices-first self-copy. NEXT (weekly usage 99% until 2026-12-11 03:00 UTC): dispatch rungs 3a (event record + store), 3c (fold learns event/announce) and 3w (website org engine shared) in parallel per docs/design/organisations.md 8c.10; then 3b, 3d, 3e, 3f, 3g.

**Why:** Usage cap; the plan is ready and the door no longer blocks 3w.


## 2026-12-10

**Decision:** Resumed after the game. 3w merged (607c2a91b). 3c (branch worktree-agent-a2355f9bd8b119552, head 1d3fe26b4) and 3a (worktree-agent-a23558f429f50d2cd, head c63996b8c) reported and were reviewed; checks re-run on the 3c tree all pass (129 lib, verify-relay, lints, 85 web). Both WAIT to merge: another session has uncommitted edits in their files (it is moving src/gui/sealed_file.rs into crates/humanity-core and mine_tasks onto it; Cargo.toml bumped). After that commit: squash 3c, then 3a (point calendar_mine.rs at humanity_core::sealed_file; en.json/i18n-en.js/script-versions conflicts regenerate). Dispatched: BUG-516 fix (agent adf6738eb7ca0e24f: org payloads must be byte-exact canonical CBOR, the desktop and website read repeated keys and float64 differently, so a member could fork the fold) and rung 3d (agent a5bc11c4c163e5d1f: org events in the one Calendar, built on the 3a+3c branches, told to unify the two event records). 3b waits for the other session's mine_tasks change. PAUSED by the operator ("let's pause") at about 23:35: BUG-516 (adf6738eb7ca0e24f) had merged 3c and origin/main and was running its last cargo checks; 3d (a5bc11c4c163e5d1f) was writing its records while compiling. Their work stays uncommitted in .claude/worktrees/agent-<id>: on resume SendMessage each id to continue, never clean those worktrees. The sealed_file move landed meanwhile (8a21336d2), so 3c and 3a can merge once the index is clear.

**Why:** Merge agents as they report; go wide; the other session owns those files until it commits.


## 2026-12-11

**Decision:** PAUSED by the operator ("Let us pause so I can game") minutes after dispatching rungs 3a (agent a23558f429f50d2cd), 3c (a2355f9bd8b119552), 3w (a2d08b652b56c7055). All three stopped mid-work; their uncommitted work stays in .claude/worktrees/agent-<id>. On resume: SendMessage each agent id to continue (3w was at just lints, nearly done; 3c had its first red batch; 3a was rewriting the personal store). Never clean those worktrees.

**Why:** Free his PC for gaming.


## 2026-12-11

**Decision:** Documentation audit (operator: "audit and update and create any missing developmental design documents" plus modding/developer tutorials). 7 auditors, ~30 writers, 3 fact-checkers: 57 new docs/design system docs, every stale one fixed or bannered, docs/design/README.md indexes all 300; 15 modding guides (docs/user/creating/, start modding-basics.md); 7 contributor on-ramp guides plus 4 docs/dev walkthroughs; 2 How-to procedures; headers and comments that promised hot reload corrected. Record: docs/dev/docs-audit-2026-12-11.md (bugs found, follow-ups, lint ideas). BUG-518 opened (4 signed routes in the query string get 414 from nginx).

**Why:** Agents and modders act on these docs; the audit found about a third of verdicts STALE, most often reload promises and status lines lagging the code.


## 2026-12-12

**Decision:** PAUSED by the operator ("let's pause") with organisations rung 3 merged up to 3d but NOT yet on main. Branch merge-rung3d (head 231c0072a, in worktree .claude/worktrees/agent-a5bc11c4c163e5d1f) holds seven commits on main 37d3a7324: 3c, 3a, the BUG-516 fix, BUG-517 opened, a code-map refresh, 3d, a code-map refresh. Checked green on the tree before the last rebase (main 718ed79ad): native and relay checks without warnings, full lib tests (updater::tests a known load flake, 30 of 30 alone), lints, rig-tests, validate-data, doc links, encoding; verify-relay passed before the BUG-518 rebase. The last rebase (over the top menu, cde9017fb..37d3a7324) was clean; its delta checks were stopped by the pause. ON RESUME: in that worktree, git fetch, git rebase origin/main (regenerate with just code-map on a code-map conflict; a settings-app.js version conflict takes a fresh stamp and node scripts/record-script-versions.js), run cargo check native and relay, just test-lib calendar org navigation phone drafts person_files settings page every_page sealed_file canonical strict, just lints, just rig-tests; then in C:\Humanity confirm nothing uncommitted overlaps (git diff --name-only against the branch), git merge --ff-only merge-rung3d, git push origin main, rm -rf the 3a and 3d worktrees target folders, and append the drafted journal entry (scratchpad hos-journal-entry.json, or rewrite it). Then STOP for the operator to assess: 3b, 3e, 3f, 3g and BUG-517 are not dispatched. Never clean these worktrees.

**Why:** Free his PC. Every check process was stopped; no agent is running.


## 2026-12-12

**Decision:** Registry hot reload rung 1 landed (eb3e0fc6a, v0.1589.10; BUG-518 before it as 65ff3fd67, v0.1589.9). A save to any registry data file is read again about 300 ms after it settles: the load reports what it read (embedded_data::reporting), marks (mtime, length) taken before the load decide what changed, the load runs on a worker thread (39 files and a folder in about 200 ms, debug, measured), a CHANGED file that does not read refuses the whole reload and the game keeps its last good registries, DataStore::absorb swaps every key at once, registry_reload::mirror refreshes the GUI copies in the same pass. Settings > Data has the Reload button; dev verb reload_data and MCP game_reload_data. The Cheats page species list (moved from Dev by d00e4c1ef with a once-a-run OnceLock read) now comes from the registry too. Landed by fast-forwarding main and merging my hunks into the four files another session had open (en.json, FEATURES.md, i18n-en.js, the Library search index), their edits checked line-for-line unchanged.

**Why:** Operator: "We need to make this process as good as possible. Hot reload also helps us develop and reduce token usage waste." Reload on save, not on a timer (his question, answered 2026-12-11). Worker thread because 200 ms on the frame is a visible hitch (hot-reload.md section 7 point 9). Not done: the drafts lib test is red on main from 4aa809240 (offer_work.rs unlisted), the other session is reworking that file; next is rung 2 in docs/design/hot-reload.md (the files outside the registries that still need a restart: sounds.toml, particles.ron, keymaps.ron, theme.ron from a text editor, laws.json, garment_textures.json, then the words).


## 2026-12-12

**Decision:** Organisations rung 3 merged up to 3d, then STOPPED for the operator's assessment (his words: "Let's finish the work you've been doing then we'll pause to assess what to do next specific to this chat session."). LANDED on main (afb63ac4b..eacb67378, 2026-12-12), squashed one commit per piece: 3c (the fold learns event and announce, both apps), 3a (one event record, crates/humanity-protocol/src/calendar.rs and web/shared/calendar-event.js; my own events sealed per identity under calendar/), the BUG-516 fix (organisation objects are read only as byte-exact canonical CBOR, both apps, fixture scripts/tests/fixtures/org-canonical-v1.json), BUG-517 opened (every other signed or sealed reader still reads loosely; the DM inner part's ts written 1.0 is the sharpest), and 3d (organisations' events in the one Calendar with a tick per calendar, Edit and Cancel for calendar.edit holders, the Coming up card on the organisation page, one set of event rules; the month 0.40 ms per frame in release). Checked: the full lib tests (7,909 passed) and verify-relay on the tree before the last rebases; on the landed tree native and relay checks without warnings, lints, rig-tests (2,460), validate-data, the touched lib tests, script versions, page meta, the Library copy, doc links and encoding. Landed beside other sessions' open files with the docs/ai/orchestrator.md procedure (git reset to the commit, checkout of the untouched files, the generated map regenerated, index tree proved equal to the commit). The fling ratchet lowered to 84 (3d flung the Calendar list). NOT dispatched, waiting for the operator: rungs 3b (own-device sync), 3e (answers), 3f (reminders), 3g (the organisation's chat and announcements in Chat); BUG-517.

**Why:** Five other sessions shared the checkout this stretch, so each merge was rebased onto main several times (the docs audit, the title-screen boot page v0.1589.8, the three red lib tests' fix, BUG-518 v0.1589.9, Offer your work, the top menu) and landed by fast-forward only once nothing uncommitted overlapped. Lessons: (1) squashing a branch that merged another branch non-squash conflicts wherever its fix edited that branch's lines; apply only the fix's own diff (git diff <fix>^ <fix> | git apply -3). (2) After a rebase that auto-merges two sessions' edits to one list (person_files STORES, drafts NOT_DRAFTS), look for doubled or contradictory entries: git merged both cleanly and the build still passed. (3) A worktree file with mixed line endings (a node edit writing LF into a CRLF checkout) fails gen-page-meta --check while the committed blob is fine; git checkout -- the file and re-check. (4) Agents' briefs must name the scratch-file prefix rule (docs/ai/orchestrator.md:135); these did not.


## 2026-12-13

**Decision:** The base service and Hardware added to the plans as designs only, no code (operator: "Sounds like a good idea, let's add it. How else can we improve these systems? I don't want to develop until we have the full idea fleshed out."). He then reshaped the background mode into the base of the app: "Could we have like an ID background service that's the base background. Then we could right click to load chat and that's all it loads, is chat. ... like Steam or Discord running but, lighter with configurable options that boot." New: docs/design/base-service.md (ONE process: `HumanityOS --background` with no window or graphics device, started at sign-in only if chosen; tool windows opened from the tray each draw one page through the existing dispatch, as screen_surface.rs already does for wall screens, so no duplicate pages; the full app and 3D world on Play, dropped again on close; a per-user local pipe only for single-instance and "open X"; duties each off by default: messages and calls, reminders with calendar rung 3f, synced folders, the relay backup pull replacing scripts/backup-relay-from-vps.ps1 and its scheduled task, remaps; it follows the identity unlock choice and the unlocked key never leaves the process; 8 rungs) and docs/design/hardware-customization.md (Settings > Hardware: inventory, fault checks with a health report, layouts stored as roles that carry to new hardware, accessibility, a read-back-up-show-write-verify pipeline for device settings, one TOML per device family; the E9 Pro web driver format noted from its public page). Legal finding written and checked: docs/reference/findings/2026-12-13-device-settings-formats.md ("Probably yes": formats not code, prefer the public page and open projects' facts, read the licence before recording a vendor app, stop at encryption). Tool comparison: docs/reference/research/2026-12-13-hardware-customization/. ROADMAP (Infrastructure and sovereignty, two [planned]), PRIORITIES arc K, design index, data/roadmap.json and the Library copy updated. An interim background-mode design written earlier the same day was folded into it and removed.

**Why:** Same session diagnosed the operator's new SOLAKAKA E9 Pro freezes as a fault inside the mouse with a raw input logger (wheel reports arrived during freezes; cable; Intel and ASMedia controllers; vendor app closed), and found the vendor tools unsafe or wasteful (the desktop app polls ~128/s at ~14% of a core; the web page writes its defaults before reading). He changes hardware every other year and wants one safe app instead of each vendor's. One process was chosen over a separate full-app process for one owner of the identity and connections and no second copy of any state; the cost is that a world crash takes the base service down until it restarts (child-process world is rung 8, only if needed). Open for him: the person-facing name, one process vs two, retiring close-to-tray in rung 1, the lock-after default, the section name Hardware, checks also on the Testing page, layouts synced across his computers.

