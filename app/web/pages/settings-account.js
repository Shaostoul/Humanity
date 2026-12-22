// settings-account.js: Settings > Account on the website (2026-12-21, GitHub #87, #88 and #90;
// docs/design/accounts-on-a-server.md 2.7): the name you go by on this server, seen and changed; your
// public key; and replacing the account in this browser with a new one. The desktop's twin is
// src/gui/pages/settings.rs draw_account.
//
// The name is the server's to keep, so this page asks it over its own signed-in connection
// (/shared/relay-session.js), opened when Account is on screen, and shows what it answers. Until now
// the box wrote to a setting nothing read, and Chat went on under the old name.
//
// A classic script in the browser and a CommonJS module under Node (scripts/tests/
// settings-account-web.test.js).
(function (root) {
  'use strict';

  /** How long "Asking the server" may stand before the line says no answer has come (BUG-669). */
  const ANSWER_WAIT_MS = 10000;

  /** A typed name as one the server takes: the spaces around it gone, those inside it dashes. */
  function asName(typed) {
    return String(typed == null ? '' : typed).trim().replace(/\s+/g, '-');
  }

  /** Whether `name` is written as a name may be (the server's rule, handlers/names.rs well_formed). */
  function wellFormed(name) {
    return /^[A-Za-z0-9_-]{1,24}$/.test(name);
  }

  /** The words for a `my_name` frame: { key, vars, no } with `no` true for a refusal. */
  function answerWords(msg) {
    const REASONS = ['fault', 'form', 'held', 'locked', 'reserved', 'taken', 'too_many', 'too_often'];
    if (msg.refused) return { key: 'names.refused.' + (REASONS.includes(msg.refused) ? msg.refused : 'fault'), no: true };
    if (!msg.name) return { key: 'names.none_here' };
    if (msg.was) return { key: 'names.changed', vars: { name: msg.name, was: msg.was } };
    return { key: msg.asked ? 'names.same' : 'names.first', vars: { name: msg.name } };
  }

  /**
   * The Account section. `d`: doc, storage (localStorage), t (words by key), session() -> Promise of
   * the page's relay session or null, key() -> Promise of this account's public key (hex) or ''.
   */
  function createAccountSection(d) {
    const el = (id) => d.doc.getElementById(id);
    const state = { opened: false, sending: null, waiting: null };

    /** Every word but "Asking" ends the wait: it is an answer, or why there is none. */
    function say(key, vars, no) {
      root.clearTimeout(state.waiting);
      state.waiting = null;
      const line = el('account-name-said');
      if (!line) return;
      line.textContent = key ? d.t(key, vars) : '';
      line.style.color = no ? 'var(--danger)' : 'var(--text-muted)';
    }

    /** "Asking the server", for as long as an answer may take: a connection can go quiet without closing,
     *  and then nothing else would ever change the line. A later answer still shows. */
    function asking() {
      say('names.asking');
      state.waiting = root.setTimeout(() => say('names.no_answer', null, true), ANSWER_WAIT_MS);
    }

    function saved() {
      try { return d.storage.getItem('humanity_name') || ''; } catch (e) { return ''; }
    }

    /** The server's word on the name: shown, and kept for every page that offers or shows it. */
    function onName(msg) {
      const box = el('account-name');
      if (msg.name) {
        try { d.storage.setItem('humanity_name', msg.name); } catch (e) { /* no storage */ }
        // A refusal leaves what was typed, to be changed; a yes, or the first answer, shows the name.
        if (box && !msg.refused && (msg.asked || d.doc.activeElement !== box)) box.value = msg.name;
      }
      const w = answerWords(msg);
      say(w.key, w.vars, w.no);
    }

    function onEvent(ev, st) {
      if (ev.type === 'frame' && ev.msg.type === 'my_name') onName(ev.msg);
      else if (ev.type === 'state' && st.status === 'bound' && state.sending) {
        const name = state.sending;
        state.sending = null;
        state.session.send({ type: 'name_change', name });
      } else if (ev.type === 'state' && st.status === 'refused') {
        state.sending = null;
        say('names.not_signed_in', { why: st.refusal }, true);
      } else if (ev.type === 'state' && st.status === 'closed') say('names.reconnecting', null, true);
      else if (ev.type === 'state' && st.status === 'no_identity') say('names.no_account', null, true);
    }

    /** Account came on screen: the key, and the name the server knows. */
    async function open() {
      if (state.opened) return;
      state.opened = true;
      const box = el('account-name');
      if (box && !box.value) box.value = saved();
      const key = await d.key(); // a locked key waits here for its passphrase: the server is not asked yet
      const shown = el('pubkey-display');
      if (shown) shown.textContent = key ? key.slice(0, 16) + '…' + key.slice(-8) : d.t('settings.account.no_key');
      const copy = el('pubkey-copy');
      if (copy) copy.disabled = !key;
      state.key = key;
      state.session = key ? await d.session() : null;
      if (!state.session) { say('names.no_account', null, true); return; }
      asking();
      state.session.subscribe(onEvent);
      if (state.session.state.status === 'bound') onName({ name: state.session.state.name });
      else await state.session.start();
    }

    /** Save pressed, or Enter in the box. */
    async function save() {
      const box = el('account-name');
      const name = asName(box.value);
      box.value = name;
      if (!wellFormed(name)) { say('names.refused.form', null, true); return; }
      if (!state.session) return;
      asking();
      if (state.session.send({ type: 'name_change', name })) return;
      state.sending = name;
      await state.session.retry(name);
    }

    function mount() {
      const box = el('account-name');
      if (!box) return;
      box.addEventListener('keydown', (e) => { if (e.key === 'Enter') { e.preventDefault(); save(); } });
      el('account-name-save').addEventListener('click', save);
      el('pubkey-copy').addEventListener('click', () => { if (state.key) root.navigator.clipboard.writeText(state.key); });
      const section = el('sec-account');
      const look = () => { if (section.classList.contains('active')) open(); };
      new root.MutationObserver(look).observe(section, { attributes: true, attributeFilter: ['class'] });
      look();
    }

    return { mount, open, save, onName, state };
  }

  /** This browser's account, once settings-app.js has it: on a first visit it makes the key as the
      page loads, and asked before that, Account said there was none. */
  async function pageIdentity() {
    await root.settingsIdentity();
    return typeof root.getPqIdentity === 'function' ? root.getPqIdentity().catch(() => null) : null;
  }

  // One signed-in connection for the whole Settings page: Account and Privacy both ask through it.
  let session = null;
  function pageSession() {
    if (!session) {
      session = (async () => {
        const identity = await pageIdentity();
        if (!identity || typeof root.createRelaySession !== 'function') return null;
        return root.createRelaySession({
          getIdentity: async () => identity,
          signBytes: (secret, bytes) => root.pqSignMessage(secret, bytes),
          WebSocket: root.WebSocket,
          location: root.location,
          storage: root.localStorage,
        });
      })();
    }
    return session;
  }

  /**
   * What this browser keeps that says who the account is: its name, its public profile and who each
   * field is shown to, who it wrote to, how open it was, its passphrase copy, and that its phrase was
   * written down or saved. The person's own things (notes, garden, settings) stay: they are theirs, not the
   * account's.
   */
  const OLD_ACCOUNT_KEYS = [
    'hos_backup_saved', 'hos_dm_recent', 'hos_vault_seed_nudge_dismissed', 'humanity_hide_presence', 'humanity_key_wrapped', 'humanity_name',
    'humanity_privacy_tier', 'humanity_profile', 'humanity_profile_changes', 'humanity_profile_privacy',
  ];
  /** The Profile page's own store, and which of its fields go out to servers. The rest (sizes, medical
      notes, emergency contacts) never left this browser and may be nowhere else, so it stays. */
  const PROFILE_PAGE_KEY = 'humanity_profile_full_v1';
  const PROFILE_PAGE_PUBLIC = ['avatar-url', 'banner-url', 'bio', 'directory-listed', 'links', 'live', 'location', 'pronouns', 'website'];

  function forgetOldAccount(storage) {
    for (const k of OLD_ACCOUNT_KEYS) storage.removeItem(k);
    let page = null;
    try { page = JSON.parse(storage.getItem(PROFILE_PAGE_KEY)); } catch (e) { /* not readable: nothing of it is shown either */ }
    if (!page || typeof page !== 'object') return;
    for (const field of PROFILE_PAGE_PUBLIC) delete page[field];
    storage.setItem(PROFILE_PAGE_KEY, JSON.stringify(page));
  }

  /**
   * Replace the account in this browser with a brand-new one: its warning first, held to agree (the
   * old account is gone without its recovery phrase, which the button beside this one shows), then a
   * new key, and its own 24 words to write down. What this browser kept of the old one goes too
   * (`forgetOldAccount`), so none of it is published under the new key.
   */
  async function replaceAccount() {
    // While the protected setup is on, the account is changed only in Chat, after its PIN.
    if (await root.settingsRefusedWhileProtected()) return;
    const t = (k) => root.i18n.t(k);
    if (!await root.holdConfirm(t('settings.account.replace_confirm_note'), {
      seconds: 5, confirmLabel: t('settings.account.replace_yes'), cancelLabel: t('common.cancel'),
    })) return;
    const words = await root.mnemonicFromSeed(root.crypto.getRandomValues(new Uint8Array(32)));
    await root.restoreIdentityFromMnemonic(words);
    forgetOldAccount(root.localStorage);
    // The page starts over as the new account, on its recovery phrase.
    root.sessionStorage.setItem('settings_new_account', '1');
    root.location.hash = '#account';
    root.location.reload();
  }

  const api = { asName, wellFormed, answerWords, createAccountSection };
  if (typeof module === 'object' && module && module.exports) { module.exports = api; return; }
  root.HosPageSession = pageSession;
  root.settingsReplaceAccount = replaceAccount;
  root.document.addEventListener('DOMContentLoaded', () => {
    createAccountSection({
      doc: root.document,
      storage: root.localStorage,
      t: (key, vars) => root.i18n.t(key, vars),
      session: pageSession,
      key: async () => {
        const id = await pageIdentity();
        return id ? id.dilithiumPublicHex : '';
      },
    }).mount();
    // My own key's fingerprint (2026-11-21, the owner branch's fifth review, H1): the groups an owner
    // who names me asks me to read out, from here (/shared/own-fingerprint.js).
    pageIdentity().then((id) => { if (id && root.HosOwnFingerprint) root.HosOwnFingerprint.showOnSettings(); });
    if (root.sessionStorage.getItem('settings_new_account')) {
      root.sessionStorage.removeItem('settings_new_account');
      root.settingsOpenSeed();
    }
  });
})(typeof window !== 'undefined' ? window : globalThis);
