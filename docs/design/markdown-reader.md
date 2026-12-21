# The markdown reader: drawing documents in the app and on the website

**Status (2026-12-11):** built. The native reader is `src/gui/widgets/markdown.rs` (about 900
lines): joined paragraphs, tables, block quotes and ordered lists since v0.1305 and 2026-09-27,
clickable links and the Contents anchors since the Library's reader rounds, HTML comments stripped
since 2026-09-15, define mode since v0.989. Its web twin is `web/shared/markdown.js`
(`window.hosMarkdown`). Neither is a full CommonMark parser, by design (section 6).
**Code:** `src/gui/widgets/markdown.rs`, `web/shared/markdown.js`. **Data:** `data/library/*.md`
(the curated copy of `docs/accord/`), release notes, `data/library/index.json`. **Related:**
[library-catalog.md](library-catalog.md) (the Library page), [humanity-page.md](humanity-page.md)
(the Accord viewer), [app-bottom-strip.md](app-bottom-strip.md), [words-i18n.md](words-i18n.md)
(the glossary behind define mode).

## 1. What it is for

The app ships documents written in markdown: the Library (the Humanity Accord, guides, the US
Constitution, the privacy notice) and the release notes. Both apps must draw the SAME files from
`data/library/` the same way, so a link written in one resolves in the other. The reader turns a
markdown string into themed egui widgets on the desktop and into HTML on the website, with just
enough of the format to read a document cleanly.

## 2. How it works

### 2.1 Native calls

