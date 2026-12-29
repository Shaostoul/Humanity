/* Apps page (web): the web mirror of the desktop app's Apps page (src/gui/pages/apps.rs, its
   toolbar and parts in apps/library.rs, its details in apps/detail.rs and apps/entry_detail.rs;
   2026-10-19, the Games library and the Tools page made one). The website's Tools page became
   this page on 2026-10-20, under the Apps name everywhere: its files, its address and the view
   it keeps (there are no users yet, so nothing points at the old ones).

   A LIST FIRST (2026-12-24, the app's apps/contents.rs): one list like a book's table of contents at
   the left, its headings always in sight, A to Z under each; the picked one's details in the middle;
   this device at the right. The game stands first of all (2026-12-24; the operator: "Let's add Project
   Universe as the game into the HOS apps section. At the top of the list so it's always easy to find."):
   its details have its picture, its line, Play greyed with what it needs, and a button to each of its
   pages the website has. The headings are cyan, magenta and yellow, the last gray ("we could try CMY").
   A web page cannot see what is installed, so "On this computer" says the
   desktop app lists it, and what the app calls "Not installed yet" is called Other programs here:
   the page does not know. What it can say of the device is little (/shared/this-device.js); it is read here,
   shown to this person and sent nowhere. On a phone one column shows at a time, with Back.

   THE GRID, its other look: SIX PARTS, in the app's order, each under a band in its colour AND its name (a colour is never
   the only way to tell them apart), the colours the theme's (web/shared/theme.css, generated from
   data/gui/theme.ron):
     - RED, Games: a web page cannot see a computer's games, so one line says the desktop app
       lists and starts them, with a link to /download.
     - GREEN, HumanityOS tools: data/gui/humanityos_tools.json, the file the app reads, each
       opening the website's page for that tool (TOOL_PAGES below); a tool the website has no page
       for (Quests, Studio) is shown too, with "In the desktop app" where Open would be.
     - BLUE, Other programs, CYAN, Help, and MAGENTA, Services: data/external/catalog.json, the
       file the app reads; its "software" in Other programs, its "service" split by each
       category's "section" ("help" or "services"), as the app splits them.
     - YELLOW, Added by you: desktop only; one line says so.

   One toolbar as the app's: search (every word, across the parts), Sort (the Grid's: Name, and Category
   when a catalog part is shown: the app's sorts that mean something on a web page), List or Grid, and
   a chip per part with its count (the parts the website cannot list carry their name alone).
   Tiles as short as the app's: a name drawn once, on the plain cover; one line under it; a small
   button with one fact at its right. Clicking a cover opens its details at the right (under the
   parts on a phone). The view (List or Grid, the sort, the headings folded, the part chosen and each catalog part's
   category) is kept in this browser (localStorage `hos_apps_view`, the app's config.json
   `apps_view`), read and written inside try/catch: with storage refused the page still works.

   What it does not have, and says so on the page: a web page cannot see what is installed on the
   computer, start a program or install one, so there is no Launch, no Install, no "Installed
   first" sort, no "Only what is on this computer" and no games list. The desktop app does those
   (the dated finding docs/reference/findings/2026-10-19-tools-page-install-launch-and-icons.md,
   which the Why after where the programs come from opens in the Library).

   HOW THIS PAGE WORKS (2026-10-20, the app's apps.rs draw_head and apps/library.rs
   `how_it_works`): one small toggle beside the heading (/shared/how-it-works.js) folds the
   parts' explanations, closed until the person opens it, remembered in this browser
   (localStorage `hos_apps_how_open`, the app's config.json `apps_how_open`). In it, word for word
   and under each part's name: where the other programs come from, with its Why, and Services'
   line (HOW_PARTS). Outside it stays only what a person must see before acting, as on the
   desktop: the other programs' safety line, the two short not-affiliated lines, and Help's line,
   which says to call the local emergency number first. The lines that say what only the desktop
   app does (its games, its programs on the computer, what you added) stay in their parts too:
   they are what those parts hold on a web page. The desktop fold's lines about the games (the
   stores' terms, the covers and their switch "below", nothing done until you press Play) are
   not here: they describe a games list, a switch and a Play this page does not have.

   No logo is shown or fetched: each maker sets its own rules for its logo (the finding's judgement
   call 6), so every program and service has the plain cover. HumanityOS's own tools carry their
   page's nav icon from /shared/icons.js, as the app's covers carry theirs.

   Built with createElement and textContent only, never innerHTML, so the data's words are always
   written as text. Required by Node, where scripts/tests/apps-web.test.js runs it. */
