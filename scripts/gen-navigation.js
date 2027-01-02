#!/usr/bin/env node
/**
 * gen-navigation.js: the website's top menu, from data/gui/navigation.json (docs/design/navigation.md,
 * rung 1, 2026-11-03).
 *
 * data/gui/navigation.json is the one menu for both apps: the desktop app reads it directly
 * (src/gui/navigation.rs), the website through this script, which writes the part the website
 * draws into web/shared/shell.js, between the BEGIN and END GENERATED NAVIGATION lines, with each
 * entry's English words from data/i18n/en.json. Why a written copy and not a fetch: shell.js builds
 * the menu the moment a page loads, before any fetch could answer, and the desktop app's offline
 * copy of the website (scripts/bundle-web.js) carries web/ and not data/; i18n-en.js is the same
 * arrangement for the words (scripts/gen-i18n.js).
 *
 * Until rung 5 the website draws `today_row.web` (what its single row shows until it draws the two
 * rows the desktop app has since rung 2): each group's CSS class and its tabs, each tab's address,
 * icon (a name in web/shared/icons.js; `humanity` is the brand H), words (`web_label`'s key where
 * the website's tab still says something other than the entry's words, else the entry's) and the
 * key the page lights it by (`web_active`, else its id).
 *
 * Since 2026-12-01 (docs/design/navigation-redesign.md section 11) it also writes what the phone's
 * one-row bar and the /menu page draw (webNav): every page with a website address under its
 * category (NAV_TREE), the outside pages with words (NAV_OUTSIDE), the breadcrumb's home and
 * separators, the Menu's chapters after the categories, and the bar's own words (NAV_WORDS).
 *
 * It refuses a file the website cannot draw, naming the entry (the desktop's own rules, pages
 * included, are src/gui/navigation.rs's): an id twice, a word key en.json lacks, an icon icons.js
 * does not have, an address that does not start with /, a row naming no entry or one with no
 * address. Never edit the block by hand: edit the data file (or a word in en.json) and run this.
 * scripts/tests/navigation-web.test.js fails while the block is out of date.
 *
 * Usage:
 *   node scripts/gen-navigation.js           # rewrite the block in web/shared/shell.js
 *   node scripts/gen-navigation.js --check   # exit 1 when it is out of date
 */
'use strict';

const fs = require('fs');
const path = require('path');
const vm = require('vm');

const ROOT = path.resolve(__dirname, '..');
const NAV_PATH = path.join(ROOT, 'data', 'gui', 'navigation.json');
const EN_PATH = path.join(ROOT, 'data', 'i18n', 'en.json');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const NOTICES_PATH = path.join(ROOT, 'data', 'notifications', 'notifications.json');
const SHELL_PATH = path.join(WEB, 'shared', 'shell.js');
const ICONS_PATH = path.join(WEB, 'shared', 'icons.js');

/** Where a desktop-only page sends the website's visitor: the desktop app's Download page. */
const DOWNLOAD = '/download';

const BEGIN = '  // BEGIN GENERATED NAVIGATION';
const END = '  // END GENERATED NAVIGATION';

/** en.json's words for a dotted key, or undefined. */
function word(en, key) {
  let v = en;
  for (const part of String(key).split('.')) v = v && typeof v === 'object' ? v[part] : undefined;
  return typeof v === 'string' ? v : undefined;
}

/** The icon names web/shared/icons.js draws. */
function iconNames(iconsText) {
  const win = {};
  const ctx = {
    window: win,
    localStorage: { getItem: () => null, setItem() {} },
    document: { documentElement: { style: { setProperty() {} } } },
  };
  vm.createContext(ctx);
  vm.runInContext(iconsText, ctx, { filename: 'icons.js' });
  return new Set(win.hosIconNames ? win.hosIconNames() : []);
}

/** Every entry of the file: each category, its items, then what is outside the rows. */
function places(nav) {
  const out = [];
  for (const c of nav.categories || []) {
    out.push(c);
    for (const i of c.items || []) out.push(i);
  }
  for (const o of nav.outside || []) out.push(o);
  return out;
}

/**
 * The website's row from the file's text, checked: [{ cls, tabs: [{ id, href, icon, label, key, active }] }].
 * Throws an Error naming the entry when the website cannot draw it.
 */
