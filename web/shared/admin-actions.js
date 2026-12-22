// ── admin-actions.js ──────────────────────────────────────────────────────
// The server's admin action registry, from a web page (2026-10-22;
// docs/design/in-app-ops.md, the north star; the relay half is
// src/relay/admin/). The registry (data/admin/actions.json, served at
// GET /api/admin/actions) lists every action a server's admins and
// moderators can take; POST /api/admin/actions/run runs one, signed with the
// person's Dilithium3 key over the words `adminRunPurpose` builds, which are
// the relay's `run_purpose`: "admin_action", the action's id, and the BLAKE3
// of the exact inputs text. scripts/tests/admin-actions-web.test.js holds the
// two to the same example (the registry's `signing.example`).
//
// The pure rules (the purpose, the chat text, the confirm word, the inputs
// from a form, a masked secret in words) are here and tested in Node; the
// page's panels are web/pages/server-settings-console.js. The desktop app has the same
// panels (src/gui/pages/server_settings/).
//
// A classic script in the browser (window.HosAdminActions), a CommonJS
// module under Node. Needs /shared/blake3.js (HosBlake3) in the browser, and
// /shared/pq-relay-auth.js (getPqSignedAuth) to run anything. The words are the desktop app's, by key
// (/shared/i18n.js, asked when a rule is used).
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  const B3 = (typeof module === 'object' && module && module.exports)
    ? require('./blake3.js')
    : root.HosBlake3;

  /** A word by its key: the page's own i18n, or the English table where there is none (the tests). */
  function say(key, vars) {
    if (root.i18n && typeof root.i18n.t === 'function') return root.i18n.t(key, vars);
    let cur = root.HOS_I18N_EN;
    if (!cur && typeof module === 'object' && module && module.exports) cur = require('../../data/i18n/en.json');
    for (const part of key.split('.')) cur = cur && typeof cur === 'object' ? cur[part] : undefined;
    if (typeof cur !== 'string') return key;
    return cur.replace(/\{\{(\w+)\}\}/g, (m, name) => (vars && vars[name] !== undefined ? String(vars[name]) : m));
  }

  /** A counted line by its key: `.one` for exactly one, else `.other`. */
  function sayN(key, n, vars) {
    if (root.i18n && typeof root.i18n.tn === 'function') return root.i18n.tn(key, n, vars);
    return say(key + (n === 1 ? '.one' : '.other'), Object.assign({ n }, vars));
  }

  /** The words a run signs (before "\n<timestamp>"). */
  function adminRunPurpose(action, inputsText) {
    const bytes = new TextEncoder().encode(String(inputsText));
    return 'admin_action\n' + action + '\n' + B3.toHex(B3.hash(bytes));
  }

  /** The chat command an action names, its inputs filled in, an empty one leaving no gap. */
  function adminChatText(action, inputs) {
    if (!action || !action.chat) return null;
    const words = action.chat.split(/\s+/).filter(Boolean).map(function (w) {
      const m = /^\{(.+)\}$/.exec(w);
      if (!m) return w;
      const v = inputs ? inputs[m[1]] : undefined;
      if (v === undefined || v === null) return '';
      return String(v).trim();
    }).filter(function (w) { return w !== ''; });
    return words.join(' ');
  }

  /** Whether an action cannot be undone and needs its confirm word typed. */
  function adminNeedsConfirm(action) {
    return !!action && action.danger === 'destructive';
  }

  /** Whether what was typed is the action's confirm word (trimmed, exact). */
  function adminConfirmOk(action, typed) {
    if (!adminNeedsConfirm(action)) return true;
    return String(typed || '').trim() === String(action.confirm_word || 'CONFIRM');
  }

  /**
   * A form's values as the inputs the action takes: numbers as numbers, an
   * unticked box as false, empty boxes left out. { ok, inputs } or { ok: false, error }.
   */
  function adminInputsFromForm(action, values) {
    const out = {};
    for (const i of (action.inputs || [])) {
      const raw = values ? values[i.name] : undefined;
      if (i.kind === 'bool') {
        out[i.name] = raw === true || raw === 'true';
        continue;
      }
      const text = raw === undefined || raw === null ? '' : String(raw).trim();
      if (!text) {
        if (i.required) return { ok: false, error: say('server_settings.all_actions.needed', { label: i.label }) };
        continue;
      }
      if (i.kind === 'number') {
        if (!/^-?\d+$/.test(text)) return { ok: false, error: say('server_settings.all_actions.not_a_number', { label: i.label }) };
        out[i.name] = parseInt(text, 10);
      } else {
        out[i.name] = text;
      }
    }
    return { ok: true, inputs: out };
  }

  /** A masked secret from the server ({set, host, ends}) in words: "discord.com, ends ab12". */
  function adminMaskedWords(m) {
    if (!m || m.set !== true) return say('server_settings.alerts.not_set');
    const host = m.host || '';
    const ends = m.ends || '';
    if (host && ends) return say('server_settings.alerts.host_ends', { host, ends });
    if (host) return host;
    if (ends) return say('server_settings.alerts.ends', { ends });
    return say('server_settings.alerts.set');
  }

  /** "3 min ago" for a time in milliseconds since 1970. */
  function adminTimeAgo(ms, now) {
    const s = Math.max(0, Math.floor(((now || Date.now()) - ms) / 1000));
    if (s < 60) return say('server_settings.admin_api.just_now');
    if (s < 3600) return say('server_settings.admin_api.minutes_ago', { n: Math.floor(s / 60) });
    if (s < 86400) return say('server_settings.admin_api.hours_ago', { n: Math.floor(s / 3600) });
    return sayN('server_settings.admin_api.days_ago', Math.floor(s / 86400));
  }

  /** "2 h" for a span in seconds. */
  function adminSpan(secs) {
    if (secs < 60) return say('server_settings.admin_api.seconds', { n: secs });
    if (secs < 3600) return say('server_settings.admin_api.minutes', { n: Math.floor(secs / 60) });
    if (secs < 86400) return say('server_settings.admin_api.hours', { n: Math.floor(secs / 3600) });
    return sayN('server_settings.admin_api.days', Math.floor(secs / 86400));
  }

  /** How a federation peer is doing, in words (the desktop's peer_state_words). */
  function adminPeerState(p) {
    // An admin's pause (the peer left out of federation), never the link's automatic hold-back.
    if (p.paused) return say('server_settings.federation.paused_by_admin');
    // last_seen moves on every status change and, while a link is up, on every message from the
    // peer: "last heard" while linked, "since" for the status it has otherwise.
    const ago = p.last_seen ? adminTimeAgo(p.last_seen) : null;
    if (p.linked) {
      const span = p.linked_secs != null ? adminSpan(p.linked_secs) : null;
      if (span && ago) return say('server_settings.federation.linked_for_heard', { span, ago });
      if (span) return say('server_settings.federation.linked_for', { span });
      if (ago) return say('server_settings.federation.linked_heard', { ago });
      return say('server_settings.federation.linked');
    }
    // The relay's own word for the link; one with no words here is shown as it came.
    const known = { online: 'server_settings.federation.status_online', unreachable: 'server_settings.federation.status_unreachable', unknown: 'server_settings.federation.status_unknown' }[p.status || 'unknown'];
    const status = known ? say(known) : p.status;
    if ((p.trust_tier || 0) < 2) {
      return ago ? say('server_settings.federation.not_linked_since_low_trust', { status, ago })
        : say('server_settings.federation.not_linked_low_trust', { status });
    }
    return ago ? say('server_settings.federation.not_linked_since', { status, ago })
      : say('server_settings.federation.not_linked', { status });
  }

  /**
   * The link's own state in words (the `link` object the relay serves, federation_log.rs
   * peer_view; the desktop's link_words): its flow (normally, slowed, or held back automatically
   * for sending too fast, which is not an admin's pause), how often it was held back, what was
   * missed or set aside, how far this server read the peer's log. Null with no link state.
   */
  function adminPeerLink(p) {
    const flow = p && p.link && p.link.flow;
    if (!flow || typeof flow !== 'object') return null;
    const parts = [flow.state === 'paused' ? say('server_settings.federation.flow_paused')
      : flow.state === 'slowed' ? say('server_settings.federation.flow_slowed') : say('server_settings.federation.flow_normal')];
    if (flow.pauses > 0) parts.push(sayN('server_settings.federation.held_back', flow.pauses));
    if (flow.missed > 0) parts.push(sayN('server_settings.federation.messages_missed', flow.missed));
    if (flow.set_aside > 0) parts.push(say('server_settings.federation.set_aside', { n: flow.set_aside }));
    const seq = p.link.cursor && p.link.cursor.seq;
    if (typeof seq === 'number') parts.push(say('server_settings.federation.read_log', { seq }));
    return say('server_settings.federation.link_line', { parts: parts.join(say('common.long_list_separator')) });
  }

  /** GET /api/admin/actions. */
  async function adminFetchRegistry() {
    const res = await fetch('/api/admin/actions', { cache: 'no-cache' });
    if (res.status === 404) throw new Error(say('server_settings.admin_api.older_list'));
    if (!res.ok) throw new Error(say('server_settings.admin_api.answered', { code: res.status }));
    return await res.json();
  }

  /**
   * Run one action, signed. Resolves to the server's answer ({ok, message,
   * data}); rejects with the server's reason in words.
   */
  async function adminRun(action, inputs, confirm) {
    const text = JSON.stringify(inputs || {});
    if (typeof root.getPqSignedAuth !== 'function') throw new Error(say('server_settings.admin_api.no_signing'));
    const auth = await root.getPqSignedAuth(adminRunPurpose(action, text));
    if (!auth) throw new Error(say('server_settings.admin_api.no_identity_browser'));
    const body = { key: auth.key, timestamp: auth.timestamp, sig: auth.sig, action: action, inputs: text };
    if (confirm) body.confirm = confirm;
    const res = await fetch('/api/admin/actions/run', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(body),
    });
    let data = null;
    try { data = await res.json(); } catch (e) { data = null; }
    if (!res.ok || !data || data.ok === false) {
      const why = data && data.error ? data.error
        : (res.status === 404 ? say('server_settings.admin_api.older_actions') : say('server_settings.admin_api.answered', { code: res.status }));
      throw new Error(why);
    }
    return data;
  }

  const api = {
    adminRunPurpose, adminChatText, adminNeedsConfirm, adminConfirmOk, adminInputsFromForm,
    adminMaskedWords, adminTimeAgo, adminSpan, adminPeerState, adminPeerLink, adminFetchRegistry, adminRun,
  };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  else root.HosAdminActions = api;
})(typeof globalThis !== 'undefined' ? globalThis : this);
