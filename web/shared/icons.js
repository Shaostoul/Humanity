/**
 * HumanityOS Shared Icon System
 *
 * WHY: Consistent SVG icons everywhere, with user-adjustable stroke weight.
 *      No more emoji rendering inconsistencies across platforms.
 *
 * USAGE:
 *   <script src="/shared/icons.js"></script>
 *   hosIcon('chat')              → returns SVG string at default size (20px)
 *   hosIcon('chat', 24)          → returns SVG string at 24px
 *   hosIcon('lock', 16, '#f80')  → 16px, custom color override
 *
 * User preference stored in localStorage as 'hos_icon_weight' (default: 3).
 * Weight range: 1–6, applied as stroke-width on all icons.
 *
 * Icons use viewBox="0 0 48 48" for easy authoring. Stroke-width is set
 * via CSS custom property --icon-weight so all icons update in real-time.
 */
(function() {
  // ── Read user preference ──
  var defaultWeight = 3;
  var stored = localStorage.getItem('hos_icon_weight');
  var weight = stored ? parseFloat(stored) : defaultWeight;
  if (isNaN(weight) || weight < 1 || weight > 6) weight = defaultWeight;

  // Apply as CSS custom property on :root so all icons inherit
  document.documentElement.style.setProperty('--icon-weight', weight);

  // ── Icon paths (viewBox 0 0 48 48) ──
  // Each value is the SVG inner content (no <svg> wrapper).
  var PATHS = {
    // ── The app's own drawings (src/gui/widgets/icons.rs, paint_<name>), by the names data files use
    //    (data/how_to/categories.json): filled where the app fills them ──
    bolt: '<path d="M29.8,2.4 L13.4,26.9 H23.9 L18.2,45.6 L34.6,21.1 H24.1 Z" fill="currentColor" stroke="none"/>',
    droplet: '<path d="M24,3.8 L10.8,24 A14.4,14.4 0 1 0 37.2,24 Z" fill="currentColor" stroke="none"/>',
    hammer: '<rect x="10.8" y="9.6" width="26.4" height="9.6" rx="1" fill="currentColor" stroke="none"/><line x1="26.4" y1="19.2" x2="38.4" y2="40.8" stroke-width="5.8"/>',
    house: '<rect x="9.9" y="22" width="28.2" height="18.1" rx="1"/><path d="M5.9,22 H42.1 L24,5.9 Z"/>',
    leaf: '<path d="M5.8,37.4 L39.4,8.6 L42.2,22.1 L19.2,43.2 Z" fill="currentColor" stroke="none"/>',
    lifebuoy: '<circle cx="24" cy="24" r="19.2"/><circle cx="24" cy="24" r="8.6"/><line x1="32.6" y1="24" x2="43.2" y2="24"/><line x1="24" y1="32.6" x2="24" y2="43.2"/><line x1="15.4" y1="24" x2="4.8" y2="24"/><line x1="24" y1="15.4" x2="24" y2="4.8"/>',
    person: '<circle cx="24" cy="16.8" r="9.6" fill="currentColor" stroke="none"/><path d="M7.2,28.8 H40.8 A16.8,12 0 0 1 7.2,28.8 Z"/>',
    wallet: '<rect x="3.6" y="9.6" width="40.8" height="28.8" rx="3"/><circle cx="38.6" cy="24" r="2.9" fill="currentColor" stroke="none"/>',
    // ── Navigation / Core ──
    network: '<path d="M6,6 H36 V30 H18 L12,36 V30 H6 Z"/><line x1="12" y1="14" x2="30" y2="14"/><line x1="12" y1="22" x2="24" y2="22"/><path d="M36,14 H42 V36 H36 V42 L30,36 H24"/>',
    chat: '<path d="M6,6 H42 V32 H18 L12,38 V32 H6 Z"/><line x1="14" y1="16" x2="34" y2="16"/><line x1="14" y1="24" x2="28" y2="24"/>',
    profile: '<circle cx="24" cy="16" r="10"/><path d="M6,44 A18,18 0 0 1 42,44"/>',
    user: '<circle cx="24" cy="16" r="10"/><path d="M6,44 A18,18 0 0 1 42,44"/>',
    plan: '<rect x="4" y="7" width="40" height="34" rx="3"/><path d="M13,25 L24,14 L35,25"/><path d="M17,22 L17,34 L31,34 L31,22"/>',
    server: '<rect x="8" y="9" width="32" height="12" rx="2"/><rect x="8" y="27" width="32" height="12" rx="2"/><circle cx="14" cy="15" r="1.5"/><circle cx="14" cy="33" r="1.5"/>',
    // Two scripts side by side, the usual sign for a choice of language (the app's icons.rs paint_translate).
    translate: '<path d="M15,4 V10 M3,10 H27 M22,10 L18.5,18 L12.5,25 L4,30 M8,10 L11.5,18 L16,24 L21,28"/><path d="M22,45 L32.5,19 L43,45 M25.5,36.5 H39.5"/>',
    building: '<rect x="8" y="6" width="22" height="38" rx="2"/><path d="M30,20 L40,20 L40,44 L30,44"/><path d="M15,14 L23,14 M15,22 L23,22 M15,30 L23,30"/>',
    users: '<circle cx="18" cy="16" r="8"/><path d="M4,42 A14,14 0 0 1 32,42"/><circle cx="34" cy="18" r="6"/><path d="M32,42 A10,10 0 0 1 44,42"/>',
    // Crown, marks a group the current user created/owns (vs joined).
    crown: '<path d="M8,34 L11,16 L19,26 L24,12 L29,26 L37,16 L40,34 Z"/><line x1="8" y1="40" x2="40" y2="40"/>',
    home: '<polyline points="6,24 24,6 42,24"/><polyline points="10,22 10,42 38,42 38,22"/><rect x="18" y="28" width="12" height="14" rx="1"/>',
    // The door into the world on Play's band (the desktop's widgets/icons.rs `paint_door`): a
    // doorway, its door swung open toward you, an arrow going in.
    door: '<polyline points="14,45 14,3 34,3 34,45"/><path d="M34,3 L45,8 L45,47 L34,45 Z" fill="currentColor"/><line x1="2" y1="26" x2="26" y2="26"/><polyline points="19,19 26,26 19,33"/>',
    inventory: '<rect x="10" y="16" width="28" height="26" rx="3"/><path d="M16,16 V10 A8,8 0 0 1 32,10 V16"/><rect x="16" y="24" width="16" height="8" rx="1"/><line x1="24" y1="26" x2="24" y2="30"/>',
    tasklist: '<rect x="8" y="6" width="32" height="38" rx="3"/><path d="M18,6 V4 A6,6 0 0 1 30,4 V6"/><polyline points="14,18 17,21 22,16"/><line x1="26" y1="19" x2="36" y2="19"/><polyline points="14,28 17,31 22,26"/><line x1="26" y1="29" x2="36" y2="29"/><line x1="14" y1="38" x2="22" y2="38"/><line x1="26" y1="38" x2="34" y2="38"/>',
    calendar: '<rect x="6" y="8" width="36" height="36" rx="3"/><line x1="6" y1="18" x2="42" y2="18"/><line x1="16" y1="8" x2="16" y2="4"/><line x1="32" y1="8" x2="32" y2="4"/><line x1="18" y1="18" x2="18" y2="44"/><line x1="30" y1="18" x2="30" y2="44"/><line x1="6" y1="28" x2="42" y2="28"/><line x1="6" y1="36" x2="42" y2="36"/>',
    map: '<polygon points="4,8 16,14 32,8 44,14 44,40 32,34 16,40 4,34"/><line x1="16" y1="14" x2="16" y2="40"/><line x1="32" y1="8" x2="32" y2="34"/>',
    mappin: '<path d="M24,42 C18,34 8,26 8,18 A16,16 0 0 1 40,18 C40,26 30,34 24,42 Z" fill="none"/><circle cx="24" cy="18" r="6"/>',
    market: '<rect x="6" y="22" width="36" height="22" rx="1"/><polyline points="6,22 6,12 42,12 42,22"/><path d="M6,12 Q14,20 22,12 Q30,20 38,12 Q42,16 42,22" fill="none"/><rect x="18" y="30" width="12" height="14" rx="1"/>',
    storefront: '<rect x="4" y="22" width="40" height="22" rx="1"/><polyline points="4,22 4,10 44,10 44,22"/><path d="M4,10 Q12,20 20,10 Q28,20 36,10 Q44,20 44,22" fill="none"/><rect x="16" y="30" width="16" height="14" rx="1"/><line x1="24" y1="30" x2="24" y2="44"/>',
    website: '<circle cx="24" cy="20" r="16"/><ellipse cx="24" cy="20" rx="7" ry="16"/><line x1="8" y1="20" x2="40" y2="20"/><path d="M10,12 Q24,16 38,12" fill="none"/><path d="M10,28 Q24,24 38,28" fill="none"/><line x1="24" y1="36" x2="24" y2="42"/><line x1="16" y1="42" x2="32" y2="42"/>',
    download: '<line x1="24" y1="6" x2="24" y2="30"/><polyline points="16,22 24,30 32,22"/><polyline points="8,36 8,42 40,42 40,36"/>',
    dev: '<polyline points="18,10 6,24 18,38"/><polyline points="30,10 42,24 30,38"/><line x1="28" y1="6" x2="20" y2="42"/>',
    settings: '<circle cx="24" cy="24" r="7"/><path d="M21,10 L21,4 L27,4 L27,10 L32,12 L36,8 L40,12 L36,16 L38,21 L44,21 L44,27 L38,27 L36,32 L40,36 L36,40 L32,36 L27,38 L27,44 L21,44 L21,38 L16,36 L12,40 L8,36 L12,32 L10,27 L4,27 L4,21 L10,21 L12,16 L8,12 L12,8 L16,12 Z"/>',
    ops: '<path d="M34,8 A12,12 0 0 0 18,16 L10,34 A6,6 0 1 0 16,40 L34,26 A12,12 0 0 0 42,16 L36,16 L36,10 L30,10 L30,14" fill="none"/><circle cx="13" cy="37" r="2"/>',
    // Apps (2026-10-20): four rounded squares, two by two, as the app's paint_apps draws the
    // Apps page's nav icon (filled there, outlined here like every icon of this set).
    apps: '<rect x="7" y="7" width="14" height="14" rx="3.5"/><rect x="27" y="7" width="14" height="14" rx="3.5"/><rect x="7" y="27" width="14" height="14" rx="3.5"/><rect x="27" y="27" width="14" height="14" rx="3.5"/>',
    games: '<path d="M10,16 A8,8 0 0 0 6,30 A6,6 0 0 0 14,34 L18,26 H30 L34,34 A6,6 0 0 0 42,30 A8,8 0 0 0 38,16 Z" fill="none"/><line x1="15" y1="20" x2="15" y2="26"/><line x1="12" y1="23" x2="18" y2="23"/><circle cx="31" cy="20" r="1.5"/><circle cx="35" cy="24" r="1.5"/>',
    // How-to (2026-10-23): three steps rising, the desktop's widgets::icons::paint_stairs.
    steps: '<polyline points="6,40 6,32 16,32 16,23 26,23 26,14 36,14 36,40 6,40"/>',
    journal: '<path d="M24,10 V40"/><path d="M24,10 C20,8 12,8 6,10 V40 C12,38 20,38 24,40" fill="none"/><path d="M24,10 C28,8 36,8 42,10 V40 C36,38 28,38 24,40" fill="none"/><line x1="12" y1="18" x2="20" y2="18"/><line x1="12" y1="24" x2="20" y2="24"/><line x1="12" y1="30" x2="18" y2="30"/><line x1="28" y1="18" x2="36" y2="18"/><line x1="28" y1="24" x2="36" y2="24"/>',

    // ── State / Action icons ──
    lock: '<rect x="10" y="22" width="28" height="22" rx="3"/><path d="M16,22 V14 A8,8 0 0 1 32,14 V22"/><circle cx="24" cy="33" r="3"/>',
    unlock: '<rect x="10" y="22" width="28" height="22" rx="3"/><path d="M16,22 V14 A8,8 0 0 1 32,14 V10"/><circle cx="24" cy="33" r="3"/>',
    shield: '<path d="M24,4 L42,12 V24 C42,36 24,44 24,44 C24,44 6,36 6,24 V12 Z" fill="none"/><polyline points="16,24 22,30 32,18"/>',
    key: '<circle cx="16" cy="20" r="10"/><line x1="24" y1="24" x2="42" y2="24"/><line x1="36" y1="20" x2="36" y2="28"/><line x1="42" y1="20" x2="42" y2="28"/>',
    bell: '<path d="M24,6 A12,12 0 0 1 36,18 V26 L40,32 H8 L12,26 V18 A12,12 0 0 1 24,6 Z"/><path d="M18,32 A6,6 0 0 0 30,32"/>',
    search: '<circle cx="20" cy="20" r="14"/><line x1="30" y1="30" x2="42" y2="42"/>',
    star: '<polygon points="24,4 29,18 44,18 32,28 36,42 24,34 12,42 16,28 4,18 19,18"/>',
    heart: '<path d="M24,40 L6,24 A10,10 0 0 1 24,12 A10,10 0 0 1 42,24 Z" fill="none"/>',
    save: '<rect x="6" y="6" width="36" height="36" rx="3"/><rect x="14" y="6" width="16" height="14" rx="1"/><rect x="14" y="28" width="20" height="14" rx="1"/><line x1="28" y1="8" x2="28" y2="18"/>',
    copy: '<rect x="14" y="14" width="24" height="28" rx="2"/><path d="M14,34 H10 A2,2 0 0 1 8,32 V8 A2,2 0 0 1 10,6 H32 A2,2 0 0 1 34,8 V14"/>',
    trash: '<polyline points="8,14 40,14"/><path d="M16,14 V8 H32 V14"/><path d="M12,14 L14,42 H34 L36,14"/><line x1="20" y1="20" x2="20" y2="36"/><line x1="28" y1="20" x2="28" y2="36"/>',
    edit: '<path d="M6,42 L12,26 L36,4 L44,12 L20,36 Z" fill="none"/><line x1="30" y1="10" x2="38" y2="18"/>',
    pin: '<path d="M20,28 L8,40"/><path d="M30,6 L42,18 L34,26 L22,26 L22,14 Z" fill="none"/>',
    clip: '<path d="M20,8 A6,6 0 0 1 32,8 V30 A10,10 0 0 1 12,30 V14" fill="none"/>',
    upload: '<line x1="24" y1="30" x2="24" y2="6"/><polyline points="16,14 24,6 32,14"/><polyline points="8,36 8,42 40,42 40,36"/>',
    refresh: '<path d="M38,24 A14,14 0 1 1 24,10" fill="none"/><polyline points="24,4 24,10 30,10"/>',
    close: '<line x1="12" y1="12" x2="36" y2="36"/><line x1="36" y1="12" x2="12" y2="36"/>',
    check: '<polyline points="8,24 18,34 40,12"/>',
    plus: '<line x1="24" y1="8" x2="24" y2="40"/><line x1="8" y1="24" x2="40" y2="24"/>',
    minus: '<line x1="8" y1="24" x2="40" y2="24"/>',
    menu: '<line x1="6" y1="12" x2="42" y2="12"/><line x1="6" y1="24" x2="42" y2="24"/><line x1="6" y1="36" x2="42" y2="36"/>',
    // The chat's phone row (2026-11-27, chat-phone.js): the Rooms arrow, as the desktop app's
    // widgets/icons.rs paint_arrow_left, and a menu's three dots, as its paint_dots_vertical.
    'arrow-left': '<line x1="40" y1="24" x2="8" y2="24"/><polyline points="22,10 8,24 22,38" fill="none"/>',
    // The member list's follow marks (2026-12-19, chat-voice-rooms.js userRow), as the desktop's
    // paint_arrow_right and paint_arrow_both draw them: a shaft across 70% of the box, heads 60%
    // of the half-shaft high.
    'arrow-right': '<line x1="7.2" y1="24" x2="40.8" y2="24"/><polyline points="29,13.9 40.8,24 29,34.1" fill="none"/>',
    'arrow-both': '<line x1="7.2" y1="24" x2="40.8" y2="24"/><polyline points="29,13.9 40.8,24 29,34.1" fill="none"/><polyline points="19,13.9 7.2,24 19,34.1" fill="none"/>',
    'dots-vertical': '<circle cx="24" cy="10" r="3.5" fill="currentColor"/><circle cx="24" cy="24" r="3.5" fill="currentColor"/><circle cx="24" cy="38" r="3.5" fill="currentColor"/>',
    eye: '<path d="M4,24 Q24,6 44,24 Q24,42 4,24 Z" fill="none"/><circle cx="24" cy="24" r="6"/>',
    'eye-off': '<path d="M4,24 Q24,6 44,24 Q24,42 4,24 Z" fill="none"/><circle cx="24" cy="24" r="6"/><line x1="8" y1="40" x2="40" y2="8"/>',
    info: '<circle cx="24" cy="24" r="18"/><line x1="24" y1="20" x2="24" y2="34"/><circle cx="24" cy="14" r="2" fill="currentColor" stroke="none"/>',
    warning: '<path d="M24,6 L44,42 H4 Z" fill="none"/><line x1="24" y1="18" x2="24" y2="30"/><circle cx="24" cy="36" r="2" fill="currentColor" stroke="none"/>',
    block: '<circle cx="24" cy="24" r="18"/><line x1="12" y1="12" x2="36" y2="36"/>',

    // ── Media / Communication ──
    mic: '<rect x="16" y="4" width="16" height="24" rx="8"/><path d="M10,24 A14,14 0 0 0 38,24" fill="none"/><line x1="24" y1="38" x2="24" y2="44"/>',
    'mic-off': '<rect x="16" y="4" width="16" height="24" rx="8"/><path d="M10,24 A14,14 0 0 0 38,24" fill="none"/><line x1="24" y1="38" x2="24" y2="44"/><line x1="6" y1="6" x2="42" y2="42"/>',
    video: '<rect x="4" y="12" width="26" height="24" rx="2"/><polyline points="30,20 44,12 44,36 30,28"/>',
    'video-off': '<rect x="4" y="12" width="26" height="24" rx="2"/><polyline points="30,20 44,12 44,36 30,28"/><line x1="6" y1="6" x2="42" y2="42"/>',
    phone: '<rect x="14" y="4" width="20" height="40" rx="3"/><line x1="20" y1="38" x2="28" y2="38"/>',
    'phone-call': '<path d="M8,14 A24,24 0 0 0 34,40 L40,36 L34,28 L30,30 A14,14 0 0 1 18,18 L20,14 L12,8 Z" fill="none"/>',
    monitor: '<rect x="6" y="6" width="36" height="28" rx="2"/><line x1="24" y1="34" x2="24" y2="42"/><line x1="14" y1="42" x2="34" y2="42"/>',
    image: '<rect x="6" y="10" width="36" height="28" rx="2"/><circle cx="16" cy="20" r="4"/><polyline points="42,30 32,22 20,34 14,28 6,36"/>',
    film: '<rect x="6" y="8" width="36" height="32" rx="2"/><line x1="6" y1="16" x2="42" y2="16"/><line x1="6" y1="32" x2="42" y2="32"/><line x1="16" y1="8" x2="16" y2="16"/><line x1="32" y1="8" x2="32" y2="16"/><line x1="16" y1="32" x2="16" y2="40"/><line x1="32" y1="32" x2="32" y2="40"/>',
    speaker: '<path d="M22,14 L14,20 H6 V28 H14 L22,34 Z" fill="none"/><path d="M30,16 A10,10 0 0 1 30,32" fill="none"/><path d="M34,10 A16,16 0 0 1 34,38" fill="none"/>',
    music: '<circle cx="14" cy="36" r="6"/><circle cx="38" cy="32" r="6"/><line x1="20" y1="36" x2="20" y2="8"/><line x1="44" y1="32" x2="44" y2="4"/><line x1="20" y1="8" x2="44" y2="4"/>',

    // ── Objects / Categories ──
    globe: '<circle cx="24" cy="24" r="20"/><ellipse cx="24" cy="24" rx="8" ry="20"/><line x1="4" y1="24" x2="44" y2="24"/><path d="M8,14 Q24,18 40,14" fill="none"/><path d="M8,34 Q24,30 40,34" fill="none"/>',
    rocket: '<path d="M24,8 Q18,18 18,32 L24,38 L30,32 Q30,18 24,8 Z" fill="none"/><circle cx="24" cy="22" r="3"/><path d="M18,28 Q12,30 10,36" fill="none"/><path d="M30,28 Q36,30 38,36" fill="none"/><path d="M20,38 L24,44 L28,38" fill="none"/>',
    box: '<path d="M6,16 L24,6 L42,16 V36 L24,44 L6,36 Z" fill="none"/><line x1="24" y1="24" x2="24" y2="44"/><line x1="6" y1="16" x2="24" y2="24"/><line x1="42" y1="16" x2="24" y2="24"/>',
    seed: '<path d="M12,40 Q12,20 24,10 Q36,20 36,40" fill="none"/><line x1="24" y1="10" x2="24" y2="40"/><path d="M24,20 Q18,22 16,28" fill="none"/><path d="M24,26 Q30,28 32,34" fill="none"/>',
    coin: '<ellipse cx="24" cy="24" rx="16" ry="18"/><ellipse cx="24" cy="24" rx="10" ry="12"/><line x1="24" y1="16" x2="24" y2="32"/>',
    cloud: '<path d="M12,36 A10,10 0 0 1 12,20 A12,12 0 0 1 36,16 A8,8 0 0 1 40,30 A6,6 0 0 1 36,36 Z" fill="none"/>',
    link: '<path d="M18,30 L30,18" fill="none"/><path d="M14,34 A8,8 0 0 1 14,22 L20,16" fill="none"/><path d="M34,14 A8,8 0 0 1 34,26 L28,32" fill="none"/>',
    compass: '<circle cx="24" cy="24" r="18"/><polygon points="24,10 28,24 24,38 20,24" fill="none"/>',
    grid: '<rect x="6" y="6" width="36" height="36" rx="2"/><line x1="6" y1="18" x2="42" y2="18"/><line x1="6" y1="30" x2="42" y2="30"/><line x1="18" y1="6" x2="18" y2="42"/><line x1="30" y1="6" x2="30" y2="42"/>',
    // The sun and its rays, a cloud of three bumps in front of its lower right (2026-12-10: the old
    // arcs drew a hook and a bowl). The desktop draws it from the same numbers (icons.rs paint_weather).
    weather: '<circle cx="16" cy="16" r="6"/><line x1="25" y1="16" x2="28" y2="16"/><line x1="16" y1="25" x2="16" y2="28"/><line x1="9.6" y1="22.4" x2="7.5" y2="24.5"/><line x1="7" y1="16" x2="4" y2="16"/><line x1="9.6" y1="9.6" x2="7.5" y2="7.5"/><line x1="16" y1="7" x2="16" y2="4"/><line x1="22.4" y1="9.6" x2="24.5" y2="7.5"/><path d="M17,40 A5,5 0 0 1 18.05,30.11 A8,8 0 0 1 33.49,28.2 A6,6 0 0 1 35,40 Z"/>',
    tool: '<path d="M28,20 L42,6" fill="none"/><circle cx="18" cy="30" r="12"/><line x1="18" y1="24" x2="18" y2="36"/><line x1="12" y1="30" x2="24" y2="30"/>',
    cube: '<path d="M24,4 L44,16 V32 L24,44 L4,32 V16 Z" fill="none"/><line x1="24" y1="24" x2="24" y2="44"/><line x1="4" y1="16" x2="24" y2="24"/><line x1="44" y1="16" x2="24" y2="24"/>',
    car: '<path d="M8,30 H40 V38 H8 Z" fill="none"/><path d="M10,30 L16,20 H32 L38,30" fill="none"/><circle cx="14" cy="38" r="4"/><circle cx="34" cy="38" r="4"/>',
    crafting: '<path d="M10,38 L20,28" fill="none"/><path d="M28,20 L38,10" fill="none"/><rect x="16" y="16" width="16" height="16" rx="2" transform="rotate(45,24,24)"/><circle cx="24" cy="24" r="3"/>',
    blueprint: '<rect x="6" y="8" width="36" height="32" rx="2"/><line x1="14" y1="16" x2="34" y2="16"/><line x1="14" y1="24" x2="28" y2="24"/><line x1="14" y1="32" x2="22" y2="32"/>',
    storage: '<rect x="6" y="8" width="36" height="12" rx="2"/><rect x="6" y="24" width="36" height="12" rx="2"/><circle cx="34" cy="14" r="2" fill="currentColor" stroke="none"/><circle cx="34" cy="30" r="2" fill="currentColor" stroke="none"/>',

    bug: '<path d="M24,14 A8,8 0 0 1 32,22 V30 A8,8 0 0 1 16,30 V22 A8,8 0 0 1 24,14 Z" fill="none"/><line x1="16" y1="24" x2="8" y2="20"/><line x1="32" y1="24" x2="40" y2="20"/><line x1="16" y1="30" x2="8" y2="34"/><line x1="32" y1="30" x2="40" y2="34"/><line x1="20" y1="14" x2="18" y2="8"/><line x1="28" y1="14" x2="30" y2="8"/><line x1="16" y1="26" x2="32" y2="26"/>',

    // ── Status dots (filled circles, no stroke) ──
    'dot-green': '<circle cx="24" cy="24" r="8" fill="#4a9" stroke="none"/>',
    'dot-red': '<circle cx="24" cy="24" r="8" fill="#c44" stroke="none"/>',
    'dot-yellow': '<circle cx="24" cy="24" r="8" fill="#ca3" stroke="none"/>',
    'dot-black': '<circle cx="24" cy="24" r="8" fill="#555" stroke="none"/>',
    'dot-blue': '<circle cx="24" cy="24" r="8" fill="#48f" stroke="none"/>',
  };

  // ── Public API ──
  window.hosIcon = function(name, size, colorOverride) {
    size = size || 20;
    var pathData = PATHS[name];
    if (!pathData) return '<span style="display:inline-block;width:' + size + 'px;height:' + size + 'px"></span>';
    var col = colorOverride || 'currentColor';
    return '<svg viewBox="0 0 48 48" width="' + size + '" height="' + size +
      '" style="display:inline-block;vertical-align:middle">' +
      '<g stroke="' + col + '" fill="none" stroke-linecap="round" stroke-linejoin="round" ' +
      'style="stroke-width:var(--icon-weight,' + weight + ')">' + pathData + '</g></svg>';
  };

  // ── Expose weight setter for settings page ──
  window.hosSetIconWeight = function(w) {
    w = parseFloat(w);
    if (isNaN(w) || w < 1 || w > 6) return;
    weight = w;
    localStorage.setItem('hos_icon_weight', w);
    document.documentElement.style.setProperty('--icon-weight', w);
  };

  window.hosGetIconWeight = function() { return weight; };

  // ── Expose icon names for dev page ──
  window.hosIconNames = function() { return Object.keys(PATHS); };
})();