function webRow(navText, enText, iconsText) {
  const nav = JSON.parse(navText);
  const en = JSON.parse(enText);
  const icons = iconNames(iconsText);
  const byId = new Map();
  const addresses = new Set();
  for (const p of places(nav)) {
    const who = 'the entry `' + p.id + '`';
    if (typeof p.id !== 'string' || !/^[a-z0-9_]+$/.test(p.id)) throw new Error(who + ': an id is lower-case letters, digits and _');
    if (byId.has(p.id)) throw new Error(who + ' is in the file twice');
    byId.set(p.id, p);
    for (const what of ['label', 'hint']) {
      if (p[what] !== undefined && p[what] !== null && word(en, p[what]) === undefined) {
        throw new Error(who + ': its ' + what + ' `' + p[what] + '` is not a key in data/i18n/en.json');
      }
    }
    if (p.icon !== undefined && p.icon !== null && p.icon !== 'humanity' && !icons.has(p.icon)) {
      throw new Error(who + ': its icon `' + p.icon + '` is not in web/shared/icons.js');
    }
    if (p.web !== undefined && p.web !== null) {
      if (typeof p.web !== 'string' || !p.web.startsWith('/')) throw new Error(who + ': the website address `' + p.web + '` does not start with /');
      if (addresses.has(p.web)) throw new Error(who + ': the website address `' + p.web + '` is another entry\'s already');
      addresses.add(p.web);
    }
  }
  const today = (nav.today_row && nav.today_row.web) || [];
  const activeOf = (nav.today_row && nav.today_row.web_active) || {};
  const labelOf = (nav.today_row && nav.today_row.web_label) || {};
  const shown = new Set();
  const row = today.map((g) => {
    if (typeof g.class !== 'string' || !g.class.trim()) throw new Error('today\'s website row has a group with no class');
    return {
      cls: g.class,
      tabs: (g.items || []).map((id) => {
        const p = byId.get(id);
        if (!p) throw new Error('today\'s website row names `' + id + '`, which is no entry');
        if (!p.web || !p.label || !p.icon) throw new Error('today\'s website row names `' + id + '`, which has no website address, no words or no icon');
        if (shown.has(id)) throw new Error('today\'s website row shows `' + id + '` twice');
        shown.add(id);
        const key = labelOf[id] || p.label;
        return { id, href: p.web, icon: p.icon, label: word(en, key), key, active: activeOf[id] || id };
      }),
    };
  });
  for (const id of Object.keys(activeOf)) {
    if (!shown.has(id)) throw new Error('today\'s website row: web_active names `' + id + '`, which is not in that row');
  }
  for (const [id, key] of Object.entries(labelOf)) {
    if (!shown.has(id)) throw new Error('today\'s website row: web_label names `' + id + '`, which is not in that row');
    if (word(en, key) === undefined) throw new Error('today\'s website row: web_label gives `' + id + '` the key `' + key + '`, which is not in data/i18n/en.json');
  }
  return row;
}

/**
 * The keys the phone's one-row bar says before i18n.js has loaded (shell.js builds the bar as the
 * page loads): their English is written into the block as NAV_WORDS, and each element also carries
 * its key, so a translation replaces the words once i18n.js runs.
 */