(function (root) {
  'use strict';

  const NODE = typeof module === 'object' && module && module.exports;
  /** "How this page works": the toggle and its fold (/shared/how-it-works.js). */
  const HOW = NODE ? require('../shared/how-it-works.js') : root.HosHowItWorks;
  /** What a browser says of the device (/shared/this-device.js), for the List's right column. */
  const DEVICE = NODE ? require('../shared/this-device.js') : root.HosThisDevice;

  /** A key's words (data/i18n/en.json), its {{name}}s filled: the page's i18n (/shared/i18n.js)
      when it has it, else English (window.HOS_I18N_EN, or under Node en.json itself). The words the
      desktop app's Apps page says too are apps_shelf.*; the web's own are apps_shelf.web.*. */
  function say(key, vars) {
    if (root.i18n && typeof root.i18n.t === 'function') return root.i18n.t(key, vars);
    let cur = NODE ? require('../../data/i18n/en.json') : root.HOS_I18N_EN;
    for (const part of key.split('.')) cur = cur && typeof cur === 'object' ? cur[part] : undefined;
    if (typeof cur !== 'string') return key;
    return cur.replace(/\{\{(\w+)\}\}/g, (m, name) => (vars && vars[name] !== undefined ? String(vars[name]) : m));
  }

  const CATALOG_URL = '/data/external/catalog.json';
  const TOOLS_URL = '/data/gui/humanityos_tools.json';
  /** Where the view is kept in this browser. */
  const VIEW_KEY = 'hos_apps_view';
  /** Where whether "How this page works" is open is kept in this browser. */
  const HOW_KEY = 'hos_apps_how_open';
  /** The fold's element id. */
  const HOW_ID = 'apps-how';
  /** The parts whose explanations are in the fold, in the app's order. */
  const HOW_PARTS = ['programs', 'services'];
  const DETAILS_ID = 'apps-details';
  const DETAILS_TITLE_ID = 'apps-details-title';
  /** Below this width the details sit under the parts (the page's CSS uses the same width). */
  const NARROW = '(max-width: 900px)';
  /** The desktop app's download page. */
  const DOWNLOAD_URL = '/download';

  /** The words on the page. The desktop app's (src/gui/pages/apps.rs and its parts) unless
      marked "web": those say what only a web page has to say. */
  const WORDS = {
    get searchHint() { return say('apps_shelf.search'); },
    get sort() { return say('shelf.sort'); },
    get show() { return say('shelf.show'); },
    get all() { return say('things.all'); },
    get open() { return say('files.chat_card.open'); },
    get download() { return say('nav.download'); },
    get openWebsite() { return say('apps_shelf.open_website'); },
    get website() { return say('market.publish.website'); },
    get downloadPage() { return say('apps_shelf.download_page'); },
    get close() { return say('common.close'); },
    get about() { return say('apps_shelf.about'); },
    get inBrowser() { return say('apps_shelf.in_browser'); },
    get comesFrom() { return say('apps_shelf.own_project'); },
    // web: the app's "No Install here." names the button it leaves out; a web page has none.
    noInstall: (why) => say('apps_shelf.web.no_install', { why }),
    // web: the app's `apps_shelf.not_in_winget`, said of the desktop app.
    get notInWinget() { return say('apps_shelf.web.not_in_winget'); },
    get nothingMatches() { return say('apps_shelf.none_match_filters'); },
    get loading() { return say('common.loading'); },
    // web
    get loadFailed() { return say('apps_shelf.web.load_failed'); },
    get inDesktopApp() { return say('apps_shelf.web.in_desktop_app'); },
    get getDesktopApp() { return say('apps_shelf.web.get_desktop_app'); },
    get gamesLine() { return say('apps_shelf.web.games_line'); },
    get addedLine() { return say('apps_shelf.web.added_line'); },
    get programsDesktop() { return say('apps_shelf.web.programs_line'); },
    // The app's `apps_shelf.where_from` up to its Install, which a web page does not have (the line above says
    // what the desktop app does).
    get whereFrom() { return say('apps_shelf.web.where_from'); },
    // web: Play is greyed here, and this says what it needs and what works instead.
    get gameNeeds() { return say('apps_shelf.web.game_needs'); },
    get toolOpensHere() { return say('apps_shelf.web.tool_opens_here'); },
    get toolDesktopOnly() { return say('apps_shelf.web.tool_desktop_only'); },
    get tipOpen() { return say('apps_shelf.web.open_hint'); },
    get tipDesktopOnly() { return say('apps_shelf.web.desktop_only_hint'); },
    get tipDownload() { return say('apps_shelf.download_page_hint'); },
    get tipWebsite() { return say('apps_shelf.website_hint'); },
    get tipClose() { return say('apps_shelf.close_hint'); },
    get tipAll() { return say('apps_shelf.every_part'); },
  };

  /** The app's lines, word for word (scripts/tests/apps-web.test.js reads them out of the Rust). */
  const LINES = {
    get safety() { return say('apps_shelf.safety_line'); },
    get notAffiliated() { return say('apps_shelf.makers_not_affiliated'); },
    get gamesNotAffiliated() { return say('apps_shelf.stores_not_affiliated'); },
    get help() { return say('apps_shelf.help_line'); },
    get services() { return say('apps_shelf.services_line'); },
  };

  /** The Why after where the programs come from: the dated finding in the Library, and its hover
      words (the app's). */
  const WHY = {
    words: say('apps_shelf.why'),
    slug: '2026-10-19-tools-page-install-launch-and-icons',
    tip: say('apps_shelf.why_programs_hint'),
  };

  /** The page's six parts, in the app's order (its `Section`): each one's id (the app's), its
      name, its colour, its chip's hover words, and for a catalog part which entries it shows (the
      catalog's kind, and for a help service its category's "section"). `desktop`: the website
      cannot list it. */
  const SECTIONS = [
    { id: 'games', words: say('apps_shelf.part_games'), tint: 'red', desktop: true, tip: say('apps_shelf.part_games_hint') },
    { id: 'tools', words: say('apps_shelf.part_tools'), tint: 'green', tip: say('apps_shelf.part_tools_hint') },
    { id: 'programs', words: say('apps_shelf.part_programs'), tint: 'blue', kind: 'software', part: null, tip: say('apps_shelf.part_programs_hint') },
    { id: 'help', words: say('apps_shelf.part_help'), tint: 'cyan', kind: 'service', part: 'help', tip: say('apps_shelf.part_help_hint') },
    { id: 'services', words: say('apps_shelf.part_services'), tint: 'magenta', kind: 'service', part: 'services', tip: say('apps_shelf.part_services_hint') },
    { id: 'added', words: say('apps_shelf.part_added'), tint: 'yellow', desktop: true, tip: say('apps_shelf.part_added_hint') },
  ];
  const sectionOf = (id) => SECTIONS.find((s) => s.id === id) || null;
  const isCatalogPart = (s) => !!(s && s.kind);

  /** The orders the parts are shown in (the app's SortBy that mean something on a web page:
      "Installed first" and the games' sorts need the computer). Category orders a catalog part. */
  const SORTS = [
    { id: 'name', words: say('things.col_name'), tip: say('apps_shelf.sort_name_hint') },
    { id: 'category', words: say('market.form_category'), tip: say('apps_shelf.sort_category_hint') },
  ];
  /** List or Grid (the app's shelf::Layout), with their hover words. */
  const LAYOUTS = [
    { id: 'list', words: say('shelf.list'), tip: say('apps_shelf.list_hint') },
    { id: 'grid', words: say('shelf.grid'), tip: say('apps_shelf.grid_hint') },
  ];
  /** The List's headings, in the app's order (its contents::Heading) and its colours. `desktop`: the
      website cannot see what is under it. */
  const HEADINGS = [
    { id: 'ours', words: say('apps_shelf.list_ours'), section: 'tools', tint: 'cyan' },
    { id: 'here', words: say('apps_shelf.list_here'), desktop: true, tint: 'magenta' },
    { id: 'programs', words: say('apps_shelf.part_programs'), section: 'programs', tint: 'yellow' },
    { id: 'websites', words: say('apps_shelf.list_websites') },
  ];

  /** The website's page for each of HumanityOS's own tools, by the page id the data file gives it
      (data/gui/humanityos_tools.json "page", the id the app's gui/dispatch.rs gives the page), and
      its icon (/shared/icons.js), the one the menu file gives that page (data/gui/navigation.json;
      apps-web.test.js holds them together). `href` null:
      the website has no page for it, and the tile says "In the desktop app". A tool the data file
      gains and this table lacks is shown the same way until its web page is added here. `none` is the
      game's 3D world, which only the desktop app has; your_home is one of the game's own buttons. */
  const TOOL_PAGES = {
    none: { href: null, icon: null },
    your_home: { href: '/your-home', icon: 'home' },
    maps: { href: '/maps', icon: 'map' },
    tasks: { href: '/tasks', icon: 'tasklist' },
    avatar: { href: '/avatar', icon: 'games' },
    homes: { href: '/home', icon: 'home' },
    library: { href: '/library', icon: 'journal' },
    how_to: { href: '/how-to', icon: 'steps' },
    notes: { href: '/notes', icon: 'edit' },
    calendar: { href: '/calendar', icon: 'calendar' },
    calculator: { href: '/calculator', icon: 'grid' },
    chat: { href: '/chat', icon: 'chat' },
    studio: { href: null, icon: 'monitor' },
    watch: { href: '/watch', icon: 'video' },
    files: { href: '/files', icon: 'image' },
    market: { href: '/market', icon: 'market' },
    wallet: { href: '/wallet', icon: 'coin' },
    websites: { href: '/websites', icon: 'website' },
  };

  // ── The data ──────────────────────────────────────────────────────────

  /** The catalog's entries in one flat list, each tagged with its category, its kind and its
      section (the app's software::catalog::parse). `i` is its place in the list. */
  function entriesOf(catalog) {
    const out = [];
    const cats = (catalog && Array.isArray(catalog.categories)) ? catalog.categories : [];
    for (const cat of cats) {
      const name = String(cat.name || '');
      const id = cat.id ? String(cat.id) : name.toLowerCase();
      const extensions = Array.isArray(cat.extensions) ? cat.extensions.map(String) : [];
      for (const e of (Array.isArray(cat.entries) ? cat.entries : [])) {
        out.push({
          i: out.length,
          name: String(e.name || ''),
          description: String(e.description || ''),
          url: String(e.url || ''),
          license: String(e.license || ''),
          platforms: Array.isArray(e.platforms) ? e.platforms.map(String) : [],
          size: String(e.size || ''),
          download: e.download ? String(e.download) : null,
          winget: e.winget ? String(e.winget) : null,
          websiteOnly: e.website_only ? String(e.website_only) : null,
          needs: e.needs && typeof e.needs === 'object' ? e.needs : null,
          category: name,
          categoryId: id,
          extensions,
          kind: String(cat.kind || ''),
          section: String(cat.section || ''),
        });
      }
    }
    return out;
  }

  const pageOf = (id) => (Object.prototype.hasOwnProperty.call(TOOL_PAGES, id) ? TOOL_PAGES[id] : null);
  /** Where one of data/gui/pictures/ is served; null for a name that would leave that folder. */
  const pictureUrl = (name) => (/^[\w-]+\.(?:jpg|png|webp)$/.test(String(name || '')) ? '/data/gui/pictures/' + name : null);

  /** HumanityOS's own tools in the data file's order (the app's own_tools::parse), each with its
      web page and icon (TOOL_PAGES, or the icon the file gives it). `i` is its place in the list;
      `game`: it opens the 3D world; `first`: it stands above the others. */
  function toolsOf(file) {
    const list = (file && Array.isArray(file.tools)) ? file.tools : [];
    return list.map((t, i) => {
      const page = String((t && t.page) || '');
      const known = pageOf(page);
      return {
        i,
        name: String((t && t.name) || ''),
        page,
        line: String((t && t.line) || ''),
        href: known ? known.href : null,
        icon: t && t.icon ? String(t.icon) : known ? known.icon : null,
        first: !!(t && t.first === true),
        game: page === 'none',
        picture: pictureUrl(t && t.picture),
        pages: t && Array.isArray(t.pages) ? t.pages.map(String).filter((id) => (pageOf(id) || {}).href) : [],
      };
    });
  }

  /** Whether catalog entry `e` belongs in part `section`. */
  function inPart(e, section) {
    return isCatalogPart(section) && e.kind === section.kind && (section.part == null || e.section === section.part);
  }

  const isSoftware = (e) => e.kind === 'software';
  /** Runs only in a web browser: nothing to download. */
  const webOnly = (e) => e.platforms.length > 0 && e.platforms.every((p) => p === 'web');
  /** The page its Download opens: its download page, else its website. */
  const downloadPage = (e) => e.download || e.url;
  /** Only a web address is ever made a link (the app's open_web). */
  const safeUrl = (u) => (/^https?:\/\//i.test(String(u || '')) ? String(u) : null);

  /** Its website's host ("www.211.org" is "211.org"). */
  function hostOf(e) {
    const parts = e.url.split('://');
    const rest = parts.length > 1 ? parts[1] : e.url;
    const host = rest.split(/[/?#]/)[0];
    return host.indexOf('www.') === 0 ? host.slice(4) : host;
  }

  function platformWords(p) {
    return ({ windows: 'Windows', mac: 'Mac', linux: 'Linux', web: say('apps_shelf.web_browser') })[p] || p;
  }
  const platformsWords = (e) => e.platforms.map(platformWords).join(say('common.list_separator'));

  /** The line under an entry's cover: its category, and its licence when it has one. */
  const metaLine = (e) => (e.license ? e.category + ' · ' + e.license : e.category);

  /** The fact at the right of an entry's button (the app's entry_fact, less "installed"): a help
      service's website, "In browser" for a browser program, else its download size. */
  function entryFact(e) {
    if (!isSoftware(e)) return hostOf(e);
    if (webOnly(e)) return WORDS.inBrowser;
    return e.size;
  }

  /** The main button: Download for a program to download, else Open website. */
  function mainLink(e) {
    if (isSoftware(e) && !webOnly(e)) return { words: WORDS.download, url: downloadPage(e), tip: WORDS.tipDownload };
    return { words: WORDS.openWebsite, url: e.url, tip: WORDS.tipWebsite };
  }

  /** The categories of part `section`'s entries, in the catalog's order, as { id, name }. */
  function categoriesOf(entries, section) {
    const out = [];
    for (const e of entries) {
      if (!inPart(e, section)) continue;
      if (!out.some((c) => c.id === e.categoryId)) out.push({ id: e.categoryId, name: e.category });
    }
    return out;
  }

  /** How many a part holds (before the search narrows it): null for a part the website cannot
      list, or whose data has not come. */
  function countOf(st, section) {
    if (section.desktop) return null;
    if (section.id === 'tools') return st.tools ? st.tools.length : null;
    return st.entries ? st.entries.filter((e) => inPart(e, section)).length : null;
  }

  const cmp = (a, b) => (a < b ? -1 : (a > b ? 1 : 0));
  const wordsOf = (search) => String(search || '').split(/\s+/).filter(Boolean).map((w) => w.toLowerCase());

  /** A catalog part's order (the app's programs::order_of): its entries narrowed to `category`
      (null: every one) and to those whose name, category or description hold every word of
      `search` (letter case ignored), sorted by name (then category, then catalog place), or by
      category and then by name. */
  function catalogOrder(entries, section, category, sort, search) {
    const words = wordsOf(search);
    const out = entries
      .filter((e) => inPart(e, section))
      .filter((e) => category == null || e.categoryId === category)
      .filter((e) => {
        const text = (e.name + '\n' + e.category + '\n' + e.description).toLowerCase();
        return words.every((w) => text.indexOf(w) >= 0);
      })
      .map((e) => e.i);
    const byName = (a, b) => cmp(entries[a].name.toLowerCase(), entries[b].name.toLowerCase())
      || cmp(entries[a].category, entries[b].category) || a - b;
    if (sort === 'category') {
      out.sort((a, b) => cmp(entries[a].category.toLowerCase(), entries[b].category.toLowerCase()) || byName(a, b));
    } else {
      out.sort(byName);
    }
    return out;
  }

  /** HumanityOS's own tools' order (the app's own_tools::order_of): those whose name or line
      holds every word of `search`, by name, after the ones that stand first. */
  function toolsOrder(tools, search) {
    const words = wordsOf(search);
    return tools
      .filter((t) => {
        const text = (t.name + '\n' + t.line).toLowerCase();
        return words.every((w) => text.indexOf(w) >= 0);
      })
      .map((t) => t.i)
      .sort((a, b) => (tools[b].first ? 1 : 0) - (tools[a].first ? 1 : 0) || cmp(tools[a].name.toLowerCase(), tools[b].name.toLowerCase()) || a - b);
  }

  /** The List's rows under each heading, A to Z after what stands first (the app's contents::gather), narrowed to `search`
      and to the part a chip chose (null: every one). A heading the website cannot see into has
      none. `narrowed`: a search or a chip is on, so only the headings with a find are shown, open. */
  function contentsOf(tools, entries, search, section) {
    const words = wordsOf(search);
    const narrowed = words.length > 0 || section != null;
    const byName = (a, b) => cmp(a.name.toLowerCase(), b.name.toLowerCase()) || cmp(a.key, b.key);
    const mine = section == null || section === 'tools' ? toolsOrder(tools, search).map((i) => ({ key: 't' + i, name: tools[i].name, icon: tools[i].icon, seed: tools[i].page, mark: null, words: say('apps_shelf.kind_ours') })) : [];
    const programs = [];
    const websites = [];
    for (const e of entries) {
      if (section != null && !inPart(e, sectionOf(section) || {})) continue;
      const text = (e.name + '\n' + e.category + '\n' + e.description).toLowerCase();
      if (!words.every((w) => text.indexOf(w) >= 0)) continue;
      const site = !isSoftware(e) || webOnly(e);
      (site ? websites : programs).push({ key: 'e' + e.i, name: e.name, icon: null, seed: e.categoryId, mark: site ? 'website' : 'window', words: say(site ? 'apps_shelf.kind_website' : 'apps_shelf.kind_program') });
    }
    const rows = { ours: mine, here: [], programs: programs.sort(byName), websites: websites.sort(byName) };
    const desktopChip = section != null && !!(sectionOf(section) || {}).desktop && !words.length;
    return HEADINGS
      .filter((h) => !narrowed || rows[h.id].length > 0 || (h.desktop && desktopChip))
      .map((h) => ({ heading: h, rows: rows[h.id], narrowed }));
  }

  /** This device's parts for the right column, [name, what, line, enough]: what the browser says,
      and beside a part whether it is enough for a program whose maker says what it needs (`wanted`:
      its name and its catalog `needs`). A browser never says more than 8 GB of memory in some, so
      a need above what it says is left unsaid there, never called short. It counts threads, of
      which a core has one or two: enough when half of them are, short when all of them are not. */
  function deviceParts(d, wanted) {
    const needs = (wanted && wanted.needs) || {};
    const enough = (need, have, words) => (need && have ? { ok: have >= need, words: say(have >= need ? 'apps_computer.enough' : 'apps_computer.short', { name: wanted.name, need: words(need) }) } : null);
    const gb = (mb) => say('apps_computer.gb', { n: Math.round(mb / 102.4) / 10 });
    const cores = (n) => say('apps_computer.cores', { n });
    const sure = needs.cores <= d.threads / 2 || needs.cores > d.threads;
    const memory = d.memoryGB ? enough(needs.memory_mb, d.memoryGB * 1024, gb) : null;
    return [
      d.threads && [say('apps_computer.processor'), say('apps_computer.threads', { n: d.threads }), null, sure ? enough(needs.cores, d.threads, cores) : null],
      d.memoryGB && [say('apps_computer.memory'), say('apps_computer.gb', { n: d.memoryGB }), null, memory && (memory.ok || d.memoryGB < 8) ? memory : null],
      d.graphics && [say('apps_computer.graphics'), d.graphics, null, null],
      d.width && d.height && [say('apps_computer.screen'), say('apps_computer.screen_size', { width: d.width, height: d.height }), null, null],
      d.system && [say('apps_computer.system'), d.system, null, null],
      d.browser && [say('apps_computer.browser'), d.browser, null, null],
    ].filter(Boolean);
  }

  /** `order` cut into runs of one category each, for the Grid sorted by category. */
  function groupsOf(entries, order) {
    const out = [];
    for (const i of order) {
      const last = out[out.length - 1];
      if (last && last.categoryId === entries[i].categoryId) last.items.push(i);
      else out.push({ categoryId: entries[i].categoryId, category: entries[i].category, items: [i] });
    }
    return out;
  }

  /** What an entry's details show (the app's entry_detail.rs, less what only the app can know):
      its links, why the desktop app has no Install for it (where the catalog says, or where
      winget has no package), its description, its facts, and where a program comes from. */
  function detailsOf(e) {
    const sw = isSoftware(e);
    const links = [{ words: sw ? WORDS.website : WORDS.openWebsite, url: e.url, tip: WORDS.tipWebsite }];
    if (sw && !webOnly(e) && downloadPage(e) !== e.url) {
      links.push({ words: WORDS.downloadPage, url: downloadPage(e), tip: WORDS.tipDownload });
    }
    let note = null;
    if (e.websiteOnly) note = WORDS.noInstall(e.websiteOnly);
    else if (sw && !webOnly(e) && !e.winget) note = WORDS.notInWinget;
    const rows = [];
    if (e.license) rows.push([say('files.edit.licence'), e.license]);
    if (e.platforms.length) rows.push([say('apps_shelf.runs_on'), platformsWords(e)]);
    if (e.size && !webOnly(e)) rows.push([say('apps_shelf.download_size'), e.size]);
    if (sw && e.extensions.length) rows.push([say('apps_shelf.opens'), e.extensions.join(say('common.list_separator'))]);
    rows.push([WORDS.website, hostOf(e)]);
    return {
      name: e.name,
      category: e.category,
      links: links.filter((l) => safeUrl(l.url)),
      note,
      description: e.description,
      rows,
      comesFrom: sw && !webOnly(e) ? WORDS.comesFrom : null,
    };
  }

  /** A hue, 0 to 359: the FNV-1a hash of `seed`, as the app's widgets::swatch_color picks it, so a
      category (or a tool's page) is the same colour on both. */
  function hueOf(seed) {
    const s = String(seed || '');
    const bytes = typeof TextEncoder !== 'undefined'
      ? new TextEncoder().encode(s)
      : unescape(encodeURIComponent(s)).split('').map((c) => c.charCodeAt(0));
    let h = 2166136261;
    for (const b of bytes) {
      h ^= b;
      h = Math.imul(h, 16777619) >>> 0;
    }
    return (h >>> 0) % 360;
  }

  /** The first letter or digit of a name, in capitals, for a plain cover. */
  function monogram(name) {
    const m = String(name || '').match(/[\p{L}\p{N}]/u);
    return m ? m[0].toUpperCase() : '';
  }

  /** An icon of /shared/icons.js as a CSS image, for a cover's mask (painted in a theme colour by
      the page's CSS): `svgOf(name)` is hosIcon, giving the icon's SVG; null when there is none. */
  function iconImage(svgOf, name) {
    if (!name || typeof svgOf !== 'function') return null;
    let svg = '';
    try { svg = String(svgOf(name, 48, '#000') || ''); } catch (e) { return null; }
    if (svg.indexOf('<svg') !== 0 || svg.indexOf('<g') < 0) return null;
    // As a picture of its own an SVG needs its namespace, which an inline one does without.
    if (svg.indexOf('xmlns=') < 0) svg = svg.replace('<svg', '<svg xmlns="http://www.w3.org/2000/svg"');
    return 'url("data:image/svg+xml,' + encodeURIComponent(svg) + '")';
  }

  // ── The view, kept in this browser ────────────────────────────────────

  const CATEGORY_KEYS = { programs: 'programs_category', help: 'help_category', services: 'services_category' };
  const str = (v) => (typeof v === 'string' && v ? v : null);

  /** A view with every field known: the List, or the Grid by name, every part and category, unless it says. The
      fields are the app's `apps_view`, less what needs the computer. */
  function normalView(v) {
    const o = v && typeof v === 'object' ? v : {};
    return {
      shown_as: LAYOUTS.some((l) => l.id === o.shown_as) ? o.shown_as : 'list',
      // The websites wait folded, as in the app: they are the longest and the least asked for.
      folded: Array.isArray(o.folded) ? HEADINGS.map((h) => h.id).filter((id) => o.folded.indexOf(id) >= 0) : ['websites'],
      computer_closed: o.computer_closed === true,
      sort: SORTS.some((s) => s.id === o.sort) ? o.sort : 'name',
      section: sectionOf(o.section) ? o.section : null,
      programs_category: str(o.programs_category),
      help_category: str(o.help_category),
      services_category: str(o.services_category),
    };
  }

  /** The view kept in `storage`, or the default when there is none, it does not read, or the
      storage is refused. */
  function readView(storage) {
    let raw = null;
    try { raw = storage ? storage.getItem(VIEW_KEY) : null; } catch (e) { raw = null; }
    let parsed = null;
    try { parsed = raw ? JSON.parse(raw) : null; } catch (e) { parsed = null; }
    return normalView(parsed);
  }

  /** Keep `view` in `storage`. False when the storage refused it (the page carries on). */
  function writeView(storage, view) {
    try {
      if (!storage) return false;
      storage.setItem(VIEW_KEY, JSON.stringify(normalView(view)));
      return true;
    } catch (e) {
      return false;
    }
  }

  /** `view` with a category its part no longer has let go, so a kept filter never leaves a part
      empty for no reason the page shows. */
  function fitView(view, entries) {
    const v = normalView(view);
    for (const id of Object.keys(CATEGORY_KEYS)) {
      const key = CATEGORY_KEYS[id];
      const s = sectionOf(id);
      if (v[key] != null && !entries.some((e) => inPart(e, s) && e.categoryId === v[key])) v[key] = null;
    }
    return v;
  }

  /** Whether `view` shows part `id`. */
  const shows = (view, id) => view.section == null || view.section === id;

  /** The parts "How this page works" explains, in the app's order: those of HOW_PARTS the view
      shows and that are not known to be empty (the app's: a part shown, with something in it);
      when the view shows none of them (narrowed to Help, say), all of them, so the fold is never
      an empty box. `counts`: a part's id to how many it holds (null: not known yet). */
  function howPartsShown(view, counts) {
    const shown = HOW_PARTS.filter((id) => shows(view, id) && counts[id] !== 0);
    return shown.length ? shown : HOW_PARTS.slice();
  }

  /** The sorts offered: those that order a part shown (Name always; Category with a catalog
      part), as the app's sorts_for. */
  function sortsFor(view) {
    const catalogShown = SECTIONS.some((s) => isCatalogPart(s) && shows(view, s.id));
    return SORTS.filter((s) => s.id === 'name' || catalogShown);
  }

  // ── The page ──────────────────────────────────────────────────────────

  /**
   * The page, drawn into `opts.root` (#apps-app): the toolbar, the chips and the six parts, with
   * the details beside them. `opts`: document, root, fetch, storage (null when refused), window
   * (for the phone-width check; optional), icon (hosIcon from /shared/icons.js; optional), head
   * (the page's header, #apps-head: "How this page works" goes beside its title, .apps-title, and
   * its fold after the header's line; without one, both go at the top of the parts).
   */
  function createAppsPage(opts) {
    const doc = opts.document;
    const host = opts.root;
    const head = opts.head || null;
    const storage = opts.storage || null;
    const win = opts.window || null;
    const icon = typeof opts.icon === 'function' ? opts.icon : null;
    // /apps#tools (the front page's "See the tools") opens on that part, as its chip does; the address's part is not
    // kept for the next visit.
    const asked = sectionOf(String((win && win.location && win.location.hash) || '').slice(1));
    const st = {
      entries: null, tools: null, failedCatalog: false, failedTools: false,
      view: Object.assign(readView(storage), asked ? { section: asked.id } : null), search: '', selected: null,
      // The List on a phone: which of its columns is on the screen ('list', 'details' or 'device').
      column: 'list',
    };

    function el(tag, attrs, kids) {
      const n = doc.createElement(tag);
      if (attrs) {
        for (const k of Object.keys(attrs)) {
          const v = attrs[k];
          if (v == null || v === false) continue;
          if (k === 'class') n.className = v;
          else if (k === 'text') n.textContent = v;
          else if (k === 'hidden') n.hidden = true;
          else n.setAttribute(k, v === true ? '' : String(v));
        }
      }
      for (const c of (kids || [])) {
        if (c != null) n.appendChild(typeof c === 'string' ? doc.createTextNode(c) : c);
      }
      return n;
    }

    function setVar(node, name, value) {
      if (value != null && node.style && typeof node.style.setProperty === 'function') node.style.setProperty(name, String(value));
    }

    // The parts that stay for the page's life (the search field keeps its focus and its words).
    const search = el('input', {
      type: 'search', id: 'apps-search', class: 'apps-search hos-text', placeholder: WORDS.searchHint,
      'aria-label': WORDS.searchHint, autocomplete: 'off', spellcheck: 'false',
    });
    const sortGroup = el('div', { class: 'apps-pills', role: 'group', 'aria-labelledby': 'apps-sort-label' });
    const layoutGroup = el('div', { class: 'apps-pills', role: 'group', 'aria-labelledby': 'apps-show-label' });
    const sortLabel = el('span', { class: 'apps-label', id: 'apps-sort-label', text: WORDS.sort });
    const toolbar = el('div', { class: 'apps-toolbar' }, [
      search,
      sortLabel, sortGroup,
      el('span', { class: 'apps-label', id: 'apps-show-label', text: WORDS.show }), layoutGroup,
    ]);
    const chipsRow = el('div', { class: 'apps-pills apps-chips', id: 'apps-chips', role: 'group', 'aria-label': say('apps_shelf.web.parts') });
    const status = el('p', { class: 'sr-only', id: 'apps-status', role: 'status' });
    const parts = el('div', { class: 'apps-parts', id: 'apps-parts' });
    const main = el('div', { class: 'apps-main' }, [toolbar, chipsRow, status, parts]);
    const device = el('aside', { class: 'apps-device', id: 'apps-device', 'aria-labelledby': 'apps-device-title', hidden: true });
    const deviceButton = el('button', { type: 'button', class: 'apps-pill', id: 'apps-device-toggle', 'aria-controls': 'apps-device', title: say('apps_computer.show_hint'), text: say('apps_computer.title') });
    deviceButton.addEventListener('click', () => {
      if (isNarrow()) { st.column = st.column === 'device' ? 'list' : 'device'; render(); } else setView({ computer_closed: !st.view.computer_closed });
    });
    toolbar.appendChild(deviceButton);
    /** What the browser said of the device, asked once. */
    let deviceRead = null;
    const details = el('aside', { class: 'apps-details', id: DETAILS_ID, 'aria-labelledby': DETAILS_TITLE_ID, tabindex: '-1', hidden: true });

    // "How this page works": the toggle and its fold, the parts' explanations drawn in it while it
    // is open (the app's library::how_it_works), each under its part's name and colour.
    const how = HOW && typeof HOW.createFold === 'function' ? HOW.createFold({
      document: doc, storage, key: HOW_KEY, id: HOW_ID,
      fill: (f) => {
        const counts = {};
        for (const id of HOW_PARTS) counts[id] = countOf(st, sectionOf(id));
        for (const id of howPartsShown(st.view, counts)) {
          const s = sectionOf(id);
          f.part(s.words, s.tint);
          if (id === 'programs') f.line([WORDS.whereFrom, whyLink()]);
          else if (id === 'services') f.line(LINES.services);
        }
      },
    }) : null;

    // ── Pills: rebuilt only when the choices change, so a pressed pill keeps its focus.
    const pillKeys = new Map();
    function pills(group, options, chosen, onPick, cls) {
      const key = options.map((o) => o.words + '\u0001' + (o.tip || '') + '\u0001' + (o.tint || '')).join('\u0002');
      if (pillKeys.get(group) !== key) {
        pillKeys.set(group, key);
        group.replaceChildren();
        options.forEach((o, n) => {
          const b = el('button', {
            type: 'button', class: (cls || 'apps-pill') + (o.tint ? ' apps-tint-' + o.tint : ''),
            'data-pick': n, 'data-part': o.part || null, title: o.tip || null, text: o.words,
          });
          b.addEventListener('click', () => onPick(n));
          group.appendChild(b);
        });
      }
      // An HTMLCollection in a browser, which has no forEach of its own.
      Array.prototype.forEach.call(group.children, (b, n) => b.setAttribute('aria-pressed', n === chosen ? 'true' : 'false'));
    }

    function setView(patch) {
      st.view = Object.assign({}, st.view, patch);
      writeView(storage, asked && !('section' in patch) ? Object.assign({}, st.view, { section: readView(storage).section }) : st.view);
      render();
    }

    function renderToolbar() {
      const v = st.view;
      const sorts = sortsFor(v);
      // A sort not offered shows as Name, and stays kept for when it is offered again.
      // The List is always A to Z.
      const list = v.shown_as === 'list';
      sortGroup.hidden = list;
      sortLabel.hidden = list;
      deviceButton.hidden = !list;
      deviceButton.setAttribute('aria-pressed', (isNarrow() ? st.column === 'device' : !v.computer_closed) ? 'true' : 'false');
      pills(sortGroup, sorts, Math.max(0, sorts.findIndex((s) => s.id === v.sort)), (n) => setView({ sort: sorts[n].id }));
      pills(layoutGroup, LAYOUTS, Math.max(0, LAYOUTS.findIndex((l) => l.id === v.shown_as)), (n) => setView({ shown_as: LAYOUTS[n].id }));
      // The chips: All, and a part each in its colour with its name and how many.
      const counts = SECTIONS.map((s) => countOf(st, s));
      const total = counts.reduce((n, c) => n + (c || 0), 0);
      // The parts' colours are the Grid's: the List's headings have colours of their own.
      const options = [{ part: null, words: WORDS.all + ' ' + total, tip: WORDS.tipAll }]
        .concat(SECTIONS.map((s, k) => ({ part: s.id, tint: list ? null : s.tint, words: counts[k] == null ? s.words : s.words + ' ' + counts[k], tip: s.tip })));
      pills(chipsRow, options, Math.max(0, options.findIndex((o) => o.part === v.section)), (n) => {
        const id = options[n].part;
        // A chip pressed again lets go of its part, as the app's does.
        setView({ section: id != null && st.view.section === id ? null : id });
      }, 'apps-chip');
    }

    // ── Pieces of a part

    function band(section, count, kids) {
      return el('h2', { class: 'apps-band apps-tint-' + section.tint, id: 'apps-band-' + section.id }, [
        el('span', { class: 'apps-band-name', text: section.words }),
        count == null ? null : el('span', { class: 'apps-band-count', text: String(count) }),
      ].concat(kids || []));
    }

    function line(text, cls) {
      return el('p', { class: 'apps-line' + (cls ? ' ' + cls : ''), text });
    }

    function desktopLine(text) {
      return el('p', { class: 'apps-line apps-desktop' }, [text + ' ', el('a', { href: DOWNLOAD_URL, text: WORDS.getDesktopApp })]);
    }

    /** The Why after where the programs come from: the dated finding, in the Library. */
    function whyLink() {
      return el('a', { class: 'apps-why', href: '/library#' + WHY.slug, title: WHY.tip, text: WHY.words });
    }

    /** A picture of data/gui/pictures/: what is beside it says what it is of. */
    const pictureEl = (url, cls) => el('img', { class: cls, src: url, alt: '', loading: 'lazy', decoding: 'async' });

    function cover(name, seed, cls, iconName, picture) {
      if (picture) return el('span', { class: cls, 'aria-hidden': 'true' }, [pictureEl(picture, 'app-cover-picture'), el('span', { class: 'app-cover-band', text: name })]);
      const img = iconImage(icon, iconName);
      const c = el('span', { class: cls + (img ? ' has-icon' : ''), 'aria-hidden': 'true' }, [
        img ? el('span', { class: 'app-cover-icon' }) : el('span', { class: 'app-cover-letter', text: monogram(name) }),
        el('span', { class: 'app-cover-band', text: name }),
      ]);
      setVar(c, '--app-hue', hueOf(seed));
      if (img) setVar(c.firstChild, '--app-icon', img);
      return c;
    }

    function dot(seed) {
      const d = el('span', { class: 'app-dot', 'aria-hidden': 'true' });
      setVar(d, '--app-hue', hueOf(seed));
      return d;
    }

    /** A catalog entry's main button: a link that opens the maker's page in a new tab. */
    function entryButton(e, size) {
      const m = mainLink(e);
      const url = safeUrl(m.url);
      if (!url) return null;
      return el('a', {
        class: 'app-btn hos-button secondary' + size, href: url, target: '_blank', rel: 'noopener noreferrer',
        title: m.tip, 'aria-label': m.words + ' ' + e.name, 'data-go': e.i, text: m.words,
      });
    }

    /** A tool's Open (its page on this website), or "In the desktop app" (a link to /download). */
    function toolButton(tool, size) {
      if (tool.href) {
        return el('a', { class: 'app-btn hos-button primary' + size, href: tool.href, title: WORDS.tipOpen, 'aria-label': WORDS.open + ' ' + tool.name, 'data-go': 't' + tool.i, text: WORDS.open });
      }
      return el('a', { class: 'app-desktop-only', href: DOWNLOAD_URL, title: WORDS.tipDesktopOnly, 'aria-label': tool.name + ': ' + WORDS.inDesktopApp, 'data-go': 't' + tool.i, text: WORDS.inDesktopApp });
    }

    /** A tile: its cover, a button that opens the details (named by its name, then its line); its
        line; and its button row (the button at the left, one fact at the right). */
    function tile(key, name, seed, meta, iconName, button, fact, picture) {
      const chosen = st.selected === key;
      const open = el('button', {
        type: 'button', class: 'app-open', 'data-open': key, 'aria-controls': DETAILS_ID,
        'aria-expanded': chosen ? 'true' : 'false', 'aria-label': name + ', ' + meta + (fact ? ', ' + fact : ''),
      }, [cover(name, seed, 'app-cover', iconName, picture)]);
      open.addEventListener('click', () => select(key));
      return el('article', { class: 'app-tile' + (chosen ? ' selected' : ''), 'data-key': key }, [
        open,
        el('span', { class: 'app-meta', title: meta, text: meta }),
        el('div', { class: 'app-row' }, [button, fact ? el('span', { class: 'app-fact', title: fact, text: fact }) : null]),
      ]);
    }

    function entryTile(e) {
      return tile('e' + e.i, e.name, e.categoryId, metaLine(e), null, entryButton(e, ' sm'), entryFact(e));
    }

    function toolTile(tool) {
      return tile('t' + tool.i, tool.name, tool.page, tool.line, tool.icon, toolButton(tool, ' sm'), null, tool.picture);
    }

    function grid(nodes) {
      return el('div', { class: 'apps-grid' }, nodes);
    }

    // ── The List

    /** The List's headings and rows, flat in one box so each heading can wait at its edge: one
        scrolled past at the top, one still to come at the bottom (the app's contents_list.rs). */
    function contents(groups) {
      const box = el('div', { class: 'contents-list', id: 'apps-contents', role: 'group', 'aria-label': say('nav.apps') });
      groups.forEach((g, n) => {
        const h = g.heading;
        const open = g.narrowed || st.view.folded.indexOf(h.id) < 0;
        const count = h.desktop ? null : g.rows.length;
        const b = el('button', { type: 'button', class: 'contents-heading', 'data-heading': h.id, 'data-focus': 'heading:' + h.id, 'aria-expanded': open ? 'true' : 'false', title: say(g.narrowed ? 'contents_list.go_hint' : open ? 'contents_list.fold_hint' : 'contents_list.unfold_hint') }, [
          g.narrowed ? null : el('span', { class: 'contents-arrow', 'aria-hidden': 'true' }), el('span', { class: 'contents-title', text: h.words }), count == null ? null : el('span', { class: 'contents-count', text: String(count) }),
        ]);
        const tint = h.tint ? ' apps-tint-' + h.tint : '';
        const head = el('h2', { class: 'contents-head' + tint }, [b]);
        setVar(head, '--before', n);
        setVar(head, '--after', groups.length - 1 - n);
        box.appendChild(head);
        const under = el('ul', { class: 'contents-rows' + tint, 'data-rows': h.id, hidden: !open });
        if (h.desktop) under.appendChild(el('li', { class: 'contents-line' }, [desktopLine(say('apps_shelf.web.here_line'))]));
        else if (h.section === 'programs' && !st.entries) under.appendChild(el('li', { class: 'contents-line', text: st.failedCatalog ? WORDS.loadFailed : WORDS.loading }));
        else if (h.section === 'tools' && !st.tools) under.appendChild(el('li', { class: 'contents-line', text: st.failedTools ? WORDS.loadFailed : WORDS.loading }));
        for (const r of (open ? g.rows : [])) under.appendChild(contentsRow(r));
        box.appendChild(under);
        b.addEventListener('click', () => pressHeading(h.id, open, head, under, box, g.narrowed));
      });
      return box;
    }

    /** A row: its icon, its name, and its kind's mark with the kind in words for a hover and a
        screen reader. A press shows it; a double press, or Enter on the one shown, opens its page. */
    function contentsRow(r) {
      const chosen = st.selected === r.key;
      const img = iconImage(icon, r.icon);
      const badge = el('span', { class: 'contents-icon' + (img ? ' has-icon' : ''), 'aria-hidden': 'true', text: img ? null : monogram(r.name) });
      setVar(badge, '--app-hue', hueOf(r.seed));
      if (img) setVar(badge, '--app-icon', img);
      const mark = r.mark ? el('span', { class: 'contents-mark', 'aria-hidden': 'true' }) : null;
      const markImg = r.mark ? iconImage(icon, r.mark) : null;
      if (mark && markImg) setVar(mark, '--app-icon', markImg);
      const b = el('button', { type: 'button', class: 'contents-row' + (chosen ? ' selected' : ''), 'data-open': r.key, 'data-focus': 'row:' + r.key, 'aria-controls': DETAILS_ID, 'aria-pressed': chosen ? 'true' : 'false', title: r.words, 'aria-label': r.name + ', ' + r.words },
        [badge, el('span', { class: 'contents-name', text: r.name }), mark]);
      b.addEventListener('click', (ev) => {
        // The keyboard's press (no pointer behind it) on the one already shown.
        if (ev && ev.detail === 0 && st.selected === r.key && st.byKeys) openPicked();
        else select(r.key);
      });
      b.addEventListener('dblclick', () => { select(r.key); openPicked(); });
      return el('li', null, [b]);
    }

    /** A heading waiting at an edge goes to its rows; at its own place it folds or unfolds. */
    function pressHeading(id, open, head, under, box, narrowed) {
      const place = under.offsetTop - head.offsetHeight - (Number(head.style && head.style.getPropertyValue ? head.style.getPropertyValue('--before') : 0) || 0) * head.offsetHeight;
      const waits = open && box.scrollHeight > box.clientHeight && Math.abs(head.offsetTop - (under.offsetTop - head.offsetHeight)) > 1;
      if (waits) { box.scrollTo({ top: Math.max(0, place) }); return; }
      if (narrowed) return;
      const folded = HEADINGS.map((h) => h.id).filter((h) => (h === id ? open : st.view.folded.indexOf(h) >= 0));
      setView({ folded });
      if (!open) {
        const rows = parts.querySelector('[data-rows="' + id + '"]');
        const inBox = rows && rows.parentNode;
        if (inBox && inBox.scrollTo) inBox.scrollTo({ top: Math.max(0, rows.offsetTop - (HEADINGS.findIndex((h) => h.id === id) + 1) * head.offsetHeight) });
      }
    }

    /** Open the page of the one shown: what its details' first button does. */
    function openPicked() {
      const links = details.querySelector('.app-links');
      const a = links && links.querySelector('a');
      if (a && a.click) a.click();
    }

    /** The arrow keys and Enter, from the search field, a row or the details. */
    function listKey(ev) {
      if (st.view.shown_as !== 'list' || ev.ctrlKey || ev.altKey || ev.metaKey) return;
      const at = doc.activeElement;
      const inList = !!(at && parts.contains && parts.contains(at));
      if (at && at !== doc.body && at !== search && !inList && at !== details) return;
      const rows = Array.prototype.slice.call(parts.querySelectorAll('.contents-row'));
      if (!rows.length) return;
      const now = rows.findIndex((r) => r.getAttribute('data-open') === st.selected);
      let to = -1;
      if (ev.key === 'ArrowDown') to = now < 0 ? 0 : Math.min(rows.length - 1, now + 1);
      else if (ev.key === 'ArrowUp') to = now < 0 ? 0 : Math.max(0, now - 1);
      else if (ev.key === 'Enter' && at === search) to = now < 0 ? 0 : -1;
      else return;
      if (ev.preventDefault) ev.preventDefault();
      // Held down, Enter opens a page once.
      if (ev.key === 'Enter' && ev.repeat) return;
      if (to < 0) { openPicked(); return; }
      st.byKeys = true;
      pick(rows[to].getAttribute('data-open'), at === search);
    }

    /** Show `key` and keep the keyboard in the list (or in the search field, `typing`). */
    function pick(key, typing) {
      st.selected = key;
      renderParts();
      renderDetails();
      const row = parts.querySelector('[data-open="' + key + '"]');
      if (!row) return;
      if (!typing) row.focus({ preventScroll: true });
      if (row.scrollIntoView) row.scrollIntoView({ block: 'nearest' });
    }

    // ── The parts

    function gamesPart(section) {
      return [band(section, null), desktopLine(WORDS.gamesLine), line(LINES.gamesNotAffiliated, 'apps-muted')];
    }

    function addedPart(section) {
      return [band(section, null), desktopLine(WORDS.addedLine)];
    }

    function toolsPart(section) {
      const out = [band(section, countOf(st, section))];
      if (st.failedTools) return out.concat(line(WORDS.loadFailed, 'apps-muted'));
      if (!st.tools) return out.concat(line(WORDS.loading, 'apps-muted'));
      const order = toolsOrder(st.tools, st.search);
      shown.n += order.length;
      shown.of += st.tools.length;
      if (!order.length) return out.concat(line(say('apps_shelf.no_tool_holds', { search: st.search.trim() }), 'apps-muted'));
      return out.concat(grid(order.map((i) => toolTile(st.tools[i]))));
    }

    function catalogPart(section) {
      const v = st.view;
      const out = [band(section, countOf(st, section))];
      if (st.failedCatalog) return out.concat(line(WORDS.loadFailed, 'apps-muted'));
      if (!st.entries) return out.concat(line(WORDS.loading, 'apps-muted'));
      const key = CATEGORY_KEYS[section.id];
      const cats = categoriesOf(st.entries, section);
      if (cats.length > 1) {
        const group = el('div', { class: 'apps-pills apps-cats', role: 'group', 'aria-label': say('apps_shelf.web.category_of', { part: section.words }), 'data-cats': section.id });
        const options = [{ id: null, words: WORDS.all }].concat(cats.map((c) => ({ id: c.id, words: c.name })));
        const chosen = Math.max(0, options.findIndex((o) => o.id === v[key]));
        options.forEach((o, n) => {
          const b = el('button', { type: 'button', class: 'apps-pill', 'data-focus': section.id + ':cat:' + (o.id || ''), 'aria-pressed': n === chosen ? 'true' : 'false', text: o.words });
          b.addEventListener('click', () => setView({ [key]: o.id }));
          group.appendChild(b);
        });
        out.push(group);
      }
      const sort = sortsFor(v).some((s) => s.id === v.sort) ? v.sort : 'name';
      const order = catalogOrder(st.entries, section, v[key], sort, st.search);
      shown.n += order.length;
      shown.of += countOf(st, section);
      if (!order.length) {
        const q = st.search.trim();
        out.push(line(q ? say('apps_shelf.none_match', { search: q }) : WORDS.nothingMatches, 'apps-muted'));
      } else if (sort === 'category') {
        // Each category under its name, with how many.
        for (const g of groupsOf(st.entries, order)) {
          out.push(el('h3', { class: 'apps-group' }, [dot(g.categoryId), el('span', { text: g.category }), el('span', { class: 'apps-group-count', text: String(g.items.length) })]));
          out.push(grid(g.items.map((i) => entryTile(st.entries[i]))));
        }
      } else {
        out.push(grid(order.map((i) => entryTile(st.entries[i]))));
      }
      // Its lines below, as the app's: only what a person must see before acting. Where the programs
      // come from (with its Why) and Services' line are in "How this page works".
      if (section.id === 'programs') {
        out.push(line(LINES.safety, 'apps-safety'));
        out.push(desktopLine(WORDS.programsDesktop));
        out.push(line(LINES.notAffiliated, 'apps-muted'));
      } else if (section.id === 'help') {
        // Help's line stays under Help: in danger, call the local emergency number first.
        out.push(line(LINES.help));
      }
      return out;
    }

    /** How many items the parts show, of how many they hold (the status line). */
    const shown = { n: 0, of: 0 };

    function renderParts() {
      // The pill, heading or row that had the focus, to give it back once the parts are redrawn.
      const had = doc.activeElement && parts.contains && parts.contains(doc.activeElement) && doc.activeElement.getAttribute
        ? doc.activeElement.getAttribute('data-focus') : null;
      shown.n = 0;
      shown.of = 0;
      if (st.view.shown_as === 'list') renderList();
      else renderGrid();
      status.textContent = st.entries || st.tools ? say('apps_shelf.web.showing', { n: shown.n, total: shown.of }) : '';
      if (had) {
        const again = parts.querySelector('[data-focus="' + had + '"]');
        if (again) again.focus({ preventScroll: true });
      }
    }

    /** The List, scrolled where it was. */
    function renderList() {
      const groups = contentsOf(st.tools || [], st.entries || [], st.search, st.view.section);
      shown.n = groups.reduce((n, g) => n + g.rows.length, 0);
      shown.of = (st.tools || []).length + (st.entries || []).length;
      const was = parts.firstChild && parts.firstChild.scrollTop;
      const box = groups.length ? contents(groups) : line(say('apps_shelf.list_none_match'), 'apps-muted');
      parts.replaceChildren(box);
      if (was) box.scrollTop = was;
    }

    function renderGrid() {
      const nodes = [];
      for (const s of SECTIONS) {
        if (!shows(st.view, s.id)) continue;
        let kids;
        if (s.id === 'games') kids = gamesPart(s);
        else if (s.id === 'added') kids = addedPart(s);
        else if (s.id === 'tools') kids = toolsPart(s);
        else kids = catalogPart(s);
        nodes.push(el('section', { class: 'apps-part', 'data-part': s.id, 'aria-labelledby': 'apps-band-' + s.id }, kids));
      }
      parts.replaceChildren(...nodes);
    }

    // ── The details

    /** The details' banner (its cover, wide, the name its heading) and the line under it: what
        it is (a category with its dot, or the part's name) and Close. */
    function detailsHead(name, seed, iconName, label, labelSeed) {
      const img = iconImage(icon, iconName);
      const banner = el('div', { class: 'app-banner' + (img ? ' has-icon' : '') }, [
        img ? el('span', { class: 'app-cover-icon', 'aria-hidden': 'true' }) : el('span', { class: 'app-cover-letter', 'aria-hidden': 'true', text: monogram(name) }),
        el('h2', { class: 'app-cover-band', id: DETAILS_TITLE_ID, text: name }),
      ]);
      setVar(banner, '--app-hue', hueOf(seed));
      if (img) setVar(banner.firstChild, '--app-icon', img);
      const closeBtn = el('button', { type: 'button', class: 'app-close hos-button ghost sm', title: WORDS.tipClose, 'aria-label': WORDS.close + ' ' + name, text: WORDS.close });
      closeBtn.addEventListener('click', close);
      return [banner, el('div', { class: 'app-detail-cat' }, [labelSeed ? dot(labelSeed) : null, el('span', { class: 'app-detail-cat-name', text: label }), closeBtn])];
    }

    function entryDetails(e) {
      const d = detailsOf(e);
      const links = el('div', { class: 'app-links' }, d.links.map((l) => el('a', {
        class: 'app-btn hos-button secondary', href: safeUrl(l.url), target: '_blank', rel: 'noopener noreferrer', title: l.tip, 'data-link': l.words, text: l.words,
      })));
      const facts = el('dl', { class: 'app-facts' });
      for (const [label, value] of d.rows) facts.append(el('dt', { text: label }), el('dd', { text: value }));
      return detailsHead(d.name, e.categoryId, null, d.category, e.categoryId).concat([
        links,
        d.note ? el('p', { class: 'app-note', text: d.note }) : null,
        el('p', { class: 'app-desc', text: d.description }),
        el('h3', { class: 'app-section', text: WORDS.about }),
        facts,
        d.comesFrom ? el('p', { class: 'app-comes-from', text: d.comesFrom }) : null,
      ]);
    }

    /** The game's own details (the app's apps/own_game.rs): its picture, its name with its icon, what
        it is, Play greyed with what it needs, and its pages. Those are no `.app-links`: Enter on the
        row starts the thing picked, and here nothing can start it. */
    function gameDetails(game) {
      const img = iconImage(icon, game.icon);
      const mark = img ? el('span', { class: 'app-game-mark', 'aria-hidden': 'true' }) : null;
      if (mark) setVar(mark, '--app-icon', img);
      const closeBtn = el('button', { type: 'button', class: 'app-close hos-button ghost sm', title: WORDS.tipClose, 'aria-label': WORDS.close + ' ' + game.name, text: WORDS.close });
      closeBtn.addEventListener('click', close);
      const needs = desktopLine(WORDS.gameNeeds);
      needs.setAttribute('id', 'apps-game-needs');
      return [
        game.picture ? pictureEl(game.picture, 'app-game-picture') : null,
        el('div', { class: 'app-game-head' }, [mark, el('h2', { id: DETAILS_TITLE_ID, text: game.name }), closeBtn]),
        el('p', { class: 'app-desc', text: game.line }),
        needs,
        el('div', { class: 'app-pages' }, [
          el('button', { type: 'button', class: 'app-btn hos-button primary app-large', disabled: true, 'aria-describedby': 'apps-game-needs', text: say('apps_shelf.play') }),
        ].concat(game.pages.map((id) => el('a', { class: 'app-btn hos-button secondary app-large', href: pageOf(id).href, title: say(`nav.${id}_hint`), 'data-page': id, text: say(`nav.${id}`) })))),
      ];
    }

    function toolDetails(tool) {
      if (tool.game) return gameDetails(tool);
      const tools = sectionOf('tools');
      return detailsHead(tool.name, tool.page, tool.icon, tools.words, null).concat([
        el('p', { class: 'app-desc', text: tool.line }),
        el('div', { class: 'app-links' }, [tool.href
          ? el('a', { class: 'app-btn hos-button primary app-large', href: tool.href, title: WORDS.tipOpen, 'data-link': WORDS.open, text: WORDS.open })
          : el('a', { class: 'app-btn hos-button secondary app-large', href: DOWNLOAD_URL, title: WORDS.tipDesktopOnly, 'data-link': WORDS.getDesktopApp, text: WORDS.getDesktopApp })]),
        el('p', { class: 'app-comes-from', text: tool.href ? WORDS.toolOpensHere : WORDS.toolDesktopOnly }),
      ]);
    }

    /** What `key` names ("e12": catalog entry 12, "t3": tool 3), when its data is here. */
    function itemOf(key) {
      if (typeof key !== 'string') return null;
      const n = Number(key.slice(1));
      if (key[0] === 'e' && st.entries && st.entries[n]) return { kind: 'entry', item: st.entries[n] };
      if (key[0] === 't' && st.tools && st.tools[n]) return { kind: 'tool', item: st.tools[n] };
      return null;
    }

    function renderDetails() {
      const list = st.view.shown_as === 'list';
      const it = itemOf(st.selected);
      if (host.classList) {
        host.classList.toggle('as-list', list);
        host.classList.toggle('has-details', !list && !!it);
        host.classList.toggle('has-device', list && !st.view.computer_closed);
      }
      // On a phone the List shows one column at a time.
      host.setAttribute('data-column', list ? st.column : '');
      details.replaceChildren();
      details.hidden = !list && !it;
      renderDevice(list, it);
      if (details.hidden) return;
      // Only nodes: a browser's append() writes a null as the word "null".
      const kids = !it ? welcome() : (it.kind === 'entry' ? entryDetails(it.item) : toolDetails(it.item));
      details.append(...(list ? [backButton()].concat(aroundEntry(it, kids)) : kids).filter(Boolean));
    }

    /** Nothing picked in the List: what to do. */
    function welcome() {
      return [
        el('h2', { class: 'app-section', id: DETAILS_TITLE_ID, text: say('apps_shelf.list_pick') }),
        el('p', { class: 'app-desc', text: say('apps_shelf.web.pick_line') }),
        line(LINES.gamesNotAffiliated, 'apps-muted'),
        line(LINES.notAffiliated, 'apps-muted'),
      ];
    }

    /** The List has no parts to carry their lines, so an entry's details do: in danger, the emergency
        number first; before a download, the safety line. */
    function aroundEntry(it, kids) {
      if (!it || it.kind !== 'entry') return kids;
      const e = it.item;
      const before = e.section === 'help' ? [line(LINES.help)] : [];
      const after = isSoftware(e) ? [webOnly(e) ? null : line(LINES.safety, 'apps-safety'), line(LINES.notAffiliated, 'apps-muted')] : [];
      return before.concat(kids, after);
    }

    /** Back to the List, on a phone. */
    function backButton() {
      const b = el('button', { type: 'button', class: 'apps-back hos-button secondary sm', title: say('apps_shelf.back_to_list_hint'), text: say('nav.back') });
      b.addEventListener('click', () => {
        st.column = 'list';
        render();
        const row = parts.querySelector('[data-open="' + st.selected + '"]');
        if (row) row.focus(); else search.focus();
      });
      return b;
    }

    /** This device, at the List's right (the app's computer.rs). */
    function renderDevice(list, it) {
      const shownNow = list && (isNarrow() ? st.column === 'device' : !st.view.computer_closed);
      device.replaceChildren();
      device.hidden = !shownNow;
      if (!shownNow || !DEVICE) return;
      if (!deviceRead) deviceRead = DEVICE.read(win || root);
      const closeBtn = el('button', { type: 'button', class: 'app-close hos-button ghost sm', title: say('apps_computer.close_hint'), text: WORDS.close });
      closeBtn.addEventListener('click', () => { setView({ computer_closed: true }); deviceButton.focus(); });
      const wanted = it && it.kind === 'entry' ? it.item : null;
      const facts = el('dl', { class: 'device-parts' });
      for (const [name, what, small, enough] of deviceParts(deviceRead, wanted)) {
        facts.append(el('dt', { text: name }), el('dd', null, [
          el('span', { class: 'device-what', text: what }),
          small ? el('span', { class: 'device-line', text: small }) : null,
          enough ? el('span', { class: 'device-enough ' + (enough.ok ? 'ok' : 'short'), text: (enough.ok ? '✓ ' : '! ') + enough.words }) : null,
        ]));
      }
      device.append(...[
        backButton(),
        el('div', { class: 'device-head' }, [el('h2', { id: 'apps-device-title', text: say('apps_computer.title') }), closeBtn]),
        line(say('apps_computer.private_line'), 'apps-muted'),
        facts,
        wanted && wanted.needs && wanted.needs.from ? line(say('apps_computer.needs_from', { name: wanted.name, from: wanted.needs.from }), 'apps-muted') : null,
        el('p', { class: 'apps-line apps-desktop' }, [say('apps_computer.web_line') + ' ', el('a', { href: DOWNLOAD_URL, text: WORDS.getDesktopApp })]),
      ].filter(Boolean));
    }

    function render() {
      renderToolbar();
      renderParts();
      renderDetails();
      // The fold follows the view: the parts it explains are the parts shown.
      if (how) how.render();
    }

    function isNarrow() {
      try { return !!(win && win.matchMedia && win.matchMedia(NARROW).matches); } catch (e) { return false; }
    }

    /** Open `key`'s details, and move to them (on a phone they are under the parts). */
    function select(key) {
      if (!itemOf(key)) return;
      if (st.view.shown_as === 'list') {
        st.byKeys = false;
        st.column = 'details';
        pick(key, false);
        if (isNarrow()) details.focus();
        return;
      }
      st.selected = key;
      renderParts();
      renderDetails();
      try { details.focus({ preventScroll: true }); } catch (e) { /* an old browser: no focus options */ }
      if (isNarrow() && typeof details.scrollIntoView === 'function') details.scrollIntoView({ block: 'start' });
    }

    /** Close the details, and give the focus back to what opened them (the search field when a
        filter has since hidden it). */
    function close() {
      if (st.selected == null) return;
      const key = st.selected;
      st.selected = null;
      st.column = 'list';
      renderParts();
      renderDetails();
      const back = parts.querySelector('[data-open="' + key + '"]');
      if (back) back.focus(); else search.focus();
    }

    function onKey(ev) {
      if (ev.key === 'Escape' && st.selected != null) {
        if (ev.preventDefault) ev.preventDefault();
        close();
        return;
      }
      listKey(ev);
    }

    /** Fetch `url` as JSON. */
    function load(url) {
      return Promise.resolve()
        .then(() => opts.fetch(url, { cache: 'no-cache' }))
        .then((resp) => {
          if (!resp || !resp.ok) throw new Error('HTTP ' + (resp && resp.status));
          return resp.json();
        })
        // In the person's language, where there is a translation (docs/design/words-i18n.md, section 10).
        .then((json) => (root.i18n && root.i18n.texts ? root.i18n.texts(url.replace('/data/', ''), json) : json));
    }

    /** "How this page works" beside the page's title, and its fold after the header's line (at the
        top of the parts when the page has no header). */
    function placeHow() {
      if (!how) return;
      const title = head && head.querySelector ? head.querySelector('.apps-title') : null;
      if (title) {
        title.appendChild(how.toggle);
        head.appendChild(how.panel);
      } else {
        main.replaceChildren(how.toggle, how.panel, toolbar, chipsRow, status, parts);
      }
    }

    function start() {
      host.replaceChildren(main, details, device);
      placeHow();
      search.addEventListener('input', () => { st.search = search.value; renderParts(); });
      doc.addEventListener('keydown', onKey);
      render();
      const failed = (what) => (err) => {
        if (root.console) root.console.error('apps: could not load ' + what, err);
      };
      return Promise.all([
        load(CATALOG_URL).then((json) => {
          st.entries = entriesOf(json);
          st.view = fitView(st.view, st.entries);
        }).catch((err) => { st.failedCatalog = true; failed(CATALOG_URL)(err); }),
        load(TOOLS_URL).then((json) => {
          st.tools = toolsOf(json);
        }).catch((err) => { st.failedTools = true; failed(TOOLS_URL)(err); }),
      ]).then(() => render());
    }

    return { start, select, close, setView, state: st, how, parts: { search, parts, details, device, deviceButton, sortGroup, layoutGroup, chipsRow, status } };
  }

  // ── In the browser ──
  function bootInBrowser() {
    const doc = root.document;
    if (!doc) return;
    const go = () => {
      const host = doc.getElementById('apps-app');
      if (!host) return;
      let storage = null;
      try { storage = root.localStorage; } catch (e) { storage = null; }
      createAppsPage({ document: doc, root: host, head: doc.getElementById('apps-head'), fetch: (u, i) => root.fetch(u, i), storage, window: root, icon: root.hosIcon }).start();
    };
    if (doc.readyState === 'loading') doc.addEventListener('DOMContentLoaded', go);
    else go();
  }

  const api = {
    CATALOG_URL, TOOLS_URL, VIEW_KEY, HOW_KEY, HOW_PARTS, DOWNLOAD_URL, WORDS, LINES, WHY, SECTIONS, SORTS, LAYOUTS, TOOL_PAGES,
    entriesOf, toolsOf, inPart, isSoftware, webOnly, downloadPage, safeUrl, hostOf, platformWords, platformsWords,
    metaLine, entryFact, mainLink, categoriesOf, catalogOrder, toolsOrder, HEADINGS, contentsOf, deviceParts, groupsOf, detailsOf, hueOf, monogram,
    iconImage, normalView, readView, writeView, fitView, sortsFor, howPartsShown, createAppsPage,
  };
  if (NODE) module.exports = api;
  else {
    root.HosApps = api;
    bootInBrowser();
  }
})(typeof window !== 'undefined' ? window : globalThis);
