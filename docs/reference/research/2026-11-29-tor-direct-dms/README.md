# Direct messages over Tor, peer to peer: research (2026-11-29)

**Research date: 2026-11-29** (every page below was read that day). This is the comparison CLAUDE.md
asks for before a new tool is adopted ("research better alternatives ... every time we learn of new
tools"), made for the queued item "Tor direct DMs". The operator, 2026-11-22, on direct messages that
do not need the server: "I like the idea of having multiple. The tor one is something we should
consider for next week's reset." The plan recorded beside his words in the journal
(`data/coordination/orchestrator_state.json`, 2026-11-22): the server route stays the default;
direct over Tor onion services comes first among the extra routes (no server, addresses hidden, both
people online, Arti); then plain direct connections with a warning; then local network or Bluetooth.
"Compare Briar, Cwtch, SimpleX and Session first."

What HumanityOS has today, for the comparison: direct messages are sealed-sender v2 (ML-KEM-768,
BLAKE3 key derivation, AES-256-GCM, the sender and an ML-DSA-65 signature sealed inside), deposited
into a relay mailbox with no sender column ([cryptography.md](../../cryptography.md), rows "DM E2EE"
and "DM metadata"); the key anything is sealed to comes only from the person's signed key card
([key-cards.md](../../../design/key-cards.md)); forward secrecy is designed and not built
([dm-forward-secrecy.md](../../../design/dm-forward-secrecy.md), research in
[2026-11-20-forward-secrecy](../2026-11-20-forward-secrecy/README.md)); a relay can already be
reached through an operator-run onion service, though Tor is not installed on the VPS
([tor-onion-service.md](../../../admin/tor-onion-service.md)). The code is AGPL-3.0-or-later
([2026-11-14-licence-change.md](../../findings/2026-11-14-licence-change.md)).

**How it was read.** Three research helpers and this scan's author (an AI working on the project)
read the sources. Each site's robots.txt was read first, in a fetch of its own; a host that barred
Claude, or refused the robots.txt request itself, was not read, nor any re-hosted copy of its pages
(GitHub mirrors of a refused host included). Each entry carries its link, the source's own date (or
"no date on page"), at most one exact quotation of under 15 words, and a paraphrase. "Search snippet
only" marks the few facts known only from a search result, never relied on alone. Nothing was
downloaded except the pages read. The load-bearing claims were read a second time by the author:
Briar's maintenance mode (BR1), Session's Protocol V2 update (SE15), Gosling's design and its Arti
status (GO2, GO9), and every Arti and Tor entry (AR). The licence lines are a reading of the projects'
own files by an AI, not legal advice.

## The short answer

**Follow Gosling's shape, on Arti, with our own cryptography inside, and keep the relay mailbox as
the default and the fallback.**

- **No candidate protocol should be adopted as it is.** Briar, Cwtch, Ricochet Refresh, Gosling,
  Quiet and Tox are classical throughout (Ed25519 and X25519 keys, no post-quantum work found);
  Session's live protocol is classical with no forward secrecy (SE8); SimpleX is post-quantum but
  with a second KEM family, sntrup761 (SX16). Running any of them as our message layer would replace
  an ML-DSA-65 identity and ML-KEM-768 seal with weaker parts, or add a KEM the forward-secrecy
  design rules out ("exactly one KEM at a time", its section 6.6).
- **Gosling** (Rust, BSD-3-Clause, audited twice, the protocol Ricochet Refresh 4.0 is moving to) has
  the right network shape: a long-term "identity" onion used only for introductions, which can be
  switched off, and a separate "endpoint" onion per contact whose address is secret to that pair and
  whose descriptor is encrypted to that contact's client-authorisation key (GO2). Only that contact
  can even see when you are online. HumanityOS can go one step further: it does not need the public
  identity onion at all, because two people who want a direct route can already exchange the endpoint
  address and its key inside a signed, sealed DM over the relay, checked against pinned key cards.
  The relay becomes the introducer and learns nothing it does not already learn from a DM.
- **Arti, not a bundled C tor.** Cwtch, Ricochet Refresh and Quiet ship a separate C tor process
  (CW11, RR2, QU6); Arti is the Tor Project's own Rust implementation, embeddable in-process (AR2),
  its onion-service hosting and restricted discovery sit in its `full` feature set, outside
  `experimental`, while onion-service proof of work is still experimental (AR4, AR8), and the Tor Project itself ships it
  on Android in Tor VPN (AR12). It is still maturing: the Tor Project says it is "gearing up" to
  make Arti production ready (AR13), and two of its last releases were security releases aimed at
  onion-service operators (AR11). Gosling's own Arti support is "initial incomplete" (GO9) and
  pinned 15 minor versions behind Arti (GO7, AR5), so the recommendation is Gosling's design written
  as our own small handshake over Arti, not Gosling as a dependency.
- **Tor hides addresses, not words, and it is classical where it matters.** An onion address is an
  Ed25519 public key (AR14); Tor's circuit handshakes are not yet post-quantum (AR15); only the outer
  TLS link is hybrid ML-KEM-768, in C tor since 0.4.8.17 and not yet in Arti (AR16). So the sealed
  envelope stays the only thing protecting what is said, the HumanityOS identity must be bound to the
  onion address by an ML-DSA-65 signature, and the screen must not promise that Tor's address hiding
  survives a future quantum computer.
- **The phone is the hard part, and the projects say so.** Briar went into maintenance mode in July
  2026, naming "high battery usage and unreliable background operation on Android" (BR1); Cwtch
  expects mobile to need "a light-client model" (CW7); SimpleX and Session both fall back on push
  services or slow polling (SX13, SE11). The first rungs keep the phone off hosting: it reaches
  contacts' desktops outbound while open, and uses the relay mailbox otherwise.
- **Offline delivery is a mailbox in every design that has it**: Briar Mailbox on a spare phone of
  the owner's (BR10), Cwtch's untrusted servers and trusted hybrid-group hosts (CW8, CW5), Quiet's
  storage service "designed as an untrusted relay" (QU6), SimpleX's per-contact queues (SX8),
  Session's swarms (SE10). HumanityOS already has the mailbox; Briar's lesson adds a rung where a
  person's own always-on home node is their mailbox, reached over its onion.

## The candidates side by side

"Classical" means Ed25519, X25519 or similar elliptic-curve keys only. Entry ids point into the notes
below.