const BAR_KEYS = [
  'nav.back', 'nav.back_hint', 'nav.back_none_hint', 'nav.forward', 'nav.forward_hint', 'nav.forward_none_hint',
  'nav.menu', 'nav.menu_name', 'nav.menu_hint', 'nav.leave_voice', 'nav.settings', 'tour.settings_start',
  'nav.breadcrumb_name', 'nav.breadcrumb_home', 'nav.breadcrumb_home_hint', 'nav.breadcrumb_parent_hint',
  'nav.breadcrumb_more', 'nav.breadcrumb_more_hint', 'nav.breadcrumb_current',
  'nav.in_desktop_app', 'nav.in_desktop_app_hint',
  // The ? at the end of a setting's line (shell.js addMore).
  'settings.more.about_this',
  // The language button (shell.js navLanguageButton, 13.24, 2026-12-22).
  'nav.language', 'nav.language_hint', 'common.label_value', 'common.clause_separator',
  // Download, beside Play, and the question mark at the end of System's column (13.33, 2026-12-28).
  'nav.download', 'nav.download_hint', 'nav.show_names', 'nav.show_names_hint', 'menu.help',
  // The button to Organisations, by its short name (13.36).
  'nav.orgs',
  // The size button and its panel (shell.js navSizeButton, 13.32, 2026-12-25).
  'settings.font_size', 'size_button.hint', 'size_button.smaller', 'size_button.smaller_hint', 'size_button.larger',
  'size_button.larger_hint', 'size_button.size_hint', 'size_button.at_once', 'size_button.sample',
  // The four corners' (web/shared/shell.js navCorners, 2026-12-17): the clock, the bottom
  // bar's name, the Menu's realm notes and the WIP badge with the warning it opens.
  'realm.clock_format', 'realm.clock_utc', 'realm.clock_label', 'realm.clock_hint',
  'realm.bottom_bar_name', 'realm.view_note', 'realm.all_note',
  // The help button and panel, and the header buttons' look (shell.js, GitHub #96, 2026-12-22).
  'keymap.close_help', 'help.got_it', 'help.keyboard', 'help.key_close', 'help.look_up_word',
  'help.no_guide', 'help.no_shortcuts', 'help.open', 'help.button_hint', 'help.page_title',
  'nav.button_style_both', 'nav.button_style_icon', 'nav.button_style_text',
  // More, at the end of a corner's buttons (13.22, 2026-12-21).
  'nav.more', 'realm.more_hint', 'realm.parts_label',
  'wip.badge', 'wip.label', 'wip.badge_hint', 'wip.badge_heading', 'wip.line', 'wip.more', 'wip.more_hint', 'wip.version',
  // The strip's mute and its menu (BUG-586: the strip's word() gave these as keys before i18n.js).
  'wip.mute', 'wip.mute_hint', 'wip.muted', 'wip.muted_hint', 'wip.muted_session', 'wip.muted_until',
  'wip.show_again', 'wip.show_again_hint', 'wip.mute_unavailable',
  // The chat button and the chat box (shell.js, 13.17, 2026-12-18): drawn as the page loads too.
  'chat_box.button', 'chat_box.button_hint', 'chat_box.button_hint_chat', 'chat_box.button_hint_phone', 'chat_box.button_hint_corners',
  // The bell beside the WIP badge (shell.js, 13.28, 2026-12-23).
  'notifications.channel', 'notifications.bell_hint',
  'chat_box.button_notices', 'chat_box.unread_conversations', 'chat_box.close_hint', 'chat_box.open_in_chat',
  'chat_box.open_in_chat_hint', 'chat_box.resize_left_hint', 'chat_box.resize_top_hint', 'chat_box.unread',
  'chat_box.unread_hint',
  // The note a throw nobody caught shows (shell.js [error-banner], BUG-589, 2026-12-20): it can come
  // before i18n.js has loaded.
  'error_banner.line', 'error_banner.dismiss', 'error_banner.dismiss_hint', 'error_banner.what_failed',
  'error_banner.what_failed_at', 'error_banner.why_shown',
];

/**
 * What the website's breadcrumb and Menu page draw (docs/design/navigation-redesign.md section 11,
 * 2026-12-01), from the file's text, checked:
 *  - tree: each category with a website address, its page and the items that have one, in the
 *    file's order: { id, href, icon, label, key, hint, hintKey, items: [same, no items] }. An item
 *    with no website page (the desktop-only ones, and the pages not built yet) is left out: a row
 *    shows only pages that exist, as on the desktop. A category that is `desktop_only` (Cheats,
 *    2026-12-11) is in the tree with `desktop: true`, opening /download and no items: the Menu page
 *    lists it dimmed with "In the desktop app" (nav.in_desktop_app), and no path ever names it.
 *  - outside: the entries outside the rows that have a website address and words (the Menu page,
 *    Onboarding), so the path can name them.
 *  - sizes (what the size button's panel offers) and groups (what the bell counts apart).
 *  - separators, home (the category the H opens), sep (the default separator's id), chapters
 *    (the Menu's chapters after the categories) and words (BAR_KEYS' English).
 * An entry's words are the website's (today_row.web_label, as the tab row shows them,
 * with `<web_label>_hint` where en.json has it), except where those words are the path's own Home
 * (nav.breadcrumb_home): then its own, so the path never says Home for two places.
 */
