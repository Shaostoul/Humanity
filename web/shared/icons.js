/**
 * The website's icons, one drawing each, and how they are drawn.
 *
 *   hosIcon('chat')              the icon as markup, 20 pixels square
 *   hosIcon('chat', 24)          24 pixels square
 *   hosIcon('lock', 16, '#f80')  in a colour of its own, not the words' round it
 *
 * The drawings are data/gui/icons/<name>.svg, one source for the website and the desktop app
 * (scripts/gen-icons.js writes them in below), on a 48 by 48 grid. The look a person chose on the Theme
 * page (/theme) is laid over all of them here, so a page only ever asks for an icon by its name.
 */
(function() {
  // ── The icons, by name: each the shapes of its SVG file (no <svg> wrapper) ──
  // Never edit them here: change data/gui/icons/<name>.svg, which the desktop app draws too, then run
  // `node scripts/gen-icons.js`.
  var PATHS = {
    // BEGIN GENERATED ICONS (node scripts/gen-icons.js, from data/gui/icons/<name>.svg)
    apps: '<rect class="f c" x="7" y="7" width="14" height="14" rx="3.5"/><rect class="f c" x="27" y="7" width="14" height="14" rx="3.5"/><rect class="f c" x="7" y="27" width="14" height="14" rx="3.5"/><rect class="f c" x="27" y="27" width="14" height="14" rx="3.5"/>',
    'arrow-both': '<line x1="7.2" y1="24" x2="40.8" y2="24"/><polyline points="29,13.9 40.8,24 29,34.1" fill="none"/><polyline points="19,13.9 7.2,24 19,34.1" fill="none"/>',
    'arrow-left': '<line x1="40" y1="24" x2="8" y2="24"/><polyline points="22,10 8,24 22,38" fill="none"/>',
    'arrow-right': '<line x1="7.2" y1="24" x2="40.8" y2="24"/><polyline points="29,13.9 40.8,24 29,34.1" fill="none"/>',
    'bell-off': '<path class="f" d="M24,6 A12,12 0 0 1 36,18 V26 L40,32 H8 L12,26 V18 A12,12 0 0 1 24,6 Z"/><path d="M18,32 A6,6 0 0 0 30,32"/><line x1="6" y1="6" x2="42" y2="42"/>',
    bell: '<path class="f" d="M24,6 A12,12 0 0 1 36,18 V26 L40,32 H8 L12,26 V18 A12,12 0 0 1 24,6 Z"/><path d="M18,32 A6,6 0 0 0 30,32"/>',
    block: '<circle class="f" cx="24" cy="24" r="18"/><line x1="12" y1="12" x2="36" y2="36"/>',
    blueprint: '<rect class="f c" x="6" y="8" width="36" height="32" rx="2"/><line x1="14" y1="16" x2="34" y2="16"/><line x1="14" y1="24" x2="28" y2="24"/><line x1="14" y1="32" x2="22" y2="32"/>',
    body: '<circle class="f" cx="24" cy="9" r="5"/><path d="M12,22 C16,18.5 32,18.5 36,22"/><path d="M24,19.5 L24,30"/><path d="M16,44 L24,30 L32,44"/>',
    bolt: '<path d="M29.8,2.4 L13.4,26.9 H23.9 L18.2,45.6 L34.6,21.1 H24.1 Z" fill="currentColor" stroke="none"/>',
    book: '<path class="f" d="M24,12 C19,7 12,7 5,8 V38 C12,37 19,37 24,42 C29,37 36,37 43,38 V8 C36,7 29,7 24,12 Z"/><line x1="24" y1="12" x2="24" y2="42"/>',
    box: '<path class="f" d="M6,16 L24,6 L42,16 V36 L24,44 L6,36 Z" fill="none"/><line x1="24" y1="24" x2="24" y2="44"/><line x1="6" y1="16" x2="24" y2="24"/><line x1="42" y1="16" x2="24" y2="24"/>',
    bug: '<path class="f" d="M24,14 A8,8 0 0 1 32,22 V30 A8,8 0 0 1 16,30 V22 A8,8 0 0 1 24,14 Z" fill="none"/><line x1="16" y1="24" x2="8" y2="20"/><line x1="32" y1="24" x2="40" y2="20"/><line x1="16" y1="30" x2="8" y2="34"/><line x1="32" y1="30" x2="40" y2="34"/><line x1="20" y1="14" x2="18" y2="8"/><line x1="28" y1="14" x2="30" y2="8"/><line x1="16" y1="26" x2="32" y2="26"/>',
    building: '<rect class="f c" x="8" y="6" width="22" height="38" rx="2"/><path d="M30,20 L40,20 L40,44 L30,44"/><path d="M15,14 L23,14 M15,22 L23,22 M15,30 L23,30"/>',
    calendar: '<rect class="f c" x="6" y="8" width="36" height="36" rx="3"/><line x1="6" y1="18" x2="42" y2="18"/><line x1="16" y1="8" x2="16" y2="4"/><line x1="32" y1="8" x2="32" y2="4"/><line x1="18" y1="18" x2="18" y2="44"/><line x1="30" y1="18" x2="30" y2="44"/><line x1="6" y1="28" x2="42" y2="28"/><line x1="6" y1="36" x2="42" y2="36"/>',
    car: '<path class="f" d="M8,30 H40 V38 H8 Z" fill="none"/><path d="M10,30 L16,20 H32 L38,30" fill="none"/><circle class="f" cx="14" cy="38" r="4"/><circle class="f" cx="34" cy="38" r="4"/>',
    chart: '<line x1="5" y1="42" x2="43" y2="42"/><rect class="c" x="9" y="27" width="6" height="10" rx="1" fill="currentColor"/><rect class="c" x="21" y="18" width="6" height="19" rx="1" fill="currentColor"/><rect class="c" x="33" y="8" width="6" height="29" rx="1" fill="currentColor"/>',
    chat: '<path class="f" d="M6,6 H42 V32 H18 L12,38 V32 H6 Z"/><line x1="14" y1="16" x2="34" y2="16"/><line x1="14" y1="24" x2="28" y2="24"/>',
    check: '<polyline points="8,24 18,34 40,12"/>',
    clip: '<path d="M20,8 A6,6 0 0 1 32,8 V30 A10,10 0 0 1 12,30 V14" fill="none"/>',
    clipboard: '<rect class="f c" x="9" y="8" width="30" height="36" rx="3"/><rect class="f c" x="17" y="4" width="14" height="8" rx="2"/><polyline points="16,27 22,33 32,21"/>',
    clock: '<circle class="f" cx="24" cy="24" r="19"/><polyline points="24,12 24,24 32,29"/>',
    close: '<line x1="12" y1="12" x2="36" y2="36"/><line x1="36" y1="12" x2="12" y2="36"/>',
    cloud: '<path class="f" d="M12,36 A10,10 0 0 1 12,20 A12,12 0 0 1 36,16 A8,8 0 0 1 40,30 A6,6 0 0 1 36,36 Z" fill="none"/>',
    coin: '<ellipse class="f" cx="24" cy="24" rx="16" ry="18"/><ellipse class="f" cx="24" cy="24" rx="10" ry="12"/><line x1="24" y1="16" x2="24" y2="32"/>',
    compass: '<circle class="f" cx="24" cy="24" r="18"/><polygon class="f" points="24,10 28,24 24,38 20,24" fill="none"/>',
    copy: '<rect class="f c" x="14" y="14" width="24" height="28" rx="2"/><path d="M14,34 H10 A2,2 0 0 1 8,32 V8 A2,2 0 0 1 10,6 H32 A2,2 0 0 1 34,8 V14"/>',
    crafting: '<path class="f" d="M14,19 H42 C42,25 37,28 30,28 V33 L36,41 H13 L19,33 V28 C11,28 6,25 5,19 Z"/><line x1="24" y1="6" x2="24" y2="11"/><line x1="13" y1="8" x2="16" y2="12"/><line x1="35" y1="8" x2="32" y2="12"/>',
    crown: '<path class="f" d="M8,34 L11,16 L19,26 L24,12 L29,26 L37,16 L40,34 Z"/><line x1="8" y1="40" x2="40" y2="40"/>',
    cube: '<path class="f" d="M24,4 L44,16 V32 L24,44 L4,32 V16 Z" fill="none"/><line x1="24" y1="24" x2="24" y2="44"/><line x1="4" y1="16" x2="24" y2="24"/><line x1="44" y1="16" x2="24" y2="24"/>',
    dev: '<polyline points="18,10 6,24 18,38"/><polyline points="30,10 42,24 30,38"/><line x1="28" y1="6" x2="20" y2="42"/>',
    door: '<polyline points="14,43 14,4 34,4 34,43"/><path d="M34,4 L45,9 L45,45 L34,43 Z" fill="currentColor"/><line x1="3" y1="25" x2="26" y2="25"/><polyline points="19,18 26,25 19,32"/>',
    'dot-black': '<circle cx="24" cy="24" r="8" fill="#555" stroke="none"/>',
    'dot-blue': '<circle cx="24" cy="24" r="8" fill="#48f" stroke="none"/>',
    'dot-green': '<circle cx="24" cy="24" r="8" fill="#4a9" stroke="none"/>',
    'dot-red': '<circle cx="24" cy="24" r="8" fill="#c44" stroke="none"/>',
    'dot-yellow': '<circle cx="24" cy="24" r="8" fill="#ca3" stroke="none"/>',
    'dots-vertical': '<circle cx="24" cy="10" r="3.5" fill="currentColor"/><circle cx="24" cy="24" r="3.5" fill="currentColor"/><circle cx="24" cy="38" r="3.5" fill="currentColor"/>',
    download: '<line x1="24" y1="6" x2="24" y2="30"/><polyline points="16,22 24,30 32,22"/><polyline points="8,36 8,42 40,42 40,36"/>',
    droplet: '<path d="M24,3.8 L10.8,24 A14.4,14.4 0 1 0 37.2,24 Z" fill="currentColor" stroke="none"/>',
    edit: '<path class="f" d="M6,42 L12,26 L36,4 L44,12 L20,36 Z" fill="none"/><line x1="30" y1="10" x2="38" y2="18"/>',
    'eye-off': '<path class="f" d="M4,24 Q24,6 44,24 Q24,42 4,24 Z" fill="none"/><circle class="f" cx="24" cy="24" r="6"/><line x1="8" y1="40" x2="40" y2="8"/>',
    eye: '<path class="f" d="M4,24 Q24,6 44,24 Q24,42 4,24 Z" fill="none"/><circle class="f" cx="24" cy="24" r="6"/>',
    face: '<circle class="f" cx="24" cy="24" r="18.5"/><circle cx="17.5" cy="20" r="1.6" fill="currentColor"/><circle cx="30.5" cy="20" r="1.6" fill="currentColor"/><path d="M15.5,29.5 C18,34 30,34 32.5,29.5"/>',
    federation: '<line x1="24" y1="24" x2="24" y2="8"/><line x1="24" y1="24" x2="9" y2="35"/><line x1="24" y1="24" x2="39" y2="35"/><circle cx="24" cy="24" r="6" fill="currentColor" stroke="none"/><circle cx="24" cy="8" r="4.5" fill="currentColor" stroke="none"/><circle cx="9" cy="35.5" r="4.5" fill="currentColor" stroke="none"/><circle cx="39" cy="35.5" r="4.5" fill="currentColor" stroke="none"/>',
    film: '<rect class="f c" x="6" y="8" width="36" height="32" rx="2"/><line x1="6" y1="16" x2="42" y2="16"/><line x1="6" y1="32" x2="42" y2="32"/><line x1="16" y1="8" x2="16" y2="16"/><line x1="32" y1="8" x2="32" y2="16"/><line x1="16" y1="32" x2="16" y2="40"/><line x1="32" y1="32" x2="32" y2="40"/>',
    flag: '<line x1="11" y1="5" x2="11" y2="44"/><path d="M11,7 H38 L31,17 L38,27 H11"/>',
    flame: '<path class="f" d="M25,5 C27,14 38,18 38,30 A14,13 0 0 1 10,30 C10,23 14,20 16,15 C18,18 19,19 20,21 C23,17 25,11 25,5 Z"/><path class="f" d="M24,42 A6,6.5 0 0 1 18,35 C18,31 22,30 24,25 C26,30 30,31 30,35 A6,6.5 0 0 1 24,42 Z"/>',
    games: '<path class="f" d="M10,16 A8,8 0 0 0 6,30 A6,6 0 0 0 14,34 L18,26 H30 L34,34 A6,6 0 0 0 42,30 A8,8 0 0 0 38,16 Z" fill="none"/><line x1="15" y1="20" x2="15" y2="26"/><line x1="12" y1="23" x2="18" y2="23"/><circle class="f" cx="31" cy="20" r="1.5"/><circle class="f" cx="35" cy="24" r="1.5"/>',
    globe: '<circle class="f" cx="24" cy="24" r="20"/><ellipse class="f" cx="24" cy="24" rx="8" ry="20"/><line x1="4" y1="24" x2="44" y2="24"/><path d="M8,14 Q24,18 40,14" fill="none"/><path d="M8,34 Q24,30 40,34" fill="none"/>',
    grid: '<rect class="f c" x="6" y="6" width="36" height="36" rx="2"/><line x1="6" y1="18" x2="42" y2="18"/><line x1="6" y1="30" x2="42" y2="30"/><line x1="18" y1="6" x2="18" y2="42"/><line x1="30" y1="6" x2="30" y2="42"/>',
    hair: '<path class="f" d="M6,14 C6,9 10,8 14,8 L34,8 C38,8 42,9 42,14 L42,20 L6,20 Z"/><path d="M8,20 L8,38 M16,20 L16,38 M24,20 L24,38 M32,20 L32,38 M40,20 L40,38"/>',
    hammer: '<rect class="c" x="10.8" y="9.6" width="26.4" height="9.6" rx="1" fill="currentColor" stroke="none"/><line x1="26.4" y1="19.2" x2="38.4" y2="40.8" stroke-width="5.8"/>',
    hash: '<line x1="19" y1="6" x2="14" y2="42"/><line x1="34" y1="6" x2="29" y2="42"/><line x1="8" y1="17" x2="42" y2="17"/><line x1="6" y1="31" x2="40" y2="31"/>',
    headset: '<path class="f" d="M10,16 H38 A4,4 0 0 1 42,20 V32 A4,4 0 0 1 38,36 H31 L27,31 A4,4 0 0 0 21,31 L17,36 H10 A4,4 0 0 1 6,32 V20 A4,4 0 0 1 10,16 Z"/><path d="M12,16 C12,8 36,8 36,16"/><line x1="15" y1="23" x2="21" y2="23"/><line x1="27" y1="23" x2="33" y2="23"/>',
    'heart-filled': '<path d="M24.0,17.3 L24.1,16.7 L24.5,15.1 L25.7,13.1 L27.7,11.0 L30.5,9.7 L33.7,9.3 L37.0,10.2 L39.8,12.2 L41.7,15.1 L42.4,18.4 L41.7,21.8 L39.8,25.2 L37.0,28.3 L33.7,31.3 L30.5,34.0 L27.7,36.7 L25.7,39.0 L24.5,40.9 L24.1,42.1 L24.0,42.5 L23.9,42.1 L23.5,40.9 L22.3,39.0 L20.3,36.7 L17.5,34.0 L14.3,31.3 L11.0,28.3 L8.2,25.2 L6.3,21.8 L5.6,18.4 L6.3,15.1 L8.2,12.2 L11.0,10.2 L14.3,9.3 L17.5,9.7 L20.3,11.0 L22.3,13.1 L23.5,15.1 L23.9,16.7 Z" fill="currentColor"/>',
    heart: '<path class="f" d="M24,40 L6,24 A10,10 0 0 1 24,12 A10,10 0 0 1 42,24 Z" fill="none"/>',
    'helmet-seal': '<image href="/data/gui/icons/helmet-seal.webp" width="48" height="48" preserveAspectRatio="xMidYMid slice" clip-path="circle(24px at 24px 24px)"/>',
    helmet: '<path d="M30,4 C18,2 4.5,9.5 4.5,26.5 L14,31.2 M30,4 L22.6,28 M25.6,36.9 L37,42.5"/><polygon class="f" points="17.1,28.2 21.4,26.9 25,28.9 26.1,33.2 24,37.1 19.8,38.4 15.9,36.3 14.8,32.1" fill="none"/><path d="M28.6,8.8 C46,15.5 44.5,34 37,42.5 L31.5,39.3 C36.8,37.8 35.6,34.6 34.4,32.2 L35.2,28.4 C36.2,23.6 30.5,20.5 28.2,13.2 Z" fill="currentColor" stroke-width="1.5"/>',
    history: '<path d="M8,16 A18,18 0 1 1 6,25"/><polyline points="7,6 8,16 18,16"/><polyline points="24,14 24,25 32,30"/>',
    home: '<polyline points="6,24 24,6 42,24"/><polyline points="10,22 10,42 38,42 38,22"/><rect class="f c" x="18" y="28" width="12" height="14" rx="1"/>',
    house: '<rect class="f c" x="9.9" y="22" width="28.2" height="18.1" rx="1"/><path class="f" d="M5.9,22 H42.1 L24,5.9 Z"/>',
    image: '<rect class="f c" x="6" y="10" width="36" height="28" rx="2"/><circle class="f" cx="16" cy="20" r="4"/><polyline points="42,30 32,22 20,34 14,28 6,36"/>',
    info: '<circle class="f" cx="24" cy="24" r="18"/><line x1="24" y1="20" x2="24" y2="34"/><circle cx="24" cy="14" r="2" fill="currentColor" stroke="none"/>',
    inventory: '<path class="f" d="M10,40 V23 A11,11 0 0 1 21,12 H27 A11,11 0 0 1 38,23 V40 A4,4 0 0 1 34,44 H14 A4,4 0 0 1 10,40 Z"/><path d="M18,12 V9 A5,5 0 0 1 23,4 H25 A5,5 0 0 1 30,9 V12"/><path d="M17,44 V32 H31 V44"/><line x1="18" y1="22" x2="30" y2="22"/>',
    journal: '<path d="M24,10 V40"/><path d="M24,10 C20,8 12,8 6,10 V40 C12,38 20,38 24,40" fill="none"/><path d="M24,10 C28,8 36,8 42,10 V40 C36,38 28,38 24,40" fill="none"/><line x1="12" y1="18" x2="20" y2="18"/><line x1="12" y1="24" x2="20" y2="24"/><line x1="12" y1="30" x2="18" y2="30"/><line x1="28" y1="18" x2="36" y2="18"/><line x1="28" y1="24" x2="36" y2="24"/>',
    key: '<circle class="f" cx="16" cy="20" r="10"/><line x1="24" y1="24" x2="42" y2="24"/><line x1="36" y1="20" x2="36" y2="28"/><line x1="42" y1="20" x2="42" y2="28"/>',
    leaf: '<path class="f" d="M12,36 C5,19 18,7 41,7 C42,30 30,43 12,36 Z"/><line x1="6" y1="42" x2="28" y2="20"/>',
    lifebuoy: '<circle class="f" cx="24" cy="24" r="19.2"/><circle class="f" cx="24" cy="24" r="8.6"/><line x1="32.6" y1="24" x2="43.2" y2="24"/><line x1="24" y1="32.6" x2="24" y2="43.2"/><line x1="15.4" y1="24" x2="4.8" y2="24"/><line x1="24" y1="15.4" x2="24" y2="4.8"/>',
    link: '<path d="M18,30 L30,18" fill="none"/><path d="M14,34 A8,8 0 0 1 14,22 L20,16" fill="none"/><path d="M34,14 A8,8 0 0 1 34,26 L28,32" fill="none"/>',
    lock: '<rect class="f c" x="10" y="22" width="28" height="22" rx="3"/><path d="M16,22 V14 A8,8 0 0 1 32,14 V22"/><circle class="f" cx="24" cy="33" r="3"/>',
    map: '<polygon class="f" points="4,8 16,14 32,8 44,14 44,40 32,34 16,40 4,34"/><line x1="16" y1="14" x2="16" y2="40"/><line x1="32" y1="8" x2="32" y2="34"/>',
    mappin: '<path class="f" d="M24,42 C18,34 8,26 8,18 A16,16 0 0 1 40,18 C40,26 30,34 24,42 Z" fill="none"/><circle class="f" cx="24" cy="18" r="6"/>',
    market: '<rect class="f c" x="6" y="22" width="36" height="22" rx="1"/><polyline points="6,22 6,12 42,12 42,22"/><path d="M6,12 Q14,20 22,12 Q30,20 38,12 Q42,16 42,22" fill="none"/><rect class="f c" x="18" y="30" width="12" height="14" rx="1"/>',
    menu: '<line x1="6" y1="12" x2="42" y2="12"/><line x1="6" y1="24" x2="42" y2="24"/><line x1="6" y1="36" x2="42" y2="36"/>',
    'mic-off': '<rect class="f" x="16" y="4" width="16" height="24" rx="8"/><path d="M10,24 A14,14 0 0 0 38,24" fill="none"/><line x1="24" y1="38" x2="24" y2="44"/><line x1="6" y1="6" x2="42" y2="42"/>',
    mic: '<rect class="f" x="16" y="4" width="16" height="24" rx="8"/><path d="M10,24 A14,14 0 0 0 38,24" fill="none"/><line x1="24" y1="38" x2="24" y2="44"/>',
    minus: '<line x1="8" y1="24" x2="40" y2="24"/>',
    monitor: '<rect class="f c" x="6" y="6" width="36" height="28" rx="2"/><line x1="24" y1="34" x2="24" y2="42"/><line x1="14" y1="42" x2="34" y2="42"/>',
    moon: '<path class="f" d="M31,6 A19,19 0 1 0 42,30 A15,15 0 0 1 31,6 Z"/>',
    music: '<circle class="f" cx="14" cy="36" r="6"/><circle class="f" cx="38" cy="32" r="6"/><line x1="20" y1="36" x2="20" y2="8"/><line x1="44" y1="32" x2="44" y2="4"/><line x1="20" y1="8" x2="44" y2="4"/>',
    network: '<path class="f" d="M6,6 H36 V30 H18 L12,36 V30 H6 Z"/><line x1="12" y1="14" x2="30" y2="14"/><line x1="12" y1="22" x2="24" y2="22"/><path d="M36,14 H42 V36 H36 V42 L30,36 H24"/>',
    next: '<path d="M9,10 L31,24 L9,38 Z" fill="currentColor"/><rect class="c" x="36" y="9" width="5" height="30" rx="1" fill="currentColor" stroke="none"/>',
    ops: '<path d="M11,40 A18.5,18.5 0 1 1 37,40"/><line x1="24" y1="28" x2="32" y2="17"/><circle cx="24" cy="28" r="2.5" fill="currentColor"/><line x1="18" y1="40" x2="30" y2="40"/>',
    palette: '<path class="f" d="M24,5 C12,5 4,13.5 4,24 C4,34.5 13,43 24,43 C28,43 29.5,40.5 28.5,37.5 C27.5,34 29.5,31.5 33,31.5 H38 C42,31.5 44,28.5 44,23.5 C44,13 35.5,5 24,5 Z"/><circle cx="13.5" cy="25" r="3" fill="currentColor" stroke="none"/><circle cx="19" cy="15" r="3" fill="currentColor" stroke="none"/><circle cx="29.5" cy="14" r="3" fill="currentColor" stroke="none"/><circle cx="36.5" cy="21.5" r="3" fill="currentColor" stroke="none"/>',
    pause: '<rect class="c" x="10" y="7" width="9" height="34" rx="1.5" fill="currentColor" stroke="none"/><rect class="c" x="29" y="7" width="9" height="34" rx="1.5" fill="currentColor" stroke="none"/>',
    person: '<circle cx="24" cy="15" r="8.5" fill="currentColor"/><path d="M8,41 C8,32 15,28.5 24,28.5 C33,28.5 40,32 40,41 Z" fill="currentColor"/>',
    'phone-call': '<path class="f" d="M8,14 A24,24 0 0 0 34,40 L40,36 L34,28 L30,30 A14,14 0 0 1 18,18 L20,14 L12,8 Z" fill="none"/>',
    phone: '<rect class="f c" x="14" y="4" width="20" height="40" rx="3"/><line x1="20" y1="38" x2="28" y2="38"/>',
    pin: '<path d="M20,28 L8,40"/><path class="f" d="M30,6 L42,18 L34,26 L22,26 L22,14 Z" fill="none"/>',
    plan: '<rect class="f c" x="4" y="7" width="40" height="34" rx="3"/><path d="M13,25 L24,14 L35,25"/><path d="M17,22 L17,34 L31,34 L31,22"/>',
    play: '<path d="M13,7 L41,24 L13,41 Z" fill="currentColor"/>',
    plus: '<line x1="24" y1="8" x2="24" y2="40"/><line x1="8" y1="24" x2="40" y2="24"/>',
    previous: '<rect class="c" x="7" y="9" width="5" height="30" rx="1" fill="currentColor" stroke="none"/><path d="M39,10 L17,24 L39,38 Z" fill="currentColor"/>',
    profile: '<circle class="f" cx="24" cy="16" r="10"/><path d="M6,44 A18,18 0 0 1 42,44"/>',
    pulse: '<polyline points="4,25 13,25 19,9 28,40 34,25 44,25"/>',
    question: '<circle class="f" cx="24" cy="24" r="18"/><path d="M18 19.5 C18 11.5 30 11.5 30 19 C30 24 24 23.5 24 28.5"/><circle cx="24" cy="34.5" r="2" fill="currentColor" stroke="none"/>',
    queue: '<circle class="f" cx="10" cy="13" r="5"/><path d="M4,40 V30 A6,6 0 0 1 16,30 V40"/><circle class="f" cx="24" cy="13" r="5"/><path d="M18,40 V30 A6,6 0 0 1 30,30 V40"/><circle class="f" cx="38" cy="13" r="5"/><path d="M32,40 V30 A6,6 0 0 1 44,30 V40"/>',
    refresh: '<path d="M38,24 A14,14 0 1 1 24,10" fill="none"/><polyline points="24,4 24,10 30,10"/>',
    'repeat-one': '<path d="M8,24 V18 A6,6 0 0 1 14,12 H40"/><path d="M35,6 L41,12 L35,18"/><path d="M40,24 V30 A6,6 0 0 1 34,36 H8"/><path d="M13,30 L7,36 L13,42"/><path d="M21,21.5 L25,19 V29.5"/>',
    repeat: '<path d="M8,26 V20 A6,6 0 0 1 14,14 H40"/><path d="M34,7 L41,14 L34,21"/><path d="M40,22 V28 A6,6 0 0 1 34,34 H8"/><path d="M14,27 L7,34 L14,41"/>',
    robot: '<rect class="f" x="8" y="16" width="32" height="24" rx="5"/><line x1="24" y1="16" x2="24" y2="9"/><circle cx="24" cy="7" r="2" fill="currentColor"/><circle cx="17.5" cy="26" r="2" fill="currentColor"/><circle cx="30.5" cy="26" r="2" fill="currentColor"/><line x1="18" y1="33.5" x2="30" y2="33.5"/>',
    rocket: '<path class="f" d="M24,8 Q18,18 18,32 L24,38 L30,32 Q30,18 24,8 Z" fill="none"/><circle class="f" cx="24" cy="22" r="3"/><path d="M18,28 Q12,30 10,36" fill="none"/><path d="M30,28 Q36,30 38,36" fill="none"/><path d="M20,38 L24,44 L28,38" fill="none"/>',
    save: '<rect class="f c" x="6" y="6" width="36" height="36" rx="3"/><rect class="f c" x="14" y="6" width="16" height="14" rx="1"/><rect class="f c" x="14" y="28" width="20" height="14" rx="1"/><line x1="28" y1="8" x2="28" y2="18"/>',
    search: '<circle class="f" cx="20" cy="20" r="14"/><line x1="30" y1="30" x2="42" y2="42"/>',
    seed: '<path d="M12,40 Q12,20 24,10 Q36,20 36,40" fill="none"/><line x1="24" y1="10" x2="24" y2="40"/><path d="M24,20 Q18,22 16,28" fill="none"/><path d="M24,26 Q30,28 32,34" fill="none"/>',
    server: '<rect class="f c" x="8" y="9" width="32" height="12" rx="2"/><rect class="f c" x="8" y="27" width="32" height="12" rx="2"/><circle class="f" cx="14" cy="15" r="1.5"/><circle class="f" cx="14" cy="33" r="1.5"/>',
    settings: '<circle class="f" cx="24" cy="24" r="7"/><path class="f" d="M21,10 L21,4 L27,4 L27,10 L32,12 L36,8 L40,12 L36,16 L38,21 L44,21 L44,27 L38,27 L36,32 L40,36 L36,40 L32,36 L27,38 L27,44 L21,44 L21,38 L16,36 L12,40 L8,36 L12,32 L10,27 L4,27 L4,21 L10,21 L12,16 L8,12 L12,8 L16,12 Z"/>',
    shield: '<path class="f" d="M24,4 L42,12 V24 C42,36 24,44 24,44 C24,44 6,36 6,24 V12 Z" fill="none"/><polyline points="16,24 22,30 32,18"/>',
    shirt: '<path class="f" d="M17,7 C19,12 29,12 31,7 L43,14 L38,23 L33,20.5 L33,41 L15,41 L15,20.5 L10,23 L5,14 Z"/>',
    shuffle: '<path d="M5,14 H14 L30,34 H40"/><path d="M5,34 H14 L30,14 H40"/><path d="M36,8 L43,14 L36,20"/><path d="M36,28 L43,34 L36,40"/>',
    'speaker-muted': '<path class="f" d="M22,14 L14,20 H6 V28 H14 L22,34 Z" fill="none"/><path d="M30,18 L42,30"/><path d="M42,18 L30,30"/>',
    speaker: '<path class="f" d="M22,14 L14,20 H6 V28 H14 L22,34 Z" fill="none"/><path d="M30,16 A10,10 0 0 1 30,32" fill="none"/><path d="M34,10 A16,16 0 0 1 34,38" fill="none"/>',
    star: '<polygon class="f" points="24,4 29,18 44,18 32,28 36,42 24,34 12,42 16,28 4,18 19,18"/>',
    steps: '<polyline points="6,40 6,32 16,32 16,23 26,23 26,14 36,14 36,40 6,40"/>',
    storage: '<rect class="f c" x="6" y="8" width="36" height="12" rx="2"/><rect class="f c" x="6" y="24" width="36" height="12" rx="2"/><circle cx="34" cy="14" r="2" fill="currentColor" stroke="none"/><circle cx="34" cy="30" r="2" fill="currentColor" stroke="none"/>',
    storefront: '<rect class="f c" x="4" y="22" width="40" height="22" rx="1"/><polyline points="4,22 4,10 44,10 44,22"/><path d="M4,10 Q12,20 20,10 Q28,20 36,10 Q44,20 44,22" fill="none"/><rect class="f c" x="16" y="30" width="16" height="14" rx="1"/><line x1="24" y1="30" x2="24" y2="44"/>',
    'sunflower-ship': '<image href="/data/gui/icons/sunflower-ship.webp" width="48" height="48" preserveAspectRatio="xMidYMid slice" clip-path="circle(24px at 24px 24px)"/>',
    tag: '<path class="f" d="M6,6 H23 L43,26 A3,3 0 0 1 43,30 L30,43 A3,3 0 0 1 26,43 L6,23 Z"/><circle cx="16" cy="16" r="3" fill="currentColor"/>',
    tasklist: '<rect class="f c" x="8" y="7" width="32" height="37" rx="3"/><path d="M18,7 V6 A3,3 0 0 1 21,3 H27 A3,3 0 0 1 30,6 V7"/><polyline points="14,18 17,21 22,16"/><line x1="26" y1="19" x2="36" y2="19"/><polyline points="14,28 17,31 22,26"/><line x1="26" y1="29" x2="36" y2="29"/><line x1="14" y1="38" x2="22" y2="38"/><line x1="26" y1="38" x2="34" y2="38"/>',
    tool: '<path class="f" d="M7,35 L19,23 L25,29 L13,41 A4.24,4.24 0 0 1 7,35 Z"/><line x1="22" y1="26" x2="36" y2="12"/><path d="M34,10 L39,5 L43,9 L38,14 Z" fill="currentColor"/>',
    traffic: '<line x1="16" y1="41" x2="16" y2="7"/><polyline points="7,16 16,7 25,16"/><line x1="33" y1="7" x2="33" y2="41"/><polyline points="24,32 33,41 42,32"/>',
    translate: '<path d="M15,4 V10 M3,10 H27 M22,10 L18.5,18 L12.5,25 L4,30 M8,10 L11.5,18 L16,24 L21,28"/><path d="M22,45 L32.5,19 L43,45 M25.5,36.5 H39.5"/>',
    trash: '<polyline points="8,14 40,14"/><path d="M16,14 V8 H32 V14"/><path d="M12,14 L14,42 H34 L36,14"/><line x1="20" y1="20" x2="20" y2="36"/><line x1="28" y1="20" x2="28" y2="36"/>',
    'triangle-down': '<path d="M8,16 L40,16 L24,40 Z" fill="currentColor" stroke="none"/>',
    'triangle-right': '<path d="M16,8 L40,24 L16,40 Z" fill="currentColor" stroke="none"/>',
    unlock: '<rect class="f c" x="10" y="22" width="28" height="22" rx="3"/><path d="M16,22 V14 A8,8 0 0 1 32,14 V10"/><circle class="f" cx="24" cy="33" r="3"/>',
    'up-next': '<path d="M6,7 L15,13 L6,19 Z" fill="currentColor"/><line x1="22" y1="13" x2="42" y2="13"/><line x1="6" y1="26" x2="42" y2="26"/><line x1="6" y1="38" x2="42" y2="38"/>',
    upload: '<line x1="24" y1="30" x2="24" y2="6"/><polyline points="16,14 24,6 32,14"/><polyline points="8,36 8,42 40,42 40,36"/>',
    user: '<circle class="f" cx="24" cy="16" r="10"/><path d="M6,44 A18,18 0 0 1 42,44"/>',
    users: '<circle class="f" cx="18" cy="16" r="8"/><path d="M4,42 A14,14 0 0 1 32,42"/><circle class="f" cx="34" cy="18" r="6"/><path d="M32,42 A10,10 0 0 1 44,42"/>',
    'video-off': '<rect class="f c" x="4" y="12" width="26" height="24" rx="2"/><polyline points="30,20 44,12 44,36 30,28"/><line x1="6" y1="6" x2="42" y2="42"/>',
    video: '<rect class="f c" x="4" y="12" width="26" height="24" rx="2"/><polyline points="30,20 44,12 44,36 30,28"/>',
    wallet: '<rect class="f c" x="3.6" y="9.6" width="40.8" height="28.8" rx="3"/><circle cx="38.6" cy="24" r="2.9" fill="currentColor" stroke="none"/>',
    'warning-filled': '<path d="M24,4 L45,43 H3 Z M22,17 L22.6,31 H25.4 L26,17 Z M24,34 A2.4,2.4 0 0 0 24,38.8 A2.4,2.4 0 0 0 24,34 Z" fill="currentColor" stroke="none"/>',
    warning: '<path class="f" d="M24,6 L44,42 H4 Z" fill="none"/><line x1="24" y1="18" x2="24" y2="30"/><circle cx="24" cy="36" r="2" fill="currentColor" stroke="none"/>',
    watch: '<rect class="f c" x="4" y="7" width="40" height="28" rx="3"/><path d="M20,15 L30,21 L20,27 Z" fill="currentColor"/><line x1="16" y1="42" x2="32" y2="42"/><line x1="24" y1="35" x2="24" y2="42"/>',
    weather: '<circle class="f" cx="16" cy="16" r="6"/><line x1="25" y1="16" x2="28" y2="16"/><line x1="16" y1="25" x2="16" y2="28"/><line x1="9.6" y1="22.4" x2="7.5" y2="24.5"/><line x1="7" y1="16" x2="4" y2="16"/><line x1="9.6" y1="9.6" x2="7.5" y2="7.5"/><line x1="16" y1="7" x2="16" y2="4"/><line x1="22.4" y1="9.6" x2="24.5" y2="7.5"/><path class="f" d="M17,40 A5,5 0 0 1 18.05,30.11 A8,8 0 0 1 33.49,28.2 A6,6 0 0 1 35,40 Z"/>',
    website: '<circle class="f" cx="24" cy="20" r="16"/><ellipse class="f" cx="24" cy="20" rx="7" ry="16"/><line x1="8" y1="20" x2="40" y2="20"/><path d="M10,12 Q24,16 38,12" fill="none"/><path d="M10,28 Q24,24 38,28" fill="none"/><line x1="24" y1="36" x2="24" y2="42"/><line x1="16" y1="42" x2="32" y2="42"/>',
    window: '<rect class="f c" x="6" y="8" width="36" height="32" rx="3"/><line x1="6" y1="18" x2="42" y2="18"/><line x1="12" y1="13" x2="13" y2="13"/>',
    wrench: '<path class="f" d="M35.4,5.5 L29.2,11.8 L36.2,18.8 L42.5,12.6 A11,11 0 0 1 28.1,26.25 L11.9,42.5 A4.5,4.5 0 0 1 5.5,36.1 L21.75,19.9 A11,11 0 0 1 35.4,5.5 Z"/>',
    // END GENERATED ICONS
  };

  // ── How they are drawn (docs/design/theme-page.md, step 3) ──
  // One look for every icon and one of its own for any icon a person gives it, by the desktop app's names
  // (src/gui/theme/icon_look.rs), each kept in this browser as icon_<name>, and the icons' own looks
  // together as icon_looks_own (shared/settings.js; the Theme page sets them). Thicker lines, sharp ends
  // and filled shapes are a few lines of CSS. The border, the glow and the shadow are one SVG filter over
  // every icon, on the page now or added later; the app makes the same from each pixel's distance to the
  // lines (widgets/icons/look.rs). A plain look adds neither.
  // BEGIN GENERATED LOOK (node scripts/gen-icons.js, from data/gui/theme.ron `icons`)
  var STANDARD = { line: 3, size: 1, fill: 0, sharp: false, one_color: false, color: '#ffffff', border: 0, border_fade: 0, border_color: '#000000', glow: 0, glow_color: '#ed8c24', shadow_x: 0, shadow_y: 0, shadow_blur: 0, shadow_color: '#000000', hover_size: 1, hover_colored: false, hover_color: '#ed8c24', chosen_colored: false, chosen_color: '#ed8c24' };
  // END GENERATED LOOK
  // The least and the most of each number, as the app holds them.
  var RANGES = { line: [1, 6], size: [0.5, 1.5], fill: [0, 1], border: [0, 12], border_fade: [0, 1], glow: [0, 16], shadow_x: [-8, 8], shadow_y: [-8, 8], shadow_blur: [0, 12], hover_size: [1, 1.5] };

  /** A whole look from the values kept: each a number in its range, a colour or a yes or no, else the standard one's. */
  function lookOf(values) {
    var out = {};
    Object.keys(STANDARD).forEach(function (k) {
      var v = values[k], range = RANGES[k];
      if (range) out[k] = typeof v === 'number' && isFinite(v) ? Math.min(range[1], Math.max(range[0], v)) : STANDARD[k];
      else if (typeof STANDARD[k] === 'boolean') out[k] = typeof v === 'boolean' ? v : STANDARD[k];
      else out[k] = /^#([0-9a-f]{6}|[0-9a-f]{8})$/i.test(v) ? v : STANDARD[k];
    });
    return out;
  }
  function same(a, b) { return Object.keys(STANDARD).every(function (k) { return a[k] === b[k]; }); }

  var style = null, defs = null;
  function make(tag, attributes, into) {
    var e = document.createElementNS('http://www.w3.org/2000/svg', tag);
    Object.keys(attributes).forEach(function (k) { e.setAttribute(k, attributes[k]); });
    into.appendChild(e);
    return e;
  }

  /** The lines grown by `r` whole pixels all round: copies of them moved to the rim of a disc that wide, and
   *  to two rims inside it so a dot is filled too. All copies are of the lines themselves: a copy of a copy
   *  is worked out again for each use of it, and three deep took a page of icons 11 seconds (2026-12-23). */
  function grow(filter, lines, r, name) {
    var copies = [lines];
    [r, r * 2 / 3, r / 3].map(Math.round).forEach(function (rim, i, all) {
      if (rim < 1 || all.indexOf(rim) < i) return;
      for (var x = -rim; x <= rim; x++) for (var y = -rim; y <= rim; y++) {
        var far = Math.hypot(x, y);
        if (far <= rim - 0.5 || far > rim + 0.35) continue;
        copies.push(name + copies.length);
        make('feOffset', { in: lines, dx: x, dy: y, result: copies[copies.length - 1] }, filter);
      }
    });
    var merge = make('feMerge', { result: name + '-grown' }, filter);
    copies.forEach(function (c) { make('feMergeNode', { in: c }, merge); });
    return name + '-grown';
  }
  /** One layer: solid as far as `solid` pixels out, then smoothly to nothing over `fade` more, in `color`. */
  function layer(filter, lines, name, solid, fade, color, right, down) {
    var from = grow(filter, lines, Math.round(solid + fade / 2), name);
    if (fade) { make('feGaussianBlur', { in: from, stdDeviation: fade / 4, result: name + '-soft' }, filter); from = name + '-soft'; }
    if (right || down) { make('feOffset', { in: from, dx: right, dy: down, result: name + '-moved' }, filter); from = name + '-moved'; }
    make('feFlood', { 'flood-color': color, result: name + '-color' }, filter);
    make('feComposite', { in: name + '-color', in2: from, operator: 'in', result: name }, filter);
    return name;
  }
  /** The filter of a look with a border, a glow or a shadow: its id, or none. */
  function filterOf(look, id) {
    var shadow = look.shadow_x || look.shadow_y || look.shadow_blur;
    if (!look.border && !look.glow && !shadow) return '';
    // The glow and the shadow start where the solid part of the border ends.
    var edge = look.border * (1 - look.border_fade), under = [];
    var past = Math.max(look.border, edge + look.glow, edge + look.shadow_blur) + Math.max(Math.abs(look.shadow_x), Math.abs(look.shadow_y)) + 2;
    // A share of the icon's own size, enough for the smallest the pages draw (12 pixels).
    var room = Math.ceil(past / 12 * 100);
    var filter = make('filter', { id: id, x: -room + '%', y: -room + '%', width: 100 + 2 * room + '%', height: 100 + 2 * room + '%', 'color-interpolation-filters': 'sRGB' }, defs);
    // The lines alone: a shape filled half through still shows its border inside.
    var lines = 'SourceAlpha';
    if (look.fill > 0 && look.fill < 1) {
      lines = 'lines';
      make('feFuncA', { type: 'linear', slope: 1 / (1 - look.fill), intercept: 1 - 1 / (1 - look.fill) }, make('feComponentTransfer', { in: 'SourceAlpha', result: lines }, filter));
    }
    if (shadow) under.push(layer(filter, lines, 'shadow', edge, look.shadow_blur, look.shadow_color, look.shadow_x, look.shadow_y));
    if (look.glow) under.push(layer(filter, lines, 'glow', edge, look.glow, look.glow_color, 0, 0));
    if (look.border) under.push(layer(filter, lines, 'border', edge, look.border - edge, look.border_color, 0, 0));
    var merge = make('feMerge', {}, filter);
    under.concat('SourceGraphic').forEach(function (n) { make('feMergeNode', { in: n }, merge); });
    return id;
  }
  // An icon answers with the control it is part of: while that is pointed at, or stands for what is chosen (the
  // page that is open, the one picked of many). The chosen one keeps its colour under the pointer.
  var POINTED = ':where(button,a,summary,label,[role="button"],[role="tab"],[role="option"],[role="menuitem"]):where(:hover):where(:not(:disabled,[aria-disabled="true"])) ';
  var CHOSEN = ':where([aria-current]:not([aria-current="false"]),[aria-selected="true"],[aria-pressed="true"],button.active,a.active) ';
  /** The CSS that draws the icons `sel` picks as `look` says. */
  function rules(sel, look, id) {
    var filter = filterOf(look, id);
    return sel + '{--icon-weight:' + look.line + ';scale:' + look.size + ';filter:' + (filter ? 'url(#' + filter + ')' : 'none') + (look.one_color ? ';color:' + look.color + '!important' : '') + '}' +
      (look.sharp ? sel + ' g{stroke-linecap:square;stroke-linejoin:miter}' + sel + ' .c{rx:0}' : '') +
      (look.fill ? sel + ' .f{fill:currentColor;fill-opacity:' + look.fill + '}' : '') +
      (look.hover_size > 1 ? POINTED + sel + '{scale:' + look.size * look.hover_size + '}' : '') +
      (look.hover_colored ? POINTED + sel + '{color:' + look.hover_color + '!important}' : '') +
      (look.chosen_colored ? CHOSEN + sel + '{color:' + look.chosen_color + '!important}' : '');
  }

  /** Draw every icon of the page as `kept` says (humanity_settings); shared/settings.js calls it on each change. */
  window.hosIconLook = function (kept) {
    var values = {}, each = kept.icon_looks_own || {};
    Object.keys(STANDARD).forEach(function (k) { values[k] = kept['icon_' + k]; });
    var all = lookOf(values), own = Object.keys(each).filter(function (n) { return PATHS.hasOwnProperty(n) && each[n]; });
    if (!style && !own.length && same(all, STANDARD)) return;
    if (!style) {
      style = document.head.appendChild(document.createElement('style'));
      style.id = 'hos-icon-looks';
      defs = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
      defs.id = 'hos-icon-filters';
      defs.setAttribute('aria-hidden', 'true');
      defs.setAttribute('style', 'position:absolute;width:0;height:0');
      document.head.appendChild(defs);
      // In the page's body once there is one: a browser may leave out a filter that stands in the head.
      var move = function () { document.body.appendChild(defs); };
      if (document.body) move(); else document.addEventListener('DOMContentLoaded', move);
    }
    defs.textContent = '';
    var rest = '.hos-icon' + own.map(function (n) { return ':not([data-icon="' + n + '"])'; }).join('');
    style.textContent = (same(all, STANDARD) ? '' : rules(rest, all, 'hos-icon-look')) +
      own.map(function (n) { return rules('.hos-icon[data-icon="' + n + '"]', lookOf(each[n]), 'hos-icon-look-' + n); }).join('');
  };
  window.hosIconStandard = STANDARD;
  window.hosIconRanges = RANGES;
  // As the page opens, before the first icon is drawn.
  try { window.hosIconLook(JSON.parse(localStorage.getItem('humanity_settings')) || {}); } catch (e) { /* nothing readable kept */ }

  // ── An icon ──
  window.hosIcon = function(name, size, colorOverride) {
    size = size || 20;
    var pathData = PATHS[name];
    if (!pathData) return '<span style="display:inline-block;width:' + size + 'px;height:' + size + 'px"></span>';
    return '<svg class="hos-icon" data-icon="' + name + '" viewBox="0 0 48 48" width="' + size + '" height="' + size +
      '" aria-hidden="true" focusable="false" style="display:inline-block;vertical-align:middle' + (colorOverride ? ';color:' + colorOverride : '') + '">' +
      '<g stroke="currentColor" fill="none" stroke-linecap="round" stroke-linejoin="round" style="stroke-width:var(--icon-weight,3)">' + pathData + '</g></svg>';
  };

  // ── Expose icon names for dev page ──
  window.hosIconNames = function() { return Object.keys(PATHS); };
})();
