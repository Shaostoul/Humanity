/**
 * What each value of a theme is on the website. A theme's values go by data/gui/theme.ron's names, in the
 * desktop app and here, so one made in either works in both (docs/design/theme-page.md, step 5). This says
 * which variables of theme.css each one is, and what is worked out from it.
 *
 * scripts/gen-theme-css.js writes theme.css with it, the light mode too, and shared/settings.js puts a
 * person's own look on a page with it, so a colour chosen is drawn just as the same colour in theme.ron is.
 *
 *   HosTheme.colors                every colour of a theme, in the app's cards: { main: { accent: [...] } }
 *   HosTheme.sizes                 every number the website uses: { button_height: ['px', 'button-height'] }
 *   HosTheme.unseen                the values no page of the website asks for yet: the Theme page has no row for them
 *   HosTheme.variables(name)       the variables a value is, without their two dashes; [] if the website has none
 *   HosTheme.css(values, has)      { '--accent': '#44cc66', ... } for some values of a theme; has(name) gives the
 *                                  colour in use of one that is not among them (a corner's other shades)
 *   HosTheme.read(name, css)       the theme's value a variable of theme.css says, the other way round
 *   HosTheme.isLight(hex)          is a page of this colour a light one
 *   HosTheme.accentShade(hex, light)   the accent under the pointer
 *   HosTheme.shades                how the four corners' shades and inks are worked out
 *   HosTheme.people                how each person's own colour is worked out (shared/person-color.js)
 */