function webNav(navText, enText, noticesText) {
  const nav = JSON.parse(navText);
  const en = JSON.parse(enText);
  const today = nav.today_row || {};
  const labelOf = today.web_label || {};
  const homeWords = word(en, 'nav.breadcrumb_home');
  const need = (key, who) => {
    const w = word(en, key);
    if (w === undefined) throw new Error(who + ': `' + key + '` is not a key in data/i18n/en.json');
    return w;
  };
  const entry = (p) => {
    let key = p.label;
    let hintKey = p.hint;
    const webKey = labelOf[p.id];
    if (webKey && word(en, webKey) !== homeWords) {
      key = webKey;
      if (word(en, webKey + '_hint') !== undefined) hintKey = webKey + '_hint';
    }
    const who = 'the entry `' + p.id + '`';
    return {
      id: p.id, href: p.web, icon: p.icon || '', label: need(key, who), key,
      hint: hintKey ? need(hintKey, who) : '', hintKey: hintKey || '',
    };
  };
  // A category's colour, the theme's (theme.css --nav-cat-*): the line under its chapter on the Menu page.
  const colourOf = (c) => {
    if (!/^nav_cat_[a-z_]+$/.test(c.colour || '')) throw new Error('the entry `' + c.id + '` has no page category colour (nav_cat_*): ' + c.colour);
    return '--' + c.colour.replace(/_/g, '-');
  };
  const tree = (nav.categories || []).filter((c) => c.web || c.desktop_only).map((c) => {
    if (c.desktop_only) {
      if (c.web) throw new Error('the entry `' + c.id + '` is on the desktop only, so it has no website address');
      const e = entry(Object.assign({}, c, { web: DOWNLOAD }));
      e.desktop = true;
      e.colour = colourOf(c);
      e.items = [];
      return e;
    }
    const e = entry(c);
    e.colour = colourOf(c);
    e.items = (c.items || []).filter((i) => i.web).map(entry);
    return e;
  });
  // (Not the front page: a path names it by the H at its start, alone there.)
  const outside = (nav.outside || []).filter((o) => o.web && o.label && o.web !== '/').map(entry);
  const b = nav.breadcrumb || {};
  const separators = (b.separators || []).map((s) => {
    const who = 'the separator `' + s.id + '`';
    if (typeof s.text !== 'string' || !s.text) throw new Error(who + ' has no text');
    return { id: s.id, text: s.text, label: need(s.label, who), key: s.label, hint: need(s.hint, who), hintKey: s.hint };
  });
  if (!separators.some((s) => s.id === b.default_separator)) throw new Error('breadcrumb: the default separator `' + b.default_separator + '` is not in its list');
  if (!tree.some((c) => c.id === b.home)) throw new Error('breadcrumb: home `' + b.home + '` is no category with a website address');
  // `realm`: with the corners, the realm whose table of contents the chapter closes (13.19).
  const realmIds = new Set(((nav.realms && nav.realms.list) || []).map((r) => r.id));
  const chapters = ((nav.menu && nav.menu.chapters_after) || []).map((c) => {
    const who = 'the Menu chapter `' + c.id + '`';
    if (c.realm !== undefined && !realmIds.has(c.realm)) throw new Error(who + ': realm `' + c.realm + '` is no realm');
    return { id: c.id, kind: c.kind, label: need(c.label, who), key: c.label, hint: need(c.hint, who), hintKey: c.hint, realm: c.realm || '' };
  });
  const words = {};
  for (const k of BAR_KEYS) words[k] = need(k, 'the bar');
  const groups = noticeGroups(noticesText || read(NOTICES_PATH));
  for (const g of groups) words[g.count] = need(g.count, 'the notices\' group `' + g.id + '`');
  const sizes = (nav.sizes && nav.sizes.offered) || [];
  if (!sizes.length || !sizes.every((s, i) => s >= 100 && s <= 200 && (!i || s > sizes[i - 1]))) throw new Error('sizes: the smallest first, each from 100 to 200: ' + JSON.stringify(sizes));
  return { tree, outside, separators, home: b.home, sep: b.default_separator, chapters, words, sizes, groups, realms: webRealms(nav, en, entry, need) };
}

