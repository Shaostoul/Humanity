// The web Market page's script (pages/market.html): the signed Directory and the classified listings with their reviews and ratings, the categories beside both, and what you open in its list's place, as the app draws them (src/gui/pages/market.rs).
// The listings ride ONE signed-in socket (/shared/market-session.js); the Directory reads /api/v2/objects and decodes its CBOR here (native: market_directory.rs).
// A buyer reaches a seller through an encrypted direct message in web chat (Message Seller), as in the app. In the game nothing is bought or sold (docs/design/ship-stores.md).
const API_BASE = '';
// marketSession and marketMyKey are /shared/market-session.js's.
let marketListings = [];
let marketMyRole = '';
/** Whether this identity's role may publish classifieds listings (set on peer_list). */
var marketCanList = false;
/** The group chosen in the categories' list, by its label ('' shows every one): the Directory and the
 *  Classifieds both show only it, as in the app. */
var marketCategory = '';
/** Have the listings come yet? Until they have, the page says so instead of "No listings". */
var marketListed = false;
/** Cache of seller ratings: { [seller_key]: { avg: number, count: number } } */
const sellerRatings = {};
/** Cache of reviews per listing: { [listing_id]: ReviewData[] } */
const listingReviews = {};
/* Categorical badge palette for the need-shaped vocabulary in
 * /data/market/categories.json, keyed by lowercase id. Labels pass through
 * toLowerCase() so both sides of the id/label pair resolve. Mirrors the
 * native palette in src/gui/pages/market.rs::category_color. */
const CATEGORY_COLORS = {
  food:'#3c963c', water:'#3c91af', shelter:'#8b7765', energy:'#b48c32',
  health:'#be556e', care:'#c878a0', clothing:'#966ebe', tools:'#4682b4',
  materials:'#a08255', repair:'#cd7d3c', transport:'#8c50a0', growing:'#6eaa50',
  education:'#5a64c8', communication:'#3296c8', services:'#c86450',
  emergency:'#d24638', other:'#787882'
};
function categoryColor(cat) {
  return CATEGORY_COLORS[String(cat || '').toLowerCase()] || CATEGORY_COLORS.other;
}

/** A group's badge, filled with its colour (widgets::badge and badge_sm). */
function categoryBadge(cat, small) {
  return '<span class="hos-badge' + (small ? ' sm' : '') + '" style="background:' + categoryColor(cat) + '">' + escHtml(dirCategoryLabel(cat)) + '</span>';
}

/* The groups, from the same file the app and the relay's check read. */
var MARKET_CATEGORIES = [];
function loadMarketCategories() {
  drawMarketCategories();
  fetch('/data/market/categories.json', { cache: 'no-cache' })
    .then(function(r) { return r.json(); })
    // `shown` is a group's name in the reader's language; `label`, the English one, is what a listing carries.
    .then(function(j) { return i18n.texts('market/categories.json', JSON.parse(JSON.stringify(j))).then(function(own) { return [j, own]; }); })
    .then(function(got) {
      var j = got[0], own = (got[1] && got[1].categories) || [];
      if (!j || !Array.isArray(j.categories) || !j.categories.length) return;
      MARKET_CATEGORIES = j.categories.map(function(c, i) {
        var w = own[i] && own[i].id === c.id ? own[i] : c;
        return { id: c.id, label: c.label, shown: w.label, desc: w.desc };
      });
      drawMarketCategories();
      // Both lists show a group's label for the id its rows carry, so they are drawn again.
      renderDirectory();
      renderMarketListings();
    })
    .catch(function() { /* every group still shows, under All */ });
}

/** The categories' list (widgets::sidebar_nav), and the same groups in the listing form. */
function drawMarketCategories() {
  var rail = document.getElementById('market-categories');
  if (rail) {
    rail.innerHTML = [{ label: '' }].concat(MARKET_CATEGORIES).map(function(c) {
      return '<button type="button" class="hos-button ghost" data-group="' + escHtml(c.label) + '" ' + hosOn.attr('click', 'chooseMarketCategory(' + hosArg(c.label) + ')') + ' data-i18n-tip="market.category_hint">' + escHtml(c.shown || c.label || i18n.t('market.all')) + '</button>';
    }).join('');
    i18n.apply(rail);
    chooseMarketCategory(marketCategory);
  }
  var pick = document.getElementById('listing-category');
  if (!pick) return;
  var had = pick.value;
  pick.textContent = '';
  MARKET_CATEGORIES.forEach(function(c) {
    var o = document.createElement('option');
    o.value = c.label;
    o.textContent = c.shown || c.label;
    if (c.desc) o.title = c.desc;
    pick.appendChild(o);
  });
  if (had) pick.value = had;
}

/** Show one group, or every one (''). The buttons stay, so the one pressed keeps the keyboard. */
function chooseMarketCategory(label) {
  marketCategory = label;
  document.querySelectorAll('#market-categories button').forEach(function(b) {
    if (b.getAttribute('data-group') === label) b.setAttribute('aria-current', 'true');
    else b.removeAttribute('aria-current');
  });
  document.getElementById('market-section-real').dataset.group = label ? dirCategoryId(label) : '';
  renderDirectory();
  renderMarketListings();
}

/** What is open takes its list's place, as in the app ('dir' or 'listing'), the keyboard on its title. */
function marketOpen(part) {
  var box = document.getElementById(part + '-detail');
  document.getElementById(part + '-list').hidden = true;
  box.hidden = false;
  i18n.apply(box);
  box.querySelector('h1').focus({ preventScroll: true });
  window.scrollTo(0, 0);
}

/** Back to the list, the keyboard on the row that was opened. */
function marketClose(part, key) {
  var list = document.getElementById(part + '-list'), box = document.getElementById(part + '-detail');
  list.hidden = false;
  box.hidden = true;
  box.textContent = '';
  var row = Array.from(list.querySelectorAll('[data-open]')).find(function(e) { return e.getAttribute('data-open') === key; });
  if (row) row.focus();
}

// The listing form's quick price buttons (Free, Donations Welcome, Pay What You Want): the word,
// from en.json, into the price box. (Their handlers named document and i18n, which a data-on
// handler may not reach since BUG-331.)
function setListingPrice(key) {
  var el = document.getElementById('listing-price');
  if (el) el.value = i18n.t(key);
}


