//! Dual-UI data-parity lint (2026-07-30).
//!
//! `page_registry_lint` proves a page EXISTS on both sides and is listed in
//! docs/PAGES.md. It does not prove the two sides show the SAME THING, and that
//! gap is exactly how Library and Platform drifted: both were marked "both" in
//! the registry for months while the native and web versions read entirely
//! different data files. Library shipped 53 documents in the app and 17 on the
//! web; the external-resources list was two unrelated curations that shared 17
//! URLs out of 81. Nothing failed, because nothing was checking.
//!
//! This closes it. For each page in `PARITY_PAIRS`, both the native source and
//! the web source must reference the same data file. When you repoint one side
//! at a new data file, this test fails until you repoint the other.
//!
//! Std-only file scanner (no crate imports), compiled standalone like the other
//! lints so it never links the native bin (Windows LNK1318 gotcha):
//!   CARGO_MANIFEST_DIR=<repo> rustc --test --edition 2021 tests/page_parity_lint.rs
//! or run it through `just lints`.
//!
//! Deliberately NOT checked: that the two renderers produce identical pixels
//! (native is egui, web is HTML, a literal mirror is not the goal) or that every
//! page has a web twin (some are legitimately native-only, see PAGES.md).

use std::fs;
use std::path::Path;

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// A page that exists on both sides, and the data file both must read.
struct ParityPair {
    /// Page name, for failure messages.
    page: &'static str,
    /// Native sources that must mention `data_file`. Any one of them counts:
    /// the loader often lives with the other data-file loaders while the
    /// renderer is the page. Those loaders moved out of `gui/mod.rs` into
    /// `gui/loaders.rs` under the file-size ratchet, so both paths are listed
    /// below; the list follows the code rather than pinning it in place.
    native: &'static [&'static str],
    /// Web sources that must mention `data_file`.
    web: &'static [&'static str],
    /// The shared data path, written as it appears in source (forward slashes).
    data_file: &'static str,
    /// The READS themselves: `(file, call)` pairs, every one of which must
    /// appear in its file on a line that is not a whole-line comment. Empty
    /// for the older pairs, which only check that the path is mentioned.
    ///
    /// Why it exists: a bare mention cannot fail once a comment names the file.
    /// The Donate pairs were first written with mentions only (2026-10-04), and
    /// a review the same day deleted all four `loadList` calls from the web
    /// page and all four `read_data_json` calls from native while the lint
    /// still passed 5 of 5: header comments, the doc comments on the GuiState
    /// fields, a theme-exempt note and a test's assert message all name the
    /// files. A call is what reading the file means, so a call is what is
    /// matched: the loader's read, the startup line that puts its result in
    /// the app state, and the web page's fetch.
    reads: &'static [(&'static str, &'static str)],
}