/** The two groups the bell counts apart (data/notifications/notifications.json `groups`; 13.32): the first one's
 *  number stands above the bell, the second's below, each in its corner's colour. */
function noticeGroups(noticesText) {
  const groups = JSON.parse(noticesText).groups || [];
  if (groups.length !== 2) throw new Error('the notices have two groups, one above the bell and one below: ' + groups.length);
  return groups.map((g) => {
    if (!REALM_COLOURS.includes(g.colour)) throw new Error('the notices\' group `' + g.id + '`: the colour `' + g.colour + '` is none of ' + REALM_COLOURS.join(', '));
    return { id: g.id, colour: '--' + g.colour.replace(/_/g, '-'), count: g.count };
  });
}

/** The corners a realm may stand in, and the theme tokens a realm's colour may name (theme.css's --realm-*). */
const CORNERS = ['top_left', 'top_right', 'bottom_left', 'bottom_right'];
const REALM_COLOURS = ['realm_life', 'realm_system', 'realm_play', 'realm_society'];

/**
 * The four corners (docs/design/navigation-redesign.md 13.8, rung 8: the website's mirror, 2026-12-17),
 * from the file's `realms`: each realm's words, icon, corner, colour (the CSS custom property
 * gen-theme-css.js writes for its token) and its groups, each group's pages that the website has
 * (`entry`'s shape, as NAV_TREE's): a page with a website address as it is; a page the desktop has
 * and the website does not (desktop-only, or not on the website yet) dimmed, opening /download with
 * "In the desktop app" (`desktop: true`), as the Cheats category is; a page neither app has built
 * left out, as the desktop leaves it out (navigation.rs `desktop_realms`), and a group left with
 * none too. So a corner's pages are the desktop's, in the same number (2026-12-20: Play's section
 * holds its pages as buttons on both apps, and the website showed "Worlds", which the desktop has
 * not built, in place of the desktop's "Your home").
 * An item written `{ id, label, hint }` (the own-life category named for its page, 13.8) takes
 * those words, and its `icon` where it gives one. One with `parts` (13.23, navigation.rs
 * `NamedItem`) holds other entries folded into its button: `parts` in the shell is every one of
 * them, the item's own first by its own name, and the button opens the first the website has. The desktop's own rules (every page in one group, the corners and tokens known) are
 * src/gui/navigation.rs's; this refuses only what the website cannot draw.
 */
