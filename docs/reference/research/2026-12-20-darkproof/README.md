# DarkProof, checked against its own sources and compared with HumanityOS (2026-12-20)

**Summary (research date 2026-12-20, every page below read that day).** DarkProof
(darkproof.app, coin $DPRF) is an early-access, test-build messenger for blackouts: phones pass
end-to-end encrypted group messages to each other over Bluetooth LE, Wi-Fi and optional LoRa radios
(through Meshtastic or MeshCore boards), and over public Nostr relays through Tor when there is
internet. Its source code is public on GitLab, but it is **not open source**: the project states it
has no licence of its own, and its terms grant only personal use. Most of Grok's feature list is
real in some form, often only in the iPhone source or behind build switches that the published
project leaves off, and the payment, card and swap parts are newer, partly unshipped and less
private than the summary suggests. The "security review with no critical or high findings" is real
(zauth, dated 2026-11-23), but it was an automated, AI-assisted code scan that excluded the
cryptography and the message format. The token side is a Solana coin whose vault (time locks held
by Streamflow) was open with no payouts yet, and a coin launchpad. Grok's HumanityOS column is out
of date on the licence (AGPL-3.0-or-later since 2026-11-14) and wrong on the "single crate". The
DarkProof ideas that best fit HumanityOS are safety check-ins, off-grid delivery through companion
radios, and a duress PIN with a high-risk mode.

## How this was read

- **robots.txt first, each in a fetch of its own.** darkproof.app allows everything. gitlab.com
  allows project, tree and blob pages and disallows `/raw` and the API, so neither was used.
  github.com allows repository pages. **x.com disallows every path for all agents, so the
  @DarkproofApp thread of 2026-12-12 that Grok summarised was not read**; everything below rests on
  the website, the repositories and the projects they name.
- GitLab renders its file views with JavaScript, so those pages were read in a browser pane. The
  darkproof.app vault, launch and coin pages were also read rendered, because their live figures
  load after the page.
- **Nothing was downloaded**: no APK, installer, repository clone or the zauth PDF. What the review
  covered comes from DarkProof's own review page.
- No individual was looked up. "Who makes it" reports only what the project publishes.
- Quotations are kept to a minimum; the rest is paraphrase, each fact with its source.

## 1. What DarkProof is

### The product

A free messaging app meant for times with no internet and no mobile network, by its README's own
description. It was called **Blackout** before; protocol names still carry that name. Messages are sealed and signed on the phone, carried by any phone in range (up to 16
hops, kept for 7 days), and also posted to six free public Nostr relays when online, through Tor by
default. There are groups (joined by a code or a QR invite, admitted by an admin), a public
"Everyone" channel every phone relays, check-in buttons, shared places, small photos, voice notes,
offline street maps, and an on-device AI. DarkProof runs no messaging servers of its own.

