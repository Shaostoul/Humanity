#!/usr/bin/env node
/**
 * gen-theme-css.js
 *
 * Reads data/gui/theme.ron (the native canonical theme) and rewrites the
 * CSS variables block inside web/shared/theme.css so the web frontend
 * stays visually aligned with the native desktop app.
 *
 * Usage:
 *   node scripts/gen-theme-css.js
 *
 * See docs/design/ui-system.md for the token-to-variable mapping.
 */

const fs = require('fs');
const path = require('path');

const ROOT = path.resolve(__dirname, '..');
const RON_PATH = path.join(ROOT, 'data', 'gui', 'theme.ron');
const CSS_PATH = path.join(ROOT, 'web', 'shared', 'theme.css');
const BEGIN = '/* =========================================================================\n * AUTO-GENERATED from data/gui/theme.ron — do not edit by hand.\n * Regenerate with: node scripts/gen-theme-css.js\n * ========================================================================= */';
const END = '/* ======================== END AUTO-GENERATED ======================== */';

/**
 * Parse the subset of RON used by theme.ron. Handles:
 *   field: (f, f, f, f)   // RGBA tuple
 *   field: 12.0           // float
 *   field: 42             // integer
 * Ignores comments (// to end of line).
 */
function parseTheme(src) {
  // Strip line comments
  const clean = src.replace(/\/\/.*$/gm, '');
  const tokens = {};

  // Match RGBA tuples
  const tupleRe = /(\w+)\s*:\s*\(\s*([\d.eE+-]+)\s*,\s*([\d.eE+-]+)\s*,\s*([\d.eE+-]+)\s*,\s*([\d.eE+-]+)\s*\)/g;
  let m;
  while ((m = tupleRe.exec(clean)) !== null) {
    tokens[m[1]] = {
      kind: 'rgba',
      r: parseFloat(m[2]),
      g: parseFloat(m[3]),
      b: parseFloat(m[4]),
      a: parseFloat(m[5]),
    };
  }

  // Strip tuples, then match scalars
  const noTuples = clean.replace(/\(\s*[\d.eE+\-\s,]+\s*\)/g, '()');
  const numRe = /(\w+)\s*:\s*([\d.eE+-]+)\s*[,)]/g;
  while ((m = numRe.exec(noTuples)) !== null) {
    if (tokens[m[1]]) continue;
    const v = parseFloat(m[2]);
    tokens[m[1]] = { kind: 'num', value: v };
  }

  return tokens;
}

function hex(n) {
  return Math.max(0, Math.min(255, Math.round(n))).toString(16).padStart(2, '0');
}

function toCss(tok) {
  if (!tok || tok.kind !== 'rgba') return null;
  const r = tok.r * 255;
  const g = tok.g * 255;
  const b = tok.b * 255;
  if (tok.a >= 0.999) {
    return '#' + hex(r) + hex(g) + hex(b);
  }
  return `rgba(${Math.round(r)}, ${Math.round(g)}, ${Math.round(b)}, ${tok.a.toFixed(3).replace(/\.?0+$/, '')})`;
}

function rgbTriple(tok) {
  return `${Math.round(tok.r * 255)}, ${Math.round(tok.g * 255)}, ${Math.round(tok.b * 255)}`;
}

function n(tok, fallback) {
  if (!tok || tok.kind !== 'num') return fallback;
  return tok.value;
}

function pxToRem(px) {
  const rem = px / 16;
  return `${Number.isInteger(rem * 10000) ? rem.toFixed(4).replace(/\.?0+$/, '') : rem.toFixed(4)}rem`;
}