function webRealms(nav, en, entry, need) {
  const r0 = nav.realms;
  if (!r0) return { style: 'level', list: [], iconHeight: 44, namesWidth: 84, namesFrom: 1000 };
  const byId = new Map(places(nav).map((p) => [p.id, p]));
  const style = r0.label_style || 'level';
  if (style !== 'level' && style !== 'diagonal') throw new Error('realms: label_style `' + style + '` is neither level nor diagonal');
  const seen = new Set();
  const list = (r0.list || []).map((r) => {
    const who = 'the realm `' + r.id + '`';
    if (!CORNERS.includes(r.corner)) throw new Error(who + ': the corner `' + r.corner + '` is none of ' + CORNERS.join(', '));
    if (seen.has(r.corner)) throw new Error(who + ': another realm stands in the corner `' + r.corner + '` already');
    seen.add(r.corner);
    if (!REALM_COLOURS.includes(r.colour)) throw new Error(who + ': the colour `' + r.colour + '` is none of ' + REALM_COLOURS.join(', '));
    const groups = (r.groups || []).map((g) => {
      const items = [];
      for (const it of g.items || []) {
        const id = typeof it === 'string' ? it : it.id;
        const p = byId.get(id);
        if (!p) throw new Error(who + ': its group `' + g.id + '` names `' + id + '`, which is no entry');
        // The realm's own words for it, where it gives some (the own-life category: "Home plans"),
        // and never the top row's web_label then.
        const own = typeof it === 'string' ? null : it;
        const held = [];
        for (const pid of [id].concat((own && own.parts) || [])) {
          const q = byId.get(pid);
          if (!q) throw new Error(who + ': its group `' + g.id + '` folds in `' + pid + '`, which is no entry');
          if (q.web) held.push(entry(q));
          else if (q.page) { const d = entry(Object.assign({}, q, { web: DOWNLOAD })); d.desktop = true; held.push(d); }
        }
        if (!held.length) continue;
        const e = Object.assign({}, held.find((h) => !h.desktop) || held[0], { id });
        if (own) {
          const label = own.label || p.label;
          const hint = own.hint || p.hint;
          Object.assign(e, { label: need(label, who), key: label, hint: hint ? need(hint, who) : '', hintKey: hint || '', icon: own.icon || p.icon || '' });
        }
        if (held.length > 1) e.parts = held;
        items.push(e);
      }
      return { id: g.id, label: need(g.label, who), key: g.label, items };
    }).filter((g) => g.items.length);
    // 13.22: the realm's own page, which its corner opens: one of its own items, the website's
    // entry for it (its address, or /download for a page only the desktop has).
    const own = r.page ? (r.groups || []).some((g) => (g.items || []).some((it) => (typeof it === 'string' ? it : it.id) === r.page)) || (r.first || []).includes(r.page) : false;
    if (r.page && !own) throw new Error(who + ': its page `' + r.page + '` is none of its own items, and not in `first`');
    return {
      id: r.id, label: need(r.label, who), key: r.label, hint: need(r.hint, who), hintKey: r.hint,
      cornerHint: r.corner_hint ? need(r.corner_hint, who) : '', cornerHintKey: r.corner_hint || '', page: r.page || '', chat: r.chat_corner === true,
      icon: r.icon || '', corner: r.corner, colour: '--' + r.colour.replace(/_/g, '-'), groups,
      // 13.39: what its table of contents opens with: entries outside the rows, and its own page where its
      // corner is that page's one button (the Game page); those with a website address.
      first: (r.first || []).map((id) => {
        const o = (nav.outside || []).find((x) => x.id === id) || (id === r.page ? byId.get(id) : null);
        if (!o) throw new Error(who + ': `first` names `' + id + '`, which is no entry of `outside` and not its own page');
        return o;
      }).filter((o) => o.web).map(entry),
    };
  });
  // 13.25, 13.40: how tall each icon with its name stands at most in a corner's column.
  const tall = r0.icon_height === undefined ? 60 : r0.icon_height;
  if (!(tall >= 28 && tall <= 96)) throw new Error('realms: icon_height `' + r0.icon_height + '` is not a height from 28 to 96');
  // 13.36: the widest a column stands with each page's name under its icon.
  const names = r0.names_width === undefined ? 84 : r0.names_width;
  if (!(names >= 48 && names <= 200)) throw new Error('realms: names_width `' + r0.names_width + '` is not a width from 48 to 200');
  const from = r0.names_from === undefined ? 1000 : r0.names_from;
  if (!(from >= 0 && from <= 8000)) throw new Error('realms: names_from `' + r0.names_from + '` is not a width from 0 to 8000');
  return { style, list, iconHeight: tall, namesWidth: names, namesFrom: from };
}

