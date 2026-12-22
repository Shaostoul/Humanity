// ── files-edit.js ─────────────────────────────────────────────────────────
// An item's Edit form on the website, and the licence picker that Add to Files
// shares with it (Media round 5, lane 2A, 2026-10-12; docs/design/
// media-round-5-plan.md 3.4, 3.9, 3.10, with the orchestrator's decision 1 in
// section 9 and the operator's answers in section 10). The desktop app's
// Edit window is the original (src/gui/pages/files/edit.rs); this form copies
// its fields, rules and words:
//
// - the title, the description, the category (its description under it), the
//   content labels;
// - who can see it, under Add to Files's rules and words (a file already public
//   where it was shared stays public; a members-only Files page makes
//   everything members only);
// - the licence, with the server's own line for it and a link to its deed, and
//   "Offer this for the game" only with a licence the server marks `game`
//   (CC0 and CC BY 4.0). The facts are stated plainly before Save: a Creative
//   Commons licence cannot be taken back for copies already taken
//   (`cc_warning`), and on a members-only item any Creative Commons licence
//   lets every member who receives it republish it publicly
//   (`cc_members_warning`). An admin editing someone else's item sees the
//   licence and the tick but cannot change them: "Only Ann can change these."
//   (a licence is the rights holder's grant);
// - the hosting paragraph ("Your uploads stay yours."), as the server words it;
// - the files, each with its type's badge before its name (2026-10-17,
//   `fileBadge`, which files-item.js and files-app.js draw with too): Remove
//   on every file and the cover (the uploader and admins), the item's main
//   file included while it has another (BUG-250, 2026-11-06; the operator: "We
//   need to be able to remove all files and add new ones"): the relay makes the
//   next file the main one, and the question names it first; the only file has
//   no Remove and says why (`onlyFileWords`). For the uploader, "Add a file"
//   and "Cover picture". A picked
//   file is the same resumable upload as Add to Files's, listed under Uploads
//   in progress, and added to this item when it is up instead of published
//   (files-app.js `startAttach`, files-upload.js `attachUpload`). Files
//   dragged from the computer onto the page while the form is open go the same
//   way (`addFiles`, 2026-10-17); under an admin's Edit of someone else's item,
//   "Only Ann can add files to this item." stands where Add a file would be.
//   Every row, the item's own file included, has "Rename" (2026-10-17, the
//   operator: "Can we allow renaming of files in the edit window?"): the row
//   becomes a box holding the name without its ending, the ending after it,
//   fixed, then "Save name" and "Cancel" (Enter saves too), one row at a time
//   (POST /api/files/item-files/rename, signed over `media_file_rename:<id>:<file>:
//   <BLAKE3 hex of the name exactly as sent>`; the relay keeps the ending). For
//   the uploader, a picture already on the item has "Use as cover" (POST
//   /api/files/item-files/cover, `media_file_cover:<id>:<file>`; the operator: "I
//   uploaded a png with the blend and STL files but, I can't seem to assign it
//   as the preview photo"), never on the item's own file or the cover there now.
//   The desktop's files/edit.rs draw_files is the original, words and all.
//
// The form is in three parts in the chat sidebar's colours, darker (2026-10-17,
// `tintSection`, /shared/tint-section.css; the desktop's Edit window): "About
// it" (red: the title, the category and its description, the description, the
// content labels), "Who can see it" (green: who sees it, the licence and its
// words, the hosting paragraph) and "Files" (blue). Save and Cancel stay under
// them. Add to Files (files-app.js) uses the same three, its files first.
//
// IN PLACE SINCE 2026-10-19 (the desktop's files/edit.rs draw_in_place): the
// form takes the place of the item's details in the right pane, headed
// "Editing "<title>"", the pane edged in the nav bar's moving colours
// (files-item.js editMode), Save and Cancel in a foot that stays in view while
// the parts scroll above it. Cancel with nothing changed goes straight back;
// with changes it asks first (`changed`: what Save would send differs from the
// item, or a file's new name is typed and not saved; files-item.js cancelEdit).
//
// Save sends the edit (POST /api/files/edit, every field) signed over
// `media_edit:<id>:<BLAKE3 hex of the edit member's JSON text exactly as sent>`:
// the text is made ONCE (`editText`), those exact bytes are hashed, and those
// exact bytes are put in the body (`editBody`), never serialised again. The
// visibility goes by its own signed route when it changed. Every word about a
// licence comes from the server's answer (data/files/licences.json on the
// relay), never from a copy here; everything the server sends goes in with
// textContent.
//
// A classic script in the browser (loaded before files-item.js and
// files-app.js; it needs /shared/blake3.js and /shared/file-risk.js), a CommonJS module under Node,
// where scripts/tests/files-web-item.test.js runs it.
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  // BLAKE3 in plain JavaScript (/shared/blake3.js): the edit's purpose names the hash of its text.
  const B3 = typeof module === 'object' && module && module.exports ? require('../shared/blake3.js') : root.HosBlake3;
  // What kind of file a file is (/shared/file-risk.js, 2026-10-17): under Node its module; in the
  // browser the page's HosFileRisk, looked up when a badge is drawn.
  const FR_MODULE = typeof module === 'object' && module && module.exports ? require('../shared/file-risk.js') : null;
  const fileRisk = () => FR_MODULE || root.HosFileRisk || null;

  // Words by key from data/i18n/en.json (files.edit.*): the page's i18n (/shared/i18n.js) when it
  // has it, else English (window.HOS_I18N_EN, or under Node en.json itself), as files-places.js.
  const NODE = typeof module === 'object' && module && module.exports;
  function english() {
    if (root.HOS_I18N_EN) return root.HOS_I18N_EN;
    if (!NODE) return null;
    try {
      return require('../../data/i18n/en.json');
    } catch (e) {
      return null;
    }
  }
  /** A key's words, its {{name}}s filled. The page's other scripts read theirs through it too. */
  function words(key, vars) {
    if (root.i18n && typeof root.i18n.t === 'function') {
      const v = root.i18n.t(key, vars);
      if (v && v !== key) return v;
    }
    let cur = english();
    for (const part of String(key).split('.')) cur = cur && typeof cur === 'object' ? cur[part] : undefined;
    if (typeof cur !== 'string') return key;
    return cur.replace(/\{\{(\w+)\}\}/g, (m, name) => (vars && vars[name] !== undefined ? String(vars[name]) : m));
  }

  /** A count's words: `key`.one when `n` is 1, `key`.other otherwise, its {{n}} filled (`vars.n` when a page shows the number its own way). */
  function wordsN(key, n, vars) {
    return words(key + (n === 1 ? '.one' : '.other'), Object.assign({ n }, vars));
  }

  const WORDS = Object.freeze({
    get save() { return words('common.save'); },
    get saving() { return words('files.edit.saving'); },
    get cancel() { return words('common.cancel'); },
    get addFile() { return words('files.edit.add_file'); },
    get coverPicture() { return words('files.edit.cover_picture'); },
    get replaceCover() { return words('files.edit.replace_cover'); },
    get remove() { return words('files.edit.remove'); },
    get removeTip() { return words('files.edit.remove_hint'); },
    get uploadsHint() { return words('files.edit.uploads_note'); },
    get labelsLegend() { return words('files.add.labels_line'); },
    get noHash() { return words('files.web.no_hash_edit'); },
    // The three parts of Edit and of Add to Files (the desktop's files/edit.rs ABOUT_IT,
    // WHO_CAN_SEE_IT and FILES), each in one of the chat sidebar's colours, darker.
    get aboutIt() { return words('files.edit.about_it'); },
    get whoCanSeeIt() { return words('files.edit.who_can_see_it'); },
    get files() { return words('files.edit.files'); },
    // A file row's buttons and what the page says once they are answered (2026-10-17; the
    // desktop's files/edit.rs RENAME, RENAME_TIP, SAVE_NAME, USE_AS_COVER, USE_AS_COVER_TIP and
    // media/item_view.rs FILE_RENAMED, COVER_CHOSEN).
    get rename() { return words('files.edit.rename'); },
    get renameTip() { return words('files.edit.rename_hint'); },
    get saveName() { return words('files.edit.save_name'); },
    get useAsCover() { return words('files.edit.use_as_cover'); },
    get useAsCoverTip() { return words('files.edit.use_as_cover_hint'); },
    get renamed() { return words('files.item_view.renamed'); },
    get coverChosen() { return words('files.item_view.cover_chosen'); },
    get noHashName() { return words('files.web.no_hash_name'); },
    // In place of the details (2026-10-19; the desktop's files/edit.rs CANCEL_TIP).
    get cancelTip() { return words('files.web.cancel_edit_hint'); },
  });

  /** The words over the form (the desktop's files/edit.rs editing_words). */
  function editingWords(title) {
    return words('files.edit.editing', { title });
  }

  // ── A file's type, always, just before its name (2026-10-17) ──
  // The operator: "highlight the file type so people ALWAYS know what file type they're looking
  // at ... protect people inexperienced with technology and possibly illiterate people." The badge
  // is HosFileRisk.badgeHtml's shape (/shared/file-risk.js; styled by /shared/file-badge.css; the
  // desktop app's gui/widgets/file_badge.rs), built here with createElement and textContent, as
  // everything on the Files page is: a drawing, the type's word and the file's ending, coloured by
  // how careful to be. Before the list of kinds is in it is a plain grey "File"; fillFileBadges
  // draws each one again once it is.

  const SVG_NS = 'http://www.w3.org/2000/svg';

  /**
   * A badge's drawing as SVG elements (createElementNS), from HosFileRisk.iconSvg: its own markup of
   * numbers and fixed words, read tag by tag, never handed to an HTML parser. Null without SVG.
   */
  function badgeIcon(doc, FR, icon) {
    if (!doc || typeof doc.createElementNS !== 'function' || !FR || typeof FR.iconSvg !== 'function') return null;
    let svg = null;
    for (const m of String(FR.iconSvg(icon, 16)).matchAll(/<(svg|rect|line|circle|polygon|polyline)\b([^>]*?)\/?>/g)) {
      const el = doc.createElementNS(SVG_NS, m[1]);
      for (const a of m[2].matchAll(/([\w:-]+)="([^"]*)"/g)) el.setAttribute(a[1], a[2]);
      if (svg) svg.appendChild(el);
      else if (m[1] === 'svg') svg = el;
      else return null;
    }
    return svg;
  }

  /**
   * The badge of a file named `name` (plain text; `head` its first bytes, or null): a span of class
   * `file-badge level-<view|care|danger|unknown>` (and `disguised` for a file named like one kind
   * over the bytes of another), carrying `data-file-badge` (its name) and `data-file-type`, holding
   * its drawing, the type's word (`file-badge-label`) and the file's ending (`file-badge-ending`).
   */
  function fileBadge(h, doc, name, head) {
    const FR = fileRisk();
    const shown = String(name == null ? '' : name);
    const t = FR && typeof FR.fileType === 'function'
      ? FR.fileType(shown, head || null)
      : { id: 'unknown', label: words('files.item_view.file'), icon: 'unknown', level: 'unknown', ending: '', disguised: false };
    const level = ['view', 'care', 'danger', 'unknown'].includes(t.level) ? t.level : 'unknown';
    return h('span', {
      className: 'file-badge level-' + level + (t.disguised ? ' disguised' : ''),
      dataset: { fileBadge: shown, fileType: t.id },
      title: t.disguised ? words('files.web.disguised_type', { type: t.label }) : t.label,
    }, [
      badgeIcon(doc, FR, t.icon),
      h('span', { className: 'file-badge-label', text: t.label }),
      t.ending ? h('span', { className: 'file-badge-ending', text: t.ending }) : null,
    ]);
  }

  /** Draw every badge under `root` again, from the list of kinds (a badge drawn before it came in). */
  function fillFileBadges(h, doc, root) {
    if (!root || typeof root.querySelectorAll !== 'function') return;
    for (const old of Array.from(root.querySelectorAll('[data-file-badge]'))) {
      const parent = old.parentNode;
      if (!parent) continue;
      parent.insertBefore(fileBadge(h, doc, old.dataset.fileBadge), old);
      old.remove();
    }
  }

  /** Is the list of kinds in (so a badge drawn now is its type, not the grey "File")? */
  function fileTypesKnown() {
    const FR = fileRisk();
    return !!(FR && typeof FR.ready === 'function' && FR.ready());
  }

  /** Ask for the list of kinds (`fetchFn`: the page's fetch); resolves true once it is in. */
  function loadFileTypes(fetchFn) {
    const FR = fileRisk();
    if (!FR || typeof FR.load !== 'function') return Promise.resolve(false);
    return Promise.resolve(FR.load(fetchFn)).then(() => fileTypesKnown(), () => false);
  }

  /**
   * One part of a window in one of the chat sidebar's colours, darker (/shared/tint-section.css;
   * the desktop's gui/widgets/tint_section.rs): `tint` red, green or blue, its `title` on top, then
   * `kids`.
   */
  function tintSection(h, tint, title, kids) {
    return h('div', { className: 'tint-section tint-' + tint, dataset: { tint } },
      [h('div', { className: 'tint-section-title', text: title })].concat(kids || []));
  }
  // The picture types a cover can be (the relay: "A cover must be a picture: PNG, JPEG, GIF or WebP.").
  const COVER_ACCEPT = 'image/png,image/jpeg,image/gif,image/webp';

  /** "Only Ann can change these." (decision 1: only the rights holder changes a licence). */
  function ownerOnlyWords(name) {
    return words('files.edit.only_owner', { name });
  }
  /** Under an admin's Edit of someone else's item, where Add a file would be (2026-10-17; the desktop's files/edit.rs words). */
  function addFilesOwnerOnlyWords(name) {
    return words('files.web.only_owner_adds', { name });
  }
  /** What a file's Remove asks first. */
  function removeFileWords(name) {
    return words('files.edit.remove_question', { name });
  }
  /**
   * What the main file's Remove asks first (BUG-250): `next` becomes the main file; the file goes
   * back where it was shared when `kept` (an item made from a chat or Shared files upload), else it
   * is deleted. The desktop's item_view.rs remove_question.
   */
  function removeMainWords(name, next, kept) {
    return words(kept ? 'files.edit.remove_main_question_kept' : 'files.edit.remove_main_question', { name, next });
  }
  /**
   * Added to that question on an item the server keeps (A7): a next file added after the keep ends
   * it (the relay's detach_media_file), which the page cannot see, so it is said as an if.
   */
  function keptNoteWords(next) {
    return words('files.edit.remove_main_kept_note', { next });
  }
  /** The main file's Remove, on hover. */
  function removeMainTip() {
    return words('files.edit.remove_main_hint');
  }
  /** The item's main file's row: "name, main file, size". */
  function mainFileWords(name, size) {
    return words('files.edit.main_file_line', { name, size });
  }
  /** Under the item's only file, which has no Remove: why it stays. */
  function onlyFileWords(name) {
    return words('files.edit.only_file', { name });
  }

  // ── Renaming a file (2026-10-17) ──
  /** ASCII letters to lower case and nothing else (Rust's to_ascii_lowercase): the length never changes. */
  const asciiLower = (s) => String(s).replace(/[A-Z]/g, (ch) => ch.toLowerCase());
  /**
   * A stored file's ending, as the relay keeps it on a rename (storage/media_files.rs
   * `shown_name_for`; the desktop's files/edit.rs `stored_ending`): "tar.gz" for a tarball, else its
   * last, lower case; '' when it has none.
   */
  function storedEnding(stored) {
    const lower = asciiLower(stored == null ? '' : stored);
    if (lower.endsWith('.tar.gz')) return 'tar.gz';
    const dot = lower.lastIndexOf('.');
    return dot >= 0 ? lower.slice(dot + 1) : '';
  }
  /** `name` without its `ending`, for the rename box (the ending is shown after it, fixed; the desktop's `stem_of`). */
  function stemOf(name, ending) {
    const n = String(name == null ? '' : name);
    return ending && asciiLower(n).endsWith('.' + ending) ? n.slice(0, n.length - ending.length - 1) : n;
  }
  /** What Save name sends: the box's text, trimmed, with "." and the ending put back. */
  function nameWithEnding(typed, ending) {
    const t = String(typed == null ? '' : typed).trim();
    return ending ? t + '.' + ending : t;
  }
  /** `media_file_rename:<id>:<file>:<BLAKE3 hex of the name's UTF-8 bytes, exactly as sent>` (relay media_edit.rs). */
  function renamePurpose(id, file, name) {
    if (!B3) throw new Error(WORDS.noHashName);
    return 'media_file_rename:' + id + ':' + file + ':' + B3.toHex(B3.hash(new TextEncoder().encode(name)));
  }
  /** `media_file_cover:<id>:<file>` (relay media_edit.rs). */
  function coverPurpose(id, file) {
    return 'media_file_cover:' + id + ':' + file;
  }

  /**
   * The edit's text, made once: every field, keys in name order (as the relay's own fixture writes
   * them). Whatever is hashed is exactly this text, and it is sent as it is.
   */
  function editText(fields) {
    const f = fields || {};
    return JSON.stringify({
      category_id: Number(f.category_id) || 0,
      description: String(f.description == null ? '' : f.description),
      labels: (Array.isArray(f.labels) ? f.labels : []).map(String),
      licence: String(f.licence || ''),
      project_use: !!f.project_use,
      title: String(f.title == null ? '' : f.title),
    });
  }

  /** `media_edit:<id>:<BLAKE3 hex of the edit text's UTF-8 bytes>`. */
  function editPurpose(id, text) {
    if (!B3) throw new Error(WORDS.noHash);
    return 'media_edit:' + id + ':' + B3.toHex(B3.hash(new TextEncoder().encode(text)));
  }

  /**
   * The request's body, as text: the signature, the item, its file (W5), then the edit text exactly
   * as it was hashed. Built by joining text, so the edit's bytes are never written a second time.
   */
  function editBody(auth, id, filename, text) {
    const head = JSON.stringify({ key: auth.key, timestamp: auth.timestamp, sig: auth.sig, id, filename });
    return head.slice(0, -1) + ',"edit":' + text + '}';
  }

  /** The licence the server offers with id `id`, or null. */
  function offeredLicence(licences, id) {
    const offered = licences && Array.isArray(licences.offered) ? licences.offered : [];
    return offered.find((l) => l && l.id === id) || null;
  }

  /**
   * The licence picker, shared by Add to Files and Edit. `o`: `licences` (the server's answer),
   * `choice` ({licence, project_use}, changed in place as the person picks), `members()` (whether
   * the item is or will be members only), `was` (the licence the item has now, so leaving a Creative
   * Commons licence states the fact too), `ownerOnly` (the uploader's name when an admin edits
   * someone else's item: shown, never changed) and `id` (the element's id). Returns {el, refresh}.
   */
  function licenceChoice(h, o) {
    const L = o.licences || {};
    const choice = o.choice;
    if (!choice.licence) choice.licence = L.default || 'all_rights_reserved';
    const offered = Array.isArray(L.offered) ? L.offered.filter((l) => l && typeof l.id === 'string') : [];
    // A server that sends no licences (one from before round 5): nothing to pick, and the relay's default goes.
    if (!offered.length && !o.ownerOnly) return { el: null, refresh: () => {} };
    // A licence the item carries that this server no longer offers is named by its id.
    const listed = offeredLicence(L, choice.licence) ? offered : offered.concat([{ id: choice.licence, name: choice.licence, line: '' }]);
    const nameOf = (id) => { const l = listed.find((x) => x.id === id); return (l && l.name) || id; };
    const more = h('div', { className: 'files-licence-more' });
    let control;
    if (o.ownerOnly) {
      control = h('span', { className: 'files-licence-name', dataset: { licenceName: '' }, text: nameOf(choice.licence) });
    } else {
      control = h('select', { className: 'hos-text files-select', dataset: { licence: '' }, attrs: { 'aria-label': words('files.edit.licence') } },
        listed.map((l) => h('option', {
          value: l.id, text: l.name || l.id, selected: l.id === choice.licence,
          title: (l.official_name ? l.official_name + '. ' : '') + (l.line || ''),
        })));
      control.addEventListener('change', () => { choice.licence = control.value; draw(); });
    }
    const el = h('div', { className: 'files-field files-licence', id: o.id || undefined }, [
      h('label', { className: 'files-licence-row' }, [words('files.edit.licence') + ' ', control]),
      more,
    ]);
    function draw() {
      more.replaceChildren();
      const l = offeredLicence(L, choice.licence);
      if (l && l.line) more.appendChild(h('p', { className: 'files-hint', dataset: { licenceLine: '' }, text: l.line }));
      // Only a deed on https:// is linked; its words are the licence's name, as text.
      if (l && typeof l.url === 'string' && /^https:\/\//.test(l.url)) {
        more.appendChild(h('a', { href: l.url, target: '_blank', rel: 'noopener noreferrer', className: 'files-licence-deed', text: words('files.edit.read_in_full', { name: l.name || l.id }) }));
      }
      // The game tick: only with a licence the server marks `game`; any other turns it off.
      const game = !!(l && l.game);
      if (!game) choice.project_use = false;
      const offer = (L.game_offer && typeof L.game_offer === 'object') ? L.game_offer : {};
      if (game && offer.label) {
        const tick = h('input', { type: 'checkbox', className: 'hos-check', dataset: { gameOffer: '' }, checked: !!choice.project_use, disabled: !!o.ownerOnly });
        tick.addEventListener('change', () => { if (!o.ownerOnly) choice.project_use = !!tick.checked; });
        more.appendChild(h('label', { className: 'files-check', title: offer.line || '' }, [tick, ' ' + offer.label]));
      }
      if (o.ownerOnly) {
        more.appendChild(h('p', { className: 'files-hint', dataset: { ownerOnly: '' }, text: ownerOnlyWords(o.ownerOnly) }));
        return;
      }
      // The facts, stated plainly before Save (the operator's answer of 2026-10-12).
      const cc = !!(l && l.cc);
      const was = o.was ? offeredLicence(L, o.was) : null;
      const leaving = !!(was && was.cc && o.was !== choice.licence);
      if ((cc || leaving) && L.cc_warning) more.appendChild(h('p', { className: 'files-warn files-cc-warning', dataset: { ccWarning: '' }, text: L.cc_warning }));
      if (cc && typeof o.members === 'function' && o.members() && L.cc_members_warning) {
        more.appendChild(h('p', { className: 'files-warn files-cc-warning', dataset: { ccMembersWarning: '' }, text: L.cc_members_warning }));
      }
    }
    draw();
    return { el, refresh: draw };
  }

  /** The hosting paragraph ("Your uploads stay yours."), in the server's own words; null when it sent none. */
  function hostingBlock(h, licences) {
    const ho = licences && licences.hosting && typeof licences.hosting === 'object' ? licences.hosting : {};
    if (!ho.heading && !ho.text) return null;
    return h('div', { className: 'files-hosting', dataset: { hosting: '' } }, [
      ho.heading ? h('p', { className: 'files-hosting-heading', text: ho.heading }) : null,
      ho.text ? h('p', { className: 'files-hint', text: ho.text }) : null,
    ]);
  }

  /**
   * The Edit form for `item`, drawn into `box` (inside the item's page). `c` is the page's context
   * (files-item.js `createItemView`'s), `view` the item's page: `own(item)`, `takeItem(item)`,
   * `say(words)` (its status line), `closeEdit()`, `fileName(item, f)`, `shownName(item, f)` (the name a
   * file is shown by: plain, so it cannot hide its ending), `filesOf(item)`, `current(id)`
   * and `send(path, purpose, item, body)` (a signed write that throws the relay's own words).
   * Returns {draw, drawFiles}: the form drawn once, and its files part drawn again as files are
   * added or taken off (the words being edited are the person's and stay as they are).
   */
  function createEditForm(c, view, item, box) {
    const h = c.h;
    const W = c.W;
    const own = view.own(item);
    // The uploader's name, for the words saying only they can change the licence or add files.
    const ownerName = item.uploader_name || words('files.web.its_uploader');
    const general = c.st.categories[0] ? c.st.categories[0].id : 1;
    const f = {
      was: item,
      title: item.title || '',
      description: item.description || '',
      category: item.category && item.category.id ? item.category.id : general,
      labels: new Set(Array.isArray(item.labels) ? item.labels : []),
      choice: { licence: item.licence || '', project_use: !!item.project_use },
      members: item.visibility === 'members',
      problem: '',
      saving: false,
      // The row being renamed: {file, typed (the box's text), fresh (just opened: focus it)}, or null.
      renaming: null,
      // A rename or a Use as cover on its way: their buttons wait for its answer.
      fileBusy: false,
    };
    const els = {};

    function draw() {
      const L = c.st.licences || {};
      const title = h('input', { type: 'text', id: 'files-edit-title', className: 'hos-text files-input', maxLength: 120, value: f.title });
      title.addEventListener('input', () => { f.title = title.value; });
      const category = h('select', { id: 'files-edit-category', className: 'hos-text files-select' },
        c.st.categories.map((cat) => h('option', { value: String(cat.id), text: cat.name, selected: String(cat.id) === String(f.category) })));
      const about = h('p', { id: 'files-edit-category-desc', className: 'files-hint' });
      const drawAbout = () => {
        const cat = c.st.categories.find((x) => String(x.id) === String(f.category));
        about.textContent = cat && cat.description ? cat.description : '';
        about.hidden = !about.textContent;
      };
      category.addEventListener('change', () => { f.category = Number(category.value); drawAbout(); });
      drawAbout();
      const description = h('textarea', { id: 'files-edit-description', className: 'hos-text files-input', maxLength: 2000, rows: 4, value: f.description });
      description.addEventListener('input', () => { f.description = description.value; });
      // Three parts in the chat sidebar's colours, darker (2026-10-17, tintSection; the desktop's
      // Edit window): what it is (red), who can see it (green), its files (blue). Save and Cancel
      // stay outside them, under them.
      const aboutParts = [
        h('label', { className: 'files-field' }, [words('files.edit.title'), title]),
        c.st.categories.length ? h('label', { className: 'files-field' }, [words('files.add.category'), category]) : null,
        about,
        h('label', { className: 'files-field' }, [words('files.edit.description'), description]),
      ];
      if (c.st.labels.length) {
        const ticks = h('fieldset', { className: 'files-field files-labels', id: 'files-edit-labels' }, [h('legend', { text: WORDS.labelsLegend })]);
        for (const l of c.st.labels) {
          const tick = h('input', { type: 'checkbox', className: 'hos-check', value: l.id, dataset: { label: l.id }, checked: f.labels.has(l.id) });
          tick.addEventListener('change', () => { if (tick.checked) f.labels.add(l.id); else f.labels.delete(l.id); });
          ticks.appendChild(h('label', { className: 'files-check', title: l.desc || '' }, [tick, ' ' + l.label]));
        }
        aboutParts.push(ticks);
      }
      // Who can see it: Add to Files's rules and words.
      const who = [];
      let picker = null;
      if ((view.current(item.id) || item).keeps_file) {
        who.push(h('p', { className: 'files-hint', text: W.alreadyPublic }));
      } else if (c.membersOnlyServer()) {
        who.push(h('p', { className: 'files-hint', text: W.serverMembersOnly }));
      } else {
        const group = 'files-edit-visibility-' + item.id;
        const pub = h('input', { type: 'radio', className: 'hos-radio', name: group, value: 'public', id: 'files-edit-vis-public', checked: !f.members });
        const mem = h('input', { type: 'radio', className: 'hos-radio', name: group, value: 'members', id: 'files-edit-vis-members', checked: f.members });
        pub.addEventListener('change', () => { if (pub.checked) { f.members = false; if (picker) picker.refresh(); } });
        mem.addEventListener('change', () => { if (mem.checked) { f.members = true; if (picker) picker.refresh(); } });
        who.push(h('fieldset', { className: 'files-field', id: 'files-edit-visibility' }, [
          h('legend', { text: words('files.web.who_sees_it') }),
          h('label', { className: 'files-check' }, [pub, ' ' + words('files.add.public')]),
          h('label', { className: 'files-check' }, [mem, ' ' + words('files.add.members_only')]),
        ]));
      }
      picker = licenceChoice(h, {
        licences: L, choice: f.choice, id: 'files-edit-licence', was: item.licence || '',
        members: () => c.membersOnlyServer() || f.members,
        ownerOnly: own ? null : ownerName,
      });
      who.push(picker.el, hostingBlock(h, L));
      els.files = h('div', { id: 'files-edit-files', className: 'files-item-files' });
      const kids = [
        h('h3', { className: 'files-edit-heading', text: editingWords(c.lib.itemName(item, c.st.kinds)) }),
        tintSection(h, 'red', WORDS.aboutIt, aboutParts),
        tintSection(h, 'green', WORDS.whoCanSeeIt, who),
        tintSection(h, 'blue', WORDS.files, [els.files]),
      ];
      els.problem = h('p', { id: 'files-edit-problem', className: 'files-warn' });
      els.save = h('button', { type: 'button', id: 'files-edit-save', className: 'hos-button primary', text: WORDS.save, on: { click: save } });
      // The foot: why the last Save did not go, then Save and Cancel, kept in view at the pane's foot
      // while the parts scroll above it (files.css .files-edit-foot).
      kids.push(h('div', { className: 'files-edit-foot' }, [els.problem, h('div', { className: 'files-form-buttons' }, [
        els.save,
        h('button', { type: 'button', id: 'files-edit-cancel', className: 'hos-button secondary', text: WORDS.cancel, title: WORDS.cancelTip, on: { click: () => view.cancelEdit() } }),
      ])]));
      const form = h('div', { id: 'files-edit', className: 'hos-card files-panel files-edit' }, kids);
      // Typing anywhere in it: the item window tells the chat whether it holds changes (they bubble here).
      const typed = () => { if (typeof view.edited === 'function') view.edited(); };
      form.addEventListener('input', typed);
      form.addEventListener('change', typed);
      box.replaceChildren(form);
      drawFiles();
      drawProblem();
    }

    /** What Save would send, as it stands: compared with how the form first showed it. */
    function snapshot() {
      return JSON.stringify([f.title, f.description, String(f.category), Array.from(f.labels).sort(), String(f.choice.licence || ''), !!f.choice.project_use, !!f.members]);
    }
    /**
     * Does the form hold changes Save would send, or a file's new name typed and not saved? What
     * Cancel, another item, Close and leaving the page ask about first (the desktop's EditForm::changed).
     * Measured against the form as it first showed (the server's default licence put in for an item
     * with none, the game tick taken off where the licence does not allow it), so a form nobody
     * touched never asks.
     */
    function changed() {
      if (snapshot() !== shown) return true;
      return !!(f.renaming && f.renaming.typed !== f.renaming.was);
    }

    function drawProblem() {
      if (!els.problem) return;
      els.problem.textContent = f.problem;
      els.save.disabled = f.saving;
      els.save.textContent = f.saving ? WORDS.saving : WORDS.save;
    }

    /** File `x`'s own stored name, bare (the item's own file: the item's). */
    function storedOf(now, x) {
      const s = String((x && x.filename) || (x && x.file === 0 ? c.lib.itemFileName(now) : '') || '').trim();
      return s.replace(/^\/uploads\//, '');
    }

    /**
     * File `x`'s row while it is being renamed: its badge, the box holding its name without its
     * ending, the ending after it (fixed), Save name and Cancel. Enter in the box saves too.
     */
    function renameRow(now, x, name, first) {
      const doc = c.env.document;
      const ending = storedEnding(storedOf(now, x));
      const box = h('input', {
        type: 'text', className: 'hos-text files-input', maxLength: 120, value: f.renaming.typed,
        dataset: { renameInput: x.file }, attrs: { 'aria-label': words('files.web.rename_label', { name }) },
      });
      box.addEventListener('input', () => { if (f.renaming) f.renaming.typed = box.value; });
      box.addEventListener('keydown', (e) => {
        if (!e || e.key !== 'Enter') return;
        if (typeof e.preventDefault === 'function') e.preventDefault();
        saveName(now, x);
      });
      const row = h('div', { className: 'files-item-file-row' + (first ? ' files-edit-first-file' : ''), dataset: first ? { renaming: x.file } : { editFile: x.file, renaming: x.file } }, [
        fileBadge(h, doc, name),
        box,
        ending ? h('span', { className: 'files-hint', dataset: { renameEnding: '' }, text: '.' + ending }) : null,
        h('button', { type: 'button', className: 'hos-button primary sm', dataset: { saveName: x.file }, text: WORDS.saveName, disabled: f.fileBusy, on: { click: () => saveName(now, x) } }),
        h('button', { type: 'button', className: 'hos-button secondary sm', dataset: { cancelRename: x.file }, text: WORDS.cancel, on: { click: () => { f.renaming = null; drawFiles(); } } }),
      ]);
      return { row, box };
    }

    /**
     * The files part (titled "Files" by its section): the item's main file first, each added file
     * and the cover, every one with Remove while the item has another file (the only one says why
     * it stays, BUG-250), the uploads on their way to it, and the uploader's Add a file and Cover
     * picture. Each file's type first (its badge), so its row says only "name, size" ("name, main
     * file, size" for the main one, "name, cover picture, size" for the cover), as the desktop's
     * does. Every row has Rename; a picture that is not the cover has Use as cover, for the uploader.
     */
    function drawFiles() {
      if (!els.files) return;
      const now = view.current(item.id) || item;
      const files = view.filesOf(now);
      // The cover is not one of its files: an item with one file keeps it.
      const only = files.length <= 1;
      const doc = c.env.document;
      const kids = [];
      // The rename box drawn again (an upload moving on draws this part again) keeps its focus and
      // where the cursor was in it.
      const was = els.renameBox && doc && doc.activeElement === els.renameBox
        ? [els.renameBox.selectionStart, els.renameBox.selectionEnd] : null;
      els.renameBox = null;
      const renameButton = (x) => h('button', {
        type: 'button', className: 'hos-button secondary sm', dataset: { renameFile: x.file }, text: WORDS.rename, title: WORDS.renameTip,
        on: { click: () => {
          const stem = stemOf(view.shownName(now, x), storedEnding(storedOf(now, x)));
          f.renaming = { file: x.file, typed: stem, fresh: true, was: stem };
          drawFiles();
        } },
      });
      const rows = (files[0] ? [[files[0], false]] : []).concat(files.slice(1).map((x) => [x, false]), now.cover ? [[now.cover, true]] : []);
      for (const [x, cover] of rows) {
        // Shown by its plain name (2026-10-17): a direction mark cannot hide its real ending.
        const name = view.shownName(now, x);
        const first = x.file === 0;
        if (f.renaming && f.renaming.file === x.file) {
          const r = renameRow(now, x, name, first);
          els.renameBox = r.box;
          kids.push(r.row);
          continue;
        }
        if (first) {
          kids.push(h('div', { className: 'files-item-file-row files-edit-first-file', dataset: { editFile: x.file } }, [
            fileBadge(h, doc, name),
            h('span', { className: 'files-item-file-name', text: mainFileWords(name, c.lib.sizeWords(x.size_bytes)) }),
            renameButton(x),
            only ? null : h('button', { type: 'button', className: 'hos-button danger sm', dataset: { removeFile: x.file }, text: WORDS.remove, title: removeMainTip(), on: { click: () => removeFile(now, x) } }),
          ]));
          // Why the only file has no Remove, said where it is (the relay refuses it in its words too).
          if (only) kids.push(h('p', { className: 'files-hint', dataset: { onlyFile: '' }, text: onlyFileWords(name) }));
          continue;
        }
        kids.push(h('div', { className: 'files-item-file-row', dataset: { editFile: x.file } }, [
          fileBadge(h, doc, name),
          h('span', { className: 'files-item-file-name', text: words(cover ? 'files.edit.cover_line' : 'files.web.name_size', { name, size: c.lib.sizeWords(x.size_bytes) }) }),
          renameButton(x),
          // A picture already on the item can be its cover: the uploader's, as adding a cover is.
          own && !cover && x.kind === 'picture'
            ? h('button', { type: 'button', className: 'hos-button secondary sm', dataset: { useAsCover: x.file }, text: WORDS.useAsCover, title: WORDS.useAsCoverTip, disabled: f.fileBusy, on: { click: () => useAsCover(now, x) } })
            : null,
          h('button', { type: 'button', className: 'hos-button danger sm', dataset: { removeFile: x.file }, text: WORDS.remove, title: WORDS.removeTip, on: { click: () => removeFile(now, x) } }),
        ]));
      }
      for (const u of c.uploadsFor(item.id)) kids.push(h('p', { className: 'files-hint', dataset: { attachRow: '' }, text: words('files.web.named_line', { name: u.heading, words: u.words }) }));
      if (!own) {
        // Only the uploader adds files (an admin edits the words, never the files' owner's set).
        kids.push(h('p', { className: 'files-hint', id: 'files-edit-files-owner-only', text: addFilesOwnerOnlyWords(ownerName) }));
      }
      if (own) {
        const pick = (as) => {
          // Several files at once (2026-10-16); a cover is one picture.
          const input = h('input', { type: 'file', hidden: true, multiple: as === 'cover' ? undefined : true, dataset: { attachInput: as }, accept: as === 'cover' ? COVER_ACCEPT : undefined });
          input.addEventListener('change', () => {
            const files = Array.from(input.files || []);
            try { input.value = ''; } catch (e) { /* some browsers refuse; harmless */ }
            addFiles(files, as);
          });
          return input;
        };
        const fileInput = pick('file');
        const coverInput = pick('cover');
        kids.push(h('div', { className: 'files-form-buttons' }, [
          h('button', { type: 'button', id: 'files-edit-add-file', className: 'hos-button secondary', text: WORDS.addFile, title: words('files.edit.add_file_hint'), on: { click: () => fileInput.click() } }),
          h('button', { type: 'button', id: 'files-edit-cover', className: 'hos-button secondary', text: now.cover ? WORDS.replaceCover : WORDS.coverPicture, title: words('files.edit.cover_hint'), on: { click: () => coverInput.click() } }),
          fileInput, coverInput,
        ]));
        kids.push(h('p', { className: 'files-hint', text: WORDS.uploadsHint }));
      }
      els.files.replaceChildren(...kids);
      const box = els.renameBox;
      if (box && (was || (f.renaming && f.renaming.fresh))) {
        try {
          box.focus();
          if (was && typeof box.setSelectionRange === 'function') box.setSelectionRange(was[0], was[1]);
          else if (!was && typeof box.select === 'function') box.select();
        } catch (e) { /* the box is still there to click */ }
        f.renaming.fresh = false;
      }
    }

    /**
     * Save name: file `x` named the box's text with its ending put back (POST
     * /api/files/item-files/rename, signed over the BLAKE3 of the name exactly as sent). Answered, the
     * item is the answer's and the page says "Renamed."; refused, the relay's words stand in the
     * problem line and the box stays open with what was typed.
     */
    async function saveName(now, x) {
      if (!f.renaming || f.renaming.file !== x.file || f.fileBusy) return;
      const name = nameWithEnding(f.renaming.typed, storedEnding(storedOf(now, x)));
      let purpose;
      try {
        purpose = renamePurpose(now.id, x.file, name);
      } catch (e) {
        f.problem = e.message;
        drawProblem();
        return;
      }
      f.fileBusy = true;
      drawFiles();
      let a;
      try {
        a = await view.send('/api/files/item-files/rename', purpose, now, { file: x.file, file_name: storedOf(now, x), name });
      } catch (e) {
        f.fileBusy = false;
        f.problem = e && e.message ? e.message : String(e);
        drawProblem();
        drawFiles();
        return;
      }
      f.fileBusy = false;
      f.renaming = null;
      f.problem = '';
      drawProblem();
      if (a && a.item) view.takeItem(a.item); else drawFiles();
      view.say(WORDS.renamed);
    }

    /**
     * Use as cover: picture file `x`, already on the item, made its cover (POST
     * /api/files/item-files/cover); the cover there now becomes one of its files. Answered, the page says
     * "That picture is the cover now."; refused, the relay's words stand in the problem line.
     */
    async function useAsCover(now, x) {
      if (!own || f.fileBusy) return;
      f.fileBusy = true;
      drawFiles();
      let a;
      try {
        a = await view.send('/api/files/item-files/cover', coverPurpose(now.id, x.file), now, { file: x.file, file_name: storedOf(now, x) });
      } catch (e) {
        f.fileBusy = false;
        f.problem = e && e.message ? e.message : String(e);
        drawProblem();
        drawFiles();
        return;
      }
      f.fileBusy = false;
      f.problem = '';
      drawProblem();
      if (a && a.item) view.takeItem(a.item); else drawFiles();
      view.say(WORDS.coverChosen);
    }

    /**
     * Add files to this item, as its Add a file (`as` 'file') or Cover picture ('cover') does: the
     * chosen ones, and files dropped on the page while this form is open (2026-10-17,
     * files-app.js dropped). All of them against the share together first, so nothing starts that
     * cannot finish; then each the same resumable upload as Add to Files's, attached when it is up.
     */
    async function addFiles(files, as) {
      if (!own || !files || !files.length) return;
      const now = view.current(item.id) || item;
      const together = c.together ? await c.together(files) : '';
      if (together) {
        f.problem = together;
      } else {
        const problems = [];
        for (const file of files) {
          const problem = await c.attach(file, now, as);
          if (problem) problems.push(files.length > 1 ? words('files.web.named_line', { name: file.name, words: problem }) : problem);
        }
        f.problem = problems.join(' ');
      }
      drawProblem();
      drawFiles();
    }

    /**
     * Take file `x` off the item (POST /api/files/item-files/remove, by its number and its own stored
     * name), once confirmed. The main file too (BUG-250): the question names the file that becomes
     * the main one, and the relay's answer is the item named by it from then on (W5), which every
     * later action here sends.
     */
    async function removeFile(now, x) {
      const next = x.file === 0 ? view.filesOf(now).find((o) => o.file !== 0) : null;
      const main = next ? removeMainWords(view.shownName(now, x), view.shownName(now, next), !!now.keeps_file) : '';
      const question = next
        ? (now.kept ? main + ' ' + keptNoteWords(view.shownName(now, next)) : main)
        : removeFileWords(view.shownName(now, x));
      if (!(await c.env.confirm(question))) return;
      try {
        const a = await view.send('/api/files/item-files/remove', 'media_file_remove:' + now.id + ':' + x.file, now, { file: x.file, file_name: storedOf(now, x) });
        if (a && a.item) {
          view.takeItem(a.item);
          // Its main file came from a chat or Shared files and went back there: who can see it may
          // change now, so the form is drawn again (what was typed is kept in `f`).
          if (!!a.item.keeps_file !== !!now.keeps_file) draw();
        }
        view.say(words('files.item_view.file_removed'));
      } catch (e) {
        view.say(e && e.message ? e.message : String(e));
      }
    }

    /** Send the edit (and the visibility when it changed); the form closes once both are in. */
    async function save() {
      if (f.saving) return;
      // The item as the page holds it now: once its main file came off, the next one names it (W5).
      const now = view.current(item.id) || item;
      const filename = c.lib.itemFileName(now);
      if (!filename) { f.problem = W.noFileName; drawProblem(); return; }
      // Someone who is not the uploader (an admin) sends the licence and the tick as they were.
      const L = c.st.licences || {};
      const choice = own ? f.choice : { licence: item.licence || L.default || 'all_rights_reserved', project_use: !!item.project_use };
      const labels = Array.from(f.labels).sort();
      let text;
      let purpose;
      try {
        text = editText({ title: f.title, description: f.description, category_id: f.category, labels, licence: choice.licence, project_use: choice.project_use });
        purpose = editPurpose(item.id, text);
      } catch (e) {
        f.problem = e.message;
        drawProblem();
        return;
      }
      f.saving = true;
      f.problem = '';
      drawProblem();
      try {
        const auth = await c.env.sign(purpose);
        if (!auth) throw new Error(W.cannotSign);
        const a = await c.lib.answerOf(await c.env.fetch('/api/files/edit', c.lib.jsonPost(editBody(auth, item.id, filename, text))));
        if (a && a.item) view.takeItem(a.item);
        // Who can see it goes by its own signed route, only when it changed and may change.
        const to = f.members ? 'members' : 'public';
        const was = (a && a.item) || now;
        if (!was.keeps_file && !c.membersOnlyServer() && to !== (was.visibility === 'members' ? 'members' : 'public')) {
          const v = await view.send('/api/files/visibility', 'media_visibility:' + item.id + ':' + to, was, { visibility: to });
          if (v && v.item) view.takeItem(v.item);
        }
      } catch (e) {
        f.saving = false;
        f.problem = e && e.message ? e.message : String(e);
        drawProblem();
        return;
      }
      f.saving = false;
      view.closeEdit();
      view.say(words('files.item_view.saved'));
    }

    draw();
    // The form as it first showed (the licence picker puts in the server's default and takes the
    // game tick off where the licence does not allow it as it draws): what `changed` compares with.
    const shown = snapshot();
    // addFiles: what files dropped on the page do while this form is open (null when only the
    // uploader could add them, with addFilesWhyNot saying so). changed: whether it holds changes.
    return { draw, drawFiles, changed, state: f, addFiles: own ? addFiles : null, addFilesWhyNot: own ? '' : addFilesOwnerOnlyWords(ownerName) };
  }

  const api = {
    words, wordsN, WORDS, COVER_ACCEPT, editingWords, ownerOnlyWords, addFilesOwnerOnlyWords, removeFileWords, removeMainWords, keptNoteWords, removeMainTip, mainFileWords, onlyFileWords, editText, editPurpose, editBody, offeredLicence, licenceChoice, hostingBlock, createEditForm,
    fileBadge, fillFileBadges, fileTypesKnown, loadFileTypes, tintSection,
    storedEnding, stemOf, nameWithEnding, renamePurpose, coverPurpose,
  };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  else root.FilesEdit = api;
})(typeof globalThis !== 'undefined' ? globalThis : this);
