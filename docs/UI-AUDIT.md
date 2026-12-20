# UI Surface Audit — punch list (2026-07-13)

Multi-agent sweep of every native (egui) + web UI surface (~109: 32 native pages,
24 native modals, 32 web pages, 21 web-chat modals). Verdict: **~92 production-grade**;
the real work is (1) rescuing built-but-unrouted surfaces, (2) fixing surfaces that
*look* done but are stubs/dead-routed, (3) collapsing duplicate profile/identity
editors before they drift, (4) small aesthetic cleanup in the security-critical
web-chat identity/seed modals. Dev/debug tooling (Files/Bugs/Testing/Dev/Ops/agents/
admin, F1-F4 overlays) is PERMANENT — orphaned dev pages get an in-app entry point,
never deletion.

Work top-to-bottom. Check items as they ship.

## 1. Mechanical quick wins
- [x] **Malformed CSS in web-chat identity/seed/backup modals** (`chat-profile.js`): `1var(--…)` and `var(--x)var(--y)` (no space) silently dropped by the browser → cramped security modals. Fixed 2026-07-13 (v0.844.1).
- [x] **Voice-modal View-profile wrong-arg bug** (`chat-voice-modal.js:255`): `requestViewProfile(key)` → `requestViewProfile(name, key)`. Fixed 2026-07-13.
- [ ] **Passphrase-import modal fully hardcoded hex** (`chat-ui.js:696` `showPassphraseModal`): only chat modal never tokenized; swap literals for `var(--bg-secondary/--border/--text-muted/--danger/--radius)`.

## 2. Delete confirmed dead code (matches 2026-07-05 orphan-deletion precedent)
- [x] Native **Create Channel modal** (`chat.rs` `draw_create_channel_modal` + `show_create_channel_modal` + dispatch): `show_create_channel_modal` never set true since v0.187; channel creation lives in Server Settings. **Deleted v0.848.0** (fn + dispatch + the 3 now-unused GuiState fields: show_create_channel_modal / new_channel_name / new_channel_description).
- [x] Web **Key-Rotation modal** (`crypto.js` `openKeyRotationModal`/`doKeyRotation`): no caller + targets a relay route DELETED in Inc5b (v0.265) + replaces local key regardless of server ack (desync risk). **Deleted v0.845.2** — removed the whole cluster (openKeyRotationModal / doKeyRotation / _sendRotationToRelay / _storeRotatedIdentity, crypto.js tail) + the stale chat-profile.js doc block. Traced zero live callers first. In-app key replacement lives in the native Settings "Replace Identity" flow.