/** The generated block, its BEGIN and END lines included. */
function block(row, web) {
  const q = (s) => JSON.stringify(String(s));
  const lines = [
    BEGIN + ' (scripts/gen-navigation.js, from data/gui/navigation.json and data/i18n/en.json: do not edit)',
    "  var NAV_SOURCE = 'data/gui/navigation.json'; // the file this is written from (tests/page_parity_lint.rs looks for this line)",
    '  var NAV_ROW = [',
  ];
  row.forEach((g, gi) => {
    lines.push('    { cls: ' + q(g.cls) + ', tabs: [');
    g.tabs.forEach((t, ti) => {
      lines.push(
        '      { id: ' + q(t.id) + ', href: ' + q(t.href) + ', icon: ' + q(t.icon) + ', label: ' + q(t.label) +
          ', key: ' + q(t.key) + ', active: ' + q(t.active) + ' }' + (ti < g.tabs.length - 1 ? ',' : '') +
          ' // i18n-exempt: en.json\'s words for its key',
      );
    });
    lines.push('    ] }' + (gi < row.length - 1 ? ',' : ''));
  });
  lines.push('  ];');
  if (web) {
    const EX = ' // i18n-exempt: en.json\'s words for its key';
    const one = (e) => '{ id: ' + q(e.id) + ', href: ' + q(e.href) + ', icon: ' + q(e.icon) + ', label: ' + q(e.label) +
      ', key: ' + q(e.key) + ', hint: ' + q(e.hint) + ', hintKey: ' + q(e.hintKey) + (e.desktop ? ', desktop: true' : '');
    lines.push('  // The breadcrumb and the Menu page (docs/design/navigation-redesign.md section 11): every page with a website address.');
    lines.push('  var NAV_TREE = [');
    web.tree.forEach((c, ci) => {
      lines.push('    ' + one(c) + (c.colour ? ', colour: ' + q(c.colour) : '') + ', items: [' + EX);
      c.items.forEach((i, ii) => lines.push('      ' + one(i) + ' }' + (ii < c.items.length - 1 ? ',' : '') + EX));
      lines.push('    ] }' + (ci < web.tree.length - 1 ? ',' : ''));
    });
    lines.push('  ];');
    lines.push('  var NAV_OUTSIDE = [');
    web.outside.forEach((o, i) => lines.push('    ' + one(o) + ' }' + (i < web.outside.length - 1 ? ',' : '') + EX));
    lines.push('  ];');
    lines.push('  var NAV_CRUMB = { home: ' + q(web.home) + ', sep: ' + q(web.sep) + ' };');
    lines.push('  var NAV_SEPARATORS = [');
    web.separators.forEach((s, i) => lines.push('    { id: ' + q(s.id) + ', text: ' + q(s.text) + ', label: ' + q(s.label) + ', key: ' + q(s.key) +
      ', hint: ' + q(s.hint) + ', hintKey: ' + q(s.hintKey) + ' }' + (i < web.separators.length - 1 ? ',' : '') + EX));
    lines.push('  ];');
    lines.push('  var NAV_CHAPTERS = [');
    web.chapters.forEach((c, i) => lines.push('    { id: ' + q(c.id) + ', kind: ' + q(c.kind) + ', label: ' + q(c.label) + ', key: ' + q(c.key) +
      ', hint: ' + q(c.hint) + ', hintKey: ' + q(c.hintKey) + ', realm: ' + q(c.realm) + ' }' + (i < web.chapters.length - 1 ? ',' : '') + EX));
    lines.push('  ];');
    lines.push('  var NAV_WORDS = {');
    const keys = Object.keys(web.words);
    keys.forEach((k, i) => lines.push('    ' + q(k) + ': ' + q(web.words[k]) + (i < keys.length - 1 ? ',' : '') + EX));
    lines.push('  };');
    lines.push('  // The size button\'s panel and the bell\'s two numbers (docs/design/navigation-redesign.md 13.32).');
    lines.push('  var NAV_SIZES = ' + JSON.stringify(web.sizes) + ';');
    lines.push('  var NAV_NOTICE_GROUPS = [' + web.groups.map((g) => '{ id: ' + q(g.id) + ', colour: ' + q(g.colour) + ', count: ' + q(g.count) + ' }').join(', ') + '];');
    const realms = web.realms || { style: 'level', list: [], iconHeight: 44, namesWidth: 84, namesFrom: 1000 };
    lines.push('  // The four corners (docs/design/navigation-redesign.md 13.8, rung 8): each realm, its corner, colour and groups.');
    lines.push('  var NAV_REALM_STYLE = ' + q(realms.style) + ';');
    lines.push('  var NAV_REALM_ICON_HEIGHT = ' + Number(realms.iconHeight) + '; // how tall a page\'s icon stands in its corner\'s column, where there is room (13.25)');
    lines.push('  var NAV_REALM_NAMES_WIDTH = ' + Number(realms.namesWidth) + '; // the widest a corner\'s column stands with each name under its icon (13.36)');
    lines.push('  var NAV_REALM_NAMES_FROM = ' + Number(realms.namesFrom) + '; // the narrowest window whose columns have the names');
    lines.push('  var NAV_REALMS = [');
    realms.list.forEach((r, ri) => {
      lines.push('    { id: ' + q(r.id) + ', label: ' + q(r.label) + ', key: ' + q(r.key) + ', hint: ' + q(r.hint) + ', hintKey: ' + q(r.hintKey) +
        ', cornerHint: ' + q(r.cornerHint) + ', cornerHintKey: ' + q(r.cornerHintKey) + ', page: ' + q(r.page) + (r.chat ? ', chat: true' : '') +
        ', icon: ' + q(r.icon) + ', corner: ' + q(r.corner) + ', colour: ' + q(r.colour) + (r.first.length ? ', first: [' + r.first.map((i) => one(i) + ' }').join(', ') + ']' : '') + ', groups: [' + EX);
      r.groups.forEach((g, gi) => {
        lines.push('      { id: ' + q(g.id) + ', label: ' + q(g.label) + ', key: ' + q(g.key) + ', items: [' + EX);
        g.items.forEach((i, ii) => {
          const end = ' }' + (ii < g.items.length - 1 ? ',' : '') + EX;
          if (!i.parts) { lines.push('        ' + one(i) + end); return; }
          lines.push('        ' + one(i) + ', parts: [' + EX);
          i.parts.forEach((x, xi) => lines.push('          ' + one(x) + ' }' + (xi < i.parts.length - 1 ? ',' : '') + EX));
          lines.push('        ]' + end);
        });
        lines.push('      ] }' + (gi < r.groups.length - 1 ? ',' : ''));
      });
      lines.push('    ] }' + (ri < realms.list.length - 1 ? ',' : ''));
    });
    lines.push('  ];');
  }
  lines.push(END);
  return lines.join('\n');
}