Sources: [darkproof.app](https://darkproof.app/),
[How it travels](https://darkproof.app/travels.html),
[Questions](https://darkproof.app/questions.html), the
[GitLab README](https://gitlab.com/darkproof-group/darkproof),
[spec/FORMAT.md](https://gitlab.com/darkproof-group/darkproof/-/blob/main/spec/FORMAT.md).

### Platforms and distribution (download page, 2026-12-20)

| Platform | What is offered | Notes |
|---|---|---|
| Android | Test build 0.4.8, an APK from darkproof.app (715 MB) | Not on Google Play; a closed Play test is mentioned. Needs Google Play Services. Does not update itself. |
| Windows | Test build 0.4.16, an MSI (157 MB) | Windows' unknown-publisher warning appears; the page says no AI model has run on Windows yet. |
| Mac | "Build 16" (shows as 1.4.16), Apple Silicon only (153 MB) | macOS refuses the first launch until allowed in Privacy & Security. |
| iPhone | TestFlight, **for wallets holding the DarkProof coin** | App Store version "on its way"; the iPhone test build is older than the review fixes. |

There are **no app store listings yet, so no download counts or ratings exist.** The GitLab project
was created on 2026-11-21; its first commit is titled as the "Blackout" offline mesh messenger for
Android and iPhone. A GitHub copy that search engines still index (`DEV-ENT/DarkProof`, titled
"Blackout.app") and the `DEV-ENT` account itself returned 404 on 2026-12-20.

Sources: [download page](https://darkproof.app/download.html),
[GitLab project](https://gitlab.com/darkproof-group/darkproof),
[GitHub DEV-ENT/DarkProof](https://github.com/DEV-ENT/DarkProof) (404).

### Source code and licence

- **Repositories:** [darkproof-group/darkproof](https://gitlab.com/darkproof-group/darkproof)
  (Android in Kotlin, iPhone in SwiftUI, a Windows and Mac desktop app, the website, the wire format
  with test vectors; 120 commits, 5 branches, 0 tags on 2026-12-20) and
  [darkproof-group/darkproof-wallet-core](https://gitlab.com/darkproof-group/darkproof-wallet-core)
  (a Rust wallet library, created 2026-12-07, 4 commits).
- **Licence: none.** The README ends: "This project doesn't have a license of its own yet." The
  [terms](https://darkproof.app/terms.html) say the same and grant a personal, non-exclusive
  permission to use the app, build it from source for your own use and pass on unchanged copies free
  of charge, and no other rights in the code, name or logo. Publishing code without a licence makes it
  inspectable ("source-available"), not open source: nobody may lawfully publish a changed version.
  The wallet core shows no licence file and its `Cargo.toml` has no `license` field
  ([Cargo.toml](https://gitlab.com/darkproof-group/darkproof-wallet-core/-/blob/main/Cargo.toml)).
- **Not everything is public.** The wallet core builds against Helius's phone kit from a local
  folder (`DarkProof-audit/payments-trial/...`) and its notes cite plans and reviews in a
  `DarkProof-audit` folder that is not published; the iPhone app links the core only if a builder
  produces it with
  [ios/Vendor/build-wallet.sh](https://gitlab.com/darkproof-group/darkproof/-/blob/main/ios/Vendor/build-wallet.sh),
  and the Helius key is never committed. So the payment parts cannot be rebuilt from the public
  repositories alone.
- **Third-party parts** the README names: llama.cpp (MIT), tor-android (Guardian Project, BSD),
  Tor.framework (iCepa, MIT), AI models under their own licences (Gemma and Qwen, Apache 2.0).

### The security review

- **Who and when:** zauth, report dated **2026-11-23**, a 19-page "Vulnerability Assessment Report"
  (0.6 MB PDF, SHA-256 `f7a3d2f149821cdb72dc86142aceb242c06a0a630e1147966b79849f41753ff7`), linked
  from [review.html](https://darkproof.app/review.html) as
  `https://darkproof.app/zauth-report-2026-11-23.pdf` (not opened for this note). zauth's product,
  "Vector by zauth", is listed by directories as an AI-driven penetration-testing and vulnerability
  scanner ([Product Hunt listing](https://www.producthunt.com/products/vector-by-zauth), search
  result only; zauth's own site was not found or read).
- **Method, per DarkProof's page:** a whitebox scan in which a scanner traces untrusted input through
  the code, an AI model sorts real weaknesses from noise, and requests to the website confirm what
  they can.
- **Findings:** 13 in all: 0 critical, 0 high, 1 medium, 8 low, 4 informational. 8 fixed, 3 fixed in
  part (including the medium one, about lookalike display names that could lure someone into the
  wrong group), 1 fixed in code but in no build yet (an iPhone invitation fix), 1 answered with
  documentation. Fixes are in Android 0.4.8, Windows 0.4.16 and Mac build 16; the iPhone test build
  has none of them.
- **What it did not cover, by DarkProof's own account:** the cryptography and the message format,
  and any test on real phones. The page says the review is not a statement that DarkProof is safe.
  The wallet core was published two weeks after the review, in a separate repository, and the review
  page names only the main one, so the payment code does not appear to be covered. The roadmap lists
  an audit of the cryptography as planned, not built.

### Who makes it

The project publishes no names, company, country or governing-law clause. The terms call the
operator "the developer of DarkProof"; contact is `support@darkproof.app`; commits on GitLab are
authored under the handle `DEV-ENT`; code comments refer decisions to a single "owner". The site
links no X account, so that @DarkproofApp is run by the same people is likely but not confirmed by
the site itself.

### Servers it does run

The messaging needs no DarkProof server, as claimed. The money side does use darkproof.app: the
[privacy policy](https://darkproof.app/privacy.html) says the website relays Solana requests to
Helius and a public node, sends website AI requests to Hugging Face, OpenRouter and Together AI, and
stores launched coins on Arweave; the iPhone card code talks to a card server at
`darkproof.app/card.php`
([CardDesk.swift](https://gitlab.com/darkproof-group/darkproof/-/blob/main/ios/Blackout/CardDesk.swift)).

## 2. Grok's claims, checked (2026-12-20)

| Grok's claim | Verdict | What the primary sources show |
|---|---|---|
| Offline mesh over Bluetooth, Wi-Fi and optional LoRa | **Holds, with caveats** | Google Nearby (Android), Bluetooth LE (both), Apple Multipeer (iPhone), Wi-Fi networks without internet, and LoRa through a paired Meshtastic (EU 868 MHz) or MeshCore radio. LoRa carries about 160 characters, one message every 20 s. The README's own status list says Android on real phones, iPhone-to-Android over real Bluetooth, real Meshtastic radios and battery and range are **not verified yet**. ([README](https://gitlab.com/darkproof-group/darkproof)) |
| E2EE, rotating keys, hybrid P-256 + ML-KEM-768 | **Holds for sealing; signatures are classical** | Messages are AES-256-GCM under a random epoch secret that changes weekly and on every join or removal; it is sealed to each member with HPKE (RFC 9180) DHKEM(P-256), run in PSK mode with an ML-KEM-768 shared secret, so opening needs both keys. Member encryption keys renew every 7 days. But every message is signed with **ECDSA P-256** (64 bytes, sized for LoRa), and the "knock" that lets a stranger reach you is P-256 only. Post-quantum protection covers confidentiality, not authenticity. ([FORMAT.md](https://gitlab.com/darkproof-group/darkproof/-/blob/main/spec/FORMAT.md)) |
| Online traffic over Tor by default | **Holds** | "Connect through Tor" is on by default; nothing goes to the relays until a check through Tor passes; tested live on an emulator and a simulator, not yet on real phones over mobile data. The wallet always uses Tor. ([README](https://gitlab.com/darkproof-group/darkproof), [Payments.swift](https://gitlab.com/darkproof-group/darkproof/-/blob/main/ios/Blackout/Payments.swift)) |
| Security review on GitLab, no critical or high findings | **Holds, but weaker than it sounds** | See section 1: an automated, AI-assisted scan; the report sits on darkproof.app, the code on GitLab. |
| On-device AI, including uncensored Qwen variants | **Partly** | The app runs Gemma 4 or Qwen 3.5 on the phone (llama.cpp on iPhone, LiteRT-LM on Android), and the README says only the official instruct versions are offered. The unfiltered assistant is the **holders-only dark room on the website**, running in the browser, model not named ([coin page](https://darkproof.app/coin.html)). Translation and photo-question views exist in the iPhone source. |
| Offline maps, shelters and bunkers, check-ins, SOS | **Holds; "large list" overstated** | Offline street maps for about 10 km around you (OpenFreeMap, up to 50 MB). The iPhone source carries `Bunkers.tsv`, made 2026-11-29: **4,097 entries**, 555 Norwegian public shelters (DSB via Geonorge, NLOD) and 3,542 from OpenStreetMap (ODbL) ([Bunkers.tsv](https://gitlab.com/darkproof-group/darkproof/-/blob/main/ios/Blackout/Bunkers.tsv)). Check-ins: "I'm safe", "I need help" with needs and head count, "Are you safe?", checking in for someone else, and an "If I go quiet" clock. |
| Tor browsing and bitchat public rooms | **In the iPhone source; bitchat not shipped** | `TorBrowser.swift` and `BitchatRoom.swift` exist ([source folder](https://gitlab.com/darkproof-group/darkproof/-/tree/main/ios/Blackout)); the roadmap lists a public chat shared with bitchat as being built and in no build yet ([roadmap](https://darkproof.app/roadmap.html)). |
| Private Solana transfers via Helius Privacy Rings | **Partly shipped** | The wallet core wraps Helius's Privacy Rings kit; the roadmap lists a wallet in the iPhone test build as live, yet private payments through Privacy Rings as still being built, noting nothing is agreed with Helius. Helius describes the default Ring as hiding assets and amounts while wallets stay visible, which matches Grok ([Helius blog](https://www.helius.dev/blog/solana-privacy-rings)). |
| Zcash support and SOL to ZEC swaps | **In code, off by default, not private** | The swap goes through THORChain, is compiled only with a `SWAP_ZCASH` switch, and is off in App Store builds pending the owner's decision. It pays only **transparent** (t1, t3) Zcash addresses, and the wallet core's README says the swap hides nothing: anyone can tie the Solana address to the Zcash one. The Zcash wallet part needs a `ZCASH_WALLET` switch. ([wallet core README](https://gitlab.com/darkproof-group/darkproof-wallet-core), [Payments.swift](https://gitlab.com/darkproof-group/darkproof/-/blob/main/ios/Blackout/Payments.swift)) |
| Virtual "DarkProof Card" | **In code** | A virtual card for Apple Pay, topped up from the wallet's SOL to a pinned card-company address, run through DarkProof's card server; the card company is not named. ([CardDesk.swift](https://gitlab.com/darkproof-group/darkproof/-/blob/main/ios/Blackout/CardDesk.swift)) |
| Dark Vault, app PIN, duress PIN that wipes data | **In the iPhone source; Dark Vault behind a switch** | `DuressPinLock.swift`: with the duress PIN on, one PIN opens the app and the other erases everything quietly and shows the welcome screen; wrong tries cost a wait from the fifth on ([source](https://gitlab.com/darkproof-group/darkproof/-/blob/main/ios/Blackout/DuressPinLock.swift)). Dark Vault (sealed files, key in the Keychain behind Face ID or the passcode, locks after 2 minutes) compiles only with `DARK_VAULT` ([source](https://gitlab.com/darkproof-group/darkproof/-/blob/main/ios/Blackout/DarkVault/DarkVaultStore.swift)). The committed Xcode project sets only `DEBUG` ([project.pbxproj](https://gitlab.com/darkproof-group/darkproof/-/blob/main/ios/Blackout.xcodeproj/project.pbxproj)), so which switches the TestFlight build has is unknown. The privacy policy mentions the phone's own lock, "Erase everything" and high-risk mode, not the duress PIN. |
| $DPRF vault (lock to earn SOL from fees), 25M+ locked | **Vault live, no payouts yet** | See section 4. On 2026-12-20 the live counter read 68,164,912 $DPRF locked and 0 paid out. The figure at the time of the X post could not be checked. |
| Token launchpad | **Holds** | Open on 2026-12-20; see section 4. |
| Roadmap: Monero, AI agents, SDK, marketplace | **Mostly not on the published roadmap** | The roadmap has no Monero, marketplace or AI agents; a kit for other developers sits in a later era. The wallet core adds a base step toward paying Bitcoin invoices and an eSIM interface, neither on the roadmap. Grok's items may come from the unread X thread. |
| "Not fully open source" | **Understated** | Not open source at all: the code is public but unlicensed. |

## 3. bitchat

- **What and who:** a peer-to-peer messenger over a Bluetooth LE mesh, with Nostr for internet
  delivery and geohash location channels (public rooms tied to an area). Jack Dorsey announced it
  as a weekend project of his on 2025-07-06, with code and a whitepaper on GitHub
  ([9to5Mac, 2025-07-07](https://9to5mac.com/2025/07/07/bitchat-bluetooth-based-app-jack-dorsey/)).
  The repository now lives under the `permissionlesstech` organisation (the old
  [jackjackbits/bitchat](https://github.com/jackjackbits/bitchat) address leads there), which names
  no individual.
- **Licence:** the iOS and macOS repository shows the **Unlicense** (public domain)
  ([permissionlesstech/bitchat](https://github.com/permissionlesstech/bitchat)). The Android port
  shows "MIT license" in its sidebar while its README says public domain: the two conflict, so read
  its LICENSE file before relying on either
  ([permissionlesstech/bitchat-android](https://github.com/permissionlesstech/bitchat-android)).
- **Does DarkProof build on it?** No. DarkProof's mesh, packet format and cryptography are its own
  (marker byte `0xB3`, AES-256-GCM, P-256 and ML-KEM-768, specified in FORMAT.md), and its apps do not
  speak bitchat's Bluetooth protocol. Its iPhone source has a separate client that joins **bitchat's
  public geohash rooms over Nostr relays** with a throwaway key per visit, keeping nothing
  ([BitchatRoom.swift](https://gitlab.com/darkproof-group/darkproof/-/blob/main/ios/Blackout/BitchatRoom.swift));
  the roadmap calls this unshipped. The open projects DarkProof does build on or talk to are Nostr,
  Tor (tor-android, Tor.framework), llama.cpp, Google's LiteRT-LM, Meshtastic and MeshCore radios,
  OpenFreeMap, and Matrix's list of verification emoji (Apache 2.0, credited in FORMAT.md).

## 4. The token side (a plain description; no opinion and no prices)

- **The coin:** $DPRF on Solana, mint `7pZ5HMPTFQsLP6D8Zg6VfgjbKRycitG3H4Dq7cmBpump` (the
  [coin page](https://darkproof.app/coin.html) says only this address is the coin; the "pump" suffix is
  the pattern Pump.fun gives its coins, which the page does not state). Holding any amount opens a
  holders' area on the website (the "dark room" assistant, the vault, the iPhone TestFlight link),
  checked by a free wallet signature. The page says the coin is not a share in DarkProof and that the
  app itself needs no coin.
- **The vault** ([vault page](https://darkproof.app/vault.html), live figures 2026-12-20): lock $DPRF
  for 1 day to 12 months, with weights from 1x (1 day) to 3x (12 months); locks cannot be sold or
  withdrawn early. The coins are held by **Streamflow's** Solana program, vault address
  `9iaX9ihnbZSdCLCBAhd2tj8USZa4JvZTDtWB1neovffU`, not by the website. Counters read: locked
  68,164,912; to lockers 0; paid out 0; burned 775.
- **Where the payouts would come from:** the coin's own trading fees, and later fees from coins
  launched on DarkProof. DarkProof **plans** to send half of its fees to the vault and to buy and
  burn $DPRF with the other half, both **by hand, and not built yet**; there is no fixed rate. The
  page does not name the asset paid out.
- **The launchpad** ([launch page](https://darkproof.app/launch.html), open 2026-12-20): anyone can
  create a Solana coin of 1,000,000,000 units with a vanity address ending in DPRF, optional
  AI-written texts and an AI logo (sent to outside AI services), and a one-page coin site. Coins start
  on a Meteora price curve: 1.5% per trade, of which 0.3% to Meteora, 0.3% to the creator and 0.9% to
  DarkProof's fee wallet `3BiLYVYg7Lx8xKrLEqZQDCCaWZebfQsySYzrJ8bqFees`. After graduation the pool
  fee is 1%, split 60% to that fee wallet, 20% to the creator, 20% to Meteora. Three coins were
  listed on the [coins board](https://darkproof.app/coins.html).
- **Risk disclosures published:** most new coins lose most of their value; DarkProof does not check
  who launched a coin or stand behind it; chain transactions cannot be undone or refunded; the
  buy-and-burn is a plan, not a promise; a lock gives no right to any payment; nothing on the site is
  financial advice ([launch page](https://darkproof.app/launch.html),
  [terms](https://darkproof.app/terms.html)).

## 5. The HumanityOS side, from this repository (2026-12-20)

### Grok's HumanityOS column, corrected

| Grok said | The repository says | Source |
|---|---|---|
| "public domain / CC0" | **Out of date.** Since 2026-11-14 the code is **AGPL-3.0-or-later**, the docs and the Library **CC BY-SA 4.0**, the data and the Accord **CC0**. Releases before 2026-11-14 were CC0 and stay so. | [`LICENSING.md`](../../../../LICENSING.md), [`LICENSE`](../../../../LICENSE), [licence change finding](../../findings/2026-11-14-licence-change.md) |
| "single Rust crate" | **Wrong.** One Cargo workspace of ten packages (the root package and nine crates: humanity-core, -protocol, -ship, -terrain, -systems, -music, -animation, -ai-protocol, -dm) compiled into one program, plus the AI engine as a separate program outside the workspace. | root `Cargo.toml`, `[workspace] members` |
| "post-quantum device keys (ML-DSA-65 / ML-KEM style)" | **Algorithms right, "device keys" wrong.** The identity is **ML-DSA-65** (Dilithium3), derived from the 24-word recovery phrase, not made per device; it signs chat, requests, sign-ins and federated objects. Direct messages are sealed-sender v2: **ML-KEM-768**, BLAKE3 key derivation, AES-256-GCM, with an ML-DSA-65 signature sealed inside. Group messages use AES-256-GCM epoch keys sealed with ML-KEM-768. TLS offers hybrid X25519MLKEM768. The Solana wallet key is Ed25519 (classical). DM forward secrecy is built but not wired. | [cryptography.md](../../cryptography.md), rows "Chat identity", "DM E2EE", "DM sessions v3", "P2P group messages", "Transport", "Solana wallet" |
| "no accounts" | **Wrong word.** People have an account: a key on their own device. The project's wording is "No sign-up", with no passwords stored on any server. | `CLAUDE.md`, "Account words" |
| "planned mesh radio; currently federated + self-hostable" | **Right, but long horizon.** Federation and self-hosting exist. A LoRa transport stub exists behind the `mesh` feature (`src/relay/transport/lora.rs`) and nothing constructs it; LoRa integration is `[future]` on the roadmap and TIER 4 in priorities ("needs actual radio hardware on hand"). | [ROADMAP.md](../../../ROADMAP.md), [PRIORITIES.md](../../../PRIORITIES.md), [02-ARCHITECTURE.md](../../../contributor/02-ARCHITECTURE.md), [kiss-pass.md](../../../design/kiss-pass.md) |
| "Community $HOS coin exists; software stays free" | **Right.** HOS is a Pump.fun meme coin someone else created; the maintainer receives its creator fees and the notice says so; nothing in the software is gated by it. | [HOS coin finding](../../findings/2026-12-17-hos-coin-notice.md) |

### What HumanityOS has built, planned or lacks (grep of FEATURES.md and STATUS.md, 2026-12-20)

| Keyword | Built | Planned | Lacks |
|---|---|---|---|
| mesh, LoRa | A serial-port LoRa transport stub, never constructed | LoRa integration (TIER 4); FederationBundle over USB, QR, LoRa or by hand ([eight-billion.md](../../../design/eight-billion.md): "Planned") | Any working off-grid delivery |
| Bluetooth | Nothing | A later route for direct messages, after Tor and plain direct links ([Tor direct DMs research](../2026-11-29-tor-direct-dms/README.md)) | Bluetooth or Wi-Fi Direct transport |
| offline | Offline single-player worlds and progress; map packs around home ship with the app; messages typed offline wait and send when the connection returns; notes, tasks and calendar kept on the device | | Delivery without a relay |
| Tor | An optional operator-run onion service for the relay, partly working (no website over the onion; Tor not installed on the server, checked 2026-10-03) | Direct messages over Tor onion services on Arti, recommended 2026-11-29 | Tor inside the clients |
| duress | Nothing; the vault is AES-256-GCM with PBKDF2-SHA-256 (600,000 rounds) and three unlock modes; recovery through trusted people (Shamir) | | Duress PIN, panic erase, high-risk mode |
| on-device AI | An optional AI engine, a separate program (llama.cpp; Granite 4.0 1B and Ministral 3 3B as chosen downloads), desktop only; everything works without it | More rungs in [embeddable-ai.md](../../../design/embeddable-ai.md) | AI on phones |

STATUS.md mentions none of the radio, Bluetooth, Tor or duress terms; its "offline" lines are about
the game. Neither file lists safety check-ins, an "I need help" flow or a shelter map.

## 6. Ideas worth taking

Measured against the mission (ending poverty, resilience, privacy, open source only, AI optional and
never required, no model shipped in the app). **DarkProof's own code has no licence, so it can be
read for ideas but never copied**; each idea below names an open implementation instead.

1. **Safety check-ins** ("I'm safe", "I need help" with needs and head count, "Are you safe?",
   checking in for someone without a phone, an "If I go quiet" clock, shared places for water,
   shelter, charging and medical help, positions given as Plus Codes for reading over a radio).
   HumanityOS has none of this, it fits the survival-tools priority and a phone-first village pilot,
   needs no AI, and could ride the existing sealed DMs and groups today and any off-grid link later.
   Open pieces: Plus Codes, [google/open-location-code](https://github.com/google/open-location-code),
   Apache-2.0; shelters from OpenStreetMap under ODbL, whose obligations
   [`LICENSES.md`](../../../../LICENSES.md) already explains (Norway's DSB shelter data is NLOD per
   DarkProof's file header; that licence text was not read).
2. **Off-grid delivery through companion radios and nearby phones.** DarkProof pairs the phone with
   an off-the-shelf Meshtastic or MeshCore board over Bluetooth instead of wiring a radio to a server
   by serial port, the shape of HumanityOS's stub. Its lesson for HumanityOS is size: it signs with
   64-byte ECDSA so a message fits a 163 or 233-byte radio packet, while a HumanityOS ML-DSA-65
   signature is 3,309 bytes (`crates/humanity-protocol/src/pq_crypto.rs`), about 15 Meshtastic
   packets before any content, at DarkProof's rate of one message per 20 seconds. Off-grid
   HumanityOS objects would need fragmentation, summaries signed once per bundle, or a radio-only
   signing scheme, decided before any rung is built. Open references:
   [Meshtastic firmware](https://github.com/meshtastic/firmware) (GPL-3.0),
   [MeshCore](https://github.com/meshcore-dev/MeshCore) (MIT),
   [bitchat](https://github.com/permissionlesstech/bitchat) (Unlicense; the Android port's licence
   conflicts, above), Briar (GPL, version not stated, in maintenance mode since July 2026 over Android
   battery and background limits, per the [2026-11-29 research](../2026-11-29-tor-direct-dms/README.md)),
   and [Reticulum](https://github.com/markqvist/Reticulum) (its own "Reticulum License", text not read:
   check before relying on it).
3. **Duress PIN, panic erase and a high-risk mode.** One PIN opens, another erases quietly; a mode
   that asks to unlock every time, hides names in notifications and keeps messages only a day. It
   fits "protect the users" and people under coercion, and the 24-word recovery phrase already
   restores identity after an erase (local-only data would be lost, which the screen must say). Open
   references: [Wasted](https://github.com/x13a/Wasted) (GPL-3.0, Android: locks and wipes on a
   panic trigger or duress password) and Guardian Project's
   [PanicKit](https://github.com/guardianproject/PanicKit) (LGPL-2.1, connects panic-trigger apps to
   apps that respond).
4. **Tor inside the clients, on by default, checked before use.** DarkProof refuses to contact a
   relay until a check through its own Tor passes, and gives the wallet and each public room separate
   circuits. HumanityOS already chose Arti for direct messages over Tor
   ([2026-11-29 research](../2026-11-29-tor-direct-dms/README.md); Arti is "MIT OR Apache-2.0" per that
   page); these two habits are worth carrying into that design.
5. **Smaller ones.** A "send via another app" plain-text fallback for satellite messengers and SMS;
   the Android "Wi-Fi board", where a phone serves a local web page so people without the app can
   read and post, a fit for a village pilot where web mirrors native; and, for whoever owns the
   cryptography, the observation that DarkProof seals with a hybrid (classical plus ML-KEM) while
   HumanityOS's DM seal is ML-KEM-768 alone and only its TLS is hybrid. That is a design question for
   [cryptography.md](../../cryptography.md), not a recommendation from this note.

**Not worth taking:** gating test builds or features behind holding a coin; a coin launchpad; a card
run through an unnamed card company and a server of the project's own; website AI that sends prompts
to outside AI services (HumanityOS runs AI only locally, and only when chosen).

## 6.1 The operator on the three ideas (2026-12-20)

His replies, quoted exactly, to the three ideas as they were put to him:

- **Safety check-ins with shared places for water, shelter and charging:** "I figure that's something we could also build to show on the in-game Earth as well since we're using open street maps and other business data." So the real tool (Life, Maps) and the game's Earth both show them, from the same data.
- **Off-grid messaging through companion radios:** "Definitely worth considering. IIRC we presently support LAN networks but, I'm not sure about the full mesh. Though for the safety sake it seems worth it to implement." What exists, checked the same day: a person can run their own server on a local network and point the apps at it, but devices do not relay for each other, and the LoRa code is a stub nothing calls (section 5). The signature size (section 6, idea 2) is the first design question.
- **A duress PIN:** "Definitely something worth considering too."

None of the three is scheduled yet; each needs a design of its own before it is built.

## 6.2 The developer's reply (2026-12-20)

The developer wrote to the operator on 2026-12-20, after he sent them this review's summary. What
they said, summarised from a private message:

- The review is mostly right. There is no licence yet and choosing one is planned; the builds are
  test builds, and an App Store submission is waiting on review; their security review did not
  cover the cryptography, which they say themselves.
- The apps are written in Kotlin (Android and desktop) and Swift (iPhone), with no Rust.
- Their wire format is written up in their spec: check-ins, places, the duress PIN, and a sealed
  message that fits 163 bytes for LoRa. They offered it for us to use, and offered to compare notes
  on the size problem in section 6 item 2 (a 3,309-byte signature over LoRa).

Their spec carries no licence either, like the rest of their repository. Whether a wire format can
be implemented from reading an unlicensed spec is a legal question for a dated finding
([../../findings/README.md](../../findings/README.md)) before anything is built from it; the
simpler path is asking them to put a licence on the spec itself. Being able to reach DarkProof
users over the same Meshtastic or MeshCore radios would be worth more than borrowing ideas.

## 6.3 The developer's second reply (2026-12-21)

The developer wrote again on 2026-12-21. What they said, summarised from a private message the
operator relayed:

- **The spec is now licensed.** They put the `spec/` folder (the wire format, the test vectors and
  the two small programs that make them) under CC BY 4.0, separately from the apps, and invited us
  to build from it freely, asking only that we "just credit DarkProof". That settles the question
  6.2 left open: the dated finding is
  [`2026-12-21-darkproof-spec-cc-by.md`](../../findings/2026-12-21-darkproof-spec-cc-by.md)
  (commit `74fd1ff7`, the credit to use, and what the licence does not cover).
- **What they want is interop:** phones of both projects talking over the same radios.
- **Signatures over the radio stay classical.** Every radio message carries a 64-byte ECDSA P-256
  signature, placed inside the encryption. ML-KEM-768 is used only when keys are handed out, and that
  happens over Bluetooth, Wi-Fi or the internet, never over LoRa. That is how a check-in still fits
  MeshCore's 163-byte packet.
- **Why a signature and not a shared-key tag.** Between two people, a tag made with a key only they
  share proves the other one wrote the message. In a group everyone holds the key, so a tag shows
  only that some member wrote it, not which one. So they kept a signature on every message.
- **Broadcasts are signed packet by packet,** because LoRa loses packets often: a signature over a
  whole bundle could not be checked once any piece went missing (an answer to the "summaries signed
  once per bundle" option in section 6, idea 2).
- **Their two questions:** which radio to try first, and what the first test message should be.

**Checked against `spec/FORMAT.md` the same day:** the claims match the spec. Its "Signatures"
section signs every packet a phone writes with that member's P-256 key, as the first 64 bytes of
the plaintext, inside AES-256-GCM. ML-KEM-768 appears only in introductions (a 1,184-byte key inside
a 1,283-byte key field) and in new keys (HPKE in PSK mode with the ML-KEM shared secret, always padded
to 16,018 bytes), both far above the radios' 163 and 233-byte limits; the spec gives those limits per
transport rather than saying "never LoRa" in words. The group-tag point is the spec's own reasoning
in "Message keys": every member can derive every member's message keys, so the encryption proves
only membership, and the signature over the sender's position and message number is what pins the
writer. Receipts, reactions, photos and voice notes are kept off LoRa by rule.

### A check-in message, field by field (FORMAT.md v0.6, marker byte `0xB3`)

A check-in is an ordinary group message whose text follows a fixed pattern, so an app that knows
nothing of check-ins still shows it as text. Sealed with a message key (the normal case in a group),
the packet is, in order:

| Bytes | Field | Who can read it |
|---|---|---|
| 1 | marker `0xB3` | anyone |
| 8 | packet id, random | anyone |
| 8 | `ts`, the sender's clock in milliseconds since 1970 (signed 64-bit, big-endian); in the header it is blurred to up to 35 minutes earlier, so only a window of about 17 minutes shows | anyone (the window) |
| 1 | `ttl`, hops left, 0 to 64 | anyone |
| 12 | AES-256-GCM IV, random | anyone |
| 3 | message-key header: the sender's position in the epoch's member list (1) and the message number (2), XORed with a mask from an HMAC of the IV | group members |
| 64 | ECDSA P-256 signature, r then s | group members (encrypted from here on) |
| 2 + 16 | `sender`: the member id, the first 8 bytes of SHA-256 of the member's public key, as 16 lowercase hex characters | group members |
| 2 + n | `name`: the display name, UTF-8 | group members |
| 2 + m | `text`: the check-in itself (below) | group members |
| 11, optional | only in a "needs help" check-in, for Finder: the empty 4th field's length (2), the 5th field's length (2), then `06` and the phone's 6-byte link id; left out when it would push the packet past 163 bytes | group members |
| the rest | zero padding up to the next of 163, 233, 512, 1024, 2048, 4096, 8192 or 16,018 bytes | group members |
| 16 | GCM tag | |

- **Fixed cost 135 bytes**, so on MeshCore (163) the name and text together have 28 bytes and on
  Meshtastic (233) 98. A sender whose 65,536 message numbers for the epoch have run out seals with the
  epoch's outer key instead: no 3-byte header, 132 bytes.
- **Associated data:** the ASCII `<id hex>|<ts decimal>` followed by the unmasked header. **Signed
  message:** the ASCII bytes `darkproof-sig-mk-v1`, a 32-byte context (an HMAC of the epoch's outer
  key), the packet id (8), the real `ts` (8), the unmasked header (3) and the body (everything after
  the signature, padding included), so a signature cannot be moved to another group, packet, time or
  message number.
- **The text,** in this order, each part after the first optional:
  1. the status: `✅ I'm safe` (12 bytes) or `🆘 I need help` (16 bytes); any text starting with ✅
     counts as safe and with 🆘 as needs help;
  2. needs, in a "needs help" only: `: ` then words from the list injured, trapped, water, food,
     medicine, shelter, in that order, separated by `, ` (readers skip words they do not know);
  3. head count: ` · 👥 N`, N from 1 to 99;
  4. battery: ` · 🔋 NN%`, 0 to 100;
  5. position: ` · 📍 LAT,LON`, decimal degrees (WGS 84, 5 decimals), optionally ` ±Nm`, added only
     when the person turned on location sharing.
- **What fits:** a bare "needs help" with a short name fits both radios; with a battery level it fits
  Meshtastic only; the spec's full example (needs, head count, battery, position: 85 bytes of text)
  fits Meshtastic with a name of up to 13 bytes; the longest possible check-in (128 bytes of text)
  fits neither radio and travels on the other links. Test vectors: `kind: checkin`. Related patterns
  with their own vectors: reports about someone without a phone (`kind: vouch`), "Are you safe?"
  requests (`kind: ask`) and places for water, shelter, charging and medical help on the Public
  channel (`kind: place-freshness`).

### What this means for HumanityOS

- **Our identity cannot sign radio messages.** [cryptography.md](../../cryptography.md), row "Chat
  identity", gives the algorithm as "**Dilithium3 / ML-DSA-65** (FIPS 204)", status "**Shipped**".
  An ML-DSA-65 signature is 3,309 bytes (section 6, idea 2), about twenty whole MeshCore packets.
- **Interop would mean a separate radio key.** A classical P-256 key, as DarkProof uses, certified
  by the person's post-quantum identity, the certificate signed with their ML-DSA-65 key the way a
  key card is ([key-cards.md](../../../design/key-cards.md)); HumanityOS would then sign its radio
  messages with ECDSA P-256 in DarkProof's format, while every other link keeps ML-DSA-65.
- **What that would cost, to weigh later:**
  - Radio messages would be authenticated only classically: a large enough quantum computer could
    forge them. Keys handed out stay hybrid (P-256 with ML-KEM-768) in DarkProof's design.
  - DarkProof gives each phone a separate key in each group so that two groups cannot be matched to
    one person (FORMAT.md, "Member ids"). A radio key certified on the public key card would tie
    every radio message to the person's public identity; keeping DarkProof's property would mean the
    certificate travels only inside a group's sealed introduction, never on the public card.
  - Talking in DarkProof's groups means building its group model (a door code, epochs, admins who
    let phones in) beside HumanityOS's own groups, or limiting interop to its Public channel.
  - On their two questions, facts that bear on them: MeshCore has a full section of its own in the
    spec (companion firmware 1.15 or newer over Bluetooth, the `#darkproof` channel, a data type in
    MeshCore's development range "to be registered before release") and the tighter 163-byte limit;
    Meshtastic is one row (port 256, channel 0, hop limit 3, at most 233 bytes). A Public channel
    text needs no group to join, since that channel's code is public, so it would exercise sealing,
    signing and the radio path on its own; a check-in needs a group, and so the whole join over
    Bluetooth, Wi-Fi or the internet first.
- **This is a design question for later, not decided.** HumanityOS has no radio code beyond the
  stub nothing calls (section 5); the operator called off-grid messaging worth considering, not
  scheduled (6.1). Whether to interoperate, which radio, which first message and what to answer the
  developer are his calls.

## What we don't know

- What the @DarkproofApp thread of 2026-12-12 says (x.com disallows fetching), and whether that
  account belongs to darkproof.app (the site links no X account).
- What the zauth PDF says beyond DarkProof's summary of it, and how zauth's scanner works.
- Which build switches (Dark Vault, Zcash wallet, Zcash swap, eSIM) the iPhone TestFlight build
  has, and whether the Android app has the iPhone-only features (duress PIN, shelters, Tor browser,
  wallet).
- How DarkProof performs on real phones: its own status list leaves most real-device paths
  unverified.
- Who the card company is, and what licence Helius's Privacy Rings phone kit carries.
- Who runs DarkProof, and in which country.
- Why the GitHub copy and the `DEV-ENT` GitHub account now return 404.
- Whether "DarkProof Intelligence", an Apache-2.0 Android AI fork found on GitHub
  ([one descendant](https://github.com/11sm11/DarkProof-Intelligence-Voice)), has anything to do with
  darkproof.app; nothing on either side links them.
- The exact launch date of Helius's Privacy Rings on mainnet: the Helius post says "today" without a
  date, and a Solana Foundation post dated 2026-11-10 was seen only as a search result
  ([solana.com](https://solana.com/news/solana-privacy-rings-bring-programmable-privacy-onchain)).

## Sources (all read 2026-12-20 unless marked)

- DarkProof website: [home](https://darkproof.app/), [robots.txt](https://darkproof.app/robots.txt),
  [download](https://darkproof.app/download.html), [review](https://darkproof.app/review.html),
  [questions](https://darkproof.app/questions.html), [how it travels](https://darkproof.app/travels.html),
  [roadmap](https://darkproof.app/roadmap.html), [coin](https://darkproof.app/coin.html),
  [vault](https://darkproof.app/vault.html), [launch](https://darkproof.app/launch.html),
  [coins](https://darkproof.app/coins.html), [outages](https://darkproof.app/outages.html),
  [privacy](https://darkproof.app/privacy.html), [terms](https://darkproof.app/terms.html).
- DarkProof code: [GitLab group](https://gitlab.com/darkproof-group),
  [darkproof](https://gitlab.com/darkproof-group/darkproof) (README),
  [spec/FORMAT.md](https://gitlab.com/darkproof-group/darkproof/-/blob/main/spec/FORMAT.md),
  [ios/Blackout](https://gitlab.com/darkproof-group/darkproof/-/tree/main/ios/Blackout),
  [DuressPinLock.swift](https://gitlab.com/darkproof-group/darkproof/-/blob/main/ios/Blackout/DuressPinLock.swift),
  [Bunkers.tsv](https://gitlab.com/darkproof-group/darkproof/-/blob/main/ios/Blackout/Bunkers.tsv),
  [BitchatRoom.swift](https://gitlab.com/darkproof-group/darkproof/-/blob/main/ios/Blackout/BitchatRoom.swift),
  [Payments.swift](https://gitlab.com/darkproof-group/darkproof/-/blob/main/ios/Blackout/Payments.swift),
  [CardDesk.swift](https://gitlab.com/darkproof-group/darkproof/-/blob/main/ios/Blackout/CardDesk.swift),
  [WalletViews.swift](https://gitlab.com/darkproof-group/darkproof/-/blob/main/ios/Blackout/WalletViews.swift),
  [QuantumVault.swift](https://gitlab.com/darkproof-group/darkproof/-/blob/main/ios/Blackout/QuantumVault.swift),
  [DarkVaultStore.swift](https://gitlab.com/darkproof-group/darkproof/-/blob/main/ios/Blackout/DarkVault/DarkVaultStore.swift),
  [build-wallet.sh](https://gitlab.com/darkproof-group/darkproof/-/blob/main/ios/Vendor/build-wallet.sh),
  [project.pbxproj](https://gitlab.com/darkproof-group/darkproof/-/blob/main/ios/Blackout.xcodeproj/project.pbxproj),
  [darkproof-wallet-core](https://gitlab.com/darkproof-group/darkproof-wallet-core) and its
  [Cargo.toml](https://gitlab.com/darkproof-group/darkproof-wallet-core/-/blob/main/Cargo.toml),
  [GitHub DEV-ENT/DarkProof](https://github.com/DEV-ENT/DarkProof) (404).
- DarkProof spec, read 2026-12-21 for section 6.3:
  [spec folder](https://gitlab.com/darkproof-group/darkproof/-/tree/main/spec),
  [spec/README.md](https://gitlab.com/darkproof-group/darkproof/-/blob/main/spec/README.md),
  [spec/LICENSE](https://gitlab.com/darkproof-group/darkproof/-/blob/main/spec/LICENSE),
  [spec/FORMAT.md](https://gitlab.com/darkproof-group/darkproof/-/blob/main/spec/FORMAT.md)
  ("Packet", "Encryption", "Padding", "Times", "Member ids", "Signatures", "Introductions", "Sealing
  for one member", "Doors and epochs", "Message keys", "Check-ins", "The 5th field", "Finder",
  "Transports", "LoRa via MeshCore"),
  [spec/test-vectors.txt](https://gitlab.com/darkproof-group/darkproof/-/blob/main/spec/test-vectors.txt);
  the licence sources are in the [2026-12-21 finding](../../findings/2026-12-21-darkproof-spec-cc-by.md).
- robots.txt: [gitlab.com](https://gitlab.com/robots.txt), [github.com](https://github.com/robots.txt),
  [x.com](https://x.com/robots.txt), [helius.dev](https://www.helius.dev/robots.txt),
  [9to5mac.com](https://9to5mac.com/robots.txt).
- bitchat: [permissionlesstech/bitchat](https://github.com/permissionlesstech/bitchat),
  [jackjackbits/bitchat](https://github.com/jackjackbits/bitchat),
  [permissionlesstech/bitchat-android](https://github.com/permissionlesstech/bitchat-android),
  [9to5Mac, 2025-07-07](https://9to5mac.com/2025/07/07/bitchat-bluetooth-based-app-jack-dorsey/).
- Payments: [Helius, Solana Privacy Rings](https://www.helius.dev/blog/solana-privacy-rings);
  [Solana Foundation post](https://solana.com/news/solana-privacy-rings-bring-programmable-privacy-onchain)
  (search result only).
- Reviewer: [Vector by zauth on Product Hunt](https://www.producthunt.com/products/vector-by-zauth)
  (search result only).
- Open implementations: [Meshtastic firmware](https://github.com/meshtastic/firmware),
  [MeshCore](https://github.com/meshcore-dev/MeshCore),
  [Open Location Code](https://github.com/google/open-location-code),
  [Reticulum](https://github.com/markqvist/Reticulum), [PanicKit](https://github.com/guardianproject/PanicKit),
  [Wasted](https://github.com/x13a/Wasted).
- HumanityOS (this repository): [cryptography.md](../../cryptography.md),
  [`LICENSING.md`](../../../../LICENSING.md), [`LICENSES.md`](../../../../LICENSES.md), root `Cargo.toml`,
  [FEATURES.md](../../../FEATURES.md), [STATUS.md](../../../STATUS.md),
  [ROADMAP.md](../../../ROADMAP.md), [PRIORITIES.md](../../../PRIORITIES.md),
  [eight-billion.md](../../../design/eight-billion.md), [kiss-pass.md](../../../design/kiss-pass.md),
  [embeddable-ai.md](../../../design/embeddable-ai.md),
  [02-ARCHITECTURE.md](../../../contributor/02-ARCHITECTURE.md),
  [licence change finding](../../findings/2026-11-14-licence-change.md),
  [HOS coin finding](../../findings/2026-12-17-hos-coin-notice.md),
  [Tor direct DMs research](../2026-11-29-tor-direct-dms/README.md).
