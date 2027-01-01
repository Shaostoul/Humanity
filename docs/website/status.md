---
layout: default
title: Status
---

# Project Status

**Last updated:** 16 December 2026 (version 0.1589). Checked against the code and the project's
own STATUS, ROADMAP and PRIORITIES documents that day.

This page is a short summary. It goes out of date between updates, so the full, build-by-build
inventory is the project's [STATUS](https://github.com/Shaostoul/Humanity/blob/main/docs/STATUS.md)
document, and what is being worked on right now is the top of
[PRIORITIES](https://github.com/Shaostoul/Humanity/blob/main/docs/PRIORITIES.md).

---

## Where it stands

The platform is **live and open to use** at [united-humanity.us](https://united-humanity.us), but
not yet in daily community use: it is still being built and checked before people are invited in
numbers. It is one program, HumanityOS, written in Rust: a desktop app for Windows, macOS and
Linux, the same thing as a website, and an Android phone app that is in testing. New versions come
out about once or twice a day.

---

## What's built

### Talking to people
- Chat rooms, shared between linked servers (live between united-humanity.us and public.guide
  since October 2026)
- End-to-end encrypted direct messages: the server cannot read them, and since August 2026 it does
  not store who sent them ("sealed sender")
- Private group chats, end-to-end encrypted
- Voice and video calls, with screen sharing; streaming (Watch and Studio)
- Friends, kept as passes the two people hold themselves rather than a list on a server
- Blocking and reporting

### Tools for real life
- Organisations (members and roles; their decisions are being rebuilt after review)
- Tasks, the marketplace, files, the wallet, maps, notes, a calendar and music
- The Library: guides and how-tos inside the app and on the website

### The game
- A 3D world you walk into from the Game page: your home aboard the fleet's ship, characters with full
  human bodies, quests, inventory and crafting
- Farming, construction and home-building, with the home's power, air and garden simulated
- A true-scale Earth with real elevation, weather, oceans and atmosphere

### Identity and security
- No sign-up and no passwords stored on any server: your account is a post-quantum key on your own
  device, backed up by a 24-word recovery phrase
- The algorithms used are listed, with where each is used, in the project's
  [cryptography table](https://github.com/Shaostoul/Humanity/blob/main/docs/reference/cryptography.md)
- Servers link to each other (federation); your signed profile travels between them

### Documentation
- The Humanity Accord (the project's principles)
- Design documents for every system, guides for people who use it, run a server, make mods or
  contribute code

---

## What's next

The public, continuously updated plan is the project's
[ROADMAP](https://github.com/Shaostoul/Humanity/blob/main/docs/ROADMAP.md).

---

## How to help

This is an open project. Contributions are welcome at every level:

- **Developers**: Rust and JavaScript
- **Writers**: clearer documents and guides
- **Designers**: interface design, concept art, 3D models
- **Testers**: use the platform and report bugs
- **Translators**: make it readable worldwide

→ [Get Involved](/Humanity/get-involved)

---

*The future is constructed by those who show up.*