const PARITY_PAIRS: &[ParityPair] = &[
    // The external catalog, free software + real-world help services: the Apps page's Other
    // programs, Help and Services on both apps (the desktop's 2026-10-19, the website's Tools page
    // made its Apps page 2026-10-20). Merged from three divergent files into one on 2026-07-30.
    ParityPair {
        page: "Apps (Other programs, Help, Services)",
        native: &["src/gui/loaders.rs", "src/gui/mod.rs", "src/gui/pages/apps/programs.rs"],
        web: &["web/pages/apps-app.js"],
        data_file: "external/catalog.json",
        reads: &[
            ("web/pages/apps-app.js", "const CATALOG_URL = '/data/external/catalog.json';"),
            ("web/pages/apps-app.js", "load(CATALOG_URL)"),
        ],
    },
    // HumanityOS's own tools, the Apps page's green part (2026-10-19 on the desktop, 2026-10-20 on
    // the website): both apps read the one list, each tool opening its page. Seen red 2026-10-20
    // in a scratch copy with the web page's load line taken out (its TOOLS_URL constant stayed):
    // "Apps (HumanityOS tools): web/pages/apps-app.js no longer reads `gui/humanityos_tools.json`
    // (expected a line with `load(TOOLS_URL)`)".
    ParityPair {
        page: "Apps (HumanityOS tools)",
        native: &["src/gui/pages/apps/own_tools.rs"],
        web: &["web/pages/apps-app.js"],
        data_file: "gui/humanityos_tools.json",
        reads: &[
            ("src/gui/pages/apps/own_tools.rs", "pub const FILE: [&str; 2] = [\"gui\", \"humanityos_tools.json\"];"),
            ("src/engine/engine_boot.rs", "crate::gui::pages::apps::own_tools::load(&data_dir)"),
            ("web/pages/apps-app.js", "const TOOLS_URL = '/data/gui/humanityos_tools.json';"),
            ("web/pages/apps-app.js", "load(TOOLS_URL)"),
        ],
    },
    // Library: the documents. Both sides read the same manifest; the web page
    // fetches the markdown the manifest lists from the same directory.
    ParityPair {
        page: "Library",
        native: &["src/gui/loaders.rs", "src/gui/mod.rs", "src/gui/pages/library.rs"],
        web: &["web/pages/library-app.js"],
        data_file: "library/index.json",
        reads: &[],
    },
    // Library, Things (2026-12-08, docs/design/library-catalog.md): the catalog of every thing the
    // data holds. Both apps start from data/things/categories.csv (which names every list and its
    // file) and data/things/columns.csv; the model and the expected answers are shared too
    // (tests/fixtures/catalog/, scripts/tests/library-things-web.test.js and things_tests.rs).
    ParityPair {
        page: "Library (Things)",
        native: &["src/gui/pages/library/things.rs"],
        web: &["web/pages/library-things.js"],
        data_file: "things/categories.csv",
        reads: &[
            ("src/gui/pages/library/things.rs", "pub const CATEGORIES_FILE: &str = \"things/categories.csv\";"),
            ("src/gui/pages/library/things.rs", "let cats = match read(CATEGORIES_FILE)"),
            ("web/pages/library-things.js", "var CATEGORIES_FILE = 'things/categories.csv';"),
            ("web/pages/library-things.js", "var catText = read(CATEGORIES_FILE);"),
            ("web/pages/library-things.js", "fetch('/data/' + rel, { cache: 'no-cache' })"),
        ],
    },
    // Websites (named Browser until 2026-12-11): the websites database. Until 2026-09-16 native read
    // data/browser/bookmarks.json and websites.html carried its own DEFAULT_SITES
    // array (17 shared URLs out of 42). Both now read this one file, which
    // also records each site's embed-legality decision.
    ParityPair {
        page: "Websites",
        native: &["src/gui/loaders.rs", "src/gui/mod.rs", "src/gui/pages/websites.rs"],
        web: &["web/pages/websites-app.js"],
        data_file: "web/sites.json",
        reads: &[],
    },
    // Donate: four data files, and both pages must read all four, because this
    // page routes money and a drift here tells people the wrong thing about
    // where their tip goes or whether it is tax-deductible. Until 2026-10-04
    // the web page carried its own hardcoded FAQ (four entries) while native
    // read data/donate/faq.json (five different entries, two of them saying
    // things that were no longer true). Seen red first, 2026-10-04, before
    // the routes file existed and before either page read it:
    // (routes.json, the one card for Patreon, went on 2027-01-01: the four ways stand together in
    // methods.json, and page.json came for giving without money.)
    //   "Donate (giving routes): no native source mentions `donate/routes.json`"
    //   "Donate (giving routes): no web source mentions `donate/routes.json`"
    //   "Donate (FAQ): no web source mentions `donate/faq.json`"
    //   "Donate (giving routes): data/donate/routes.json does not exist"
    // Those mention checks could not fail once comments named the files (see
    // `reads` on ParityPair), so each pair also names its three read calls.
    // Seen red 2026-10-04 in a scratch copy with all four `loadList` calls
    // taken out of donate-app.js and all four `read_data_json` calls out of
    // loaders.rs, the change the review made (the mention checks stayed green):
    //   "Donate (giving routes): src/gui/loaders.rs no longer reads
    //    `donate/routes.json` (expected a line with `(data_dir, "donate/routes.json")`)"
    //   "Donate (giving routes): web/pages/donate-app.js no longer reads
    //    `donate/routes.json` (expected a line with
    //    `loadList('/data/donate/routes.json', 'routes')`)"
    //   ... and the same pair of lines for methods, charities and faq.
    // And with only the startup line for the FAQ taken out of lib.rs:
    //   "Donate (FAQ): src/lib.rs no longer reads `donate/faq.json` (expected a
    //    line with `crate::gui::load_donate_faq(&data_dir)`)"
    // The Devlog's Follow line (2026-12-17, when the desktop got its Devlog): where to follow the
    // releases, one list for both apps. Seen red 2026-12-17 in a scratch copy with the web page's
    // fetch taken out: "Devlog (follow): web/pages/devlog-app.js no longer reads".
    ParityPair {
        page: "Devlog (follow)",
        native: &["src/gui/pages/devlog.rs"],
        web: &["web/pages/devlog-app.js"],
        data_file: "devlog/follow.json",
        reads: &[
            ("src/gui/pages/devlog.rs", "KeptJson::new(\"devlog/follow.json\")"),
            ("web/pages/devlog-app.js", "env.fetch('/data/devlog/follow.json'"),
        ],
    },
    // The kinds of income an owner chooses from when they write the server's books (2026-12-23): one list
    // for both editors, whose words are books.kind_<id> and books.kind_<id>_what in en.json.
    ParityPair {
        page: "Server settings (kinds of income)",
        native: &["src/gui/pages/server_settings/books.rs"],
        web: &["web/pages/server-settings-books.js"],
        data_file: "donate/income_kinds.json",
        reads: &[
            ("src/gui/pages/server_settings/books.rs", "KeptJson::new(\"donate/income_kinds.json\")"),
            ("web/pages/server-settings-books.js", "fetch('/data/donate/income_kinds.json'"),
        ],
    },
    ParityPair {
        page: "Market (the shelf of real products)",
        native: &["src/gui/pages/real_products.rs"],
        web: &["web/pages/real-products.js"],
        data_file: "products/makers.json",
        reads: &[
            ("src/gui/pages/real_products.rs", "(data_dir, \"products/makers.json\")"),
            ("web/pages/real-products.js", "read('products/makers.json')"),
        ],
    },
    ParityPair {
        page: "Market, Votes, Watch and Music with nothing in them (what each is for, one example)",
        native: &["src/gui/widgets/empty_page.rs"],
        web: &["web/shared/empty-page.js"],
        data_file: "gui/empty_pages.json",
        reads: &[
            ("src/gui/widgets/empty_page.rs", "(data_dir, \"gui/empty_pages.json\""),
            ("web/shared/empty-page.js", "fetch('/data/gui/empty_pages.json')"),
        ],
    },
    ParityPair {
        page: "Votes (the votes that are ready to be opened)",
        native: &["src/gui/pages/votes_open.rs"],
        web: &["web/pages/votes-open.js"],
        data_file: "governance/first_votes.json",
        reads: &[
            ("src/gui/pages/votes_open.rs", "const FILE: &str = \"governance/first_votes.json\";"),
            ("web/pages/votes-open.js", "fetch('/data/governance/first_votes.json'"),
        ],
    },
    ParityPair {
        page: "Donate (its pictures, giving without money)",
        native: &["src/gui/donate_data.rs", "src/gui/mod.rs", "src/gui/pages/donate.rs"],
        web: &["web/pages/donate-app.js"],
        data_file: "donate/page.json",
        reads: &[
            ("src/gui/donate_data.rs", "(data_dir, \"donate/page.json\")"),
            ("src/engine/engine_boot.rs", "crate::gui::load_donate_page(&data_dir)"),
            ("web/pages/donate-app.js", "loadLists('/data/donate/page.json', "),
        ],
    },
    ParityPair {
        page: "Donate (ways to give money)",
        native: &["src/gui/donate_data.rs", "src/gui/mod.rs", "src/gui/pages/donate.rs"],
        web: &["web/pages/donate-app.js"],
        data_file: "donate/methods.json",
        reads: &[
            ("src/gui/donate_data.rs", "(data_dir, \"donate/methods.json\")"),
            ("src/engine/engine_boot.rs", "crate::gui::load_donate_methods(&data_dir)"),
            ("web/pages/donate-app.js", "loadList('/data/donate/methods.json', 'methods')"),
        ],
    },
    ParityPair {
        page: "Donate (what it costs each month)",
        native: &["src/gui/donate_data.rs", "src/gui/mod.rs", "src/gui/pages/giving.rs"],
        web: &["web/pages/donate-giving.js"],
        data_file: "donate/steps.json",
        reads: &[
            ("src/gui/donate_data.rs", "(data_dir, \"donate/steps.json\")"),
            ("src/engine/engine_boot.rs", "crate::gui::load_donate_giving(&data_dir)"),
            ("web/pages/donate-giving.js", "shipped('steps.json', words)"),
        ],
    },
    ParityPair {
        page: "Home plans (the houses)",
        native: &["src/gui/pages/home_plans.rs"],
        web: &["web/pages/home-app.js"],
        data_file: "homes/plans.json",
        reads: &[
            ("src/gui/pages/home_plans.rs", "(data_dir, \"homes/plans.json\""),
            ("web/pages/home-app.js", "fetch('/data/homes/plans.json')"),
        ],
    },
    ParityPair {
        page: "Donate (wishlist)",
        native: &["src/gui/donate_data.rs", "src/gui/mod.rs", "src/gui/pages/giving.rs"],
        web: &["web/pages/donate-giving.js"],
        data_file: "donate/wishlist.json",
        reads: &[
            ("src/gui/donate_data.rs", "(data_dir, \"donate/wishlist.json\")"),
            ("src/engine/engine_boot.rs", "crate::gui::load_donate_giving(&data_dir)"),
            ("web/pages/donate-giving.js", "shipped('wishlist.json', words)"),
            // A wish of several things names its list of parts (donate/parts/<id>.json) itself.
            ("src/gui/donate_data.rs", "(data_dir, &format!(\"donate/parts/{id}.json\"))"),
            ("web/pages/donate-giving.js", "shipped(`parts/${id}.json`, words)"),
        ],
    },
    ParityPair {
        page: "Donate (a server near you)",
        native: &["src/gui/donate_data.rs", "src/gui/mod.rs", "src/gui/pages/giving.rs"],
        web: &["web/pages/donate-giving.js"],
        data_file: "donate/servers.json",
        reads: &[
            ("src/gui/donate_data.rs", "(data_dir, \"donate/servers.json\")"),
            ("src/engine/engine_boot.rs", "crate::gui::load_donate_giving(&data_dir)"),
            ("web/pages/donate-giving.js", "shipped('servers.json', words)"),
        ],
    },
    ParityPair {
        page: "Donate (charities)",
        native: &["src/gui/donate_data.rs", "src/gui/mod.rs", "src/gui/pages/donate.rs"],
        web: &["web/pages/donate-app.js"],
        data_file: "donate/charities.json",
        reads: &[
            ("src/gui/donate_data.rs", "(data_dir, \"donate/charities.json\")"),
            ("src/engine/engine_boot.rs", "crate::gui::load_donate_charities(&data_dir)"),
            ("web/pages/donate-app.js", "loadList('/data/donate/charities.json', 'charities')"),
        ],
    },
    // Files (the Media page until 2026-10-19): the kinds of item (pictures, videos, models, files), their names and marks. Both
    // apps read data/files/kinds.json (2026-10-11, docs/design/files-showcase.md follow-up A6):
    // the desktop through kinds.rs, the web page by fetching it. Until then the web page carried
    // its own word list. Seen red 2026-10-11 in a scratch copy with the web page's fetch line taken
    // out (the mention in its KINDS_URL constant stayed): "Media (kinds): web/pages/media-app.js no
    // longer reads `media/kinds.json` (expected a line with `const res = await env.fetch(KINDS_URL);`)".
    ParityPair {
        page: "Files (kinds)",
        native: &["src/gui/pages/files/kinds.rs"],
        web: &["web/pages/files-app.js"],
        data_file: "files/kinds.json",
        reads: &[
            ("src/gui/pages/files/kinds.rs", "pub const KINDS_FILE: &str = \"files/kinds.json\";"),
            ("src/gui/pages/files/kinds.rs", "humanity_core::storage::data_dir().join(KINDS_FILE)"),
            ("web/pages/files-app.js", "const KINDS_URL = '/data/files/kinds.json';"),
            ("web/pages/files-app.js", "const res = await env.fetch(KINDS_URL);"),
        ],
    },
    ParityPair {
        page: "Donate (FAQ)",
        native: &["src/gui/donate_data.rs", "src/gui/mod.rs", "src/gui/pages/donate.rs"],
        web: &["web/pages/donate-app.js"],
        data_file: "donate/faq.json",
        reads: &[
            ("src/gui/donate_data.rs", "(data_dir, \"donate/faq.json\")"),
            ("src/engine/engine_boot.rs", "crate::gui::load_donate_faq(&data_dir)"),
            ("web/pages/donate-app.js", "loadList('/data/donate/faq.json', 'entries')"),
        ],
    },
    // Dev > Claude (2026-10-22): the app reads the checkout's journal, the website the copy it
    // serves; both show the newest three decisions from the one file, in the words of one strings
    // section. Seen red 2026-10-23 with the web page's journal fetch renamed: "Dev > Claude
    // (journal): web/pages/dev-claude.js no longer reads `coordination/orchestrator_state.json`
    // (expected a line with `settle(fetch(JOURNAL)`)".
    ParityPair {
        page: "Dev > Claude (journal)",
        native: &["src/gui/pages/dev_agents/mod.rs"],
        web: &["web/pages/dev-claude.js"],
        data_file: "coordination/orchestrator_state.json",
        reads: &[
            ("src/gui/pages/dev_agents/mod.rs", "read::read_text(&checkout.join(\"data\").join(JOURNAL))"),
            ("web/pages/dev-claude.js", "settle(fetch(JOURNAL)"),
        ],
    },
    ParityPair {
        page: "Dev > Claude (words)",
        native: &["src/gui/pages/dev_agents/mod.rs"],
        web: &["web/pages/dev-claude.js"],
        data_file: "i18n/en.json",
        reads: &[
            ("src/gui/pages/dev_agents/mod.rs", "std::fs::read_to_string(humanity_core::storage::data_dir().join(STRINGS))"),
            ("web/pages/dev-claude.js", "fetch('/data/i18n/en.json')"),
        ],
    },
    // Bugs (2026-10-24): the severity and category menus come from one list on both apps, the
    // list the relay also checks reports against (src/relay/bug_taxonomy.rs). The website used to
    // hand-write its menus and the relay kept a third list.
    ParityPair {
        page: "Bugs (taxonomy)",
        native: &["src/gui/loaders.rs"],
        web: &["web/pages/bugs-app.js"],
        data_file: "bugs/taxonomy.json",
        reads: &[
            ("src/gui/loaders.rs", "read_data_json::<File>(data_dir, \"bugs/taxonomy.json\")"),
            ("web/pages/bugs-app.js", "fetch('/data/bugs/taxonomy.json')"),
        ],
    },
    // The top menu (2026-11-03, docs/design/navigation.md rung 1): both apps' rows come from one
    // file. The desktop reads it in gui/navigation.rs and escape_menu.rs draws that; the website's
    // part is written into web/shared/shell.js by scripts/gen-navigation.js (a page builds its menu
    // before a fetch could answer), and shell.js draws that. What each row SHOWS is held to the
    // file by src/gui/navigation_tests.rs (the desktop's, drawn and clicked) and
    // scripts/tests/navigation-web.test.js (the website's, run whole, and its copy current); this
    // pair holds the reads in place. Seen red 2026-11-03 with escape_menu.rs reading the file itself
    // each frame (`navigation::load(...)`) instead of the menu read once: "The top menu:
    // src/gui/pages/escape_menu.rs no longer reads `gui/navigation.json` (expected a line with
    // `let menu = crate::gui::navigation::menu();`)".
    ParityPair {
        page: "The top menu",
        native: &["src/gui/navigation.rs"],
        web: &["scripts/gen-navigation.js", "web/shared/shell.js"],
        data_file: "gui/navigation.json",
        reads: &[
            ("src/gui/navigation.rs", "pub const FILE: &str = \"gui/navigation.json\";"),
            ("src/gui/navigation.rs", "humanity_core::embedded_data::load_text_or_embedded(data_dir, FILE, parse)"),
            ("src/gui/pages/escape_menu.rs", "let menu = crate::gui::navigation::menu();"),
            ("scripts/gen-navigation.js", "const NAV_PATH = path.join(ROOT, 'data', 'gui', 'navigation.json');"),
            ("web/shared/shell.js", "var NAV_SOURCE = 'data/gui/navigation.json';"),
            ("web/shared/shell.js", "return NAV_ROW.map(function (group) {"),
        ],
    },
    // How-to (2026-10-23, docs/design/how-to.md): the category tree, the planned list and the page's
    // own words, one file each for both apps. The how-tos themselves are read file by file (the
    // desktop walks data/how_to/<top>/, the website takes the paths from the index the build writes
    // from the same folders), and both check the same rules: src/how_to/check.rs and
    // web/shared/how-to-logic.js, held together by tests/fixtures/how_to/broken.json.
    ParityPair {
        page: "How-to (categories)",
        native: &["src/how_to/library.rs"],
        web: &["web/pages/how-to-app.js"],
        data_file: "how_to/categories.json",
        reads: &[
            ("src/how_to/library.rs", "in_language::<CategoriesFile>(data_dir, \"how_to/categories.json\")"),
            ("src/gui/pages/how_to.rs", "Library::load(&data_dir, Some(pages))"),
            ("web/pages/how-to-app.js", "getJson('/data/how_to/categories.json'),"),
        ],
    },
    ParityPair {
        page: "How-to (planned)",
        native: &["src/how_to/library.rs"],
        web: &["web/pages/how-to-app.js"],
        data_file: "how_to/planned.json",
        reads: &[
            ("src/how_to/library.rs", "in_language::<PlannedFile>(data_dir, \"how_to/planned.json\")"),
            ("web/pages/how-to-app.js", "getJson('/data/how_to/planned.json'),"),
        ],
    },
    ParityPair {
        page: "How-to (words)",
        native: &["src/gui/pages/how_to/words.rs"],
        web: &["web/pages/how-to-app.js"],
        data_file: "how_to/words.json",
        reads: &[
            ("src/gui/pages/how_to/words.rs", "humanity_core::embedded_data::read_data_or_embedded(&humanity_core::storage::data_dir(), \"how_to/words.json\")"),
            ("web/pages/how-to-app.js", "getJson('/data/how_to/words.json'),"),
        ],
    },
    // The Roadmap (2026-12-17, when the desktop got its Roadmap): one file for both apps,
    // written by scripts/roadmap-to-json.js from docs/ROADMAP.md. Seen red 2026-12-17 in a scratch
    // copy with the web page's fetch taken out: "Roadmap: web/pages/roadmap-app.js no longer reads".
    ParityPair {
        page: "Roadmap",
        native: &["src/gui/pages/roadmap.rs"],
        web: &["web/pages/roadmap-app.js"],
        data_file: "roadmap.json",
        reads: &[
            ("src/gui/pages/roadmap.rs", "KeptJson::new(\"roadmap.json\")"),
            ("web/pages/roadmap-app.js", "env.fetch('/data/roadmap.json'"),
        ],
    },
    // Rules (2026-12-17, when the desktop got its Rules page): one file for both apps. The website's
    // page is written from it by scripts/gen-rules-html.js (a rules page must read with JavaScript
    // off), so the script is the web side's reader; scripts/tests/rules-web.test.js holds the
    // written page to the file. Seen red 2026-12-17 in a scratch copy with the desktop's read
    // renamed: "Rules: src/gui/pages/rules.rs no longer reads".
    ParityPair {
        page: "Rules",
        native: &["src/gui/pages/rules.rs"],
        web: &["scripts/gen-rules-html.js"],
        data_file: "rules/page.json",
        reads: &[
            ("src/gui/pages/rules.rs", "KeptJson::new(\"rules/page.json\")"),
            ("scripts/gen-rules-html.js", "path.join(ROOT, 'data', 'rules', 'page.json')"),
        ],
    },
    // The Humanity page's cards (2026-12-17, when it became the Humanity row's hub on both apps).
    ParityPair {
        page: "Humanity (cards)",
        native: &["src/gui/pages/humanity.rs"],
        web: &["web/pages/humanity-app.js"],
        data_file: "humanity/cards.json",
        reads: &[
            ("src/gui/pages/humanity.rs", "KeptJson::new(\"humanity/cards.json\")"),
            ("web/pages/humanity-app.js", "env.fetch('/data/humanity/cards.json'"),
        ],
    },
];

