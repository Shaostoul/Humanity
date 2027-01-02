// The website's Game page (/game, 2026-12-31): what this server says of its shared world, as the card on the desktop's Game page
// says it (src/gui/pages/game/servers.rs): its name, how many people are in its world, its own words, and whether other
// people can hurt you there. Asked again every half minute while the page shows, and at once when somebody comes back to it.
(function () {
  'use strict';

  const AGAIN_MS = 30000;
  const at = (id) => document.getElementById(id);
  let levels = null, line = null;

  /** The rules that stand apart (Peaceful or Combat), each in its one plain sentence's key, for the levels in `saved`. */
  function briefs(file, saved) {
    return (file && file.settings || []).filter((s) => s.apart).map((s) => {
      const level = s.levels.find((l) => l.id === (saved || {})[s.id]) || s.levels.find((l) => l.id === s.default);
      return level && level.brief;
    }).filter(Boolean);
  }

  function show(info) {
    const i18n = window.i18n;
    window.HosWorldFor.show(info);
    if (info) line.worldFor(info.world_for);
    at('gp-name').textContent = (info && info.name) || location.host;
    if (!info) {
      // What stood here stays, but for the rules, which may have changed since.
      at('gp-people').textContent = i18n.t('game.silent');
      at('gp-rules').textContent = '';
      return;
    }
    // With nobody in it, only that it runs, as the app says it: "0 people" told a newcomer to go away.
    var inIt = Number(info.game_players) || 0;
    at('gp-people').textContent = inIt ? i18n.tn('game.in_world', inIt, { online: Number(info.users_online) || 0 }) : i18n.t('game.running');
    at('gp-about').textContent = info.description || '';
    at('gp-rules').replaceChildren(...briefs(levels, info.rules && info.rules.levels).filter(() => info.rules).map((key) => {
      const p = document.createElement('p');
      p.textContent = i18n.t(key);
      return p;
    }));
  }

  async function ask() {
    const json = (url) => fetch(url, { cache: 'no-cache' }).then((r) => { if (!r.ok) throw new Error('HTTP ' + r.status); return r.json(); });
    // Both at once, and the server's answer waits for nothing: the rules' sentences follow once their file is there.
    const rules = levels ? null : json('/data/gameplay/levels.json').catch(() => null);
    const info = await json('/api/server-info').catch(() => null);
    show(info);
    if (rules) {
      levels = await rules;
      show(info);
    }
  }

  at('gp-name').textContent = location.host;
  line = window.HosWorldLine.start(at('world-line'));
  ask();
  const again = () => { if (!document.hidden) ask(); };
  setInterval(again, AGAIN_MS);
  document.addEventListener('visibilitychange', again);
})();
