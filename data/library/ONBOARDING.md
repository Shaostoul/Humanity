# Humanity: The Fuller Story

You've read [getting-started.md](/library#getting-started). This is the longer version, the
two layers, the Humanity Accord, and where the project actually stands today.

If you want to build or contribute rather than just use it, this is the wrong door,
go to **[docs/contributor/00-START-HERE.md](/library#00-start-here)** instead.
It has the real architecture, file map, and a "first day in this repo" walkthrough kept
current with the code (this document is not, by design, it is for users, not builders).

---

## What Is This Project?

**Humanity** is an open-source platform with two interconnected layers:

### Layer 1: HumanityOS (the real-world platform)

A communication and life-management system you actually own. Think Discord + Notion +
life-OS, but:
- No sign-up: your account is a cryptographic key that lives on your device
- No tracking, no ads, no central authority
- Federated, anyone can host a server; users keep their identity across all servers
- Free and open source (the code under the AGPL, the Library under CC BY-SA, the data CC0), no permission required to use, fork, or deploy

What's live right now (checked against the menu and the code 2026-12-21, the game's pages again 2026-12-26): chat rooms,
end-to-end encrypted direct messages, voice and video calls, streaming (Watch and Studio),
friends, organisations (members and roles; their decisions are being rebuilt after review
and are not in the app yet), tasks, the marketplace, files, the wallet, maps, notes, a
calendar, music, the Library with its how-tos, and the game (your character with its
skills and quests, your home, the Workshop where you make things, and the colony your home
stands in), on the desktop, the website, and an Android phone app that is
in testing. [Every Page of HumanityOS](/library#every-page) lists them all. See
**[docs/STATUS.md](https://github.com/Shaostoul/Humanity/blob/main/docs/STATUS.md)** for the full, currently-accurate feature inventory
and **[docs/ROADMAP.md](/library#roadmap)** for what's coming next; both are living
documents updated every release, unlike the snapshot below.

### Layer 2: The simulation (the game)

A free game teaching practical skills, homesteading, agriculture, building, health,
survival. The game uses the same data layer as the platform. Skills you develop in the
game reflect real-world capability. The game is how people learn to use the tools for
real. There is no switch between the two: the app's pages are your real life, always,
and the game is a place you walk into through Game, in the menu, with its own character, inventory
and crafting ([Two Realities](/library#two-realities)).

### The Humanity Accord

A living document of civilizational principles, non-negotiable ethical foundations that
all servers must adopt to earn verified status. Think of it as the constitution.
Everything in this project must conform to it. Read it at
**[docs/accord/humanity_accord.md](/library#humanity-accord)**.

---

## Why Does It Exist?

In 2017, Michael Boisson (Shaostoul) nearly died. That experience stripped away the
noise and left one clear answer: help people become capable of helping themselves.

Poverty is not just lack of money, it's lack of capability. People trapped in systems
they can't understand, knowledge they can't access, skills they never learned. The
solution is education, tools, and community built at civilizational scale.

Everything here is free and open source. This belongs to everyone, present and future.

---

## The State of the Project

The platform is **live and open to use**, though not yet in daily community use, at
[united-humanity.us](https://united-humanity.us). It ships new releases continuously
(hundreds shipped since early 2026), so any specific feature count or file layout
written here would be stale within days. For a snapshot that stays accurate, read:

- **[docs/STATUS.md](https://github.com/Shaostoul/Humanity/blob/main/docs/STATUS.md)**, what's built, partial, or planned, feature by feature
- **[docs/ROADMAP.md](/library#roadmap)**, the public strategic roadmap
- **[docs/PAGES.md](https://github.com/Shaostoul/Humanity/blob/main/docs/PAGES.md)**, every page in the app (native + web) with its purpose

What's solid and working: chat, DMs, voice/video, streaming, the full communication
layer; post-quantum cryptographic identity and end-to-end encryption; federation
(server discovery, trust tiers, and rooms shared between linked servers, live between
united-humanity.us and public.guide since 2026-10-22);
construction/home-building; farming and skills; inventory and marketplace.

What's actively being built: check the top of **[docs/PRIORITIES.md](https://github.com/Shaostoul/Humanity/blob/main/docs/PRIORITIES.md)**,
that is the single ranked source for "what's happening right now."

---

## The Identity System

Understanding this unlocks the whole platform.

Every user's chat identity is a **Dilithium3 / ML-DSA-65 keypair** (FIPS 204,
post-quantum), derived deterministically from a BIP39 24-word recovery phrase generated on
first use:
- **Private key**, stays on your device (it moves only when you link another device of your own)
- **Public key**, your identity; also your "user ID" (a Dilithium3 hex string; the app shows the shorter `did:hum:...` form for display)

Every message is signed with the private key. The server verifies the signature before
accepting the message. This means no sign-up and no stored passwords, the server cannot
impersonate you, and you own your identity completely.

For encrypted DMs, a **Kyber768 / ML-KEM-768 keypair** (FIPS 203, post-quantum) handles
key exchange, deriving an AES-256-GCM key so the server never sees DM content; the
sender's name is sealed inside the message too ("sealed sender").

This is a summary. The canonical, always-current crypto inventory (with exact algorithm
names, file locations, and activation status) is
**[the cryptography table](https://github.com/Shaostoul/Humanity/blob/main/docs/reference/cryptography.md)**: read that before quoting any
algorithm in your own writing.

---

## The Accord (Read Before Proposing Changes)

The [Humanity Accord](/library#humanity-accord) defines what this project must
never do. It's short. Read it.

Non-negotiable prohibitions include anything involving sexual violence, child
exploitation, slavery, political coercion, and a handful of others. Every server that
joins the network must adopt it to reach verified status.

The Accord isn't ideology, it's a minimal floor that allows people from radically
different backgrounds to cooperate.

---

## Want to Help Build It?

Good work speaks for itself. Start at
**[docs/contributor/00-START-HERE.md](/library#00-start-here)**, it has the
real, currently-maintained architecture map, module layout, and a first safe task to
try. This document intentionally stops here, anything more technical belongs there, not
in the user-facing folder.

---

## Getting Help

- **Chat**, [united-humanity.us/chat](https://united-humanity.us/chat), real-time, best for quick questions
- **Discord**, [discord.gg/9XxmmeQnWC](https://discord.gg/9XxmmeQnWC), longer-form discussion and voice chat
- **GitHub Issues**, for bugs and feature proposals: [github.com/Shaostoul/Humanity](https://github.com/Shaostoul/Humanity)

Don't overthink it. Show up, ask questions, start somewhere small.
