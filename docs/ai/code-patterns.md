# Code patterns and file facts

**Who reads this:** anyone writing web chat code, a relay handler or route, an ECS system or a
signed request, putting a symbol in native UI text, or editing one of the files in the File map.
Where code lives in general: `docs/ai/code-map.md`.

Moved from `CLAUDE.md` on 2026-10-23 with the wording unchanged.

**Checked against the code 2026-12-11:** REST routes (`/api/send` uses a Bearer `API_SECRET`, not a signature; the route count is 146).

## File map

Every source file under `src/` and `web/` has a line in **`docs/ai/code-map.md`**: grep it. This table keeps only what the map cannot tell you (a constraint, a mirror pairing, a non-obvious fact); do not re-add plain locations here.

| Path | What to know |
|------|------|
| `src/media/system.rs` | Plays an MP4 (H.264/AAC and more) through Windows Media Foundation, its functions LOADED AT RUN TIME, never linked: a Windows "N" edition must still start |
| `crates/humanity-systems/src/persistence.rs` + `src/engine/save_slot.rs` | `SaveSlot` + `slot_path`: your own home, or one save per server and identity (file layout: `docs/ai/storage.md`, the desktop's data folder). A server's save starts FRESH (only name, look and outfit cross); an erased account's save is set aside, never deleted |
| `crates/humanity-ship/src/starts.rs` + `data/homes/starts.ron` | The starts (Cabin, Apartment not offered yet, Homestead the default) as data, read by relay AND game; the `game_home_request` / `game_choose_home` / `game_home` wire shapes |
| `crates/humanity-protocol/src/profile_copy.rs` | The profile copy other servers keep (BUG-191); web mirror `web/shared/profile-copy.js` |
| `src/gui/pages/where_you_live.rs` | "Choose where you live"; web mirror `web/chat/chat-home.js` |
| `web/shared/shell.js` | The nav-injection IIFE, loaded near the top of every page, before the page's own scripts |
| `data/star_systems/sol.json` | The 70 celestial bodies. `data/solar_system/` is only 3 planet RONs (earth, mars, sun) |
| `data/external/` | The external catalog (software + help services), one file for the Tools page on both clients; replaced `data/tools/` (removed) + `data/resources/` 2026-07-30 |
| other `data/` | `data/chemistry/` (elements, alloys, compounds, gases, toxins), `data/glossary.json` (the glossary overlay's terms), `data/i18n/` (en, es, fr, ja, zh) |

## Script load order (web/chat/)

The `<script>` order in `web/chat/index.html` is load-bearing for an IIFE shell. READ IT OFF THAT FILE, and add a new script there in dependency order. A copy of the list lived here and drifted (it named `chat-voice.js` after that was split into five files, and omitted nine that exist), so it was dropped on 2026-10-19: do not re-add it. The two word files (`/shared/i18n-en.js`, then `/shared/i18n.js`) open its `<body>`, before every script that asks for words (BUG-586; `scripts/tests/i18n-before-page-web.test.js` holds it for every page).

**Versioned scripts (2026-12-08):** a page loads a shared script as `name.js?v=<date>`, and
`scripts/tests/fixtures/script-versions.json` pins the bytes each version means. After changing such
a script, give it a new `?v=` on EVERY page that loads it, then run
`node scripts/record-script-versions.js`. The test that catches a stale `?v=` runs inside
`just verify`, not the quicker checks, so it surfaces late. A placeholder bug number inside such a
script is safe: `just bug-numbers` records the numbered bytes under a version not yet on main
(docs/BUGS.md, 2026-12-20).

**Plural words in phone checks:** a plural key in `data/i18n/en.json` is read with `tn(key, n)`; `t`
returns the key itself, so a phone-web check that reads it with `t` measures the wrong text.

## REST routes

`src/relay/mod.rs` is the only complete list (146 `.route(` calls in `build_router` on 2026-12-11, the whole `/api/v2/*` surface included). Before concluding an endpoint does not exist, grep it: `grep -n '\.route(' src/relay/mod.rs`. The partial copy that lived here was dropped on 2026-10-19: do not re-add it. Not obvious from the router: `/api/send` (a bot posting) is authenticated by an `Authorization: Bearer <API_SECRET>` header (`check_api_auth` in `src/relay/api.rs`, which refuses every request while `API_SECRET` is unset), `/api/vault/sync` by a Dilithium3 signature as a signed request (shape under Key patterns), and `/api/upload` is multipart and needs an upload token.

## Key patterns

**Chat identity is DILITHIUM3** (set in web/chat/app.js `connect()`; `myKey` is the Dilithium3 public-key hex):
```js
myIdentity = { publicKeyHex, privateKey, publicKey, canSign }
```
> Ed25519's only remaining roles are the Solana wallet (its key derived from the identity seed under its own label, `hum/ed25519-wallet/v1`, since 2026-11-19) and one half of the hybrid release signature (a separate key). The web keeps the seed in an Ed25519 CryptoKey purely as storage; that key's public half has no role. Federation objects and chat share the Dilithium3 identity; see `docs/reference/cryptography.md`.

**Relay unicast**: whom a message is for stands in one table, `whom` in `src/relay/post.rs`; everything not named there goes to
everybody. A new kind that names somebody (`to`, `target`, `sender`) gets its line there, or a test of post.rs is red.

**Two locks of the relay**: read the first, let it go, then ask for the next. `node scripts/relay-locks.js --show` lists every pair that
is held together; it fails (in `just lints` and on GitHub) when a pair is waited for in both orders. **One small lock twice in one
statement** (`(state.line().a(), state.line().b())`) waits for itself for ever, and the relay with it: keep it in a `let` and use
that. The same check finds it.

**Signed requests** (every identity-keyed request: vault sync, system profile, account export, bugs,
admin actions, the Files page, channel and group reads, push, the market, live publish; since
2026-11-20, naming their server since 2026-11-21). The bytes signed are
`hum/request/v2\n{audience}\n{purpose}\n{timestamp}`, NEVER a chat message's `text\ntimestamp`: a
request signed in the chat shape was a chat line, so posting `account_export` in chat handed out a
credential. The AUDIENCE is the address the app sends the request to, so a server that receives a
request cannot replay it at another server (the relay checks it against its own names,
`src/relay/audience.rs`; it can still use it itself, once). Since round 3 (2026-11-21) a socket's
signatures are checked against the `Arrival` its upgrade carried (`audience::Arrival::from_headers`,
`signed_request::check_for`), a loopback or LAN name only from a client there, and a dev relay
needs `HUMANITY_DEV_LOOPBACK_NAMES=1` to answer to 127.0.0.1. A test that builds its own router
sets `state.own_names` (`OwnNames::loopback(addr)`). One helper per side, so no route or caller
builds the bytes:
```rust
// Relay: well formed (a lowercase key, a purpose of at most 2,048 bytes), fresh (5 min old, 30 s
// ahead, not before this run's start), for one of this relay's names (the request's Host), signed
// as a request, used once. The tag is a &'static str: the route's fixed name, never request text.
crate::relay::signed_request::check(&state, &key, ts, &sig, &purpose, "route_tag").await?;   // -> SignedRefusal
// A socket passes the Host its upgrade carried: signed_request::check_for(&state, host, ...).
// Desktop: a fresh millisecond, then the request signature for the server it goes to.
let ts = crate::net::identity::next_request_timestamp();
let sig = crate::net::identity::pq_sign_request(seed, &server_url, &purpose, ts);
```
```js
// Chat client (crypto.js): pqSignMyRequest(purpose, pqRequestTimestamp())
// Standalone pages: getPqSignedAuth(purpose) -> { key, timestamp, sig }   (pq-relay-auth.js)
// Any page with a secret of its own: pqSignRequest(secret, purpose) -> { timestamp, sig }   (pq.js)
```
The purpose names what the request acts on (`media_pick:{id}`, `push_unsubscribe\n{endpoint}`, the
method and a BLAKE3 hash of any body: `api::method_purpose`), so a
signature for one target is no use for another. `pqSignChatMessage` / `pq_sign_chat` are for chat
messages alone, and refuse a text that begins with a signing domain line (`hum/<name>/v<n>` then a
newline), which the relay refuses too. The twins are held to `scripts/tests/fixtures/signed-request-v2.json`;
a new route gets a line in `src/relay/signed_request_tests.rs` (chat signature refused, real request
accepted, the same request again refused).
**The key, time and signature ride in a JSON body, never the query string** (BUG-518, 2026-12-11):
they are about 10 KB, and nginx refuses such an address with 414 before the relay sees it. Take
`Json(q): Json<api::SignedBody>` (or a body struct with your own fields beside them); a read is a
POST, a delete a DELETE with a body. `tests/signed_query_lint.rs` and
`scripts/tests/signed-in-body-web.test.js` refuse the query form.

> There is no key-rotation route. It and its dual-signed certificate were
> deleted in Inc5b (v0.265.0); the `key_rotations` table survives inert. This
> block documented both until 2026-09-20.

**AES-256-GCM + PBKDF2-SHA256** (vault, notes, backup):
`deriveKeyFromPassphrase(passphrase, salt)` → CryptoKey
- Web client: 600,000 iterations
- Native vault: 600,000 iterations (`PBKDF2_ITERATIONS_NEW`, v0.277.0; `_LEGACY` 100k is decrypt-only for old vaults)
- Relay-stored secrets: Argon2id via `crates/humanity-protocol/src/kdf.rs` (replaces PBKDF2 for server-side)

**Rate limiting**: Fibonacci backoff per public key in `src/relay/relay.rs`

**Game System trait** (crates/humanity-core/src/ecs/systems.rs):
```rust
trait System: Send + Sync {
    fn name(&self) -> &str;
    fn tick(&mut self, world: &mut hecs::World, dt: f32, data: &DataStore);
}
```
Systems registered with `SystemRunner`, ticked in order each frame.

**A query's order is not stable** (2026-10-31, the Garden views): hecs keeps each archetype's
entities in an array and removes by swapping the last one into the hole, so adding or removing ANY
component on an entity moves it to another archetype and reorders others. A key, a comparison or a
kept list built from a query's iteration order must sort first (by `Entity::to_bits()` or a tag),
or a crop ripening reads as a change and rebuilds what it should keep (`engine/garden_mirror.rs`).
And **a change-detection test must check that the change is visible** before it compares the kept
result with one from scratch: where nothing shows, the two agree whatever the key misses.

**Deterministic maths in the simulation** (BUG-426, 2026-11-28): Rust's `f64::exp`, `ln`, `powf`,
`sin`, `cos`, `atan2` and the other transcendental methods call the operating system's maths
library, and Microsoft's, glibc's and Apple's differ in the last bit for some inputs (the farming
golden recorded on Windows ended in another state on Linux: MSVC's `ln` is one bit off on 64 of the
run's 28,011 inputs). A server and a desktop, or a companion host and the player's PC, must compute
the same bits, so the core, ship, terrain and systems crates (and the engine's sim files) call
`crate::det_math::exp(x)`, `crate::det_math::powf(x, p)`, `crate::det_math::atan2(y, x)` instead
(`humanity_core::det_math::...` from the engine): the pure-Rust `libm` crate, the same instructions
on every target. Each takes f32 or f64 and is named as the std method. Already exact everywhere and
fine as they are: `+ - * /`, `sqrt`, `mul_add`, `abs`, `floor`, `round`, `min`, `max`, `clamp`,
`to_radians`. glam's own rotations (`Quat::from_rotation_y`, `from_axis_angle`) are deterministic
through its `libm` feature, rapier through `enhanced-determinism` (the workspace Cargo.toml); NOT
`Quat::slerp`, whose SIMD back-ends use glam's own sine and NEON's fused multiply-adds (use
`DQuat::slerp`, scalar f64 through libm, if a shared crate ever needs one). The renderer, the
GUI and the rest of `src/` stay on std: they draw. `tests/det_math_lint.rs` (in `just lints`) refuses
a std call in those crates' non-test code; a line that must keep one (a glam vector's own `powf`)
ends with `// det-math-exempt: <why>`. `humanity_core::det_math`'s tests pin every function's bits
on a spread of inputs, so a platform that disagrees fails there first.

**Signed profile replication** (no home server):
Profiles are signed objects. Any server caches them. Latest timestamp wins.
ProfileGossip messages propagate profiles between federated servers.

**Data-driven game content** (Space Engineers style):
Game data in external files next to exe. CSV for items/plants/recipes,
TOML for config, RON for quests/blueprints/ships/planets. Hot-reloadable
via notify file watcher. Mods = editing files in the data directory.

**Cut text by characters, never by bytes** (BUG-340, 2026-11-21): `&s[..12]`, `&s[..12.min(s.len())]`
and `&s[s.len() - 4..]` panic when the cut falls inside a multi-byte character (or, for `[..12]`, on
text shorter than 12 bytes), and on text from a server or another person that is a remote crash.
Use `humanity_core::text::prefix(s, n)` / `suffix(s, n)` (characters), `prefix_bytes` /
`suffix_bytes` (a limit in bytes, cut back to a boundary), `clip(s, n)` ("…" when cut) or
`ends(s, head, tail, sep)` (the "3f9a…b7e2" short form of a key). A cut after a prefix the code
checked is written `&s["dm:".len()..]`; a reviewed byte cut on ASCII is `s.get(a..b)` or carries a
`text-cut-ok: <why>` comment. `tests/text_cut_lint.rs` fails on a new one.

**A test that draws egui frames makes its context with `crate::gui::headless::context()`** (an
in-world screen's with `ScreenCore::new_headless`), never a bare `egui::Context::default()`. Since
egui 0.36 a frame's texture changes must be applied by a painter or emptied: a debug build panics on
an output dropped holding them ("Dropped TexturesDelta with N unapplied deltas"), and a second panic
while a failing test unwinds aborts the whole test program. The headless context empties each frame's
changes as it ends (`src/gui/headless.rs`). Code that paints (engine/frame_ui_paint.rs, the screens'
`run_and_render`, the snapshot harness's `upload`) takes the changes as it applies them.

**A test-only item's gate puts `test` first: `#[cfg(all(test, feature = "native"))]`, never
`all(feature = "native", test)`.** The two mean the same to rustc, but `scripts/lib/compiled-in.js`
(which tells the rigs what test code the exe carries) knows only the listed forms and fails on any
other with "a test cfg this check does not understand". BUG-522's gate in the other order turned
CI's Verify red on 2026-12-14 while every Rust check passed. `just rig-tests` runs it: run it before
pushing Rust that adds a test cfg.

**A row of framed cards is chunked by hand, never left to `ui.horizontal_wrapped`** (2026-12-19).
Labels and buttons wrap there, but a `Frame` is laid out where the row has got to and then placed
there whatever room is left, so a framed card never wraps: Inventory's Equipment row put its last
two slots past the You column, hidden under the next one. Chunk the cards into `ui.horizontal`
rows by what is left of the column (`ui.available_width()`), as `cards_per_row` in
`src/gui/pages/inventory.rs` does. A vertical `ScrollArea` does not clip sideways either, so a row
wider than its column paints over the next column and takes its clicks.

## Web gotchas

- `settings.js` has `injectGearButton()` -- don't call it on pages that also load `shell.js` (already fixed: guards for `a[href="/settings"]`)
- Tasks scope filter: `activeScope = 'cosmos'` by default; task labels must match or they're filtered out
- CSP `'unsafe-inline'` retained for inline event handlers on HTML pages

## Theme and glyph lints

CLAUDE.md's "One theme source" rule in full, with its three lints:

**Enforced by `cargo test --test theme_token_lint`.** Every UI file under `src/gui/` and `src/renderer/` is scanned for hardcoded `Color32::from_rgb(...)` literals. New violations FAIL the test. Pre-existing offenders are allowlisted in `tests/theme_token_lint.rs::LEGACY_OFFENDERS` with notes; remove an entry from that list when you migrate the file. Genuinely transient/computed colors (debug overlays, HSV math, programmatic gradients) escape via a `// theme-exempt: <reason>` comment on the line. **If you add a new color and the test fails, do not "fix" it by adding the file to LEGACY_OFFENDERS: add a token to `theme.ron` + accessor in `theme.rs` instead.** The whole point is to shrink that list, not grow it.

**Also enforced by `cargo test --test theme_editor_coverage`.** Every color and numeric token defined in `src/gui/theme.rs` MUST appear as an editable row in `src/gui/pages/settings.rs` (color tokens in `draw_appearance_content`, numeric tokens in `draw_widgets_content`). Adding a token without wiring it into the editor breaks the "100% of theme tokens editable in-app" promise; the test catches this immediately. Tokens that are intentionally non-user-editable (computed, context-bound) go in the test's `intentionally_omitted` list with a reason.

**Also enforced by `cargo test --test icon_glyph_lint`.** The egui font loaded by HumanityOS has spotty Unicode coverage: `Math Operators` (`U+2200..U+22FF`) and `Dingbats` (`U+2700..U+27BF`) blocks have many glyphs that render as tofu (▢), and the `U+FE0F` variation selector ALWAYS renders as a trailing tofu next to its emoji. The lint scans `src/gui/` for known-broken codepoints in UI text (`painter.text`, `RichText::new`, `ui.button`, etc.) and fails the build on any new occurrence. **Reliable glyph families** (use these freely): `Latin / Latin-1 Supplement`, `General Punctuation U+2000..U+206F`, `↩ →` from the Arrows block, and a handful of confirmed-working symbols: `❤ ⭐ ∞ ✓ ⚠ ·`. **The Arrows block is NOT uniformly safe**: `← U+2190` and `↔ U+2194` render as tofu (snapshot-proof 2026-07-06, follow badges) and are in BROKEN_GLYPHS; use `icons::paint_arrow_left` / `paint_arrow_both` / `paint_arrow_right` instead. **Unreliable**: write plain text labels instead, or paint a shape via `widgets::icons::paint_*` SVG-like helpers. Add new tofu glyphs to `tests/icon_glyph_lint.rs::BROKEN_GLYPHS` as you discover them. Override per-line with `// glyph-exempt: <reason>` only when you have screenshot evidence the glyph works.

## Before v1.0: no compatibility debt, one name, no caches (operator directives)

(Moved here from CLAUDE.md on 2026-12-18, word for word, when it was trimmed again; operator: "Maybe it'll save tokens and reading time?" CLAUDE.md keeps the rule's name and a short form, with its full force.)

**No backwards-compatibility debt before launch (operator, 2026-06-30).** No compatibility shims,
no migration code for old save, vault or schema formats, no deprecated-but-kept fields, no "legacy"
fallback branches: change a format or API shape outright. The only active migrations: the PBKDF2
100k-to-600k vault migration; version-tagged blueprint schemas that keep loading old player saves;
the identity's one-time move out of config.json into identity.json (2026-12-01, BUG-445: skipping
it would wipe every existing identity). Operator, 2026-10-23: "We're not really concerned about
backwards compatibility until after v1.0." Revisit this at v1.0, before deleting it. **The same goes
for NAMES (operator, 2026-10-19):** rename what a person sees in the code, routes, file names,
config fields, tests and docs too, in the same piece of work; never keep an old internal name "so
links keep working". Verbatim: "I'd rather sync the names
now while no one is using HOS where no one gets hurt. If we have differing names for anything that
could introduce a lot of confusion." Only a name that genuinely means something else keeps it
(`src/media/` is the playback engine, not the Files page).

**No caches kept across runs during development; in-memory reuse only when it cannot go stale, and
all of it behind one off switch (operator, 2026-07-16, refined 2026-10-30).** Verbatim: "Caching
makes sense but, I don't want it enabled while we're developing. Every cache is a chance to
encounter a bug." So before launch nothing is kept across runs as an optimization (shader or
pipeline caches, baked asset caches, memoized data files on disk): make the cold path fast instead.
OS and driver caches are fine. Refined (operator: "I like this idea, let's do it."): data kept in
memory across frames is allowed when it is rebuilt on a schedule or tagged with a version its
source bumps on every change, and EVERY such reuse obeys the Dev page's one "turn off all reuse"
switch (`HUMANITY_NO_REUSE=1` for rigs), so a bug that smells like stale data is ruled in or out
with one click; a new reuse that does not check the switch is a bug.
Source comments cite this as "CLAUDE.md's no-caches rule" and "reuse rule"; the sites are listed in
`crates/humanity-core/src/reuse.rs`.
