// A page with nothing in it yet (2027-01-01): one picture, two sentences (what the page is good for, and that
// nothing is there) and one thing a person can do about it now. The app's src/gui/widgets/empty_page.rs, with
// the same pictures (data/gui/pictures/page_<name>.svg); its look is .hos-empty in theme.css.
// Under them, what the page is for and ONE example, marked as one, from /data/gui/empty_pages.json by the picture's
// name. A page that is written in its HTML asks for them with data-page on its .hos-empty.
//   hosEmptyPage({ picture: 'page_votes', words: 'votes.empty_words', button: { words, hint, press or href } })
(function () {
  'use strict';
  let pages = null; // /data/gui/empty_pages.json, asked for once

  function el(tag, cls, key) {
    const e = document.createElement(tag);
    if (cls) e.className = cls;
    if (key) e.textContent = i18n.t(key);
    return e;
  }

  /** An icon, and beside it a name and a line; under them the small print, for the example. */
  function thing(x) {
    const row = el('div', 'hos-empty-thing'), words = el('div');
    row.insertAdjacentHTML('afterbegin', hosIcon(x.icon, 24));
    words.append(el('strong', '', x.name), el('span', '', x.line));
    if (x.foot) words.append(el('small', '', x.foot));
    row.append(words);
    return row;
  }

  function more(box, page) {
    pages = pages || fetch('/data/gui/empty_pages.json').then(function (r) { return r.json(); });
    pages.then(function (file) {
      const m = Object.hasOwn(file.pages, page) ? file.pages[page] : null;
      if (!m) return;
      if (m.could) {
        const grid = el('div', 'hos-empty-could');
        grid.append(...m.could.map(thing));
        box.append(el('h2', '', m.title), grid);
      }
      const example = el('div', 'hos-empty-example');
      example.append(el('span', 'status-badge tone-neutral', 'empty_page.example'), thing(m.example));
      box.append(example);
    }).catch(function () {}); // the picture, the words and the button stand without them
  }

  window.hosEmptyPage = function (page) {
    const box = document.createElement('div');
    box.className = 'hos-empty';
    const img = document.createElement('img');
    img.src = '/data/gui/pictures/' + page.picture + '.svg';
    img.alt = ''; // the words under it say what it shows
    const words = document.createElement('p');
    words.textContent = i18n.t(page.words);
    box.append(img, words);
    if (page.button) {
      const b = document.createElement(page.button.href ? 'a' : 'button');
      if (page.button.href) b.href = page.button.href;
      else { b.type = 'button'; b.addEventListener('click', page.button.press); }
      b.className = 'hos-button primary';
      b.textContent = i18n.t(page.button.words);
      b.dataset.tipDesc = i18n.t(page.button.hint);
      box.appendChild(b);
    }
    more(box, page.picture);
    return box;
  };
  const written = function () { document.querySelectorAll('.hos-empty[data-page]').forEach(function (box) { more(box, box.dataset.page); }); };
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', written);
  else written();
})();