function buildCss(tokens) {
  const t = tokens;
  const c = (k) => toCss(t[k]) || '#000';
  // A see-through colour laid OVER a control, the same to the eye as in the desktop app: the app
  // mixes it in linear light (theme.rs `translucent`), a browser in sRGB, so the same 12% white
  // is #626262 over black there and #1f1f1f here. The website takes the alpha that gives the app's
  // result over black (the sRGB encoding of the app's alpha).
  const overlay = (k) => {
    const tok = t[k];
    if (!tok || tok.a === undefined || tok.a >= 1) return c(k);
    const a = tok.a <= 0.0031308 ? tok.a * 12.92 : 1.055 * Math.pow(tok.a, 1 / 2.4) - 0.055;
    return toCss({ ...tok, a: Math.round(a * 1000) / 1000 });
  };

  const spacing_xs = n(t.spacing_xs, 2);
  const spacing_sm = n(t.spacing_sm, 4);
  const spacing_md = n(t.spacing_md, 8);
  const spacing_lg = n(t.spacing_lg, 12);
  const spacing_xl = n(t.spacing_xl, 16);

  const font_small = n(t.font_size_small, 11);
  const font_body = n(t.font_size_body, 13);
  const font_heading = n(t.font_size_heading, 16);
  const font_title = n(t.font_size_title, 22);

  const lines = [];
  lines.push(BEGIN);
  lines.push(':root {');
  lines.push('  /* Backgrounds */');
  lines.push(`  --bg: ${c('bg_primary')};`);
  lines.push(`  --bg-secondary: ${c('bg_secondary')};`);
  lines.push(`  --bg-tertiary: ${c('bg_tertiary')};`);
  lines.push(`  --bg-card: ${c('bg_card')};`);
  lines.push(`  --bg-card-hover: ${overlay('hover_fill')};`);
  lines.push(`  --bg-input: ${c('bg_tertiary')};`);
  lines.push(`  --bg-hover: ${overlay('hover_fill')};`);
  // Whatever is under the pointer (2026-12-17, the operator: "the way the buttons highlight as I
  // mouse over them is almost imperceptible"): the see-through fill over it (--bg-hover above) and
  // the outline round it, theme.css's hover rule.
  lines.push(`  --hover-fill: ${overlay('hover_fill')};`);
  lines.push(`  --hover-outline: ${c('hover_outline')};`);
  lines.push(`  --hover-outline-width: ${n(t.hover_outline_width, 2)}px;`);
  lines.push(`  --bg-modal: ${c('bg_modal')};`);
  lines.push(`  --bg-panel: ${c('bg_panel')};`);
  lines.push(`  --bg-sidebar: ${c('bg_sidebar')};`);
  lines.push(`  --bg-sidebar-dark: ${c('bg_sidebar_dark')};`);
  // The chat's alternate sender groups (native: bg_primary, then row_stripe, toggled on each
  // new sender; src/gui/pages/chat.rs), so the web message list stripes the same way.
  lines.push(`  --row-stripe: ${c('row_stripe')};`);
  // A slider's track, the part past its knob (.hos-slider; settings.rs styled_slider).
  lines.push(`  --slider-track: ${c('slider_track')};`);
  lines.push('');
  lines.push('  /* Text */');
  lines.push(`  --text: ${c('text_primary')};`);
  lines.push(`  --text-secondary: ${c('text_secondary')};`);
  lines.push(`  --text-muted: ${c('text_muted')};`);
  lines.push(`  --text-on-accent: ${c('text_on_accent')};`);
  // Native emphasis ink (egui .strong() labels). The web's <strong> keeps its
  // bold face and inherits its parent's colour, which never had the native
  // near-invisible defect; the variable is here for components that mirror a
  // native strong label exactly.
  lines.push(`  --text-strong: ${c('text_strong')};`);
  lines.push('');
  lines.push('  /* Accent */');
  lines.push(`  --accent: ${c('accent')};`);
  lines.push(`  --accent-hover: ${c('accent_hover')};`);
  lines.push(`  --accent-pressed: ${c('accent_pressed')};`);
  lines.push(`  --accent-dim: rgba(${rgbTriple(t.accent)}, 0.15);`);
  lines.push('');
  lines.push('  /* Semantic */');
  lines.push(`  --success: ${c('success')};`);
  lines.push(`  --warning: ${c('warning')};`);
  lines.push(`  --warning-bg: ${c('warning_bg')};`);
  lines.push(`  --danger: ${c('danger')};`);
  lines.push(`  --danger-bg: ${c('danger_bg')};`);
  lines.push(`  --info: ${c('info')};`);
  lines.push(`  --border: ${c('border')};`);
  lines.push(`  --border-focus: ${c('border_focus')};`);
  lines.push('');
  lines.push('  /* Badges */');
  lines.push(`  --badge-admin: ${c('badge_admin')};`);
  lines.push(`  --badge-mod: ${c('badge_mod')};`);
  lines.push(`  --badge-verified: ${c('badge_verified')};`);
  lines.push(`  --badge-donor: ${c('badge_donor')};`);
  lines.push(`  --badge-live: ${c('badge_live')};`);
  lines.push('');
  lines.push('  /* Maps page symbols (Maps increment 2): space, orbit lines by kind of body, names,');
  lines.push('     the dark edge behind a name, the belts\' dust (rock, ice), reference rings and L points */');
  lines.push(`  --map-space: ${c('map_space')}; /* theme-exempt: space is dark in both themes, the map draws over it */`);
  lines.push(`  --map-orbit-planet: ${c('map_orbit_planet')};`);
  lines.push(`  --map-orbit-moon: ${c('map_orbit_moon')};`);
  lines.push(`  --map-orbit-minor: ${c('map_orbit_minor')};`);
  lines.push(`  --map-label: ${c('map_label')};`);
  lines.push(`  --map-label-minor: ${c('map_label_minor')};`);
  lines.push(`  --map-label-halo: ${c('map_label_halo')};`);
  lines.push(`  --map-belt: ${c('map_belt')};`);
  lines.push(`  --map-belt-outer: ${c('map_belt_outer')};`);
  lines.push(`  --map-reference: ${c('map_reference')};`);
  lines.push('  /* The map of the ship\'s homes (web/shared/home-map.js) */');
  lines.push(`  --map-home-free: ${c('map_home_free')};`);
  lines.push(`  --map-home-taken: ${c('map_home_taken')};`);
  lines.push(`  --map-home-yours: ${c('map_home_yours')};`);
  lines.push(`  --map-home-park: ${c('map_home_park')};`);
  lines.push(`  --map-home-shared: ${c('map_home_shared')};`);
  lines.push(`  --map-home-street: ${c('map_home_street')};`);
  lines.push(`  --map-home-cloud: ${c('map_home_cloud')};`);
  lines.push(`  --map-home-cloud-2: ${c('map_home_cloud_2')};`);
  lines.push(`  --map-orbit-width: ${n(t.map_orbit_width, 1.2)}px;`);
  lines.push(`  --map-label-size: ${n(t.map_label_size, 12.5)}px;`);
  lines.push('  /* Maps increment 3, the level shown inside the ship: a room with no type colour, the line');
  lines.push('     round each room and the walls, and how opaque a room\'s fill is */');
  lines.push(`  --map-room-fill: ${c('map_room_fill')};`);
  lines.push(`  --map-room-edge: ${c('map_room_edge')};`);
  lines.push(`  --map-room-fill-alpha: ${n(t.map_room_fill_alpha, 0.32)};`);
  lines.push('  /* The model inspector: its axes, the bounds, the catalog box and the collision shapes */');
  lines.push(`  --axis-x: ${c('axis_x')};`);
  lines.push(`  --axis-y: ${c('axis_y')};`);
  lines.push(`  --axis-z: ${c('axis_z')};`);
  lines.push(`  --inspect-bounds: ${c('inspect_bounds')};`);
  lines.push(`  --inspect-box: ${c('inspect_box')};`);
  lines.push(`  --inspect-collision: ${c('inspect_collision')};`);
  lines.push('');
  lines.push('  /* Emoji pictures (docs/design/emoji.md): the faint light outline round each one, so');
  lines.push('     OpenMoji\'s black lines still show on a dark ground; its colour and its width in px');
  lines.push('     (0 is off). web/shared/emoji.js builds the outline\'s SVG filter from these two;');
  lines.push('     the desktop draws the same outline into each picture (widgets/emoji/outline.rs). */');
  lines.push(`  --emoji-outline: ${c('emoji_outline')};`);
  lines.push(`  --emoji-outline-width: ${n(t.emoji_outline_width, 0)}px;`);
  lines.push('');
  lines.push('  /* Radii */');
  lines.push(`  --radius-sm: ${n(t.border_radius_widget, 3)}px;`);
  lines.push(`  --radius: ${n(t.border_radius, 4)}px;`);
  lines.push(`  --radius-lg: ${n(t.border_radius_lg, 8)}px;`);
  // A popup's frame (.hos-popup), egui 0.38's own Frame::popup values, which theme.ron leaves as
  // they are (style/spacing.rs menu_margin, style/visuals.rs menu_corner_radius and popup_shadow:
  // offset 6,10, blur 8, black at alpha 96 of 255).
  lines.push(`  --popup-margin: 6px;`);
  lines.push(`  --popup-radius: 6px;`);
  lines.push(`  --popup-shadow: 6px 10px 8px rgba(0, 0, 0, 0.376);`);
  lines.push(`  --badge-radius: ${n(t.badge_radius, 3)}px;`);
  // A control's corner where egui draws its own (a text box, a radio's ring is round anyway): egui
  // 0.38's Widgets::dark corner for a control at rest, under the pointer and held, which theme.ron
  // leaves as it is (style/widget_visuals.rs). The universal button and cards take --radius.
  lines.push(`  --widget-radius: 6px;`);
  lines.push('');
  lines.push('  /* Spacing (derived from native tokens via x/16 rem conversion) */');
  lines.push(`  --space-xs: ${pxToRem(spacing_xs)};`);
  lines.push(`  --space-sm: ${pxToRem(spacing_sm)};`);
  lines.push(`  --space-md: ${pxToRem(spacing_md)};`);
  lines.push(`  --space-lg: ${pxToRem(spacing_lg)};`);
  lines.push(`  --space-xl: ${pxToRem(spacing_xl)};`);
  lines.push(`  --space-2xl: ${pxToRem(spacing_xl * 1.5)};`);
  lines.push(`  --space-3xl: ${pxToRem(spacing_xl * 2)};`);
  lines.push('');
  lines.push('  /* Typography */');
  lines.push(`  --text-xs: ${pxToRem(Math.max(9, font_small - 1))};`);
  lines.push(`  --text-sm: ${pxToRem(font_small)};`);
  lines.push(`  --text-base: ${pxToRem(font_body)};`);
  lines.push(`  --text-lg: ${pxToRem(font_heading - 1)};`);
  lines.push(`  --text-xl: ${pxToRem(font_heading)};`);
  lines.push(`  --text-2xl: ${pxToRem(font_title - 4)};`);
  lines.push(`  --text-3xl: ${pxToRem(font_title)};`);
  lines.push(`  --font-size-base: ${pxToRem(font_body)};`);
  // Body text's line spacing: 1.6, past the readable minimum of 1.5 that the typeface research found
  // (docs/design/typography.md: the British Dyslexia Association, WCAG 1.4.8 and 1.4.12). The app's
  // egui lays Noto Sans at the font's own 1.362 of the size (its hhea ascender 1069, descender 293
  // and line gap 0 per 1000 units): there the app is the one to change (web-native-parity.md, rung 3).
  lines.push(`  --line-height: 1.6;`);
  // The fixed-width face, for what is read or compared letter by letter: keys, fingerprints, the
  // recovery words (docs/design/typography.md, rule 4). The computer's own, so nothing is downloaded;
  // the app's is Hack.
  lines.push(`  --font-mono: ui-monospace, Consolas, Menlo, 'DejaVu Sans Mono', 'Liberation Mono', monospace;`);
  lines.push('');
  lines.push('  /* Icons */');
  lines.push(`  --icon-size: ${n(t.icon_size, 14)}px;`);
  lines.push(`  --icon-small: ${n(t.icon_small, 12)}px;`);
  lines.push(`  --icon-weight: 3;`);
  lines.push('');
  lines.push('  /* Widget sizing */');
  lines.push(`  --button-height: ${n(t.button_height, 24)}px;`);
  // The universal button's padding round its words (theme.css .hos-button, widgets/button.rs).
  lines.push(`  --button-pad-x: ${n(t.button_padding_h, 8)}px;`);
  lines.push(`  --button-pad-y: ${n(t.button_pad_y, 3)}px;`);
  lines.push(`  --input-height: ${n(t.input_height, 24)}px;`);
  // The shared widgets' own sizes (theme.css .hos-card, .hos-badge, .hos-check, .hos-slider,
  // .hos-toggle; their desktop twins in src/gui/widgets/mod.rs and settings.rs styled_slider).
  lines.push(`  --card-padding: ${n(t.card_padding, 6)}px;`);
  // A page's margin round its content (theme.css .hos-page): the 16 points the app's pages draw
  // round theirs (Notes, Tasks, Calendar: CentralPanel inner_margin(16.0)), which theme.ron has no
  // token for; the denser pages take the card padding instead (widgets::page_frame).
  lines.push(`  --page-margin: 16px;`);
  lines.push(`  --badge-pad-x: ${n(t.badge_padding_h, 5)}px;`);
  lines.push(`  --badge-pad-y: ${n(t.badge_padding_v, 1)}px;`);
  lines.push(`  --checkbox-size: ${n(t.checkbox_size, 16)}px;`);
  lines.push(`  --slider-track-h: ${n(t.slider_track_height, 3)}px;`);
  lines.push(`  --slider-thumb-r: ${n(t.slider_thumb_radius, 6)}px;`);
  lines.push(`  --settings-label-width: ${n(t.settings_label_width, 200)}px;`);
  // The least a finger can hit (Settings > Widgets > Touch target): on a touch screen every control
  // is at least this tall and wide (theme.css, "pointer: coarse"; docs/design/phone-tester-path.md).
  lines.push(`  --touch-target: ${n(t.touch_target, 44)}px;`);
  lines.push(`  --sidebar-width: ${n(t.sidebar_width, 240)}px;`);
  lines.push(`  --modal-width: ${n(t.modal_width, 440)}px;`);
  // The widest a single-column page's column stands, in the middle of the page (theme.css
  // .hos-page.column; widgets/single_column.rs). In rem, so larger text gets a wider column, as it
  // does in the app, where Font Size grows every point.
  lines.push(`  --column-width: ${pxToRem(n(t.column_width, 860))};`);
  lines.push(`  --row-height: ${n(t.row_height, 18)}px;`);
  lines.push(`  --row-accent-width: ${n(t.row_accent_width, 3)}px;`);
  // The space before a row's words (native item_padding; the chat's side panel starts its rows' words
  // this plus 2 px in, as left_panel.rs does).
  lines.push(`  --item-padding: ${n(t.item_padding, 4.4475)}px;`);
  // A section header's gap above and below (widgets::section_header; theme.css .hos-section-header).
  lines.push(`  --section-gap: ${n(t.section_gap, 1)}px;`);
  lines.push(`  --row-gap: ${n(t.row_gap, 0.5)}px;`);
  // A person's presence dot across (the chat's member rows, right_panel.rs).
  lines.push(`  --status-dot-size: ${n(t.status_dot_size, 7.6860423)}px;`);
  lines.push(`  --header-height: ${n(t.header_height, 24)}px;`);
  lines.push(`  --content-width: none;`);
  lines.push('');
  lines.push('  /* Chat message-row avatar + pill (shared with native widgets/row.rs) */');
  lines.push(`  --avatar-size: ${n(t.avatar_size, 32)}px;`);
  lines.push(`  --avatar-gap: ${n(t.avatar_gap, 8)}px;`);
  lines.push(`  --pill-radius: ${n(t.pill_radius, 9)}px;`);
  lines.push('');
  lines.push('  /* Nav group colors — native nav_legacy_* tokens (RED = platform entry,');
  lines.push('     GREEN = your stuff, BLUE = system). The -rgb triples exist for rgba() use. */');
  lines.push(`  --nav-red: ${c('nav_legacy_red')};`);
  lines.push(`  --nav-green: ${c('nav_legacy_green')};`);
  lines.push(`  --nav-blue: ${c('nav_legacy_blue')};`);
  lines.push(`  --nav-sim: ${c('nav_sim')};`);
  lines.push(`  --nav-settings: ${c('nav_settings')};`);
  // Two more of the app's section colours (settings.rs section_accent): Settings' sections and
  // their names in its list wear them on the website too (2026-12-20).
  lines.push(`  --nav-tools: ${c('nav_tools')};`);
  lines.push(`  --nav-dev: ${c('nav_dev')};`);
  lines.push(`  --nav-red-rgb: ${rgbTriple(t.nav_legacy_red)};`);
  lines.push(`  --nav-green-rgb: ${rgbTriple(t.nav_legacy_green)};`);
  lines.push(`  --nav-blue-rgb: ${rgbTriple(t.nav_legacy_blue)};`);
  lines.push(`  --nav-sim-rgb: ${rgbTriple(t.nav_sim)};`);
  lines.push(`  --nav-settings-rgb: ${rgbTriple(t.nav_settings)};`);
  lines.push('');
  lines.push('  /* Chat section tints — shared with native draw_dm/groups/servers_section */');
  lines.push(`  --dm-bg: ${c('dm_bg')};`);
  lines.push(`  --dm-row-bg: ${c('dm_row_bg')};`);
  lines.push(`  --dm-row-hover: ${c('dm_row_hover')};`);
  lines.push(`  --group-bg: ${c('group_bg')};`);
  lines.push(`  --group-row-bg: ${c('group_row_bg')};`);
  lines.push(`  --group-row-hover: ${c('group_row_hover')};`);
  lines.push(`  --server-bg: ${c('server_bg')};`);
  lines.push(`  --server-row-bg: ${c('server_row_bg')};`);
  lines.push(`  --server-row-hover: ${c('server_row_hover')};`);
  // The ink a conversation's header names it in: native's dm_accent ("DM: Ada") and group_accent
  // (a P2P group's name), src/gui/pages/chat.rs, the channel header.
  lines.push(`  --dm-accent: ${c('dm_accent')};`);
  lines.push(`  --group-accent: ${c('group_accent')};`);
  // The scratch pad's own colour (native scratchpad_accent): its row's wash and bar while it is open.
  lines.push(`  --scratchpad-accent: ${c('scratchpad_accent')};`);
  lines.push('');
  lines.push('  /* Section colours past red, green and blue (the Apps page, 2026-10-19): cyan, magenta,');
  lines.push('     yellow, each a dark fill and a bright edge: the native section_* tokens. */');
  lines.push(`  --section-cyan-bg: ${c('section_cyan_bg')};`);
  lines.push(`  --section-cyan: ${c('section_cyan')};`);
  lines.push(`  --section-magenta-bg: ${c('section_magenta_bg')};`);
  lines.push(`  --section-magenta: ${c('section_magenta')};`);
  lines.push(`  --section-yellow-bg: ${c('section_yellow_bg')};`);
  lines.push(`  --section-yellow: ${c('section_yellow')};`);
  lines.push('');
  // The page categories' colours (data/gui/navigation.json's `colour`, navigation.rs colour_of): the
  // line under each chapter of the Menu page without the corners (web/pages/menu-app.js), as the app's.
  lines.push('  /* The page categories\' colours (navigation.json), under the Menu page\'s chapters. */');
  lines.push(`  --nav-cat-humanity: ${c('nav_cat_humanity')};`);
  lines.push(`  --nav-cat-play: ${c('nav_cat_play')};`);
  lines.push(`  --nav-cat-chat: ${c('nav_cat_chat')};`);
  lines.push(`  --nav-cat-own-life: ${c('nav_cat_own_life')};`);
  lines.push(`  --nav-cat-stuff: ${c('nav_cat_stuff')};`);
  lines.push(`  --nav-cat-apps: ${c('nav_cat_apps')};`);
  lines.push(`  --nav-cat-library: ${c('nav_cat_library')};`);
  lines.push(`  --nav-cat-dev: ${c('nav_cat_dev')};`);
  lines.push(`  --nav-cat-cheats: ${c('nav_cat_cheats')};`);
  lines.push(`  --nav-cat-settings: ${c('nav_cat_settings')};`);
  lines.push('  /* The four corners (docs/design/navigation-redesign.md 13.8, rung 8, the website\'s mirror of');
  lines.push('     src/gui/pages/menu/corners.rs): each realm\'s colour (white words on all four), the bands on');
  lines.push('     their slanted ends (dark ink on each: the bell\'s, the clock\'s, the door\'s; the WIP badge is');
  lines.push('     --warning), the page\'s tint at the window\'s edges (its strength, and its depth as a share of');
  lines.push('     the window\'s shorter side) and the slanted corners\' triangle. The same in the light theme. */');
  lines.push(`  --realm-life: ${c('realm_life')};`);
  lines.push(`  --realm-system: ${c('realm_system')};`);
  lines.push(`  --realm-play: ${c('realm_play')};`);
  lines.push(`  --realm-society: ${c('realm_society')};`);
  lines.push(`  --realm-chat: ${c('realm_chat')};`);
  lines.push(`  --realm-clock: ${c('realm_clock')};`);
  lines.push(`  --realm-door: ${c('realm_door')};`);
  lines.push(`  --realm-ink: ${c('realm_ink')};`);
  lines.push(`  --realm-area-alpha: ${n(t.realm_area_alpha, 0.18)};`);
  lines.push(`  --realm-area-depth: ${n(t.realm_area_depth, 0.12)};`);
  lines.push(`  --realm-corner-size: ${n(t.realm_corner_size, 96)}px;`);
  lines.push(`  --nav-primary-height: ${n(t.nav_primary_height, 48)}px;`);
  lines.push(`  --nav-active-border-width: ${n(t.nav_active_border_width, 2.64625)}px;`);
  lines.push('');
  lines.push('  /* The layer scale (navigation rung 3, docs/design/navigation.md section 6): every z-index on');
  lines.push('     the website is one of these, or calc(var(--z-x) + N) for a part raised inside its band.');
  lines.push('     Nearest first, his numbers: 1 tooltip, 2 urgent, 3 a popup\'s controls, 4 its window,');
  lines.push('     5 its shade, 9 the primary row\'s drop-downs, 10 the primary menu, 19 and 20 the secondary');
  lines.push('     row\'s More and row, 21 the warning, 30 the footer, 40 the page\'s floats, 41+ the page.');
  lines.push('     The desktop holds the same order in src/gui/layers.rs. */');
  for (const [name, fallback] of [
    ['tooltip', 3000], ['urgent', 2000], ['popup_controls', 1020], ['popup', 1010], ['shade', 1000],
    ['menu_1_drop', 410], ['menu_1', 400], ['menu_2_drop', 310], ['menu_2', 300], ['warning', 210],
    ['footer', 200], ['page_float', 100], ['page', 0],
  ]) {
    const tok = t['z_' + name];
    lines.push(`  --z-${name.replace(/_/g, '-')}: ${tok ? Math.round(tok.value) : fallback};`);
  }
  lines.push('}');
  lines.push('');
  lines.push(...buildLight(lines));
  lines.push(END);

  return lines.join('\n');
}