## 3. Wire surfaces that look done but are stubs
- [ ] *(2026-12-20: the Identity page is gone; its look-up works since BUG-435 and is People's Look someone up, 2026-12-19. What stays deferred below is the Recovery page.)* **DEFERRED — needs backend.** Native **Identity page** (`identity.rs`) + **Recovery page** (`recovery.rs`): the `*_pending` flags are never consumed AND the cards document `GET /api/v2/did|trust|credentials|ai-status|recovery/...` endpoints that **do not exist on the relay yet**. These are preview pages for the unbuilt v2 DID/trust/VC subsystem; wiring them means building that backend, not consuming a flag. Revisit when the v2 endpoints land.
- [x] Native **chat "Mute Server" action** (`chat.rs`): the audit mis-scoped this as a moderation action — it's a *notification* mute in the server cog menu. Native has no notification/desktop-alert system and no server-level unread aggregation, so there was nothing to mute. **Removed the dead button v0.848.0** (like Watch Stream); re-add wired when native notifications exist.
- [x] Native **User-Profile "Watch Stream" button** (`chat.rs`): empty handler. **Removed v0.845.0** — the native roster carries no per-user stream URL and there's no native stream viewer, so it was a false affordance; the "Live" status dot already signals streaming. Re-add when an in-app viewer exists.
- [ ] Verify **BugReport submit** (`bugs.rs`): confirm reports persist to the relay, not just an in-session Vec.

## 4. Rescue orphaned, fully-built surfaces
- [x] Native **Civilization page**: live-relay community dashboard, which the Humanity tab did NOT route to. **Done 2026-12-17**: the Mission Dashboard became its own Mission page (`mission.rs`), whose "Where we stand" draws the full live numbers; the Civilization page's module was folded in and deleted.
- [x] Native **Notes** + **Calendar** (`notes.rs`, `calendar.rs`): full working apps that were reachable only via quest links / boot-page. **Rescued v0.848.0** into the Platform fold's `section_nav` (`platform.rs`) — Platform now lists Recovery / Tools / Calculator / Notes / Calendar / Files / Bugs / Testing / Dev / Browser. Snapshot `platform_notes`.
- [x] Web **admin.html** + **agents.html**: wired dev dashboards, were URL-only. **Fixed 2026-07-14** - both now have in-app entry points: a "Dev Dashboards" panel near the top of `ops.html` (cards for Admin, AI Agents, Dev, Bug Reports, Files) plus entries in the existing "Tools, system and dev" drawer group in `shell.js` (that drawer is the overflow menu on desktop too, so it is a real click path, not mobile-only). Dev tooling stays; it just got a GUI-first route.
- [x] Web-chat **Recovery-phrase reveal + Encrypted-backup**: were reachable ONLY from onboarding step-4, while onboarding promised they were "always available". **Fixed 2026-07-14 (v0.852.1)** - a discoverable always-available entry point now opens the EXISTING modals (no new key handling), and the onboarding copy matches reality. Security-critical flow, so reuse-only.

## 5. Collapse duplicate profile/identity editors (drift risk)
- [ ] Native standalone **Profile page** (`profile.rs`) vs the **Real "Profile" tab** (`real.rs`): diverge (standalone keeps a Streaming section). Repoint `server_settings.rs:238` "Open Profile" + onboarding `/profile` links at `GuiPage::Real`, retire standalone (keep `draw_section_content`).
- [ ] Web **Edit-Profile modal** (`chat-profile.js`) vs standalone **/profile page** (`profile.html`): sidebar link opens the page, `/profile` command opens the modal. Pick one canonical editor.
- [ ] Web **Restore-Identity-file modal** vs **Restore-from-Seed modal**: fold file-restore into the seed modal's encrypted-file tab; share the 24-word validation with Login Seed Recovery (`chat-ui.js:756`).
- [x] Native **User-Profile modal** (`chat.rs draw_user_modal`): the one chat modal hand-rolling its own `egui::Window` (no backdrop, no click-outside, ~14 hardcoded colors). **Ported to `widgets::dialog` v0.845.0** — themed backdrop + click-outside-to-close + title bar, avatar badge with hued ring, tokenized `widgets::Button` variants throughout (Send DM primary / Call + Follow columns / Moderation / Admin), a shared `send_mod_action` helper (was 6× copy-pasted JSON), and a snapshot test (`snapshot_user_profile_modal`). Zero hardcoded `Color32` literals remain. **(The modal the operator asked to improve — doubled as merge + polish.)**

## 6. Placeholder / parity gaps
- [x] Web **crafting.html**: was a bare "Coming soon" box on a PRIMARY nav tab. **Built a real read-only recipe browser v0.848.1** — searchable + category-filterable over all 362 recipes (name, inputs→outputs, station/skill/time), data-driven from `data/recipes.csv` via a generated `data/recipes.json` (`scripts/gen-recipes-json.js`, since sync-web only deploys `*.json`). Fully tokenized + accessible (aria-label search, role=group + aria-pressed chips, aria-live count, focus-visible). Verified live (362 cards, search/filter work).
- [x] Web **civilization.html Sim mode**: **Already fixed** (verified 2026-07-14). `civilization-app.js` shows an honest hand-off ("there is no web-accessible game save, so we show an honest hand-off instead of fabricated colony numbers") rather than the old fake 47-colonists/78%-morale stats. Real mode is wired to the live relay.
- [x] Web **resources.html**: **Fixed 2026-07-14 (v0.852.1)** - the ~180 lines of hardcoded realResources/simResources arrays are extracted into a new `data/resources.json` (removed 2026-07-30) (10 real + 7 sim categories) that resources-app.js fetches (infinite-of-X: add a link by editing JSON, not code). Dead `#anchor` links removed: guides with no target now render an honest un-linked card instead of a link that goes nowhere.
- [x] **Library/Accord naming**: **Fixed 2026-07-14 (v0.852.1)** - the built `accord.html` viewer was orphaned with NO nav entry. Both pages now live under Library (matching native, where Library = the Accord documents): `/resources` is the curated links list, `/accord` is the Accord itself, and BOTH light the Library tab. Added a "Humanity Accord" drawer entry.

## 7. Aesthetic tokenization sweep (quick items first)
- [x] Native User-Profile modal → tokens (done with #5, v0.845.0).
- [x] `passphrase_modal.rs` + `main_menu.rs draw_storage_chooser`: **Done v0.855.0.** passphrase_modal.rs migrated to `bg_modal()`/`bg_card()`/`success()`; main_menu.rs was already literal-free.
- [x] Planet info tooltip (`lib.rs`): **Done v0.856.0.** The 13-arm hardcoded name→resources match is now sourced from `data/planets/tooltips.json` (infinite-of-X, lazily parsed + cached via `planet_tooltip_info`). The frame was already themed (`Frame::popup`).
- [x] `calendar.html` / `chat-onboarding.js` / `showUserContextMenu` literal colors → tokens. **Done v0.856.0.**
- [x] `market-app.js` + `trade-app.js` heavy inline styles: **Fixed 2026-07-14 (v0.852.1)** - moved into tokenized CSS classes in the owning pages (market.html / trade.html), so they now follow the theme, light mode, and compact mode. 23 emit sites converted.

## 8. Larger builds (tracked, not launch-blocking)
- [x] Studio capture/encode/stream backend. **SHIPPED v0.853-0.854.** Go Live now really broadcasts: non-blocking GPU readback (`src/renderer/stream_capture.rs`) -> downscale + JPEG on a worker thread (`src/net/live.rs`) -> binary WebSocket -> relay fanout (`src/relay/live.rs`) -> a public watch page (`web/pages/watch.html`). Pumps in the engine loop right before present, so what goes out is exactly what the operator sees. MJPEG for v1 (zero new deps); H.264 via the `windows` crate + Media Foundation is the next rung. Proven end to end by a test that decodes the received JPEG + a real-GPU readback test. Full design: `docs/design/streaming.md`.
- [ ] In-app browser webview (R&D, own lightweight browser per operator).
- [ ] Optional relay/vault sync for localStorage-only web pages (calendar, notes, bookmarks).