| | Briar | Cwtch | Ricochet Refresh + Gosling | Quiet | SimpleX | Session | Tox |
|---|---|---|---|---|---|---|---|
| Publisher | Briar Project, a voluntary board, no legal entity named (BR3) | Open Privacy Research Society, Vancouver (CW2) | Blueprint for Free Speech; NLnet NGI Assure grant (RR1, GO9) | not named on its site (QU1) | SimpleX Chat Ltd, London; venture funded, crowdfunding 2026 (SX2, SX3) | Session Technology Foundation, Switzerland, since Oct 2024 (SE1, SE2) | TokTok, no entity or funding named (TX2) |
| State, 2026-11-29 | **maintenance mode** since 2026-07-09 (BR1); Android 1.5.24 (BR2); desktop beta (BR7) | active, 1 to 2 releases a year, 1.17.2 of 2026-10-02 (CW3) | Ricochet monthly releases, 3.0.47 of 2026-10-21 (RR2); Gosling 0.5.4 of 2026-09-09 (GO8) | active, 11.3.1 of 2026-10-28, beta (QU5, QU1) | active, 7.1.5 of 2026-11-25 (SX5) | active; development paused for money in 2026, resumed (SE3, SE4) | active, 0.2.25 of 2026-11-15 (TX4) |
| Audits | Cure53 2017 (BR5); ETH Zurich findings 2023 (BR6) | none found | NCC Group 2016, original Ricochet only (RR7); Gosling: Radically Open Security 2022 and 2024 (GO4) | none; "not audited" (QU2) | Trail of Bits 2022, 2024, 2026 (SX6, SX7) | Quarkslab 2021 (SE6) | none (TX3) |
| Network | Tor onion services, Bluetooth, Wi-Fi (BR2, BR15) | Tor onion service per profile (CW12) | Tor onion service per user; Gosling: identity onion plus an endpoint onion per contact (RR1, GO2) | Tor onion services with libp2p, IPFS, OrbitDB (QU2, QU3) | its own relays ("routers"), 2-hop private routing; Tor optional (SX8, SX11, SX12) | its own onion-routed network of staked nodes (SE9, SE17) | its own DHT and onion layer; direct UDP or TCP relays (TX9) |
| Which Tor | not established (refused host) | bundled or system C tor process (CW11) | bundled C tor; Gosling: C tor, Arti experimental (RR2, GO5) | bundled C tor 0.4.9.14 (QU6) | Orbot or any SOCKS proxy (SX12) | none | user's own proxy, optional (TX8) |
| What carriers see | no server; Tor relays as usual (BR9) | group server: no content, can link requests in a session (CW14) | no server (RR4) | storage service: not documented (QU7) | a router sees queues, never identities; the proxy sees the sender's address without Tor (SX9) | the recipient's swarm sees the recipient's Account ID (SE9) | DHT peers; a non-friend cannot easily find your address (TX8) |
| What contacts see | onion address, Bluetooth address, recent LAN addresses (BR18, snippet only); online status (BR15) | online status of a profile's onion (CW12) | Ricochet: online status to anyone with your ID (RR1); Gosling: to authorised contacts only (GO2) | members' onion addresses and IP to a strong observer (QU8, QU9) | nothing that identifies you across contacts (SX1, SX8) | your Account ID (SE12) | **your IP address** (TX8) |
| Offline delivery | Briar Mailbox, an owner-run spare Android phone (BR10) | groups only, via servers or a trusted host (CW8, CW5) | none (RR4) | chains of online peers; storage service (QU2, QU6) | queues hold messages up to 21 days on preset servers (SX2) | swarms, about 14 days (SE12) | none in the core (TX11) |
| Groups | private groups, forums, blogs (BR13) | server-held legacy groups; hybrid groups, a trusted host reads (CW5, CW13) | none (RR4) | communities of about 30 to 100 (QU2) | sender fans out, about 100; channels via relays (SX14, SX4) | up to 100; communities on hosted servers (SE12) | DHT-announced or invite-only groups (TX10) |
| Phone battery | the reason for maintenance mode (BR1) | Android foreground service; no iOS (CW18, CW7) | desktop only (RR1) | Android always-on background app; iOS push needs Apple (QU2) | push via its notification servers, or periodic (SX13) | slow mode polls; fast mode uses Google or Apple push (SE11) | no official word (TX14) |
| Post-quantum | none found; classical primitives (BR18, snippet only) | none found (CW21 note) | none; ed25519 and x25519 only (GO3) | none found | sntrup761 hybrid in the ratchet since 2024 (SX16, SX17) | V1 none; V2 X-Wing (ML-KEM-768 + X25519) built, not released (SE15) | none found (TX13) |
| Licence | "GNU General Public License", version not stated (BR16) | Rust bindings MIT; core not established (CW21) | BSD-3-Clause (RR5, GO6) | GPL-3.0-or-later (QU3) | AGPL-3.0-only server library; apps "AGPL-3" (SX19, SX20) | GPLv3, "or later" not stated (SE18 to SE20) | GPL-3.0-or-later (TX6) |
| Language | JVM (Java or Kotlin, inferred, BR17) | Go, Flutter UI (CW20) | C++ moving to Rust; Gosling Rust (RR3, GO5) | TypeScript (Node.js, Electron, React Native) (QU2) | Haskell (SX19) | C++ core; Kotlin, Swift, TypeScript apps (SE18) | C; a dormant Rust port (TX3, TX16) |
| Reuse here | ideas | ideas (Go) | **Gosling's design; code possible (BSD-3-Clause, Rust)** | ideas | ideas (protocol from its spec) | ideas (V2's direction) | ideas (cautionary) |

