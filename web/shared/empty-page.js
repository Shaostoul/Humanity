// A page with nothing in it yet (2027-01-01): one picture, two sentences (what the page is good for, and that
// nothing is there) and one thing a person can do about it now. The app's src/gui/widgets/empty_page.rs, with
// the same pictures (data/gui/pictures/page_<name>.svg); its look is .hos-empty in theme.css.
//   hosEmptyPage({ picture: 'page_votes', words: 'votes.empty_words', button: { words, hint, press or href } })
(function () {
  'use strict';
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
    return box;
  };
})();
