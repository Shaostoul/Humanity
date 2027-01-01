//! YOUR PARCELS AND THE CART (2027-01-01, docs/design/ship-network.md step 1d): when the cart stops at your own shelf, what it brought goes
//! into your home's storage, and your crates are on it for you to follow. The parcels are `humanity_systems::parcels`; where a cart is at a
//! moment is `humanity_ship::ways::carts`.

use humanity_ship::home_cells::PlotKey;
use humanity_ship::ways::cargo::Whereabouts;
use humanity_ship::ways::carts::Round;
use humanity_systems::parcels::{self, Delivery};

use crate::engine::state::EngineState;
use crate::engine::ways_look;

/// The round that goes by the home's own shelf, and its stop there (`CartsAboard::yours`).
#[derive(Clone)]
pub(crate) struct Yours {
    key: PlotKey,
    pub(crate) round: Round,
    pub(crate) stop: usize,
}

/// The home's own round, worked out when the home or the files change (`CartsAboard::yours` is emptied with them).
pub(crate) fn yours(state: &mut EngineState) -> Option<&Yours> {
    let ship = state.gui_state.build.ship_structure.as_ref()?;
    let key = PlotKey::of(&ship.home_plot()?.id)?;
    let (low, moving) = (ways_look::lowest(state)?.clone(), state.zone_view.moving()?);
    if !humanity_core::reuse::enabled() || state.carts.yours.as_ref().is_none_or(|y| y.key != key) {
        state.carts.yours = None;
        let (row, plate) = (key.row as usize, low.floor.plate_of(key.column(low.cols())?));
        let at = glam::Vec3::new(low.row_x(row) as f32 + 1.0, low.y as f32, low.floor.plate(plate).z[0] as f32 + 1.0);
        let dock = Some(moving.cargo.dock_at(&low));
        state.carts.yours = Round::near(&moving.carts, &low, at, (40.0, 1.0)).into_iter().filter_map(|w| Round::of(&moving.carts, &low, w, dock)).find_map(|round| {
            let stop = round.stops.iter().position(|s| (s.row, s.plate) == (row, plate))?;
            Some(Yours { key, round, stop })
        });
    }
    state.carts.yours.as_ref()
}

/// When the next cart hands a crate over at the home's shelf, Unix seconds: None for a home no cart goes by.
pub(crate) fn next_cart(state: &mut EngineState) -> Option<f64> {
    let now = state.trams.now_s();
    yours(state).map(|y| y.round.hands_over(y.stop, now))
}

/// What comes by cart for somebody at their own hatch: the moment it does, when Settings > Gameplay > Deliveries says so.
pub(crate) fn by_cart(state: &mut EngineState) -> Option<f64> {
    let full = Delivery::from_level(state.gui_state.prefs.settings.level("deliveries")) == Some(Delivery::ByCart);
    // (At a counter in town it is handed to you.)
    let at_home = humanity_systems::crafting::home_store::HomeStore::here(&state.data_store).reachable();
    (full && at_home).then(|| next_cart(state)).flatten()
}

/// Once a frame (frame_settles.rs): what the cart has brought goes into storage, and the stores' window knows when the next one comes.
pub(crate) fn tick(state: &mut EngineState) {
    let now = state.trams.now_s();
    if now <= 0.0 {
        return;
    }
    let came = parcels::with(&state.data_store, |p| if p.coming.is_empty() && p.crates.is_empty() { Vec::new() } else { p.arrived(now) }).unwrap_or_default();
    if !came.is_empty() {
        let names = state.data_store.get::<humanity_systems::inventory::ItemRegistry>("item_registry");
        let what: Vec<String> = came.iter().map(|(id, n)| format!("{} {}", humanity_core::amount::amount(id, *n), names.and_then(|i| i.items.get(id)).map_or(id.as_str(), |i| i.name.as_str()))).collect(); // i18n-exempt: an amount and a name
        if let Some(Ok(mut door)) = state.data_store.get::<std::sync::Mutex<Vec<(String, u32)>>>("home_stock_outputs").map(|m| m.lock()) {
            door.extend(came);
        }
        humanity_systems::notices::reply(&state.data_store, humanity_core::i18n::tf("ship_stores.came", &[("what", &what.join(", "))]));
    }
    state.gui_state.world.your_crates = where_they_are(state, now);
    state.gui_state.acting.stores_cart_s = if state.gui_state.acting.stores_open { by_cart(state).map(|at| at - now) } else { None };
}

/// Where your own crates are, for the map, while it is open.
fn where_they_are(state: &mut EngineState, now: f64) -> Vec<(glam::Vec3, &'static str)> {
    if state.gui_state.shell.active_page != crate::gui::GuiPage::Maps || yours(state).is_none() {
        return Vec::new();
    }
    let own = own_crates(state);
    let (Some(low), Some(moving), Some(y)) = (ways_look::lowest(state), state.zone_view.moving(), state.carts.yours.as_ref()) else { return Vec::new() };
    let mut round = y.round.clone();
    round.own.clone_from(&own);
    let words = |w: Whereabouts| match w {
        Whereabouts::Shelf => "carts.crate_shelf",
        Whereabouts::Cart => "carts.crate_cart",
        Whereabouts::Hall => "carts.crate_hall",
    };
    own.into_iter().filter_map(|c| moving.crate_at(low, &round, c, now)).map(|(at, w)| (at, words(w))).collect()
}

/// The home's own crates as its round counts them: the round each goes on, its stop, and whether it comes.
pub(crate) fn own_crates(state: &EngineState) -> Vec<(i64, usize, bool)> {
    let Some(y) = &state.carts.yours else { return Vec::new() };
    parcels::with(&state.data_store, |p| p.crates.iter().map(|(at, comes)| (y.round.number(*at), y.stop, *comes)).collect()).unwrap_or_default()
}