Also read, shorter: **Speek** (a Ricochet Refresh fork, unmaintained since early 2023, SP1 to SP3),
**Veilid** (a Rust peer-to-peer framework with its own private routes, MPL-2.0, pre-1.0, classical,
VE1 to VE5) and **Katzenpost** (a post-quantum mix network, AGPL-3.0-only, Go, "pre-alpha and has not
been audited", KP1 to KP5).

## What each design hides, and what it leaks

The question for HumanityOS is what a direct Tor route would hide that the relay route does not, and
what it would newly reveal.

| Route | Who learns your network address | Who learns who talks to whom | Who learns when you are online |
|---|---|---|---|
| HumanityOS today, relay route | the relay, unless you reach it through its onion door (not running today) | the relay at the moment of a deposit, which it does not write down ([unpairable-dms.md](../../../design/unpairable-dms.md)) | the relay (your connection) |
| Proposed direct route over Tor | your Tor guard relay only, as for any Tor user (GO2's threat model) | nobody outside the pair; a strong observer correlating traffic, as for any Tor use (QU9, RR1) | **the contact you opened the route to** (Gosling's endpoint), and nobody else if no public onion exists |
| Briar, Cwtch, Ricochet (one long-term onion per person) | guard relay | nobody outside | **anyone who knows your address** (BR15, CW12, RR1) |
| SimpleX | your chosen first router, unless you use Tor (SX9) | nobody: no identifiers, per-contact queues (SX8) | the destination router learns when a queue's owner is online (SX9) |
| Session | the first node of each onion request (SE9) | the recipient's swarm sees the recipient's Account ID (SE9) | your swarm, from your polling (SE10) |
| Tox | **every friend** (TX8) | DHT peers learn less; friends see everything (TX9) | friends |

Three lessons stand out. First, a long-term onion address is an online-status beacon: Briar keeps it
out of contact links for that reason (BR15), Cwtch warns that anyone who knows it can watch your daily
pattern (CW12), and Ricochet Refresh answered German reports of 2019 to 2021 timing attacks by adding
vanguards-lite and advising people to share their ID narrowly (RR1). Gosling's per-contact endpoint
under client authorisation is the published answer (GO2). Second, adding contacts by exchanging an
address over an unauthenticated channel is open to a man in the middle, which Briar says plainly
(BR14) and Cwtch admits for display names (CW16); HumanityOS already has signed key cards, so the
introduction can ride an authenticated, sealed DM. Third, every design that offers offline delivery
pays for it with a party that holds messages, and the honest ones say what that party sees (SX9,
CW14, SE9).

## Post-quantum: what mixing in their schemes would mean

HumanityOS's identity is ML-DSA-65 and its seal ML-KEM-768 ([cryptography.md](../../cryptography.md)).
Where each candidate stands, and what taking its scheme would do:

- **Tor and Arti (the transport we would use).** A v3 onion address is "the 32 bytes ed25519 master
  pubkey" of the service (AR14). Tor's post-quantum circuit handshake is an informational proposal of
  March 2025 that leaves relay identity and descriptor keys "out of scope" (AR15); only the outermost
  TLS link has a hybrid X25519 and ML-KEM-768 handshake, in C tor since 0.4.8.17, on 44.57% of relays
  in June 2026, and blocked in Arti by "licensing issue with the currently available crypto providers"
  (AR16). **What this means:** Tor's address hiding rests on classical keys today. Someone who records
  Tor traffic now and has a quantum computer later could in principle unwrap the circuit layers and
  learn who connected to which onion service (a judgement drawn from AR15, not a claim the Tor
  Project makes in these words). The words people read must say Tor hides addresses from today's
  observers and must not say more. The message itself stays protected, because the sealed envelope
  inside is ML-KEM-768 and does not depend on Tor.
- **Binding the onion to the identity.** A quantum forger of an onion's Ed25519 key could stand up a
  look-alike endpoint. If the endpoint address is announced only inside an ML-DSA-65-signed sealed DM,
  and the connection handshake carries an ML-DSA-65 signature over both onion addresses and fresh
  nonces (Gosling's proof transcript, GO3, with our signature beside Tor's), such a forger can at most
  accept a connection and learn that someone tried to reach it: it cannot pass the identity check,
  open an envelope or forge a message. Gosling's handshake has an "application-defined challenge"
  slot meant for exactly this kind of extra proof (GO3, GO10).
- **Briar, Cwtch, Ricochet Refresh, Gosling, Quiet, Tox:** classical keys, no post-quantum work found
  on their own pages. Adopting their message protocols (Bramble's handshake and transport, Cwtch's
  Tapir triple Diffie-Hellman, Ricochet's onion-key signatures) would put classical authentication
  and key agreement where HumanityOS has post-quantum ones: a downgrade. Their network patterns carry
  no cryptography of their own and can be taken as ideas.
- **SimpleX:** a post-quantum KEM (sntrup761) run in lock-step inside a Curve448 double ratchet,
  chosen for "no known patent claims" and doubts about Kyber (SX16, SX18). Taking it would add a second
  KEM family beside ML-KEM-768, against the forward-secrecy design's one-KEM rule and the FIPS-only
  table. Its queue design carries no KEM choice and is the idea worth taking.
- **Session:** V1 signs with Ed25519 and seals to X25519 with no forward secrecy (SE8, SE13). V2 makes
  each account publish an ML-KEM-768 key and an X25519 key combined by X-Wing (SE15), and its new
  router's handshake adds ML-KEM-768 (SE16). That is the same direction as the project's queued move
  of DMs to X-Wing ([2026-11-20-forward-secrecy](../2026-11-20-forward-secrecy/README.md)), an
  independent second implementation of the same choice. Its identity is still Ed25519, so it remains
  weaker than ML-DSA-65 on authentication.
- **Katzenpost:** Kyber768 with X25519 in a post-quantum Noise handshake, and Ed25519 with SPHINCS+
  hybrid signatures for its directory (KP2): the only candidate whose transport is post-quantum, and
  "pre-alpha" (KP3). A reference for later cover traffic, not a transport for now.
- **Veilid:** classical (Ed25519, X25519, XChaCha20-Poly1305, BLAKE3), with keys tagged by
  cryptosystem so a later swap is possible (VE4). Choosing it would mean a second anonymity network
  beside Tor with no post-quantum gain.

## Code reuse and licences

Held against the project's AGPL-3.0-or-later (`Cargo.toml`, `license = "AGPL-3.0-or-later"`). The
project already ships MIT, Apache-2.0 and BSD-3-Clause packages and has a dated finding that MPL-2.0
names the AGPL 3.0 as a permitted "Secondary License"
([2026-11-20-dependency-licences-and-agpl.md](../../findings/2026-11-20-dependency-licences-and-agpl.md)).

| Code | Licence as the project states it | Language | Fit with AGPL-3.0-or-later (reading, not advice) |
|---|---|---|---|
| Arti (`arti-client`, `tor-hsservice`) | "MIT OR Apache-2.0" (AR5, AR6) | Rust | families already in the tree; a dated finding before adoption, per the rule |
| Gosling, `tor-interface`, `rico-protocol` | "3-Clause BSD License"; `BSD-3-Clause` (GO6, RR6) | Rust | family already in the tree; reusable, if ever adopted |
| Ricochet Refresh | BSD 3-clause, with Qt under LGPL 2.1 (RR5) | C++ | ideas; its Rust parts are the two lines above |
| C tor (bundled by others) | BSD (listed in Ricochet's notices, RR5) | C | possible, but a second process and a C build; not recommended |
| Cwtch | Rust bindings "MIT License" (CW21); the Go core's LICENSE could not be read | Go | ideas |
| Briar | "GNU General Public License", no version (BR16); Mailbox reportedly AGPLv3 (BR19, snippet only) | JVM | ideas; the version is behind a refused host |
| Quiet | "GPL-3.0-or-later" (QU3) | TypeScript | combinable under section 13 of both licences; ideas in practice |
| SimpleX | simplexmq "AGPL-3.0-only" (SX19); apps "AGPL-3" (SX20) | Haskell | combinable, but "-only" would hold the combination at version 3; ideas in practice |
| Session | libsession-util GPL v3, "or later" not stated (SE18); apps "GPLv3" (SE19, SE20) | C++, Kotlin, Swift, TypeScript | combinable under section 13 if "or later" or exactly v3; ideas in practice |
| Tox | "GPL-3.0-or-later" (TX6); tox-rs "GPLv3+ with Apple app store exception" (TX15) | C; Rust dormant | ideas |
| Veilid | Mozilla Public License 2.0 (VE5) | Rust | the MPL-2.0 finding already covers the family; not recommended for other reasons |
| Katzenpost | AGPL-3.0-only (KP3) | Go | ideas |

No licence finding was written, because this scan adopts nothing. If Arti (or Gosling) is adopted, a
dated `docs/reference/findings/` entry quoting the licence files at the adopted version comes first
([findings README](../../findings/README.md)).

## The notes

### Arti and Tor (AR), read by the author

- **AR1** https://arti.torproject.org/ ("Last updated Jul 23, 2026"). "Arti's proxy and onion service
  support are ready for use". Paraphrase: Arti is a complete rewrite of C tor under active development,
  and not every C tor feature is in it yet.
- **AR2** https://arti.torproject.org/guides/capability-limitations (stamped Jul 23, 2026, but the page
  warns it "has not been updated since 2023"). "Arti can be integrated directly into other Rust
  applications." Paraphrase: it still lists onion-service hosting as missing and says Arti is not
  recommended for production, which AR1, AR4 and AR8 show to be out of date; recorded because the
  page is still served.
- **AR3** https://arti.torproject.org/guides/compatibility (stamped Jul 23, 2026). "Support for
  providing onion services is almost (but not quite) done." Paraphrase: a sub-protocol checklist;
  no word on client authorisation or proof of work.
- **AR4** https://docs.rs/crate/arti/latest/features (arti 2.8.0, its crates at 0.48.0). Paraphrase
  only: `onion-service-service` and `restricted-discovery` are in the `full` feature set, not in
  `experimental`; `onion-service-client` and `vanguards` are on by default; `hs-pow-full`
  (onion-service proof of work) is in `experimental`.
- **AR5** https://crates.io/api/v1/crates/arti-client (0.48.0, published 2026-11-04; crate created
  2021-10-29). "MIT OR Apache-2.0". Paraphrase: the library for connecting to Tor as a client; its
  repository is on gitlab.torproject.org.
- **AR6** https://crates.io/api/v1/crates/tor-hsservice (0.48.0, 2026-11-04; created 2023-10-02).
  "Arti's implementation of an onion service provider". Paraphrase: same licence as AR5.
- **AR7** https://blog.torproject.org/arti_100_released/ (2022-09-02). "It doesn't support onion
  services yet." Paraphrase: Arti 1.0.0 was declared ready for production as a client, with improved
  portability on iOS, Android and Windows.
- **AR8** https://blog.torproject.org/arti_1_7_0_released/ (2025-11-03). "Arti 1.7.0 stabilizes the
  onion service restricted discovery feature". Paraphrase: restricted discovery is the new name for
  client authorisation; it needs the `restricted-discovery` build feature and configuration.
- **AR9** https://blog.torproject.org/arti_1_8_0_released/ (2025-12-02). Paraphrase only: an
  experimental command moves C tor client-authorisation keys into Arti's keystore, and a setting
  chooses which onion services to launch.
- **AR10** https://blog.torproject.org/announcing-vanguards-for-arti/ (2024-07-16). "A guard discovery
  attack reveals the guard relays of a onion service". Paraphrase: Arti uses lite vanguards on every
  onion-service circuit by default and recommends full vanguards for a service up more than a month.
- **AR11** https://blog.torproject.org/arti_2_8_0_released/ (2026-11-03). "especially those running
  onion services, to upgrade as soon as possible". Paraphrase: the release's main work is toward Arti
  as a relay and directory authority; 2.7.0 (2026-10-01) carried the same upgrade advice.
- **AR12** https://blog.torproject.org/tor-vpn-beta/ (2026-09-09). "Tor VPN is built on Arti, our
  next-generation Tor implementation written in Rust." Paraphrase: the Tor Project's own Android app
  runs Arti; the post says nothing about battery or onion services on phones.
- **AR13** https://blog.torproject.org/event/state-of-the-onion-2026/ (event 2 to 10 December 2026;
  no page date). "see how we're gearing up to get Arti ... production ready". Paraphrase: the Tor
  Project still describes full production readiness as ahead.
- **AR14** https://spec.torproject.org/rend-spec/encoding-onion-addresses.html (no date on page).
  "the 32 bytes ed25519 master pubkey (KP_hs_id) of the hidden service". Paraphrase: a v3 onion
  address is base32 of that key, a checksum and a version byte.
- **AR15** https://spec.torproject.org/proposals/355-revisiting-pq.html (created 6 March 2025, status
  Informational, by Nick Mathewson). "will require relays to have PQ identity keys and PQ
  descriptor-signing keys." Paraphrase: options for post-quantum circuit-extension handshakes;
  relay identity and descriptor-signing changes are out of its scope, and onion-service keys are
  not discussed.
- **AR16** https://forum.torproject.org/t/tor-relays-post-quantum-cryptography-in-tors-tls-layer-help-needed/21288
  (first post 2026-02-27, by Alexander Hansen Færøy of the Tor Project). "we have supported the
  x25519/ML-KEM-768 hybrid handshake in our TLS layer". Paraphrase: since C tor 0.4.8.17, on 32.32% of
  relays in February and 44.57% on 18 June 2026; Arti's ML-KEM handshake was held back by the licences
  of the available cryptography providers, with a patch awaiting review. Circuits and onion services
  are not covered.
