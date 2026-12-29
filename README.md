# HumanityOS

**Own your tools. Own your life. Own your future.**

A free app where people chat, plan, trade, and build together. No sign-up, no owner, no ads, free and open source. The infrastructure for cooperation, made for everyone.

🌐 **[united-humanity.us](https://united-humanity.us)** &nbsp; · &nbsp; 💬 **[Chat](https://united-humanity.us/chat)** &nbsp; · &nbsp; 📥 **[Download](https://united-humanity.us/download)** &nbsp; · &nbsp; 💜 **[Discord](https://discord.gg/9XxmmeQnWC)**

**The whole project on one page:** [docs/OVERVIEW.md](docs/OVERVIEW.md)

---

## 💡 What you can do today

| | What | How it helps |
|---|---|---|
| 💬 | **Talk to anyone, privately** | Text, voice, video calls. Direct messages are locked end-to-end with post-quantum math - only the people in the conversation can read them, not even the server. Threads, search, reactions, screen share. |
| 📋 | **Organize anything** | Kanban boards, calendars, notes (on the website with optional per-note passphrase encryption), skill tracking. Run a team, a club, or your whole life from one place. |
| 🛒 | **Buy, sell, and trade** | Built-in marketplace with signed listings, reviews, and seller ratings. The platform introduces buyers and sellers and never touches the money, so no operator can freeze your sale. A separate multi-layer trust score (identity, vouching, activity, no surveillance) is computed for every identity, with every input published so nobody has to trust a black box. You look it up on the Identity page today; escrowed payment for real goods and trust badges inside listings are next. |
| 🆔 | **Prove who you are** | Schools, employers, and communities can issue Verifiable Credentials over the open API. Signed, revocable, auditable by anyone. (Choosing exactly what to disclose - selective disclosure - is in development.) |
| 🗳️ | **Help decide things** | Local server proposals or civilization-wide votes. Vote weight comes from your reputation, capped so no single person can dominate. |
| 🌱 | **Play and learn survival** | A full 3D homestead: farm real crops, cook, craft, fight, and build a multi-deck ship under a night sky of real stars. |

Add the desktop app and the 3D world runs fully offline with local saves. The collaboration tools (chat, market, tasks, voting) are server-backed by design and pick back up when you reconnect.

It is written in English. AI has translated nearly all of the app into Simplified Chinese and Spanish, and what somebody new meets first into Bengali, Filipino, Hindi, Ilocano, Indonesian and Portuguese; [a correction from someone who speaks the language is welcome](docs/user/creating/translations.md).

---

## 🛡️ Three things that make HumanityOS different

### 1. Your identity is yours, forever

The first time you open HumanityOS, your phone or computer creates a **post-quantum cryptographic key** - math so strong it will still be secure when quantum computers arrive. No sign-up, and no password stored on any server. Your 24-word recovery phrase restores your identity on any device, and with it everything the server holds. Your private message history is deliberately **not** on the server: it lives encrypted on your own device, and undelivered mail expires after 30 days. That is exactly what makes the relay unable to read or hand over your conversations, and it also means your device holds the only copy of that history. Lost your device and your phrase too? A few friends you chose earlier can each send back a piece of it, after checking that it is really you; no single piece is any use alone, and the server cannot read them (Settings > Account in the app, and /recovery on the website).

### 2. Nobody can deplatform you

There's no lock-in to a central server. Anyone can run a copy. **Your identity works on any server you join**, your credentials follow you, your messages and contacts come with you. If one server goes down, you keep going. Server-to-server federation is live between united-humanity.us and public.guide, and fail-closed - a network with no center can't be shut down from one.

### 3. Free and open source, and it stays that way

Copy it, fork it, sell it, teach from it. The code is under the [GNU AGPL 3.0 or later](LICENSE): anyone who shares a changed version, or runs one as a server for other people, shares its source too, so nobody can take HumanityOS private. The Library and the docs are under [CC BY-SA 4.0](docs/LICENSE) (credit us, share alike), which lets them take in other share-alike knowledge such as Wikipedia. The game data is public domain ([CC0 1.0](data/LICENSE)), and so is the Humanity Accord. Which folder is under which licence: [LICENSING.md](LICENSING.md). Everything released before 14 November 2026 was CC0 and stays public domain. A few real-world datasets we ship keep their own open terms and travel with the bundle: the OpenStreetMap map regions are ODbL 1.0 and ask for credit on any map drawn from them, the Gaia star catalogue is CC-BY-SA-IGO 3.0, and some planetary textures are CC-BY 4.0. Every one is listed with its obligation in [LICENSES.md](LICENSES.md). Built by volunteers, owned by humanity.

---

## ✅ What's working right now

<table>
<tr>
<td valign="top" width="33%">

### Communication
- Text, voice, video chat
- End-to-end encrypted DMs
- Threaded replies & reactions
- Screen share & PiP video
- Pinned messages, mentions
- Group conversations
- Voice channels (always-on)
- File and image sharing
- Push notifications

</td>
<td valign="top" width="33%">

### Organize your life
- Kanban project boards
- Calendar & event planning
- Notes (per-note encryption on the website)
- Skills & XP tracking
- Inventory tracker
- Maps (real + simulation)
- Marketplace listings
- Reviews & seller ratings
- Civilization dashboard

</td>
<td valign="top" width="33%">

### Trust & governance
- DID identity (`did:hum:`)
- Verifiable Credentials (API)
- Multi-layer trust score
- Vouching (API; UI coming)
- Local + civilization voting
- AI-as-citizen rules
- Server federation (live between two servers, fail-closed)
- Anti-Sybil math built in

</td>
</tr>
</table>

### The 3D world (desktop app)
Farming, cooking, crafting, combat, quests, skills and XP, the ship's stores (take what you need, give back what you do not; there is no money in the game), livestock, weather, procedural planets, and a buildable multi-deck ship - all playable solo today with local saves. Shared-world co-presence over the relay is wired in, but has not had its first two-player live test yet.

### What's still cooking
- The phone app: an early Android app ships with every release (pages and chat, no 3D world yet); an iPhone app is not built, and the website works on phones today
- Multiplayer: shared-world co-presence is wired in and waits for its first two-player live test ([game modes](docs/design/game-modes.md), section 3)
- One-click vouching and credential-issuing UI (the signed-object plumbing is live)
- Mesh radio support for off-grid use
- Real Solana transaction signing in the desktop app

---

## 🚀 Get started

<table>
<tr>
<td valign="top" width="33%">

### 👋 Just try it
1. Visit **[united-humanity.us/chat](https://united-humanity.us/chat)**
2. Pick a display name
3. Say hi in `#global`
4. **[Start here](https://united-humanity.us/#start)**: say what brought you, and get the first useful thing for it

No sign-up. No email. No credit card.

</td>
<td valign="top" width="33%">

### 💻 Desktop app
1. Visit **[united-humanity.us/download](https://united-humanity.us/download)**
2. Pick your platform (Win/Mac/Linux)
3. Run the binary
4. Same identity as the web

Works **fully offline**. Native 3D world bundled.

</td>
<td valign="top" width="33%">

### 🏠 Run your own server
1. Download the server build for your machine from [Releases](https://github.com/Shaostoul/Humanity/releases/latest): `HumanityOS-relay-linux-x64` (x86-64) or `HumanityOS-relay-linux-arm64` (arm64: a Raspberry Pi on a 64-bit OS, an Arm server)
2. `chmod +x HumanityOS-relay-linux-*`
3. `./HumanityOS-relay-linux-* --headless`
4. nginx + systemd in front

No compiler, no Docker, no graphics card: 512 MB of memory is enough. Under 10 minutes from download to live. Building from source instead adds roughly 7 minutes of compile time. **[Full guide →](docs/admin/SELF-HOSTING.md)**

</td>
</tr>
</table>

---

## 🔐 Security & privacy

| | |
|---|---|
| **Identity signing** | ML-DSA-65 (Dilithium3) - post-quantum, FIPS 204 |
| **Key exchange** | ML-KEM-768 (Kyber768) - post-quantum, FIPS 203 |
| **Symmetric encryption** | AES-256-GCM |
| **Password KDF** | PBKDF2-SHA-256 (600,000 iterations) for client vaults; Argon2id (memory-hard) for server-stored secrets |
| **Hashing** | BLAKE3 - fast and quantum-resistant |
| **Transport** | WebSocket over TLS 1.2+, HSTS, CSP + full security-header set |
| **Storage** | Encrypted vaults - server stores only ciphertext |
| **Logs** | No analytics, no tracking pixels. The relay database has no IP column at all. The web server in front keeps access logs for about 3 days so it can ban abusers, and the relay writes an IP into its own log only when a rate limit trips. For no IP at all, reach the server over the Tor onion service. |
| **Privilege** | Non-root systemd service with hardened sandboxing |
| **Audit** | Ongoing cadence → [SECURITY-CADENCE.md](docs/SECURITY-CADENCE.md) (initial Feb 2026 audit archived at [docs/history/SECURITY_AUDIT_2026-02-12.md](docs/history/SECURITY_AUDIT_2026-02-12.md)) |

Solana wallet support is **optional** and decoupled from your identity. Using HumanityOS doesn't require any blockchain. If you opt in, the wallet is the Ed25519 keypair derived from your same 24-word recovery phrase (your post-quantum chat identity is a separate Dilithium3 key).

---

## 🤖 Transparent AI development

This project is built in the open by a two-person team: one human (Shaostoul) and one AI (Claude), working together daily. When workload calls for it, the AI dispatches short-lived helper agents for parallel tasks -- every one of them coordinated and reviewed through:

- **[Agent registry](data/coordination/agent_registry.ron)** - who owns what; rules for claiming a scope
- **[Orchestrator state](data/coordination/orchestrator_state.json)** - running session journal that survives across chat sessions
- **[Orchestrator handbook](docs/ai/orchestrator.md)** - how it all fits together: how helper agents are dispatched, reviewed by a critic, and merged

Every AI decision is documented. AI agents are **first-class citizens** with the same rules as humans (no extra authority), mandatory transparency, and humans always retain the right to refuse AI interaction.

→ Every line of AI work is visible in the [git history](https://github.com/Shaostoul/Humanity/commits/main).
→ The same history lives on our own server too: [git.united-humanity.us](https://git.united-humanity.us/shaostoul/Humanity), a mirror that copies every change from GitHub by itself, so the code does not depend on any one company.

---

## 🧠 How it works under the hood

<details>
<summary><strong>Click to expand technical details</strong></summary>

### Stack

| Layer | Technology |
|---|---|
| Server (relay) | Rust · axum · tokio · SQLite (WAL mode, Litestream-replicable) |
| Native client | Rust · wgpu · egui · hecs ECS · rapier3d physics · kira audio |
| Web client | Plain HTML/JS/CSS - **no build step** |
| Identity | ML-DSA-65 (Dilithium3) post-quantum signatures |
| Key exchange | ML-KEM-768 (Kyber768) post-quantum KEM |
| Object format | Canonical CBOR + BLAKE3 + signed substrate |
| Federation | WebSocket multi-hop gossip with cycle-breaking via dedup |
| Web realtime | WebSocket + WebRTC for voice/video/data channels |
| Hosting | nginx + systemd; continuous backup built into the relay (every change within seconds, sealed, to a folder, an S3-compatible bucket or another HumanityOS server - see [docs/admin/continuous-backup.md](docs/admin/continuous-backup.md)) |

### Layout

One Cargo workspace compiles into one program, `HumanityOS.exe`: the root package and the crates
cut out of it since the 2026-11-01 crate split (the root `Cargo.toml`'s `[workspace] members` is
the list; checked 2026-12-11). Each crate has a one-page card in
[docs/crates/](docs/crates/README.md); the whole picture is
[docs/contributor/02-ARCHITECTURE.md](docs/contributor/02-ARCHITECTURE.md), and every source file
has a line in [docs/ai/code-map.md](docs/ai/code-map.md).

```
Humanity/
├── Cargo.toml               ← The workspace: the root package and its member crates
├── src/                     ← The root package, humanity-engine: the app, the server mode and the binary. Feature flags: native, relay, wasm
│   ├── main.rs              ← --headless for the server alone, default for the desktop app
│   ├── lib.rs               ← Engine start-up and the frame's dispatcher
│   ├── engine/              ← The frame: the main loop's stages, world loading, the dev IPC
│   ├── relay/               ← The server (axum WebSocket + REST API + SQLite)
│   │   ├── storage/         ← SQLite storage, a module per domain (about 90 files)
│   │   ├── handlers/        ← Federation, message routing, announcements, game state
│   │   └── api.rs + api_v2_*.rs ← REST endpoints (DID, credentials, governance, ...)
│   ├── gui/                 ← The desktop app's egui pages (gui/pages/) and shared widgets (gui/widgets/)
│   ├── renderer/            ← wgpu: everything that uploads and draws
│   └── net/                 ← The app's side of the network: the server connection, DMs, calls
├── crates/
│   ├── humanity-core/       ← The bottom of the stack: storage paths, ECS (hecs), audio (kira), physics (rapier3d), input
│   ├── humanity-protocol/   ← What the app and the server agree on byte for byte: post-quantum crypto, signed objects
│   ├── humanity-ship/       ← The home and the ship as places a person stands in
│   ├── humanity-terrain/    ← Planets as shapes and numbers
│   ├── humanity-systems/    ← The simulation: farming, crafting, combat, economy, skills, quests, ...
│   ├── humanity-music/      ← The game's own music, composed live
│   ├── humanity-animation/  ← Character animation
│   ├── humanity-ai-protocol/ ← The messages the app and its optional AI engine exchange
│   ├── humanity-dm/         ← Direct messages with forward secrecy
│   └── humanity-ai-engine/  ← The optional AI engine: a separate program with its own workspace, never part of the app
├── vendor/                  ← Patched copies of a few dependencies (vendor/README.md)
├── web/                     ← Plain JS/HTML/CSS site (served by nginx)
│   ├── chat/                ← Chat client modules
│   ├── pages/               ← Standalone pages (listed in docs/PAGES.md)
│   └── shared/              ← shell.js, theme.css, pq-identity.js bridge
├── data/                    ← The game data, shipped beside the exe (CSV, TOML, RON, JSON; mods are edits here)
│   ├── chemistry/           ← 483 elements, compounds, alloys, gases, toxins
│   ├── i18n/                ← Every word a person reads, by key (en.json and the other languages)
│   ├── gui/theme.ron        ← The one theme source, for the app and the website
│   └── coordination/        ← Multi-AI agent registry + session state
├── schemas/                 ← TOML schema definitions for the data files
├── assets/                  ← Shaders, models, icons, textures, audio
├── scripts/                 ← Dev tools, checks and test rigs (mostly Node), run through the Justfile
├── tests/                   ← Integration tests and the standalone lints
└── docs/                    ← All design documents and operations guides
```

### Architecture documents to read

Every design document, one per system, is listed by subsystem in **[docs/design/README.md](docs/design/README.md)**.
To mod the game with a text editor, start at [docs/user/creating/modding-basics.md](docs/user/creating/modding-basics.md).

- **[Storage architecture](docs/design/storage-architecture.md)** - 3-layer model (server / web / native), authority via signed objects, scaling story, P2P paths
- **[Identity](docs/design/identity.md)** - DID resolution, recovery, signed profile replication
- **[UI system](docs/design/ui-system.md)** - Theme tokens, universal Button widget, design tokens
- **[Federation](docs/network/server_federation.md)** - Federation protocol, signed-object gossip, peer trust
- **[Humanity Accord](docs/accord/humanity_accord.md)** - Voluntary constitution every server may adopt
- **[Continuous backup](docs/admin/continuous-backup.md)** - Disaster recovery for self-hosters: about a minute of data at most, restorable to any moment in the history kept

### Tests

```bash
just test-lib
# every workspace member's library tests in one build (the app and its nine crates); on Windows
# it links them in a way Windows accepts, where a bare `cargo test --lib` fails
just verify-relay
# the server's battery: the relay feature set, with the crates it compiles
just verify
# before pushing Rust: both feature sets with warnings counted, the lib tests and the lints
```

Which check fits which change: [docs/contributor/dev-loop.md](docs/contributor/dev-loop.md).

</details>

---

## 🌍 Federated server registry

The Humanity Accord is a voluntary set of principles every server may adopt. Servers that publicly adopt it earn the highest trust tier in federation. Reach out to [@Shaostoul](https://x.com/Shaostoul) to register.

→ [Read the Accord](docs/accord/humanity_accord.md)

---

## 🧭 The standard we hold ourselves to

Society, business, government, our whole civilization: this is what we have to be to live our best lives. One for every letter, so it is easy to remember and hard to weasel out of.

**A**ltruistic · **B**enevolent · **C**ompassionate · **D**iligent · **E**mpathetic · **F**rugal · **G**enerous · **H**umble · **I**ntelligent · **J**ust · **K**ind · **L**oving · **M**indful · **N**oble · **O**bservant · **P**ersevering · **Q**uixotic · **R**ighteous · **S**incere · **T**ruthful · **U**nited · **V**aliant · **W**holesome · **X**enial · **Y**ielding · **Z**ealous

*Xenial* means welcoming to strangers. *Yielding* means giving way when you are wrong. *Quixotic* means chasing something most people call impossible, on purpose. Ending poverty is exactly that, so it stays.

Anything less is a path toward pain, suffering, despair, and eventually extinction. Becoming a peaceful, harmonious, united Humanity is how we survive both the disasters outside our control and the tools we are building.

→ [The full mission](https://united-humanity.us/mission)

---

## 🤝 Get involved

| | |
|---|---|
| 💬 **Show up** | [united-humanity.us/chat](https://united-humanity.us/chat) - no sign-up needed |
| 💜 **Discord** | [discord.gg/9XxmmeQnWC](https://discord.gg/9XxmmeQnWC) |
| 𝕏 **HumanityOS on X** | [@FOSSHumanityOS](https://x.com/FOSSHumanityOS) |
| 👥 **X group** | [Ask to join](https://x.com/i/chat/group_join/g2135092216540651589/W5IO65NIZ5) - somebody lets each person in |
| 🐛 **Report bugs** | [united-humanity.us/bugs](https://united-humanity.us/bugs) or open a GitHub issue |
| 📖 **Contributing** | [CONTRIBUTING.md](CONTRIBUTING.md) - start here if you want to write code |
| 💸 **Donate** | To the maintainer directly on [Patreon](https://www.patreon.com/Shaostoul): he receives it personally, so it is not tax-deductible. More ways: [united-humanity.us/donate](https://united-humanity.us/donate) |

**We need writers, designers, developers, educators, translators, testers - and just anyone who cares.** Show up in chat and ask what needs doing.

---

## 🔗 Find Michael (project lead)

🎥 [YouTube](https://youtube.com/@Shaostoul) · 📺 [Twitch](https://twitch.tv/Shaostoul) · 𝕏 [X / Twitter](https://x.com/Shaostoul) · 🎮 [Steam](https://steamcommunity.com/id/Shaostoul)

---

## 📜 License

Copyright 2026 Shaostoul and the HumanityOS contributors. **Code:** [GNU AGPL 3.0 or later](LICENSE). **Library and docs:** [CC BY-SA 4.0](docs/LICENSE). **Data and the Humanity Accord:** [CC0 1.0](data/LICENSE), public domain. The folder-by-folder map is [LICENSING.md](LICENSING.md); the name "HumanityOS" has its own short policy, [docs/legal/trademark-policy.md](docs/legal/trademark-policy.md): fork freely, under your own name.

---

<sub>Built since 2019 (originally Project Universe). 7 years of work, hundreds of features, all free, all yours.</sub>
