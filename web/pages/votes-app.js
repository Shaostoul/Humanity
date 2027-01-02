// Moved out of web/pages/votes.html (2026-11-20) so the site's Content-Security-Policy can refuse
// inline script (docs/PRIORITIES.md item 6b). It runs at the same place in the page as before.
    'use strict';
    // The desktop's Votes (src/gui/pages/votes.rs), its parts in its order. Every proposal is
    // asked for once; the two tab rows choose among them here, as the desktop's do.
    let activeScope = '';
    let activeFilter = 'open';
    let proposals = null; // [{ row, title, body, tally, question }], null until the server has answered
    // Questions with answers of their own (votes-open.js), loaded when there is one, or a ready one to open.
    let openVotes = null, ready = { votes: [], said: function (text) { return text; } }, mayOpen = false;
    const readyEl = document.getElementById('gov-ready');
    const listEl = document.getElementById('proposal-list');
    const statusEl = document.getElementById('gov-status');

    document.getElementById('gov-scopes').addEventListener('change', function (e) {
      activeScope = ['', 'local', 'civilization'][e.detail] || '';
      showProposals();
    });
    document.getElementById('gov-filters').addEventListener('change', function (e) {
      activeFilter = e.detail === 1 ? 'all' : 'open';
      showProposals();
    });
    document.getElementById('gov-refresh').addEventListener('click', function () { loadKinds().then(loadProposals); });

    function el(tag, cls, text) {
      const e = document.createElement(tag);
      if (cls) e.className = cls;
      if (text !== undefined) e.textContent = text;
      return e;
    }
    function setStatus(text, kind) {
      statusEl.textContent = text || '';
      statusEl.className = 'gov-status' + (kind ? ' ' + kind : '');
    }

    function fmtTime(ms) {
      try { return new Date(ms).toLocaleString(); } catch(_) { return String(ms); }
    }

    /** [open for votes, "closes in 4d"]: votes.rs fmt_window. */
    function windowWords(opensAt, closesAt, now) {
      function span(ms) {
        const mins = Math.floor(ms / 60000);
        if (mins >= 2880) return i18n.t('votes.span_days', { n: Math.floor(mins / 1440) });
        if (mins >= 120) return i18n.t('votes.span_hours', { n: Math.floor(mins / 60) });
        return i18n.t('votes.span_minutes', { n: Math.max(1, mins) });
      }
      if (now < opensAt) return [false, i18n.t('votes.opens_in', { time: span(opensAt - now) })];
      if (now < closesAt) return [true, i18n.t('votes.closes_in', { time: span(closesAt - now) })];
      return [false, i18n.t('votes.closed')];
    }

    /** What a row says after its title: when it closes, how many voted, and how it stands. */
    function metaWords(windowLabel, tally) {
      let meta = windowLabel;
      if (tally) {
        meta += ' \u00b7 ' + i18n.tn('votes.votes_count', tally.vote_count);
        if (typeof tally.quorum_met === 'boolean' && typeof tally.passing === 'boolean') {
          meta += ' \u00b7 ' + i18n.t(!tally.quorum_met ? 'votes.verdict_below_quorum'
            : tally.passing ? 'votes.verdict_passing' : 'votes.verdict_not_passing');
        }
      }
      return meta;
    }

    /** The three weights as bars, their sum, and how many votes it needs. */
    function drawTally(box, tally) {
      if (!tally) { box.replaceChildren(); return; }
      const grid = el('div', 'gov-tally');
      [['yes', tally.yes_weight], ['no', tally.no_weight], ['abstain', tally.abstain_weight]].forEach(function (r) {
        grid.appendChild(el('span', '', i18n.t('votes.' + r[0])));
        const meter = el('div', 'gov-meter'), part = el('i', r[0]);
        part.style.width = (tally.total_weight > 0 ? r[1] / tally.total_weight * 100 : 0) + '%';
        meter.append(part, el('b', '', r[1].toFixed(2)));
        grid.appendChild(meter);
      });
      const parts = [grid, el('div', 'gov-small', i18n.tn('votes.tally_summary', tally.vote_count, { weight: tally.total_weight.toFixed(2) }))];
      if (typeof tally.quorum_fraction === 'number' && typeof tally.electorate === 'number') {
        const needed = Math.max(1, Math.ceil(tally.quorum_fraction * tally.electorate));
        parts.push(el('div', 'gov-small', i18n.t('votes.quorum', { needed: needed, electorate: tally.electorate, n: tally.vote_count })));
      }
      box.replaceChildren.apply(box, parts);
    }

    /* ── Proposal titles ──────────────────────────────────────────────────
     * /api/v2/proposals returns the INDEX row: type, scope, dates, DID and
     * object id. The title and body a person actually reads live only inside
     * the signed CBOR payload, so this page used to head each card with the
     * proposal_type ("local_rule") and fill its body with an object id. Native
     * has always decoded them (payload_texts in src/gui/pages/votes.rs);
     * only this page did not.
     *
     * Fixed on the CLIENT with ONE extra bulk request, not by teaching the
     * relay to decode payloads in its proposals query: that query runs on the
     * single writer connection, so a blob read plus CBOR decode per proposal
     * would sit on the relay's only write path behind a public endpoint.
     * The market pages already join signed payloads exactly this way.
     */
    var _payloadCbor = null;
    async function cborMod() {
      if (!_payloadCbor) _payloadCbor = await import('/shared/canonical-cbor.js');
      return _payloadCbor;
    }
    function b64Bytes(b64) {
      var bin = atob(String(b64 || ''));
      var out = new Uint8Array(bin.length);
      for (var i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
      return out;
    }
    /** object_id -> {title, body, payload} for every proposal object, best effort. */
    async function loadProposalTexts() {
      var texts = {};
      try {
        var cbor = await cborMod();
        var rows = await window.HumOS.pq.listObjects({ type: 'proposal_v1', limit: 500 });
        (rows || []).forEach(function (row) {
          var id = row.object_id || row.id;
          if (!id || !row.payload_b64) return;
          try {
            var m = cbor.decodeCanonicalCbor(b64Bytes(row.payload_b64));
            texts[id] = {
              title: m && typeof m.title === 'string' ? m.title : '',
              body: m && typeof m.body === 'string' ? m.body : '',
              payload: m,
            };
          } catch (_e) { /* one unreadable payload must not blank the page */ }
        });
      } catch (e) {
        // A federated relay may not serve the objects query. Cards then fall
        // back to the type heading, which is what they showed before.
        console.warn('votes: could not load proposal texts', e);
      }
      return texts;
    }

    async function loadProposals() {
      setStatus(i18n.t('votes.loading'));
      try {
        const got = await Promise.all([window.HumOS.pq.listProposals({ limit: 100 }), loadProposalTexts()]);
        const texts = got[1];
        // A server without this list answers "not found", with an error instead of the list.
        if (!Array.isArray(got[0])) throw new Error(i18n.t('votes.no_list'));
        if (mayOpen || got[0].some(function (row) { return row.proposal_type === 'open_question'; })) {
          openVotes = await import('/pages/votes-open.js');
          ready = await openVotes.load();
        }
        const key = await myKey();
        proposals = await Promise.all(got[0].map(async function (row) {
          const said = texts[row.proposal_object_id] || {};
          const question = openVotes && row.proposal_type === 'open_question' ? openVotes.readQuestion(said.payload) : null;
          let tally = null;
          try { tally = await window.HumOS.pq.getProposalTally(row.proposal_object_id, question ? key : ''); } catch (_) { /* the row shows without its count */ }
          return { row: row, title: said.title || i18n.t('votes.untitled'), body: said.body || '', tally: tally, question: question };
        }));
        setStatus('');
        showProposals();
      } catch (err) {
        setStatus(i18n.t('votes.load_failed', { error: String(err && err.message || err) }), 'err');
      }
    }

    /** The proposals the two tab rows choose, each a row that opens; those open stay open. */
    function showProposals() {
      if (!proposals) return;
      const folds = [...listEl.querySelectorAll('.hos-fold')];
      const opened = new Set(folds.filter(function (d) { return d.open; }).map(function (d) { return d.dataset.pid; }));
      const shown = new Set(folds.map(function (d) { return d.dataset.pid; }));
      const now = Date.now(), rows = [];
      // Nothing to vote on, whichever server's: what the page is good for, and the first thing to do.
      const nothingOpen = !proposals.some(function (p) { return windowWords(Number(p.row.opens_at) || 0, Number(p.row.closes_at), now)[0]; });
      if (openVotes) openVotes.drawReady(readyEl, mayOpen ? ready.votes : [], proposals, ready.said, openReady);
      if (nothingOpen) rows.push(hosEmptyPage({ picture: 'page_votes', words: 'votes.empty_words', button: { words: 'votes.new_proposal', hint: 'votes.toggle_form_hint', press: function () { proposeToggle.click(); } } }));
      proposals.forEach(function (p) {
        const w = p.question ? openVotes.windowWords(p, now) : windowWords(Number(p.row.opens_at) || 0, Number(p.row.closes_at), now);
        if (activeScope && p.row.scope !== activeScope) return;
        // What waits for an open one is listed with it, to look at.
        if (activeFilter === 'open' && !w[0] && !p.question) return;
        const id = p.row.proposal_object_id;
        rows.push(p.question ? openRow(p, w[0], w[1], shown.has(id) ? opened.has(id) : w[0]) : proposalRow(p, w[0], w[1], opened.has(id)));
      });
      if (!rows.length) rows.push(el('p', 'gov-small', i18n.t('votes.no_match')));
      listEl.replaceChildren.apply(listEl, rows);
      showMyVotes();
    }

    /** A question with answers of its own: the same row, and inside it what votes-open.js draws. */
    function openRow(p, isOpen, windowLabel, opened) {
      const row = el('details', 'hos-fold gov-open');
      row.dataset.pid = p.row.proposal_object_id;
      row.open = opened;
      const head = el('summary'), inside = el('div', 'gov-in'), box = el('div');
      head.append(el('span', 'gov-chip ' + (isOpen ? 'open' : 'waits'), i18n.t(isOpen ? 'votes.chip_open' : 'open_votes.chip_waits')),
        el('span', 'gov-small', scopeWords(p.row.scope)), el('span', 'gov-name', ready.said(p.title)), el('span', 'gov-meta', windowLabel));
      inside.append(box, el('p', 'gov-status'));
      row.append(head, inside);
      openVotes.drawQuestion(box, p, proposals, ready.said, {}, Date.now());
      if (isOpen) myIdentity().then(function (me) {
        if (me) openVotes.drawQuestion(box, p, proposals, ready.said, { vote: function (choice) { castVote(p, choice, row); } }, Date.now());
        else row.querySelector('.gov-status').textContent = i18n.t('votes.web_sign_in_vote');
      });
      return row;
    }

    function proposalRow(p, isOpen, windowLabel, opened) {
      const id = p.row.proposal_object_id;
      const row = el('details', 'hos-fold');
      row.dataset.pid = id;
      row.open = opened;
      const head = el('summary');
      const meta = el('span', 'gov-meta', metaWords(windowLabel, p.tally));
      meta.dataset.tipDesc = i18n.t('votes.closes_at', { time: fmtTime(Number(p.row.closes_at)) });
      head.append(el('span', 'gov-chip' + (isOpen ? ' open' : ''), i18n.t(isOpen ? 'votes.chip_open' : 'votes.chip_closed')),
        el('span', 'gov-small', scopeWords(p.row.scope)), el('span', 'gov-name', p.title), meta);
      const inside = el('div', 'gov-in');
      if (p.body) inside.appendChild(el('div', 'gov-body', p.body));
      inside.appendChild(el('div', 'gov-by', i18n.t('votes.type_proposer', { type: typeWords(p.row.proposal_type), proposer: p.row.proposer_did })));
      const tally = el('div', 'gov-tally-wrap');
      drawTally(tally, p.tally);
      inside.appendChild(tally);
      if (isOpen) {
        const votes = el('div', 'gov-line gov-votes');
        [['yes', 'vote_yes'], ['no', 'vote_no'], ['abstain', 'abstain']].forEach(function (c) {
          const b = el('button', 'hos-button secondary', i18n.t('votes.' + c[1]));
          b.type = 'button';
          b.dataset.choice = c[0];
          b.dataset.tipDesc = i18n.t('votes.' + c[1] + '_hint');
          b.addEventListener('click', function () { castVote(p, c[0], row); });
          votes.appendChild(b);
        });
        votes.appendChild(el('span', 'gov-small', i18n.t('votes.votes_final')));
        inside.appendChild(votes);
      }
      inside.appendChild(el('p', 'gov-status'));
      row.append(head, inside);
      return row;
    }

    /* \u2500\u2500 Real voting: Dilithium3-signed vote_v1 objects \u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500
     * Path: seed from localStorage (pq-relay-auth.js getPqIdentity) \u2192
     * KAT-locked Dilithium3 derivation (/chat/pq.js) \u2192 canonical CBOR
     * object build (pq-object.js, locked byte-for-byte to the Rust relay
     * by `just vote-kat`) \u2192 POST /api/v2/objects. The relay verifies the
     * signature and tallies the FIRST vote per (proposal, voter). */

    let _pqmods = null;
    async function pqMods() {
      if (_pqmods) return _pqmods;
      const [obj, noble] = await Promise.all([
        import('/shared/pq-object.js'),
        import('/shared/vendor/noble-pq.bundle.js'),
      ]);
      if (!noble.blake3) throw new Error(i18n.t('votes.bundle_failed'));
      const blake3 = function(d){ return noble.blake3.create({ dkLen: 32 }).update(d).digest(); };
      _pqmods = { obj: obj, blake3: blake3 };
      return _pqmods;
    }

    function hexToBytes(hex) {
      const a = new Uint8Array(hex.length / 2);
      for (let i = 0; i < a.length; i++) a[i] = parseInt(hex.substr(i * 2, 2), 16);
      return a;
    }

    // Cached identity promise: resolves { id, pub, fp } or null. fp = first
    // 16 bytes of BLAKE3(Dilithium pubkey) hex, the same author fingerprint
    // the relay stores, so my-vote tracking is keyed per identity. Only a
    // SUCCESSFUL load is cached: if the user signs in via Chat in another
    // tab and clicks vote again, we re-check instead of staying stuck on
    // "sign in first".
    let _me = null;
    function myIdentity() {
      // A look already under way is shared, but its "no key" is not: the key may have come since it began.
      const under = _me;
      return under ? under.then(function(r){ return r || (_me && _me !== under ? _me : lookForIdentity()); }) : lookForIdentity();
    }
    function lookForIdentity() {
      const look = (async function(){
        if (typeof window.getPqIdentity !== 'function') return null;
        const id = await window.getPqIdentity();
        if (!id) return null;
        const mods = await pqMods();
        const pub = hexToBytes(id.dilithiumPublicHex);
        const h = mods.blake3(pub);
        let fp = '';
        for (let i = 0; i < 16; i++) fp += h[i].toString(16).padStart(2, '0');
        return { id: id, pub: pub, fp: fp };
      })().catch(function(e){
        console.warn('votes: identity load failed', e);
        return null;
      });
      _me = look;
      look.then(function(r){ if (!r && _me === look) _me = null; });
      return look;
    }

    /** This person's public key in hex, '' without one: what the server says about them goes by it. */
    async function myKey() {
      const me = await myIdentity();
      return me ? me.id.dilithiumPublicHex : '';
    }

    // Votes are final; remember mine (per identity) so a reload keeps the label.
    function readMyVotes(fp) {
      try { return JSON.parse(localStorage.getItem('hum_gov_votes_' + fp) || '{}'); }
      catch (_e) { return {}; }
    }
    function recordMyVote(fp, proposalId, choice) {
      const m = readMyVotes(fp);
      m[proposalId] = { choice: choice, at: Date.now() };
      try { localStorage.setItem('hum_gov_votes_' + fp, JSON.stringify(m)); } catch (_e) {}
    }

    /** The words for a vote choice ("yes", "no", "abstain" on the wire). */
    function choiceWord(choice) {
      return i18n.has('votes.choice_' + choice) ? i18n.t('votes.choice_' + choice) : String(choice);
    }

    /** In place of the vote buttons: what was voted, or that this browser has no key to vote with. */
    function insteadOfVotes(row, words, cls) {
      const votes = row.querySelector('.gov-votes');
      if (votes) votes.replaceChildren(el('span', cls, words));
    }

    async function showMyVotes() {
      const me = await myIdentity();
      const votes = me ? readMyVotes(me.fp) : {};
      listEl.querySelectorAll('.hos-fold').forEach(function (row) {
        const v = votes[row.dataset.pid];
        if (v && v.choice) insteadOfVotes(row, i18n.t('votes.your_vote', { choice: choiceWord(v.choice) }), 'gov-mine');
        else if (!me) insteadOfVotes(row, i18n.t('votes.web_sign_in_vote'), 'gov-small');
      });
    }

    /** What signs for `me`, as the object builders ask for it. */
    function signer(me) {
      return async function (bytes) {
        const sig = await window.pqSignMessage(me.id.dilithiumSecret, bytes);
        if (!sig) throw new Error(i18n.t('votes.signing_failed'));
        return sig;
      };
    }

    /** Open the ready-made vote `id` and those that wait for it: signed with this person's key, one after another. */
    async function openReady(id) {
      readyEl.querySelectorAll('button').forEach(function (b) { b.disabled = true; });
      setStatus(i18n.t('open_votes.opening'));
      let failed = null;
      try {
        const me = await myIdentity(), mods = await pqMods();
        if (!me) throw new Error(i18n.t('votes.web_sign_in_vote'));
        const there = openVotes.known(proposals);
        await openVotes.openAll(openVotes.toSend(ready.votes, id, there), there, async function (question) {
          const built = await mods.obj.buildOpenQuestion({ question: question, authorPublicKey: me.pub, sign: signer(me), blake3: mods.blake3 });
          await window.HumOS.pq.postObject(built.submission);
          return built.objectId;
        });
      } catch (err) {
        failed = err;
      }
      await loadProposals(); // what did go out is open, whatever came after it
      if (failed) setStatus(i18n.t('votes.proposal_failed', { error: String(failed.message || failed) }), 'err');
      else setStatus(i18n.t('open_votes.opened_ok'), 'ok');
    }

    async function castVote(p, choice, row) {
      const proposalId = p.row.proposal_object_id;
      const st = row.querySelector('.gov-status');
      const buttons = row.querySelectorAll('.gov-votes button, .gov-choose');
      const say = function (words, kind) { st.textContent = words; st.className = 'gov-status' + (kind ? ' ' + kind : ''); };
      buttons.forEach(function(b){ b.disabled = true; });
      say(i18n.t('votes.checking_identity'));
      try {
        const me = await myIdentity();
        if (!me) { say(''); insteadOfVotes(row, i18n.t('votes.web_sign_in_vote'), 'gov-small'); return; }
        say(i18n.t('votes.signing_vote'));
        const mods = await pqMods();
        const built = await mods.obj.buildVoteV1({
          proposalId: proposalId,
          choice: choice,
          answers: p.question ? p.question.choices.map(function (c) { return c.id; }) : undefined,
          authorPublicKey: me.pub,
          sign: signer(me),
          blake3: mods.blake3,
        });
        say(i18n.t('votes.submitting_vote'));
        await window.HumOS.pq.postObject(built.submission);
        if (p.question) {
          p.tally = await window.HumOS.pq.getProposalTally(proposalId, me.id.dilithiumPublicHex);
          showProposals();
          const now = listEl.querySelector('[data-pid="' + proposalId + '"] .gov-status');
          if (now) { now.textContent = i18n.t('open_votes.voted_ok'); now.className = 'gov-status ok'; }
          return;
        }
        recordMyVote(me.fp, proposalId, choice);
        insteadOfVotes(row, i18n.t('votes.your_vote', { choice: choiceWord(choice) }), 'gov-mine');
        // The server keeps the first vote per person and answers a second one the same way, so the
        // words say so, as the desktop's do.
        say(i18n.t('votes.vote_submitted'), 'ok');
        refreshTally(p, row);
      } catch (err) {
        say(i18n.t('votes.vote_failed', { error: String(err && err.message || err) }), 'err');
        buttons.forEach(function(b){ b.disabled = false; });
      }
    }

    async function refreshTally(p, row) {
      try {
        p.tally = await window.HumOS.pq.getProposalTally(p.row.proposal_object_id);
        drawTally(row.querySelector('.gov-tally-wrap'), p.tally);
        row.querySelector('.gov-meta').textContent = metaWords(windowWords(Number(p.row.opens_at) || 0, Number(p.row.closes_at), Date.now())[1], p.tally);
      } catch (_e) { /* tally refresh is best-effort; the vote itself succeeded */ }
    }

    /* ── New proposal: Dilithium3-signed proposal_v1 objects ────────
     * Web mirror of the native form (src/gui/pages/votes.rs, the
     * "New proposal" card + build_proposal). Same identity path, same builder
     * shape and the same canonical CBOR payload the relay indexes in
     * storage/governance.rs::index_proposal, so a proposal made here is
     * indistinguishable from one made in the app. */

    const TITLE_MAX = 200;
    const BODY_MAX = 8000;

    const proposeForm = document.getElementById('propose-form');
    const proposeToggle = document.getElementById('toggle-propose');
    const proposeStatus = document.getElementById('propose-status');
    const proposeNote = document.getElementById('propose-identity-note');
    const proposeSubmit = document.getElementById('prop-submit');
    const fTitle = document.getElementById('prop-title');
    const fBody = document.getElementById('prop-body');
    const fType = document.getElementById('prop-type');
    const fScope = document.getElementById('prop-scope');
    const fNoKinds = document.getElementById('prop-no-kinds');
    const fDays = document.getElementById('prop-days'); // 1 to 30, the desktop's slider
    const fDaysSaid = document.getElementById('prop-days-said');
    let canSign = false, sending = false;

    function showDays() {
      fDaysSaid.textContent = fDays.value + ' ' + i18n.t('votes.days_unit');
      if (window.HosWidgets) window.HosWidgets.sliderFill(fDays);
    }
    /** Submit is on once there is a key, a kind, a title and a body (the desktop's `ready`). */
    function showReady() {
      proposeSubmit.disabled = !canSign || sending || !chosenKind() || !fTitle.value.trim() || !fBody.value.trim();
    }
    fDays.addEventListener('input', showDays);
    [fTitle, fBody].forEach(function (f) { f.addEventListener('input', showReady); });

    function fillSelect(sel, pairs) {
      pairs.forEach(function(pair){
        const opt = document.createElement('option');
        opt.value = pair[0];
        opt.textContent = pair[1];
        sel.appendChild(opt);
      });
    }

    /* The kinds of proposal this server takes (GitHub issue 15, 2026-12-17): GET
     * /api/v2/proposal-types serves the rows of the server's
     * data/governance/proposal_types.ron, the list the desktop's form reads too
     * (src/gui/pages/votes.rs, ProposalKind). Both forms offered three kinds
     * written in their code while the file has nine. A kind's scope is its own,
     * said beside it (there is no separate Scope choice, which could only pair a
     * kind with the wrong voters), and it starts the voting window at the kind's
     * own. Its words: votes.type_<id>, else the server's own description (a
     * kind a server owner added), else the id. */
    let proposalKinds = [];
    function typeWords(id) {
      const key = 'votes.type_' + id;
      if (i18n.has(key)) return i18n.t(key);
      const k = proposalKinds.find(function(x){ return x.id === id; });
      return (k && typeof k.description === 'string' && k.description.trim()) || id;
    }
    function scopeWords(scope) {
      return i18n.t(scope === 'local' ? 'votes.scope_local' : 'votes.scope_civilization');
    }
    function chosenKind() {
      return proposalKinds.find(function(k){ return k.id === fType.value; }) || null;
    }
    function showChosenKind(setDays) {
      const k = chosenKind();
      fScope.textContent = k ? i18n.t('votes.kind_scope', { scope: scopeWords(k.scope) }) : '';
      if (k && setDays) {
        const days = Math.round(Number(k.default_duration_ms) / 86400000);
        fDays.value = String(Math.min(30, Math.max(1, Number.isFinite(days) ? days : 7)));
      }
      showDays();
      showReady();
    }
    async function loadKinds() {
      let kinds = [];
      try {
        const key = await myKey();
        const res = await fetch('/api/v2/proposal-types' + (key ? '?key=' + key : ''));
        const served = res.ok ? await res.json() : null;
        mayOpen = !!served && served.may_open === true;
        if (served && Array.isArray(served.types)) {
          kinds = served.types.filter(function(k){ return k && typeof k.id === 'string' && typeof k.scope === 'string'; });
        }
      } catch (_e) { /* the form says the server did not say */ }
      const before = fType.value;
      proposalKinds = kinds;
      fType.innerHTML = '';
      fillSelect(fType, kinds.map(function(k){ return [k.id, typeWords(k.id)]; }));
      fType.hidden = !kinds.length;
      const kept = kinds.some(function(k){ return k.id === before; });
      if (kept) fType.value = before;
      fNoKinds.hidden = kinds.length > 0;
      showChosenKind(!kept);
    }
    fType.addEventListener('change', function(){ showChosenKind(true); });

    function setProposeStatus(text, kind) {
      proposeStatus.textContent = text || '';
      proposeStatus.className = 'gov-status' + (kind ? ' ' + kind : '');
    }

    // Gate the submit button on an identity, using the SAME cached myIdentity()
    // path the vote buttons use. Re-run every time the form is opened: a user
    // who signs in via Chat in another tab should not have to reload this one
    // (myIdentity only caches successes, so a re-check is cheap and truthful).
    let identityTurn = 0;
    async function refreshProposeIdentity() {
      const turn = ++identityTurn;
      canSign = false;
      showReady();
      proposeNote.hidden = false;
      proposeNote.className = 'gov-small';
      proposeNote.textContent = i18n.t('votes.checking_identity');
      const mine = !!(await myIdentity());
      if (turn !== identityTurn) return; // the form was opened again since; that look answers
      canSign = mine;
      proposeNote.hidden = canSign;
      proposeNote.className = 'gov-warn';
      proposeNote.textContent = canSign ? '' : i18n.t('votes.web_sign_in_propose');
      showReady();
    }

    proposeToggle.addEventListener('click', function(){
      const opening = proposeForm.hidden;
      proposeForm.hidden = !opening;
      proposeToggle.textContent = opening ? i18n.t('votes.close_form') : i18n.t('votes.new_proposal');
      if (opening) {
        setProposeStatus('');
        loadKinds();
        refreshProposeIdentity();
        fTitle.focus();
      }
    });

    // Returns { title, body, type, scope, days } or null (after showing why).
    function readProposalForm() {
      const title = fTitle.value.trim();
      const body = fBody.value.trim();
      const days = Number(fDays.value);
      const kind = chosenKind();
      if (!kind) { setProposeStatus(i18n.t('votes.no_kinds'), 'err'); fType.focus(); return null; }
      if (!title) { setProposeStatus(i18n.t('votes.err_title_missing'), 'err'); fTitle.focus(); return null; }
      if (title.length > TITLE_MAX) {
        setProposeStatus(i18n.t('votes.err_title_long', { n: title.length, max: TITLE_MAX }), 'err');
        fTitle.focus();
        return null;
      }
      if (!body) { setProposeStatus(i18n.t('votes.err_body_missing'), 'err'); fBody.focus(); return null; }
      if (body.length > BODY_MAX) {
        setProposeStatus(i18n.t('votes.err_body_long', { n: body.length, max: BODY_MAX }), 'err');
        fBody.focus();
        return null;
      }
      return { title: title, body: body, type: kind.id, scope: kind.scope, days: days };
    }

    proposeForm.addEventListener('submit', function(ev){
      ev.preventDefault();
      submitProposal();
    });

    async function submitProposal() {
      const fields = readProposalForm();
      if (!fields) return;
      sending = true;
      showReady();
      setProposeStatus(i18n.t('votes.checking_identity'));
      try {
        const me = await myIdentity();
        if (!me) {
          setProposeStatus('');
          await refreshProposeIdentity(); // says why, with the button off: there is nothing to retry
          return;
        }
        setProposeStatus(i18n.t('votes.signing_proposal'));
        const mods = await pqMods();
        const built = await mods.obj.buildProposalV1({
          proposalType: fields.type,
          scope: fields.scope,
          title: fields.title,
          body: fields.body,
          windowDays: fields.days,
          authorPublicKey: me.pub,
          sign: signer(me),
          blake3: mods.blake3,
        });
        setProposeStatus(i18n.t('votes.submitting_proposal'));
        await window.HumOS.pq.postObject(built.submission);
        setProposeStatus('');
        fTitle.value = '';
        fBody.value = '';
        proposeForm.hidden = true;
        proposeToggle.textContent = i18n.t('votes.new_proposal');
        // The new proposal is open, so it shows under either filter.
        await loadProposals();
        setStatus(i18n.t('votes.proposal_submitted'), 'ok');
      } catch (err) {
        setProposeStatus(i18n.t('votes.proposal_failed', { error: String(err && err.message || err) }), 'err');
      } finally {
        sending = false;
        showReady();
      }
    }

    showDays();
    loadKinds().then(loadProposals); // a proposal's kind is named by the list