function escHtml(s) { return String(s||'').replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;'); }

/** A rating as five stars, its words for a screen reader. */
function renderStars(rating) {
  const val = Number(rating) || 0, full = Math.round(val);
  let html = '<span class="stars" role="img" aria-label="' + escHtml(i18n.t('market.rated', { rating: val.toFixed(1) })) + '">';
  for (let i = 0; i < 5; i++) html += '<span class="star' + (i < full ? ' on' : '') + '" aria-hidden="true">&#9733;</span>';
  return html + '</span>';
}

/** The five stars to press in a review. */
function renderStarSelector() {
  let html = '<span id="review-star-selector" class="stars" role="group" aria-label="' + escHtml(i18n.t('market.rating')) + '">';
  for (let i = 1; i <= 5; i++) {
    html += '<button type="button" class="star" ' + hosOn.attr('click', 'setReviewRating(' + hosNum(i) + ')') + ' ' + hosOn.attr('mouseenter', 'previewStars(' + hosNum(i) + ')') + ' ' + hosOn.attr('mouseleave', 'previewStars(0)') + ' aria-pressed="false" aria-label="' + escHtml(i18n.tn('market.star_count', i)) + '" data-i18n-tip="market.rate_star_hint">&#9733;</button>';
  }
  return html + '</span>';
}

let _reviewRating = 0;

function setReviewRating(n) {
  _reviewRating = n;
  previewStars(0);
  document.querySelectorAll('#review-star-selector button').forEach(function(s, i) { s.setAttribute('aria-pressed', i + 1 === n ? 'true' : 'false'); });
}

/** The stars under the pointer lit, or (0) the ones chosen. */
function previewStars(n) {
  document.querySelectorAll('#review-star-selector button').forEach(function(s, i) { s.classList.toggle('on', i < (n || _reviewRating)); });
}

/** Fetch seller rating via REST API and cache it. */
async function fetchSellerRating(sellerKey) {
  if (sellerRatings[sellerKey]) return sellerRatings[sellerKey];
  try {
    const res = await fetch(API_BASE + '/api/sellers/' + encodeURIComponent(sellerKey) + '/rating');
    if (res.ok) {
      const data = await res.json();
      sellerRatings[sellerKey] = { avg: data.avg_rating || 0, count: data.review_count || 0 };
      return sellerRatings[sellerKey];
    }
  } catch (e) { /* ignore */ }
  return { avg: 0, count: 0 };
}

/** Fetch reviews for a listing via REST API. */
async function fetchListingReviews(listingId) {
  try {
    const res = await fetch(API_BASE + '/api/listings/' + encodeURIComponent(listingId) + '/reviews');
    if (res.ok) {
      const data = await res.json();
      listingReviews[listingId] = data.reviews || [];
      const listing = marketListings.find(function(l) { return l.id === listingId; });
      if (listing) {
        sellerRatings[listing.seller_key] = { avg: data.avg_rating || 0, count: data.review_count || 0 };
      }
      return data;
    }
  } catch (e) { /* ignore */ }
  return { reviews: [], avg_rating: 0, review_count: 0 };
}

/** The Directory, the Classifieds or the real products (real-products.js draws those), as the app's tabs. */
function showMarketSection(section) {
  ['directory', 'marketplace', 'real'].forEach(function(s) {
    document.getElementById('market-section-' + s).hidden = s !== section;
    document.getElementById('market-nav-' + s).setAttribute('aria-selected', s === section ? 'true' : 'false');
  });
  if (section === 'directory') loadDirectory(false);
  else if (section === 'marketplace') renderMarketListings();
}

function handleMarketMessage(msg) {
  if (msg.type === 'listing_list') {
    marketListings = msg.listings || [];
    marketListed = true;
    marketSay('');
    var sellers = [];
    marketListings.forEach(function(l) {
      if (sellers.indexOf(l.seller_key) === -1) sellers.push(l.seller_key);
    });
    sellers.forEach(function(sk) {
      fetchSellerRating(sk).then(function() { renderMarketListings(); });
    });
    renderMarketListings();
  } else if (msg.type === 'listing_new') {
    if (msg.listing) {
      marketListings = marketListings.filter(function(l) { return l.id !== msg.listing.id; });
      marketListings.unshift(msg.listing);
      fetchSellerRating(msg.listing.seller_key);
      marketSay('');
      renderMarketListings();
    }
  } else if (msg.type === 'listing_updated') {
    if (msg.listing) {
      var idx = marketListings.findIndex(function(l) { return l.id === msg.listing.id; });
      if (idx >= 0) marketListings[idx] = msg.listing;
      else marketListings.unshift(msg.listing);
      renderMarketListings();
    }
  } else if (msg.type === 'listing_deleted') {
    if (msg.id) marketListings = marketListings.filter(function(l) { return l.id !== msg.id; });
    if (msg.id === _detailListingId) closeListingDetail(); // taken down while it was open here
    marketSay('');
    renderMarketListings();
  } else if (msg.type === 'review_created') {
    if (msg.review) {
      var lid = msg.review.listing_id;
      if (!listingReviews[lid]) listingReviews[lid] = [];
      listingReviews[lid] = listingReviews[lid].filter(function(r) { return r.id !== msg.review.id; });
      listingReviews[lid].unshift(msg.review);
      var listing = marketListings.find(function(l) { return l.id === lid; });
      if (listing) {
        delete sellerRatings[listing.seller_key];
        fetchSellerRating(listing.seller_key).then(function() {
          renderMarketListings();
        });
      }
      refreshDetailReviews(lid);
    }
  } else if (msg.type === 'review_deleted') {
    if (msg.listing_id && msg.review_id) {
      var lid2 = msg.listing_id;
      if (listingReviews[lid2]) {
        listingReviews[lid2] = listingReviews[lid2].filter(function(r) { return r.id !== msg.review_id; });
      }
      var listing2 = marketListings.find(function(l) { return l.id === lid2; });
      if (listing2) {
        delete sellerRatings[listing2.seller_key];
        fetchSellerRating(listing2.seller_key).then(function() {
          renderMarketListings();
        });
      }
      refreshDetailReviews(lid2);
    }
  } else if (msg.type === 'private' && msg.message) {
    marketPrivate(msg.message);
  }
}

/** The person's role, as the relay's listing gate reads it: staff (the owner too, /shared/roles.js),
 *  verified and donor may list for sale. Shows Create Listing where it applies. */
function marketTakeRole(role) {
  marketMyRole = role || '';
  marketCanList = HosRoles.isStaffRole(marketMyRole) || marketMyRole === 'verified' || marketMyRole === 'donor';
  document.getElementById('market-create-btn').hidden = !marketCanList;
  if (!marketCanList) closeListingForm();
}

/** Where the page stands with the server, over the listings: signing in, not signed in (and the way
 *  to Chat, which keeps this browser's identity), refused, or cut off. Signed in, it says nothing. */
function marketTakeState(st) {
  marketTakeRole(st.role);
  var bound = st.status === 'bound';
  if (!bound && st.status !== 'closed') marketListed = false;
  var words = bound ? ''
    : st.status === 'no_identity' ? i18n.t('market.sign_in_web')
    : st.status === 'refused' ? i18n.t('signin.refused', { why: st.refusal || '' })
    : st.status === 'closed' ? i18n.t('signin.lost_connection', { n: st.retryInSeconds || 5 })
    : i18n.t('signin.signing_in');
  document.getElementById('market-signin').hidden = !words;
  document.getElementById('market-signin').classList.toggle('market-warning', !bound && st.status !== 'connecting');
  document.getElementById('market-signin-words').textContent = words;
  document.getElementById('market-signin-chat').hidden = st.status !== 'no_identity';
  document.getElementById('market-signin-again').hidden = st.status !== 'refused' && st.status !== 'no_identity';
  document.getElementById('market-refresh-btn').hidden = !bound;
  document.getElementById('market-mine-row').hidden = !bound;
  if (!bound) document.getElementById('market-mine').checked = false;
  renderMarketListings();
}

/** One line on what was just asked of the server ("Publishing..."), gone once it answers. */
function marketSay(words) {
  var el = document.getElementById('market-said');
  if (!el) return;
  el.textContent = words;
  el.hidden = !words;
}

/** Refresh pressed: the listings again. */
function refreshListings() {
  marketSend({ type: 'listing_browse' });
}

/** The listing form, in the page over the listings as in the app: empty, or holding a listing to change. */
function openListingForm(editId) {
  var l = editId ? marketListings.find(function(x) { return x.id === editId; }) : null, of = l || {};
  document.getElementById('listing-edit-id').value = l ? editId : '';
  document.getElementById('listing-form-title').textContent = i18n.t(l ? 'market.edit_listing' : 'market.create_listing');
  document.getElementById('listing-submit').textContent = i18n.t(l ? 'common.save' : 'market.publish_button');
  [['title', ''], ['description', ''], ['price', ''], ['category', 'Other'], ['condition', 'N/A'], ['payment', ''], ['location', '']].forEach(function(f) {
    document.getElementById('listing-' + f[0]).value = of[f[0] === 'payment' ? 'payment_methods' : f[0]] || f[1];
  });
  document.getElementById('listing-title').classList.remove('market-wrong');
  document.getElementById('listing-form').hidden = false;
  document.getElementById('listing-title').focus();
}

/** + Create Listing opens the form, and closes it again. */
function toggleListingForm() {
  if (document.getElementById('listing-form').hidden) openListingForm('');
  else closeListingForm();
}

function editListing(id) {
  closeListingDetail();
  openListingForm(id);
}

function markListingSold(id) {
  marketSend({ type: 'listing_update', id: id, status: 'sold' });
  closeListingDetail();
}

function deleteListing(id) {
  if (!confirm(i18n.t('market.confirm_delete_listing'))) return;
  if (marketSend({ type: 'listing_delete', id: id })) marketSay(i18n.t('market.deleting_listing'));
  closeListingDetail();
}

/** The seller's name, or the start of their key where the server knows no name (market.rs seller_label). */
function sellerLabel(l) {
  if (l.seller_name) return l.seller_name;
  return l.seller_key ? String(l.seller_key).slice(0, 8) + '...' : i18n.t('market.anonymous');
}

/** One fact of a card: its label, muted, and its value. */
function marketFact(label, value) {
  return value ? '<div class="market-fact"><span>' + escHtml(label) + '</span> <span>' + escHtml(value) + '</span></div>' : '';
}

/** Currently displayed listing ID in detail modal (for live review updates). */
var _detailListingId = null;

/** A listing, in the list's place: its price, what it says, its seller, the reviews and Contact. */
function showListingDetail(id) {
  var l = marketListings.find(function(x) { return x.id === id; });
  if (!l) return;
  _detailListingId = id;
  var isMine = !!marketMyKey && l.seller_key === marketMyKey, sr = sellerRatings[l.seller_key];
  // Words by key (data/i18n/en.json, market.*); the hints ride data-i18n-tip, which marketOpen fills in.
  document.getElementById('listing-detail').innerHTML =
    '<button type="button" class="hos-button secondary" ' + hosOn.attr('click', 'closeListingDetail()') + ' data-i18n-tip="market.back_to_listings_hint">' + escHtml(i18n.t('market.back_to_listings')) + '</button>' +
    '<h1 tabindex="-1">' + escHtml(l.title) + '</h1>' +
    '<div class="market-line">' + categoryBadge(l.category) + statusBadge(l) + '</div>' +
    '<div class="market-figure">' + escHtml(l.price || i18n.t('market.price_on_request')) + '</div>' +
    '<div class="hos-card"><h2 class="market-label">' + escHtml(i18n.t('market.description')) + '</h2>' +
      '<div class="market-words">' + escHtml(l.description || i18n.t('market.no_description')) + '</div></div>' +
    '<div class="hos-card"><h2 class="market-label">' + escHtml(i18n.t('market.seller_information')) + '</h2>' +
      marketFact(i18n.t('market.seller_label'), sellerLabel(l)) +
      (sr && sr.count > 0 ? '<div class="market-fact">' + renderStars(sr.avg) + '<span class="market-small">' + escHtml(i18n.tn('market.review_count', sr.count)) + '</span></div>' : '') +
      marketFact(i18n.t('market.condition_label'), l.condition === 'N/A' ? '' : l.condition) +
      marketFact(i18n.t('market.payment_label'), l.payment_methods) +
      marketFact(i18n.t('market.location_label'), l.location) +
      marketFact(i18n.t('market.listed_label'), l.created_at ? new Date(l.created_at).toLocaleDateString() : '') + '</div>' +
    '<div class="hos-card"><h2 class="market-label" id="listing-reviews-title">' + escHtml(i18n.t('market.reviews')) + '</h2>' +
      '<div id="listing-reviews-list"><p class="market-small market-muted">' + escHtml(i18n.t('market.loading_reviews')) + '</p></div></div>' +
    '<div class="hos-card"><div class="market-line"><h2 class="market-label">' + escHtml(i18n.t('market.contact')) + '</h2>' +
      (!isMine && marketMyKey ? '<button type="button" class="hos-button secondary" ' + hosOn.attr('click', 'messageSeller(' + hosArg(l.id) + ')') + ' data-i18n-tip="market.message_seller_hint">' + escHtml(i18n.t('market.message_seller')) + '</button>' : '') + '</div>' +
      '<p class="market-small market-muted">' + i18n.html(isMine ? 'market.contact_note_own_web' : marketMyKey ? 'market.contact_note' : 'market.contact_note_signin') + '</p></div>' +
    (isMine || HosRoles.isStaffRole(marketMyRole) ? '<div class="market-line">' +
      (isMine ? '<button type="button" class="hos-button secondary" ' + hosOn.attr('click', 'editListing(' + hosArg(l.id) + ')') + ' data-i18n-tip="market.edit_listing_hint">' + escHtml(i18n.t('common.edit')) + '</button>' : '') +
      (isMine && l.status === 'active' ? '<button type="button" class="hos-button secondary" ' + hosOn.attr('click', 'markListingSold(' + hosArg(l.id) + ')') + ' data-i18n-tip="market.mark_sold_hint">' + escHtml(i18n.t('market.mark_sold')) + '</button>' : '') +
      '<button type="button" class="hos-button secondary" ' + hosOn.attr('click', 'deleteListing(' + hosArg(l.id) + ')') + ' data-i18n-tip="market.delete_listing_confirm_hint">' + escHtml(i18n.t('market.delete_listing')) + '</button></div>' : '');
  marketOpen('listing');
  fetchListingReviews(id).then(function(data) { if (_detailListingId === id) renderDetailReviews(id, data); });
}

/** The reviews inside an open listing: what people said, and the stars and words to add your own. */
function renderDetailReviews(listingId, data) {
  var container = document.getElementById('listing-reviews-list'), title = document.getElementById('listing-reviews-title');
  if (!container) return;
  var l = marketListings.find(function(x) { return x.id === listingId; });
  var reviews = data.reviews || listingReviews[listingId] || [];
  var canReview = !!marketMyKey && !(l && l.seller_key === marketMyKey) && !reviews.some(function(r) { return r.reviewer_key === marketMyKey; });
  title.textContent = reviews.length
    ? i18n.t('market.reviews_summary', { n: data.review_count || reviews.length, avg: (data.avg_rating || 0).toFixed(1) })
    : i18n.t('market.reviews');

  var sortSel = document.getElementById('review-sort-select'), held = !!sortSel && document.activeElement === sortSel, sortVal = sortSel ? sortSel.value : 'newest', sorted = reviews.slice();
  if (sortVal === 'highest') sorted.sort(function(a, b) { return b.rating - a.rating; });
  else if (sortVal === 'lowest') sorted.sort(function(a, b) { return a.rating - b.rating; });

  container.innerHTML =
    (sorted.length ? '' : '<p class="market-small market-muted">' + escHtml(i18n.t('market.no_reviews')) + '</p>') +
    sorted.map(function(r) {
      var mayDelete = r.reviewer_key === marketMyKey || HosRoles.isStaffRole(marketMyRole);
      return '<div class="market-review"><div class="market-line market-small">' + renderStars(r.rating) +
        '<span class="market-name">' + escHtml(r.reviewer_name || i18n.t('market.anonymous')) + '</span>' +
        '<span class="market-muted">' + escHtml(r.created_at ? new Date(r.created_at).toLocaleDateString() : '') + '</span>' +
        (mayDelete ? '<button type="button" class="hos-button secondary sm" ' + hosOn.attr('click', 'deleteReview(' + hosArg(listingId) + ',' + hosNum(r.id) + ')') + ' data-i18n-tip="market.delete_review_hint">' + escHtml(i18n.t('common.delete')) + '</button>' : '') + '</div>' +
        (r.comment ? '<p class="market-small market-words">' + escHtml(r.comment) + '</p>' : '') + '</div>';
    }).join('') +
    (canReview ? '<div class="market-line"><span class="market-small market-muted">' + escHtml(i18n.t('market.rate_label')) + '</span>' + renderStarSelector() + '</div>' +
      '<div class="market-line"><input type="text" class="hos-text" id="review-comment" maxlength="2000" aria-label="' + escHtml(i18n.t('market.comment')) + '" placeholder="' + escHtml(i18n.t('market.review_comment')) + '" data-i18n-tip="market.review_comment_hint">' +
      '<button type="button" class="hos-button secondary" ' + hosOn.attr('click', 'submitReview(' + hosArg(listingId) + ')') + ' data-i18n-tip="market.submit_review_hint">' + escHtml(i18n.t('market.submit_review')) + '</button></div>' +
      '<p id="review-error" class="market-small market-warning" role="alert" hidden></p>' : '');
  i18n.apply(container);
  if (reviews.length > 1) {
    sortSel = reviewOrder(listingId, sortVal);
    container.prepend(sortSel);
    if (held) sortSel.focus();
  }
  _reviewRating = 0;
}

/** The list that chooses the reviews' order, on `chosen`. */
function reviewOrder(listingId, chosen) {
  var s = document.createElement('select');
  s.id = 'review-sort-select';
  s.className = 'hos-select';
  s.setAttribute('aria-label', i18n.t('market.sort_reviews_label'));
  i18n.hint(s, 'market.sort_reviews_hint');
  s.append(new Option(i18n.t('market.sort_newest'), 'newest'), new Option(i18n.t('market.sort_highest'), 'highest'), new Option(i18n.t('market.sort_lowest'), 'lowest'));
  s.value = chosen;
  s.addEventListener('change', function() { resortReviews(listingId); });
  return s;
}

function resortReviews(listingId) {
  var listing = marketListings.find(function(l) { return l.id === listingId; });
  var sr = listing ? sellerRatings[listing.seller_key] : null;
  renderDetailReviews(listingId, {
    reviews: listingReviews[listingId] || [],
    avg_rating: sr ? sr.avg : 0,
    review_count: sr ? sr.count : 0,
  });
}

function refreshDetailReviews(listingId) {
  if (_detailListingId === listingId) {
    resortReviews(listingId);
  }
}

function submitReview(listingId) {
  if (_reviewRating < 1 || _reviewRating > 5) {
    var err = document.getElementById('review-error');
    if (err) { err.textContent = i18n.t('market.review_needs_rating'); err.hidden = false; }
    return;
  }
  var commentEl = document.getElementById('review-comment');
  var comment = commentEl ? commentEl.value.trim() : '';
  marketSend({
    type: 'review_create',
    listing_id: listingId,
    rating: _reviewRating,
    comment: comment,
  });
}

function deleteReview(listingId, reviewId) {
  if (!confirm(i18n.t('market.confirm_delete_review'))) return;
  marketSend({
    type: 'review_delete',
    listing_id: listingId,
    review_id: reviewId,
  });
}

function closeListingDetail() {
  var id = _detailListingId;
  _detailListingId = null;
  if (id !== null) marketClose('listing', id);
}

/** A skill check someone asked of this person, or their answer to one of ours. */
function marketPrivate(text) {
  if (text.startsWith('__skill_verify_req__:')) {
    try {
      var payload = JSON.parse(text.slice('__skill_verify_req__:'.length));
      if (confirm(i18n.t('market.skill_verify_confirm', { name: payload.from_name, skill: payload.skill_id, level: payload.level }))) {
        var note = prompt(i18n.t('market.skill_verify_note')) || i18n.t('market.skill_verify_default');
        marketSend({ type: 'skill_verify_response', skill_id: payload.skill_id, to_key: payload.from_key, approved: true, note: note });
      }
    } catch (e) { /* not a skill check */ }
  }
  if (text.startsWith('__skill_verify_resp__:')) {
    try {
      var payload2 = JSON.parse(text.slice('__skill_verify_resp__:'.length));
      if (window._sdHandleVerifyResponse) window._sdHandleVerifyResponse(payload2);
    } catch (e) { /* not an answer */ }
  }
}

// What Life's Market does with the one signed-in socket (/shared/market-session.js): reads the
// listings' frames, asks for the listings once signed in, says where it stands, and shows Create
// Listing to the roles that may list.
marketOn('frame', handleMarketMessage);
marketOn('bound', function() { marketSend({ type: 'listing_browse' }); });
marketOn('state', marketTakeState);

/** A price's leading number, for sorting ("12.5 SOL" is 12.5); words sort last (market.rs price_num). */
function priceNum(p) {
  var n = parseFloat((/^\s*[^\d\s]?\s*(\d+(?:\.\d+)?)/.exec(String(p || '')) || [])[1]);
  return isNaN(n) ? Infinity : n;
}

/** The Classifieds: the group chosen beside them, the search, the condition, and My Listings, which
 *  also shows the ones of yours that are sold or taken back. */
function renderMarketListings() {
  var grid = document.getElementById('market-listings-grid'), empty = document.getElementById('market-listings-empty');
  if (!grid || !empty) return;
  var search = (document.getElementById('market-search').value || '').trim().toLowerCase();
  var condition = document.getElementById('market-condition-filter').value;
  var sort = document.getElementById('market-sort').value;
  var mine = document.getElementById('market-mine').checked;
  var rows = marketListings.filter(function(l) {
    if (mine ? l.seller_key !== marketMyKey : l.status !== 'active') return false;
    if (marketCategory && dirCategoryId(l.category) !== dirCategoryId(marketCategory)) return false;
    if (condition && l.condition !== condition) return false;
    return !search || [l.title, l.description, l.seller_name].some(function(w) { return String(w || '').toLowerCase().includes(search); });
  });
  var price = function(way) { return function(a, b) { var x = priceNum(a.price), y = priceNum(b.price); return x === y ? 0 : x === Infinity ? 1 : y === Infinity ? -1 : way * (x - y); }; };
  if (sort === 'alpha') rows.sort(function(a, b) { return a.title.localeCompare(b.title); });
  else if (sort === 'price_low') rows.sort(price(1));
  else if (sort === 'price_high') rows.sort(price(-1));
  else rows.sort(function(a, b) { return (sort === 'oldest' ? 1 : -1) * (a.created_at || '').localeCompare(b.created_at || ''); });

  var count = document.getElementById('market-count');
  count.hidden = !rows.length;
  count.textContent = rows.length ? i18n.tn('market.listings_count', rows.length) : '';
  // Before the listings have come, the line over them says why; nothing here says there are none.
  empty.hidden = !!rows.length || !marketListed;
  if (mine) empty.textContent = i18n.t('market.no_my_listings');
  else if (marketListings.some(function(l) { return l.status === 'active'; })) empty.textContent = i18n.t('market.none_match');
  else if (!empty.hidden) empty.replaceChildren(marketFirstOffer(marketCanList));
  grid.innerHTML = rows.map(renderListingCard).join('');
  i18n.apply(grid);
}

/** Nothing is on offer at all: what the Market is good for, and how a person puts up the first thing: here, for
 *  somebody who may list for sale, else in the desktop app. */
function marketFirstOffer(here) {
  return hosEmptyPage({ picture: 'page_market', words: 'market.empty_words', button: here
    ? { words: 'market.create_listing_button', hint: 'market.create_listing_hint', press: toggleListingForm }
    : { words: 'market.empty_app', hint: 'market.empty_app_hint', href: '/download' } });
}

/** SOLD or WITHDRAWN on a listing that is; nothing on one still up. */
function statusBadge(l) {
  return l.status === 'sold' ? '<span class="hos-badge sm success">' + escHtml(i18n.t('market.badge_sold')) + '</span>'
    : l.status === 'withdrawn' ? '<span class="hos-badge sm warning">' + escHtml(i18n.t('market.badge_withdrawn')) + '</span>' : '';
}

/** A listing's card: its name and group, its price, the first words of it, who has it, and View. */
function renderListingCard(l) {
  var sr = sellerRatings[l.seller_key], words = String(l.description || ''), named = 'listing-name-' + l.id;
  return '<div class="hos-card market-card">' +
    '<div class="market-line"><span class="market-name" id="' + escHtml(named) + '">' + escHtml(l.title) + '</span>' + categoryBadge(l.category, true) + statusBadge(l) + '</div>' +
    '<div class="market-figure">' + escHtml(l.price || i18n.t('market.price_on_request')) + '</div>' +
    (words ? '<div class="market-small market-muted">' + escHtml(words.length > 60 ? words.slice(0, 60) + '...' : words) + '</div>' : '') +
    '<div class="market-small market-muted">' + escHtml(i18n.t('market.seller_line', { name: sellerLabel(l) })) + '</div>' +
    (sr && sr.count > 0 ? '<div class="market-line market-small">' + renderStars(sr.avg) + '<span>' + escHtml(i18n.tn('market.review_count', sr.count)) + '</span></div>' : '') +
    '<button type="button" class="hos-button secondary" data-open="' + escHtml(l.id) + '" aria-describedby="' + escHtml(named) + '" ' + hosOn.attr('click', 'showListingDetail(' + hosArg(l.id) + ')') + ' data-i18n-tip="market.view_hint">' + escHtml(i18n.t('market.view')) + '</button>' +
  '</div>';
}

function closeListingForm() {
  document.getElementById('listing-form').hidden = true;
}

function submitListing() {
  var titleEl = document.getElementById('listing-title');
  var title = titleEl.value.trim();
  titleEl.classList.toggle('market-wrong', !title);
  if (!title) { titleEl.focus(); return; }
  var editId = document.getElementById('listing-edit-id').value;
  var data = {
    title: title,
    description: document.getElementById('listing-description').value.trim(),
    category: document.getElementById('listing-category').value,
    condition: document.getElementById('listing-condition').value,
    price: document.getElementById('listing-price').value.trim(),
    payment_methods: document.getElementById('listing-payment').value.trim(),
    location: document.getElementById('listing-location').value.trim(),
  };
  if (editId) {
    data.type = 'listing_update';
    data.id = editId;
  } else {
    data.type = 'listing_create';
    data.id = Date.now().toString(36) + Math.random().toString(36).slice(2, 8);
  }
  // The server's answer is what puts it in the list; not signed in, the form stays with its words.
  if (!marketSend(data)) { marketSay(i18n.t('market.publish_needs_server')); return; }
  marketSay(i18n.t('market.publishing'));
  closeListingForm();
}



/* ═══════════════════════════════════════════════════════════════════════════
 * Market Directory: the signed provider/offering catalog.
 *
 * Web mirror of the native Directory tab (src/gui/pages/market_directory.rs).
 * Every view here is a query over GET /api/v2/objects (object_type=provider_v1
 * / offering_v1). Payloads are canonical CBOR signed by the merchant's chat
 * identity, so LATEST-revision resolution happens client-side: an offering's
 * identity is (provider root, offering_key), a provider's identity is its root
 * object id, and the newest updated_at wins. Settlement is directory-only by
 * design: this view lists and introduces, it never moves money.
 * ═══════════════════════════════════════════════════════════════════════════ */

var DIRECTORY = {
  sub: 'offerings',        // 'offerings' | 'providers'
  providers: [],
  offerings: [],
  providerFilter: null,    // provider root_id, set by clicking a provider card
  loaded: false,
  loading: false,
  error: '',
};

/* canonical-cbor.js is an ES module and this file is a classic script, so the
 * bridge is a lazily cached dynamic import (the same pattern chat-groups-p2p.js
 * uses for pq-object.js). Nothing here races DOMContentLoaded: every caller
 * awaits this promise before touching the decoder. */
var _dirCborModule = null;
function directoryCbor() {
  if (!_dirCborModule) _dirCborModule = import('/shared/canonical-cbor.js');
  return _dirCborModule;
}

function dirB64Bytes(b64) {
  var bin = atob(String(b64 || ''));
  var out = new Uint8Array(bin.length);
  for (var i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
  return out;
}

function dirHex(bytes) {
  var hex = '';
  for (var i = 0; i < bytes.length; i++) hex += bytes[i].toString(16).padStart(2, '0');
  return hex;
}

/* Field readers over a decoded CBOR map. Mirrors the native decoder's shapes:
 * a missing or wrong-typed field is absent, never a thrown error, because one
 * malformed row must not blank the whole directory. */
function dirText(m, k) { return m && typeof m[k] === 'string' ? m[k] : ''; }
function dirNum(m, k) {
  var v = m ? m[k] : undefined;
  if (typeof v === 'bigint') return Number(v);
  return typeof v === 'number' ? v : null;
}
/* A decimal written as text ("24.99"), as a number, or null: the twin of market_payloads.rs
 * `decimal_text`. Canonical CBOR has no floats, so an amount, a coordinate and a distance ride as
 * text (BUG-517); the same grammar both apps read, at most 20 digits so every app turns it into the
 * same double (a JavaScript engine rounds exactly up to 20 significant digits). */
var DIR_DECIMAL = /^-?(0|[1-9][0-9]{0,11})(\.[0-9]{1,8})?$/;
function dirDecimal(m, k) {
  var v = m ? m[k] : undefined;
  return typeof v === 'string' && DIR_DECIMAL.test(v) ? Number(v) : null;
}
function dirStrs(m, k) {
  var v = m ? m[k] : undefined;
  return Array.isArray(v) ? v.filter(function(x) { return typeof x === 'string'; }) : [];
}
function dirTable(m, k) {
  var v = m ? m[k] : undefined;
  return v && typeof v === 'object' && !Array.isArray(v) && !(v instanceof Uint8Array) ? v : null;
}

function dirDecodeProvider(row, cbor) {
  var p;
  try { p = cbor.decodeCanonicalCbor(dirB64Bytes(row.payload_b64)); } catch (e) { return null; }
  if (!p || typeof p !== 'object') return null;
  var name = dirText(p, 'display_name');
  if (!name) return null;
  var contact = dirTable(p, 'contact');
  return {
    // A provider UPDATE carries provider_ref back to the root it revises; the
    // first revision IS the root, so it has no provider_ref of its own.
    root_id: dirText(p, 'provider_ref') || String(row.object_id || ''),
    author_key_hex: row.author_public_key_b64 ? dirHex(dirB64Bytes(row.author_public_key_b64)) : '',
    display_name: name,
    kind: dirText(p, 'kind'),
    description: dirText(p, 'description'),
    status: dirText(p, 'status'),
    contact_preferred: contact ? dirText(contact, 'preferred') : '',
    website: contact ? dirText(contact, 'website') : '',
    updated_at: dirNum(p, 'updated_at') || 0,
  };
}

function dirDecodeOffering(row, cbor) {
  var o;
  try { o = cbor.decodeCanonicalCbor(dirB64Bytes(row.payload_b64)); } catch (e) { return null; }
  if (!o || typeof o !== 'object') return null;
  var providerRoot = dirText(o, 'provider_ref');
  var key = dirText(o, 'offering_key');
  var title = dirText(o, 'title');
  if (!providerRoot || !key || !title) return null;
  var price = dirTable(o, 'price');
  var settlement = dirTable(o, 'settlement');
  var good = dirTable(o, 'good');
  var service = dirTable(o, 'service');
  var availability = service ? dirTable(service, 'availability') : null;
  return {
    provider_root: providerRoot,
    offering_key: key,
    kind: dirText(o, 'kind'),
    title: title,
    // schemas/offering.toml names this field `description` (required).
    summary: dirText(o, 'description') || dirText(o, 'summary'),
    category: dirText(o, 'category'),
    tags: dirStrs(o, 'tags'),
    status: dirText(o, 'status'),
    updated_at: dirNum(o, 'updated_at') || 0,
    expires_at: dirNum(o, 'expires_at'),
    ttl_days: dirNum(o, 'ttl_days') != null ? dirNum(o, 'ttl_days') : 30,
    fulfillment: dirStrs(o, 'fulfillment'),
    price_mode: price ? dirText(price, 'mode') : '',
    price_amount: price ? dirDecimal(price, 'amount') : null,
    price_amount_max: price ? dirDecimal(price, 'amount_max') : null,
    price_currency: price ? dirText(price, 'currency') : '',
    price_unit: price ? dirText(price, 'unit') : '',
    price_accepts: price ? dirStrs(price, 'accepts') : [],
    price_notes: price ? dirText(price, 'notes') : '',
    contact_via: settlement ? dirText(settlement, 'contact_via') : '',
    checkout_uri: settlement ? dirText(settlement, 'checkout_uri') : '',
    instructions: settlement ? dirText(settlement, 'instructions') : '',
    condition: good ? dirText(good, 'condition') : '',
    availability_mode: good ? dirText(good, 'availability_mode') : '',
    quantity_available: good ? dirNum(good, 'quantity_available') : null,
    lead_time_days: good ? dirNum(good, 'lead_time_days') : null,
    action: service ? dirText(service, 'action') : '',
    schedule_kind: availability ? dirText(availability, 'schedule_kind') : '',
    duration_minutes: service ? dirNum(service, 'duration_minutes') : null,
    location_mode: dirTable(o, 'location') ? dirText(dirTable(o, 'location'), 'mode') : '',
  };
}

/** Stable selection key for one offering. */
function dirSelKey(o) { return o.provider_root + '/' + o.offering_key; }

/* Hidden once past its explicit expiry, or past ttl_days since the last touch
 * (default 30, the schema's freshness contract: re-importing IS the keepalive,
 * so the directory never fills with ghosts). Timestamps are milliseconds. */
function dirExpired(o, nowMs) {
  if (o.expires_at != null) return o.expires_at <= nowMs;
  var ttl = Math.min(365, Math.max(1, o.ttl_days || 30));
  return o.updated_at + ttl * 86400000 <= nowMs;
}

/** Human price line: "Free", "24.99 USD each", "10.00 to 20.00 USD", "Ask".
 *  The words are market.directory.price_*, the same keys as the app's price_line. */
function dirPriceLine(o) {
  // The unit words ("each", "per dozen"), joined to the price by price_with_unit
  // so a language can put them in its own order.
  var unit = !o.price_unit ? ''
    : (o.price_unit === 'each' ? i18n.t('market.directory.unit_each')
      : i18n.t('market.directory.unit_per', { unit: o.price_unit.replace(/_/g, ' ') }));
  var withUnit = function(price) {
    return unit ? i18n.t('market.directory.price_with_unit', { price: price, unit: unit }) : price;
  };
  var a = o.price_amount;
  var b = o.price_amount_max;
  switch (o.price_mode) {
    case 'free': return i18n.t('market.directory.price_free');
    case 'trade': return i18n.t('market.directory.price_trade');
    case 'donation': return i18n.t('market.directory.price_donation');
    case 'inquire': return i18n.t('market.directory.price_ask');
    case 'pay_what_you_can': return i18n.t('market.directory.price_pwyc');
    case 'sliding_scale':
      return (a != null && b != null)
        ? withUnit(i18n.t('market.directory.price_sliding', { min: a.toFixed(2), max: b.toFixed(2), currency: o.price_currency }))
        : i18n.t('market.directory.price_sliding_scale');
    case 'range':
      return (a != null && b != null)
        ? withUnit(i18n.t('market.directory.price_range', { min: a.toFixed(2), max: b.toFixed(2), currency: o.price_currency }))
        : i18n.t('market.directory.price_range_word');
    case 'fixed':
      return a != null ? withUnit(a.toFixed(2) + ' ' + o.price_currency) : i18n.t('market.directory.price_priced');
    default:
      return String(o.price_mode || '').replace(/_/g, ' ');
  }
}

/** "today", "3d ago", "2mo ago" from a millisecond timestamp. */
function dirAge(updatedMs, nowMs) {
  var days = Math.floor(Math.max(0, nowMs - updatedMs) / 86400000);
  if (days === 0) return i18n.t('market.directory.age_today');
  if (days <= 59) return i18n.t('market.directory.age_days', { n: days });
  return i18n.t('market.directory.age_months', { n: Math.floor(days / 30) });
}

/** The words for an id the directory sends ("made_to_order"), from market.words as the app's own
 *  Market reads them (src/gui/names.rs); an id with no words of its own shows with spaces. */
function dirEnumLabel(s) {
  var id = String(s || ''), key = 'market.words.' + id;
  return i18n.has(key) ? i18n.t(key) : id.replace(/_/g, ' ');
}

/** A group's name as shown, for the id an offering carries or the English name a listing does (else the word itself). */
function dirCategoryLabel(id) {
  for (var i = 0; i < MARKET_CATEGORIES.length; i++) {
    var c = MARKET_CATEGORIES[i];
    if (c.id === id || c.label === id) return c.shown || c.label;
  }
  return id;
}

/* The categories' list holds LABELS, while offering payloads carry the lowercase snake_case id. */
function dirCategoryId(label) {
  var c = MARKET_CATEGORIES.find(function(x) { return x.label === label; });
  return c ? c.id : String(label || '').toLowerCase();
}


function dirProviderByRoot(root) {
  return DIRECTORY.providers.find(function(p) { return p.root_id === root; }) || null;
}

// ── Fetch + latest-revision resolution ──

function dirFetchRows(objectType) {
  return fetch(API_BASE + '/api/v2/objects?object_type=' + objectType + '&limit=500', { cache: 'no-cache' })
    .then(function(r) {
      if (!r.ok) throw new Error(objectType + ': HTTP ' + r.status);
      return r.json();
    })
    .then(function(j) { return Array.isArray(j) ? j : []; });
}

/** Cached: one round per object type on section entry, then only on Refresh. */
function loadDirectory(force) {
  if (DIRECTORY.loading) return;
  if (DIRECTORY.loaded && !force) { renderDirectory(); return; }
  DIRECTORY.loading = true;
  DIRECTORY.error = '';
  renderDirectory();
  Promise.all([directoryCbor(), dirFetchRows('provider_v1'), dirFetchRows('offering_v1')])
    .then(function(res) {
      var cbor = res[0];

      // Providers: newest revision per root id wins.
      var byRoot = {};
      res[1].forEach(function(row) {
        var p = dirDecodeProvider(row, cbor);
        if (!p || !p.root_id) return;
        var old = byRoot[p.root_id];
        if (!old || old.updated_at < p.updated_at) byRoot[p.root_id] = p;
      });

      // Offerings: newest revision per (provider root, offering_key) wins;
      // received_at breaks updated_at ties (a re-import touches freshness).
      var byKey = {};
      res[2].forEach(function(row) {
        var o = dirDecodeOffering(row, cbor);
        if (!o) return;
        var received = typeof row.received_at === 'number' ? row.received_at : 0;
        var k = o.provider_root + '\u0000' + o.offering_key;
        var old = byKey[k];
        if (!old || old.o.updated_at < o.updated_at
            || (old.o.updated_at === o.updated_at && old.received < received)) {
          byKey[k] = { received: received, o: o };
        }
      });

      var newest = function(a, b) { return b.updated_at - a.updated_at; };
      DIRECTORY.providers = Object.keys(byRoot).map(function(k) { return byRoot[k]; }).sort(newest);
      DIRECTORY.offerings = Object.keys(byKey).map(function(k) { return byKey[k].o; }).sort(newest);
      DIRECTORY.loaded = true;
      DIRECTORY.error = '';
    })
    .catch(function(e) {
      DIRECTORY.error = (e && e.message) ? e.message : String(e);
    })
    .then(function() {
      DIRECTORY.loading = false;
      renderDirectory();
    });
}

// ── Views ──

function setDirectorySub(sub) {
  DIRECTORY.sub = sub;
  renderDirectory();
}

function clearDirectoryProviderFilter() {
  DIRECTORY.providerFilter = null;
  renderDirectory();
}

/** Click a provider card: filter offerings down to that storefront. */
function showProviderStorefront(root) {
  DIRECTORY.providerFilter = root;
  DIRECTORY.sub = 'offerings';
  renderDirectory();
}

/** Active + unexpired + filtered, in the current sub-view's order. */
function directoryVisibleOfferings() {
  var now = Date.now();
  var searchEl = document.getElementById('dir-search');
  var needle = ((searchEl && searchEl.value) || '').trim().toLowerCase();
  var catId = dirCategoryId(marketCategory);
  return DIRECTORY.offerings.filter(function(o) {
    if (o.status !== 'active') return false;
    if (dirExpired(o, now)) return false;
    if (catId && o.category !== catId) return false;
    if (DIRECTORY.providerFilter && o.provider_root !== DIRECTORY.providerFilter) return false;
    if (needle) {
      var hit = o.title.toLowerCase().indexOf(needle) !== -1
        || o.summary.toLowerCase().indexOf(needle) !== -1
        || o.tags.some(function(t) { return t.toLowerCase().indexOf(needle) !== -1; });
      if (!hit) return false;
    }
    return true;
  });
}

/** What the line above the directory counts (BUG-600, GitHub #53): the offerings the list can
 *  show (active, not expired) and the providers who offer them. It counted the newest revision of
 *  everything, withdrawn and expired offerings and providers with nothing on offer included, so the
 *  Market said "1 offering from 2 providers" over a list that said there were none. */
function directoryCounts() {
  var now = Date.now();
  var live = DIRECTORY.offerings.filter(function(o) { return o.status === 'active' && !dirExpired(o, now); });
  var roots = {};
  live.forEach(function(o) { roots[o.provider_root] = true; });
  return { offerings: live.length, providers: Object.keys(roots).length };
}

function directoryActiveOfferingCount(root) {
  var now = Date.now();
  return DIRECTORY.offerings.filter(function(o) {
    return o.provider_root === root && o.status === 'active' && !dirExpired(o, now);
  }).length;
}

function renderDirectory() {
  var grid = document.getElementById('dir-grid');
  if (!grid) return;
  var empty = document.getElementById('dir-empty');
  var status = document.getElementById('dir-status');
  var errEl = document.getElementById('dir-error');
  var crumb = document.getElementById('dir-breadcrumb');
  var refresh = document.getElementById('dir-refresh-btn');

  ['offerings', 'providers'].forEach(function(s) {
    document.getElementById('dir-sub-' + s).setAttribute('aria-selected', DIRECTORY.sub === s ? 'true' : 'false');
  });
  document.getElementById('dir-filters').hidden = DIRECTORY.sub !== 'offerings';
  refresh.disabled = DIRECTORY.loading;
  refresh.textContent = i18n.t(DIRECTORY.loading ? 'common.loading' : 'common.refresh');

  // With nothing on offer the list below says so, so the line says nothing (GitHub #53).
  var counts = directoryCounts();
  status.hidden = !counts.offerings;
  status.textContent = counts.offerings ? i18n.t('market.directory.summary', {
    offerings: i18n.tn('market.directory.offerings_count', counts.offerings),
    providers: i18n.tn('market.directory.providers_count', counts.providers),
  }) : '';
  errEl.hidden = !DIRECTORY.error;
  errEl.textContent = DIRECTORY.error ? i18n.t('market.directory.fetch_failed', { error: DIRECTORY.error }) : '';
  var filtered = DIRECTORY.providerFilter ? dirProviderByRoot(DIRECTORY.providerFilter) : null;
  crumb.innerHTML = filtered
    ? '<span>' + escHtml(i18n.t('market.directory.storefront', { name: filtered.display_name })) + '</span>' +
      ' <button type="button" class="hos-button secondary" ' + hosOn.attr('click', 'clearDirectoryProviderFilter()') + ' data-i18n-tip="market.directory.all_providers_hint">' + escHtml(i18n.t('market.directory.all_providers')) + '</button>'
    : '';
  i18n.apply(crumb);

  if (DIRECTORY.sub === 'providers') renderDirectoryProviders(grid, empty);
  else renderDirectoryOfferings(grid, empty);
}

/** The words where a list has no rows: on their way, none, or (after a fetch that failed, whose line
 *  is above) nothing. Rows showing, it is gone. */
function directoryEmpty(empty, rows, words) {
  empty.hidden = !!rows.length || (!!DIRECTORY.error && !DIRECTORY.loaded);
  empty.textContent = rows.length ? '' : i18n.t(DIRECTORY.loading ? 'market.directory.loading' : words);
}

/** A row an offering: what it is and its price, then its group, its kind, who offers it and how old it is. */
function renderDirectoryOfferings(grid, empty) {
  var rows = directoryVisibleOfferings(), now = Date.now();
  // Nothing on offer at all, or nothing that matches the search or category (GitHub #53). People
  // publish from the desktop app's Market (its Publish form); the website has no form yet.
  var none = !directoryCounts().offerings;
  directoryEmpty(empty, rows, none ? 'market.empty_words' : 'market.directory.none_match');
  if (none && !DIRECTORY.loading && !empty.hidden) empty.replaceChildren(marketFirstOffer(false));
  grid.innerHTML = rows.map(function(o) {
    var provider = dirProviderByRoot(o.provider_root), key = dirSelKey(o);
    var kind = o.kind === 'service' ? i18n.t('market.directory.service_kind', { action: dirEnumLabel(o.action) }) : dirEnumLabel(o.condition);
    return '<button type="button" class="hos-card clickable market-row" data-open="' + escHtml(key) + '" ' + hosOn.attr('click', 'showOfferingDetail(' + hosArg(key) + ')') + ' data-i18n-tip="market.directory.offering_card_hint">' +
      '<span class="market-line"><span class="market-name">' + escHtml(o.title) + '</span><span class="market-end market-price">' + escHtml(dirPriceLine(o)) + '</span></span>' +
      '<span class="market-line market-small">' + categoryBadge(o.category, true) +
        '<span>' + escHtml(kind) + '</span>' +
        '<span class="market-muted">' + escHtml(i18n.t('market.by_name', { name: provider ? provider.display_name : i18n.t('market.directory.unknown_provider') })) + '</span>' +
        '<span class="market-end market-muted">' + escHtml(dirAge(o.updated_at, now)) + '</span></span>' +
      (o.summary ? '<span class="market-small">' + escHtml(o.summary) + '</span>' : '') +
    '</button>';
  }).join('');
  i18n.apply(grid);
}

/** A row a shop or helper: its name, its kind, how much it has on offer, and what it says. */
function renderDirectoryProviders(grid, empty) {
  var rows = DIRECTORY.providers.filter(function(p) { return p.status === 'active'; });
  directoryEmpty(empty, rows, 'market.directory.no_providers_yet_web');
  grid.innerHTML = rows.map(function(p) {
    return '<button type="button" class="hos-card clickable market-row" ' + hosOn.attr('click', 'showProviderStorefront(' + hosArg(p.root_id) + ')') + ' data-i18n-tip="market.directory.provider_card_hint">' +
      '<span class="market-line"><span class="market-name">' + escHtml(p.display_name) + '</span><span class="market-small">' + escHtml(dirEnumLabel(p.kind)) + '</span>' +
        '<span class="market-end market-small market-muted">' + escHtml(i18n.tn('market.directory.offerings_count', directoryActiveOfferingCount(p.root_id))) + '</span></span>' +
      (p.description ? '<span class="market-small">' + escHtml(p.description) + '</span>' : '') +
    '</button>';
  }).join('');
  i18n.apply(grid);
}

// ── Offering detail ──

var _openOffering = null;

/** An offering, in the list's place (market_directory.rs draw_detail). */
function showOfferingDetail(selKey) {
  var o = DIRECTORY.offerings.find(function(x) { return dirSelKey(x) === selKey; });
  if (!o) return;
  _openOffering = selKey;
  var provider = dirProviderByRoot(o.provider_root);

  var facts = '';
  var fact = function(label, value) { facts += marketFact(label, value); };
  if (o.kind === 'good') {
    fact(i18n.t('market.condition_label'), dirEnumLabel(o.condition));
    var avail;
    if (o.availability_mode === 'in_stock' && o.quantity_available != null) {
      avail = i18n.t('market.directory.in_stock', { n: o.quantity_available });
    } else if (o.availability_mode === 'one_off') {
      avail = i18n.t('market.directory.one_off');
    } else if (o.availability_mode === 'made_to_order') {
      avail = o.lead_time_days != null
        ? i18n.t('market.directory.made_to_order_lead', { n: o.lead_time_days })
        : i18n.t('market.directory.made_to_order');
    } else {
      avail = dirEnumLabel(o.availability_mode);
    }
    fact(i18n.t('market.directory.fact_availability'), avail);
  } else {
    fact(i18n.t('market.directory.fact_service'), dirEnumLabel(o.action));
    fact(i18n.t('market.directory.fact_schedule'), dirEnumLabel(o.schedule_kind));
    if (o.duration_minutes != null) fact(i18n.t('market.directory.fact_duration'), i18n.t('market.directory.duration_min', { n: o.duration_minutes }));
  }
  fact(i18n.t('market.directory.fact_fulfillment'), o.fulfillment.map(dirEnumLabel).join(i18n.t('common.list_separator')));
  fact(i18n.t('market.location_label'), dirEnumLabel(o.location_mode));
  if (o.tags.length) fact(i18n.t('market.directory.fact_tags'), o.tags.join(i18n.t('common.list_separator')));
  fact(i18n.t('market.directory.fact_updated'), dirAge(o.updated_at, Date.now()));

  // Words by key (market.*); the hints ride data-i18n-tip, which marketOpen fills in.
  document.getElementById('dir-detail').innerHTML =
    '<button type="button" class="hos-button secondary" ' + hosOn.attr('click', 'closeOfferingDetail()') + ' data-i18n-tip="market.directory.back_hint">' + escHtml(i18n.t('market.directory.back')) + '</button>' +
    '<h1 tabindex="-1">' + escHtml(o.title) + '</h1>' +
    '<div class="market-line">' + categoryBadge(o.category) + '</div>' +
    '<div class="market-figure">' + escHtml(dirPriceLine(o)) + '</div>' +
    (o.price_accepts.length ? '<p class="market-small">' + escHtml(i18n.t('market.directory.accepts', { list: o.price_accepts.map(dirEnumLabel).join(i18n.t('common.list_separator')) })) + '</p>' : '') +
    (o.price_notes ? '<p class="market-small market-muted">' + escHtml(o.price_notes) + '</p>' : '') +
    (o.summary ? '<div class="hos-card market-words">' + escHtml(o.summary) + '</div>' : '') +
    '<div class="hos-card"><h2>' + escHtml(i18n.t('market.directory.details')) + '</h2>' + facts + '</div>' +
    '<div class="hos-card"><h2>' + escHtml(i18n.t('market.directory.provider')) + '</h2>' +
      (provider
        ? '<div class="market-line"><span class="market-name">' + escHtml(provider.display_name) + '</span><span class="market-small">' + escHtml(dirEnumLabel(provider.kind)) + '</span></div>' +
          (provider.description ? '<p class="market-small market-words">' + escHtml(provider.description) + '</p>' : '') +
          '<div class="market-fact"><span>' + escHtml(i18n.t('market.directory.fact_contact')) + '</span> <span>' + escHtml(dirEnumLabel(o.contact_via)) + '</span>' +
            (provider.author_key_hex ? copyButton('market.directory.copy_key', 'market.directory.copy_key_hint', provider.author_key_hex) : '') + '</div>' +
          '<p class="market-key" id="market-key" hidden></p>' +
          '<p class="market-small market-muted">' + escHtml(i18n.t('market.directory.key_note')) + '</p>' +
          (provider.website ? '<div class="market-fact"><span>' + escHtml(i18n.t('market.directory.fact_website')) + '</span> <span>' + escHtml(provider.website) + '</span>' + copyButton('market.directory.copy', 'market.directory.copy_website_hint', provider.website) + '</div>' : '')
        : '<p class="market-warning">' + escHtml(i18n.t('market.directory.provider_missing')) + '</p>') +
      (o.checkout_uri ? '<div class="market-fact"><span>' + escHtml(i18n.t('market.directory.fact_checkout')) + '</span> <span>' + escHtml(o.checkout_uri) + '</span>' + copyButton('market.directory.copy', 'market.directory.copy_checkout_hint', o.checkout_uri) + '</div>' : '') +
      (o.instructions ? '<p class="market-small market-words">' + escHtml(o.instructions) + '</p>' : '') +
    '</div>';
  marketOpen('dir');
}

function closeOfferingDetail() {
  marketClose('dir', _openOffering);
  _openOffering = null;
}

/** A button that copies `text`: a shop's key, its website or its checkout, which are copied and not
 *  linked, as in the app (a stranger's address is not one press away). */
function copyButton(words, hint, text) {
  return '<button type="button" class="hos-button secondary" ' + hosOn.attr('click', 'copyMarketText(this, ' + hosArg(words) + ', ' + hosArg(text) + ')') + ' data-i18n-tip="' + escHtml(hint) + '">' + escHtml(i18n.t(words)) + '</button>';
}

/* Copy, and say on the button how it went. navigator.clipboard is undefined on insecure origins (a
 * http:// LAN mirror of this page), so the execCommand way stands behind it; where neither works the
 * words are shown to select. */
function copyMarketText(btn, words, text) {
  var report = function(ok) {
    var shown = document.getElementById('market-key');
    btn.textContent = i18n.t(ok ? 'market.directory.copied' : 'market.directory.copy_failed');
    if (!ok && shown) { shown.textContent = text; shown.hidden = false; }
    setTimeout(function() { btn.textContent = i18n.t(words); }, 2000);
  };
  if (navigator.clipboard && navigator.clipboard.writeText) {
    navigator.clipboard.writeText(text).then(function() { report(true); }, function() { report(dirLegacyCopy(text)); });
  } else {
    report(dirLegacyCopy(text));
  }
}

function dirLegacyCopy(text) {
  try {
    var ta = document.createElement('textarea'); // hint-exempt: an invisible helper for the copy fallback, never seen or pressed
    ta.value = text;
    ta.setAttribute('readonly', '');
    ta.style.position = 'fixed';
    ta.style.opacity = '0';
    document.body.appendChild(ta);
    ta.select();
    var ok = document.execCommand('copy');
    document.body.removeChild(ta);
    return ok;
  } catch (e) {
    return false;
  }
}

// ── Message Seller ──

/** Open an encrypted direct message with a listing's seller in web chat, with a first line
 *  naming the listing, as the app's Market does (src/gui/pages/market.rs). The relay keeps no
 *  marketplace messages (removed 2026-08-23); web chat reads `#dm=<key>` (app.js) and takes the
 *  first line from sessionStorage, so nothing about the listing goes into the address. */
function messageSeller(listingId) {
  var l = marketListings.find(function(x) { return x.id === listingId; });
  if (!l || !/^[0-9a-fA-F]{16,8192}$/.test(l.seller_key || '')) return;
  try {
    sessionStorage.setItem('hos_dm_prefill', JSON.stringify({
      key: l.seller_key,
      text: i18n.t('market.message_prefill', { title: l.title || '' }),
    }));
  } catch (e) { /* storage off: the conversation still opens, just empty */ }
  location.href = '/chat#dm=' + l.seller_key;
}

document.addEventListener('DOMContentLoaded', function() {
  loadMarketCategories();
  marketTakeState({ status: 'connecting' });
  marketConnect();
  // The Directory first, as the app opens the page; /market#real opens the real products at once.
  showMarketSection(location.hash === '#real' ? 'real' : 'directory');
});