fn read(rel: &str) -> String {
    fs::read_to_string(repo().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

/// A line that is only a comment, in Rust, JS or HTML: `//`, `///`, `//!`,
/// a `/*` opener, a ` * ` continuation, or `<!--`. A code line with a comment
/// after the code is NOT one, so a call followed by a note still counts.
fn is_comment_line(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with("//") || t.starts_with("/*") || t.starts_with('*') || t.starts_with("<!--")
}

/// Does `needle` appear in `file` on a line that is not only a comment?
fn has_call(file: &str, needle: &str) -> bool {
    read(file).lines().any(|l| !is_comment_line(l) && l.contains(needle))
}

/// Every parity page must reference its shared data file on BOTH sides.
#[test]
fn both_uis_read_the_same_data_file() {
    let mut failures = Vec::new();

    for pair in PARITY_PAIRS {
        let native_hit = pair.native.iter().any(|f| read(f).contains(pair.data_file));
        let web_hit = pair.web.iter().any(|f| read(f).contains(pair.data_file));

        if !native_hit {
            failures.push(format!(
                "{}: no native source mentions `{}`\n    looked in: {}",
                pair.page,
                pair.data_file,
                pair.native.join(", ")
            ));
        }
        if !web_hit {
            failures.push(format!(
                "{}: no web source mentions `{}`\n    looked in: {}",
                pair.page,
                pair.data_file,
                pair.web.join(", ")
            ));
        }
        for (file, call) in pair.reads {
            if !has_call(file, call) {
                failures.push(format!(
                    "{}: {} no longer reads `{}` (expected a line with `{}`)",
                    pair.page, file, pair.data_file, call
                ));
            }
        }
    }

    assert!(
        failures.is_empty(),
        "\n\nDual-UI data parity broken. Native and web must read the SAME data \
         file for these pages, or they silently drift into different products.\n\n{}\n\n\
         Fix by repointing the other side at the same file, or by updating \
         PARITY_PAIRS in tests/page_parity_lint.rs if the split is deliberate \
         (and say why in docs/PAGES.md).\n",
        failures.join("\n")
    );
}

/// The data files the pairs name must actually exist. Catches a rename that
/// updated both sides but not the file itself, which would otherwise leave both
/// clients agreeing on a path that 404s.
#[test]
fn parity_data_files_exist() {
    let mut missing = Vec::new();
    for pair in PARITY_PAIRS {
        let path = repo().join("data").join(pair.data_file);
        if !path.exists() {
            missing.push(format!("{}: data/{} does not exist", pair.page, pair.data_file));
        }
    }
    assert!(
        missing.is_empty(),
        "\n\nParity data file(s) missing:\n{}\n",
        missing.join("\n")
    );
}

/// The Accord has one reader on the website, the Library, as in the app. `/accord`
/// is an address to share that opens it there (2026-12-22). It was a page of its
/// own twice: over a relay endpoint, a second source that could drift, then over
/// the Library's own manifest, the same shelf drawn a second way.
#[test]
fn accord_address_opens_the_library() {
    let js = read("web/pages/accord-app.js");
    assert!(
        js.contains("location.replace('/library' + (location.hash || '#humanity-accord'))"),
        "\n\nweb/pages/accord-app.js must open the Library at the Humanity Accord, \
         or at the document its address names.\n"
    );
    assert!(
        !js.contains("fetch("),
        "\n\nweb/pages/accord-app.js reads documents again: the Library is the one reader.\n"
    );
    let manifest = read("data/library/index.json");
    assert!(
        manifest.contains("\"humanity_accord.md\""),
        "\n\ndata/library/index.json has no humanity_accord.md for /accord to open.\n"
    );
}

/// Every file the library manifest names must exist on disk with the EXACT
/// byte-for-byte name. Path::exists() is case-insensitive on Windows, so a
/// manifest entry differing only in case passes every dev-machine check and
/// 404s on the case-sensitive live server: exactly how the v0.1064 Library
/// shipped with a live 404 (ONBOARDING.md vs onboarding.md, two source docs
/// whose basenames collided only case-insensitively; found 2026-07-31).
#[test]
fn library_manifest_files_exist_case_exact() {
    let manifest = read("data/library/index.json");
    let dir = repo().join("data/library");
    let on_disk: std::collections::HashSet<String> = std::fs::read_dir(&dir)
        .expect("read data/library")
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();

    // Pull every "file": "..." value out of the manifest.
    let mut missing = Vec::new();
    let mut seen_lower = std::collections::HashMap::new();
    let mut from = 0usize;
    while let Some(i) = manifest[from..].find("\"file\":") {
        let start = from + i + 7;
        let rest = manifest[start..].trim_start();
        if let Some(stripped) = rest.strip_prefix('"') {
            if let Some(end) = stripped.find('"') {
                let name = &stripped[..end];
                if !on_disk.contains(name) {
                    missing.push(name.to_string());
                }
                if let Some(prev) = seen_lower.insert(name.to_lowercase(), name.to_string()) {
                    if prev != name {
                        missing.push(format!(
                            "case-collision: {prev} vs {name} (same file on Windows)"
                        ));
                    }
                }
            }
        }
        from = start;
    }

    assert!(
        missing.is_empty(),
        "\n\ndata/library/index.json names files that do not exist CASE-EXACTLY on \
         disk (they will 404 on the live Linux server even though Windows finds \
         them):\n  {}\n\nRe-run `node scripts/build-library.js` (its collision check \
         is case-insensitive as of 2026-07-31) or fix the manifest.\n",
        missing.join("\n  ")
    );
}

/// The retired files must stay retired. They were merged into
/// data/external/catalog.json on 2026-07-30; if one reappears, the three-way
/// split is back and the pages will drift again.
#[test]
fn retired_catalogs_are_not_resurrected() {
    let retired = [
        "data/resources.json",
        "data/resources/catalog.json",
        "data/tools/catalog.json",
    ];
    let mut back = Vec::new();
    for r in retired {
        if repo().join(r).exists() {
            back.push(r);
        }
    }
    assert!(
        back.is_empty(),
        "\n\nThese catalogs were merged into data/external/catalog.json and must \
         not come back as separate sources:\n  {}\n\nAdd entries to \
         data/external/catalog.json instead.\n",
        back.join("\n  ")
    );
}
