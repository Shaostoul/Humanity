# Unlocking the key and handling the recovery phrase: the screens a person sees

**Status (2026-12-11):** built on the desktop, with website twins for the shared widgets. The
passphrase window dates from the vault (v0.277.0 raised its rounds, v0.278.0 added "Remember on
this device" and the Quick PIN); the covered recovery phrase 2026-10-16; the Show button on secret
boxes and the numbered typed phrase 2026-11-22; the identity in its own file and the start
screen's offer of a kept copy 2026-12-01 (after BUG-443 and BUG-445). Nothing in this document is
planned work; the gaps are in section 6. Since 2027-01-01 the computer keeps a new account by itself,
with no passphrase asked for (section 2.1, "A new account"; checked against the code that day).
**Code:** `src/gui/widgets/passphrase_modal.rs` (the passphrase window, six modes),
`secret_field.rs`, `phrase_cover.rs`, `phrase_typed.rs`, `identity_restore.rs`; its callers in
`src/gui/pages/title.rs` (first run), `src/gui/pages/settings.rs` (Settings > Account),
`src/gui/pages/chat/left_panel.rs` (the chat's Unlock button); the key on disk in
`src/config/identity_file.rs`, `src/config/identity_kept.rs` and `src/config.rs`; the remembered
key in `crates/humanity-core/src/auto_unlock.rs`. **Data:** `identity.json`, its kept copies, the
words under `passphrase.*` and `settings.*` in `data/i18n/en.json`. **Related:**
[cryptography.md](../reference/cryptography.md) (every algorithm; this document names none of
its own), [identity.md](identity.md), [recovery-through-trusted-people.md](recovery-through-trusted-people.md),
[settings-page.md](settings-page.md), [key-cards.md](key-cards.md).

## 1. What it is for

A person's account is a key on their own device (no sign-up, no password held by any company). Two
things protect it, and this document is about the screens for both:

- **The passphrase** locks the key on this device. The app asks for it to unlock the key; it never
  leaves the device.
- **The recovery phrase**, 24 words, IS the key: whoever has the words has the account, and the
  words are the only way back in on a new device. So the app shows them carefully, asks the person
  to write them down, and lets them restore from them.

The vault itself (how the key is sealed with the passphrase) is described in
[cryptography.md](../reference/cryptography.md), rows "Vault encryption (native)" and "Auto-unlock
(native)".

## 2. How it works

### 2.1 Where the key is kept

- **On disk**: `identity.json` beside config.json (`src/config/identity_file.rs`), holding the
  sealed key, its salt and rounds, the public key, how it unlocks at launch, and the Quick PIN's
  sealed copy. Only an identity action writes it: making or restoring an identity (the passphrase
  window's Encrypt Key), an unlock (the silent upgrade of an old vault), a passphrase change, a
  change of how it unlocks, a PIN change, and Restore my identity. An ordinary settings save
  cannot write it (config.json's identity fields are `skip_serializing`), so no setting, test or
  stray save can empty an identity again (the operator, after 2026-12-01: never again, to anyone).
- **Kept copies**: an action that empties the file or puts a DIFFERENT identity in it first keeps
  the old one as `identity.kept-<n>.json` (the newest three). A passphrase change keeps no copy (a
  passphrase changed because it leaked must not stay on disk under the old one).
- **In memory**: once unlocked, the 32-byte seed lives in the key holder, `GuiState.identity.identity_keys`
  (`IdentityKeys`, src/net/keys.rs, since 2026-12-14), which signs, opens and derives by name and
  wipes the bytes when its last copy drops; the app derives the chat identity, the message key and
  the wallet through it (`state.apply_pq_identity()`). Only the code that stores the key reads the
  bytes (`secret()`), and `tests/key_holder_lint.rs` holds that line.
- **Remembered**: in the computer's own key store, or Android's
  ([cryptography.md](../reference/cryptography.md), "Auto-unlock" and "Remembering the key on a
  phone"), because the person chose it, or because the account is new:
- **A new account** (2027-01-01; `passphrase_modal::keep_new`) is put in that key store the moment it
  is made or restored, read back to be sure, and named in identity.json (the public key, and
  `auto_unlock_mode` Keychain with no sealed key). Nobody is asked for a passphrase; Settings,
  Account, Security says who can open it ("Anyone who signs in to this computer as you") and offers
  one. Until then the "Encrypt Your Private Key" window stood over the 24 words just made, and its
  "Skip (not kept after the app closes)" threw the account away (docs/design/first-hour-2027-01.md,
  row 28). A passphrase IS asked for on a portable install (its files travel to computers whose key
  stores know nothing of it), where no key store keeps the key, and where the account replaces one
  that had a passphrase. On the first run that window comes with Finish Setup, never over the words.
- **The only copy is never forgotten**: while an account has no passphrase, Always ask and Quick PIN
  first ask for one (`ask_password_then`), and `set_unlock_mode_in` refuses to forget the key
  ("unlock.password_first").

### 2.2 At launch

`AppConfig::apply_to_gui_state` (`src/config.rs`, the identity branch at line 2351) decides, with NO window popping
over the start screen:

| How it unlocks (`auto_unlock_mode`) | What happens |
|---|---|
| Always ask (`AlwaysPrompt`, the default) | The app opens with the key locked ("limited mode"): chat can be read, signing waits |
| Remember on this device (`Keychain`) | The seed is read from the key store and the key is unlocked silently |
| Quick PIN (`KeychainPin`) | The device key is found; the key stays locked until the PIN is typed |
| A remembered mode whose secret is gone (a new device, a cleared entry) | Treated as Always ask, so Settings shows that and one click remembers again |
| The same, for an account with no passphrase | It stays locked and the screens say what happened ("unlock.key_gone"): the chat's button reads "Bring your account back", asks the key store once more, and otherwise opens Settings, Account, where the 24 words are typed |

The person unlocks when they need to: the chat's left panel shows "Unlock with Passphrase" (or
"Unlock with PIN" in Quick PIN mode; `chat/left_panel.rs:100-110`), and Settings > Account has
Unlock Key.

### 2.3 The passphrase window

`passphrase_modal::draw` (src/gui/widgets/passphrase_modal.rs:16), drawn every frame while
`state.passphrase_needed` is set (`src/engine/frame_ui_run.rs:327`). Its mode
(`state.passphrase_mode`) picks one of six forms:

| Mode | Title the person sees | Opened by | What it does |
|---|---|---|---|
| `SetNew` | "Choose a passphrase" | Set Passphrase in Settings, and a new or restored account the computer cannot keep by itself | Passphrase and Confirm; Set passphrase seals the key and writes identity.json. "Skip (not kept after the app closes)" leaves the key in memory only, and says so |
| `Unlock` | "Unlock Private Key" | the chat's Unlock button, Settings' Unlock Key, Restore my identity | The passphrase; "Remember on this device (OS keychain)", off by default; Unlock runs the slow unlock on a worker thread with "Unlocking..." in place of the button; "Skip (limited mode)" |
| `Change` | "Change Passphrase" | Settings > Account > Change Passphrase | Old and new passphrase |
| `PinSetup` | "Set a Quick PIN" | Settings > Account, choosing Quick PIN | A 4 to 12 digit PIN (`auto_unlock::validate_pin`), twice; needs the key unlocked |
| `PinUnlock` | "Enter PIN" | the chat's "Unlock with PIN" | The PIN, with a way back to the passphrase |
| `PinChange` | "Change PIN" | Settings > Account | Old and new PIN |

Unlocking, setting a first passphrase and setting a PIN ask for a decision: only the window's own
buttons end them (`layers::Close::Decide`), so Back and Escape leave the page under it alone.
Changing a passphrase or PIN can be put off: Back and Escape are its Cancel (`layers::Close::Keys`).
The window is 400 points wide, or the screen's width less margins on a phone, and scrolls when a
phone's keyboard leaves too little room.

After a successful unlock, `apply_unlock_outcome` (line 272) does the quick steps on the main
thread: saves an upgraded vault (an old vault is re-sealed at today's rounds once, the documented
active migration), remembers the seed if the box was ticked (a failure is said, and the unlock
still succeeds), puts the seed in memory and derives the identity. The tick is one-shot: an unlock
that never showed it never remembers.

### 2.4 Boxes for secrets

`widgets/secret_field.rs`: every passphrase and PIN box. The text is hidden behind dots, with a
drawn eye beside it to show or hide it (named Show or Hide for a screen reader). It hides itself
again whenever its window was closed or its page left, and while the app is not the window in
front (a screen-sharing or streaming app may be). Whether it is shown lives in egui's memory only.
It was built because, on a phone, "It's just the dots with encrypt or skip" (the operator,
2026-11-22), and a mistyped passphrase locks a person out of their own key. The website's twin is
`web/shared/secret-field.js`.

### 2.5 Showing the recovery phrase

`widgets/phrase_cover.rs`: wherever the 24 words (or the device-link code, which carries the same
key) appear, they start COVERED: numbers and dots in their place, a line saying when it is safe to
show them, and one button. While covered, the words are not drawn at all, so nothing of them reaches
a screen capture. They cover themselves again when the window stops being the one in front and
whenever they come back on screen. The operator, 2026-10-16: "livestreamers may accidentally reveal
their seed phrase while showing people what it looks like on first run". The words are drawn in a
monospace face with extra letter spacing, because they are copied by hand. The website's twin is
`web/shared/phrase-cover.js`, in the same words. On the website a button under the shown words, "I
have saved these words", notes in the browser that the account is backed up; so does a backup file
downloaded or restored from, and Settings, Security and Chat's reminder go by that note alone
(`HosKey.backups`, `web/shared/key-store.js`; 2026-12-22, BUG-618).

**On first run** (`pages/title.rs`, the identity step): Generate New Identity makes the seed,
derives the identity, shows the 24 words right there ("Identity created. Your 24 recovery words are
below, covered until you show them: write them down before you continue."), and keeps the account on
this computer (section 2.1). "I wrote them down" can be pressed once the words have been shown.

**Later, in Settings > Account**: Reveal recovery phrase asks for the passphrase again, so the words
cannot be shown from an unlocked but unattended screen with one click. With the protected setup on,
its PIN comes first, because whoever has the phrase can change the PIN. A locked identity's Reveal
takes the passphrase once and unlocks too (BUG-213). A just-made identity with no passphrase yet
shows the box directly, still covered.

### 2.6 Restoring from the recovery phrase

Two places take the 24 words: the first run's restore (`pages/title.rs`) and Settings > Account >
Restore from Recovery Phrase. As the words are typed, `widgets/phrase_typed.rs` numbers each word
under the box, as on the paper, marks a word that is not one of the recovery phrase's words (in the
danger colour AND by its number in words, so colour is never the only sign), and counts how many of
the 24 are in. It draws only; nothing is kept. `settings::restore_from_phrase` then checks the words
(`net::identity::seed_from_phrase`), puts the key in memory, reconnects as that person and opens
the passphrase window in `SetNew` to lock it here. Recovery through trusted people
(`settings/recovery.rs`, [recovery-through-trusted-people.md](recovery-through-trusted-people.md))
rebuilds the phrase from pieces and ends in the same function.

### 2.7 A kept identity offered back

`widgets/identity_restore.rs`: when the app starts with no identity but a kept copy exists, the
first screen says so with the date it was kept and offers Restore my identity (the copy goes back
into identity.json and the passphrase window asks for its passphrase) or Start fresh (the offer is
hidden for that copy; the copy stays on the device). It asks for a decision: only its buttons end it.

### 2.8 Replacing an identity

Settings > Account > Generate New Identity (replace current) asks first ("Yes, generate a new
identity" or Cancel); the identity it replaces is kept as a copy (2.1).

## 3. Data and modding

| File | Where | What a person or modder may do |
|---|---|---|
| `identity.json` | beside config.json | Nothing by hand: the sealed key |
| `identity.kept-<n>.json`, `config.identity-kept.json` | beside config.json | Kept copies; the start screen offers them back |
| `data/i18n/en.json` `passphrase.*`, `settings.*` | data folder | The words (a translation copies them) |

The screens' behaviour is code; no setting changes how the phrase is covered (on purpose).

## 4. Interfaces

- **Opened by** setting `state.passphrase_needed = true` and `state.passphrase_mode`: from
  `pages/title.rs` (lines 715, 918), `pages/settings.rs` (lines 494, 915, 1087, 1186, 1196, 1207,
  1307, 1327), `pages/chat/left_panel.rs:109`, `pages/chat.rs:1064`, `widgets/identity_restore.rs:101`.
- **Calls** `crate::config::encrypt_private_key` and `decrypt_private_key`,
  `crate::config::identity_file::save_from_state`, `humanity_core::auto_unlock` (`remember`,
  `start_up`, `validate_pin`), `state.apply_pq_identity()`.
- **Words** by key under `passphrase.*`.

## 5. Rules that must stay true

- **The recovery phrase is never saved in plain text.** Its typed input and reveal state are in
  `INTENTIONALLY_TRANSIENT` of `tests/settings_persistence_lint.rs`: "persisting a recovery phrase to
  a plaintext config would be a security bug, not a convenience".
- **A covered phrase is not drawn**, and it covers itself when the app loses the front.
- **Only identity actions write identity.json**; a settings save cannot.
- **Remembering is opt-in and one-shot**; the passphrase stays the fallback in every mode.
- **The slow unlock never runs on the frame** (a worker thread).
- **Words**: "recovery phrase", never "seed phrase" (`tests/terminology_lint.rs`); code field names
  such as `seed_phrase_visible` were deliberately not renamed.

Tests: `src/gui/widgets/passphrase_modal_tests.rs`, `phrase_cover_tests.rs`,
`secret_field_tests.rs`, `src/gui/pages/settings/identity_tests.rs`,
`src/config/identity_file_tests.rs`, the `auto_unlock` tests in humanity-core. Snapshots:
`tests/snapshots/settings_recovery.png` and the first-run identity step.

## 6. Limits and known gaps

- **Words to check** (found while writing, in `data/i18n/en.json`): `passphrase.pin_unlock_intro`
  says "switch to 'Use passphrase instead' and unlock with your 24-word recovery phrase", which mixes
  the passphrase with the recovery phrase; `passphrase.remember_note` says "clear it from Settings →
  Security", but Security is a part of Settings > Account on the desktop, not a section.
- **A stale code comment**: `AutoUnlockMode::KeychainPin` in auto_unlock.rs says "Short PIN (4-6
  digits)"; `validate_pin` and the window accept 4 to 12.
- **Some buttons write English in the code** ("Generate New Identity", "Recover Identity", "Unlock
  Key"), held by the i18n lint's budget rather than keyed.
- **A legacy plain-text key is still read**: `config.rs` loads an old `private_key_hex` and offers to
  encrypt it. This is not one of the migrations CLAUDE.md lists as active, so under the
  no-backwards-compatibility rule it may be a candidate for removal (a question for the operator,
  not decided here).
- **The website keeps a plain copy of the key in the browser** by default (`humanity_key_backup` in
  localStorage). Setting a passphrase in Chat takes that copy away (2026-12-22, BUG-621): "In a
  browser" in [client_side_identity_keys.md](client_side_identity_keys.md).

## 7. What is next

No written plan changes these screens. Plans that touch them live in their own documents:
[recovery-through-trusted-people.md](recovery-through-trusted-people.md) and
[identity.md](identity.md).

Suggestions (not written plans): fix the two sentences in section 6; key the English button labels.

## 8. Where to look

- `src/gui/widgets/passphrase_modal.rs`: the window and its six modes, `apply_unlock_outcome`.
- `src/gui/widgets/secret_field.rs`, `phrase_cover.rs`, `phrase_typed.rs`: the boxes and the
  phrase.
- `src/gui/widgets/identity_restore.rs`: the kept copy offered back.
- `src/gui/pages/title.rs` (`draw_step_identity`): first run.
- `src/gui/pages/settings.rs` (`draw_account_content`, `restore_from_phrase`): Settings > Account.
- `src/config/identity_file.rs`, `identity_kept.rs`: the key on disk.
- `crates/humanity-core/src/auto_unlock.rs`: remembering and the Quick PIN.
- `web/shared/secret-field.js`, `web/shared/phrase-cover.js`: the website's twins.