/** shell.js's text with its block rewritten from the file. Throws when the markers are not there once each. */
function rewrite(shellText, row, web) {
  const crlf = shellText.includes('\r\n');
  const text = shellText.replace(/\r\n/g, '\n');
  const a = text.indexOf(BEGIN);
  const b = text.indexOf(END);
  if (a < 0 || b < a || text.indexOf(BEGIN, a + 1) >= 0 || text.indexOf(END, b + 1) >= 0) {
    throw new Error('web/shared/shell.js must hold the BEGIN and END GENERATED NAVIGATION lines once each');
  }
  const out = text.slice(0, a) + block(row, web) + text.slice(b + END.length);
  return crlf ? out.replace(/\n/g, '\r\n') : out;
}

/**
 * The row shell.js's text holds (its NAV_ROW, as written): [{ cls, tabs: [{ id, href, icon, label, key, active }] }].
 * For tests that ask what the website's menu shows (the Apps, Files and chat tests).
 */
function shellRow(shellText) {
  const m = /var NAV_ROW = (\[[\s\S]*?\r?\n {2}\]);/.exec(shellText);
  if (!m) throw new Error('web/shared/shell.js holds no NAV_ROW');
  // Through JSON, so the arrays and objects are this realm's (assert.deepStrictEqual compares prototypes).
  return JSON.parse(JSON.stringify(vm.runInNewContext('(' + m[1] + ')')));
}

function read(p) {
  return fs.readFileSync(p, 'utf8');
}

/** shell.js as it should be, from the files on disk. */
function wanted() {
  const navText = read(NAV_PATH);
  const enText = read(EN_PATH);
  return rewrite(read(SHELL_PATH), webRow(navText, enText, read(ICONS_PATH)), webNav(navText, enText));
}

function main() {
  let want;
  try {
    want = wanted();
  } catch (e) {
    console.error('gen-navigation: data/gui/navigation.json: ' + e.message);
    process.exit(1);
  }
  const have = read(SHELL_PATH);
  if (process.argv.includes('--check')) {
    if (have !== want) {
      console.error('web/shared/shell.js\'s menu is out of date with data/gui/navigation.json: run node scripts/gen-navigation.js');
      process.exit(1);
    }
    console.log('web/shared/shell.js\'s menu is current');
    return;
  }
  if (have === want) {
    console.log('web/shared/shell.js\'s menu is current');
    return;
  }
  fs.writeFileSync(SHELL_PATH, want);
  console.log('wrote the menu into ' + path.relative(ROOT, SHELL_PATH));
}

module.exports = { webRow, webNav, block, rewrite, wanted, word, shellRow, BAR_KEYS, NAV_PATH, EN_PATH, SHELL_PATH, ICONS_PATH, BEGIN, END };

if (require.main === module) main();