(function (make) {
  'use strict';
  const it = make();
  if (typeof module === 'object' && module.exports) module.exports = it;
  if (typeof window === 'object') window.HosTheme = it;
})(function () {
  'use strict';

  // ── The colours ──
  // By the cards of the app's Theme page (src/gui/pages/theme_page/), in its order: those of its Colors, then
  // those of its other parts. [] is one the website does not draw: a theme still carries it, so one from the
  // app goes back whole.
  const colors = {
    main: {
      bg_primary: ['bg'], bg_secondary: ['bg-secondary'], bg_tertiary: ['bg-tertiary', 'bg-input'], bg_card: ['bg-card'], row_stripe: ['row-stripe'],
      bg_modal: ['bg-modal'], accent: ['accent', 'accent-dim'], accent_hover: ['accent-hover'],
      text_on_accent: ['text-on-accent'],
      text_primary: ['text'], text_secondary: ['text-secondary'], text_muted: ['text-muted'], text_strong: ['text-strong'],
      success: ['success'], warning: ['warning'], warning_bg: ['warning-bg'], danger: ['danger'], danger_bg: ['danger-bg'], info: ['info'],
      orbit_line: [], constellation_line: [], badge_owner: ['badge-owner'], badge_admin: ['badge-admin'], badge_mod: ['badge-mod'], badge_verified: ['badge-verified'],
    },
    inspector: { axis_x: ['axis-x'], axis_y: ['axis-y'], axis_z: ['axis-z'], inspect_bounds: ['inspect-bounds'], inspect_box: ['inspect-box'], inspect_collision: ['inspect-collision'] },
    emoji: { emoji_outline: ['emoji-outline'] },
    panels: {
      bg_panel: ['bg-panel'], bg_sidebar: ['bg-sidebar'], bg_sidebar_dark: ['bg-sidebar-dark'],
      dm_bg: ['dm-bg'], dm_row_bg: ['dm-row-bg'], dm_row_hover: ['dm-row-hover'], group_bg: ['group-bg'], group_row_bg: ['group-row-bg'],
      dm_accent: ['dm-accent'], group_row_hover: ['group-row-hover'], server_bg: ['server-bg'], server_row_bg: ['server-row-bg'],
      server_row_hover: ['server-row-hover'], list_row_bg: ['list-row-bg'], list_row_alt_bg: ['list-row-alt-bg'], group_accent: ['group-accent'], scratchpad_accent: ['scratchpad-accent'],
      slider_track: ['slider-track'], badge_donor: ['badge-donor'], badge_live: ['badge-live'],
    },
    // The older names of the app's red, green and blue groups are the ones the website wears.
    groups: {
      nav_reality: [], nav_sim: ['nav-sim', 'nav-sim-rgb'], nav_tools: ['nav-tools'], nav_settings: ['nav-settings', 'nav-settings-rgb'], nav_dev: ['nav-dev'],
      nav_legacy_red: ['nav-red', 'nav-red-rgb'], nav_legacy_green: ['nav-green', 'nav-green-rgb'], nav_legacy_blue: ['nav-blue', 'nav-blue-rgb'],
      section_cyan: ['section-cyan'], section_cyan_bg: ['section-cyan-bg'], section_magenta: ['section-magenta'], section_magenta_bg: ['section-magenta-bg'],
      section_yellow: ['section-yellow'], section_yellow_bg: ['section-yellow-bg'],
    },
    studio: {
      studio_source_camera: [], studio_source_screen: [], studio_source_microphone: [], studio_source_chat: [], studio_source_image: [], studio_source_text: [],
      studio_source_timer: [], studio_source_border: [], studio_source_label: [], studio_afk: [], studio_meter_bg: [],
    },
    music: {
      music_role_pad: [], music_role_bass: [], music_role_drone: [], music_role_choir: [], music_role_bells: [], music_role_melody: [], music_role_percussion: [], music_role_texture: [],
    },
    // Maps and charts (charts.rs). The website draws the first alone: the price in web/shared/candle-chart.css.
    charts: Object.fromEntries([1, 2, 3, 4, 5, 6, 7, 8].map((n) => ['chart_' + n, ['chart-' + n]])),
    maps: {
      map_space: ['map-space'], map_orbit_planet: ['map-orbit-planet'], map_orbit_moon: ['map-orbit-moon'], map_orbit_minor: ['map-orbit-minor'],
      map_reference: ['map-reference'], map_label: ['map-label'], map_label_minor: ['map-label-minor'], map_label_halo: ['map-label-halo'],
      map_belt: ['map-belt'], map_belt_outer: ['map-belt-outer'], map_room_fill: ['map-room-fill'], map_room_edge: ['map-room-edge'],
      map_home_free: ['map-home-free'], map_home_taken: ['map-home-taken'], map_home_yours: ['map-home-yours'], map_home_park: ['map-home-park'],
      map_home_shared: ['map-home-shared'], map_home_street: ['map-home-street'], map_home_cloud: ['map-home-cloud'], map_home_cloud_2: ['map-home-cloud-2'],
      map_road_done: ['map-road-done'], map_road_now: ['map-road-now'], map_road_next: ['map-road-next'], map_road_later: ['map-road-later'],
    },
    // Buttons and sizes, Menu and corners, and Lines and borders (controls.rs, corners.rs, lines.rs).
    pointed: { hover_fill: ['hover-fill', 'bg-hover', 'bg-card-hover'], hover_outline: ['hover-outline'], hover_glow_color: ['hover-glow-color'], pressed_fill: ['pressed-fill'] },
    corners: {}, // filled below: each corner's three shades, and the ink on them
    categories: Object.fromEntries(['humanity', 'play', 'chat', 'own_life', 'stuff', 'apps', 'library', 'dev', 'cheats', 'settings'].map((c) => ['nav_cat_' + c, ['nav-cat-' + c.replace(/_/g, '-')]])),
    lines: { border: ['border'], border_focus: ['border-focus'] },
  };
  const REALMS = ['life', 'system', 'play', 'society'];
  REALMS.forEach((r) => { colors.corners[`realm_${r}_bright`] = [`realm-${r}-bright`]; colors.corners[`realm_${r}`] = [`realm-${r}`]; colors.corners[`realm_${r}_deep`] = [`realm-${r}-deep`]; });
  colors.corners.realm_ink = ['realm-ink'];

  // ── The numbers ──
  // How each is written (px; text: a share of the reader's text size, 16 pixels where they left it; or rem: the
  // same, opened and closed with the space between things), then its variables. One of the app's that is not here changes nothing on the website.
  const sizes = {
    avatar_size: ['px', 'avatar-size'], avatar_gap: ['px', 'avatar-gap'], row_height: ['px', 'row-height'], row_accent_width: ['px', 'row-accent-width'],
    header_height: ['px', 'header-height'], button_height: ['px', 'button-height'], input_height: ['px', 'input-height'], badge_padding_h: ['px', 'badge-pad-x'],
    badge_padding_v: ['px', 'badge-pad-y'], status_dot_size: ['px', 'status-dot-size'], checkbox_size: ['px', 'checkbox-size'],
    map_orbit_width: ['px', 'map-orbit-width'], map_label_size: ['px', 'map-label-size'], map_room_fill_alpha: ['', 'map-room-fill-alpha'],
    sidebar_width: ['px', 'sidebar-width'], settings_label_width: ['px', 'settings-label-width'], modal_width: ['px', 'modal-width'], column_width: ['text', 'column-width'], icon_small: ['px', 'icon-small'],
    row_gap: ['px', 'row-gap'], section_gap: ['px', 'section-gap'], item_padding: ['px', 'item-padding'], card_padding: ['px', 'card-padding'],
    button_padding_h: ['px', 'button-pad-x'], button_pad_y: ['px', 'button-pad-y'],
    spacing_xs: ['rem', 'space-xs'], spacing_sm: ['rem', 'space-sm'], spacing_md: ['rem', 'space-md'], spacing_lg: ['rem', 'space-lg'], spacing_xl: ['rem', 'space-xl', 'space-2xl', 'space-3xl'],
    slider_track_height: ['px', 'slider-track-h'], slider_thumb_radius: ['px', 'slider-thumb-r'],
    border_radius: ['px', 'radius'], border_radius_lg: ['px', 'radius-lg'], border_radius_widget: ['px', 'radius-sm'], badge_radius: ['px', 'badge-radius'], pill_radius: ['px', 'pill-radius'],
    hover_outline_width: ['px', 'hover-outline-width'], hover_glow: ['px', 'hover-glow'], off_solid: ['', 'off-solid'], button_fill: ['', 'button-fill'],
    emoji_outline_width: ['px', 'emoji-outline-width'], person_strength: ['', 'person-strength'], person_light: ['', 'person-light'],
    nav_primary_height: ['px', 'nav-primary-height'], nav_active_border_width: ['px', 'nav-active-border-width'],
    realm_area_alpha: ['', 'realm-area-alpha'], realm_area_depth: ['', 'realm-area-depth'], realm_corner_size: ['px', 'realm-corner-size'],
  };
  /** These have their variables, and no page asks for them yet: a row for one would change nothing a person
   *  sees (scripts/tests/theme-share-web.test.js keeps the list true). */
  const unseen = ['chart_2', 'chart_3', 'chart_4', 'chart_5', 'chart_6', 'chart_7', 'chart_8', 'map_orbit_moon', 'group_row_hover', 'list_row_bg', 'list_row_alt_bg', 'row_height', 'header_height', 'button_height', 'input_height', 'map_orbit_width', 'sidebar_width', 'modal_width', 'realm_corner_size'];
  /** How many times the value a variable is. */
  const TIMES = { 'space-2xl': 1.5, 'space-3xl': 2 };

  const all = Object.assign({}, ...Object.values(colors));
  const variables = (name) => all[name] || (sizes[name] || []).slice(1);

  // ── A colour as numbers ──
  /** Red, green and blue of 255, and how solid it is, of 1; null for what is no colour. Four such numbers
   *  are taken as they are: theme.ron's, which are finer than #rrggbbaa. */
  function parts(hex) {
    if (Array.isArray(hex)) return hex;
    if (!/^#([0-9a-f]{6}|[0-9a-f]{8})$/i.test(hex)) return null;
    const at = (i) => parseInt(hex.slice(i, i + 2), 16);
    return [at(1), at(3), at(5), hex.length === 9 ? at(7) / 255 : 1];
  }
  const hexOf = (rgb) => '#' + rgb.map((v) => Math.max(0, Math.min(255, Math.round(v))).toString(16).padStart(2, '0')).join('');
  const linear = (v) => { const s = v / 255; return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4; };
  const luminance = (rgb) => 0.2126 * linear(rgb[0]) + 0.7152 * linear(rgb[1]) + 0.0722 * linear(rgb[2]);
  const contrast = (a, b) => { const [x, y] = [luminance(a), luminance(b)]; return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); };
  const BLACK = [0, 0, 0], WHITE = [255, 255, 255];
  /** A colour that black stands out on more than white does (the app's Theme::is_light). */
  function isLight(hex) { const c = parts(hex); return !!c && contrast(c, BLACK) > contrast(c, WHITE); }

  const few = (v) => String(+(+v).toFixed(3));
  const seenThrough = (c, alpha) => (alpha >= 0.999 ? hexOf(c.slice(0, 3)) : `rgba(${c.slice(0, 3).map(Math.round).join(', ')}, ${few(alpha)})`);
  /** The see-through colours laid over a control. */
  const LAID_OVER = ['hover_fill', 'pressed_fill'];
  /** A see-through colour laid OVER a control, the same to the eye as in the desktop app. The app mixes it in
   *  linear light (theme.rs `translucent`), a browser does not, so the same 12% white is #626262 over black
   *  there and #1f1f1f here: this takes the alpha that gives the app's result, a pale one over black and a dark
   *  one over white. */
  function overlay(c) {
    if (c[3] >= 1) return hexOf(c.slice(0, 3));
    const encoded = (a) => (a <= 0.0031308 ? a * 12.92 : 1.055 * a ** (1 / 2.4) - 0.055);
    return seenThrough(c, luminance(c) > 0.18 ? encoded(c[3]) : 1 - encoded(1 - c[3]));
  }

  /** A value as theme.css writes its first variable, as a theme names it: a number, or #rrggbb and #rrggbbaa. */
  function read(name, text) {
    if (sizes[name]) return parseFloat(String(text).replace(/^calc\(/, '')) * (['rem', 'text'].includes(sizes[name][0]) ? 16 : 1);
    const m = /^rgba?\(([^)]+)\)$/.exec(text), c = m ? m[1].split(',').map(Number) : parts(text);
    if (!c) return undefined;
    let alpha = c.length > 3 ? c[3] : 1;
    if (LAID_OVER.includes(name) && alpha < 1) alpha = luminance(c) > 0.18 ? linear(alpha * 255) : 1 - linear((1 - alpha) * 255);
    return hexOf(alpha < 0.999 ? [c[0], c[1], c[2], alpha * 255] : c.slice(0, 3));
  }

  /** What a pointer over the accent turns it into: what the shipped accents do (data/gui/theme.ron, and the
   *  ready-made light theme), lighter on a dark page and darker on a light one. */
  function accentShade(hex, light) {
    return hexOf(parts(hex).slice(0, 3).map((v) => (light ? v * 0.83 : v + (255 - v) * 0.2)));
  }

  // ── A corner's shades ──
  // The three of each of the four corners (docs/design/navigation-redesign.md 13.26), in step with the
  // desktop's src/gui/theme/realm_shades.rs: each is kept darker than the one before, and the ink on each is
  // one that can be read there.
  /** The least one shade stands off the next, what words need to be read, and how far a name at rest is
   *  mixed into its ground (realm_shades.rs STEP, READS, QUIET). */
  const STEP = 1.8, READS = 4.5, QUIET = 0.25;
  const mix = (a, b, k) => a.map((v, i) => Math.round(v + (b[i] - v) * k));
  /** `c`, a twentieth at a time toward `end` until it `fits`; `end` itself when nothing before it does. */
  function toward(c, end, fits) {
    for (let k = 0; k < 20; k++) {
      const m = mix(c, end, k / 20);
      if (fits(m)) return m;
    }
    return end;
  }
  /** The three as chosen, moved no more than it takes to keep each darker than the one before. */
  function inOrder({ bright, middle, deep }) {
    const over = (a, b) => contrast(a, b) >= STEP && luminance(a) > luminance(b);
    let mid = toward(middle, BLACK, (c) => over(WHITE, c));
    mid = toward(mid, WHITE, (c) => over(c, BLACK));
    return { bright: toward(bright, WHITE, (c) => over(c, mid)), middle: mid, deep: toward(deep, BLACK, (c) => over(mid, c)) };
  }
  /** The corners' ink where it reads on `fill`, else black or white, whichever reads better. */
  function inkOn(fill, ink) {
    if (contrast(ink, fill) >= READS) return ink;
    return contrast(WHITE, fill) >= contrast(BLACK, fill) ? WHITE : BLACK;
  }
  /** The ink of an icon and a name at rest: stepped back toward the ground, no further than it reads. */
  function quietOn(fill, ink) {
    const on = inkOn(fill, ink);
    return toward(mix(on, fill, QUIET), on, (c) => contrast(c, fill) >= READS);
  }
  /** A button of the column, or the word, under the pointer: halfway from the word's shade to the open page's. */
  const under = ({ middle, deep }) => mix(deep, middle, 0.5);
  /** The column of icons: a step darker than its corner's word (13.30; realm_shades.rs `column`). */
  const COLUMN = 0.4;
  /** The fade along the top bar (13.29; realm_shades.rs BACK, FORWARD, LAST, `tab`): how far toward black each
   *  band right of the clock goes, Back and Forward and then tab `k` of `n`, from 0 (shell.js navTabFade says the
   *  tabs' to theme.css's colours). */
  const BACK = 0.2, FORWARD = 0.4, LAST = 0.8;
  const faded = (c, by) => mix(c, BLACK, by);
  const tab = (k, n) => FORWARD + Math.min(FORWARD - BACK, (LAST - FORWARD) / Math.max(n, 1)) * (k + 1);
  const shades = { STEP, READS, COLUMN, BACK, FORWARD, LAST, contrast, luminance, inOrder, inkOn, quietOn, under, faded, tab };

  /** A small number in a corner's colour on `ground` (realm_shades.rs `number_on`): the colour at its
   *  brightest and a quarter of the way to white, then as much lighter as it takes to be read there. */
  function numberOn(c, ground) {
    const most = Math.max(...c, 1), lit = mix(c.map((v) => Math.round(v * 255 / most)), WHITE, QUIET);
    return toward(lit, contrast(WHITE, ground) >= contrast(BLACK, ground) ? WHITE : BLACK, (d) => contrast(d, ground) >= READS);
  }

  /** Everything theme.css says of one corner: its colour, its brighter and deeper shades, the deep one under
   *  the pointer, and the ink on each; `low` is the bell's ground, for the corner's number on it. */
  function cornerCss(r, chosen, ink, low) {
    const s = inOrder(chosen), lit = under(s), out = {};
    const is = (part, c) => { out[`--realm-${r}${part}`] = hexOf(c); };
    is('', s.middle); is('-bright', s.bright); is('-deep', s.deep); is('-under', lit);
    is('-on', inkOn(s.middle, ink)); is('-on-bright', inkOn(s.bright, ink)); is('-on-deep', inkOn(s.deep, ink)); is('-on-under', inkOn(lit, ink)); is('-quiet', quietOn(s.deep, ink));
    // The column of icons under the word, and its icons at rest.
    const column = faded(s.deep, COLUMN);
    is('-column', column); is('-quiet-column', quietOn(column, ink));
    // The number of its notices on the bell, on the bell's ground while some wait (13.32).
    if (low) is('-number', numberOn(s.middle, low));
    // Back and Forward, and the ink of every tab after them: the one that reads on Forward's, the lightest.
    const back = faded(s.middle, BACK), forward = faded(s.middle, FORWARD);
    is('-back', back); is('-on-back', inkOn(back, ink)); is('-forward', forward); is('-on-forward', inkOn(forward, ink)); is('-quiet-forward', quietOn(forward, ink));
    return out;
  }

  /** The darker yellows beside the WIP badge (13.28, 13.32; realm_shades.rs `warning_steps`): the warning colour
   *  taken down half a step for the size, one for the language, another for the line round the bell and another
   *  for the bell's ground while something waits. */
  function warningSteps(warning) {
    const below = (c, by) => toward(c, BLACK, (d) => contrast(c, d) >= by), badge = warning.slice(0, 3).map(Math.round);
    const dark = below(badge, STEP), deep = below(dark, STEP);
    return { gold: below(badge, Math.sqrt(STEP)), dark, deep, low: below(deep, STEP) };
  }
  /** Those, and black or white on each. */
  function warningCss(warning) {
    const out = {};
    for (const [part, c] of Object.entries(warningSteps(warning))) {
      out['--warning-' + part] = hexOf(c);
      out[`--warning-${part}-on`] = hexOf(contrast(WHITE, c) >= contrast(BLACK, c) ? WHITE : BLACK);
    }
    return out;
  }

  // ── Each person's own colour ──
  // (the operator, 2026-12-25: "I feel like we should make the user names different color from the text."), in
  // step with the app's src/gui/theme/people.rs: OKLCH, whose equal numbers look equally light and strong whatever
  // the hue, the hue from the person's key (shared/person-color.js). A page draws it with CSS's own oklch(), from
  // theme.ron's two numbers and the lightness of the names, worked out here: the picture's, moved toward white on
  // a dark page or toward black on a light one as far as it takes to be read. Both sides are held to
  // scripts/tests/fixtures/person-colors-v1.json.
  /** How strong a colour is at a person_strength of 1 (CSS's 100%), and what a name needs to be read: WCAG's 4.5
   *  and a little, so that rounding to a screen's 255 steps never takes one below. */
  const FULL = 0.4, NAME_READS = 4.6;
  /** What a name stands on: the page's own ground first. The rows of the direct messages are grounds of their own. */
  const GROUNDS = ['bg_primary', 'bg_secondary', 'bg_tertiary', 'bg_card', 'row_stripe', 'bg_panel', 'bg_sidebar', 'bg_sidebar_dark'], DM_GROUNDS = ['dm_row_bg', 'dm_row_hover'];
  /** A colour of OKLCH as linear red, green and blue (CSS Color 4's numbers), cut to what a screen has. */
  function oklch(light, strength, hue) {
    const at = hue * Math.PI / 180, a = Math.cos(at) * strength, b = Math.sin(at) * strength;
    const l = (light + 0.3963377774 * a + 0.2158037573 * b) ** 3, m = (light - 0.1055613458 * a - 0.0638541728 * b) ** 3, s = (light - 0.0894841775 * a - 1.2914855480 * b) ** 3;
    return [4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s, -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s].map((v) => Math.min(1, Math.max(0, v)));
  }
  /** That colour as #rrggbb; `share` is a person_strength. */
  const personHex = (light, share, hue) => hexOf(oklch(light, share * FULL, hue).map((v) => 255 * (v <= 0.0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - 0.055)));
  /** The lightness nearest `from` at which a name of any hue is read on every one of `grounds` (each [r, g, b]). */
  function nameLight(share, from, grounds) {
    const off = (y, g) => (Math.max(y, g) + 0.05) / (Math.min(y, g) + 0.05), on = grounds.map(luminance);
    const up = !on.length || off(1, on[0]) >= off(0, on[0]);
    const reads = (light) => { for (let hue = 0; hue < 360; hue += 10) { const c = oklch(light, share * FULL, hue), y = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]; if (!on.every((g) => off(y, g) >= NAME_READS)) return false; } return true; };
    for (let k = 0; k <= 100; k++) {
      const light = from + (up ? 0.01 : -0.01) * k;
      if (light < 0 || light > 1) break;
      if (reads(light)) return +light.toFixed(3);
    }
    return up ? 1 : 0;
  }
  const people = { FULL, READS: NAME_READS, GROUNDS, DM_GROUNDS, hex: personHex, nameLight };
  /** The lightness of names on the page's grounds, and on the rows of the direct messages. */
  function peopleCss(value) {
    const share = +value('person_strength'), from = +value('person_light');
    const on = (names) => names.map((name) => parts(value(name))).filter(Boolean).map((c) => c.slice(0, 3).map(Math.round));
    return { '--person-name-light': String(nameLight(share, from, on(GROUNDS))), '--person-name-light-dm': String(nameLight(share, from, on(DM_GROUNDS))) };
  }

  function css(values, has) {
    const out = {}, corners = new Set();
    if (['person_strength', 'person_light', ...GROUNDS, ...DM_GROUNDS].some((name) => name in values)) Object.assign(out, peopleCss((name) => (name in values ? values[name] : has(name))));
    for (const [name, value] of Object.entries(values)) {
      const names = variables(name);
      if (sizes[name]) {
        const unit = sizes[name][0];
        if (typeof value !== 'number' || !isFinite(value)) continue;
        names.forEach((v) => {
          const n = value * (TIMES[v] || 1);
          // Every space between things opens and closes together (--room, the Theme page's Space between things).
          out['--' + v] = unit === 'rem' ? `calc(${+(n / 16).toFixed(4)}rem * var(--room))` : unit === 'text' ? +(n / 16).toFixed(4) + 'rem' : n + unit;
        });
        continue;
      }
      const c = names.length ? parts(value) : null;
      if (!c) continue;
      if (/^realm_/.test(name)) { (name === 'realm_ink' ? REALMS : [name.split('_')[1]]).forEach((r) => corners.add(r)); if (name !== 'realm_ink') continue; }
      // Another yellow is another ground for the corners' numbers on the bell.
      if (name === 'warning') { Object.assign(out, warningCss(c)); if (has('realm_life')) REALMS.forEach((r) => corners.add(r)); }
      names.forEach((v) => {
        out['--' + v] = v.endsWith('-rgb') ? c.slice(0, 3).map(Math.round).join(', ') : v === 'accent-dim' ? seenThrough(c, 0.15) : LAID_OVER.includes(name) ? overlay(c) : seenThrough(c, c[3]);
      });
    }
    corners.forEach((r) => {
      const color = (name) => parts(values[name] || has(name)).slice(0, 3).map(Math.round);
      Object.assign(out, cornerCss(r, { bright: color(`realm_${r}_bright`), middle: color(`realm_${r}`), deep: color(`realm_${r}_deep`) }, color('realm_ink'), warningSteps(color('warning')).low));
    });
    return out;
  }

  return { colors, sizes, unseen, variables, css, read, isLight, contrast, parts, accentShade, shades, people };
});
