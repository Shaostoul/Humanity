// ── settings-privacy.js ───────────────────────────────────────────────────
// Settings > Privacy on the website (BUG-237, 2026-11-03): the privacy levels and the two
// switches, as the desktop app's Settings > Privacy has them (src/gui/pages/privacy.rs
// draw_privacy_content), in the same words by key. Until then the website showed the level only
// once, at the first chat, and had no presence switch, so a person on the website could not
// become harder to see later. Protect the users (CLAUDE.md, 2026-10-09): the way back to Private
// is always this one page.
//
// What each control does (the levels and how a choice is kept: /shared/privacy-tiers.js):
//  - a level sets both switches at once and is kept as the level last used, exactly as the chat's
//    first-connect chooser does; the one that says what the switches say now is lit, and none is when
//    the person set them to something no level says;
//  - "Show others when I am online" keeps the presence choice in this browser and tells this
//    server at once ({"type":"privacy_update","hide_presence":b}) on this page's own signed-in
//    connection (/shared/relay-session.js), when this browser holds a readable key; with the key
//    locked an open chat tab tells its server (chat-privacy.js, the storage event), and the chat
//    tells every server the next time it connects to it;
//  - "List me in the public member directory" records the choice in the profile the chat sends
//    (as the website's Profile page does): at once if the chat is open in another tab,
//    otherwise the next time it is opened.
// The line under the switches says which of these happened, then the server's own answer.
//
// A classic script in the browser (it mounts itself on #sec-privacy) and a CommonJS module under
// Node, where scripts/tests/privacy-web.test.js drives createPrivacySection with a stand-in page.
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  const P = root.HosPrivacyTiers || (typeof module === 'object' && module && module.exports ? require('../shared/privacy-tiers.js') : null);

  /**
   * The section. `d`: doc (with getElementById and createElement), storage (localStorage), fetch,
   * i18n (t, has, hint; or null), changes (HosProfileChanges, or null) and makeSession() ->
   * Promise<a relay session, or null when this browser has no readable key>.
   */
  function createPrivacySection(d) {
    const doc = d.doc;
    const el = (id) => doc.getElementById(id);
    const words = (key, vars) => (d.i18n ? d.i18n.t(key, vars) : key);
    const state = {
      tiers: [],
      session: null,
      sessionAsked: false,
      pending: null,  // the presence frame waiting for the sign-in, the latest choice only
      status: '',     // the key the status line shows
      awaiting: false, // a frame went out and the server has not answered it yet
      answerTimer: null,
    };

    // The server answers a presence change only when it CHANGED what it holds (handlers/presence.rs,
    // 2026-11-22: it used to answer every repeat, and each reconnect of a desktop or phone added
    // another line). So a choice the server already had gets no answer: after this long the page says
    // so, instead of "Telling this server..." for ever.
    const ANSWER_WAIT_MS = 5000;

    /** A frame was sent: wait for the server's answer, or say it already had this choice. */
    function awaitAnswer() {
      state.awaiting = true;
      if (state.answerTimer && d.clearTimeout) d.clearTimeout(state.answerTimer);
      state.answerTimer = d.setTimeout ? d.setTimeout(() => {
        if (!state.awaiting) return;
        state.awaiting = false;
        say('privacy.web_presence_unchanged');
      }, ANSWER_WAIT_MS) : null;
    }

    function say(key, vars) {
      state.status = key || '';
      const line = el('privacy-status');
      if (line) line.textContent = key ? words(key, vars) : '';
    }

    /** The levels side by side, and behind the ? of their line what each one does. */
    function renderLevels() {
      const host = el('privacy-tier-cards'), says = el('privacy-level-says');
      if (!host) return;
      const hidden = P.presenceHidden(d.storage) !== false, listed = P.directoryListed(d.storage);
      const lit = state.tiers.find((x) => !!x.hide_presence === hidden && !!x.directory_unlisted !== listed);
      if (host.children.length !== state.tiers.length) {
        host.textContent = '';
        for (const tier of state.tiers) {
          const b = doc.createElement('button');
          b.type = 'button';
          b.className = 'view-toggle-seg';
          b.setAttribute('data-tier', tier.id);
          b.textContent = words(tier.name);
          if (d.i18n) d.i18n.hint(b, 'privacy.level_hint');
          b.addEventListener('click', () => { useLevel(tier.id); });
          host.appendChild(b);
        }
        if (says) says.textContent = '';
        for (const tier of says ? state.tiers : []) {
          const line = doc.createElement('span'), name = doc.createElement('b');
          name.textContent = words(tier.name) + ': ';
          line.appendChild(name);
          const what = doc.createElement('span');
          what.textContent = words('common.two_sentences', { first: words(tier.tagline), second: words(tier.description) });
          line.appendChild(what);
          says.appendChild(line);
        }
      }
      for (const b of Array.from(host.children)) b.setAttribute('aria-pressed', String(!!lit && b.getAttribute('data-tier') === lit.id));
    }

    /** Both switches as this browser keeps them; presence never chosen shows as hidden, as a
     *  server keeps an account that never chose (fail-private), and the directory never chosen
     *  shows unticked, as every server leaves that person out of it (BUG-241, 2026-11-03). */
    function renderSwitches() {
      const presence = el('privacy-presence');
      if (presence) presence.checked = P.presenceHidden(d.storage) === false;
      const directory = el('privacy-directory');
      if (directory) directory.checked = P.directoryListed(d.storage);
    }

    function render() {
      renderLevels();
      renderSwitches();
    }

    function onSessionEvent(ev, st) {
      if (ev.type === 'state') {
        if (st.status === 'bound' && state.pending) {
          const frame = state.pending;
          state.pending = null;
          if (state.session.send(frame)) awaitAnswer();
        } else if (st.status === 'refused' && state.pending) {
          state.pending = null;
          say('privacy.web_not_sent', { why: st.refusal });
        } else if (st.status === 'no_identity' && state.pending) {
          state.pending = null;
          say('privacy.web_no_identity');
        }
      } else if (ev.type === 'frame') {
        const answer = P.presenceAnswer(ev.msg);
        if (answer) state.awaiting = false;
        if (answer === 'hidden') say('privacy.web_presence_hidden_done');
        else if (answer === 'shown') say('privacy.web_presence_shown_done');
      }
    }

    async function session() {
      if (!state.sessionAsked) {
        state.sessionAsked = true;
        try { state.session = d.makeSession ? await d.makeSession() : null; } catch (e) { state.session = null; }
        if (state.session) state.session.subscribe(onSessionEvent);
      }
      return state.session;
    }

    /** Tell this server the presence choice, on this page's own signed-in connection. */
    async function tellServer(frame) {
      say('privacy.web_saved_sending');
      const s = await session();
      if (!s) {
        say('privacy.web_no_identity');
        return;
      }
      if (s.state.status === 'bound' && s.send(frame)) {
        awaitAnswer();
        return;
      }
      state.pending = frame;
      await s.start();
    }

    /** A level, pressed. */
    async function useLevel(id) {
      const tier = P.tierById(state.tiers, id);
      if (!tier) return;
      const frame = P.applyTier(d.storage, tier, d.changes || null);
      render();
      await tellServer(frame);
    }

    /** "Show others when I am online", changed. */
    async function setPresenceVisible(visible) {
      const frame = P.setPresence(d.storage, !visible);
      renderLevels();
      await tellServer(frame);
    }

    /** "List me in the public member directory", changed. */
    function setListed(listed) {
      P.setDirectory(d.storage, !!listed, d.changes || null);
      renderLevels();
      say('privacy.web_directory_saved');
    }

    async function mount() {
      const loaded = await P.loadTiers(d.fetch, d.i18n && d.i18n.has ? (k) => d.i18n.has(k) : null);
      state.tiers = loaded.tiers;
      render();
      const presence = el('privacy-presence');
      if (presence) presence.addEventListener('change', () => { setPresenceVisible(!!presence.checked); });
      const directory = el('privacy-directory');
      if (directory) directory.addEventListener('change', () => { setListed(!!directory.checked); });
      return state;
    }

    return { mount, render, useLevel, setPresenceVisible, setListed, state };
  }

  /** The browser's own page: a signed-in session made only when a change is sent. */
  function mountInBrowser() {
    if (!root.document || !root.document.getElementById('sec-privacy')) return null;
    const section = createPrivacySection({
      doc: root.document,
      storage: root.localStorage,
      fetch: (url) => root.fetch(url),
      i18n: root.i18n || null,
      changes: root.HosProfileChanges || null,
      setTimeout: (f, ms) => root.setTimeout(f, ms),
      clearTimeout: (t) => root.clearTimeout(t),
      makeSession: root.HosPageSession, // the page's one connection (settings-account.js)
    });
    section.mount();
    // The chat in another tab used a level or adopted the server's copy of the profile: show it.
    if (typeof root.addEventListener === 'function') {
      root.addEventListener('storage', (e) => {
        if (e && (e.key === P.TIER_KEY || e.key === P.PRESENCE_KEY || e.key === P.PROFILE_KEY)) section.render();
      });
    }
    return section;
  }

  const api = { createPrivacySection };
  if (typeof module === 'object' && module && module.exports) {
    module.exports = api;
  } else {
    root.createPrivacySection = createPrivacySection;
    if (root.document && root.document.readyState === 'loading') root.document.addEventListener('DOMContentLoaded', mountInBrowser);
    else mountInBrowser();
  }
})(typeof globalThis !== 'undefined' ? globalThis : this);
