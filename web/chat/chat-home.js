// Where you live (ship homes increment 6, lane 1F, 2026-10-12): the website's mirror of the game's
// "Choose where you live" on a server's card in Characters (Play), docs/design/ship-homes-increment-6-plan.md
// sections 3.9 and 3.11. The native original is src/gui/pages/where_you_live.rs and the server card in
// src/gui/pages/showroom.rs.
//
// It shows the person's own home on this server's ship, or, when they hold none, the kinds of home
// the server offers with how many of each are free, and a [Choose] for each one that can be chosen. Under a home held,
// who may come into it without a permit (docs/design/who-may-come-in.md): nobody, friends or everybody, as the
// Household card asks in the app (src/gui/pages/household.rs `draw_who`), by the same words.
//
// Every start's name and sentence, and every refusal's sentence, comes from the server's answer
// (`game_home`, crates/humanity-ship/src/starts.rs `HomeAnswer`), never from a copy here: a server that renames its
// Cabin, or adds a kind of home, is shown as it says. The few words this file owns are about the
// window itself (its title, "You have no home on this server yet.", "12 free", the note).
//
// Nobody is told who lives where (plan 3.11): the server answers about the asker's own plot and
// gives counts, and this window reads only those fields of the answer (`plot`, `starts`, `chose`,
// `refused`, `message`, `open`, `may_reset`, `held_for_you`, `away_days`, `went`, `guests`), so nothing else an answer carried could reach the screen.
//
// Transport: the chat's own signed-in socket, as chat-fleet.js. Sends `game_home_request` (where do I
// live, what is free), `game_choose_home` {start} (give me a home of this kind, while I hold none) and
// `game_home_guests` {who} (who may come into the home I hold); `game_own_home` and `game_give_home_back` (this server's owner
// takes a home before homes are open, and gives it back);
// app.js hands the relay's `game_home` (a __game__ private message, to this person alone) to
// renderWhereYouLive. Reached from the command palette ("Where you live", data/commands.json
// openWhereYouLive). Tested by scripts/tests/chat-home.test.js.