- **AR17** gitlab.torproject.org answered 403 to its robots.txt, so Arti's CHANGELOG and its
  `doc/OnionService.md` (caveats for running onion services) were not read; tpo.pages.torproject.net
  redirected its robots.txt to a sign-in flow, not followed.

### Briar (BR)

- **BR1** https://briarproject.org/news/2026-maintenance-mode/ (2026-07-09; contacts named: Nico Alt,
  Torsten Grote, Michael Rogers). "high battery usage and unreliable background operation on Android."
  Paraphrase: only essential security fixes and bug fixes are planned; last year the team decided to
  shut the project down and kept it alive after support from users; also named: no account backup, no
  attachments, hard contact adding, offline sync that is hard to set up; they considered rebuilding
  from the ground up. (Re-read by the author.)
- **BR2** https://briarproject.org/ (no page date; latest release Briar 1.5.24, 2026-10-30).
  "Censorship-resistant peer-to-peer messaging that bypasses centralized servers." Paraphrase: syncs
  over Bluetooth, Wi-Fi or Tor and stores messages on the device.
- **BR3** https://briarproject.org/about/ (no date). "The project is governed by a voluntary board."
  Paraphrase: founded by Michael Rogers; past funders include the Open Technology Fund, NLnet and the
  Prototype Fund; donations through Liberapay.
- **BR4** https://briarproject.org/news/2018-1.0-released-new-funding/ (2018-05-09). "The peer-to-peer
  messenger Briar released its first stable version today."
- **BR5** https://briarproject.org/news/2017-beta-released-security-audit/ (2017-07-21). "It was
  performed by Cure53." Paraphrase: an audit of protocols and code; every issue fixed for the beta.
- **BR6** https://briarproject.org/news/2023-three-security-issues-found-and-fixed/ (2023-05-24).
  "BHP did not meet these design criteria." Paraphrase: ETH Zurich researchers found that the
  handshake used when adding contacts by link did not give an ephemeral shared secret; Tor's own
  encryption made it unexploitable in practice; the handshake was replaced in 1.5.3; Briar asked for
  an independent audit of its protocol stack.
- **BR7** https://briarproject.org/download-briar-desktop/ (Briar Desktop 0.6.5-beta, 2026-02-20).
  "Briar Desktop is now available for download for Linux, Windows and macOS operating systems."
  Paraphrase: still beta; no Bluetooth, no Tor bridges, no disappearing messages on desktop.
- **BR8** https://briarproject.org/download-briar/ (no date). "Briar for Android is available for
  download from Google Play and F-Droid." Paraphrase: no iOS app mentioned.
- **BR9** https://briarproject.org/how-it-works/ (no date). "Briar can sync via the Tor network,
  protecting users and their relationships from surveillance." Paraphrase: no central server; each
  contact list encrypted on its own device; every forum subscriber keeps a full copy.
- **BR10** https://briarproject.org/news/2023-briar-mailbox-released/ (2023-06-15). "Each Mailbox only
  delivers messages between its owner and their contacts." Paraphrase: a spare Android phone, linked
  by QR code, kept on power and Wi-Fi, holds messages while the owner is offline; all its connections
  go through Tor.
- **BR11** https://briarproject.org/download-briar-mailbox/ (no date). Paraphrase only: the Mailbox
  is an Android app; a headless build exists only from source, for Linux x86_64.
- **BR12** https://briarproject.org/news/2023-briar-desktop-0.5.0-released/ (2023-06-29). "The Mailbox
  is an Android app that accompanies Briar." Paraphrase: desktop gained private groups and Mailbox
  linking.
- **BR13** https://briarproject.org/manual/ (no date). "The creator of the group is the only one who
  can invite new members." Paraphrase: contacts by QR code in person, by `briar://` link at a
  distance, or by introduction; private groups end when their creator leaves; forums last until the
  last member leaves; a setting limits internet use to when the phone is charging; no account recovery.
- **BR14** https://briarproject.org/news/2019-briar-1.2-released-remote-contacts/ (2019-11-06). "This
  release allows users to add each other securely by exchanging links." Paraphrase: the post warns
  that a link exchange can be attacked by someone reading or altering messages, and recommends adding
  in person for full assurance.
- **BR15** https://lists.torproject.org/mailman3/hyperkitty/list/tor-dev@lists.torproject.org/thread/5E6UXUV7MYOPKUAMULBUBI4GCIUYB2EG
  (2018-09-27, Briar's founder on the Tor Project's list). "The address of the temporary hidden service
  is included in the link." Paraphrase: each user has one long-term onion service, kept out of links
  because its reachability would show when the user is online; links carry a temporary onion instead.
- **BR16** https://briarproject.org/copyright (footer 2024). "GNU General Public License". Paraphrase:
  no version and no "or later" stated on the page; site text CC BY 4.0.
- **BR17** https://briarproject.org/building-the-source-code/ (no date). Paraphrase only: built with
  Android Studio and Gradle from code.briarproject.org; the JVM language is inferred.
- **BR18** Search snippet only, from code.briarproject.org (refused). The Bramble specifications:
  a rendezvous protocol deriving a per-pair key and a temporary onion service per peer, retried for up
  to 48 hours; X25519 key agreement, Ed25519, BLAKE2b, XSalsa20-Poly1305 in the transport protocol;
  the FAQ says contacts receive your Bluetooth address, recent LAN addresses and your onion address.
  Not verified against the pages.
- **BR19** Search snippet only. The Mailbox's API separates owner actions from what contacts may do
  (upload, download, delete files) with bearer tokens; its code is said to be AGPLv3; a 2024 Open
  Technology Fund audit of Briar's Android protocols was reported (its PDF host bars ClaudeBot).

### Cwtch (CW)

- **CW1** https://docs.cwtch.im/security/intro (no date). "a decentralized, privacy-preserving,
  multi-party messaging protocol". Paraphrase: over Tor v3 onion services; begun 2017, alpha 2019.
- **CW2** https://openprivacy.ca/ (dates on page to 2024-01-01). "a non-profit society based in
  Vancouver, Canada".
- **CW3** https://docs.cwtch.im/blog (posts 2023-08-18 to 2026-10-02). Paraphrase only: 1.13
  (2023-09-27, first stable candidate) to 1.17 (2026-09-01) and 1.17.2 (2026-10-02).
- **CW4** https://docs.cwtch.im/blog/cwtch-1-17-2 (2026-10-02). "Incoming contact requests were
  incorrectly given ExchangeAttributes permission before being accepted." Paraphrase: security fixes
  for crashes from malicious invites and memory exhaustion from file downloads; bundled tor 0.4.9.13;
  funded by donations and Patreon.
- **CW5** https://docs.cwtch.im/blog/cwtch-1-17 (2026-09-01). "Hybrid Groups allow you to use trusted
  infrastructure to host your group." Paraphrase: an opt-in experiment; the host reads group messages
  and metadata and delivers to members who were offline.
- **CW6** https://docs.cwtch.im/blog/cwtch-1-16 (2025-10-30). Paraphrase only: a funding appeal; its
  storage moved to audited standard Go cryptography; reproducible bindings.
- **CW7** https://docs.cwtch.im/blog/cwtch-platform-support (2023-01-27). "Cwtch on mobile will have to
  move to a light-client model". Paraphrase: no iOS, because mobile systems limit long-lived onion
  services; mobile is expected to need a companion desktop.
- **CW8** https://docs.cwtch.im/security/components/intro (no date). "Metadata Resistant Group
  Communication is still an active research area". Paraphrase: a profile is an ed25519 key; for a
  direct chat both must be online but only one needs a reachable onion; groups are a shared key and a
  chosen server from which members fetch everything since their last visit.
- **CW9** https://docs.cwtch.im/security/components/tapir/authentication_protocol (no date).
  Paraphrase only: a triple Diffie-Hellman over long-term and ephemeral keys gives the session key;
  the page calls itself a sketch.
- **CW10** https://docs.cwtch.im/security/components/tapir/packet_format (no date). "All tapir packets
  are fixed length (8192 bytes)". Paraphrase: padded and sealed with libsodium secretbox.
- **CW11** https://docs.cwtch.im/security/components/connectivity/intro (no date). "Connectivity
  attempt to bind to the system-provided Tor process as the default." Paraphrase: otherwise it starts
  a bundled tor; the onion private key is handed to that process, a named risk.