// ── The website's light theme ────────────────────────────────────────────
//
// WEB-ONLY. The desktop app has no light theme (data/gui/theme.ron holds one
// dark palette; docs/design/ui-system.md lists the light theme under
// "Web-only"), so this palette has no theme.ron source to come from. It lives
// HERE, in the generator, so that web/shared/theme.css is still never edited
// by hand. If the desktop app gains a light theme, these values move into
// theme.ron and this table goes.
//
// EVERY colour variable the :root block above defines must have an entry, or
// the generator stops (see buildLight). That rule is the fix for half of the
// 2026-10-19 report "the light theme recoloured only the top menu": the old
// hand-written light block redefined 15 of the 45 colour variables, so every
// surface painted with the other 30 (panels, sidebars, strong text, the chat
// section tints) stayed dark. 'same' says on purpose that a colour reads the
// same on light and dark (the nav category hues), so a new variable can never
// be missed silently.
//
// Contrast (WCAG AA, 4.5:1 for body text), measured 2026-10-19 against the
// three grounds text sits on, --bg-secondary (#e8e8e8, the darkest), --bg
// (#f4f4f4) and --bg-card (#ffffff): --text 14.2:1 at worst, --text-secondary
// 8.8:1, --text-muted 6.0:1, --accent 4.53:1, --success 5.2:1, --warning
// 4.52:1, --danger 4.8:1, --info 5.0:1. White on --accent is 5.55:1 and on
// every badge at least 4.59:1. The accent is a darker orange than the dark theme's on purpose:
// #ed8c24 on a light page is 2.4:1, too faint for link text, and no orange can
// carry BOTH dark text on it and itself as text on a light page, so in light
// mode the ink on the accent turns white (--text-on-accent, 5.5:1).
const LIGHT = {
  // Backgrounds: page #f4f4f4, cards and panels white, inputs and wells grey.
  '--bg': '#f4f4f4',
  '--bg-secondary': '#e8e8e8',
  '--bg-tertiary': '#e0e0e0',
  '--bg-card': '#ffffff',
  // Under the pointer: a see-through black over the control, and a near-black outline round it.
  '--bg-card-hover': 'rgba(0, 0, 0, 0.2)',
  '--bg-input': '#ffffff',
  '--bg-hover': 'rgba(0, 0, 0, 0.2)',
  '--hover-fill': 'rgba(0, 0, 0, 0.2)',
  '--hover-outline': '#111111',
  '--bg-modal': 'rgba(0, 0, 0, 0.45)',
  '--bg-panel': '#ffffff',
  '--bg-sidebar': '#ebebeb',
  '--bg-sidebar-dark': '#e2e2e2',
  // The chat's alternate sender groups: a step darker than the page (#f4f4f4), as the dark
  // theme's stripe is a step lighter than its black. Muted text on it is 6.2:1, the accent 4.7:1.
  '--row-stripe': '#ebebeb',
  // A slider's track past the knob, a grey that stands 3:1 or more on every light surface (WCAG's
  // least for a control's edge; scripts/tests/contrast.test.js checks it).
  '--slider-track': '#7c7c86',
  // Text
  '--text': '#1a1a1a',
  '--text-secondary': '#3d3d45',
  '--text-muted': '#55555e',
  '--text-on-accent': '#ffffff',
  '--text-strong': '#000000',
  // Accent
  '--accent': '#a84f00',
  '--accent-hover': '#8c4200',
  '--accent-pressed': '#7a3900',
  '--accent-dim': 'rgba(168, 79, 0, 0.12)',
  // Semantic
  '--success': '#1a6e2e',
  '--warning': '#8a6100',
  // The unfinished-software strip's ground (gui/bottom_strip.rs): a pale amber the dark
  // warning ink reads on at 4.9:1, and the body text and muted text well above that.
  '--warning-bg': '#fbf0d0',
  '--danger': '#c0281c',
  '--danger-bg': '#f6d4d1',
  '--info': '#1f5fbf',
  '--border': '#c8c8d0',
  '--border-focus': '#a84f00',
  // Badges: the same hues, darkened so white text on them and the colour as
  // text on a light page both read.
  '--badge-admin': '#b85c0f',
  '--badge-mod': '#1b7f46',
  '--badge-verified': '#1f6fae',
  '--badge-donor': '#7d3f98',
  '--badge-live': '#c0322a',
  // Nav category hues: identical in both themes (the pills tint and border
  // with them at low alpha, which reads on either ground).
  '--nav-red': 'same',
  '--nav-green': 'same',
  '--nav-blue': 'same',
  '--nav-sim': 'same',
  '--nav-settings': 'same',
  '--nav-tools': 'same',
  '--nav-dev': 'same',
  // Chat section tints (DMs red, groups green, servers blue): pale washes of
  // the same hues.
  '--dm-bg': '#f6e6e6',
  '--dm-row-bg': '#f0dada',
  '--dm-row-hover': '#e8cccc',
  '--group-bg': '#e4f2e4',
  '--group-row-bg': '#d8ecd8',
  '--group-row-hover': '#cae4ca',
  '--server-bg': '#e6e6f6',
  '--server-row-bg': '#dadaf0',
  '--server-row-hover': '#ccccea',
  // A conversation's name in its header, the same hues darkened to read as text on a light page
  // (on --bg-sidebar-dark #e2e2e2, the header's ground: 5.0 and 4.8 to 1, measured 2026-10-22).
  '--dm-accent': '#a33a3a',
  '--scratchpad-accent': 'same',
  '--group-accent': '#2a6e2a',
  // The Apps page's cyan, magenta and yellow sections (2026-10-20): pale washes for the grounds,
  // and each hue darkened so its band name reads on a light page (4.5:1 or better on white).
  '--section-cyan-bg': '#e2f3f5',
  '--section-cyan': '#0b7480',
  '--section-magenta-bg': '#f5e3f3',
  '--section-magenta': '#9c2c90',
  '--section-yellow-bg': '#f6f0d6',
  '--section-yellow': '#7f6200',
  // The page categories' colours are lines under a heading, the same on a light page as the realms'.
  '--nav-cat-humanity': 'same',
  '--nav-cat-play': 'same',
  '--nav-cat-chat': 'same',
  '--nav-cat-own-life': 'same',
  '--nav-cat-stuff': 'same',
  '--nav-cat-apps': 'same',
  '--nav-cat-library': 'same',
  '--nav-cat-dev': 'same',
  '--nav-cat-cheats': 'same',
  '--nav-cat-settings': 'same',
  // The four corners' colours carry their own ink (white on the realms, dark on the bands), never
  // the page's, so they read the same on a light page as on a dark one.
  '--realm-life': 'same',
  '--realm-system': 'same',
  '--realm-play': 'same',
  '--realm-society': 'same',
  '--realm-chat': 'same',
  '--realm-clock': 'same',
  '--realm-door': 'same',
  '--realm-ink': 'same',
  // The Maps page's space is black in both themes (it is space; the line that
  // defines --map-space says so with theme-exempt), and its symbols sit on it,
  // so all of them keep their dark-theme colours.
  '--map-space': 'same',
  '--map-orbit-planet': 'same',
  '--map-orbit-moon': 'same',
  '--map-orbit-minor': 'same',
  '--map-label': 'same',
  '--map-label-minor': 'same',
  '--map-label-halo': 'same',
  '--map-belt': 'same',
  '--map-belt-outer': 'same',
  '--map-reference': 'same',
  '--map-home-free': 'same',
  '--map-home-taken': 'same',
  '--map-home-yours': 'same',
  '--map-home-park': 'same',
  '--map-home-shared': 'same',
  '--map-home-street': 'same',
  '--map-home-cloud': 'same',
  '--map-home-cloud-2': 'same',
  '--map-room-fill': 'same',
  '--map-room-edge': 'same',
  // The model inspector's lines over a light view: the axes keep their colours, darkened to read on
  // a pale ground; the bounds turn from a pale line to a dark one.
  '--axis-x': '#b3261e',
  '--axis-y': '#2e7d32',
  '--axis-z': '#1f5fbf',
  '--inspect-bounds': 'rgba(40, 40, 52, 0.8)',
  '--inspect-box': '#8a6100',
  '--inspect-collision': 'rgba(0, 120, 128, 0.9)',
  // The emoji outline is for dark grounds; on a light page OpenMoji's own black lines already
  // read, so the light theme turns it off by its width (LIGHT_OTHER below) and keeps the colour.
  '--emoji-outline': 'same',
};