(function () {
  'use strict';

  // The wire (crates/humanity-ship/src/starts.rs, by the same names).
  var HOME_REQUEST = 'game_home_request';
  var CHOOSE_HOME = 'game_choose_home';
  var HOME_GUESTS = 'game_home_guests';
  var OWN_HOME = 'game_own_home';
  var GIVE_HOME_BACK = 'game_give_home_back';
  var HOME_ANSWER = 'game_home';
  // Who may come in (crates/humanity-core/src/build_permission.rs HomeGuests).
  var GUESTS = ['nobody', 'friends', 'everybody'];

  // How long to wait for an answer before saying there was none: a server from before increment 6
  // does not know the request and never answers it.
  var NO_ANSWER_MS = 10000;

  // The window's own words, by key (data/i18n/en.json): the desktop's own (where_you_live), and the
  // few only this window says (chat.home_web). None of them names a kind of home.
  function T(key, vars) { return i18n.t(key, vars); }

  // "a Cabin", "an Apartment": a name from the answer, with its article (a language without
  // articles leaves the name alone).
  function aOrAn(name) {
    return T(/^[aeiou]/i.test(name) ? 'chat.home_web.an' : 'chat.home_web.a', { name: name });
  }

  // "12 free", "1 free", "none free".
  function freeText(n) {
    return n > 0 ? i18n.tn('where_you_live.free', n) : T('where_you_live.none_free');
  }

  // A plot's address as a person reads it, "1 Street 17", worked out from its cell as the desktop does
  // (crates/humanity-ship/src/home_cells.rs address_words); an id that is no cell's as it is.
  function addressOf(id) {
    var cell = /^r(\d+)-(\d+)-(\d+)$/.exec(id);
    if (!cell) return id;
    var row = Number(cell[2]), column = Number(cell[3]);
    var street = T('ship_zones.street_n', { n: Math.ceil(row / 2) + 1 });
    return T('maps.find.address', { n: column * 2 + row % 2 + 1, street: street });
  }

  /** The address and the home's number, where the server says one (the app's twin is home_cells.rs `home_words`). */
  function homeWords(id, number) {
    var address = addressOf(id), cell = /^r(\d+)-/.exec(id), ring = cell ? Number(cell[1]) + 1 : 1;
    if (!number) return address;
    return ring > 1 ? T('home_map.address_ring_home', { address: address, ring: ring, n: number }) : T('home_map.address_home', { address: address, n: number });
  }

  // ── The answer, read ────────────────────────────────────────────────────────

  // The last answer shown ({plot, starts, chose, refused, message, open, may_reset, held_for_you, away_days, went, guests}), and what is being
  // asked: null, 'request', TELLING (who may come in), or the id of the start being chosen (a-z, 0-9, - and _ only).
  var TELLING = '!who';
  var shown = null;
  var asking = null;
  // Whether the window is asking before it opens the home to everybody.
  var opening = false;
  // Whether it is asking the server's owner before it gives their home back.
  var givingBack = false;
  var waitTimer = null;

  function text(v) { return typeof v === 'string' ? v : ''; }
  function whole(v) { return Number.isInteger(v) && v > 0 ? v : 0; }

  // Only the fields of crates/humanity-ship/src/starts.rs HomeAnswer are read, each checked; anything else the
  // answer carried is dropped here.
  function readAnswer(game) {
    if (!game || typeof game !== 'object' || game.type !== HOME_ANSWER) return null;
    var homeOf = function (p) {
      return p && typeof p === 'object' && text(p.id) ? { id: text(p.id), kind: text(p.kind), start: text(p.start), number: whole(p.number) } : null;
    };
    var plot = homeOf(game.plot);
    var starts = (Array.isArray(game.starts) ? game.starts : []).filter(function (s) {
      return s && typeof s === 'object' && text(s.id) && text(s.name);
    }).map(function (s) {
      var free = Number(s.free);
      return {
        id: text(s.id),
        name: text(s.name),
        sentence: text(s.sentence),
        offered: s.offered === true,
        why_not: text(s.why_not),
        free: Number.isFinite(free) && free > 0 ? Math.floor(free) : 0
      };
    });
    return {
      plot: plot,
      starts: starts,
      chose: game.chose === true,
      refused: text(game.refused),
      message: text(game.message),
      open: game.open !== false,
      may_reset: game.may_reset === true,
      held_for_you: text(game.held_for_you),
      owner: game.owner === true,
      own_home: homeOf(game.own_home),
      gave_back: game.gave_back === true,
      away_days: whole(game.away_days),
      went: game.went && typeof game.went === 'object' ? { days: whole(game.went.days), kept: whole(game.went.kept) } : null,
      guests: GUESTS.indexOf(game.guests) >= 0 ? game.guests : ''
    };
  }

  // A server answers in English. In another language its starts take the words this site's own starts
  // file has for them (2026-12-22), and the window is painted again once those have come; a start
  // the server's operator wrote stays in their words.
  function inThisLanguage(answer) {
    if (i18n.getLanguage() === 'en' || !answer.starts.length) return;
    i18n.table('homes/starts.ron').then(function (say) {
      answer.starts.forEach(function (s) {
        s.name = say('name', s.name);
        s.sentence = say('sentence', s.sentence);
        s.why_not = say('not_offered_why', s.why_not);
      });
      renderWhereYouLive();
    });
  }

  // A refusal that says nothing of the home or the starts (the server too busy, say) keeps what
  // was shown before, so the choices do not vanish under its sentence.
  function merged(answer, before) {
    if (answer.refused && !answer.plot && !answer.starts.length && before) {
      return { plot: before.plot, starts: before.starts, chose: false, refused: answer.refused, message: answer.message, open: before.open, may_reset: before.may_reset, held_for_you: before.held_for_you, owner: before.owner, own_home: before.own_home, gave_back: false, away_days: before.away_days, went: before.went, guests: before.guests };
    }
    return answer;
  }

  // The start a held plot is, by its id in the answer; else the plot's kind as the server named it.
  function heldName(view) {
    var p = view.plot;
    for (var i = 0; i < view.starts.length; i++) {
      if (view.starts[i].id === p.start) return { name: view.starts[i].name, sentence: view.starts[i].sentence };
    }
    return { name: (p.kind || p.start || T('chat.home_web.home')).replace(/[_-]/g, ' '), sentence: '' };
  }

  function startName(id) {
    var list = shown ? shown.starts : [];
    for (var i = 0; i < list.length; i++) if (list[i].id === id) return list[i].name;
    return id;
  }

  // ── The window ──────────────────────────────────────────────────────────────

  function el(tag, cls, words) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (words !== undefined) e.textContent = words;
    return e;
  }

  // Built with createElement and textContent only: the answer's words never pass through innerHTML.
  function buildOverlay() {
    var overlay = el('div', 'profile-modal-overlay');
    overlay.id = 'where-overlay';
    var modal = el('div', 'profile-modal');
    modal.setAttribute('role', 'dialog');
    modal.setAttribute('aria-label', T('where_you_live.heading'));
    var close = el('button', 'close-btn', '×');
    close.id = 'where-close';
    close.setAttribute('aria-label', T('common.close'));
    close.addEventListener('click', closeWhereYouLive);
    modal.appendChild(close);
    modal.appendChild(el('h2', '', T('where_you_live.heading')));
    modal.appendChild(el('p', 'gameadmin-hint', T('chat.home_web.intro')));
    var body = el('div');
    body.id = 'where-body';
    modal.appendChild(body);
    modal.appendChild(el('p', 'gameadmin-hint', T('chat.home_web.note')));
    var bar = el('div', 'gameadmin-toolbar');
    var refresh = el('button', 'gameadmin-refresh-btn', T('common.refresh'));
    refresh.id = 'where-refresh';
    refresh.addEventListener('click', requestHome);
    bar.appendChild(refresh);
    modal.appendChild(bar);
    var status = el('div', 'gameadmin-status');
    status.id = 'where-status';
    status.setAttribute('aria-live', 'polite'); // the server's answer is read out when it comes
    modal.appendChild(status);
    overlay.appendChild(modal);
    overlay.addEventListener('click', function (e) { if (e.target === overlay) closeWhereYouLive(); });
    document.body.appendChild(overlay);
    return overlay;
  }

  function connected() {
    return typeof ws !== 'undefined' && ws && ws.readyState === WebSocket.OPEN;
  }

  function waitForAnswer() {
    if (waitTimer) clearTimeout(waitTimer);
    waitTimer = setTimeout(function () {
      waitTimer = null;
      if (!asking) return;
      var telling = asking === TELLING;
      asking = null;
      renderWhereYouLive();
      setStatus(T(telling ? 'household.who_no_answer' : 'where_you_live.no_answer'));
    }, NO_ANSWER_MS);
  }

  function setStatus(t) {
    var s = document.getElementById('where-status');
    if (s) s.textContent = t || '';
  }

  // Where do I live here, and what is free?
  function requestHome() {
    if (!connected()) { setStatus(T('world_clock.not_connected')); return; }
    ws.send(JSON.stringify({ type: HOME_REQUEST }));
    asking = 'request';
    setStatus(T('where_you_live.asking'));
    waitForAnswer();
  }

  // [Choose]: a home of this start, by its id (never its name, which is only words).
  function chooseHome(id) {
    if (!connected()) { setStatus(T('world_clock.not_connected')); return; }
    ws.send(JSON.stringify({ type: CHOOSE_HOME, start: id }));
    asking = id;
    renderWhereYouLive();
    waitForAnswer();
  }

  // Who may come into the home held. The server's answer says when it is so.
  function letIn(who) { tellServer({ type: HOME_GUESTS, who: who }); }

  function tellServer(what) {
    if (!connected()) { setStatus(T('world_clock.not_connected')); return; }
    ws.send(JSON.stringify(what));
    asking = TELLING;
    opening = false;
    givingBack = false;
    renderWhereYouLive();
    waitForAnswer();
  }

  // THE SERVER OWNER'S OWN HOME (the desktop's `draw_own_home`): while homes are not open, what one press does and the button that does it;
  // and a home they have can be given back, asked once more first. Only the owner's answer says either.
  function ownPart() {
    var part = el('div');
    part.id = 'where-own';
    var press = function (id, key, go) {
      var b = el('button', 'gameadmin-refresh-btn' + (id === 'where-own-take' || id === 'where-own-yes' ? ' active' : ''), T('where_you_live.' + key));
      b.id = id;
      b.setAttribute('title', T('where_you_live.' + key + '_hint'));
      b.disabled = asking !== null;
      b.addEventListener('click', go);
      return b;
    };
    var named = function (home) { return { home: homeWords(home.id, home.number) }; };
    if (shown.own_home) {
      part.appendChild(el('p', '', T('where_you_live.own_home', named(shown.own_home))));
      part.appendChild(press('where-own-take', 'own_take', function () { tellServer({ type: OWN_HOME }); }));
    } else if (!givingBack) {
      part.appendChild(press('where-own-give', 'own_give_back', function () { givingBack = true; renderWhereYouLive(); }));
    } else {
      part.appendChild(el('p', '', T('where_you_live.own_give_back_question', named(shown.plot))));
      var ask = el('div', 'gameadmin-toolbar');
      ask.appendChild(press('where-own-yes', 'own_give_back_yes', function () { tellServer({ type: GIVE_HOME_BACK }); }));
      var no = el('button', 'gameadmin-refresh-btn', T('common.cancel'));
      no.id = 'where-own-keep';
      no.setAttribute('title', T('where_you_live.own_keep_hint'));
      no.addEventListener('click', function () { givingBack = false; renderWhereYouLive(); });
      ask.appendChild(no);
      part.appendChild(ask);
    }
    return part;
  }

  // WHO MAY COME IN: the three choices with the one that stands pressed, what it lets people do, and a question
  // before the home opens to everybody, for then its place says whose it is. The protected setup opens no home; one
  // that is open can still be shut.
  function whoPart() {
    var part = el('div');
    part.id = 'where-who';
    var guarded = typeof protectedCurrent === 'function' && !!protectedCurrent();
    if (guarded && shown.guests === 'nobody') return part;
    part.appendChild(el('h3', 'fleet-headline', T('household.who_title')));
    var bar = el('div', 'gameadmin-toolbar');
    bar.setAttribute('role', 'group');
    bar.setAttribute('aria-label', T('household.who_title'));
    GUESTS.forEach(function (who) {
      var on = shown.guests === who;
      var btn = el('button', 'gameadmin-refresh-btn' + (on ? ' active' : ''), T('household.who_' + who));
      btn.setAttribute('data-who', who);
      btn.setAttribute('aria-pressed', String(on));
      btn.setAttribute('title', T('household.who_' + who + '_hint'));
      btn.disabled = asking !== null || (guarded && who !== 'nobody');
      btn.addEventListener('click', function () {
        if (who === 'everybody' && !on) { opening = true; renderWhereYouLive(); return; }
        if (on) { opening = false; renderWhereYouLive(); return; }
        letIn(who);
      });
      bar.appendChild(btn);
    });
    part.appendChild(bar);
    part.appendChild(el('p', 'gameadmin-hint', T('household.who_' + shown.guests + '_hint')));
    if (opening && shown.guests !== 'everybody') {
      part.appendChild(el('p', '', T('household.who_question')));
      var ask = el('div', 'gameadmin-toolbar');
      var yes = el('button', 'gameadmin-refresh-btn active', T('household.who_open_it'));
      yes.id = 'where-open-it';
      yes.addEventListener('click', function () { letIn('everybody'); });
      var no = el('button', 'gameadmin-refresh-btn', T('common.cancel'));
      no.id = 'where-keep-shut';
      no.addEventListener('click', function () { opening = false; renderWhereYouLive(); });
      ask.appendChild(yes);
      ask.appendChild(no);
      part.appendChild(ask);
    }
    return part;
  }

  // One row per start: its name and sentence; for one that can be chosen, how many are free and
  // [Choose]; for one that cannot, greyed, with the server's reason.
  function startRow(s) {
    var row = el('div', 'gameadmin-row');
    row.setAttribute('data-start', s.id);
    row.style.flexWrap = 'wrap'; // on a phone the count and Choose go under the words
    var words = el('div');
    words.style.flex = '1 1 14em';
    words.appendChild(el('strong', '', s.name));
    if (s.sentence) words.appendChild(el('p', 'gameadmin-hint', s.sentence));
    row.appendChild(words);
    if (!s.offered) {
      row.style.opacity = '0.6';
      if (s.why_not) words.appendChild(el('p', 'gameadmin-hint', s.why_not));
      return row;
    }
    // The count and Choose stay together when a narrow screen wraps them under the words.
    var side = el('div');
    side.style.display = 'flex';
    side.style.alignItems = 'center';
    side.style.gap = 'var(--space-md)';
    if (shown.open) side.appendChild(el('span', 'gameadmin-count', freeText(s.free)));
    var btn = el('button', 'gameadmin-refresh-btn', T('where_you_live.choose'));
    btn.setAttribute('data-start', s.id);
    btn.setAttribute('aria-label', T('chat.home_web.choose_this', { home: aOrAn(s.name) }));
    btn.disabled = s.free === 0 || asking !== null;
    btn.addEventListener('click', function () { chooseHome(s.id); });
    side.appendChild(btn);
    row.appendChild(side);
    return row;
  }

  // Paint the last answer: the home held here, or the choice; and the status line.
  function renderWhereYouLive(game) {
    if (game !== undefined) {
      var answer = readAnswer(game);
      if (!answer) return;
      shown = merged(answer, shown);
      inThisLanguage(answer);
      asking = null;
      if (waitTimer) { clearTimeout(waitTimer); waitTimer = null; }
    }
    var body = document.getElementById('where-body');
    if (!body) return; // the window is not built yet; the answer is kept for when it is
    body.textContent = '';
    var status = '';
    if (shown) {
      // What became of their home while they were away and the ship was full, or when the ship changed (0 days): the
      // desktop's `went_words`.
      if (shown.went) {
        var became = shown.went.days ? (!shown.plot ? 'went_none' : shown.went.kept ? 'went_new_kept' : 'went_new')
          : (!shown.plot ? 'moved_none' : shown.went.kept ? 'moved_new_kept' : 'moved_new');
        body.appendChild(el('p', '', T('where_you_live.' + became, { days: shown.went.days })));
      }
      if (shown.plot) {
        var held = heldName(shown);
        body.appendChild(el('h3', 'fleet-headline', T('where_you_live.held', { home: aOrAn(held.name), plot: homeWords(shown.plot.id, shown.plot.number) })));
        if (held.sentence) body.appendChild(el('p', 'gameadmin-hint', held.sentence));
        if (shown.guests) body.appendChild(whoPart());
        if (shown.owner) body.appendChild(ownPart());
      } else {
        body.appendChild(el('h3', 'fleet-headline', T('where_you_live.no_home_here')));
        if (shown.own_home) body.appendChild(ownPart());
        else if (shown.held_for_you) body.appendChild(el('p', '', T('home_map.held_for_you', { held: addressOf(shown.held_for_you) })));
        else if (!shown.open) body.appendChild(el('p', '', T('where_you_live.refused_not_open')));
        // Said before one is picked, as on the Your home page's map.
        var canPick = !shown.own_home && (shown.open || shown.held_for_you);
        if (shown.may_reset && canPick) body.appendChild(el('p', '', T('home_map.may_reset')));
        // While homes are not open and none is held for them there is nothing to choose, and nothing here asks to.
        if (canPick && shown.starts.length) {
          shown.starts.forEach(function (s) { body.appendChild(startRow(s)); });
          var choosing = el('p', 'gameadmin-hint', T('chat.home_web.choosing'));
          choosing.style.marginTop = 'var(--space-sm)';
          body.appendChild(choosing);
        } else if (canPick && !shown.refused) {
          body.appendChild(el('p', 'gameadmin-hint', T('where_you_live.none_offered')));
        }
      }
      if (shown.away_days) body.appendChild(el('p', 'gameadmin-hint', T('where_you_live.away_rule', { days: shown.away_days })));
      if (shown.refused) status = (i18n.getLanguage() === 'en' && shown.message) || T('where_you_live.refused_' + shown.refused);
      else if (shown.chose && shown.plot) {
        status = T('where_you_live.chosen');
        if (shown.may_reset) status = i18n.t('common.two_sentences', { first: status, second: T('home_map.may_reset_short') });
      } else if (shown.gave_back && !shown.plot) status = T('where_you_live.own_gave_back');
    }
    if (asking === 'request') status = T('where_you_live.asking');
    else if (asking === TELLING) status = T('household.who_telling');
    else if (asking) status = T('chat.home_web.asking_for', { home: aOrAn(startName(asking)) });
    setStatus(status);
  }

  function openWhereYouLive() {
    var overlay = document.getElementById('where-overlay') || buildOverlay();
    overlay.classList.add('open');
    opening = givingBack = false;
    renderWhereYouLive();
    requestHome();
  }

  function closeWhereYouLive() {
    var overlay = document.getElementById('where-overlay');
    if (overlay) overlay.classList.remove('open');
  }

  window.openWhereYouLive = openWhereYouLive;
  window.closeWhereYouLive = closeWhereYouLive;
  window.renderWhereYouLive = renderWhereYouLive;
})();