- **CW12** https://docs.cwtch.im/security/components/connectivity/tornetwork (no date). "they can query
  it periodically to monitor when you are online". Paraphrase: one onion per profile; a "Start
  Offline" mode makes only outbound connections; client authorisation not used.
- **CW13** https://docs.cwtch.im/security/components/cwtch/groups (no date). "Offline messages are not
  guaranteed to reach all peers." Paraphrase: anyone with the group key can leak the group; an
  OTR-style ratchet is impractical because messages go missing.
- **CW14** https://docs.cwtch.im/security/components/cwtch/server (no date). "A Cwtch Server should
  never learn the content of any communication." Paraphrase: a server can link requests within a
  session; weak proof of work and a proposed token scheme against spam.
- **CW15** https://docs.cwtch.im/security/components/cwtch/hybrid-groups (no date). Paraphrase only:
  a provisional design with an always-online trusted manager that rotates keys and can censor but not
  forge.
- **CW16** https://docs.cwtch.im/security/risk (no date). "Cwtch provides no global display name
  registry," Paraphrase: impersonation is possible; checking keys is the only full defence.
- **CW17** https://docs.cwtch.im/docs/settings/behaviour/block-unknown-connections (no date).
  Paraphrase only: unknown connections arrive as contact requests; blocking them is off by default.
- **CW18** https://docs.cwtch.im/security/components/ui/android (no date). "put our FFI code into an
  Android Foreground Service". Paraphrase: Google push deliberately avoided.
- **CW19** https://docs.cwtch.im/security/components/cwtch/profile-encryption (no date). Paraphrase
  only: profiles keyed from a password by PBKDF2.
- **CW20** https://git.openprivacy.ca/cwtch.im/tapir (no date). "Tapir is a small library for building
  p2p applications over anonymous communication systems." Paraphrase: Go.
- **CW21** https://github.com/OpenPriv/libcwtch-rs/blob/main/LICENSE (repository updated 2022-01-18).
  "Copyright (c) 2021 Open Privacy Research Society". Paraphrase: the Rust bindings' licence is titled
  "MIT License"; the Go core's licence file returned 404 to the reader. No post-quantum work, no Arti
  and no independent audit were found on Cwtch's own pages (negative finding, 2026-11-29).

### Ricochet Refresh (RR) and Gosling (GO)

- **RR1** https://www.ricochetrefresh.net/ (statement dated 2024-09-18). "The reported attacks occurred
  2019-2021," Paraphrase: no servers; each user's onion address is the identity; desktop only, 3.0.47;
  funded by NLnet NGI Assure; vanguards-lite since 3.0.12 (June 2022); people facing strong
  adversaries should share their ID narrowly.
- **RR2** https://github.com/blueprint-freespeech/ricochet-refresh/releases.atom (entries 2026-06-02
  to 2026-10-21). Paraphrase only: about monthly releases tracking bundled C tor (0.4.9.14 in 3.0.47).
- **RR3** https://github.com/blueprint-freespeech/ricochet-refresh/releases/tag/ricochet-refresh-v3.1.0-alpha.0
  ("24 Nov", year inferred as 2025). "the first steps of a new phase of development". Paraphrase: the
  protocol rewritten in Rust; the Gosling-based protocol planned for 4.0.
- **RR4** https://github.com/blueprint-freespeech/ricochet-refresh/blob/main/doc/protocol-v3.md (no
  date). "there is no pre-protocol authentication step". Paraphrase: the client proves its onion key
  by signing an HMAC of cookies and both service ids; encryption is left to Tor; no offline delivery,
  no groups.
- **RR5** https://github.com/blueprint-freespeech/ricochet-refresh/blob/main/LICENSE (no date).
  "Copyright (C) 2019-2022, Blueprint For Free Speech". Paraphrase: BSD 3-clause; notices for Tor
  (BSD), Qt (LGPL 2.1) and OpenSSL.
- **RR6** https://docs.rs/crate/rico-protocol/latest (0.1.1, 2026-05-06). "This crate is still under
  development". Paraphrase: a pure-Rust, no-I/O protocol crate, `BSD-3-Clause`.
- **RR7** https://www.nccgroup.com/research-blog/ricochet-security-assessment-public-report/
  (2016-02-24). Paraphrase only: the audit covered the original Ricochet, not the Refresh fork.
- **GO1** https://gosling.technology/ (last modified 2025-11-08). Paraphrase only: a Rust library,
  work in progress, with C, C++, Java and Python bindings; Android not mentioned.
- **GO2** https://gosling.technology/design-doc.xhtml (last modified 2024-08-18). "The endpoint
  server's credentials MUST NOT be shared between multiple peers." Paraphrase: the identity onion
  only introduces and authorises new peers and can be switched off; each peer gets a second, secret
  endpoint onion whose descriptor is encrypted to that peer's client-authorisation key; unauthorised
  peers see at most the identity onion's online status; out of scope: malware on the computer, and the
  guard relay and local network, which know the user's real address. (Re-read by the author.)
- **GO3** https://gosling.technology/gosling-spec.xhtml (v0.1.0, last modified 2024-08-18). "Begins an
  identity handshake session." Paraphrase: an RPC over BSON; the client signs, with its onion key, a
  domain-separated proof over both service ids and both cookies, sends an x25519 client-auth key, and
  answers an application-defined challenge; success returns the endpoint's address; only ed25519 and
  x25519 appear.
- **GO4** https://gosling.technology/security-reviews.xhtml (last modified 2024-11-13). "This was
  Gosling’s first audit of its implementation and specifications." Paraphrase: Radically Open Security,
  2022-11-18 (denial-of-service bugs fixed; "vulnerable to MITM" marked out of scope; no end-to-end
  encryption beyond Tor, marked not an issue) and 2024-11-12 (bindings; one timing issue in an
  experimental path left open).
- **GO5** https://github.com/blueprint-freespeech/gosling (no date). "Gosling is a protocol and
  reference library implementation of said protocol." Paraphrase: generalises Ricochet Refresh's
  authentication; backends are C tor (default), Arti (experimental, not for production) and a mock.
- **GO6** https://github.com/blueprint-freespeech/gosling/blob/main/LICENSE.md (no date). "3-Clause
  BSD License". Paraphrase: copyright 2022 Blueprint for Free Speech.
- **GO7** https://docs.rs/crate/tor-interface/latest (0.6.8, 2026-09-09). "Developer-friendly crate
  providing connectivity to the Tor Network". Paraphrase: a provider trait over C tor, Arti in-process
  (arti-client 0.33.0) or an external Arti process, and a mock.
- **GO8** https://docs.rs/crate/gosling/latest (0.5.4, 2026-09-09). "A library for developing fully
  anonymous, peer-to-peer, metadata-resistant applications".
- **GO9** https://gosling.technology/news.xhtml (items 2023-07-04 to 2026-09-09). "initial incomplete
  arti TorProvider implementation" (2025-10-03). Paraphrase: Gosling could not use Arti in 2024 for
  lack of client authorisation; Arti client-auth methods were added 2024-11-17. (Re-read by the
  author.)
- **GO10** https://gosling.technology/usage-guide.xhtml (last modified 2024-08-31). "Currently, only a
  wrapper around the ‘little-t’ tor daemon is fully supported." Paraphrase: applications write their
  own authorisation in the challenge (a block list, a shared secret, proof of work); keys must be
  encrypted on disk and endpoint ids kept secret.

### Speek (SP)

- **SP1** https://github.com/Speek-App/Speek (no date). "Speek is serverless, stores no metadata,
  requires no ID or phone number". Paraphrase: C++ over Tor onion services, BSD-3-Clause.
- **SP2** https://github.com/Speek-App/Speek/blob/main/src/LICENSE (no date). "Copyright (C) 2019,
  Blueprint For Free Speech". Paraphrase: confirms it is a Ricochet Refresh fork.
- **SP3** https://github.com/Speek-App/Speek/releases.atom (newest entry 2023-01-13). Paraphrase only:
  no later release; speek.network failed TLS (HTTP 525) and speek.chat did not resolve on 2026-11-29.

### Quiet (QU)

- **QU1** https://tryquiet.org/ (copyright 2024; version 11.3.1). "syncs messages directly between a
  team’s devices, over Tor, with no server required." Paraphrase: desktop, Android, iOS by TestFlight;
  labelled beta, not for activities that need security.
- **QU2** https://github.com/TryQuiet/quiet (README, develop branch). "Encrypted p2p team chat with no
  servers, just Tor." Paraphrase: the community owner is a certificate authority; offline delivery
  needs a chain of online peers; Android works as an always-on background app; iOS push needs Apple;
  not audited; communities of about 30 to 100.