// The light theme's values for variables that are not colours (a width, a size). Each must be
// a variable the :root block defines, or the generator stops, as for LIGHT.
const LIGHT_OTHER = {
  // Off on a light page (docs/design/emoji.md): the outline helps only where the ground is dark.
  '--emoji-outline-width': '0px',
};

/** Emit the light block, refusing to run if it does not cover every colour
 *  variable the :root block defines (or names one that no longer exists). */
function buildLight(rootLines, light = LIGHT, other = LIGHT_OTHER) {
  const colourVars = [];
  const allVars = [];
  for (const line of rootLines) {
    // A trailing /* comment */ is allowed (the theme-exempt note on --map-space).
    const m = /^\s*(--[\w-]+):\s*(#[0-9a-fA-F]{3,8}|rgba?\([^)]*\));\s*(\/\*.*\*\/)?\s*$/.exec(line);
    if (m) colourVars.push(m[1]);
    const any = /^\s*(--[\w-]+):/.exec(line);
    if (any) allVars.push(any[1]);
  }
  const missing = colourVars.filter((v) => !(v in light));
  const stale = Object.keys(light).filter((v) => !colourVars.includes(v));
  const staleOther = Object.keys(other).filter((v) => !allVars.includes(v) || colourVars.includes(v));
  if (staleOther.length) {
    throw new Error(
      'gen-theme-css: LIGHT_OTHER names a variable :root does not define, or a colour (colours go in LIGHT): ' +
      staleOther.join(', ')
    );
  }
  if (missing.length || stale.length) {
    throw new Error(
      'gen-theme-css: the LIGHT palette must cover every colour variable exactly.\n' +
      (missing.length ? `  no light value for: ${missing.join(', ')}\n` : '') +
      (stale.length ? `  light value for a variable :root no longer defines: ${stale.join(', ')}\n` : '') +
      "  Add a light colour (or 'same') to LIGHT in scripts/gen-theme-css.js."
    );
  }
  const out = [];
  out.push('/* The website\'s light theme (web-only: the desktop app has none). shell.js sets');
  out.push('   data-theme="light" on <html> from the Settings choice. :root[data-theme] and');
  out.push('   not a bare [data-theme], so it outranks a page <style> that sets its own');
  out.push('   :root variables. Values: LIGHT in scripts/gen-theme-css.js. */');
  out.push(':root[data-theme="light"] {');
  out.push('  color-scheme: light;');
  for (const v of colourVars) {
    if (light[v] === 'same') continue;
    out.push(`  ${v}: ${light[v]};`);
  }
  for (const v of allVars) {
    if (v in other) out.push(`  ${v}: ${other[v]};`);
  }
  out.push('}');
  return out;
}

function main() {
  if (!fs.existsSync(RON_PATH)) {
    console.error(`theme.ron not found at ${RON_PATH}`);
    process.exit(1);
  }
  const ron = fs.readFileSync(RON_PATH, 'utf8');
  const tokens = parseTheme(ron);
  const count = Object.keys(tokens).length;
  console.log(`Parsed ${count} tokens from data/gui/theme.ron`);

  const generated = buildCss(tokens);

  let css = '';
  if (fs.existsSync(CSS_PATH)) {
    css = fs.readFileSync(CSS_PATH, 'utf8');
  }

  // Normalize CRLF before marker matching (v0.692 fix): the BEGIN marker embeds
  // \n newlines, so once git checked the file out with \r\n the indexOf missed,
  // the :root fallback matched INSIDE the previous generated block, and every
  // regen nested another banner pair (the file had accumulated four).
  css = css.replace(/\r\n/g, '\n');
  const beginIdx = css.indexOf(BEGIN);
  // Collapse first-BEGIN .. LAST-END so pre-fix accumulated duplicates heal on
  // the next regen instead of persisting.
  const endIdx = css.lastIndexOf(END);

  if (beginIdx !== -1 && endIdx !== -1) {
    // Replace the existing generated block.
    css = css.slice(0, beginIdx) + generated + css.slice(endIdx + END.length);
  } else {
    // First run: locate the old `:root { ... }` block (top-level, not nested)
    // and replace it with the generated block.
    const rootRe = /:root\s*\{[\s\S]*?\}/;
    if (rootRe.test(css)) {
      css = css.replace(rootRe, generated);
    } else {
      // No :root block found — prepend.
      css = generated + '\n\n' + css;
    }
  }

  fs.writeFileSync(CSS_PATH, css);
  console.log(`Wrote ${CSS_PATH}`);
  console.log('Tokens mapped:');
  ['bg_primary', 'bg_card', 'accent', 'text_primary', 'border'].forEach((k) => {
    if (tokens[k]) console.log(`  ${k} -> ${toCss(tokens[k])}`);
  });
}

// Run when called as a script; scripts/tests/web-theme-light.test.js requires it
// to check theme.css against it and to see the light-coverage rule refuse.
if (require.main === module) main();
module.exports = { parseTheme, buildCss, buildLight, LIGHT, LIGHT_OTHER, BEGIN, END, RON_PATH, CSS_PATH };
