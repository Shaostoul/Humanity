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
// What each of the theme's values is on the website: the same table a person's own look goes through.
const THEME = require(path.join(ROOT, 'web', 'shared', 'theme-values.js'));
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
  // Strip line comments, and the values inside another (the icons' look: scripts/gen-icons.js writes it)
  const clean = src.replace(/\/\/.*$/gm, '').replace(/^ {4}\w+: \(\r?\n[\s\S]*?^ {4}\),/gm, '');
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

function n(tok, fallback) {
  if (!tok || tok.kind !== 'num') return fallback;
  return tok.value;
}

function pxToRem(px) {
  const rem = px / 16;
  return `${Number.isInteger(rem * 10000) ? rem.toFixed(4).replace(/\.?0+$/, '') : rem.toFixed(4)}rem`;
}

/** The four corners (data/gui/navigation.json `realms`). */
const REALMS = ['life', 'system', 'play', 'society'];

/** theme.ron's values as a theme names them: a colour as [r, g, b] of 255 and how solid it is, or a number. */
function themeValues(tokens) {
  return Object.fromEntries(Object.entries(tokens).map(([name, t]) => [name, t.kind === 'num' ? t.value : [t.r * 255, t.g * 255, t.b * 255, t.a]]));
}

function buildCss(tokens) {
  const t = tokens;
  const values = themeValues(tokens), css = THEME.css(values, (name) => values[name]);
  // One variable of the table, with a note after it when it has one.
  const v = (name, note) => {
    const value = css['--' + name];
    if (value === undefined) throw new Error('gen-theme-css: theme.ron has no value for --' + name + ' (web/shared/theme-values.js)');
    lines.push('  --' + name + ': ' + value + ';' + (note ? ' ' + note : ''));
  };

  const font_small = n(t.font_size_small, 11);
  const font_body = n(t.font_size_body, 13);
  const font_heading = n(t.font_size_heading, 16);
  const font_title = n(t.font_size_title, 22);

  const lines = [];
  lines.push(BEGIN);
  lines.push(':root {');
  lines.push('  /* Backgrounds */');
  v('bg');
  v('bg-secondary');
  v('bg-tertiary');
  v('bg-card');
  v('bg-card-hover');
  v('bg-input');
  v('bg-hover');
  // Whatever is under the pointer (2026-12-17, the operator: "the way the buttons highlight as I
  // mouse over them is almost imperceptible"): the see-through fill over it (--bg-hover above) and
  // the outline round it, theme.css's hover rule.
  v('hover-fill');
  v('hover-outline');
  v('hover-outline-width');
  // The light round it (theme.css [data-hover-glow]), the see-through shade over it while it is held down, how
  // solid a control that is off is, and how filled a plain button is.
  v('hover-glow');
  v('hover-glow-color');
  v('pressed-fill');
  v('off-solid');
  v('button-fill');
  // How solid a box is over the website's sky (theme.css --card-ground): the ground look's `boxes`.
  lines.push(`  --boxes-solid: ${Math.round(n(t.boxes, 0.5) * 100)}%;`);
  v('bg-modal');
  v('bg-panel');
  v('bg-sidebar');
  v('bg-sidebar-dark');
  // The chat's alternate sender groups (native: bg_primary, then row_stripe, toggled on each
  // new sender; src/gui/pages/chat.rs), so the web message list stripes the same way.
  v('row-stripe');
  // A slider's track, the part past its knob (.hos-slider; settings.rs styled_slider).
  v('slider-track');
  lines.push('');
  lines.push('  /* Text */');
  v('text');
  v('text-secondary');
  v('text-muted');
  v('text-on-accent');
  // Native emphasis ink (egui .strong() labels). The web's <strong> keeps its
  // bold face and inherits its parent's colour, which never had the native
  // near-invisible defect; the variable is here for components that mirror a
  // native strong label exactly.
  v('text-strong');
  lines.push('');
  lines.push('  /* Accent */');
  v('accent');
  v('accent-hover');
  v('accent-dim');
  lines.push('');
  lines.push('  /* Semantic */');
  v('success');
  v('warning');
  v('warning-bg');
  lines.push('  /* The warning colour a step down at a time, and the ink on each: the size, the language, the line round');
  lines.push('     the bell and its ground, beside the WIP badge (docs/design/navigation-redesign.md 13.28, 13.32;');
  lines.push('     realm_shades.rs warning_steps). */');
  for (const step of ['gold', 'dark', 'deep', 'low']) { v('warning-' + step); v('warning-' + step + '-on'); }
  v('danger');
  v('danger-bg');
  v('info');
  v('border');
  v('border-focus');
  lines.push('');
  lines.push('  /* Badges */');
  v('badge-owner');
  v('badge-admin');
  v('badge-mod');
  v('badge-verified');
  v('badge-donor');
  v('badge-live');
  lines.push('');
  lines.push('  /* Maps page symbols (Maps increment 2): space, orbit lines by kind of body, names,');
  lines.push('     the dark edge behind a name, the belts\' dust (rock, ice), reference rings and L points */');
  v('map-space', '/* theme-exempt: space is dark in both themes, the map draws over it */');
  v('map-orbit-planet');
  v('map-orbit-moon');
  v('map-orbit-minor');
  v('map-label');
  v('map-label-minor');
  v('map-label-halo');
  v('map-belt');
  v('map-belt-outer');
  v('map-reference');
  lines.push('  /* The map of the ship\'s homes (web/shared/home-map.js) */');
  v('map-home-free');
  v('map-home-taken');
  v('map-home-yours');
  v('map-home-park');
  v('map-home-shared');
  v('map-home-street');
  v('map-home-cloud');
  v('map-home-cloud-2');
  lines.push('  /* The Roadmap\'s path (web/pages/roadmap.html) */');
  v('map-road-done');
  v('map-road-now');
  v('map-road-next');
  v('map-road-later');
  v('map-orbit-width');
  v('map-label-size');
  lines.push('  /* Maps increment 3, the level shown inside the ship: a room with no type colour, the line');
  lines.push('     round each room and the walls, and how opaque a room\'s fill is */');
  v('map-room-fill');
  v('map-room-edge');
  v('map-room-fill-alpha');
  lines.push('  /* The model inspector: its axes, the bounds, the catalog box and the collision shapes */');
  v('axis-x');
  v('axis-y');
  v('axis-z');
  v('inspect-bounds');
  v('inspect-box');
  v('inspect-collision');
  lines.push('');
  lines.push('  /* The lines of a chart, in their order (web/shared/candle-chart.css). */');
  for (let n = 1; n <= 8; n++) v('chart-' + n);
  lines.push('');
  lines.push('  /* Emoji pictures (docs/design/emoji.md): the faint light outline round each one, so');
  lines.push('     OpenMoji\'s black lines still show on a dark ground; its colour and its width in px');
  lines.push('     (0 is off). web/shared/emoji.js builds the outline\'s SVG filter from these two;');
  lines.push('     the desktop draws the same outline into each picture (widgets/emoji/outline.rs). */');
  v('emoji-outline');
  v('emoji-outline-width');
  lines.push('');
  lines.push('  /* Radii */');
  v('radius-sm');
  v('radius');
  v('radius-lg');
  // A popup's frame (.hos-popup), egui 0.38's own Frame::popup values, which theme.ron leaves as
  // they are (style/spacing.rs menu_margin, style/visuals.rs menu_corner_radius and popup_shadow:
  // offset 6,10, blur 8, black at alpha 96 of 255).
  lines.push(`  --popup-margin: 6px;`);
  lines.push(`  --popup-radius: 6px;`);
  lines.push(`  --popup-shadow: 6px 10px 8px rgba(0, 0, 0, 0.376);`);
  v('badge-radius');
  // A control's corner where egui draws its own (a text box, a radio's ring is round anyway): egui
  // 0.38's Widgets::dark corner for a control at rest, under the pointer and held, which theme.ron
  // leaves as it is (style/widget_visuals.rs). The universal button and cards take --radius.
  lines.push(`  --widget-radius: 6px;`);
  lines.push('');
  lines.push('  /* Spacing (derived from native tokens via x/16 rem conversion). --room opens or closes all of it');
  lines.push('     together: the Theme page\'s Space between things. */');
  lines.push('  --room: 1;');
  v('space-xs');
  v('space-sm');
  v('space-md');
  v('space-lg');
  v('space-xl');
  v('space-2xl');
  v('space-3xl');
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
  v('icon-small');
  lines.push('');
  lines.push('  /* Widget sizing */');
  v('button-height');
  // The universal button's padding round its words (theme.css .hos-button, widgets/button.rs).
  v('button-pad-x');
  v('button-pad-y');
  v('input-height');
  // The shared widgets' own sizes (theme.css .hos-card, .hos-badge, .hos-check, .hos-slider,
  // .hos-toggle; their desktop twins in src/gui/widgets/mod.rs and settings.rs styled_slider).
  v('card-padding');
  // A page's margin round its content (theme.css .hos-page): the 16 points the app's pages draw
  // round theirs (Notes, Tasks, Calendar: CentralPanel inner_margin(16.0)), which theme.ron has no
  // token for; the denser pages take the card padding instead (widgets::page_frame).
  lines.push(`  --page-margin: 16px;`);
  v('badge-pad-x');
  v('badge-pad-y');
  v('checkbox-size');
  v('slider-track-h');
  v('slider-thumb-r');
  v('settings-label-width');
  // The least a finger can hit (Theme > Buttons and sizes > Touch target): on a touch screen every control
  // is at least this tall and wide (theme.css, "pointer: coarse"; docs/design/phone-tester-path.md).
  lines.push(`  --touch-target: ${n(t.touch_target, 44)}px;`);
  v('sidebar-width');
  v('modal-width');
  // The widest a single-column page's column stands, in the middle of the page (theme.css
  // .hos-page.column; widgets/single_column.rs). In rem, so larger text gets a wider column, as it
  // does in the app, where size of everything grows every point.
  v('column-width');
  v('row-height');
  v('row-accent-width');
  // The space before a row's words (native item_padding; the chat's side panel starts its rows' words
  // this plus 2 px in, as left_panel.rs does).
  v('item-padding');
  // A section header's gap above and below (widgets::section_header; theme.css .hos-section-header).
  v('section-gap');
  v('row-gap');
  // A person's presence dot across (the chat's member rows, right_panel.rs).
  v('status-dot-size');
  v('header-height');
  lines.push(`  --content-width: none;`);
  lines.push('');
  lines.push('  /* Chat message-row avatar + pill (shared with native widgets/row.rs) */');
  v('avatar-size');
  v('avatar-gap');
  v('pill-radius');
  lines.push('  /* Each person\'s own colour (web/shared/person-color.js): how strong and how light a picture is, and how');
  lines.push('     light a name is to be read on this page, and on the rows of the direct messages (theme-values.js `people`). */');
  v('person-strength');
  v('person-light');
  v('person-name-light');
  v('person-name-light-dm');
  lines.push('');
  lines.push('  /* Nav group colors — native nav_legacy_* tokens (RED = platform entry,');
  lines.push('     GREEN = your stuff, BLUE = system). The -rgb triples exist for rgba() use. */');
  v('nav-red');
  v('nav-green');
  v('nav-blue');
  v('nav-sim');
  v('nav-settings');
  // Two more of the app's section colours (settings.rs section_accent): Settings' sections and
  // their names in its list wear them on the website too (2026-12-20).
  v('nav-tools');
  v('nav-dev');
  v('nav-red-rgb');
  v('nav-green-rgb');
  v('nav-blue-rgb');
  v('nav-sim-rgb');
  v('nav-settings-rgb');
  lines.push('');
  lines.push('  /* Chat section tints — shared with native draw_dm/groups/servers_section */');
  v('dm-bg');
  v('dm-row-bg');
  v('dm-row-hover');
  v('group-bg');
  v('group-row-bg');
  v('group-row-hover');
  v('server-bg');
  v('server-row-bg');
  v('server-row-hover');
  // The two grounds a list's rows take in turn (native widgets/contents_list.rs).
  v('list-row-bg');
  v('list-row-alt-bg');
  // The ink a conversation's header names it in: native's dm_accent ("DM: Ada") and group_accent
  // (a P2P group's name), src/gui/pages/chat.rs, the channel header.
  v('dm-accent');
  v('group-accent');
  // The scratch pad's own colour (native scratchpad_accent): its row's wash and bar while it is open.
  v('scratchpad-accent');
  lines.push('');
  lines.push('  /* Section colours past red, green and blue (the Apps page, 2026-10-19): cyan, magenta,');
  lines.push('     yellow, each a dark fill and a bright edge: the native section_* tokens. */');
  v('section-cyan-bg');
  v('section-cyan');
  v('section-magenta-bg');
  v('section-magenta');
  v('section-yellow-bg');
  v('section-yellow');
  lines.push('');
  // The page categories' colours (data/gui/navigation.json's `colour`, navigation.rs colour_of): the
  // line under each chapter of the Menu page without the corners (web/pages/menu-app.js), as the app's.
  lines.push('  /* The page categories\' colours (navigation.json), under the Menu page\'s chapters. */');
  v('nav-cat-humanity');
  v('nav-cat-play');
  v('nav-cat-chat');
  v('nav-cat-own-life');
  v('nav-cat-stuff');
  v('nav-cat-apps');
  v('nav-cat-library');
  v('nav-cat-dev');
  v('nav-cat-cheats');
  v('nav-cat-settings');
  lines.push('  /* The four corners (docs/design/navigation-redesign.md 13.8, rung 8, the website\'s mirror of');
  lines.push('     src/gui/pages/menu/corners.rs): each realm\'s colour, its bright shade (the triangle in the');
  lines.push('     corner), its deep one (the corner\'s word; 13.26) and what the deep one is');
  lines.push('     under the pointer, the ink on each and');
  lines.push('     on the deep one at rest; the page\'s tint at the window\'s edges (its strength, and its depth as');
  lines.push('     a share of the window\'s shorter side) and the slanted corners\' triangle. The same in the light');
  lines.push('     theme. */');
  v('realm-ink');
  for (const r of REALMS) {
    for (const part of ['', '-bright', '-deep', '-under', '-on']) v('realm-' + r + part);
    v('realm-' + r + '-on-bright', '/* theme-exempt: an ink, on a shade that is the same in both themes */');
    for (const part of ['-on-deep', '-on-under', '-quiet']) v('realm-' + r + part);
    // The column of icons, a step darker than the word (13.30), and its icons at rest.
    v('realm-' + r + '-column', '/* theme-exempt: a corner is the same in both themes, its icons with it */');
    v('realm-' + r + '-quiet-column');
    // The fade along the top bar (13.29): Back's and Forward's grounds, their inks, and the tabs' at rest.
    for (const part of ['-back', '-on-back', '-forward', '-on-forward', '-quiet-forward', '-number']) v('realm-' + r + part);
  }
  v('realm-area-alpha');
  v('realm-area-depth');
  v('realm-corner-size');
  v('nav-primary-height');
  v('nav-active-border-width');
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

// ── The website's light mode ──
//
// The ready-made light theme (data/gui/looks/themes.json), which the desktop app has too: a page that is
// light starts from it in both (docs/design/theme-page.md, step 5). Until 2026-12-23 its values were a table
// here, the website's alone.
//
// EVERY colour variable the :root block above defines must have a value in it, or be named in SAME, or
// the generator stops (see buildLight). That rule is the fix for half of the
// 2026-10-19 report "the light theme recoloured only the top menu": the old
// hand-written light block redefined 15 of the 45 colour variables, so every
// surface painted with the other 30 (panels, sidebars, strong text, the chat
// section tints) stayed dark. SAME says on purpose that a colour reads the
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
// mode the ink on the accent turns white (--text-on-accent, 5.5:1). A slider's track stands 3:1 or
// more on every light surface (WCAG's least for a control's edge; scripts/tests/contrast.test.js checks
// it), the cyan, magenta and yellow bands' names 4.5:1 on white, a conversation's name 4.8:1 on its
// header, and the emoji outline is off, for OpenMoji's own black lines already read there.
const THEMES_PATH = path.join(ROOT, 'data', 'gui', 'looks', 'themes.json');

/** What reads the same on a light page as on a dark one. */
const SAME = [
  // The page categories and the older groups: pills tint and border with them at low alpha, or a line under
  // a heading, which read on either ground.
  '--nav-red', '--nav-green', '--nav-blue', '--nav-sim', '--nav-settings', '--nav-tools', '--nav-dev', '--scratchpad-accent',
  ...Object.values(THEME.colors.categories).map(([name]) => '--' + name),
  // The four corners' shades carry their own ink, never the page's (their numbers on the bell are the light
  // yellow's own).
  '--realm-ink', ...REALMS.flatMap((r) => ['', '-bright', '-deep', '-under', '-on', '-on-bright', '-on-deep', '-on-under', '-quiet', '-column', '-quiet-column', '-back', '-on-back', '-forward', '-on-forward', '-quiet-forward', '-number'].map((part) => `--realm-${r}${part}`)),
  // The Maps page's space is black in both (it is space; the line that defines --map-space says so with
  // theme-exempt), and its symbols sit on it.
  '--map-space', '--map-orbit-planet', '--map-orbit-moon', '--map-orbit-minor', '--map-label', '--map-label-minor', '--map-label-halo',
  '--map-belt', '--map-belt-outer', '--map-reference', '--map-room-fill', '--map-room-edge',
  // The map of homes is drawn on space too.
  '--map-home-free', '--map-home-taken', '--map-home-yours', '--map-home-park', '--map-home-shared', '--map-home-street', '--map-home-cloud', '--map-home-cloud-2',
  '--map-road-done', '--map-road-now', '--map-road-next', '--map-road-later', // and the Roadmap
  '--emoji-outline', // off by its width
  '--pressed-fill', // a see-through black, over a pale button as over a dark one
];

/** The light theme's values by variable, and 'same': LIGHT the colours, LIGHT_OTHER the numbers. */
function lightOf(themes, shipped) {
  const values = themes.themes.find((t) => t.id === 'light').values;
  const css = THEME.css(values, (name) => {
    // People's colours are as strong and as light, and only a name goes darker; the corners are the shipped
    // ones, and only their numbers go with the light yellow under the bell (13.32).
    if (/^(person|realm)_/.test(name)) return shipped[name];
    throw new Error('gen-theme-css: the light theme needs a corner\'s every shade and the ink, and everything a name stands on: ' + name + ' too');
  });
  const some = (number) => Object.fromEntries(Object.entries(css).filter(([, v]) => /^(#|rgba?\()/.test(v) !== number));
  return {
    colors: Object.assign(some(false), {
      // A field is white on a grey page here; the app's is the well's grey.
      '--bg-input': values.bg_card,
    }, Object.fromEntries(SAME.map((name) => [name, 'same']))),
    numbers: some(true),
  };
}
const { colors: LIGHT, numbers: LIGHT_OTHER } = lightOf(JSON.parse(fs.readFileSync(THEMES_PATH, 'utf8')), themeValues(parseTheme(fs.readFileSync(RON_PATH, 'utf8'))));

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
      "  Add a light colour to the light theme in data/gui/looks/themes.json, or the variable to SAME in scripts/gen-theme-css.js."
    );
  }
  const out = [];
  out.push('/* The light mode: the ready-made light theme (data/gui/looks/themes.json). shell.js sets');
  out.push('   data-theme="light" on <html> from the Theme page\'s choice. :root[data-theme] and');
  out.push('   not a bare [data-theme], so it outranks a page <style> that sets its own');
  out.push('   :root variables. */');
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
    if (tokens[k]) console.log(`  ${k} -> ${THEME.css({ [k]: themeValues(tokens)[k] }, (name) => themeValues(tokens)[name])['--' + THEME.variables(k)[0]]}`);
  });
}

// Run when called as a script; scripts/tests/web-theme-light.test.js requires it
// to check theme.css against it and to see the light-coverage rule refuse.
if (require.main === module) main();
module.exports = { parseTheme, themeValues, buildCss, buildLight, LIGHT, LIGHT_OTHER, BEGIN, END, RON_PATH, CSS_PATH };