- **QU3** https://raw.githubusercontent.com/TryQuiet/quiet/develop/packages/backend/package.json (no
  date). "GPL-3.0-or-later". Paraphrase: libp2p with a DHT, gossipsub and Noise; OrbitDB.
- **QU4** https://github.com/TryQuiet/quiet/blob/develop/LICENSE.md (no date). "GNU GENERAL PUBLIC
  LICENSE".
- **QU5** https://github.com/TryQuiet/quiet/releases.atom (entries 2026-09-25 to 2026-10-28).
  Paraphrase only: 11.3.1 on 2026-10-28.
- **QU6** https://github.com/TryQuiet/quiet/blob/develop/CHANGELOG.md (no date). "The storage service
  (QSS), which is designed as an untrusted relay". Paraphrase: direct messages encrypted to each
  participant's keys (11.1.0); device linking (11.0.0); bundled tor 0.4.9.14; messages relayed through
  and fetched from QSS since 6.6.0.
- **QU7** https://github.com/TryQuiet/quiet-storage-service (no date). Paraphrase only: a Node and
  Postgres service whose README states no design, stored data or licence.
- **QU8** https://github.com/TryQuiet/quiet/wiki/Quiet-FAQ (edited 2023-11-17, older than mobile and
  DMs). "Quiet communities rely on community members being online". Paraphrase: members see each
  other's onion addresses.
- **QU9** https://github.com/TryQuiet/quiet/wiki/Threat-Model (edited 2026-07-06). "Learn the IP
  address of any MEMBER." Paraphrase: a passive observer able to analyse Tor traffic could learn
  members' addresses, groups, and who talks to whom; forward secrecy not addressed.

### SimpleX (SX)

- **SX1** https://raw.githubusercontent.com/simplex-chat/simplex-chat/stable/README.md (no date;
  newest news item Aug 20, 2026). "SimpleX - the first messaging platform that has no user identifiers
  of any kind". Paraphrase: Android, iOS, desktop, terminal; servers reachable as onion services.
- **SX2** https://simplex.chat/privacy/ ("Updated November 1, 2026"). "registered at 20-22 Wenlock
  Road, London". Paraphrase: SimpleX Chat Ltd; preset servers delete a message on delivery or after
  21 days, files after 48 hours; users told to add Tor or a VPN to hide their address.
- **SX3** https://simplex.chat/blog/20240814-simplex-chat-vision-funding-v6-private-routing-new-user-experience.html
  (2024-08-14). "raised a $1.3 million pre-seed round led by Jack Dorsey". Paraphrase: private routing
  on by default from v6.0; Wefunder crowdfunding from 2026-08-20 (blog index, paraphrase only).
- **SX4** https://simplex.chat/blog/20260430-simplex-channels-v6-5-consortium-crowdfunding-freedom-of-speech.html
  (2026-04-30, updated 2026-08-20). "each channel uses multiple relays, so no single relay can block
  the channel". Paraphrase: channel relays can read channel content; a SimpleX Network Foundation to
  govern the protocols.
- **SX5** https://github.com/simplex-chat/simplex-chat/releases (v7.1.5, 25 Nov 2026). Paraphrase only.
- **SX6** https://simplex.chat/blog/20241014-simplex-network-v6-1-security-review-better-calls-user-experience.html
  (2024-10-14). "there are no critical issues". Paraphrase: Trail of Bits design review, July 2024;
  the first engagement was October 2022.
- **SX7** https://simplex.chat/blog/20261121-simplex-chat-security-audit-trail-of-bits-security-process.html
  (page dated 2026-11-24). "49 issues are marked as resolved and 12 as partially resolved." Paraphrase:
  a full audit of apps and servers, the post-quantum ratchet included.
- **SX8** https://raw.githubusercontent.com/simplex-chat/simplexmq/stable/protocol/overview-tjr.md
  ("Revision 4, 2026-03-09"). "A queue is a unidirectional, ordered sequence of fixed-size data packets
  (16,384 bytes each)." Paraphrase: separate send and receive ids per queue, nothing shared across
  connections; routers hold packets from seconds to days; in 2-hop routing the first router knows the
  sender's address, the second the recipient's.
- **SX9** https://raw.githubusercontent.com/simplex-chat/simplexmq/stable/protocol/security.md
  ("Revision 1, 2026-03-09"). "learn a sender's IP address, as long as Tor is not used." Paraphrase:
  the destination router learns when a queue's recipient is online; routers can link a user's queues
  by connection, address or timing, and can silently drop messages.
- **SX10** (same page, paraphrase only). Observers see volume and timing; a stolen decrypted database
  reads all history.
- **SX11** https://simplex.chat/blog/20240604-simplex-chat-v5.8-private-message-routing-chat-themes.html
  (2024-06-04). "we plan to continue supporting Tor and other overlay networks."
- **SX12** https://simplex.chat/docs/guide/privacy-security.html (no date). "Calls connect without the
  SOCKS proxy." Paraphrase: Orbot as SOCKS proxy, a "Use .onion hosts" setting, a Tor circuit per
  contact in beta.
- **SX13** https://raw.githubusercontent.com/simplex-chat/simplexmq/stable/protocol/push-notifications.md
  ("Version 3, 2025-01-24"). "the notifications are e2e encrypted between SimpleX Notification Router
  and the user's device." Paraphrase: the notification server learns the device token and per-queue
  counts; Apple learns the app is used; a periodic mode hides the counts at the cost of delay; Android
  uses its own background service.
- **SX14** https://simplex.chat/blog/20250114-simplex-network-large-groups-privacy-preserving-content-moderation.html
  (2025-01-14). "not more than 100 or so members". Paraphrase: the sender's client delivers to every
  member.
- **SX15** https://simplex.chat/docs/guide/making-connections.html (no date). "Unlike 1-time invitation
  links, these addresses can be used many times". Paraphrase: an intercepted link means a man in the
  middle; compare security codes.
- **SX16** https://simplex.chat/blog/20240314-simplex-chat-v5-6-quantum-resistance-signal-double-ratchet-algorithm.html
  (2024-03-14). "we used Streamlined NTRU Prime algorithm (specifically, strnup761)" (spelling as on
  the page). Paraphrase: chosen for no known patent claims and doubts about Kyber; two KEM agreements
  run in lock-step.
- **SX17** https://simplex.chat/blog/20240426-simplex-legally-binding-transparency-v5-7-better-user-experience.html
  (2024-04-26). "Quantum resistant encryption will now be enabled by default in all direct chats."
- **SX18** (as SX9, paraphrase only). Double Ratchet with X3DH on Curve448 plus sntrup761; AES-GCM,
  HKDF-SHA512; per-queue NaCl crypto_box; Ed25519 command signatures.
- **SX19** https://raw.githubusercontent.com/simplex-chat/simplexmq/stable/simplexmq.cabal (7.1.1.0).
  "AGPL-3.0-only". Paraphrase: Haskell.
- **SX20** https://raw.githubusercontent.com/simplex-chat/simplex-chat/stable/simplex-chat.cabal
  (7.1.5.0). "AGPL-3". Paraphrase: "only" or "or later" not stated.

### Session (SE)

- **SE1** https://getsession.org/blog/introducing-the-session-technology-foundation (2024-10-15). "From
  now on, Session will be stewarded by". Paraphrase: moved from the Oxen Privacy Tech Foundation in
  Australia, citing its regulatory climate.
- **SE2** https://session.foundation/ (footer 2025). "a Swiss foundation dedicated to promoting digital
  innovation and digital rights."
- **SE3** https://getsession.org/blog/the-future-of-session (2026-06-15). "had to pause Session
  development due to financial constraints".
- **SE4** https://github.com/session-foundation/session-desktop/releases (1.18.5, 19 Nov 2026).
  Paraphrase only.
- **SE5** https://arxiv.org/abs/2002.04609 (v1 2020-02-11, v3 2024-07-02). Paraphrase only: the
  whitepaper by Session's authors.
- **SE6** https://getsession.org/blog/session-code-audit (2021-04-29). Paraphrase only: Quarkslab
  audited the three apps; the one severe finding (Android TLS check) was fixed.
- **SE7** https://getsession.org/blog/a-response-to-recent-claims-about-sessions-security-architecture
  (2025-01-16). Paraphrase only: forward secrecy removed on purpose, to return in Protocol V2.