| Function | What it adds | Used by |
|---|---|---|
| `render_markdown(ui, theme, md)` | plain reading | `pages/humanity.rs` (the Accord viewer window), `gui/bottom_strip.rs` (the warning's "more" window showing a Library document), `gui/bottom_strip/update_offer.rs` (What's new: a release's notes) |
| `render_markdown_linked(ui, theme, md, &mut link)` | inline links clickable; a click stores the target | the snapshot test's sample |
| `render_markdown_linked_scrolled(.., scroll_to)` | as above, and scrolls the heading with that slug into view this frame | `pages/library.rs` (the document pane) |
| `render_markdown_defining(ui, theme, md, &mut clicked)` | define mode: every prose word clickable, words the glossary knows underlined in the accent | `pages/library.rs` while its Define toggle is on |
| `headings(md)` | every `#`, `##`, `###` heading with level, text, slug and source line | `pages/library.rs` (the Contents outline and which section a search hit is in) |
| `heading_slug`, `strip_md`, `strip_links`, `strip_html_comments` | the shared grammar | the functions above; the Library |

The How-to page and the help panel do not use it: how-tos are structured data drawn by
`pages/how_to/`, and help topics are paragraphs whose inline HTML `widgets/help_modal.rs` strips
(`strip_html`).

### 2.2 The walk

`render_markdown_impl` walks the document once, line by line:

1. HTML comments (`<!-- ... -->`, several lines included) are removed first: Library documents
   carry machine markers such as `quote-ok` that must never reach a reader.
2. Paragraph lines are BUFFERED and joined with spaces, ended only by a blank line or a block
   element (every shipped Library document hard-wraps, so one label per source line read as ragged
   fragments before v0.1305).
3. A list item (`- `, `* `, or `1. ` / `1) `) opens an item; an indented line that is not itself an
   item continues it. Bullets draw a middle dot (U+00B7) in the accent; an ordered item keeps its
   own written number, drawn as `3.`.
4. A run of `>` lines is one block quote: joined, italic, muted, behind an accent bar.
5. A fenced block (```` ``` ```` or `~~~`) is verbatim, monospace, in a card; a `# comment` inside
   it is never a heading.
6. A line of only dashes (`---`) is a separator.
7. A pipe row followed by a separator row (`|---|:--:|`) opens a table running to the first blank
   or pipe-less line: a striped `egui::Grid`, the pane's width split evenly between columns, each
   cell wrapping in its share.
8. `# `, `## `, `### ` are headings at the title, heading and body sizes (the third in the accent).
   Each gets a slug by GitHub's grammar (lower case, each run of other characters one hyphen) with
   GitHub's duplicate rule (`section-1`, `section-1-1`, `section-1-2`), the same running counter
   `headings()` uses, so the Contents outline and the drawn anchors always agree.

Inline: `**`, `*` and backticks are deleted, not styled (the app's font has no bold face, and
deleting means a bold span split across lines never shows stray asterisks); a link written as square brackets then parentheses (`[text]` then `(target)`)
becomes its text, or in the linked modes a clickable underlined label in the accent within
paragraphs and list items. Body text is `font_size_small` in `text_secondary`.

### 2.3 Links in the Library

The Library resolves a clicked target itself (`pages/library.rs`, "Follow a cross-reference"):
`/library#<slug>` opens a document, `/library#<slug>/<heading-slug>` opens it at a section, the
reserved `/library#what-there-is-to-learn` and `/library#dictionary` open those views, and the catalog's
places (`things`, `things/<list>`, `thing/<list>/<id>`) open the catalog. The website uses the same
grammar, so one link form works in both. An external `http` link is not opened from the reader.

**Where the Library opens (2026-12-20).** The operator: "Can we have the library default to the
overview instead of https://united-humanity.us/library#silverdale-wa", and "it's the word from this
page https://united-humanity.us/library#overview". With nothing named (a plain `/library`, or a
name no longer in the catalog) both apps open the document `data/library/catalog.json` names as
its `default`, carried into `index.json`: `overview`, "HumanityOS on One Page"
(`docs/OVERVIEW.md`). The first document opens only when the default names none, and
`scripts/build-library.js` refuses to build a catalog whose default names no document. Code:
`library.rs` `default_view` and `library-app.js` `openDefault`. The website's address then reads
`/library#overview`, replacing the visit's entry, so one Back still leaves the Library. In the
app the visit is one step too: the default is chosen the first time anything asks, so the
history no longer records the bare page as an extra step.

**A view's place is never a document's slug.** "What there is to learn" (the syllabus) lives at
`/library#what-there-is-to-learn`, the words a person sees on it. Its place was `curriculum`
until 2026-12-20, which hid the Accord's own "Curriculum: How Humans Learn" (`curriculum.md`); for
a day it was `overview`, which hid "HumanityOS on One Page". Each app's tests open every
catalogued document by its own slug, so a view can no longer hide one. What there is to learn and
the Dictionary are steps of the history like a document. Before this, on the website, the first
replaced the entry you were on and the second left the address alone, so Back skipped what you
had been reading. Proof: `src/gui/pages/library_tests.rs`,
`scripts/tests/library-default-web.test.js`. Checked against the code 2026-12-20 (both apps'
default document, their places, Back and Forward).

### 2.4 The web twin

`web/shared/markdown.js` exposes `window.hosMarkdown` with `render`, `escapeHtml`,
`inlineMarkdown`, `headings`, `headingSlug` and `stripInline`. Callers: the Library
(`web/pages/library-app.js`), the Accord browser (`accord-app.js`), the privacy page
(`privacy-app.js`) and the Files viewer's markdown mode (`files-folder.js`). It produces real HTML:
`<strong>`, `<em>`, `<code>`, links that open in a new tab, `<h1>` to `<h6>` with ids, `<ul>`,
`<ol>`, `<blockquote>`, `<pre><code>`, and tables inside `.md-table-wrap`. Its `headingSlug` and
`dedupeSlug` must match the native functions; an underscore inside a word never opens emphasis
(the GFM rule, which the native reader meets by never treating `_` as emphasis at all).

## 3. Data and modding

The reader has no data of its own: it draws whatever markdown it is given. A document author can
rely on: `#` to `###` headings, paragraphs (wrap freely), `-` / `*` / numbered lists, `>` quotes,
fenced code, `---`, GFM pipe tables, `**bold**`, `*italic*`, `` `code` ``, a link written as square brackets then parentheses (`[text]` then `(target)`) and
`<!-- comments -->`. Library documents are edited in `docs/accord/` and copied into
`data/library/` by `node scripts/build-library.js` (CLAUDE.md, "Same rule for the in-app Library");
the desktop reads them at start.

## 4. Interfaces

- Native callers pass `&Theme` and an `&mut Option<String>` for a clicked link or word; the caller
  decides what a click means (the reader never navigates by itself).
- `define mode` reads the glossary through `crate::gui::glossary::glossary().lookup_word`.
- `Heading { level, text, slug, line }` is the outline's type.

## 5. Rules that must stay true

- The two readers derive the same anchors: `heading_slug` and `dedupe_slug` in Rust,
  `headingSlug` and `dedupeSlug` in JS. Tests in `markdown.rs`:
  `heading_slugs_follow_the_github_grammar`, `repeated_heading_names_get_distinct_anchors`, and
  `the_shipped_constitution_has_unique_anchors_for_every_section` (reads the real document and
  fails if it cannot).
- A shell comment inside a fence is not a heading (`a_shell_comment_inside_a_fence_is_not_a_heading`).
- A table separator is never a bare rule (`a_separator_row_is_a_table_and_a_horizontal_rule_is_not`).
- An underscored link target survives (`an_underscored_link_target_survives_and_only_the_text_is_kept`).
- An HTML comment never reaches the reader, on both sides (`an_html_comment_never_reaches_the_reader`
  native; the web side in `markdown.js`).
- The web reader is run over every shipped document by `node scripts/check-library-render.js` (in
  `just preflight`), which looks at the rendered result, not the source.

## 6. Limits and known gaps

What it does NOT support, on the desktop (the website differs where noted):

- **`####` and deeper headings** draw as paragraph text with the hashes showing; the website draws
  `<h4>` to `<h6>`. Setext headings (a line underlined with `===`) are not headings on either side.
- **Bold, italic and code are not styled natively:** the markers are removed and the text is
  plain (the website styles them). Underscore emphasis (`_x_`, `__x__`) is left as written natively.
- **Nested lists flatten:** an indented `- ` line starts a new top-level item.
- **Images** (an exclamation mark, then `[alt]`, then `(src)`) are not drawn on either side: the reader shows `!alt` natively and an
  exclamation mark before a link on the website.
- **Links** are clickable only in paragraphs and list items; in headings, table cells and quotes
  they are reduced to their text. External links are not opened natively.
- **No task-list checkboxes** (`- [ ]` shows as written), no strikethrough, no footnotes, no hard
  line breaks (two trailing spaces), no inline HTML beyond stripped comments, no table column
  alignment, no syntax highlighting.
- **Web security caveat** (written in `markdown.js`'s own header): a link's target goes into
  `href` with no scheme allowlist, so `javascript:` or an embedded quote could inject script. Safe
  only for repo-committed documents; never render user-submitted markdown with it until that is
  fixed.
- The two readers differ in more than looks: the website pairs `**` markers while the desktop
  deletes them, which is why only the website ever showed stray asterisks (see the test
  `a_wrapped_paragraph_joins_into_one_flowing_block`).

## 7. What is next

No written plan names the markdown reader. Suggestions, not plans: give the web renderer a
scheme allowlist before any user-written markdown reaches it; draw `####` natively since the web
already does; consider bold through the theme's `text_strong` colour, the house's substitute for a
bold face (theme.rs `text_strong`).

## 8. Where to look

- `src/gui/widgets/markdown.rs`: the reader, its grammar functions and its tests.
- `web/shared/markdown.js`: the web twin.
- `src/gui/pages/library.rs`: the main caller (Contents outline, define mode, link following).
- `src/gui/pages/humanity.rs`, `src/gui/bottom_strip.rs`, `src/gui/bottom_strip/update_offer.rs`.
- `scripts/check-library-render.js`: the web reader over every shipped document.
- `data/library/`, `docs/accord/`, `scripts/build-library.js`.
