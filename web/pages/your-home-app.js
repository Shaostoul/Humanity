// THE WEBSITE'S HOME PAGE: an example of the desktop app's Home page (2026-12-20, the second
// of Play's pages, docs/design/top-menu-and-game-pages.md section 10). The operator that day: "Home is
// where you wake and keep your things."
//
// No game runs in a browser, so this page shows what a new character of the default start finds, in
// the order of data/gui/your_home.ron's widgets (the ones shown): where the desktop's status band
// stands, the home as the start gives it (who lives there and what stands in each room); where its
// Your things stands, the sections the file's `things` names (the home's storage, garden, mining and
// vehicles), as the desktop's Your things draws them. The widgets that read a running
// world (what needs you, the crops machine by machine, water, power, air, the animals, the machines'
// controls, the drone, the loops) have nothing to show here, and the home section's last line says so.
// Each section is drawn by /shared/game-example.js, which the website's Avatar shares; this file lays
// them out as the desktop does: the home across the whole width where the status band stands, then
// Your things under its own heading, its sections as cards, as many across as fit at the layout's
// card width (the desktop's `things`). It saves nothing.
(function () {
  'use strict';

  var G = GameExample;
  var cardsEl = document.getElementById('game-cards');

  // The example's sections each of the desktop's widgets stands for, by its id in your_home.ron:
  // the status band's place holds the home as the start gives it, Your things its own sections.
  function sectionsOf(id, lay) {
    if (id === 'status') return ['home'];
    if (id === 'things') return lay.things;
    // The rest need a home of your own in the game: its map, a copy to show, its looks, who may come in.
    return [];
  }

  // A widget's heading across the whole width, with its picture and its hint by key (the desktop's
  // Your things heading, your_home.rs `things`).
  function heading(id, lay) {
    var h = G.el('h2', 'game-widget-title', (lay.icons[id] ? lay.icons[id] + ' ' : '') + i18n.t('your_home.' + id));
    return i18n.hint(h, 'your_home.' + id + '_hint');
  }

  G.load()
    .then(function (data) {
      document.getElementById('game-lead').textContent = i18n.t('your_home.example_lead', { start: data.start.name });
      var lay = data.your_home_layout;
      cardsEl.style.setProperty('--card-least', lay.card_width + 'px');
      lay.widgets.forEach(function (id) {
        var secs = sectionsOf(id, lay);
        if (id === 'things' && secs.length) cardsEl.appendChild(heading(id, lay));
        secs.forEach(function (s) {
          var d = G.build(s, data);
          if (!d) return;
          // The status band's place stands across the whole width, as on the desktop.
          if (id === 'status') d.classList.add('game-wide');
          cardsEl.appendChild(d);
        });
      });
    })
    .catch(function () { G.failed(cardsEl); });
})();