- **SE8** https://arxiv.org/html/2002.04609v3 (2024-07-02). "in one-on-one conversations PFS is not
  provided". Paraphrase: Ed25519 signature, sealed to an X25519-derived key; the Account ID is the
  X25519 key.
- **SE9** (same page, paraphrase only). Three-hop onion requests; the first node knows the client's
  address; the recipient's swarm sees the recipient's Account ID; a global passive adversary is out of
  scope.
- **SE10** (same page, paraphrase only). Swarms of 5 to 10 nodes; clients poll their swarm; nodes
  register by staking tokens.
- **SE11** https://getsession.org/faq (no date). "Neither Apple nor the STF can see the contents of
  your messages." Paraphrase: slow mode polls in the background; fast mode uses Google or Apple push,
  and a foundation server gets the Account ID and push token.
- **SE12** (same page, paraphrase only). About 14 days of messages retrievable; groups up to 100;
  calls peer to peer, exposing addresses; over 1,500 nodes.
- **SE13** https://getsession.org/blog/session-protocol-technical-information (2020-12-15). "Session
  will no longer have deniability and PFS". Paraphrase: dropped the Signal protocol to remove prekey
  bundles and multi-device errors.
- **SE14** https://getsession.org/blog/session-protocol-v2 (2025-12-01). "all messages are encrypted
  under the same LTK". Paraphrase: V2 announced with ML-KEM and rotating keys.
- **SE15** https://getsession.org/blog/session-protocol-v2-update (2026-10-13). "Each account will
  publish two keys, an ML-KEM-768 key and an X25519 key," Paraphrase: the X-Wing construction;
  forward secrecy and post-quantum one-to-one messages implemented in libsession (#90, April 2026);
  private keys shared between linked devices through encrypted device-group data, each device with its
  own identity, keys rotating about every 12 hours; an invite-only alpha considered, no release date;
  Session Router to become V2's transport. (Re-read by the author, who found that the December 2025
  post, SE14, was summarised by the helper as keeping private keys on each device; the October 2026
  update says otherwise and is taken as current.)
- **SE16** https://getsession.org/blog/smaller-nodes-stronger-encryption (2026-10-19). "Every session
  now uses fresh, temporary keys on both sides." Paraphrase: Session Router 1.1's handshake adds
  forward secrecy and ML-KEM-768; the apps do not use it yet.
- **SE17** https://docs.getsession.org/session-network/session-nodes/staking-and-collateralization (no
  date). "The current staking requirement for a full node is 25,000 SESH."
- **SE18** https://raw.githubusercontent.com/session-foundation/libsession-util/dev/LICENSE.
  Paraphrase only: the GNU GPL version 3 text, whose section 13 permits combining with an AGPLv3 work.
- **SE19** https://raw.githubusercontent.com/session-foundation/session-android/dev/README.md. "Licensed
  under the GPLv3". Paraphrase: copyright from Whisper Systems (2011) onward: a Signal fork.
- **SE20** https://raw.githubusercontent.com/session-foundation/session-desktop/dev/package.json.
  `"license": "GPL-3.0"`.

### Tox (TX)

- **TX1** https://tox.chat/ (no date). Paraphrase only: user-made, no corporate interests.
- **TX2** https://toktok.ltd/ (no date). Paraphrase only: TokTok maintains c-toxcore and its spec.
- **TX3** https://github.com/TokTok/c-toxcore (README, no date). "This is an experimental cryptographic
  network library." Paraphrase: never independently audited; C on libsodium.
- **TX4** https://github.com/TokTok/c-toxcore/releases (v0.2.25, 2026-11-15). Paraphrase only: recent
  releases dominated by memory-safety fixes.
- **TX5** https://github.com/TokTok/c-toxcore/security/advisories/GHSA-42vg-9mg3-399f (2026-06-03,
  High). "The most reliable outcome is a remote crash (denial of service)." Paraphrase: an
  unauthenticated stack overflow in the group-chat announce handler.
- **TX6** https://github.com/TokTok/c-toxcore/blob/master/toxcore/tox.h (header 2016-2026).
  "SPDX-License-Identifier: GPL-3.0-or-later".
- **TX7** https://github.com/TokTok/c-toxcore/blob/master/LICENSE (no date). Paraphrase only: the GPL
  version 3 text.
- **TX8** https://tox.chat/faq.html (no date). "Tox makes no attempt to cloak your IP address when
  communicating with friends," Paraphrase: Tor only as a user's own workaround.
- **TX9** https://toktok.ltd/spec.html (no date). "This session key is used so that the connection has
  perfect forward secrecy." Paraphrase: anonymity is a non-goal; an ephemeral DHT key; a three-hop
  onion layer keeps non-friends from finding a peer.
- **TX10** https://raw.githubusercontent.com/TokTok/c-toxcore/master/toxcore/tox.h (no date). Paraphrase
  only: public groups announced to the DHT, private groups by invite, signed shared group state.
- **TX11** https://wiki.tox.chat/users/offline_messaging (2021-03-29). "it still requires both clients
  to be online at the same time".
- **TX12** https://github.com/TokTok/c-toxcore/issues/426 (opened 2017-01-13, reopened 2026-03-03).
  "The issue is that this naive handshake is vulnerable to key-compromise impersonation".
- **TX13** https://github.com/TokTok/c-toxcore/pull/2946 (merged 2026-03-01). Paraphrase only: a Noise
  IK handshake; no post-quantum work mentioned.
- **TX14** https://tox.chat/clients.html (no date). Paraphrase only: qTox, Toxic, aTox; no iOS.
- **TX15** https://github.com/tox-rs/tox (no date). "Licensed under GPLv3+ with Apple app store
  exception".
- **TX16** https://crates.io/api/v1/crates/tox_core (0.1.1, 2020-12-27). Paraphrase only: dormant.

### Veilid (VE) and Katzenpost (KP)

- **VE1** https://veilid.com/ (footer 2026). "Veilid is an open source peer-to-peer app framework to
  build privacy for all." Paraphrase: Veilid Foundation Inc.; Rust with Flutter bindings; 0.5.8.
- **VE2** https://veilid.com/faq/ (no date). Paraphrase only: mobile-first; no production claim.
- **VE3** https://veilid.com/documentation/private-routing/ (no date). Paraphrase only: a sender's
  safety route joined to a receiver's private route, three hops by default.
- **VE4** https://veilid.com/documentation/cryptography/ (no date). "Encryption is XChaCha20-Poly1305."
  Paraphrase: classical; keys typed by cryptosystem for a later swap.
- **VE5** https://gitlab.com/veilid/veilid/-/blob/main/LICENSE (no date). Paraphrase only: MPL 2.0.
- **KP1** https://katzenpost.network/ (footer 2026). "Katzenpost is a free software mix network."
- **KP2** https://katzenpost.network/docs/threat_model/ (2026-05-13). "hybrid post quantum
  cryptographic constructions which in theory protect against active quantum adversaries".
  Paraphrase: Kyber768 with X25519 in Noise; Ed25519 with SPHINCS+ for the directory; several known
  attacks not yet defended.
- **KP3** https://raw.githubusercontent.com/katzenpost/katzenpost/main/README.md (no date).
  "Katzenpost is pre-alpha and has not been audited." Paraphrase: AGPL-3.0-only; EU and NLnet funded.
- **KP4** https://raw.githubusercontent.com/katzenpost/katzenpost/main/LICENSE. Paraphrase only: the
  AGPL version 3 text.
- **KP5** https://github.com/katzenpost/katzenpost/releases (v0.0.113, 25 Nov 2026). Paraphrase only.

## Recommendation for HumanityOS

**The design to follow:** Gosling's network shape (GO2), introduced through the relay instead of a
public onion, run on Arti in-process, carrying the existing sealed envelopes and signed by the
existing identity. Nothing about the message format changes: a DM sent directly is the same sealed
v2 envelope (v3 once forward secrecy lands), with the same padding buckets, that would otherwise be
deposited in the mailbox. The direct route changes only who carries it.

**The rungs, in order** (each lands with its words through `i18n-add.js`, its tests seen red first,
and the native-only gate so the relay build never compiles Arti):

0. **A dated licence finding for Arti, and a measured spike.** Arti 2.8 in-process on Windows and on
   the Android app: added binary size, build time, memory, time to bootstrap, time to publish one
   onion service and to connect to it, and the cost of 1, 10 and 50 endpoint services at once (Gosling
   wants one per contact, and nothing read here says what that costs in Arti). The spike settles
   whether per-contact endpoints are affordable or a shared endpoint with restricted discovery is
   needed.
1. **The desktop direct route.** Both people opt in per conversation. Opting in sends, as a sealed,
   signed note inside an ordinary DM over the relay, the address of a new endpoint onion made for that
   contact and the contact's restricted-discovery key; only that contact can find the descriptor
   (AR8, GO2). A connection is accepted only after both sides sign, with ML-DSA-65, both onion
   addresses and fresh nonces (Gosling's proof transcript, GO3, with our signature). A message that
   cannot go direct goes to the relay mailbox as today, and the conversation shows which route each
   message took. The words on screen say what the contact learns (when you are online), what the server
   no longer sees, and that Tor hides addresses from today's observers.
2. **Online-status controls.** Endpoints only while the app is open, by default; "appear offline"
   takes them down; an endpoint can be replaced at any time (a new address sent the same way); full
   vanguards on a machine that stays on for weeks (AR10); Arti's restricted discovery as the first
   defence against floods, with proof of work added when Arti's leaves `experimental` (AR4).
3. **My own devices and my own mailbox.** The forward-secrecy plan's "direct connection for own
   devices on the desktop" (its rung 5) can ride the same endpoints. A person's always-on home node
   (Host a node) becomes their own mailbox, reachable over its onion by their contacts: Briar
   Mailbox's idea (BR10) without a spare phone, and no third party at all.
4. **The phone.** No hosted onion service at first (BR1, CW7). While the app is open it connects
   outbound to contacts' desktop endpoints (Cwtch's "Start Offline" pattern, CW12); in the background
   it relies on the relay mailbox as today. Hosting while charging on Wi-Fi can come later as an
   opt-in, the same conditions the operator chose for downloading updates.
5. **Then the operator's other routes**: plain direct connections with the address warning (Tox
   shows what "your friend sees your address" means in practice, TX8) and local network or Bluetooth
   (Briar's transports, BR2).
6. **Later, on the relay route itself**: SimpleX's lesson that a mailbox need not know whose it is
   (SX8): per-contact queue ids instead of the recipient's key as the mailbox name, and the cover
   traffic already planned in [unpairable-dms.md](../../../design/unpairable-dms.md) route B.

**The website and iPhone testers get no Tor route** (a judgement: a web page cannot open the raw
connections Tor needs, and there is no iPhone app). That is a parity exception to write into the
design document and to say on screen where the choice appears, as the owner-change exception is.

**What stays out:** groups over Tor (the P2P groups plan, [p2p-groups.md](../../../design/p2p-groups.md),
owns group transport; Cwtch and Quiet show how hard offline group delivery is, CW13, QU2); Veilid and
Katzenpost as transports; any classical message protocol.

## Questions only the operator can answer

1. **When a direct message cannot reach the other person, should it fall back to the relay mailbox
   on its own?** Recommendation: **yes, by default**, with the route shown on each message, and a
   "direct only, never through a server" choice per conversation for people who want Ricochet's model
   (messages wait until both are online, RR4).
2. **Is telling a contact when you are online an acceptable price for the direct route?** Every onion
   design leaks it to whoever can reach your onion (BR15, CW12, GO2); the recommended design limits
   it to the one contact. Recommendation: **opt-in per contact, by both people**, with that sentence
   on the screen where it is turned on.
3. **Should the phone ever host an onion service?** Recommendation: **not in the first rungs**;
   later, an opt-in that runs only while charging on Wi-Fi. Briar named battery as a main reason it
   stopped development (BR1).
4. **Is "no Tor route on the website" acceptable**, said on screen there? Recommendation: yes.
5. **What is the route called on screen?** A suggestion for him to accept or change: "Direct
   (through Tor)", beside "Through the server" and, later, "Direct (shows your address)".

### The operator's answers (2026-11-29)

1. Fallback to the relay mailbox by default, with the route shown and a per-conversation "direct
   only" choice: "Yeah, let's do that."
2. Online status: "Yeah, let's make it opt-in." (per contact, by both people, said on the screen
   where it is turned on).
3. Phones: "Yeah, we can delay this. The only while charging on wi-fi makes sense."
4. No Tor route on the website, said on screen: "Yes."
5. The name "Direct (through Tor)": "Sounds fine." He then asked: "What about P2P? Wouldn't that be
   more direct than Tor?" Answered: a plain peer-to-peer connection (WebRTC, which the app already
   uses for calls and file transfers) is faster and more direct, but each side learns the other's
   network address, which is what the Tor route exists to hide. So it stays a separate, later
   choice, "Direct (shows your address)", for people who trust each other and want speed, never a
   default.

## What is still unknown, and what would settle it

- **What one onion service costs in Arti, and N of them.** Not stated anywhere read; settled by the
  spike (rung 0).
- **How many clients one restricted-discovery descriptor can list**, in case per-contact endpoints
  are too costly. Settled by the rend-spec's client-authorisation section or the spike.
- **When Arti's onion-service proof of work leaves `experimental`** (AR4). Settled by Arti's
  CHANGELOG, which a person can read (gitlab.torproject.org refused us).
- **Briar's exact primitives, GPL version and Mailbox design** (BR18, BR19). Settled by a person
  reading code.briarproject.org in a browser.
- **Cwtch's core licence** (CW21). Settled by the Go module's LICENSE file read in a browser.
- **What Quiet's storage service stores and sees** (QU7): no design document found.
- **Whether Session's V2 ships, and when** (SE15): no date given.

## Sources we could not reach

- **code.briarproject.org** (robots.txt answered 403): the Bramble specifications, the wiki FAQ and
  threat model, licence headers, the Mailbox README and API. The Briar project's GitHub mirrors were
  not read, as copies of a refused host.
- **gitlab.torproject.org** (robots.txt answered 403): Arti's CHANGELOG and `doc/OnionService.md`.
- **tpo.pages.torproject.net** (robots.txt redirected to a sign-in flow): Arti's older documentation.
- **opentech.fund** (robots.txt disallows ClaudeBot and anthropic-ai): the 2024 Briar audit PDF.
- **lib.rs** (robots.txt answered 403).
- **speek.network** (HTTP 525) and **speek.chat** (no DNS).
- **git.openprivacy.ca** deep file paths (404 to the reader) and **cwtch.im** (redirects to a
  not-found page): Cwtch's core licence.
- **Audit PDFs not opened:** Cure53's 2017 Briar report, Gosling's two Radically Open Security
  reports, Trail of Bits' SimpleX reports, Quarkslab's Session report; the projects' own summaries
  were used.
- **token.getsession.org** (not tried): Session's router rollout.

## robots.txt record (all read 2026-11-29)

| Host | ClaudeBot / Claude-User / anthropic-ai / `*` |
|---|---|
| arti.torproject.org, spec.torproject.org, briarproject.org, gosling.technology, docs.cwtch.im, git.openprivacy.ca, openprivacy.ca, ricochetrefresh.net, tryquiet.org, tox.chat, toktok.ltd, wiki.tox.chat, veilid.com, raw.githubusercontent.com | 404: no rules |
| blog.torproject.org | none named; `*` disallows `/javascript`, `/scss` |
| forum.torproject.org | none named; `*` disallows admin, search and RSS paths, not topics |
| lists.torproject.org | none named; `*` disallows accounts and admin paths; crawl delay 10 |
| crates.io | `*` with an empty Disallow: everything allowed |
| docs.rs | none named; `*` disallows `/releases` and `^`, `%5E`, `~` URLs |
| github.com | ClaudeBot and Claude-User named with the same disallows as `*` and a crawl delay of 1; `*` disallows `/*/tree/`, `/*/raw/`, commits and tags pages; only repository roots, `/blob/`, releases, wiki, issues and advisories were read |
| gitlab.com | none named; `/-/blob/` not disallowed |
| simplex.chat, getsession.org, docs.getsession.org, session.foundation, cwtch.im, katzenpost.network | `*` allows all (session.foundation disallows `/studio/`) |
| arxiv.org | none named; `/abs` and `/html` allowed; crawl delay 15 |
| cure53.de, www.nccgroup.com, blog.tox.chat, sourceforge.net | none named; `*` disallows only paths not read |
| blueprintforfreespeech.net | ClaudeBot and anthropic-ai grouped with `*`; no `Disallow: /` |
| opentech.fund | ClaudeBot and anthropic-ai: `Disallow: /` (not read) |
| gitlab.torproject.org, code.briarproject.org, lib.rs | 403: treated as refusing (not read) |
| tpo.pages.torproject.net | redirected to a sign-in flow (not read) |
| speek.network | HTTP 525 (not read) |
